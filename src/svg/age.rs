//! What the years do to the flat portrait. Every share comes from `person.aging`, which the game may set
//! itself; flat areas of clear contrast, for the picture is reduced to few colours.
use super::dom::{Node, Svg};
use crate::character::{Color, Cut, Person};
use std::fmt::Write;

const GREY: [f64; 3] = [176.0, 170.0, 162.0];
const WHITE: [f64; 3] = [250.0, 249.0, 244.0];
const SHADE: [f64; 3] = [92.0, 44.0, 44.0];

pub(super) fn lightness(color: Color) -> f64 {
    let [r, g, b] = color.channels();
    0.3 * r + 0.59 * g + 0.11 * b
}

/// Toward the grey of age; hair that is as light already stays.
pub(super) fn greyed(hair: Color, share: f64) -> Color {
    if lightness(hair) >= lightness(Color(GREY.map(|c| c as u8))) {
        hair
    } else {
        hair.mix(GREY, share)
    }
}

/// Grey the hair and give a child its proportions, before anything is drawn.
pub(super) fn fit(person: &mut Person) {
    // A grey head is wholly grey at three quarters, and goes on to white through old age.
    let grey = person.aging.grey;
    let white = ((person.aging.lines - 0.2) * 1.25).clamp(0.0, 1.0) * grey;
    person.hair_color = greyed(person.hair_color, (grey / 0.75).min(1.0) * 0.92).mix(WHITE, white);
    let young = person.aging.youth;
    if young > 0.0 {
        let id = &mut person.identity;
        id.eye_width *= 1.0 + 0.2 * young;
        id.eye_y += 14.0 * young;
        id.nose_y += 4.0 * young;
        id.nose_width *= 1.0 - 0.24 * young;
        id.mouth_width *= 1.0 - 0.14 * young;
        id.mouth_y -= 12.0 * young;
        person.anatomy.face_length -= 26.0 * young;
        person.anatomy.chin_shape -= 0.6 * young;
        person.face.fatness = (person.face.fatness + 0.3 * young).min(1.0);
    }
}

/// The brows grey half as far as the head.
pub(super) fn grey_brows(svg: &mut Svg, brows: [Node; 2], own: Color, person: &Person) {
    let color = greyed(own, person.aging.grey * 0.5);
    for brow in brows {
        for path in svg.all(brow, "path") {
            svg.set(path, "fill", color);
        }
    }
}

fn stroke(
    svg: &mut Svg,
    parent: Node,
    name: &str,
    d: &str,
    color: Color,
    [width, opacity]: [f64; 2],
) {
    let node = svg.add(
        parent,
        "path",
        &[
            ("d", &d),
            ("fill", &"none"),
            ("stroke", &color),
            ("stroke-width", &width),
            ("stroke-linecap", &"round"),
        ],
    );
    svg.set(node, "data-layer", name);
    svg.opacity(node, opacity);
}

/// Lines, bags and sunken cheeks on the skin.
pub(super) fn draw_skin(svg: &mut Svg, surface: Node, person: &Person) {
    let age = &person.aging;
    let shade = person.skin.mix(SHADE, 0.5);
    let i = &person.identity;
    let eye = 320.0 + i.eye_y;
    let eyes = [140.0 - i.spacing, 260.0 + i.spacing];
    if age.lines > 0.05 {
        let strength = 0.3 + 0.6 * age.lines;
        let brow = 222.0 + i.eye_y * 0.5;
        let forehead = format!(
            "M146 {brow} Q200 {} 254 {brow} M160 {} Q200 {} 240 {}",
            brow - 13.0,
            brow - 27.0,
            brow - 38.0,
            brow - 27.0
        );
        stroke(
            svg,
            surface,
            "age-forehead",
            &forehead,
            shade,
            [9.0, strength * age.lines],
        );
        let folds = "M168 388 Q146 410 148 442 M232 388 Q254 410 252 442";
        stroke(
            svg,
            surface,
            "age-folds",
            folds,
            shade,
            [6.0, 0.7 * strength],
        );
        let feet = format!(
            "M{} {eye} l-18 -7 M{} {} l-17 9 M{} {eye} l18 -7 M{} {} l17 9",
            eyes[0] - 36.0,
            eyes[0] - 36.0,
            eye + 9.0,
            eyes[1] + 36.0,
            eyes[1] + 36.0,
            eye + 9.0
        );
        stroke(svg, surface, "age-eyes", &feet, shade, [8.0, strength]);
    }
    if age.lids > 0.05 {
        let bags = eyes
            .map(|x| format!("M{} {} q28 22 56 0 ", x - 28.0, eye + 19.0))
            .concat();
        stroke(
            svg,
            surface,
            "age-bags",
            &bags,
            shade,
            [9.0, 0.3 + 0.6 * age.lids],
        );
    }
    if age.cheeks > 0.05 {
        let under = "M92 376 Q112 420 162 438 Q122 442 98 420 Z M308 376 Q288 420 238 438 Q278 442 302 420 Z";
        let node = svg.add(surface, "path", &[("d", &under), ("fill", &shade)]);
        svg.set(node, "data-layer", "age-cheeks");
        svg.opacity(node, 0.6 * age.cheeks);
    }
}

