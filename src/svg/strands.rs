//! Fine hair strands painted over the hair mass and clipped to its silhouette.
use super::dom::{Node, Svg};
use super::style::Style;
use crate::character::{random_source, Cut, Person};
use std::fmt::Write;

struct Overlay {
    group: Node,
    ramp: Node,
    stops: [Node; 4],
    back: bool,
    /// -1 when the hair layer is mirrored, so that the shine keeps facing the lamp.
    mirror: f64,
}

pub(super) struct Strands {
    overlays: Vec<Overlay>,
    highlights: Option<Node>,
    kind: Cut,
}

/// A white mask of the painted hair mass; `None` when the layer holds no path.
fn silhouette(
    svg: &mut Svg,
    root: Node,
    defs: Node,
    id: &str,
    person: &Person,
    back: bool,
) -> Option<()> {
    // The first path is the painted mass; later ones are carved highlights and must not enlarge the clip.
    let base = svg.first(root, "path")?;
    // Multi-path cuts hold opposite windings: paint their union into a mask so no lock cancels the rest.
    let mask = svg.create(
        "mask",
        &[
            ("id", &id),
            ("maskUnits", &"userSpaceOnUse"),
            ("x", &-30),
            ("y", &0),
            ("width", &500),
            ("height", &680),
        ],
    );
    let mut shapes = vec![base];
    let custom = person.custom_cut().is_some();
    if !custom {
        shapes.extend(svg.all(root, "path").into_iter().filter(|&path| {
            path != base
                && !svg.within(path, |svg, n| {
                    matches!(svg.tag(n), "defs" | "clipPath")
                        || svg.is_layer(n, "hair-light")
                        || svg.is_layer(n, "hair-detail")
                })
        }));
    }
    // Custom back hair can be a mass plus a bun: take its filled outlined shapes too.
    if custom && back {
        shapes.extend(svg.all(root, "path").into_iter().filter(|&path| {
            path != base
                && svg.get(path, "stroke").is_some_and(|s| s != "none")
                && svg.get(path, "fill") != Some("none")
        }));
    }
    for shape in shapes {
        let mut chain = Vec::new();
        let mut at = svg.parent(shape);
        while let Some(node) = at.filter(|n| *n != root) {
            chain.insert(0, node);
            at = svg.parent(node);
        }
        chain.push(shape);
        let transforms: Vec<&str> = chain
            .iter()
            .filter_map(|&node| svg.get(node, "transform"))
            .filter(|t| !t.is_empty())
            .collect();
        let transform = transforms.join(" ");
        let d = svg.text(shape, "d");
        let path = svg.add(mask, "path", &[("d", &d), ("fill", &"#fff")]);
        if !transform.is_empty() {
            svg.set(path, "transform", transform);
        }
        for name in ["fill-rule", "clip-rule"] {
            if let Some(rule) = svg.get(shape, name).map(str::to_owned) {
                svg.set(path, name, rule);
            }
        }
    }
    svg.append(defs, &[mask]);
    Some(())
}

