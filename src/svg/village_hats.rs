//! The headwear of the village: cloth that hides the hair, felt, straw and steel.
use super::dom::{Node, Svg};
use super::hats::Cloth;
use super::plaits::hide_plaits;
use crate::character::{Cut, Hat, Person};

const LINEN: [f64; 3] = [246.0, 240.0, 224.0];
const STRAW: u32 = 0xd9b65c;
const STEEL: u32 = 0x9aa2ab;

/// The colour a hat's cloth takes; linen, straw and steel keep their own.
pub(super) fn colour(hat: Hat, person: &Person) -> crate::character::Color {
    use crate::character::Color;
    match hat {
        Hat::Coif => person.hat_color.mix(LINEN, 0.82),
        Hat::Straw => Color::hex(STRAW),
        Hat::Helmet => Color::hex(STEEL),
        _ => person.hat_color,
    }
}

/// Whether the cloth leaves of the hair on the head only a line at the brow.
fn wraps(hat: Hat) -> bool {
    matches!(hat, Hat::Coif | Hat::Kerchief | Hat::Headscarf | Hat::Hood)
}

fn hair_line(c: &mut Cloth, person: &Person) {
    if person.cut != Cut::Shaved {
        let fill = person.hair_color.to_string();
        c.outlined(
            "M80 250 Q92 190 200 188 Q308 190 320 250 Q290 220 200 220 Q110 220 80 250 Z",
            &fill,
        );
    }
}

/// An edge that stays when the style hides outlines.
fn edge(c: &mut Cloth, d: &str, width: f64) {
    let shadow = c.shadow.to_string();
    c.line(d, &shadow, 1.0, width);
}

fn coif(c: &mut Cloth, person: &Person) {
    hair_line(c, person);
    c.fabric("M46 430 Q16 250 62 150 Q110 66 200 66 Q290 66 338 150 Q384 250 354 430 L314 418 Q340 262 300 222 Q270 196 200 196 Q130 196 100 222 Q60 262 86 418 Z");
    edge(
        c,
        "M86 418 Q60 262 100 222 Q130 196 200 196 Q270 196 300 222 Q340 262 314 418",
        11.0,
    );
    c.stitch("M200 68 L200 194", 0.3, 4.0);
    // The strings, tied under the chin.
    c.line(
        "M66 420 Q110 500 196 506 M334 420 Q290 500 204 506",
        &c.fill.clone(),
        1.0,
        15.0,
    );
    c.fabric("M186 496 L214 496 L228 548 L208 540 L200 514 L192 540 L172 548 Z");
}

fn kerchief(c: &mut Cloth, person: &Person) {
    hair_line(c, person);
    c.fabric("M56 292 Q26 90 200 66 Q374 90 344 292 L322 288 Q322 224 270 204 Q236 194 200 194 Q164 194 130 204 Q78 224 78 288 Z");
    edge(
        c,
        "M78 288 Q78 224 130 204 Q164 194 200 194 Q236 194 270 204 Q322 224 322 288",
        10.0,
    );
    // The knot at the nape and its two ends.
    c.fabric("M326 270 Q392 262 394 306 Q420 350 402 414 L370 372 L346 408 Q326 348 326 300 Z");
    c.stitch("M100 150 Q200 92 300 150", 0.3, 5.0);
}

fn headscarf(c: &mut Cloth, person: &Person) {
    hair_line(c, person);
    c.fabric("M200 52 Q356 56 374 220 Q392 372 336 466 Q272 530 200 532 Q128 530 64 466 Q8 372 26 220 Q44 56 200 52 Z M200 196 Q90 196 80 300 Q74 420 142 476 Q200 516 258 476 Q326 420 320 300 Q310 196 200 196 Z");
    edge(c, "M200 196 Q90 196 80 300 Q74 420 142 476 Q200 516 258 476 Q326 420 320 300 Q310 196 200 196 Z", 11.0);
    c.shaded("M174 500 Q200 488 226 500 L246 580 L212 560 L200 530 L188 560 L154 580 Z");
}

fn hood(c: &mut Cloth, person: &Person) {
    hair_line(c, person);
    c.fabric("M200 14 Q312 56 368 150 Q426 270 398 420 Q384 520 318 566 L82 566 Q16 520 2 420 Q-26 270 32 150 Q88 56 200 14 Z M200 186 Q86 190 72 304 Q68 430 128 496 Q200 548 272 496 Q332 430 328 304 Q314 190 200 186 Z");
    // The deep shade of the opening.
    edge(c, "M200 186 Q86 190 72 304 Q68 430 128 496 Q200 548 272 496 Q332 430 328 304 Q314 190 200 186 Z", 26.0);
    c.stitch("M200 20 Q196 90 200 150", 0.45, 6.0);
}

fn felt_cap(c: &mut Cloth) {
    c.fabric("M70 196 Q56 92 112 44 Q162 4 244 14 Q340 26 356 84 Q362 108 338 124 L330 196 Z");
    c.highlight("M104 138 Q108 66 184 40", 0.4, 11.0);
    let band = c.light.mix([255.0, 241.0, 217.0], 0.35).to_string();
    c.outlined("M52 170 Q200 148 348 170 L344 230 Q200 208 56 230 Z", &band);
    edge(c, "M56 230 Q200 208 344 230", 9.0);
}

