//! The hair that leaves the head: ways over it from their roots, sheets through ways that lie side by side, and a few
//! clumps over them where the hair is unruly.
use super::build::Build;
use super::cap::depth;
use super::clump::{clump, Shape, BUNDLE, COIL, CURL, LONG, PLAIN, ROPE, SPAN};
use super::hair::{free, table, tied, Hairline};
use super::hairdo::{Ends, Front, Hairdo, Run, Shave, Tie};
use super::hats::{self, Covered};
use super::lying::Fall;
use super::math::{
    add, app, clamp, cross, dot, hash, len, mix, mixv, mul, noise, step, sub, unit, RAD, V3,
};
use super::scalp::{inside, low};
use super::scene::{Scene, Sheet};
use super::skull::{outside, Skull};
use std::f64::consts::{PI, TAU};

/// The height the front of a cut is cut to over the brow, if it is cut to a line there.
fn fringe(cut: &Hairdo) -> Option<f64> {
    (cut.front == Front::Fringe).then_some(cut.brow)
}

/// Hair at least this long, in head heights, takes the light twice on its fall.
const LIT_TWICE: f64 = 0.8;
/// Hair shorter than this leaves no way of its own: the mass on the skull shows it.
const SHORT: f64 = 0.12;

/// Whether a wavy cut falls in corkscrews instead of waves: deep and often turned.
fn ringlets(cut: &Hairdo) -> bool {
    cut.wave >= 0.035 && cut.turns >= 2.5
}

/// How many points a way of a cut has: more where it is long or waved.
fn steps(cut: &Hairdo) -> usize {
    let plain = if cut.long() > 0.8 { 10 } else { 7 };
    plain.max((cut.turns * 6.0).round() as usize + 1).min(24)
}

/// The height hair of a length is cut to when it is cut to a line; far down, so never met, for short hair.
fn line_height(long: f64) -> f64 {
    mix(-3.0, 0.42 - 0.85 * long, step(0.35, 0.55, long))
}

/// The hair of a cut that sheets and clumps are laid for: thinner the further it stands on end, and none where the
/// mass on the head is all of it: from half way up, on a tuft, on a short strip and on a short head of curls.
fn leaving(cut: &Hairdo) -> Option<Hairdo> {
    /// The length of hair that a plait round the head takes up.
    const WOUND: f64 = 0.5;
    // curls that are short stay on the head: what would leave it would stand off as flaps
    let curled = step(0.15, 0.5, cut.curl) * (1.0 - step(0.55, 1.1, cut.long()));
    let lies = (1.0 - 2.0 * clamp(cut.stand, 0.0, 0.5)) * (1.0 - curled);
    // what is tied runs to its tie on the mass; a half tail, a half knot and plaits at the temples leave hair to
    // hang, and a plait round the head leaves what it does not take up
    let wound = if cut.tie == Tie::Crown { WOUND } else { 0.0 };
    let gathered = !matches!(
        cut.tie,
        Tie::None | Tie::TemplePlaits | Tie::HalfTail | Tie::HalfBun | Tie::Crown
    );
    let none = gathered
        || (cut.tie == Tie::Crown && cut.long() <= wound)
        || match cut.shave {
            Shave::Tuft => true,
            Shave::Strip => cut.long() < 0.5,
            _ => false,
        };
    (lies > 0.0 && !none).then_some(Hairdo {
        top: (cut.top - wound).max(0.0) * lies,
        sides: (cut.sides - wound).max(0.0) * lies,
        back: (cut.back - wound).max(0.0) * lies,
        lift: cut.lift * lies,
        ..*cut
    })
}