/// Cubics through the locks of the hair behind the head or in front of it.
fn guides(kind: Cut, back: bool, random: &mut impl FnMut() -> f64) -> Vec<[f64; 8]> {
    if back {
        return match kind {
            Cut::Ponytail => vec![
                [300., 192., 370., 200., 290., 410., 402., 515.],
                [292., 199., 324., 290., 260., 458., 374., 516.],
            ],
            Cut::Bun => vec![
                [180., 112., 142., 36., 309., 28., 318., 114.],
                [193., 106., 180., 59., 290., 56., 306., 117.],
            ],
            _ => vec![
                [91., 184., 9., 333., 100., 372., 45., 559.],
                [291., 166., 425., 270., 271., 469., 385., 611.],
                [111., 196., 31., 353., 155., 432., 62., 534.],
                [278., 223., 352., 368., 243., 493., 348., 561.],
            ],
        };
    }
    match kind {
        Cut::Curls => curls(random),
        Cut::Bob => vec![
            [116., 91., 63., 92., 12., 270., 77., 432.],
            [115., 108., 58., 150., 34., 297., 87., 401.],
            [116., 94., 105., 182., 88., 232., 57., 295.],
            [109., 115., 98., 233., 196., 280., 309., 212.],
            [106., 120., 128., 231., 256., 261., 321., 185.],
            [112., 104., 161., 188., 253., 228., 330., 191.],
            [113., 101., 166., 141., 279., 182., 334., 220.],
            [110., 91., 229., 75., 379., 190., 333., 418.],
            [118., 82., 284., 15., 407., 245., 338., 419.],
            [129., 71., 235., 25., 364., 151., 341., 326.],
            [121., 96., 208., 93., 298., 130., 332., 200.],
        ],
        Cut::Crop => vec![
            [57., 205., 97., 62., 293., 85., 344., 202.],
            [73., 208., 158., 96., 270., 133., 333., 208.],
            [62., 217., 155., 130., 263., 178., 319., 226.],
            [118., 126., 180., 92., 293., 97., 316., 156.],
        ],
        Cut::SidePart | Cut::Pixie => vec![
            [251., 108., 159., 57., 79., 147., 42., 225.],
            [242., 113., 179., 93., 136., 188., 65., 191.],
            [249., 124., 201., 125., 179., 219., 75., 225.],
            [246., 122., 232., 193., 210., 210., 157., 228.],
            [244., 105., 303., 85., 358., 146., 340., 270.],
            [249., 117., 302., 135., 305., 201., 348., 237.],
        ],
        Cut::Bun => vec![
            [67., 253., 71., 134., 206., 173., 252., 84.],
            [55., 204., 86., 109., 159., 147., 201., 83.],
            [230., 96., 237., 126., 290., 162., 352., 234.],
            [245., 88., 330., 131., 344., 200., 355., 264.],
        ],
        _ => {
            let part = if kind == Cut::Waves { 156. } else { 201. };
            [
                [104., 57., 70., 2., 270., 78., 434.],
                [109., 109., 115., 23., 274., 76., 399.],
                [117., 139., 205., 37., 220., 82., 323.],
                [108., 261., 8., 407., 219., 333., 423.],
                [109., 262., 68., 335., 220., 350., 393.],
                [123., 238., 167., 245., 273., 356., 301.],
                [129., 212., 221., 294., 299., 342., 385.],
                [96., 207., 67., 304., 58., 367., 211.],
                [99., 194., 81., 285., 156., 337., 241.],
                [94., 153., 155., 261., 218., 316., 258.],
            ]
            .map(|[a, b, c, d, e, f, g]: [f64; 7]| [part, a, b, c, d, e, f, g])
            .to_vec()
        }
    }
}

fn curls(random: &mut impl FnMut() -> f64) -> Vec<[f64; 8]> {
    let mut arcs = Vec::new();
    for row in 0..4 {
        for col in 0..6 {
            let x = 41.0 + f64::from(col) * 58.0 + f64::from(row % 2) * 19.0 + random() * 15.0;
            let y = 80.0
                + f64::from(row) * 46.0
                + (f64::from(col) - 2.5).abs() * 12.0
                + random() * 14.0;
            let theta: f64 = (random() - 0.5) * 2.8;
            let r = 22.0 + random() * 19.0;
            let arc = |points: [[f64; 2]; 4]| {
                let mut curve = [0.0; 8];
                for (i, [a, b]) in points.into_iter().enumerate() {
                    curve[i * 2] = x + r * (a * theta.cos() - b * theta.sin());
                    curve[i * 2 + 1] = y + r * (a * theta.sin() + b * theta.cos());
                }
                curve
            };
            arcs.push(arc([
                [-0.83, 0.4],
                [-0.92, -0.88],
                [0.38, -1.22],
                [0.95, -0.13],
            ]));
            if random() > 0.48 {
                arcs.push(arc([
                    [0.81, -0.24],
                    [0.73, 0.59],
                    [-0.12, 0.91],
                    [-0.54, 0.32],
                ]));
            }
        }
    }
    arcs
}

