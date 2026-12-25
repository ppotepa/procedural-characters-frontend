//! What befalls a body, and what it does with its whole self: listening, on guard, struck, dazed, asleep, dead. And how
//! a child is built.
use super::actor::{Action, Actor};
use super::blow::{key, Point};
use super::flow;
use super::math::{clamp, ease, mix, mixv, mm, rx, ry, step, M3, ROUND, V3};
use super::mood::quint;
use super::person::Person;
use super::pose::{Fingers, Pose, L, R};
use super::work::line;
use std::f64::consts::{FRAC_PI_2, PI};

/// A blow taken, in seconds, and how far the body is thrown by it by the seconds after it.
const HIT_TIME: f64 = 1.15;
const HIT: [Point; 7] = [
    key(0.0, 0.0),
    key(0.1, 1.0),
    key(0.17, 1.06),
    key(0.34, 0.62),
    key(0.6, 0.2),
    key(0.85, 0.02),
    key(1.15, 0.0),
];

pub fn time(action: Action) -> f64 {
    match action {
        Action::Defend => 1.8,
        Action::Hit => HIT_TIME,
        Action::Stunned => 2.6,
        Action::Sleep => 4.4,
        Action::Death => 4.0,
        _ => flow::STAND_TIME,
    }
}
pub fn pose(action: Action, phase: f64, who: &Actor, beat: f64) -> Pose {
    match action {
        Action::Defend => defend(phase),
        Action::Hit => hit(phase),
        Action::Stunned => stunned(who, beat),
        Action::Sleep => sleep(phase, who),
        Action::Death => death(who),
        _ => listen(phase, who, beat),
    }
}

/// Turned a little to the one who speaks, the head to one side, a nod now and then.
fn listen(phase: f64, who: &Actor, beat: f64) -> Pose {
    let mut p = flow::stand(phase, who, beat);
    let s = if who.lot(600.0, 0.0) > 0.0 { 1.0 } else { -1.0 };
    let x = beat * 0.8 + who.lot(601.0, 0.0);
    let i = x.floor();
    let n = (x - i) * 4.0;
    let nod = if who.lot(602.0, i) > -0.5 {
        step(0.0, 0.3, n) * (1.0 - step(0.9, 1.5, n)) * (n * 4.4).sin().abs()
    } else {
        0.0
    };
    p.spine[0] = 0.05;
    p.chest[0] += 0.03;
    p.head = [p.head[0] + 0.02 + 0.17 * nod, 0.06 * s, 0.11 * s];
    p.neck[0] = 0.05 * nod;
    p
}

/// The sword across before the body, the free arm up, the weight low between the feet; it gives and comes up again.
fn defend(phase: f64) -> Pose {
    let b = (ROUND * phase).sin();
    let c = (ROUND * phase * 2.0 + 0.6).sin();
    let mut p = Pose {
        hip: [0.02 * b, -0.1 - 0.012 * c, -0.03],
        pelvis: [0.05, -0.3, 0.0],
        spine: [0.1, 0.03, 0.0],
        chest: [0.1, -0.05, 0.0],
        neck: [0.0, 0.12, 0.0],
        head: [-0.06, 0.18, 0.0],
        foot: [[0.08, 0.0, 0.2, 0.0], [0.12, 0.0, -0.2, 0.08]],
        tool: [-0.62 + 0.05 * b, 0.74, 0.26],
        ..Pose::REST
    };
    p.hand[R] = [-0.04 + 0.02 * b, -0.34 + 0.02 * c, 0.62];
    p.hand[L] = [0.08, -0.12 + 0.03 * c, 0.6 - 0.02 * b];
    p.fingers[L] = Some(Fingers::Curl(0.75));
    p
}

