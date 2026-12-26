//! The mass of the hair on the skull: how far it stands off, where it is parted, and how its strands are painted
//! along the way it is combed.
use super::build::{blend, Build};
use super::clump::{BRISTLE, BUNDLE, CAP, COIL, CURL, ROPE, SPAN};
use super::hair::{free, tied, Hairline};
use super::hairdo::{Hairdo, Run, Shave};
use super::hats::{self, Covered};
use super::math::{
    add, app, bump, clamp, cross, dot, hash, len, mix, mixv, mul, noise, step, sub, unit, RAD, V3,
};
use super::person::Hat;
use super::scalp::{inside_at, natural, rooted};
use super::scene::{Scene, Sheet, Stuff};
use super::ties::gathered;

/// The middle the mass is moved out from.
const MIDDLE: V3 = [0.0, 0.1, -0.032];
/// Above this much curl the mass is painted with large curls, above this much with small ones, and above this much
/// `stand` with bristles.
const CURLED: f64 = 0.35;
const COILED: f64 = 0.75;
const BRISTLY: f64 = 0.85;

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
        let near = (1.0 - off / 24.0).max(0.0);
        top = top.max(near.powf(2.0) * (0.6 + 0.4 * hash(f64::from(i) + 2.5)));
    }
    top
}

/// Whether hair stands in points so clearly that each is a cone of its own.
fn coned(cut: &Hairdo) -> bool {
    cut.stand * spiky(cut) > 0.6 && cut.curl < 0.1 && cut.shave == Shave::None
}

/// How much of a brush the hair is: on end, straight and too long to be bristles.
fn brushed(cut: &Hairdo) -> f64 {
    if cut.stand > BRISTLY && cut.curl <= CURLED && !coned(cut) {
        step(0.11, 0.17, cut.top)
    } else {
        0.0
    }
}

/// Where the points stand: longitude and latitude of one side; those off the middle have their mirror image.
const SPIKES: [[f64; 2]; 7] = [
    [0.0, 62.0],
    [0.0, 86.0],
    [58.0, 60.0],
    [112.0, 66.0],
    [88.0, 36.0],
    [150.0, 40.0],
    [180.0, 60.0],
];

/// The spikes of hair on end: each one clean cone of hair with a point, standing on the mass.
fn cones(scene: &mut Scene, b: &Build, cut: &Hairdo) {
    let places = SPIKES.iter().enumerate().flat_map(|(i, &[lon, lat])| {
        let other = (lon > 0.0 && lon < 180.0).then_some((i, [-lon, lat]));
        std::iter::once((i, [lon, lat])).chain(other)
    });
    for (i, [lon, lat]) in places {
        if inside_at(cut, lon, lat) < 9.0 {
            continue;
        }
        let on = b.skull.on(lon, lat);
        let out = unit(sub(on, MIDDLE));
        let deep = depth(cut, None, lon, lat).max(0.0);
        let root: V3 =
            std::array::from_fn(|k| MIDDLE[k] + (on[k] - MIDDLE[k]) * (1.0 + 0.4 * deep));
        // they lean a little back and each its own way
        let k = i as f64 * 5.7;
        let axis = unit(add(
            out,
            [0.0, 0.1 * hash(k + 1.3), -0.3 * hash(k + 4.1) - 0.08],
        ));
        let side = unit(cross(axis, [1.0, 0.0, 0.01]));
        let up = cross(side, axis);
        let long = cut.length(lon.abs(), lat);
        let high = clamp(3.0 * long, 0.2, 0.34) * (0.8 + 0.4 * hash(k + 7.9));
        let wide = 0.115;
        let sheet = Sheet::new(5.0, 10.0);
        let mut on_hair = Vec::new();
        let start = scene.surf("hair", b.mats.mane, &sheet, |v, a, _, _| {
            let t = clamp(v, 0.0, 1.0);
            let r = wide * (1.0 - t).powf(1.0);
            let (sin, cos) = a.sin_cos();
            let p = std::array::from_fn(|k| {
                root[k] + axis[k] * high * t + r * (side[k] * cos + up[k] * sin)
            });
            on_hair.push([a * 2.2 + i as f64 * 31.0, CAP + 0.2 + 0.7 * t]);
            free(b, p)
        });
        for (vertex, on) in scene.vertices[start..].iter_mut().zip(on_hair) {
            vertex.on = on.map(|x| x as f32);
        }
    }
}

