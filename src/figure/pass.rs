//! From one thing to another: between the old action, still going on, and the new one. Each part has its own share of
//! the time: hips first, then the trunk, the arms, the head.
use super::actor::{Action, Actor, Body};
use super::math::{add, app, clamp, len, mix, mixv, mul, step, sub, turn, unapp, unit, M3, V3};
use super::mood::{quality, quint};
use super::pose::{ankle_of, leg_span, Pose, Skeleton, Stance, L, R, SIDE};
use super::standing::habit;
use super::work::{tool_of, Tool};
use std::f64::consts::PI;

/// From and to, as shares of the passing, for each part.
const HIPS: [f64; 2] = [0.0, 0.65];
const PELVIS: [f64; 2] = [0.0, 0.7];
const SPINE: [f64; 2] = [0.08, 0.8];
const CHEST: [f64; 2] = [0.15, 0.85];
const NECK: [f64; 2] = [0.2, 0.92];
const HEAD: [f64; 2] = [0.24, 0.98];
const EYES: [f64; 2] = [0.0, 0.5];
const SHOULDERS: [f64; 2] = [0.15, 0.9];
const HANDS: [f64; 2] = [0.2, 0.96];
const WRISTS: [f64; 2] = [0.3, 1.0];
const TOOL: [f64; 2] = [0.2, 1.0];
const LIE: [f64; 2] = [0.12, 0.92];
const FEET: [[f64; 2]; 2] = [[0.0, 0.54], [0.46, 1.0]];
/// How high a foot goes on its way to another place (leg lengths).
const LIFT: f64 = 0.11;

/// A hand goes round the shoulder, not through it: it keeps this share of an arm's length away, and before the chest
/// where it passes trunk or head.
const NEAR: f64 = 0.55;
const FRONT: f64 = 0.55;
/// Where the tool changes, both hands come down empty beside the hips half way, the right one as to the belt
/// (outward, up, forward from the shoulder), and the tool lies there hanging down.
const BY_HIP: [V3; 2] = [[0.14, -0.82, 0.1], [0.22, -0.78, 0.16]];
const LAID: V3 = [0.0, -1.0, 0.35];
/// When each hand goes there and on again (left, right), and when the head looks.
const WAYS: [[[f64; 2]; 2]; 2] = [[[0.04, 0.48], [0.64, 0.99]], [[0.04, 0.48], [0.54, 0.96]]];
const LOOKS: [f64; 2] = [0.2, 0.8];
const SAME: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// What is seen in a hand; dough and a load are not.
fn seen_tool(who: &Actor) -> Option<Tool> {
    tool_of(who).filter(|t| !matches!(t, Tool::Dough | Tool::Load))
}

/// Seconds from one action to another (the same: a change of mood, wound or company).
pub fn pass_time(was: &Actor, now: &Actor) -> f64 {
    let (a, b) = (was.action, now.action);
    if a == b {
        1.0
    } else if a.lies() || b.lies() {
        1.8
    } else if b == Action::Hit {
        0.25
    } else if a == Action::Hit {
        0.7
    } else if a.works() != b.works() || seen_tool(was) != seen_tool(now) {
        // a load is put down or taken up, or one tool for another
        1.5
    } else if a == Action::Strike || b == Action::Strike {
        0.8
    } else if a.busy() || b.busy() {
        1.2
    } else if a.moves() && b.moves() {
        0.8
    } else {
        0.95
    }
}

fn share(window: [f64; 2], t: f64) -> f64 {
    quint((t - window[0]) / (window[1] - window[0]))
}

/// How much the old pose was in a habit: a passing lets go of it first.
fn habit_of(was: &Actor, clock: f64) -> f64 {
    if was.action.moves() || was.action.busy() || was.action.takes_all() {
        return 0.0;
    }
    let sec = clock + 50.0 * (was.lot(4.0, 0.0) + 1.0);
    habit(was, sec, 1.0 / quality(was).pace).map_or(0.0, |h| h.on.min(1.0))
}

/// Between the pose of the old action `was`, STILL GOING ON (`from`), and of the new one `now` (`to`), `t` from 0 to
/// 1 in even time. Exactly `from` at 0 and `to` at 1, and as fast as each there.
pub fn pass_over(now: &Actor, was: &Actor, clock: f64, from: &Pose, to: &Pose, t: f64) -> Pose {
    if t <= 0.0 {
        return from.clone();
    }
    if t >= 1.0 {
        return to.clone();
    }
    // what is not a place or a measure changes with the picture, half way
    let side = if t < 0.5 { from } else { to };
    let mut out = body(from, to, side, t);
    let off = load(&mut out, from, to, t);
    feet(&mut out, from, to, t);
    // who goes down, or gets up, does it with bent knees
    if out.lie.is_some() {
        out.hip[1] -= 0.42 * (PI * share(LIE, t)).sin();
    }
    let tall = too_high(now, &out)
        - mix(
            too_high(now, from).max(0.0),
            too_high(now, to).max(0.0),
            share(HIPS, t),
        );
    if tall > 0.0 {
        out.hip[1] -= tall;
    }
    let hands = Hands {
        now,
        from,
        to,
        t,
        swap: seen_tool(was) != seen_tool(now),
        tooled: seen_tool(was).is_some() || seen_tool(now).is_some(),
        habit: habit_of(was, clock),
        off,
    };
    hands.pass(&mut out);
    out
}

