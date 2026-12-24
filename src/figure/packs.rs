//! What is carried on the back: a backpack, a basket, a sack or a shield, their straps, and how each is put down.
use super::build::{blend, Build};
use super::cloth::{ridge, tube, Curved, Tube};
use super::coat::{grained, material, textured};
use super::math::{
    add, apart, app, bump, clamp, cross, dot, hash, mix, mixv, mm, mul, noise, rx, ry, step, sub,
    unit, M3, RAD, ROUND, V3,
};
use super::over::{laid_of, BIG};
use super::person::{Carry, Over};
use super::scene::{Drawing, Hit, Scene, Sheet, Stuff};

/// How far behind the middle of the load its own measure begins.
const BACK: f64 = -0.004;

/// The load as it is placed: its middle, how it is turned, and whether it is off the back.
#[derive(Clone, Copy)]
struct Pack {
    at: V3,
    frame: M3,
    down: bool,
    leather: usize,
    metal: usize,
}

impl Pack {
    fn put(&self, x: f64, y: f64, z: f64) -> V3 {
        let v = [x * BIG, y * BIG - 0.012, z * BIG - BACK];
        add(self.at, app(&self.frame, v))
    }

    /// A strap through places of the load's own measure, lying outward the way the load does.
    fn loose(&self, scene: &mut Scene, mat: usize, places: &[V3], width: f64) {
        let pts: Vec<V3> = places
            .iter()
            .map(|[x, y, z]| self.put(*x, *y, *z))
            .collect();
        let outs = vec![self.frame[2]; pts.len()];
        scene.lock("strap", mat, &pts, &outs, |_| width, 0.0, 0.3);
    }
}

/// Height of the middle of a load over the ground, and how it is turned or leans there.
fn laid(carry: Carry) -> [f64; 2] {
    match carry {
        Carry::Backpack => [0.14, -0.3],
        Carry::Basket => [0.155, -0.4],
        Carry::Sack => [0.136, -0.5],
        Carry::Shield | Carry::None => [0.165, 0.3],
    }
}

/// Where the load is: on the back, on the ground behind and to the left, or on the way between.
fn placed(b: &Build, way: f64) -> (V3, M3) {
    let load = b.load.as_ref();
    if way <= 0.0 {
        if let Some(load) = load {
            return (load.at, load.frame);
        }
    }
    let carry = b.who.person.carry;
    let s = b.k.m.k;
    let [high, turn] = laid(carry);
    let lean = if carry == Carry::Shield {
        mm(&ry(-0.5), &rx(-turn))
    } else {
        ry(turn)
    };
    let frame = mm(&b.stand, &lean);
    let ground = sub(app(&b.stand, [0.33 * s, high, -0.3 * s]), b.shift);
    let Some(load) = load else {
        return (ground, frame);
    };
    // off the shoulder to the left, past the hip at arm's length, down; turning as it goes
    let (t, u) = (way, 1.0 - way);
    let c1 = add(load.at, b.put([0.22 * s, 0.0, -0.1 * s]));
    let c2 = b.put([0.46 * s, 0.4 * s, -0.14 * s]);
    let y = unit(mixv(load.frame[1], frame[1], t));
    let z = mixv(load.frame[2], frame[2], t);
    let z = unit(sub(z, mul(y, dot(z, y))));
    let x = cross(y, z);
    let at = add(
        add(mul(load.at, u * u * u), mul(c1, 3.0 * u * u * t)),
        add(mul(c2, 3.0 * u * t * t), mul(ground, t * t * t)),
    );
    let x = if dot(x, load.frame[0]) < 0.0 {
        mul(x, -1.0)
    } else {
        x
    };
    (at, [x, y, z])
}