/// Lays a place beside or behind the head on the surface of the mass: no nearer to the head than the mass is there,
/// and under the rim of the mass no nearer to its middle than the rim is, so that the hair covers it in one sweep.
/// `over`: how far above that surface.
fn on_mass(skull: &Skull, cut: &Hairdo, cover: Option<Hairline>, p: V3, over: f64) -> V3 {
    let d = p[0].atan2(p[2]).abs() / RAD;
    if cut.gone > 0.0 && p[1] > 0.2 && p[2] < 0.12 {
        let full = Hairdo { gone: 0.0, ..*cut };
        let lon = p[0].atan2(p[2]) / RAD;
        let lat = clamp(2.0 * p[1], -1.0, 1.0).asin() / RAD;
        let deep = depth(&full, cover, lon, lat).max(0.0);
        let mass = [0.0, 0.1, -0.032];
        let on = skull.on(lon, lat);
        let surface: V3 = std::array::from_fn(|i| mass[i] + (on[i] - mass[i]) * (1.0 + deep));
        let (reach, have) = (len(sub(surface, mass)) + over, len(sub(p, mass)));
        // combed over, it lies on that height: not under it and not standing off
        if have > 1e-6 && (have < reach || cut.run != Run::Down) {
            let w = if have < reach {
                1.0
            } else {
                step(0.2, 0.3, p[1])
            };
            return add(mass, mul(sub(p, mass), mix(1.0, reach / have, w)));
        }
        return p;
    }
    let w = step(50.0, 75.0, d) * (1.0 - step(0.46, 0.5, p[1]));
    if w <= 0.0 {
        return p;
    }
    let lon = p[0].atan2(p[2]) / RAD;
    let lat = clamp(2.0 * p[1], -1.0, 1.0).asin() / RAD;
    if cut.shave != Shave::None && lat < low(cut, d) {
        return p;
    }
    // (over a fade the mass has its depth only where the fade ends)
    let mut at = lat.max(low(cut, d) + cut.fade.max(8.0));
    // long hair falls from where the head is widest instead of curving in to the neck under the mass
    at = mix(at, at.max(6.0), step(0.5, 0.9, cut.long()));
    let deep = depth(cut, cover, lon, at).max(0.0);
    let on = skull.on(lon, at);
    // over the rim the way out is from the middle of the mass, under it the way out from the neck
    let middle = [0.0, if at > lat { p[1] } else { 0.1 }, -0.032];
    let mass = [0.0, 0.1, -0.032];
    let surface: V3 = std::array::from_fn(|i| mass[i] + (on[i] - mass[i]) * (1.0 + deep));
    let flat = if at > lat {
        [surface[0], p[1], surface[2]]
    } else {
        surface
    };
    let (reach, have) = (len(sub(flat, middle)) + over, len(sub(p, middle)));
    if have >= reach || have < 1e-6 {
        return p;
    }
    add(middle, mul(sub(p, middle), mix(1.0, reach / have, w)))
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

/// How long a way is along its points.
fn arc(pts: &[V3]) -> f64 {
    pts.windows(2).map(|w| len(sub(w[1], w[0]))).sum()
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
        // low on the nape a clump would stand off as a flap
        if lat < -5.0 || d < 85.0 || inside(cut, d, lat) < 0.0 || cover.is_some_and(|_| d < 52.0) {
            continue;
        }
        made += 1.0;
        let own = Own {
            draw: &|n| hash(k * 1.618 + n * 0.731),
            lift: None,
            long: cut.length(d, lat) * (0.4 + 0.2 * hash(k * 1.618)),
            stop: cut.hem.unwrap_or(-9.0),
            top: lat > 40.0,
        };
        if own.long < SHORT {
            continue;
        }
        let root = mul(skull.on(lon, lat), 1.005);
        let (pts, outs) = lock_way(skull, cut, cover.is_some(), &own, root);
        if pts.len() > 2 && arc(&pts) >= 1.6 * SHORT {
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

/// What a way over the head has of its own: a number from 0 to 1 for each use, its lift, if not the cut's, how long
/// it is and the height it is cut at.
struct Own<'a> {
    draw: &'a dyn Fn(f64) -> f64,
    lift: Option<f64>,
    long: f64,
    stop: f64,
    /// Rooted on the top: over the sides and the back it goes no further than the hair there allows.
    top: bool,
}

/// The points of one way from its root, and the way outward at each.
fn lock_way(skull: &Skull, cut: &Hairdo, covered: bool, own: &Own, root: V3) -> (Vec<V3>, Vec<V3>) {
    let draw = own.draw;
    let steps = steps(cut);
    let long = own.long / (steps - 1) as f64;
    let lift = own
        .lift
        .unwrap_or(if covered { 0.25 } else { 1.0 } * cut.lift * (0.75 + 0.5 * draw(3.0)));
    let (mut pts, mut outs): (Vec<V3>, Vec<V3>) = (Vec::new(), Vec::new());
    let mut p = root;
    for step_at in 0..steps {
        let k = step_at as f64;
        let u = unit([p[0], p[1] - 0.02, p[2] + 0.03]);
        let t = k / (steps - 1) as f64;
        // the way ends exactly where it is cut
        if p[1] < own.stop {
            if let Some(&last) = pts.last() {
                let share = clamp((last[1] - own.stop) / (last[1] - p[1]).max(1e-6), 0.0, 1.0);
                pts.push(mixv(last, p, share));
                outs.push(unit(u));
            }
            break;
        }
        pts.push(p);
        // what hangs well below the head faces away from the neck, not down along itself
        let away = unit([p[0], (p[1] - 0.02).max(-0.12), p[2] + 0.03]);
        outs.push(unit(mixv(u, away, step(-0.95, -1.35, p[1]))));
        // long hair from the top lies over short sides only as far as the ridge of the head lets it
        if own.top && p[1] < 0.22 {
            let d = p[0].atan2(p[2]).abs() / RAD;
            let there = cut.length(d, 0.0);
            let allowed = there + 0.12 + 0.35 * (cut.top - there).max(0.0);
            if d > 50.0 && k * long > allowed {
                break;
            }
        }
        let fallen = if cut.fall > 0.0 {
            clamp(
                if p[1] < 0.12 { 0.75 } else { 0.0 } + t * 1.2 * cut.fall,
                0.0,
                1.0,
            )
        } else {
            clamp(t * 0.35, 0.0, 1.0)
        };
        // below the ears it hangs, however it was combed
        let mut hang = fallen.max(step(0.0, -0.3, p[1]));
        // where the ways would run together behind the head they turn down, one under the other
        hang = hang.max(step(-0.45, -0.8, u[2]));
        if cut.ends != Ends::Points && own.long > 0.6 && p[2] < 0.0 {
            hang = hang.max(0.85);
        }
        // what is rooted low behind the ears is not combed forward again
        if !own.top && p[2] < -0.05 {
            hang = hang.max(0.85);
        }
        // beside shaven skin long hair of the top falls over the edge, it does not stay on top like a lid
        if cut.shave != Shave::None && own.top {
            hang = hang.max(0.75 * step(0.35, 0.6, own.long) * step(0.0, 0.15, t));
        }
        let mut v = mixv(run_at(cut, u), [0.0, -1.0, 0.0], hang);
        if own.top && cut.gone > 0.0 && cut.run == Run::Side && p[1] > 0.25 {
            // it is laid across the bare top and back over the crown
            v[1] *= 0.3;
            v[2] -= 0.8 * step(0.0, 2.0, cut.gone);
        }
        v = add(
            v,
            [
                (draw(100.0 + k) - 0.5) * cut.messy.min(0.35),
                (draw(200.0 + k) - 0.5) * cut.messy.min(0.35) * 0.6,
                (draw(300.0 + k) - 0.5) * cut.messy.min(0.35),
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
        let ear = fringe(cut).is_none()
            && own.long < 0.5
            && p[0].abs() > 0.28
            && p[1] < 0.08
            && (p[2] + 0.035).abs() < 0.1;
        if ear {
            break;
        }
        let way = unit(v);
        let full = ((k + 1.0) / (steps as f64 * 0.45)).min(1.0);
        let off = 1.012 + lift * (full * PI / 2.0).sin();
        p = lying_on(
            skull,
            outside(skull, add(p, mul(way, long)), off),
            off + 0.03,
        );
    }
    (pts, outs)
}

/// A place over the ears drawn in to the head if it stands further off than `k` times its width there.
fn lying_on(skull: &Skull, p: V3, k: f64) -> V3 {
    let w = step(-0.02, 0.1, p[1]) * (1.0 - step(0.26, 0.36, p[1]));
    if w <= 0.0 {
        return p;
    }
    let lat = clamp(2.0 * p[1], -1.0, 1.0).asin() / RAD;
    let on = skull.on(p[0].atan2(p[2]) / RAD, lat);
    let e = k * on[0].hypot(on[2]) / p[0].hypot(p[2]).max(1e-6);
    if e < 1.0 {
        mixv(p, [p[0] * e, p[1], p[2] * e], w)
    } else {
        p
    }
}

/// Turns the end of a way as it is cut: under toward the neck, or out from it.
fn turn_end(skull: &Skull, ends: Ends, long: f64, pts: &mut [V3], outs: &[V3]) {
    let (under, out) = match ends {
        Ends::Under => (1.0, 0.0),
        Ends::Out => (0.0, 1.0),
        Ends::Line => (0.2, 0.0),
        Ends::Points => return,
    };
    let Some(&end) = pts.last() else { return };
    let much = step(0.25, 0.7, long);
    let reach = 0.1 + 0.16 * much;
    for (p, o) in pts.iter_mut().zip(outs) {
        let t = step(end[1] + reach, end[1], p[1]);
        if t <= 0.0 {
            continue;
        }
        // a belly over the turn, then in toward the neck
        let belly = under * 0.045 * (PI * t).sin() * much;
        let inward = under * 0.34 * t * t * much;
        let q = [
            p[0] * (1.0 - inward) + o[0] * belly,
            p[1] + under * 0.025 * t * t * t * much,
            -0.06 + (p[2] + 0.06) * (1.0 - inward) + o[2] * belly,
        ];
        let flick = out * 0.1 * t * t * much;
        let flat = unit([o[0], 0.0, o[2]]);
        let q = add(q, [flat[0] * flick, flick * 0.4, flat[2] * flick]);
        *p = outside(skull, q, 1.04);
    }
}

/// Untidy hair: locks leave the mass a little and unevenly, more toward their ends.
fn ruffle(messy: f64, draw: &dyn Fn(f64) -> f64, pts: &mut [V3], outs: &[V3]) {
    let much = 0.04 * clamp(messy - 0.3, 0.0, 1.0);
    if much <= 0.0 {
        return;
    }
    let n = pts.len();
    for (k, (p, o)) in pts.iter_mut().zip(outs).enumerate() {
        let t = k as f64 / (n - 1).max(1) as f64;
        // never toward the face
        let free = 1.0 - step(0.0, 0.2, p[2]);
        let out = (draw(400.0 + 0.45 * k as f64) - 0.35) * much * t * free;
        *p = add(*p, mul(*o, out));
    }
}

/// Lays soft or deep waves on a way: ridges at even heights, so that neighbours wave together.
fn wave_way(cut: &Hairdo, phase: f64, pts: &mut [V3], outs: &[V3]) {
    if cut.wave <= 0.0 || cut.turns <= 0.0 || ringlets(cut) {
        return;
    }
    let length = (cut.long() / cut.turns.max(0.4)).max(0.16);
    for (p, o) in pts.iter_mut().zip(outs) {
        let ramp = step(0.4, 0.1, p[1]);
        let at = TAU * (0.45 - p[1]) / length + phase;
        let round = unit(cross([0.0, 1.0, 0.0], *o));
        let out = (at.sin() + 0.5) * cut.wave * 0.85 * ramp;
        let aside = at.cos() * cut.wave * 0.9 * ramp;
        *p = add(*p, add(mul(*o, out), mul(round, aside)));
    }
}

/// The points and the ways outward of a head side mirrored for a parting on the other side.
fn mirrored(v: V3, side: f64) -> V3 {
    [if side < 0.0 { -v[0] } else { v[0] }, v[1], v[2]]
}

/// How many ways go round the head for the sheets of the hair.
const ROUND: usize = 48;

/// The fewest ways side by side that make a sheet.
const BROAD: usize = 4;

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
fn sheet(
    scene: &mut Scene,
    b: &Build,
    run: &[&Way],
    rows: usize,
    cut: &Hairdo,
    [parted, thick]: [f64; 2],
) {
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
                add(mul(outs[rows - 1], -thick * h), mul(up, 0.02 * h)),
            );
        }
        // toward its end the mass parts into locks: one way lies a little further out than the next
        let out = (noise(cols[c] * 0.31, 3.0) - 0.5) * parted * h * v;
        add(pts[r], mul(outs[r], out))
    });
    // the fold under the end does not shade the row over it
    let n = cols.len();
    for c in 0..n {
        let above = scene.vertices[start + (rows - 2) * n + c].slope;
        scene.vertices[start + (rows - 1) * n + c].slope = above;
    }
    dress(scene, cut, start, rows, &cols, |r, c| run[c].2[r]);
}

