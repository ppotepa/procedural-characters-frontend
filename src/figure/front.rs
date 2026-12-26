//! What the hair does over the brow, besides what its sheets do there: a few masses that grow out of the mass over
//! the brow, each a closed body over the head with its own lower edge, and thin strands where the brow is to be seen.
//! Places are a longitude in degrees from the front (positive to the person's left) and a latitude up the skull.
use super::build::Build;
use super::cap::depth;
use super::clump::{clump, Shape, BUNDLE, CAP, PLAIN, ROPE};
use super::hair::{free, tied, Hairline};
use super::hairdo::{Front, Hairdo, Run, Shave};
use super::hats::{self, Covered};
use super::math::{add, app, clamp, dot, len, mix, mixv, mul, noise, step, sub, unit, RAD, V3};
use super::scalp::{inside, inside_at, low_at, natural, shaven_side};
use super::scene::{Scene, Sheet};
use super::skull::outside;
use std::f64::consts::PI;

/// Lays what a cut has over the brow.
pub(super) fn front(scene: &mut Scene, b: &Build, cut: &Hairdo, hat: &Covered) {
    if hat.hidden {
        return;
    }
    let mut brow = Brow::new(cut);
    // under a hat that sits on top, what hangs lower than its edge comes out from under it
    brow.edge = hat.cover;
    // strands at the temples are there under any hat that leaves the temples free
    if cut.front == Front::Tendrils {
        return tendrils(scene, b, &brow, hat);
    }
    // on a head gone bald at the brow there is none, and hair on end has nothing lying on it
    if cut.gone >= 3.0 || cut.stand >= STANDING {
        return;
    }
    match cut.front {
        Front::Away | Front::Tendrils => {}
        Front::Fringe => fringe(scene, b, &brow),
        Front::Curtains => curtains(scene, b, &brow),
        Front::Swept => swept(scene, b, &brow),
        Front::Wisps => wisps(scene, b, &brow),
        // a hat presses it flat and hides it
        Front::Quiff if hat.cover.is_some() => {}
        Front::Quiff => quiff(scene, b, &brow),
        Front::Lock => lock(scene, b, &brow),
    }
}

/// The measures of a cut as far as the brow needs them, all within what gives a sane head.
struct Brow<'a> {
    cut: &'a Hairdo,
    /// The height the front comes down to: never as low as the eyes.
    at: f64,
    side: f64,
    lift: f64,
    messy: f64,
    curl: f64,
    /// How full the form is: less on a head that goes bald.
    full: f64,
    /// How much of its way down there is hair for, 0 to 1.
    reach: f64,
    /// How long the hair is beside a short cut, 0 to 1.
    long: f64,
    /// The latitude a hat on top of the head comes down to, by the longitude from the front.
    edge: Option<Hairline>,
}

/// The height of the lowest a form may come over the eyes.
const LOWEST: f64 = 0.07;

/// From this `stand` on nothing lies on the brow: the mass carries all of it.
const STANDING: f64 = 0.6;

impl<'a> Brow<'a> {
    fn new(cut: &'a Hairdo) -> Self {
        Self {
            cut,
            at: clamp(cut.brow, LOWEST, 0.3),
            side: if cut.side < 0.0 { -1.0 } else { 1.0 },
            lift: clamp(cut.lift, 0.0, 0.4),
            messy: clamp(cut.messy, 0.0, 1.5),
            curl: clamp(cut.curl, 0.0, 1.0),
            full: 1.0 - 0.6 * step(1.0, 3.0, cut.gone),
            // hair that is half on end rises from the brow
            reach: step(0.01, 0.2, cut.top) * (1.0 - step(0.0, STANDING, cut.stand)),
            long: step(0.4, 1.1, cut.top.max(cut.sides)),
            edge: None,
        }
    }

    /// The latitude of the hairline as it is now, at a longitude.
    fn hairline(&self, lon: f64) -> f64 {
        let line = low_at(self.cut, lon);
        (line - inside_at(self.cut, lon, line).min(0.0)).min(68.0)
    }

    /// A root no higher than hair grows there.
    fn rooted(&self, lon: f64, lat: f64) -> f64 {
        let line = self.hairline(lon);
        let mut at = lat;
        while at > line + 2.0 && inside_at(self.cut, lon, at) <= 0.0 {
            at -= 2.0;
        }
        at
    }

    /// Where a place of a lock or a form is under a hat, and how far off the skin: what lies above the edge is drawn
    /// together just over it and sunk into the head, so that the rest comes out from under the hat; below the edge it
    /// lies flat at first.
    fn under_hat(&self, lon: f64, lat: f64, off: f64) -> (f64, f64) {
        let Some(edge) = self.edge else {
            return (lat, off);
        };
        let edge = edge(lon.abs()) - 1.0;
        if lat > edge {
            (lat.min(edge + 3.0), -0.012)
        } else {
            (
                lat,
                off.min(mix(0.01, off.max(0.01), step(1.0, 10.0, edge - lat))),
            )
        }
    }

    /// Whether anything that ends at a place is seen under the hat.
    fn shows(&self, lon: f64, tip: f64) -> bool {
        self.edge.is_none_or(|edge| tip < edge(lon.abs()) - 2.5)
    }

