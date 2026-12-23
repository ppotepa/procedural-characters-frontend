//! The village's garments. Only the neck and the breast are seen, so openings, borders and closures are large.
use super::bust::{detail, neckline, path, Bust, Layers};
use super::dom::{Node, Svg};
use super::wear::{apart, line, DARK, PALE};
use crate::character::{Color, Neckline, Outfit, Person};
use std::fmt::Write;

const LINEN: u32 = 0xe8dfc8;
const FUR: u32 = 0xc4a67c;
const BRASS: u32 = 0xe6b84a;

pub(super) fn name(outfit: Outfit) -> &'static str {
    match outfit {
        Outfit::Plain(_) => "plain",
        Outfit::Hoodie => "hoodie",
        Outfit::Blazer => "blazer",
        Outfit::Zip => "zip",
        Outfit::Stripes => "stripes",
        Outfit::Scarf => "scarf",
        Outfit::Polo => "polo",
        Outfit::Sweater => "sweater",
        Outfit::Denim => "denim",
        Outfit::Tunic => "tunic",
        Outfit::LacedShirt => "laced-shirt",
        Outfit::Kaftan => "kaftan",
        Outfit::Gown => "gown",
        Outfit::Robe => "robe",
        Outfit::FurCoat => "fur-coat",
        Outfit::Jerkin => "jerkin",
        Outfit::Mail => "mail",
    }
}

/// Lacing across an opening, one cross for each step down.
fn laces(svg: &mut Svg, at: Node, color: Color, [top, step, half]: [f64; 3], count: u32) {
    let d: String = (0..count)
        .map(|i| {
            let y = top + step * f64::from(i);
            let w = half - 4.0 * f64::from(i);
            format!(
                "M{} {y} L{} {} M{} {y} L{} {} ",
                200.0 - w,
                200.0 + w,
                y + step * 0.7,
                200.0 + w,
                200.0 - w,
                y + step * 0.7
            )
        })
        .collect();
    line(svg, at, "laces", &d, color, 9.0);
}

/// A round neck with a slit, both bordered in the accent.
fn tunic(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let border = apart(person.accent, person.top);
    let slit = "M180 574 L220 574 L204 668 L196 668 Z";
    let inside = person.top.mix(DARK, 0.6).to_string();
    detail(svg, at.collar, "slit", slit, &inside);
    line(
        svg,
        at.collar,
        "slit-border",
        "M176 578 L196 674 L204 674 L224 578",
        border,
        15.0,
    );
    let round = neckline(Neckline::Crew, l, r, 548.0, 0.0);
    line(svg, at.collar, "neck-border", &round, border, 24.0);
}

/// An open slit down the breast, laced across.
fn laced_shirt(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let chest = person.skin.mix(DARK, 0.12).to_string();
    let opening = format!(
        "M{} 548 Q200 566 {} 548 L214 680 L186 680 Z",
        l + 24.0,
        r - 24.0
    );
    detail(svg, at.collar, "opening", &opening, &chest);
    let light = person.top.mix(PALE, 0.5);
    let flaps = format!("M{} 540 L188 682 M{} 540 L212 682", l + 16.0, r - 16.0);
    line(svg, at.collar, "placket", &flaps, light, 17.0);
    laces(svg, at.collar, Color::hex(0x2e2019), [584.0, 32.0, 36.0], 3);
}

