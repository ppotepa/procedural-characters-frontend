//! Hurts of the face and how they heal, the dressings on them and the sling of a hurt arm.
use super::head::Head;
use super::mesh::Mesh;
use super::paint::{inside, mix, Painted};
use crate::character::{Healing, Hurt, HurtKind, HurtPart};
use crate::material_ids as material;

const LINEN: [f32; 3] = [0.74, 0.69, 0.56];

/// Where a hurt is painted. On the side turned away it comes to the front of the face, to be seen still.
fn place(hurt: Hurt, parting: f32, eyes: [[f32; 2]; 2]) -> [f32; 2] {
    let side = if hurt.side < 0.0 { -1.0 } else { 1.0 };
    let [_, ey] = eyes[usize::from(side > 0.0)];
    let far = side * parting < 0.0;
    let (aside, y) = match hurt.part {
        HurtPart::Brow => (if far { 46.0 } else { 60.0 }, ey - 46.0),
        HurtPart::Cheek => (if far { 58.0 } else { 78.0 }, ey + 60.0),
        HurtPart::Jaw => (if far { 52.0 } else { 74.0 }, 446.0),
    };
    [200.0 + side * aside, y]
}

/// The distance to a slanting line about the origin, and how far from its middle: 0 to 1 at the ends.
fn line([x, y]: [f32; 2], half: f32, [dx, dy]: [f32; 2]) -> (f32, f32) {
    let t = ((x * dx + y * dy) / half).clamp(-1.0, 1.0);
    ((x - t * half * dx).hypot(y - t * half * dy), t.abs())
}

/// The hurts that lie open on the skin, under any beard.
pub(super) fn wounds(
    painted: Painted,
    eyes: [[f32; 2]; 2],
    at: [f32; 2],
    mut c: [f32; 3],
) -> [f32; 3] {
    for hurt in painted.hurts {
        if hurt.depth <= 0.0 || hurt.healing == Healing::Dressed {
            continue;
        }
        let depth = hurt.depth.min(1.0) as f32;
        let [cx, cy] = place(hurt, painted.side, eyes);
        let side = if hurt.side < 0.0 { -1.0 } else { 1.0 };
        let p = [at[0] - cx, at[1] - cy];
        if hurt.kind == HurtKind::Bruise {
            let (color, share) = match hurt.healing {
                Healing::Fresh => ([0.09, 0.03, 0.2], 0.85),
                Healing::Scab => ([0.1, 0.03, 0.1], 0.8),
                Healing::Fading => ([0.36, 0.34, 0.05], 0.7),
                _ => continue,
            };
            let size = 0.7 + 0.5 * depth;
            let d = (p[0] / (34.0 * size)).hypot(p[1] / (25.0 * size));
            c = mix(c, color, share * (2.6 - 2.6 * d).clamp(0.0, 1.0));
            continue;
        }
        let gore = hurt.kind == HurtKind::Gore;
        let mut half = 22.0 + 26.0 * depth;
        if hurt.healing == Healing::Scab {
            half *= 0.85;
        }
        // Across the brow, down the cheek, along the jaw.
        let lean: [f32; 2] = match hurt.part {
            HurtPart::Brow => [0.94, side * 0.34],
            HurtPart::Cheek => [side * 0.45, 0.89],
            HurtPart::Jaw => [0.87, side * -0.49],
        };
        let tears: &[f32] = if gore { &[-13.0, 13.0] } else { &[0.0] };
        let mut distance = f32::MAX;
        let mut end = 0.0;
        for &offset in tears {
            let q = [p[0] + offset * lean[1], p[1] - offset * lean[0]];
            let (d, t) = line(q, half, lean);
            let ragged = if gore {
                3.0 * (q[0] * 0.41 + q[1] * 0.23).sin()
            } else {
                0.0
            };
            if d + ragged < distance {
                (distance, end) = (d + ragged, t);
            }
        }
        let width = if gore { 9.0 } else { 10.0 } * (1.0 - 0.45 * end.powi(4));
        let core = inside(distance - width, 4.0);
        let rim = inside(distance - width - 7.0, 4.0);
        match hurt.healing {
            Healing::Fresh => {
                c = mix(c, [0.55, 0.12, 0.11], 0.8 * rim);
                c = mix(c, [0.16, 0.004, 0.006], core);
            }
            Healing::Scab => {
                c = mix(
                    c,
                    [0.065, 0.014, 0.008],
                    inside(distance - width - 2.0, 4.0),
                )
            }
            Healing::Fading => {
                c = mix(
                    c,
                    [0.62, 0.13, 0.17],
                    0.7 * inside(distance - width - 3.0, 4.0),
                )
            }
            _ => {
                c = mix(c, [0.22, 0.04, 0.05], 0.7 * rim);
                c = mix(c, [0.93, 0.8, 0.76], 0.95 * core);
            }
        }
    }
    c
}

