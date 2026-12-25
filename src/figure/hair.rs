//! Hair: locks that grow on the skull, fall, and lie on what is worn. Places on a head are in head heights from its
//! middle: to the person's left, up, to the front.
use super::build::Build;
use super::cuts::{style_of, CutStyle, Extra};
use super::hats::{self, Covered};
use super::math::{
    add, app, clamp, cross, dot, hash, mix, mixv, mul, noise, step, sub, unit, RAD, V3,
};
use super::person::{Cut, Person};
use super::scene::{Hit, Scene, Sheet, Stuff};
use super::skull::{outside, Skull};
use super::{cloth::smooth_path, lying::Fall};
use std::f64::consts::{PI, TAU};

pub use super::beard::beard;

/// The latitude of a hairline at a longitude away from the front, both in degrees.
pub type Hairline = fn(f64) -> f64;

/// A hairline of three heights: over the brow, at the side and at the nape.
pub fn line(d: f64, front: f64, side: f64, nape: f64) -> f64 {
    mix(
        mix(front, side, step(48.0, 80.0, d)),
        nape,
        step(96.0, 126.0, d),
    )
}

/// The same, drawn back at the temples as a short cut shows it.
pub fn line_temples(d: f64, front: f64, side: f64, nape: f64) -> f64 {
    line(d, front, side, nape) + 7.0 * step(24.0, 38.0, d) * (1.0 - step(38.0, 56.0, d))
}

/// The skin under the hair: where it shows roots, and how much of the skin is seen through them.
#[derive(Clone, Copy, Debug)]
pub struct Scalp {
    pub low: Hairline,
    pub high: Option<Hairline>,
    pub thin: f64,
}

/// What of the head is under hair, for the skin beneath it, and what presses on it.
#[derive(Clone, Debug)]
pub struct Growth {
    pub scalp: Scalp,
}
impl Growth {
    pub fn new(person: &Person) -> Self {
        let cut = style_of(person.cut);
        let scalp = match cut.under {
            Some((low, thin)) => Scalp {
                low,
                high: None,
                thin,
            },
            None => Scalp {
                low: cut.low,
                high: cut.high,
                thin: cut.thin.unwrap_or(0.08),
            },
        };
        Self { scalp }
    }
}

/// Which way the locks of a cut run over the head.
#[derive(Clone, Copy)]
pub(super) enum Run {
    Down,
    Back,
    Side,
    Centre,
    Forward,
}
impl Run {
    /// The way along the head at a place whose outward direction is `u`.
    fn at(self, u: V3) -> V3 {
        let way = match self {
            Run::Down => [0.0, -1.0, 0.28],
            Run::Back => [0.0, -0.28, -1.0],
            Run::Side => [if u[0] > 0.3 { 1.1 } else { -1.25 }, -0.55, -0.22],
            Run::Centre => {
                let side = if u[0] > 0.0 { 1.0 } else { -1.0 };
                // those rooted over the brow and the temples run back
                [
                    side * mix(0.12, 1.15, step(-0.5, 0.15, u[2])),
                    -0.6,
                    mix(-0.25, -0.75, step(0.0, 0.3, u[2])),
                ]
            }
            Run::Forward => [0.25, -0.35, 1.0],
        };
        unit(sub(way, mul(u, dot(way, u))))
    }
}

/// The random table of the strands, in the precision it was drawn with.
fn table(i: i64) -> f64 {
    f64::from(hash((i & 4095) as f64 * 1.37 + 0.5) as f32)
}

/// The strands drawn on a lock.
pub fn lock_grain(u: f64, v: f64, hit: &mut Hit) {
    let id = (u / 4.0).floor();
    let x = u - id * 4.0 - 1.0;
    hit.light = (table(id as i64 * 7) - 0.5) * 0.2
        + (noise(x * 3.2 + id * 9.0, v * 3.0 + id) - 0.5) * 0.34
        - 0.1 * x * x
        - 0.16 * (1.0 - step(0.0, 0.22, v))
        + 0.07 * v;
}

/// How wide a lock is along its length.
pub fn taper(width: f64) -> impl Fn(f64) -> f64 {
    move |t| width * if t < 0.15 { 0.65 + 2.3 * t } else { 1.0 } * (1.0 - 0.55 * t.powf(3.0))
}

/// One lock as it grows on the head, before it is laid on the body.
struct Lock {
    pts: Vec<V3>,
    outs: Vec<V3>,
    width: f64,
    id: usize,
}

