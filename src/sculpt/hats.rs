//! Crown, band and brim surfaces of the hats that are made on a block. The crown is a closed dome above the head.
use super::head::Head;
use super::mesh::{smooth, Mesh};
use super::wraps;
use crate::character::Hat;
use crate::material_ids as material;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq)]
enum Brim {
    None,
    Front,
    Full,
}

#[derive(Clone, Copy)]
struct Shape {
    top: f64,
    base: f64,
    rx: f64,
    rz: f64,
    round: f64,
    band: f64,
    front_drop: f64,
    tilt: f64,
    forward: f64,
    brim: Brim,
    brim_x: f64,
    brim_z: f64,
    brim_y: f64,
    pitch: f64,
    sag: f64,
}

const PLAIN: Shape = Shape {
    top: 0.0,
    base: 0.0,
    rx: 0.0,
    rz: 0.0,
    round: 0.0,
    band: 0.0,
    front_drop: 0.0,
    tilt: 0.0,
    forward: 0.0,
    brim: Brim::None,
    brim_x: 0.0,
    brim_z: 0.0,
    brim_y: 0.0,
    pitch: 0.0,
    sag: 0.0,
};

#[rustfmt::skip]
fn shape(hat: Hat) -> Shape {
    match hat {
        Hat::Beanie => Shape { top: 55.0, base: 193.0, rx: 147.0, rz: 150.0, round: 0.82, band: 38.0, front_drop: 3.0, ..PLAIN },
        Hat::Cap => Shape { top: 73.0, base: 202.0, rx: 150.0, rz: 157.0, round: 0.82, band: 4.0, front_drop: 5.0,
            brim: Brim::Front, brim_x: 13.0, brim_z: 80.0, brim_y: 228.0, pitch: -9.0, ..PLAIN },
        Hat::Beret => Shape { top: 78.0, base: 199.0, rx: 145.0, rz: 156.0, round: 0.61, band: 11.0, front_drop: 15.0, tilt: 22.0, ..PLAIN },
        Hat::Bucket => Shape { top: 79.0, base: 180.0, rx: 151.0, rz: 149.0, round: 0.88, band: 5.0, front_drop: 4.0,
            brim: Brim::Full, brim_x: 37.0, brim_z: 49.0, brim_y: 234.0, pitch: 6.0, sag: 11.0, ..PLAIN },
        Hat::FlatCap => Shape { top: 83.0, base: 204.0, rx: 145.0, rz: 159.0, round: 0.6, band: 4.0, front_drop: 10.0, forward: 14.0,
            brim: Brim::Front, brim_x: 8.0, brim_z: 57.0, brim_y: 222.0, pitch: 7.0, ..PLAIN },
        Hat::Fedora => Shape { top: 47.0, base: 173.0, rx: 151.0, rz: 155.0, round: 0.82, band: 32.0, front_drop: 4.0,
            brim: Brim::Full, brim_x: 50.0, brim_z: 64.0, brim_y: 211.0, pitch: 3.0, sag: -13.0, ..PLAIN },
        Hat::FeltCap => Shape { top: 34.0, base: 188.0, rx: 144.0, rz: 152.0, round: 0.62, band: 36.0, front_drop: 4.0, tilt: 48.0, ..PLAIN },
        Hat::Brimmed => Shape { top: 90.0, base: 188.0, rx: 144.0, rz: 152.0, round: 0.84, band: 18.0, front_drop: 4.0,
            brim: Brim::Full, brim_x: 100.0, brim_z: 92.0, brim_y: 226.0, pitch: -14.0, sag: 6.0, ..PLAIN },
        Hat::Straw => Shape { top: 62.0, base: 178.0, rx: 140.0, rz: 150.0, round: 0.45, band: 30.0, front_drop: 4.0,
            brim: Brim::Full, brim_x: 132.0, brim_z: 105.0, brim_y: 222.0, pitch: -16.0, sag: 14.0, ..PLAIN },
        Hat::Helmet => Shape { top: 40.0, base: 196.0, rx: 144.0, rz: 154.0, round: 0.72, band: 24.0, front_drop: 4.0, ..PLAIN },
        // The cloth ones are not made on a block.
        Hat::Coif | Hat::Kerchief | Hat::Headscarf | Hat::Hood => PLAIN,
    }
}

