//! What is worn besides the garment: the pattern of its cloth, the overgarment and what hangs at the neck.
//! Shapes are large on purpose: the game shows about thirteen portrait units in one pixel. Edges that must be
//! seen are open lines, since a style without outlines hides the ones round filled shapes.
use super::bust::{detail, disc, neckline, path, scarf, Bust};
use super::dom::{Node, Svg};
use crate::character::{Color, Neckline, Neckwear, Outfit, Over, Person, Weave};

pub(super) const DARK: [f64; 3] = [38.0, 26.0, 24.0];
pub(super) const PALE: [f64; 3] = [255.0, 246.0, 226.0];
const LEATHER: [f64; 3] = [74.0, 46.0, 30.0];
const GOLD: &str = "#f0bc3c";
const METAL: &str = "#d8dde2";

/// `color` if it can be told from `ground`, else a lighter or darker shade of it.
pub(super) fn apart(color: Color, ground: Color) -> Color {
    let light = |c: Color| {
        let [r, g, b] = c.channels();
        0.3 * r + 0.59 * g + 0.11 * b
    };
    if (light(color) - light(ground)).abs() >= 45.0 {
        color
    } else if light(ground) < 120.0 {
        color.mix(PALE, 0.55)
    } else {
        color.mix(DARK, 0.55)
    }
}

fn group(svg: &mut Svg, parent: Node, name: &str) -> Node {
    let node = svg.layer("g", name, &[]);
    svg.append(parent, &[node]);
    node
}

pub(super) fn line(
    svg: &mut Svg,
    parent: Node,
    name: &str,
    d: &str,
    stroke: Color,
    width: f64,
) -> Node {
    let node = path(svg, parent, name, d, "none");
    svg.set_all(
        node,
        &[
            ("stroke", &stroke),
            ("stroke-width", &width),
            ("stroke-linecap", &"round"),
            ("stroke-linejoin", &"round"),
        ],
    );
    node
}

/// The pattern of the cloth, cut to the outline of the garment.
pub(super) fn draw_weave(svg: &mut Svg, shirt: Node, person: &Person, outline: &str, id: &str) {
    // Leather and steel are not woven.
    let cloth = !matches!(person.outfit, Outfit::Jerkin | Outfit::Mail);
    if person.wear.weave == Weave::Plain || !cloth {
        return;
    }
    let clip_id = format!("{id}-weave");
    let clip = svg.add(shirt, "clipPath", &[("id", &clip_id)]);
    svg.add(clip, "path", &[("d", &outline)]);
    let cloth = svg.add(shirt, "g", &[("clip-path", &format!("url(#{clip_id})"))]);
    svg.set(cloth, "data-layer", "weave");
    let top = person.top;
    let accent = apart(person.accent, top).to_string();
    match person.wear.weave {
        Weave::Plain => {}
        Weave::Stripes => {
            for i in 0..4 {
                let y = 578.0 + 56.0 * f64::from(i);
                let d = format!(
                    "M-135 {y} Q200 {} 535 {y} v28 Q200 {} -135 {} Z",
                    y + 20.0,
                    y + 48.0,
                    y + 28.0
                );
                path(svg, cloth, "stripe", &d, &accent);
            }
        }
        Weave::Check => {
            let mut bands: Vec<String> = (0..5)
                .map(|i| format!("M-135 {} h670 v17 h-670 Z", 572 + 44 * i))
                .collect();
            bands.extend((-6..=6).map(|i| format!("M{} 500 h17 v260 h-17 Z", 192 + 44 * i)));
            for d in bands {
                let band = path(svg, cloth, "check", &d, &accent);
                svg.set(band, "opacity", 0.68);
            }
        }
        Weave::Patches => {
            let light = top.mix(PALE, 0.5).to_string();
            let dark = top.mix(DARK, 0.55).to_string();
            for (d, fill) in [
                ("M228 586 L297 594 L290 660 L222 652 Z", &light),
                ("M66 620 L131 606 L146 668 L82 684 Z", &dark),
                ("M136 640 L198 646 L193 708 L131 702 Z", &light),
            ] {
                path(svg, cloth, "patch", d, fill);
                let stitches = line(svg, cloth, "stitches", d, top.mix(DARK, 0.75), 6.0);
                svg.set(stitches, "stroke-dasharray", "9 8");
            }
        }
    }
}

