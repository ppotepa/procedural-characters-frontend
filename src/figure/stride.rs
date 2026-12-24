//! The legs as they are at last: placed under the body, which first takes the curve and the change of speed.
use super::actor::Pace;
use super::actor::{Action, Actor, Body};
use super::gait::{pace_of, pace_size, pace_sum, stride_of, tempo_of};
use super::leg::{foot_at, gait_leg, gait_of, knee_at, speed_of, Leg};
use super::math::{clamp, mix, mul, part1, step, turn, V3};
use super::pose::{ankle_of, leg_span, Pose, L, R, SIDE};
use super::state;

fn accel(who: &Actor, t: f64) -> f64 {
    (pace_sum(who, t + 0.65) - 2.0 * pace_sum(who, t + 0.25) + pace_sum(who, t - 0.15)) / 0.16
}
/// The first foot to leave the ground of one who sets out, and on which side the other one stays (+1: left).
fn first_step(who: &Actor, pace: Pace) -> (f64, f64) {
    let duty = gait_of(who.action).duty;
    let from = pace.at + 0.2 * pace.over;
    let (r, l) = (part1(duty - from), part1(duty - 0.5 - from));
    (from + r.min(l), if r < l { 1.0 } else { -1.0 })
}
/// How far a body that is about to set out has gathered itself (0 to 1).
fn gathered(who: &Actor, t: f64) -> f64 {
    let Some(p) = who.pace.filter(|p| p.to > p.from + 0.1) else {
        return 0.0;
    };
    let f = first_step(who, p).0;
    (p.to - p.from).min(1.0) * step(f - 0.85, f - 0.25, t) * (1.0 - step(f - 0.05, f + 0.5, t))
}
/// What stands the body down as it gathers itself to set out, as it brakes, and the settling after it has stopped: the
/// knees give twice, the second time less.
fn braking(who: &Actor, t: f64) -> f64 {
    let Some(p) = who.pace else { return 0.0 };
    let gather = 0.045 * gathered(who, t);
    if p.to >= p.from {
        return who.style.weight * gather;
    }
    let x = (t - p.at - p.over) / 0.9;
    let a = accel(who, t - 0.25);
    let settle = if x > -0.4 && x < 1.0 {
        0.05 * (std::f64::consts::PI * (x + 0.4) / 1.4).sin().powi(2)
    } else {
        0.0
    };
    who.style.weight * ((p.from - p.to) * settle + 0.085 * clamp(-a, 0.0, 1.0) + gather)
}
/// The body in a curve and in a change of speed; before the legs are placed, which then reach for it.
fn curving(p: &mut Pose, who: &Actor, m: &Body, t: f64) {
    if let Some(pace) = who.pace {
        // the body leads the change: it falls forward before the first foot leaves and leans far back to stop
        let a = accel(who, t);
        let run = if who.action == Action::Run { 1.1 } else { 1.0 };
        let lean = clamp(a * if a > 0.0 { 0.19 } else { 0.34 }, -0.27, 0.2) * run;
        let dec = clamp(-a, 0.0, 1.0);
        let w = gathered(who, t);
        let side = first_step(who, pace).1;
        p.pelvis[0] += lean + 0.11 * w;
        p.head[0] -= 0.65 * lean + 0.05 * w;
        p.hip[2] += 0.35 * lean - 0.025 * w;
        // before the first step the weight goes over the leg that stays
        p.hip[0] += side * 0.075 * w;
        p.pelvis[2] += side * 0.035 * w;
        p.spine[2] -= side * 0.05 * w;
        for hand in &mut p.hand {
            // the arms come forward to stop and go back to start
            hand[2] += 0.3 * dec - 0.16 * w;
            hand[0] += 0.07 * dec;
        }
    }
    if who.veer == 0.0 {
        return;
    }
    // into the curve from the feet, as far as speed and turning ask (a body of 1.7 m); the eyes first and most, then
    // shoulders, then hips
    let speed =
        speed_of(who.action) * tempo_of(who) * stride_of(who) * m.leg * pace_of(who, t) * 1.7;
    let lean = clamp((speed * who.veer / 9.81).atan(), -0.31, 0.31);
    let s = 1.1 * (who.veer / 1.8).tanh();
    p.pelvis[2] -= lean;
    p.hip[0] += lean.sin() * m.hip_y / m.leg * 0.85;
    p.head[2] += 0.55 * lean;
    p.pelvis[1] += 0.08 * s;
    p.spine[1] += 0.06 * s;
    p.chest[1] += 0.12 * s;
    p.neck[1] += 0.16 * s;
    p.head[1] += 0.3 * s;
    for n in [L, R] {
        let side = SIDE[n];
        let hand = &mut p.hand[n];
        hand[2] = 0.1 + (hand[2] - 0.1) * (1.0 - 0.14 * side * s);
        hand[0] += 0.07 * (-side * s).max(0.0); // the outer arm swings wider
    }
}

