//! Blows and works: what the body does with a tool and at which place, and what a load does to a body.
//!
//! The reaching and looking shared by all works is here; the swing is in [`super::blow`], each work in
//! [`super::bodies`].
use super::actor::{Action, Actor, Body};
use super::clothes::{Clothes, ANKLE};
use super::math::{add, bump, clamp, dot, len, mix, mixv, mul, step, sub, unit, M3, V3};
use super::person::{Carry, Held};
use super::pose::{Pose, Skeleton, L, R};
use super::{blow, bodies, gait};

/// No turn: works are planned in the figure's own space.
const OWN: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// What a hand works with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Sword,
    Hammer,
    Hoe,
    Axe,
    Saw,
    Needle,
    Knife,
    Spear,
    Bow,
    /// Bare hands at the dough, and arms under a load: nothing to draw.
    Dough,
    Load,
}
/// What is in the right hand: the tool of a work, or else what the person has about them; one who lies has let go.
pub fn tool_of(who: &Actor) -> Option<Tool> {
    // one who sits has put their things aside
    if who.seat.is_some() {
        return None;
    }
    match who.action {
        Action::Hammer => Some(Tool::Hammer),
        Action::Dig => Some(Tool::Hoe),
        Action::Chop => Some(Tool::Axe),
        Action::Saw => Some(Tool::Saw),
        Action::Sew => Some(Tool::Needle),
        Action::Tend => Some(Tool::Dough),
        Action::Haul => Some(Tool::Load),
        Action::Serve | Action::Sleep | Action::Death => None,
        _ => match who.person.held {
            Held::None => None,
            Held::Sword => Some(Tool::Sword),
            Held::Knife => Some(Tool::Knife),
            Held::Spear => Some(Tool::Spear),
            Held::Bow => Some(Tool::Bow),
        },
    }
}

/// What stands on the ground at a work, and the places on it, in the figure's own space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bench {
    Hammer {
        top: f64,
        z: f64,
        piece: V3,
        grip: V3,
    },
    Dig {
        at: V3,
        spot: V3,
    },
    Chop {
        z: f64,
        stump: f64,
        top: f64,
        spot: V3,
    },
    Saw {
        z: f64,
        top: f64,
        cut: V3,
    },
    Tend {
        z: f64,
        top: f64,
        dough: V3,
    },
    Sew {
        stitch: V3,
    },
    Haul,
}

/// The piece of dough as the hands have it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dough {
    pub at: V3,
    pub top: f64,
    pub press: f64,
    pub up: f64,
    pub turn: f64,
}
/// Where the needle is through the cloth, where it went, and how slack the thread hangs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stitch {
    pub at: V3,
    pub need: V3,
    pub slack: f64,
}
/// A sack carried before the chest: its middle, how it is turned and its half sizes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sack {
    pub at: V3,
    pub frame: M3,
    pub size: V3,
}

/// What a work needs beside the body.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Work {
    pub bench: Option<Bench>,
    /// How far along the tool its striking end lies, how far to the side, and how large the tool is.
    pub tool_a: Option<f64>,
    pub tool_f: Option<f64>,
    pub tool_s: Option<f64>,
    /// How far back the end of the haft lies.
    pub tool_butt: Option<f64>,
    /// Where the tongs in the left hand end.
    pub tongs: Option<V3>,
    pub dough: Option<Dough>,
    pub stitch: Option<Stitch>,
    pub sack: Option<Sack>,
    /// How far the load from the back is on its way to the ground (0 to 1); missing: down if there is a bench.
    pub laid: Option<f64>,
}
pub fn time(action: Action) -> f64 {
    match action {
        Action::Strike => blow::STRIKE_TIME,
        Action::Hammer => 1.1,
        Action::Dig => 1.8,
        Action::Chop => 2.0,
        Action::Saw => 1.35,
        Action::Tend => 2.0,
        Action::Sew => 1.6,
        Action::Haul => 1.3,
        Action::Serve => 2.0,
        _ => gait::time(action),
    }
}