fn apron(svg: &mut Svg, at: Node, person: &Person, bust: &Bust) {
    let color = person.wear.over_color;
    let (l, r) = (bust.collar_left, bust.collar_right);
    let straps = format!("M{} 540 L138 596 M{} 540 L262 596", l + 10.0, r - 10.0);
    line(svg, at, "apron-straps", &straps, color, 24.0);
    detail(
        svg,
        at,
        "apron-bib",
        "M126 590 Q200 598 274 590 L280 752 H120 Z",
        &color.to_string(),
    );
    let hem = "M128 612 Q200 620 272 612";
    line(svg, at, "apron-hem", hem, color.mix(DARK, 0.35), 9.0);
}

fn leather_apron(svg: &mut Svg, at: Node, person: &Person, bust: &Bust) {
    let hide = person.wear.over_color.mix(LEATHER, 0.5);
    let edge = hide.mix(DARK, 0.55);
    let (l, r) = (bust.collar_left, bust.collar_right);
    let straps = format!("M{} 540 L130 582 M{} 540 L270 582", l + 10.0, r - 10.0);
    line(svg, at, "apron-straps", &straps, edge, 22.0);
    let bib = "M108 570 Q200 580 292 570 L302 752 H98 Z";
    detail(svg, at, "apron-bib", bib, &hide.to_string());
    line(svg, at, "apron-edge", bib, edge, 15.0);
    for cx in [134.0, 266.0] {
        disc(svg, at, "apron-rivet", [cx, 593.0, 12.0], METAL);
    }
}

fn smock(svg: &mut Svg, at: Node, person: &Person, bust: &Bust, outline: &str) {
    let color = person.wear.over_color;
    let seam = color.mix(DARK, 0.6);
    detail(svg, at, "smock", outline, &color.to_string());
    let (l, r) = (bust.collar_left - 26.0, bust.collar_right + 26.0);
    // A wide round neck: the garment under it shows inside.
    let opening = neckline(Neckline::Crew, l, r, 546.0, 0.0);
    let inside = format!("{opening} Q200 530 {l} 546 Z");
    detail(svg, at, "smock-opening", &inside, &person.top.to_string());
    line(svg, at, "smock-neck", &opening, seam, 11.0);
    line(svg, at, "smock-yoke", "M70 615 Q200 630 330 615", seam, 9.0);
    let gathers: String = (0..7)
        .map(|i| {
            let x = 110 + 30 * i;
            format!("M{x} 634 l{} 38 ", (i - 3) * 2)
        })
        .collect();
    line(svg, at, "smock-gathers", &gathers, seam, 8.0);
}

fn tabard(svg: &mut Svg, at: Node, person: &Person) {
    let color = person.wear.over_color;
    let border = apart(person.accent, color);
    let panel = "M122 552 Q150 578 200 582 Q250 578 278 552 L285 752 H115 Z";
    detail(svg, at, "tabard-panel", panel, &color.to_string());
    line(svg, at, "tabard-border", panel, border, 18.0);
    disc(
        svg,
        at,
        "tabard-sign",
        [200.0, 637.0, 32.0],
        &border.to_string(),
    );
}

fn waistcoat(svg: &mut Svg, at: Node, person: &Person, bust: &Bust) {
    let color = person.wear.over_color;
    let fill = color.to_string();
    let (l, r) = (bust.collar_left, bust.collar_right);
    let fronts = format!(
        "M{} 548 L147 556 L200 658 L200 752 H92 L98 660 Q108 594 {} 548 Z M{} 548 L253 556 L200 658 L200 752 H308 L302 660 Q292 594 {} 548 Z",
        l - 6.0,
        l - 24.0,
        r + 6.0,
        r + 24.0
    );
    detail(svg, at, "waistcoat-fronts", &fronts, &fill);
    let button = apart(Color::hex(0xe8d9b0), color).to_string();
    for cy in [670.0, 700.0] {
        disc(svg, at, "waistcoat-button", [200.0, cy, 9.0], &button);
    }
}

