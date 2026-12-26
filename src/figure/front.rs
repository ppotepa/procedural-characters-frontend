//! What the hair does over the brow, besides what its sheets do there: a few masses that grow out of the mass over
//! the brow, each a closed body over the head with its own lower edge, and thin strands where the brow is to be seen.
//! Places are a longitude in degrees from the front (positive to the person's left) and a latitude up the skull.
use super::build::Build;
use super::cap::depth;
use super::clump::{clump, Shape, BUNDLE, PLAIN};
use super::hair::{free, tied};
use super::hairdo::{Front, Hairdo, Run, Shave};
use super::hats::{self, Covered};
use super::math::{add, app, clamp, dot, len, mix, mixv, mul, noise, step, sub, unit, RAD, V3};
use super::scalp::{inside, low};
use super::scene::{Scene, Sheet};
use super::skull::outside;
use std::f64::consts::PI;

/// Lays what a cut has over the brow.
pub(super) fn front(scene: &mut Scene, b: &Build, cut: &Hairdo, hat: &Covered) {
    // under a hat and on a head gone bald at the brow there is none
    if hat.cover.is_some() || hat.hidden || cut.gone >= 3.0 {
        return;
    }
    let brow = Brow::new(cut);
    match cut.front {
        Front::Away => {}
        Front::Fringe => fringe(scene, b, &brow),
        Front::Curtains => curtains(scene, b, &brow),
        Front::Swept => swept(scene, b, &brow),
        Front::Wisps => wisps(scene, b, &brow),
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
}

/// The height of the lowest a form may come over the eyes.
const LOWEST: f64 = 0.07;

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
            reach: step(0.01, 0.2, cut.top),
            long: step(0.4, 1.1, cut.top.max(cut.sides)),
        }
    }

    /// The latitude of the hairline as it is now, at a longitude.
    fn hairline(&self, lon: f64) -> f64 {
        let d = lon.abs();
        let line = low(self.cut, d);
        (line - inside(self.cut, d, line).min(0.0)).min(68.0)
    }

    /// A root no higher than hair grows there.
    fn rooted(&self, lon: f64, lat: f64) -> f64 {
        let line = self.hairline(lon);
        let mut at = lat;
        while at > line + 2.0 && inside(self.cut, lon.abs(), at) <= 0.0 {
            at -= 2.0;
        }
        at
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
    at: impl Fn(f64, f64) -> Spot,
) {
    let rows = TOP + 1 + UNDER + 1;
    // the grid on the head first, so the strands can be counted along it
    let mut grid = vec![[0.0; 3]; rows * cols];
    let mut share = vec![0.0; rows];
    for c in 0..cols {
        let u = c as f64 / (cols - 1) as f64;
        for r in 0..TOP {
            let t = r as f64 / (TOP - 1) as f64;
            let s = at(u, t);
            grid[r * cols + c] = over(b, s.lon, s.lat, s.top);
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
            share[TOP + 1 + k] = t;
        }
        grid[(rows - 1) * cols + c] = grid[c];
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
            n = unit(mixv(n, out, if r == TOP { 0.35 } else { 0.6 }));
        }
        vertex.slope = n.map(|x| x as f32);
        let u = id * 64.0 + far[i] / BUNDLE;
        let along = match flow {
            Flow::Down => share[r],
            Flow::Along => c as f64 / (cols - 1) as f64,
        };
        vertex.on = [u as f32, (PLAIN + along) as f32];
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
    mass(scene, b, 21, Flow::Down, 41.0, |c, r| {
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
            - 0.014 * x * x
            - 0.025 * side;
        // no higher than the hairline, no lower than the eyes, and no further than the hair is long
        let cut = cut.max(LOWEST - 0.008).min(y_of(line) - 0.012);
        let tip = mix(line, lat_of(cut), brow.reach);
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
    mass(scene, b, 11, Flow::Down, 41.0, |c, r| {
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
) {
    mass(scene, b, cols, Flow::Along, id, |t, r| {
        let lon = mix(from, to, t);
        let d = lon.abs();
        let line = brow.hairline(lon);
        // the lower edge: from just under the hairline down to the brow, and past the eyes down the temple
        let start = y_of(brow.hairline(from)) - 0.02;
        let over_eye = mix(start, brow.at, step(0.0, 0.7, t));
        let edge = mix(over_eye, end, step(42.0, 70.0, d) * step(0.35, 1.0, t));
        let edge = edge.min(y_of(line) - 0.006);
        let edge = if d < 40.0 { edge.max(LOWEST) } else { edge };
        let edge = edge + 0.02 * brow.messy.min(1.0) * (noise(t * 4.0 + id, 4.5) - 0.5);
        let lower = mix(line, lat_of(edge), brow.reach);
        // at its far end it narrows to a tail that lies on the edge
        let upper = mix(line + 11.0, lower + 9.0, step(0.55, 1.0, t)).min(74.0);
        let lat = mix(upper, lower, r);
        let ends = step(-0.12, 0.14, t) * (1.0 - step(0.72, 1.0, t)).max(0.08);
        let base = brow.mass(b, lon, upper).max(0.016) * brow.full;
        let (mut top, under) = rise(r, brow.mass(b, lon, upper), base, thick, ends);
        top += 0.012 * brow.curl * (t * 16.0).sin().abs() * step(0.4, 0.9, r) * ends;
        Spot {
            lon,
            lat,
            top,
            under,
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
    let end = mix(brow.at - 0.03, brow.at - 0.24, brow.long);
    let thick = (0.02 + 0.09 * brow.lift + 0.012 * brow.curl) * brow.full;
    for s in [-1.0, 1.0] {
        let to = s * mix(62.0, 73.0, brow.long);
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
    sweep(scene, b, brow, 19, 47.0, [38.0 * s, to], end, thick);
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
    );
}

/// The way of a thin strand or a lock from the hairline down: longitudes and heights it goes through, and how far it
/// stands off the skin on its way.
fn strand(
    scene: &mut Scene,
    b: &Build,
    brow: &Brow,
    [lon, to]: [f64; 2],
    end: f64,
    [wide, thick, id]: [f64; 3],
) {
    const N: usize = 8;
    let line = brow.hairline(lon);
    let root = line + 8.0;
    let end = end.max(LOWEST).min(y_of(line) - 0.02);
    let tip = mix(line - 3.0, lat_of(end), brow.reach);
    let mass = brow.mass(b, lon, root);
    let head = b.k.f.head;
    let (mut pts, mut outs) = (Vec::new(), Vec::new());
    for i in 0..N {
        let t = i as f64 / (N - 1) as f64;
        let bend = (t * PI).sin() * brow.curl * 6.0 * brow.side;
        let at = mix(lon, to, t * t) + bend + (t * 3.0 * PI).sin() * brow.curl * 3.0;
        let lat = mix(root, tip, t);
        let off = mix((mass - 0.012).max(0.004), 0.008, step(0.0, 0.45, t))
            + (0.02 * brow.lift + 0.002) * (t * PI).sin()
            + 0.014 * brow.curl * step(0.7, 1.0, t);
        let p = over(b, at, lat, off);
        pts.push(put(b, p));
        outs.push(app(&head, outward(p)));
    }
    let h = b.k.m.h;
    let shape = Shape {
        wide: wide * brow.full * h,
        head: h,
        thick,
        blunt: 0.0,
        merged: 0.6,
        id,
        kind: PLAIN,
    };
    clump(scene, "hair", b.mats.mane, &pts, &outs, shape);
}

/// Two to four soft locks that lie on the brow and leave most of it to be seen: a third and a fourth above an
/// unruliness of 0.3 and 0.8. Each is wide at its root and ends in a point.
fn wisps(scene: &mut Scene, b: &Build, brow: &Brow) {
    let count = 2 + usize::from(brow.messy > 0.3) + usize::from(brow.messy > 0.8);
    // half a lock at its root, in degrees round the head: never under 0.02 head heights across
    let wide = 5.0 + 2.5 * step(0.02, 0.09, brow.cut.lock);
    let thick = (0.012 + 0.03 * brow.lift) * brow.full;
    for i in 0..count {
        let k = i as f64;
        let x = 2.0 * (k + 0.5) / count as f64 - 1.0;
        let lon = x * 30.0 + (noise(k * 1.7, 0.5) - 0.5) * 12.0;
        // they lean the way the hair is swept, those at the sides outward
        let lean = x * 18.0 - brow.side * 22.0 + (noise(k * 2.3, 8.5) - 0.5) * 14.0 * brow.messy;
        let line = brow.hairline(lon);
        let root = brow.rooted(lon, line + 9.0);
        // uneven: one comes down to the height of the front, the next stops short of it
        let short = if i % 2 == 0 { 0.0 } else { 0.05 } + 0.04 * noise(k * 3.1, 3.5);
        let end = (brow.at - 0.02 + short).max(LOWEST).min(y_of(line) - 0.02);
        let tip = mix(line - 3.0, lat_of(end), brow.reach);
        mass(scene, b, 5, Flow::Down, 51.0 + k, |c, r| {
            let a = 2.0 * c - 1.0;
            let at = lon + lean * r * r + 4.0 * brow.curl * brow.side * (r * PI * 1.5).sin();
            // it narrows gently and is rounded off only near its end
            let taper = ((1.0 - r.powi(5)).sqrt() * mix(1.0, 0.45, r)).max(0.08);
            let lat = mix(root, tip, r);
            let round = (1.0 - a * a).max(0.0).sqrt();
            let lies = brow.mass(b, at, root).max(0.014) - 0.004;
            let skin = mix(lies, 0.01, step(0.0, 0.45, r));
            let body = thick * round * taper * step(0.0, 0.3, r);
            Spot {
                lon: at + a * wide * brow.full * taper,
                lat,
                top: skin + body + 0.008 * brow.curl * step(0.7, 1.0, r),
                under: 0.006,
            }
        });
    }
}

/// One lock that falls from the hairline onto the brow, off the middle.
fn lock(scene: &mut Scene, b: &Build, brow: &Brow) {
    let s = brow.side;
    let wide = clamp(brow.cut.lock, 0.02, 0.09) * 1.4;
    // a lock with a smaller one beside it, their ends turned to the middle
    strand(
        scene,
        b,
        brow,
        [20.0 * s, 1.0 * s],
        brow.at - 0.02,
        [wide, 0.55, 57.0],
    );
    strand(
        scene,
        b,
        brow,
        [23.0 * s, 15.0 * s],
        brow.at + 0.05,
        [wide * 0.6, 0.5, 58.0],
    );
}

/// The hair stood up from the brow and rolled back: a volume over the forehead, as high as the hair is lifted.
fn quiff(scene: &mut Scene, b: &Build, brow: &Brow) {
    if brow.reach <= 0.0 || brow.hairline(0.0) >= 60.0 {
        return;
    }
    let high =
        (0.06 + 0.24 * brow.lift) * brow.full * mix(0.4, 1.0, step(0.05, 0.35, brow.cut.top));
    let s = brow.side;
    mass(scene, b, 17, Flow::Down, 61.0, |c, r| {
        let x = 2.0 * c - 1.0;
        let lon = x * 46.0;
        let line = brow.hairline(lon);
        // from the hairline up and back over to where it goes down into the mass
        let lat = mix(line - 1.5, 74.0 - 8.0 * x * x, r);
        // highest a little to the side it is combed to, and rounded across
        let across = (1.0 - (x * x)).max(0.0) * (1.0 + 0.18 * x * s);
        let wave = 1.0 + 0.24 * brow.messy.min(1.0) * (noise(lon / 16.0, 6.5) - 0.5);
        let hump = (PI * (0.1 + 0.9 * r).powf(0.75)).sin().max(0.0);
        // at its sides and its back it goes down into the mass, so no rim stands out
        let sunk = step(0.6, 1.0, x.abs()).max(step(0.7, 1.0, r));
        let mass = brow.mass(b, lon, lat.max(line + 9.0));
        let base = mix(0.01, mass, step(0.0, 0.3, r)) - 0.02 * sunk;
        let top = (base + high * across * wave * hump).max(0.005);
        let curl = 0.016 * brow.curl * (lon / 6.0 + r * 9.0).sin() * hump;
        Spot {
            lon,
            // the front of the roll stands out over the hairline
            lat: lat - 5.0 * (high * 5.0).min(1.0) * (PI * (r / 0.35).min(1.0)).sin() * across,
            top: top + curl * across,
            under: 0.004,
        }
    });
}