/// The longest straight hair that stands on end as it is, in head heights.
const TALL: f64 = 0.22;

/// Where a place of a mass of long hair on end falls to: its top swept back and a little down, its sides leaning out,
/// the more the longer the hair is and the higher on the head it grows. The outline is a swept-up mane, not a ball.
fn mane(cut: &Hairdo, p: V3, lon: f64, lat: f64, deep: f64) -> V3 {
    let over = clamp((cut.length(lon.abs(), lat) - TALL) / 0.5, 0.0, 1.0);
    let far = over * clamp(cut.stand, 0.0, 1.0).powi(2) * clamp(deep / 0.3, 0.0, 1.0);
    if far <= 0.0 || cut.curl > CURLED {
        return p;
    }
    let high = step(-10.0, 70.0, lat);
    let aside = (lon * RAD).sin() * (1.0 - high);
    add(
        p,
        [0.07 * aside * far, -0.06 * high * far, -0.2 * high * far],
    )
}

/// How far points stand out of hair on end.
fn spiky(cut: &Hairdo) -> f64 {
    step(0.35, 1.2, cut.messy) * (1.0 - clamp(cut.curl, 0.0, 1.0))
}

/// How far the hair of a cut stands off the skull at a place, in shares of the head's width: nothing at the hairline,
/// and less than nothing, so inside the skull, where none grows or a hat sits.
pub(super) fn depth(cut: &Hairdo, cover: Option<Hairline>, lon: f64, lat: f64) -> f64 {
    let d = lon.abs();
    let mut edge = inside_at(cut, lon, lat);
    // how far a place is at the edge of where hair has gone: there the mass goes down to nothing, evenly on both sides
    // of its edge, so that the edge has no height and runs where the hair ends, not along the cells
    let bare = if cut.gone > 0.0 && cover.is_none() {
        let full = Hairdo { gone: 0.0, ..*cut };
        step(0.0, 5.0, inside_at(&full, lon, lat) - edge)
    } else {
        0.0
    };
    let thinning = clamp(0.0045 * edge - 0.001, -0.03, 0.5);
    if let Some(cover) = cover {
        edge = edge.min(cover(d) - lat);
    }
    if edge <= 0.0 {
        // in step with the distance from the line, so that the mass crosses the skin on the line
        let under = -0.002 - 0.028 * clamp(-edge / 4.0, 0.0, 1.0);
        return mix(under, thinning, bare);
    }
    let covered = cover.is_some();
    let long = cut.length(d, lat);
    let patch = tufted(cut, lat);
    let stand = if covered || patch {
        0.0
    } else {
        clamp(cut.stand, 0.0, 1.0)
    };
    let off = thickness(cut, covered, d, lat);
    let u = way(lon, lat);
    let mut out = off;
    let points = stand * spiky(cut);
    if coned(cut) && !covered {
        // the spikes stand on the mass, which lies low under them
        out *= 0.55;
    } else if points > 0.0 {
        // worn to the other side, the points are the mirror image
        let other = if cut.side < 0.0 { -1.0 } else { 1.0 };
        out *= 1.0 + points * (3.0 * spikes([u[0] * other, u[1], u[2]]) - 0.45);
    }
    let curl = clamp(cut.curl, 0.0, 1.0);
    if curl > 0.0 {
        let size = mix(0.21, 0.125, curl);
        let amp = curl.powf(0.6) * (0.1 + 0.1 * off.min(0.7)) * step(0.02, 0.1, long);
        out += amp * (lumps(u, size) - 0.6) * if covered { 0.3 } else { 1.0 };
    }
    // over the brow hair begins on the skin and swells behind: the thicker the mass, the longer it takes to get there
    let swell = 7.0 + 100.0 * (off - 0.09).max(0.0) * (1.0 - step(60.0, 100.0, d));
    let grown = mix(
        step(0.0, swell, edge),
        rounded(edge / (7.0 + mix(24.0, 9.0, brushed(cut)) * off)),
        stand,
    );
    // to the line of a razor the mass thins to nothing over two or three cells, so that its edge lies on the skin; a
    // tuft is a round patch with a thickness of its own
    let rise = if patch {
        rounded(edge / cut.fade.clamp(15.0, 21.0))
    } else if cut.shave == Shave::None {
        grown
    } else {
        let root = rooted(cut, d, lat);
        let razor = step(0.0, 7.0, root - edge);
        // a fade spreads that over as many degrees as it is wide, or as there is hair left to spread it into
        let fade = cut.fade.min(40.0 - 4.0 * cut.gone);
        let band = (6.0 + 28.0 * off.min(0.4)).max(fade);
        let faded = mix(grown, step(0.0, band, edge), razor);
        // and where a faded head has gone bald the mass thins out to that edge too, with no lip
        if cut.fade > 0.0 && cut.gone > 0.0 {
            faded.min(grown * step(0.0, 12.0, root))
        } else {
            faded
        }
    };
    let deep = -0.002 + (out.max(0.01) + 0.002) * rise;
    mix(deep, deep.min(thinning), bare)
}

