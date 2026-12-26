//! Hair that is tied: tails, knots and plaits, and the bands that hold them. All of it follows from where it is tied
//! (`tie_at`), how long it hangs (`tail`), how thick it is (`thick`) and on which side (`side`).
use super::build::Build;
use super::cap::depth;
use super::cloth::smooth_path;
use super::clump::{clump, Shape, BUNDLE, PLAIN, ROPE};
use super::hair::{free, place, Hairline};
use super::hairdo::{Hairdo, Tie};
use super::hats::{self, Covered};
use super::math::{add, app, clamp, cross, dot, len, mix, mixv, mul, step, sub, unit, RAD, V3};
use super::person::Carry;
use super::scalp::{inside, low};
use super::scene::{Scene, Sheet};
use super::skull::outside;
use std::f64::consts::{PI, TAU};

/// Two plaits tied lower than this hang to the front, tied higher down the back.
const FRONT_UNDER: f64 = 25.0;
/// The one side tail hangs to the front when tied lower than this, and falls from the side of the head when higher.
const SIDE_UNDER: f64 = 40.0;
/// Every way is laid this long and then cut to what hangs, so that its length changes nothing but where it ends.
const LAID: f64 = 2.2;
/// How low on the back of the head a knot may be laid under a hat, and a knot over an ear.
const LOWEST_KNOT: f64 = -28.0;
const LOWEST_SIDE_KNOT: f64 = 10.0;
/// The longitude of the two sides of the nape, where a pair comes out from under a hat.
const NAPE: f64 = 150.0;

/// Whether what is tied hangs from behind the ear over a shoulder to the front.
fn to_front(cut: &Hairdo) -> bool {
    let at = own(cut).at;
    match cut.tie {
        Tie::SidePlait => true,
        Tie::SideTail => at < SIDE_UNDER,
        Tie::Plaits => at < FRONT_UNDER,
        _ => false,
    }
}

/// Where on the head something is tied: a longitude and a latitude in degrees.
#[derive(Clone, Copy)]
struct At {
    lon: f64,
    lat: f64,
}

/// The parameters of a tied cut, held within what they may be.
#[derive(Clone, Copy)]
struct Own {
    at: f64,
    long: f64,
    thick: f64,
    side: f64,
}

fn own(cut: &Hairdo) -> Own {
    let held = |x: f64, [a, b]: [f64; 2], usual: f64| {
        if x.is_finite() {
            clamp(x, a, b)
        } else {
            usual
        }
    };
    Own {
        at: held(cut.tie_at, Hairdo::TIE_AT, 6.0),
        long: held(cut.tail, Hairdo::TAIL, 0.9),
        thick: held(cut.thick, Hairdo::THICK, 1.0),
        side: if cut.side < 0.0 { -1.0 } else { 1.0 },
    }
}

/// Where the things of a cut are tied: one place, two for what comes in pairs, none for a plait round the head.
fn places(cut: &Hairdo) -> Vec<At> {
    let Own { at, side, .. } = own(cut);
    // low down a pair sits behind the ears, high up at the sides of the head
    let up = step(-10.0, 45.0, at);
    let one = |lon: f64, lat: f64| vec![At { lon, lat }];
    let two = |lon: f64, lat: f64| vec![At { lon, lat }, At { lon: -lon, lat }];
    match cut.tie {
        Tie::Tail | Tie::BoundTail | Tie::Bun => one(180.0, at),
        Tie::HalfTail | Tie::HalfBun => one(180.0, at.max(10.0)),
        Tie::Plait => one(180.0, at),
        Tie::Tails => two(mix(132.0, 104.0, up), at),
        Tie::Buns => two(mix(145.0, 100.0, up), at),
        // behind and under the ear, a little higher as `tie_at` asks
        Tie::SideTail if to_front(cut) => one(side * 128.0, -18.0 + 0.2 * (at + 25.0)),
        Tie::SideTail => one(side * mix(128.0, 100.0, up), at),
        Tie::SidePlait => one(side * 128.0, -18.0 + 0.2 * (at.min(SIDE_UNDER) + 25.0)),
        Tie::Plaits => two(132.0, clamp(at, -20.0, 35.0)),
        // at the temples, above and before the ears
        Tie::TemplePlaits => two(66.0, clamp(at, 0.0, 30.0)),
        // before the ears, a little higher or lower as `tie_at` asks
        Tie::Loops => two(66.0, clamp(12.0 + 0.25 * at, 6.0, 30.0)),
        // over the ear, and toward the temple the higher it is
        Tie::SideKnot => {
            let lat = clamp(12.0 + 0.4 * at, 10.0, 40.0);
            one(side * mix(96.0, 72.0, step(12.0, 36.0, lat)), lat)
        }
        Tie::None | Tie::Crown => Vec::new(),
    }
}

/// The way out of the head at a place of it.
fn normal(p: V3) -> V3 {
    unit([p[0] / 0.154, (p[1] - 0.1) / 0.162, (p[2] + 0.032) / 0.195])
}

/// The place on the mass of the hair at a longitude and a latitude.
fn surface(b: &Build, cut: &Hairdo, at: At) -> V3 {
    let p = b.skull.on(at.lon, at.lat);
    let k = 1.0 + depth(cut, None, at.lon, at.lat).max(0.0);
    [p[0] * k, 0.1 + (p[1] - 0.1) * k, (p[2] + 0.032) * k - 0.032]
}

/// Where a tail or a plait of half the thickness `r` is tied under a hat that lies down to `cover`: where it was, or
/// lower, so that it comes out from under the hat's lower edge and nothing of it lies on the hat.
fn under(cover: Option<Hairline>, at: At, r: f64) -> At {
    match cover {
        Some(edge) => At {
            lat: at.lat.min(edge(at.lon.abs()) - (3.0 + 90.0 * r)),
            ..at
        },
        None => at,
    }
}

/// Where one of a pair goes under a hat that it has no room under where it was: toward its side of the nape, all the
/// way once it has to come down far.
fn to_nape(cover: Option<Hairline>, at: At, margin: f64) -> At {
    let Some(edge) = cover else {
        return at;
    };
    let d = at.lon.abs();
    let down = (at.lat - (edge(d) - margin)).max(0.0);
    let lon = mix(d, d.max(NAPE), step(0.0, 15.0, down));
    At {
        lon: if at.lon >= 0.0 { lon } else { -lon },
        ..at
    }
}

/// Where a knot of the size `size` is laid under a hat: where it was, or just under the hat's edge; none where the
/// edge leaves no room over `lowest`. Which hat it is decides that alone, so a knot does not come and go with any
/// measure but its size.
fn knot_under(cover: Option<Hairline>, at: At, size: f64, lowest: f64) -> Option<At> {
    let Some(edge) = cover else {
        return Some(at);
    };
    let most = edge(at.lon.abs()) - 75.0 * size;
    (most >= lowest).then_some(At {
        lat: at.lat.min(most),
        ..at
    })
}

/// Where hair that is combed back is gathered: the place on an even skull that it is tied at.
pub(super) fn gathered(cut: &Hairdo) -> V3 {
    // thin plaits at the temples leave the hair loose: nothing is combed to them
    let place = places(cut).first().copied();
    let Some(at) = place.filter(|_| cut.tie != Tie::TemplePlaits) else {
        return [0.0, 0.0, -0.47];
    };
    let (s, c) = (at.lat * RAD).sin_cos();
    let y = 0.5 * s;
    let back = (1.0 - ((y - 0.1) / 0.402).powi(2)).max(0.05).sqrt();
    // two places are one gathering place at the back of the head
    let lon = match cut.tie {
        Tie::Tails | Tie::Buns | Tie::Plaits | Tie::Loops => 180.0,
        _ => at.lon,
    } * RAD;
    let wide = (c * 1.15).min(1.0);
    [
        0.392 * lon.sin() * back * wide,
        y,
        -0.032 + 0.442 * lon.cos() * back,
    ]
}

