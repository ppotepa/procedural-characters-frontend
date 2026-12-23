//! The hair: a shell over the scalp plus swept strands, in the order of the seeded draws.
mod loose;
mod plait;
mod scalp;
mod tied;

use super::hats::hair_cuff;
use super::head::Head;
use super::mesh::{cross, direction, smooth, Mesh};
use crate::character::{random_source, Cut, Hat, Person};
use crate::material_ids as material;
use loose::{add_back, add_curls, add_fall, add_hanging, add_ringlets, add_sweeps, Fall};
use scalp::Scalp;
use std::f64::consts::TAU;
use tied::{
    add_bands, add_bun, add_clumps, add_crown, add_forelock, add_high_tail, add_knot, add_plait,
    add_ponytail, add_quiff, add_spikes,
};
pub(super) use tied::{add_beard_plait, rope};

/// The shape of one strand.
struct Lock {
    width: f64,
    depth: f64,
    weight: f64,
    phase: f64,
    rows: usize,
    cols: usize,
}

/// Sample a centreline once, transporting the cross section along the guide. The first ring collapses to a
/// scalp point. The fourth coordinate is a static influence for later motion, never an offset to the rest.
fn strand(mesh: &mut Mesh, lock: Lock, guide: impl Fn(f64) -> [f64; 3]) {
    let rows = lock.rows;
    let path: Vec<[f64; 3]> = (0..=rows).map(|i| guide(i as f64 / rows as f64)).collect();
    let mut axis: Option<[f64; 3]> = None;
    let rings: Vec<_> = (0..=rows)
        .map(|i| {
            let p = path[i];
            let a = path[i.saturating_sub(1)];
            let b = path[(i + 1).min(rows)];
            let along = direction([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
            let previous = axis.unwrap_or_else(|| {
                let normal = direction([p[0] - 200.0, (p[1] - 217.0).min(0.0), p[2] + 10.0]);
                let parallel: f64 = (0..3).map(|k| normal[k] * along[k]).sum();
                if parallel.abs() <= 0.96 {
                    normal
                } else if along[1].abs() < 0.9 {
                    [0.0, 1.0, 0.0]
                } else {
                    [1.0, 0.0, 0.0]
                }
            });
            let across = direction(cross(along, previous));
            let normal = cross(across, along);
            axis = Some(normal);
            (p, across, normal)
        })
        .collect();
    mesh.grid_flex(material::HAIR, lock.cols, rows, |u, t| {
        let (p, across, normal) = rings[(t * rows as f64).round() as usize];
        let angle = TAU * u;
        let taper = smooth(t / 0.23) * (1.0 - smooth((t - 0.58) / 0.42)).powf(0.45);
        let size = taper * (1.0 + 0.07 * (4.0 * angle + lock.phase + 4.0 * t).cos());
        let a = size * lock.width * angle.cos();
        let b = size * lock.depth * angle.sin();
        let [x, y, z] = std::array::from_fn(|k| p[k] + a * across[k] + b * normal[k]);
        [x, y, z, lock.weight * smooth((t - 0.35) / 0.65)]
    });
}

/// Root rows sit just inside each brim or cuff; longer lengths emerge only below the overhang. No dome or
/// raised parting is made inside hats.
pub(super) fn add_hair(mesh: &mut Mesh, head: &Head, person: &Person, under_hat: bool) {
    let mut random = random_source(&format!("hair3d/{}", person.identity.phase));
    let mut rand = move || random.next();
    let cut = person.cut;
    if cut == Cut::Shaved {
        // Only the shade on the skin, which is painted.
        return;
    }
    if under_hat && matches!(person.hat, Some(Hat::Coif | Hat::Headscarf | Hat::Hood)) {
        add_brow_line(mesh, head);
        return;
    }
    let (curls, buzz) = (cut == Cut::Curls, cut == Cut::Buzz);
    let tied = cut.is_tied();
    let hanging = matches!(cut, Cut::Bob | Cut::Long | Cut::Waves);
    let hat = under_hat.then(|| person.hat.unwrap_or(Hat::Cap));
    let start = hat.map_or(95.0, hair_cuff);
    let clear = match hat {
        Some(Hat::Bucket) => 253.0,
        Some(_) => start + 20.0,
        None => 95.0,
    };
    // The phase and the parting side are the person's own, but their draws keep their places.
    let _ = (rand(), rand());
    let (phase, sign) = (person.hair_phase, person.part_side);
    let part = sign * (if cut == Cut::SidePart { 0.45 } else { 0.06 } + rand() * 0.41);
    // Wet hair lies flat.
    let wet = 1.0 - 0.45 * person.marks.wet.min(1.0);
    let lift = wet
        * (0.78 + rand() * 0.43)
        * match cut {
            Cut::Buzz => 4.0,
            Cut::Curls => 40.0,
            Cut::Pixie => 17.0,
            Cut::Crop => 31.0,
            Cut::CloseCurls => 22.0,
            Cut::Bowl => 46.0,
            Cut::Undercut => 26.0,
            Cut::Receding => 17.0,
            Cut::Tonsure => 24.0,
            Cut::Forelock => 19.0,
            Cut::CentrePart => 17.0,
            Cut::HalfUp | Cut::Ringlets => 19.0,
            Cut::SidePart => 23.0,
            Cut::Waves => 21.0,
            Cut::Bob => 19.0,
            Cut::Long => 16.0,
            Cut::Bun => 11.0,
            Cut::Ponytail
            | Cut::Braid
            | Cut::TwinBraids
            | Cut::HighTail
            | Cut::Crown
            | Cut::LowBun => 12.0,
            Cut::Shaved => 0.0,
        };
    let front_y = if cut == Cut::HalfUp {
        196.0
    } else if tied {
        200.0
    } else if buzz {
        216.0
    } else if curls {
        213.0
    } else {
        207.0
    } + rand() * 22.0
        - 11.0;
    let temple = 9.0 + rand() * 19.0;
    let offset = rand() * 12.0 - 6.0;
    let part = if cut == Cut::TwinBraids { 0.0 } else { part };
    let scalp = Scalp {
        head,
        cut,
        hat,
        start,
        clear,
        phase,
        sign,
        part,
        lift,
        front_y,
        temple,
        offset,
        recede: if hat.is_none() && shows_hairline(cut) {
            person.aging.recede
        } else {
            0.0
        },
    };
    mesh.grid(material::HAIR, if buzz { 192 } else { 160 }, 52, |u, v| {
        scalp.shell(TAU * (u - 0.5), v, 1.0, 0.0)
    });

    // Cuts with an edge of their own have no stray hairs over it.
    let shaped = matches!(
        cut,
        Cut::CloseCurls
            | Cut::Bowl
            | Cut::Undercut
            | Cut::CentrePart
            | Cut::Receding
            | Cut::Tonsure
            | Cut::Forelock
    );
    if !shaped {
        add_fine(mesh, &scalp, &mut rand);
    }
    let greys = person.aging.grey_temples * (1.0 - person.aging.grey / 0.75).max(0.0);
    if greys > 0.05 && hat.is_none() && cut != Cut::Undercut {
        add_greys(mesh, &scalp, greys);
    }
    if person.marks.wet > 0.0 && hat.is_none() && !buzz {
        add_wet(mesh, &scalp);
    }
    if buzz {
        return;
    }

    let bare = hat.is_none();
    if curls && bare {
        add_curls(mesh, &scalp, &mut rand);
    } else if bare
        && matches!(
            cut,
            Cut::Crop | Cut::Pixie | Cut::SidePart | Cut::Waves | Cut::Bob | Cut::Long
        )
    {
        add_sweeps(mesh, &scalp, &mut rand);
    }
    if hanging {
        add_hanging(mesh, &scalp, person.gender, &mut rand);
    }
    if tied && bare {
        add_bands(mesh, &scalp, &mut rand);
    }
    match cut {
        Cut::Bun if bare => {
            add_bun(mesh, &scalp, &mut rand);
            add_knot(mesh, [200.0 + sign * 22.0, 46.0, -45.0], 70.0);
        }
        Cut::Pixie if bare => add_spikes(mesh, &scalp, &mut rand),
        Cut::Undercut if bare => add_quiff(mesh, &scalp, &mut rand),
        Cut::CloseCurls if bare => add_clumps(mesh, &scalp, &mut rand),
        Cut::Forelock if bare => add_forelock(mesh, &scalp, &mut rand),
        Cut::Crown if bare => add_crown(mesh, &scalp),
        Cut::HighTail if bare => add_high_tail(mesh, &scalp, &mut rand),
        Cut::LowBun => add_knot(mesh, [200.0 - sign * 152.0, 466.0, -30.0], 74.0),
        Cut::Ponytail => add_ponytail(mesh, &scalp, &mut rand),
        Cut::Braid => add_plait(mesh, &scalp, sign),
        Cut::TwinBraids => {
            add_plait(mesh, &scalp, sign);
            add_plait(mesh, &scalp, -sign);
        }
        // Past the shoulders: it fills the space behind the neck.
        Cut::Long => add_back(mesh, 188.0, 650.0),
        Cut::Ringlets => {
            add_back(mesh, 165.0, 520.0);
            add_ringlets(mesh, &scalp, &mut rand);
        }
        Cut::CentrePart => {
            let fall = Fall {
                open: 0.92,
                bottom: 525.0,
                out: 13.0,
                flare: 8.0,
            };
            add_fall(mesh, &scalp, fall);
        }
        Cut::HalfUp => {
            add_back(mesh, 174.0, 610.0);
            if bare {
                add_knot(mesh, [200.0, 78.0, -35.0], 54.0);
            }
        }
        _ => {}
    }
}

/// Cuts short and loose enough to show the hairline going back.
fn shows_hairline(cut: Cut) -> bool {
    use Cut::*;
    matches!(
        cut,
        Crop | Buzz | SidePart | Pixie | Curls | CloseCurls | Undercut
    )
}

/// Grey comes first to the temples: a few thin strands that fall with the hair from the upper temple to
/// before and above the ears.
fn add_greys(mesh: &mut Mesh, scalp: &Scalp, share: f64) {
    let out = if matches!(scalp.cut, Cut::Bob | Cut::Long | Cut::Waves) {
        16.0
    } else {
        3.5
    };
    let first = mesh.part.vertices.len();
    for side in [-1.0, 1.0] {
        let count = (2.0 + 2.0 * share).round() as u32;
        for i in 0..count {
            let k = f64::from(i);
            let lock = Lock {
                width: 3.4,
                depth: 2.5,
                weight: 0.0,
                phase: k,
                rows: 12,
                cols: 6,
            };
            strand(mesh, lock, |t| {
                let a = side * (1.0 + 0.14 * k + 0.16 * t);
                let v = 0.68 + 0.05 * (k % 3.0) + 0.3 * t;
                scalp.shell(a, v.min(0.97), 1.0, out)
            });
        }
    }
    for vertex in &mut mesh.part.vertices[first..] {
        vertex.material = material::GREYS;
    }
}

/// Wet hair falls onto the forehead in a few strings.
fn add_wet(mesh: &mut Mesh, scalp: &Scalp) {
    for i in 0..6 {
        let a = -0.62 + 0.25 * f64::from(i) + 0.03 * f64::from(i % 2);
        // Where the cut leaves the forehead bare there is nothing to fall.
        let edge = scalp.edge(a);
        if edge < 150.0 || matches!(scalp.cut, Cut::Tonsure | Cut::Forelock) {
            continue;
        }
        let from = scalp.root(a, edge - 30.0);
        let lock = Lock {
            width: 7.0,
            depth: 4.0,
            weight: 0.0,
            phase: f64::from(i),
            rows: 14,
            cols: 6,
        };
        let drop = 46.0 + 14.0 * f64::from(i % 3);
        strand(mesh, lock, |t| {
            let y = from[1] + drop * t;
            let x = from[0] + 7.0 * (5.0 * t).sin();
            [x, y, scalp.head.depth(x, y) + 6.0]
        });
    }
}

/// Baby hairs and short temple hairs interrupt the hairline, including on close cuts. Their short tips stay
/// fixed under a hat.
fn add_fine(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let (hat, clear, part) = (scalp.hat, scalp.clear, scalp.part);
    let buzz = scalp.cut == Cut::Buzz;
    let fine = if buzz { 118 } else { 51 };
    for i in 0..fine {
        let a = (f64::from(i) + rand()) / f64::from(fine) * 2.96 - 1.48;
        if hat.is_some() && scalp.edge(a) < clear + 3.0 {
            continue;
        }
        let width = if buzz {
            0.9 + rand() * 1.7
        } else {
            1.05 + rand() * 2.2
        };
        let offset =
            if a > part { 1.0 } else { -1.0 } * (0.04 + rand() * if buzz { 0.05 } else { 0.18 });
        let length = if buzz { 3.0 } else { 4.0 } + rand() * if buzz { 6.0 } else { 11.0 };
        let arc = rand() * TAU;
        let lock = Lock {
            width,
            depth: width * 0.55,
            weight: if hat.is_some() || buzz { 0.0 } else { 0.08 },
            phase: arc,
            rows: 8,
            cols: 6,
        };
        strand(mesh, lock, |t| {
            let az = a + offset * t;
            let mut p = scalp.shell(
                az,
                0.85 + 0.15 * t,
                smooth(t * 3.0),
                t * if buzz { 1.7 } else { 4.0 },
            );
            p[1] += length * t * t;
            p
        });
    }
}

/// All that shows of the hair under a cloth that frames the face.
fn add_brow_line(mesh: &mut Mesh, head: &Head) {
    mesh.grid_flex(material::HAIR, 72, 8, |u, v| {
        let turn = (2.0 * u - 1.0) * 1.05;
        let y = 182.0 + v * (38.0 + 30.0 * turn * turn + 3.0 * (turn * 19.0).sin());
        let row = head.profile(y);
        let x = row.center + turn.sin() * (row.width + 3.0);
        [x, y, head.depth(x, y) + 4.0, 0.0]
    });
}
