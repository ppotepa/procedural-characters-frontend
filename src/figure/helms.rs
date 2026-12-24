//! Helmets: iron caps, mail round the neck, the visor and the great helm.
use super::build::{blend, Build};
use super::coat::rings;
use super::hair::Hairline;
use super::hats::{bare, button, cap, drawn, ribbon, turned, Cloths};
use super::headcloth::hat_wrap;
use super::math::{apart, bump, mix, mul, noise, step, RAD, V3};
use super::scene::{Hit, Scene, Sheet, Stuff};

/// Iron with its scratches.
fn scratched(u: f64, v: f64, hit: &mut Hit) {
    hit.light += (noise(u * 0.04, v * 6.0) - 0.5) * 0.16;
    if noise(u * 0.3 + 5.0, v * 30.0) > 0.87 {
        hit.light -= 0.12;
    }
}

fn mail_rings(scene: &mut Scene, b: &Build) -> usize {
    drawn(scene, b.colors.steel, Stuff::Leather, |u, v, hit| {
        rings(u * 1.2, v * 1.5, hit);
    })
}

/// The steel and brass that the closed helms are made of.
struct Iron {
    steel: usize,
    brass: usize,
    black: usize,
}

fn iron(scene: &mut Scene, b: &Build) -> Iron {
    let steel = drawn(scene, b.colors.steel, Stuff::Metal, scratched);
    let mixed = blend(b.colors.metal, b.colors.steel, 0.35);
    Iron {
        steel,
        brass: bare(scene, mixed, Stuff::Metal, 1.0),
        black: bare(scene, [0x17, 0x13, 0x1c], Stuff::Cloth, 1.7),
    }
}

/// A rivet on the round of a helm at a longitude, a height and a radius.
fn rivet(scene: &mut Scene, b: &Build, brass: usize, l: f64, y: f64, r: f64, k: f64) {
    let angle = l * RAD;
    let at = [angle.sin() * r, y, -0.032 + angle.cos() * r * 1.07];
    let size = 0.022 * k;
    button(scene, b, brass, at, [size; 3], 2.0, (5.0, 7.0));
}

pub(super) fn helmet(scene: &mut Scene, b: &Build, c: &Cloths, low: Hairline) {
    let steel = drawn(scene, c.color, Stuff::Metal, |u, v, hit| {
        hit.light += (noise(u * 0.04, v * 7.0) - 0.5) * 0.14;
        if noise(u * 0.3 + 5.0, v * 30.0) > 0.86 {
            hit.light -= 0.12;
        }
    });
    let gold = drawn(
        scene,
        blend(b.colors.metal, c.color, 0.35),
        Stuff::Metal,
        |u, v, hit| {
            let a = ((u + 720.0) / 18.0) % 1.0;
            let r = ((a - 0.5) * 2.0).hypot(v - 0.5);
            hit.light += if r < 0.24 {
                0.35
            } else if r < 0.36 {
                -0.25
            } else {
                0.0
            };
        },
    );
    scene.materials[gold].weight = 1.2;
    cap(
        scene,
        b,
        (steel, "hat"),
        (16.0, 30.0),
        low,
        |d, lat, _, _| {
            let ridges = bump(apart(d, 0.0), 4.0)
                .max(bump(apart(d, 180.0), 4.0))
                .max(bump(d - 90.0, 4.0));
            1.115 + 0.26 * step(34.0, 90.0, lat).powf(1.6) + 0.02 * ridges
        },
    );
    scene.surf("hat band", gold, &Sheet::new(4.0, 34.0), |v, a, _, _| {
        let l = a / RAD;
        let d = l.abs();
        let p = b.skull.on(l, mix(low(d) + 13.0, low(d) - 1.0, v));
        b.at(p[0] * 1.15, p[1] * 1.15, p[2] * 1.15)
    });
    scene.surf("hat nasal", steel, &Sheet::new(7.0, 8.0), |v, a, _, _| {
        b.at(
            a.sin() * (0.034 + 0.016 * v),
            mix(0.27, -0.13, v),
            0.47 + 0.045 * (v * 2.0).sin() + a.cos() * 0.022,
        )
    });
    button(
        scene,
        b,
        gold,
        [0.0, 0.7, -0.02],
        [0.035, 0.05, 0.035],
        2.0,
        (6.0, 9.0),
    );
}

