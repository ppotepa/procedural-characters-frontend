//! The headwear of cloth: a surface from a point over the crown down round the head, open before the face,
//! and what is tied or lies on the shoulders.
use super::head::Head;
use super::mesh::{direction, mix, smooth, Mesh};
use crate::character::Hat;
use crate::material_ids as material;
use std::f64::consts::{PI, TAU};

/// How one cloth lies.
#[derive(Clone, Copy)]
struct Wrap {
    apex: f64,
    margin: f64,
    /// Half the angle of the face opening; zero leaves the cloth whole.
    open: f64,
    brow: f64,
    /// The height at which the opening closes under the chin.
    chin: f64,
    /// Lowest points in front, at the sides and behind.
    bottom: [f64; 3],
    /// How wide it falls at the lower edge.
    flare: f64,
    /// 0 is a round top, 1 a pointed one.
    peak: f64,
}

/// The cap ends here; below, the cloth follows the head.
const CAP: f64 = 185.0;

impl Wrap {
    fn lowest(&self, turn: f64) -> f64 {
        let [front, side, back] = self.bottom;
        let c = turn.cos();
        if c > 0.0 {
            mix(side, front, smooth(c))
        } else {
            mix(side, back, smooth(-c))
        }
    }

    fn opening(&self, y: f64) -> f64 {
        let rise = ((y - self.brow) / 75.0).clamp(0.0, 1.0).sqrt();
        self.open * rise * (1.0 - 0.8 * smooth((y - self.chin + 75.0) / 75.0))
    }

    fn point(&self, head: &Head, turn: f64, y: f64) -> [f64; 3] {
        let (sin, cos) = turn.sin_cos();
        let row = head.profile(y.clamp(CAP, 380.0));
        let below = smooth((y - 380.0) / 180.0);
        // Room for the ears.
        let ears = 24.0 * smooth((y - 240.0) / 60.0) * sin * sin;
        let width = mix(row.width + self.margin + ears, self.flare, below);
        let front = row.front + self.margin - 45.0 * smooth((y - 380.0) / 120.0);
        let back = row.back - self.margin;
        // Over the crown every cross section shrinks to the apex.
        let t = ((CAP - y) / (CAP - self.apex)).clamp(0.0, 1.0);
        let round = (1.0 - t * t).max(0.0).sqrt();
        let size = mix(round, (1.0 - t).max(0.0).powf(0.6), self.peak);
        let z = if cos > 0.0 {
            row.side + (front - row.side) * cos.powf(0.8)
        } else {
            row.side + (row.side - back) * cos
        };
        [
            row.center + width * size * sin,
            y,
            row.side + (z - row.side) * size,
        ]
    }

    fn add(&self, mesh: &mut Mesh, head: &Head) {
        // One surface from the apex down: the columns meet above the brow and part below it, without a seam.
        let split = if self.open > 0.0 { 0.45 } else { 1.0 };
        mesh.grid(material::HAT, 96, 60, |u, v| {
            let lowest = self.lowest(TAU * u);
            // Closed a little below the brow, behind the hem, so that no gap shows above it.
            let closed = self.brow + 6.0;
            let y = if split >= 1.0 {
                mix(self.apex, lowest, v)
            } else if v < split {
                mix(self.apex, closed, v / split)
            } else {
                mix(closed, lowest, (v - split) / (1.0 - split))
            };
            let open = if self.open > 0.0 && v > split {
                self.opening(y)
            } else {
                0.0
            };
            self.point(head, mix(open, TAU - open, u), y)
        });
        if self.open <= 0.0 {
            return;
        }
        // A rolled hem frames the face.
        mesh.grid(material::HAT, 72, 8, |u, v| {
            // Down one side of the face, over the brow and down the other.
            let t = 2.0 * u - 1.0;
            let y = self.brow + (self.chin - 40.0 - self.brow) * t * t;
            let side = if t < 0.0 { -1.0 } else { 1.0 };
            let turn = side * self.opening(y);
            let [x, y, z] = self.point(head, turn, y);
            let out = direction([x - 200.0, y - 320.0, z + 10.0]);
            let (sin, cos) = (TAU * v).sin_cos();
            [
                x + 7.0 * cos * out[0],
                y + 7.0 * cos * out[1] + 3.0 * sin,
                z + 5.0 * sin,
            ]
        });
    }
}

