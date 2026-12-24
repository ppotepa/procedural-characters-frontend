//! Aprons, the tabard and the waistcoat: layers that lie on the coat.
use super::build::Build;
use super::coat::{grain, grained, material};
use super::math::{add, bump, mul, noise, V3};
use super::person::Over;
use super::scene::{Drawing, Hit, Scene, Stuff};
use super::trunk::BELT;

/// What is worn over the coat, the cloak apart.
pub fn front_pieces(scene: &mut Scene, b: &Build) {
    match b.who.person.over {
        Over::Apron => apron(scene, b, false),
        Over::LeatherApron => apron(scene, b, true),
        Over::Tabard => tabard(scene, b),
        Over::Waistcoat => waistcoat(scene, b),
        Over::None | Over::Cloak => {}
    }
}

/// The stains, the pocket and the hem of an apron.
fn apron_drawing(hide: bool) -> Drawing {
    Box::new(move |u, v, hit| {
        let d = u.abs();
        grain(u, v, hit);
        if hide {
            hit.light += (noise(u * 0.06, v * 4.0) - 0.5) * 0.26
                - 0.1 * bump(v + 0.1, 0.2) * noise(u * 0.2, v * 9.0);
        } else if noise(u * 0.05 + 9.0, v * 5.0) > 0.72 && v < 0.3 {
            hit.light -= 0.14;
        }
        if v < -0.12 && v > -0.4 && d < 21.0 {
            if v > -0.15 {
                hit.light -= 0.2;
            }
            if d > 18.5 {
                hit.light -= 0.16;
            }
            if d < 1.0 {
                hit.light -= 0.14;
            }
        }
        if v > 0.8 && v < 0.82 {
            hit.light -= 0.2;
        }
    })
}

fn apron(scene: &mut Scene, b: &Build, hide: bool) {
    let (color, stuff) = if hide {
        (b.colors.leather, Stuff::Leather)
    } else {
        (b.colors.linen, Stuff::Cloth)
    };
    let mat = material(scene, color, stuff, 1.0, Some(apron_drawing(hide)));
    let (trunk, waist) = (&b.trunk, BELT);
    let low = (trunk.hem + 0.02).max(-0.74 * b.k.m.fall);
    trunk.layer(
        scene,
        "apron",
        mat,
        [-33.0, 33.0],
        [0.86, waist + 0.02],
        1.0,
        |_, _| 0.0065,
    );
    trunk.layer(
        scene,
        "apron",
        mat,
        [-66.0, 66.0],
        [waist + 0.02, low],
        1.0,
        |a, _| 0.0065 + 0.003 * (a * 0.17).sin(),
    );
    for s in [-1.0, 1.0] {
        let places: Vec<V3> = [
            [30.0, 0.85],
            [36.0, 0.93],
            [48.0, 0.985],
            [100.0, 1.0],
            [160.0, 0.97],
        ]
        .iter()
        .map(|[a, y]| [s * a, *y, 0.0])
        .collect();
        trunk.strap(scene, "apron", mat, &places, 0.0075, 0.008, 0.0);
    }
    trunk.layer(
        scene,
        "apron",
        mat,
        [-180.0, 180.0],
        [waist + 0.026, waist - 0.02],
        1.0,
        |_, _| 0.0075,
    );
    bow(scene, b, mat);
}

/// The knot and the loose ends of the apron's strings, at the back.
fn bow(scene: &mut Scene, b: &Build, mat: usize) {
    let [at, out] = b.trunk.at(180.0, BELT);
    let p = add(at, mul(out, 0.012));
    let (across, up) = (b.k.f.pelvis[0], b.up);
    let off = |s: f64, x: f64, y: f64| add(p, add(mul(across, s * x), mul(up, y)));
    for s in [-1.0, 1.0] {
        let loop_ = [p, off(s, 0.022, 0.013), off(s, 0.024, -0.008), p];
        scene.lock("apron", mat, &loop_, &[out; 4], |_| 0.0055, 0.0, 0.4);
        let tail = [p, off(s, 0.012, -0.03), off(s, 0.02, -0.07)];
        scene.lock("apron", mat, &tail, &[out; 3], |_| 0.007, 0.0, 0.3);
    }
}

fn tabard(scene: &mut Scene, b: &Build) {
    let c = &b.colors;
    let gold = grained(scene, c.metal, Stuff::Cloth, 1.4);
    let low = b.trunk.hem + 0.04;
    let own = scene.materials.len();
    let drawing = move |u: f64, v: f64, hit: &mut Hit| {
        grain(u, v, hit);
        let d = u.abs().min(180.0 - u.abs());
        let diamond = d / 20.0 + ((v - 0.52) / 0.17).abs();
        if diamond < 1.0 {
            hit.mat = if diamond < 0.55 { own } else { gold };
        }
        if d > 42.0 || v < low + 0.05 {
            hit.mat = gold;
        }
    };
    let mat = material(scene, c.band, Stuff::Cloth, 1.0, Some(Box::new(drawing)));
    for q in [0.0, 180.0] {
        b.trunk.layer(
            scene,
            "tabard",
            mat,
            [q - 47.0, q + 47.0],
            [0.98, low],
            1.0,
            |_, _| 0.0085,
        );
    }
}

fn waistcoat(scene: &mut Scene, b: &Build) {
    let metal = material(scene, b.colors.metal, Stuff::Metal, 2.0, None);
    let drawing = move |u: f64, v: f64, hit: &mut Hit| {
        grain(u, v, hit);
        let d = u.abs();
        if d < 15.0 {
            hit.light += 0.1;
        }
        if d > 15.0 && d < 17.5 {
            hit.light -= 0.2;
        }
        if (v - 0.36).abs() < 0.012 && d > 30.0 && d < 60.0 {
            hit.light -= 0.3;
        }
        if d > 9.0 && d < 14.5 && ((v + 9.0) % 0.13) < 0.04 {
            hit.mat = metal;
        }
    };
    let mat = material(
        scene,
        b.colors.patch,
        Stuff::Cloth,
        1.0,
        Some(Box::new(drawing)),
    );
    b.trunk.layer(
        scene,
        "waistcoat",
        mat,
        [9.0, 351.0],
        [0.95, -0.14],
        1.0,
        |_, _| 0.0085,
    );
}
