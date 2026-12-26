//! Hair: locks that grow on the skull, fall, and lie on what is worn. Places on a head are in head heights from its
//! middle: to the person's left, up, to the front.
use super::build::Build;
use super::clump::{clump, Shape, BUNDLE, CAP, PLAIN};
use super::cuts::{style_of, Bangs, CutStyle, Extra};
use super::hats::{self, Covered};
use super::math::{
    add, app, bump, clamp, cross, dot, hash, len, mix, mixv, mul, noise, step, sub, unit, RAD, V3,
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
    /// How far the person has gone bald, 0 to 7.
    pub bald: f64,
}
impl Scalp {
    /// How many degrees a place lies inside the hair; none grows where that is not above 0.
    pub fn inside(&self, d: f64, lat: f64) -> f64 {
        inside(self.low, self.high, self.bald, d, lat)
    }
}

/// The value of one of the eight stages of going bald, and between two of them.
fn stage(table: [f64; 8], bald: f64) -> f64 {
    let s = clamp(bald, 0.0, 7.0);
    let i = (s.floor() as usize).min(6);
    mix(table[i], table[i + 1], s - i as f64)
}

/// How many degrees a place lies inside the hair of a cut on a head that has gone bald so far: the brow and the
/// temples go back, a bare spot grows on the crown, the two meet, and at last a wreath is left.
pub fn inside(low: Hairline, high: Option<Hairline>, bald: f64, d: f64, lat: f64) -> f64 {
    let mut edge = lat - low(d);
    if let Some(high) = high {
        edge = edge.min(high(d) - lat);
    }
    if bald > 0.0 {
        let brow = stage([0.0, 0.0, 2.0, 5.0, 9.0, 16.0, 30.0, 60.0], bald);
        let temples = stage([0.0, 3.0, 9.0, 16.0, 22.0, 30.0, 40.0, 60.0], bald);
        let back = mix(brow, temples, step(8.0, 34.0, d)) * (1.0 - step(50.0, 78.0, d));
        let top = stage([120.0, 120.0, 120.0, 120.0, 82.0, 64.0, 46.0, 28.0], bald);
        let spot = stage([0.0, 0.0, 0.0, 10.0, 18.0, 26.0, 36.0, 48.0], bald);
        // the crown lies behind the top of the head
        let (crown, at) = ([180.0 * RAD, 62.0 * RAD], [d * RAD, lat * RAD]);
        let cos =
            at[1].sin() * crown[1].sin() + at[1].cos() * crown[1].cos() * (at[0] - crown[0]).cos();
        let from_crown = clamp(cos, -1.0, 1.0).acos() / RAD;
        edge = edge
            .min(lat - low(d) - back)
            .min(top - lat)
            .min(from_crown - spot);
    }
    edge
}