/// Turns the slopes of a sheet outward and lays the paint on it: across by where it lies round the head.
fn dress(
    scene: &mut Scene,
    cut: &Hairdo,
    start: usize,
    rows: usize,
    cols: &[f64],
    out: impl Fn(usize, usize) -> V3,
) {
    for (i, vertex) in scene.vertices[start..].iter_mut().enumerate() {
        let (r, c) = ((i / cols.len()).min(rows - 1), i % cols.len());
        // a sheet that does not go all round has no inside to tell its outside by
        if dot(vertex.slope.map(f64::from), out(r, c)) < 0.0 {
            vertex.slope = vertex.slope.map(|x| -x);
        }
        let (round, share) = (cols[c] * RAD * 0.36 / BUNDLE, r as f64 / (rows - 1) as f64);
        let on = if cut.curl > 0.5 {
            // curls are painted by place: round the head and down the hair, in bundles
            let kind = if cut.curl > 0.75 { COIL } else { CURL };
            let down = (share - 0.5) * cut.long() / BUNDLE;
            [round, kind + clamp(0.5 + down / SPAN, 0.0, 1.0)]
        } else if cut.long() > LIT_TWICE {
            [round, LONG + share]
        } else {
            [round, PLAIN + share]
        };
        vertex.on = on.map(|x| x as f32);
    }
}

