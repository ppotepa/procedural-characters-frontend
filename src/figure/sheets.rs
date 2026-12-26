//! The hair that leaves the head: ways over it from their roots, sheets through ways that lie side by side, and a few
//! clumps over them where the hair is unruly.
use super::build::Build;
use super::clump::{clump, Shape, BUNDLE, PLAIN};
use super::hair::{free, table, tied, Hairline};
use super::hairdo::{Ends, Front, Hairdo, Run};
use super::hats::{self, Covered};
use super::lying::Fall;
use super::math::{
    add, app, clamp, cross, dot, hash, len, mix, mixv, mul, noise, step, sub, unit, RAD, V3,
};
use super::scalp::inside;
use super::scene::{Scene, Sheet};
use super::skull::{outside, Skull};
use std::f64::consts::{PI, TAU};

/// The height the front of a cut is cut to over the brow, if it is cut to a line there.
fn fringe(cut: &Hairdo) -> Option<f64> {
    (cut.front == Front::Fringe).then_some(cut.brow)
}

/// How many points a way of a cut has: more where it is long or waved.
fn steps(cut: &Hairdo) -> usize {
    let plain = if cut.long() > 0.8 { 10 } else { 6 };
    plain.max((cut.turns * 5.0).round() as usize + 1).min(20)
}

/// The way along the head a cut is combed, at a place whose outward direction is `u`.
fn run_at(cut: &Hairdo, u: V3) -> V3 {
    let way = match cut.run {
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
    cut: &Hairdo,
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
        if inside(cut, d, lat) < 0.0 || cover.is_some_and(|f| lat > f(d) + 3.0 || d < 52.0) {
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
fn lock_way(skull: &Skull, cut: &Hairdo, covered: bool, own: &Own, root: V3) -> (Vec<V3>, Vec<V3>) {
    let draw = own.draw;
    let steps = steps(cut);
    // a wave turns by so much from one point of the way to the next
    let turn = cut.turns * TAU / (steps - 1) as f64;
    let long = cut.long() / (steps - 1) as f64 * (0.78 + 0.4 * draw(0.0));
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
        if cut.wave > 0.0 && step_at > 0 {
            let (r, f) = (cut.wave, turn);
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
        let mut v = mixv(run_at(cut, u), [0.0, -1.0, 0.0], hang);
        v = add(
            v,
            [
                (draw(100.0 + k) - 0.5) * cut.messy,
                (draw(200.0 + k) - 0.5) * cut.messy * 0.6,
                (draw(300.0 + k) - 0.5) * cut.messy,
            ],
        );
        let brow = fringe(cut).unwrap_or(0.2);
        // what hangs long is held further from the face
        let (wide, back) = if cut.fall >= 1.0 {
            (0.42, 0.8)
        } else {
            (0.36, 0.5)
        };
        if p[2] > 0.08 && p[1] < brow + 0.06 && p[0].abs() < wide {
            if fringe(cut).is_some() {
                break;
            }
            v[0] += if p[0] >= 0.0 { 1.6 } else { -1.6 };
            v[2] -= back;
        }
        // a short cut without a fringe is trimmed round the ear: no lock goes on over it
        let ear =
            fringe(cut).is_none() && p[0].abs() > 0.28 && p[1] < 0.08 && (p[2] + 0.035).abs() < 0.1;
        if cut.hem.is_some_and(|stop| p[1] < stop || ear) {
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
pub(super) fn sheets(scene: &mut Scene, b: &Build, cut: &Hairdo, hat: &Covered) {
    let covered = hat.cover.is_some();
    let lift = ((0.03 + 0.85 * cut.lift) * if covered { 0.4 } else { 0.8 } - 0.016).max(0.0);
    let rows = if cut.long() > 0.8 { 14 } else { 7 };
    // a cut with a line ends even, another in points
    let jag = if cut.ends != Ends::Points {
        0.05
    } else {
        0.14 + 0.4 * cut.messy.min(0.6)
    };
    // what is cut to a line lies down on the head on its way there
    let lined = Hairdo {
        fall: cut.fall.max(0.3),
        ..*cut
    };
    let cut = if cut.ends != Ends::Points {
        &lined
    } else {
        cut
    };
    // long hair lies in layers: what is rooted low on the head hangs lowest
    let tops: &[f64] = if cut.long() > 1.2 {
        &[62.0, 14.0, -18.0]
    } else if cut.long() > 0.55 {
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
    cut: &Hairdo,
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
            inside(cut, d, *lat) > 3.0 && hat.cover.map_or(true, |f| *lat < f(d) - 3.0)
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
        let back = cut.fall >= 1.0 && fringe(cut).is_none();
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

/// A few clumps over the sheets of an unruly cut.
pub(super) fn clumps(scene: &mut Scene, b: &Build, cut: &Hairdo, hat: &Covered) {
    let person = b.who.person;
    let bound = person.bandage && !hats::colored(person.hat);
    let head = b.k.f.head;
    let h = b.k.m.h;
    // a calm cut has no clump of its own: one alone would be a stray lock
    let wanted = clamp((cut.messy - 0.1) * 40.0, 0.0, 16.0);
    let wanted = if wanted < 2.0 { 0.0 } else { wanted };
    let wide = cut.lock * (23.0 / wanted.max(8.0)).sqrt();
    let calm = Hairdo {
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
}
