//! The base sheet a portrait starts from: head outline, eyebrows and base hair, placed for one person.
use super::art;
use super::dom::{Node, Svg};
use super::path::{bounds, Bounds};
use super::plaits::draw_fall;
use crate::character::{Cut, Head, Person};

/// The parts of the sheet in drawing order. Eyes, mouth, nose, ears, neck and shirt are empty groups for their modules.
pub(super) struct Base {
    /// What hangs behind the neck; there for every cut, empty for some.
    pub hair_back: Node,
    /// Hair that lies before the shoulders and behind the face.
    pub hair_fall: Node,
    pub neck: Node,
    pub shirt: Node,
    pub ears: [Node; 2],
    pub skin: Node,
    pub skin_shape: Node,
    pub eyes: [Node; 2],
    pub brows: [Node; 2],
    pub mouth: Node,
    pub nose: Node,
    pub hair: Node,
}

/// `scale(x y)` about the centre of a box, as faces.js writes it.
fn scale_centered(b: &Bounds, x: f64, y: f64) -> String {
    let [cx, cy] = b.center();
    format!(
        "scale({x} {y}) translate({} {})",
        cx * (1.0 - x) / x,
        cy * (1.0 - y) / y
    )
}

pub(super) fn draw_base(svg: &mut Svg, person: &Person, id: &str) -> Base {
    let root = svg.root();
    // Fatness widens the head, and every outline on it, about its centre.
    let widen = 0.8 + 0.2 * person.face.fatness;
    let thin = (widen + 1.0) / 2.0;

    let hair_back = svg.layer("g", "hair-back", &[]);
    // Match the outline behind the ears to the hairstyle.
    let behind = match person.cut {
        Cut::Ponytail => Some("M270 180 Q370 135 360 285 Q340 425 408 525 Q292 500 296 372 Z"),
        Cut::Bob => {
            Some("M68 240 Q45 350 57 479 Q200 501 343 479 Q355 350 332 240 Q200 80 68 240 Z")
        }
        _ => None,
    };
    if let Some(d) = behind {
        svg.add(
            hair_back,
            "path",
            &[
                ("d", &d),
                ("fill", &person.hair_color),
                ("stroke", &"#251c20"),
                ("stroke-width", &5),
            ],
        );
    }
    let neck = svg.layer("g", "neck", &[]);
    let shirt = svg.layer("g", "shirt", &[]);
    let ears = ["ear-left", "ear-right"].map(|name| svg.layer("g", name, &[]));

    let outline = match person.face.head {
        Head::Narrow => art::HEAD_NARROW,
        Head::Soft => art::HEAD_SOFT,
        Head::Tapered => art::HEAD_TAPERED,
        Head::Square => art::HEAD_SQUARE,
    };
    let skin = svg.layer("g", "skin", &[]);
    if let Some(b) = bounds([outline]) {
        svg.set(skin, "transform", scale_centered(&b, widen, 1.0));
    }
    let skin_shape = svg.add(
        skin,
        "path",
        &[
            ("d", &outline),
            ("fill", &person.skin),
            ("stroke", &"#000"),
            ("stroke-width", &(6.0 / thin)),
        ],
    );

    let eyes = [0, 1].map(|_| svg.create("g", &[]));
    let brows = [0, 1].map(|side| eyebrow(svg, person, side));
    let mouth = svg.create("g", &[]);
    let nose = svg.layer("g", "nose", &[]);
    let hair = base_hair(svg, person, id, widen, thin);
    svg.set(hair, "data-cut", person.cut.name());

    let hair_fall = svg.layer("g", "hair-fall", &[]);
    draw_fall(svg, hair_fall, person);
    svg.append(root, &[hair_back, neck, shirt, hair_fall]);
    svg.append(root, &ears);
    svg.append(root, &[skin]);
    svg.append(root, &eyes);
    svg.append(root, &brows);
    svg.append(root, &[mouth, nose, hair]);
    Base {
        hair_back,
        hair_fall,
        neck,
        shirt,
        ears,
        skin,
        skin_shape,
        eyes,
        brows,
        mouth,
        nose,
        hair,
    }
}

fn eyebrow(svg: &mut Svg, person: &Person, side: usize) -> Node {
    let brow = person.face.eyebrow;
    let shape = usize::from(brow.shape).min(art::EYEBROWS.len() - 1);
    let paths = art::EYEBROWS[shape];
    let placement = (shape == 3).then_some(art::EYEBROW_PLACEMENT);
    let node = svg.create("g", &[]);
    for d in paths {
        svg.add(
            node,
            "path",
            &[
                ("d", d),
                ("fill", &person.hair_color),
                ("stroke", &"#000"),
                ("stroke-width", &1),
            ],
        );
    }
    if let Some(b) = bounds(paths.iter().copied().chain(placement)) {
        let [cx, cy] = b.center();
        let x = [140.0, 260.0][side];
        let angle = if side == 0 { brow.angle } else { -brow.angle };
        let mut transform = format!(
            "translate({} {}) rotate({angle} {cx} {cy})",
            x - cx,
            270.0 - cy
        );
        if side == 1 {
            transform.push(' ');
            transform.push_str(&scale_centered(&b, -1.0, 1.0));
        }
        svg.set(node, "transform", transform);
    }
    node
}

fn base_hair(svg: &mut Svg, person: &Person, id: &str, widen: f64, thin: f64) -> Node {
    let node = svg.layer("g", "hair-front", &[]);
    let cut = person.base_cut();
    let paths = match cut {
        Cut::Buzz => art::HAIR_BUZZ,
        Cut::Bob => art::HAIR_BOB,
        Cut::Ponytail => art::HAIR_PONYTAIL,
        _ => art::HAIR_CROP,
    };
    if cut == Cut::Buzz {
        // A cropped head darkens the scalp and has no outline of its own.
        let defs = svg.add(node, "defs", &[]);
        let fade = svg.add(
            defs,
            "linearGradient",
            &[
                ("id", &format!("{id}-fade")),
                ("gradientUnits", &"userSpaceOnUse"),
                ("x1", &200),
                ("y1", &100),
                ("x2", &200),
                ("y2", &310),
            ],
        );
        for (offset, opacity) in [(0, 0.25), (1, 0.0)] {
            svg.add(
                fade,
                "stop",
                &[
                    ("offset", &offset),
                    ("stop-color", &"#000"),
                    ("stop-opacity", &opacity),
                ],
            );
        }
    }
    for d in paths {
        let path = svg.add(node, "path", &[("d", d)]);
        if cut == Cut::Buzz {
            svg.set(path, "fill", format_args!("url(#{id}-fade)"));
        } else {
            svg.set(path, "fill", person.hair_color);
            svg.set(path, "stroke", "#000");
            svg.set(path, "stroke-width", 4.0 / thin);
        }
    }
    if let Some(b) = bounds(paths.iter().copied()) {
        svg.set(
            node,
            "transform",
            format_args!(
                "{} {}",
                scale_centered(&b, -1.0, 1.0),
                scale_centered(&b, widen, 1.0)
            ),
        );
    }
    node
}