pub(super) fn kettle_hat(scene: &mut Scene, b: &Build) {
    let iron = iron(scene, b);
    let rows = [
        [0.02, 0.62, 0.0],
        [0.2, 0.59, 0.0],
        [0.36, 0.47, 0.0],
        [0.44, 0.32, 0.0],
        [0.465, 0.19, 0.0],
    ];
    turned(scene, b, (iron.steel, "hat"), rows, (18.0, 32.0));
    kettle_brim(scene, b, iron.steel, 0.012);
    let dark = blend(b.colors.steel, [0x14, 0x10, 0x20], 0.55);
    let under = bare(scene, dark, Stuff::Cloth, 1.0);
    kettle_brim(scene, b, under, -0.01);
    for i in 0..12 {
        rivet(scene, b, iron.brass, f64::from(i) * 30.0, 0.235, 0.468, 1.0);
    }
    for s in [-1.0, 1.0] {
        let strap = bare(scene, b.colors.leather, Stuff::Leather, 1.0);
        let pts: [V3; 4] = [[82.0, 0.0], [74.0, -24.0], [52.0, -48.0], [8.0, -64.0]]
            .map(|[l, lat]| mul(b.skull.on(s * l, lat), 1.05));
        ribbon(scene, b, (strap, "hat"), &pts, 0.022, 0.3);
    }
}

fn kettle_brim(scene: &mut Scene, b: &Build, mat: usize, lift: f64) {
    scene.surf("hat brim", mat, &Sheet::new(8.0, 40.0), |v, a, _, _| {
        b.at(
            a.sin() * mix(0.45, 0.74, v),
            0.24 - 0.12 * v * v + lift,
            -0.032 + a.cos() * mix(0.47, 0.78, v),
        )
    });
}

pub(super) fn mail_coif(scene: &mut Scene, b: &mut Build, low: Hairline, wrap: Option<f64>) {
    let mail = mail_rings(scene, b);
    cap(scene, b, (mail, "hat"), (20.0, 30.0), low, |_, _, _, v| {
        1.115 + 0.02 * bump(v - 0.96, 0.04)
    });
    if let Some(down) = wrap {
        hat_wrap(scene, b, mail, down, 0.01, false);
    }
}

pub(super) fn bascinet(scene: &mut Scene, b: &mut Build, low: Hairline, wrap: Option<f64>) {
    let iron = iron(scene, b);
    let mail = mail_rings(scene, b);
    cap(
        scene,
        b,
        (mail, "hat"),
        (14.0, 30.0),
        |d| low(d) + 3.0,
        |_, _, _, _| 1.1,
    );
    if let Some(down) = wrap {
        hat_wrap(scene, b, mail, down, 0.01, false);
    }
    cap(
        scene,
        b,
        (iron.steel, "hat"),
        (20.0, 34.0),
        |d| mix(24.0, -34.0, step(40.0, 62.0, d)),
        |d, lat, _, _| {
            1.15 + 0.22 * step(30.0, 90.0, lat).powf(1.5)
                + 0.03 * bump(apart(d, 0.0), 5.0)
                + 0.05 * bump(d - 180.0, 50.0) * bump(lat - 10.0, 30.0)
        },
    );
    visor(scene, b, &iron);
    for s in [-1.0, 1.0] {
        rivet(scene, b, iron.brass, s * 80.0, 0.16, 0.53, 1.9);
    }
}

