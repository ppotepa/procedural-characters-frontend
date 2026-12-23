//! Facial actions shared by the flat and the solid portrait, in head-local units.
use super::{Gender, Person, Pose};

fn unit(t: f64) -> f64 {
    t.clamp(0.0, 1.0)
}
fn bell(t: f64) -> f64 {
    (-t * t).exp()
}

#[derive(Clone, Copy, Debug)]
pub struct CheekAction {
    pub cheek: f64,
    pub corner: f64,
    pub drive: f64,
    pub frown: f64,
    pub cheek_lift: f64,
}

/// The cheek of one side: image-left (-1) or right (1).
pub fn cheek_action(pose: &Pose, sign: f64) -> CheekAction {
    let smile = (pose.smile / 100.0).clamp(-1.0, 1.0);
    let cheek = unit(pose.cheek_of(sign) / 100.0);
    let corner = (pose.corner_of(sign) / 100.0).clamp(-1.0, 1.0);
    let (lifted, lowered) = (smile.max(0.0), (-smile).max(0.0));
    CheekAction {
        cheek,
        corner,
        drive: unit(0.58 * cheek + 0.23 * lifted + 0.36 * corner.max(0.0)),
        frown: unit(0.24 * lowered + 0.14 * (-corner).max(0.0)),
        cheek_lift: unit(0.72 * cheek + 0.20 * lifted + 0.30 * corner.max(0.0) - 0.18 * lowered),
    }
}

pub fn lid_slope(person: &Person, sign: f64) -> f64 {
    let a = &person.anatomy;
    1.95 + (a.eye_slope - 1.8) * 2.1 / 3.8 + a.eye_skew * sign * 0.18
}

/// The upper and lower lid as a function of t, from the tear duct (-1) to the temple (1). `follow` is the vertical
/// displacement of the gaze. Both lids meet on one curve in a complete blink.
pub fn lid_bounds(
    person: &Person,
    pose: &Pose,
    sign: f64,
    cy: f64,
    follow: f64,
    blink: f64,
    cheek_lift: f64,
) -> impl Fn(f64) -> [f64; 2] {
    const CLOSED: f64 = 0.987;
    let a = &person.anatomy;
    let slope = lid_slope(person, sign);
    let cheek = unit((pose.smile / 100.0).max(cheek_lift));
    let size = a.eye_size
        * if person.gender == Gender::Female {
            1.09
        } else {
            1.0
        };
    let opening = (1.0 + (pose.lids + a.lid_skew * sign) / 125.0).clamp(0.15, 1.52) * size;
    let narrowed = unit((1.0 - opening) / 0.65);
    let squint = cheek * narrowed * narrowed * (3.0 - 2.0 * narrowed);
    let closure = unit(blink / CLOSED);
    move |t| {
        let w = (1.0 - t * t).max(0.0);
        let seam = cy + 1.6 - t * slope + 1.5 * bell((t + 0.86) / 0.13)
            - 4.5 * squint * w * (1.0 + 0.25 * t);
        let aperture = opening * w.powf(0.32 * squint);
        let notch = 1.0 - 0.4 * bell((t + 0.81) / 0.14);
        let upper =
            seam - 12.18 * aperture * w.powf(0.84) * (1.0 - 0.26 * t) * notch + follow * w * 0.34;
        let lower = seam
            + (8.15 - 3.0 * cheek) * aperture * w.powf(0.95) * (1.0 + 0.26 * t)
            + follow * w * 0.19;
        // The upper lid travels farther than the lower one.
        let gap = (lower - upper).max(0.0);
        let closed = upper + 0.76 * gap;
        [
            closed - 0.76 * gap * (1.0 - closure),
            closed + 0.24 * gap * (1.0 - closure),
        ]
    }
}

/// The frontal mouth in portrait coordinates.
#[derive(Clone, Copy, Debug)]
pub struct MouthLandmarks {
    pub closure: f64,
    pub rounding: f64,
    pub bite: f64,
    pub tongue: f64,
    pub half: f64,
    pub left: f64,
    pub right: f64,
    pub gap: f64,
    pub upper_mid: f64,
    pub lower_mid: f64,
}

/// `width` is the style's scale of the mouth.
pub fn mouth_landmarks(pose: &Pose, width: f64) -> MouthLandmarks {
    let closure = unit(pose.seal / 100.0);
    let rounding = unit(pose.round / 100.0);
    let bite = unit(pose.bite / 100.0);
    let tongue = unit(pose.tongue / 100.0);
    let gape = unit(pose.open / 100.0);
    let jaw = unit(pose.jaw() / 100.0);
    let half = (35.0 + pose.smile * 0.067 + pose.spread * 0.12 - pose.round * 0.205)
        .clamp(11.0, 57.0)
        * width;
    let center = 436.0 + jaw * 4.0;
    let corner = |lift: f64| 436.0 + jaw * 3.0 - pose.smile * 0.155 - lift * 0.11;
    let natural = gape * (16.0 + 34.0 * gape + 9.0 * jaw + 12.0 * rounding);
    let gap = (1.0 - closure)
        * (natural * (1.0 - bite * 0.59))
            .max(11.0 * bite)
            .max(6.0 * tongue);
    let upper_mid = center - gap * (0.30 + 0.16 * rounding + 0.13 * bite);
    MouthLandmarks {
        closure,
        rounding,
        bite,
        tongue,
        half,
        left: corner(pose.corner_left),
        right: corner(pose.corner_right),
        gap,
        upper_mid,
        lower_mid: upper_mid + gap,
    }
}
