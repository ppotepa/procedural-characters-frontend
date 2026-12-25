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

/// How far behind the hips a seat ends, and how far before them.
const SEAT: [f64; 2] = [-0.11, 0.11];
/// Where what hangs behind a seat comes down.
const BEHIND: f64 = -0.125;

/// The lap of one who sits, in the figure's own space.
#[derive(Clone, Debug)]
pub struct Lap {
    view: M3,
    hip: V3,
    along: V3,
    shin: V3,
    long: f64,
    legs: [(V3, V3, f64); 4],
    floor: f64,
}

/// Across a way that goes down and forward: up and forward of it.
fn over(way: V3) -> V3 {
    [0.0, way[2], -way[1]]
}

impl Lap {
    /// `view` turns the figure's own space to the one of the scene; `hips` is the height of the hips.
    pub(super) fn new(k: &Skeleton, view: &M3, hips: f64) -> Lap {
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
        let thigh = sub(knee, hip);
        Lap {
            view: *view,
            hip,
            along: unit([0.0, thigh[1], thigh[2]]),
            shin: unit([0.0, ankle[1] - knee[1], ankle[2] - knee[2]]),
            long: thigh[1].hypot(thigh[2]),
            legs,
            floor: hips - BUTT * thick + 0.002,
        }
    }

    /// Where a place of the cloth, as it hangs on one who stands, lies on one who sits.
    fn bend(&self, at: V3) -> V3 {
        let p = unapp(&self.view, at);
        let (hip, long) = (self.hip, self.long);
        let depth = hip[1] - p[1];
        let ahead = p[2] - hip[2];
        if depth < -0.13 {
            return at;
        }
        // over the thighs the cloth is wider than it hung, and lies higher
        let thighs = step(0.0, 0.05, depth) * (1.0 - step(long - 0.04, long + 0.08, depth));
        let x = hip[0] + (p[0] - hip[0]) * (1.0 + 0.2 * thighs);
        // in the bend of the hip and of the knee the cloth gathers: what lies further out stays further out
        let front = ahead.max(0.0);
        let back = (-ahead).max(0.0);
        let up = (-depth).max(front + 0.15 * -depth);
        let run = depth
            .max(front + 0.15 * depth)
            .min(long - back + 0.15 * (depth - long));
        let past = (depth - long).max(back + 0.15 * (depth - long));
        let ahead = ahead + 0.012 * step(0.0, 0.02, ahead) * thighs;
        let q = if depth <= 0.0 && front + 0.15 * depth <= 0.0 {
            // the back of what is above the hips stays, and goes round under them
            let way = unit(mixv(
                [0.0, -1.0, 0.0],
                self.along,
                step(-0.05, 0.05, depth),
            ));
            let at = [x, hip[1] - depth, hip[2]];
            add(at, mul(over(way), ahead))
        } else if depth >= long - back {
            // the knee: the front goes round it, the back gathers under it
            let turn = if ahead < 0.0 {
                step(long - 0.06, long + 0.06, depth)
            } else {
                step(long, long + 0.1, depth)
            };
            let way = unit(mixv(self.along, self.shin, turn));
            let knee = add([x, hip[1], hip[2]], mul(self.along, long));
            let down = if ahead < 0.0 {
                past
            } else {
                (depth - long).max(0.0)
            };
            let start = add(knee, mul(self.shin, down));
            add(start, mul(over(way), ahead))
        } else if ahead > 0.0 && depth <= 0.0 {
            let at = [x, hip[1] + up, hip[2]];
            add(at, [0.0, 0.0, ahead])
        } else {
            let way = if ahead > 0.0 {
                self.along
            } else {
                unit(mixv(
                    [0.0, -1.0, 0.0],
                    self.along,
                    step(-0.05, 0.05, depth),
                ))
            };
            let run = if ahead > 0.0 { run } else { depth.max(0.0) };
            let start = add([x, hip[1], hip[2]], mul(way, run));
            add(start, mul(over(way), ahead))
        };
        // no leg comes out through it
        let q = self
            .legs
            .iter()
            .fold(q, |q, &(a, b, r)| out_of(q, a, b, r));
        app(&self.view, self.rest(q))
    }

    /// Nothing goes down through the seat or the floor: what would is pressed flat on it, in the order it was in.
    fn rest(&self, mut q: V3) -> V3 {
        let z = q[2] - self.hip[2];
        let inside = step(SEAT[0] - 0.02, SEAT[0], z) * (1.0 - step(SEAT[1], SEAT[1] + 0.03, z));
        if q[1] < self.floor && inside > 0.0 {
            q[1] = mix(q[1], self.floor + 0.012 * (q[1] - self.floor), inside);
        }
        if q[1] < 0.0 {
            q[1] *= 0.012;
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
            q[2] = mix(q[2], q[2].min(lap.hip[2] + BEHIND), low);
        }
        let q = lap.rest(q);
        if q != p {
            v.at = app(&lap.view, q).map(|x| x as f32);
        }
    }
}

/// A place moved out of a limb that runs from `a` to `b` and is `r` thick, if it is inside.
fn out_of(p: V3, a: V3, b: V3, r: f64) -> V3 {
    let bone = sub(b, a);
    let t = clamp(dot(sub(p, a), bone) / dot(bone, bone).max(1e-9), 0.0, 1.0);
    let near = add(a, mul(bone, t));
    let off = sub(p, near);
    let far = len(off);
    if far >= r || far < 1e-9 {
        p
    } else {
        add(near, mul(off, (r + 0.25 * (far - r)) / far))
    }
}
