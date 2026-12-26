//! Arms: sleeves that hang and come after the arm, plates, and at their ends the hands and what they hold.
use super::build::{blend, Build};
use super::cloth::{ridge, tube, tube_dropped, Bent, Tube, Way};
use super::clothes::{Coat, Sleeve, Trim};
use super::coat::{coat_color, grain, grained, mail, material, rings, textured, Woven};
use super::dress::joint_cop;
use super::hands::{hand, Glove};
use super::math::{
    add, apart, app, bump, clamp, cross, dot, hash, len, mix, mixv, mul, noise, step, sub, unit,
    Curve, RAD, V3,
};
use super::person::Weave;
use super::pose::{Fingers, L, R, SIDE};
use super::scene::{Drawing, Hit, Scene, Stuff};
use super::tools::{in_hand, tongs};
use super::trim::tufts;
use super::work::{tool_of, Bench, Tool};

/// How thick a bare arm is by the share along it, from the shoulder.
const ARM: Curve<2, 8> = Curve([
    [-0.0, 0.0345],
    [-0.12, 0.036],
    [-0.3, 0.0325],
    [-0.48, 0.0255],
    [-0.6, 0.028],
    [-0.72, 0.026],
    [-0.9, 0.0175],
    [-1.0, 0.016],
]);

/// How much of the sleeve, in arm lengths, lies on the shoulder before the joint.
const ROOT: f64 = 0.16;
/// Where the way of the sleeve joins the arm.
const JOIN: f64 = 0.13;

/// The way of a sleeve: from the collar bone over the joint and down the arm; shares below 0 are before the joint.
struct Shoulder {
    curve: [V3; 4],
    arm: Bent,
}
impl Shoulder {
    fn new(root: V3, joint: V3, arm: Bent) -> Self {
        let along = arm.at(0.0)[1];
        let [end, _] = arm.at(JOIN);
        let l = len(sub(end, joint));
        let first = add(root, mul(sub(joint, root), 0.75));
        let second = sub(end, mul(along, l * 0.75));
        Self {
            curve: [root, first, second, end],
            arm,
        }
    }
    fn on(&self, t: f64) -> V3 {
        let (n, [a, b, c, d]) = (1.0 - t, self.curve);
        add(
            add(mul(a, n * n * n), mul(b, 3.0 * t * n * n)),
            add(mul(c, 3.0 * t * t * n), mul(d, t * t * t)),
        )
    }
}
impl Way for Shoulder {
    fn at(&self, v: f64) -> [V3; 2] {
        if v >= JOIN {
            return self.arm.at(v);
        }
        let t = clamp((v + ROOT) / (JOIN + ROOT), 0.0, 1.0);
        let ahead = sub(self.on((t + 0.02).min(1.0)), self.on((t - 0.02).max(0.0)));
        [self.on(t), unit(ahead)]
    }
}
/// How thin a sleeve is on the shoulder, down to `least` where it begins.
fn slim(v: f64, least: f64) -> f64 {
    if v < 0.0 {
        mix(1.0, least, step(0.0, ROOT, -v))
    } else {
        1.0
    }
}

/// The sleeves of an outfit and what they are made of.
struct Sleeves {
    kind: Sleeve,
    cloth: usize,
    cuff: usize,
    shirt: Option<usize>,
    plate: Option<[usize; 2]>,
    /// Where the sleeve ends, as a share of the arm, and how much of a wide one hangs (less when pushed up to work).
    end: f64,
    hanging: f64,
}