    /// Whether a shave on one side takes the hair from before the temple here: no front goes there.
    fn shaved(&self, lon: f64) -> bool {
        shaven_side(self.cut, lon) && low_at(self.cut, lon) > natural(self.cut, lon.abs()) + 3.0
    }

    /// How far the mass on the skull stands off it at a place, in head heights.
    fn mass(&self, b: &Build, lon: f64, lat: f64) -> f64 {
        let p = b.skull.on(lon, lat);
        depth(self.cut, None, lon, lat).max(0.0) * len(sub(p, [0.0, 0.1, -0.032]))
    }
}

/// The latitude of a height on the skull.
fn lat_of(y: f64) -> f64 {
    clamp(2.0 * y, -0.97, 0.97).asin() / RAD
}

/// The height of a latitude.
fn y_of(lat: f64) -> f64 {
    0.5 * (lat * RAD).sin()
}

/// The way outward from the head at a place on it.
fn outward(p: V3) -> V3 {
    unit([p[0], (p[1] - 0.1) * 0.6, p[2] + 0.03])
}

/// A place over the skull: at a longitude and a latitude, `off` head heights out from it.
fn over(b: &Build, lon: f64, lat: f64, off: f64) -> V3 {
    let p = b.skull.on(lon, lat);
    add(p, mul(outward(p), off))
}

/// Puts a place of the head into the scene, held down by a bandage if the person wears one.
fn put(b: &Build, p: V3) -> V3 {
    let person = b.who.person;
    let p = outside(&b.skull, p, 1.012);
    let bound = person.bandage && !hats::colored(person.hat);
    free(b, if bound { tied(b, p) } else { p })
}

/// One point of a form: its place on the head, how far its upper face is off the skin, and how far its under side.
#[derive(Clone, Copy)]
struct Spot {
    lon: f64,
    lat: f64,
    top: f64,
    under: f64,
}

/// The rows of the upper face of a form, from its root to its free edge, and of its under side back.
const TOP: usize = 7;
const UNDER: usize = 4;

/// Which way the strands of a form run: from root to edge, or along it from column to column.
#[derive(Clone, Copy, PartialEq)]
enum Flow {
    Down,
    Along,
}