fn px(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// Path data of the light, dark and wide locks.
fn flow_paths(kind: Cut, back: bool, random: &mut impl FnMut() -> f64) -> [String; 3] {
    let mut paths: [String; 3] = Default::default();
    if kind == Cut::Buzz {
        for i in 0..620 {
            let x = 52.0 + random() * 299.0;
            let y = 94.0 + random() * 203.0;
            let _ = write!(
                paths[i % 2],
                "M{} {}l{} -4 1 4Z",
                px(x),
                px(y),
                px((200.0 - x) * 0.022)
            );
        }
        return paths;
    }
    let curl = kind == Cut::Curls;
    for curve in guides(kind, back, random) {
        let count = if curl { 8 } else { 15 };
        for i in 0..count {
            let band = if i == 0 { 2 } else { i % 2 };
            let offset = (random() - 0.5) * if curl { 25.0 } else { 39.0 };
            let width = if band == 2 {
                9.0 + random() * 12.0
            } else {
                0.8 + random() * 2.6
            };
            let mut points: [[String; 2]; 4] = Default::default();
            for (k, pair) in points.iter_mut().enumerate() {
                let j = k * 2;
                let prev = j.saturating_sub(2);
                let next = (j + 2).min(6);
                let dx = curve[next] - curve[prev];
                let dy = curve[next + 1] - curve[prev + 1];
                let length = dx.hypot(dy);
                let length = if length == 0.0 { 1.0 } else { length };
                let d = offset + random() * 5.0;
                let x = curve[j] - dy * d / length;
                let y = curve[j + 1] + dx * d / length;
                *pair = [0.0, width]
                    .map(|w| format!("{} {}", px(x - dy * w / length), px(y + dx * w / length)));
            }
            let [a, b, c, d] = points;
            let _ = write!(
                paths[band],
                "M{}C{} {} {}C{} {} {}Z",
                a[0], b[0], c[0], d[0], c[1], b[1], a[0]
            );
        }
    }
    paths
}

impl Strands {
    pub fn new(
        svg: &mut Svg,
        hair: Node,
        hair_back: Node,
        defs: Node,
        person: &Person,
        id: &str,
    ) -> Self {
        let mut stream = random_source(&format!("strands/{}", person.identity.phase));
        let mut random = move || stream.next();
        let kind = person.cut;
        let mut overlays = Vec::new();
        for (root, back) in [(hair, false), (hair_back, true)] {
            let name = if back { "back" } else { "front" };
            let mask = format!("{id}-strands-{name}");
            if silhouette(svg, root, defs, &mask, person, back).is_none() {
                continue;
            }
            let group = svg.layer(
                "g",
                &format!("hair-strands-{name}"),
                &[
                    ("mask", &format!("url(#{mask})")),
                    ("pointer-events", &"none"),
                ],
            );
            let ramp_id = format!("{id}-shine-{name}");
            let ramp = svg.add(
                defs,
                "linearGradient",
                &[("id", &ramp_id), ("gradientUnits", &"userSpaceOnUse")],
            );
            let stops =
                [0.0, 0.38, 0.59, 1.0].map(|offset| svg.add(ramp, "stop", &[("offset", &offset)]));
            let [light, dark, wide] = flow_paths(kind, back, &mut random);
            let shine = format!("url(#{ramp_id})");
            // Draw inside the cut's transform so hats compress the fibers with the hair.
            let transform = person
                .custom_cut()
                .and_then(|_| svg.first_child(root))
                .and_then(|first| svg.get(first, "transform"))
                .filter(|t| !t.is_empty())
                .map(str::to_owned);
            let dark_opacity = if kind == Cut::Curls { 0.26 } else { 0.36 };
            for (d, fill, opacity) in [
                (wide, shine.as_str(), 0.28),
                (dark, "#110912", dark_opacity),
                (light, shine.as_str(), 0.76),
            ] {
                let lock = svg.add(
                    group,
                    "path",
                    &[
                        ("d", &d),
                        ("fill", &fill),
                        ("opacity", &opacity),
                        ("stroke", &"none"),
                    ],
                );
                if let Some(transform) = &transform {
                    svg.set(lock, "transform", transform);
                }
            }
            svg.append(root, &[group]);
            let mirrored = svg
                .get(root, "transform")
                .is_some_and(|t| t.contains("scale(-1"));
            overlays.push(Overlay {
                group,
                ramp,
                stops,
                back,
                mirror: if mirrored { -1.0 } else { 1.0 },
            });
        }
        let highlights = svg.descendants(hair).into_iter().find(|&node| {
            svg.is_layer(node, "hair-highlights") || svg.is_layer(node, "hair-detail")
        });
        Self {
            overlays,
            highlights,
            kind,
        }
    }

    pub fn set_style(&self, svg: &mut Svg, style: &Style) {
        let light = &style.light;
        let strength = style.strands * light.power;
        for overlay in &self.overlays {
            let share = if overlay.back { 0.72 } else { 1.0 };
            svg.set(overlay.group, "opacity", strength * share);
            let x = light.direction * overlay.mirror;
            let y = if overlay.back { 329.0 } else { 175.0 };
            svg.set(overlay.ramp, "x1", 200.0 + x * 160.0);
            svg.set(overlay.ramp, "y1", y - 120.0 - light.elevation * 40.0);
            svg.set(overlay.ramp, "x2", 200.0 - x * 160.0);
            svg.set(overlay.ramp, "y2", y + 180.0 - light.elevation * 60.0);
            let color = if light.warmth < 0.0 {
                "#dce4ff"
            } else {
                "#ffdfb6"
            };
            let opacity = [0.065, 0.235 + light.sheen * 0.32, 0.115, 0.035];
            for (&stop, opacity) in overlay.stops.iter().zip(opacity) {
                svg.set(stop, "stop-color", color);
                svg.set(stop, "stop-opacity", opacity);
            }
        }
        if let Some(highlights) = self.highlights {
            let cover = if self.kind == Cut::Buzz { 0.28 } else { 1.0 };
            svg.set(
                highlights,
                "opacity",
                style.hair_detail * (1.0 - strength * cover),
            );
        }
    }
}
