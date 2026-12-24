//! Movement that runs through a body: how it lives, and lets one part come before another, a little past the goal
//! and back. No springs with a memory: a part takes its place from the plain pose at a few other moments, as a
//! weighted sum. All times are in seconds at the walk's tempo and shrink or grow together, so the weights are
//! constants.
use super::actor::{Action, Actor, Body};
use super::math::{clamp, len, mix, mul, step, sub, unit, V3};
use super::mood::{quality, quint};
use super::person::WoundPart;
use super::pose::{Fingers, Pose, Skeleton, L, R};
use super::standing::standing;
use super::{gait, pair, state, work};
use std::f64::consts::TAU;

/// Seconds of a cycle of standing.
pub const STAND_TIME: f64 = 3.2;

/// The bare standing body; the knees are near straight.
pub fn stand(phase: f64, _who: &Actor, _beat: f64) -> Pose {
    let mut p = Pose::REST;
    let b = (TAU * phase).sin();
    p.hip[1] = 0.004 + 0.0015 * b;
    p.chest[0] = 0.015 * b;
    p.head = [-0.01 * b, 0.0, 0.0];
    p
}

/// What a living body adds to the bare action: its own bearing, breath, a gaze that wanders, and what differs from
/// step to step or blow to blow.
pub fn livened(p: &mut Pose, who: &Actor, beat: f64, clock: f64) {
    let (v, old) = (who.style.vary, who.old());
    let sec = clock + 50.0 * (who.lot(4.0, 0.0) + 1.0);
    // how this person carries themselves
    let manner = who.manner();
    p.spine[0] += 0.035 * who.habit(10.0) + 0.13 * old + manner.back;
    p.chest[0] += 0.03 * who.habit(11.0) + 0.1 * old + manner.chest;
    p.chest[2] += 0.035 * who.habit(12.0);
    p.head[0] += -0.03 * who.habit(10.0) - 0.17 * old + manner.head;
    p.head[2] += 0.045 * who.habit(13.0);
    p.toes = [14.0, 15.0].map(|channel| 0.14 * who.habit(channel) + 0.1 * old + manner.toes);
    for foot in &mut p.foot {
        foot[0] += 0.035 * who.habit(19.0) + 0.03 * old + manner.wide;
    }
    // breath and a gaze that wanders, whatever else is done
    p.chest[0] += 0.012 * v * (sec * 1.7 + (sec * 0.31).sin()).sin();
    p.head[1] += 0.1 * v * who.drift(30.0, sec * 0.45);
    p.head[0] += 0.035 * v * who.drift(31.0, sec * 0.6);
    p.spine[2] += 0.014 * v * who.drift(32.0, sec * 0.5);
    if who.action.moves() {
        gait::stepped(p, who, beat);
    } else if who.action.busy() {
        work::unlike(p, who, beat);
    } else if !who.action.takes_all() {
        standing(p, who, sec, &quality(who));
        for (n, hand) in p.hand.iter_mut().enumerate() {
            let channel = 74.0 + n as f64;
            hand[2] += 0.04 * v * who.drift(channel, sec * 0.35);
            hand[1] += 0.02 * v * who.drift(channel + 2.0, sec * 0.3);
        }
    }
}

/// The moments asked for; 0 is the pose itself, a little ahead is read off the first two.
const AT: [f64; 3] = [0.0, -0.1, -0.23];
/// From going past the goal to coming back.
const SETTLE: f64 = 0.09;
/// A part: seconds behind the pose (before 0: ahead of it), and how far past the goal.
type Part = (f64, f64);
const HIP: Part = (-0.045, 0.0);
const PELVIS: Part = (-0.022, 0.0);
const SPINE: Part = (0.004, 0.0);
const CHEST: Part = (0.045, 0.1);
const SHOULDER: Part = (0.055, 0.2);
const ARM: Part = (0.07, 0.2);
const ELBOW: Part = (0.11, 0.3);
const HEAD: Part = (-0.035, 0.0);
/// Tempo of a walker against the walk's; a stander's parts follow one another more slowly.
const WALK_TIME: f64 = 1.05;
const STAND_PARTS: f64 = 2.2;
/// Share of the gait's turning taken out of the head; of a worker's or fighter's; the most the head is turned.
const LEVEL: f64 = 0.8;
const EYES: f64 = 0.55;
const MOST: f64 = 0.22;
/// Breath goes up: belly, chest, shoulders, head (seconds behind).
const BREATH: f64 = 1.7;
const WAVE: [f64; 4] = [0.0, 0.35, 0.65, 0.9];
/// Wrist drag per arm length a second, and its most.
const BEND: f64 = 0.1;
const SIDE_DRAG: f64 = 0.05;
const WRIST: f64 = 0.35;
/// A walker's elbow folds as the arm comes forward, a moment after it.
const FLEX: f64 = 0.1;