/// One strap or cord: from the top of the load over a shoulder, across the chest, under the other arm and back to
/// its foot.
fn sling(scene: &mut Scene, b: &Build, pack: &Pack, mat: usize, [from, to]: [V3; 2], width: f64) {
    let back = pack.frame[2];
    let off = if b.who.person.over == Over::Cloak {
        0.022
    } else {
        0.011
    };
    let mut pts = vec![from];
    let mut outs = vec![back];
    for [a, y] in [
        [-150.0, 0.92],
        [-100.0, 0.99],
        [-60.0, 0.975],
        [-36.0, 0.88],
        [-14.0, 0.72],
        [10.0, 0.55],
        [34.0, 0.38],
        [60.0, 0.28],
        [105.0, 0.24],
        [150.0, 0.25],
    ] {
        let [p, n] = b.trunk.at(a, y);
        pts.push(add(p, mul(n, off)));
        outs.push(n);
    }
    pts.push(to);
    outs.push(back);
    scene.lock("strap", mat, &pts, &outs, |_| width, 0.0, 0.3);
}

/// The two shoulder straps of a backpack or a basket, each with its buckle.
fn shoulder_straps(scene: &mut Scene, b: &Build, pack: &Pack) {
    let far = if b.who.person.over == Over::Cloak {
        0.022
    } else {
        0.0095
    };
    for s in [-1.0, 1.0] {
        let [low, high] = if b.who.person.carry == Carry::Basket {
            [[s * 0.035, -0.085, -0.033], [s * 0.045, 0.055, -0.035]]
        } else {
            [[s * 0.035, -0.065, -0.02], [s * 0.032, 0.075, -0.03]]
        };
        let back = pack.frame[2];
        let mut pts = vec![pack.put(low[0], low[1], low[2])];
        let mut outs = vec![back];
        for [a, y] in [
            [150.0, 0.27],
            [112.0, 0.27],
            [78.0, 0.3],
            [56.0, 0.44],
            [40.0, 0.6],
            [36.0, 0.76],
            [38.0, 0.88],
            [48.0, 0.955],
            [72.0, 0.99],
            [110.0, 0.985],
            [142.0, 0.95],
            [158.0, 0.88],
        ] {
            let [p, n] = b.trunk.at(s * a, y);
            let off = far + 0.012 * bump(y - 0.98, 0.05);
            pts.push(add(p, mul(n, off)));
            outs.push(n);
        }
        pts.push(pack.put(high[0], high[1], high[2]));
        outs.push(back);
        scene.lock("strap", pack.leather, &pts, &outs, |_| 0.0115, 0.0, 0.25);
        let [p, n] = b.trunk.at(s * 38.0, 0.8);
        let buckle = add(p, mul(n, far + 0.004));
        let frame = mm(&pack.frame, &ry(s * 38.0 * RAD));
        let size = [0.0125, 0.0085, 0.003];
        scene.ball("strap", pack.metal, buckle, &frame, size, 5.0, 5.0, 9.0);
    }
}

/// The straps of a load that stands on the ground lie loose against it.
fn lying_straps(scene: &mut Scene, b: &Build, pack: &Pack) {
    let z = if b.who.person.carry == Carry::Basket {
        -0.004
    } else {
        -0.008
    };
    for s in [-1.0, 1.0] {
        let places = [
            [s * 0.035, 0.055, z - 0.012],
            [s * 0.05, 0.02, z + 0.012],
            [s * 0.048, -0.04, z + 0.01],
            [s * 0.033, -0.07, z - 0.016],
        ];
        pack.loose(scene, pack.leather, &places, 0.009);
    }
}

fn squared(x: f64) -> f64 {
    x.abs().powf(0.62).copysign(x)
}

