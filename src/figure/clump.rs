//! Hair as masses: a clump is one flat closed body along a way, and its strands are painted on it.
use super::math::{add, bump, cross, hash, mix, mixv, mul, noise, step, sub, unit, V3};
use super::scene::{Hit, Scene, Sheet};

/// One painted bundle of strands is this wide, in head heights: about six millimetres.
pub const BUNDLE: f64 = 0.026;
/// Added to the share along the way by a cap that lies on the skull, and by a mass without a band of light.
pub const CAP: f64 = 2.0;
pub const PLAIN: f64 = 4.0;
/// Small curls instead of long strands, and short hair on end. These and `CURL` take `u` and the share along the way as a place
/// on the head, not as a flow: see `cap::around`.
pub const COIL: f64 = 6.0;
pub const BRISTLE: f64 = 8.0;
/// As `COIL`, in large loose curls.
pub const CURL: f64 = 10.0;
/// Long hair that hangs: strands as `PLAIN`, and the light lies on its fall twice, as on hair in pictures since two
/// shifted highlights became the custom: a broad band under the head and a fainter one toward the ends.
pub const LONG: f64 = 12.0;
/// So many bundles the share from 0 to 1 of a `COIL` or `BRISTLE` mass is long.
pub const SPAN: f64 = 180.0;

/// The strands painted on a mass of hair. `u`: bundles across the flow; `v`: the share along it from the root, with
/// `CAP` or `PLAIN` added.
/// What the paint of one head of hair has of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    /// The band of light beside the usual: 0 dull, 1 plain, 2 oiled.
    pub sheen: f64,
    /// How much paler the ends of loose hair are than its roots.
    pub tips: f64,
    /// Strands of another colour among it: their material, and the share of the hair that is of it.
    pub strands: Option<(usize, f64)>,
    /// Thin hair: the material of the skin seen between its strands, and the share of the threads that let it show.
    pub thin: Option<(usize, f64)>,
    /// Strands twisted into ropes: the material of the skin seen between rows of them on the skull, how far they
    /// are twisted (0 to 1), the length of the hair in head heights, which sets how often a rope turns, and the
    /// bundles of strands to a rope.
    pub ropes: Option<(usize, f64, f64, f64)>,
}

/// Whether a place lies in a strand of the other colour: a strand is a thread far finer than a bundle and keeps its
/// colour all along, and of all threads the share asked for are of it. Seen from afar the two colours run together.
fn of_other(across: f64, share: f64) -> bool {
    hash((across * THREADS).floor() * 7.13 + 3.7) < share
}
/// Threads of another colour to a bundle of strands.
const THREADS: f64 = 2.5;
/// Gaps to a bundle of strands where thin hair lets the skin show.
const GAPS: f64 = 4.0;
/// Bundles of strands to a rope of twisted hair whose locks are 0.05 wide.
pub const ROPE: f64 = 2.6;
/// Turns of a rope to a head height of its length.
const TURNS: f64 = 7.0;

