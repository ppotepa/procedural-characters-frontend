//! What hangs from the trunk of one who sits: it lies along the thighs to the knees, hangs from there down the shins,
//! rests on the seat and keeps outside the legs. The cloth and all that lies on it are sewn as they hang and then bent
//! as one, in the order they lie in, so that they cannot cross.
use super::math::{
    add, app, clamp, cross, dot, len, mix, mixv, mul, step, sub, unapp, unit, M3, V3,
};
use super::pose::{Skeleton, L, R};
use super::scene::Scene;
use super::sit::BUTT;
use std::ops::Range;

/// How far behind the hips a seat ends, in heights of a grown person, and how far before them, in the body's own: a child
/// sits at its edge.
const SEAT: [f64; 2] = [-0.11, 0.11];
/// Where what hangs behind a seat comes down.
const BEHIND: f64 = -0.155;
/// How much is left of the space between two sheets that are pressed on something, so that they keep their order.
const PRESSED: f64 = 0.1;

/// In the hollow of a bend the cloth gathers to this share of its length.
const GATHER: f64 = 0.15;
/// How far from a bend, before and after it, cloth on its outer side goes round.
const ROUNDED: f64 = 0.06;
/// Cloth keeps out of a leg this many times as far away as the leg is thick.
const CLEAR: f64 = 1.5;

/// The lap of one who sits, in the figure's own space.
#[derive(Clone, Debug)]
pub struct Lap {
    view: M3,
    hip: V3,
    knee: V3,
    /// The ways of the trunk, of the thighs and of the shins.
    ways: [V3; 3],
    /// Half of each turn between them, as its tangent.
    bends: [f64; 2],
    long: f64,
    legs: [(V3, V3, f64); 4],
    floor: f64,
    /// How large the person is beside a grown one: the seat is not smaller for a child.
    size: f64,
}

/// Across a way that goes down and forward: up and forward of it.
fn over(way: V3) -> V3 {
    [0.0, way[2], -way[1]]
}

impl Lap {
    /// `view` turns the figure's own space to the one of the scene; `hips` is the height of the hips and `size` the
    /// height of the person beside a grown one.
    pub(super) fn new(k: &Skeleton, view: &M3, hips: f64, size: f64) -> Lap {
        let own = |p: V3| unapp(view, p);
        let both = |a: [V3; 2]| mixv(own(a[L]), own(a[R]), 0.5);
        let (hip, knee, ankle) = (own(k.j.pelvis), both(k.j.knee), both(k.j.foot));
        let thick = k.m.thick;
        let legs = std::array::from_fn(|n| {
            let (side, shin) = (n % 2, n >= 2);
            let [a, b, c] = [k.j.hip[side], k.j.knee[side], k.j.foot[side]].map(own);
            if shin {
                (b, c, 0.05 * thick)
            } else {
                (a, b, 0.072 * thick)
            }
        });
        let thigh = [0.0, knee[1] - hip[1], knee[2] - hip[2]];
        let shin = [0.0, ankle[1] - knee[1], ankle[2] - knee[2]];
        let ways = [[0.0, -1.0, 0.0], unit(thigh), unit(shin)];
        let half = |a: V3, b: V3| {
            let c = dot(a, b).clamp(-0.5, 1.0);
            ((1.0 - c) / (1.0 + c)).sqrt()
        };
        Lap {
            view: *view,
            hip,
            knee: add(hip, thigh),
            ways,
            bends: [half(ways[0], ways[1]), half(ways[1], ways[2])],
            long: len(thigh),
            legs,
            floor: hips - BUTT * thick + 0.004,
            size,
        }
    }

