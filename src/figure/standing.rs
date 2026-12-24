//! How a body stands: never quite still. A sway, the weight going from leg to leg, a gaze that moves on, and the
//! small things a body does while it waits. All times are in seconds.
use super::actor::{Actor, Body};
use super::math::{clamp, mix, mixv, step, V3};
use super::mood::{quint, Quality};
use super::pose::{Fingers, Pose, L, R};
use std::f64::consts::{PI, TAU};

/// Aside and fore-and-aft, in body heights.
const SWAY: [f64; 2] = [0.005, 0.0085];
const TREMOR: f64 = 0.0008;
/// How long after the ankles the hips, then the head answer.
const LATE: [f64; 2] = [0.35, 0.7];
/// Seconds from one leg to the other, how long the going over takes, how high a foot is lifted (leg lengths).
const SHIFT: f64 = 5.3;
const OVER: f64 = 1.7;
const LIFT: f64 = 0.045;
const LOOK: f64 = 2.9;
const HABIT: f64 = 6.0;

/// Stands for one picture: sway, weight, gaze and habits.
pub fn standing(p: &mut Pose, who: &Actor, sec: f64, mood: &Quality) {
    let pace = 1.0 / mood.pace;
    sway(p, who, sec, mood);
    weight(p, who, sec, pace);
    gazing(p, who, sec, pace);
    habits(p, who, sec, pace);
}

/// The sway: two slow waves and, in fear and cold, a quick one, with a fine tremor on them; never the same for two.
fn sway(p: &mut Pose, who: &Actor, sec: f64, mood: &Quality) {
    let (v, old) = (who.style.vary, who.old());
    let legs = Body::new(who.person, who.style).leg;
    let f = [
        0.21 + 0.03 * who.lot(500.0, 0.0),
        0.44 + 0.05 * who.lot(501.0, 0.0),
        0.95 + 0.1 * who.lot(502.0, 0.0),
    ];
    let wave = |t: f64, i: usize| (TAU * f[i] * t + 9.0 * who.lot(503.0, i as f64)).sin();
    let size = v * mood.size * (1.0 + 0.5 * old) * (1.0 + 0.25 * who.drift(504.0, sec * 0.13));
    let sway = |t: f64, k: usize| {
        let at = k as f64;
        let slow = 0.65 * wave(t + 3.1 * at, 0) + 0.35 * wave(t + 1.7 * at, 1);
        size * SWAY[k] * mix(slow, 0.5 * wave(t + at, 2), mood.quick)
    };
    let shake = |k: f64| {
        let turns = TAU * (1.6 + 0.5 * who.lot(505.0, k)) * sec;
        v * TREMOR
            * (1.0 + old + mood.quick)
            * (turns + 3.0 * who.drift(506.0 + k, sec * 0.7)).sin()
    };
    let [hips, head] = LATE;
    p.hip[0] += (sway(sec, 0) + shake(0.0)) / legs;
    p.hip[2] += (sway(sec, 1) + shake(1.0)) / legs;
    p.spine[0] += 1.4 * sway(sec - hips, 1);
    p.spine[2] += -1.4 * sway(sec - hips, 0);
    p.head[0] += -1.2 * sway(sec - head, 1);
    p.head[2] += 1.1 * sway(sec - head, 0);
}

/// The weight from leg to leg: a foot that was out comes back, the hips go over, then the other one is set out.
fn weight(p: &mut Pose, who: &Actor, sec: f64, pace: f64) {
    let v = who.style.vary;
    let x = sec / SHIFT + 7.0 * who.lot(507.0, 0.0);
    let i = x.floor();
    let long = OVER * pace.min(1.5);
    let u = clamp(((x - i - 1.0) * SHIFT + long) / long, 0.0, 1.0);
    // mostly the other leg, sometimes the same again
    let to = |n: f64| {
        let r = who.lot(70.0, n);
        let turn = if (n as i64) & 1 == 1 { 0.6 } else { -0.6 };
        let side = r + turn + 0.2 * who.habit(71.0);
        let way = if side > 0.0 {
            1.0
        } else if side < 0.0 {
            -1.0
        } else {
            0.0
        };
        way * (0.5 + 0.5 * r.abs()) * v.min(1.0)
    };
    let (a, b) = (to(i), to(i + 1.0));
    let at = |late: f64| {
        let k = 1.07 * quint((u - 0.15 - late) / 0.55) - 0.07 * quint((u - 0.65 - late) / 0.3);
        mix(a, b, k)
    };
    let (w, after) = (at(0.0), at(0.05));
    p.hip[0] += 0.095 * w;
    p.hip[1] += -0.012 * w.abs();
    p.pelvis[2] += -0.1 * w;
    p.pelvis[1] += 0.08 * w;
    // the shoulders lie against the hips
    p.spine[2] += 0.1 * after;
    p.chest[2] += 0.045 * after;
    p.head[2] += -0.035 * after;
    for (n, s) in [(L, -1.0), (R, 1.0)] {
        let (from, towards) = ((s * a).max(0.0), (s * b).max(0.0));
        let back = towards < from;
        // off the ground first, then away
        let part = (u - if back { 0.0 } else { 0.64 }) / 0.36;
        let out = mix(from, towards, quint((part - 0.18) / 0.64));
        p.foot[n][2] += 0.13 * out;
        p.foot[n][0] += 0.06 * out;
        p.foot[n][1] += LIFT * (5.0 * (towards - from).abs()).min(1.0) * (PI * quint(part)).sin();
        // the free knee lets go
        let bent = quint((u - if back { 0.0 } else { 0.45 }) / 0.3);
        p.foot[n][3] += 0.34 * mix(from, towards, bent);
    }
}

