//! Clothes on the limbs: legs and boots here; sleeves, the coat's cloth and what is sewn on it in their own files.
pub use super::arms::arms;
use super::build::{blend, Build};
use super::cloth::{ridge, tube, Bent, Tube, Way};
use super::clothes::Coat;
pub use super::coat::coat;
use super::coat::{grained, material, textured};
use super::math::{
    add, apart, app, bump, cross, dot, mix, mixv, mul, noise, rx, step, sub, unit, Curve, RAD, V3,
};
use super::pose::{L, R, SIDE};
use super::scene::{Hit, Scene, Sheet, Stuff};
pub use super::trim::trimmings;

/// The materials of the legs.
struct Legs {
    iron: Option<[usize; 2]>,
    trousers: usize,
    boot: usize,
    cuff: usize,
    strap: usize,
    metal: usize,
    foot: usize,
}

/// How thick a leg is by the share along it, from the hip.
const LEG: Curve<2, 8> = Curve([
    [-0.0, 0.042],
    [-0.18, 0.053],
    [-0.36, 0.045],
    [-0.5, 0.0345],
    [-0.62, 0.0355],
    [-0.75, 0.031],
    [-0.92, 0.0215],
    [-1.0, 0.021],
]);
/// Where the boot begins.
const TOP: f64 = 0.74;

fn thickness(b: &Build, v: f64, a: f64) -> f64 {
    let [r] = LEG.at::<1>(-v);
    let turn = (a * RAD).cos();
    b.r(r)
        * (1.0
            + 0.13 * bump(v - 0.64, 0.1) * (-turn).max(0.0)
            + 0.1 * bump(v - 0.2, 0.15) * turn * turn)
}

/// A plate over a joint: the dome and a rivet on each side. Sizes: how far it stands before the joint, and half widths.
#[allow(clippy::too_many_arguments)]
pub fn joint_cop(
    scene: &mut Scene,
    b: &Build,
    name: &str,
    [iron, brass]: [usize; 2],
    way: &Bent,
    [ahead, wide, tall, deep]: [f64; 4],
    [rivet, ring]: [f64; 2],
) {
    let [p, q] = way.at(way.mid);
    let x = unit(sub(way.side, mul(q, dot(way.side, q))));
    let y = cross(q, x);
    let frame = [x, q, y];
    let dome = add(p, mul(y, b.r(ahead)));
    scene.ball(
        name,
        iron,
        dome,
        &frame,
        [b.r(wide), b.r(tall), b.r(deep)],
        2.0,
        10.0,
        14.0,
    );
    for k in [-1.0, 1.0] {
        let at = add(p, mul(x, k * b.r(wide)));
        let size = [b.r(rivet), b.r(ring), b.r(ring)];
        scene.ball(name, brass, at, &frame, size, 2.0, 6.0, 10.0);
    }
}

fn leg_materials(scene: &mut Scene, b: &Build) -> Legs {
    let c = &b.colors;
    let plate = b.clothes.coat == Coat::Plate;
    let iron = plate.then(|| {
        let shine = |u: f64, v: f64, hit: &mut Hit| {
            hit.light += (noise(u * 0.03, v * 8.0) - 0.5) * 0.18;
            if u.abs() < 2.5 {
                hit.light += 0.2;
            }
        };
        let iron = material(scene, c.steel, Stuff::Metal, 1.0, Some(Box::new(shine)));
        let edge = blend(c.metal, c.steel, 0.35);
        [iron, material(scene, edge, Stuff::Metal, 1.0, None)]
    });
    let trousers = textured(scene, c.trousers, Stuff::Cloth, |u, _, hit| {
        if apart(u, 88.0) < 4.0 {
            hit.light -= 0.14;
        }
    });
    let boot = material(scene, c.boots, Stuff::Leather, 1.0, Some(Box::new(hide)));
    let sole = material(
        scene,
        blend(c.boots, [0x0e, 0x0a, 0x10], 0.55),
        Stuff::Cloth,
        1.0,
        None,
    );
    let cuff = grained(
        scene,
        blend(c.boots, [0xd8, 0xb0, 0x80], 0.25),
        Stuff::Leather,
        1.0,
    );
    let strap = material(scene, c.leather, Stuff::Leather, 1.0, None);
    let metal = material(scene, c.metal, Stuff::Metal, 2.0, None);
    let foot = if plate {
        let drawing = move |u: f64, v: f64, hit: &mut Hit| {
            hit.light += if (v * 9.0) % 1.0 < 0.2 { -0.35 } else { 0.05 };
            if u.abs() > 108.0 {
                hit.mat = sole;
            }
        };
        material(scene, c.steel, Stuff::Metal, 1.0, Some(Box::new(drawing)))
    } else {
        let drawing = move |u: f64, v: f64, hit: &mut Hit| {
            hide(u, v, hit);
            if u.abs() > 108.0 {
                hit.mat = sole;
            } else if u.abs() > 98.0 {
                hit.light -= 0.2;
            } else if (v - 0.46).abs() < 0.03 && u.abs() < 100.0 {
                hit.light -= 0.12;
            }
        };
        material(scene, c.boots, Stuff::Leather, 1.0, Some(Box::new(drawing)))
    };
    Legs {
        iron,
        trousers,
        boot,
        cuff,
        strap,
        metal,
        foot,
    }
}

fn hide(u: f64, v: f64, hit: &mut Hit) {
    hit.light += (noise(u * 0.05, v * 9.0) - 0.5) * 0.2;
}

