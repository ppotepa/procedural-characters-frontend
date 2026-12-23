//! What the years and the choice of features do to the measures and colours the portrait is built from.
use crate::character::{Color, Person, Shape};

const GREY: [f64; 3] = [176.0, 170.0, 162.0];
const WHITE: [f64; 3] = [250.0, 249.0, 244.0];

/// A choice outside -1 to 1 is taken as the end.
pub(super) fn shape_of(person: &Person) -> Shape {
    let end = |v: f64| v.clamp(-1.0, 1.0);
    let shape = person.face.shape;
    Shape {
        bridge: end(shape.bridge),
        lips: end(shape.lips),
        eye_tilt: end(shape.eye_tilt),
        chin: end(shape.chin),
        ears: end(shape.ears),
    }
}

/// The person with a child's proportions, an old face's sunken cheeks and the chosen features.
pub(super) fn fitted(source: &Person) -> Person {
    let mut person = source.clone();
    let shape = shape_of(source);
    let age = source.aging;
    let young = age.youth;
    let a = &mut person.anatomy;
    a.eye_half_width *= 1.0 + 0.2 * young;
    a.eye_y += 11.0 * young;
    a.nose_width *= (1.0 - 0.24 * young) * (1.0 - 0.18 * shape.bridge);
    a.nose_length *= (1.0 - 0.16 * young) * (1.0 + 0.3 * shape.bridge);
    a.nose_projection *= (1.0 - 0.14 * young) * (1.0 + 0.36 * shape.bridge);
    a.bridge_height *= 1.0 + 0.7 * shape.bridge;
    a.nose_size += 0.3 * shape.bridge;
    a.mouth_span *= 1.0 - 0.14 * young;
    a.mouth_y -= 10.0 * young;
    a.face_length += 30.0 * shape.chin - 26.0 * young;
    a.chin_scale -= 0.2 * shape.chin + 0.04 * young;
    a.chin_projection += 8.0 * shape.chin;
    a.jaw_angle -= 0.02 * shape.chin;
    a.fat += 0.25 * young - 0.12 * age.cheeks;
    a.cheek_width += 0.03 * young - 0.05 * age.cheeks;
    a.jaw_softness += 0.05 * age.cheeks;
    a.eye_slope += 15.0 * shape.eye_tilt;
    person.face.eyebrow.angle += 9.0 * shape.eye_tilt;
    person
}

fn lightness(color: Color) -> f64 {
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

/// A mark shows clearly from a third on and never hides the face.
pub(super) fn strength(value: f64) -> f64 {
    if value <= 0.0 {
        0.0
    } else {
        0.5 + 0.5 * value.min(1.0)
    }
}

/// The hair: grey at three quarters of the way, on to white through old age, dark when wet.
pub(super) fn hair_color(person: &Person) -> Color {
    let grey = person.aging.grey;
    let white = ((person.aging.lines - 0.2) * 1.25).clamp(0.0, 1.0) * grey;
    let dry = greyed(person.hair_color, (grey / 0.75).min(1.0) * 0.92).mix(WHITE, white);
    let wet = dry.0.map(|v| f64::from(v) * 0.5);
    dry.mix(wet, 0.6 * strength(person.marks.wet))
}

/// The brows grey half as far as the head.
pub(super) fn brow_color(person: &Person) -> Color {
    greyed(person.hair_color, person.aging.grey * 0.5)
}

/// Skin with the blood gone from it goes to a grey pink, as light as itself.
pub(super) fn pale(color: Color, share: f64) -> Color {
    let l = lightness(color);
    color.mix(
        [l * 0.96 + 8.0, l * 0.9 + 8.0, l * 0.9 + 10.0],
        share * 0.85,
    )
}

/// Full lips are deeper in colour, thin ones close to the skin's.
pub(super) fn lip_color(color: Color, person: &Person) -> Color {
    let lips = shape_of(person).lips;
    if lips > 0.0 {
        // A darker tone of the person's own skin, so that full lips do not look painted.
        let skin = person.skin.channels();
        let tone = [skin[0] * 0.62, skin[1] * 0.45, skin[2] * 0.46];
        color.mix(tone, 0.7 * lips)
    } else {
        color.mix(person.skin.channels(), -0.6 * lips)
    }
}