/// The bare action: a blow with a sword or the walk under a load; a work at a place begins from rest.
pub fn pose(action: Action, phase: f64, who: &Actor, beat: f64) -> Pose {
    match action {
        Action::Strike => blow::strike(phase, who),
        Action::Haul => gait::haul_step(phase, who, beat),
        Action::Serve => super::flow::stand(phase, who, beat),
        _ => Pose::REST,
    }
}

/// What differs from blow to blow with a sword; called by `flow::livened`.
pub fn unlike(p: &mut Pose, who: &Actor, beat: f64) {
    let v = who.style.vary;
    p.hand[R][0] += 0.07 * v * who.drift(60.0, beat);
    p.hand[R][1] += 0.06 * v * who.drift(61.0, beat);
    p.hand[L][1] += 0.05 * v * who.drift(62.0, beat * 1.4);
    p.tool[0] += 0.12 * v * who.drift(63.0, beat);
    p.spine[0] += 0.05 * v * who.drift(64.0, beat);
    p.hip[1] += -0.015 * v * (1.0 + who.drift(65.0, beat));
}

/// The measures of a body that a work is planned by.
pub struct Measures {
    pub body: Body,
    /// Half the depth of the trunk.
    pub depth: f64,
    /// The size of a hand.
    pub hand: f64,
    /// How much further off a stout body or a long gown keeps a work.
    pub off: f64,
}
impl Measures {
    pub fn new(who: &Actor) -> Self {
        let body = Body::new(who.person, who.style);
        let depth = 0.068 * body.w + 0.036 * body.thick;
        let long = Clothes::of(who.person.outfit).hem == ANKLE;
        Self {
            body,
            depth,
            hand: body.thick * who.style.hands,
            off: (depth - 0.1).max(0.0) + if long { 0.025 } else { 0.0 },
        }
    }
    /// The joints of a pose, unturned.
    pub fn skeleton(&self, p: &Pose) -> Skeleton {
        Skeleton::new(&self.body, p, &OWN)
    }
}

/// How unpractised a hand is, from 0 to 1.
pub fn clumsy(who: &Actor) -> f64 {
    1.0 - clamp(who.person.skill / 100.0, 0.0, 1.0)
}
/// Something chosen anew for every cycle, changed while the tool is on its way up.
pub fn own_lot(who: &Actor, channel: f64, beat: f64) -> f64 {
    let n = beat.floor();
    let t = beat - n;
    mix(
        who.lot(channel, n - 1.0),
        who.lot(channel, n),
        step(0.12, 0.42, t),
    )
}
/// A beginner strikes beside the spot, never more than 0.03 from it; a master hits it again and again.
pub fn stray(who: &Actor, beat: f64) -> V3 {
    let r = 0.03 * clumsy(who).powf(1.6) * own_lot(who, 402.0, beat);
    let a = std::f64::consts::PI * own_lot(who, 403.0, beat);
    [r * a.cos(), 0.0, r * a.sin() * 0.6]
}

/// A smooth line through points (x, value, slope); where a slope is not given it follows from the neighbours.
pub fn line(points: &[(f64, f64, Option<f64>)], x: f64) -> f64 {
    let n = points.len();
    let mut i = 1;
    while i < n - 1 && x > points[i].0 {
        i += 1;
    }
    let slope = |j: usize| {
        let (_, v, given) = points[j];
        if let Some(given) = given {
            return given;
        }
        if j == 0 || j + 1 >= n {
            return 0.0;
        }
        let (before, after) = (points[j - 1], points[j + 1]);
        if (v - before.1) * (after.1 - v) <= 0.0 {
            0.0
        } else {
            (after.1 - before.1) / (after.0 - before.0)
        }
    };
    let ((x0, a, _), (x1, c, _)) = (points[i - 1], points[i]);
    let w = x1 - x0;
    let t = clamp((x - x0) / w, 0.0, 1.0);
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * a
        + (t3 - 2.0 * t2 + t) * w * slope(i - 1)
        + (3.0 * t2 - 2.0 * t3) * c
        + (t3 - t2) * w * slope(i)
}
/// The place of the right hand for a tool that lies along `d` to strike `spot`: its end `a` along and `f` to the
/// striking side (down for a level tool, forward for a raised one).
pub fn hand_for(spot: V3, d: V3, a: f64, f: f64) -> V3 {
    let side = unit(super::math::cross([1.0, 0.0, 0.0], d));
    sub(spot, add(mul(d, a), mul(side, f)))
}

