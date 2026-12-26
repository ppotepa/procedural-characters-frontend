//! Hair as masses: a clump is one flat closed body along a way, and its strands are painted on it.
use super::math::{add, bump, cross, mix, mixv, mul, noise, step, sub, unit, V3};
use super::scene::{Hit, Scene, Sheet};

/// One painted bundle of strands is this wide, in head heights: about six millimetres.
pub const BUNDLE: f64 = 0.026;
/// Added to the share along the way by a cap that lies on the skull, and by a mass without a band of light.
pub const CAP: f64 = 2.0;
pub const PLAIN: f64 = 4.0;

/// The strands painted on a mass of hair. `u`: bundles across the flow; `v`: the share along it from the root, with
/// `CAP` or `PLAIN` added.
pub fn streaks(u: f64, v: f64, hit: &mut Hit) {
    let kind = (v / 2.0).floor();
    let t = v - kind * 2.0;
    // a bundle wanders a little on its way
    let w = u + (noise(u * 0.23, t * 3.0) - 0.5) * 1.6;
    let broad = noise(w * 0.42, t * 1.1 + 3.0) - 0.5;
    let fine = noise(w * 1.7, t * 2.3 + 9.0) - 0.5;
    let band = if kind == 2.0 {
        0.0
    } else {
        // the band of light lies across the flow, a little higher on one bundle than on the next
        let at = if kind == 1.0 { 0.3 } else { 0.36 } + (noise(w * 0.8, 5.0) - 0.5) * 0.16;
        bump(t - at, if kind == 1.0 { 0.075 } else { 0.12 }) * (0.55 + 0.9 * noise(w * 1.1, 17.0))
    };
    // where it leaves the head it lies in its own shade
    let root = if kind == 2.0 {
        0.0
    } else {
        1.0 - step(0.0, 0.12, t)
    };
    hit.light = 0.34 * broad + 0.16 * fine + 0.24 * band - 0.16 * root + 0.05 * t;
}

/// How a clump is shaped.
#[derive(Clone, Copy)]
pub struct Shape {
    /// Half its width at its widest, in the measure of the scene.
    pub wide: f64,
    /// The height of the head in that measure.
    pub head: f64,
    /// How thick it is beside its half width.
    pub thick: f64,
    /// 0 ends in a point, 1 is cut blunt.
    pub blunt: f64,
    /// How much of the light it takes as one mass with what it lies on, 0 to 1.
    pub merged: f64,
    /// Which clump: its strands are its own.
    pub id: f64,
    /// `CAP`, `PLAIN` or 0: which band of light is painted on it.
    pub kind: f64,
}

/// A clump along points, with the way outward given for each: flat below, round above, it lies on its way.
pub fn clump(scene: &mut Scene, name: &str, mat: usize, pts: &[V3], outs: &[V3], shape: Shape) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let at = |v: f64| -> [V3; 3] {
        let x = v.clamp(0.0, 1.0) * (n - 1) as f64;
        let i = (x.floor() as usize).min(n - 2);
        let t = x - i as f64;
        let along = unit(sub(pts[(i + 2).min(n - 1)], pts[i.saturating_sub(1)]));
        let out = unit(mixv(outs[i], outs[i + 1], t));
        let side = unit(cross(along, out));
        [mixv(pts[i], pts[i + 1], t), side, unit(cross(side, along))]
    };
    let width = |v: f64| {
        let grown = if v < 0.18 { 0.55 + 2.5 * v } else { 1.0 };
        let end = mix(1.0 - v.powf(2.4), 1.0 - 0.45 * v.powi(3), shape.blunt);
        shape.wide * grown * end.max(0.0)
    };
    let (rows, cols) = (n as f64, 8.0);
    let start = scene.surf(name, mat, &Sheet::new(rows, cols), |v, a, _, _| {
        let [p, side, out] = at(v);
        let k = width(v);
        let (s, c) = a.sin_cos();
        let up = if c > 0.0 { c } else { c * 0.35 };
        add(
            p,
            add(mul(side, s * k), mul(out, (up + 0.35) * k * shape.thick)),
        )
    });
    // across it the strands are counted in bundles; the light takes it partly as one with the head
    let across = 4.0 * shape.wide / (BUNDLE * shape.head);
    for vertex in &mut scene.vertices[start..] {
        let [a, v] = vertex.on.map(f64::from);
        let [_, _, out] = at(v);
        let slope = unit(mixv(vertex.slope.map(f64::from), out, shape.merged));
        vertex.slope = slope.map(|x| x as f32);
        let u = shape.id * 64.0 + (a + 180.0) / 360.0 * across;
        vertex.on = [u as f32, (v + shape.kind) as f32];
    }
}
