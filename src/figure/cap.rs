//! The mass of the hair on the skull: how far it stands off, where it is parted, and how its strands are painted
//! along the way it is combed.
use super::build::Build;
use super::clump::{BUNDLE, CAP};
use super::hair::{free, tied, Hairline};
use super::hairdo::{Hairdo, Run};
use super::hats::{self, Covered};
use super::math::{bump, clamp, cross, dot, len, mix, mul, step, sub, unit, RAD, V3};
use super::scalp::inside;
use super::scene::{Scene, Sheet};
use super::ties::gathered;

/// How far the hair of a cut stands off the skull at a place, in shares of the head's width: nothing at the hairline,
/// and less than nothing, so inside the skull, where none grows or a hat sits.
pub(super) fn depth(cut: &Hairdo, cover: Option<Hairline>, lon: f64, lat: f64) -> f64 {
    let d = lon.abs();
    let mut edge = inside(cut, d, lat);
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
pub(super) fn parting(cut: &Hairdo) -> Option<f64> {
    match cut.run {
        Run::Centre => Some(0.0),
        Run::Side => Some(0.11),
        _ => None,
    }
}

/// Where a place of the cap lies in the flow of the hair: the bundle it belongs to, counted across the flow, and the
/// share of its way from the root. Along the back of the head, where the sheet is sewn, the count does not break.
fn cap_on(cut: &Hairdo, p: V3, lon: f64, lat: f64) -> [f64; 2] {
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
