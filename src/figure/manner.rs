//! How a person moves because of who they are: their calling, their years and their build, beside what is only their own.
use super::actor::Actor;
use super::math::step;
use super::person::{Bearing, Person};

/// Shares of the usual for `tempo`, `stride`, `swing` (of the arms), `bounce`, `sway` (of the hips) and `vary` (how unlike
/// two steps are); radians by which `back`, `chest` and `head` bend forward and the `toes` turn out; leg lengths by which
/// the feet stand apart (`wide`) and the hands hang from the body (`arms`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Manner {
    pub tempo: f64,
    pub stride: f64,
    pub swing: f64,
    pub bounce: f64,
    pub sway: f64,
    pub vary: f64,
    pub back: f64,
    pub chest: f64,
    pub head: f64,
    pub toes: f64,
    pub wide: f64,
    pub arms: f64,
}
impl Manner {
    const NONE: Manner = Manner {
        tempo: 0.0,
        stride: 0.0,
        swing: 0.0,
        bounce: 0.0,
        sway: 0.0,
        vary: 0.0,
        back: 0.0,
        chest: 0.0,
        head: 0.0,
        toes: 0.0,
        wide: 0.0,
        arms: 0.0,
    };

    /// What a calling adds to the usual.
    fn of_calling(bearing: Bearing) -> Manner {
        match bearing {
            Bearing::Plain => Self::NONE,
            Bearing::Guard => Manner {
                tempo: -0.04,
                stride: 0.1,
                chest: -0.08,
                sway: -0.4,
                vary: -0.5,
                toes: 0.05,
                ..Self::NONE
            },
            Bearing::Labourer => Manner {
                tempo: -0.07,
                stride: 0.04,
                back: 0.06,
                head: -0.03,
                swing: 0.2,
                sway: 0.35,
                wide: 0.035,
                toes: 0.06,
                ..Self::NONE
            },
            Bearing::Trader => Manner {
                tempo: 0.08,
                chest: -0.03,
                swing: 0.15,
                bounce: 0.15,
                ..Self::NONE
            },
            Bearing::Scholar => Manner {
                tempo: -0.06,
                stride: -0.15,
                back: 0.04,
                head: 0.06,
                swing: -0.45,
                sway: -0.2,
                bounce: -0.2,
                ..Self::NONE
            },
            Bearing::Proud => Manner {
                tempo: -0.1,
                stride: 0.07,
                chest: -0.1,
                head: -0.05,
                swing: -0.1,
                sway: 0.15,
                toes: 0.1,
                ..Self::NONE
            },
        }
    }

    /// A child steps fast and springy and never twice alike, the old keep the arms still; broad shoulders carry the arms
    /// further out, broad hips sway more, a heavy body stands wider. `m` is how much people differ in their movement.
    pub fn new(person: &Person, m: f64) -> Manner {
        let c = Self::of_calling(person.bearing);
        let (young, old) = (person.young(), step(50.0, 82.0, person.age));
        let hips = person.hips - person.shoulders;
        let fat = (person.build - 1.05).max(0.0);
        Manner {
            tempo: m * (c.tempo + 0.22 * young),
            stride: m * c.stride,
            swing: 1.0 + m * (c.swing + 0.25 * young - 0.4 * old),
            bounce: (1.0 + m * (c.bounce + 0.5 * young - 0.5 * old)).max(0.2),
            sway: 1.0 + m * (c.sway + 3.0 * hips + 0.6 * fat),
            vary: 1.0 + m * (c.vary + 0.7 * young + 0.3 * old),
            back: m * c.back,
            chest: m * c.chest,
            head: m * c.head,
            toes: m * c.toes,
            wide: m * (c.wide + 0.12 * fat),
            arms: m * (0.35 * (-hips).max(0.0) + 0.1 * fat),
        }
    }
}
impl Actor<'_> {
    pub fn manner(&self) -> Manner {
        Manner::new(self.person, self.style.manner)
    }
}
