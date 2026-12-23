//! The garments of the village. Borders, laces, clasps, rings and seams are painted on the cloth; only what
//! changes the outline is built.
use super::bust::{Garment, Neckring};
use super::mesh::{mix as lerp, Mesh};
use super::paint::{band, inside, mix, Painted};
use crate::character::Outfit;
use crate::material_ids as material;
use std::f64::consts::{PI, TAU};

/// Undyed linen, gold and steel, as linear light.
const LINEN: [f32; 3] = [0.74, 0.69, 0.56];
const GOLD: [f32; 3] = [0.72, 0.46, 0.06];
const STEEL: [f32; 3] = [0.25, 0.29, 0.35];

/// What is built: a standing collar and a fur one. The others are flat.
pub(super) fn add_garment(mesh: &mut Mesh, outfit: Outfit, garment: &Garment, ring: Neckring) {
    match outfit {
        Outfit::Kaftan => standing_collar(mesh, ring),
        Outfit::FurCoat => fur_collar(mesh, garment),
        _ => {}
    }
}

fn standing_collar(mesh: &mut Mesh, ring: Neckring) {
    // Open a little at the throat.
    mesh.grid(material::FABRIC, 72, 8, |u, v| {
        let a = lerp(0.24, TAU - 0.24, u);
        let [x, y, z] = ring.point(a);
        let narrow = 1.0 - 0.08 * v;
        [
            200.0 + (x - 200.0) * narrow + 7.0 * a.sin(),
            y - 52.0 * v,
            (z + 6.0) * narrow - 6.0 + 4.0 * a.cos(),
        ]
    });
}

/// One broad collar round the neck, its two ends meeting at the breast.
fn fur_collar(mesh: &mut Mesh, garment: &Garment) {
    for side in [-1.0, 1.0] {
        garment.panel(mesh, material::FUR, [14, 48], |u, v| {
            // From behind the shoulder of the neck down to the middle of the breast.
            let centre = [
                lerp(132.0, 30.0, v * v),
                548.0 + 112.0 * (v * PI / 2.0).sin(),
            ];
            let across = u * 2.0 - 1.0;
            let ragged = 1.0 + 0.13 * (v * 43.0).sin() * across.abs();
            let half = 45.0 * ragged * (1.0 - 0.3 * v.powi(4));
            [
                200.0 + side * (centre[0] + across * half * (0.55 + 0.45 * v)),
                centre[1] + across * half * (1.0 - 0.6 * v),
                4.0 + 22.0 * (1.0 - across * across).max(0.0).sqrt() + 3.0 * (v * 31.0).sin(),
            ]
        });
    }
}

/// The paint of a garment over its cloth and weave, and the shine of its steel.
pub(crate) fn garment(
    painted: Painted,
    [x, y]: [f32; 2],
    albedo: [f32; 3],
    accent: [f32; 3],
    skin: [f32; 3],
) -> ([f32; 3], f32) {
    let Some(outfit) = painted.outfit else {
        return (albedo, 0.0);
    };
    let [collar, drop] = painted.neck;
    let aside = (x - 200.0).abs();
    let neck = 526.0 + drop * (1.0 - (aside / collar).powi(2)).max(0.0).powf(0.825);
    // How far below the neckline.
    let below = y - neck;
    let dark = albedo.map(|v| v * 0.28);
    let rimmed = |width: f32| inside(below - width, 4.0) * inside(aside - collar - 24.0, 4.0);
    let color = match outfit {
        Outfit::Tunic => {
            // A border round the neck and on both sides of the slit.
            let edge = inside(aside - 25.0, 4.0) * inside(below - 96.0, 4.0);
            let color = mix(albedo, accent, edge.max(rimmed(26.0)));
            mix(
                color,
                dark,
                inside(aside - 9.0, 4.0) * inside(below - 82.0, 4.0),
            )
        }
        Outfit::LacedShirt => {
            let half = 46.0 * (1.0 - below / 190.0).clamp(0.0, 1.0);
            let color = mix(albedo, LINEN, inside(aside - half - 10.0, 4.0));
            let color = mix(color, dark, inside(aside - half + 4.0, 4.0));
            mix(
                color,
                LINEN,
                band(below - 22.0, 34.0, 12.0) * inside(aside - half, 4.0),
            )
        }
        Outfit::Kaftan => {
            let color = mix(albedo, dark, inside(aside - 5.0, 3.0));
            let clasp = band(below - 24.0, 36.0, 15.0) * inside(aside - 32.0, 4.0);
            let color = mix(color, GOLD, clasp * inside(8.0 - below, 4.0));
            // The top edge of the standing collar.
            mix(color, accent, inside(below + 34.0, 4.0))
        }
        Outfit::Gown => {
            let dip = 540.0 + 98.0 * (1.0 - (aside / 165.0).powi(2)).max(0.0);
            let under = y - dip;
            let color = mix(albedo, accent, inside(under - 44.0, 4.0));
            let color = mix(color, LINEN, inside(under - 24.0, 4.0));
            mix(color, skin, inside(under, 4.0))
        }
        Outfit::Robe => {
            // Two fronts crossed, the one on the picture's left over the other.
            let t = (y - 540.0) / 120.0;
            let lining = inside(aside - 74.0 * (1.0 - t).clamp(0.0, 1.0), 4.0);
            let color = mix(albedo, LINEN, lining);
            let front = |side: f32| (x - 200.0 - side * (92.0 - 108.0 * t)).abs();
            let under = inside(front(1.0) - 20.0, 4.0);
            let color = mix(color, accent.map(|v| v * 0.7), under);
            let shadow = inside(front(-1.0) - 31.0, 4.0);
            let color = mix(color, dark, shadow);
            let color = mix(color, accent, inside(front(-1.0) - 23.0, 4.0));
            let fold = band(aside - 0.45 * (y - 560.0), 92.0, 20.0) * (1.0 - lining);
            color.map(|v| v * (1.0 - 0.3 * fold))
        }
        Outfit::FurCoat => mix(albedo, dark, inside(aside - 6.0, 3.0)),
        Outfit::Jerkin => {
            // The shirt shows at the arms and in the open front.
            let leather = albedo.map(|v| v * 0.66);
            let half = 40.0 * (1.0 - below / 150.0).clamp(0.0, 1.0);
            let sleeve = inside(132.0 + 0.3 * (y - 560.0) - aside, 4.0);
            let seam = inside((aside - 122.0 - 0.3 * (y - 560.0)).abs() - 9.0, 4.0);
            let color = mix(leather, dark, seam);
            let color = mix(color, LINEN, sleeve.max(inside(aside - half, 4.0)));
            let lace = band(below - 20.0, 32.0, 11.0) * inside(aside - half - 12.0, 4.0);
            mix(color, dark, lace)
        }
        Outfit::Mail => {
            // Rings in rows, every other row set over by half a ring.
            let row = (y / 24.0).floor();
            let along = ((x + 14.0 * row) / 28.0).fract() - 0.5;
            let up = (y / 24.0).fract() - 0.5;
            let ring = inside((along.hypot(up) - 0.34).abs() - 0.14, 0.12);
            let steel = mix(STEEL, albedo, 0.12);
            let color = mix(steel.map(|v| v * 0.28), steel.map(|v| v * 1.2), ring);
            let color = mix(color, accent, rimmed(22.0));
            return (color, 0.6 * ring);
        }
        _ => albedo,
    };
    (color, 0.0)
}