/// One closed body over the head. `at(c, r)` is its point at the share `c` across it (0 to 1, or along it) and the
/// share `r` from its root to its free edge. The edge is turned under: it has a thickness.
fn mass(
    scene: &mut Scene,
    b: &Build,
    cols: usize,
    flow: Flow,
    id: f64,
    joins: bool,
    rope: Option<[f64; 2]>,
    brow: &Brow,
    at: impl Fn(f64, f64) -> Spot,
) {
    let across = |c: usize| c as f64 / (cols - 1) as f64;
    if !(0..cols).any(|c| {
        let end = at(across(c), 1.0);
        brow.shows(end.lon, end.lat) && !brow.shaved(end.lon)
    }) {
        return;
    }
    // where a shave begins the form ends: what would lie over it is drawn back to the last place that has hair
    let kept = [0.5, 0.0, 1.0]
        .into_iter()
        .find(|u| !brow.shaved(at(*u, 1.0).lon));
    let free = at;
    let at = |u: f64, t: f64| {
        let mut s = free(u, t);
        if let Some(kept) = kept.filter(|_| brow.shaved(s.lon)) {
            let [mut good, mut bad] = [kept, u];
            for _ in 0..12 {
                let half = (good + bad) / 2.0;
                if brow.shaved(free(half, t).lon) {
                    bad = half;
                } else {
                    good = half;
                }
            }
            s = free(good, t);
        }
        let (lat, top) = brow.under_hat(s.lon, s.lat, s.top);
        Spot {
            lat,
            top,
            under: if brow.edge.is_some() {
                s.under.min(top - 0.001)
            } else {
                s.under
            },
            ..s
        }
    };
    let rows = TOP + 1 + UNDER + 1;
    // the grid on the head first, so the strands can be counted along it
    let mut grid = vec![[0.0; 3]; rows * cols];
    // where each point lies down the skull, as the mass counts it
    let mut down = vec![0.0; rows * cols];
    let mut share = vec![0.0; rows];
    for c in 0..cols {
        let u = c as f64 / (cols - 1) as f64;
        for r in 0..TOP {
            let t = r as f64 / (TOP - 1) as f64;
            let s = at(u, t);
            grid[r * cols + c] = over(b, s.lon, s.lat, s.top);
            down[r * cols + c] = clamp((90.0 - s.lat) / 130.0, 0.0, 1.0);
            share[r] = t;
        }
        // the nose of the edge: a little further on, between the two faces
        let (edge, before) = (at(u, 1.0), at(u, 0.85));
        let tip = over(b, edge.lon, edge.lat, (edge.top + edge.under) / 2.0);
        let way = unit(sub(tip, over(b, before.lon, before.lat, before.top)));
        let thick = (edge.top - edge.under).max(0.0);
        grid[TOP * cols + c] = add(tip, mul(way, 0.45 * thick));
        share[TOP] = 1.0;
        for k in 0..UNDER {
            let t = 1.0 - k as f64 / (UNDER - 1) as f64;
            let s = at(u, t);
            grid[(TOP + 1 + k) * cols + c] = over(b, s.lon, s.lat, s.under);
            down[(TOP + 1 + k) * cols + c] = clamp((90.0 - s.lat) / 130.0, 0.0, 1.0);
            share[TOP + 1 + k] = t;
        }
        grid[(rows - 1) * cols + c] = grid[c];
        down[(rows - 1) * cols + c] = down[c];
        down[TOP * cols + c] = down[(TOP - 1) * cols + c];
        share[rows - 1] = 0.0;
    }
    let sheet = Sheet {
        rows_at: Some((0..rows).map(|r| r as f64).collect()),
        cols_at: Some((0..cols).map(|c| c as f64).collect()),
        a: [0.0, 1.0],
        ..Sheet::new(0.0, 0.0)
    };
    let start = scene.surf("hair", b.mats.mane, &sheet, |_, _, r, c| {
        put(b, grid[r * cols + c])
    });
    // the normals of a grid look to one side of it all over: the upper face tells which
    let head = b.k.f.head;
    let mut side = 0.0;
    for r in 1..TOP - 1 {
        for c in 1..cols - 1 {
            let n = scene.vertices[start + r * cols + c].slope.map(f64::from);
            side += dot(n, app(&head, outward(grid[r * cols + c])));
        }
    }
    let sign = if side < 0.0 { -1.0 } else { 1.0 };
    // the strands: counted in bundles across the flow
    let mut far = vec![0.0; rows * cols];
    let row = TOP / 2 + 1;
    for c in 0..cols {
        for r in 0..rows {
            far[r * cols + c] = match flow {
                Flow::Down if c > 0 => {
                    far[r * cols + c - 1] + len(sub(grid[row * cols + c], grid[row * cols + c - 1]))
                }
                Flow::Along if r > 0 => {
                    let r = r.min(TOP - 1);
                    let width = len(sub(
                        grid[r * cols + cols / 2],
                        grid[(r - 1) * cols + cols / 2],
                    ));
                    far[(r - 1) * cols + c] + width
                }
                _ => 0.0,
            };
        }
    }
    for (i, vertex) in scene.vertices[start..].iter_mut().enumerate() {
        let (r, c) = (i / cols, i % cols);
        let mut n = mul(vertex.slope.map(f64::from), sign);
        let upper = r <= TOP || r == rows - 1;
        if upper {
            let out = app(&head, outward(grid[r * cols + c]));
            // (a thin lock takes all its light from the head, or its narrow sides make it dark)
            let merged = if (51.0..57.0).contains(&id) {
                0.97
            } else if joins {
                0.85
            } else {
                0.6
            };
            n = unit(mixv(n, out, if r == TOP { 0.35 } else { merged }));
        }
        vertex.slope = n.map(|x| x as f32);
        let u = match rope {
            Some([from, to]) => mix(from, to, c as f64 / (cols - 1) as f64),
            None => id * 64.0 + far[i] / BUNDLE,
        };
        let along = match flow {
            Flow::Down => share[r],
            Flow::Along => c as f64 / (cols - 1) as f64,
        };
        let v = if joins { CAP + down[i] } else { PLAIN + along };
        vertex.on = [u as f32, v as f32];
    }
}

/// A form over the brow as the hair of the person is: one body, or, where the hair is in ropes, ropes laid side by
/// side. Each rope is as wide as the paint's ropes are and is painted as one of them from edge to edge, is round, and
/// ends by itself, at its own length.
#[allow(clippy::too_many_arguments)]
fn laid(
    scene: &mut Scene,
    b: &Build,
    brow: &Brow,
    cols: usize,
    flow: Flow,
    id: f64,
    joins: bool,
    at: impl Fn(f64, f64) -> Spot,
) {
    if brow.cut.ropes <= 0.0 {
        return mass(scene, b, cols, flow, id, joins, None, brow, at);
    }
    // of a form whose strands run from root to edge the ropes share its columns, of one that runs along them its rows
    let along = flow == Flow::Along;
    let spot = |across: f64, way: f64| {
        if along {
            at(way, across)
        } else {
            at(across, way)
        }
    };
    let place = |s: Spot| over(b, s.lon, s.lat, s.top);
    let span: f64 = (0..8)
        .map(|i| {
            let [from, to] = [i, i + 1].map(|i| place(spot(f64::from(i) / 8.0, 0.5)));
            len(sub(to, from))
        })
        .sum();
    // as `build` makes the paint's ropes
    let wide = ROPE * clamp(brow.cut.lock, 0.02, 0.09) / 0.05;
    let count = (span / (wide * BUNDLE)).round().clamp(2.0, 16.0) as usize;
    for k in 0..count {
        let n = k as f64;
        let first = (id * 8.0 + n).floor();
        let long = 1.0 - 0.12 * noise(n * 2.9 + id, 1.5);
        let rope = Some([first * wide, (first + 1.0) * wide]);
        mass(scene, b, 5, Flow::Down, id, false, rope, brow, |c, r| {
            // the rows lie closer toward the end, so that it is round
            let r = (r * PI / 2.0).sin();
            let taper = (1.0 - r.powi(6)).max(0.0).sqrt().max(0.4);
            let a = 2.0 * c - 1.0;
            let s = spot((n + 0.5 + 0.54 * a * taper) / count as f64, r * long);
            let round = 0.012 * (1.0 - 0.85 * a * a).sqrt();
            Spot {
                top: s.top.max(s.under) + round,
                ..s
            }
        });
    }
}