/// The eyes go first and are quick, then the head, the neck, the chest, and the hips only if it is far; then a long
/// rest. Back is slower.
fn gazing(p: &mut Pose, who: &Actor, sec: f64, pace: f64) {
    let v = who.style.vary;
    let x = sec / LOOK + 5.0 * who.lot(72.0, 0.0);
    let i = x.floor();
    let t = (x - i) * LOOK;
    let start = 0.2 + 0.3 * (who.lot(514.0, i) + 1.0);
    let yaw = |n: f64| 0.75 * who.lot(72.0, n) * who.lot(72.0, n).abs().powf(0.3) * v;
    let pitch = |n: f64| 0.13 * who.lot(73.0, n) * v;
    let (a, b) = (yaw(i - 1.0), yaw(i));
    let slow = if b.abs() < a.abs() { 1.45 } else { 1.0 };
    let k = |delay: f64, dur: f64| quint((t - start - delay * pace) / (dur * pace * slow));
    let head = k(0.04, 0.45);
    let far = |x: f64| x * step(0.35, 0.65, x.abs());
    let small = 0.035 * v * who.stay(515.0, sec / 0.8, 0.14);
    let small_up = 0.02 * v * who.stay(516.0, sec / 1.1, 0.14);
    let (from, to) = (pitch(i - 1.0), pitch(i));
    p.head[1] += 0.62 * mix(a, b, head) + small;
    p.neck[1] += 0.18 * mix(a, b, k(0.1, 0.55));
    p.chest[1] += 0.18 * mix(a, b, k(0.2, 0.7));
    p.pelvis[1] += 0.12 * mix(far(a), far(b), k(0.32, 0.9));
    p.head[0] += mix(from, to, head) + small_up;
    p.neck[0] += 0.4 * mix(from, to, k(0.1, 0.55));
    // where the eyes look past where the head has come: to the person's left, and up
    let lead = quint((t - start) / (0.11 * pace)) - head;
    p.eyes = [
        clamp((b - a) * 0.8 * lead - small, -0.5, 0.5),
        clamp((from - to) * 1.2 * lead, -0.3, 0.3),
    ];
}

/// The small thing a body is doing at a moment, and how far along it is.
pub struct Habit {
    kind: i64,
    /// How far it is on.
    pub on: f64,
    glance: f64,
    during: f64,
    side: f64,
    t: f64,
    start: f64,
    go: f64,
    hold: f64,
}

/// Which habit, if any: each begins with a glance, goes at a person's pace and ends softly; never the same twice
/// running.
pub fn habit(who: &Actor, sec: f64, pace: f64) -> Option<Habit> {
    let v = who.style.vary.min(1.0);
    if v == 0.0 {
        return None;
    }
    let x = sec / HABIT + 11.0 * who.lot(510.0, 0.0);
    let i = x.floor();
    let t = (x - i) * HABIT;
    let kind = ((i * 3.0 + ((who.lot(511.0, i) + 1.0) * 1.499).floor()) as i64).rem_euclid(7);
    let start = 0.5 + 0.45 * (who.lot(512.0, i) + 1.0);
    // a scratch is short
    let quick = if kind == 0 { 0.72 } else { 1.0 };
    let go = 0.72 * quick * pace * (1.0 + 0.15 * who.lot(513.0, i));
    let back = 0.95 * quick * pace;
    let hold = if kind == 0 {
        0.4
    } else {
        clamp(
            HABIT - start - go - back - 0.2,
            0.2,
            1.4 + 0.6 * (who.lot(517.0, i) + 1.0) / 2.0,
        )
    };
    let out = quint(clamp((t - start) / go, 0.0, 1.0).powf(0.85));
    Some(Habit {
        kind,
        on: v * (out - quint((t - start - go - hold) / back)),
        glance: v * (quint((t - start + 0.4) / 0.4) - quint((t - start - 0.7 * go) / 0.6)),
        during: step(start + go, start + go + 0.3, t)
            - step(start + go + hold - 0.3, start + go + hold, t),
        side: if who.lot(518.0, i) > 0.0 { 1.0 } else { -1.0 },
        t,
        start,
        go,
        hold,
    })
}

