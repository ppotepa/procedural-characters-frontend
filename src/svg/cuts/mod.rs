//! The shapes of the cuts that have no base art, by subject. The skull spans about x 57 to 343 with its crown
//! at y 100; the parting is left of the middle and the whole is mirrored with the person's own side.
mod long;
mod short;
mod thin;

use super::dom::{Node, Svg};
use crate::character::{Cut, Person};
use std::fmt::Write;

/// The outlines of one cut and the lines its strands follow.
#[derive(Default)]
pub(super) struct Paths {
    pub front: String,
    /// What shows behind the head and the neck.
    pub back: String,
    /// The lit locks on the front.
    pub locks: &'static str,
    pub guides: &'static [[f64; 8]],
    pub back_guides: &'static [[f64; 8]],
}

/// The base cuts never come here.
pub(super) fn paths(cut: Cut, phase: f64) -> Paths {
    match cut {
        Cut::Long
        | Cut::Waves
        | Cut::Ringlets
        | Cut::CentrePart
        | Cut::HalfUp
        | Cut::HighTail
        | Cut::Braid
        | Cut::TwinBraids
        | Cut::Crown
        | Cut::LowBun
        | Cut::Bun => long::paths(cut),
        Cut::Receding | Cut::Tonsure | Cut::Forelock | Cut::Shaved => thin::paths(cut),
        _ => short::paths(cut, phase),
    }
}

/// An edge of round bumps through `points`, outward to the left of the way walked.
fn bumps(path: &mut String, points: &[[f64; 2]], depth: f64) {
    for pair in points.windows(2) {
        let [[x, y], [u, v]] = [pair[0], pair[1]];
        let length = (u - x).hypot(v - y).max(1.0);
        let (nx, ny) = ((v - y) / length, (x - u) / length);
        let _ = write!(
            path,
            " Q{:.0} {:.0} {u:.0} {v:.0}",
            (x + u) * 0.5 + nx * depth * 2.0,
            (y + v) * 0.5 + ny * depth * 2.0
        );
    }
}

fn bumpy(points: &[[f64; 2]], depth: f64) -> String {
    let [x, y] = points[0];
    let mut path = format!("M{x} {y}");
    bumps(&mut path, points, depth);
    path.push('Z');
    path
}

/// The shade of shorn hair on the bare skin of the scalp, cut to the outline of the head.
pub(super) fn draw_scalp(svg: &mut Svg, surface: Node, person: &Person) {
    let (d, opacity) = match person.cut {
        Cut::Shaved => (thin::SCALP, 0.17),
        Cut::Tonsure | Cut::Forelock => (thin::SCALP, 0.12),
        Cut::Receding => (thin::SCALP, 0.1),
        Cut::Undercut => (short::SHORN_SIDES, 0.42),
        _ => return,
    };
    let node = svg.add(
        surface,
        "path",
        &[
            ("d", &d),
            ("fill", &person.hair_color),
            ("opacity", &opacity),
        ],
    );
    svg.set(node, "data-layer", "scalp-shade");
}
