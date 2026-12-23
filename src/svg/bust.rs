//! Neck, shoulders and what is worn on them.
use super::dom::{Node, Svg};
use super::garments;
use super::wear::{draw_neckwear, draw_over, draw_weave};
use crate::character::{Build, Color, Neckline, Outfit, Person};
use std::f64::consts::PI;

const INK: &str = "#382622";

/// The measures of one person's neck and shoulders.
pub(super) struct Bust {
    pub(super) left: f64,
    pub(super) right: f64,
    pub(super) outer_left: f64,
    pub(super) outer_right: f64,
    pub(super) drop_left: f64,
    pub(super) drop_right: f64,
    pub(super) line: Neckline,
    pub(super) collar_y: f64,
    pub(super) collar_left: f64,
    pub(super) collar_right: f64,
    pub(super) stripe_bow: f64,
    pub(super) stripe_tilt: f64,
    pub(super) drape: f64,
}

impl Bust {
    fn new(person: &Person) -> Self {
        let (half_neck, shoulders) = match person.build {
            Build::Slim => (65.0, 293.0),
            Build::Athletic => (68.0, 307.0),
            Build::Stocky => (86.0, 323.0),
        };
        // A child is narrow in the shoulders, and an old neck is thin.
        let (young, old) = (person.aging.youth, person.aging.neck);
        let half_neck = half_neck * (1.0 - 0.18 * young - 0.14 * old);
        let shoulders = shoulders * (1.0 - 0.22 * young);
        let phase = person.identity.phase;
        let wave = |offset: f64| (phase * PI * 2.0 + offset).sin();
        let neck_bias = wave(0.0) * 2.6;
        let shoulder_shift = wave(1.7) * 6.5;
        let left = 200.0 - (half_neck + neck_bias);
        let right = 200.0 + (half_neck - neck_bias * 0.68);
        let line = person.outfit.neckline();
        let spread = if line == Neckline::Scoop { 24.0 } else { 14.0 };
        Self {
            left,
            right,
            outer_left: 200.0 - (shoulders + shoulder_shift),
            outer_right: 200.0 + (shoulders - shoulder_shift * 0.72),
            drop_left: wave(2.4) * 2.3,
            drop_right: wave(4.1) * 2.3,
            line,
            collar_y: 548.0,
            collar_left: left - spread,
            collar_right: right + spread,
            stripe_bow: 20.0 + wave(2.9) * 4.0,
            stripe_tilt: wave(5.2) * 1.8,
            drape: wave(0.8) * 7.0,
        }
    }
}

pub(super) fn neckline(line: Neckline, left: f64, right: f64, y: f64, inset: f64) -> String {
    let start = left + inset * 0.45;
    let end = right - inset * 0.45;
    let edge = y + inset;
    let depth = match line {
        Neckline::V => {
            return format!(
                "M{start} {edge} Q{} {} 200 {} Q{} {} {end} {edge}",
                start + 18.0,
                edge + 22.0,
                edge + 52.0,
                end - 18.0,
                edge + 22.0
            );
        }
        Neckline::Scoop => 45.0,
        Neckline::Crew => 32.0,
    };
    format!(
        "M{start} {edge} C{} {} 171 {} 200 {} S{} {} {end} {edge}",
        start + 6.0,
        edge + depth - 7.0,
        edge + depth,
        edge + depth,
        end - 6.0,
        edge + depth - 7.0
    )
}

pub(super) fn path(svg: &mut Svg, parent: Node, name: &str, d: &str, fill: &str) -> Node {
    let node = svg.add(parent, "path", &[("d", &d), ("fill", &fill)]);
    svg.set(node, "data-layer", name);
    node
}

fn outline(svg: &mut Svg, node: Node) {
    svg.set_all(
        node,
        &[
            ("stroke", &INK),
            ("stroke-width", &4),
            ("stroke-linejoin", &"round"),
        ],
    );
}

fn seam(svg: &mut Svg, node: Node, opacity: f64) {
    svg.set_all(
        node,
        &[
            ("stroke", &INK),
            ("stroke-width", &3),
            ("stroke-linecap", &"round"),
            ("opacity", &opacity),
        ],
    );
}