/// Where a tool is held, how it lies, and where its striking end is.
pub struct Grasp {
    pub g: V3,
    pub d: V3,
    pub a: f64,
    pub f: f64,
}
pub fn hold(p: &mut Pose, m: &Measures, grasp: Grasp) {
    p.grip[R] = Some(grasp.g);
    p.aim = Some(add(grasp.g, mul(grasp.d, 0.5)));
    let work = p.work.get_or_insert_default();
    work.tool_a = Some(grasp.a);
    work.tool_f = Some(grasp.f);
    work.tool_s = Some(m.body.k);
}

/// Eyes on a place: neck and head turn against whatever the trunk does.
pub fn look(p: &mut Pose, m: &Measures, at: V3) {
    let k = m.skeleton(p);
    let d = sub(at, k.j.skull);
    let [x, y, z] = k.f.chest.map(|axis| dot(axis, d));
    let yaw = clamp(x.atan2(z.max(0.05)), -1.0, 1.0);
    let pitch = clamp((-y).atan2(x.hypot(z)), -0.5, 1.2);
    p.neck = [0.32 * pitch + 0.3 * p.neck[0], 0.45 * yaw, p.neck[2]];
    p.head = [
        0.28 * pitch + 0.3 * p.head[0],
        0.45 * yaw + 0.3 * p.head[1],
        p.head[2],
    ];
}

/// Hands that would have to go further than an arm does stay nearer, and the tool with them.
pub fn near(p: &mut Pose, m: &Measures) {
    let (Some(aim), Some(mut g)) = (p.aim, p.grip[R]) else {
        return;
    };
    let k = m.skeleton(p);
    let d = unit(sub(aim, g));
    for _ in 0..4 {
        for (n, at) in [(R, Some(0.0)), (L, p.both)] {
            let Some(at) = at else { continue };
            let to = sub(k.j.shoulder[n], add(g, mul(d, at)));
            let e = len(to) - 0.96 * m.body.arm;
            if e > 0.0 {
                g = add(g, mul(unit(to), e));
            }
        }
    }
    p.grip[R] = Some(g);
    p.aim = Some(add(g, mul(d, 0.5)));
}

/// Haft and hands go past the right side of the head and its hat, never through it and not across the face. It grows
/// from nothing, so nothing jumps.
fn clear(p: &mut Pose, who: &Actor, m: &Measures) {
    for _ in 0..3 {
        let k = m.skeleton(p);
        let bare = who.person.hat == super::person::Hat::None;
        let r = k.m.h * if bare { 0.5 } else { 0.62 };
        let (Some(g), Some(aim)) = (p.grip[R], p.aim) else {
            return;
        };
        let t = unit(sub(aim, g));
        let work = p.work.as_deref();
        let a = work.and_then(|w| w.tool_a).unwrap_or(0.0);
        let size = work.and_then(|w| w.tool_s).unwrap_or(0.0);
        let low = work.and_then(|w| w.tool_butt).unwrap_or(-0.19 * size);
        let mut need = 0.0_f64;
        let mut see = |q: V3| {
            let d = sub(q, k.j.head);
            let face = step(0.0, 0.6 * r, d[2])
                * (1.0 - step(2.4 * r, 3.4 * r, d[2]))
                * step(-1.5 * r, -0.7 * r, d[1])
                * (1.0 - step(r, 1.7 * r, d[1]));
            need = need
                .max((r + 0.012 - len(d)) * 1.3)
                .max((d[0] + 1.1 * r) * face * 0.8);
        };
        for i in 0..=8 {
            see(add(g, mul(t, mix(low, a, f64::from(i) / 8.0))));
        }
        see(k.j.hand[L]);
        if need <= 1e-4 {
            break;
        }
        let to = [-need, 0.0, 0.0];
        p.grip[R] = Some(add(g, to));
        p.aim = Some(add(aim, to));
    }
}

