//! Hair that is tied: tails, knots and plaits, and the bands that hold them.
use super::build::Build;
use super::cloth::smooth_path;
use super::clump::{clump, Shape};
use super::hair::{free, place, taper};
use super::hairdo::{Hairdo, Tie};
use super::lying::Fall;
use super::math::{add, app, cross, hash, mix, mul, sub, unit, RAD, V3};
use super::scene::Scene;
use std::f64::consts::TAU;

/// A band of ribbon round the hair.
fn tie(scene: &mut Scene, b: &Build, at: V3, r: f64) {
    let h = b.k.m.h;
    let size = [r * h, r * h, r * h * 0.55];
    let middle = free(b, at);
    scene.ball(
        "tie",
        b.mats.band,
        middle,
        &b.k.f.head,
        size,
        2.0,
        6.0,
        10.0,
    );
}

/// A tail of hair along a path from where it is tied: one body, and a few thinner ones that part from it toward the end.
fn tail(scene: &mut Scene, b: &Build, path: &[V3], r: f64, count: usize) {
    let mid = smooth_path(path, 12);
    let (h, head) = (b.k.m.h, b.k.f.head);
    for i in 0..1 + count.min(3) {
        let n = i as f64;
        let (a, q) = (n * 2.4, if i == 0 { 0.0 } else { 0.6 });
        let pts: Vec<V3> = mid
            .iter()
            .enumerate()
            .map(|(k, p)| {
                let t = k as f64 / 11.0;
                let s = r * q * t;
                let at = [
                    p[0] + (a + t).cos() * s,
                    p[1] - (hash(n) * 0.09) * t,
                    p[2] + (a + t).sin() * s,
                ];
                free(b, at)
            })
            .collect();
        let out = app(&head, unit([a.cos() * q, 0.1, a.sin() * q - 0.6]));
        let fall = Fall {
            gap: 0.005 + r * h * 0.4,
            part: 0.0,
        };
        let [way, outs] = b.lying.hang(&pts, &vec![out; pts.len()], fall);
        let shape = Shape {
            wide: r * h * if i == 0 { 1.05 } else { 0.55 },
            head: h,
            thick: if i == 0 { 0.85 } else { 0.6 },
            blunt: 0.15,
            merged: 0.2,
            id: n + 40.0,
            kind: 0.0,
        };
        clump(scene, "hair tail", b.mats.mane, &way, &outs, shape);
    }
}

/// A plait along a path; `ring`: it goes round the head instead of hanging.
pub fn plait(scene: &mut Scene, b: &Build, path: &[V3], r: f64, turns: f64, ring: bool) {
    let n = (turns * 7.0 + 0.5).floor() as usize;
    let mid = smooth_path(path, n);
    let h = b.k.m.h;
    let head = b.k.f.head;
    let line = if ring {
        mid.iter().map(|p| place(b, *p)).collect()
    } else {
        let pts: Vec<V3> = mid.iter().map(|p| free(b, *p)).collect();
        let outs = vec![head[2]; pts.len()];
        let fall = Fall {
            gap: r * h * 0.75,
            part: 0.0,
        };
        smooth_path(&b.lying.hang(&pts, &outs, fall)[0], n)
    };
    for strand in 0..3 {
        let k = f64::from(strand);
        let (mut pts, mut outs) = (Vec::new(), Vec::new());
        for i in 0..n {
            let t = i as f64 / (n - 1) as f64;
            let along = unit(sub(line[(i + 1).min(n - 1)], line[i.saturating_sub(1)]));
            let out = if ring {
                app(&head, unit(mid[i]))
            } else {
                unit(sub(line[i], b.lying.lean(line[i])))
            };
            let side = unit(cross(along, out));
            let e = t * turns * TAU * 0.5 + k * TAU / 3.0;
            let q = r * h * if ring { 1.0 } else { 1.0 - 0.45 * t };
            pts.push(add(
                line[i],
                add(
                    mul(side, e.sin() * q * 0.62),
                    mul(out, (e * 2.0).sin() * q * 0.3),
                ),
            ));
            outs.push(out);
        }
        let thick = move |t: f64| r * h * 0.6 * if ring { 1.0 } else { 1.0 - 0.4 * t };
        scene.lock("hair plait", b.mats.hair, &pts, &outs, thick, k + 3.0, 0.75);
    }
    if !ring {
        plait_end(scene, b, line[n - 1], r);
    }
}

/// The band at the end of a plait and the tuft below it.
fn plait_end(scene: &mut Scene, b: &Build, end: V3, r: f64) {
    let h = b.k.m.h;
    let down = mul(b.up, -1.0);
    let size = [r * h * 0.5, r * h * 0.4, r * h * 0.5];
    scene.ball("tie", b.mats.band, end, &b.k.f.head, size, 2.0, 5.0, 8.0);
    for i in 0..5 {
        let n = f64::from(i);
        let pts: Vec<V3> = [0.0, 0.5, 1.0]
            .iter()
            .map(|t| {
                let aside = [(n - 2.0) * r * h * 0.16 * (1.0 + t), 0.0, 0.0];
                add(end, add(mul(down, t * r * h * 1.8), aside))
            })
            .collect();
        let outs = [[0.0, 0.0, 1.0]; 3];
        scene.lock(
            "hair plait",
            b.mats.hair,
            &pts,
            &outs,
            taper(r * h * 0.24),
            n + 60.0,
            0.5,
        );
    }
}

