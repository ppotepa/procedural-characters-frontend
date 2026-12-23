//! The fine choices of the features: how they change the measures, and the lips after they are drawn.
use super::dom::{Node, Svg};
use crate::character::{Color, Person, Shape};

/// A choice outside -1 to 1 is taken as the end.
pub(super) fn clamped(shape: Shape) -> Shape {
    let end = |v: f64| v.clamp(-1.0, 1.0);
    Shape {
        bridge: end(shape.bridge),
        lips: end(shape.lips),
        eye_tilt: end(shape.eye_tilt),
        chin: end(shape.chin),
        ears: end(shape.ears),
    }
}

/// Shape the nose, tilt the eyes with their brows and draw the chin in or out; the mouth stays where it was.
pub(super) fn fit(person: &mut Person) {
    let shape = clamped(person.face.shape);
    let a = &mut person.anatomy;
    a.nose_length *= 1.0 + 0.24 * shape.bridge;
    a.nose_projection *= 1.0 + 0.3 * shape.bridge;
    a.bridge_height *= 1.0 + 0.6 * shape.bridge;
    person.identity.nose_width *= 1.0 - 0.18 * shape.bridge;
    person.face.nose.size = (person.face.nose.size + 0.3 * shape.bridge).max(0.1);
    person.anatomy.eye_slope += 15.0 * shape.eye_tilt;
    person.face.eyebrow.angle += 9.0 * shape.eye_tilt;
    person.anatomy.face_length += 24.0 * shape.chin;
    person.anatomy.chin_shape += 1.3 * shape.chin;
}

/// Thin lips are pressed flat and narrow, full ones stand tall about the line of the mouth.
pub(super) fn lips(shape: Shape) -> [f64; 2] {
    let lips = clamped(shape).lips;
    let [wide, tall] = if lips > 0.0 { [0.24, 1.5] } else { [0.1, 0.6] };
    [1.0 + wide * lips, 1.0 + tall * lips]
}

/// Full lips are deeper in colour, thin ones close to the skin's.
pub(super) fn colour_lips(svg: &mut Svg, mouth: Node, person: &Person) {
    let lips = clamped(person.face.shape).lips;
    if lips == 0.0 {
        return;
    }
    let skin = person.skin.0.map(f64::from);
    let (toward, share) = if lips > 0.0 {
        ([skin[0] * 0.62, skin[1] * 0.45, skin[2] * 0.46], 0.7 * lips)
    } else {
        (skin, -0.55 * lips)
    };
    for node in svg.descendants(mouth) {
        for key in ["fill", "stroke", "stop-color"] {
            if let Some(color) = svg.get(node, key).and_then(Color::parse) {
                svg.set(node, key, color.mix(toward, share));
            }
        }
    }
}
