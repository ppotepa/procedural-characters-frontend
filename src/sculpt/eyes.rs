//! Fitted eyeballs, lids, lashes and brows. X runs right, Y down, Z toward the camera; t runs from the inner
//! (-1) to the outer (+1) canthus on either eye.
use super::head::{EyeAnchor, Head};
use super::mesh::{bump, mix, smooth, Mesh};
use crate::character::{lid_bounds, lid_slope, Gender, Person, Pose};
use crate::material_ids as material;
use std::f64::consts::PI;

const CLOSED_BLINK: f64 = 0.987;

pub(super) struct Orbit {
    center: [f64; 3],
    radius: f64,
    pub width: f64,
    pub offset: [f64; 2],
    pub bounds: Box<dyn Fn(f64) -> [f64; 2]>,
    blink: f64,
    cx: f64,
    cy: f64,
}

/// Project a shared fixation point in head space onto the two fitted globes. Each visual axis starts behind
/// the neutral pupil; the centre of the fitted sphere sits slightly nasal to it to match the orbit.
fn aim(head: &Head, anchor: EyeAnchor, center: [f64; 3], radius: f64, pose: &Pose) -> [f64; 2] {
    let z = pose.target.map_or(2900.0, |t| t[2]);
    let target_x = pose.target.map_or_else(
        || 200.0 + pose.gaze.clamp(-100.0, 100.0) * 0.00385 * (z - 110.0),
        |t| t[0],
    );
    let target_y = pose.target.map_or_else(
        || {
            (head.eyes[0].y + head.eyes[1].y) * 0.5 - 1.6
                + pose.vertical.clamp(-100.0, 100.0) * 0.00265 * (z - 110.0)
        },
        |t| t[1],
    );
    let slope_x = (target_x - anchor.x) / (z - center[2]);
    let slope_y = (target_y - center[1]) / (z - center[2]);
    let offset = anchor.x - center[0];
    let a = 1.0 + slope_x * slope_x + slope_y * slope_y;
    let b = offset * slope_x;
    let advance = ((b * b + a * (radius * radius - offset * offset)).sqrt() - b) / a;
    [slope_x * advance, slope_y * advance - 1.6]
}

impl Orbit {
    pub fn new(head: &Head, anchor: EyeAnchor, person: &Person, pose: &Pose) -> Self {
        let EyeAnchor {
            x: cx, y: cy, sign, ..
        } = anchor;
        let width = person.anatomy.eye_half_width;
        let blink = pose.blink.clamp(0.0, 1.0);
        let slope = lid_slope(person, sign);
        let inner = head.depth(cx - sign * width, cy + 1.6 + slope);
        let outer = head.depth(cx + sign * width, cy + 1.6 - slope);
        // A nasal offset seats the sphere between the two unequal orbital depths.
        let radius = width * 1.49;
        let nasal = ((inner - outer) * 0.54).clamp(1.0, 9.0);
        let center = [
            cx - sign * nasal,
            cy - 1.6,
            head.depth(cx, cy) + 13.4 - (radius * radius - nasal * nasal).sqrt(),
        ];
        let offset = aim(head, anchor, center, radius, pose);
        let follow = offset[1] + 1.6;
        let bounds = lid_bounds(person, pose, sign, cy, follow, blink, anchor.cheek_lift);
        Self {
            center,
            radius,
            width,
            offset,
            bounds: Box::new(bounds),
            blink,
            cx,
            cy,
        }
    }

    /// The visible surface of the globe, given the skin depth under it.
    fn sphere(&self, x: f64, y: f64, skin: f64) -> f64 {
        let [ax, ay, az] = self.center;
        let arc = (self.radius * self.radius - (x - ax).powi(2) - (y - ay).powi(2))
            .max(0.0)
            .sqrt();
        let socket = skin + 0.48;
        let dz = az + arc - socket;
        let edge = smooth(((x - self.cx).abs() / self.width - 0.76) / 0.24);
        // A shallow corneal cap follows fixation under both eyelids.
        let d2 = (x - self.cx - self.offset[0]).powi(2) + (y - self.cy - self.offset[1]).powi(2);
        let cap = 0.94 * (1.0 - d2 / 218.0).max(0.0).powi(2);
        socket + (1.0 - edge) * (0.5 * (dz + (dz * dz + 0.85).sqrt()) + cap)
    }
}