/// A knot of hair: a ball wound round with locks.
fn knot(scene: &mut Scene, b: &Build, mat: usize, [x, y, z]: V3, r: f64) {
    let h = b.k.m.h;
    let head = b.k.f.head;
    let size = [r * h * 0.86, r * h * 0.82, r * h * 0.86];
    let middle = free(b, [x, y, z]);
    scene.ball("hair knot", mat, middle, &head, size, 2.0, 9.0, 14.0);
    for k in 0..7 {
        let k = f64::from(k);
        let (mut pts, mut outs) = (Vec::new(), Vec::new());
        for i in 0..16 {
            let n = f64::from(i);
            let a = n * 0.5 + k * 0.9;
            let lean = mix(0.35, 2.4, (k + n / 16.0) / 7.0);
            let q = lean.sin();
            let v = [a.cos() * q, a.sin() * q, -lean.cos()];
            pts.push(free(
                b,
                [x + v[0] * r * 0.9, y + v[1] * r * 0.9, z + v[2] * r * 0.9],
            ));
            outs.push(app(&head, v));
        }
        let wide = r * h * 0.27;
        scene.lock(
            "hair knot",
            b.mats.hair,
            &pts,
            &outs,
            |_| wide,
            k + 20.0,
            0.5,
        );
    }
}

/// The tied forms that are laid so far.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    None,
    Tail,
    HighTail,
    Bun,
    LowBun,
    HalfTail,
    Plait,
    Plaits,
    Crown,
}

fn kind(cut: &Hairdo) -> Kind {
    match cut.tie {
        Tie::Tail if cut.tie_at >= 30.0 => Kind::HighTail,
        Tie::Tail => Kind::Tail,
        Tie::Bun if cut.tie_at >= 20.0 => Kind::Bun,
        Tie::Bun => Kind::LowBun,
        Tie::HalfTail => Kind::HalfTail,
        Tie::Plait => Kind::Plait,
        Tie::Plaits => Kind::Plaits,
        Tie::Crown => Kind::Crown,
        _ => Kind::None,
    }
}

/// Whether a cut is tied so high that a hat leaves no room for it.
pub(super) fn high(cut: &Hairdo) -> bool {
    matches!(kind(cut), Kind::Bun | Kind::HighTail | Kind::Crown)
}

/// Where hair that is combed back is gathered.
pub(super) fn gathered(cut: &Hairdo) -> V3 {
    match kind(cut) {
        Kind::Tail => [0.0, 0.05, -0.5],
        Kind::Bun => [0.0, 0.44, -0.4],
        Kind::LowBun => [0.0, -0.13, -0.47],
        Kind::HalfTail => [0.0, 0.2, -0.51],
        Kind::HighTail => [0.0, 0.42, -0.43],
        Kind::Plait => [0.0, -0.05, -0.46],
        _ => [0.0, 0.0, -0.47],
    }
}

/// Lays what a cut is tied into.
pub(super) fn tie_up(scene: &mut Scene, b: &Build, cut: &Hairdo, knot_mat: usize) {
    match kind(cut) {
        Kind::None => {}
        Kind::Tail => {
            tail(
                scene,
                b,
                &[
                    [0.0, 0.05, -0.48],
                    [0.0, -0.02, -0.62],
                    [0.0, -0.38, -0.66],
                    [0.0, -0.85, -0.6],
                ],
                0.085,
                16,
            );
            tie(scene, b, [0.0, 0.05, -0.5], 0.06);
        }
        Kind::Bun => knot(scene, b, knot_mat, [0.0, 0.44, -0.4], 0.17),
        Kind::LowBun => knot(scene, b, knot_mat, [0.0, -0.13, -0.47], 0.14),
        Kind::HalfTail => {
            tail(
                scene,
                b,
                &[
                    [0.0, 0.2, -0.49],
                    [0.0, 0.12, -0.6],
                    [0.0, -0.25, -0.6],
                    [0.0, -0.65, -0.57],
                ],
                0.06,
                10,
            );
            tie(scene, b, [0.0, 0.2, -0.51], 0.055);
        }
        Kind::HighTail => {
            tail(
                scene,
                b,
                &[
                    [0.0, 0.4, -0.4],
                    [0.0, 0.56, -0.56],
                    [0.0, 0.32, -0.8],
                    [0.0, -0.15, -0.8],
                    [0.0, -0.6, -0.7],
                ],
                0.1,
                20,
            );
            tie(scene, b, [0.0, 0.42, -0.43], 0.07);
        }
        Kind::Plait => {
            let path = [
                [0.0, -0.05, -0.46],
                [0.0, -0.35, -0.55],
                [0.0, -0.85, -0.56],
                [0.0, -1.4, -0.52],
            ];
            plait(scene, b, &path, 0.085, 5.5, false);
        }
        Kind::Plaits => {
            for s in [-1.0, 1.0] {
                let path = [
                    [s * 0.37, -0.1, -0.08],
                    [s * 0.43, -0.4, 0.02],
                    [s * 0.42, -0.8, 0.22],
                    [s * 0.38, -1.2, 0.36],
                ];
                plait(scene, b, &path, 0.07, 5.0, false);
            }
        }
        Kind::Crown => {
            let path: Vec<V3> = (0..17)
                .map(|i| {
                    let a = -180.0 + f64::from(i) * 22.5;
                    mul(b.skull.on(a, 44.0 + 7.0 * (a * RAD).cos()), 1.13)
                })
                .collect();
            plait(scene, b, &path, 0.062, 11.0, true);
        }
    }
}