/// Weights of the moments for a value taken `back` seconds ago (before 0: ahead), straight between neighbours.
fn tap(back: f64) -> [f64; 3] {
    let x = (-back).max(AT[2]);
    let i = usize::from(x < AT[1]);
    let t = (AT[i] - x) / (AT[i] - AT[i + 1]);
    let mut w = [0.0; 3];
    w[i] = 1.0 - t;
    w[i + 1] = t;
    w
}
/// Behind by the lag and past by the over: (1+over)·then − over·(a little before then). `keep` of the going past.
fn weights((lag, over): Part, keep: f64) -> [f64; 3] {
    let k = over * keep;
    let a = lag + k * SETTLE;
    let (x, y) = (tap(a), tap(a + SETTLE));
    std::array::from_fn(|i| (1.0 + k) * x[i] - k * y[i])
}

/// The plain pose at the moments asked for, and what a part takes from them.
struct Moments {
    at: [Pose; 3],
    keep: f64,
}
impl Moments {
    fn sum(&self, part: Part, get: impl Fn(&Pose) -> f64) -> f64 {
        let w = weights(part, self.keep);
        w[0] * get(&self.at[0]) + w[1] * get(&self.at[1]) + w[2] * get(&self.at[2])
    }
}

fn soft(x: f64, most: f64) -> f64 {
    most * (x / most).tanh()
}

fn scale(who: &Actor) -> f64 {
    if who.action.moves() {
        clamp(
            who.action.time() / gait::tempo_of(who) / WALK_TIME,
            0.6,
            1.2,
        )
    } else if who.action.busy() || who.action.takes_all() {
        1.0
    } else {
        STAND_PARTS
    }
}

/// The turns of the gait alone, head in space, against their mean over a cycle: what a walker takes out to keep the
/// head level.
fn gait_turns(who: &Actor, beat: f64) -> V3 {
    let turns: [V3; 4] = [0.0, 0.25, 0.5, 0.75].map(|x| {
        let t = beat + x;
        let phase = t - t.floor();
        let q = if who.action == Action::Haul {
            work::pose(who.action, phase, who, t)
        } else {
            gait::pose(who.action, phase, who, t)
        };
        std::array::from_fn(|i| head_turn(&q, i))
    });
    std::array::from_fn(|i| {
        turns[0][i] - (turns[0][i] + turns[1][i] + turns[2][i] + turns[3][i]) / 4.0
    })
}

/// The turn of the head in space about one axis.
fn head_turn(q: &Pose, i: usize) -> f64 {
    q.pelvis[i] + q.spine[i] + q.chest[i] + q.neck[i] + q.head[i]
}

fn skeleton_free(who: &Actor, p: &Pose) -> Skeleton {
    let free = Pose {
        grip: [None; 2],
        ..p.clone()
    };
    let same = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    Skeleton::new(&Body::new(who.person, who.style), &free, &same)
}

pub fn flow(p: &mut Pose, who: &Actor, clock: f64) {
    let f = who.style.flow;
    let (walks, busy) = (who.action.moves(), who.action.busy());
    let mood = quality(who);
    let s = scale(who) * clamp(mood.lag, 0.4, 2.0);
    let alone = Actor {
        partner: None,
        ..who.clone()
    };
    // the moments this body needs: hands that hold a work follow nothing, so only the head asks, and less
    let need: &[usize] = if !who.action.works() {
        &[0, 1, 2]
    } else if walks {
        &[0, 1]
    } else {
        &[0, 2]
    };
    let moment = |i: usize| {
        let d = AT[i] * s;
        if !walks && d == 0.0 && who.partner.is_none() {
            p.clone()
        } else {
            alone.after(d).plain_pose(clock + d, false)
        }
    };
    let first = moment(need[0]);
    let at: [Pose; 3] = std::array::from_fn(|i| {
        if i > 0 && need.contains(&i) {
            moment(i)
        } else {
            first.clone()
        }
    });
    let moments = Moments {
        at,
        keep: mood.over,
    };
    let held = who.partner.is_some() && p.grip.iter().any(Option::is_some);
    let plain_hand = held.then(|| skeleton_free(who, p));
    let up = trunk(p, &moments, f, walks, busy);
    head(p, who, &moments, need, up);
    if walks && who.veer != 0.0 {
        // the eyes are first into a turn
        p.eyes = [0.25 * who.veer.tanh(), 0.0];
    }
    if !walks && !busy {
        breath(p, who, clock, f);
    }
    arms(p, who, &moments, clock, s);
    if who.partner.is_some() && !walks && !busy {
        talking(p, who, clock, f);
    }
    // a hand on its way to the other sets out from where it now is
    if let Some(plain) = plain_hand {
        if let Some(e) = pair::close_moment(who, clock) {
            let now = skeleton_free(who, p);
            for (n, grip) in p.grip.iter_mut().enumerate() {
                if let Some(at) = grip {
                    let moved = sub(now.j.hand[n], plain.j.hand[n]);
                    *at = [0, 1, 2].map(|i| at[i] + moved[i] * (1.0 - e));
                }
            }
        }
    }
}