/// Whether a place is of the tuft that a shaven head has left over its brow.
fn tufted(cut: &Hairdo, lat: f64) -> bool {
    cut.shave == Shave::Tuft && lat > 40.0
}

/// How thick the mass is where no edge is near.
fn thickness(cut: &Hairdo, covered: bool, d: f64, lat: f64) -> f64 {
    let long = cut.length(d, lat);
    // a tuft sits on the skin however it stands, as thick as it is long, and never a block
    if tufted(cut, lat) {
        return (0.55 * upright(long)).clamp(0.03, 0.14) * if covered { 0.3 } else { 1.0 };
    }
    let stand = if covered {
        0.0
    } else {
        clamp(cut.stand, 0.0, 1.0)
    };
    // half brushed up, hair leans: it stands off the head far less than all of it on end would
    // straight hair stands as tall as it is long only so far: longer, it falls over under its weight (`mane`)
    let tall = if cut.curl <= CURLED {
        long.min(TALL)
    } else {
        long
    };
    mix(lying(cut, covered, long, lat), upright(tall), stand * stand).max(0.012)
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
        let grown = |lat: f64| inside_at(cut, *lon, lat) > 0.0;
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
    // with one side shaven it is parted at the edge of that side, and all of it falls to the other
    if cut.shave == Shave::OneSide && matches!(cut.run, Run::Side | Run::Centre) {
        return Some(if cut.side < 0.0 { 0.2 } else { -0.2 });
    }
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
        // hair brushed up at a slant, or drawn into points, shows its strands
        (cut.stand > BRISTLY && spiky(cut) < 0.5).then_some(BRISTLE)
    }
}

/// Where hair that nothing ties is said to be gathered.
const LOOSE: V3 = [0.0, 0.0, -0.47];

/// A place on the head as `COIL`, `CURL` and `BRISTLE` are painted: laid out flat from the crown, on a head as large as
/// the mass is `thick`. Where the mass goes down to its edge (`drop` under its full thickness) the way goes on, so that
/// the paint is not drawn out into streaks there.
fn around(u: V3, thick: f64, drop: f64, kind: f64) -> [f64; 2] {
    let from = clamp(u[1], -1.0, 1.0).acos();
    // under the widest of the head the circles close again: the way grows there as the circles need it, or the paint
    // would be drawn out from the crown in streaks
    let flat = if from < 1.0 {
        from
    } else {
        ((from.min(2.5) / 2.0).tan() / 0.5_f64.tan()).powf(0.75)
    };
    let far = 0.4 * (flat * (1.0 + 0.45 * thick.max(0.0)) + 0.9 * drop.max(0.0)) / BUNDLE;
    let turn = u[0].atan2(u[2]);
    [
        far * turn.sin(),
        kind + clamp(0.5 + far * turn.cos() / SPAN, 0.0, 1.0),
    ]
}

