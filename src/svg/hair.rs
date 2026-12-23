//! Draws the cuts that have no base art; their shapes are in `cuts`.
use super::cuts::paths;
use super::dom::{Node, Svg};
use super::plaits::draw_wreath;
use crate::character::{Cut, Person};

fn lock(svg: &mut Svg, group: Node, d: &str, person: &Person) {
    svg.add(
        group,
        "path",
        &[
            ("d", &d),
            ("fill", &person.hair_color),
            ("stroke", &"#302324"),
            ("stroke-width", &5),
            ("stroke-linejoin", &"round"),
        ],
    );
}

/// Draw a custom cut in place of the base hair and give back its highlights.
pub(super) fn custom_hair(
    svg: &mut Svg,
    hair: Node,
    hair_back: Node,
    person: &Person,
    head_anchor: [f64; 2],
) -> Node {
    let cut = person.cut;
    let hat = person.hat.is_some();
    let shape = paths(cut, person.hair_phase);
    let scale = (120.0 + 30.0 * person.face.fatness) / 140.0;
    // The paths are authored around x=200 with the head pivot at y=440.
    let matrix = format!(
        "translate({} {}) scale({} 1) translate(-200 0)",
        head_anchor[0],
        head_anchor[1] - 440.0,
        person.part_side * scale
    );
    svg.unset(hair, "transform");
    svg.clear(hair);
    let front_group = svg.create("g", &[("transform", &matrix)]);
    let back_group = svg.create("g", &[("transform", &matrix)]);
    // A knot on the crown goes under a hat whole; a tail from there is pressed down with the front.
    if !shape.back.is_empty() && !(hat && cut == Cut::Bun) {
        lock(svg, back_group, &shape.back, person);
    }
    if cut == Cut::Bun && !hat {
        lock(
            svg,
            back_group,
            "M207 145 C156 128 165 47 247 48 Q343 46 319 144Z",
            person,
        );
    }
    if !svg.children(back_group).is_empty() {
        svg.append(hair_back, &[back_group]);
    }
    if hat {
        // Fold the crown under the hat, keeping the longer strands at the temples.
        let pressed = format!("{matrix} translate(0 68) scale(1 .74)");
        svg.set(front_group, "transform", &pressed);
        if matches!(cut, Cut::HighTail | Cut::HalfUp) {
            svg.set(back_group, "transform", &pressed);
        }
    }
    if !shape.front.is_empty() {
        lock(svg, front_group, &shape.front, person);
    }
    let highlights = svg.layer("g", "hair-highlights", &[]);
    svg.add(
        highlights,
        "path",
        &[
            ("d", &shape.locks),
            ("fill", &"#ffdfae"),
            ("opacity", &0.34),
        ],
    );
    svg.append(front_group, &[highlights]);
    if cut == Cut::Crown {
        draw_wreath(svg, front_group, person);
    }
    svg.append(hair, &[front_group]);
    highlights
}
