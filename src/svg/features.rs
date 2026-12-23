//! Nose and ears, in coordinates local to the centre of the frontal portrait.
use super::dom::{Node, Svg};
use crate::character::{Cut, Person};

#[derive(Clone, Copy)]
enum Paint {
    Shade(f64),
    Light,
    Line(f64),
}

fn paint(svg: &mut Svg, node: Node, look: Paint) {
    match look {
        Paint::Shade(opacity) => {
            svg.set(node, "fill", "#5b302c");
            svg.set(node, "opacity", opacity);
        }
        Paint::Light => {
            svg.set(node, "fill", "#fff1ce");
            svg.set(node, "opacity", 0.32);
        }
        Paint::Line(opacity) => {
            svg.set(node, "fill", "none");
            svg.set(node, "stroke", "#58352d");
            svg.set(node, "stroke-width", 3);
            svg.set(node, "stroke-linecap", "round");
            svg.set(node, "opacity", opacity);
        }
    }
}

fn part(svg: &mut Svg, parent: Node, name: Option<&str>, d: &str, look: Paint) {
    let node = svg.add(parent, "path", &[("d", &d)]);
    paint(svg, node, look);
    if let Some(name) = name {
        svg.set(node, "data-layer", name);
    }
}

fn filled(svg: &mut Svg, parent: Node, name: &str, d: &str, fill: &str) {
    let node = svg.add(parent, "path", &[("d", &d), ("fill", &fill)]);
    svg.set(node, "data-layer", name);
}

fn draw_nose(svg: &mut Svg, nose: Node, person: &Person) {
    let a = &person.anatomy;
    let bridge_shape = super::shape::clamped(person.face.shape).bridge;
    let width = (if a.wide { 1.17 } else { 0.96 }) * (0.42 + 0.65 * a.nose_size);
    let turn = if a.nose_flip { -1.0 } else { 1.0 };
    svg.clear(nose);
    svg.set(
        nose,
        "transform",
        format_args!(
            "translate(200 370) scale({} {})",
            turn * width,
            a.nose_length
        ),
    );
    // The planes of the bridge and tip, with short contours at the alae.
    let bridge = if a.wide {
        "M13 -53 C12 -29 18 -15 25 0 L13 10 Q16 -8 13 -16 Q8 -37 13 -53Z"
    } else {
        "M10 -58 C10 -29 17 -16 21 0 L10 8 Q15 -6 11 -18 Q5 -40 10 -58Z"
    };
    part(svg, nose, Some("bridge"), bridge, Paint::Shade(0.17));
    part(
        svg,
        nose,
        Some("bridge-glint"),
        "M-8 -47 Q-5 -23 -12 -3 Q-4 -9 -4 -28Z",
        Paint::Light,
    );
    part(
        svg,
        nose,
        None,
        "M-26 16 Q-20 23 -6 24 Q2 34 9 25 Q26 24 29 13 Q11 9 -26 16Z",
        Paint::Shade(0.17),
    );
    filled(
        svg,
        nose,
        "tip",
        "M-24 2 Q-15 0 -12 -4 Q1 -13 14 -3 Q18 1 24 2 Q33 10 24 18 Q15 18 6 22 Q0 26 -6 22 Q-15 18 -24 18 Q-33 10 -24 2Z",
        &person.skin.to_string(),
    );
    part(
        svg,
        nose,
        None,
        "M-24 14 Q-15 9 -7 14 Q1 19 9 13 Q18 8 26 13 Q23 19 13 19 Q5 20 2 24 Q-4 25 -9 20 Q-22 20 -24 14Z",
        Paint::Shade(0.27),
    );
    part(
        svg,
        nose,
        Some("tip-glint"),
        "M-13 2 Q-5 -7 6 -3 Q10 -1 9 1 Q1 0 -6 5 Q-12 6 -13 2Z",
        Paint::Light,
    );
    part(
        svg,
        nose,
        None,
        "M-23 2 Q-32 10 -25 16 M23 2 Q32 11 25 16",
        Paint::Line(0.62),
    );
    filled(
        svg,
        nose,
        "nostrils",
        "M-22 16 Q-16 9 -8 18 Q-9 20 -14 18 Q-20 18 -22 16 M22 16 Q16 9 8 18 Q9 20 14 18 Q20 18 22 16",
        "#492926",
    );
    part(svg, nose, None, "M-5 21 Q0 25 5 21", Paint::Line(0.67));
    if bridge_shape > 0.05 {
        // A hump high on the bridge and a tip that hangs.
        part(
            svg,
            nose,
            Some("nose-shape"),
            "M4 -66 Q10 -52 26 -36 Q36 -16 28 8 Q18 24 6 28 Q18 8 14 -10 Q10 -28 0 -48Z",
            Paint::Shade(0.32 * bridge_shape),
        );
        part(
            svg,
            nose,
            Some("nose-shape"),
            "M-22 16 Q0 58 22 16 Q0 30 -22 16Z",
            Paint::Shade(0.45 * bridge_shape),
        );
    } else if bridge_shape < -0.05 {
        // A turned-up tip shows its nostrils and catches the light.
        part(
            svg,
            nose,
            Some("nose-shape"),
            "M-30 14 Q-18 0 -6 14 Q-18 26 -30 14Z M30 14 Q18 0 6 14 Q18 26 30 14Z",
            Paint::Shade(-0.5 * bridge_shape),
        );
        part(
            svg,
            nose,
            Some("nose-shape"),
            "M-18 -10 Q0 -30 18 -10 Q0 4 -18 -10Z",
            Paint::Light,
        );
    }
}

pub(super) fn draw_features(svg: &mut Svg, nose: Node, ears: [Node; 2], person: &Person) {
    draw_nose(svg, nose, person);
    let face = &person.face;
    let out = super::shape::clamped(face.shape).ears;
    for (ear, side) in ears.into_iter().zip([-1.0, 1.0]) {
        svg.clear(ear);
        // A bob covers the ears.
        if person.base_cut() == Cut::Bob {
            continue;
        }
        let x = 200.0 + side * (120.0 + 30.0 * face.fatness - 6.0 + 13.0 * out);
        svg.set(
            ear,
            "transform",
            format_args!(
                "translate({x} 326) scale({side} 1) rotate({}) scale({})",
                11.0 * out,
                (0.85 + face.ear_size * 0.15) * (1.0 + 0.3 * out)
            ),
        );
        svg.add(
            ear,
            "path",
            &[
                (
                    "d",
                    &"M-16 -23 C5 -53 34 -49 30 -18 Q28 0 17 20 C15 39 5 51 -13 42Z",
                ),
                ("fill", &person.skin),
                ("stroke", &"#382622"),
                ("stroke-width", &4),
            ],
        );
        part(
            svg,
            ear,
            None,
            "M3 -21 Q23 -39 21 -12 Q13 -16 10 5 Q16 18 0 22Z",
            Paint::Shade(0.17),
        );
        part(
            svg,
            ear,
            None,
            "M6 -20 Q24 -35 20 -10 M11 -4 Q4 5 9 14",
            Paint::Line(0.5),
        );
    }
}