fn backpack(scene: &mut Scene, b: &Build, pack: &Pack) {
    let c = &b.colors;
    let canvas = textured(scene, c.canvas, Stuff::Cloth, |u, v, hit| {
        hit.light += (ridge(noise(u * 0.03, v * 5.0 + 3.0)) - 0.4) * 0.2
            + 0.05 * (v * 60.0).sin() * bump(v - 0.75, 0.2);
        if apart(u, 90.0) < 2.0 || apart(u, -90.0) < 2.0 {
            hit.light -= 0.2;
        }
    });
    let flap_color = blend(c.canvas, [0x3a, 0x2a, 0x1c], 0.22);
    let flap = textured(scene, flap_color, Stuff::Cloth, |_, v, hit| {
        if v > 0.88 && v < 0.94 {
            hit.light -= 0.25;
        }
    });
    let blanket = textured(scene, c.cloth, Stuff::Cloth, |_, v, hit| {
        if (v - 0.22).abs() < 0.05 || (v - 0.78).abs() < 0.05 {
            hit.light += 0.25;
        }
    });
    scene.surf("pack", canvas, &Sheet::new(18.0, 24.0), |v, a, _, _| {
        let s = (clamp(v, 0.001, 0.999) * std::f64::consts::PI)
            .sin()
            .powf(0.42);
        let y = mix(0.092, -0.098, v);
        let sag = 1.0 + 0.2 * step(0.25, 0.8, v);
        let lump = 1.0 + 0.05 * (noise(a * 1.3 + 5.0, v * 4.0) - 0.5);
        pack.put(
            squared(a.sin()) * 0.062 * s * sag * lump,
            y,
            -0.042 + squared(a.cos()) * 0.043 * s * sag * lump,
        )
    });
    let sheet = Sheet {
        a: [85.0, 275.0],
        ..Sheet::new(12.0, 18.0)
    };
    scene.surf("pack flap", flap, &sheet, |v, a, _, _| {
        let y = mix(0.1, 0.005 + 0.016 * a.cos().powi(2), v);
        let s = clamp(v * 2.4, 0.0, 1.0).powf(0.5);
        pack.put(
            squared(a.sin()) * 0.067 * s,
            y + 0.004 * (1.0 - s),
            -0.044 + squared(a.cos()) * 0.0485 * s,
        )
    });
    for s in [-1.0, 1.0] {
        pocket(scene, pack, canvas, s);
    }
    bedroll(scene, b, pack, blanket);
}

/// A side pocket, and the strap of the flap with its buckle on that side.
fn pocket(scene: &mut Scene, pack: &Pack, canvas: usize, s: f64) {
    scene.surf(
        "pack pocket",
        canvas,
        &Sheet::new(9.0, 14.0),
        |v, a, _, _| {
            let e = (v * std::f64::consts::PI).sin().max(0.0).powf(0.5);
            pack.put(
                s * 0.058 + squared(a.sin()) * 0.018 * e,
                mix(-0.01, -0.082, v),
                -0.042 + squared(a.cos()) * 0.028 * e,
            )
        },
    );
    let x = s * 0.03;
    let pts: Vec<V3> = [
        [0.095, -0.05],
        [0.07, -0.091],
        [0.02, -0.0985],
        [-0.03, -0.0985],
        [-0.052, -0.0985],
    ]
    .iter()
    .map(|[y, z]| pack.put(x, *y, *z))
    .collect();
    let outs = vec![mul(pack.frame[2], -1.0); pts.len()];
    scene.lock("strap", pack.leather, &pts, &outs, |_| 0.0062, 0.0, 0.3);
    let buckle = pack.put(x, -0.022, -0.102);
    let size = [0.0085, 0.0095, 0.003];
    scene.ball(
        "strap",
        pack.metal,
        buckle,
        &pack.frame,
        size,
        5.0,
        5.0,
        8.0,
    );
}