    /// Where a place of the cloth, as it hangs on one who stands, lies on one who sits.
    ///
    /// The cloth goes down the trunk, along the thighs and down the shins. In the hollow of a bend it gathers and its
    /// layers meet on the line that halves the bend; on the outer side it goes round. No place jumps, so two layers
    /// that hung one on the other lie so afterwards.
    fn bend(&self, at: V3) -> V3 {
        let p = unapp(&self.view, at);
        let (hip, long) = (self.hip, self.long);
        let depth = hip[1] - p[1];
        // over the thighs the cloth is wider than it hung, and lies higher
        let thighs = step(0.0, 0.05, depth) * (1.0 - step(long - 0.04, long + 0.08, depth));
        let x = hip[0] + (p[0] - hip[0]) * (1.0 + 0.2 * thighs);
        let ahead = p[2] - hip[2];
        let ahead = ahead + 0.012 * step(0.0, 0.02, ahead) * thighs;
        // the hollow of the hips is before them, the one of the knees behind
        let hollow = usize::from(ahead < 0.0);
        let bend = [0.0, long][hollow];
        let far = depth - bend;
        let least = ahead.abs() * self.bends[hollow] + GATHER * far.abs();
        let along = bend + far.abs().max(least).copysign(far);
        let round = [long, 0.0][hollow];
        let turned = step(round - ROUNDED, round + ROUNDED, along);
        // before the hips, along the thighs or past the knees
        let after = usize::from(far >= 0.0);
        let (from, to) = (self.ways[1 - hollow], self.ways[2 - hollow]);
        let out = if hollow == 0 && after == 0 {
            over(self.ways[0])
        } else if hollow == 1 && after == 1 {
            over(self.ways[2])
        } else {
            over(unit(mixv(from, to, turned)))
        };
        let on = if hollow == 0 && after == 0 || along < 0.0 {
            add(hip, mul(self.ways[0], along))
        } else if along <= long && (hollow == 0 || after == 0) {
            add(hip, mul(self.ways[1], along))
        } else {
            add(self.knee, mul(self.ways[2], along - long))
        };
        let q = add([x, on[1], on[2]], mul(out, ahead));
        // no leg comes out through it
        let q = self.legs.iter().fold(q, |q, &(a, b, r)| out_of(q, a, b, r));
        app(&self.view, self.rest(q))
    }
    /// Nothing goes down through the seat or the floor: what would is pressed flat on it, in the order it was in.
    fn rest(&self, mut q: V3) -> V3 {
        let z = q[2] - self.hip[2];
        let inside =
            step(SEAT[0] - 0.02, SEAT[0], z * self.size) * (1.0 - step(SEAT[1], SEAT[1] + 0.03, z));
        if q[1] < self.floor && inside > 0.0 {
            q[1] = mix(q[1], self.floor + 0.03 * (q[1] - self.floor), inside);
        }
        if q[1] < 0.0 {
            q[1] *= 0.02;
        }
        q
    }
}

/// The way out of a bent cloth at a place, from the way out of it where it hung.
fn turned(lap: &Lap, at: V3, slope: V3) -> V3 {
    let slope = unit(slope);
    let aside = if slope[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let one = unit(cross(slope, aside));
    let two = cross(slope, one);
    let bent = lap.bend(at);
    let [a, b] = [one, two].map(|way| sub(lap.bend(add(at, mul(way, 0.004))), bent));
    let n = cross(a, b);
    if len(n) < 1e-12 {
        slope
    } else {
        unit(n)
    }
}

/// Bends `worn`, the trunk and what lies on it, over the lap, and lays the rest on the seat: the thighs are flattened
/// on it, a cloak hangs down behind it.
pub(super) fn settle(scene: &mut Scene, from: usize, worn: [Range<usize>; 2], lap: &Lap) {
    let mut cloak = vec![false; scene.vertices.len()];
    for t in &scene.triangles {
        if scene.parts[usize::from(t.part)].ends_with("cloak") {
            t.of.iter().for_each(|&i| cloak[i as usize] = true);
        }
    }
    for (i, v) in scene.vertices.iter_mut().enumerate().skip(from) {
        if worn.iter().any(|r| r.contains(&i)) {
            let at = v.place();
            v.slope = turned(lap, at, v.slope.map(f64::from)).map(|x| x as f32);
            v.at = lap.bend(at).map(|x| x as f32);
            continue;
        }
        let p = unapp(&lap.view, v.place());
        let mut q = p;
        if cloak[i] {
            let low = 1.0 - step(lap.floor, lap.floor + 0.14, q[1]);
            let back = lap.hip[2] + BEHIND / lap.size;
            q[2] = mix(q[2], q[2].min(back + PRESSED * (q[2] - back)), low);
        }
        let q = lap.rest(q);
        if q != p {
            v.at = app(&lap.view, q).map(|x| x as f32);
        }
    }
}

/// A place moved away from a limb that runs from `a` to `b` and is `r` thick: what is near it is pressed together
/// outside of it, in the order it was in.
fn out_of(p: V3, a: V3, b: V3, r: f64) -> V3 {
    let bone = sub(b, a);
    let along = dot(sub(p, a), bone) / dot(bone, bone).max(1e-9);
    // behind the hips there is no leg, and the trunk keeps its shape
    let r = r * step(-0.2, 0.15, along);
    let near = add(a, mul(bone, clamp(along, 0.0, 1.0)));
    let off = sub(p, near);
    let far = len(off);
    if far >= CLEAR * r || far < 1e-9 {
        p
    } else {
        add(near, mul(off, r / far + 1.0 - 1.0 / CLEAR))
    }
}
