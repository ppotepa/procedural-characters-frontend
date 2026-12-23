//! Wounds as they heal: what lies on the skin, the linen over it, and an arm in a sling.
use super::dom::{Node, Svg};
use super::marks::half_width;
use crate::character::{Color, Healing, Hurt, HurtKind, HurtPart, Person};

const LINEN: &str = "#eee6d2";
const FOLD: &str = "#8d7a62";

fn hurts(person: &Person) -> impl Iterator<Item = &Hurt> {
    person.marks.hurts.iter().filter(|hurt| hurt.depth > 0.0)
}

/// Where the middle of a hurt lies on the face.
fn place(person: &Person, hurt: &Hurt) -> [f64; 2] {
    let eye = 320.0 + person.identity.eye_y;
    let [out, y] = match hurt.part {
        HurtPart::Brow => [64.0, eye - 70.0],
        HurtPart::Cheek => [74.0, eye + 58.0],
        HurtPart::Jaw => [66.0, 446.0 + 0.5 * person.anatomy.face_length],
    };
    [200.0 + hurt.side.signum() * out, y]
}

/// A shape on the skin, pointed at both ends, along a direction; `torn` roughens its sides.
fn lens([x, y]: [f64; 2], [dx, dy]: [f64; 2], half: f64, width: f64, torn: bool) -> String {
    let long = dx.hypot(dy);
    let (ux, uy) = (dx / long, dy / long);
    let at = |along: f64, across: f64| {
        format!(
            "{:.1} {:.1}",
            x + ux * along * half - uy * across * width,
            y + uy * along * half + ux * across * width
        )
    };
    if torn {
        let points = [
            at(-1.0, 0.0),
            at(-0.6, 1.1),
            at(-0.25, 0.6),
            at(0.15, 1.3),
            at(0.55, 0.5),
            at(1.0, 0.1),
            at(0.45, -1.1),
            at(0.05, -0.6),
            at(-0.4, -1.2),
        ];
        format!("M{} Z", points.join(" L"))
    } else {
        format!(
            "M{} Q{} {} Q{} {} Z",
            at(-1.0, 0.0),
            at(0.0, 2.0),
            at(1.0, 0.0),
            at(0.0, -2.0),
            at(-1.0, 0.0)
        )
    }
}

fn patch(svg: &mut Svg, parent: Node, d: &str, color: Color, opacity: f64) {
    let node = svg.add(parent, "path", &[("d", &d), ("fill", &color)]);
    svg.set(node, "data-layer", "hurt");
    svg.opacity(node, opacity);
}

/// The bare wounds, cut to the outline of the face; beard, hat and dressing lie over them.
pub(super) fn draw_skin(svg: &mut Svg, surface: Node, person: &Person) {
    for hurt in hurts(person) {
        if hurt.healing == Healing::Dressed {
            continue;
        }
        let skin = person.skin;
        let depth = hurt.depth.min(1.0);
        let centre = place(person, hurt);
        let side = hurt.side.signum();
        let along = match hurt.part {
            HurtPart::Brow => [1.0, side * 0.25],
            HurtPart::Cheek => [-side * 0.45, 1.0],
            HurtPart::Jaw => [side, -0.6],
        };
        let gore = hurt.kind == HurtKind::Gore;
        let half = (28.0 + 30.0 * depth) * if gore { 1.15 } else { 1.0 };
        // A gore is two tears side by side.
        let tears: &[f64] = if gore { &[-15.0, 15.0] } else { &[0.0] };
        let beside = |shift: f64| {
            let long = f64::hypot(along[0], along[1]);
            [
                centre[0] - along[1] / long * shift,
                centre[1] + along[0] / long * shift,
            ]
        };
        if hurt.healing == Healing::Scar {
            let pale = skin.mix([255.0, 238.0, 232.0], 0.72);
            let rim = skin.mix([105.0, 40.0, 40.0], 0.45);
            for &shift in tears {
                let edge = lens(beside(shift), along, half * 1.15, 23.0, false);
                patch(svg, surface, &edge, rim, 0.8);
                let line = lens(beside(shift), along, half * 1.05, 15.0, false);
                patch(svg, surface, &line, pale, 1.0);
            }
            continue;
        }
        if hurt.kind == HurtKind::Bruise {
            let (colors, size) = match hurt.healing {
                Healing::Fading => ([[176.0, 168.0, 52.0], [112.0, 132.0, 60.0]], 0.9),
                Healing::Scab => ([[96.0, 54.0, 84.0], [70.0, 34.0, 50.0]], 0.85),
                _ => ([[92.0, 54.0, 130.0], [60.0, 30.0, 92.0]], 1.0),
            };
            let across = if hurt.part == HurtPart::Brow {
                20.0
            } else {
                26.0
            };
            for (color, scale) in colors.into_iter().zip([1.0, 0.6]) {
                let d = lens(
                    centre,
                    [1.0, 0.0],
                    (30.0 + 16.0 * depth) * size * scale,
                    across * scale * size,
                    false,
                );
                patch(svg, surface, &d, skin.mix(color, 0.66), 0.9);
            }
            if hurt.part == HurtPart::Brow && hurt.healing == Healing::Fresh {
                // The light on the top of a bump.
                let top = lens([centre[0], centre[1] - 8.0], [1.0, 0.0], 18.0, 5.0, false);
                patch(
                    svg,
                    surface,
                    &top,
                    skin.mix([255.0, 230.0, 220.0], 0.5),
                    0.7,
                );
            }
            continue;
        }
        let (dark, light, size) = match hurt.healing {
            Healing::Scab => (skin.mix([74.0, 28.0, 18.0], 0.88), None, 0.85),
            Healing::Fading => (skin.mix([206.0, 66.0, 96.0], 0.6), None, 1.05),
            _ => (
                skin.mix([108.0, 8.0, 18.0], 0.9),
                Some(skin.mix([222.0, 78.0, 74.0], 0.65)),
                1.0,
            ),
        };
        let faded = if hurt.healing == Healing::Fading {
            5.0
        } else {
            0.0
        };
        let width = faded + if gore { 12.0 } else { 10.0 } + 4.0 * depth;
        for &shift in tears {
            let torn = gore || hurt.healing == Healing::Scab;
            if let Some(light) = light {
                let edge = lens(beside(shift), along, half * 1.06, width * 1.7, torn);
                patch(svg, surface, &edge, light, 0.85);
            }
            let core = lens(beside(shift), along, half * size, width * size, torn);
            patch(svg, surface, &core, dark, 1.0);
        }
    }
}