/// A blanket rolled and tied on top.
fn bedroll(scene: &mut Scene, b: &Build, pack: &Pack, blanket: usize) {
    let [across, up, out] = pack.frame;
    let roll = move |v: f64| [pack.put(mix(-0.083, 0.083, v), 0.117, -0.044), across];
    let make = Tube::new(14.0, 14.0, up);
    tube(scene, "bedroll", blanket, &roll, &make, |v, a| {
        BIG * 0.0265
            * (1.0 + 0.05 * (a * 0.05 + v * 6.0).sin())
            * (1.0 - 0.13 * (bump(v - 0.27, 0.03) + bump(v - 0.73, 0.03)))
    });
    for s in [0.0, 1.0] {
        let rings: Drawing = Box::new(|u, v, hit: &mut Hit| {
            hit.light += if (v * 3.2 + u / 360.0) % 1.0 < 0.35 {
                -0.3
            } else {
                0.12
            };
        });
        let dark = blend(b.colors.cloth, [0x1c, 0x14, 0x24], 0.25);
        let end = material(scene, dark, Stuff::Cloth, 1.0, Some(rings));
        scene.surf("bedroll", end, &Sheet::new(5.0, 14.0), |v, a, _, _| {
            let r = BIG * 0.0262 * v;
            let [p, _] = roll(s);
            add(p, add(mul(up, a.cos() * r), mul(out, a.sin() * r)))
        });
    }
    for v in [0.27, 0.73] {
        let make = Tube {
            v: [v - 0.035, v + 0.035],
            ..Tube::new(3.0, 14.0, up)
        };
        tube(scene, "strap", pack.leather, &roll, &make, |_, _| {
            BIG * 0.0252
        });
    }
}

fn wicker(u: f64, v: f64, hit: &mut Hit) {
    let row = (v * 15.0).floor();
    let a = ((u + 720.0) / 13.0 + f64::from((row as i64) & 1 == 1) * 0.5) % 1.0;
    hit.light += if a < 0.5 { 0.13 } else { -0.16 }
        - 0.3 * ((v * 15.0 - row - 0.5).abs() - 0.32).max(0.0) * 2.0
        + (noise(u * 0.3, v * 20.0) - 0.5) * 0.12;
}

/// How wide the basket is by the share down it.
fn belly(v: f64) -> f64 {
    0.05 + 0.022 * (1.0 - v).powf(0.7)
}
const BASKET_BACK: f64 = -0.066;

/// A place round the basket, at half sizes across and deep.
fn round_basket(pack: &Pack, a: f64, y: f64, [across, deep]: [f64; 2]) -> V3 {
    pack.put(a.sin() * across, y, BASKET_BACK + a.cos() * deep)
}

fn basket(scene: &mut Scene, b: &Build, pack: &Pack) {
    let c = &b.colors;
    let weave = material(scene, c.basket, Stuff::Cloth, 1.0, Some(Box::new(wicker)));
    let twist: Drawing = Box::new(|u, _, hit: &mut Hit| {
        hit.light += if (u + 720.0) / 9.0 % 1.0 < 0.35 {
            -0.25
        } else {
            0.08
        };
    });
    let rim_color = blend(c.basket, [0x5a, 0x3a, 0x1c], 0.3);
    let rim = material(scene, rim_color, Stuff::Cloth, 1.0, Some(twist));
    let shade = blend(c.basket, [0x1c, 0x10, 0x08], 0.7);
    let dark = material(scene, shade, Stuff::Cloth, 1.0, None);
    let apples = [c.band, c.straw, [0x7d, 0x9a, 0x4a]]
        .map(|color| material(scene, color, Stuff::Leather, 1.0, None));
    scene.surf("pack", weave, &Sheet::new(18.0, 24.0), |v, a, _, _| {
        let size = [belly(v) * 1.08, belly(v) * 0.86];
        round_basket(pack, a, mix(0.075, -0.11, v), size)
    });
    scene.surf("pack", dark, &Sheet::new(2.0, 20.0), |v, a, _, _| {
        round_basket(pack, a, 0.052, [0.074 * v, 0.058 * v])
    });
    let ring = |y: f64, size: [f64; 2]| -> Vec<V3> {
        (0..=22)
            .map(|i| round_basket(pack, f64::from(i) / 22.0 * ROUND, y, size))
            .collect()
    };
    let up = pack.frame[1];
    let edge = ring(0.077, [0.0785, 0.0628]);
    let make = Tube::new(40.0, 6.0, up);
    tube(
        scene,
        "pack",
        rim,
        &Curved::new(&edge, 45),
        &make,
        |_, _| 0.0085,
    );
    for i in 0..9 {
        let n = f64::from(i);
        let a = n * 2.4;
        let q = (n / 9.0).sqrt() * 0.047;
        let at = pack.put(
            a.sin() * q * 1.1,
            0.066 + 0.008 * hash(n),
            BASKET_BACK + a.cos() * q * 0.85,
        );
        let size = [0.018 * BIG, 0.017 * BIG, 0.018 * BIG];
        scene.ball(
            "pack",
            apples[i as usize % 3],
            at,
            &pack.frame,
            size,
            2.0,
            6.0,
            9.0,
        );
    }
    let band = ring(
        -0.02,
        [belly(0.5) * 1.08 + 0.003, belly(0.5) * 0.86 + 0.003],
    );
    let make = Tube::new(40.0, 5.0, up);
    tube(
        scene,
        "strap",
        pack.leather,
        &Curved::new(&band, 45),
        &make,
        |_, _| 0.0055,
    );
}