/// Where a place of the cap lies in the flow of the hair: the bundle it belongs to, counted across the flow, and the
/// share of its way from the root. Along the back of the head, where the sheet is sewn, the count does not break.
fn cap_on(cut: &Hairdo, p: V3, lon: f64, lat: f64, deep: f64) -> [f64; 2] {
    if let Some(kind) = grain(cut) {
        let thick = thickness(cut, false, lon.abs(), lat);
        return around(way(lon, lat), thick, thick - deep, kind);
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
    // rows of rope: a whole and even number of them round, so that no half row is left where the count closes
    let ropes = cut.ropes > 0.0;
    let wide = ROPE * clamp(cut.lock, 0.02, 0.09) / 0.05;
    let rows = |angle: f64, k: f64| {
        let turn = 2.0 * std::f64::consts::PI;
        let many = (turn * k * per / wide / 2.0).round() * 2.0;
        angle / turn * many * wide
    };
    match cut.run {
        // loose rows lie side by side over the head, from the brow to the nape: the points they would meet in are
        // before the face and in the neck, where no hair is
        Run::Back | Run::Forward if ropes && gathered(cut) == LOOSE => {
            let (from, to) = ([0.0, -0.12, 0.45], [0.0, -0.45, -0.3]);
            let axis = unit(sub(to, from));
            let q = sub(p, from);
            let far = dot(q, axis);
            let off = sub(q, mul(axis, far));
            let up = unit(sub([0.0, 1.0, 0.0], mul(axis, axis[1])));
            let roll = dot(off, cross(up, axis)).atan2(dot(off, up));
            let share = clamp((0.45 - p[2]) / 0.9, 0.0, 1.0);
            [rows(roll, 0.32), CAP + share]
        }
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
            let across = if ropes {
                rows(roll, 0.32)
            } else {
                roll * 0.32 * per
            };
            [across, CAP + share]
        }
        Run::Centre | Run::Side => {
            // away from the parting on both sides, and round its ends as round a crown
            let (back, front, r) = (-0.12, 0.33, 0.3);
            let (dx, z) = (p[0] - parting(cut).map_or(0.0, |x| x * mirror), p[2]);
            let a = dx.abs();
            let quarter = std::f64::consts::FRAC_PI_2;
            let s = if z < back {
                r * (quarter - (back - z).atan2(a))
            } else if z > front {
                r * quarter + (front - back) + r * (z - front).atan2(a)
            } else {
                r * quarter + (z - back)
            };
            // rows of rope start at the parting on both sides alike
            let s = if dx >= 0.0 || ropes { s } else { -s };
            [s * per, CAP + down]
        }
        Run::Down | Run::Forward if ropes => [rows(lon * RAD, 0.36), CAP + down],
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
    fading(scene, b, cut);
    // where a fade begins, the edge of the mass lies just under the skin and comes out of it little by little
    let at_line = 0.003 - 0.0045 * step(0.0, 6.0, cut.fade);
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
    let upright = hat.cover.is_none() && brushed(cut) > 0.5;
    let hair = if upright {
        brush(scene, b)
    } else {
        b.mats.mane
    };
    if coned(cut) && hat.cover.is_none() {
        cones(scene, b, cut);
    }
    if hat.cover.is_none() {
        parted(scene, b, cut);
    }
    // a part of its own: the checks take "hair" for what hangs and lies on the body
    let start = scene.surf("scalp", hair, &sheet, |_, _, r, c| {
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
            at_line
        } else {
            depth(cut, hat.cover, lon, lat)
        };
        let k = 1.0 + deep * (1.0 - 0.6 * groove);
        let mut p: V3 = std::array::from_fn(|i| MIDDLE[i] + (p[i] - MIDDLE[i]) * k);
        if level > 0.0 && lat > LEAN_FROM && deep > 0.003 {
            let w = level * step(0.0, 14.0, inside_at(cut, lon, lat));
            let to = levelled(b, cut, lon, lat, top);
            p = mixv(p, to, w);
        }
        match hat.cover {
            Some(cover) => p = under_hat(b, p, cover, b.who.person.hat),
            None if !edge => p = mane(cut, p, lon, lat, deep),
            None => {}
        }
        free(b, if bound { tied(b, p) } else { p })
    });
    for r in 0..skull.ys.len() {
        for c in 0..nc {
            let (lat, edge) = at[r * nc + c];
            let deep = if edge {
                0.0
            } else {
                depth(cut, hat.cover, skull.lons[c], lat)
            };
            let on = if upright {
                let (turn, far) = (skull.lons[c] * RAD, 90.0 - lat);
                [far * turn.sin(), far * turn.cos()]
            } else {
                cap_on(cut, skull.point(r, c), skull.lons[c], lat, deep)
            };
            let vertex = &mut scene.vertices[start + r * nc + c];
            vertex.on = on.map(|x| x as f32);
            // where a razor has cut, the thinning edge faces down: lit by itself it would draw a dark line, so it takes
            // the light as one with the head
            if cut.shave != Shave::None && hat.cover.is_none() {
                let d = skull.lons[c].abs();
                let grown = inside_at(cut, skull.lons[c], lat);
                let near = 0.85
                    * (1.0 - step(5.0, cut.fade.max(24.0), grown))
                    * step(0.0, 7.0, rooted(cut, d, lat) - grown);
                if near > 0.0 {
                    let out = app(&b.k.f.head, unit(sub(skull.point(r, c), MIDDLE)));
                    let slope = vertex.slope.map(f64::from);
                    let out = if dot(slope, out) < 0.0 {
                        mul(out, -1.0)
                    } else {
                        out
                    };
                    vertex.slope = unit(mixv(slope, out, near)).map(|x| x as f32);
                }
            }
        }
    }
}