/// The trunk: each part as it stands in space, so that hips and chest that turn against each other each keep their
/// own time. Returns how far the chest was turned.
fn trunk(p: &mut Pose, m: &Moments, f: f64, walks: bool, busy: bool) -> V3 {
    let mut up = [0.0; 3];
    let now = &m.at[0];
    if !busy {
        for (i, high_turn) in up.iter_mut().enumerate() {
            let pelvis = |q: &Pose| q.pelvis[i];
            let spine = |q: &Pose| q.pelvis[i] + q.spine[i];
            let chest = |q: &Pose| q.pelvis[i] + q.spine[i] + q.chest[i];
            let low = m.sum(PELVIS, pelvis) - pelvis(now);
            let mid = m.sum(SPINE, spine) - spine(now);
            let high = m.sum(CHEST, chest) - chest(now);
            p.pelvis[i] += f * low;
            p.spine[i] += f * (mid - low);
            p.chest[i] += f * (high - mid);
            *high_turn = high;
        }
    }
    if !walks && !busy {
        p.hip[0] += f * (m.sum(HIP, |q| q.hip[0]) - now.hip[0]);
    }
    up
}

/// The head: eyes first, level and steady; what the trunk does under it is taken out.
fn head(p: &mut Pose, who: &Actor, m: &Moments, need: &[usize], up: V3) {
    let felt = state::feelings_of(who);
    let sore = felt.is_some_and(|felt| {
        felt.hurt
            .iter()
            .any(|(part, _, _)| matches!(part, WoundPart::Head | WoundPart::Face))
    });
    let held = if sore { 0.3 } else { 1.0 };
    let (walks, busy) = (who.action.moves(), who.action.busy());
    let turns = walks.then(|| gait_turns(who, gait::beat_of(who, who.time())));
    for i in 0..3 {
        let h = |q: &Pose| head_turn(q, i);
        let now = h(&m.at[0]);
        let goal = if let Some(turns) = turns {
            m.sum(HEAD, h) - LEVEL * turns[i]
        } else if busy {
            let mean = need.iter().map(|k| h(&m.at[*k])).sum::<f64>() / need.len() as f64;
            mix(now, mean, EYES)
        } else {
            m.sum(HEAD, h)
        };
        p.head[i] += who.style.flow * held * soft(goal - now - up[i], MOST);
    }
}

/// Breath runs up from the belly to the head, one part after another.
fn breath(p: &mut Pose, who: &Actor, clock: f64, f: f64) {
    let sec = clock + 50.0 * (who.lot(4.0, 0.0) + 1.0);
    let r = |k: usize| (BREATH * (sec - WAVE[k]) + (sec * 0.31).sin()).sin();
    p.spine[0] += f * -0.009 * r(0);
    p.chest[0] += f * -0.016 * r(1);
    for shoulder in &mut p.shoulder {
        shoulder[0] += f * 0.016 * r(2);
    }
    p.neck[0] += f * 0.012 * r(2);
    p.head[0] += f * 0.01 * r(3);
}