/// How the upper face of a form rises from under the mass at its root and turns in at its edge: `base` of the mass it
/// lies on, `thick` of its own, `ends` 0 to 1 where it thins to nothing at its sides.
fn rise(r: f64, root: f64, base: f64, thick: f64, ends: f64) -> (f64, f64) {
    let under = 0.006;
    let lies = mix(root - 0.012, base, step(0.0, 0.4, r));
    let body = thick * (PI * (0.12 + 0.68 * r)).sin() * step(0.0, 0.3, r);
    let top = mix(lies, lies * 0.55, step(0.65, 1.0, r)) + body;
    (under + (top - under).max(0.001) * ends, under)
}

/// One broad form across the brow from temple to temple, cut to a line.
fn fringe(scene: &mut Scene, b: &Build, brow: &Brow) {
    if brow.cut.shave == Shave::Tuft {
        return forelock(scene, b, brow);
    }
    // as wide as hair grows high enough over the brow to come down from
    let mut half: f64 = 8.0;
    while half < 68.0 && brow.hairline(half + 3.0) < 66.0 && brow.hairline(-half - 3.0) < 66.0 {
        half += 3.0;
    }
    if brow.hairline(0.0) >= 66.0 || brow.reach <= 0.0 {
        return;
    }
    let thick = (0.022 + 0.08 * brow.lift + 0.014 * brow.curl) * brow.full;
    laid(scene, b, brow, 21, Flow::Down, 41.0, false, |c, r| {
        let x = 2.0 * c - 1.0;
        let lon = x * half;
        let line = brow.hairline(lon);
        // a crown shaven bare leaves no roots above its line
        let most = match brow.cut.shave {
            Shave::Crown => (brow.cut.shave_to - 2.0).max(line + 2.0),
            _ => 74.0,
        };
        let root = brow.rooted(lon, (line + 11.0).min(most));
        // uneven in a few broad steps, and waved where the hair curls
        let step_of = noise(lon / 17.0 + 7.0, 2.5) - 0.5;
        let wave = (lon / 7.0).sin() * 0.008 * brow.curl;
        // at the temples the edge runs on down into the hair at the side
        let side = step(0.6, 1.0, x.abs());
        let cut = brow.at + step_of * (0.012 + 0.085 * brow.messy.min(1.0)) * brow.side + wave
            - 0.014 * x * x;
        // a curled one is taken up into its curls, which hang from its edge
        let cut = cut + 0.075 * step(0.3, 0.6, brow.curl) * (1.0 - side);
        // no higher than the hairline, no lower than the eyes, and no further than the hair is long
        let cut = cut.max(LOWEST - 0.008).min(y_of(line) - 0.012);
        let tip = mix(line, lat_of(cut), brow.reach);
        // its very corners go up into the hair at the side, so that no teeth of it stand out on the skin
        let tip = mix(tip, line + 3.0, step(0.68, 1.0, x.abs()));
        let lat = mix(root, tip, r);
        // toward its ends it thins to nothing and lies as the mass on the skull does
        let ends = 1.0 - step(0.45, 1.0, x.abs());
        let base = brow.mass(b, lon, root).max(0.016) * brow.full;
        let (mut top, under) = rise(r, brow.mass(b, lon, root), base, thick, 1.0);
        // broad masses, not one plate
        top += 0.008 * (noise(lon / 13.0, 9.0) - 0.4) * step(0.2, 0.7, r);
        top += 0.012 * brow.curl * step(0.6, 1.0, r);
        let lies = (brow.mass(b, lon, lat) - 0.008).max(under + 0.001);
        Spot {
            lon,
            lat,
            top: mix(lies, top.max(under + 0.001), ends),
            under: mix(under.min(lies - 0.001), under, ends),
        }
    });
    if brow.curl > 0.3 && brow.cut.ropes <= 0.0 {
        curled(scene, b, brow, half, thick);
    }
}