/// The way every lock takes, on the head alone.
fn grow(skull: &Skull, cut: &CutStyle, cover: Option<Hairline>, strands: f64) -> Vec<Lock> {
    let wanted = cut.count * strands;
    let total = (cut.count * strands * 2.6 + 0.5).floor() as usize;
    let mut out = Vec::new();
    let mut made = 0.0;
    for i in 0..total * 2 {
        if made >= wanted {
            break;
        }
        let k = i as f64;
        let y = 1.0 - 2.0 * ((0.37 + k * 0.754_877_7) % 1.0);
        let a = ((k * 0.569_840_3) % 1.0) * TAU;
        let s = (1.0 - y * y).sqrt();
        let from = [a.cos() * s, y, a.sin() * s];
        let lon = from[0].atan2(from[2]) / RAD;
        let lat = y.asin() / RAD;
        let d = lon.abs();
        if lat < (cut.low)(d)
            || cut.high.is_some_and(|f| lat > f(d))
            || cover.is_some_and(|f| lat > f(d) + 3.0 || d < 52.0)
        {
            continue;
        }
        made += 1.0;
        let (pts, outs) = lock_way(
            skull,
            cut,
            cover.is_some(),
            k,
            mul(skull.on(lon, lat), 1.005),
        );
        if pts.len() > 2 {
            out.push(Lock {
                pts,
                outs,
                width: cut.width * (0.8 + 0.45 * hash(k + 11.0)) / clamp(strands, 0.5, 2.0).sqrt(),
                id: i % 900,
            });
        }
    }
    out
}

/// The points of one lock from its root, and the way outward at each.
fn lock_way(skull: &Skull, cut: &CutStyle, covered: bool, i: f64, root: V3) -> (Vec<V3>, Vec<V3>) {
    let steps = if cut.steps > 0 {
        cut.steps
    } else if cut.len > 0.8 {
        10
    } else {
        6
    };
    let long = cut.len / (steps - 1) as f64 * (0.78 + 0.4 * hash(i));
    let lift = if covered { 0.25 } else { 1.0 } * cut.lift * (0.75 + 0.5 * hash(i + 3.0));
    let turn_at = hash(i + 7.0) * TAU;
    let (mut pts, mut outs) = (Vec::new(), Vec::new());
    let (mut p, mut way) = (root, [0.0; 3]);
    for step_at in 0..steps {
        let k = step_at as f64;
        let u = unit([p[0], p[1] - 0.02, p[2] + 0.03]);
        let t = k / (steps - 1) as f64;
        let mut q = p;
        if let Some([r, f]) = cut.wave.filter(|_| step_at > 0) {
            let side = cross(u, way);
            let w = (k / 2.0).min(1.0);
            let turned = turn_at + k * f;
            q = add(
                p,
                add(
                    mul(side, turned.cos() * r * w),
                    mul(u, (turned.sin() + 0.6) * r * w),
                ),
            );
        }
        pts.push(q);
        // what hangs well below the head faces away from the neck, not down along itself
        let away = unit([p[0], (p[1] - 0.02).max(-0.12), p[2] + 0.03]);
        outs.push(unit(mixv(u, away, step(-0.95, -1.35, p[1]))));
        let hang = if cut.fall > 0.0 {
            clamp(
                if p[1] < 0.12 { 0.75 } else { 0.0 } + t * 1.2 * cut.fall,
                0.0,
                1.0,
            )
        } else {
            clamp(t * 0.35, 0.0, 1.0)
        };
        let mut v = mixv(cut.run.at(u), [0.0, -1.0, 0.0], hang);
        v = add(
            v,
            [
                (hash(i * 3.0 + k) - 0.5) * cut.messy,
                (hash(i * 5.0 + k) - 0.5) * cut.messy * 0.6,
                (hash(i * 7.0 + k) - 0.5) * cut.messy,
            ],
        );
        let fringe = cut.fringe.unwrap_or(0.2);
        // what hangs long is held further from the face
        let (wide, back) = if cut.fall >= 1.0 {
            (0.42, 0.9)
        } else {
            (0.36, 0.5)
        };
        if p[2] > 0.08 && p[1] < fringe + 0.06 && p[0].abs() < wide {
            if cut.fringe.is_some() {
                break;
            }
            v[0] += if p[0] >= 0.0 { 1.6 } else { -1.6 };
            v[2] -= back;
        }
        // a short cut without a fringe is trimmed round the ear: no lock goes on over it
        let ear =
            cut.fringe.is_none() && p[0].abs() > 0.28 && p[1] < 0.08 && (p[2] + 0.035).abs() < 0.1;
        if cut.stop.is_some_and(|stop| p[1] < stop || ear) {
            break;
        }
        way = unit(v);
        let full = ((k + 1.0) / (steps as f64 * 0.45)).min(1.0);
        p = outside(
            skull,
            add(p, mul(way, long)),
            1.012 + lift * (full * PI / 2.0).sin(),
        );
    }
    (pts, outs)
}