fn sleeves(scene: &mut Scene, b: &Build) -> Sleeves {
    let (c, clothes) = (&b.colors, b.clothes);
    let kind = clothes.sleeve;
    let at_work = b
        .pose
        .work
        .as_ref()
        .and_then(|w| w.bench)
        .is_some_and(|bench| bench != Bench::Haul);
    let hanging = if at_work { 0.25 } else { 1.0 };
    let color = if kind == Sleeve::Linen {
        c.linen
    } else {
        coat_color(b)
    };
    let weave = b.who.person.weave;
    let pattern =
        (clothes.coat == Coat::Cloth && weave != Weave::Plain).then(|| Woven::new(scene, b, color));
    let cuff_color = match kind {
        Sleeve::Linen | Sleeve::Full => blend(color, [255, 255, 255], 0.22),
        Sleeve::Wide => c.trim,
        _ if clothes.trim != Trim::None => c.trim,
        _ => blend(color, [0x24, 0x1a, 0x2c], 0.25),
    };
    let cuff = grained(scene, cuff_color, Stuff::Cloth, 1.2);
    let end = match kind {
        Sleeve::Wide if at_work => 0.66,
        Sleeve::Wide => 0.8,
        Sleeve::Short => 0.48,
        _ => 0.915,
    };
    let cloth = if clothes.coat == Coat::Mail {
        let drawing: Drawing = Box::new(|u, v, hit| rings(u * 0.6, v * 1.05, hit));
        material(scene, color, Stuff::Leather, 1.0, Some(drawing))
    } else {
        let drawing = move |u: f64, v: f64, hit: &mut Hit| {
            if let Some(p) = pattern.filter(|_| weave != Weave::Patches) {
                p.paint(u * 0.6, v, hit);
            }
            grain(u, v, hit);
        };
        material(scene, color, Stuff::Cloth, 1.0, Some(Box::new(drawing)))
    };
    let shirt =
        (kind == Sleeve::Short).then(|| textured(scene, c.linen, Stuff::Cloth, |_, _, _| {}));
    let plate = (clothes.coat == Coat::Plate).then(|| {
        let shine = |u: f64, v: f64, hit: &mut Hit| {
            hit.light += (noise(u * 0.03, v * 8.0) - 0.5) * 0.18;
        };
        let iron = material(scene, c.steel, Stuff::Metal, 1.0, Some(Box::new(shine)));
        let edge = blend(c.metal, c.steel, 0.35);
        [iron, material(scene, edge, Stuff::Metal, 1.0, None)]
    });
    Sleeves {
        kind,
        cloth,
        cuff,
        shirt,
        plate,
        end,
        hanging,
    }
}

/// One arm as it is now.
struct Arm {
    way: Shoulder,
    side: usize,
    /// How far the elbow is bent.
    bow: f64,
    /// How far the hand and the elbow are behind where they were.
    trail: [V3; 2],
}

impl Arm {
    fn new(b: &Build, n: usize) -> Self {
        let (j, s) = (&b.k.j, SIDE[n]);
        // on sloped shoulders the sleeve leaves its joint lower, or it stands out of the cloth and its collar
        let low = if b.who.style.slope > 0.0 { 0.03 } else { 0.006 };
        let a = add(j.shoulder[n], app(&b.k.f.chest, [-s * 0.014, -low, 0.0]));
        let (e, d) = (j.elbow[n], j.hand[n]);
        let drag = b.who.style.drag;
        let root = app(
            &b.k.f.chest,
            [-s * 0.054 * b.k.m.broad, 0.012 * b.k.m.trunk, -0.004],
        );
        Self {
            way: Shoulder::new(add(j.shoulder[n], root), a, Bent::new(a, e, d)),
            side: n,
            bow: 1.0 - dot(unit(sub(e, a)), unit(sub(d, e))),
            trail: [
                mul(sub(b.past.j.elbow[n], e), drag),
                mul(sub(b.past.j.hand[n], d), drag),
            ],
        }
    }

    fn flesh(&self, b: &Build, v: f64, a: f64) -> f64 {
        let [r] = ARM.at::<1>(-v);
        let turn = (a * RAD).cos();
        b.r(r) * (1.0 + 0.1 * bump(v - 0.24, 0.12) * turn * turn)
    }