/// A band round the hair: a ring about the direction `along`, `wide` to the sides and `deep` across them.
fn band(scene: &mut Scene, b: &Build, at: V3, along: V3, out: V3, wide: f64, deep: f64) {
    let along = unit(along);
    let side = unit(cross(along, out));
    let up = unit(cross(side, along));
    let h = b.k.m.h;
    let sheet = Sheet::new(4.0, 12.0);
    let start = scene.surf("tie", b.mats.band, &sheet, |v, a, _, _| {
        let (s, c) = a.sin_cos();
        let full = 0.82 + 0.26 * (v * PI).sin();
        add(
            at,
            add(
                mul(along, (v - 0.5) * 0.06 * h),
                add(mul(side, s * wide * full), mul(up, c * deep * full)),
            ),
        )
    });
    face_out(scene, start, at);
}

/// Turns the slopes of a closed form away from its middle.
fn face_out(scene: &mut Scene, start: usize, middle: V3) {
    for vertex in &mut scene.vertices[start..] {
        let away = sub(vertex.place(), middle);
        if dot(vertex.slope.map(f64::from), away) < 0.0 {
            vertex.slope = vertex.slope.map(|x| -x);
        }
    }
}

/// What a load on the back presses flat and keeps short: how thick and how long a tail or a plait is under it beside
/// the usual.
fn loaded(b: &Build) -> f64 {
    if b.who.person.carry == Carry::None {
        1.0
    } else {
        0.72
    }
}

/// What hangs below the chin squares to the chest, though the head it is tied to is turned: a place `p` of the scene
/// that lies at the height `y` of the head, turned back about the neck.
fn squared(b: &Build, p: V3, y: f64) -> V3 {
    let pivot = b.at(0.0, -0.2, -0.08);
    let ahead = add(pivot, app(&b.k.f.head, [0.0, 0.0, 1.0]));
    let [fx, _, fz] = sub(b.lying.local(ahead), b.lying.local(pivot));
    let (s, c) = (-fx.atan2(fz) * step(-0.15, -0.6, y)).sin_cos();
    let (v, up) = (sub(p, pivot), b.up);
    let turned = add(
        add(mul(v, c), mul(cross(up, v), s)),
        mul(up, dot(up, v) * (1.0 - c)),
    );
    add(pivot, turned)
}

/// A path by the length gone along it, so that what is laid on it does not depend on how many points it is made of.
struct Along<'a> {
    path: &'a [V3],
    gone: Vec<f64>,
}

impl<'a> Along<'a> {
    fn new(path: &'a [V3]) -> Self {
        let mut gone = vec![0.0];
        for pair in path.windows(2) {
            gone.push(gone[gone.len() - 1] + len(sub(pair[1], pair[0])));
        }
        Along { path, gone }
    }

    fn long(&self) -> f64 {
        self.gone[self.gone.len() - 1]
    }

    /// The point of the path at a length from its first, and of anything else given point by point along it.
    fn of(&self, values: &[V3], s: f64) -> V3 {
        let last = self.path.len() - 1;
        let k = self.gone.partition_point(|g| *g <= s).clamp(1, last.max(1)) - 1;
        let d = self.gone[k + 1] - self.gone[k];
        let t = if d > 1e-12 {
            clamp((s - self.gone[k]) / d, 0.0, 1.0)
        } else {
            0.0
        };
        mixv(values[k], values[k + 1], t)
    }

    fn at(&self, s: f64) -> V3 {
        self.of(self.path, s)
    }

    /// `n` points at even lengths.
    fn even(&self, n: usize) -> Vec<V3> {
        (0..n)
            .map(|i| self.at(self.long() * i as f64 / (n - 1) as f64))
            .collect()
    }
}

/// The way the middle of a tail takes from where it is tied, in head coordinates: out of the head for a short way, then
/// down under its own weight.
fn fall_way(b: &Build, cut: &Hairdo, at: At, r: f64, over: bool) -> (Vec<V3>, V3) {
    const N: usize = 45;
    let n = normal(surface(b, cut, at));
    // over loose hair it is tied out on top of it, so that it and its band are seen
    let root = add(
        surface(b, cut, at),
        mul(n, if over { 0.9 * r } else { 0.0 }),
    );
    // tied on top it goes up out of the band and over in an arc
    let top = step(45.0, 70.0, at.lat);
    // tied high it stands off a little more before it falls; it never points out to the side
    let rise = match cut.tie {
        Tie::Tails | Tie::SideTail => 0.3,
        Tie::Plait | Tie::Plaits => 0.4,
        _ => 0.8,
    } * step(0.0, 55.0, at.lat);
    let mut dir = unit([n[0] * 0.35, n[1] * 0.5 + rise, n[2] - 0.35]);
    let ds = LAID / (N - 1) as f64;
    let mut p = sub(root, mul(n, 0.02));
    let mut way = Vec::with_capacity(N);
    let turn = 1.0 - (-ds / mix(0.11, 0.17, top)).exp();
    for i in 0..N {
        way.push(p);
        dir = unit(mixv(dir, [0.0, -1.0, 0.0], turn));
        let mut q = add(p, mul(dir, ds));
        // its middle is half its thickness from the head; near the root it is still coming out of the hair
        let clear = 1.04 + mix(1.9, 1.3, top) * r * step(0.0, 0.14, ds * (i + 1) as f64);
        q = outside(&b.skull, q, clear);
        // beside the ear it keeps behind it
        let beside =
            step(0.22, 0.32, q[0].abs()) * step(0.24, 0.14, q[1]) * step(-0.38, -0.26, q[1]);
        q[2] = q[2].min(mix(q[2], -0.13 - r, beside));
        // over loose hair it lies on top of it, not in it
        if over && q[1] < 0.15 {
            let floor = -0.6 - 1.3 * r - cut.wave.max(0.0);
            q[2] = q[2].min(mix(q[2], floor, step(0.15, -0.15, q[1])));
        }
        p = q;
    }
    (way, n)
}

/// The outward direction of a body that hangs along `way`: up where it leaves the head, away from the neck below. It
/// is taken across one fixed line at the side, so that it never turns over at once.
fn outs_of(way: &[V3], n: V3) -> Vec<V3> {
    let beside = unit(cross([0.0, 1.0, 0.0], [n[0], 0.0, n[2] - 0.001]));
    (0..way.len())
        .map(|i| {
            let last = way.len() - 1;
            let dir = unit(sub(way[(i + 1).min(last)], way[i.saturating_sub(1)]));
            unit(cross(dir, beside))
        })
        .collect()
}

/// Hair twisted into ropes, as it shows on what is tied: how far it is twisted, how wide the paint draws a rope in
/// units of `u`, and how many go round a tail of the usual thickness (13 at locks of 0.05, 9 at 0.07).
#[derive(Clone, Copy)]
struct Ropes {
    far: f64,
    wide: f64,
    round: f64,
}

fn ropes(cut: &Hairdo) -> Ropes {
    let lock = clamp(cut.lock, 0.02, 0.09);
    Ropes {
        far: clamp(cut.ropes, 0.0, 1.0),
        wide: ROPE * lock / 0.05,
        round: clamp((0.65 / lock).round(), 7.0, 16.0),
    }
}