/// A hat presses the hair down: where it lies the mass is no further out than fits inside it, and under its edge
/// the hair has more room with every degree, so that it comes out at its own thickness with no roll round the edge.
fn under_hat(b: &Build, p: V3, cover: Hairline, hat: Hat) -> V3 {
    let far = len(p);
    let (lon, lat) = (
        p[0].atan2(p[2]) / RAD,
        clamp(p[1] / far, -1.0, 1.0).asin() / RAD,
    );
    let free = (cover(lon.abs()) - lat).max(0.0);
    // what a hat ties on over the hair presses it too: the knot of a kerchief behind, the strap of a kettle hat
    let tied = match hat {
        Hat::Kerchief => step(135.0, 165.0, lon.abs()),
        Hat::KettleHat => step(25.0, 45.0, lon.abs()) * (1.0 - step(95.0, 120.0, lon.abs())),
        _ => 0.0,
    };
    // every hat lies at least a tenth further out than the skull
    let room = mix(1.06 + 0.008 * free.min(60.0), 1.04, tied);
    let most = len(b.skull.on(lon, lat)) * room;
    if far > most {
        mul(p, most / far)
    } else {
        p
    }
}

/// The paint of a brush: its strands stand on end, so that from the side they run up and down and from above only
/// their tips are seen. It is painted on the head laid out flat from the crown, in degrees.
fn brush(scene: &mut Scene, b: &Build) -> usize {
    let paint = scene.material(
        b.colors.hair.map(f64::from),
        Stuff::Hair,
        Some(Box::new(|x, y, hit| {
            let far = x.hypot(y);
            let turn = x.atan2(y) / RAD;
            let tips =
                noise(x * 0.3, y * 0.3) - 0.5 + 0.6 * (noise(x * 0.75 + 17.0, y * 0.75) - 0.5);
            // a whole number of strands goes round, so that they close behind the head
            let round = turn.to_radians().sin_cos();
            let strands = noise(round.0 * 17.0 + 40.0, round.1 * 17.0 + far * 0.02) - 0.5
                + 0.5 * (noise(round.0 * 41.0, round.1 * 41.0 + far * 0.04 + 9.0) - 0.5);
            let side = step(30.0, 62.0, far);
            let shine = 0.16 * bump(far - 44.0, 14.0);
            hit.light =
                mix(0.62 * tips, 0.5 * strands, side) + shine - 0.08 * step(90.0, 130.0, far);
        })),
    );
    scene.materials[paint].weight = 1.2;
    paint
}