/// The same ways as ropes: one strip for each rope of the paint, cut where two ropes meet, so that each ends by
/// itself, rounded and at a length of its own, and they part in their lower third.
fn ropes(scene: &mut Scene, b: &Build, run: &[&Way], rows: usize, cut: &Hairdo, thick: f64) {
    let h = b.k.m.h;
    let far = clamp(cut.ropes, 0.0, 1.0);
    // degrees round the head to a rope of the paint
    let period = ROPE * clamp(cut.lock, 0.02, 0.09) / 0.05 * BUNDLE / (0.36 * RAD);
    let step_round = 360.0 / ROUND as f64;
    let [from, to] = [run[0].0, run[0].0 + step_round * (run.len() - 1) as f64];
    // the place and the way outward at an angle round the head and a share of the way down
    let at = |turn: f64, share: f64| {
        let f = clamp((turn - from) / step_round, 0.0, (run.len() - 1) as f64);
        let i = (f as usize).min(run.len() - 2);
        let g = clamp(share, 0.0, 1.0) * (rows - 1) as f64;
        let r = (g as usize).min(rows - 2);
        let mix_at = |of: fn(&Way) -> &Vec<V3>| {
            let (a, c) = (of(run[i]), of(run[i + 1]));
            mixv(
                mixv(a[r], a[r + 1], g - r as f64),
                mixv(c[r], c[r + 1], g - r as f64),
                f - i as f64,
            )
        };
        (mix_at(|w| &w.1), unit(mix_at(|w| &w.2)))
    };
    // thin ropes are many: each is drawn with fewer places, or they would cost more than all the rest
    let (across, drawn): (&[f64], usize) = if period > 10.0 {
        (&[-1.0, -0.7, 0.0, 0.7, 1.0], rows)
    } else {
        (&[-0.85, 0.0, 0.85], rows.min(8))
    };
    // and the thinnest go two to a strip, cut where two ropes of the paint meet all the same
    let period = period * (5.5 / period).ceil().max(1.0);
    for k in (from / period).floor() as i64..=(to / period).floor() as i64 {
        let [lo, hi] = [
            (k as f64 * period).max(from),
            ((k + 1) as f64 * period).min(to),
        ];
        if hi - lo < 0.2 * period {
            continue;
        }
        let (middle, half) = (0.5 * (lo + hi), 0.5 * (hi - lo));
        let own = |n: f64| hash(k as f64 * 7.919 + n);
        let long = (arc(&(0..rows)
            .map(|r| at(middle, r as f64 / (rows - 1) as f64).0)
            .collect::<Vec<_>>())
            / h)
            .max(SHORT);
        // shorter by a few hundredths of a head height, one rope more than another
        let end = 1.0 - far * 0.1 * own(3.3) / long;
        // half the width of the rope, by which its end is rounded
        let wide = half * RAD * 0.36;
        let lasts: Vec<f64> = across
            .iter()
            .map(|x| end - far * 0.9 * wide * (1.0 - (1.0 - x * x).max(0.0).sqrt()) / long)
            .collect();
        // untidiness moves a rope as a whole
        let aside = (own(0.7) - 0.5) * far * (0.02 + 0.025 * cut.messy.min(1.5)) * h;
        let cols: Vec<f64> = across.iter().map(|x| middle + x * half).collect();
        let mut shares: Vec<f64> = (0..drawn).map(|r| r as f64 / (drawn - 1) as f64).collect();
        shares.push(1.0);
        let sheet = Sheet {
            rows_at: Some(shares),
            cols_at: Some(cols.clone()),
            a: [cols[0], cols[0] + 359.0],
            ..Sheet::new(0.0, 0.0)
        };
        let mut angles = vec![0.0; (drawn + 1) * cols.len()];
        let mut outs = vec![[0.0; 3]; (drawn + 1) * cols.len()];
        let start = scene.surf("hair", b.mats.mane, &sheet, |_, _, r, c| {
            let share = lasts[c] * r.min(drawn - 1) as f64 / (drawn - 1) as f64;
            let turn = middle + across[c] * half * (1.0 - far * 0.3 * step(0.6, 1.0, share));
            let (p, o) = at(turn, share);
            angles[r * across.len() + c] = turn;
            outs[r * across.len() + c] = o;
            let p = add(p, mul(o, aside * share));
            if r < drawn {
                return p;
            }
            let up = unit(sub(at(turn, share - 0.1).0, p));
            add(p, add(mul(o, -thick.min(0.03) * h), mul(up, 0.02 * h)))
        });
        let n = cols.len();
        for c in 0..n {
            let above = scene.vertices[start + (drawn - 2) * n + c].slope;
            scene.vertices[start + (drawn - 1) * n + c].slope = above;
        }
        dress(scene, cut, start, drawn, &cols, |r, c| outs[r * n + c]);
        // the paint lies by where each place is, not by its column
        for (vertex, turn) in scene.vertices[start..].iter_mut().zip(&angles) {
            vertex.on[0] = (turn * RAD * 0.36 / BUNDLE) as f32;
        }
    }
}

/// One ring of ways round the head.
#[derive(Clone, Copy)]
struct Ring {
    /// Its ways are rooted no higher than this latitude, and no nearer to the front than `front` degrees.
    top: f64,
    front: f64,
    layer: f64,
    lift: f64,
    jag: f64,
    /// No way is longer than this.
    most: f64,
    /// Whether no other ring shows under its end: the outline of the cut, which alone is turned under or out.
    outline: bool,
}

