//! Blows: one movement that each part of the body reads at its own moment, for the works at a station and for the
//! sword.
use super::actor::Actor;
use super::math::{add, app, bump, clamp, ease, mix, mixv, mul, step, unit, ROUND, V3};
use super::pose::{Fingers, Pose, L, R};
use super::tools::reach_of;
use super::work::{self, clumsy, hand_for, line, own_lot, stray, Grasp, Measures, Tool};

/// The parts on the way down: when each starts and ends, in seconds before the hit, and how its speed gathers. Hips
/// lead, then the trunk, the upper arm, the forearm; the wrist snaps last.
#[derive(Clone, Copy)]
pub enum Part {
    Hips,
    Trunk,
    Arm,
    Fore,
    Tool,
}
fn chain_of(part: Part) -> [f64; 3] {
    match part {
        Part::Hips => [0.26, 0.07, 0.0],
        Part::Trunk => [0.22, 0.035, 0.0],
        Part::Arm => [0.16, 0.0, 0.8],
        Part::Fore => [0.12, 0.0, 1.2],
        Part::Tool => [0.14, 0.0, 1.4],
    }
}
fn shape(k: f64, x: f64) -> f64 {
    if k <= 1.0 {
        mix(ease(x), x * x, k)
    } else {
        x.powf(1.2 + k)
    }
}

pub(super) type Point = (f64, f64, Option<f64>);

/// How a body is at the hit and wound up, and what the hand does between the two.
struct Swing {
    tool: Tool,
    time: f64,
    /// The phase of the hit.
    blow: f64,
    quick: f64,
    /// How much longer a beginner's hips and trunk take.
    weigh: f64,
    give: f64,
    /// How much a beginner opens on the way up and is thrown forward.
    open: f64,
    thrown: f64,
    /// Left and right foot: outward, forward.
    feet: [[f64; 2]; 2],
    heel: f64,
    /// The way up after a hit: part of the time to the top, how high (1: the top).
    keys: &'static [Point],
    /// Hips (side, up, forward), pelvis, spine and chest (bow, turn) at the hit and at the top.
    hit: [[f64; 3]; 4],
    top: [[f64; 3]; 4],
    dir: V3,
    /// The tool wound up (0 forward, 1.57 up) and how it leans to the side.
    angle: f64,
    lean: f64,
    /// Where the right hand is wound up and over what it goes there, from the middle of the shoulders.
    hand: V3,
    via: V3,
    slide: f64,
    /// Where the left hand holds along the haft, at the hit and at the top.
    both: Option<[f64; 2]>,
    haft: Option<f64>,
}

pub(super) const fn key(x: f64, v: f64) -> Point {
    (x, v, None)
}
const fn flat(x: f64, v: f64) -> Point {
    (x, v, Some(0.0))
}