/// The crosswise rows of a parting from the brow to the crown.
const STEPS: usize = 14;

/// The line of scalp along a parting, as wide as `parting` says: a strip of skin from the hairline over the brow back
/// to the crown, where it closes, and on each side of it the hair rising from it and going down again into the mass.
/// Hair on end and ropes show none of their own, nor does a place the razor or baldness has left bare.
fn parted(scene: &mut Scene, b: &Build, cut: &Hairdo) {
    let wide = clamp(cut.parting, 0.0, Hairdo::PARTING[1]) * (1.0 - clamp(cut.stand, 0.0, 1.0));
    let Some(at) = parting(cut) else {
        return;
    };
    if wide <= 0.0 || cut.ropes > 0.0 {
        return;
    }
    // how much there is of the valley at all: it comes in with the measure
    let much = clamp(wide / 0.006, 0.0, 1.0);
    let bound = b.who.person.bandage && !hats::colored(b.who.person.hat);
    // a place of the skull that lies `x` to the side, at an angle over the middle from the front to the back
    let place = |x: f64, angle: f64| {
        let (y, z) = (angle * RAD).sin_cos();
        let mut far = 0.45;
        let mut at = (0.0, 0.0, [0.0; 3]);
        for _ in 0..3 {
            let p = [x, MIDDLE[1] + far * y, MIDDLE[2] + far * z];
            let lon = p[0].atan2(p[2]) / RAD;
            let lat = clamp(p[1] / len(p), -1.0, 1.0).asin() / RAD;
            let on = b.skull.on(lon, lat);
            far = len(sub(on, MIDDLE));
            at = (lon, lat, on);
        }
        at
    };
    let grows = |angle: f64| {
        let (lon, lat, _) = place(at, angle);
        inside_at(cut, lon, lat)
    };
    // from the hairline over the brow to the crown
    let end = 122.0;
    let mut from = 20.0;
    while from < 90.0 && grows(from) <= 0.0 {
        from += 1.0;
    }
    if from >= 90.0 {
        return;
    }
    let skin = blend(b.colors.skin, b.colors.hair, 0.12);
    let skin = scene.material(skin.map(f64::from), Stuff::Skin, None);
    scene.materials[skin].weight = 1.8;
    // across: how far from the parting in half widths of the line and in shares of the slope, and how high
    let flank = 2.2 * wide + 0.022 * much;
    // how far the valley stands over the mass, in head heights: over the sheets that lie there
    let lips = (0.03 + 0.12 * cut.lift.max(0.0)) * much;
    let across: [&[[f64; 3]]; 3] = [
        &[[-1.0, -1.0, -0.3], [-1.0, -0.5, 1.0], [-1.0, 0.0, 0.85]],
        &[[-1.0, 0.0, 0.85], [1.0, 0.0, 0.85]],
        &[[1.0, 0.0, 0.85], [1.0, 0.5, 1.0], [1.0, 1.0, -0.3]],
    ];
    for (i, cols) in across.into_iter().enumerate() {
        let mut places = Vec::with_capacity(STEPS * cols.len());
        for r in 0..STEPS {
            let share = r as f64 / (STEPS - 1) as f64;
            let angle = mix(from, end, share);
            let open = 1.0 - step(0.75, 1.0, share);
            for &[side, slope, high] in cols {
                let x = at + side * 0.5 * wide * open + slope * flank;
                let (lon, lat, on) = place(x, angle);
                let deep = depth(cut, None, lon, lat).max(0.0);
                let edge = inside_at(cut, lon, lat);
                let lift = if edge > 0.0 {
                    // at the hairline and at the crown it comes out of the mass and goes back into it
                    let there = step(0.0, 6.0, edge) * (1.0 - step(0.9, 1.0, share));
                    // toward the crown it sinks, or its end would stand up over the head
                    let low = 1.0 - 0.6 * step(0.4, 0.85, share);
                    mix(-0.012, lips * low / len(sub(on, MIDDLE)) * high, there)
                } else {
                    -0.04
                };
                let k = 1.0 + deep + lift;
                let mut p: V3 = std::array::from_fn(|n| MIDDLE[n] + (on[n] - MIDDLE[n]) * k);
                p[0] = x + (p[0] - on[0]).clamp(-0.004, 0.004);
                let paint = cap_on(cut, [x, on[1], on[2]], lon, lat, deep);
                places.push((p, unit(sub(on, MIDDLE)), paint));
            }
        }
        let n = cols.len();
        let sheet = Sheet {
            rows_at: Some((0..STEPS).map(|r| r as f64).collect()),
            cols_at: Some((0..n).map(|c| c as f64).collect()),
            ..Sheet::new(0.0, 0.0)
        };
        let mat = if i == 1 { skin } else { b.mats.mane };
        let start = scene.surf("scalp", mat, &sheet, |_, _, r, c| {
            let p = places[r * n + c].0;
            free(b, if bound { tied(b, p) } else { p })
        });
        for (vertex, (_, out, paint)) in scene.vertices[start..].iter_mut().zip(&places) {
            vertex.on = paint.map(|x| x as f32);
            let out = app(&b.k.f.head, *out);
            let slope = vertex.slope.map(f64::from);
            let out = if dot(slope, out) < 0.0 {
                mul(out, -1.0)
            } else {
                out
            };
            // a shallow valley: lit mostly as the head under it is
            vertex.slope = unit(mixv(slope, out, 0.85)).map(|x| x as f32);
        }
    }
}

