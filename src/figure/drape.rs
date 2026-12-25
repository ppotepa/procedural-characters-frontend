//! What hangs from the trunk of one who sits: it lies along the thighs to the knees, hangs down from there, and never
//! goes down through the seat.
use super::math::{add, app, clamp, dot, len, mix, mixv, mul, step, sub, unapp, unit, V3};
use super::pose::{Skeleton, L, R};
use super::scene::Scene;
use super::sit::BUTT;
use std::ops::Range;

/// How far before the hips a seat ends, at most, and how far behind them it goes.
const SEAT: [f64; 2] = [-0.11, 0.11];

/// Which parts are no hanging cloth: the limbs and what is on the head.
fn keeps(name: &str) -> bool {
    [
        "leg", "boot", "arm", "hand", "neck", "head", "ear", "hair", "beard", "hat",
    ]
    .iter()
    .any(|k| name.contains(k))
}

/// Bends the cloth below the hips of the vertices `from..` over the lap. `view` turns the figure's own space to the
/// one of the scene; `seat` is the height of the hips in the figure's own space.
pub(super) fn lap(scene: &mut Scene, from: usize, k: &Skeleton, view: &[V3; 3], hips: f64) {
    let own = |p: V3| unapp(view, p);
    let both = |a: [V3; 2]| mixv(own(a[L]), own(a[R]), 0.5);
    let (hip, knee, ankle) = (own(k.j.pelvis), both(k.j.knee), both(k.j.foot));
    let thick = k.m.thick;
    let legs: [(V3, V3, f64); 4] = std::array::from_fn(|n| {
        let (side, shin) = (n % 2, n >= 2);
        let [a, b, c] = [k.j.hip[side], k.j.knee[side], k.j.foot[side]].map(own);
        if shin {
            (b, c, 0.044 * thick)
        } else {
            (a, b, 0.066 * thick)
        }
    });
    let thigh = sub(knee, hip);
    let long = thigh[1].hypot(thigh[2]);
    let along = unit([0.0, thigh[1], thigh[2]]);
    let shin = unit([0.0, ankle[1] - knee[1], ankle[2] - knee[2]]);
    // across a way that goes down and forward: up and forward of it
    let over = |way: V3| [0.0, way[2], -way[1]];
    let floor = hips - BUTT * k.m.thick + 0.002;
    // what is sewn and tied on the trunk stays over it
    let mut moved = vec![None; scene.vertices.len()];
    for t in &scene.triangles {
        let name = &scene.parts[usize::from(t.part)];
        if !keeps(name) {
            let over = if name.ends_with("trunk") { 0.0 } else { 0.006 };
            t.of.iter().for_each(|&i| moved[i as usize] = Some(over));
        }
    }
    let cloak: Vec<Range<usize>> = cloaks(scene);
    for (i, v) in scene.vertices.iter_mut().enumerate().skip(from) {
        let p = own(v.place());
        let mut q = p;
        let depth = hip[1] - p[1];
        if let Some(on) =
            moved[i].filter(|_| !cloak.iter().any(|c| c.contains(&i)) && depth > -0.04)
        {
            // over the thighs the cloth is wider than it hung, and lies higher
            let thighs = step(0.0, 0.05, depth) * (1.0 - step(long - 0.04, long + 0.08, depth));
            let ahead = p[2] - hip[2];
            let ahead = ahead + 0.022 * k.m.thick * step(0.0, 0.02, ahead) * thighs;
            // the way of the cloth turns round the hip, and again round the knee: its front goes round them outside
            let (first, second) = (
                step(-0.04, 0.05, depth),
                step(long - 0.06, long + 0.06, depth),
            );
            let way = unit(mixv(mixv([0.0, -1.0, 0.0], along, first), shin, second));
            let out = over(way);
            let d = depth.min(long);
            let start = if depth <= 0.0 {
                [0.0, hip[1] - depth, hip[2]]
            } else {
                let way = unit(mixv([0.0, -1.0, 0.0], along, first));
                let past = (depth - long).max(0.0);
                [
                    0.0,
                    hip[1] + way[1] * d + shin[1] * past,
                    hip[2] + way[2] * d + shin[2] * past,
                ]
            };
            q = [
                hip[0] + (p[0] - hip[0]) * (1.0 + 0.2 * thighs),
                start[1] + out[1] * ahead,
                start[2] + out[2] * ahead,
            ];
            // and no leg comes out through it
            q = legs.iter().fold(q, |q, &(a, b, r)| out_of(q, a, b, r + on));
            // the slope goes round with its place
            let slope = own(v.slope.map(f64::from));
            v.slope = app(
                view,
                unit([
                    slope[0],
                    slope[1] * out[2] + slope[2] * out[1],
                    slope[2] * out[2] - slope[1] * out[1],
                ]),
            )
            .map(|x| x as f32);
        }
        // nothing goes down through the seat: the thighs and what hangs there are flattened on it
        let z = q[2] - hip[2];
        let inside = step(SEAT[0] - 0.02, SEAT[0], z) * (1.0 - step(SEAT[1], SEAT[1] + 0.03, z));
        if q[1] < floor && inside > 0.0 {
            q[1] = mix(q[1], floor, clamp(inside, 0.0, 1.0));
        }
        // and what is longer than they now stand high lies on the floor
        q[1] = q[1].max(0.0);
        if q != p {
            v.at = app(view, q).map(|x| x as f32);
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
        add(near, mul(off, r / far))
    }
}

/// The vertices of the cloaks.
fn cloaks(scene: &Scene) -> Vec<Range<usize>> {
    let mut all: Vec<Range<usize>> = Vec::new();
    for t in &scene.triangles {
        if scene.parts[usize::from(t.part)].ends_with("cloak") {
            let [a, b, c] = t.of.map(|i| i as usize);
            let (lo, hi) = (a.min(b).min(c), a.max(b).max(c) + 1);
            match all.last_mut() {
                Some(r) if lo <= r.end && hi >= r.start => *r = r.start.min(lo)..r.end.max(hi),
                _ => all.push(lo..hi),
            }
        }
    }
    all
}