/// Moves a hand toward a place, swinging out and forward on the way.
fn reach(p: &mut Pose, n: usize, to: V3, on: f64, aside: f64, ahead: f64) {
    let bow = (PI * on).sin();
    p.hand[n] = mixv(p.hand[n], to, on);
    p.hand[n][0] += aside * bow;
    p.hand[n][2] += ahead * bow;
}

fn habits(p: &mut Pose, who: &Actor, sec: f64, pace: f64) {
    let Some(h) = habit(who, sec, pace) else {
        return;
    };
    // who talks keeps their hands for talking
    if who.talk && (h.kind < 3 || h.kind == 6) {
        return;
    }
    let (on, side) = (h.on, h.side);
    let near = if side > 0.0 { L } else { R };
    match h.kind {
        0 => scratch(p, &h, near),
        1 => {
            // a hand to the belt
            reach(p, near, [0.03, -0.6, 0.13], on, 0.05, 0.05);
            p.head[0] += 0.24 * h.glance;
            p.head[1] += 0.2 * side * h.glance;
        }
        2 => {
            // folds the hands
            reach(p, L, [-0.2, -0.62, 0.44], on, 0.0, 0.08);
            reach(p, R, [-0.2, -0.69, 0.47], on, 0.0, 0.08);
            p.head[0] += 0.16 * h.glance;
        }
        3 => {
            // looks round
            let turned = quint((h.t - h.start - h.go - 0.3 * h.hold) / (1.2 * h.go));
            let look = side * on * (1.0 - 2.0 * turned);
            p.head[1] += 0.62 * look;
            p.neck[1] += 0.16 * look;
            p.chest[1] += 0.16 * look;
            p.eyes[0] += 0.2 * side * h.glance;
        }
        4 => roll_shoulders(p, who, &h, pace),
        5 => stretch(p, on),
        _ => {
            // rubs the hands
            let rub = 0.035 * h.during * (h.t * 11.0).sin();
            reach(p, L, [-0.3, -0.45 + rub, 0.52], on, 0.0, 0.1);
            reach(p, R, [-0.33, -0.47 - rub, 0.55], on, 0.0, 0.1);
            p.head[0] += 0.14 * h.glance;
        }
    }
}

/// Scratches the head: the head comes to the hand, the fingers work.
fn scratch(p: &mut Pose, h: &Habit, near: usize) {
    reach(p, near, [-0.02, 0.49, 0.04], h.on, 0.34, 0.2);
    let rub = h.during * (h.t * 17.0).sin();
    p.hand[near][0] += 0.035 * rub;
    p.hand[near][1] += 0.03 * h.during * (h.t * 17.0).cos();
    if h.on > 0.0 {
        p.fingers[near] = Some(Fingers::Curl(mix(0.25, 0.55 + 0.25 * rub, h.on)));
    }
    p.head[2] += -0.24 * h.side * h.on;
    p.neck[2] += -0.08 * h.side * h.on;
    p.head[0] += 0.1 * h.on;
}

fn roll_shoulders(p: &mut Pose, who: &Actor, h: &Habit, pace: f64) {
    let v = who.style.vary.min(1.0);
    let a = TAU * quint((h.t - h.start) / (2.1 * pace));
    let up = v * (1.0 - a.cos()) / 2.0;
    for shoulder in &mut p.shoulder {
        shoulder[0] += 0.11 * up;
        shoulder[1] += 0.08 * v * a.sin();
    }
    p.chest[0] += -0.07 * up;
    p.head[0] += 0.1 * h.glance;
}

/// Stretches the back.
fn stretch(p: &mut Pose, on: f64) {
    p.spine[0] += -0.16 * on;
    p.chest[0] += -0.15 * on;
    p.head[0] += -0.04 * on;
    p.hip[2] += 0.02 * on;
    for shoulder in &mut p.shoulder {
        shoulder[0] += 0.03 * on;
        shoulder[1] += -0.07 * on;
    }
    for n in [L, R] {
        reach(p, n, [0.24, -0.88, -0.1], on, 0.08, 0.0);
    }
}