/// How many colours the skin of a fade is painted in: so close that the grain of the stubble hides the steps.
const SHADES: usize = 14;

/// The skin of a fade: a film over the head outside the edge of a shave, `fade` degrees wide, on which the stubble
/// darkens evenly from what is shaven to the roots of the hair. It goes on a little inside the edge, where the mass
/// comes out of it. Where hair has gone and there is little of it to fade into, it stays as the shaven skin is.
fn fading(scene: &mut Scene, b: &Build, cut: &Hairdo) {
    let fade = clamp(cut.fade, 0.0, Hairdo::FADE[1]);
    if fade <= 0.0 || cut.shave == Shave::None {
        return;
    }
    let (hair, skin) = (b.colors.hair, b.colors.skin);
    let shades: Vec<usize> = (0..SHADES)
        .map(|i| {
            let share = mix(cut.stubble, cut.skin, i as f64 / (SHADES - 1) as f64);
            let share = clamp(share, 0.0, 1.0);
            // what is shaven is painted as the skin of the head is there, so that the fade begins with no step
            let color = if i == 0 && share < 0.1 {
                blend(hair, [0x1c, 0x10, 0x18], 0.12)
            } else {
                blend(hair, skin, share)
            };
            scene.material(color.map(f64::from), Stuff::Skin, None)
        })
        .collect();
    for &shade in &shades {
        scene.materials[shade].weight = 1.5;
    }
    let paint = scene.material(
        skin.map(f64::from),
        Stuff::Skin,
        Some(Box::new(move |lon, t, hit| {
            let t = clamp(t, 0.0, 1.0);
            let grain = noise(lon * 1.7, t * fade * 1.5) - 0.5;
            let dither = noise(lon * 0.9 + 31.0, t * fade * 0.8) - 0.5;
            let at = step(0.0, 1.0, t) * (SHADES - 1) as f64 + 1.6 * dither;
            hit.mat = shades[clamp(at.round(), 0.0, (SHADES - 1) as f64) as usize];
            hit.light += grain * mix(0.3, 0.2, t);
        })),
    );
    scene.materials[paint].weight = 1.5;
    let lons = &b.skull.lons;
    let nc = lons.len();
    // every other row of the skull is fine enough for a colour that changes over many degrees
    let lats: Vec<f64> = b
        .skull
        .ys
        .iter()
        .step_by(2)
        .map(|y| clamp(y * 2.0, -1.0, 1.0).asin() / RAD)
        .collect();
    let above = 0.4 * fade + 2.0;
    // how far inside the hair a place is, how far inside what has roots, and whether a razor made the difference
    let place = |lat: f64, lon: f64| {
        let d = lon.abs();
        let [edge, root] = [inside_at(cut, lon, lat), rooted(cut, d, lat)];
        (edge, root, root - edge > 0.5)
    };
    let wanted: Vec<usize> = (0..lats.len())
        .filter(|&r| {
            lons.iter().any(|&lon| {
                let (edge, root, shaven) = place(lats[r], lon);
                root > 0.0 && shaven && edge > -fade && edge < above
            })
        })
        .collect();
    let (Some(&first), Some(&last)) = (wanted.first(), wanted.last()) else {
        return;
    };
    let lats = &lats[first.saturating_sub(1)..(last + 2).min(lats.len())];
    let rows = lats.len();
    let mut places = Vec::with_capacity(rows * nc);
    for &lat in lats {
        for &lon in lons {
            let (edge, root, shaven) = place(lat, lon);
            // only where hair would grow, and not deep under hair that no razor has been near
            let shown =
                root > 0.0 && edge > -fade - 4.0 && (edge <= 0.0 || shaven && edge < above + 7.0);
            let k = if shown { 1.009 } else { 0.97 };
            let on = b.skull.on(lon, lat);
            let p: V3 = std::array::from_fn(|i| MIDDLE[i] + (on[i] - MIDDLE[i]) * k);
            let dark = clamp(1.0 + edge / fade, 0.0, 1.0) * step(1.0, 14.0, root);
            places.push((p, unit(sub(on, MIDDLE)), [lon, dark]));
        }
    }
    let sheet = Sheet {
        rows_at: Some((0..rows).map(|r| r as f64).collect()),
        cols_at: Some(lons.clone()),
        ..Sheet::new(0.0, 0.0)
    };
    let start = scene.surf("scalp", paint, &sheet, |_, _, r, c| {
        free(b, places[r * nc + c].0)
    });
    for (vertex, (_, out, on)) in scene.vertices[start..].iter_mut().zip(&places) {
        let out = app(&b.k.f.head, *out);
        let slope = vertex.slope.map(f64::from);
        let out = if dot(slope, out) < 0.0 {
            mul(out, -1.0)
        } else {
            out
        };
        // lit as the head under it is
        vertex.slope = unit(mixv(slope, out, 0.5)).map(|x| x as f32);
        vertex.on = on.map(|x| x as f32);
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
            let mut wall = (1.0 - x.powi(4)).max(0.0).sqrt();
            if cut.fade > 0.0 {
                // a faded strip comes out of the skin over as many degrees from its edge, or over all of its width
                let wide = angle / RAD;
                wall *= step(0.0, cut.fade.min(wide), (1.0 - x.abs()) * wide);
            }
            let p = add(base, mul(middle, 0.4 * high * ends * wall - 0.002));
            let on = grain.map_or_else(
                || [x * half / BUNDLE, CAP + along],
                |kind| around(u, even, 0.0, kind),
            );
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