fn stitched(svg: &mut Svg, node: Node) {
    svg.set_all(
        node,
        &[
            ("stroke", &INK),
            ("stroke-width", &3.5),
            ("stroke-linecap", &"round"),
            ("stroke-linejoin", &"round"),
        ],
    );
}

/// A seamed part of an outfit.
pub(super) fn detail(svg: &mut Svg, parent: Node, name: &str, d: &str, fill: &str) -> Node {
    let node = path(svg, parent, name, d, fill);
    stitched(svg, node);
    node
}

pub(super) fn disc(svg: &mut Svg, parent: Node, name: &str, [cx, cy, r]: [f64; 3], fill: &str) {
    let node = svg.add(
        parent,
        "circle",
        &[("cx", &cx), ("cy", &cy), ("r", &r), ("fill", &fill)],
    );
    stitched(svg, node);
    svg.set(node, "data-layer", name);
}

/// The clipped fabric and the collar above it, where an outfit puts its pieces.
pub(super) struct Layers {
    pub(super) fabric: Node,
    pub(super) collar: Node,
}

fn add_outfit(svg: &mut Svg, shirt: Node, person: &Person, bust: &Bust, id: &str) {
    let clip_id = format!("{id}-clothing");
    let outline_d = svg
        .first_child(shirt)
        .map(|first| svg.text(first, "d"))
        .unwrap_or_default();
    let clip = svg.add(shirt, "clipPath", &[("id", &clip_id)]);
    svg.add(clip, "path", &[("d", &outline_d)]);
    let fabric = svg.add(shirt, "g", &[("clip-path", &format!("url(#{clip_id})"))]);
    svg.set(
        fabric,
        "data-layer",
        format_args!("outfit-{}", garments::name(person.outfit)),
    );
    let collar = svg.layer("g", "outfit-collar", &[]);
    svg.append(shirt, &[collar]);
    let at = Layers { fabric, collar };
    match person.outfit {
        Outfit::Plain(_) => {}
        Outfit::Hoodie => hoodie(svg, &at, person, bust),
        Outfit::Blazer => blazer(svg, &at, person, bust),
        Outfit::Zip => zip(svg, &at, person, bust),
        Outfit::Stripes => stripes(svg, &at, person, bust),
        Outfit::Scarf => scarf(svg, at.collar, bust, person.accent),
        Outfit::Polo => polo(svg, &at, person, bust),
        Outfit::Sweater => sweater(svg, &at, person, bust),
        Outfit::Denim => denim(svg, &at, person, bust),
        Outfit::Tunic
        | Outfit::LacedShirt
        | Outfit::Kaftan
        | Outfit::Gown
        | Outfit::Robe
        | Outfit::FurCoat
        | Outfit::Jerkin
        | Outfit::Mail => garments::draw(svg, &at, person, bust),
    }
}

fn hoodie(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let accent = person.accent.to_string();
    let d = format!(
        "M{} 573 Q{} 493 {} 526 Q158 558 200 580 Q242 558 {} 526 Q{} 493 {} 573 C253 570 239 598 200 609 C161 598 147 570 {} 569 Z",
        l - 54.0,
        l - 16.0,
        l + 27.0,
        r - 27.0,
        r + 16.0,
        r + 54.0,
        l - 18.0
    );
    detail(svg, at.collar, "hood", &d, &accent);
    let d = format!(
        "M{} 545 Q158 578 200 596 Q242 578 {} 545",
        l + 17.0,
        r - 17.0
    );
    let opening = detail(svg, at.collar, "hood-opening", &d, "none");
    svg.set(opening, "opacity", 0.45);
    let strings = detail(
        svg,
        at.collar,
        "drawstrings",
        "M169 585 Q161 619 168 647 M231 585 Q239 611 231 635",
        "none",
    );
    svg.set(strings, "stroke", "#eee3cb");
    svg.set(strings, "stroke-width", 4);
    let seams = detail(
        svg,
        at.fabric,
        "hood-seams",
        "M68 580 Q105 623 109 696 M332 580 Q295 623 291 696",
        "none",
    );
    svg.set(seams, "opacity", 0.35);
}