/// The trunk, head and limbs that are plain measures.
fn body(from: &Pose, to: &Pose, side: &Pose, t: f64) -> Pose {
    let v3 = |a: V3, b: V3, window| mixv(a, b, share(window, t));
    let both = |a: [[f64; 2]; 2], b: [[f64; 2]; 2], window| {
        [L, R].map(|n| mixv(a[n], b[n], share(window, t)))
    };
    let mut out = side.clone();
    out.hip = v3(from.hip, to.hip, HIPS);
    out.pelvis = v3(from.pelvis, to.pelvis, PELVIS);
    out.spine = v3(from.spine, to.spine, SPINE);
    out.chest = v3(from.chest, to.chest, CHEST);
    out.neck = v3(from.neck, to.neck, NECK);
    out.head = v3(from.head, to.head, HEAD);
    out.eyes = mixv(from.eyes, to.eyes, share(EYES, t));
    out.toes = mixv(from.toes, to.toes, quint(t));
    out.shoulder = both(from.shoulder, to.shoulder, SHOULDERS);
    out.wrist = both(from.wrist, to.wrist, WRISTS);
    out.stance = Stance::between(from.stance, to.stance, quint(t));
    out.foot = [L, R].map(|n| mixv(from.foot[n], to.foot[n], share(FEET[n], t)));
    out.tool = v3(from.tool, to.tool, TOOL);
    out.lie = (from.lie.is_some() || to.lie.is_some()).then(|| {
        let at = |p: &Pose| p.lie.unwrap_or_default();
        mixv(at(from), at(to), share(LIE, t))
    });
    out.grip = [None; 2];
    out.both = None;
    out.aim = None;
    out.fingers = from.fingers;
    if t >= 0.5 {
        out.fingers = to.fingers;
    }
    out
}

/// The load travels from the back to the ground, or back: 0 on the back, 1 laid down. The eyes and the left hand go
/// with it. Returns how far they are turned to it.
fn load(out: &mut Pose, from: &Pose, to: &Pose, t: f64) -> f64 {
    let laid = |q: &Pose| {
        q.work.as_ref().map_or(0.0, |w| {
            w.laid.unwrap_or(if w.bench.is_some() { 1.0 } else { 0.0 })
        })
    };
    let (was, will) = (laid(from), laid(to));
    let k = quint((t - 0.2) / 0.6);
    let off = if was == will { 0.0 } else { (PI * k).sin() };
    let now = mix(was, will, k);
    if now != 0.0 || out.work.is_some() {
        out.work.get_or_insert_with(Default::default).laid = Some(now);
    }
    out.head[1] += 0.4 * off;
    out.head[0] += 0.12 * off;
    out.eyes[1] += 0.2 * off;
    off
}

/// A foot that stands elsewhere is lifted and set, one after the other: off the ground first, then away.
fn feet(out: &mut Pose, from: &Pose, to: &Pose, t: f64) {
    for n in [L, R] {
        let [a, b] = FEET[n];
        let far = (to.foot[n][0] - from.foot[n][0]).hypot(to.foot[n][2] - from.foot[n][2]);
        let away = quint(((t - a) / (b - a) - 0.18) / 0.64);
        for i in [0, 2] {
            out.foot[n][i] = mix(from.foot[n][i], to.foot[n][i], away);
        }
        out.foot[n][1] += LIFT * (1.0 - (-6.0 * far).exp()) * (PI * share(FEET[n], t)).sin();
    }
}

/// How much too high the hips are for the leg to reach its foot, in leg lengths.
fn too_high(who: &Actor, p: &Pose) -> f64 {
    let m = Body::new(who.person, who.style);
    let pelvis = turn(p.pelvis);
    let r = leg_span(0.07) * m.leg;
    let mut over: f64 = -1.0;
    for n in [L, R] {
        let s = SIDE[n];
        let a = ankle_of(&m, p.foot[n], n, 0.14 + p.toes[n]).at;
        let hip = app(&pelvis, m.hip(s));
        let dx = a[0] - p.hip[0] * m.leg - hip[0];
        let dz = a[2] - p.hip[2] * m.leg - hip[2];
        let rise = (0.3 * m.leg * m.leg).max(r * r - dx * dx - dz * dz).sqrt();
        over = over.max((m.hip_y + p.hip[1] * m.leg + hip[1] - a[1] - rise) / m.leg);
    }
    over
}

/// From place `a` to place `b` of a hand, both seen from its shoulder: the way it points and how far it is are mixed
/// apart.
fn arc(a: V3, b: V3, k: f64) -> V3 {
    if k <= 0.0 {
        return a;
    }
    if k >= 1.0 {
        return b;
    }
    let bow = (PI * k).sin();
    let v = mixv(unit(a), unit(b), k);
    let m = 1.0 - len(v).min(1.0);
    let mut long = mix(len(a), len(b), k);
    long += bow * (NEAR - long).max(0.0);
    let mut h = mul(unit(add(v, [0.5 * m * bow, 0.0, m * bow])), long);
    h[2] += bow * step(0.3, -0.05, h[0]) * (FRONT - h[2]).max(0.0);
    h
}