/// The height under which hair stays inside the hat.
pub(super) fn hair_cuff(hat: Hat) -> f64 {
    match hat {
        Hat::Beanie => 228.0,
        Hat::Cap => 203.0,
        Hat::Beret | Hat::FlatCap => 205.0,
        Hat::Bucket => 183.0,
        Hat::Fedora => 202.0,
        Hat::FeltCap => 206.0,
        Hat::Brimmed => 205.0,
        Hat::Straw => 196.0,
        Hat::Helmet => 212.0,
        Hat::Coif | Hat::Headscarf | Hat::Hood => 196.0,
        Hat::Kerchief => 228.0,
    }
}

/// One hat fitted to the apex of a head.
struct Fit {
    hat: Hat,
    shape: Shape,
    center_x: f64,
    center_z: f64,
}

impl Fit {
    fn base_y(&self, a: f64) -> f64 {
        self.shape.base
            + self.shape.front_drop * a.cos().max(0.0)
            + if self.hat == Hat::Beret {
                6.0 * a.sin()
            } else {
                0.0
            }
    }

    fn crown_wave(&self, a: f64) -> f64 {
        if self.hat == Hat::Beanie {
            1.2 * (a * 24.0).sin()
        } else {
            0.0
        }
    }

    /// Quarter-ellipsoid cross sections converge to one apex row, so the crown closes cleanly and its
    /// last row is the lower rim.
    fn crown(&self, u: f64, v: f64) -> [f64; 3] {
        let shape = self.shape;
        let a = u * TAU;
        let theta = v * PI * 0.5;
        let (sin, cos) = (a.sin(), a.cos());
        let dome = theta.sin().powf(shape.round.max(0.06));
        let tailored = matches!(self.hat, Hat::Fedora | Hat::Bucket);
        let radial = if !tailored {
            dome
        } else if v < 0.35 {
            0.84 * (v / 0.35 * PI * 0.5).sin()
        } else {
            0.84 + 0.16 * (v - 0.35) / 0.65
        };
        let ease_y = if !tailored {
            1.0 - theta.cos()
        } else if v < 0.35 {
            0.13 * (v / 0.35).powi(3)
        } else {
            0.13 + 0.87 * (v - 0.35) / 0.65
        };
        let beret_offset = shape.tilt * (1.0 - smooth(v));
        let forward = shape.forward * (1.0 - smooth(v));
        let bell = (PI * v).sin();
        let (mut extra, mut height) = (0.0, 0.0);
        match self.hat {
            Hat::Fedora => {
                height = 22.0
                    * (-((radial * sin).powi(2) / 0.14 + radial.powi(2) * 0.88)).exp()
                    * (1.0 - smooth(v));
                extra = -18.0 * bell * (-((sin.abs() - 0.54).powi(2)) / 0.06).exp() * cos.max(0.0);
            }
            Hat::Beret => {
                extra = (37.0 + 12.0 * sin) * bell;
                height = 18.0 * sin * bell;
            }
            Hat::FlatCap => {
                extra = (14.0 + 33.0 * cos.max(0.0)) * bell;
                height = 25.0 * cos * bell;
            }
            Hat::Cap => extra = -2.2 * (3.0 * a).cos().powi(36) * bell,
            Hat::Beanie => {
                extra = bell * (2.5 * (16.0 * a).sin() + 3.0 * (4.0 * a + 5.0 * v).sin());
            }
            _ => {}
        }
        [
            self.center_x + beret_offset + (shape.rx * radial + extra) * sin,
            shape.top
                + (self.base_y(a) - shape.top) * ease_y
                + self.crown_wave(a) * smooth((v - 0.79) / 0.21)
                + height,
            self.center_z + forward + (shape.rz * radial + extra) * cos,
        ]
    }

