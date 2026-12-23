//! The four eyebrows, the same shapes as the flat portrait's, turned by the person's own angle.
use super::head::Head;
use super::mesh::{smooth, Mesh};
use crate::character::Eyebrow;
use crate::material_ids as material;
use std::f64::consts::PI;

/// What the eye under a brow gives it.
pub(super) struct Seat {
    pub sign: f64,
    pub cx: f64,
    pub cy: f64,
    pub width: f64,
    /// Raise from the pose.
    pub lift: f64,
    pub worry: f64,
    pub phase: f64,
    pub delicate: f64,
}

/// Thickness, rise of the arch and drop of the outer end at `u` from the nose (0) to the temple (1).
fn outline(shape: u8, u: f64) -> (f64, f64, f64) {
    match shape {
        // A thick head that runs out to a point, arched.
        0 => (
            18.0 * (1.0 - 0.85 * smooth((u - 0.2) / 0.8)),
            12.0 * (u * PI * 0.85).sin(),
            0.0,
        ),
        // Thin and flat with a tail hooked down.
        1 => (
            7.5 * (1.0 - 0.5 * smooth((u - 0.8) / 0.2)),
            2.0 * (u * PI).sin(),
            17.0 * smooth((u - 0.68) / 0.32),
        ),
        // A heavy straight bar with a raised blunt end.
        2 => (16.5 - 3.0 * smooth((u - 0.85) / 0.15), 6.0 * u, 0.0),
        // Even and medium, pointed at both ends.
        _ => (
            11.0 * (0.35 + 0.65 * (u * PI).sin().max(0.0).sqrt()),
            4.0 * (u * PI).sin(),
            0.0,
        ),
    }
}

pub(super) fn add_brow(mesh: &mut Mesh, head: &Head, brow: Eyebrow, seat: Seat) {
    let Seat {
        sign,
        cx,
        cy,
        width,
        lift,
        worry,
        phase,
        delicate,
    } = seat;
    let slope = brow.angle.to_radians().tan();
    mesh.grid(material::BROW, 40, 7, |u, v| {
        let t = 2.0 * u - 1.0;
        let reach = width + 12.0;
        let x = cx + sign * (t * reach + 2.0 + worry.min(0.0) * 7.0 * (1.0 - u));
        let hairline = 0.9 + 0.07 * (37.0 * u + phase).sin() + 0.055 * (73.0 * u + sign).cos();
        let (thickness, arch, drop) = outline(brow.shape, u);
        // The ends close.
        let close = smooth(u / 0.1).max(0.55) * smooth((1.0 - u) / 0.08).max(0.25);
        let turn = (phase * 2.0 * PI).cos();
        let thickness = (thickness - 0.9 * delicate + 0.7 * turn) * close * hairline;
        // A positive angle lowers the end by the nose.
        let y = cy - 28.0 - delicate * 3.0 - arch + drop - slope * t * reach + 12.0 * worry * t
            - lift
            + (v - 0.5) * thickness;
        [
            x,
            y,
            head.depth(x, y) + 0.52 + 0.87 * close * (PI * v).sin(),
        ]
    });
}
