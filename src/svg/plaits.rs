//! Plaited hair: overlapping turns along a line, drawn one by one so that each keeps its outline.
use super::dom::{Node, Svg};
use crate::character::{Cut, Person};

const INK: &str = "#302324";

/// A line for a plait: a cubic, its width at the root and at the tip, and the number of turns.
struct Plait {
    line: [[f64; 2]; 4],
    width: [f64; 2],
    turns: usize,
}

fn along(line: &[[f64; 2]; 4], t: f64) -> [f64; 2] {
    let s = 1.0 - t;
    let weight = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
    std::array::from_fn(|k| line.iter().zip(weight).map(|(p, w)| p[k] * w).sum())
}

/// Turns lean in from the left and the right by turns; the later one lies on the earlier.
fn plait(svg: &mut Svg, group: Node, person: &Person, plait: &Plait) {
    let n = plait.turns as f64;
    for i in 0..plait.turns {
        let t = i as f64 / n;
        let [x, y] = along(&plait.line, t);
        let [bx, by] = along(&plait.line, (t + 1.7 / n).min(1.0));
        let length = (bx - x).hypot(by - y).max(1.0);
        let (dx, dy) = ((bx - x) / length, (by - y) / length);
        let width = plait.width[0] + (plait.width[1] - plait.width[0]) * t;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        // `a` goes along the plait and `b` across it.
        let at = |a: f64, b: f64| {
            let b = b * side * width;
            format!(
                "{:.1} {:.1}",
                x + dx * a * length - dy * b,
                y + dy * a * length + dx * b
            )
        };
        let turn = format!(
            "M{} C{} {} {} C{} {} {}Z",
            at(-0.10, -0.35),
            at(-0.05, 0.75),
            at(0.35, 1.15),
            at(0.72, 0.72),
            at(1.02, 0.35),
            at(0.95, -0.35),
            at(0.72, -0.62)
        );
        svg.add(
            group,
            "path",
            &[
                ("d", &turn),
                ("fill", &person.hair_color),
                ("stroke", &INK),
                ("stroke-width", &5),
                ("stroke-linejoin", &"round"),
            ],
        );
        // The seam between the turns, which a style without outlines keeps.
        svg.add(
            group,
            "path",
            &[
                ("d", &turn),
                ("fill", &"none"),
                ("stroke", &INK),
                ("stroke-width", &6),
                ("stroke-linejoin", &"round"),
            ],
        );
        let shine = format!(
            "M{} C{} {} {} C{} {} {}Z",
            at(0.08, 0.30),
            at(0.15, 0.75),
            at(0.38, 0.85),
            at(0.58, 0.55),
            at(0.45, 0.60),
            at(0.25, 0.45),
            at(0.08, 0.30)
        );
        svg.add(
            group,
            "path",
            &[("d", &shine), ("fill", &"#ffdfae"), ("opacity", &0.34)],
        );
    }
}

/// The tuft under the band at the end.
fn tuft(svg: &mut Svg, group: Node, person: &Person, line: &[[f64; 2]; 4]) {
    let [x, y] = along(line, 1.0);
    let tip = format!(
        "M{} {} Q{} {} {} {} Q{} {} {} {}Z",
        x - 15.0,
        y,
        x - 31.0,
        y + 26.0,
        x + 2.0,
        y + 48.0,
        x + 33.0,
        y + 24.0,
        x + 15.0,
        y
    );
    let band = format!("M{} {} h34 v14 h-34Z", x - 17.0, y - 7.0);
    let accent = person.accent.to_string();
    for (d, fill) in [(tip, person.hair_color.to_string()), (band, accent)] {
        svg.add(
            group,
            "path",
            &[
                ("d", &d),
                ("fill", &fill),
                ("stroke", &INK),
                ("stroke-width", &5),
                ("stroke-linejoin", &"round"),
            ],
        );
    }
}

/// The plait laid level round the head like a wreath, the same height on both sides.
pub(super) fn draw_wreath(svg: &mut Svg, group: Node, person: &Person) {
    let line = [[42.0, 242.0], [70.0, 112.0], [330.0, 112.0], [358.0, 242.0]];
    let turns = 9;
    for i in 0..turns {
        let t = (f64::from(i) + 0.5) / f64::from(turns);
        let [x, y] = along(&line, t);
        let [bx, by] = along(&line, t + 0.01);
        let lean = if i % 2 == 0 { 30.0 } else { -30.0 };
        let angle = (by - y).atan2(bx - x).to_degrees() + lean;
        let turn = format!("M{} {y} a26 23 0 1 0 52 0 a26 23 0 1 0 -52 0 Z", x - 26.0);
        let node = svg.add(
            group,
            "path",
            &[
                ("d", &turn),
                ("transform", &format!("rotate({angle:.1} {x:.1} {y:.1})")),
                ("fill", &person.hair_color),
            ],
        );
        // The seam between the turns, which a style without outlines keeps.
        let seam = svg.copy(node);
        svg.set_all(
            seam,
            &[("fill", &"none"), ("stroke", &INK), ("stroke-width", &6)],
        );
        let shine = format!("M{} {} q14 -9 28 0", x - 14.0, y - 4.0);
        let light = svg.add(
            group,
            "path",
            &[
                ("d", &shine),
                ("fill", &"none"),
                ("stroke", &"#ffdfae"),
                ("stroke-width", &7),
                ("opacity", &0.45),
            ],
        );
        svg.before(light, &[seam]);
    }
}

/// Hair that lies before the shoulders, in portrait units, for the cuts that have it.
pub(super) fn draw_fall(svg: &mut Svg, fall: Node, person: &Person) {
    // The parting is on the left of the picture when `part_side` is 1; a single plait lies on the other side.
    let place = |side: f64| Plait {
        line: [
            [200.0 + side * 104.0, 372.0],
            [200.0 + side * 168.0, 452.0],
            [200.0 + side * 152.0, 540.0],
            [200.0 + side * 116.0, 628.0],
        ],
        width: [47.0, 32.0],
        turns: 6,
    };
    let sides: &[f64] = match person.cut {
        Cut::Braid => &[person.part_side],
        Cut::TwinBraids => &[-1.0, 1.0],
        _ => &[],
    };
    let group = svg.layer("g", "plaits", &[]);
    svg.append(fall, &[group]);
    for &side in sides {
        let line = place(side);
        plait(svg, group, person, &line);
        tuft(svg, group, person, &line.line);
    }
}

/// Take the plaits out of the picture and leave what else lies before the shoulders.
pub(super) fn hide_plaits(svg: &mut Svg, fall: Node) {
    if let Some(group) = svg.find(fall, "plaits") {
        svg.set(group, "display", "none");
    }
}

/// The plaited end of a beard.
pub(super) fn draw_beard_plait(svg: &mut Svg, group: Node, person: &Person) {
    let end = Plait {
        line: [
            [200.0, 506.0],
            [200.0, 540.0],
            [200.0, 572.0],
            [200.0, 604.0],
        ],
        width: [50.0, 36.0],
        turns: 4,
    };
    plait(svg, group, person, &end);
    tuft(svg, group, person, &end.line);
}
