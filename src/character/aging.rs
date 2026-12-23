//! What the years do to a face, worked out once so that both portraits age alike.
use super::{random_source, Identity};

/// Each share is 0 (young) to 1 (very old).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aging {
    /// Grey in the hair of the crown and the beard.
    pub grey: f64,
    /// Grey at the temples, which comes first.
    pub grey_temples: f64,
    /// How far the hairline has gone back.
    pub recede: f64,
    /// The lines of the forehead, the eyes and the mouth.
    pub lines: f64,
    /// The upper lids come down and the bags show.
    pub lids: f64,
    /// The cheeks sink under the bone and hang at the jaw.
    pub cheeks: f64,
    /// The neck is thinner and its cords show.
    pub neck: f64,
    /// A child's proportions, 1 up to six years and none from seventeen.
    pub youth: f64,
}

fn between(years: f64, from: f64, to: f64) -> f64 {
    let t = ((years - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Aging {
    /// No two people age alike: the person's own phase moves each beginning by a few years.
    pub fn at(years: f64, identity: &Identity) -> Self {
        let mut random = random_source(&format!("aging/{}", identity.phase));
        let mut own = |spread: f64| (random.next() * 2.0 - 1.0) * spread;
        let (grey, recede, skin, flesh) = (own(9.0), own(14.0), own(5.0), own(5.0));
        Self {
            grey: between(years, 44.0 + grey, 70.0 + grey),
            grey_temples: between(years, 34.0 + grey, 54.0 + grey),
            recede: between(years, 32.0 + recede, 84.0 + recede),
            lines: between(years, 34.0 + skin, 74.0 + skin),
            lids: between(years, 42.0 + flesh, 80.0 + flesh),
            cheeks: between(years, 46.0 + flesh, 82.0 + flesh),
            neck: between(years, 48.0 + skin, 80.0 + skin),
            youth: 1.0 - between(years, 6.0, 17.0),
        }
    }
}