/// The way the tool lies: it goes over before the body; where it changes (`t` given), by way of hanging down at the
/// hip.
fn tool_arc(a: V3, b: V3, t: Option<f64>, k: f64) -> V3 {
    let go = |x: V3, y: V3, k: f64| {
        let v = mixv(x, y, k);
        unit(add(v, [0.0, 0.0, (1.0 - len(v).min(1.0)) * 1.2]))
    };
    let Some(t) = t else {
        return go(a, b, k);
    };
    let q = share(WAYS[R][usize::from(t >= 0.5)], t);
    let laid = unit(LAID);
    if t < 0.5 {
        go(a, laid, q)
    } else {
        go(laid, b, q)
    }
}

/// A hand holds something in this pose.
fn holds(q: &Pose, n: usize) -> bool {
    q.grip[n].is_some() || n == L && q.both.is_some() || n == R && q.aim.is_some()
}
/// The shoulder at rest, where the places of a hand are measured from.
fn shoulder(k: &Skeleton, s: f64) -> V3 {
    add(k.j.chest, app(&k.f.chest, k.m.socket(s)))
}
/// Where a hand is from the shoulder, in arm lengths; a hand that holds, from where it really is.
fn from_shoulder(q: &Pose, k: Option<&Skeleton>, n: usize) -> V3 {
    let s = SIDE[n];
    match k {
        Some(k) if holds(q, n) => {
            let v = unapp(&k.f.chest, sub(k.j.hand[n], shoulder(k, s)));
            mul([s * v[0], v[1], v[2]], 1.0 / k.m.arm)
        }
        _ => q.hand[n],
    }
}

struct Hands<'a, 'b> {
    now: &'a Actor<'b>,
    from: &'a Pose,
    to: &'a Pose,
    t: f64,
    /// The tool changes; some tool is seen.
    swap: bool,
    tooled: bool,
    habit: f64,
    off: f64,
}

impl Hands<'_, '_> {
    fn skeleton(&self, p: &Pose) -> Skeleton {
        Skeleton::new(&Body::new(self.now.person, self.now.style), p, &SAME)
    }

    /// The hands, round the shoulders; a hand that holds, at either end, goes from where it really is to where it
    /// really will be. The tool goes with them.
    fn pass(&self, out: &mut Pose) {
        let (from, to, t) = (self.from, self.to, self.t);
        let needed = self.tooled || [L, R].iter().any(|&n| holds(from, n) || holds(to, n));
        let ends = needed.then(|| (self.skeleton(from), self.skeleton(to)));
        let mut grips = [None; 2];
        for n in [L, R] {
            let a = from_shoulder(from, ends.as_ref().map(|e| &e.0), n);
            let b = from_shoulder(to, ends.as_ref().map(|e| &e.1), n);
            let mut grip = holds(from, n) || holds(to, n);
            let mut at = if self.swap {
                let half = usize::from(t >= 0.5);
                let k = share(WAYS[n][half], t);
                grip = holds(if half == 0 { from } else { to }, n);
                if half == 0 {
                    arc(a, BY_HIP[n], k)
                } else {
                    arc(BY_HIP[n], b, k)
                }
            } else {
                // a habit in the old pose lets go first
                let window = [
                    mix(HANDS[0], 0.0, self.habit),
                    mix(HANDS[1], 0.6, self.habit),
                ];
                arc(a, b, share(window, t))
            };
            if n == L && self.off != 0.0 {
                at = add(at, mul([0.3, 0.05, -0.22], self.off));
            }
            out.hand[n] = at;
            grips[n] = grip.then_some(at);
        }
        if self.swap {
            self.look(out);
        }
        let Some((a, b)) = ends else {
            return;
        };
        let lies = |k: &Skeleton| {
            let v = unapp(&k.f.chest, k.tool);
            [-v[0], v[1], v[2]]
        };
        out.tool = tool_arc(lies(&a), lies(&b), self.swap.then_some(t), share(TOOL, t));
        if grips.iter().any(Option::is_some) {
            let k = self.skeleton(out);
            for n in [L, R] {
                out.grip[n] = grips[n].map(|v| {
                    let s = SIDE[n];
                    let place = [s * v[0] * k.m.arm, v[1] * k.m.arm, v[2] * k.m.arm];
                    add(shoulder(&k, s), app(&k.f.chest, place))
                });
            }
        }
    }

    /// They look where the hand goes.
    fn look(&self, out: &mut Pose) {
        let k = clamp((self.t - LOOKS[0]) / (LOOKS[1] - LOOKS[0]), 0.0, 1.0);
        let g = (PI * k).sin().powi(2);
        out.head[0] += 0.3 * g;
        out.head[1] += -0.32 * g;
        out.neck[0] += 0.1 * g;
        out.eyes[0] += -0.2 * g;
        out.eyes[1] += -0.22 * g;
    }
}