    /// The folds in the crook of the elbow and along the sleeve.
    fn crease(&self, b: &Build, v: f64, a: f64) -> f64 {
        let (m, bow, s) = (self.way.arm.mid, self.bow, SIDE[self.side]);
        let elbow = 0.0055
            * (0.45 + 1.3 * bow)
            * ((v - m) * 62.0 + bow * 4.0).sin()
            * bump(v - m, 0.12)
            * (0.25 + 0.75 * bump(apart(a, 180.0), 75.0));
        let along = noise(
            a * 0.017 + v * 7.0 + s * 3.0 + bow * 1.4,
            v * 5.0 + 2.0 + bow,
        );
        b.who.style.folds * (elbow + 0.006 * (ridge(along) - 0.4) * step(0.02, 0.2, v))
    }

    /// The way the cloth hangs at a share of the arm: it leans after the arm, it never streams behind it, and along
    /// the arm it cannot go.
    fn fall(&self, b: &Build, v: f64) -> V3 {
        let [_, q] = self.way.at(clamp(v, 0.0, 1.0));
        let [elbow, hand] = self.trail;
        let t = mul(mixv(elbow, hand, step(0.4, 0.9, v)), 11.0);
        let g = add(mul(b.up, -1.0), mul(t, 1.0 / (1.0 + len(t) / 0.32)));
        let k = mul(g, (1.35 / len(g)).min(1.0));
        sub(k, mul(q, dot(k, q)))
    }
}

fn loose(kind: Sleeve, mid: f64, v: f64) -> f64 {
    match kind {
        Sleeve::Full => 0.007 + 0.012 * bump(v - 0.76, 0.15),
        Sleeve::Linen => 0.007 + 0.01 * bump(v - 0.74, 0.16),
        Sleeve::Wide => 0.006 + 0.036 * step(mid * 0.8, 0.84, v).powf(1.3),
        Sleeve::Short => 0.006 + 0.004 * v,
        Sleeve::Plain => 0.0045,
    }
}

/// How far a sleeve stands off the arm, which is `r` thick there. With some ease it fits above the elbow, and from
/// there down it is as loose as its kind, or the skin would come through at the wrist; with none it is so all the way.
fn roomy(kind: Sleeve, ease: f64, mid: f64, r: f64, v: f64) -> f64 {
    let own = loose(kind, mid, v);
    if ease <= 0.0 {
        return own;
    }
    mix(ease * r, own, step(mid * 0.6, mid * 1.3, v))
}

/// How far a point of a sleeve, `q` from the middle of the arm, hangs down.
fn hung(b: &Build, m: &Sleeves, arm: &Arm, fall: V3, v: f64, q: V3) -> V3 {
    let l = len(fall);
    if l < 0.02 {
        return [0.0; 3];
    }
    let u = mul(fall, 1.0 / l);
    let reach = len(q);
    let x = dot(q, u) / if reach == 0.0 { 1.0 } else { reach };
    if m.kind != Sleeve::Wide {
        let k = b.r(loose(m.kind, arm.way.arm.mid, v)) * 0.22;
        return mul(fall, k * step(0.1, 0.4, v) * (1.0 - step(0.86, 0.915, v)));
    }
    let s = step(0.42, 0.84, v);
    let [_, w] = arm.way.at(v);
    let y = cross(w, u);
    add(
        mul(
            fall,
            m.hanging * s.powf(1.4) * b.r(0.055) * ((x + 1.0) / 2.0).powf(1.6),
        ),
        mul(y, -dot(q, y) * 0.3 * s * l),
    )
}

