//! Swept spectacle frames fitted to the sampled eye and side planes of a head.
use super::head::{EyeAnchor, Head};
use super::mesh::{cross, direction, smooth, unit, Mesh};
use crate::character::{Glasses, Person};
use crate::material_ids as material;
use std::f64::consts::{PI, TAU};

struct Mount<'a> {
    head: &'a Head,
    rx: f64,
    ry: f64,
    stroke: f64,
    corner: f64,
    /// Depth of the lens plane at the bridge.
    bridge_z: f64,
    center_y: f64,
}

impl<'a> Mount<'a> {
    fn new(head: &'a Head, person: &Person) -> Option<Self> {
        let (rx, ry, stroke, _) = person.spectacle_fit()?;
        let [left, right] = head.eyes;
        let mut mount = Self {
            head,
            rx,
            ry,
            stroke,
            corner: if person.glasses == Some(Glasses::Square) {
                0.39
            } else {
                1.0
            },
            bridge_z: head.depth(200.0, (left.y + right.y) * 0.5) + 9.0,
            center_y: (left.y + right.y) * 0.5 + 1.0,
        };
        // Fit once at rest, reserving space below the eyes for the raised cheek so a laugh cannot clip
        // the lower rims or shift the glasses in depth.
        let mut clearance = 0.0_f64;
        for anchor in head.eyes {
            for i in 0..72 {
                let [x, y, z] = mount.rim(anchor, f64::from(i) / 72.0);
                let lift = 13.0 * smooth((y - mount.center_y + 3.0) / 29.0);
                clearance = clearance.max(head.depth(x, y) + stroke / 2.0 + lift + 2.0 - z);
            }
        }
        mount.bridge_z += clearance;
        Some(mount)
    }

    fn plane(&self, x: f64) -> f64 {
        self.bridge_z - 0.0011 * (x - 200.0).powi(2)
    }

    fn rim(&self, anchor: EyeAnchor, t: f64) -> [f64; 3] {
        let a = t * TAU;
        let (sx, sy) = (a.cos(), a.sin());
        let x = anchor.x + self.rx * sx.signum() * sx.abs().powf(self.corner);
        let y = self.center_y + self.ry * sy.signum() * sy.abs().powf(self.corner);
        [x, y, self.plane(x)]
    }

    /// A shallow arch follows the bridge of the nose and meets the inner rim edges.
    fn bridge(&self, t: f64) -> [f64; 3] {
        let [left, right] = self.head.eyes;
        let from = left.x + self.rx;
        let x = from + (right.x - self.rx - from) * t;
        let arch = (PI * t).sin();
        [x, self.center_y - 6.0 * arch, self.plane(x) + 2.6 * arch]
    }

    /// An arm leaves the outer rim and tapers back to the side plane at the ear.
    fn arm(&self, anchor: EyeAnchor, t: f64) -> [f64; 3] {
        let sign = anchor.sign;
        let start_x = anchor.x + sign * self.rx;
        let start_y = self.center_y;
        let start_z = self.plane(start_x);
        let side = self.head.profile(start_y);
        let end_x = side.center + sign * (side.width + 2.0);
        let end_z = self.head.profile(start_y - 3.5).side + 8.0;
        let ease = smooth(t);
        let x = start_x + (end_x - start_x) * (1.0 - (1.0 - t).powi(3));
        let y = start_y - 2.4 * (PI * t).sin() - 3.5 * t;
        let desired = start_z + (end_z - start_z) * ease;
        // Follow the sampled temple plane while keeping the arm just clear of the skin.
        let z = desired.max(self.head.depth(x, y) + 5.5 * (1.0 - ease) + 2.5 * ease);
        [x, y, z]
    }
}

struct Tube {
    closed: bool,
    radius: f64,
    columns: usize,
    rows: usize,
}

fn add_tube(mesh: &mut Mesh, tube: Tube, curve: impl Fn(f64) -> [f64; 3]) {
    let Tube {
        closed,
        radius,
        columns,
        rows,
    } = tube;
    mesh.grid(material::FRAME, columns, rows, |t, v| {
        let eps = 1.0 / (columns as f64 * 4.0);
        let before = if closed {
            (t - eps + 1.0) % 1.0
        } else {
            unit(t - eps)
        };
        let after = if closed {
            (t + eps) % 1.0
        } else {
            unit(t + eps)
        };
        let (p, a, b) = (curve(t), curve(before), curve(after));
        let tangent = direction([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
        let mut normal = direction([-tangent[1], tangent[0], 0.0]);
        if normal[0].hypot(normal[1]) < 0.1 {
            normal = [1.0, 0.0, 0.0];
        }
        let binormal = direction(cross(tangent, normal));
        let phi = v * TAU;
        let r = radius * (1.0 + 0.045 * (phi * 3.0).cos());
        let (cn, cb) = (phi.cos() * r, phi.sin() * r);
        std::array::from_fn(|i| p[i] + normal[i] * cn + binormal[i] * cb)
    });
}

/// The lenses are open frames.
pub(super) fn add_glasses(mesh: &mut Mesh, head: &Head, person: &Person) {
    let Some(mount) = Mount::new(head, person) else {
        return;
    };
    for anchor in head.eyes {
        let rim = Tube {
            closed: true,
            radius: mount.stroke / 2.0,
            columns: 72,
            rows: 8,
        };
        add_tube(mesh, rim, |t| mount.rim(anchor, t));
    }
    let bridge = Tube {
        closed: false,
        radius: 2.1,
        columns: 30,
        rows: 8,
    };
    add_tube(mesh, bridge, |t| mount.bridge(t));
    for anchor in head.eyes {
        let arm = Tube {
            closed: false,
            radius: 1.65,
            columns: 36,
            rows: 7,
        };
        add_tube(mesh, arm, |t| mount.arm(anchor, t));
    }
}