pub fn streaks(u: f64, v: f64, hit: &mut Hit, paint: &Paint) {
    let kind = (v / 2.0).floor();
    let t = v - kind * 2.0;
    if (3.0..6.0).contains(&kind) {
        let at = [u, (t - 0.5) * SPAN];
        // among curls and bristles the other colour comes in tufts
        if let Some((other, share)) = paint.strands {
            // whole curls of it, a few together, with no straight edge between the two colours
            let tuft = [(at[0] * 0.5).floor(), (at[1] * 0.5).floor()];
            let mixed = 0.5 * hash(tuft[0] * 17.31 + tuft[1] * 71.77 + 9.1)
                + 0.5 * noise(at[0] * 0.55, at[1] * 0.55 + 31.0);
            if (mixed - 0.5) * 1.8 + 0.5 < share {
                hit.mat = other;
            }
        }
        // between thin curls the skin shows in patches; bristles are thin by their own film
        if let Some((skin, share)) = paint.thin.filter(|_| kind != 4.0) {
            if noise(at[0] * 0.9 + 53.0, at[1] * 0.9) < 0.75 * share {
                hit.mat = skin;
                hit.light = -0.1;
                return;
            }
        }
        hit.light = if kind == 3.0 {
            coils(at, 2.3)
        } else if kind == 4.0 {
            bristles(at)
        } else {
            coils(at, 5.0)
        };
        return;
    }
    // a bundle wanders a little on its way; a rope keeps to its own, so that what is cut between ropes is cut
    // between them all the way
    let loose = 1.0 - paint.ropes.map_or(0.0, |(_, far, ..)| far);
    let w = u + (noise(u * 0.23, t * 3.0) - 0.5) * 1.6 * loose;
    let broad = noise(w * 0.42, t * 1.1 + 3.0) - 0.5;
    let fine = noise(w * 1.7, t * 2.3 + 9.0) - 0.5;
    let band = if kind == 2.0 {
        0.0
    } else if kind == 6.0 {
        let lie = (noise(w * 0.8, 5.0) - 0.5) * 0.14;
        let shine = 0.5 + 0.9 * noise(w * 1.1, 17.0);
        (0.6 * bump(t - 0.38 - lie, 0.13) + 0.35 * bump(t - 0.78 - 1.4 * lie, 0.1)) * shine
    } else {
        // the band of light lies across the flow, a little higher on one bundle than on the next
        let at = if kind == 1.0 { 0.3 } else { 0.36 } + (noise(w * 0.8, 5.0) - 0.5) * 0.16;
        bump(t - at, if kind == 1.0 { 0.075 } else { 0.12 }) * (0.55 + 0.9 * noise(w * 1.1, 17.0))
    };
    // where it leaves the head it lies in its own shade
    let root = if kind == 2.0 || kind == 6.0 {
        0.0
    } else {
        1.0 - step(0.0, 0.12, t)
    };
    // loose hair is paler toward its ends where the sun has been at it; on the skull the share is no length
    let pale = if kind == 1.0 {
        0.0
    } else {
        paint.tips * step(0.35, 1.0, t)
    };
    hit.light =
        0.34 * broad + 0.16 * fine + 0.24 * band * paint.sheen - 0.16 * root + 0.05 * t + pale;
    // strands twisted into ropes: each rope is round and lit along its middle, its strands wind round it in slanting
    // turns, and it lies in shade where it meets the next; on the skull the skin shows between the rows
    if let Some((skin, far, long, wide)) = paint.ropes {
        let across = w / wide;
        let (rope, x) = (across.floor(), 2.0 * (across - across.floor()) - 1.0);
        let round = 1.0 - x * x;
        let turn = TURNS * long.max(0.3) * t + hash(rope * 5.3 + 1.1) + 0.35 * x;
        let wind = (turn.rem_euclid(1.0) - 0.5).abs() * 2.0;
        let lit =
            0.3 * round + 0.18 * (wind - 0.5) - 0.34 * (1.0 - round).powi(3) + 0.05 * t + pale;
        hit.light = mix(hit.light, lit, far);
        if kind == 1.0 && round < 0.3 * far {
            hit.mat = skin;
            hit.light = -0.08;
            return;
        }
    }
    if let Some((other, share)) = paint.strands {
        if of_other(w, share) {
            hit.mat = other;
        }
    }
    // thin hair lets the skin show between its strands, in fine broken threads: on the skull most where the hair
    // begins and none where the mass ends, as hair thins on top and not at the nape, and only at the roots of
    // what leaves the head
    if let Some((skin, share)) = paint.thin {
        let thread = (w * GAPS).floor();
        let near = if kind == 1.0 {
            0.8 * (1.0 - step(0.5, 0.95, t))
        } else {
            // (each gap closes at its own length, so that they end in no line)
            1.0 - step(0.0, 0.06 + 0.3 * hash(thread * 9.17 + 2.3), t)
        };
        let gap = 0.7 * hash(thread * 5.71 + 11.3) + 0.3 * noise(w * 2.9, t * 6.0 + 23.0);
        if gap < share * near {
            hit.mat = skin;
            hit.light = -0.1 + 0.1 * fine;
        }
    }
}

/// Small round curls: each a lit turn of hair open to one side, its own way round, over a shaded one beside it.
fn coils([x, y]: [f64; 2], wide: f64) -> f64 {
    // bent a little, so that the curls stand in no rows
    let bend = |at: f64| (noise(x * 0.31 + at, y * 0.31) - 0.5) * 0.8;
    let [x, y] = [x / wide + bend(0.0), y / wide + bend(19.0)];
    let (cx, cy) = (x.floor(), y.floor());
    let (mut near, mut off, mut own) = (9.0, [0.0, 0.0], 0.0);
    for i in -1..=1 {
        for j in -1..=1 {
            let (a, b) = (cx + f64::from(i), cy + f64::from(j));
            let k = a * 17.31 + b * 71.77;
            let d = [x - a - hash(k), y - b - hash(k + 5.3)];
            let l = d[0].hypot(d[1]) * (0.8 + 0.45 * hash(k + 2.1));
            if l < near {
                (near, off, own) = (l, d, hash(k + 9.7));
            }
        }
    }
    // the open side lies mostly below, where the curl shades itself
    let (s, c) = (1.6 + 2.6 * (own - 0.5)).sin_cos();
    let toward = (off[0] * c + off[1] * s) / off[0].hypot(off[1]).max(1e-6);
    let lit = bump(near - 0.33, 0.17) * (0.3 - 0.8 * toward).clamp(-0.35, 1.0);
    0.3 * lit - 0.24 * step(0.38, 0.72, near) - 0.14 * bump(near, 0.13)
        + 0.1 * (own - 0.5)
        + 0.24 * (noise(x * 0.33, y * 0.33) - 0.5)
}

/// Short hair on end: a fine speckle with a soft broad change under it.
fn bristles([x, y]: [f64; 2]) -> f64 {
    0.3 * (noise(x * 1.3, y * 1.3) - 0.5) + 0.2 * (noise(x * 0.32 + 7.0, y * 0.32) - 0.5)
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