/// A flat end of cloth hanging from a knot.
fn tail(mesh: &mut Mesh, from: [f64; 3], to: [f64; 3], width: f64) {
    mesh.grid(material::HAT, 8, 12, |u, v| {
        let t = 2.0 * u - 1.0;
        let w = width * (0.45 + 0.55 * v);
        [
            mix(from[0], to[0], v) + t * w,
            mix(from[1], to[1], v) - 10.0 * t * t * v,
            mix(from[2], to[2], v) + 8.0 * (PI * u).sin(),
        ]
    });
}

pub(super) fn add_wrap(mesh: &mut Mesh, head: &Head, hat: Hat, part_side: f64) {
    let coif = Wrap {
        apex: 70.0,
        margin: 17.0,
        open: 1.0,
        brow: 196.0,
        chin: 535.0,
        bottom: [465.0, 455.0, 455.0],
        flare: 150.0,
        peak: 0.0,
    };
    match hat {
        Hat::Coif => {
            coif.add(mesh, head);
            // Two tapes from the sides meet in a knot under the chin.
            let chin = head.profile(380.0);
            let knot = [200.0, head.mouth.y + 92.0, chin.front - 28.0];
            for side in [-1.0, 1.0] {
                let [x, y, z] = coif.point(head, side * 1.0, 440.0);
                mesh.grid(material::HAT, 6, 16, |u, v| {
                    [
                        mix(x, knot[0], v),
                        mix(y, knot[1], v.powf(0.6)) + 14.0 * (u - 0.5),
                        mix(z, knot[2], v) + 14.0 * (PI * v).sin(),
                    ]
                });
                let end = [200.0 + side * 24.0, knot[1] + 45.0, knot[2] + 6.0];
                tail(mesh, knot, end, 9.0);
            }
            mesh.oval(material::HAT, knot, [17.0, 13.0, 12.0], 14);
        }
        Hat::Headscarf => {
            let scarf = Wrap {
                apex: 62.0,
                margin: 24.0,
                open: 0.92,
                chin: 530.0,
                bottom: [545.0, 540.0, 560.0],
                flare: 175.0,
                ..coif
            };
            scarf.add(mesh, head);
            let knot = [200.0, head.mouth.y + 93.0, 88.0];
            mesh.oval(material::HAT, knot, [30.0, 20.0, 18.0], 14);
            for side in [-1.0, 1.0] {
                let end = [200.0 + side * 52.0, knot[1] + 100.0, knot[2] + 55.0];
                tail(mesh, knot, end, 20.0);
            }
        }
        Hat::Hood => {
            let hood = Wrap {
                apex: 30.0,
                margin: 40.0,
                open: 0.88,
                brow: 186.0,
                chin: 540.0,
                bottom: [575.0, 570.0, 590.0],
                flare: 205.0,
                peak: 0.75,
            };
            hood.add(mesh, head);
        }
        Hat::Kerchief => {
            let cloth = Wrap {
                apex: 78.0,
                margin: 12.0,
                open: 0.0,
                bottom: [212.0, 262.0, 345.0],
                ..coif
            };
            cloth.add(mesh, head);
            let row = head.profile(300.0);
            let knot = [200.0 - part_side * (row.width + 34.0), 285.0, -20.0];
            mesh.oval(material::HAT, knot, [30.0, 27.0, 26.0], 14);
            for (out, down) in [(52.0, 100.0), (12.0, 136.0)] {
                let end = [knot[0] - part_side * out, knot[1] + down, -20.0];
                tail(mesh, knot, end, 24.0);
            }
        }
        _ => {}
    }
}