/// The arms: the upper arm after the chest, the forearm after the upper arm, the hand last.
fn arms(p: &mut Pose, who: &Actor, m: &Moments, clock: f64, s: f64) {
    let f = who.style.flow;
    let (walks, busy, works) = (who.action.moves(), who.action.busy(), who.action.works());
    let now = m.at[0].clone();
    for n in [L, R] {
        let fingers = p.fingers[n];
        let fixed = matches!(
            fingers,
            Some(Fingers::Flat(..) | Fingers::Round(_) | Fingers::Tool)
        ) || works && p.grip[n].is_some()
            || n == L && p.both.is_some()
            || n == R && busy;
        if fixed {
            continue;
        }
        if !busy {
            for i in 0..2 {
                p.shoulder[n][i] +=
                    f * (m.sum(SHOULDER, |q| q.shoulder[n][i]) - now.shoulder[n][i]);
            }
        }
        // where the arm points and how far it is bent keep their own times; summed as places alone, a swing would cut
        // its arc short
        let dir = [0, 1, 2].map(|i| m.sum(ARM, |q| q.hand[n][i]));
        let fore = m.sum(ELBOW, |q| q.hand[n][2]) - 0.1;
        let folded = if walks {
            1.0 - FLEX * 0.5 * (fore + fore.hypot(0.1) - 0.1)
        } else {
            1.0
        };
        let to = mul(unit(dir), m.sum(ELBOW, |q| len(q.hand[n])) * folded);
        // a hand that is close before or across the body keeps nearer to its place, or its elbow would go into the
        // trunk (and where the other has taken the hand elsewhere, its own way of getting about counts for little)
        let own = if who.partner.is_some() && !walks {
            1.0 - 0.9 * step(0.0, 0.16, len(sub(p.hand[n], now.hand[n])))
        } else {
            1.0
        };
        let close = own * (1.0 - 0.8 * step(-0.08, 0.14, -now.hand[n][0]));
        for (i, toward) in to.into_iter().enumerate() {
            p.hand[n][i] += f * close * soft(toward - now.hand[n][i], 0.22);
        }
        // the hand is loose: it drags behind the way the arm has just gone, and the fingers with it
        let v = mul(sub(now.hand[n], m.at[1].hand[n]), 1.0 / (-AT[1] * s));
        p.wrist[n][0] += f * own * soft(SIDE_DRAG * v[0], WRIST);
        p.wrist[n][1] += f * own * soft(-BEND * v[2], WRIST);
        if !busy && !works && fingers.is_none() {
            let wander = 0.09 * who.drift(500.0 + n as f64, clock * 0.8);
            let curl = 0.2 + f * (wander + 0.07 * (len(v) / 3.0).tanh());
            p.fingers[n] = Some(Fingers::Curl(clamp(curl, 0.04, 0.55)));
        }
    }
}

/// Two who stand together keep living: a look away and back, a hand that will not stay still, a nod while the other
/// speaks.
fn talking(p: &mut Pose, who: &Actor, clock: f64, f: f64) {
    let v = who.style.vary.min(1.0);
    let sec = clock + 50.0 * (who.lot(4.0, 0.0) + 1.0);
    let heard = who.partner.as_ref().is_some_and(|x| x.other.talk) && !who.talk;
    // which time round, the time in it, and how far on
    let slot = |channel: f64, every: f64, from: f64, take: f64, give: f64| {
        let x = sec / every + 9.0 * who.lot(channel, 0.0);
        let i = x.floor();
        let late = (every - from - take - give) * (who.lot(channel + 1.0, i) + 1.0) / 2.0;
        let t = (x - i) * every - from - late;
        (i, t, v * quint(t / give) * (1.0 - quint((t - take) / give)))
    };
    let (i, _, on) = slot(520.0, 7.3, 0.3, 1.1, 0.5);
    let way = if who.lot(522.0, i) > 0.0 { 1.0 } else { -1.0 };
    p.head[1] += f * 0.42 * way * on;
    p.neck[1] += f * 0.12 * way * on;
    p.head[0] += f * 0.07 * who.lot(523.0, i) * on;
    let (i, t, on) = slot(524.0, 4.1, 0.2, 1.2, 0.6);
    let n = if who.lot(526.0, i) > 0.0 { L } else { R };
    let h = on * if who.talk { 0.4 } else { 1.0 };
    let beat = (t * 7.0).sin();
    p.hand[n][1] += f * (0.16 + 0.04 * beat) * h;
    p.hand[n][2] += f * (0.12 + 0.03 * beat) * h;
    p.hand[n][0] += f * 0.07 * who.lot(527.0, i) * h;
    p.wrist[n][0] += f * -0.3 * h;
    p.chest[1] += f * 0.05 * if n == L { 1.0 } else { -1.0 } * h;
    if heard {
        let (_, t, on) = slot(528.0, 2.9, 0.1, 0.55, 0.2);
        p.head[0] += f * 0.13 * on * (t * 7.5).sin().abs();
    }
}