/// The body of a tail: a full round mass along its way, narrower where it is tied, with a short taper to a closed end.
/// Of ropes it is a bunch of them, each standing a little out.
fn body(
    scene: &mut Scene,
    b: &Build,
    path: &[V3],
    ways: &[V3],
    [wide, root]: [f64; 2],
    id: f64,
    twist: Ropes,
) {
    let rows = path.len();
    let h = b.k.m.h;
    let frame = |r: usize| {
        let along = unit(sub(path[(r + 1).min(rows - 1)], path[r.saturating_sub(1)]));
        let side = unit(cross(along, ways[r]));
        [side, unit(cross(side, along))]
    };
    let width = |v: f64| {
        if v > 0.999 {
            0.0
        } else {
            let full = 1.0 - 0.38 * step(0.7, 1.0, v);
            let bunch = 1.0 - 0.35 * twist.far * step(0.65, 0.95, v);
            wide * mix(root, 1.0, step(0.0, 0.3, v)) * full * bunch
        }
    };
    let sheet = Sheet {
        rows_at: Some((0..rows).map(|r| r as f64 / (rows - 1) as f64).collect()),
        ..Sheet::new(
            0.0,
            if twist.far > 0.0 {
                2.0 * twist.round
            } else {
                9.0
            },
        )
    };
    let start = scene.surf("hair tail", b.mats.mane, &sheet, |v, a, r, _| {
        let [side, out] = frame(r);
        let (s, c) = a.sin_cos();
        // two soft folds along it, so that it is no smooth pipe
        let fold = 0.09 * (3.0 * a + 4.0 * v).sin();
        let rope = 0.11 * (twist.round * (a + PI) - PI).cos();
        let k = width(v) * (1.0 + mix(fold, rope, twist.far));
        add(path[r], add(mul(side, s * k), mul(out, c * k * 0.82)))
    });
    let across = TAU * wide / (BUNDLE * h);
    let cols = (scene.vertices.len() - start) / rows;
    for (i, vertex) in scene.vertices[start..].iter_mut().enumerate() {
        let (r, c) = (i / cols, i % cols);
        let [_, out] = frame(r);
        let middle = path[r];
        let mut slope = vertex.slope.map(f64::from);
        if dot(slope, sub(vertex.place(), middle)) < 0.0 {
            slope = mul(slope, -1.0);
        }
        // it takes some of the light as one with the head it hangs from
        vertex.slope = unit(mixv(slope, out, 0.25)).map(|x| x as f32);
        let share = c as f64 / (cols - 1) as f64;
        let u = if twist.far > 0.0 {
            // whole ropes go round it
            twist.wide * (id + share * twist.round)
        } else {
            id * 64.0 + share * across
        };
        vertex.on = [u as f32, (r as f64 / (rows - 1) as f64) as f32];
    }
}

/// From under a hat the two of a pair hang behind the shoulders: farther back the lower they are, so that neither turns
/// out at the nape. `much`: how far that goes, 0 to 1.
fn behind_shoulders(way: &mut [V3], r: f64, much: f64) {
    let root = way[0][1];
    for q in way {
        let back = q[2].min(-0.4 - r);
        q[2] = mix(q[2], back, much * step(root, root - 0.35, q[1]));
    }
}

/// The way of a tail from where it is tied, in the scene, as long as anything hangs: its points and which way is
/// outward at each. `r`: half its thickness, in head heights; `behind`: how far it is drawn behind the shoulders.
fn tail_way(b: &Build, cut: &Hairdo, at: At, r: f64, over: bool, behind: f64) -> [Vec<V3>; 2] {
    let h = b.k.m.h;
    let front = to_front(cut);
    let (mut way, n) = if front {
        (front_way(b, cut, at, r), normal(surface(b, cut, at)))
    } else {
        fall_way(b, cut, at, r, over)
    };
    if behind > 0.0 && !front {
        behind_shoulders(&mut way, r, behind);
    }
    let outs = outs_of(&way, n);
    let pts: Vec<V3> = way.iter().map(|p| squared(b, free(b, *p), p[1])).collect();
    let outs: Vec<V3> = outs.iter().map(|u| app(&b.k.f.head, *u)).collect();
    [laid_on(b, &pts, r * h * 0.95 + 0.006), outs]
}

/// A way laid out of the clothes. What one point must give way, its neighbours give too, a little less the further
/// they are: so no single point jumps out when a measure changes by little.
fn laid_on(b: &Build, way: &[V3], gap: f64) -> Vec<V3> {
    const NEAR: usize = 3;
    let last = way.len() - 1;
    let need: Vec<V3> = way
        .iter()
        .map(|p| sub(b.lying.press(*p, gap), *p))
        .collect();
    let around = |i: usize, n: usize| i.saturating_sub(n)..=(i + n).min(last);
    let most: Vec<f64> = (0..=last)
        .map(|i| around(i, NEAR).map(|k| len(need[k])).fold(0.0, f64::max))
        .collect();
    (0..=last)
        .map(|i| {
            let toward = around(i, 2 * NEAR).fold([0.0; 3], |sum, k| add(sum, need[k]));
            if len(toward) < 1e-9 {
                return way[i];
            }
            let span = around(i, NEAR);
            let many = span.clone().count() as f64;
            let out = span.map(|k| most[k]).sum::<f64>() / many;
            add(way[i], mul(unit(toward), out))
        })
        .collect()
}

/// A tail of hair: one full body from where it is tied, which parts into two points at its end, or into its ropes.
fn tail(scene: &mut Scene, b: &Build, cut: &Hairdo, at: At, over: bool, behind: f64, seed: f64) {
    let Own {
        long, thick, side, ..
    } = own(cut);
    let h = b.k.m.h;
    let long = long * loaded(b);
    // a short tail is no thick brush
    let r = 0.104 * thick * mix(0.7, 1.0, step(0.1, 0.7, long)) * loaded(b);
    let top = if to_front(cut) {
        0.0
    } else {
        step(45.0, 70.0, at.lat)
    };
    let twist = ropes(cut);
    let [path, ways] = tail_way(b, cut, at, r, over, behind);
    let count = 16;
    // evening the way out may not cut into a shoulder
    let along = Along::new(&path);
    let hangs = (long * h).min(along.long());
    let spot = |i: usize| hangs * i as f64 / (count - 1) as f64;
    let outward: Vec<V3> = (0..count).map(|i| unit(along.of(&ways, spot(i)))).collect();
    let path: Vec<V3> = (0..count)
        .map(|i| along.at(spot(i)))
        .map(|p| b.lying.press(p, r * h * 0.85))
        .collect();
    let ways = outward;
    // on top of the head it is drawn in tighter by its band
    let narrow = mix(0.76, 0.55, top);
    body(scene, b, &path, &ways, [r * h, narrow], seed, twist);
    if twist.far > 0.0 {
        rope_ends(scene, b, &path, &ways, r * h, seed, twist);
    }
    // the end parts: two points that begin inside it and go a little aside
    let points = if twist.far < 1.0 {
        [-1.0, 1.0]
    } else {
        [0.0; 2]
    };
    for (j, aside) in points.into_iter().enumerate().filter(|_| twist.far < 1.0) {
        let from = 10;
        let lock: Vec<V3> = (from..count)
            .map(|k| {
                let along = unit(sub(path[(k + 1).min(count - 1)], path[k - 1]));
                let across = unit(cross(along, ways[k]));
                let t = (k - from) as f64 / (count - 1 - from) as f64;
                let p = add(
                    path[k],
                    mul(across, aside * side * r * h * (0.25 + 0.22 * t)),
                );
                // the one goes further than the other
                add(p, mul(along, t * r * h * (0.2 + 0.3 * j as f64)))
            })
            .collect();
        let shape = Shape {
            wide: r * h * 0.5 * (1.0 - twist.far),
            head: h,
            thick: 0.7,
            blunt: 0.0,
            merged: 0.25,
            id: seed + 1.0 + j as f64,
            kind: 0.0,
        };
        let lock: Vec<V3> = lock
            .iter()
            .zip(&ways[from..])
            .map(|(p, out)| sub(*p, mul(*out, r * h * 0.3)))
            .collect();
        clump(scene, "hair tail", b.mats.mane, &lock, &ways[from..], shape);
    }
    let root = if over { 1.15 } else { mix(0.9, 0.7, top) } * r * h;
    band(
        scene,
        b,
        path[1],
        sub(path[2], path[0]),
        ways[1],
        root,
        root * 0.86,
    );
}