/// Bends the knees, and the back up to `most`, until both arms reach what they hold; smooth, as it only adds what is
/// missing.
pub fn reach(p: &mut Pose, m: &Measures, most: f64) {
    let Some(right) = p.grip[R] else { return };
    let left = p.grip[L].or_else(|| {
        let (both, aim) = (p.both?, p.aim?);
        Some(add(right, mul(unit(sub(aim, right)), both)))
    });
    let tight = most < 1.0;
    let (deep, on) = if tight { (1.0, 0.55) } else { (0.4, 0.25) };
    let mut bent = 0.0;
    for _ in 0..9 {
        let k = m.skeleton(p);
        let short = |n: usize, at: V3| len(sub(k.j.shoulder[n], at)) - 0.95 * m.body.arm;
        let e = short(R, right).max(left.map_or(0.0, |left| short(L, left)));
        if e <= 0.0 {
            break;
        }
        let bow = (most - bent).min(e * if tight { 1.6 } else { 3.0 });
        if bow > 0.0 {
            bent += bow;
            p.spine[0] += bow * 0.7;
            p.chest[0] += bow * 0.3;
            p.head[0] -= bow * 0.35;
        }
        p.hip[1] = p.hip[1].min(-0.34).max(p.hip[1] - e * deep);
        p.hip[2] = p.hip[2].max(0.16).min(p.hip[2] + e * on);
    }
}

/// What is carried on the back: how much it weighs, how far it bows the back, and whether it hangs from one side.
struct Burden {
    weight: f64,
    bow: f64,
    one_side: bool,
}
fn burden(carry: Carry) -> Option<Burden> {
    let of = |weight, bow, one_side| Burden {
        weight,
        bow,
        one_side,
    };
    match carry {
        Carry::Backpack => Some(of(1.0, 0.23, false)),
        Carry::Basket => Some(of(0.8, 0.19, false)),
        Carry::Sack => Some(of(1.2, 0.12, true)),
        Carry::Shield => Some(of(0.45, 0.05, false)),
        Carry::None => None,
    }
}

/// How much a load on the back slows the cycle.
pub fn burden_tempo(who: &Actor) -> f64 {
    if who.action == Action::Haul {
        return 0.86;
    }
    match burden(who.person.carry) {
        Some(load) if who.action.moves() => 1.0 - 0.1 * load.weight,
        _ => 1.0,
    }
}
/// The step under a load is shorter too.
pub fn burden_stride(who: &Actor) -> f64 {
    match burden(who.person.carry) {
        Some(load) if who.action.moves() => 1.0 - 0.14 * load.weight,
        _ => 1.0,
    }
}

