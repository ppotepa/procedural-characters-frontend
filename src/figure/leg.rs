//! One leg of a walker: the patterns of walking, running and hauling, the way of a foot and the bend of a knee.
use super::actor::{Action, Actor};
use super::gait::{pace_mean, pace_of, pace_sum};
use super::math::{bump, clamp, mix, part1, step, RAD};
use super::pose::R;
use super::state;

/// A knot of a smooth curve; where no slope is given it follows the neighbours.
#[derive(Clone, Copy)]
struct Knot {
    x: f64,
    y: f64,
    slope: Option<f64>,
}
fn knot(x: f64, y: f64) -> Knot {
    Knot { x, y, slope: None }
}
fn sloped(x: f64, y: f64, slope: f64) -> Knot {
    Knot {
        x,
        y,
        slope: Some(slope),
    }
}
fn spline(x: f64, knots: &[Knot]) -> f64 {
    let mut i = 1;
    while i < knots.len() - 1 && x > knots[i].x {
        i += 1;
    }
    let (a, b) = (knots[i - 1], knots[i]);
    let h = b.x - a.x;
    let t = clamp((x - a.x) / h, 0.0, 1.0);
    let slope = |j: usize| {
        knots[j].slope.unwrap_or_else(|| {
            if j > 0 && j < knots.len() - 1 {
                (knots[j + 1].y - knots[j - 1].y) / (knots[j + 1].x - knots[j - 1].x)
            } else {
                0.0
            }
        })
    };
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * a.y
        + (t3 - 2.0 * t2 + t) * h * slope(i - 1)
        + (3.0 * t2 - 2.0 * t3) * b.y
        + (t3 - t2) * h * slope(i)
}

/// The pattern of one way of going.
pub(super) struct Gait {
    /// Share of the cycle on the ground.
    pub duty: f64,
    pub time: f64,
    /// Where the foot lands and leaves, in leg lengths.
    pub front: f64,
    pub back: f64,
    /// Heel up (+) or toes up (-) at landing.
    land: f64,
    flat: f64,
    /// From where the heel starts to come up to toe-off, and how far it comes.
    heel: f64,
    off: f64,
    /// The foot's way forward in the air.
    air: &'static [[f64; 2]],
    /// Pitch in the air.
    tip: &'static [[f64; 2]],
    /// Degrees while down (share of that time, angle).
    knee: &'static [[f64; 2]],
    /// How much more the knee bends in taking the weight.
    give: [f64; 2],
    /// Degrees in the air (share of that time, angle).
    swing: &'static [[f64; 2]],
    /// The body flies, this much higher than thrown, the foot so much more.
    pub arc: bool,
    pub bulge: f64,
    pub float: f64,
    pub lo: f64,
    pub hi: f64,
}
const WALK: Gait = Gait {
    duty: 0.6,
    time: 1.08,
    front: 0.4,
    back: 0.5,
    land: -0.22,
    flat: 0.12,
    heel: 0.6,
    off: 0.95,
    air: &[[0.3, -0.24], [0.62, 0.23], [0.86, 0.43]],
    tip: &[[0.25, 0.55], [0.62, -0.08]],
    knee: &[
        [0.0, 4.0],
        [0.17, 7.0],
        [0.54, 6.0],
        [0.76, 8.0],
        [0.9, 19.0],
        [1.0, 38.0],
    ],
    give: [0.17, 12.0],
    swing: &[[0.28, 62.0], [0.55, 48.0], [0.85, 9.0]],
    arc: false,
    bulge: 0.0,
    float: 0.0,
    lo: 0.0,
    hi: 0.37,
};
const RUN: Gait = Gait {
    duty: 0.335,
    time: 0.7,
    front: 0.22,
    back: 0.495,
    land: 0.14,
    flat: 0.25,
    heel: 0.45,
    off: 1.15,
    air: &[[0.18, -0.6], [0.45, -0.22], [0.74, 0.35], [0.9, 0.4]],
    tip: &[[0.25, 1.25], [0.55, 0.55], [0.82, 0.0]],
    knee: &[
        [0.0, 22.0],
        [0.2, 33.0],
        [0.45, 38.0],
        [0.75, 28.0],
        [1.0, 15.0],
    ],
    give: [0.4, 9.0],
    swing: &[[0.14, 62.0], [0.42, 94.0], [0.64, 90.0], [0.83, 46.0]],
    arc: true,
    bulge: 0.052,
    float: 0.11,
    lo: 0.16,
    hi: 0.43,
};
const HAUL: Gait = Gait {
    duty: 0.64,
    time: 1.3,
    front: 0.2,
    back: 0.22,
    land: -0.08,
    flat: 0.12,
    heel: 0.65,
    off: 0.55,
    air: &[[0.45, -0.02]],
    tip: &[[0.4, 0.2], [0.8, -0.05]],
    knee: &[[0.0, 15.0], [0.55, 17.0], [0.85, 19.0], [1.0, 30.0]],
    give: [0.18, 10.0],
    swing: &[[0.35, 48.0], [0.65, 38.0], [0.86, 20.0]],
    arc: false,
    bulge: 0.0,
    float: 0.0,
    lo: 0.0,
    hi: 0.37,
};