fn hit(phase: f64) -> Pose {
    let s = phase * HIT_TIME;
    // each part answers a little later
    let thrown = |late: f64| line(&HIT, (s - late).rem_euclid(HIT_TIME));
    let (h, c, a) = (thrown(0.02), thrown(0.0), thrown(0.05));
    let (l, r) = (thrown(0.07), thrown(0.06));
    // one foot goes back to catch the fall and comes home again
    let (out, home) = ((s - 0.03) / 0.28, (s - 0.64) / 0.44);
    let up = |x: f64| (PI * quint(x)).sin();
    let away = quint((out - 0.18) / 0.64) - quint((home - 0.18) / 0.64);
    let back = [
        0.05 * away,
        0.09 * (up(out) + up(home)),
        -0.34 * away,
        0.2 * (quint(out) - quint(home)),
    ];
    Pose {
        hip: [-0.02 * h, -0.05 * h, -0.16 * h],
        pelvis: [-0.08 * h, 0.14 * h, 0.0],
        spine: [-0.16 * c, 0.16 * c, 0.05 * c],
        chest: [-0.2 * c, 0.24 * c, 0.06 * c],
        neck: [-0.16 * a, 0.1 * a, 0.0],
        head: [-0.3 * a, 0.22 * a, 0.12 * a],
        hand: [
            [0.07 + 0.5 * l, -0.96 + 0.42 * l, 0.08 + 0.36 * l],
            [0.07 + 0.42 * r, -0.96 + 0.52 * r, 0.08 + 0.3 * r],
        ],
        shoulder: [[0.12 * c, -0.05 * c]; 2],
        foot: [[0.0, 0.0, 0.0, -0.12 * h], back],
        shut: s < 0.32,
        open: 0.8 * c,
        fingers: [l, r].map(|x| Some(Fingers::Curl(mix(0.2, 0.02, x)))),
        ..Pose::REST
    }
}

/// The head hangs and rolls, the arms dangle, the knees give; round and round, nearly falling.
fn stunned(who: &Actor, beat: f64) -> Pose {
    let q = ROUND * (beat + 0.06 * who.drift(610.0, beat * 1.7));
    let (s, c) = q.sin_cos();
    let d = (q * 2.0 + 1.0).sin();
    let (w, v) = (q - 1.1).sin_cos();
    let (roll, nod) = (q - 0.9).sin_cos();
    Pose {
        hip: [0.075 * s, -0.075 - 0.02 * d, 0.05 * c - 0.02],
        pelvis: [0.04, 0.05 * c, -0.05 * s],
        spine: [0.13 - 0.06 * c, 0.04 * s, -0.09 * s],
        chest: [0.13 - 0.03 * c, 0.05 * s, -0.03 * s],
        neck: [0.24, 0.0, 0.05 * c],
        head: [0.24 + 0.07 * nod, 0.1 * c, 0.24 * roll],
        foot: [[0.13, 0.0, 0.05, 0.0], [0.13, 0.0, -0.06, 0.0]],
        hand: [
            [0.14 + 0.07 * w, -0.95, 0.22 - 0.05 * v],
            [0.14 - 0.07 * w, -0.95, 0.2 - 0.06 * v],
        ],
        shoulder: [[-0.03, 0.05]; 2],
        lid: 0.75,
        open: 0.3,
        fingers: [Some(Fingers::Curl(0.12)); 2],
        ..Pose::REST
    }
}

/// On the side, the knees drawn up, one hand under the cheek; the other arm lies along the body, its hand on the hip.
fn sleep(phase: f64, who: &Actor) -> Pose {
    let b = if phase < 0.42 {
        ease(phase / 0.42)
    } else {
        1.0 - ease((phase - 0.42) / 0.58)
    };
    let k = 0.5 + 0.5 * who.lot(620.0, 0.0);
    Pose {
        lie: Some([-FRAC_PI_2, -1.2]),
        hip: [0.0, -0.24, 0.09],
        pelvis: [0.2, 0.0, 0.0],
        spine: [0.16, 0.0, 0.0],
        chest: [0.16 - 0.035 * b, 0.0, 0.0],
        neck: [0.12, 0.0, 0.1],
        head: [0.12 + 0.012 * b, -0.12, 0.1],
        foot: [[-0.02, 0.3 + 0.08 * k, 0.02, 0.5], [0.0, 0.22, -0.08, 0.5]],
        hand: [[0.1, -0.87, -0.08], [-0.1, 0.2, 0.1]],
        shoulder: [[0.05 * b, 0.02], [0.0; 2]],
        shut: true,
        fingers: [Some(Fingers::Curl(0.35)), Some(Fingers::Curl(0.1))],
        ..Pose::REST
    }
}