/// The curls a curled fringe ends in: a few locks along its edge, each coming down and turning up into a ring, one
/// a little lower than the next.
fn curled(scene: &mut Scene, b: &Build, brow: &Brow, half: f64, thick: f64) {
    let size = 0.028 + 0.022 * brow.curl;
    let count = (half * 1.5 * 0.0072 / (2.1 * size)).round().max(3.0) as usize;
    let head = b.k.f.head;
    for i in 0..count {
        let k = i as f64;
        let x = 2.0 * (k + 0.5) / count as f64 - 1.0;
        let lon = 0.75 * half * x;
        // no ring where a shave begins, or half over it
        let ring = size / 0.0072;
        if brow.shaved(lon - ring) || brow.shaved(lon + ring) {
            continue;
        }
        let line = brow.hairline(lon);
        // no two quite alike
        let size = size * [1.15, 0.72, 0.95, 1.3, 0.8, 1.05][i % 6];
        // the lowest the ring comes to
        let low = brow.at + [0.0, 0.05, -0.012, 0.01, 0.038, -0.005][i % 6];
        let low = mix(
            y_of(line),
            low.min(y_of(line) - 0.09).max(LOWEST),
            brow.reach,
        );
        // the ring turns away from the middle of the brow
        let s = if x * brow.side < -0.15 || i % 4 == 2 {
            -1.0
        } else {
            1.0
        } * brow.side;
        if !brow.shows(lon, lat_of(low)) {
            continue;
        }
        let middle = lat_of(low + size);
        let off = brow.mass(b, lon, line + 8.0).max(0.014) + 0.45 * thick;
        const N: usize = 14;
        let (mut pts, mut outs) = (Vec::new(), Vec::new());
        for n in 0..N {
            let t = n as f64 / (N - 1) as f64;
            // down from under the hair above, then round: at the side, below, up the other side and in
            let (aside, lat, lift) = if t < 0.3 {
                let u = t / 0.3;
                (-size, mix(line + 8.0, middle, u), mix(-0.012, 0.004, u))
            } else {
                let turn = (t - 0.3) / 0.7 * [1.5, 1.05, 1.7, 1.2, 1.6, 0.95][i % 6] * PI;
                let wide = size * (1.0 - 0.4 * step(2.0, 5.3, turn));
                (
                    -wide * turn.cos(),
                    // a degree is about this far in head heights
                    middle - wide * turn.sin() / 0.0072,
                    0.004 + 0.008 * turn.sin() + 0.004 * (turn / 5.3),
                )
            };
            let (lat, off) = brow.under_hat(lon, lat, off + lift);
            let at = over(b, lon + s * aside / 0.0072, lat, off);
            pts.push(put(b, at));
            outs.push(app(&head, outward(at)));
        }
        let h = b.k.m.h;
        let shape = Shape {
            wide: size * 0.82 * h,
            head: h,
            thick: 0.55,
            blunt: 0.2,
            merged: 0.3,
            id: 71.0 + k,
            kind: PLAIN,
        };
        clump(scene, "hair", b.mats.mane, &pts, &outs, shape);
    }
}

/// What is left over the brow of a head shaven round it: a small round tuft on the skin, ending in a point.
fn forelock(scene: &mut Scene, b: &Build, brow: &Brow) {
    let top_of_it = brow.rooted(0.0, 70.0);
    if inside(brow.cut, 0.0, top_of_it) <= 0.0 || brow.reach <= 0.0 {
        return;
    }
    // how far forward it comes follows how low the front is worn
    let end = clamp(lat_of(brow.at) + 3.0, 20.0, 44.0);
    let tip = mix(64.0, end, brow.reach);
    let thick = (0.06 + 0.12 * brow.lift + 0.015 * brow.curl) * brow.full;
    mass(scene, b, 11, Flow::Down, 41.0, false, None, brow, |c, r| {
        let x = 2.0 * c - 1.0;
        // it narrows to its point
        let lon = x * 30.0 * (1.0 - 0.65 * r * r) + 6.0 * brow.side * r * r;
        let lat = mix(top_of_it, tip + 5.0 * x * x, r);
        let round = (1.0 - x * x).max(0.0);
        let hump = (PI * (0.15 + 0.75 * r)).sin();
        // a few broad locks side by side
        let locks = 1.0 + 0.3 * (x * 7.0).cos() * step(0.2, 0.7, r);
        let top = 0.009 + thick * round * hump * locks;
        Spot {
            lon,
            lat,
            top,
            under: 0.006,
        }
    });
}

/// A mass swept from one longitude to another: its upper edge lies in the hair, its lower edge falls from high at
/// its start to the height `end`, passing the brow. `to` may lie on either side of `from`.
#[allow(clippy::too_many_arguments)]
fn sweep(
    scene: &mut Scene,
    b: &Build,
    brow: &Brow,
    cols: usize,
    id: f64,
    [from, to]: [f64; 2],
    end: f64,
    thick: f64,
    flat: f64,
) {
    laid(scene, b, brow, cols, Flow::Along, id, flat > 0.5, |t, r| {
        let lon = mix(from, to, t);
        let d = lon.abs();
        let line = brow.hairline(lon);
        // the lower edge: from just under the hairline down to the brow, and past the eyes down the temple
        let start = y_of(brow.hairline(from)) - 0.02;
        let over_eye = mix(start, brow.at, step(0.0, 0.7, t));
        let edge = mix(
            over_eye,
            end,
            step(mix(38.0, 28.0, flat), mix(68.0, 56.0, flat), d) * step(0.35, 1.0, t),
        );
        let edge = edge.min(y_of(line) - 0.006);
        let edge = if d < 40.0 { edge.max(LOWEST) } else { edge };
        let edge = edge + 0.02 * brow.messy.min(1.0) * (noise(t * 4.0 + id, 4.5) - 0.5);
        let lower = mix(line, lat_of(edge), brow.reach);
        // at its far end it narrows to a tail that lies on the edge
        let tail = lower + mix(9.0, 26.0, flat);
        let upper = mix(line + 11.0, tail, step(0.55, 1.0, t)).min(74.0);
        let lat = mix(upper, lower, r);
        let ends = step(-0.12, 0.14, t) * (1.0 - step(0.72, 1.0, t)).max(0.08);
        let base = brow.mass(b, lon, upper).max(0.016) * brow.full;
        let (mut top, under) = rise(r, brow.mass(b, lon, upper), base, thick, ends);
        top += 0.012 * brow.curl * (t * 16.0).sin().abs() * step(0.4, 0.9, r) * ends;
        // on long hair it is a flat band: it leaves the hairline, lies close to the forehead however high the mass
        // is, and nothing of it stands before the brow
        let body = thick.min(0.05) * 0.3 * (PI * (0.1 + 0.8 * r)).sin() * ends;
        let lies = clamp(brow.mass(b, lon, lat) - 0.004, 0.01, 0.036) + body;
        let top = mix(top, lies, flat);
        Spot {
            lon,
            lat,
            top,
            under: under.min(top - 0.001),
        }
    });
}