/// What of the head is under hair, for the skin beneath it, and what presses on it.
#[derive(Clone, Debug)]
pub struct Growth {
    pub scalp: Scalp,
}
impl Growth {
    pub fn new(person: &Person) -> Self {
        let cut = style_of(person.cut);
        let bald = person.balding;
        let scalp = match cut.under {
            Some((low, thin)) => Scalp {
                low,
                high: None,
                thin,
                bald,
            },
            None => Scalp {
                low: cut.low,
                high: cut.high,
                thin: cut.thin.unwrap_or(0.08),
                bald,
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
                    mix(-0.25, -0.5, step(0.0, 0.3, u[2])),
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
    move |t| width * if t < 0.15 { 0.65 + 2.3 * t } else { 1.0 } * (1.0 - 0.7 * t.powf(2.7))
}

/// One lock as it grows on the head, before it is laid on the body.
struct Lock {
    pts: Vec<V3>,
    outs: Vec<V3>,
    width: f64,
    id: usize,
}

/// The way every clump takes, on the head alone: `wanted` of them, each about `width` wide.
fn grow(
    skull: &Skull,
    cut: &CutStyle,
    cover: Option<Hairline>,
    wanted: f64,
    width: f64,
) -> Vec<Lock> {
    let total = (wanted * 2.6 + 0.5).floor() as usize;
    let mut out = Vec::new();
    let mut made = 0.0;
    for i in 0..total * 4 {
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
        if inside(cut.low, cut.high, cut.bald, d, lat) < 0.0
            || cover.is_some_and(|f| lat > f(d) + 3.0 || d < 52.0)
        {
            continue;
        }
        made += 1.0;
        let own = Own {
            draw: &|n| hash(k * 1.618 + n * 0.731),
            lift: None,
        };
        let root = mul(skull.on(lon, lat), 1.005);
        let (pts, outs) = lock_way(skull, cut, cover.is_some(), &own, root);
        if pts.len() > 2 {
            out.push(Lock {
                pts,
                outs,
                width: width * (0.8 + 0.45 * hash(k + 11.0)),
                id: i % 900,
            });
        }
    }
    out
}

/// What a way over the head has of its own: a number from 0 to 1 for each use, and its lift, if not the cut's.
struct Own<'a> {
    draw: &'a dyn Fn(f64) -> f64,
    lift: Option<f64>,
}

/// The points of one way from its root, and the way outward at each.
fn lock_way(
    skull: &Skull,
    cut: &CutStyle,
    covered: bool,
    own: &Own,
    root: V3,
) -> (Vec<V3>, Vec<V3>) {
    let draw = own.draw;
    let steps = if cut.steps > 0 {
        cut.steps
    } else if cut.len > 0.8 {
        10
    } else {
        6
    };
    let long = cut.len / (steps - 1) as f64 * (0.78 + 0.4 * draw(0.0));
    let lift = own
        .lift
        .unwrap_or(if covered { 0.25 } else { 1.0 } * cut.lift * (0.75 + 0.5 * draw(3.0)));
    let turn_at = draw(7.0) * TAU;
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
                (draw(100.0 + k) - 0.5) * cut.messy,
                (draw(200.0 + k) - 0.5) * cut.messy * 0.6,
                (draw(300.0 + k) - 0.5) * cut.messy,
            ],
        );
        let fringe = cut.fringe.unwrap_or(0.2);
        // what hangs long is held further from the face
        let (wide, back) = if cut.fall >= 1.0 {
            (0.42, 0.8)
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
    let cut = CutStyle {
        bald: person.balding,
        ..style_of(person.cut)
    };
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
    let mut edge = inside(cut.low, cut.high, cut.bald, d, lat);
    if let Some(cover) = cover {
        edge = edge.min(cover(d) - lat);
    }
    if edge <= 0.0 {
        return -0.03;
    }
    // fuller on the top than at the nape, and flat under a hat
    let full = mix(0.8, 1.15, step(-10.0, 50.0, lat)) * if cover.is_some() { 0.5 } else { 1.0 };
    (0.03 + 0.85 * cut.lift) * full * step(0.0, 7.0, edge)
}

/// Where the hair of a cut is parted, to the person's left of the middle, if it is.
fn parting(cut: &CutStyle) -> Option<f64> {
    match cut.run {
        Run::Centre => Some(0.0),
        Run::Side => Some(0.11),
        _ => None,
    }
}

/// Where hair that is combed back is gathered.
fn gathered(extra: Extra) -> V3 {
    match extra {
        Extra::Ponytail => [0.0, 0.05, -0.5],
        Extra::Bun => [0.0, 0.44, -0.4],
        Extra::LowBun => [0.0, -0.13, -0.47],
        Extra::HalfUp => [0.0, 0.2, -0.51],
        Extra::HighTail => [0.0, 0.42, -0.43],
        Extra::Braid => [0.0, -0.05, -0.46],
        _ => [0.0, 0.0, -0.47],
    }
}

/// Where a place of the cap lies in the flow of the hair: the bundle it belongs to, counted across the flow, and the
/// share of its way from the root. Along the back of the head, where the sheet is sewn, the count does not break.
fn cap_on(cut: &CutStyle, p: V3, lon: f64, lat: f64) -> [f64; 2] {
    let down = clamp((90.0 - lat) / 130.0, 0.0, 1.0);
    let per = 1.0 / BUNDLE;
    match cut.run {
        Run::Back => {
            // from the brow to where it is gathered: round the line between the two
            let (from, to) = ([0.0, 0.14, 0.42], gathered(cut.extra));
            let axis = unit(sub(to, from));
            let q = sub(p, from);
            let far = dot(q, axis);
            let off = sub(q, mul(axis, far));
            let up = unit(sub([0.0, 1.0, 0.0], mul(axis, axis[1])));
            let side = cross(up, axis);
            let roll = dot(off, side).atan2(dot(off, up));
            let share = clamp(far / len(sub(to, from)), 0.0, 1.0);
            [roll * 0.32 * per, CAP + share]
        }
        Run::Centre | Run::Side => {
            // away from the parting on both sides, and round its ends as round a crown
            let (back, front, r) = (-0.12, 0.33, 0.3);
            let (dx, z) = (p[0] - parting(cut).unwrap_or(0.0), p[2]);
            let a = dx.abs();
            let quarter = std::f64::consts::FRAC_PI_2;
            let s = if z < back {
                r * (quarter - (back - z).atan2(a))
            } else if z > front {
                r * quarter + (front - back) + r * (z - front).atan2(a)
            } else {
                r * quarter + (z - back)
            };
            [if dx >= 0.0 { s } else { -s } * per, CAP + down]
        }
        Run::Down | Run::Forward => [lon * RAD * 0.36 * per, CAP + down],
    }
}

/// The mass of the hair on the skull: what is seen of it between the clumps, with its strands painted along the flow.
fn mass(scene: &mut Scene, b: &Build, cut: &CutStyle, hat: &Covered) {
    let skull = &b.skull;
    let sheet = Sheet {
        rows_at: Some(skull.ys.clone()),
        cols_at: Some(skull.lons.clone()),
        ..Sheet::new(0.0, 0.0)
    };
    let bound = b.who.person.bandage && !hats::colored(b.who.person.hat);
    let part = parting(cut);
    let lat_of = |r: usize| clamp(skull.ys[r] * 2.0, -1.0, 1.0).asin() / RAD;
    // a part of its own: the checks take "hair" for what hangs and lies on the body
    let start = scene.surf("scalp", b.mats.mane, &sheet, |_, _, r, c| {
        let p = skull.point(r, c);
        // a parting is a groove a lock wide
        let groove = part.map_or(0.0, |x| {
            bump(p[0] - x, 0.02) * step(-0.2, 0.0, p[2]) * step(0.2, 0.34, p[1])
        });
        let k = 1.0 + depth(cut, hat.cover, skull.lons[c], lat_of(r)) * (1.0 - 0.6 * groove);
        let p = [p[0] * k, 0.1 + (p[1] - 0.1) * k, (p[2] + 0.032) * k - 0.032];
        free(b, if bound { tied(b, p) } else { p })
    });
    let nc = skull.lons.len();
    for r in 0..skull.ys.len() {
        for c in 0..nc {
            let on = cap_on(cut, skull.point(r, c), skull.lons[c], lat_of(r));
            scene.vertices[start + r * nc + c].on = on.map(|x| x as f32);
        }
    }
}

/// Two lobes over the brow from a parting in the middle, each with a smaller one behind it over the temple.
fn curtains(scene: &mut Scene, b: &Build) {
    let (h, head) = (b.k.m.h, b.k.f.head);
    let lobes: [(&[V3], f64); 2] = [
        (
            &[
                [0.025, 0.37, 0.3],
                [0.11, 0.35, 0.43],
                [0.25, 0.17, 0.42],
                [0.34, 0.0, 0.31],
                [0.345, -0.13, 0.25],
            ],
            0.085,
        ),
        (
            &[
                [0.1, 0.39, 0.24],
                [0.24, 0.32, 0.33],
                [0.345, 0.14, 0.26],
                [0.375, -0.05, 0.15],
            ],
            0.07,
        ),
    ];
    for s in [-1.0, 1.0] {
        for (k, (path, wide)) in lobes.iter().enumerate() {
            let path: Vec<V3> = path.iter().map(|p| [p[0] * s, p[1], p[2]]).collect();
            let mid = smooth_path(&path, 9);
            let pts: Vec<V3> = mid
                .iter()
                .map(|p| free(b, outside(&b.skull, *p, 1.04)))
                .collect();
            let outs: Vec<V3> = mid
                .iter()
                .map(|p| app(&head, unit([p[0], (p[1] - 0.1) * 0.6, p[2] + 0.03])))
                .collect();
            let shape = Shape {
                wide: wide * h,
                head: h,
                thick: 0.5,
                blunt: 0.1,
                merged: 0.6,
                id: 800.0 + k as f64 * 2.0 + (s + 1.0),
                kind: PLAIN,
            };
            clump(scene, "hair", b.mats.mane, &pts, &outs, shape);
        }
    }
}

/// How many ways go round the head for the sheets of the hair.
const ROUND: usize = 48;

/// One way of a sheet: where it is round the head in degrees, its points at even shares of its length, the way
/// outward at each, and where it would end at its full length.
type Way = (f64, Vec<V3>, Vec<V3>, V3);

/// The points of a way at even shares of its length, as far as `share` of it.
fn even(pts: &[V3], outs: &[V3], rows: usize, share: f64) -> (Vec<V3>, Vec<V3>) {
    let mut at = vec![0.0];
    for k in 1..pts.len() {
        at.push(at[k - 1] + len(sub(pts[k], pts[k - 1])));
    }
    let long = at[at.len() - 1] * share;
    let mut k = 0;
    (0..rows)
        .map(|r| {
            let w = long * r as f64 / (rows - 1) as f64;
            while k + 2 < at.len() && at[k + 1] < w {
                k += 1;
            }
            let t = if at[k + 1] > at[k] {
                clamp((w - at[k]) / (at[k + 1] - at[k]), 0.0, 1.0)
            } else {
                0.0
            };
            (
                mixv(pts[k], pts[k + 1], t),
                unit(mixv(outs[k], outs[k + 1], t)),
            )
        })
        .unzip()
}

/// One sheet of hair through ways that lie side by side.
fn sheet(scene: &mut Scene, b: &Build, run: &[&Way], rows: usize) {
    let h = b.k.m.h;
    let cols: Vec<f64> = (0..run.len())
        .map(|i| run[0].0 + 360.0 / ROUND as f64 * i as f64)
        .collect();
    // one row more than the ways have: the end is turned under, so the sheet has a thickness there
    let mut shares: Vec<f64> = (0..rows).map(|r| r as f64 / (rows - 1) as f64).collect();
    shares.push(1.0);
    let sheet = Sheet {
        rows_at: Some(shares),
        cols_at: Some(cols.clone()),
        a: [cols[0], cols[0] + 359.0],
        ..Sheet::new(0.0, 0.0)
    };
    let start = scene.surf("hair", b.mats.mane, &sheet, |v, _, r, c| {
        let (pts, outs) = (&run[c].1, &run[c].2);
        if r == rows {
            let up = unit(sub(pts[rows - 2], pts[rows - 1]));
            return add(
                pts[rows - 1],
                add(mul(outs[rows - 1], -0.055 * h), mul(up, 0.02 * h)),
            );
        }
        // toward its end the mass parts into locks: one way lies a little further out than the next
        let out = (noise(cols[c] * 0.31, 3.0) - 0.5) * 0.07 * h * v;
        add(pts[r], mul(outs[r], out))
    });
    for (i, vertex) in scene.vertices[start..].iter_mut().enumerate() {
        let (r, c) = ((i / cols.len()).min(rows - 1), i % cols.len());
        // a sheet that does not go all round has no inside to tell its outside by
        if dot(vertex.slope.map(f64::from), run[c].2[r]) < 0.0 {
            vertex.slope = vertex.slope.map(|x| -x);
        }
        let on = [
            cols[c] * RAD * 0.36 / BUNDLE,
            PLAIN + r as f64 / (rows - 1) as f64,
        ];
        vertex.on = on.map(|x| x as f32);
    }
}

/// The hair of a cut as sheets: ways side by side round the head, each just under the mass on the skull where it lies
/// on the head, and a sheet through every run of neighbours whose ends stay together.
fn sheets(scene: &mut Scene, b: &Build, cut: &CutStyle, hat: &Covered) {
    let covered = hat.cover.is_some();
    let lift = ((0.03 + 0.85 * cut.lift) * if covered { 0.4 } else { 0.8 } - 0.016).max(0.0);
    let rows = if cut.len > 0.8 { 14 } else { 7 };
    // a cut with a line ends even, another in points
    let jag = if cut.fringe.is_some() || cut.stop.is_some() {
        0.05
    } else {
        0.14 + 0.4 * cut.messy.min(0.6)
    };
    // what is cut to a line lies down on the head on its way there
    let lined = CutStyle {
        fall: cut.fall.max(0.3),
        ..*cut
    };
    let cut = if cut.fringe.is_some() || cut.stop.is_some() {
        &lined
    } else {
        cut
    };
    // long hair lies in layers: what is rooted low on the head hangs lowest
    let tops: &[f64] = if cut.len > 1.2 {
        &[62.0, 14.0, -18.0]
    } else if cut.len > 0.55 {
        &[62.0, 8.0]
    } else {
        &[62.0]
    };
    for (layer, top) in tops.iter().enumerate() {
        ring(scene, b, cut, hat, [*top, layer as f64, lift, jag], rows);
    }
}

/// One layer of the sheets of a cut: ways rooted round the head no higher than `top` degrees.
fn ring(
    scene: &mut Scene,
    b: &Build,
    cut: &CutStyle,
    hat: &Covered,
    [top, layer, lift, jag]: [f64; 4],
    rows: usize,
) {
    let person = b.who.person;
    let bound = person.bandage && !hats::colored(person.hat);
    let (skull, head, h) = (&b.skull, b.k.f.head, b.k.m.h);
    let covered = hat.cover.is_some();
    let mut ways: Vec<Option<Way>> = Vec::new();
    for j in 0..ROUND {
        let turn = 360.0 * (j as f64 + 0.5) / ROUND as f64;
        let lon = if turn > 180.0 { turn - 360.0 } else { turn };
        let d = lon.abs();
        // rooted as high as hair grows there, below the top of the head
        let lat = (0..14).map(|k| top - 6.0 * f64::from(k)).find(|lat| {
            inside(cut.low, cut.high, cut.bald, d, *lat) > 3.0
                && hat.cover.map_or(true, |f| *lat < f(d) - 3.0)
        });
        // under a hat nothing is rooted over the brow, and a lower layer is rooted behind the ear
        let Some(lat) = lat.filter(|_| !(covered && d < 52.0) && (layer == 0.0 || d > 100.0))
        else {
            ways.push(None);
            continue;
        };
        // what differs from way to way changes slowly round the head: neighbours go together
        let (x, z) = ((lon * RAD).cos() * 2.2, (lon * RAD).sin() * 2.2);
        let own = Own {
            draw: &|n| noise(x + n * 7.3 + layer * 31.0, z + n * 0.37),
            lift: Some(lift),
        };
        let root = mul(skull.on(lon, lat), 1.005);
        let (pts, outs) = lock_way(skull, cut, covered, &own, root);
        if pts.len() < 3 {
            ways.push(None);
            continue;
        }
        // long hair hangs behind the cheeks, not beside them
        let back = cut.fall >= 1.0 && cut.fringe.is_none();
        let pts: Vec<V3> = pts
            .iter()
            .map(|p| {
                // from the brow down no further forward than the ear, also when the head is turned
                let most = 0.06 + 2.0 * (p[1] - 0.1).max(0.0);
                let beside = back && p[2] > most && p[0].abs() > 0.25;
                let p = if beside { [p[0], p[1], most] } else { *p };
                free(b, if bound { tied(b, p) } else { p })
            })
            .collect();
        let outs: Vec<V3> = outs.iter().map(|u| app(&head, *u)).collect();
        let fall = Fall {
            gap: 0.014,
            part: 88.0,
        };
        let [way, outs] = b.lying.hang(&pts, &outs, fall);
        let short = if j % 2 == 0 {
            0.0
        } else {
            0.5 + noise(x * 3.0, z * 3.0)
        };
        let end = even(&way, &outs, 2, 1.0).0[1];
        let (pts, outs) = even(&way, &outs, rows, 1.0 - jag * short);
        ways.push(Some((turn, pts, outs, end)));
    }
    let n = ways.len();
    let joined: Vec<bool> = (0..n)
        .map(|j| match (&ways[j], &ways[(j + 1) % n]) {
            (Some(a), Some(c)) => {
                let (end, root) = (len(sub(a.3, c.3)), len(sub(a.1[0], c.1[0])));
                end < (root * 3.5).max(0.17 * h)
            }
            _ => false,
        })
        .collect();
    let whole = joined.iter().all(|x| *x);
    let from = joined.iter().position(|x| !x).map_or(0, |j| j + 1);
    let mut run: Vec<&Way> = Vec::new();
    let count = n + usize::from(whole);
    for s in 0..count {
        let j = (from + s) % n;
        if let Some(way) = &ways[j] {
            run.push(way);
        }
        if s + 1 == count || !joined[j] {
            if run.len() > 2 {
                sheet(scene, b, &run, rows);
            }
            run.clear();
        }
    }
}

/// Lays the hair of a cut: its mass on the skull, its sheets from there, a few clumps over them where it is unruly,
/// and what it has over the brow.
fn lay(scene: &mut Scene, b: &Build, cut: &CutStyle, hat: &Covered) {
    let person = b.who.person;
    let bound = person.bandage && !hats::colored(person.hat);
    let head = b.k.f.head;
    let h = b.k.m.h;
    mass(scene, b, cut, hat);
    sheets(scene, b, cut, hat);
    // a calm cut has no clump of its own: one alone would be a stray lock
    let wanted = clamp((cut.messy - 0.1) * 40.0, 0.0, 16.0);
    let wanted = if wanted < 2.0 { 0.0 } else { wanted };
    let wide = cut.width * (cut.count / wanted.max(8.0) / 6.5).sqrt();
    let calm = CutStyle {
        messy: cut.messy * 0.5,
        ..*cut
    };
    for lock in grow(&b.skull, &calm, hat.cover, wanted, wide) {
        let pts: Vec<V3> = lock
            .pts
            .iter()
            .map(|p| free(b, if bound { tied(b, *p) } else { *p }))
            .collect();
        let outs: Vec<V3> = lock.outs.iter().map(|u| app(&head, *u)).collect();
        let id = lock.id as i64;
        let fall = Fall {
            gap: 0.012 + 0.011 * table(id * 13),
            part: 86.0 + 24.0 * (table(id * 5) - 0.5),
        };
        let [way, outs] = b.lying.hang(&pts, &outs, fall);
        let shape = Shape {
            wide: lock.width * h,
            head: h,
            thick: 0.16 + 0.6 * cut.lift,
            blunt: 0.0,
            merged: 0.7,
            id: lock.id as f64,
            kind: PLAIN,
        };
        clump(scene, "hair", b.mats.mane, &way, &outs, shape);
    }
    if cut.bangs == Bangs::Curtains && hat.cover.is_none() && cut.bald < 3.0 {
        curtains(scene, b);
    }
}
