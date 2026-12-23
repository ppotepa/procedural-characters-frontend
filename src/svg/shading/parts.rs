//! The gradients the face light is painted with, and the hair contour that casts on the forehead.
use crate::svg::dom::{Node, Svg};

pub(super) struct Ramp {
    pub node: Node,
    pub stops: Vec<Node>,
    pub url: String,
}

impl Ramp {
    /// A gradient of `(offset, opacity)` stops in linear light.
    pub fn new(
        svg: &mut Svg,
        defs: Node,
        id: &str,
        name: &str,
        stops: &[(f64, f64)],
        radial: bool,
    ) -> Self {
        let (tag, units) = if radial {
            ("radialGradient", "objectBoundingBox")
        } else {
            ("linearGradient", "userSpaceOnUse")
        };
        let id = format!("{id}-{name}");
        let node = svg.layer(
            tag,
            name,
            &[
                ("id", &id),
                ("color-interpolation", &"linearRGB"),
                ("gradientUnits", &units),
            ],
        );
        let stops = stops
            .iter()
            .map(|(offset, alpha)| {
                svg.add(node, "stop", &[("offset", offset), ("stop-opacity", alpha)])
            })
            .collect();
        svg.append(defs, &[node]);
        Self {
            node,
            stops,
            url: format!("url(#{id})"),
        }
    }

    pub fn paint(&self, svg: &mut Svg, color: &str) {
        for &stop in &self.stops {
            svg.set(stop, "stop-color", color);
        }
    }
}

/// Copy the hair contours only, without gradient references, nested clips or ids.
pub(super) fn hair_outline(svg: &mut Svg, hair: Node) -> Node {
    let placed = svg.text(hair, "transform");
    let outline = svg.create("g", &[("transform", &placed)]);
    for path in svg.all(hair, "path") {
        let hidden = svg.within(path, |svg, n| {
            matches!(svg.tag(n), "defs" | "clipPath" | "mask")
        });
        if hidden || svg.get(path, "fill") == Some("none") {
            continue;
        }
        let transform = match svg.parent(path) {
            Some(group) if group != hair => svg.text(group, "transform"),
            _ => String::new(),
        };
        let d = svg.text(path, "d");
        svg.add(outline, "path", &[("d", &d), ("transform", &transform)]);
    }
    outline
}