/// The arm, the sleeve and its cuff.
fn dressed(scene: &mut Scene, b: &Build, m: &Sleeves, arm: &Arm, name: &str) {
    let (end, way) = (m.end, &arm.way);
    let part = format!("arm {name}");
    let make = |rows, cols, v| Tube {
        v,
        ..Tube::new(rows, cols, way.arm.side)
    };
    let bare = make(9.0, 10.0, [end - 0.12, 1.0]);
    tube(scene, &part, b.mats.skin, way, &bare, |v, a| {
        arm.flesh(b, v, a)
    });
    if let Some(shirt) = m.shirt {
        tube(
            scene,
            &part,
            shirt,
            way,
            &make(14.0, 12.0, [0.36, 0.93]),
            |v, a| arm.flesh(b, v, a) + b.r(0.0035) + arm.crease(b, v, a),
        );
    }
    let mail = b.clothes.coat == Coat::Mail;
    // a sleeve over a shirt keeps the room of its kind, or the shirt would come through it
    let ease = if m.shirt.is_some() { 0.0 } else { b.who.style.sleeve_ease };
    // how far down the arm the sleeve is still drawing in toward the shoulder
    let taper = if b.who.style.slope > 0.0 { 0.05 } else { 0.0 };
    let sleeve = |v: f64, a: f64| {
        let mut folds = if mail { 0.4 } else { 1.0 } * arm.crease(b, v, a);
        let at = v.max(0.0);
        let [r] = ARM.at::<1>(-at);
        // cloth with little room shows no muscle and folds less above the elbow
        let under = if ease > 0.0 {
            folds *= mix(0.5, 1.0, step(way.arm.mid * 0.6, way.arm.mid, v));
            b.r(r)
        } else {
            arm.flesh(b, at, a)
        };
        let width = under + b.r(roomy(m.kind, ease, way.arm.mid, r, at)) + folds;
        slim(v - taper, 0.5) * width
    };
    let last = std::cell::Cell::new((f64::NAN, [0.0; 3]));
    let drop = |v: f64, q: V3| {
        if last.get().0 != v {
            last.set((v, arm.fall(b, v)));
        }
        add(q, hung(b, m, arm, last.get().1, v, q))
    };
    let cloth = make(31.0, 14.0, [-ROOT, end]);
    if mail {
        tube(scene, &part, m.cloth, way, &cloth, sleeve);
    } else {
        tube_dropped(scene, &part, m.cloth, way, &cloth, sleeve, drop);
    }
    let cuff = format!("cuff {name}");
    if m.kind == Sleeve::Wide {
        let edge = make(3.0, 14.0, [end - 0.05, end + 0.002]);
        tube_dropped(
            scene,
            &cuff,
            m.cuff,
            way,
            &edge,
            |v, a| sleeve(v, a) + 0.002,
            drop,
        );
    } else if !mail {
        let edge = make(4.0, 14.0, [end - 0.055, end + 0.006]);
        let stand = b.r(if b.clothes.fur { 0.007 } else { 0.002 });
        tube_dropped(
            scene,
            &cuff,
            m.cuff,
            way,
            &edge,
            |v, a| sleeve(v, a) + stand,
            drop,
        );
    }
}

fn fur_cuff(scene: &mut Scene, b: &Build, end: f64, arm: &Arm, palm: V3) {
    let way = &arm.way;
    tufts(
        scene,
        "fur",
        b.mats.fur,
        [34.0, b.who.style.strands, 0.02],
        |i| {
            let a = i * 47.0;
            let [p, q] = way.at(end - 0.045 * hash(i));
            let x = unit(sub(way.arm.side, mul(q, dot(way.arm.side, q))));
            let y = cross(q, x);
            let out = unit(add(mul(x, a.sin()), mul(y, a.cos())));
            [add(p, mul(out, b.r(0.027))), out, palm]
        },
    );
}