// ---------------------------------------------------------------- the legs as they are at last
/// One leg with what this person and this step add to the pattern.
#[derive(Clone, Copy)]
struct Placed {
    leg: Leg,
    side: usize,
    aside: f64,
    dz: f64,
    up: f64,
    tilt: f64,
    out: f64,
    hip: V3,
}
/// What the placing of both legs reads.
struct Stride<'a, 'b> {
    who: &'b Actor<'a>,
    m: Body,
    hip: V3,
    k: f64,
    tame: f64,
}
impl Stride<'_, '_> {
    /// The foot of a leg at `u`: its pattern, carried over with what this person and this step add.
    fn foot(&self, l: &Placed, u: f64, t: f64) -> [f64; 4] {
        let f = foot_at(&l.leg, u, Some(self.who), t);
        let size = f.size.min(1.0);
        [
            l.aside,
            0.0,
            (f.forward + l.dz * size) * self.k,
            (f.pitch + l.tilt * size) * self.tame,
        ]
    }
    /// The ankle beside its hip joint: its height, and what of the leg's length is left for up and down with this knee.
    fn reach(&self, l: &Placed, foot: [f64; 4], knee: f64) -> (f64, f64) {
        let leg = self.m.leg;
        let a = ankle_of(&self.m, foot, l.side, l.out).at;
        let dx = a[0] - self.hip[0] * leg - l.hip[0];
        let dz = a[2] - self.hip[2] * leg - l.hip[2];
        let r = leg_span(knee) * leg;
        (
            a[1],
            (r * r - dx * dx - dz * dz).max(0.3 * leg * leg).sqrt(),
        )
    }
    /// The height of the pelvis that leg asks for.
    fn ask(&self, l: &Placed, u: f64, t: f64, knee: Option<f64>) -> f64 {
        let knee = knee.unwrap_or_else(|| knee_at(&l.leg, u, self.who.style.weight));
        let (y, v) = self.reach(l, self.foot(l, u, t), knee);
        y + v - l.hip[1]
    }
    /// The height of the pelvis at moment `t` with each leg `ahead` of where it is now.
    fn height(&self, legs: &[Placed; 2], t: f64, ahead: f64) -> f64 {
        let at = legs.map(|l| (l, part1(l.leg.u + ahead)));
        if gait_of(self.who.action).arc {
            self.flying(&at, t)
        } else {
            self.walking(&at, t)
        }
    }
    /// The softly lowest of what both legs ask.
    fn walking(&self, at: &[(Placed, f64); 2], t: f64) -> f64 {
        let (soft, far) = (0.006 * self.m.leg, 0.25 * self.m.leg);
        let mut all = Vec::with_capacity(4);
        for &(l, u) in at {
            let duty = l.leg.duty;
            let v = if u < duty {
                u
            } else if u > (1.0 + duty) / 2.0 {
                0.0
            } else {
                duty
            };
            let w = u.min(duty);
            let when = if v == 0.0 && u > duty { 1.0 - u } else { v - u };
            let fade = if u < duty {
                step(duty - 0.12, duty, u)
            } else if u > 0.8 {
                1.0 - step(0.84, 1.0, u)
            } else {
                1.0
            };
            all.push(self.ask(&l, v, t + when, None) + far * fade);
            if u < duty + 0.08 {
                // never further than the leg is long
                all.push(self.ask(&l, w, t + w - u, Some(0.14)) + far * step(duty, duty + 0.08, u));
            }
        }
        let low = all.iter().copied().fold(f64::INFINITY, f64::min);
        let sum: f64 = all.iter().map(|h| ((low - h) / soft).exp()).sum();
        low - soft * sum.ln()
    }
    /// On a leg, or in the air: from the leg that left to the leg that will land, as a thrown thing goes.
    fn flying(&self, at: &[(Placed, f64); 2], t: f64) -> f64 {
        if let Some(&(l, u)) = at.iter().find(|(l, u)| *u < l.leg.duty) {
            return self.ask(&l, u, t, None);
        }
        let [first, second] = *at;
        let left_one = if second.1 - second.0.leg.duty < first.1 - first.0.leg.duty {
            second
        } else {
            first
        };
        let coming = if second.1 > first.1 { second } else { first };
        let duty = left_one.0.leg.duty;
        let since = left_one.1 - duty;
        let span = since + 1.0 - coming.1;
        let tau = since / span;
        let h = 0.02;
        let (left, lands) = (t - since, t + 1.0 - coming.1);
        let (a, c) = (&left_one.0, &coming.0);
        let h0 = self.ask(a, duty, left, None);
        let h1 = self.ask(c, 0.0, lands, None);
        let most = 1.5 * self.m.leg;
        let s0 = clamp(
            (h0 - self.ask(a, duty - h, left - h, None)) / h,
            -most,
            most,
        ) * span;
        let s1 = clamp((self.ask(c, h, lands + h, None) - h1) / h, -most, most) * span;
        let (t2, t3) = (tau * tau, tau * tau * tau);
        (2.0 * t3 - 3.0 * t2 + 1.0) * h0
            + (t3 - 2.0 * t2 + tau) * s0
            + (3.0 * t2 - 2.0 * t3) * h1
            + (t3 - t2) * s1
            + gait_of(self.who.action).bulge
                * self.m.leg
                * 16.0
                * (tau * (1.0 - tau)).powi(2)
                * pace_size(self.who, t)
    }
    /// The foot of a leg in the air: the height it comes to if the knee is bent as the curve says, held to the ground at
    /// toe-off and landing. `hips` gives the height of the pelvis at a time ahead of now.
    fn lifted(
        &self,
        l: &Placed,
        t0: f64,
        now: f64,
        hips: &dyn Fn(f64) -> f64,
        foot: &mut [f64; 4],
    ) {
        let g = gait_of(self.who.action);
        let (u, duty) = (l.leg.u, l.leg.duty);
        let now4 = foot_at(&l.leg, u, Some(self.who), t0);
        let w = (u - duty) / (1.0 - duty);
        let lf = clamp(1.0 + l.up / 0.1, 0.3, 1.5)
            * (0.4 + 0.6 * self.k.min(1.0))
            * (0.15 + 0.85 * now4.size.min(1.0));
        let weight = self.who.style.weight;
        let (a, z) = (knee_at(&l.leg, duty, weight), knee_at(&l.leg, 0.0, weight));
        let at = |v: f64, d: f64, h: f64| {
            let q = self.foot(l, v, t0 + d);
            let x = if v < duty {
                0.0
            } else {
                (v - duty) / (1.0 - duty)
            };
            let base = mix(a, z, x);
            let knee = (base + (knee_at(&l.leg, v % 1.0, weight) - base) * lf).max(0.07);
            let (y, r) = self.reach(l, [q[0], 0.0, q[2], q[3]], knee);
            (h + l.hip[1] - r - y) / self.m.leg
        };
        let from = at(duty, duty - u, hips(duty - u));
        let to = at(0.99999999, 1.0 - u, hips(1.0 - u));
        let gate = now4.gate;
        let y = at(u, 0.0, now) - from * (1.0 - step(0.0, 0.4, w)) - to * step(0.55, 1.0, w)
            + g.float * step(0.0, 0.34, w) * (1.0 - step(0.7, 1.0, w)) * now4.size.min(1.0).powi(2);
        let e = 0.04 * (std::f64::consts::PI * w).sin();
        // even the smallest step leaves the ground
        foot[1] = ((y + y.hypot(e)) / 2.0).max(0.0) * gate
            + 0.012 * clamp(gate * 12.0, 0.0, 1.0) * (std::f64::consts::PI * w).sin().powi(2);
    }
}