/// A spot of blood that shows through linen over a deep hurt.
fn seep(c: [f32; 3], [x, y]: [f32; 2], depth: f64) -> [f32; 3] {
    if depth <= 0.6 {
        return c;
    }
    mix(
        c,
        [0.3, 0.02, 0.02],
        0.75 * inside(x.hypot(y * 1.3) - 11.0, 8.0),
    )
}

/// The linen patch on a cheek, which lies over a beard.
pub(crate) fn patch(
    painted: Painted,
    eyes: [[f32; 2]; 2],
    at: [f32; 2],
    mut c: [f32; 3],
) -> [f32; 3] {
    for hurt in painted.hurts {
        if hurt.depth <= 0.0 || hurt.healing != Healing::Dressed || hurt.part != HurtPart::Cheek {
            continue;
        }
        let [cx, cy] = place(hurt, painted.side, eyes);
        let [x, y] = [at[0] - cx, at[1] - cy];
        let square = x.abs().max(y.abs()) - 30.0;
        let strips = [-15.0, 15.0]
            .map(|level| inside((y - level).abs() - 6.0, 4.0) * inside(x.abs() - 46.0, 4.0))
            .into_iter()
            .fold(0.0, f32::max);
        c = mix(c, LINEN.map(|v| v * 0.62), strips);
        c = mix(c, LINEN.map(|v| v * 0.45), inside(square - 4.0, 4.0));
        c = mix(c, LINEN, inside(square, 4.0));
        c = seep(c, [x, y], hurt.depth);
    }
    c
}

/// The spot on a band round the brow or a cloth round the jaw.
pub(crate) fn seeping(
    painted: Painted,
    eyes: [[f32; 2]; 2],
    at: [f32; 2],
    mut c: [f32; 3],
) -> [f32; 3] {
    for hurt in painted.hurts {
        if hurt.depth > 0.0 && hurt.healing == Healing::Dressed && hurt.part != HurtPart::Cheek {
            let [cx, cy] = place(hurt, painted.side, eyes);
            let cy = if hurt.part == HurtPart::Brow {
                238.0
            } else {
                cy
            };
            c = seep(c, [at[0] - cx, at[1] - cy], hurt.depth);
        }
    }
    c
}

/// The side of a dressed hurt of a part.
pub(super) fn dressed(hurts: &[Hurt], part: HurtPart) -> Option<f64> {
    hurts
        .iter()
        .find(|h| h.depth > 0.0 && h.healing == Healing::Dressed && h.part == part)
        .map(|h| if h.side < 0.0 { -1.0 } else { 1.0 })
}

/// A cloth under the chin and up over the cheeks before the ears.
pub(super) fn add_jaw_cloth(mesh: &mut Mesh, head: &Head) {
    let chin = head.point(0.5, 1.0)[1] - 14.0;
    // The middle of the cloth as an angle round the head and a height.
    let middle = |s: f64| (1.4 * s, chin - (chin - 262.0) * s.abs().powf(2.4));
    mesh.grid(material::TEETH, 72, 6, |u, v| {
        let s = 2.0 * u - 1.0;
        let (a, y) = middle(s);
        let ((a0, y0), (a1, y1)) = (middle(s - 0.02), middle(s + 0.02));
        let (tx, ty) = ((a1 - a0) * 120.0, y1 - y0);
        let length = tx.hypot(ty).max(0.001);
        let across = (v - 0.5) * 38.0;
        let a = a - across * ty / length / 120.0;
        let y = (y + across * tx / length).min(chin + 14.0);
        let row = head.profile(y);
        let x = row.center + (row.width + 5.0) * a.sin();
        let front = if a.cos() > 0.0 {
            head.rest_depth(x, y)
        } else {
            row.side
        };
        [x, y, front + 8.0]
    });
}

/// A linen triangle from the neck over the breast, with a rolled edge.
pub(crate) fn sling(painted: Painted, [x, y]: [f32; 2], albedo: [f32; 3]) -> [f32; 3] {
    if painted.sling <= 0.0 {
        return albedo;
    }
    let s = painted.sling_side;
    let corners = [
        [200.0 - s * 78.0, 548.0],
        [200.0 + s * 215.0, 628.0],
        [200.0 + s * 10.0, 735.0],
    ];
    let mut distance = f32::MIN;
    for i in 0..3 {
        let [a, b, other] = [corners[i], corners[(i + 1) % 3], corners[(i + 2) % 3]];
        let normal = [b[1] - a[1], a[0] - b[0]];
        let length = normal[0].hypot(normal[1]);
        let at = |p: [f32; 2]| ((p[0] - a[0]) * normal[0] + (p[1] - a[1]) * normal[1]) / length;
        let outward = if at(other) > 0.0 { -1.0 } else { 1.0 };
        distance = distance.max(outward * at([x, y]));
    }
    // The strap goes on round the neck.
    let c = mix(
        albedo,
        albedo.map(|v| v * 0.45),
        inside(distance - 9.0, 4.0),
    );
    mix(c, LINEN, inside(distance, 4.0))
}