const HAMMER: Swing = Swing {
    tool: Tool::Hammer,
    time: 1.1,
    blow: 0.66,
    quick: 1.0,
    weigh: 1.0,
    give: 0.7,
    open: 1.0,
    thrown: 1.0,
    feet: [[0.12, 0.19], [0.15, -0.19]],
    heel: 0.18,
    keys: &[
        (0.0, 0.0, Some(2.6)),
        key(0.11, 0.17),
        key(0.24, 0.08),
        key(0.56, 0.58),
        key(0.84, 0.96),
        flat(1.0, 1.0),
    ],
    hit: [
        [0.0, -0.085, 0.0],
        [0.08, 0.08, 0.0],
        [0.25, 0.06, 0.0],
        [0.1, 0.08, 0.0],
    ],
    top: [
        [-0.045, -0.04, -0.045],
        [0.03, -0.22, 0.0],
        [0.14, -0.14, 0.0],
        [0.0, -0.24, 0.0],
    ],
    dir: [0.1, -0.22, 1.0],
    angle: 2.35,
    lean: -0.12,
    hand: [-0.86, 0.46, -0.02],
    via: [-0.68, 0.2, 0.82],
    slide: 0.0,
    both: None,
    haft: None,
};
const DIG: Swing = Swing {
    tool: Tool::Hoe,
    time: 1.8,
    blow: 0.56,
    quick: 1.45,
    weigh: 1.0,
    give: 1.0,
    open: 2.0,
    thrown: 0.35,
    feet: [[0.17, 0.26], [0.18, -0.22]],
    heel: 0.22,
    keys: &[
        flat(0.0, 0.0),
        flat(0.27, 0.0),
        key(0.47, 0.24),
        key(0.56, 0.17),
        key(0.78, 0.66),
        key(0.93, 0.97),
        flat(1.0, 1.0),
    ],
    hit: [
        [0.0, -0.14, -0.03],
        [0.14, 0.1, 0.0],
        [0.3, 0.05, 0.0],
        [0.12, 0.08, 0.0],
    ],
    top: [
        [-0.06, -0.09, -0.035],
        [0.08, -0.34, 0.0],
        [0.19, -0.18, 0.0],
        [0.06, -0.28, 0.0],
    ],
    dir: [-0.16, -0.72, 0.68],
    angle: 2.6,
    lean: -0.3,
    hand: [-0.45, 0.66, 0.34],
    via: [-0.26, 0.36, 0.92],
    slide: 0.05,
    both: Some([-0.09, -0.13]),
    haft: Some(0.63),
};
const CHOP: Swing = Swing {
    tool: Tool::Axe,
    time: 2.0,
    blow: 0.66,
    quick: 1.5,
    weigh: 1.45,
    give: 1.0,
    open: 1.0,
    thrown: 1.0,
    feet: [[0.21, 0.24], [0.24, -0.23]],
    heel: 0.26,
    keys: &[
        flat(0.0, 0.0),
        flat(0.13, 0.0),
        key(0.28, 0.2),
        key(0.39, 0.11),
        key(0.64, 0.6),
        key(0.86, 0.95),
        flat(1.0, 1.0),
    ],
    hit: [
        [0.0, -0.17, -0.11],
        [0.24, 0.09, 0.0],
        [0.2, 0.06, 0.0],
        [0.02, 0.08, 0.0],
    ],
    top: [
        [-0.07, -0.06, -0.04],
        [0.03, -0.3, 0.0],
        [0.05, -0.18, 0.0],
        [-0.05, -0.24, 0.0],
    ],
    dir: [0.06, -0.14, 0.99],
    angle: 2.95,
    lean: -0.4,
    hand: [-1.0, 0.9, 0.1],
    via: [-0.9, 0.66, 0.85],
    slide: 0.1,
    both: Some([-0.055, -0.11]),
    haft: Some(0.38),
};

/// Which station a blow is struck at.
#[derive(Clone, Copy)]
pub enum At {
    Anvil,
    Earth,
    Block,
}

/// The blow as it is at this moment.
pub struct Chain<'a> {
    who: &'a Actor<'a>,
    swing: &'static Swing,
    /// Seconds since the last hit, which blow this is, and how clumsy the hand.
    pub s: f64,
    n: f64,
    bad: f64,
    /// How far the body still gives under the blow.
    pub give: f64,
    clock: f64,
}

impl Chain<'_> {
    /// 0 at the hit, 1 wound up.
    pub fn v(&self, part: Part) -> f64 {
        let (who, swing, bad, n) = (self.who, self.swing, self.bad, self.n);
        let top = (1.0 + 0.09 * who.lot(401.0, n) * (0.3 + who.style.vary * 0.7))
            * (1.0 - 0.2 * bad)
            + 0.14 * bad * who.lot(400.0, n);
        let [a, b, k] = chain_of(part);
        let weigh = if matches!(part, Part::Hips | Part::Trunk) {
            swing.weigh
        } else {
            1.0
        };
        let a = mix(a, chain_of(Part::Tool)[0], 0.75 * bad)
            * swing.quick
            * weigh
            * (1.0 + 0.05 * who.lot(403.0, n))
            * (1.0 - 0.12 * bad * who.lot(404.0, n));
        let b = b * swing.quick * (1.0 - bad);
        let e = self.s - swing.time;
        if e > -b {
            return 0.0;
        }
        if e > -a {
            return top * (1.0 - shape(k, (e + a) / (a - b)));
        }
        let x = self.s / (swing.time - a);
        top * line(swing.keys, x)
            + bad
                * (-0.07 * bump(x - 0.9, 0.05)
                    + 0.012 * (self.clock * 23.0).sin() * bump(x - 0.95, 0.05))
    }
}