/// Two masses from a parting, each down to its temple: short ones end at the brow, long ones at the cheekbones.
fn curtains(scene: &mut Scene, b: &Build, brow: &Brow) {
    if brow.reach <= 0.0 {
        return;
    }
    // where the hair is parted at a side, so are these
    let part = if brow.cut.run == Run::Side {
        16.0 * brow.side
    } else {
        0.0
    };
    let end = mix(brow.at - 0.03, -0.13, brow.long);
    let thick = (0.02 + 0.09 * brow.lift + 0.012 * brow.curl) * brow.full;
    for s in [-1.0, 1.0] {
        let to = s * mix(62.0, 80.0, brow.long);
        // the two cross a little at the parting, so no skin shows between their roots
        sweep(
            scene,
            b,
            brow,
            12,
            43.0 + s,
            [part - 2.5 * s, to],
            end,
            thick,
            brow.long,
        );
    }
}

/// One sweep across the brow from the parted side to the other, lower at the far side.
fn swept(scene: &mut Scene, b: &Build, brow: &Brow) {
    if brow.reach <= 0.0 {
        return;
    }
    let s = brow.side;
    let end = mix(brow.at - 0.07, brow.at - 0.2, brow.long);
    let thick = (0.03 + 0.12 * brow.lift + 0.012 * brow.curl) * brow.full;
    let to = -s * mix(66.0, 74.0, brow.long);
    sweep(
        scene,
        b,
        brow,
        19,
        47.0,
        [38.0 * s, to],
        end,
        thick,
        brow.long,
    );
    // the short side of the parting
    let short = y_of(brow.hairline(62.0 * s)) - 0.05;
    sweep(
        scene,
        b,
        brow,
        8,
        48.0,
        [33.0 * s, 64.0 * s],
        short,
        thick * 0.6,
        brow.long,
    );
}

/// Three or four thin soft locks of uneven length that lie on the brow and leave most of it to be seen; more, and
/// further astray, on unruly hair. Each keeps its width along its way, bends along the brow and ends round.
fn wisps(scene: &mut Scene, b: &Build, brow: &Brow) {
    let count = 3 + usize::from(brow.messy > 0.9);
    // half a lock in degrees round the head: thin, under 0.06 head heights across
    let wide = 4.6 + 1.4 * step(0.02, 0.09, brow.cut.lock);
    let thick = (0.008 + 0.012 * brow.lift) * brow.full;
    for i in 0..count {
        let k = i as f64;
        let x = 2.0 * (k + 0.5) / count as f64 - 1.0;
        let lon = x * 32.0 + 8.0 * brow.side + (noise(k * 1.7, 0.5) - 0.5) * 9.0;
        // they sweep the same way, along the brow, not quite alike
        let lean = -brow.side * (6.0 + 10.0 * noise(k * 2.3, 8.5) * (0.5 + brow.messy)) + x * 5.0;
        let line = brow.hairline(lon);
        let root = brow.rooted(lon, line + 9.0);
        let short = 0.07 * noise(k * 4.3, 3.5);
        let end = (brow.at - 0.02 + short).min(y_of(line) - 0.06).max(LOWEST);
        let tip = mix(line - 3.0, lat_of(end), brow.reach);
        let own = wide * (0.75 + 0.5 * noise(k * 5.1, 12.5));
        let start = scene.vertices.len();
        mass(
            scene,
            b,
            5,
            Flow::Down,
            51.0 + k,
            false,
            None,
            brow,
            |c, r| {
                let a = 2.0 * c - 1.0;
                // the rows lie closer toward the end, so that it is round
                let r = (r * PI / 2.0).sin();
                // the corners of its end are taken back, so that it is round
                let lat = mix(root, tip + 4.5 * a * a, 1.0 - (1.0 - r).powf(1.5));
                let at =
                    lon + lean * r.powf(1.3) + 4.0 * brow.curl * brow.side * (r * PI * 1.5).sin();
                let taper = (1.0 - 0.45 * r) * (1.0 - r.powi(8)).max(0.0).sqrt().max(0.7);
                let round = (1.0 - a * a * 0.8).sqrt();
                let lies = brow.mass(b, at, root).max(0.014) - 0.004;
                let skin = mix(lies, 0.012, step(0.0, 0.45, r));
                let body = thick * round * step(0.0, 0.3, r) * (1.0 - 0.3 * r * r);
                Spot {
                    lon: at + a * own * brow.full * taper,
                    lat,
                    top: skin + body,
                    under: 0.006,
                }
            },
        );
        // it lies in the band of light all the way, or so thin a thing is darker than the hair it grows from
        for vertex in &mut scene.vertices[start..] {
            vertex.on[1] = 0.2 + 0.12 * (vertex.on[1] - PLAIN as f32);
        }
    }
}