    /// `u` goes round the brim, `v` from the band to the edge; `underside` 1 is the lower face.
    fn brim(&self, u: f64, v: f64, underside: f64) -> [f64; 3] {
        let shape = self.shape;
        let a = if shape.brim == Brim::Front {
            (u - 0.5) * 2.56
        } else {
            u * TAU
        };
        let cap = matches!(self.hat, Hat::Cap | Hat::FlatCap);
        let thickness = if cap { 3.2 } else { 2.8 };
        let f = a.cos().max(0.0);
        let rx = shape.rx + shape.brim_x * v;
        let rz = shape.rz + shape.brim_z * v;
        let edge_y = shape.brim_y + shape.pitch * f + shape.sag * a.sin().abs();
        let arch = if cap { 3.2 } else { 1.6 } * f * v * (1.0 - v);
        let base = self.base_y(a) + shape.band;
        [
            self.center_x + rx * a.sin(),
            base + (edge_y - base) * v + arch + thickness * v * underside,
            self.center_z + rz * a.cos() + arch * 0.42 - 0.5 * underside * v,
        ]
    }
}

fn between(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// The bar before the nose of a helmet.
fn nose_guard(mesh: &mut Mesh, head: &Head, top: f64) {
    mesh.grid(material::HAT, 8, 20, |u, v| {
        let t = 2.0 * u - 1.0;
        let y = top + (head.nose.y + 6.0 - top) * v;
        let x = head.nose.x + 13.0 * t;
        [x, y, head.depth(x, y) + 11.0 - 6.0 * t * t]
    });
}

pub(super) fn add_hat(mesh: &mut Mesh, head: &Head, hat: Hat, part_side: f64) {
    if matches!(hat, Hat::Coif | Hat::Kerchief | Hat::Headscarf | Hat::Hood) {
        wraps::add_wrap(mesh, head, hat, part_side);
        return;
    }
    let shape = shape(hat);
    let apex = head.profile(95.0);
    let fit = Fit {
        hat,
        shape,
        center_x: apex.center,
        center_z: apex.front + 3.0,
    };
    let Fit {
        center_x, center_z, ..
    } = fit;
    let beanie = hat == Hat::Beanie;
    mesh.grid(material::HAT, 96, 48, |u, v| fit.crown(u, v));
    // A shaped band meets the crown at its lower ring and rolls to the brim line. The beanie cuff is
    // deliberately taller.
    mesh.grid(material::HAT, 96, 8, |u, v| {
        let a = u * TAU;
        let lower = smooth(v);
        let wave = if beanie {
            (8.0 + 1.8 * (a * 40.0).sin()) * smooth(v * 6.0)
        } else if hat == Hat::Helmet {
            9.0 * smooth(v * 5.0)
        } else {
            2.0 * (PI * v).sin()
        };
        [
            center_x + (shape.rx + wave) * a.sin(),
            fit.base_y(a) + fit.crown_wave(a) * (1.0 - lower) + shape.band * lower,
            center_z + (shape.rz + wave) * a.cos(),
        ]
    });
    mesh.grid(material::HAT, 96, 4, |u, v| {
        let a = TAU * u;
        let h = if beanie {
            8.0 + 1.8 * (a * 40.0).sin()
        } else {
            0.0
        };
        [
            center_x + (shape.rx + h - 45.0 * v) * a.sin(),
            fit.base_y(a) + shape.band - 5.0 * v,
            center_z + (shape.rz + h - 45.0 * v) * a.cos(),
        ]
    });
    if matches!(hat, Hat::Cap | Hat::Beret) {
        let center = [center_x + shape.tilt, shape.top, center_z];
        mesh.oval(material::HAT, center, [8.0, 6.0, 8.0], 14);
    }
    if hat == Hat::Helmet {
        nose_guard(mesh, head, shape.base + shape.band - 6.0);
    }
    if shape.brim == Brim::None {
        return;
    }
    // Both faces share the inner edge; the outer wall closes their perimeter into a solid bill.
    mesh.grid(material::HAT, 96, 16, |u, v| fit.brim(u, v, 0.0));
    mesh.grid(material::HAT, 96, 16, |u, v| fit.brim(u, v, 1.0));
    mesh.grid(material::HAT, 96, 5, |u, v| {
        between(fit.brim(u, 1.0, 0.0), fit.brim(u, 1.0, 1.0), v)
    });
    if shape.brim == Brim::Front {
        for end in [0.0, 1.0] {
            mesh.grid(material::HAT, 5, 16, |u, v| {
                between(fit.brim(end, u, 0.0), fit.brim(end, u, 1.0), v)
            });
        }
    }
}
