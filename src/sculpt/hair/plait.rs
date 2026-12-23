//! A plait as the eye reads it: a herringbone of thick lobes, light and dark in turn, with a notch between.
use super::super::mesh::{cross, direction, Mesh};
use super::tied::rope;
use crate::material_ids as material;
use std::f64::consts::{PI, TAU};

/// One ellipsoid along `axis`, its flat side to `out`.
fn lobe(mesh: &mut Mesh, centre: [f64; 3], [axis, out]: [[f64; 3]; 2], size: [f64; 2], stuff: u8) {
    let across = direction(cross(out, axis));
    let thick = direction(cross(axis, across));
    let [long, wide] = size;
    mesh.grid(stuff, 24, 20, |u, v| {
        let (sin, cos) = (TAU * u).sin_cos();
        let (ring, along) = (PI * v).sin_cos();
        std::array::from_fn(|k| {
            centre[k]
                + long * along * axis[k]
                + wide * ring * (cos * across[k] + 0.75 * sin * thick[k])
        })
    });
}

/// The colours of the lobes on the two sides.
pub(super) const TWO_TONE: [u8; 2] = [material::PLAIT, material::HAIR];
/// A plait that lies on hair of its own colour is light on both sides, with the hair dark in its notches.
pub(super) const ON_HAIR: [u8; 2] = [material::PLAIT; 2];

/// `count` lobes along a line, leaning to each side in turn; `width` is half the breadth of the plait and `out`
/// the way it faces.
pub(super) fn plait(
    mesh: &mut Mesh,
    (count, stuffs): (u32, [u8; 2]),
    line: impl Fn(f64) -> [f64; 3],
    out: impl Fn(f64) -> [f64; 3],
    width: impl Fn(f64) -> f64,
) {
    for i in 0..count {
        let t = (f64::from(i) + 0.5) / f64::from(count);
        let step = 0.5 / f64::from(count);
        let [a, b] = [line(t - step), line(t + step)];
        let span: [f64; 3] = std::array::from_fn(|k| b[k] - a[k]);
        let length = span[0].hypot(span[1]).hypot(span[2]);
        let along = direction(span);
        let face = out(t);
        let across = direction(cross(face, along));
        let turn = (i % 2) as usize;
        let (side, stuff) = ([1.0, -1.0][turn], stuffs[turn]);
        // Lobes of one colour stand apart, so that they are still told from one another.
        let long = if stuffs[0] == stuffs[1] { 0.65 } else { 1.15 };
        let w = width(t);
        let p = line(t);
        let centre = std::array::from_fn(|k| p[k] + side * 0.24 * w * across[k]);
        let axis = direction(std::array::from_fn(|k| along[k] + side * 0.8 * across[k]));
        lobe(mesh, centre, [axis, face], [long * length, 0.92 * w], stuff);
    }
    // The core closes what would show through between the lobes.
    rope(mesh, material::HAIR, 20, &line, |t| 0.4 * width(t));
}
