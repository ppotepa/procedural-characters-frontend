//! How legs carry a body: the step, walking, running, tempo and length of step.
//!
//! A foot on the ground only goes back, at one speed. How much the knee bends over it decides how high the hips are
//! ([`strode`], at the end); a foot in the air follows a curve of the knee and of its own place forward. A cycle starts
//! where the right heel lands.
use super::actor::{Action, Actor, Body};
use super::clothes::{Clothes, ANKLE};
use super::leg::{foot_at, gait_leg, gait_of};
use super::math::{clamp, ease, mix, mixv, mul, step, ROUND};
use super::pose::{Fingers, Pose, L, R};
pub use super::stride::strode;
use super::{state, work};

// ---------------------------------------------------------------- changing speed
// `Pace` gives shares of full speed from the time `at` on; `pace_sum` is its integral, exact, so that the ground has gone
// by so many cycles' worth of full speed with nothing remembered.
pub(super) fn pace_of(who: &Actor, t: f64) -> f64 {
    who.pace.map_or(1.0, |p| {
        mix(p.from, p.to, ease(clamp((t - p.at) / p.over, 0.0, 1.0)))
    })
}
pub(super) fn pace_sum(who: &Actor, t: f64) -> f64 {
    let Some(p) = who.pace else { return t };
    let x = (t - p.at) / p.over;
    let part = if x <= 0.0 {
        0.0
    } else if x < 1.0 {
        x * x * x - x * x * x * x / 2.0
    } else {
        x - 0.5
    };
    p.from * t + (p.to - p.from) * p.over * part
}
pub(super) fn pace_mean(who: &Actor, a: f64, b: f64) -> f64 {
    (pace_sum(who, b) - pace_sum(who, a)) / (b - a)
}
/// How much of a walker is in the body.
pub(super) fn pace_size(who: &Actor, t: f64) -> f64 {
    who.pace
        .map_or(1.0, |_| step(0.0, 0.8, pace_mean(who, t - 0.3, t + 0.3)))
}
/// A natural time to get from one speed to another, in cycles.
pub fn pace_time(who: &Actor, from: f64, to: f64) -> f64 {
    clamp(
        (0.95 + 0.35 * (to - from).abs()) * (1.0 + 0.12 * who.habit(59.0) + 0.25 * who.old()),
        0.9,
        1.7,
    )
}
/// The phase at which setting out looks best: a foot leaves a moment after the body has begun to fall forward.
pub fn start_phase(action: Action) -> f64 {
    (gait_of(action).duty + 0.42) % 1.0
}

// ---------------------------------------------------------------- the poses
pub fn time(action: Action) -> f64 {
    gait_of(action).time
}

fn legs_at(p: &mut Pose, action: Action, phase: f64, who: &Actor, beat: f64) {
    p.beat = Some(beat);
    let mood = state::mood_of(who);
    for side in [L, R] {
        let leg = gait_leg(action, side, phase, mood.as_ref());
        let f = foot_at(&leg, leg.u, None, 0.0);
        p.foot[side] = [0.0, f.lift, f.forward, f.pitch];
    }
}
/// Slow or standing, the arms hang and the trunk is still.
fn paced(p: &mut Pose, who: &Actor, beat: f64) {
    if who.pace.is_none() {
        return;
    }
    let g = pace_size(who, beat);
    let rest = Pose::REST;
    for (to, from) in [
        (&mut p.hip, rest.hip),
        (&mut p.pelvis, rest.pelvis),
        (&mut p.spine, rest.spine),
        (&mut p.chest, rest.chest),
        (&mut p.head, rest.head),
    ] {
        *to = mixv(from, *to, g);
    }
    for n in [L, R] {
        p.hand[n] = mixv(rest.hand[n], p.hand[n], g);
        p.shoulder[n] = mixv(rest.shoulder[n], p.shoulder[n], g);
        if let Some(Fingers::Curl(c)) = p.fingers[n] {
            p.fingers[n] = Some(Fingers::Curl(mix(0.2, c, g)));
        }
    }
}

