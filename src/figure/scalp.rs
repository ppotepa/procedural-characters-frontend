//! Where hair grows on a head: the hairline of a cut, what is shaven of it, and how far the head has gone bald.
use super::hair::{line, worn};
use super::hairdo::{Hairdo, Shave};
use super::math::{clamp, mix, noise, step, RAD};
use super::person::Person;

/// The skin under the hair: where it shows roots, and how much of the skin is seen through them.
#[derive(Clone, Copy, Debug)]
pub struct Scalp {
    cut: Hairdo,
    pub thin: f64,
}
impl Scalp {
    /// How many degrees a place lies inside what has roots; none are where that is not above 0.
    pub fn inside(&self, d: f64, lat: f64) -> f64 {
        let edge = rooted(&self.cut, d, lat);
        // where hair has gone, its roots are painted no further than the mass over them is thick
        if self.cut.gone > 0.0 {
            let full = Hairdo {
                gone: 0.0,
                ..self.cut
            };
            if rooted(&full, d, lat) - edge > 0.5 {
                return edge - 3.0;
            }
        }
        edge
    }
}

/// What of the head is under hair, for the skin beneath it, and what presses on it.
#[derive(Clone, Debug)]
pub struct Growth {
    pub scalp: Scalp,
}
impl Growth {
    pub fn new(person: &Person) -> Self {
        let cut = worn(person);
        // where part of the head is shaven the skin is seen through what is left of it
        let thin = match cut.shave {
            Shave::None => cut.skin,
            _ => cut.stubble,
        };
        Self {
            scalp: Scalp { cut, thin },
        }
    }
}

/// The hairline of a cut as it grows, at a longitude away from the front: its latitude, both in degrees.
pub fn natural(cut: &Hairdo, d: f64) -> f64 {
    let [front, side, nape] = cut.line;
    line(d, front, side, nape) + cut.temples * step(24.0, 38.0, d) * (1.0 - step(38.0, 56.0, d))
        - cut.peak * (1.0 - d / 17.0).max(0.0)
}

/// The tuft that is left over the brow: its middle, as a latitude, and its radius, in degrees.
const TUFT: [f64; 2] = [61.0, 21.0];

/// The line over which the hair of a cut is longer than its roots.
pub fn low(cut: &Hairdo, d: f64) -> f64 {
    let [middle, wide] = TUFT;
    match cut.shave {
        Shave::Sides => line(d, cut.line[0], cut.shave_to, cut.shave_to - 4.0),
        Shave::Nape => natural(cut, d).max(mix(-90.0, cut.shave_to, step(96.0, 126.0, d))),
        // the lower edge of the tuft, and beside it the wreath
        Shave::Tuft if d < 30.0 => middle - (wide * wide - (d * 0.5).powi(2)).max(0.0).sqrt(),
        Shave::Tuft => mix(
            mix(34.0, 4.0, step(40.0, 74.0, d)),
            -26.0,
            step(96.0, 126.0, d),
        ),
        _ => natural(cut, d),
    }
}

/// The line under which it is, where the top of the head is shaven.
fn high(cut: &Hairdo, d: f64) -> Option<f64> {
    match cut.shave {
        Shave::Crown => Some(mix(cut.shave_to, cut.shave_to + 6.0, step(60.0, 110.0, d))),
        Shave::Tuft => Some(mix(
            mix(6.0, 20.0, step(52.0, 80.0, d)),
            34.0,
            step(90.0, 130.0, d),
        )),
        _ => None,
    }
}

/// How many degrees a place lies inside the round patch of a tuft.
fn tuft(d: f64, lat: f64) -> f64 {
    let [middle, wide] = TUFT;
    let ((y, r), (my, mr)) = ((lat * RAD).sin_cos(), (middle * RAD).sin_cos());
    let cos = y * my + r * mr * (d * RAD).cos();
    wide - clamp(cos, -1.0, 1.0).acos() / RAD
}

/// The value of one of the eight stages of going bald, and between two of them.
fn stage(table: [f64; 8], bald: f64) -> f64 {
    let s = clamp(bald, 0.0, 7.0);
    let i = (s.floor() as usize).min(6);
    mix(table[i], table[i + 1], s - i as f64)
}

