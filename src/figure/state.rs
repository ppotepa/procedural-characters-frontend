//! What a person feels and suffers, seen in the body and the face.
use super::actor::Actor;
pub use super::bearing::felt;
use super::math::clamp;
use super::person::WoundPart;
use super::pose::{L, R};

/// Each feeling as a share 0 to 1, more when the style asks for too much.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Felt {
    pub anger: f64,
    pub fear: f64,
    pub sadness: f64,
    pub shame: f64,
    pub anxiety: f64,
    pub tired: f64,
    pub cold: f64,
    pub hungry: f64,
    /// The worst wound of each part: how deep (0 to 3.6), and whether on the right.
    pub hurt: Vec<(WoundPart, f64, bool)>,
}
impl Felt {
    pub(super) fn wound(&self, part: WoundPart) -> Option<Hurt> {
        let found = self.hurt.iter().find(|h| h.0 == part);
        found.map(|&(_, depth, right)| Hurt {
            depth,
            side: if right { R } else { L },
        })
    }
}
/// A wound that shows: how deep, and on which side.
#[derive(Clone, Copy)]
pub(super) struct Hurt {
    pub depth: f64,
    pub side: usize,
}
impl Hurt {
    /// Toward the sound side from a wound on the right, away from one on the left.
    pub fn away(self) -> f64 {
        if self.side == R {
            1.0
        } else {
            -1.0
        }
    }
}

/// How a face changes; all from -1 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FaceMood {
    pub brow_in: f64,
    pub brow_up: f64,
    pub lid: f64,
    pub curve: f64,
    pub open: f64,
    pub pale: f64,
    pub flush: f64,
}

/// Nothing felt and nothing hurt: none.
pub fn feelings_of(who: &Actor) -> Option<Felt> {
    let (s, f) = (who.style.feeling, who.feel);
    if s == 0.0 {
        return None;
    }
    let share = |x: f64| clamp(x / 100.0 * s, 0.0, 1.4);
    let mut a = Felt {
        anger: share(f.anger),
        fear: share(f.fear),
        sadness: share(f.sadness),
        shame: share(f.shame),
        anxiety: share(f.anxiety),
        tired: share(f.tired),
        cold: share(f.cold),
        hungry: share(f.hungry),
        hurt: Vec::new(),
    };
    for w in &f.wounds {
        let depth = clamp(f64::from(w.depth) * s, 0.0, 3.6);
        match a.hurt.iter_mut().find(|h| h.0 == w.part) {
            Some(old) if depth > old.1 => *old = (w.part, depth, w.right),
            Some(_) => {}
            None => a.hurt.push((w.part, depth, w.right)),
        }
    }
    let felt = [
        a.anger, a.fear, a.sadness, a.shame, a.anxiety, a.tired, a.cold, a.hungry,
    ];
    (felt.iter().any(|x| *x != 0.0) || !f.wounds.is_empty()).then_some(a)
}

/// How much each thing quickens or slows the cycle: anger, fear, sadness, shame, worry, weariness, cold, hunger.
const PACE: [f64; 8] = [0.2, 0.22, -0.24, -0.1, 0.12, -0.26, 0.18, -0.08];
/// And how much it lengthens or shortens the step.
const STEP: [f64; 8] = [0.16, -0.36, -0.36, -0.22, -0.14, -0.3, -0.28, -0.1];
fn felt_by(who: &Actor, table: [f64; 8], leg: f64, other: f64, lo: f64, hi: f64) -> f64 {
    let Some(a) = feelings_of(who) else {
        return 1.0;
    };
    let felt = [
        a.anger, a.fear, a.sadness, a.shame, a.anxiety, a.tired, a.cold, a.hungry,
    ];
    let mut x = 1.0;
    for (k, share) in table.iter().zip(felt) {
        x *= 1.0 + k * share;
    }
    for &(part, depth, _) in &a.hurt {
        x *= 1.0 - if part == WoundPart::Leg { leg } else { other } * depth;
    }
    clamp(x, lo, hi)
}
pub(super) fn felt_tempo(who: &Actor) -> f64 {
    felt_by(who, PACE, 0.07, 0.04, 0.58, 1.4)
}
pub(super) fn felt_stride(who: &Actor) -> f64 {
    felt_by(who, STEP, 0.1, 0.04, 0.42, 1.12)
}