pub fn pose(action: Action, phase: f64, who: &Actor, beat: f64) -> Pose {
    let mut p = Pose::REST;
    let (s, c) = (ROUND * phase).sin_cos();
    legs_at(&mut p, action, phase, who, beat);
    // how far forward the hand is in its swing: 0 behind, 1 in front
    let fw = 0.5 - 0.5 * (ROUND * (phase - 0.04)).cos();
    let swung = [(R, fw), (L, 1.0 - fw)];
    let curl = if action == Action::Run {
        // the whole body leans from the ankles (the feet land little ahead and leave far behind), the back stays straight
        p.hip = [-0.012 * s, 0.0, 0.0];
        p.pelvis = [0.155, 0.15 * c, -0.05 * s];
        p.spine = [0.045, -0.12 * c, 0.035 * s];
        p.chest = [0.0, -0.21 * c, 0.015 * s];
        p.head = [-0.15, 0.18 * c, 0.0];
        // bent arms drive: the hand from beside the hip up to before the breast, a little across, the elbow far back
        for (n, q) in swung {
            p.hand[n] = [
                mix(0.14, -0.04, q),
                mix(-0.74, -0.24, q) - 0.12 * (std::f64::consts::PI * q).sin(),
                mix(-0.12, 0.69, q),
            ];
            p.shoulder[n] = [0.03 * (q - 0.5), 0.11 * (q - 0.5)];
        }
        0.65
    } else {
        // over the standing leg; the pelvis goes with the forward leg and sinks a little on the side of the free one, the
        // chest turns against it, the head stays
        p.hip = [-0.024 * s, 0.0, 0.0];
        p.pelvis = [0.01, 0.09 * c, -0.085 * s];
        p.spine = [0.035, -0.09 * c, 0.055 * s];
        p.chest = [0.0, -0.09 * c, 0.03 * s];
        p.head = [-0.04, 0.09 * c, 0.0];
        // a hanging arm swings against the leg: nearly straight behind, bent in front
        for (n, q) in swung {
            p.hand[n] = [
                0.08 - 0.03 * q,
                mix(-1.04, -0.87, q) - 0.015 * (std::f64::consts::PI * q).sin(),
                mix(-0.52, 0.4, q),
            ];
            p.shoulder[n] = [0.0, 0.035 * (q - 0.5)];
        }
        0.25
    };
    p.fingers = [Some(Fingers::Curl(curl)); 2];
    paced(&mut p, who, beat);
    p
}
/// The legs under a load carried before the chest: short heavy steps on knees that stay bent.
pub fn haul_step(phase: f64, who: &Actor, beat: f64) -> Pose {
    let mut p = Pose::REST;
    let (s, c) = (ROUND * phase).sin_cos();
    legs_at(&mut p, Action::Haul, phase, who, beat);
    p.hip = [-0.028 * s, 0.0, 0.0];
    p.pelvis = [0.0, 0.08 * c, -0.06 * s];
    p.spine = [0.02, -0.04 * c, 0.05 * s];
    p.chest = [0.0, -0.08 * c, 0.02 * s];
    p.head = [0.0, 0.04 * c, 0.0];
    if who.pace.is_some() {
        let g = pace_size(who, beat);
        for v in [
            &mut p.hip,
            &mut p.pelvis,
            &mut p.spine,
            &mut p.chest,
            &mut p.head,
        ] {
            *v = mul(*v, g);
        }
    }
    p
}