/// The hair of a cut as sheets: ways side by side round the head, each just under the mass on the skull where it lies
/// on the head, and a sheet through every run of neighbours whose ends stay together.
pub(super) fn sheets(scene: &mut Scene, b: &Build, cut: &Hairdo, hat: &Covered) {
    let Some(cut) = &leaving(cut) else { return };
    let covered = hat.cover.is_some();
    // what is cut to a line lies down on the head on its way there
    let lined = cut.ends != Ends::Points;
    let lift = ((0.03 + 0.85 * cut.lift) * if covered { 0.4 } else { 0.8 } - 0.016).max(0.0)
        * if lined { 0.6 } else { 1.0 };
    // a cut with a line ends even, another in a few shallow points
    let jag = if lined {
        0.0
    } else {
        0.07 + 0.08 * cut.messy.min(1.0)
    };
    // hair in layers that turns outward does so lock by lock: one rim turned out all round stands off as a brim
    let around = cut.sides.max(cut.back);
    let brim = cut.ends == Ends::Out && cut.top < 0.6 * around;
    // nor is what is left round a bald top cut to a line: it would hang as a slab with square corners
    let brim = brim || cut.gone >= 4.5;
    let lined = lined && !brim;
    let jag = if brim { 0.11 } else { jag };
    let worn = Hairdo {
        ends: if brim { Ends::Points } else { cut.ends },
        hem: if brim { None } else { cut.hem },
        fall: if lined { cut.fall.max(0.3) } else { cut.fall },
        ..*cut
    };
    let cut = &worn;
    // hair lies in layers: what is rooted low on the head hangs lowest
    let mut rings = vec![(62.0, 0.0)];
    if cut.long() > 0.55 || around > cut.top + 0.08 {
        rings.push((20.0, 62.0));
    }
    if around > 1.2 {
        rings.push((-18.0, 100.0));
    }
    // hair of one length cut to a line is one sheet from the top: under layers would show their own ends
    if lined && cut.top >= 0.9 * around && around <= 1.2 {
        rings.truncate(1);
    }
    // round a bald top the hair is a wreath: one curtain from temple to temple
    if cut.gone >= 4.5 {
        rings = vec![(20.0, 92.0)];
    }
    // under a half tail or a half knot only what is rooted below it hangs
    if matches!(cut.tie, Tie::HalfTail | Tie::HalfBun) {
        let under = cut.tie_at.max(10.0) - 6.0;
        rings = vec![(under, 55.0)];
    }
    // short round the head and turned under, or combed across a bare crown: the mass alone is the cut, and sheets
    // on it would only open slits
    let combed = cut.gone >= 2.0 && cut.gone < 4.5 && cut.run != Run::Down;
    // nor may a sheet hang over a fade: what is left above it is the mass's
    // under a plait round the head the hair hangs in one layer: a second would end in a ledge behind
    if cut.tie == Tie::Crown {
        rings.truncate(1);
    }
    let short_untidy = cut.long() <= 0.45 && cut.messy >= 1.0;
    if around <= 0.45 && (cut.ends == Ends::Under || combed || cut.fade > 0.0) || short_untidy {
        rings.clear();
    }
    let coiled = ringlets(cut) && !hat.hidden;
    // behind ringlets hangs a plain sheet of the same hair, so that nothing shows through between them
    if coiled {
        rings.truncate(2);
    }
    let rows = match () {
        _ if coiled => 9,
        _ if cut.wave > 0.0 && cut.turns > 0.0 => 15,
        _ if cut.long() > 0.8 => 14,
        _ if cut.lift > 0.25 => 10,
        _ => 7,
    };
    // where the top is shorter than what hangs, the upper layers end on the lower ones
    let layered = step(0.9, 0.6, cut.top / around.max(SHORT));
    let many = rings.len();
    for (layer, (top, front)) in rings.into_iter().enumerate() {
        let lowest = layer + 1 == many;
        let outline = many == 1 || if layered > 0.5 { lowest } else { layer == 0 };
        let ring = Ring {
            outline,
            top,
            front,
            layer: layer as f64,
            lift: lift * (1.0 - 0.2 * layer as f64),
            jag,
            most: if coiled { 0.8 * cut.long() } else { 9.0 },
        };
        lay(scene, b, cut, hat, ring, rows, layered);
    }
    if coiled {
        coils(scene, b, cut, hat);
    }
    across(scene, b, cut, hat);
}

/// The hat a loose lock comes out from under: one that leaves the hair free below its edge.
fn edge_of(hat: &Covered) -> Option<Hairline> {
    hat.cover.filter(|_| !hat.hidden)
}

/// What is seen of a way rooted under a hat: it begins just inside the hat's edge, lies flat where it comes out and
/// only then hangs as it would. Nothing comes out before the ear, and of what ends under the hat nothing is left.
fn from_under(
    skull: &Skull,
    low: Hairline,
    tails: bool,
    pts: &[V3],
    outs: &[V3],
) -> Option<(Vec<V3>, Vec<V3>)> {
    let round = |p: V3| p[0].atan2(p[2]) / RAD;
    let up = |p: V3| clamp(p[1] / len(p).max(1e-6), -1.0, 1.0).asin() / RAD;
    // how far a place lies over the edge of the hat
    let over = |p: V3| up(p) - (low(round(p).abs()) + 4.0);
    let k = pts.iter().position(|p| over(*p) < 0.0)?;
    let (mut way, mut out) = (pts[k..].to_vec(), outs[k..].to_vec());
    if k > 0 {
        let (a, c) = (over(pts[k - 1]), over(pts[k]));
        let t = clamp(a / (a - c).max(1e-6), 0.0, 1.0);
        way.insert(0, mixv(pts[k - 1], pts[k], t));
        out.insert(0, unit(mixv(outs[k - 1], outs[k], t)));
    }
    if way.len() < 2 || round(way[0]).abs() < 72.0 {
        return None;
    }
    let mut gone = 0.0;
    let mut before = way[0];
    for p in &mut way {
        gone += len(sub(*p, before));
        before = *p;
        let loose = step(0.04, 0.3, gone);
        if loose < 1.0 && p[1] > -0.4 {
            let flat = mul(skull.on(round(*p), up(*p)), 1.02);
            *p = mixv(flat, *p, loose);
        }
    }
    // the cloth and the metal stand a tenth of the head off the skull: by their edge the hair keeps inside that
    for p in &mut way {
        let below = (low(round(*p).abs()) - up(*p)).max(0.0);
        if p[1] > -0.45 && below < 25.0 {
            let most = len(skull.on(round(*p), up(*p))) * (1.04 + 0.012 * below);
            if len(*p) > most {
                *p = mul(*p, most / len(*p));
            }
        }
    }
    // the tails of a knot at the back hang over the hair
    for p in &mut way {
        if tails && p[0].abs() < 0.24 && p[1] < 0.05 && p[1] > -0.62 {
            p[2] = p[2].max(-0.51);
        }
    }
    Some((way, out))
}

/// The latitude a way is rooted at: as high as hair grows there, no higher than `top`.
fn rooted_at(cut: &Hairdo, hat: &Covered, d: f64, top: f64) -> Option<f64> {
    (0..14)
        .map(|k| top - 6.0 * f64::from(k))
        .find(|lat| inside(cut, d, *lat) > 3.0 && hat.cover.map_or(true, |f| *lat < f(d) - 3.0))
}