/// How the legs themselves go, the same at every moment.
pub(super) struct Mood {
    /// Added to the share of the cycle on the ground.
    pub duty: f64,
    /// How the knee gives in landing, how the heel meets the ground, a knee that will not bend.
    pub give: f64,
    pub heel: f64,
    pub stiff: f64,
    /// A hurt leg and how deep.
    pub side: Option<usize>,
    pub depth: f64,
}
pub(super) fn mood_of(who: &Actor) -> Option<Mood> {
    let a = feelings_of(who)?;
    let leg = a.wound(WoundPart::Leg);
    Some(Mood {
        duty: 0.05 * a.tired + 0.055 * a.sadness + 0.025 * a.shame + 0.015 * a.hungry
            - 0.025 * a.anger
            - 0.03 * a.fear,
        give: clamp(
            1.0 + 1.6 * a.tired + 0.5 * a.hungry - 0.3 * a.sadness - 0.6 * a.cold - 0.4 * a.fear
                + 0.7 * a.anger
                - 0.3 * a.shame,
            0.2,
            3.0,
        ),
        heel: 0.2 * a.tired + 0.16 * a.sadness + 0.1 * a.shame + 0.08 * a.hungry - 0.22 * a.anger
            + 0.12 * a.fear,
        stiff: clamp(0.22 * a.cold + 0.1 * a.shame, 0.0, 0.4),
        side: leg.map(|h| h.side),
        depth: leg.map_or(0.0, |h| h.depth),
    })
}

/// What the face shows of it all.
pub fn face_mood(who: &Actor) -> FaceMood {
    let mut m = FaceMood::default();
    let Some(a) = feelings_of(who) else { return m };
    // brows in, brows up, lid, curve, open, pale, flush
    let mut put = |k: f64, v: [f64; 7]| {
        if k != 0.0 {
            let k = k.min(1.0);
            let of = [
                &mut m.brow_in,
                &mut m.brow_up,
                &mut m.lid,
                &mut m.curve,
                &mut m.open,
                &mut m.pale,
                &mut m.flush,
            ];
            for (to, v) in of.into_iter().zip(v) {
                *to += v * k;
            }
        }
    };
    put(a.anger, [-1.0, -0.35, 0.2, -0.6, 0.0, 0.0, 1.0]);
    put(a.fear, [0.6, 1.0, -0.9, -0.3, 0.8, 0.9, 0.0]);
    put(a.sadness, [1.0, -0.1, 0.4, -1.0, 0.0, 0.25, 0.0]);
    put(a.shame, [0.45, -0.3, 0.65, -0.35, 0.0, 0.0, 0.85]);
    put(a.anxiety, [0.75, 0.35, -0.2, -0.45, 0.1, 0.25, 0.0]);
    put(a.tired, [0.0, -0.45, 0.75, -0.2, 0.25, 0.45, 0.0]);
    put(a.cold, [0.3, 0.0, 0.3, -0.35, 0.3, 0.7, 0.0]);
    put(a.hungry, [0.35, 0.0, 0.25, -0.3, 0.12, 0.6, 0.0]);
    for &(_, depth, _) in &a.hurt {
        put(depth / 3.0, [0.55, -0.3, 0.55, -0.6, 0.25, 0.55, 0.0]);
    }
    for v in [
        &mut m.brow_in,
        &mut m.brow_up,
        &mut m.lid,
        &mut m.curve,
        &mut m.open,
        &mut m.pale,
        &mut m.flush,
    ] {
        *v = clamp(*v, -1.0, 1.0);
    }
    m
}