/// A place on the rim of the shield (`g` 1) or within it: flat on top, drawn to a point below.
fn shield_at(a: f64, g: f64) -> [f64; 2] {
    let (x, y) = a.sin_cos();
    if y > 0.0 {
        [
            x.abs().powf(0.35).copysign(x) * 0.072 * g,
            y.powf(0.25) * 0.075 * g,
        ]
    } else {
        [x * 0.074 * g, -(-y).powf(1.25) * 0.125 * g]
    }
}

fn shield(scene: &mut Scene, b: &Build, pack: &Pack) {
    let c = &b.colors;
    let steel = material(scene, c.steel, Stuff::Metal, 1.0, None);
    let two = grained(scene, c.trim, Stuff::Cloth, 1.0);
    let drawing = move |u: f64, v: f64, hit: &mut Hit| {
        let [x, y] = shield_at(u * RAD, v);
        hit.light += (noise(x * 160.0 + 9.0, y * 90.0) - 0.5) * 0.2;
        if noise(x * 300.0, y * 300.0) > 0.88 {
            hit.light -= 0.2;
        }
        if x.abs() < 0.0125 || (y - 0.02).abs() < 0.0125 {
            hit.mat = two;
        }
    };
    let paint = material(scene, c.band, Stuff::Cloth, 1.0, Some(Box::new(drawing)));
    let bowed = |a: f64, g: f64| {
        let [x, y] = shield_at(a, g);
        pack.put(x, y, -0.034 + x * x * 3.2)
    };
    scene.surf("pack", paint, &Sheet::new(10.0, 36.0), |v, a, _, _| {
        bowed(a, v)
    });
    let rim: Vec<V3> = (0..=40)
        .map(|i| bowed(f64::from(i) / 40.0 * ROUND - std::f64::consts::PI, 1.0))
        .collect();
    let out = pack.frame[2];
    let make = Tube::new(80.0, 6.0, out);
    tube(
        scene,
        "pack",
        steel,
        &Curved::new(&rim, 82),
        &make,
        |_, _| 0.0048,
    );
    let boss = pack.put(0.0, 0.02, -0.036);
    scene.ball(
        "pack",
        steel,
        boss,
        &pack.frame,
        [0.017, 0.017, 0.012],
        2.0,
        7.0,
        12.0,
    );
    if pack.down {
        let places = [
            [-0.03, 0.05, -0.03],
            [-0.05, -0.01, -0.012],
            [0.03, -0.07, -0.03],
        ];
        pack.loose(scene, pack.leather, &places, 0.008);
    } else {
        let ends = [
            pack.put(-0.035, 0.055, -0.028),
            pack.put(0.03, -0.075, -0.028),
        ];
        sling(scene, b, pack, pack.leather, ends, 0.008);
    }
}