/// Only walking, running and hauling have a pattern of their own; a body that stands goes nowhere.
pub(super) fn gait_of(action: Action) -> &'static Gait {
    match action {
        Action::Run => &RUN,
        Action::Haul => &HAUL,
        _ => &WALK,
    }
}
/// Ground speed in leg lengths a second.
pub(super) fn speed_of(action: Action) -> f64 {
    let g = gait_of(action);
    (g.front + g.back) / g.duty / g.time
}

/// One leg at a moment: where in its own cycle it is (from its landing) and the shape of its step.
#[derive(Clone, Copy)]
pub(super) struct Leg {
    pub u: f64,
    /// Share of the cycle on the ground.
    pub duty: f64,
    action: Action,
    pub front: f64,
    pub back: f64,
    give: f64,
    heel: f64,
    stiff: f64,
    soft: f64,
}
/// `mood` adds to the time on the ground and to how the knee gives, and a hurt leg is down for a shorter time while the
/// sound one stays longer. The way on the ground is as long as the time on it asks, so that the foot does not slide.
pub(super) fn gait_leg(action: Action, side: usize, beat: f64, mood: Option<&state::Mood>) -> Leg {
    let g = gait_of(action);
    let d = mood.map_or(0.0, |m| m.depth).min(3.0);
    let hurt = mood.is_some_and(|m| m.side == Some(side));
    let cut = if hurt { g.duty * 0.15 * d } else { 0.0 };
    let longer = if d != 0.0 && !hurt { 0.05 * d } else { 0.0 };
    let duty = clamp(
        g.duty - cut + mood.map_or(0.0, |m| m.duty) + longer,
        g.duty * 0.58,
        g.duty + 0.15,
    );
    let more = (g.front + g.back) * (duty / g.duty - 1.0);
    let offset = if side == R { 0.0 } else { 0.5 };
    Leg {
        u: part1(beat + offset - 0.6 * cut),
        duty,
        action,
        front: g.front + 0.45 * more,
        back: g.back + 0.55 * more,
        give: mood.map_or(1.0, |m| m.give) * if hurt { 0.4 } else { 1.0 },
        heel: mood.map_or(0.0, |m| m.heel),
        stiff: if hurt {
            0.2 * d
        } else {
            mood.map_or(0.0, |m| m.stiff)
        },
        soft: if hurt { d } else { 0.0 },
    }
}