fn brimmed(c: &mut Cloth) {
    c.shaded("M-36 206 Q-30 150 200 146 Q430 150 436 206 Q430 250 200 246 Q-30 250 -36 206 Z");
    c.fabric("M92 196 Q90 84 200 80 Q310 84 308 196 Q200 212 92 196 Z");
    c.accent("M92 172 Q200 186 308 172 L308 196 Q200 212 92 196 Z", 0.9);
    c.highlight("M-14 204 Q40 234 180 238", 0.5, 8.0);
}

fn straw(c: &mut Cloth) {
    c.fabric("M-56 214 Q-20 140 200 134 Q420 140 456 214 Q420 262 200 254 Q-20 262 -56 214 Z");
    edge(c, "M-52 218 Q-16 258 200 254 Q416 258 452 218", 12.0);
    c.fabric("M88 190 Q84 56 200 52 Q316 56 312 190 Q200 210 88 190 Z");
    c.shaded("M88 158 Q200 178 312 158 L312 192 Q200 212 88 192 Z");
    edge(c, "M100 100 Q200 78 300 100 M94 132 Q200 112 306 132", 7.0);
    edge(
        c,
        "M0 196 Q40 164 92 156 M400 196 Q360 164 308 156 M40 226 Q200 246 360 226",
        6.0,
    );
}

fn helmet(c: &mut Cloth) {
    c.fabric("M56 214 Q52 50 200 44 Q348 50 344 214 Q200 190 56 214 Z");
    c.highlight("M94 170 Q96 92 176 66", 0.85, 18.0);
    c.panel("M42 192 Q200 160 358 192 L360 232 Q200 204 40 232 Z");
    c.panel("M180 200 L220 200 L214 366 Q200 378 186 366 Z");
    edge(c, "M40 232 Q200 204 360 232 M200 46 L200 170", 9.0);
}

/// Draw one of the village's hats; `false` for the others.
pub(super) fn draw(c: &mut Cloth, hat: Hat, person: &Person) -> bool {
    match hat {
        Hat::Coif => coif(c, person),
        Hat::Kerchief => kerchief(c, person),
        Hat::Headscarf => headscarf(c, person),
        Hat::Hood => hood(c, person),
        Hat::FeltCap => felt_cap(c),
        Hat::Brimmed => brimmed(c),
        Hat::Straw => straw(c),
        Hat::Helmet => helmet(c),
        _ => return false,
    }
    true
}

/// The part of a headscarf or a hood that lies on the shoulders, over the garment.
fn drape(svg: &mut Svg, shirt: Node, person: &Person) {
    let (hat, d) = match person.hat {
        Some(Hat::Headscarf) => (
            Hat::Headscarf,
            "M110 540 Q60 560 20 650 L130 628 L176 566 Z M290 540 Q340 560 380 650 L270 628 L224 566 Z",
        ),
        Some(Hat::Hood) => (
            Hat::Hood,
            "M120 530 Q20 550 -34 652 Q80 626 160 668 L200 604 L240 668 Q320 626 434 652 Q380 550 280 530 Q200 570 120 530 Z",
        ),
        _ => return,
    };
    let color = colour(hat, person);
    let rim = color.mix([34.0, 27.0, 35.0], 0.45);
    let cloth = svg.add(
        shirt,
        "path",
        &[
            ("d", &d),
            ("fill", &color),
            ("stroke", &rim),
            ("stroke-width", &5),
        ],
    );
    svg.set(cloth, "data-layer", "drape");
    let hem = svg.add(
        shirt,
        "path",
        &[
            ("d", &d),
            ("fill", &"none"),
            ("stroke", &rim),
            ("stroke-width", &10),
            ("stroke-linejoin", &"round"),
        ],
    );
    svg.set(hem, "data-layer", "drape-hem");
}

/// Lay the cloth on the shoulders and hide the hair it wraps.
pub(super) fn cover_hair(
    svg: &mut Svg,
    person: &Person,
    shirt: Node,
    [head, hair, back, fall]: [Node; 4],
    id: &str,
) {
    drape(svg, shirt, person);
    let Some(hat) = person.hat else {
        return;
    };
    below_brim(svg, head, [hair, back], id);
    if !wraps(hat) {
        return;
    }
    if hat != Hat::Kerchief {
        beard_over_cloth(svg, head, fall, id);
    }
    // The cloth draws the line of hair at the brow itself; a kerchief lets the rest hang.
    svg.set(hair, "display", "none");
    if hat != Hat::Kerchief {
        svg.set(back, "display", "none");
        hide_plaits(svg, fall);
    }
}

/// Cloth tied under the chin would hide a long beard: what hangs below the chin comes out over it.
fn beard_over_cloth(svg: &mut Svg, head: Node, fall: Node, id: &str) {
    let Some(beard) = svg.find(fall, "beard-fall") else {
        return;
    };
    let clip_id = format!("{id}-below-chin");
    let clip = svg.add(head, "clipPath", &[("id", &clip_id)]);
    svg.add(clip, "path", &[("d", &"M0 496 H400 V700 H0 Z")]);
    let out = svg.add(head, "g", &[("clip-path", &format!("url(#{clip_id})"))]);
    svg.append(out, &[beard]);
}

/// No hair shows above the brim of any hat.
fn below_brim(svg: &mut Svg, head: Node, hair: [Node; 2], id: &str) {
    let clip_id = format!("{id}-below-brim");
    let clip = svg.add(head, "clipPath", &[("id", &clip_id)]);
    // Wide enough for any mirroring or widening of the layer; only the height counts.
    svg.add(clip, "path", &[("d", &"M-2000 196 H2000 V900 H-2000 Z")]);
    for node in hair {
        svg.set(node, "clip-path", format_args!("url(#{clip_id})"));
    }
}