/// The legs as they are at last: length of step, the swing of the arms, and from the knees the height of the hips and the
/// way of the foot in the air. `hip[1]` comes in as what sinks the body (0 or less) and `spring` as how much it bounces.
pub fn strode(p: &mut Pose, who: &Actor) {
    let g = gait_of(who.action);
    let m = Body::new(who.person, who.style);
    let k = stride_of(who);
    let beat = who.phase;
    let mood = state::mood_of(who);
    let t0 = p.beat.take().unwrap_or(beat);
    let sink = p.hip[1].min(0.0) * m.leg;
    let manner = who.manner();
    let bounce = who.style.bounce * manner.bounce * p.spring;
    p.spring = 1.0;
    curving(p, who, &m, t0);
    for hand in &mut p.hand {
        hand[2] = 0.1 + (hand[2] - 0.1) * who.style.swing * manner.swing;
    }
    let across = turn(p.pelvis)[0];
    let legs = [L, R].map(|side| {
        let leg = gait_leg(who.action, side, beat, mood.as_ref());
        let was = foot_at(&leg, leg.u, None, 0.0);
        Placed {
            leg,
            side,
            aside: p.foot[side][0],
            dz: p.foot[side][2] - was.forward,
            up: p.foot[side][1] - was.lift,
            tilt: p.foot[side][3] - was.pitch,
            out: 0.14 + p.toes[side],
            hip: mul(across, SIDE[side] * 0.047 * m.w),
        }
    });
    let stride = Stride {
        who,
        m,
        hip: p.hip,
        k,
        tame: 0.45 + 0.55 * k.min(1.0),
    };
    // standing, the hips are where a stander has them
    let high = |d: f64| {
        let h = stride.height(&legs, t0 + d, d);
        match who.pace {
            Some(_) => mix(m.hip_y - 0.014 * m.leg, h, pace_size(who, t0 + d)),
            None => h,
        }
    };
    let start = -legs[R].leg.u;
    let edge = if bounce == 1.0 {
        0.0
    } else {
        let (a, b) = (high(start + g.lo), high(start + g.hi));
        if bounce > 1.0 {
            a.max(b)
        } else {
            a.min(b)
        }
    };
    let hips = |d: f64| {
        let h = high(d);
        let h = if bounce == 1.0 {
            h
        } else {
            edge + (h - edge) * bounce
        };
        h + sink - braking(who, t0 + d) * m.leg
    };
    let now = hips(0.0);
    p.hip[1] = (now - m.hip_y) / m.leg;
    for l in &legs {
        let mut foot = stride.foot(l, l.leg.u, t0);
        if l.leg.u >= l.leg.duty {
            stride.lifted(l, t0, now, &hips, &mut foot);
        }
        p.foot[l.side] = foot;
    }
}