fn linen(svg: &mut Svg, parent: Node, name: &str, d: &str, fill: &str) {
    let node = svg.add(
        parent,
        "path",
        &[
            ("d", &d),
            ("fill", &fill),
            ("stroke", &"#4a3830"),
            ("stroke-width", &5),
            ("stroke-linejoin", &"round"),
        ],
    );
    svg.set(node, "data-layer", name);
}

/// An edge that a style without outlines keeps.
fn fold(svg: &mut Svg, parent: Node, d: &str) {
    svg.add(
        parent,
        "path",
        &[
            ("d", &d),
            ("fill", &"none"),
            ("stroke", &FOLD),
            ("stroke-width", &5),
            ("stroke-linecap", &"round"),
        ],
    );
}

/// The linen over a hurt, above beard and hair and under a hat. The band round the brow is the bandage.
pub(super) fn draw_dressings(svg: &mut Svg, head: Node, person: &Person) {
    let dressed = hurts(person).filter(|hurt| hurt.healing == Healing::Dressed);
    let group = svg.layer("g", "dressings", &[]);
    svg.append(head, &[group]);
    for hurt in dressed {
        let side = hurt.side.signum();
        let [mut x, mut y] = place(person, hurt);
        match hurt.part {
            HurtPart::Brow => y = 216.0,
            HurtPart::Cheek => {
                for dy in [-24.0, 24.0] {
                    let strip = format!(
                        "M{} {} h112 v14 h-112 Z",
                        x - 56.0,
                        y + dy - 7.0 - side * 4.0
                    );
                    linen(svg, group, "strip", &strip, "#d9ceb6");
                }
                let square = format!(
                    "M{} {} L{} {} L{} {} L{} {} Z",
                    x - 38.0,
                    y - 34.0,
                    x + 40.0,
                    y - 38.0,
                    x + 38.0,
                    y + 34.0,
                    x - 40.0,
                    y + 38.0
                );
                linen(svg, group, "square", &square, LINEN);
                fold(
                    svg,
                    group,
                    &format!("M{} {} L{} {}", x - 30.0, y + 24.0, x + 30.0, y + 20.0),
                );
            }
            HurtPart::Jaw => {
                let half = half_width(person) - 4.0;
                let (l, r) = (200.0 - half, 200.0 + half);
                let chin = 480.0 + person.anatomy.face_length;
                let (low, high) = (chin + 14.0, chin - 26.0);
                let cloth = format!(
                    "M{l} 296 C{l} 430 140 {low} 200 {low} C260 {low} {r} 430 {r} 296 L{} 300 C{} 400 250 {high} 200 {high} C150 {high} {} 400 {} 300 Z",
                    r - 36.0,
                    r - 36.0,
                    l + 36.0,
                    l + 36.0
                );
                linen(svg, group, "chin-cloth", &cloth, LINEN);
                fold(
                    svg,
                    group,
                    &format!(
                        "M{} 310 C{} 420 146 {} 200 {} C254 {} {} 420 {} 310",
                        l + 18.0,
                        l + 18.0,
                        chin - 6.0,
                        chin - 6.0,
                        chin - 6.0,
                        r - 18.0,
                        r - 18.0
                    ),
                );
                x = 200.0 + side * (half - 40.0);
                y = 428.0;
            }
        }
        if hurt.depth > 0.6 {
            let spot = lens([x, y], [1.0, side * 0.3], 17.0, 10.0, false);
            patch(svg, group, &spot, Color::hex(0xa8262a), 0.6);
        }
    }
}

/// An arm in a linen triangle, knotted at the neck, over the garment and under what hangs before it.
pub(super) fn draw_sling(svg: &mut Svg, shirt: Node, person: &Person) {
    if person.marks.sling <= 0.0 {
        return;
    }
    let side = if person.marks.sling_side < 0.0 {
        -1.0
    } else {
        1.0
    };
    let x = |from_middle: f64| 200.0 + side * from_middle;
    let group = svg.layer("g", "sling", &[]);
    svg.append(shirt, &[group]);
    // One triangle: the narrow end comes from behind the neck over the shoulder, the wide one runs out below.
    let cloth = format!(
        "M{} 512 L{} 516 Q{} 600 {} 700 L{} 700 Q{} 590 {} 512 Z",
        x(34.0),
        x(72.0),
        x(128.0),
        x(176.0),
        x(-150.0),
        x(-52.0),
        x(34.0)
    );
    linen(svg, group, "triangle", &cloth, LINEN);
    fold(
        svg,
        group,
        &format!(
            "M{} 522 Q{} 596 {} 672 M{} 530 Q{} 604 {} 700",
            x(48.0),
            x(10.0),
            x(-104.0),
            x(64.0),
            x(88.0),
            x(96.0)
        ),
    );
}