/// The trousers and, over their lower end, the soft boot or the plates.
fn shank(scene: &mut Scene, b: &Build, m: &Legs, way: &Bent, n: usize) {
    let (mid, s, folds) = (way.mid, SIDE[n], b.who.style.folds);
    let name = if n == L { "L" } else { "R" };
    let make = |rows, cols, v| Tube {
        v,
        ..Tube::new(rows, cols, way.side)
    };
    let leg = make(26.0, 14.0, [0.0, TOP + 0.03]);
    tube(
        scene,
        &format!("leg {name}"),
        m.trousers,
        way,
        &leg,
        |v, a| {
            let creases = 0.0045
                * ((v - mid) * 70.0).sin()
                * bump(v - mid, 0.07)
                * bump(apart(a, 180.0), 80.0)
                + 0.006 * (ridge(noise(a * 0.016 + v * 5.0 + s, v * 7.0)) - 0.4)
                + 0.005 * (v * 95.0 + a * 0.02).sin() * bump(v - TOP + 0.03, 0.05);
            thickness(b, v, a) + b.r(0.004) + folds * creases
        },
    );
    let boot = format!("boot {name}");
    if let Some([iron, brass]) = m.iron {
        let mut ring = |mat, v, extra: f64, rows| {
            tube(scene, &boot, mat, way, &make(rows, 16.0, v), |v, a| {
                thickness(b, v, a) + b.r(extra)
            });
        };
        ring(iron, [0.3, mid - 0.06], 0.0085, 9.0);
        ring(iron, [mid + 0.07, 1.0], 0.0085, 12.0);
        ring(brass, [mid + 0.065, mid + 0.085], 0.0105, 2.0);
        joint_cop(
            scene,
            b,
            &format!("poleyn {name}"),
            [iron, brass],
            way,
            [0.006, 0.04, 0.043, 0.043],
            [0.006, 0.021],
        );
        return;
    }
    tube(
        scene,
        &boot,
        m.boot,
        way,
        &make(11.0, 14.0, [TOP, 1.0]),
        |v, a| {
            thickness(b, v, a)
                + b.r(0.0065)
                + 0.0028 * (v * 120.0 + a * 0.03).sin() * bump(v - 0.93, 0.045)
        },
    );
    let cuff = make(4.0, 14.0, [TOP - 0.015, TOP + 0.045]);
    tube(
        scene,
        &format!("cuff {boot}"),
        m.cuff,
        way,
        &cuff,
        |v, a| thickness(b, v, a) + b.r(0.0105) + 0.0015 * (a * 0.05 + v * 9.0).sin(),
    );
}

/// The foot of a boot; the toes stay on the ground while the heel rises.
fn sole_of(scene: &mut Scene, b: &Build, mat: usize, n: usize) {
    let (k, s) = (&b.k, SIDE[n]);
    let (high, wide) = (k.m.ankle, b.r(0.0265) * b.who.style.feet);
    let [long, _, ball] = k.m.sole;
    let (up, at, frame) = (rx(-k.toe[n]), k.j.foot[n], k.f.foot[n]);
    let name = if n == L { "boot L" } else { "boot R" };
    scene.surf(name, mat, &Sheet::new(15.0, 16.0), |v, a, _, _| {
        let ends = (1.0 - (1.0 - v / 0.2).max(0.0).powi(2)).max(0.0).sqrt()
            * (1.0 - ((v - 0.72) / 0.28).max(0.0).powi(2)).max(0.0).sqrt();
        let across = wide * (0.78 + 0.3 * step(0.35, 0.72, v)) * ends;
        let tall = high * mix(1.55, 0.62, step(0.22, 0.86, v)) * ends;
        let (x, y) = a.sin_cos();
        let bend = s * 0.006 * step(0.4, 1.0, v);
        let mut q: V3 = [
            across * x.abs().powf(0.8).copysign(x) - bend,
            -high * 0.98
                + if y > 0.0 {
                    tall * y.powf(0.75)
                } else {
                    y * high * 0.05
                },
            -long * 0.3 + v * long,
        ];
        let bent = step(-0.02, 0.02, q[2] - ball);
        if bent > 0.0 && k.toe[n] > 0.01 {
            let hinge = [0.0, -high * 0.98, ball];
            q = mixv(q, add(hinge, app(&up, sub(q, hinge))), bent);
        }
        add(at, app(&frame, q))
    });
}

pub fn legs(scene: &mut Scene, b: &mut Build) {
    let m = leg_materials(scene, b);
    for n in [L, R] {
        let name = if n == L { "L" } else { "R" };
        let hip = add(b.k.j.hip[n], mul(b.up, 0.012));
        let way = Bent::new(hip, b.k.j.knee[n], b.k.j.foot[n]);
        let from = scene.vertices.len();
        shank(scene, b, &m, &way, n);
        let feet = scene.vertices.len();
        sole_of(scene, b, m.foot, n);
        b.limbs.push(from..scene.vertices.len());
        if m.iron.is_some() {
            continue;
        }
        let strap = format!("strap boot {name}");
        let make = Tube {
            v: [0.9, 0.935],
            ..Tube::new(3.0, 14.0, way.side)
        };
        tube(scene, &strap, m.strap, &way, &make, |v, a| {
            thickness(b, v, a) + b.r(0.0105)
        });
        let [p, q] = way.at(0.918);
        let side = unit(sub(way.side, mul(q, dot(way.side, q))));
        let buckle = add(p, mul(side, SIDE[n] * b.r(0.033)));
        let frame = b.k.f.foot[n];
        scene.ball(
            &strap,
            m.metal,
            buckle,
            &frame,
            [0.005, 0.008, 0.008],
            4.0,
            5.0,
            8.0,
        );
        b.limbs.push(feet..scene.vertices.len());
    }
}