/// The ends of a tail of ropes: each goes its own way out of the bunch and as far as it grew.
fn rope_ends(
    scene: &mut Scene,
    b: &Build,
    path: &[V3],
    ways: &[V3],
    wide: f64,
    seed: f64,
    twist: Ropes,
) {
    const ENDS: usize = 5;
    let count = path.len();
    let from = count * 2 / 3;
    for j in 0..ENDS {
        let (s, c) = (TAU * (j as f64 + 0.3) / ENDS as f64).sin_cos();
        // the one hangs further than the next
        let more = [0.55, 0.1, 0.8, 0.3, 0.65][j];
        let pts: Vec<V3> = (from..count)
            .map(|k| {
                let along = unit(sub(path[(k + 1).min(count - 1)], path[k - 1]));
                let side = unit(cross(along, ways[k]));
                let out = cross(side, along);
                let t = (k - from) as f64 / (count - 1 - from) as f64;
                let aside = add(mul(side, s), mul(out, c * 0.82));
                let p = add(path[k], mul(aside, wide * (0.35 + 0.65 * t)));
                add(p, mul(along, t * t * wide * more * 1.5))
            })
            .collect();
        let shape = Shape {
            wide: wide * 0.25 * twist.far,
            head: b.k.m.h,
            thick: 0.85,
            blunt: 0.45,
            merged: 0.0,
            id: seed + 4.0 + j as f64,
            kind: 0.0,
        };
        clump(scene, "hair tail", b.mats.mane, &pts, &ways[from..], shape);
    }
}

/// A tail bound along its length: the band goes round it in slanting turns from its root down three quarters of it,
/// the hair bulges between two turns and under the last one spreads in a short tuft.
fn bound_tail(scene: &mut Scene, b: &Build, cut: &Hairdo, at: At) {
    /// How far along the tail one turn of the band is from the next, and half the width of the band, in head heights.
    const PITCH: f64 = 0.15;
    const BAND: f64 = 0.026;
    let Own { long, thick, .. } = own(cut);
    let h = b.k.m.h;
    let long = long * loaded(b);
    let r = 0.074 * thick * mix(0.75, 1.0, step(0.1, 0.7, long)) * loaded(b);
    let [path, ways] = tail_way(b, cut, at, r, false, 0.0);
    let along = Along::new(&path);
    let hangs = (long * h).min(along.long());
    let bound = 0.75 * hangs;
    let place = |s: f64| {
        b.lying
            .press(along.at(clamp(s, 0.0, along.long())), r * h * 0.85)
    };
    // the middle at a length from the root, and across it to the side and outward
    let frame = |s: f64| {
        let d = 0.04 * h;
        let ahead = unit(sub(place(s + d), place((s - d).max(0.0))));
        let side = unit(cross(ahead, unit(along.of(&ways, s))));
        (place(s), side, unit(cross(side, ahead)))
    };
    let radius = |s: f64| {
        let narrow = mix(0.72, 1.0, step(0.0, 0.2 * h, s));
        r * h * narrow * (1.0 - 0.28 * step(0.3, 1.0, s / bound.max(1e-9)))
    };
    // how far round a turn a place lies: 0 under the band
    let phase = |s: f64, a: f64| TAU * s / (PITCH * h) - a;
    let around = |s: f64, a: f64, k: f64| {
        let (middle, side, out) = frame(s);
        let (sa, ca) = a.sin_cos();
        add(middle, add(mul(side, sa * k), mul(out, ca * k * 0.85)))
    };
    let twist = ropes(cut);
    // the hair, to a little under the last turn
    let end = bound + 0.03 * h;
    let rows = 4 + (end / (PITCH * h) * 6.0).ceil() as usize;
    let sheet = Sheet {
        rows_at: Some((0..rows).map(|i| i as f64 / (rows - 1) as f64).collect()),
        ..Sheet::new(0.0, 12.0)
    };
    let start = scene.surf("hair tail", b.mats.mane, &sheet, |v, a, _, _| {
        let s = v * end;
        let bulge = (0.5 * phase(s, a)).sin().powi(2);
        let k = if v > 0.999 { 0.0 } else { radius(s) };
        around(s, a, k * (0.86 + 0.24 * bulge))
    });
    let cols = (scene.vertices.len() - start) / rows;
    let across = if twist.far > 0.0 {
        twist.wide * twist.round
    } else {
        TAU * r / BUNDLE
    };
    for (i, vertex) in scene.vertices[start..].iter_mut().enumerate() {
        let (row, c) = (i / cols, i % cols);
        let (middle, ..) = frame(end * row as f64 / (rows - 1) as f64);
        if dot(vertex.slope.map(f64::from), sub(vertex.place(), middle)) < 0.0 {
            vertex.slope = vertex.slope.map(|x| -x);
        }
        let u = 40.0 * twist.wide + c as f64 / (cols - 1) as f64 * across;
        vertex.on = [u as f32, (row as f64 / (rows - 1) as f64) as f32];
    }
    // the band: one strip wound down it, which grows as the tail does
    let turns = bound / (PITCH * h);
    let steps = (turns * 14.0).ceil().max(4.0) as usize;
    let sheet = Sheet {
        rows_at: Some((0..=steps).map(|i| i as f64 / steps as f64).collect()),
        ..Sheet::new(0.0, 4.0)
    };
    let wound = |v: f64| (v * bound, TAU * v * turns);
    let start = scene.surf("tie", b.mats.band, &sheet, |v, a, _, _| {
        let (s, angle) = wound(v);
        let w = a / PI;
        let s = (s + w * BAND * h).max(0.0);
        around(s, angle, radius(s) * (0.93 + 0.1 * (1.0 - w * w)))
    });
    let cols = (scene.vertices.len() - start) / (steps + 1);
    for (i, vertex) in scene.vertices[start..].iter_mut().enumerate() {
        let (middle, ..) = frame(wound((i / cols) as f64 / steps as f64).0);
        if dot(vertex.slope.map(f64::from), sub(vertex.place(), middle)) < 0.0 {
            vertex.slope = vertex.slope.map(|x| -x);
        }
    }
    // a whole turn closes it above and below
    for s in [0.05 * h, bound] {
        let (middle, _, out) = frame(s);
        let ahead = sub(place(s + 0.04 * h), place((s - 0.04 * h).max(0.0)));
        let k = radius(s) * 0.98;
        band(scene, b, middle, ahead, out, k, k * 0.85);
    }
    // the tuft
    let many = if twist.far > 0.5 { 7 } else { 5 };
    for j in 0..many {
        let angle = TAU * j as f64 / many as f64;
        let more = [1.0, 0.82, 0.94, 0.75, 0.9, 0.8, 0.88][j];
        let pts: Vec<V3> = (0..5)
            .map(|i| {
                let t = i as f64 / 4.0;
                let s = bound + (hangs - bound) * t * more;
                around(s, angle, radius(bound) * (0.45 + 0.75 * t.sqrt()))
            })
            .collect();
        let outs: Vec<V3> = (0..5)
            .map(|_| {
                let (middle, ..) = frame(bound);
                unit(sub(around(bound, angle, r * h), middle))
            })
            .collect();
        let shape = Shape {
            wide: r * h * mix(0.62, 0.4, twist.far),
            head: h,
            thick: 0.75,
            blunt: 0.35 * twist.far,
            merged: 0.2,
            id: 60.0 + j as f64,
            kind: 0.0,
        };
        clump(scene, "hair tail", b.mats.mane, &pts, &outs, shape);
    }
}