/// The trunk and hips at so far wound up (`vh`, `vt`) and so far giving under the blow.
fn body(p: &mut Pose, swing: &Swing, raw: f64, [vh, vt, give]: [f64; 3]) {
    let more = 1.0 + 0.18 * raw;
    let at = |part: usize, i: usize, v: f64| mix(swing.hit[part][i], swing.top[part][i], v);
    for i in 0..3 {
        p.hip[i] += at(0, i, vh);
    }
    p.hip[1] -= 0.04 * give;
    for (part, turned, v, bow) in [
        (1, &mut p.pelvis, vh, 1.0),
        (2, &mut p.spine, vt, more),
        (3, &mut p.chest, vt, more),
    ] {
        turned[0] += at(part, 0, v) * bow;
        turned[1] += at(part, 1, v) * (1.0 - 0.8 * raw * clamp(v, 0.0, 1.0));
    }
    p.spine[0] += 0.05 * give;
    p.chest[0] += 0.07 * give;
    // a beginner still opens the trunk and straightens the knees on the way up, the weight going back before it drops
    let open = raw * clamp(vt, 0.0, 1.0) * swing.open;
    let legs = raw * clamp(vh, 0.0, 1.0) * swing.open;
    p.spine[0] -= 0.13 * open;
    p.chest[0] -= 0.1 * open;
    p.hip[1] += 0.06 * legs;
    p.hip[2] -= 0.045 * legs;
    let thrown = raw * (1.0 - clamp(vt, 0.0, 1.0));
    let far = swing.thrown;
    p.spine[0] += 0.1 * far * thrown;
    p.chest[0] += 0.08 * far * thrown;
    p.hip[2] += 0.05 * far * thrown;
    p.hip[1] -= 0.02 * thrown;
}

/// What the knees and hips do so that the hands come to their place at the hit, fading as the body winds up: added
/// to hips, spine, chest and head.
fn bring(p: &Pose, swing: &Swing, m: &Measures, raw: f64, g0: V3, d0: V3, vt: f64) -> [V3; 4] {
    let mut low = p.clone();
    body(&mut low, swing, raw, [0.0; 3]);
    low.grip[R] = Some(g0);
    low.aim = Some(add(g0, mul(d0, 0.5)));
    if let Some([at_hit, _]) = swing.both {
        low.both = Some(at_hit * m.body.k);
    }
    work::reach(&mut low, m, 0.4);
    let mut plain = p.clone();
    body(&mut plain, swing, raw, [0.0; 3]);
    let need = 1.0 - clamp(vt, 0.0, 1.0);
    let extra = |low: V3, plain: V3| std::array::from_fn(|i| (low[i] - plain[i]) * need);
    [
        extra(low.hip, plain.hip),
        extra(low.spine, plain.spine),
        extra(low.chest, plain.chest),
        extra(low.head, plain.head),
    ]
}

fn stance(p: &mut Pose, feet: [[f64; 2]; 2]) {
    p.foot = feet.map(|[out, ahead]| [out, 0.0, ahead, 0.0]);
}

