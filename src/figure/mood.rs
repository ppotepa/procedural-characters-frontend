//! How a mood moves: it changes not only how a body is held but how it goes.
use super::actor::Actor;
use super::math::clamp;
use super::state;

/// A move that sets out and ends without a jolt.
pub fn quint(x: f64) -> f64 {
    let t = clamp(x, 0.0, 1.0);
    t * t * t * (t * (6.0 * t - 15.0) + 10.0)
}

/// `lag`: how far parts come behind, `over`: how far past the goal, `pace`: speed of one's own moves, `size`: of the
/// sway, `quick`: the share of the sway that is quick and small.
#[derive(Clone, Copy)]
pub struct Quality {
    pub lag: f64,
    pub over: f64,
    pub pace: f64,
    pub size: f64,
    pub quick: f64,
}

pub fn quality(who: &Actor) -> Quality {
    let mut q = Quality {
        lag: 1.0,
        over: 1.0,
        pace: 1.0,
        size: 1.0,
        quick: 0.0,
    };
    let Some(felt) = state::feelings_of(who) else {
        return q;
    };
    let table = [
        (felt.tired, [1.6, 1.3, 0.65, 1.5, 0.0]),
        (felt.sadness, [1.45, 0.8, 0.65, 1.1, 0.0]),
        (felt.shame, [1.2, 0.6, 0.75, 0.9, 0.0]),
        (felt.fear, [0.55, 0.35, 1.5, 0.8, 0.7]),
        (felt.anxiety, [0.75, 0.8, 1.35, 1.2, 0.4]),
        (felt.cold, [0.6, 0.3, 1.25, 0.7, 0.8]),
        (felt.anger, [0.5, 0.15, 1.35, 0.7, 0.25]),
        (felt.hungry, [1.2, 1.0, 0.85, 1.1, 0.0]),
    ];
    for (share, [lag, over, pace, size, quick]) in table {
        let w = share.min(1.0);
        if w == 0.0 {
            continue;
        }
        q.lag *= 1.0 + (lag - 1.0) * w;
        q.over *= 1.0 + (over - 1.0) * w;
        q.pace *= 1.0 + (pace - 1.0) * w;
        q.size *= 1.0 + (size - 1.0) * w;
        q.quick += (1.0 - q.quick) * quick * w;
    }
    for &(_, depth, _) in &felt.hurt {
        q.lag *= 1.0 + 0.1 * depth;
        q.pace *= 1.0 - 0.07 * depth;
    }
    q
}