/// The foot by the plain pattern.
pub(super) struct Step {
    pub forward: f64,
    /// A marker for the air: `stepped` and the feelings raise or lower it.
    pub lift: f64,
    pub pitch: f64,
    /// Size of this step.
    pub size: f64,
    /// Under 1 when the step is too small to leave the ground.
    pub gate: f64,
}
/// With a changing pace (of `paced`, at time `t`): on the ground the foot goes back exactly with the ground, where it lands
/// follows from the speed over its time there, and in the air it goes from where it left to where it will land.
pub(super) fn foot_at(leg: &Leg, u: f64, paced: Option<&Actor>, t: f64) -> Step {
    let g = gait_of(leg.action);
    let (duty, front, back) = (leg.duty, leg.front, leg.back);
    let soft = 1.0 - 0.18 * leg.soft;
    let down = |v: f64| {
        ((g.land + leg.heel) * (1.0 - step(0.0, g.flat, v))
            + g.off * clamp((v - g.heel) / (1.0 - g.heel), 0.0, 1.0).powi(2))
            * soft
    };
    let way = front + back;
    let rate = way / duty;
    let paced = paced.filter(|w| w.pace.is_some());
    let landed = if paced.is_some() { t - u } else { 0.0 };
    let over = |c: f64| paced.map_or(1.0, |w| pace_mean(w, c, c + duty));
    let m0 = over(landed);
    if u < duty {
        let forward = match paced {
            Some(w) => front * m0 - rate * (pace_sum(w, t) - pace_sum(w, landed)),
            None => front - way * (u / duty),
        };
        return Step {
            forward,
            lift: 0.0,
            pitch: down(u / duty) * m0,
            size: m0,
            gate: 1.0,
        };
    }
    let w = (u - duty) / (1.0 - duty);
    let dz = -rate * (1.0 - duty);
    let dp = (2.0 * g.off / (1.0 - g.heel) * (1.0 - duty) / duty).min(2.0);
    let m1 = over(landed + 1.0);
    let mut path = vec![sloped(0.0, -back, dz)];
    path.extend(g.air.iter().map(|&[x, y]| knot(x, y)));
    path.push(sloped(1.0, front, dz));
    let (mut z, mut size, mut gate) = (spline(w, &path), 1.0, 1.0);
    if let Some(who) = paced {
        // the full step, made as big as this one is, and bent at both ends to meet the ground
        let ms = (m0 + m1) / 2.0;
        let (w2, w3) = (w * w, w * w * w);
        let (from, to) = (-back * m0, front * m1);
        size = mix(m0, m1, w);
        gate = clamp(m0.max(m1).max((to - from).abs() / way) / 0.6, 0.0, 1.0);
        z = ms * z
            + (2.0 * w3 - 3.0 * w2 + 1.0) * (from + ms * back)
            + (3.0 * w2 - 2.0 * w3) * (to - ms * front)
            + (w3 - 2.0 * w2 + w) * (dz * (pace_of(who, landed + duty) - ms))
            + (w3 - w2) * (dz * (pace_of(who, landed + 1.0) - ms));
    }
    let mut tips = vec![sloped(0.0, down(1.0), dp)];
    tips.extend(g.tip.iter().map(|&[x, y]| knot(x, y * soft)));
    tips.push(sloped(1.0, down(0.0), 0.0));
    Step {
        forward: z,
        lift: 0.1 * (std::f64::consts::PI * w).sin() * (1.0 - 0.2 * leg.soft),
        pitch: spline(w, &tips) * size,
        size,
        gate,
    }
}
/// How far the knee is bent at `u`, in radians: one curve round the whole cycle.
pub(super) fn knee_at(leg: &Leg, u: f64, weight: f64) -> f64 {
    let g = gait_of(leg.action);
    let duty = leg.duty;
    let [at, more] = g.give;
    let mut own: Vec<Knot> = g
        .knee
        .iter()
        .map(|&[v, a]| knot(v * duty, a))
        .chain(
            g.swing
                .iter()
                .map(|&[v, a]| knot(duty + v * (1.0 - duty), a)),
        )
        .collect();
    let last = own[own.len() - 1];
    let (first, second) = (own[0], own[1]);
    let mut round = vec![knot(last.x - 1.0, last.y)];
    round.append(&mut own);
    round.push(knot(1.0, first.y));
    round.push(knot(1.0 + second.x, second.y));
    let bent = 6.0
        + (spline(u, &round) - 6.0) * (1.0 - leg.stiff)
        + more * weight * leg.give * bump(u / duty - at, at * 0.9);
    bent.max(4.0) * RAD
}