/// One lock from the hairline, off the middle: where the hair is lifted it stands up as a tuft and tips over, else
/// it lies on the brow. A smaller one goes beside it. It is hair of its own: it is there on a cropped head too.
fn lock(scene: &mut Scene, b: &Build, brow: &Brow) {
    let s = brow.side;
    let wide = (0.06 + 0.7 * clamp(brow.cut.lock, 0.02, 0.09)) * brow.full;
    let stands = step(0.14, 0.24, brow.lift);
    let high = (0.1 + 0.34 * brow.lift) * brow.full;
    let head = b.k.f.head;
    for (n, (size, lon, turn)) in [(1.0, 17.0, -14.0), (0.6, 27.0, -5.0)]
        .into_iter()
        .enumerate()
    {
        const N: usize = 8;
        let (lon, turn) = (lon * s, turn * s);
        let line = brow.hairline(lon);
        let root = brow.rooted(lon, line + 8.0);
        let end = (brow.at - 0.02 + 0.05 * n as f64)
            .min(y_of(line) - 0.19 * size)
            .max(LOWEST);
        let tip = lat_of(end);
        if !brow.shows(lon, tip) {
            continue;
        }
        // under a hat it cannot stand
        let stands = if brow.edge.is_some() { 0.0 } else { stands };
        let mass = brow.mass(b, lon, root);
        // the tuft goes up and a little forward from its root, and its end falls over to a side
        let foot = over(
            b,
            lon,
            line + 3.0,
            (brow.mass(b, lon, line + 3.0) - 0.025).max(0.0),
        );
        let tall = high * size;
        let knee = add(foot, [0.01 * s, tall * 1.45, 0.05]);
        let top = add(foot, [-0.08 * s * size, tall * 0.3, 0.1 * size]);
        let (mut pts, mut outs) = (Vec::new(), Vec::new());
        for i in 0..N {
            let t = i as f64 / (N - 1) as f64;
            let bend = 7.0 * brow.curl * s * (t * PI * 1.5).sin();
            let off = mix((mass - 0.012).max(0.006), 0.016, step(0.0, 0.45, t))
                + 0.012 * (t * PI).sin()
                + 0.016 * brow.curl * step(0.7, 1.0, t);
            let (lat, off) = brow.under_hat(lon, mix(root, tip, t), off);
            let lies = over(b, lon + turn * t * t + bend, lat, off);
            let up = mixv(mixv(foot, knee, t), mixv(knee, top, t), t);
            let p = mixv(lies, up, stands);
            pts.push(put(b, p));
            let front = unit(mixv(outward(lies), [0.0, 0.45, 0.9], stands));
            outs.push(app(&head, front));
        }
        let h = b.k.m.h;
        let shape = Shape {
            wide: wide * size * h,
            head: h,
            thick: 0.45 + 0.35 * stands,
            blunt: 0.3 * (1.0 - stands),
            merged: 0.5,
            id: 57.0 + n as f64,
            kind: PLAIN,
        };
        clump(scene, "hair", b.mats.mane, &pts, &outs, shape);
    }
}

/// Where a strand before the ear leaves the hair, in degrees round from the front: beside the face, clear of the ear.
const TEMPLE: f64 = 71.0;

