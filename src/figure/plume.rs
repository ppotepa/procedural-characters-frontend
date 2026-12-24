//! A feather on a hat: a spine and barbs to both sides.
use super::build::Build;
use super::cloth::smooth_path;
use super::hair::lock_grain;
use super::math::{add, app, mixv, mul, sub, unit, V3};
use super::scene::{Scene, Stuff};
use std::f64::consts::PI;

/// A plume that starts beside the head at (`x`, `y`) in head heights.
pub fn plume(scene: &mut Scene, b: &Build, x: f64, y: f64) {
    let h = b.k.m.h;
    let mat = scene.material(
        b.colors.plume.map(f64::from),
        Stuff::Hair,
        Some(Box::new(lock_grain)),
    );
    let spine = smooth_path(
        &[
            [x - 0.02, y, 0.02],
            [x + 0.06, y + 0.2, -0.06],
            [x + 0.06, y + 0.42, -0.24],
            [x - 0.02, y + 0.55, -0.46],
        ],
        12,
    );
    let out = app(&b.k.f.head, unit([1.0, 0.1, 0.2]));
    let at = |p: V3| b.at(p[0], p[1], p[2]);
    let stem: Vec<V3> = spine.iter().map(|p| at(*p)).collect();
    scene.lock(
        "plume",
        mat,
        &stem,
        &vec![out; stem.len()],
        |_| h * 0.018,
        3.0,
        0.6,
    );
    for i in 0..30 {
        let t = 0.12 + 0.86 * f64::from(i >> 1) / 15.0;
        let k = t * 11.0;
        let q = (k.floor() as usize).min(10);
        let p = mixv(spine[q], spine[q + 1], k - q as f64);
        let d = unit(sub(spine[q + 1], spine[q]));
        let s = if i & 1 == 1 { 1.0 } else { -1.0 };
        let long = 0.15 * ((t * 1.3).min(1.0) * PI * 0.8 + 0.35).sin();
        let n = [0.0, -d[2] * s, d[1] * s];
        let end = add(p, add(mul(d, long * 0.8), mul(n, long * 0.8)));
        let pts = [p, mixv(p, end, 0.6), end].map(at);
        scene.lock(
            "plume",
            mat,
            &pts,
            &[out; 3],
            move |t| h * 0.03 * (1.0 - 0.6 * t),
            f64::from(i),
            0.5,
        );
    }
}
