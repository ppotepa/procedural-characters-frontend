//! Hair: a mass on the skull, sheets and clumps that leave it, what it does over the brow and how it is tied. Places
//! on a head are in head heights from its middle: to the person's left, up, to the front.
use super::build::Build;
use super::hairdo::Hairdo;
use super::hats::{self, Covered};
use super::math::{clamp, cross, dot, hash, mix, mixv, mul, noise, step, sub, unit, RAD, V3};
use super::scene::{Hit, Scene, Stuff};
use super::{cap, front, sheets, ties};

pub use super::beard::beard;
pub use super::scalp::{Growth, Scalp};
pub use super::ties::plait;

/// The latitude of a hairline at a longitude away from the front, both in degrees.
pub type Hairline = fn(f64) -> f64;

/// A hairline of three heights: over the brow, at the side and at the nape.
pub fn line(d: f64, front: f64, side: f64, nape: f64) -> f64 {
    mix(
        mix(front, side, step(48.0, 80.0, d)),
        nape,
        step(96.0, 126.0, d),
    )
}

/// The random table of the strands, in the precision it was drawn with.
pub(super) fn table(i: i64) -> f64 {
    f64::from(hash((i & 4095) as f64 * 1.37 + 0.5) as f32)
}

/// The strands drawn on a lock.
pub fn lock_grain(u: f64, v: f64, hit: &mut Hit) {
    let id = (u / 4.0).floor();
    let x = u - id * 4.0 - 1.0;
    hit.light = (table(id as i64 * 7) - 0.5) * 0.2
        + (noise(x * 3.2 + id * 9.0, v * 3.0 + id) - 0.5) * 0.34
        - 0.1 * x * x
        - 0.16 * (1.0 - step(0.0, 0.22, v))
        + 0.07 * v;
}

/// How wide a lock is along its length.
pub fn taper(width: f64) -> impl Fn(f64) -> f64 {
    move |t| width * if t < 0.15 { 0.65 + 2.3 * t } else { 1.0 } * (1.0 - 0.7 * t.powf(2.7))
}

/// Puts a place of the head into the picture: what is above the jaw turns with the head, what is below hangs.
pub fn free(b: &Build, p: V3) -> V3 {
    let a = b.at(p[0], p[1], p[2]);
    if p[1] > -0.2 {
        return a;
    }
    let up = b.up;
    let z = b.k.f.head[2];
    let ahead = unit(sub(z, mul(up, dot(z, up))));
    let aside = cross(up, ahead);
    let pivot = [0.0, -0.2, -0.08];
    let at = b.at(pivot[0], pivot[1], pivot[2]);
    let w = step(-0.2, -0.7, p[1]);
    let sway = clamp(-p[1] - 0.2, 0.0, 1.3) * 0.05 * b.who.style.wind * b.beat.sin();
    let (x, y, z) = (p[0] + sway, p[1] - pivot[1], p[2] - pivot[2]);
    let h = b.k.m.h;
    let hung = std::array::from_fn(|i| at[i] + (aside[i] * x + up[i] * y + ahead[i] * z) * h);
    mixv(a, hung, w)
}

/// The same, and what hangs low lies on the clothes.
pub fn place(b: &Build, p: V3) -> V3 {
    if p[1] < -0.4 {
        b.lying.press(free(b, p), 0.012)
    } else {
        free(b, p)
    }
}

/// A bandage holds the hair down: a place further out than the band lets it be is drawn in.
pub(super) fn tied(b: &Build, p: V3) -> V3 {
    let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    let lon = p[0].atan2(p[2]);
    let lat = clamp(p[1] / l, -1.0, 1.0).asin() / RAD;
    let [top, bottom] = hats::held(lon);
    let off = 0.0_f64.max(lat - top).max(bottom - lat);
    let on = b.skull.on(lon / RAD, lat);
    let most = (on[0] * on[0] + on[1] * on[1] + on[2] * on[2]).sqrt() * (1.05 + 0.007 * off);
    if l > most && off < 30.0 {
        mul(p, most / l)
    } else {
        p
    }
}

/// The hairdo of a person as it grows on them: no further than they have gone bald.
pub fn worn(person: &super::person::Person) -> Hairdo {
    Hairdo {
        gone: person.hair.gone.max(person.balding),
        ..person.hair
    }
}

/// Lays the hair of a person: its mass on the skull, its sheets from there, a few clumps over them where it is unruly,
/// what it has over the brow, and what it is tied into.
pub fn hair(scene: &mut Scene, b: &mut Build, hat: &Covered) {
    let b: &Build = b;
    let cut = worn(b.who.person);
    let ball = scene.material(
        b.colors.hair.map(f64::from),
        Stuff::Hair,
        Some(Box::new(|u, v, hit| {
            hit.light = (noise(u * 0.16 + v * 5.0, v * 2.0) - 0.5) * 0.5;
        })),
    );
    if hat.hidden {
        return;
    }
    if cut.grown() {
        cap::mass(scene, b, &cut, hat);
        sheets::sheets(scene, b, &cut, hat);
        sheets::clumps(scene, b, &cut, hat);
        front::front(scene, b, &cut, hat);
    }
    // what is tied high has no room under a hat
    if !(hat.cover.is_some() && ties::high(&cut)) {
        ties::tie_up(scene, b, &cut, ball);
    }
}