/// Mail on the arm and plates over it.
fn armoured(scene: &mut Scene, b: &Build, [iron, brass]: [usize; 2], arm: &Arm, name: &str) {
    let way = &arm.way;
    let m = way.arm.mid;
    let flesh = |v: f64| b.r(ARM.at::<1>(-v)[0]);
    let under = mail(scene, b);
    let mut ring = |part: &str, mat, v, [rows, cols]: [f64; 2], width: &dyn Fn(f64) -> f64| {
        let make = Tube {
            v,
            ..Tube::new(rows, cols, way.arm.side)
        };
        let part = format!("{part} {name}");
        tube(scene, &part, mat, way, &make, |v, _| width(v));
    };
    ring("arm", under, [-ROOT, 0.93], [17.0, 12.0], &|v| {
        flesh(v.max(0.0)) * slim(v, 0.5) + b.r(0.004)
    });
    for i in (0..4).rev() {
        // the highest one lies on the shoulder
        let (first, i) = (i == 0, f64::from(i));
        let q = 0.12 + i * 0.062;
        let (p, rows) = if first {
            (-0.115, 9.0)
        } else {
            (0.035 + i * 0.062, 5.0)
        };
        let shell = |v: f64| b.r(0.0445) * slim(v, 0.55) - b.r(0.0012 * i);
        ring("pauldron", iron, [p, q], [rows, 18.0], &|v| {
            shell(v) + b.r(0.0035) * ((v - p) / (q - p)) + 0.0025
        });
        ring(
            "pauldron",
            brass,
            [q - 0.01, q + 0.002],
            [2.0, 18.0],
            &|v| shell(v) + b.r(0.0035) + 0.0032,
        );
    }
    ring("arm", iron, [0.3, m - 0.05], [6.0, 16.0], &|v| {
        flesh(v) + b.r(0.0085)
    });
    ring("arm", iron, [m + 0.07, 0.93], [9.0, 16.0], &|v| {
        flesh(v) + b.r(0.008 + 0.006 * step(0.8, 0.93, v))
    });
    ring("cuff", brass, [0.915, 0.935], [2.0, 16.0], &|v| {
        flesh(v) + b.r(0.0148)
    });
    let couter = format!("couter {name}");
    let sizes = [0.005, 0.034, 0.036, 0.037];
    joint_cop(
        scene,
        b,
        &couter,
        [iron, brass],
        &way.arm,
        sizes,
        [0.006, 0.017],
    );
}

pub fn arms(scene: &mut Scene, b: &mut Build) {
    let m = sleeves(scene, b);
    let tool = tool_of(b.who);
    for n in [L, R] {
        let name = if n == L { "L" } else { "R" };
        let arm = Arm::new(b, n);
        let (wrist, palm) = (b.k.j.hand[n], b.k.palm[n]);
        let from = scene.vertices.len();
        let hold = b.pose.fingers[n];
        let busy = match hold {
            Some(Fingers::Round(_) | Fingers::Tool) => true,
            Some(Fingers::Flat(..) | Fingers::Curl(_)) => false,
            None => n == R && tool.is_some(),
        };
        let glove = m.plate.map(|[iron, _]| iron);
        if let Some(plates) = m.plate {
            armoured(scene, b, plates, &arm, name);
        } else {
            dressed(scene, b, &m, &arm, name);
        }
        let fringe = scene.vertices.len();
        b.sleeves.push(from..fringe);
        if b.clothes.fur {
            fur_cuff(scene, b, m.end, &arm, palm);
        }
        b.fringes.push(fringe..scene.vertices.len());
        let glove = Glove {
            side: n,
            mat: glove.unwrap_or(b.mats.skin),
            busy,
        };
        hand(scene, b, &glove, wrist, palm, hold);
        held(scene, b, n, tool, wrist);
    }
}

fn held(scene: &mut Scene, b: &Build, n: usize, tool: Option<Tool>, wrist: V3) {
    if let (R, Some(tool)) = (n, tool) {
        in_hand(scene, b, tool, wrist);
    } else if let (L, Some(end)) = (n, b.pose.work.as_ref().and_then(|w| w.tongs)) {
        tongs(scene, b, end, wrist);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sleeve_with_ease_fits_above_the_elbow_and_hangs_below_as_its_kind() {
        let (mid, r) = (0.53, 0.033);
        for kind in [Sleeve::Plain, Sleeve::Full, Sleeve::Linen, Sleeve::Wide] {
            let upper = roomy(kind, 0.15, mid, r, 0.1);
            assert!((upper - 0.15 * r).abs() < 1e-9, "{kind:?} stands {upper} off");
            assert_eq!(roomy(kind, 0.0, mid, r, 0.1), loose(kind, mid, 0.1));
        }
        for kind in [Sleeve::Plain, Sleeve::Full, Sleeve::Linen, Sleeve::Wide] {
            assert_eq!(roomy(kind, 0.15, mid, r, 0.8), loose(kind, mid, 0.8));
        }
        assert!(roomy(Sleeve::Wide, 0.15, mid, r, 0.8) > 4.0 * 0.15 * r);
    }
}