/// Puts a place of the head into the picture: what is above the jaw turns with the head, what is below hangs.
pub fn free(b: &Build, p: V3) -> V3 {
    let a = b.at(p[0], p[1], p[2]);
    if p[1] > -0.2 {
        return a;
    }
    let up = b.up;
    let z = b.k.f.head[2];
    let ahead = unit(sub(z, mul(up, dot(z, up))));
    let aside = cross(up, ahead);
    let pivot = [0.0, -0.2, -0.08];
    let at = b.at(pivot[0], pivot[1], pivot[2]);
    let w = step(-0.2, -0.7, p[1]);
    let sway = clamp(-p[1] - 0.2, 0.0, 1.3) * 0.05 * b.who.style.wind * b.beat.sin();
    let (x, y, z) = (p[0] + sway, p[1] - pivot[1], p[2] - pivot[2]);
    let h = b.k.m.h;
    let hung = std::array::from_fn(|i| at[i] + (aside[i] * x + up[i] * y + ahead[i] * z) * h);
    mixv(a, hung, w)
}

/// The same, and what hangs low lies on the clothes.
pub fn place(b: &Build, p: V3) -> V3 {
    if p[1] < -0.4 {
        b.lying.press(free(b, p), 0.012)
    } else {
        free(b, p)
    }
}

/// A bandage holds the hair down: a place further out than the band lets it be is drawn in.
fn tied(b: &Build, p: V3) -> V3 {
    let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    let lon = p[0].atan2(p[2]);
    let lat = clamp(p[1] / l, -1.0, 1.0).asin() / RAD;
    let [top, bottom] = hats::held(lon);
    let off = 0.0_f64.max(lat - top).max(bottom - lat);
    let on = b.skull.on(lon / RAD, lat);
    let most = (on[0] * on[0] + on[1] * on[1] + on[2] * on[2]).sqrt() * (1.05 + 0.007 * off);
    if l > most && off < 30.0 {
        mul(p, most / l)
    } else {
        p
    }
}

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

