//! Spectacles, the beard, and the fibers of brows and beard.
use super::dom::{Node, Svg};
use super::light::{light_axis, palette};
use super::path::bounds;
use super::style::Light;
use super::style::Style;
use super::Eye;
use crate::animation::Stream;
use crate::character::{random_source, Beard, Glasses, Person};
use std::fmt::Write;

struct Fiber {
    group: Node,
    ramp: Node,
    stops: [Node; 3],
    path: Node,
    /// -1 or 1 for a brow, 0 for the beard.
    sign: f64,
}

/// Fibers live in the landmark's own coordinates, so a moving brow carries its shading and the beard keeps the
/// opening around the lips.
pub(super) struct FacialHair {
    fibers: Vec<Fiber>,
}

fn fiber_paths(random: &mut Stream, x0: f64, y0: f64, size: [f64; 2], sign: f64) -> [String; 2] {
    let mut lines = [String::new(), String::new()];
    let px = |v: f64| (v * 10.0).round() / 10.0;
    let count = if sign != 0.0 { 48 } else { 680 };
    for i in 0..count {
        let t = random.next();
        let x = x0 + t * size[0];
        let y = y0 + random.next() * size[1];
        let dx = if sign != 0.0 {
            sign * (4.0 + random.next() * 9.0)
        } else {
            (200.0 - x) * 0.04 + random.next() * 3.0 - 1.5
        };
        let dy = if sign != 0.0 {
            -2.0 - random.next() * 6.0
        } else {
            5.0 + random.next() * 10.0
        };
        let _ = write!(
            lines[i % 2],
            "M{} {}q{} {} {} {}",
            px(x),
            px(y),
            px(dx * 0.25),
            px(dy * 0.7),
            px(dx),
            px(dy)
        );
    }
    lines
}

/// Clip fibers and a tone to the outline of `path`, right above it.
fn texture(
    svg: &mut Svg,
    random: &mut Stream,
    path: Node,
    defs: Node,
    name: &str,
    id: &str,
    sign: f64,
) -> Option<Fiber> {
    let d = svg.text(path, "d");
    let area = bounds([d.as_str()]).filter(|b| b.width != 0.0 && b.height != 0.0)?;
    let clip_id = format!("{id}-{name}-clip");
    let clip = svg.create("clipPath", &[("id", &clip_id)]);
    let contour = svg.add(clip, "path", &[("d", &d)]);
    if let Some(transform) = svg.get(path, "transform").map(str::to_owned) {
        svg.set(contour, "transform", transform);
    }
    let tone_id = format!("{id}-{name}-tone");
    let ramp = svg.create("linearGradient", &[("id", &tone_id)]);
    let stops = [0.0, 0.5, 1.0].map(|offset| svg.add(ramp, "stop", &[("offset", &offset)]));
    svg.append(defs, &[clip, ramp]);
    let group = svg.layer(
        "g",
        name,
        &[
            ("clip-path", &format!("url(#{clip_id})")),
            ("pointer-events", &"none"),
        ],
    );
    let brow = sign != 0.0;
    svg.add(
        group,
        "rect",
        &[
            ("x", &area.x),
            ("y", &area.y),
            ("width", &area.width),
            ("height", &area.height),
            ("fill", &format!("url(#{tone_id})")),
            ("opacity", &if brow { 0.39 } else { 0.78 }),
        ],
    );
    let lines = fiber_paths(random, area.x, area.y, [area.width, area.height], sign);
    for (i, d) in lines.iter().enumerate() {
        let (stroke, opacity) = if i == 0 {
            ("#15111a", 0.36)
        } else {
            ("#ffdfa8", 0.145)
        };
        svg.add(
            group,
            "path",
            &[
                ("d", d),
                ("fill", &"none"),
                ("stroke", &stroke),
                ("stroke-width", &if brow { 1.15 } else { 1.6 }),
                ("stroke-linecap", &"round"),
                ("opacity", &opacity),
            ],
        );
    }
    svg.after(path, &[group]);
    Some(Fiber {
        group,
        ramp,
        stops,
        path,
        sign,
    })
}

/// The outline of the beard inside its masked body.
fn beard_outline(svg: &Svg, surface: Node) -> Option<Node> {
    let beard = svg.find(surface, "beard")?;
    let body = svg
        .descendants(beard)
        .into_iter()
        .find(|n| svg.tag(*n) == "g" && svg.get(*n, "mask").is_some())?;
    svg.children(body)
        .iter()
        .copied()
        .find(|n| svg.tag(*n) == "path")
}

impl FacialHair {
    pub(super) fn new(
        svg: &mut Svg,
        eyes: &[Eye; 2],
        surface: Node,
        defs: Node,
        person: &Person,
        id: &str,
    ) -> Self {
        let mut random = random_source(&format!("hair/{}", person.identity.phase));
        let mut fibers = Vec::new();
        for eye in eyes {
            if let Some(path) = svg.first(eye.wrapper, "path") {
                let name = if eye.sign < 0.0 {
                    "brow-fibers-left"
                } else {
                    "brow-fibers-right"
                };
                fibers.extend(texture(svg, &mut random, path, defs, name, id, eye.sign));
            }
        }
        if person.beard != Some(Beard::Stubble) {
            if let Some(path) = beard_outline(svg, surface) {
                fibers.extend(texture(
                    svg,
                    &mut random,
                    path,
                    defs,
                    "beard-fibers",
                    id,
                    0.0,
                ));
            }
        }
        Self { fibers }
    }