/// A way on the head moved into the scene: behind the cheeks if it hangs long, held by a bandage, laid on the body.
fn onto_body(b: &Build, cut: &Hairdo, pts: &[V3], outs: &[V3], gap: f64) -> [Vec<V3>; 2] {
    // all of it goes behind the shoulders: the few ways that fell before them left the rest and hung like strings
    // but what is left round a bald top falls straight where it grows, or it would gather into one tail
    let part = if cut.gone >= 4.5 { 0.0 } else { 1.0 };
    let person = b.who.person;
    let bound = person.bandage && !hats::colored(person.hat);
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
    let outs: Vec<V3> = outs.iter().map(|u| app(&b.k.f.head, *u)).collect();
    b.lying.hang(&pts, &outs, Fall { gap, part })
}

/// One ring of the sheets of a cut.
fn lay(
    scene: &mut Scene,
    b: &Build,
    cut: &Hairdo,
    hat: &Covered,
    ring: Ring,
    rows: usize,
    layered: f64,
) {
    let (skull, h) = (&b.skull, b.k.m.h);
    let covered = hat.cover.is_some();
    let tails = b.who.person.hat == super::person::Hat::Kerchief;
    let lined = cut.ends != Ends::Points;
    let mut ways: Vec<Option<Way>> = Vec::new();
    for j in 0..ROUND {
        // a parting on the right is the mirror image of one on the left
        let turn = 360.0 * (j as f64 + 0.5) / ROUND as f64;
        let lon = if turn > 180.0 { turn - 360.0 } else { turn };
        let d = lon.abs();
        // under a hat nothing is rooted over the brow, and a lower layer is rooted behind the ear
        let bare = Covered::default();
        let grows = if edge_of(hat).is_some() { &bare } else { hat };
        let lat = rooted_at(cut, grows, d, ring.top)
            .filter(|_| !(covered && d < 52.0) && d >= ring.front);
        let Some(lat) = lat else {
            ways.push(None);
            continue;
        };
        let top = ring.layer == 0.0;
        let mut long = cut.length(d, lat);
        // a layer that lies on another
        let over_another = !ring.outline && layered > 0.5;
        if !top {
            // hair of one length ends together: what is rooted lower is so much shorter
            let same = step(0.55, 0.95, cut.top / cut.length(d, 0.0).max(SHORT));
            long = (long - (62.0 - lat) * 0.0046 * same).max(0.0);
        }
        if top && cut.gone > 0.0 && cut.run != Run::Down {
            long *= 1.0 + 0.7 * step(0.0, 3.0, cut.gone);
        }
        if cut.gone >= 4.5 {
            long *= mix(0.75, 1.0, step(95.0, 150.0, d));
        }
        // a very short top beside long hair is left to the mass: its sheet would end in a crack
        let least = if top && cut.long() > 2.5 * cut.top {
            1.7 * SHORT
        } else {
            SHORT
        };
        if long < if top { least } else { 1.7 * SHORT } {
            ways.push(None);
            continue;
        }
        // what differs from way to way changes slowly round the head: neighbours go together
        let (x, z) = ((lon * RAD).cos() * 2.2, (lon * RAD).sin() * 2.2);
        let draw = |n: f64| noise(x + n * 7.3 + ring.layer * 31.0, z + n * 0.37);
        // an upper layer of layered hair is cut shorter than what hangs under it
        let mut zone = cut.length(d, 0.0);
        if over_another {
            zone = mix(zone, long, 0.6);
        }
        let mut stop = cut.hem.unwrap_or(-9.0);
        let reach = if lined {
            // an under layer ends above the outer one, out of sight
            stop = stop.max(line_height(zone)) + 0.11 * ring.layer;
            // long enough to get to the line
            long.max(zone * 0.6) * (1.0 + 0.6 * step(0.35, 0.55, zone))
        } else {
            long * mix(0.93 + 0.14 * draw(0.0), 1.0, cut.ropes)
        };
        let own = Own {
            draw: &draw,
            lift: Some(ring.lift),
            long: reach.min(ring.most),
            stop,
            top,
        };
        let root = mul(skull.on(lon, lat), 1.005);
        let (mut pts, mut outs) = lock_way(skull, cut, covered, &own, root);
        if pts.len() < 2 || arc(&pts) < SHORT {
            ways.push(None);
            continue;
        }
        for (k, p) in pts.iter_mut().enumerate() {
            // it leaves the head on the surface of the mass and rises over it
            // a thick mass is round: the flat faces of a sheet must clear it
            let clear = 0.018 + 0.07 * (cut.lift - 0.2).max(0.0);
            let over = mix(0.0, clear, step(0.0, 3.0, k as f64));
            // all is laid for a parting on one side and mirrored at the end, the mass too
            let unturned = Hairdo {
                side: cut.side.abs(),
                ..*cut
            };
            *p = on_mass(skull, &unturned, hat.cover, *p, over);
        }
        if ring.outline {
            turn_end(skull, cut.ends, zone, &mut pts, &outs);
        }
        ruffle(cut.messy * (1.0 - cut.ropes), &draw, &mut pts, &outs);
        // a curtain round a bald top lies in to the neck, and is shorter toward the ears
        if cut.gone >= 4.5 {
            for p in &mut pts {
                let near = 1.0 - 0.14 * step(-0.1, -0.7, p[1]);
                *p = [p[0] * near, p[1], -0.06 + (p[2] + 0.06) * near];
            }
        }
        // all layers wave in one phase, or they would cross
        wave_way(cut, 1.4 * noise(x + 51.0, z), &mut pts, &outs);
        if let Some(low) = edge_of(hat) {
            match from_under(skull, low, tails, &pts, &outs) {
                Some((way, out)) if arc(&way) >= SHORT => (pts, outs) = (way, out),
                _ => {
                    ways.push(None);
                    continue;
                }
            }
        }
        let pts: Vec<V3> = pts.iter().map(|p| mirrored(*p, cut.side)).collect();
        let outs: Vec<V3> = outs.iter().map(|p| mirrored(*p, cut.side)).collect();
        // the outer layer lies a little clearer of the body: its flat faces would let a shoulder through
        // (what comes out from under a hat begins low and has less way to get clear of the shoulders)
        let more = if edge_of(hat).is_some() { 0.012 } else { 0.0 };
        let gap = more + if top { 0.022 } else { 0.014 };
        let [mut way, outs] = onto_body(b, cut, &pts, &outs, gap);
        // a lower layer lies under the one above it, so that they do not cut through each other in teeth
        for (p, o) in way.iter_mut().zip(&outs) {
            // but never into the clothes: in a run the back comes up to meet it
            *p = b.lying.press(
                sub(
                    *p,
                    mul(
                        *o,
                        (if layered > 0.5 { 0.013 } else { 0.024 }) * h * ring.layer,
                    ),
                ),
                0.014 + more,
            );
        }
        // the points are of unequal widths and depths: they follow a noise round the head, not every other way
        let short = step(0.3, 0.7, noise(x * 1.9 + ring.layer * 5.0, z * 1.9));
        let end = even(&way, &outs, 2, 1.0).0[1];
        let broken = if over_another {
            // every lock of three ways ends at a height of its own, or the layers read as tiles
            const LOCKS: [f64; 8] = [0.0, 0.75, 0.3, 1.0, 0.5, 0.9, 0.15, 0.6];
            let own = LOCKS[(j / 3 + 3 * ring.layer as usize) % 8];
            0.03 + 0.2 * own + 0.07 * step(0.32, 0.68, noise(x * 2.4 + 11.0, z * 2.4))
        } else if cut.gone >= 4.5 {
            0.04 + 0.2 * hash((j / 3) as f64 * 1.37)
        } else {
            ring.jag * short
        };
        let mut broken = broken * (1.0 - cut.ropes);
        // untidy hair that slides out over a shoulder would stick out there as a tip: it ends before that
        if cut.messy > 1.0 && !top {
            let o = b.at(0.0, 0.0, 0.0);
            let off = |p: &V3, axis: usize| dot(sub(*p, o), b.k.f.head[axis]) / h;
            if let Some(k) = way
                .iter()
                .position(|p| off(p, 1) < -0.42 && off(p, 0).abs() > 0.4)
            {
                let share = arc(&way[..=k]) / arc(&way).max(1e-6);
                broken = broken.max(1.0 - share);
            }
        }
        let (pts, outs) = even(&way, &outs, rows, 1.0 - broken);
        ways.push(Some((turn, pts, outs, end)));
    }
    let n = ways.len();
    let joined: Vec<bool> = (0..n)
        .map(|j| match (&ways[j], &ways[(j + 1) % n]) {
            (Some(a), Some(c)) => {
                let (end, root) = (len(sub(a.3, c.3)), len(sub(a.1[0], c.1[0])));
                end < (root * 6.0).max(0.36 * h)
            }
            _ => false,
        })
        .collect();
    let whole = joined.iter().all(|x| *x);
    let from = joined.iter().position(|x| !x).map_or(0, |j| j + 1);
    let mut run: Vec<&Way> = Vec::new();
    let count = n + usize::from(whole);
    let parted = if lined { 0.012 } else { 0.035 };
    for s in 0..count {
        let j = (from + s) % n;
        if let Some(way) = &ways[j] {
            run.push(way);
        }
        if s + 1 == count || !joined[j] {
            // fewer ways than these would hang as a lone narrow lock
            if run.len() >= BROAD {
                // an end that lies on a layer goes down into it: no shade and no gap shows under it
                let thick = if !ring.outline && layered > 0.5 {
                    0.022
                } else {
                    0.055
                };
                if cut.ropes > 0.0 {
                    ropes(scene, b, &run, rows, cut, thick);
                } else {
                    sheet(scene, b, &run, rows, cut, [parted, thick]);
                }
            }
            run.clear();
        }
    }
}