/// A tail of hair along a path from where it is tied.
fn tail(scene: &mut Scene, b: &Build, path: &[V3], r: f64, count: usize) {
    let mid = smooth_path(path, 12);
    let h = b.k.m.h;
    for i in 0..count {
        let n = i as f64;
        let a = n * 2.4;
        let q = ((n + 0.5) / count as f64).sqrt();
        let pts: Vec<V3> = mid
            .iter()
            .enumerate()
            .map(|(k, p)| {
                let t = k as f64 / 11.0;
                let s = r
                    * q
                    * (0.45 + 1.1 * ((t * 1.5).min(1.0) * PI / 2.0).sin())
                    * (1.0 - 0.55 * t * t);
                let at = [
                    p[0] + (a + t).cos() * s,
                    p[1] - (hash(n) * 0.09) * t,
                    p[2] + (a + t).sin() * s,
                ];
                free(b, at)
            })
            .collect();
        let out = app(&b.k.f.head, unit([a.cos(), 0.1, a.sin() - 0.4]));
        let fall = Fall {
            gap: 0.005 + r * h * 0.7 * hash(n + 3.0),
            part: 0.0,
        };
        let [way, outs] = b.lying.hang(&pts, &vec![out; pts.len()], fall);
        scene.lock(
            "hair tail",
            b.mats.hair,
            &way,
            &outs,
            taper(r * h * 0.5),
            n + 40.0,
            0.5,
        );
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

fn extra(scene: &mut Scene, b: &Build, which: Extra, knot_mat: usize) {
    match which {
        Extra::None => {}
        Extra::Ponytail => {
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
        Extra::Bun => knot(scene, b, knot_mat, [0.0, 0.44, -0.4], 0.17),
        Extra::LowBun => knot(scene, b, knot_mat, [0.0, -0.13, -0.47], 0.14),
        Extra::HalfUp => {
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
        Extra::HighTail => {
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
        Extra::Braid => {
            let path = [
                [0.0, -0.05, -0.46],
                [0.0, -0.35, -0.55],
                [0.0, -0.85, -0.56],
                [0.0, -1.4, -0.52],
            ];
            plait(scene, b, &path, 0.085, 5.5, false);
        }
        Extra::TwinBraids => {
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
        Extra::Crown => {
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

pub fn hair(scene: &mut Scene, b: &mut Build, hat: &Covered) {
    let b: &Build = b;
    let person = b.who.person;
    let cut = style_of(person.cut);
    let ball = scene.material(
        b.colors.hair.map(f64::from),
        Stuff::Hair,
        Some(Box::new(|u, v, hit| {
            hit.light = (noise(u * 0.16 + v * 5.0, v * 2.0) - 0.5) * 0.5;
        })),
    );
    if cut.count > 0.0 && !hat.hidden {
        lay(scene, b, &cut, hat);
    }
    let under_hat =
        hat.cover.is_some() && matches!(person.cut, Cut::Bun | Cut::HighTail | Cut::Crown);
    if !hat.hidden && !under_hat {
        extra(scene, b, cut.extra, ball);
    }
}

/// How far the hair of a cut stands off the skull at a place, in shares of the head's width: nothing at the hairline,
/// and less than nothing, so inside the skull, where none grows or a hat sits.
fn depth(cut: &CutStyle, cover: Option<Hairline>, lon: f64, lat: f64) -> f64 {
    let d = lon.abs();
    let mut in_from_edge = lat - (cut.low)(d);
    if let Some(high) = cut.high {
        in_from_edge = in_from_edge.min(high(d) - lat);
    }
    if let Some(cover) = cover {
        in_from_edge = in_from_edge.min(cover(d) - lat);
    }
    if in_from_edge <= 0.0 {
        return -0.03;
    }
    (0.012 + 0.6 * cut.lift) * step(0.0, 12.0, in_from_edge)
}

/// The mass of the hair under its locks, so that no skin shows between them.
fn mass(scene: &mut Scene, b: &Build, cut: &CutStyle, hat: &Covered) {
    let skull = &b.skull;
    let sheet = Sheet {
        rows_at: Some(skull.ys.clone()),
        cols_at: Some(skull.lons.clone()),
        ..Sheet::new(0.0, 0.0)
    };
    let bound = b.who.person.bandage && !hats::colored(b.who.person.hat);
    // a part of its own: the checks take "hair" for what hangs and lies on the body
    scene.surf("scalp", b.mats.hair, &sheet, |_, _, r, c| {
        let lat = clamp(skull.ys[r] * 2.0, -1.0, 1.0).asin() / RAD;
        let k = 1.0 + depth(cut, hat.cover, skull.lons[c], lat);
        let p = skull.point(r, c);
        let p = [p[0] * k, 0.1 + (p[1] - 0.1) * k, (p[2] + 0.032) * k - 0.032];
        free(b, if bound { tied(b, p) } else { p })
    });
}

/// Grows the locks of a cut and lays them on the body.
fn lay(scene: &mut Scene, b: &Build, cut: &CutStyle, hat: &Covered) {
    let person = b.who.person;
    let thin = scene.fine < 1.0;
    let strands = b.who.style.strands * if thin { 0.72 } else { 1.0 };
    let bound = person.bandage && !hats::colored(person.hat);
    let head = b.k.f.head;
    let h = b.k.m.h;
    mass(scene, b, cut, hat);
    for lock in grow(&b.skull, cut, hat.cover, strands) {
        let pts: Vec<V3> = lock
            .pts
            .iter()
            .map(|p| free(b, if bound { tied(b, *p) } else { *p }))
            .collect();
        let outs: Vec<V3> = lock.outs.iter().map(|u| app(&head, *u)).collect();
        let id = lock.id as i64;
        let fall = Fall {
            gap: 0.006 + 0.011 * table(id * 13),
            part: 86.0 + 24.0 * (table(id * 5) - 0.5),
        };
        let [way, outs] = b.lying.hang(&pts, &outs, fall);
        let wide = lock.width * h * if thin { 1.2 } else { 1.0 };
        scene.lock(
            "hair",
            b.mats.hair,
            &way,
            &outs,
            taper(wide),
            lock.id as f64,
            0.28,
        );
    }
}
