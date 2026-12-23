//! What lies over the garment: the over-clothes and the neckwear, a little above the cloth, and the bandage
//! round the head, a little above the hair.
use super::bust::{Garment, Neckring};
use super::head::Head;
use super::mesh::{mix, smooth, Mesh};
use crate::character::{Neckwear, Over};
use crate::geometry::Part;
use crate::material_ids as material;
use std::f64::consts::{PI, TAU};

/// The height of over-clothes over the cloth, and of neckwear over those.
const OVER: f64 = 7.0;
const NECK: f64 = 12.0;
/// Panels end below the picture.
const HEM: f64 = 800.0;

/// A strip of the given width along a line on the front of the garment.
fn strip(
    mesh: &mut Mesh,
    kind: u8,
    garment: &Garment,
    steps: usize,
    width: f64,
    lift: f64,
    line: impl Fn(f64) -> [f64; 2],
) {
    garment.panel(mesh, kind, [6, steps], |u, v| {
        let [x, y] = line(v);
        let [ax, ay] = line((v - 0.02).max(0.0));
        let [bx, by] = line((v + 0.02).min(1.0));
        let length = (bx - ax).hypot(by - ay).max(0.001);
        let t = (u - 0.5) * width;
        [
            x + t * (by - ay) / length,
            y - t * (bx - ax) / length,
            lift + 2.0 * (PI * u).sin(),
        ]
    });
}

fn button(mesh: &mut Mesh, garment: &Garment, [x, y]: [f64; 2], radius: f64, kind: u8, lift: f64) {
    let center = [x, y, garment.depth(x, y) + lift];
    mesh.oval(kind, center, [radius, radius, 5.0], 14);
}

pub(super) fn add_over(mesh: &mut Mesh, over: Over, garment: &Garment, ring: Neckring) {
    match over {
        Over::Apron | Over::LeatherApron => {
            let (half, top) = if over == Over::Apron {
                (78.0, 590.0)
            } else {
                (95.0, 576.0)
            };
            garment.panel(mesh, material::OVER, [34, 40], |u, v| {
                let x = 200.0 + (2.0 * u - 1.0) * (half + 14.0 * v);
                [x, mix(top, HEM, v), OVER]
            });
            for side in [-1.0, 1.0] {
                let foot = [200.0 + side * (half - 12.0), top + 4.0];
                let head = 200.0 + side * 80.0;
                let neck = [head, ring.height(side * 80.0) - 4.0];
                strip(mesh, material::OVER, garment, 14, 20.0, OVER, |v| {
                    [mix(foot[0], neck[0], v), mix(foot[1], neck[1], v)]
                });
            }
        }
        Over::Smock => {
            // A second, looser garment with a wide round neck.
            mesh.grid(material::OVER, 112, 56, |u, v| {
                let a = TAU * u;
                let (sn, cs) = a.sin_cos();
                let top = 0.21 * cs.max(0.0).powi(6);
                let v = mix(top, 1.0, v);
                let [x, y, z] = garment.cloth(a, v);
                [x + 6.0 * sn, y - 2.0, z + 7.0 * cs]
            });
        }
        Over::Tabard => {
            garment.panel(mesh, material::OVER, [36, 40], |u, v| {
                let aside = (2.0 * u - 1.0) * 85.0;
                let top = ring.height(aside) + 1.0;
                [200.0 + aside, mix(top, HEM, v), OVER]
            });
        }
        Over::Waistcoat => {
            for side in [-1.0, 1.0] {
                garment.panel(mesh, material::OVER, [28, 40], |u, v| {
                    let level = mix(530.0, HEM, v);
                    // The V closes above the first button.
                    let inner = mix(-1.0, 56.0, ((652.0 - level) / 80.0).clamp(0.0, 1.0));
                    let outer = 150.0 + 30.0 * smooth((level - 590.0) / 120.0);
                    let aside = side * mix(inner, outer, u);
                    let y = level.max(ring.height(aside) - 1.0);
                    [200.0 + aside, y, OVER + side * 0.5]
                });
            }
            for y in [652.0, 686.0] {
                button(
                    mesh,
                    garment,
                    [200.0, y],
                    12.0,
                    material::NOSTRIL,
                    OVER + 2.0,
                );
            }
        }
    }
}

/// A soft tube round the neckline with two short ends over the shirt.
pub(super) fn scarf(mesh: &mut Mesh, kind: u8, garment: &Garment, ring: Neckring, lift: f64) {
    mesh.grid(kind, 88, 20, |u, v| {
        let a = TAU * u;
        let b = TAU * v;
        let [x, y, z] = ring.point(a);
        let radial = 6.0 + 14.0 * b.cos();
        let rise = 23.0 * b.sin() - 11.0 + 4.0 * (a * 3.0 + b * 2.0).sin();
        [x + radial * a.sin(), y + rise, z + radial * a.cos()]
    });
    for side in [-1.0, 1.0] {
        garment.panel(mesh, kind, [20, 28], |u, v| {
            let x =
                213.0 + side * (17.0 + 17.0 * (u * 2.0 - 1.0)) + 12.0 * (v * 2.0).sin() + v * 15.0;
            let y = 566.0 + if side > 0.0 { 91.0 } else { 123.0 } * v + 8.0 * u;
            [x, y, lift + 3.0 * (PI * u).sin() * (PI * v).sin()]
        });
    }
}