/// A knot of hair: a full round mass with the hair wound round it from its crown, sunk into the mass on the head.
fn knot(scene: &mut Scene, b: &Build, cut: &Hairdo, at: At, size: f64) {
    let Own { thick, side, .. } = own(cut);
    let h = b.k.m.h;
    let r = size * thick.powf(0.75);
    let root = surface(b, cut, at);
    let n = normal(root);
    let middle = add(root, mul(n, r * 0.45));
    let e1 = unit(cross([side, 0.0, 0.0], n));
    let e1 = mul(e1, side);
    let e2 = cross(n, e1);
    let rows = 11.0;
    let cols = if ropes(cut).far > 0.0 { 40.0 } else { 26.0 };
    let sheet = Sheet {
        v: [0.0, 0.78],
        ..Sheet::new(rows, cols)
    };
    // two coils that go round the knot from its crown to its foot
    let coil = |v: f64, a: f64| 2.0 * side * a - v * 13.0;
    // of ropes it is wound of more of them, narrower, with deeper creases between
    let twist = ropes(cut);
    let wound = |v: f64, a: f64| 5.0 * side * a - v * 17.0;
    let groove = |turn: f64| (0.5 + 0.5 * turn.cos()).powi(3);
    let start = scene.surf("hair knot", b.mats.mane, &sheet, |v, a, _, _| {
        let (s, c) = (v * PI).sin_cos();
        let deep = mix(
            0.17 * groove(coil(v, a)),
            0.24 * groove(wound(v, a)),
            twist.far,
        );
        let k = r * (1.04 - deep * step(0.02, 0.2, v));
        let (sa, ca) = a.sin_cos();
        let p = add(
            middle,
            add(
                mul(n, c * k * 0.82),
                add(mul(e1, ca * s * k), mul(e2, sa * s * k)),
            ),
        );
        free(b, p)
    });
    let centre = free(b, middle);
    face_out_soft(scene, start, centre);
    for vertex in &mut scene.vertices[start..] {
        let [a, v] = vertex.on.map(f64::from);
        let phase = coil(v, a * RAD);
        // across the coil the strands are counted; along it the share of the way round
        let u = phase * r / BUNDLE / 4.0 + 7.0;
        let u = if twist.far > 0.0 {
            twist.wide * (wound(v, a * RAD) / TAU + 0.5)
        } else {
            u
        };
        vertex.on = [u as f32, (PLAIN + (a + 180.0) / 360.0) as f32];
    }
    let base = free(b, add(root, mul(n, r * 0.12)));
    let out = app(&b.k.f.head, e2);
    let along = app(&b.k.f.head, n);
    if cut.tie != Tie::HalfBun {
        band(scene, b, base, along, out, r * h * 0.9, r * h * 0.9);
    }
}

/// Turns slopes that point into a form outward again, where the grid's own sense is the other way round.
fn face_out_soft(scene: &mut Scene, start: usize, middle: V3) {
    let turned = scene.vertices[start..]
        .iter()
        .map(|v| dot(v.slope.map(f64::from), sub(v.place(), middle)))
        .sum::<f64>()
        < 0.0;
    if turned {
        for vertex in &mut scene.vertices[start..] {
            vertex.slope = vertex.slope.map(|x| -x);
        }
    }
}

/// One link of a plait: a full pointed lobe that goes down and across, from one edge to the middle.
struct Link {
    at: V3,
    long: V3,
    wide: V3,
    deep: V3,
    size: [f64; 3],
    id: f64,
}

fn link(scene: &mut Scene, mat: usize, link: &Link, [rows, cols]: [f64; 2]) {
    let sheet = Sheet::new(rows, cols);
    let [l, w, d] = link.size;
    let start = scene.surf("hair plait", mat, &sheet, |v, a, _, _| {
        let (s, c) = (v * PI).sin_cos();
        // full in its upper half, drawn to a point below
        let s = s * (1.0 - 0.25 * step(0.55, 1.0, v));
        let (sa, ca) = a.sin_cos();
        add(
            link.at,
            add(
                mul(link.long, -c * l),
                add(mul(link.wide, sa * s * w), mul(link.deep, ca * s * d)),
            ),
        )
    });
    face_out_soft(scene, start, link.at);
    for vertex in &mut scene.vertices[start..] {
        let [a, v] = vertex.on.map(f64::from);
        let u = link.id * 17.0 + (a + 180.0) / 360.0 * 6.0;
        vertex.on = [u as f32, (0.04 + 0.92 * v) as f32];
    }
}

/// A plait along a path; `ring`: it goes round the head instead of hanging. `r` is half its width in head heights,
/// `turns` how often its strands change over along it: it has four links to a turn.
pub fn plait(scene: &mut Scene, b: &Build, path: &[V3], r: f64, turns: f64, ring: bool) {
    let most = clamp(turns * 4.0, 3.0, 44.0);
    braid(scene, b, path, r, [0.0, most], ring, Lies::Free, None);
}

/// How a plait that hangs meets the body.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lies {
    /// As it falls, and it follows the head.
    Free,
    /// Down the back: it squares to the chest.
    Back,
    /// To the front: it squares to the chest and keeps to its way over the shoulder.
    Front,
    /// As `Front`, and on top of the loose hair that is laid already.
    Over,
    /// Along the path as it is given, which holds it where it is, and ends where it began: it has no loose end.
    Laid,
}

/// The same, met with the body as told and cut to hang `hangs` head heights, if not the whole path. A link begins every `spacing` head heights from the root, or further apart
/// where that would make more than `most` of them; the last grows from nothing as the plait grows longer, so that no
/// link moves or turns over at once.
#[allow(clippy::too_many_arguments)]
fn braid(
    scene: &mut Scene,
    b: &Build,
    path: &[V3],
    r: f64,
    [spacing, most]: [f64; 2],
    ring: bool,
    lies: Lies,
    hangs: Option<f64>,
) {
    const N: usize = 96;
    let mid = Along::new(path).even(N);
    let (h, head) = (b.k.m.h, b.k.f.head);
    let line: Vec<V3> = if ring {
        mid.iter().map(|p| place(b, *p)).collect()
    } else if lies == Lies::Laid {
        let pts: Vec<V3> = mid.iter().map(|p| free(b, *p)).collect();
        laid_on(b, &pts, r * h * 0.8)
    } else {
        let pts: Vec<V3> = mid
            .iter()
            .map(|p| {
                let at = free(b, *p);
                if lies != Lies::Free {
                    squared(b, at, p[1])
                } else {
                    at
                }
            })
            .collect();
        // finer than the links, so that the way is smooth where it is pushed out
        let pts = Along::new(&pts).even(N);
        let laid = Along::new(&laid_on(b, &pts, r * h * 0.85 + 0.006)).even(N);
        let laid = laid_on(b, &laid, r * h * 0.8);
        match lies {
            Lies::Over => clear_of(scene, b, laid, r * h, "hair"),
            // the neck is no clothes: a way to the front keeps off it by itself
            Lies::Front => clear_of(scene, b, laid, r * h, "neck"),
            _ => laid,
        }
    };
    let outward: Vec<V3> = mid.iter().map(|p| app(&head, normal(*p))).collect();
    let along_line = Along::new(&line);
    let long = hangs.map_or(along_line.long(), |x| (x * h).min(along_line.long()));
    let gap = (spacing * h).max(long / most).max(1e-6);
    let count = (long / gap - 1e-9).ceil().max(1.0) as usize;
    // the link whose middle lies at a length along the plait
    let link_at = |i: usize| {
        let s_at = (gap * (i as f64 + 0.5)).min(long);
        let t = s_at / long.max(1e-9);
        let along = unit(sub(
            along_line.at((s_at + 0.5 * gap).min(long)),
            along_line.at((s_at - 0.5 * gap).max(0.0)),
        ));
        let at = along_line.at(s_at);
        let held = unit(along_line.of(&outward, s_at));
        let out = if ring || lies == Lies::Laid {
            held
        } else {
            let lean = unit(sub(at, b.lying.lean(at)));
            // where it leaves the head, it faces out of the head
            unit(mixv(held, lean, step(0.0, 0.3, t)))
        };
        let side = unit(cross(along, out));
        let out = unit(cross(side, along));
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        let whole = ring || lies == Lies::Laid;
        let q = r * h * if whole { 1.0 } else { 1.0 - 0.22 * t };
        let lean = unit(add(along, mul(side, -s * 0.85)));
        Link {
            at: add(at, add(mul(side, s * q * 0.3), mul(out, q * 0.1))),
            long: lean,
            wide: unit(cross(out, lean)),
            deep: out,
            size: [(gap * 1.55).max(q * 1.1), q * 0.74, q * 0.64],
            id: i as f64,
        }
    };
    for i in 0..count {
        let mut one = link_at(i);
        // the last comes out of the one before it as there is room for it: nothing appears or turns at once
        let grown = clamp((long - gap * i as f64) / gap, 0.0, 1.0);
        if i > 0 && grown < 1.0 {
            let was = link_at(i - 1);
            one = Link {
                at: mixv(was.at, one.at, grown),
                long: unit(mixv(was.long, one.long, grown)),
                wide: unit(mixv(was.wide, one.wide, grown)),
                deep: unit(mixv(was.deep, one.deep, grown)),
                size: mixv(was.size, one.size, grown),
                id: one.id,
            };
        }
        // a thin plait is a few dots wide: its links are made of less
        let fine = if lies == Lies::Over {
            [4.0, 4.0]
        } else {
            [5.0, 6.0]
        };
        link(scene, b.mats.mane, &one, fine);
    }
    if !ring && lies != Lies::Laid {
        let end = along_line.at(long);
        let along = unit(sub(end, along_line.at((long - gap).max(0.0))));
        plait_end(scene, b, end, along, r);
    }
}

