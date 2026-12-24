//! A hand: relaxed, half closed or a fist, closed round what it holds, or laid flat. One hand for all: a palm, four
//! fingers of three joints and a thumb; only their bends differ.
use super::build::Build;
use super::cloth::{capped, tube, Curved, Tube};
use super::math::{add, clamp, cross, dot, mix, mul, sub, unit, V3};
use super::pose::{Fingers, L, SIDE};
use super::scene::Scene;

/// Which hand, what covers it, and whether it is closed round a haft.
pub struct Glove {
    pub side: usize,
    pub mat: usize,
    pub busy: bool,
}

/// Length of each finger, and its place across the hand toward the thumb.
const FINGER: [(f64, f64); 4] = [
    (0.031, 0.0094),
    (0.036, 0.0),
    (0.034, -0.0094),
    (0.027, -0.0184),
];

/// `v` without its share along `a`.
fn off(v: V3, a: V3) -> V3 {
    unit(sub(v, mul(a, dot(v, a))))
}

/// How a hand lies: where its fingers, thumb and palm look, from which place, and how large it is.
struct Lie {
    at: V3,
    dir: V3,
    thumb: V3,
    inner: V3,
    k: f64,
}
impl Lie {
    fn put(&self, a: f64, b: f64, c: f64) -> V3 {
        let k = self.k;
        let across = add(mul(self.thumb, b * k), mul(self.inner, c * k));
        add(self.at, add(mul(self.dir, a * k), across))
    }
}

fn lie(b: &Build, glove: &Glove, wrist: V3, palm: V3, hold: Option<Fingers>) -> Lie {
    let (chest, s) = (b.k.f.chest, SIDE[glove.side]);
    let k = b.r(1.0) * b.who.style.hands;
    let flat = match hold {
        Some(Fingers::Flat(way, look)) => Some((way, look)),
        _ => None,
    };
    let dir = flat.map_or(palm, |(way, _)| unit(b.put(way)));
    let inward = |thumb: V3, dir: V3| {
        let inner = cross(thumb, dir);
        if dot(inner, chest[0]) * s > 0.0 {
            mul(inner, -1.0)
        } else {
            inner
        }
    };
    if glove.busy {
        // round a haft: the fingers lie across it, the knuckles on its far side, the tips come back under it
        let axis = match hold {
            Some(Fingers::Round(way)) => unit(b.put(way)),
            _ => b.k.tool,
        };
        let dir = off(dir, axis);
        return Lie {
            at: add(wrist, mul(dir, 0.009 * k)),
            dir,
            thumb: axis,
            inner: inward(axis, dir),
            k,
        };
    }
    let (thumb, inner) = if let Some((_, look)) = flat {
        let thumb = off(off(mul(chest[0], -s), dir), dir);
        (thumb, off(b.put(look), dir))
    } else {
        let thumb = off(add(chest[2], mul(chest[0], -s * 0.35)), dir);
        (thumb, inward(thumb, dir))
    };
    Lie {
        at: wrist,
        dir,
        thumb,
        inner,
        k,
    }
}

/// The joints of a finger that goes round a haft.
fn gripping(h: &Lie, i: f64, long: f64, x: f64) -> Vec<V3> {
    let radius = 0.0122 - 0.0004 * i;
    let a0 = -1.75;
    let round = |a: f64| h.put(a.cos() * radius, x * 0.98, a.sin() * radius);
    let tip = a0 + 3.35 + 0.1 * (long - 0.03) * 40.0;
    vec![
        h.put(-0.008, x, -0.012),
        round(a0 + 0.35),
        round(a0 + 1.15),
        round(a0 + 1.95),
        round(a0 + 2.75),
        round(tip),
    ]
}

/// The joints of a free finger: each bent a little more than the one before it, and a loose hand fans them out.
fn open(h: &Lie, i: f64, long: f64, x: f64, curl: f64, flat: bool) -> Vec<V3> {
    let own = if flat {
        0.0
    } else {
        clamp(curl + (i - 1.2) * 0.075 * (1.0 - curl), 0.0, 1.0)
    };
    let fan = 1.0 + 0.22 * (1.0 - curl);
    let mut a = if flat { 0.02 } else { 0.08 } + 0.8 * own;
    let mut p = [0.033, 0.0008];
    let mut way = vec![h.put(p[0], x, p[1])];
    for (q, t) in [(0.45, 1.2), (0.31, 0.95), (0.26, 0.0)] {
        p = [p[0] + a.cos() * long * q, p[1] + a.sin() * long * q];
        way.push(h.put(p[0], x * mix(fan, 0.93, own), p[1]));
        a += if flat { 0.04 } else { 0.14 } + t * own;
    }
    way
}

pub fn hand(
    scene: &mut Scene,
    b: &Build,
    glove: &Glove,
    wrist: V3,
    palm: V3,
    hold: Option<Fingers>,
) {
    let h = lie(b, glove, wrist, palm, hold);
    let (k, busy) = (h.k, glove.busy);
    let name = if glove.side == L { "hand L" } else { "hand R" };
    let flat = matches!(hold, Some(Fingers::Flat(..)));
    let curl = match hold {
        _ if busy => 1.0,
        Some(Fingers::Flat(..)) => 0.0,
        Some(Fingers::Curl(c)) => clamp(c, 0.0, 1.0),
        _ => 0.2,
    };
    let across = if flat {
        unit(cross(h.dir, h.inner))
    } else {
        h.thumb
    };
    let (middle, long) = if busy {
        (h.put(-0.006, 0.0, -0.008), 0.019)
    } else {
        (h.put(0.017, 0.0, 0.0), 0.025)
    };
    let size = [0.0188 * k, long * k, 0.0112 * k];
    scene.ball(
        name,
        glove.mat,
        middle,
        &[across, h.dir, h.inner],
        size,
        2.5,
        9.0,
        12.0,
    );
    for (i, (long, x)) in FINGER.into_iter().enumerate() {
        let way = if busy {
            gripping(&h, i as f64, long, x)
        } else {
            open(&h, i as f64, long, x, curl, flat)
        };
        let finger = format!("{name} {i}");
        let make = Tube::new(9.0, 7.0, h.thumb);
        tube(
            scene,
            &finger,
            glove.mat,
            &Curved::new(&way, 10),
            &make,
            |v, _| 0.006 * k * capped(v, 0.02, 0.2) * (1.0 - 0.15 * v),
        );
    }
    // the thumb: beside the hand when loose, across the fingers in a fist, round the other side of a haft
    let thumb = if busy {
        [
            h.put(-0.008, 0.016, -0.006),
            h.put(0.003, 0.017, 0.012),
            h.put(0.013, 0.012, 0.013),
        ]
    } else {
        [
            h.put(0.006, 0.013, 0.001),
            h.put(0.021, mix(0.027, 0.022, curl), mix(0.003, 0.013, curl)),
            h.put(
                mix(0.039, 0.033, curl),
                mix(0.03, 0.004, curl),
                mix(0.009, 0.025, curl),
            ),
        ]
    };
    let make = Tube::new(6.0, 7.0, h.inner);
    let part = format!("{name} t");
    tube(
        scene,
        &part,
        glove.mat,
        &Curved::new(&thumb, 8),
        &make,
        |v, _| 0.0069 * k * capped(v, 0.02, 0.25) * (1.0 - 0.15 * v),
    );
}
