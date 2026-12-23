//! The two vermilion surfaces and the opening between them, fitted to one head and pose.
use super::head::Head;
use super::mesh::unit;
use crate::character::{mouth_landmarks, Gender, MouthLandmarks, Person, Pose};
use std::f64::consts::PI;

pub(super) const LIP_SEGMENTS: usize = 48;

/// A Gaussian of unit width.
pub(super) fn exp(x: f64) -> f64 {
    (-x * x).exp()
}

/// One vertical section through the mouth.
#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub x: f64,
    pub top: f64,
    pub bottom: f64,
    pub w: f64,
    pub upper: f64,
    pub lower: f64,
}

pub(super) struct Lips<'a> {
    pub half: f64,
    pub lip: MouthLandmarks,
    head: &'a Head,
    offset: f64,
    stretch: f64,
    puff: f64,
    open: f64,
    raise: f64,
    nose_base: f64,
    chin: f64,
}

impl<'a> Lips<'a> {
    pub fn new(head: &'a Head, person: &Person, pose: &Pose) -> Self {
        let lip = mouth_landmarks(pose, 1.04);
        let fullness = 0.87
            + 0.16 * (person.identity.phase * 2.0 * PI).sin()
            + if person.gender == Gender::Female {
                0.23
            } else {
                0.0
            };
        let spread = unit(pose.spread / 100.0);
        let smile = unit(pose.smile / 100.0);
        let tension = unit(pose.tension / 100.0);
        let stretch = 1.0 - 0.12 * spread - 0.085 * smile - 0.18 * tension;
        // A laughing upper lip rises over the fixed incisors; a sealed, bitten or tightly rounded mouth
        // does not separate.
        let show = unit(pose.teeth.unwrap_or(100.0) / 100.0);
        let raise = 7.6
            * smile
            * show
            * unit(lip.gap / 16.0)
            * (1.0 - lip.bite)
            * (1.0 - lip.rounding)
            * (1.0 - lip.closure);
        // Thin lips are flat and narrow, full ones stand tall.
        let choice = super::years::shape_of(person).lips;
        let [wide, tall] = if choice > 0.0 {
            [0.2, 0.7]
        } else {
            [0.1, 0.55]
        };
        Self {
            half: lip.half * head.mouth.scale * (1.0 + wide * choice),
            head,
            offset: head.mouth.y - 436.0,
            stretch,
            puff: (1.0 + tall * choice)
                * fullness
                * stretch
                * (1.0 - 0.28 * lip.closure)
                * (1.0 + 0.18 * lip.rounding),
            open: unit(lip.gap / 42.0),
            raise,
            nose_base: head.nose.y + 20.0 * head.nose.length,
            chin: head.point(0.5, 1.0)[1],
            lip,
        }
    }

    pub fn bounds(&self, u: f64) -> Bounds {
        let lip = &self.lip;
        let t = 2.0 * u - 1.0;
        let r = t.abs();
        let w = (1.0 - t * t).max(0.0);
        let x = self.head.mouth.x + t * self.half;
        let corner = if t < 0.0 { lip.left } else { lip.right };
        let shape = w.powf(0.82 - 0.23 * lip.rounding);
        let bow = (0.85 * exp(t / 0.18) - 0.59 * exp((r - 0.31) / 0.17)) * (1.0 - 0.36 * self.open);
        let raw_top = self.offset + corner + (lip.upper_mid - corner) * shape + bow * w;
        let raw_bottom = raw_top + lip.gap * w.powf(0.72 - 0.18 * lip.rounding);
        let lobe = exp((r - 0.29) / 0.22);
        let upper = (7.1 + 2.6 * lobe + 1.25 * self.open) * self.puff * w.powf(0.71);
        let lower = (9.9 + 1.7 * self.open) * self.puff * w.powf(0.68);
        // At combined maximal gape and rounding, respect the local philtrum and chin.
        let top = (raw_top - self.raise * w).max(self.nose_base + upper + 2.0 - 14.0 * r * r);
        let bottom = if lip.gap == 0.0 {
            top
        } else {
            top.max(raw_bottom.min(self.chin - lower - 9.0))
        };
        Bounds {
            x,
            top,
            bottom,
            w,
            upper,
            lower,
        }
    }

    /// The depth of the visible seam over the skin. Both lips meet when sealed; a labiodental bite tucks
    /// only the lower lip inwards.
    pub fn rim(&self, b: Bounds, sign: f64) -> f64 {
        let part = unit((b.bottom - b.top) / 8.0);
        let projection = (3.9 + self.lip.rounding * 5.2 + 0.65 * self.open) * self.stretch;
        let tuck = if sign > 0.0 {
            part * (0.6 + self.lip.bite * 2.35)
        } else {
            0.0
        };
        0.25 + b.w.sqrt() * (projection - tuck)
    }

    /// v=0 is the lip seam, v=1 the skin.
    pub fn surface(&self, u: f64, v: f64, sign: f64) -> [f64; 3] {
        let b = self.bounds(u);
        let lower = sign > 0.0;
        let edge = if lower { b.bottom } else { b.top };
        let height = if lower { b.lower } else { b.upper };
        // Start near tangent to the opening, then round the vermilion out and ease it back into the skin.
        let travel = v * (0.28 + v * (1.44 - 0.72 * v));
        let y = edge + sign * height * travel;
        let fall = 1.0 - v * v * (3.0 - 2.0 * v);
        let arc = 6.75 * v * (1.0 - v).powi(2);
        let roll =
            (if lower { 3.7 } else { 3.05 }) * (self.puff * b.w).sqrt() * (1.0 + 0.24 * self.open);
        let z = self.head.depth(b.x, y) + 0.25 + (self.rim(b, sign) - 0.25) * fall + roll * arc;
        [b.x, y, z]
    }
}