/// A blow of the work at `station` onto `spot`.
pub fn blow<'a>(
    p: &mut Pose,
    who: &'a Actor<'a>,
    m: &Measures,
    station: At,
    spot: V3,
    [beat, clock]: [f64; 2],
) -> Chain<'a> {
    let swing: &'static Swing = match station {
        At::Anvil => &HAMMER,
        At::Earth => &DIG,
        At::Block => &CHOP,
    };
    let s = m.body.k;
    let h = beat - swing.blow;
    let n = h.floor();
    let since = (h - n) * swing.time;
    let bad = clumsy(who);
    let g = since / (0.085 * swing.quick);
    let chain = Chain {
        who,
        swing,
        s: since,
        n,
        bad,
        give: g * (1.0 - g).exp() * who.style.weight,
        clock,
    };
    // what shows: nothing in a practised hand
    let raw = step(0.45, 0.92, bad);
    let [vh, vt, va, vf, vw] = [Part::Hips, Part::Trunk, Part::Arm, Part::Fore, Part::Tool]
        .map(|part| clamp(chain.v(part), -0.1, 1.25));
    stance(p, swing.feet);
    // the tool: its length from the hand, where it lies at the hit, and where the hand is then
    let [usual, side] = reach_of(swing.tool).unwrap_or_default();
    let full = (usual + 0.022 * bad * own_lot(who, 404.0, beat)) * s;
    let f = side * s;
    let d0 = unit(swing.dir);
    let g0 = hand_for(add(spot, stray(who, beat)), d0, full, f);
    let added = bring(p, swing, m, raw, g0, d0, vt);
    body(p, swing, raw, [vh, vt, chain.give * swing.give]);
    p.hip = add(p.hip, added[0]);
    p.spine = add(p.spine, added[1]);
    p.chest = add(p.chest, added[2]);
    p.head = add(p.head, added[3]);
    // the front heel comes up as the weight goes back
    p.foot[L][3] += swing.heel * clamp(vh, 0.0, 1.0);
    // hand and tool: the height of the hand goes with the upper arm, its reach with the forearm, the lie of the tool
    // with the wrist
    let k = m.skeleton(p);
    let middle = mul(add(k.j.shoulder[R], k.j.shoulder[L]), 0.5);
    let here = |v: V3| add(middle, app(&k.f.chest, mul(v, m.body.arm)));
    let vary = who.style.vary;
    let scatter = [
        0.06 * who.lot(405.0, n) * vary + -raw * (0.08 + 0.14 * who.lot(407.0, n)),
        0.07 * who.lot(406.0, n) * vary - 0.55 * raw,
        0.5 * raw,
    ];
    let up = here(add(swing.hand, scatter));
    let via = here(add(swing.via, [-0.2 * raw, -0.4 * raw, 0.0]));
    let grasp: V3 = std::array::from_fn(|i| {
        let v = if i == 1 { va } else { vf };
        g0[i] * (1.0 - v) * (1.0 - v) + 2.0 * via[i] * v * (1.0 - v) + up[i] * v * v
    });
    let th0 = d0[1].atan2(d0[2]);
    let wrist = mix(vw, va, raw);
    let th = th0 + (swing.angle * (1.0 - 0.62 * raw) - th0) * wrist;
    let lean = swing.lean - raw * (0.2 + 0.2 * who.lot(408.0, n));
    let x = mix(d0[0], lean, clamp(wrist, 0.0, 1.0));
    let r = (1.0 - x * x).sqrt();
    let d = [x, th.sin() * r, th.cos() * r];
    let a = full - swing.slide * s * clamp(va, 0.0, 1.0);
    work::hold(p, m, Grasp { g: grasp, d, a, f });
    if let (Some(haft), Some([low, high])) = (swing.haft, swing.both) {
        let slid = mix(low, high, clamp(va, 0.0, 1.0));
        p.both = Some((slid - 0.01 * bad * own_lot(who, 408.0, beat)) * s);
        p.work.get_or_insert_default().tool_butt = Some(a - haft * s);
        p.fingers[L] = Some(Fingers::Tool);
    }
    // a beginner looks for their balance after the blow, and the front foot is lifted and set down again
    let sway = raw
        * step(0.02, 0.14, chain.s)
        * (1.0 - step(0.5, 0.95, chain.s))
        * (ROUND * (chain.s - 0.02) / 0.55).sin()
        * who.style.weight;
    p.hip[0] += 0.09 * sway;
    p.spine[2] += 0.2 * sway;
    p.chest[2] += 0.1 * sway;
    p.spine[0] -= 0.16 * sway.abs();
    let lift = std::f64::consts::PI * clamp((chain.s - 0.16) / 0.4, 0.0, 1.0);
    p.foot[L][1] += 0.07 * raw * lift.sin();
    work::near(p, m);
    chain
}

pub const STRIKE_TIME: f64 = 1.25;
const STRIKE_AT: f64 = 0.5;
/// The swing of a sword: 0 guard, 1 wound up, -1 the end of the follow-through; time in seconds from the hit.
const SWING: [Point; 11] = [
    key(-0.625, 0.0),
    key(-0.52, -0.04),
    key(-0.26, 0.97),
    flat(-0.15, 1.07),
    (0.0, -0.3, Some(-10.0)),
    key(0.13, -1.04),
    key(0.2, -0.82),
    key(0.31, -0.56),
    key(0.43, -0.2),
    key(0.55, 0.0),
    key(0.625, 0.0),
];
/// Guard, wound up, through.
type Stroke = [V3; 3];
const HIP_STROKE: Stroke = [[0.0, -0.065, 0.0], [-0.07, -0.04, -0.1], [0.05, -0.12, 0.2]];
const PELVIS: Stroke = [[0.0, 0.0, 0.0], [0.02, -0.34, 0.0], [0.1, 0.3, 0.0]];
const SPINE: Stroke = [[0.05, -0.05, 0.0], [-0.04, -0.2, 0.0], [0.24, 0.08, 0.0]];
const CHEST: Stroke = [[0.02, -0.12, 0.0], [-0.08, -0.38, 0.0], [0.1, 0.14, 0.0]];
const HAND_R: Stroke = [[0.14, -0.5, 0.5], [0.5, 0.34, -0.08], [-0.36, -0.42, 0.9]];
const HAND_L: Stroke = [[0.14, -0.55, 0.45], [0.12, -0.3, 0.66], [0.4, -0.7, 0.2]];
const BLADE: Stroke = [[0.1, 0.8, 0.5], [0.25, 0.5, -0.8], [-0.5, -0.34, 0.8]];