pub(super) fn add_neckwear(
    mesh: &mut Mesh,
    neck: Neckwear,
    garment: &Garment,
    ring: Neckring,
    part_side: f64,
) {
    match neck {
        Neckwear::Scarf => scarf(mesh, material::NECK, garment, ring, NECK),
        Neckwear::Tape => {
            mesh.grid(material::NECK, 72, 10, |u, v| {
                let a = TAU * u;
                let b = TAU * v;
                let [x, y, z] = ring.point(a);
                let r = 10.0 + 4.0 * b.cos();
                [x + r * a.sin(), y - 4.0 + 11.0 * b.sin(), z + r * a.cos()]
            });
            for side in [-1.0, 1.0] {
                let top = ring.height(side * 58.0) - 6.0;
                strip(mesh, material::NECK, garment, 24, 22.0, NECK, |v| {
                    [200.0 + side * (58.0 - 8.0 * v), mix(top, 730.0, v)]
                });
            }
        }
        Neckwear::Chain => {
            strip(mesh, material::NECK, garment, 48, 17.0, NECK, |v| {
                let t = 2.0 * v - 1.0;
                let top = ring.height(96.0) - 4.0;
                [200.0 + 96.0 * t, top + (652.0 - top) * (1.0 - t * t)]
            });
            button(mesh, garment, [200.0, 668.0], 25.0, material::NECK, NECK);
        }
        Neckwear::Strap => {
            strip(mesh, material::NECK, garment, 40, 46.0, NECK, |v| {
                let aside = part_side * mix(150.0, -105.0, v);
                [200.0 + aside, mix(564.0, 730.0, v)]
            });
            let buckle = [200.0 + part_side * 66.0, 618.0];
            button(mesh, garment, buckle, 16.0, material::TEETH, NECK + 3.0);
        }
    }
}

/// What of a hood or a headscarf lies on the shoulders, ending in a point before the breast.
pub(super) fn add_mantle(mesh: &mut Mesh, garment: &Garment, hood: bool) {
    let (deep, lift) = if hood { (0.42, 15.0) } else { (0.3, 10.0) };
    mesh.grid(material::HAT, 96, 20, |u, v| {
        let a = TAU * u;
        let (sn, cs) = a.sin_cos();
        let point = 0.12 * cs.max(0.0).powi(8);
        let [x, y, z] = garment.cloth(a, v * (deep + point));
        [x + lift * sn, y - 4.0, z + lift * cs]
    });
}

/// The middle and the height of the bandage.
const BROW: f64 = 238.0;
const BAND: f64 = 46.0;
/// The turn of the head that the bandage goes round.
const AXIS: f64 = -12.0;
const SECTORS: usize = 48;

fn sector(x: f64, z: f64) -> usize {
    let turn = (x - 200.0).atan2(z - AXIS) / TAU;
    ((turn.rem_euclid(1.0) * SECTORS as f64).round() as usize) % SECTORS
}

/// How far from the axis the head and the hair reach, sector by sector, at one height.
fn girth(head: &Head, hair: &Part, level: f64) -> [f64; SECTORS] {
    let mut reach = [0.0_f64; SECTORS];
    let mut take = |x: f64, z: f64| {
        let k = sector(x, z);
        reach[k] = reach[k].max((x - 200.0).hypot(z - AXIS));
    };
    let row = head.profile(level);
    for i in 0..4 * SECTORS {
        let a = TAU * i as f64 / (4 * SECTORS) as f64;
        let c = a.cos();
        let x = row.center + a.sin() * row.width;
        let z = if c > 0.0 {
            head.depth(x, level)
        } else {
            row.side + (row.side - row.back) * c
        };
        take(x, z);
    }
    for v in &hair.vertices {
        let [x, y, z] = v.position.map(f64::from);
        if (y - level).abs() < 12.0 {
            take(x, z);
        }
    }
    // A band is taut: it bridges the hollows between locks.
    for _ in 0..3 {
        let old = reach;
        for k in 0..SECTORS {
            let near = (old[(k + SECTORS - 1) % SECTORS] + old[(k + 1) % SECTORS]) * 0.5;
            reach[k] = old[k].max(near);
        }
    }
    reach
}

pub(super) fn add_bandage(mesh: &mut Mesh, head: &Head, hair: &Part, knot: Option<f64>) {
    let levels = [-0.5, 0.0, 0.5].map(|t| BROW + t * BAND);
    let reach = levels.map(|level| girth(head, hair, level));
    // The linen is the pale stuff of the teeth, shaded as cloth on the accessories.
    mesh.grid(material::TEETH, 96, 6, |u, v| {
        let a = TAU * u;
        let at = u * SECTORS as f64;
        let (k, t) = (at.floor() as usize % SECTORS, at.fract());
        let row = (v * 2.0).min(1.999);
        let (j, s) = (row.floor() as usize, row.fract());
        let radius = |j: usize| mix(reach[j][k], reach[j][(k + 1) % SECTORS], t);
        let r = mix(radius(j), radius(j + 1), s) + 5.0;
        // It sits lower at the nape.
        let y = BROW + (v - 0.5) * BAND + 14.0 * (-a.cos()).max(0.0);
        [200.0 + r * a.sin(), y, AXIS + r * a.cos()]
    });
    if let Some(side) = knot {
        let a: f64 = side * 1.2;
        let sector = ((a.rem_euclid(TAU) / TAU * SECTORS as f64) as usize) % SECTORS;
        let r = reach[1][sector] + 12.0;
        let at = [200.0 + r * a.sin(), BROW, AXIS + r * a.cos()];
        mesh.oval(material::TEETH, at, [19.0, 22.0, 16.0], 12);
        for drop in [24.0, 40.0] {
            let tail = [at[0] + side * (drop - 30.0) * 0.4, BROW + drop, at[2]];
            mesh.oval(material::TEETH, tail, [8.0, 13.0, 8.0], 8);
        }
    }
}