/// How many degrees a place lies inside a line `low` and under a line `high` on a head that has gone bald so far: the
/// brow and the temples go back, a bare spot grows on the crown, the two meet, and at last a wreath is left.
fn within(low: f64, high: Option<f64>, bald: f64, d: f64, lat: f64) -> f64 {
    let mut edge = lat - low;
    if let Some(high) = high {
        edge = edge.min(high - lat);
    }
    if bald > 0.0 {
        let brow = stage([0.0, 0.0, 2.0, 5.0, 9.0, 16.0, 30.0, 60.0], bald);
        let temples = stage([0.0, 3.0, 9.0, 16.0, 22.0, 30.0, 40.0, 60.0], bald);
        let back = mix(brow, temples, step(8.0, 34.0, d)) * (1.0 - step(50.0, 78.0, d));
        let top = stage([120.0, 120.0, 120.0, 120.0, 82.0, 64.0, 46.0, 28.0], bald);
        let spot = stage([0.0, 0.0, 0.0, 10.0, 18.0, 26.0, 36.0, 48.0], bald);
        // the crown lies behind the top of the head
        let (crown, at) = ([180.0 * RAD, 62.0 * RAD], [d * RAD, lat * RAD]);
        let cos =
            at[1].sin() * crown[1].sin() + at[1].cos() * crown[1].cos() * (at[0] - crown[0]).cos();
        let from_crown = clamp(cos, -1.0, 1.0).acos() / RAD;
        // where two ways of going bald meet, their edges run into one another with no sharp bay or tongue left
        for other in [lat - low - back, top - lat, from_crown - spot] {
            edge -= (10.0 - (edge - other).abs()).max(0.0).powi(2) / 40.0;
            edge = edge.min(other);
        }
        // hair does not go in a ruled line: the edge of what is left wanders, slowly
        let uneven = noise(d * 0.042 + 7.0, lat * 0.042) - 0.5;
        edge += 9.0 * uneven * step(0.0, 2.0, bald) * (1.0 - step(0.0, 12.0, edge.abs()));
    }
    edge
}

/// How many degrees a place lies inside the hair of a cut that is longer than its roots; none of it grows where that
/// is not above 0.
pub fn inside(cut: &Hairdo, d: f64, lat: f64) -> f64 {
    if cut.shave == Shave::Tuft {
        // the wreath has no place over the brow: there its two lines have crossed
        let wreath = within(low(cut, d.max(30.0)), high(cut, d), cut.gone, d, lat);
        let patch = tuft(d, lat).min(within(natural(cut, d), None, cut.gone, d, lat));
        return wreath.max(patch);
    }
    let edge = within(low(cut, d), high(cut, d), cut.gone, d, lat);
    match cut.shave {
        // a strip over the top: as far to either side of the middle as it is wide
        Shave::Strip => {
            let aside = clamp((lat * RAD).cos() * (d * RAD).sin(), -1.0, 1.0).asin() / RAD;
            edge.min(cut.shave_to - aside)
        }
        _ => edge,
    }
}

/// Whether a longitude, to the person's left of the face, is on the shaven side of a head shaven on one side: the side
/// the hair is not combed to.
pub fn shaven_side(cut: &Hairdo, lon: f64) -> bool {
    cut.shave == Shave::OneSide && lon * if cut.side < 0.0 { 1.0 } else { -1.0 } > 0.0
}

/// `low` on the side a longitude lies on: the two differ only where one side of the head is shaven. The line of that
/// shave runs from the temple back over the ear and comes down behind it to the hairline of the nape.
pub fn low_at(cut: &Hairdo, lon: f64) -> f64 {
    let d = lon.abs();
    if !shaven_side(cut, lon) {
        return low(cut, d);
    }
    let shave = mix(cut.shave_to, cut.line[2] - 6.0, step(86.0, 172.0, d));
    natural(cut, d).max(mix(-90.0, shave, step(20.0, 38.0, d)))
}

/// `inside` on the side a longitude lies on.
pub fn inside_at(cut: &Hairdo, lon: f64, lat: f64) -> f64 {
    if shaven_side(cut, lon) {
        within(low_at(cut, lon), None, cut.gone, lon.abs(), lat)
    } else {
        inside(cut, lon.abs(), lat)
    }
}

/// How many degrees a place lies inside what has roots: the hair of the cut and what is shaven beside it.
pub fn rooted(cut: &Hairdo, d: f64, lat: f64) -> f64 {
    match cut.shave {
        Shave::None => inside(cut, d, lat),
        // a razor leaves stubble wherever hair would grow
        _ => within(natural(cut, d), None, cut.gone, d, lat),
    }
}