fn blazer(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let top = person.top.to_string();
    detail(
        svg,
        at.fabric,
        "blazer-shirt",
        "M132 558 Q200 583 268 558 L214 692 L186 692 Z",
        &person.accent.to_string(),
    );
    let d = format!(
        "M{} 547 L155 561 Q170 599 201 681 L126 617 L144 603 L112 586 Z",
        l - 6.0
    );
    detail(svg, at.collar, "left-lapel", &d, &top);
    let d = format!(
        "M{} 547 L245 561 Q230 599 199 681 L274 617 L256 603 L288 586 Z",
        r + 6.0
    );
    detail(svg, at.collar, "right-lapel", &d, &top);
    let pocket = detail(svg, at.collar, "welt-pocket", "M265 638 h43", "none");
    svg.set(pocket, "stroke-width", 6);
    disc(
        svg,
        at.collar,
        "blazer-button",
        [200.0, 677.0, 5.0],
        &person.accent.to_string(),
    );
}

fn zip(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let accent = person.accent.to_string();
    detail(
        svg,
        at.fabric,
        "zip-placket",
        "M190 574 H210 V706 H190 Z",
        &accent,
    );
    let teeth = detail(svg, at.fabric, "zip-teeth", "M200 581 V706", "none");
    svg.set(teeth, "stroke-dasharray", "2 4");
    svg.set(teeth, "stroke-width", 5);
    let pockets = detail(
        svg,
        at.fabric,
        "zip-pockets",
        "M111 652 L148 634 M289 652 L252 634",
        "none",
    );
    svg.set(pockets, "stroke-width", 5);
    let d = format!(
        "M{} 554 L{} 527 Q160 556 199 565 L201 565 Q240 556 {} 527 L{} 554 Q247 582 200 586 Q153 582 {} 554 Z",
        l - 4.0,
        l + 8.0,
        r - 8.0,
        r + 4.0,
        l - 4.0
    );
    detail(svg, at.collar, "stand-collar", &d, &accent);
    detail(
        svg,
        at.collar,
        "zip-pull",
        "M195 590 H205 L207 605 H193 Z",
        "#ddd2b9",
    );
}

fn stripes(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (bow, tilt) = (bust.stripe_bow, bust.stripe_tilt);
    let accent = person.accent.to_string();
    for y in [587.0, 621.0, 655.0, 689.0, 723.0] {
        let d = format!(
            "M-135 {} Q200 {} 535 {} V{} Q200 {} -135 {} Z",
            y - tilt,
            y + bow,
            y + tilt,
            y + 14.0 + tilt,
            y + 14.0 + bow,
            y + 14.0 - tilt
        );
        path(svg, at.fabric, "stripe", &d, &accent);
    }
}

pub(super) fn scarf(svg: &mut Svg, parent: Node, bust: &Bust, color: Color) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let accent = color.to_string();
    detail(
        svg,
        parent,
        "scarf-tail",
        "M224 562 Q253 553 260 568 L277 654 L271 667 L262 661 L253 669 L244 663 L236 668 Z",
        &accent,
    );
    let d = format!(
        "M{} 529 Q158 540 198 543 Q244 540 {} 524 L{} 550 Q263 579 205 584 Q144 582 {} 553 Z",
        l + 9.0,
        r - 8.0,
        r + 7.0,
        l - 8.0
    );
    detail(svg, parent, "scarf-wrap", &d, &accent);
    let d = format!(
        "M{} 542 Q173 566 221 551 M188 573 Q242 571 {} 546 M251 591 L262 651",
        l + 5.0,
        r - 1.0
    );
    let folds = detail(svg, parent, "scarf-folds", &d, "none");
    svg.set(folds, "opacity", 0.5);
}

fn polo(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let accent = person.accent.to_string();
    detail(
        svg,
        at.collar,
        "polo-placket",
        "M187 578 H213 V632 H187 Z",
        &accent,
    );
    let d = format!(
        "M{} 543 Q159 561 197 579 L164 609 Q{} 590 {} 553 Z M{} 543 Q241 561 203 579 L236 609 Q{} 590 {} 553 Z",
        l + 2.0,
        l + 16.0,
        l - 11.0,
        r - 2.0,
        r - 16.0,
        r + 11.0
    );
    detail(svg, at.collar, "polo-collar", &d, &accent);
    for cy in [603.0, 622.0] {
        disc(svg, at.collar, "polo-button", [200.0, cy, 4.0], "#eee3cb");
    }
}