/// Two cords down a thin neck.
pub(super) fn draw_neck(svg: &mut Svg, neck: Node, person: &Person) {
    let share = person.aging.neck;
    if share > 0.05 {
        let cords = "M172 506 Q184 540 190 578 M228 506 Q216 540 210 578";
        let shade = person.skin.mix(SHADE, 0.5);
        stroke(svg, neck, "age-neck", cords, shade, [11.0, 0.8 * share]);
    }
}

/// Cuts short and loose enough to show the hairline going back.
fn shows_hairline(person: &Person) -> bool {
    use Cut::*;
    person.hat.is_none()
        && matches!(
            person.cut,
            Crop | Buzz | SidePart | Pixie | Curls | CloseCurls | Undercut
        )
}

/// Open two bays at the temples, as deep as the hairline has gone back, with a point left between them.
pub(super) fn recede(svg: &mut Svg, hair: Node, defs: Node, person: &Person, id: &str) {
    let share = person.aging.recede;
    if share <= 0.12 || !shows_hairline(person) {
        return;
    }
    let top = 214.0 - 58.0 * share;
    let bays = format!(
        "M236 262 Q226 {top} 270 {top} Q316 {top} 310 262 Z M164 262 Q174 {top} 130 {top} Q84 {top} 90 262 Z"
    );
    let mask_id = format!("{id}-recede");
    let mask = svg.add(
        defs,
        "mask",
        &[
            ("id", &mask_id),
            ("maskUnits", &"userSpaceOnUse"),
            ("x", &-200),
            ("y", &-100),
            ("width", &800),
            ("height", &800),
        ],
    );
    let all = "M-200 -100 H600 V700 H-200 Z";
    svg.add(mask, "path", &[("d", &all), ("fill", &"#fff")]);
    svg.add(mask, "path", &[("d", &bays), ("fill", &"#000")]);
    svg.set(hair, "mask", format_args!("url(#{mask_id})"));
}

/// Grey comes first to the temples: a few thin strands that follow the hair above and before the ears, cut
/// to the painted hair so that a cut with none there shows none. A grey head is one colour.
pub(super) fn temples(svg: &mut Svg, hair: Node, own: Color, person: &Person, id: &str) {
    let share = person.aging.grey_temples * (1.0 - person.aging.grey / 0.75).max(0.0);
    if share <= 0.05 || person.hat.is_some() {
        return;
    }
    let mask = format!("url(#{id}-strands-front)");
    let group = svg.layer("g", "grey-temples", &[("mask", &mask)]);
    svg.append(hair, &[group]);
    let mut d = String::new();
    for side in [-1.0, 1.0] {
        // Each falls with the hair from the upper temple to before the ear.
        for [x, y, bend, fall, end, low] in [
            [108.0, 186.0, 132.0, 204.0, 136.0, 240.0],
            [122.0, 204.0, 138.0, 232.0, 136.0, 274.0],
            [112.0, 222.0, 126.0, 248.0, 128.0, 292.0],
            [134.0, 218.0, 146.0, 246.0, 142.0, 286.0],
        ] {
            let at = |from_middle: f64| 200.0 + side * from_middle;
            let _ = write!(d, "M{} {y} Q{} {fall} {} {low} ", at(x), at(bend), at(end));
        }
    }
    stroke(
        svg,
        group,
        "grey-strands",
        &d,
        greyed(own, 0.95),
        [4.5, 0.85 * share],
    );
}
