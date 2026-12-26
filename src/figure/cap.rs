//! The mass of the hair on the skull: how far it stands off, where it is parted, and how its strands are painted
//! along the way it is combed.
use super::build::Build;
use super::clump::{BRISTLE, BUNDLE, CAP, COIL, CURL, SPAN};
use super::hair::{free, tied, Hairline};
use super::hairdo::{Hairdo, Run, Shave};
use super::hats::{self, Covered};
use super::math::{
    add, app, bump, clamp, cross, dot, hash, len, mix, mixv, mul, step, sub, unit, RAD, V3,
};
use super::scalp::{inside, natural, rooted};
use super::scene::{Scene, Sheet};
use super::ties::gathered;

/// The middle the mass is moved out from.
const MIDDLE: V3 = [0.0, 0.1, -0.032];
/// Above this much curl the mass is painted with large curls, above this much with small ones, and above this much
/// `stand` with bristles.
const CURLED: f64 = 0.35;
const COILED: f64 = 0.75;
const BRISTLY: f64 = 0.5;

/// The way out of the head at a longitude and a latitude.
fn way(lon: f64, lat: f64) -> V3 {
    let ((s, c), (y, r)) = ((lon * RAD).sin_cos(), (lat * RAD).sin_cos());
    [s * r, y, c * r]
}

/// How far hair of a length reaches when all of it is on end, in shares of the head's width.
fn upright(long: f64) -> f64 {
    let long = long.max(0.0);
    (2.3 * long / (1.0 + 1.2 * long)).min(1.0)
}

/// How far it lies off the head: what `lift` says, and never more than about its own length.
fn lying(cut: &Hairdo, covered: bool, long: f64, lat: f64) -> f64 {
    // fuller on the top than at the nape, and flat under a hat
    let full = mix(0.8, 1.15, step(-10.0, 50.0, lat)) * if covered { 0.5 } else { 1.0 };
    let long = long.max(0.0);
    ((0.03 + 0.85 * cut.lift.max(0.0)) * full).min(0.01 + 0.3 * long + 2.0 * (long - 0.07).max(0.0))
}

/// A quarter of a circle from 0 up to 1: the edge of a mass that has a thickness.
fn rounded(t: f64) -> f64 {
    let t = clamp(t, 0.0, 1.0);
    (t * (2.0 - t)).sqrt()
}

/// Round lumps of a size over the head, 0 between them and 1 on top of one.
fn lumps(u: V3, size: f64) -> f64 {
    let q = mul(u, 0.4 / size);
    let cell = q.map(f64::floor);
    let mut top: f64 = 0.0;
    for n in 0..27 {
        let c = [
            cell[0] + f64::from(n % 3) - 1.0,
            cell[1] + f64::from(n / 3 % 3) - 1.0,
            cell[2] + f64::from(n / 9) - 1.0,
        ];
        let k = c[0] * 7.13 + c[1] * 31.77 + c[2] * 113.19;
        let at = [0.0, 3.7, 8.9].map(|j| 0.2 + 0.6 * hash(k + j));
        let d = len(sub(q, [c[0] + at[0], c[1] + at[1], c[2] + at[2]]));
        top = top.max((1.0 - (d / 0.85).powi(2)).max(0.0).sqrt());
    }
    top
}

/// A few large points over the top and the sides: 1 at the tip of one, 0 between them.
fn spikes(u: V3) -> f64 {
    const MANY: i32 = 38;
    let mut top: f64 = 0.0;
    for i in 0..MANY {
        let y = 1.0 - 2.0 * (f64::from(i) + 0.5) / f64::from(MANY);
        let a = f64::from(i) * 2.399_963;
        let r = (1.0 - y * y).sqrt();
        let tip = [r * a.cos(), y, r * a.sin()];
        let off = clamp(dot(u, tip), -1.0, 1.0).acos() / RAD;
        let near = (1.0 - off / 21.0).max(0.0);
        top = top.max(near.powf(1.4) * (0.6 + 0.4 * hash(f64::from(i) + 2.5)));
    }
    top
}

/// How far points stand out of hair on end.
fn spiky(cut: &Hairdo) -> f64 {
    step(0.35, 1.2, cut.messy) * (1.0 - clamp(cut.curl, 0.0, 1.0))
}