fn sweater(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let lo = bust.outer_left + 72.0;
    let ro = bust.outer_right - 72.0;
    let accent = person.accent.to_string();
    let d = neckline(Neckline::Crew, l, r, 548.0, 0.0);
    let band = detail(svg, at.collar, "ribbed-neckband", &d, "none");
    svg.set(band, "stroke", &accent);
    svg.set(band, "stroke-width", 11);
    let d = format!(
        "M{lo} 594 Q112 596 200 624 Q288 596 {ro} 594 L{ro} 606 Q288 609 200 638 Q112 609 {lo} 606 Z"
    );
    detail(svg, at.fabric, "sweater-yoke", &d, &accent);
    let d = format!("M{lo} 623 Q112 625 200 654 Q288 625 {ro} 623");
    let knit = detail(svg, at.fabric, "sweater-knit", &d, "none");
    svg.set(knit, "stroke", &accent);
    svg.set(knit, "stroke-width", 5);
    svg.set(knit, "stroke-dasharray", "4 9");
}

fn denim(svg: &mut Svg, at: &Layers, person: &Person, bust: &Bust) {
    let (l, r) = (bust.collar_left, bust.collar_right);
    let lo = bust.outer_left + 72.0;
    let ro = bust.outer_right - 72.0;
    let accent = person.accent.to_string();
    let top = person.top.to_string();
    let d = format!("M{lo} 593 L132 619 H268 L{ro} 593");
    let yoke = detail(svg, at.fabric, "denim-yoke", &d, "none");
    svg.set(yoke, "stroke", &accent);
    svg.set(yoke, "stroke-width", 4);
    detail(
        svg,
        at.fabric,
        "denim-pocket",
        "M100 631 H156 V666 L128 677 L100 666 Z M244 631 H300 V666 L272 677 L244 666 Z",
        &top,
    );
    let stitch = detail(
        svg,
        at.fabric,
        "denim-topstitch",
        "M105 637 H151 M249 637 H295 M194 620 V701 M207 620 V701",
        "none",
    );
    svg.set(stitch, "stroke", &accent);
    svg.set(stitch, "stroke-width", 2.5);
    svg.set(stitch, "stroke-dasharray", "5 4");
    let d = format!(
        "M{} 544 Q155 566 194 589 L153 615 L119 565 Z M{} 544 Q245 566 206 589 L247 615 L281 565 Z",
        l - 6.0,
        r + 6.0
    );
    detail(svg, at.collar, "denim-collar", &d, &top);
    for cy in [650.0, 677.0] {
        disc(svg, at.collar, "denim-snap", [200.0, cy, 5.0], "#dad2b9");
    }
}

fn draw_neck(svg: &mut Svg, neck: Node, person: &Person, b: &Bust) {
    let (left, right, drape) = (b.left, b.right, b.drape);
    svg.unset(neck, "transform");
    svg.clear(neck);
    let d = format!(
        "M{} 413 Q200 398 {} 413 C{} 470 {} 516 {} 537 Q{} 554 {} 569 L{} 645 H{} L{} 569 Q{} 554 {} 537 C{} 516 {} 470 {} 413 Z",
        left - 8.0,
        right + 8.0,
        right - 3.0,
        right - 8.0,
        right + 4.0,
        right + 14.0,
        right + 52.0 + drape * 0.2,
        right + 61.0 + drape * 0.25,
        left - 61.0 + drape * 0.25,
        left - 52.0 + drape * 0.2,
        left - 14.0,
        left - 4.0,
        left + 8.0,
        left + 3.0,
        left - 8.0
    );
    let skin = path(svg, neck, "neck-skin", &d, &person.skin.to_string());
    outline(svg, skin);
    let d = format!(
        "M{} 453 Q200 480 {} 451 L{} 497 Q{} 520 {} 534 C{} 507 {} 551 {} 503 Z",
        left + 1.0,
        right - 1.0,
        right - 7.0,
        right - 13.0,
        right - 4.0,
        right - 37.0,
        left + 26.0,
        left + 5.0
    );
    let shadow = path(svg, neck, "under-chin-shadow", &d, "#5d3c3a");
    svg.set(shadow, "opacity", 0.24);
    let d = format!(
        "M{} 508 C{} 540 174 552 190 557 Q169 563 {} 543 Q{} 526 {} 508 Z",
        left + 13.0,
        left + 22.0,
        left + 15.0,
        left + 23.0,
        left + 13.0
    );
    let light = path(svg, neck, "neck-light", &d, "#fff2db");
    svg.set(light, "opacity", 0.18);
}