/// Brings a way out from the body until it lies on what is there of a part (the loose hair, the neck), so that what
/// follows it is not lost in it. `r`: half the width of what is laid on it. The root stays where it is.
fn clear_of(scene: &Scene, b: &Build, way: Vec<V3>, r: f64, part: &str) -> Vec<V3> {
    let h = b.k.m.h;
    let name = format!("{}{part}", scene.prefix);
    let Some(part) = scene.parts.iter().position(|p| *p == name) else {
        return way;
    };
    let there: Vec<V3> = scene
        .triangles
        .iter()
        .filter(|t| usize::from(t.part) == part)
        .flat_map(|t| t.of.map(|i| scene.vertices[i as usize].place()))
        .collect();
    let (near, far) = (r + 0.012 * h, r + 0.05 * h);
    let outward: Vec<V3> = way
        .iter()
        .map(|p| unit(sub(*p, b.lying.lean(*p))))
        .collect();
    let need: Vec<f64> = way
        .iter()
        .zip(&outward)
        .map(|(p, out)| {
            there.iter().fold(0.0, |most: f64, v| {
                let q = sub(*v, *p);
                let along = dot(q, *out);
                let aside = dot(q, q) - along * along;
                if aside >= far * far || along > 0.3 * h {
                    return most;
                }
                let weight = 1.0 - step(near, far, aside.max(0.0).sqrt());
                most.max(weight * (along + 0.75 * r))
            })
        })
        .collect();
    // no step in it: as far out as its neighbours ask, and even between them
    let last = way.len() - 1;
    let around = |i: usize, n: usize| i.saturating_sub(n)..=(i + n).min(last);
    let most: Vec<f64> = (0..=last)
        .map(|i| around(i, 4).map(|k| need[k]).fold(0.0, f64::max))
        .collect();
    let along = Along::new(&way);
    (0..=last)
        .map(|i| {
            let span = around(i, 4);
            let many = span.clone().count() as f64;
            let out = span.map(|k| most[k]).sum::<f64>() / many;
            add(
                way[i],
                mul(outward[i], out * step(0.0, 0.14 * h, along.gone[i])),
            )
        })
        .collect()
}

/// The way of a thin plait from a temple, in head coordinates: on the side of the head down before the ear and beside
/// the jaw, then before the shoulder and down the chest.
fn temple_way(b: &Build, cut: &Hairdo, at: At, r: f64) -> Vec<V3> {
    let root = surface(b, cut, at);
    let start = add(root, mul(normal(root), 0.4 * r));
    let s = if at.lon >= 0.0 { 1.0 } else { -1.0 };
    let way = [
        start,
        [
            s * (start[0].abs() + 0.025),
            start[1] - 0.15,
            0.5 * start[2] + 0.06,
        ],
        [s * 0.27, -0.4, 0.11],
        [s * 0.24, -0.68, 0.27],
        [s * 0.2, -0.95, 0.42],
        [s * 0.17, -1.5, 0.42],
    ];
    let way: Vec<V3> = smooth_path(&way, 16)
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            if i == 0 {
                p
            } else {
                outside(&b.skull, p, 1.05 + r)
            }
        })
        .collect();
    Along::new(&as_far(&way, LAID)).even(45)
}

/// Where a plait before an ear begins under a hat: at the hat's edge if that is lower; none where the hat comes down
/// past the hair before the ear.
fn before_ear(cut: &Hairdo, at: At, cover: Option<Hairline>) -> Option<At> {
    let Some(edge) = cover else {
        return Some(at);
    };
    let d = at.lon.abs();
    let most = edge(d) - 4.0;
    (most >= low(cut, d) + 1.0).then_some(At {
        lat: at.lat.min(most),
        ..at
    })
}

/// A thin plait from a temple, over the loose hair; none where no hair is rooted.
fn temple_plait(scene: &mut Scene, b: &Build, cut: &Hairdo, at: At, cover: Option<Hairline>) {
    let Own { long, thick, .. } = own(cut);
    // no lower than a little over the hairline, where there is hair to begin from
    let d = at.lon.abs();
    let at = At {
        lat: at.lat.max(low(cut, d) + 5.0).min(45.0),
        ..at
    };
    let Some(at) = before_ear(cut, at, cover) else {
        return;
    };
    // thinner at the edge of what grows
    let grows = step(0.0, 5.0, inside(cut, d, at.lat));
    if grows < 0.3 {
        return;
    }
    let r = 0.037 * thick * grows;
    let way = temple_way(b, cut, at, r);
    // thin links that are drawn far apart read as crosses: as many as the length takes
    let links = [r * 1.25, 80.0];
    braid(scene, b, &way, r, links, false, Lies::Over, Some(long));
}

/// The band at the end of a plait and the tuft below it.
fn plait_end(scene: &mut Scene, b: &Build, end: V3, along: V3, r: f64) {
    let h = b.k.m.h;
    let out = unit(sub(end, b.lying.lean(end)));
    let q = r * h * 0.65;
    band(scene, b, end, along, out, q * 0.62, q * 0.55);
    let pts: Vec<V3> = [0.0, 0.3, 0.65, 1.0]
        .iter()
        .map(|t| {
            let down = add(mul(along, 1.0 - 0.6 * t), mul(b.up, -0.6 * t));
            add(end, mul(unit(down), t * r * h * 2.1))
        })
        .collect();
    let outs = [out; 4];
    let shape = Shape {
        wide: r * h * 0.62,
        head: h,
        thick: 0.6,
        blunt: 0.0,
        merged: 0.2,
        id: 77.0,
        kind: PLAIN,
    };
    clump(scene, "hair plait", b.mats.mane, &pts, &outs, shape);
}

/// A path as far as `long` from its first point; past its last point it goes on straight down.
fn as_far(points: &[V3], long: f64) -> Vec<V3> {
    let mut out = vec![points[0]];
    let mut left = long;
    for pair in points.windows(2) {
        let d = len(sub(pair[1], pair[0]));
        if d >= left {
            out.push(mixv(pair[0], pair[1], left / d.max(1e-9)));
            return out;
        }
        left -= d;
        out.push(pair[1]);
    }
    let end = points[points.len() - 1];
    out.push([end[0], end[1] - left, end[2]]);
    out
}

/// The way to the front, in head coordinates: from behind and under the ear down against the neck, over the shoulder
/// and down the chest.
fn front_way(b: &Build, cut: &Hairdo, at: At, r: f64) -> Vec<V3> {
    let root = surface(b, cut, at);
    let start = add(root, mul(normal(root), 0.015));
    let s = if at.lon >= 0.0 { 1.0 } else { -1.0 };
    let beside = 0.17 + 0.7 * r;
    let way = [
        start,
        [s * (beside + 0.02), start[1] - 0.17, start[2] + 0.1],
        [s * beside, -0.48, 0.08],
        [s * 0.23, -0.67, 0.27],
        [s * 0.19, -0.95, 0.42],
        [s * 0.16, -1.5, 0.42],
    ];
    // nowhere nearer to the head and the neck than half its thickness
    let way: Vec<V3> = smooth_path(&way, 16)
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            if i == 0 {
                p
            } else {
                let neck = step(-0.2, -0.4, p[1]) * step(-0.9, -0.65, p[1]);
                outside(&b.skull, p, 1.06 + r * (1.0 + 3.0 * neck))
            }
        })
        .collect();
    Along::new(&as_far(&way, LAID)).even(45)
}

