//! What life has left on the face: a scar and a bruise on the skin, a bandage over the hair.
use super::art;
use super::dom::{Node, Svg};
use super::path::bounds;
use crate::character::{Cut, Head, Healing, HurtPart, Person};

/// The scar and the bruise, on the skin and cut to its outline.
pub(super) fn draw_skin_marks(svg: &mut Svg, surface: Node, person: &Person) {
    let eye = person.identity.eye_y;
    let marks = &person.marks;
    if marks.bruise > 0.0 {
        // On the other cheek than the scar, so that both show.
        let x = 200.0 + person.part_side * 72.0;
        let y = 361.0 + eye * 0.6;
        let strength = marks.bruise.min(1.0);
        for (rx, ry, fill, opacity) in
            [(34.0, 22.0, "#74466a", 0.62), (21.0, 13.0, "#5a2b45", 0.72)]
        {
            let d = format!(
                "M{} {y} a{rx} {ry} 0 1 0 {} 0 a{rx} {ry} 0 1 0 {} 0 Z",
                x - rx,
                2.0 * rx,
                -2.0 * rx
            );
            let patch = svg.add(surface, "path", &[("d", &d), ("fill", &fill)]);
            svg.set(patch, "data-layer", "bruise");
            svg.opacity(patch, opacity * (0.45 + 0.55 * strength));
        }
    }
    if marks.scar > 0.0 {
        let strength = marks.scar.min(1.0);
        let x = 200.0 - person.part_side * 74.0;
        let y = 385.0 + eye * 0.5;
        // From high on the cheek down and towards the mouth.
        let half = 26.0 + 34.0 * strength;
        let lean = person.part_side * half * 0.35;
        let pale = person.skin.mix([255.0, 240.0, 232.0], 0.62);
        let rim = person.skin.mix([105.0, 40.0, 40.0], 0.4);
        // One pale line, and a darker edge along the side towards the nose.
        let edge = 200.0 - x;
        let side = edge.signum() * 13.0;
        for (name, dx, width, fill) in [("scar-edge", side, 14.0, rim), ("scar", 0.0, 21.0, pale)] {
            let d = format!(
                "M{} {} Q{} {y} {} {} Q{} {y} {} {} Z",
                x - lean + dx,
                y - half,
                x + width + dx,
                x + lean + dx,
                y + half,
                x - width + dx,
                x - lean + dx,
                y - half
            );
            let node = svg.add(surface, "path", &[("d", &d), ("fill", &fill)]);
            svg.set(node, "data-layer", name);
            svg.opacity(node, 0.45 + 0.55 * strength);
        }
    }
}

/// Half the width of the head and its hair at the forehead.
pub(super) fn half_width(person: &Person) -> f64 {
    let outline = match person.face.head {
        Head::Narrow => art::HEAD_NARROW,
        Head::Soft => art::HEAD_SOFT,
        Head::Tapered => art::HEAD_TAPERED,
        Head::Square => art::HEAD_SQUARE,
    };
    let widen = 0.8 + 0.2 * person.face.fatness;
    let head: f64 = bounds([outline]).map_or(130.0, |b| b.width * 0.5);
    let hair = match person.base_cut() {
        Cut::Bob => 140.0,
        Cut::Buzz => 0.0,
        _ => head + 4.0,
    };
    head.max(hair) * widen - 2.0
}

/// A linen band round the forehead. It is drawn before the hat, which covers it.
pub(super) fn draw_bandage(svg: &mut Svg, head: Node, person: &Person) {
    // A dressed brow is this band, so that the two never double.
    let dressed = person.marks.hurts.iter().find(|hurt| {
        hurt.depth > 0.0 && hurt.part == HurtPart::Brow && hurt.healing == Healing::Dressed
    });
    if person.marks.bandage <= 0.0 && dressed.is_none() {
        return;
    }
    let half = half_width(person);
    let (l, r) = (200.0 - half, 200.0 + half);
    let node = svg.layer("g", "bandage", &[]);
    svg.append(head, &[node]);
    let band = format!(
        "M{l} 215 Q200 180 {r} 215 L{} 260 Q200 225 {} 260 Z",
        r - 1.0,
        l + 1.0
    );
    // A short tail of the knot hangs beside the head, on the side away from the parting.
    let out = dressed.map_or(person.part_side, |hurt| hurt.side.signum());
    let x = 200.0 + out * (half - 10.0);
    let tails = format!(
        "M{x} 224 l{} 14 l{} 62 l{} 4 l{} -48 Z",
        out * 34.0,
        out * 2.0,
        -out * 28.0,
        -out * 8.0
    );
    for (d, fill) in [(tails, "#d9ceb6"), (band, "#eee6d2")] {
        svg.add(
            node,
            "path",
            &[
                ("d", &d),
                ("fill", &fill),
                ("stroke", &"#4a3830"),
                ("stroke-width", &5),
                ("stroke-linejoin", &"round"),
            ],
        );
    }
    // The two edges and a fold, which a style without outlines keeps.
    let folds = [
        (215.0, 180.0, "#8d7a62"),
        (230.0, 204.0, "#b4a48a"),
        (260.0, 225.0, "#8d7a62"),
    ];
    for (side_y, middle_y, stroke) in folds {
        let d = format!("M{} {side_y} Q200 {middle_y} {} {side_y}", l + 3.0, r - 3.0);
        svg.add(
            node,
            "path",
            &[
                ("d", &d),
                ("fill", &"none"),
                ("stroke", &stroke),
                ("stroke-width", &5),
                ("stroke-linecap", &"round"),
            ],
        );
    }
}