/// A snout with slits for the eyes and holes to breathe.
fn visor(scene: &mut Scene, b: &Build, iron: &Iron) {
    let (black, brass) = (iron.black, iron.brass);
    let visor = drawn(scene, b.colors.steel, Stuff::Metal, move |u, v, hit| {
        scratched(u, v, hit);
        let d = u.abs();
        if v > 0.3 && v < 0.36 && d > 9.0 && d < 52.0 {
            hit.mat = black;
        } else if v > 0.24 && v < 0.42 && d < 56.0 {
            hit.light += 0.12;
        }
        if v > 0.56 && v < 0.86 && d > 8.0 && d < 38.0 {
            let a = ((u + 720.0) % 9.0) / 9.0;
            let row = ((v - 0.56) % 0.1) / 0.1;
            if (a - 0.5).hypot(row - 0.5) < 0.28 {
                hit.mat = black;
            }
        }
        if !(0.04..=0.95).contains(&v) {
            hit.mat = brass;
        }
    });
    let sheet = Sheet {
        a: [-82.0, 82.0],
        ..Sheet::new(20.0, 30.0)
    };
    scene.surf("hat visor", visor, &sheet, |v, a, _, _| {
        let d = (a / RAD).abs();
        let y = mix(0.26, -0.5, v);
        let snout = 0.27 * bump(v - 0.62, 0.24) * bump(d, 34.0);
        let r = mix(0.5, 0.4, v * v) + 0.035;
        b.at(
            a.sin() * (r - 0.02),
            y,
            -0.03 + a.cos() * (r + 0.02) + snout,
        )
    });
}

pub(super) fn great_helm(scene: &mut Scene, b: &mut Build) {
    let iron = iron(scene, b);
    let (black, brass) = (iron.black, iron.brass);
    let shell = drawn(scene, b.colors.steel, Stuff::Metal, move |u, v, hit| {
        helm_face(u, v, hit, black, brass);
    });
    let rows = [
        [0.02, 0.66, 0.0],
        [0.2, 0.655, 0.0],
        [0.38, 0.62, 0.0],
        [0.43, 0.52, 0.0],
        [0.46, 0.36, 0.0],
        [0.475, 0.2, 0.0],
        [0.48, 0.02, 0.0],
        [0.475, -0.2, 0.0],
        [0.46, -0.4, 0.0],
        [0.43, -0.58, 0.0],
    ];
    turned(scene, b, (shell, "hat"), rows, (30.0, 40.0));
    let inside = bare(scene, [0x17, 0x13, 0x1c], Stuff::Cloth, 1.0);
    let lining = [[0.42, -0.4, 0.0], [0.42, -0.57, 0.0]];
    turned(scene, b, (inside, "hat lining"), lining, (2.0, 24.0));
    let mail = mail_rings(scene, b);
    hat_wrap(scene, b, mail, 0.8, 0.01, false);
}

/// Slits, bands of brass and rivets on the front of a great helm.
fn helm_face(u: f64, v: f64, hit: &mut Hit, black: usize, brass: usize) {
    scratched(u, v, hit);
    let d = u.abs();
    if d < 84.0 && (v - 0.5).abs() < 0.022 && d > 4.0 {
        hit.mat = black;
    } else if (d < 88.0 && (v - 0.5).abs() < 0.055) || (d < 3.4 && v > 0.22) {
        hit.mat = brass;
    }
    if v > 0.64 && v < 0.86 && d > 12.0 && d < 44.0 && u < 0.0 {
        let a = ((u + 720.0) % 8.0) / 8.0;
        let row = ((v - 0.64) % 0.075) / 0.075;
        if (a - 0.5).hypot(row - 0.5) < 0.28 {
            hit.mat = black;
        }
    }
    if (v - 0.27).abs() < 0.012 || (d - 90.0).abs() < 1.4 {
        hit.light -= 0.35;
    }
    if (u + 720.0) % 15.0 < 3.0 && ((v - 0.31).abs() < 0.016 || (v - 0.95).abs() < 0.016) {
        hit.light += 0.4;
    }
}