/// How far the hair of a cut stands off the skull at a place, in shares of the head's width: nothing at the hairline,
/// and less than nothing, so inside the skull, where none grows or a hat sits.
pub(super) fn depth(cut: &Hairdo, cover: Option<Hairline>, lon: f64, lat: f64) -> f64 {
    let d = lon.abs();
    let mut edge = inside(cut, d, lat);
    if let Some(cover) = cover {
        edge = edge.min(cover(d) - lat);
    }
    if edge <= 0.0 {
        // in step with the distance from the line, so that the mass crosses the skin on the line
        return -0.002 - 0.028 * clamp(-edge / 4.0, 0.0, 1.0);
    }
    let covered = cover.is_some();
    let long = cut.length(d, lat);
    let stand = if covered {
        0.0
    } else {
        clamp(cut.stand, 0.0, 1.0)
    };
    let off = mix(lying(cut, covered, long, lat), upright(long), stand).max(0.012);
    let u = way(lon, lat);
    let mut out = off;
    let points = stand * spiky(cut);
    if points > 0.0 {
        out *= 1.0 + points * (2.2 * spikes(u) - 0.45);
    }
    let curl = clamp(cut.curl, 0.0, 1.0);
    if curl > 0.0 {
        let size = mix(0.21, 0.125, curl);
        let amp = curl.powf(0.6) * (0.1 + 0.1 * off.min(0.7)) * step(0.02, 0.1, long);
        out += amp * (lumps(u, size) - 0.6) * if covered { 0.3 } else { 1.0 };
    }
    // a razor leaves a ledge as thick as the hair, a hairline that grew a soft rise, and hair on end a round side
    let shaven = cut.shave != Shave::None && edge < rooted(cut, d, lat) - 0.5;
    let rise = if shaven {
        1.0
    } else {
        mix(
            step(0.0, 7.0, edge),
            rounded(edge / (7.0 + 24.0 * off)),
            stand,
        )
    };
    -0.002 + (out.max(0.01) + 0.002) * rise
}

/// The latitude of every point of the grid, and whether it was moved onto the line of a shave: the point of each
/// column that is nearest to the line is laid on it, so that the edge of the mass is that line and not the cells.
fn on_the_line(cut: &Hairdo, lons: &[f64], lats: &[f64]) -> Vec<(f64, bool)> {
    let nc = lons.len();
    let mut at: Vec<(f64, bool)> = lats
        .iter()
        .flat_map(|lat| std::iter::repeat((*lat, false)).take(nc))
        .collect();
    for (c, lon) in lons.iter().enumerate() {
        let d = lon.abs();
        let grown = |lat: f64| inside(cut, d, lat) > 0.0;
        for r in 1..lats.len() {
            let [a, b] = [lats[r - 1], lats[r]];
            if grown(a) == grown(b) || rooted(cut, d, (a + b) / 2.0) <= 0.5 {
                continue;
            }
            let [mut from, mut to] = [a, b];
            for _ in 0..20 {
                let half = (from + to) / 2.0;
                if grown(half) == grown(a) {
                    from = half;
                } else {
                    to = half;
                }
            }
            let near = if (a - from).abs() <= (b - from).abs() {
                r - 1
            } else {
                r
            };
            at[near * nc + c] = (from, true);
        }
    }
    at
}

/// Where the hair of a cut is parted, to the person's left of the middle, if it is.
pub(super) fn parting(cut: &Hairdo) -> Option<f64> {
    match cut.run {
        Run::Centre => Some(0.0),
        Run::Side => Some(if cut.side < 0.0 { -0.11 } else { 0.11 }),
        _ => None,
    }
}

/// The paint of hair that does not lie in strands, if the cut's does not.
fn grain(cut: &Hairdo) -> Option<f64> {
    if cut.curl > COILED {
        Some(COIL)
    } else if cut.curl > CURLED {
        Some(CURL)
    } else {
        (cut.stand > BRISTLY).then_some(BRISTLE)
    }
}

/// A place on the head as `COIL`, `CURL` and `BRISTLE` are painted: laid out flat from the crown.
fn around(u: V3, kind: f64) -> [f64; 2] {
    let from = clamp(u[1], -1.0, 1.0).acos();
    let turn = u[0].atan2(u[2]);
    let unit_long = 0.4 / BUNDLE;
    [
        from * turn.sin() * unit_long,
        kind + clamp(0.5 + from * turn.cos() * unit_long / SPAN, 0.0, 1.0),
    ]
}

