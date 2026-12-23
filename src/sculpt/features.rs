//! Ears, nostrils, lips, the inside of the mouth, teeth and tongue.
use super::head::Head;
use super::lips::{exp, Bounds, Lips, LIP_SEGMENTS};
use super::mesh::{unit, Mesh};
use crate::character::Pose;
use crate::material_ids as material;
use std::f64::consts::PI;

fn ear(mesh: &mut Mesh, head: &Head, side: f64, out: f64) {
    // A depressed concha surrounded by an outer helix, with a soft earlobe.
    let y0 = head.eyes[usize::from(side > 0.0)].y + 22.0;
    let edge = head.profile(y0);
    let x0 = edge.center + side * (edge.width + 1.5 + 9.0 * out);
    let size = 1.0 + 0.18 * out;
    let z0 = edge.side + 3.0;
    let local = |x: f64, y: f64, z: f64| {
        [
            x0 + side * size * (x * (0.76 + 0.22 * out) + z * 0.65 - y * 0.12),
            y0 + size * y,
            z0 + size * (z * 0.76 - x * (0.65 - 0.4 * out)),
        ]
    };
    mesh.grid(material::SKIN, 44, 32, |u, v| {
        let a = 2.0 * PI * u;
        let r = (PI * v).sin();
        let y = 43.0 * r * a.cos();
        let x = (23.0 - y * 0.12) * r * a.sin();
        let k = (PI * v).cos();
        let ridge =
            7.0 * exp((r - 0.83) / 0.11) + 4.0 * exp((r - 0.5) / 0.14) * exp((y + 11.0) / 30.0);
        let relief = if k > 0.0 {
            ridge - 9.0 * exp((x + 4.0) / 11.0) * exp(y / 21.0) + 4.0 * exp((y - 28.0) / 12.0)
        } else {
            0.0
        };
        local(x, y, k * 11.0 + relief)
    });
    mesh.oval(material::SKIN, local(-7.0, 5.0, 10.0), [5.0, 9.0, 5.0], 12);
}

/// Each crown runs from gum to biting edge. The two arches are defined in rest space, independent of how
/// much the lips part or stretch sideways.
fn dental_arch(mesh: &mut Mesh, head: &Head, lower: bool) {
    let mouth = head.mouth;
    let scale = mouth.scale / 1.32;
    let z = head.rest_depth(mouth.x, mouth.y) - if lower { 16.0 } else { 10.0 };
    let edges: [f64; 5] = if lower {
        [0.0, 10.0, 20.0, 30.0, 39.0]
    } else {
        [0.0, 13.0, 24.0, 34.0, 42.0]
    };
    let towards = if lower { 1.0 } else { -1.0 };
    for sign in [-1.0, 1.0] {
        for (i, pair) in edges.windows(2).enumerate() {
            let (start, width) = (pair[0], pair[1] - pair[0]);
            mesh.grid(material::TEETH, 10, 8, |u, v| {
                let t = 2.0 * u - 1.0;
                let dx = sign
                    * scale
                    * (start + width * (0.5 + 0.497 * t * (1.0 - 0.09 * (1.0 - v).powi(2))));
                let edge = (if lower { 3.0 } else { 0.6 })
                    + towards * (0.85 * t.powi(4) + if i == 1 { 1.1 } else { 0.0 });
                let y = mouth.y + edge + towards * (1.0 - v) * if lower { 14.0 } else { 17.0 };
                let depth = z - 0.010 * dx * dx - 1.6 * t.powi(4) - 1.8 * (2.0 * v - 1.0).powi(2);
                let p = [mouth.x + dx, y, depth];
                if lower {
                    head.jaw.transform(p)
                } else {
                    p
                }
            });
        }
    }
}

fn lining_width(b: Bounds) -> f64 {
    ((b.bottom - b.top) * 0.12).min(1.55 * b.w)
}

pub(super) fn add_features(mesh: &mut Mesh, head: &Head, pose: &Pose, lips: &Lips, ears: f64) {
    let (nose, mouth) = (head.nose, head.mouth);
    for sign in [-1.0, 1.0] {
        ear(mesh, head, sign, ears);
        mesh.grid(material::NOSTRIL, 24, 5, |u, v| {
            let a = 2.0 * PI * u;
            let x = nose.x + sign * (12.0 + 6.6 * v * a.cos()) * nose.width;
            let y = nose.y + (14.0 + 3.1 * v * a.sin() - 1.4 * v * a.cos()) * nose.length;
            [x, y, head.depth(x, y) + 0.52 * (1.0 - v * v) + 0.19]
        });
    }
    let lip = lips.lip;
    for sign in [-1.0, 1.0] {
        let kind = if sign < 0.0 {
            material::UPPER
        } else {
            material::LOWER
        };
        mesh.grid(kind, LIP_SEGMENTS, 12, |u, v| lips.surface(u, v, sign));
        if lip.gap > 0.0 {
            mesh.grid(material::WET, LIP_SEGMENTS, 4, |u, v| {
                let b = lips.bounds(u);
                let edge = if sign < 0.0 { b.top } else { b.bottom };
                let y = edge - sign * lining_width(b) * v * v;
                let z = head.depth(b.x, y) + lips.rim(b, sign) * (1.0 - v) + v * 0.25;
                [b.x, y, z]
            });
        }
    }
    // The dark lining returns to the skin at the lip edges. It exposes the stationary crowns progressively
    // instead of stretching them with the gap.
    let reveal = unit(pose.teeth.unwrap_or(75.0) / 100.0);
    mesh.grid(material::MOUTH, LIP_SEGMENTS, 16, |u, v| {
        let b = lips.bounds(u);
        let width = lining_width(b);
        let y = b.top + width + (b.bottom - b.top - 2.0 * width) * v;
        let recess = (lip.gap / 12.0).min(1.0) * b.w * (1.0 - (2.0 * v - 1.0).powi(4));
        // Pursed lips cover the teeth. A labiodental bite raises the lower wall against the fixed upper
        // incisors instead of lowering the crown.
        let purse = unit((lip.rounding - 0.46) / 0.36);
        let lower_wall = unit((v - 0.3) * 2.5) * lip.bite;
        let inset = (49.0 - 15.0 * (1.0 - reveal) * (1.0 - v))
            * (1.0 - 0.92 * purse)
            * (1.0 - 0.91 * lower_wall);
        [b.x, y, head.depth(b.x, y) + 0.25 - recess * inset]
    });
    if lip.gap > 3.0 && reveal > 0.05 {
        dental_arch(mesh, head, false);
        dental_arch(mesh, head, true);
    }
    if lip.gap > 8.0 {
        // The tongue moves forward and rises from the floor of the mouth.
        let lift = lip.tongue;
        let z = head.rest_depth(mouth.x, mouth.y) - 30.0 + lift * 9.0;
        mesh.grid(material::TONGUE, 28, 12, |u, v| {
            let t = 2.0 * u - 1.0;
            let x = mouth.x + t * 27.0;
            let y = mouth.y + 2.0 - 11.0 * lift + 8.0 * t * t + v * 20.0;
            let depth = z - 15.0 * t * t - 9.0 * (2.0 * v - 1.0).powi(2) - 1.7 * exp(t / 0.12);
            head.jaw.transform([x, y, depth])
        });
    }
}