/// Where the columns of ringlets hang, in degrees round the head from the front, to both sides.
const COILS: [f64; 4] = [78.0, 108.0, 137.0, 166.0];

/// Ringlets: a few thick twisted columns that hang from under the smooth top, side by side.
fn coils(scene: &mut Scene, b: &Build, cut: &Hairdo, hat: &Covered) {
    let (skull, h) = (&b.skull, b.k.m.h);
    let hung = Hairdo {
        fall: cut.fall.max(0.8),
        messy: cut.messy * 0.3,
        wave: 0.0,
        turns: 0.0,
        ..*cut
    };
    let tails = b.who.person.hat == super::person::Hat::Kerchief;
    // half the width of a column; its screw is never wider than that, so it reads as one twisted body
    let wide = 0.05 + 0.5 * cut.lock;
    let radius = (0.6 * cut.wave).min(0.5 * wide);
    for (n, d) in COILS.iter().enumerate() {
        for s in [-1.0, 1.0] {
            let lon = s * d;
            // every other one is rooted higher, so that they overlap like a second layer
            let top = if n % 2 == 0 { 30.0 } else { 12.0 };
            let Some(lat) = rooted_at(cut, &Covered::default(), *d, top) else {
                continue;
            };
            let k = n as f64 * 3.0 + s;
            let long = cut.length(*d, lat.min(20.0)) * (0.68 + 0.24 * hash(k * 1.7));
            if long < 2.0 * SHORT {
                continue;
            }
            let own = Own {
                draw: &|i| hash(k * 0.91 + i * 0.617),
                lift: Some(0.08),
                long,
                stop: cut.hem.unwrap_or(-9.0),
                top: false,
            };
            let root = mul(skull.on(lon, lat), 1.005);
            let (pts, outs) = lock_way(skull, &hung, false, &own, root);
            let (pts, outs) = match edge_of(hat) {
                Some(low) => match from_under(skull, low, tails, &pts, &outs) {
                    Some(way) => way,
                    None => continue,
                },
                None => (pts, outs),
            };
            if pts.len() < 3 {
                continue;
            }
            // the middle of the screw hangs as any lock does; the screw is wound round it where it hangs
            let pts: Vec<V3> = pts.iter().map(|p| mirrored(*p, cut.side)).collect();
            let outs: Vec<V3> = outs.iter().map(|p| mirrored(*p, cut.side)).collect();
            let [pts, outs] = onto_body(b, &hung, &pts, &outs, 0.02);
            let rows = ((cut.turns * 6.0).round() as usize).clamp(14, 20);
            // the upper third lies smooth in the sheet behind: the column begins under it
            let (fine, fine_outs) = even(&pts, &outs, 3 * rows, 1.0);
            let from = rows - 1;
            let (axis, axis_outs) = even(&fine[from..], &fine_outs[from..], rows, 1.0);
            let turns = cut.turns.min(rows as f64 / 5.0);
            // to one side of the head the screws turn one way, to the other the other
            let hand = s * cut.side.signum();
            let (mut way, mut out) = (Vec::new(), Vec::new());
            for r in 0..rows {
                let t = r as f64 / (rows - 1) as f64;
                let along = unit(sub(axis[(r + 1).min(rows - 1)], axis[r.saturating_sub(1)]));
                let u = axis_outs[r];
                let aside = unit(cross(along, u));
                let open = step(0.0, 0.2, t);
                let at = hand * (TAU * turns * t + TAU * hash(k * 2.3));
                let spoke = add(mul(u, at.cos()), mul(aside, at.sin()));
                let c = add(axis[r], mul(u, (radius + 0.008) * h));
                way.push(b.lying.press(add(c, mul(spoke, radius * h * open)), 0.012));
                out.push(unit(add(spoke, mul(u, 0.6))));
            }
            let shape = Shape {
                wide: wide * h,
                head: h,
                thick: 0.7,
                blunt: 0.8,
                merged: 0.45,
                id: 300.0 + (n * 2) as f64 + (s + 1.0) * 0.5,
                kind: PLAIN,
            };
            let start = scene.vertices.len();
            clump(scene, "hair", b.mats.mane, &way, &out, shape);
            // the strands wind round the column as it twists
            let wind = (hand * turns * 2.0 * wide / BUNDLE) as f32;
            for vertex in &mut scene.vertices[start..] {
                vertex.on[0] += (vertex.on[1] - PLAIN as f32) * wind;
            }
        }
    }
}