/// An iris, pupil or tear disc, clipped to the visible scanlines between the lids.
struct Disc {
    material: u8,
    x: f64,
    y: f64,
    r: f64,
    lift: f64,
}

fn disc(mesh: &mut Mesh, head: &Head, orbit: &Orbit, sign: f64, disc: Disc) {
    let Disc {
        material: kind,
        x: x0,
        y: y0,
        r,
        lift,
    } = disc;
    // Foreshorten the iris and pupil in the direction of their turn; the tear tissue stays at its corner.
    let wet = kind == material::WET;
    let nx = if wet {
        0.0
    } else {
        orbit.offset[0] / orbit.radius
    };
    let ny = if wet {
        0.0
    } else {
        (orbit.offset[1] + 1.6) / orbit.radius
    };
    let rx = r * (1.0 - nx * nx).sqrt();
    let ry = r * ((1.0 - nx * nx - ny * ny) / (1.0 - nx * nx)).sqrt();
    let skew = -r * r * nx * ny / rx;
    let interval = |t: f64| -> [f64; 3] {
        let x = x0 + rx * t;
        let y = y0 + skew * t;
        let [upper, lower] = (orbit.bounds)(((x - orbit.cx) * sign / orbit.width).clamp(-1.0, 1.0));
        let half = ry * (1.0 - t * t).max(0.0).sqrt();
        [x, (y - half).max(upper), (y + half).min(lower)]
    };
    // Omit occluded portions rather than projecting zero-width triangles onto the eyelid.
    let visible = |t: f64| {
        let [_, lo, hi] = interval(t);
        hi > lo
    };
    let mut middle = 0.0;
    if !visible(0.0) {
        let mut step = 0;
        while step < 16 && !visible(f64::from(step) / 8.0 - 1.0) {
            step += 1;
        }
        if step == 16 {
            return;
        }
        middle = f64::from(step) / 8.0 - 1.0;
    }
    let limit = |mut end: f64| {
        let mut start = middle;
        for _ in 0..12 {
            let t = (start + end) * 0.5;
            if visible(t) {
                start = t;
            } else {
                end = t;
            }
        }
        start
    };
    let (left, right) = (limit(-1.0), limit(1.0));
    mesh.grid(kind, 32, 8, |u, v| {
        let t = mix(left, right, 0.5 - 0.5 * (PI * u).cos());
        let [x, lo, hi] = interval(t);
        let y = mix(lo, hi, v);
        [x, y, orbit.sphere(x, y, head.depth(x, y)) + lift]
    });
}