/// `id` prefixes the clip of a named outfit.
pub(super) fn draw_bust(svg: &mut Svg, neck: Node, shirt: Node, person: &Person, id: &str) {
    let b = Bust::new(person);
    draw_neck(svg, neck, person, &b);
    svg.unset(shirt, "transform");
    svg.clear(shirt);
    let Bust {
        left,
        right,
        outer_left,
        outer_right,
        drop_left,
        drop_right,
        line,
        collar_y,
        collar_left,
        collar_right,
        drape,
        ..
    } = b;
    let opening = neckline(line, collar_left, collar_right, collar_y, 0.0);
    let d = format!(
        "{opening} C{} {} {} {} {} {} Q{} {} {outer_right} {} L{} 752 H{} L{outer_left} {} Q{} {} {} {} C{} {} {} {} {collar_left} {collar_y} Z",
        right + 41.0,
        554.0 + drop_right * 0.25,
        right + 110.0,
        561.0 + drop_right,
        outer_right - 49.0,
        603.0 + drop_right * 1.1,
        outer_right - 15.0,
        626.0 + drop_right * 0.6,
        654.0 + drop_right * 0.35,
        outer_right + 7.0,
        outer_left - 7.0,
        654.0 + drop_left * 0.35,
        outer_left + 15.0,
        626.0 + drop_left * 0.6,
        outer_left + 49.0,
        603.0 + drop_left * 1.1,
        left - 110.0,
        561.0 + drop_left,
        left - 41.0,
        554.0 + drop_left * 0.25
    );
    let fabric = path(svg, shirt, "shirt-fabric", &d, &person.top.to_string());
    let d_fabric = d;
    outline(svg, fabric);
    let d = neckline(line, collar_left, collar_right, collar_y, 8.0);
    let trim = path(svg, shirt, "collar-trim", &d, "none");
    seam(svg, trim, 0.38);
    let d = format!(
        "M{} 556 Q{} {} {} {} Q{} {} {} 566 Z",
        collar_left - 8.0,
        left - 86.0,
        569.0 + drop_left * 0.35,
        outer_left + 68.0,
        599.0 + drop_left,
        left - 70.0,
        580.0 + drop_left * 0.45,
        collar_left - 3.0
    );
    let shine = path(svg, shirt, "shoulder-light", &d, "#fff2db");
    svg.set(shine, "opacity", 0.12);
    let d = format!(
        "M{} 614 Q{} {} {} 688 M{} 621 Q{} {} {} 689",
        outer_right - 71.0,
        outer_right - 91.0 - drape * 0.25,
        644.0 + drop_right,
        outer_right - 91.0 - drape * 0.25,
        outer_left + 78.0,
        outer_left + 103.0 + drape * 0.2,
        650.0 + drop_left,
        outer_left + 106.0 + drape * 0.2
    );
    let fold = path(svg, shirt, "fabric-fold", &d, "none");
    seam(svg, fold, 0.18);
    draw_weave(svg, shirt, person, &d_fabric, id);
    if !matches!(person.outfit, Outfit::Plain(_)) {
        add_outfit(svg, shirt, person, &b, id);
    } else if line == Neckline::Crew && person.build == Build::Slim {
        let placket = path(
            svg,
            shirt,
            "shirt-placket",
            "M191 581 V625 Q200 630 209 625 V581",
            "none",
        );
        seam(svg, placket, 0.32);
        let button = svg.add(
            shirt,
            "circle",
            &[
                ("cx", &200),
                ("cy", &605),
                ("r", &2.5),
                ("fill", &"#fff2db"),
                ("opacity", &0.43),
            ],
        );
        svg.set(button, "data-layer", "shirt-button");
    }
    draw_over(svg, shirt, person, &b, &d_fabric);
    draw_neckwear(svg, shirt, person, &b);
}
