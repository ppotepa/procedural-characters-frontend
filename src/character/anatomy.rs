//! Facial proportions, resolved once per person. Offsets are in units of the unposed frontal portrait.
use super::{random_source, Face, Gender, Head, Identity};
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anatomy {
    pub cranial_shape: f64,
    pub jaw_shape: f64,
    pub cheek_shape: f64,
    pub midface_shape: f64,
    pub chin_shape: f64,
    pub skull_width: f64,
    pub chin_scale: f64,
    pub cheek_width: f64,
    pub temple_width: f64,
    pub jaw_angle: f64,
    pub face_length: f64,
    pub nose_projection: f64,
    pub midface_projection: f64,
    pub chin_projection: f64,
    pub occiput_shape: f64,
    pub bridge_span: f64,
    pub orbital_depth: f64,
    pub jaw_softness: f64,
    pub bridge_height: f64,
    pub cheek_height: f64,
    pub cant: f64,
    pub brow: f64,
    pub root: f64,
    pub arch: f64,
    pub rim_slope: f64,
    /// 1 for a woman's face, 0 for a man's.
    pub delicate: f64,
    pub fat: f64,
    pub jaw_width: f64,
    pub eye_spacing: f64,
    pub eye_half_span: f64,
    pub eye_half_width: f64,
    pub eye_y: f64,
    pub eye_skew: f64,
    pub eye_width: f64,
    pub eye_slope: f64,
    pub lid_skew: f64,
    pub eye_size: f64,
    pub wide: bool,
    pub nose_flip: bool,
    pub nose_size: f64,
    pub nose_width: f64,
    pub nose_length: f64,
    pub nose_x: f64,
    pub nose_y: f64,
    pub mouth_span: f64,
    pub mouth_width: f64,
    pub mouth_y: f64,
}

impl Anatomy {
    pub(super) fn new(identity: &Identity, face: &Face, gender: Gender) -> Self {
        let mut random = random_source(&format!("planes/{}", identity.phase));
        let mut rng = || random.next();
        let delicate = if gender == Gender::Female { 1.0 } else { 0.0 };
        let square = match face.head {
            Head::Square => 1.0,
            Head::Narrow => -1.0,
            _ => 0.0,
        };
        let fat = face.fatness - 0.46;
        let cranial_shape = 2.0 * rng() - 1.0;
        let mut related = |own: f64, free: f64| {
            ((own * cranial_shape + free * (2.0 * rng() - 1.0) + 1.0) / 2.0).clamp(0.0, 1.0) * 2.0
                - 1.0
        };
        let jaw_shape = related(0.62, 0.78);
        let cheek_shape = related(0.55, 0.84);
        let midface_shape = related(0.52, 0.85);
        let chin_shape = 0.58 * jaw_shape + 0.42 * cranial_shape;
        let face_length = (rng() - 0.5) * 21.0 - 14.0 * delicate;
        let bridge_span = 14.0 + 6.0 * rng();
        let orbital_depth = 9.0 + 4.0 * rng() - delicate * 1.4;
        let bridge_height = 22.0 + 8.0 * rng();
        let cheek_height = 5.0 + 4.0 * rng();
        let cant = (rng() - 0.5) * 5.0;
        let (brow, root, arch) = (rng(), rng(), rng());
        let rim_slope = 0.23 + 0.08 * rng();
        let eye_spacing = identity.spacing * 0.70 + cranial_shape * 3.2;
        let eye_half_span = 59.0 + eye_spacing;
        let wide = face.nose.wide;
        let nose_size = face.nose.size;
        Self {
            cranial_shape,
            jaw_shape,
            cheek_shape,
            midface_shape,
            chin_shape,
            skull_width: 0.974 + 0.074 * cranial_shape + fat * 0.108 - 0.012 * delicate,
            chin_scale: 0.94 + 0.13 * chin_shape,
            // Fullness only adds a shallow, broad roll: a low draw cannot cut a groove into the face.
            cheek_width: 0.011 + 0.024 * (0.5 + 0.5 * cheek_shape),
            temple_width: 0.014 + 0.018 * (0.5 + 0.5 * cranial_shape),
            jaw_angle: 0.04 * jaw_shape,
            face_length,
            nose_projection: 0.93 + 0.085 * midface_shape - 0.09 * delicate,
            midface_projection: 3.5 + 2.7 * (0.5 + 0.5 * midface_shape),
            chin_projection: 3.0 + 4.5 * (0.5 + 0.5 * chin_shape),
            occiput_shape: 0.045 * cranial_shape,
            bridge_span,
            orbital_depth,
            jaw_softness: 0.041 * square - 0.069 * delicate,
            bridge_height,
            cheek_height,
            cant,
            brow,
            root,
            arch,
            rim_slope,
            delicate,
            fat,
            jaw_width: identity.jaw_width,
            eye_spacing,
            eye_half_span,
            eye_half_width: (27.78 + 0.38 * (eye_half_span.abs() - 59.0))
                * (1.0 + 0.61 * (identity.eye_width - 1.0)),
            eye_y: identity.eye_y,
            eye_skew: identity.eye_skew,
            eye_width: identity.eye_width,
            eye_slope: 1.8 + 3.8 * (identity.phase * TAU).sin(),
            lid_skew: identity.lid_skew,
            eye_size: face.eye_size,
            wide,
            nose_flip: face.nose.flip,
            nose_size,
            nose_width: (if wide { 1.17 } else { 0.96 })
                * (0.42 + 0.65 * nose_size)
                * identity.nose_width,
            nose_length: (if wide { 0.91 } else { 1.04 }) * (0.46 + 0.6 * nose_size),
            nose_x: identity.nose_x,
            nose_y: identity.nose_y,
            // The neutral mouth as a fraction of the full outer eye span.
            mouth_span: 0.55
                * (1.0 + 0.71 * (identity.mouth_width - 1.0))
                * (1.0 + 0.042 * cranial_shape + 0.023 * jaw_shape),
            mouth_width: identity.mouth_width,
            mouth_y: identity.mouth_y,
        }
    }
}