/// Where a place of the cap lies in the flow of the hair: the bundle it belongs to, counted across the flow, and the
/// share of its way from the root. Along the back of the head, where the sheet is sewn, the count does not break.
fn cap_on(cut: &Hairdo, p: V3, lon: f64, lat: f64) -> [f64; 2] {
    if let Some(kind) = grain(cut) {
        return around(way(lon, lat), kind);
    }
    // a parting at the right is the mirror image of one at the left
    let mirror = if cut.run == Run::Side && cut.side < 0.0 {
        -1.0
    } else {
        1.0
    };
    let (p, lon) = ([p[0] * mirror, p[1], p[2]], lon * mirror);
    let down = clamp((90.0 - lat) / 130.0, 0.0, 1.0);
    let per = 1.0 / BUNDLE;
    match cut.run {
        Run::Back => {
            // from the brow to where it is gathered: round the line between the two
            let (from, to) = ([0.0, 0.14, 0.42], gathered(cut));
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
            let (dx, z) = (p[0] - parting(cut).map_or(0.0, f64::abs), p[2]);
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

/// The latitude a level top begins at: under it the hair follows the head.
const LEAN_FROM: f64 = 30.0;

/// A place of the mass over `LEAN_FROM` on a head cut level at the height `top`: its walls lean in from the sides of
/// the head to the level, and the level closes over the middle.
fn levelled(b: &Build, cut: &Hairdo, lon: f64, lat: f64, top: f64) -> V3 {
    let [foot, here] = [LEAN_FROM, lat].map(|lat| b.skull.on(lon, lat));
    let k = 1.0 + depth(cut, None, lon, LEAN_FROM).max(0.0);
    let foot: V3 = std::array::from_fn(|i| MIDDLE[i] + (foot[i] - MIDDLE[i]) * k);
    let up = step(LEAN_FROM, 66.0, lat);
    let wide = (1.0 - 0.14 * up) * clamp((90.0 - lat) / 28.0, 0.0, 1.0);
    [
        foot[0] * wide,
        mix(MIDDLE[1] + (here[1] - MIDDLE[1]) * k, top, up),
        MIDDLE[2] + (foot[2] - MIDDLE[2]) * wide,
    ]
}

/// The mass of the hair on the skull: what is seen of it between the clumps, with its strands painted along the flow.
pub(super) fn mass(scene: &mut Scene, b: &Build, cut: &Hairdo, hat: &Covered) {
    let skull = &b.skull;
    let sheet = Sheet {
        rows_at: Some(skull.ys.clone()),
        cols_at: Some(skull.lons.clone()),
        ..Sheet::new(0.0, 0.0)
    };
    let bound = b.who.person.bandage && !hats::colored(b.who.person.hat);
    let part = parting(cut);
    let lat_of = |r: usize| clamp(skull.ys[r] * 2.0, -1.0, 1.0).asin() / RAD;
    // a strip has a body of its own; under a hat it lies like the rest
    if cut.shave == Shave::Strip && hat.cover.is_none() {
        strip(scene, b, cut);
        return;
    }
    let lats: Vec<f64> = (0..skull.ys.len()).map(lat_of).collect();
    let at = if cut.shave == Shave::None || hat.cover.is_some() {
        lats.iter()
            .flat_map(|lat| std::iter::repeat((*lat, false)).take(skull.lons.len()))
            .collect()
    } else {
        on_the_line(cut, &skull.lons, &lats)
    };
    let nc = skull.lons.len();
    // hair on end that stands far off the head is cut level on top: a flat top
    let level = if hat.cover.is_some() {
        0.0
    } else {
        clamp(cut.stand, 0.0, 1.0) * step(0.14, 0.26, cut.lift) * (1.0 - clamp(cut.curl, 0.0, 1.0))
    };
    // no lower than the top of the skull and the length of the hair over it
    let top = 0.5 + clamp(cut.top, 0.0, 0.4);
    // a part of its own: the checks take "hair" for what hangs and lies on the body
    let start = scene.surf("scalp", b.mats.mane, &sheet, |_, _, r, c| {
        let lon = skull.lons[c];
        let (lat, edge) = at[r * nc + c];
        let p = if edge {
            skull.on(lon, lat)
        } else {
            skull.point(r, c)
        };
        // a parting is a groove a lock wide
        let groove = part.map_or(0.0, |x| {
            bump(p[0] - x, 0.02) * step(-0.2, 0.0, p[2]) * step(0.2, 0.34, p[1])
        }) * (1.0 - clamp(cut.stand, 0.0, 1.0));
        let deep = if edge {
            0.003
        } else {
            depth(cut, hat.cover, lon, lat)
        };
        let k = 1.0 + deep * (1.0 - 0.6 * groove);
        let mut p: V3 = std::array::from_fn(|i| MIDDLE[i] + (p[i] - MIDDLE[i]) * k);
        if level > 0.0 && lat > LEAN_FROM && deep > 0.003 {
            let w = level * step(0.0, 14.0, inside(cut, lon.abs(), lat));
            let to = levelled(b, cut, lon, lat, top);
            p = mixv(p, to, w);
        }
        free(b, if bound { tied(b, p) } else { p })
    });
    for r in 0..skull.ys.len() {
        for c in 0..nc {
            let on = cap_on(cut, skull.point(r, c), skull.lons[c], at[r * nc + c].0);
            scene.vertices[start + r * nc + c].on = on.map(|x| x as f32);
        }
    }
}

/// The hair of a strip: one even ridge from the brow over the top to the nape, as wide as `shave_to` says, as high as
/// `top` and `stand` say, with curls and points on top of that.
fn strip(scene: &mut Scene, b: &Build, cut: &Hairdo) {
    const ROWS: usize = 40;
    const COLS: usize = 11;
    let bound = b.who.person.bandage && !hats::colored(b.who.person.hat);
    let stand = clamp(cut.stand, 0.0, 1.0);
    let curl = clamp(cut.curl, 0.0, 1.0);
    let angle = clamp(cut.shave_to, 3.0, 40.0) * RAD;
    // half its width, the same all the way
    let half = 0.37 * angle.sin();
    // the way along the middle of the head, as an angle from the front over the top to the back
    let [from, to] = [natural(cut, 0.0), 180.0 - natural(cut, 180.0)];
    let points = stand * spiky(cut);
    let even = mix(lying(cut, false, cut.top, 50.0), upright(cut.top), stand);
    let grain = grain(cut);
    let mut places = Vec::with_capacity(ROWS * COLS);
    for r in 0..ROWS {
        let along = r as f64 / (ROWS - 1) as f64;
        let a = mix(from, to, along);
        let (d, lat) = if a <= 90.0 {
            (0.0, a)
        } else {
            (180.0, 180.0 - a)
        };
        let tooth = 1.0 - 2.0 * ((a / 26.0).fract() - 0.5).abs();
        let ends = rounded((a - from) / 14.0)
            * rounded((to - a) / 14.0)
            * step(0.0, 6.0, rooted(cut, d, lat));
        let (s, c) = (a * RAD).sin_cos();
        let middle = [0.0, s, c];
        for col in 0..COLS {
            // closer together at the two walls
            let x = -(std::f64::consts::PI * col as f64 / (COLS - 1) as f64).cos();
            let (side, across) = (x * angle).sin_cos();
            let u = [side, s * across, c * across];
            let mut base = b
                .skull
                .on(u[0].atan2(u[2]) / RAD, clamp(u[1], -1.0, 1.0).asin() / RAD);
            base[0] = x * half;
            let mut high = even * (1.0 + 0.8 * points * tooth);
            if curl > 0.0 {
                high += curl * 0.12 * lumps(u, mix(0.21, 0.125, curl));
            }
            let wall = (1.0 - x.powi(4)).max(0.0).sqrt();
            let p = add(base, mul(middle, 0.4 * high * ends * wall - 0.002));
            let on = grain.map_or_else(|| [x * half / BUNDLE, CAP + along], |kind| around(u, kind));
            places.push((p, u, on));
        }
    }
    // an exact grid that does not close on itself
    let sheet = Sheet {
        rows_at: Some((0..ROWS).map(|r| r as f64).collect()),
        cols_at: Some((0..COLS).map(|c| c as f64).collect()),
        a: [0.0, 1.0],
        ..Sheet::new(0.0, 0.0)
    };
    let start = scene.surf("scalp", b.mats.mane, &sheet, |_, _, r, c| {
        let p = places[r * COLS + c].0;
        free(b, if bound { tied(b, p) } else { p })
    });
    let outward: f64 = scene.vertices[start..]
        .iter()
        .zip(&places)
        .map(|(v, (_, u, _))| dot(v.slope.map(f64::from), app(&b.k.f.head, *u)))
        .sum();
    for (vertex, (_, _, on)) in scene.vertices[start..].iter_mut().zip(&places) {
        if outward < 0.0 {
            vertex.slope = vertex.slope.map(|x| -x);
        }
        vertex.on = on.map(|x| x as f32);
    }
}