/// The locks laid across a bare crown: flat on the height the hair had, from the side they grow on over the top.
fn across(scene: &mut Scene, b: &Build, cut: &Hairdo, hat: &Covered) {
    let much = step(2.0, 3.0, cut.gone) * (1.0 - step(4.0, 4.5, cut.gone));
    let long = cut.top;
    if hat.cover.is_some() || cut.run == Run::Down || much <= 0.0 || long < 0.35 {
        return;
    }
    let (skull, head, h) = (&b.skull, b.k.f.head, b.k.m.h);
    let full = Hairdo {
        gone: 0.0,
        side: cut.side.abs(),
        ..*cut
    };
    // longitude and latitude of where each lock passes
    let ways: [[[f64; 2]; 5]; 2] = if cut.run == Run::Side {
        [
            [
                [105.0, 36.0],
                [115.0, 56.0],
                [180.0, 66.0],
                [-125.0, 55.0],
                [-110.0, 38.0],
            ],
            [
                [130.0, 34.0],
                [145.0, 48.0],
                [180.0, 52.0],
                [-148.0, 46.0],
                [-130.0, 34.0],
            ],
        ]
    } else {
        [
            [
                [24.0, 66.0],
                [60.0, 76.0],
                [150.0, 72.0],
                [176.0, 54.0],
                [180.0, 34.0],
            ],
            [
                [-24.0, 66.0],
                [-60.0, 76.0],
                [-150.0, 72.0],
                [-176.0, 54.0],
                [-180.0, 34.0],
            ],
        ]
    };
    for (n, way) in ways.iter().enumerate() {
        let way: Vec<V3> = way
            .iter()
            .map(|[lon, lat]| {
                let on = skull.on(*lon, *lat);
                let k = 1.0 + depth(&full, hat.cover, *lon, *lat).max(0.0) * 0.93;
                let p = [
                    on[0] * k,
                    0.1 + (on[1] - 0.1) * k,
                    (on[2] + 0.032) * k - 0.032,
                ];
                mirrored(p, cut.side)
            })
            .collect();
        let pts: Vec<V3> = super::cloth::smooth_path(&way, 11);
        let outs: Vec<V3> = pts
            .iter()
            .map(|p| app(&head, unit([p[0], p[1] - 0.1, p[2] + 0.032])))
            .collect();
        let pts: Vec<V3> = pts.iter().map(|p| free(b, *p)).collect();
        let shape = Shape {
            wide: 0.085 * much * h,
            head: h,
            thick: 0.12,
            blunt: 0.7,
            merged: 0.8,
            id: 600.0 + n as f64,
            kind: PLAIN,
        };
        clump(scene, "hair", b.mats.mane, &pts, &outs, shape);
    }
}

/// A few clumps over the sheets of an unruly cut.
pub(super) fn clumps(scene: &mut Scene, b: &Build, cut: &Hairdo, hat: &Covered) {
    let Some(cut) = &leaving(cut) else { return };
    let person = b.who.person;
    let bound = person.bandage && !hats::colored(person.hat);
    let head = b.k.f.head;
    let h = b.k.m.h;
    // a calm cut has no clump of its own: one alone would be a stray lock
    // nor has short hair: on it a clump stands off as a flap
    let wanted = clamp((cut.messy - 0.1) * 25.0, 0.0, 11.0) * step(0.36, 0.6, cut.long());
    // what is twisted into ropes has no loose lock beside them
    let wanted = if wanted < 2.0 || cut.ropes > 0.0 {
        0.0
    } else {
        wanted
    };
    let wide = 0.85 * cut.lock * (23.0 / wanted.max(8.0)).sqrt();
    let calm = Hairdo {
        messy: cut.messy * 0.5,
        ..*cut
    };
    let tails = person.hat == super::person::Hat::Kerchief;
    for mut lock in grow(&b.skull, &calm, hat.cover, wanted, wide) {
        if hat.hidden {
            continue;
        }
        if let Some(low) = edge_of(hat) {
            let Some(way) = from_under(&b.skull, low, tails, &lock.pts, &lock.outs) else {
                continue;
            };
            (lock.pts, lock.outs) = way;
        }
        let pts: Vec<V3> = lock
            .pts
            .iter()
            .map(|p| mirrored(*p, cut.side))
            .map(|p| free(b, if bound { tied(b, p) } else { p }))
            .collect();
        let outs: Vec<V3> = lock
            .outs
            .iter()
            .map(|u| app(&head, mirrored(*u, cut.side)))
            .collect();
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
            blunt: 0.6,
            merged: 0.7,
            id: lock.id as f64,
            kind: PLAIN,
        };
        clump(scene, "hair", b.mats.mane, &way, &outs, shape);
    }
}