/// The overgarment. `outline` is that of the garment, which a smock takes over.
pub(super) fn draw_over(svg: &mut Svg, shirt: Node, person: &Person, bust: &Bust, outline: &str) {
    let Some(over) = person.wear.over else {
        return;
    };
    let at = group(svg, shirt, "over");
    match over {
        Over::Apron => apron(svg, at, person, bust),
        Over::LeatherApron => leather_apron(svg, at, person, bust),
        Over::Smock => smock(svg, at, person, bust, outline),
        Over::Tabard => tabard(svg, at, person),
        Over::Waistcoat => waistcoat(svg, at, person, bust),
    }
}

fn tape(svg: &mut Svg, at: Node, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let fill = person.wear.neck_color.mix(PALE, 0.65).to_string();
    let ends = format!(
        "M{} 536 L{} 544 L178 684 L152 680 Z M{} 536 L{} 544 L226 660 L252 656 Z",
        l + 4.0,
        l + 28.0,
        r - 4.0,
        r - 28.0
    );
    detail(svg, at, "tape-ends", &ends, &fill);
    let band = format!(
        "M{} 524 Q200 566 {} 524 L{} 545 Q200 592 {l} 545 Z",
        l + 4.0,
        r - 4.0,
        r
    );
    detail(svg, at, "tape-band", &band, &fill);
    // The marks of the measure.
    let marks = line(
        svg,
        at,
        "tape-marks",
        "M175 590 L164 672 M230 590 L239 648",
        Color::hex(0x3a2a22),
        10.0,
    );
    svg.set(marks, "stroke-linecap", "butt");
    svg.set(marks, "stroke-dasharray", "4 16");
}

fn chain(svg: &mut Svg, at: Node, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let d = format!(
        "M{} 554 C{} 660 {} 660 {} 554",
        l - 8.0,
        l + 4.0,
        r - 4.0,
        r + 8.0
    );
    line(svg, at, "chain-edge", &d, Color::hex(0x4a2f14), 22.0);
    line(svg, at, "chain", &d, Color::hex(0xf0bc3c), 14.0);
    let links = line(svg, at, "chain-links", &d, Color::hex(0x9a6a1c), 14.0);
    svg.set(links, "stroke-linecap", "butt");
    svg.set(links, "stroke-dasharray", "5 17");
    disc(svg, at, "chain-medal", [200.0, 650.0, 27.0], GOLD);
    disc(svg, at, "chain-boss", [200.0, 650.0, 10.0], "#a8741f");
}

fn strap(svg: &mut Svg, at: Node, person: &Person) {
    let leather = person.wear.neck_color.mix(LEATHER, 0.75);
    let side = person.part_side;
    let x = |from_middle: f64| 200.0 + side * from_middle;
    let d = format!("M{} 558 Q{} 640 {} 735", x(150.0), x(30.0), x(-105.0));
    line(svg, at, "strap-edge", &d, leather.mix(DARK, 0.7), 56.0);
    line(svg, at, "strap", &d, leather, 42.0);
    disc(svg, at, "strap-buckle", [x(63.0), 621.0, 17.0], METAL);
}

/// What hangs at the neck, over everything else on the body.
pub(super) fn draw_neckwear(svg: &mut Svg, shirt: Node, person: &Person, bust: &Bust) {
    let Some(neck) = person.wear.neck else {
        return;
    };
    let at = group(svg, shirt, "neckwear");
    match neck {
        Neckwear::Scarf => {
            // Fuller than the knitted one of the outfit, to be seen over any garment.
            svg.set(
                at,
                "transform",
                "translate(200 545) scale(1.15 1.3) translate(-200 -545)",
            );
            scarf(svg, at, bust, person.wear.neck_color);
        }
        Neckwear::Tape => tape(svg, at, person, bust),
        Neckwear::Chain => chain(svg, at, bust),
        Neckwear::Strap => strap(svg, at, person),
    }
}