fn eye(
    mesh: &mut Mesh,
    head: &Head,
    anchor: EyeAnchor,
    person: &Person,
    pose: &Pose,
    orbit: &Orbit,
) {
    let EyeAnchor {
        x: cx, y: cy, sign, ..
    } = anchor;
    let phase = person.identity.phase;
    let width = orbit.width;
    let blink = orbit.blink;
    let bounds = &orbit.bounds;
    let delicate = if person.gender == Gender::Female {
        1.0
    } else {
        0.0
    };
    let worry = pose.worry / 100.0;
    let asym = pose.asym / 100.0;
    let x_at = |t: f64| cx + sign * t * width;
    if blink < CLOSED_BLINK {
        mesh.grid(material::SCLERA, 48, 12, |u, v| {
            let t = u * 2.0 - 1.0;
            let x = x_at(t);
            let [upper, lower] = bounds(t);
            let y = mix(upper, lower, v);
            [x, y, orbit.sphere(x, y, head.depth(x, y))]
        });
        let gx = cx + orbit.offset[0];
        let gy = cy + orbit.offset[1];
        let [a, b] = bounds(-0.875);
        for part in [
            Disc {
                material: material::IRIS,
                x: gx,
                y: gy,
                r: 12.4,
                lift: 0.22,
            },
            Disc {
                material: material::PUPIL,
                x: gx,
                y: gy,
                r: 6.1,
                lift: 0.42,
            },
            Disc {
                material: material::WET,
                x: x_at(-0.875),
                y: mix(a, b, 0.58),
                r: 3.35,
                lift: 0.27,
            },
        ] {
            disc(mesh, head, orbit, sign, part);
        }
    }
    for side in [-1.0, 1.0] {
        let top = side < 0.0;
        let lid = |u: f64, v: f64| -> [f64; 3] {
            let t = 2.0 * u - 1.0;
            let shape = (1.0 - t * t).max(0.0).sqrt();
            let x0 = x_at(t);
            let seam = bounds(t)[usize::from(!top)];
            let x = x0 + sign * t * v * 4.5;
            let span = if top { 17.0 + 9.0 * blink } else { 21.0 };
            let y = seam + side * v * (5.0 + span * shape);
            let skin = head.depth(x, y);
            // Start against the globe and turn outward through the first row. This also seals the lid in
            // profile as the iris moves underneath.
            let near = orbit.sphere(x, y, skin) + 0.055 + smooth(v * 16.0) * (0.59 + 0.33 * shape);
            let roll = (if top { 1.32 } else { 0.58 }) * bump(v - 0.18, 0.21) * smooth(v / 0.13);
            let groove = (if top { 0.91 } else { 0.21 })
                * bump(v - 0.49, 0.12)
                * (1.0 - blink * 0.7)
                * smooth(v / 0.18);
            let contour =
                mix(near, skin - 0.21, smooth((v - 0.08) / 0.86)) + shape * (roll - groove);
            let z = mix(
                contour,
                skin - 0.21,
                smooth((t.abs() - 0.91) / 0.09) * smooth(v * 4.0),
            );
            [x, y, z]
        };
        mesh.grid(material::SKIN, 48, 16, lid);
        if !top {
            continue;
        }
        mesh.grid(material::CREASE, 48, 2, |u, v| {
            let [x, y, z] = lid(u, 0.49 + 0.027 * v * (PI * u).sin() * (1.0 - 0.8 * blink));
            [x, y, z + 0.13]
        });
        let lashes: u8 = if person.gender == Gender::Female {
            20
        } else {
            14
        };
        for i in 0..lashes {
            let t = 0.16 + 0.81 * f64::from(i) / f64::from(lashes);
            let size = (if person.gender == Gender::Female {
                5.8
            } else {
                3.1
            }) * (0.68 + 0.3 * (f64::from(i) * 1.7 + phase).sin() + 0.44 * t);
            mesh.grid(material::BROW, 2, 4, |u, v| {
                let [x, y, z] = lid(t + 0.012 * u * (1.0 - v), 0.04);
                [
                    x + sign * size * t * v,
                    y + size * v * (blink - 0.74 * v),
                    z + size * v,
                ]
            });
        }
        mesh.grid(material::CREASE, 48, 3, |u, v| {
            let line =
                v * 0.079 * (PI * u).sin().powf(0.55) * (0.76 + 0.4 * u) * (1.0 - 0.28 * blink);
            let [x, y, z] = lid(u, line);
            [x, y, z + 0.17]
        });
    }
    let lift = pose.brow * 0.20 + sign * asym * 13.0;
    mesh.grid(material::BROW, 40, 7, |u, v| {
        let t = 2.0 * u - 1.0;
        let x = cx + sign * (t * (width + 12.0) + 2.0 + worry.min(0.0) * 7.0 * (1.0 - u));
        let taper = (0.64 + 0.36 * smooth(u / 0.15)) * (1.0 - smooth((u - 0.41) / 0.59));
        let hairline = 0.9 + 0.07 * (37.0 * u + phase).sin() + 0.055 * (73.0 * u + sign).cos();
        let turn = (phase * 2.0 * PI).cos();
        let thickness = (12.1 - 2.7 * delicate + 1.6 * turn) * taper * hairline;
        let arch = (6.0 + 4.0 * delicate + turn * 3.0) * (u * 2.7).sin();
        let y = cy - 28.0 - delicate * 3.0 - arch + 7.0 * t * t + 12.0 * worry * t - lift
            + (v - 0.5) * thickness;
        [
            x,
            y,
            head.depth(x, y) + 0.52 + 0.87 * taper * (PI * v).sin(),
        ]
    });
}

pub(super) fn add_eyes(
    mesh: &mut Mesh,
    head: &Head,
    person: &Person,
    pose: &Pose,
    orbits: &[Orbit; 2],
) {
    for (anchor, orbit) in head.eyes.iter().zip(orbits) {
        eye(mesh, head, *anchor, person, pose, orbit);
    }
}