/// Weight: what is carried bends the back and shortens the swing of the arms.
fn carried(p: &mut Pose, who: &Actor, load: &Burden, clock: f64) {
    let moving = who.action.moves();
    let m = if moving { 1.0 } else { 0.55 };
    p.spine[0] += load.bow * 0.75 * m;
    p.chest[0] += load.bow * 0.35 * m;
    p.head[0] -= load.bow * 0.6 * m;
    p.hip[1] -= 0.014 * load.weight * m;
    if load.one_side {
        p.spine[2] -= 0.09 * m;
        p.chest[2] -= 0.05 * m;
        p.head[2] += 0.07 * m;
        p.hip[0] += 0.012 * m;
    }
    if moving {
        let free = if load.one_side {
            [0.85, 0.45]
        } else {
            [0.8, 0.8]
        };
        for (hand, k) in p.hand.iter_mut().zip(free) {
            hand[2] = 0.1 + (hand[2] - 0.1) * (1.0 - (1.0 - k) * load.weight.min(1.0));
        }
    }
    // now and then a hand goes to the strap and hitches it up
    if tool_of(who).is_some() || who.talk {
        return;
    }
    let x = clock / 6.3 + who.lot(420.0, 0.0);
    let i = x.floor();
    let f = x - i;
    let on = step(0.05, 0.2, f)
        * (1.0 - step(0.32, 0.48, f))
        * step(-0.1, 0.4, who.lot(421.0, i))
        * who.style.vary.min(1.0);
    if on <= 0.0 {
        return;
    }
    let right = who.person.carry == Carry::Sack || who.lot(422.0, i) < 0.0;
    let n = if right { R } else { L };
    let tug = 0.07 * bump(f - 0.26, 0.035);
    p.hand[n] = mixv(p.hand[n], [-0.16, -0.14 + tug, 0.34], on);
    p.spine[0] -= 0.05 * bump(f - 0.27, 0.05) * on;
}

fn soft(x: f64, a: f64, b: f64) -> f64 {
    if x > a {
        a + (b - a) * (1.0 - ((a - x) / (b - a)).exp())
    } else {
        x
    }
}
/// One limit for the bow of the back, whatever feelings, load and work add up to: what is over it the hips and knees
/// do, and the neck keeps the head up.
fn upright(p: &mut Pose, m: &Measures) {
    let bow = p.pelvis[0] + p.spine[0] + p.chest[0];
    let over = bow - soft(bow, 0.85, 1.05);
    let neck = bow - over + p.neck[0] + p.head[0];
    let high = neck - soft(neck, 0.6, 1.0);
    if over > 0.0 {
        let parts = [&mut p.pelvis, &mut p.spine, &mut p.chest];
        let all: f64 = parts.iter().map(|part| part[0].max(0.0)).sum();
        for part in parts {
            if part[0] > 0.0 {
                part[0] -= over * part[0] / all;
            }
        }
        p.hip[1] -= 0.14 * over;
    }
    if high > 0.0 {
        p.neck[0] -= high * 0.7;
        p.head[0] -= high * 0.3;
    }
    if over > 0.0 {
        reach(p, m, 0.0);
    }
}

/// The top of a counter nobody has measured, in heights of the body without the head.
const COUNTER: f64 = 0.55;

/// The hands of one who serves, at the counter of the world; what is on the back weighs on them too.
fn serving(p: &mut Pose, who: &Actor, beat: f64, clock: f64) {
    if let Some(load) = burden(who.person.carry) {
        carried(p, who, &load, clock);
    }
    let m = Measures::new(who);
    let top = who.counter.map(|top| top / who.person.size());
    bodies::serve(p, who, &m, top.unwrap_or(COUNTER * m.body.k), beat);
    upright(p, &m);
}

/// The last layer: the work at its place, or what a load does to any other action.
pub fn worked(p: &mut Pose, who: &Actor, beat: f64, clock: f64) {
    if who.action == Action::Serve {
        serving(p, who, beat, clock);
        return;
    }
    if !who.action.works() {
        let Some(load) = burden(who.person.carry) else {
            return;
        };
        carried(p, who, &load, clock);
        if who.action.moves() {
            upright(p, &Measures::new(who));
        }
        return;
    }
    let m = Measures::new(who);
    p.fingers = [None; 2];
    bodies::work(p, who, &m, beat, clock);
    upright(p, &m);
    if matches!(who.action, Action::Hammer | Action::Dig | Action::Chop) {
        clear(p, who, &m);
        near(p, &m);
    }
}