fn pose_at([guard, wound, through]: Stroke, v: f64) -> V3 {
    mixv(guard, if v > 0.0 { wound } else { through }, v.abs())
}

/// A blow with a sword: from guard over the shoulder, a step into it, through past the body, back by a lower way.
pub fn strike(phase: f64, who: &Actor) -> Pose {
    let mut p = Pose::REST;
    let t = STRIKE_TIME;
    // from -t/2 to t/2 round the hit; each part reads the swing its own lead early
    let s = (((phase - STRIKE_AT) % 1.0 + 1.5) % 1.0 - 0.5) * t;
    let u = |lead: f64| {
        let x = ((s + lead + t / 2.0) % t + t) % t - t / 2.0;
        line(&SWING, x)
    };
    let (h, trunk, arm) = (u(0.085), u(0.055), u(0.02));
    p.hip = pose_at(HIP_STROKE, h);
    p.pelvis = pose_at(PELVIS, h);
    p.spine = pose_at(SPINE, trunk);
    p.chest = pose_at(CHEST, trunk);
    p.hand[R] = pose_at(HAND_R, arm);
    p.hand[R][2] = mix(p.hand[R][2], pose_at(HAND_R, u(0.0))[2], 0.6);
    p.hand[L] = pose_at(HAND_L, arm);
    p.tool = unit(pose_at(BLADE, u(-0.02)));
    // the hand goes over the shoulder and passes in front of the body; on the way back it takes a lower way
    let half = |x: f64| (std::f64::consts::PI * x).sin();
    let over = if arm > 0.0 {
        half(clamp(arm, 0.0, 1.0))
    } else {
        0.0
    };
    let across = if arm < 0.0 {
        half(clamp(-arm, 0.0, 1.0))
    } else {
        0.0
    };
    let back = if s > 0.2 {
        half(step(0.2, 0.55, s))
    } else {
        0.0
    };
    p.hand[R] = add(
        p.hand[R],
        [
            0.16 * over,
            0.22 * over - 0.12 * back,
            0.22 * over + 0.3 * across + 0.1 * back,
        ],
    );
    // the trunk gives after the cut
    let give = if s > 0.0 {
        s / 0.09 * (1.0 - s / 0.09).exp() * who.style.weight
    } else {
        0.0
    };
    p.hip[1] -= 0.015 * give;
    p.chest = add(p.chest, [0.07 * give, 0.0, 0.0]);
    // the front foot steps into the blow and later back, the rear heel turns up with the hips
    let go = |a: f64, b: f64| clamp((s - a) / (b - a), 0.0, 1.0);
    let (fwd, home) = (go(-0.3, -0.06), go(0.26, 0.5));
    p.foot[L] = [
        0.07,
        0.085 * half(fwd) + 0.05 * half(home),
        0.16 + 0.27 * (ease(fwd) - ease(home)),
        -0.18 * half(fwd),
    ];
    p.foot[R] = [
        0.11,
        0.0,
        -0.18,
        0.55 * clamp(-h, 0.0, 1.0) + 0.12 * clamp(h, 0.0, 1.0),
    ];
    // the eyes stay on the one who is struck at
    let yaw = p.pelvis[1] + p.spine[1] + p.chest[1];
    let bow = p.pelvis[0] + p.spine[0] + p.chest[0];
    p.neck = [-0.3 * bow, -0.48 * yaw, 0.0];
    p.head = [-0.35 * bow, -0.48 * yaw, 0.0];
    p
}