fn sack(scene: &mut Scene, b: &Build, pack: &Pack) {
    let c = &b.colors;
    let cloth_color = blend(c.linen, [0x8a, 0x6a, 0x40], 0.4);
    let cloth = textured(scene, cloth_color, Stuff::Cloth, |u, v, hit| {
        hit.light += (noise(u * 0.5, v * 50.0) - 0.5) * 0.14;
    });
    let rope = material(scene, c.leather, Stuff::Cloth, 1.0, None);
    let long = 0.095;
    let folds = b.who.style.folds;
    scene.surf("pack", cloth, &Sheet::new(22.0, 22.0), |v, a, _, _| {
        let neck = step(0.0, 0.2, v);
        let s = if v < 0.18 {
            mix(0.024, 0.018, v / 0.18)
        } else {
            let along = clamp((v - 0.18) / 0.82, 0.0, 1.0) * std::f64::consts::PI * 0.93 + 0.03;
            0.018 + (0.066 - 0.018) * along.sin().powf(0.62)
        };
        let pleat =
            1.0 + (0.16 * (1.0 - step(0.18, 0.5, v)) + 0.05) * (a * 9.0 + v * 4.0).sin() * folds;
        pack.put(
            -0.05 + 0.055 * step(0.1, 0.6, v) + a.sin() * s * pleat,
            mix(long + 0.035, -long, v),
            -0.03 - 0.028 * neck + a.cos() * s * 0.8 * pleat,
        )
    });
    let tie: Vec<V3> = (0..13)
        .map(|i| {
            let (s, c) = (f64::from(i) / 12.0 * ROUND).sin_cos();
            pack.put(-0.048 + s * 0.021, long, -0.047 + c * 0.019)
        })
        .collect();
    let make = Tube::new(22.0, 5.0, pack.frame[1]);
    tube(
        scene,
        "strap",
        rope,
        &Curved::new(&tie, 24),
        &make,
        |_, _| 0.0045,
    );
    if pack.down {
        let places = [
            [-0.048, 0.096, -0.047],
            [-0.085, 0.04, -0.04],
            [-0.04, -0.05, -0.035],
        ];
        pack.loose(scene, rope, &places, 0.005);
    } else {
        let ends = [
            pack.put(-0.048, 0.096, -0.047),
            pack.put(-0.02, -0.075, -0.02),
        ];
        sling(scene, b, pack, rope, ends, 0.0062);
    }
}

fn leather_grain(u: f64, v: f64, hit: &mut Hit) {
    hit.light += (noise(u * 3.0, v * 20.0) - 0.5) * 0.2;
}

/// What is carried on the back.
pub fn carry(scene: &mut Scene, b: &mut Build) {
    let carried = b.who.person.carry;
    if carried == Carry::None {
        return;
    }
    let way = laid_of(b);
    let (at, frame) = placed(b, way);
    let c = &b.colors;
    let pack = Pack {
        at,
        frame,
        down: way > 0.0,
        leather: material(
            scene,
            c.leather,
            Stuff::Leather,
            1.0,
            Some(Box::new(leather_grain)),
        ),
        metal: material(scene, c.metal, Stuff::Metal, 1.8, None),
    };
    let on_shoulders = matches!(carried, Carry::Backpack | Carry::Basket);
    if on_shoulders && pack.down {
        lying_straps(scene, b, &pack);
    } else if on_shoulders {
        shoulder_straps(scene, b, &pack);
    }
    match carried {
        Carry::Backpack => backpack(scene, b, &pack),
        Carry::Basket => basket(scene, b, &pack),
        Carry::Shield => shield(scene, b, &pack),
        Carry::Sack => sack(scene, b, &pack),
        Carry::None => {}
    }
}