    pub(super) fn set_style(&self, svg: &mut Svg, style: &Style, person: &Person) {
        let light = &style.light;
        let strength = style.strands * light.power;
        let colors = palette(person.hair_color, light);
        for fiber in &self.fibers {
            if fiber.sign != 0.0 {
                svg.set(fiber.path, "fill-opacity", 1.0 - 0.58 * strength);
            }
            svg.set(fiber.group, "opacity", strength);
            let axis = light_axis(0.5, 0.5, light.direction, -light.elevation, 0.5);
            for (key, value) in ["x1", "y1", "x2", "y2"].into_iter().zip(axis) {
                svg.set(fiber.ramp, key, value);
            }
            for (stop, value) in fiber
                .stops
                .into_iter()
                .zip([colors.lit, colors.mid, colors.shade])
            {
                svg.set(stop, "stop-color", value);
            }
        }
    }
}

/// The soft shadow the rims leave on the skin.
pub(super) struct GlassesLight {
    contact: Node,
}

impl GlassesLight {
    pub(super) fn set_light(&self, svg: &mut Svg, light: &Light) {
        let lift = light.power * light.contact * (1.0 - light.fill * 0.5);
        svg.set(self.contact, "opacity", 0.06 + lift * 0.45);
        svg.set(
            self.contact,
            "transform",
            format_args!(
                "translate({} {})",
                -light.direction * 9.0 * light.power,
                1.35 + light.elevation * 10.0 * light.power
            ),
        );
    }
}

/// Spectacles move with the head, behind the fringe and in front of the eyes.
pub(super) fn add_glasses(
    svg: &mut Svg,
    hair: Node,
    surface: Node,
    person: &Person,
    anchors: [[f64; 2]; 2],
    eye_width: f64,
) -> Option<GlassesLight> {
    let shape = person.glasses?;
    let (radius, ry, stroke, ink) = person.spectacle_fit()?;
    let name = match shape {
        Glasses::Round => "round",
        Glasses::Square => "square",
        Glasses::Oval => "oval",
    };
    let frame = svg.layer("g", "glasses", &[("data-shape", &name)]);
    let [[lx, ly], [rx, ry_anchor]] = anchors;
    let bridge_y = (ly + ry_anchor) / 2.0 - 15.0;
    let d = format!(
        "M{} {} Q{} {bridge_y} {} {} M{} {} L{} {} M{} {} L{} {}",
        lx + radius - 1.0,
        ly - 3.0,
        (lx + rx) / 2.0,
        rx - radius + 1.0,
        ry_anchor - 3.0,
        lx - radius,
        ly - 6.0,
        lx - radius - 31.0,
        ly - 12.0,
        rx + radius,
        ry_anchor - 6.0,
        rx + radius + 31.0,
        ry_anchor - 12.0
    );
    svg.add(
        frame,
        "path",
        &[
            ("stroke", &ink),
            ("stroke-width", &stroke),
            ("fill", &"none"),
            ("stroke-linecap", &"round"),
            ("d", &d),
        ],
    );
    let mut glints = Vec::new();
    for [x, y] in anchors {
        let lens = svg.add(
            frame,
            if shape == Glasses::Square {
                "rect"
            } else {
                "ellipse"
            },
            &[
                ("stroke", &ink),
                ("stroke-width", &stroke),
                ("fill", &"#c2e2eb"),
                ("stroke-linecap", &"round"),
                ("fill-opacity", &0.11),
            ],
        );
        if shape == Glasses::Square {
            svg.set_all(
                lens,
                &[
                    ("x", &(x - radius)),
                    ("y", &(y + 2.0 - ry)),
                    ("width", &(radius * 2.0)),
                    ("height", &(ry * 2.0)),
                    ("rx", &14),
                ],
            );
        } else {
            svg.set_all(
                lens,
                &[("cx", &x), ("cy", &(y + 2.0)), ("rx", &radius), ("ry", &ry)],
            );
        }
        let d = format!(
            "M{} {} l10 -9 M{} {} l15 -13",
            x - 30.0 * eye_width,
            y - 10.0,
            x - 27.0 * eye_width,
            y - 5.0
        );
        glints.push(svg.add(
            frame,
            "path",
            &[
                ("d", &d),
                ("fill", &"none"),
                ("stroke", &"#fff8ef"),
                ("stroke-width", &3),
                ("opacity", &0.65),
            ],
        ));
    }
    // A small warm edge under the rims makes them sit on the skin without becoming a second outline.
    let contact = svg.copy_deep(frame);
    svg.set(contact, "data-layer", "glasses-shadow");
    for node in svg.descendants(contact) {
        if svg.get(node, "opacity").is_some() {
            svg.remove(node);
        }
    }
    svg.set(contact, "transform", "translate(0 1.35)");
    svg.set(contact, "opacity", ".13");
    svg.set(contact, "pointer-events", "none");
    for line in svg.descendants(contact) {
        let width: f64 = svg
            .get(line, "stroke-width")
            .and_then(|w| w.parse().ok())
            .unwrap_or(0.0);
        svg.set(line, "stroke", "#302522");
        svg.set(line, "stroke-width", width + 2.4);
        if svg.get(line, "fill") != Some("none") {
            svg.set(line, "fill", "#493c37");
        }
    }
    svg.append(surface, &[contact]);
    svg.before(hair, &[frame]);
    Some(GlassesLight { contact })
}