/// A coat closed down the middle with three clasps under a standing collar.
fn kaftan(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let edge = apart(person.accent, person.top);
    line(
        svg,
        at.fabric,
        "closure",
        "M200 570 V752",
        person.top.mix(DARK, 0.65),
        12.0,
    );
    let collar = format!(
        "M{} 506 Q{} 534 188 548 L186 586 Q{} 578 {} 552 Z M{} 506 Q{} 534 212 548 L214 586 Q{} 578 {} 552 Z",
        l + 14.0,
        l + 30.0,
        l + 20.0,
        l - 8.0,
        r - 14.0,
        r - 30.0,
        r - 20.0,
        r + 8.0
    );
    let stiff = person.top.mix(DARK, 0.25).to_string();
    detail(svg, at.collar, "standing-collar", &collar, &stiff);
    line(svg, at.collar, "collar-edge", &collar, edge, 10.0);
    for y in [606.0, 644.0, 682.0] {
        let bar = format!("M168 {y} H232");
        line(
            svg,
            at.collar,
            "clasp-edge",
            &bar,
            Color::hex(0x3c2a14),
            22.0,
        );
        line(svg, at.collar, "clasp", &bar, Color::hex(BRASS), 14.0);
    }
}

/// A low wide neck with a white shift under it and a border.
fn gown(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left - 36.0, bust.collar_right + 36.0);
    let chest = person.skin.mix(DARK, 0.06).to_string();
    let bare = format!("M{l} 550 Q200 640 {r} 550 Q200 530 {l} 550 Z");
    path(svg, at.collar, "bare", &bare, &chest);
    let low = format!("M{} 553 Q200 700 {} 553", l - 8.0, r + 8.0);
    let shift = format!(
        "M{l} 550 Q200 640 {r} 550 L{} 553 Q200 700 {} 553 Z",
        r + 8.0,
        l - 8.0
    );
    detail(svg, at.collar, "shift", &shift, "#f6f1e4");
    let border = apart(person.accent, person.top);
    line(svg, at.collar, "gown-border", &low, border, 18.0);
}

/// Loose folds crossed in front, with a wide band in the accent.
fn robe(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let band = apart(person.accent, person.top);
    let under = format!(
        "M{} 548 L200 640 L{} 548 Q200 576 {} 548 Z",
        l + 6.0,
        r - 6.0,
        l + 6.0
    );
    detail(
        svg,
        at.collar,
        "under-shirt",
        &under,
        &Color::hex(LINEN).to_string(),
    );
    let folds = "M92 610 Q120 660 112 752 M312 610 Q282 660 292 752";
    line(
        svg,
        at.fabric,
        "folds",
        folds,
        person.top.mix(DARK, 0.5),
        10.0,
    );
    let lower = format!("M{} 544 L152 706", r - 4.0);
    line(
        svg,
        at.collar,
        "band-under",
        &lower,
        band.mix(DARK, 0.25),
        36.0,
    );
    let upper = format!("M{} 544 L262 706", l + 4.0);
    line(
        svg,
        at.collar,
        "band-edge",
        &upper,
        band.mix(DARK, 0.6),
        52.0,
    );
    line(svg, at.collar, "band", &upper, band, 40.0);
}

/// A shaggy outline through `points`, its tufts standing out to the left of the way walked.
fn shaggy(points: &[[f64; 2]]) -> String {
    let [x, y] = points[0];
    let mut d = format!("M{x} {y}");
    for pair in points.windows(2) {
        let [[x, y], [u, v]] = [pair[0], pair[1]];
        let length = (u - x).hypot(v - y).max(1.0);
        let tufts = (length / 30.0).ceil();
        let (nx, ny) = ((v - y) / length * 17.0, (x - u) / length * 17.0);
        for i in 0..tufts as u32 {
            let (a, b) = ((f64::from(i) + 0.5) / tufts, (f64::from(i) + 1.0) / tufts);
            let _ = write!(
                d,
                " L{:.0} {:.0} L{:.0} {:.0}",
                x + (u - x) * a + nx,
                y + (v - y) * a + ny,
                x + (u - x) * b,
                y + (v - y) * b
            );
        }
    }
    d.push('Z');
    d
}

