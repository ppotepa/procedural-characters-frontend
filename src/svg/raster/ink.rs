//! What a shape is filled with: a colour or a gradient.
use super::shape::Matrix;
use super::{number, Tree};
use crate::character::Color;
use crate::svg::dom::Node;

const STEPS: usize = 256;

enum Shape {
    Linear {
        from: [f64; 2],
        along: [f64; 2],
    },
    Radial {
        center: [f64; 2],
        focus: [f64; 2],
        radius: f64,
    },
}

pub struct Gradient {
    shape: Shape,
    /// From pixels to the units of the gradient.
    place: Matrix,
    /// Colour and opacity at equal steps.
    ramp: Vec<[f32; 4]>,
}

pub enum Ink {
    Flat([f32; 3]),
    Gradient(Box<Gradient>),
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
fn to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub fn color(text: &str) -> Option<[f32; 3]> {
    let color = match text {
        "white" => Color([255; 3]),
        "black" => Color([0; 3]),
        _ => Color::parse(text)?,
    };
    Some(color.0.map(|c| f32::from(c) / 255.0))
}

fn ramp(tree: &Tree, gradient: Node) -> Vec<[f32; 4]> {
    let svg = tree.svg;
    let linear = svg.get(gradient, "color-interpolation") == Some("linearRGB");
    let mut stops: Vec<(f32, [f32; 4])> = Vec::new();
    for &stop in svg.children(gradient) {
        let at = number(svg.get(stop, "offset"), 0.0) as f32;
        let at = at.clamp(stops.last().map_or(0.0, |s| s.0), 1.0);
        let mut c = svg
            .get(stop, "stop-color")
            .and_then(color)
            .unwrap_or_default();
        if linear {
            c = c.map(to_linear);
        }
        let opacity = number(svg.get(stop, "stop-opacity"), 1.0) as f32;
        stops.push((at, [c[0], c[1], c[2], opacity.clamp(0.0, 1.0)]));
    }
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return vec![[0.0; 4]; STEPS];
    };
    (0..STEPS)
        .map(|i| {
            let t = i as f32 / (STEPS - 1) as f32;
            let after = stops.iter().position(|s| s.0 > t);
            let mut c = match after {
                Some(0) => first.1,
                None => last.1,
                Some(k) => {
                    let ((from, a), (to, b)) = (stops[k - 1], stops[k]);
                    let part = (t - from) / (to - from);
                    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part)
                }
            };
            if linear {
                for channel in &mut c[..3] {
                    *channel = to_srgb(*channel);
                }
            }
            c
        })
        .collect()
}

impl Ink {
    /// Read a `fill` or `stroke` value. `place` takes the shape's units to pixels, `extent` is its box.
    pub fn new(tree: &Tree, value: &str, place: Matrix, extent: [f64; 4]) -> Option<Self> {
        let Some(id) = value
            .strip_prefix("url(#")
            .and_then(|v| v.strip_suffix(')'))
        else {
            return color(value).map(Self::Flat);
        };
        let node = *tree.ids.get(id)?;
        let svg = tree.svg;
        let mut units = place;
        if svg.get(node, "gradientUnits") != Some("userSpaceOnUse") {
            let [x, y, w, h] = extent;
            units = units.then(Matrix([w, 0.0, 0.0, h, x, y]));
        }
        if let Some(own) = svg.get(node, "gradientTransform") {
            units = units.then(Matrix::parse(own));
        }
        let at = |name: &str, other: f64| number(svg.get(node, name), other);
        let shape = if svg.tag(node) == "linearGradient" {
            let from = [at("x1", 0.0), at("y1", 0.0)];
            let along = [at("x2", 1.0) - from[0], at("y2", 0.0) - from[1]];
            let square = along[0] * along[0] + along[1] * along[1];
            Shape::Linear {
                from,
                along: along.map(|v| v / square.max(1e-12)),
            }
        } else {
            let center = [at("cx", 0.5), at("cy", 0.5)];
            let radius = at("r", 0.5);
            let focus = [at("fx", center[0]), at("fy", center[1])];
            // A focus outside the circle is moved to just inside its edge.
            let away = (focus[0] - center[0]).hypot(focus[1] - center[1]);
            let hold = (radius * 0.999 / away.max(1e-12)).min(1.0);
            Shape::Radial {
                center,
                focus: [0, 1].map(|k| center[k] + (focus[k] - center[k]) * hold),
                radius,
            }
        };
        Some(Self::Gradient(Box::new(Gradient {
            shape,
            place: units.inverse()?,
            ramp: ramp(tree, node),
        })))
    }

    /// Colour and opacity at the middle of a pixel.
    pub fn at(&self, x: usize, y: usize) -> ([f32; 3], f32) {
        let gradient = match self {
            Self::Flat(color) => return (*color, 1.0),
            Self::Gradient(gradient) => gradient,
        };
        let p = gradient.place.apply([x as f64 + 0.5, y as f64 + 0.5]);
        let t = match &gradient.shape {
            Shape::Linear { from, along } => {
                (p[0] - from[0]) * along[0] + (p[1] - from[1]) * along[1]
            }
            Shape::Radial {
                center,
                focus,
                radius,
            } => {
                let (d, c) = (
                    [p[0] - focus[0], p[1] - focus[1]],
                    [center[0] - focus[0], center[1] - focus[1]],
                );
                let a = c[0] * c[0] + c[1] * c[1] - radius * radius;
                let b = d[0] * c[0] + d[1] * c[1];
                let square = d[0] * d[0] + d[1] * d[1];
                (b - (b * b - a * square).max(0.0).sqrt()) / a
            }
        };
        let [r, g, b, opacity] = gradient.ramp[(t.clamp(0.0, 1.0) * 255.0).round() as usize];
        ([r, g, b], opacity)
    }
}