/// On the back as they fell, the arms away from the body, the head to one side.
fn death(who: &Actor) -> Pose {
    let r = |n: f64| who.lot(630.0 + n, 0.0);
    let left = r(0.0) > 0.0;
    let s = if left { 1.0 } else { -1.0 };
    let bent = |on: bool| if on { [0.12, 0.05] } else { [0.0; 2] };
    let foot = |n: f64, [up, ahead]: [f64; 2]| [0.13 + 0.04 * r(n), up, ahead, 0.55];
    let fling = |a: f64, b: f64| -> V3 {
        let (sin, cos) = (0.75 + 0.3 * r(a)).sin_cos();
        [0.985 * sin, -0.985 * cos, -0.1 + 0.04 * r(b)]
    };
    Pose {
        lie: Some([-FRAC_PI_2, 0.1 * r(1.0)]),
        hip: [0.0, -0.03, 0.0],
        spine: [0.0, 0.0, 0.06 * s],
        chest: [-0.03, 0.0, 0.04 * s],
        neck: [0.0, 0.2 * s, 0.0],
        head: [-0.04, 0.55 * s, 0.1 * s],
        foot: [foot(2.0, bent(left)), foot(3.0, bent(!left))],
        toes: [0.25; 2],
        hand: [fling(4.0, 5.0), fling(6.0, 7.0)],
        shut: r(8.0) > -0.4,
        open: 0.25,
        fingers: [Some(Fingers::Curl(0.3)), Some(Fingers::Curl(0.25))],
        ..Pose::REST
    }
}

impl Pose {
    /// How far the body has been laid down, 0 to 1.
    pub fn down(&self) -> f64 {
        self.lie
            .map_or(0.0, |[back, _]| clamp(-back / FRAC_PI_2, 0.0, 1.0))
    }
    /// The turn that lays it.
    pub fn lay(&self) -> M3 {
        let [back, roll] = self.lie.unwrap_or_default();
        mm(&rx(back), &ry(roll))
    }
}

/// Children: at an age, the height beside a grown person, how many heads tall beside one, and the length of the legs.
const GROWN: [[f64; 4]; 5] = [
    [3.0, 0.55, 0.66, 0.92],
    [6.0, 0.66, 0.76, 0.96],
    [10.0, 0.79, 0.86, 0.99],
    [14.0, 0.92, 0.94, 1.01],
    [17.0, 1.0, 1.0, 1.0],
];
impl Person {
    fn grown(&self) -> [f64; 4] {
        if self.age >= 17.0 {
            return GROWN[4];
        }
        let i = GROWN[1..4].iter().filter(|g| self.age > g[0]).count();
        let (a, b) = (GROWN[i], GROWN[i + 1]);
        mixv(a, b, clamp((self.age - a[0]) / (b[0] - a[0]), 0.0, 1.0))
    }
    /// The height beside a grown person: by age and by the person's own, a little less again when old.
    pub fn size(&self) -> f64 {
        self.grown()[1] * self.height * (1.0 - 0.035 * self.aged())
    }
    /// How far old age has made the body smaller.
    pub(super) fn aged(&self) -> f64 {
        step(60.0, 85.0, self.age)
    }
    /// How many heads tall, and how long the legs are, beside a grown person.
    pub(super) fn growth(&self) -> [f64; 2] {
        let [_, _, heads, legs] = self.grown();
        [heads, legs]
    }
    /// How much of a child the face still has.
    pub(super) fn young(&self) -> f64 {
        1.0 - step(6.0, 17.0, self.age)
    }
}