/// A cloak with a broad fur collar.
fn fur_coat(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    line(
        svg,
        at.fabric,
        "cloak-opening",
        "M200 620 V752",
        person.top.mix(DARK, 0.6),
        14.0,
    );
    let fur = Color::hex(FUR);
    // One collar round the neck, meeting on the breast.
    let collar = shaggy(&[
        [l + 8.0, 530.0],
        [l + 30.0, 578.0],
        [166.0, 618.0],
        [200.0, 628.0],
        [234.0, 618.0],
        [r - 30.0, 578.0],
        [r - 8.0, 530.0],
        [r + 50.0, 548.0],
        [386.0, 596.0],
        [372.0, 656.0],
        [288.0, 692.0],
        [200.0, 700.0],
        [112.0, 692.0],
        [28.0, 656.0],
        [14.0, 596.0],
        [l - 50.0, 548.0],
        [l + 8.0, 530.0],
    ]);
    detail(svg, at.collar, "fur", &collar, &fur.to_string());
    let hairs = "M58 596 l12 30 M108 584 l14 40 M152 640 l8 30 M84 646 l8 22 M342 596 l-12 30 M292 584 l-14 40 M248 640 l-8 30 M316 646 l-8 22 M200 650 v32";
    line(svg, at.collar, "fur-hairs", hairs, fur.mix(DARK, 0.4), 9.0);
}

/// Leather laced in front, open in a V over a shirt, the sleeves of which show.
fn jerkin(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let linen = Color::hex(LINEN).to_string();
    let edge = person.top.mix(DARK, 0.6);
    let sleeves =
        "M-135 560 L86 586 Q104 660 96 752 H-135 Z M535 560 L314 586 Q296 660 304 752 H535 Z";
    detail(svg, at.fabric, "sleeves", sleeves, &linen);
    let seams = "M86 586 Q104 660 96 752 M314 586 Q296 660 304 752";
    line(svg, at.fabric, "armholes", seams, edge, 13.0);
    let v = format!("M{} 544 Q200 572 {} 544 L200 660 Z", l - 4.0, r + 4.0);
    detail(svg, at.collar, "shirt", &v, &linen);
    let lapels = format!("M{} 542 L200 662 L{} 542 M200 662 V752", l - 8.0, r + 8.0);
    line(svg, at.collar, "leather-edge", &lapels, edge, 15.0);
    laces(svg, at.collar, Color::hex(0x2e2019), [592.0, 24.0, 28.0], 2);
}

/// Rings of steel with a cloth edge at the neck.
fn mail(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let mut rings = String::new();
    for row in 0..9 {
        let y = 556 + 22 * row;
        for column in -12..=12 {
            let x = 191 + 27 * column + 13 * (row % 2);
            let _ = write!(rings, "M{x} {y}a9 9 0 0 0 18 0 ");
        }
    }
    let shine = person.top.mix(PALE, 0.55);
    line(svg, at.fabric, "rings", &rings, shine, 8.0);
    let round = neckline(Neckline::Crew, l, r, 546.0, 0.0);
    let cloth = apart(person.accent, person.top);
    line(
        svg,
        at.collar,
        "cloth-rim",
        &round,
        cloth.mix(DARK, 0.5),
        34.0,
    );
    line(svg, at.collar, "cloth-edge", &round, cloth, 24.0);
}

/// Draw one of the village's garments; the others are drawn in `bust`.
pub(super) fn draw(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    match person.outfit {
        Outfit::Tunic => tunic(svg, at, person, bust),
        Outfit::LacedShirt => laced_shirt(svg, at, person, bust),
        Outfit::Kaftan => kaftan(svg, at, person, bust),
        Outfit::Gown => gown(svg, at, person, bust),
        Outfit::Robe => robe(svg, at, person, bust),
        Outfit::FurCoat => fur_coat(svg, at, person, bust),
        Outfit::Jerkin => jerkin(svg, at, person, bust),
        Outfit::Mail => mail(svg, at, person, bust),
        Outfit::Plain(_)
        | Outfit::Hoodie
        | Outfit::Blazer
        | Outfit::Zip
        | Outfit::Stripes
        | Outfit::Scarf
        | Outfit::Polo
        | Outfit::Sweater
        | Outfit::Denim => {}
    }
}