/// The plaits that hang. Down the back a plait falls by the same weight as a tail (`fall_way`); to the front it goes
/// from behind the ear down over the shoulder.
fn hanging_plait(
    scene: &mut Scene,
    b: &Build,
    cut: &Hairdo,
    at: At,
    r: f64,
    most: f64,
    behind: bool,
) {
    let long = own(cut).long * loaded(b);
    let front = to_front(cut);
    let mut way = if front {
        front_way(b, cut, at, r)
    } else {
        fall_way(b, cut, at, r, false).0
    };
    if behind && !front {
        behind_shoulders(&mut way, r, 1.0);
    }
    // no more links than the plaits of one head may cost
    let lies = if front { Lies::Front } else { Lies::Back };
    let links = [r * 0.95 * loaded(b), most];
    braid(
        scene,
        b,
        &way,
        r * loaded(b),
        links,
        false,
        lies,
        Some(long),
    );
}

/// The least a place at the height `y` and `z` to the front must be to the side of the middle to be out of the head.
fn beside_head(b: &Build, y: f64, z: f64) -> f64 {
    let (mut within, mut without) = (0.0, 0.6);
    for _ in 0..20 {
        let x = (within + without) / 2.0;
        if outside(&b.skull, [x, y, z], 1.0) == [x, y, z] {
            without = x;
        } else {
            within = x;
        }
    }
    without
}

/// A plait before an ear that hangs beside the cheek, turns and goes back up behind itself to where it began, where a
/// band holds both its ends.
fn looped(scene: &mut Scene, b: &Build, cut: &Hairdo, at: At, cover: Option<Hairline>) {
    let Own { long, thick, .. } = own(cut);
    let h = b.k.m.h;
    let d = at.lon.abs();
    let s = if at.lon >= 0.0 { 1.0 } else { -1.0 };
    // no lower than a little over the hairline, where there is hair to begin from
    let at = At {
        lat: at.lat.max(low(cut, d) + 4.0).min(40.0),
        ..at
    };
    let Some(at) = before_ear(cut, at, cover) else {
        return;
    };
    let grows = step(0.0, 5.0, inside(cut, d, at.lat));
    if grows < 0.3 {
        return;
    }
    let r = 0.052 * thick * grows;
    let root = surface(b, cut, at);
    let root = add(root, mul(normal(root), 0.6 * r));
    // how far down it hangs: short by the ear at 0.3, to the collar at 1, and hardly further after
    let drop = 0.75 * (1.0 - (-long / 0.6).exp());
    // half the way between its two strands, before the ear
    let apart = 1.45 * r;
    let middle = 0.025 + r + apart;
    const N: usize = 24;
    let foot = root[1] - drop + apart;
    let height = |i: usize| mix(root[1], foot, i as f64 / (N - 1) as f64);
    // out of the head all the way down, and below the widest of it straight on
    let mut reach: f64 = 0.0;
    let out: Vec<f64> = (0..N)
        .map(|i| {
            let y = height(i);
            let need = beside_head(b, y, middle).max(beside_head(b, y, middle - apart));
            reach = reach.max(need + 0.85 * r);
            reach
        })
        .collect();
    let strand = |i: usize, way: f64| {
        let y = height(i);
        // the two begin as one at the root
        let open = step(0.0, 0.6, (root[1] - y) / drop.max(1e-9));
        let x = mix(root[0].abs(), out[i], step(0.0, 0.14, root[1] - y));
        let z = mix(root[2], middle + way * apart, open);
        [s * x, y, z]
    };
    let mut path: Vec<V3> = (0..N).map(|i| strand(i, 1.0)).collect();
    let [down, up] = [path[N - 1], strand(N - 1, -1.0)];
    for k in 1..8 {
        let (sa, ca) = (PI * f64::from(k) / 8.0).sin_cos();
        path.push([
            mix(down[0], up[0], (1.0 - ca) / 2.0),
            foot - apart * sa,
            (down[2] + up[2]) / 2.0 + ca * (down[2] - up[2]) / 2.0,
        ]);
    }
    path.extend((0..N).rev().map(|i| strand(i, -1.0)));
    let links = [r * 0.95, 60.0];
    braid(scene, b, &path, r, links, false, Lies::Laid, None);
    let knot = free(b, strand(1, 0.0));
    let along = sub(knot, free(b, strand(4, 0.0)));
    let out = app(&b.k.f.head, [s, 0.0, 0.0]);
    band(scene, b, knot, along, out, r * h * 1.15, r * h * 1.15);
}

/// One knot over an ear, and an end that hangs out of it where the hair is long enough to leave one.
fn side_knot(scene: &mut Scene, b: &Build, cut: &Hairdo, at: At) {
    let Own { long, thick, .. } = own(cut);
    let h = b.k.m.h;
    knot(scene, b, cut, at, 0.175);
    let grown = step(0.3, 0.5, long);
    if grown <= 0.0 {
        return;
    }
    let size = 0.175 * thick.powf(0.75);
    let r = 0.072 * thick * grown;
    let s = if at.lon >= 0.0 { 1.0 } else { -1.0 };
    let root = surface(b, cut, at);
    let start = add(root, mul(normal(root), 0.9 * size));
    // out of the foot of the knot, back of the ear and down beside the neck
    let way = [
        start,
        [start[0] + s * 0.03, start[1] - 0.9 * size, start[2]],
        [s * 0.49, -0.12, -0.02],
        [s * 0.4, -0.42, 0.0],
        [s * 0.34, -0.7, 0.06],
        [s * 0.34, -1.4, 0.1],
    ];
    let hangs = grown * (0.25 + 0.75 * (long - 0.3));
    for j in 0..3 {
        let aside = f64::from(j) - 1.0;
        let smooth = smooth_path(&way, 12);
        let line = as_far(&smooth, hangs * (1.0 - 0.14 * aside.abs()));
        let line = Along::new(&line).even(9);
        let pts: Vec<V3> = line
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let t = i as f64 / 8.0;
                let p = add(*p, [0.0, 0.0, aside * r * (0.3 + 0.8 * t)]);
                let p = if i == 0 {
                    p
                } else {
                    outside(&b.skull, p, 1.04 + r)
                };
                free(b, mixv(start, p, grown))
            })
            .collect();
        let pts = laid_on(b, &pts, r * h * 0.7);
        let outs: Vec<V3> = line.iter().map(|p| app(&b.k.f.head, normal(*p))).collect();
        let shape = Shape {
            wide: r * h * (1.0 - 0.2 * aside.abs()),
            head: h,
            thick: 0.75,
            blunt: 0.0,
            merged: 0.15,
            id: 90.0 + f64::from(j),
            kind: 0.0,
        };
        clump(scene, "hair tail", b.mats.mane, &pts, &outs, shape);
    }
}