/// One thin strand before each ear, out of the hair at the temple and down beside the cheek: lower is longer, as for
/// all that `brow` measures: at its most it ends at the cheekbone, at 0 under the jaw. One side is a little longer
/// than the other.
fn tendrils(scene: &mut Scene, b: &Build, brow: &Brow, hat: &Covered) {
    let cut = brow.cut;
    let long = 1.0 - clamp(cut.brow / Hairdo::BROW[1], 0.0, 1.0);
    let ropes = clamp(cut.ropes, 0.0, 1.0);
    let strands = ROPE * clamp(cut.lock, 0.02, 0.09) / 0.05;
    let wide = (0.024 + 0.5 * clamp(cut.lock, 0.02, 0.09)).max(ropes * 0.3 * strands * BUNDLE);
    let head = b.k.f.head;
    for s in [-1.0, 1.0] {
        let lon = s * TEMPLE;
        let line = brow.hairline(lon);
        // none where no hair grows or a side is shaven, or where a hat lies over the place before the ear
        let edge = hat.cover.map_or(90.0, |c| c(TEMPLE) - 1.0);
        if shaven_side(cut, lon) || inside_at(cut, lon, line + 6.0) <= 0.0 || edge < 0.0 {
            continue;
        }
        let curl = brow.curl;
        let wave = clamp(cut.wave, 0.0, 0.1);
        let from = y_of((line + 4.0).min(edge));
        let end = mix(-0.14, -0.56, long) * (1.0 + 0.07 * s * brow.side);
        let end = end.min(from - 0.14);
        let fall = from - end;
        let count: usize = if curl > 0.2 { 28 } else { 14 };
        // down to here it lies on the cheek; lower it hangs free from there
        const CHEEK: f64 = -0.14;
        let (mut pts, mut outs) = (Vec::new(), Vec::new());
        for n in 0..count {
            let t = n as f64 / (count - 1) as f64;
            let y = mix(from, end, t);
            // it starts inside the hair above the line, so that no root of it shows
            let (lat, off) = if n == 0 {
                let lat = (line + 12.0).min(edge + 2.0);
                (lat, (brow.mass(b, lon, lat) - 0.014).min(0.008))
            } else {
                let on = lat_of(y.max(CHEEK));
                let held = brow.mass(b, lon, on).max(0.0) * 0.6;
                (on, mix(held.min(0.03), 0.02, step(0.0, 0.3, t)) + 0.006)
            };
            let mut p = over(b, lon + s * 3.0 * (t * PI).sin(), lat, off);
            if n > 0 && y < CHEEK {
                let under = CHEEK - y;
                p = [p[0] + s * 0.006, y, p[2] + 0.07 * under];
            }
            let grown = step(0.0, 0.3, t);
            // waved hair bends to and fro, curled hair goes round in a loose spiral
            let phase = 2.0 * PI * t * fall;
            let bend = wave * 0.5 * grown * (phase * clamp(cut.turns, 1.0, 4.0) + s).sin();
            let turn = phase * 7.0 + s;
            let round = 0.03 * curl * grown;
            p = add(
                p,
                [
                    s * (bend + round * (0.6 + turn.sin())),
                    0.3 * round * turn.cos(),
                    round * turn.cos(),
                ],
            );
            outs.push(app(&head, outward(p)));
            pts.push(put(b, p));
        }
        let h = b.k.m.h;
        let id = 75.0 + s;
        let shape = Shape {
            wide: wide * h,
            head: h,
            thick: mix(0.6, 0.85, ropes),
            blunt: 0.22,
            merged: 0.5,
            id,
            kind: PLAIN,
        };
        let start = scene.vertices.len();
        clump(scene, "hair", b.mats.mane, &pts, &outs, shape);
        if ropes > 0.0 {
            // one rope of the paint's from edge to edge
            let across = 4.0 * wide / BUNDLE;
            for vertex in &mut scene.vertices[start..] {
                let share = (f64::from(vertex.on[0]) - id * 64.0) / across;
                let lit = 0.5 + 0.5 * ((share * 360.0 - 180.0) * RAD).sin();
                vertex.on[0] = ((id.floor() + lit) * strands) as f32;
            }
        }
    }
}

/// The hair stood up from the brow and rolled back: a volume over the forehead, as high as the hair is lifted.
fn quiff(scene: &mut Scene, b: &Build, brow: &Brow) {
    if brow.reach <= 0.0 || brow.hairline(0.0) >= 60.0 {
        return;
    }
    let high =
        (0.06 + 0.24 * brow.lift) * brow.full * mix(0.4, 1.0, step(0.05, 0.35, brow.cut.top));
    let s = brow.side;
    laid(scene, b, brow, 17, Flow::Down, 61.0, false, |c, r| {
        let x = 2.0 * c - 1.0;
        let lon = x * 52.0;
        let line = brow.hairline(lon);
        // from the hairline up and back over to where it goes down into the mass
        let lat = mix(line - 1.5, 74.0 - 8.0 * x * x, r);
        // highest a little to the side it is combed to, and rounded across
        // it falls off softly and runs out level into the sides
        let across = (1.0 - (x * x)).max(0.0).powf(1.5) * (1.0 + 0.18 * x * s);
        let wave = 1.0 + 0.24 * brow.messy.min(1.0) * (noise(lon / 16.0, 6.5) - 0.5);
        let hump = (PI * (0.1 + 0.9 * r).powf(0.75)).sin().max(0.0);
        // at its back it goes down into the mass, so no rim stands out
        let sunk = step(0.75, 1.0, r);
        let mass = brow.mass(b, lon, lat.max(line + 9.0));
        let base = mix(0.01, mass, step(0.0, 0.3, r));
        // toward its sides it lies on the mass as that is there, down to nothing at the hairline, never under it:
        // the roll closes onto it as one body
        let there = brow.mass(b, lon, lat) + 0.004 - 0.018 * step(0.72, 1.0, x.abs());
        let side = step(0.15, 0.75, x.abs());
        let top = (mix(base, there, side) + high * across * wave * hump - 0.02 * sunk)
            .max(0.005 - 0.004 * step(0.72, 1.0, x.abs()));
        let curl = 0.016 * brow.curl * (lon / 6.0 + r * 9.0).sin() * hump;
        Spot {
            lon,
            // the front of the roll stands out over the hairline
            lat: lat
                - 5.0 * (high * 5.0).min(1.0) * (PI * (r / 0.35).min(1.0)).sin() * across * across
                // at its ends it starts inside the hair, so that no corner of it stands at a temple
                + 9.0 * step(0.6, 1.0, x.abs()) * (1.0 - r),
            top: top + curl * across,
            under: 0.004,
        }
    });
}