// ---------------------------------------------------------------- tempo, length of step and the ground gone by
/// How fast this person goes through a cycle, as a share of the usual.
pub fn tempo_of(who: &Actor) -> f64 {
    let own = 1.0 + 0.09 * who.habit(1.0)
        - 0.2 * who.old()
        - 0.25 * who.style.manner * (who.person.build - 1.0)
        + who.manner().tempo;
    state::felt_tempo(who) * work::burden_tempo(who) * clamp(own, 0.55, 1.5)
}
/// A long skirt shortens the step and keeps the feet low.
pub fn stride_of(who: &Actor) -> f64 {
    let skirt = if Clothes::of(who.person.outfit).hem == ANKLE {
        0.62
    } else {
        1.0
    };
    let k = state::felt_stride(who)
        * work::burden_stride(who)
        * who.style.stride
        * skirt
        * clamp(
            1.0 + 0.1 * who.habit(2.0) - 0.3 * who.old() + who.manner().stride,
            0.4,
            1.4,
        );
    // legs are only so long
    if k > 1.15 {
        1.15 + 0.2 * ((k - 1.15) / 0.2).tanh()
    } else {
        k
    }
}
/// The time in cycles as this body keeps it, a little ahead and a little behind; the ground runs with it, so that feet
/// do not slide. Two who walk side by side keep the time of the first (`pair_up` puts the second at the greater x).
pub fn beat_of(who: &Actor, time: f64) -> f64 {
    let walks = who.action.moves();
    let other = who.partner.as_ref().filter(|_| walks).map(|p| &*p.other);
    let lead = match (other, who.at) {
        (Some(you), Some(at)) if you.at.is_some_and(|y| at[0] > y[0]) => you,
        _ => who,
    };
    let size = if walks { 0.022 } else { 0.03 };
    time + size * who.style.vary * lead.drift(3.0, time * 1.3)
}
/// How far the ground has gone by under a body at a time in cycles, in body heights.
pub fn travel(who: &Actor, time: f64) -> f64 {
    if !who.action.moves() {
        return 0.0;
    }
    let g = gait_of(who.action);
    (g.front + g.back) / g.duty
        * stride_of(who)
        * pace_sum(who, beat_of(who, time))
        * Body::new(who.person, who.style).leg
        * who.person.size()
}

// ---------------------------------------------------------------- what differs, the curve and the change of speed
/// What differs from person to person and from step to step; called by `flow::livened`.
pub fn stepped(p: &mut Pose, who: &Actor, beat: f64) {
    let manner = who.manner();
    let v = who.style.vary * manner.vary;
    let g = gait_of(who.action);
    let sway = (1.0 + 0.45 * who.habit(16.0)) * manner.sway;
    p.hip[0] *= sway;
    p.pelvis[1] *= 1.0 + 0.3 * who.habit(17.0);
    p.pelvis[2] *= sway;
    // each step has its own length, place and height; it is chosen while the foot is in the air
    for (n, h, k) in [(L, 0.5, 20.0), (R, 0.0, 21.0)] {
        let far = g.duty + 0.16; // after the longest a foot can stay down
        let x = beat + h;
        let i = x.floor();
        let t = step(far, 1.0, x - i);
        // none while standing
        let off = |q: f64| {
            mix(
                who.lot(k + q, i) * pace_size(who, i - h),
                who.lot(k + q, i + 1.0) * pace_size(who, i + 1.0 - h),
                t,
            )
        };
        p.foot[n][2] += 0.045 * v * off(0.0);
        p.foot[n][0] += 0.02 * v * off(10.0);
        p.foot[n][1] *= 1.0 + 0.3 * v * who.lot(k + 20.0, i);
    }
    for (n, k) in [(L, 50.0), (R, 51.0)] {
        let few = if g.time < 0.8 { 0.4 } else { 1.0 };
        let size =
            (1.0 + 0.25 * few * who.habit(k)) * (1.0 + 0.22 * few * v * who.drift(k + 2.0, beat));
        let hand = &mut p.hand[n];
        hand[2] = 0.1 + (hand[2] - 0.1) * size + 0.04 * who.habit(k + 4.0);
        hand[1] += 0.05 * who.habit(57.0) + 0.03 * v * who.drift(k + 6.0, beat);
        hand[0] += 0.05 * who.habit(58.0).abs() + manner.arms;
    }
}