/// A flat band round the head, level, across the top of the brow and round the back, on whatever hair is there or on
/// the bare skin; wide enough, it is knotted behind and two short ends hang from the knot.
fn headband(scene: &mut Scene, b: &Build, cut: &Hairdo) {
    const N: usize = 48;
    const MIDDLE: V3 = [0.0, 0.1, -0.032];
    let h = b.k.m.h;
    let wide = clamp(cut.band, Hairdo::BAND[0], Hairdo::BAND[1]);
    // just under the hairline over the brow
    let height = b.skull.on(0.0, clamp(cut.line[0], 34.0, 50.0) - 5.0)[1];
    let level = |lon: f64| {
        let (mut under, mut over) = (-30.0, 85.0);
        for _ in 0..24 {
            let lat = (under + over) / 2.0;
            if b.skull.on(lon, lat)[1] < height {
                under = lat;
            } else {
                over = lat;
            }
        }
        (under + over) / 2.0
    };
    let parts: Vec<usize> = [
        "scalp",
        "hair",
        "hair tail",
        "hair plait",
        "hair knot",
        "tie",
    ]
    .iter()
    .filter_map(|name| {
        let name = format!("{}{name}", scene.prefix);
        scene.parts.iter().position(|p| *p == name)
    })
    .collect();
    let middle = free(b, MIDDLE);
    // only what lies about that height can be under it
    let up = app(&b.k.f.head, [0.0, 1.0, 0.0]);
    let at_height = dot(sub(free(b, [0.0, height, 0.0]), middle), up);
    let there: Vec<V3> = scene
        .triangles
        .iter()
        .filter(|t| parts.contains(&usize::from(t.part)))
        .flat_map(|t| {
            t.of.map(|i| sub(scene.vertices[i as usize].place(), middle))
        })
        .filter(|v| (dot(*v, up) - at_height).abs() < (wide + 0.08) * h)
        .collect();
    let mut ways = Vec::with_capacity(N);
    let mut need = Vec::with_capacity(N);
    for i in 0..N {
        let lon = 360.0 * i as f64 / N as f64 - 180.0;
        let lat = level(lon);
        let skin = b.skull.on(lon, lat);
        let k = 1.0 + depth(cut, None, lon, lat).max(0.0);
        let mass: V3 = std::array::from_fn(|a| MIDDLE[a] + (skin[a] - MIDDLE[a]) * k);
        let to = sub(free(b, mass), middle);
        let (ray, base) = (unit(to), len(to));
        let near = (0.5 * wide + 0.012) * h;
        let far = there.iter().fold(base, |most: f64, v| {
            let along = dot(*v, ray);
            let aside = dot(*v, *v) - along * along;
            if along <= most || along > base + 0.035 * h || aside >= near * near {
                most
            } else {
                along
            }
        });
        ways.push(ray);
        need.push(far);
    }
    let wrap = |i: usize, k: usize| (i + N + k - 2) % N;
    let most: Vec<f64> = (0..N)
        .map(|i| (1..4).map(|k| need[wrap(i, k)]).fold(0.0, f64::max))
        .collect();
    let line: Vec<V3> = (0..N)
        .map(|i| {
            let out = (1..4).map(|k| most[wrap(i, k)]).sum::<f64>() / 3.0;
            add(middle, mul(ways[i], out + 0.007 * h))
        })
        .collect();
    let frame = |i: usize| {
        let along = unit(sub(line[(i + 1) % N], line[(i + N - 1) % N]));
        let mut across = unit(cross(along, ways[i % N]));
        if dot(across, up) < 0.0 {
            across = mul(across, -1.0);
        }
        (across, unit(cross(across, along)))
    };
    let sheet = Sheet {
        rows_at: Some((0..=N).map(|i| i as f64 / N as f64).collect()),
        ..Sheet::new(0.0, 4.0)
    };
    let start = scene.surf("tie", b.mats.band, &sheet, |_, a, r, _| {
        let (_, out) = frame(r % N);
        let (across, _) = frame(r % N);
        let (s, c) = a.sin_cos();
        let flat = add(mul(across, c * 0.5 * wide * h), mul(out, s * 0.008 * h));
        add(line[r % N], flat)
    });
    let cols = (scene.vertices.len() - start) / (N + 1);
    for (i, vertex) in scene.vertices[start..].iter_mut().enumerate() {
        let from = sub(vertex.place(), line[(i / cols) % N]);
        if dot(vertex.slope.map(f64::from), from) < 0.0 {
            vertex.slope = vertex.slope.map(|x| -x);
        }
    }
    // the knot and its two ends, behind
    let grown = step(0.03, 0.038, wide);
    if grown <= 0.0 {
        return;
    }
    let (across, out) = frame(0);
    let size = 0.55 * wide * grown;
    let knot = add(line[0], mul(out, 0.3 * size * h));
    let side = unit(cross(across, out));
    band(scene, b, knot, side, out, size * h, size * h * 0.9);
    for aside in [-1.0, 1.0] {
        let pts: Vec<V3> = [0.0, 0.35, 0.7, 1.0]
            .iter()
            .map(|t: &f64| {
                let down = mul(across, -t * 2.6 * wide * h);
                let spread = mul(side, aside * (0.15 + 0.6 * t) * wide * h);
                let p = add(knot, add(down, spread));
                add(p, mul(out, (0.3 + 0.5 * t) * size * h))
            })
            .collect();
        let shape = Shape {
            wide: 0.42 * wide * grown * h,
            head: h,
            thick: 0.25,
            blunt: 0.9,
            merged: 0.0,
            id: 95.0 + aside,
            kind: PLAIN,
        };
        clump(scene, "tie", b.mats.band, &pts, &[out; 4], shape);
    }
}

/// Lays what a cut is tied into.
pub(super) fn tie_up(scene: &mut Scene, b: &Build, cut: &Hairdo, _knot_mat: usize, hat: &Covered) {
    tied(scene, b, cut, hat.cover);
    if cut.band > 0.0 && !hats::colored(b.who.person.hat) {
        headband(scene, b, cut);
    }
}

fn tied(scene: &mut Scene, b: &Build, cut: &Hairdo, cover: Option<Hairline>) {
    let Own { at, thick, .. } = own(cut);
    let places = places(cut);
    // under a hat: a tail or a plait of the half thickness `r` begins at its edge
    let low = |p: At, r: f64| under(cover, p, r * thick);
    let knot_at =
        |p: At, size: f64, lowest: f64| knot_under(cover, p, size * thick.powf(0.75), lowest);
    match cut.tie {
        Tie::None => {}
        Tie::Tail | Tie::SideTail => tail(scene, b, cut, low(places[0], 0.104), false, 0.0, 40.0),
        Tie::Tails => {
            let pair = Hairdo {
                thick: thick * 0.88,
                ..*cut
            };
            for (i, p) in places.into_iter().enumerate() {
                let p = low(to_nape(cover, p, 3.0 + 90.0 * 0.092 * thick), 0.092);
                // tied high enough it falls clear of the shoulders by itself
                let behind = if cover.is_some() {
                    step(0.0, -16.0, p.lat)
                } else {
                    0.0
                };
                tail(scene, b, &pair, p, false, behind, 40.0 + 8.0 * i as f64);
            }
        }
        // the hair of a half tail or a half knot is all inside a hat
        Tie::HalfTail => {
            if cover.is_none() {
                tail(scene, b, cut, places[0], true, 0.0, 40.0);
            }
        }
        Tie::BoundTail => bound_tail(scene, b, cut, low(places[0], 0.074)),
        Tie::Bun => {
            if let Some(p) = knot_at(places[0], 0.165, LOWEST_KNOT) {
                knot(scene, b, cut, p, 0.165);
            }
        }
        Tie::Buns => {
            for p in places {
                let p = to_nape(cover, p, 75.0 * 0.125 * thick.powf(0.75));
                if let Some(p) = knot_at(p, 0.125, LOWEST_KNOT) {
                    knot(scene, b, cut, p, 0.125);
                }
            }
        }
        Tie::HalfBun => {
            if cover.is_none() {
                knot(scene, b, cut, places[0], 0.155);
            }
        }
        Tie::Plait | Tie::SidePlait => {
            let p = low(places[0], 0.092);
            hanging_plait(scene, b, cut, p, 0.092 * thick, 28.0, false);
        }
        Tie::Plaits => {
            for p in places {
                let p = to_nape(cover, p, 3.0 + 90.0 * 0.076 * thick);
                let behind = cover.is_some();
                hanging_plait(scene, b, cut, low(p, 0.076), 0.076 * thick, 13.0, behind);
            }
        }
        Tie::TemplePlaits => {
            for p in places {
                temple_plait(scene, b, cut, p, cover);
            }
        }
        Tie::Loops => {
            for p in places {
                looped(scene, b, cut, p, cover);
            }
        }
        Tie::SideKnot => {
            // over the ear: a hat that comes down there leaves it no room
            if knot_at(places[0], 0.175, LOWEST_SIDE_KNOT).is_some_and(|p| p.lat == places[0].lat) {
                side_knot(scene, b, cut, places[0]);
            }
        }
        // a plait round the head lies where a hat does
        Tie::Crown if cover.is_some() => {}
        Tie::Crown => {
            let lat = clamp(at, 25.0, 60.0);
            let path: Vec<V3> = (0..25)
                .map(|i| {
                    let a = -180.0 + f64::from(i) * 15.0;
                    mul(b.skull.on(a, lat + 7.0 * (a * RAD).cos()), 1.12)
                })
                .collect();
            // round the head: as many links as its length takes
            let r = 0.062 * thick;
            braid(scene, b, &path, r, [r * 1.3, 44.0], true, Lies::Free, None);
        }
    }
}
