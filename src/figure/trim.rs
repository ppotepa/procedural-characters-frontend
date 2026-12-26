//! What is sewn and tied on the coat: collar, fur, belt, buckle, pouch and sheath.
use super::build::{blend, Build};
use super::cloth::{capped, tube, Tube};
use super::clothes::{Belt, Coat, Collar, Trim};
use super::coat::{material, textured};
use super::hats::wraps;
use super::math::{
    add, bump, dot, hash, len, mix, mixv, mm, mul, noise, ry, step, sub, unit, RAD, ROUND, V3,
};
use super::person::Over;
use super::scene::{Hit, Scene, Stuff};
use super::trunk::{Trunk, BELT};
use super::worn::front_pieces;

/// Short tufts: fur and plumes. `place` gives for each where it is, outward, and the way it lies; `strands` is how
/// thick the style draws hair.
pub fn tufts(
    scene: &mut Scene,
    name: &str,
    mat: usize,
    [count, strands, long]: [f64; 3],
    place: impl Fn(f64) -> [V3; 3],
) {
    let count = (count * strands + 0.5).floor() as usize;
    for i in 0..count {
        let i = i as f64;
        let [p, o, way] = place(i);
        let l = long * (0.7 + 0.6 * hash(i + 5.0));
        let jitter = [
            (hash(i) - 0.5) * 0.9,
            (hash(i + 1.0) - 0.5) * 0.5,
            (hash(i + 2.0) - 0.5) * 0.6,
        ];
        let v = unit(add(way, jitter));
        let pts = [
            p,
            add(p, add(mul(v, l * 0.5), mul(o, l * 0.42))),
            add(p, add(mul(v, l), mul(o, l * 0.3))),
        ];
        scene.lock(
            name,
            mat,
            &pts,
            &[o; 3],
            |t| l * 0.3 * (1.0 - 0.75 * t),
            i,
            0.5,
        );
    }
}

fn collar(scene: &mut Scene, b: &Build) {
    let (c, clothes) = (&b.colors, b.clothes);
    if wraps(b.who.person.hat) {
        return;
    }
    // a collar lies on a thick shoulder too
    let thick = b.k.m.thick;
    let rise = move |a: f64| 0.11 * (thick - 1.45).max(0.0) * bump(a.abs() - 90.0, 55.0);
    let plain = |scene: &mut Scene, rgb, stuff| textured(scene, rgb, stuff, |_, _, _| {});
    if clothes.collar != Collar::None {
        let rgb = match clothes.collar {
            Collar::Linen => c.linen,
            Collar::Coat => blend(c.coat, [255, 255, 255], 0.08),
            Collar::None | Collar::Trim => c.trim,
        };
        let mat = plain(scene, rgb, Stuff::Cloth);
        b.trunk.layer(
            scene,
            "collar",
            mat,
            [-172.0, 172.0],
            [1.07, 0.985],
            1.0,
            |a, y| 0.006 + (0.005 + rise(a)) * step(1.07, 0.99, y),
        );
    } else if !clothes.fur && clothes.coat != Coat::Plate {
        let mat = if clothes.coat == Coat::Mail {
            plain(scene, c.leather, Stuff::Leather)
        } else if clothes.trim != Trim::None {
            plain(scene, c.trim, Stuff::Cloth)
        } else if clothes.coat != Coat::Cloth {
            plain(scene, c.leather, Stuff::Leather)
        } else {
            plain(scene, blend(c.coat, [0x24, 0x1a, 0x2c], 0.25), Stuff::Cloth)
        };
        b.trunk.layer(
            scene,
            "collar",
            mat,
            [-180.0, 180.0],
            [1.075, 1.03],
            1.0,
            |a, y| 0.0055 + rise(a) * step(1.075, 1.04, y),
        );
    }
}

/// The fur round the neck, along the hem and down both edges of an open coat.
fn fur(scene: &mut Scene, b: &Build) {
    let (mat, trunk, strands) = (b.mats.fur, &b.trunk, b.who.style.strands);
    let down = mul(b.up, -1.0);
    if !wraps(b.who.person.hat) {
        trunk.layer(
            scene,
            "collar",
            mat,
            [-180.0, 180.0],
            [1.07, 0.945],
            1.0,
            |_, y| 0.018 * bump(y - 1.0, 0.07) + 0.008,
        );
        tufts(scene, "fur", mat, [150.0, strands, 0.026], |i| {
            let [p, n] = trunk.at(i * 137.5, mix(1.045, 0.96, hash(i)));
            [add(p, mul(n, 0.009)), n, down]
        });
    }
    tufts(scene, "fur", mat, [130.0, strands, 0.024], |i| {
        let [p, n] = trunk.at(i * 137.5, trunk.hem + 0.05 * hash(i));
        [p, n, down]
    });
    for q in [-1.0, 1.0] {
        let a = [q * 17.0 - 7.0, q * 17.0 + 7.0];
        trunk.layer(
            scene,
            "fur",
            mat,
            a,
            [0.9, trunk.hem + 0.01],
            1.0,
            |_, _| 0.009,
        );
    }
    let across = b.k.f.chest[0];
    tufts(scene, "fur", mat, [260.0, strands, 0.018], |i| {
        let odd = i as usize & 1 == 1;
        let a = if odd { 17.0 } else { -17.0 } + 11.0 * (hash(i) - 0.5);
        let [p, n] = trunk.at(a, mix(0.88, trunk.hem, hash(i + 3.0)));
        let aside = if i as usize & 2 != 0 { 0.7 } else { -0.7 };
        [add(p, mul(n, 0.004)), n, add(down, mul(across, aside))]
    });
}

/// The hoops of a gorget over plate.
fn gorget(scene: &mut Scene, b: &Build) {
    let drawing = |_: f64, v: f64, hit: &mut Hit| {
        let q = ((1.05 - v) % 0.045) / 0.045;
        hit.light += if q < 0.2 { -0.35 } else { 0.08 };
    };
    let mat = material(
        scene,
        b.colors.steel,
        Stuff::Metal,
        1.0,
        Some(Box::new(drawing)),
    );
    b.trunk.layer(
        scene,
        "collar",
        mat,
        [-180.0, 180.0],
        [1.07, 0.965],
        1.0,
        |_, y| 0.008 + 0.004 * step(1.05, 0.95, y),
    );
}

/// What a belt is, as it is put on.
struct Girdle {
    kind: Belt,
    mat: usize,
    metal: usize,
    /// Half its height, and how far it stands off the coat.
    half: f64,
    lift: f64,
}

fn girdle(scene: &mut Scene, b: &Build) -> Girdle {
    let (c, kind) = (&b.colors, b.clothes.belt);
    let (half, rgb, stuff) = match kind {
        Belt::Cord => (0.022, c.linen, Stuff::Cloth),
        Belt::Sash => (0.075, c.band, Stuff::Cloth),
        Belt::Leather | Belt::None => (0.042, c.leather, Stuff::Leather),
    };
    let bare = matches!(b.who.person.over, Over::None | Over::Cloak);
    let lift = if bare { 0.0 } else { 0.008 } + 0.007;
    let drawing = move |u: f64, v: f64, hit: &mut Hit| match kind {
        Belt::Cord => {
            let twist = ((u / 9.0 + v * 40.0) % 1.0 + 1.0) % 1.0;
            hit.light += if twist < 0.4 { -0.22 } else { 0.1 };
        }
        Belt::Sash => hit.light += (noise(u * 0.03, v * 60.0) - 0.5) * 0.5,
        Belt::Leather | Belt::None => {
            hit.light += (noise(u * 0.3, v * 30.0) - 0.5) * 0.14;
            if ((v - BELT).abs() - half * 0.7).abs() < 0.007 {
                hit.light += 0.16;
            }
        }
    };
    let mat = material(scene, rgb, stuff, 1.0, Some(Box::new(drawing)));
    let metal = material(scene, c.metal, Stuff::Metal, 1.6, None);
    Girdle {
        kind,
        mat,
        metal,
        half,
        lift,
    }
}

/// Over the folds of a bent belly the belt lies outside of all cloth that comes before it: how much further out.
fn folds(trunk: &Trunk, a: f64, y: f64) -> f64 {
    let [p, n] = trunk.at(a, y);
    let mut most = 0.0;
    let mut h = y + 0.24;
    while h > y - 0.13 {
        let q = sub(trunk.at(a, h)[0], p);
        let out = dot(q, n);
        if out > most && len(sub(q, mul(n, out))) < 0.014 {
            most = out;
        }
        h -= 0.03;
    }
    most.min(0.035)
}

/// The knot of a cord or a sash and its two ends.
fn knot(scene: &mut Scene, b: &Build, g: &Girdle) {
    let cord = g.kind == Belt::Cord;
    let [at, out] = b.trunk.at(24.0, BELT);
    let frame = b.k.f.pelvis;
    let middle = add(at, mul(out, g.lift + 0.004));
    scene.ball(
        "belt",
        g.mat,
        middle,
        &frame,
        [0.013, 0.013, 0.01],
        2.0,
        6.0,
        9.0,
    );
    for (q, long) in [(-0.004, 0.42), (0.015, 0.34)] {
        let (mut pts, mut outs) = (Vec::new(), Vec::new());
        for i in 0..7 {
            let i = f64::from(i);
            let y = BELT - i / 6.0 * long;
            let [p, n] = b.trunk.at(24.0 + q * 500.0 + i * 0.6, y.max(b.trunk.hem));
            pts.push(add(p, mul(n, g.lift + 0.003)));
            outs.push(n);
        }
        let width = if cord { 0.0052 } else { 0.0125 };
        scene.lock("belt", g.mat, &pts, &outs, |_| width, 1.0, 0.5);
        if cord {
            scene.ball(
                "belt",
                g.mat,
                pts[6],
                &frame,
                [0.008, 0.012, 0.008],
                2.0,
                5.0,
                7.0,
            );
        }
    }
}

fn buckle(scene: &mut Scene, b: &Build, g: &Girdle) {
    let [at, out] = b.trunk.at(0.0, BELT);
    let at = add(at, mul(out, g.lift));
    let (across, up) = (b.k.f.pelvis[0], b.up);
    let squared = |v: f64| v.abs().powf(0.45).copysign(v);
    let ring: Vec<V3> = (0..=12)
        .map(|i| {
            let (s, c) = (f64::from(i) / 12.0 * ROUND).sin_cos();
            add(
                at,
                add(
                    mul(across, squared(s) * 0.0155),
                    mul(up, squared(c) * 0.0185),
                ),
            )
        })
        .collect();
    scene.lock(
        "buckle",
        g.metal,
        &ring,
        &vec![out; ring.len()],
        |_| 0.0042,
        0.0,
        0.8,
    );
    let tongue = [
        add(at, mul(across, -0.014)),
        at,
        add(at, mul(across, 0.013)),
    ];
    scene.lock("buckle", g.metal, &tongue, &[out; 3], |_| 0.003, 0.0, 0.8);
    let (mut pts, mut outs) = (Vec::new(), Vec::new());
    for i in 0..5 {
        let i = f64::from(i);
        let [p, n] = b.trunk.at(9.0 + i * 2.2, BELT - 0.03 - i * 0.055);
        pts.push(add(p, mul(n, g.lift + 0.002)));
        outs.push(n);
    }
    scene.lock("belt", g.mat, &pts, &outs, |_| 0.0085, 0.0, 0.3);
}

/// A pouch with a flap and, for some, a small knife in its sheath.
fn pouch(scene: &mut Scene, b: &Build, g: &Girdle) {
    let c = &b.colors;
    let [at, out] = b.trunk.at(62.0, BELT - 0.12);
    let frame = mm(&b.k.f.pelvis, &ry(62.0 * RAD));
    let dark = blend(c.leather, [0x2a, 0x18, 0x10], 0.2);
    let grain = |u: f64, v: f64, hit: &mut Hit| hit.light += (noise(u * 0.05, v * 7.0) - 0.5) * 0.2;
    let leather = material(scene, dark, Stuff::Leather, 1.0, Some(Box::new(grain)));
    let p = add(at, mul(out, g.lift + 0.008));
    let up = b.up;
    scene.ball(
        "pouch",
        leather,
        p,
        &frame,
        [0.022, 0.027, 0.013],
        3.0,
        9.0,
        14.0,
    );
    let flap = add(p, add(mul(up, 0.011), mul(out, 0.002)));
    scene.ball(
        "pouch flap",
        g.mat,
        flap,
        &frame,
        [0.0235, 0.0165, 0.0142],
        3.0,
        7.0,
        14.0,
    );
    let stud = add(p, add(mul(up, -0.004), mul(out, 0.0165)));
    scene.ball(
        "pouch flap",
        g.metal,
        stud,
        &frame,
        [0.0045, 0.0045, 0.003],
        2.0,
        5.0,
        7.0,
    );
    if (b.who.person.build * 100.0) % 2.0 < 1.0 {
        sheath(scene, b, g, leather);
    }
}

fn sheath(scene: &mut Scene, b: &Build, g: &Girdle, leather: usize) {
    let [at, out] = b.trunk.at(-70.0, BELT - 0.05);
    let (across, up) = (b.k.f.pelvis[0], b.up);
    let a = add(at, mul(out, g.lift + 0.004));
    let low = add(a, add(mul(up, -0.075), mul(across, -0.008)));
    let way = move |v: f64| [mixv(a, low, v), unit(sub(low, a))];
    let make = Tube::new(7.0, 8.0, across);
    tube(scene, "sheath", leather, &way, &make, |v, _| {
        0.0088 * (1.0 - 0.45 * v) * capped(v, 0.01, 0.12)
    });
    let wood = material(scene, b.colors.wood, Stuff::Cloth, 1.0, None);
    let handle = move |v: f64| [mixv(a, add(a, mul(up, 0.036)), v), up];
    let make = Tube::new(5.0, 7.0, across);
    tube(scene, "sheath", wood, &handle, &make, |v, _| {
        0.0062 * (1.0 + 0.2 * (v * 5.0).sin())
    });
}

fn belt(scene: &mut Scene, b: &Build) {
    if b.clothes.belt == Belt::None {
        return;
    }
    let g = girdle(scene, b);
    let cord = g.kind == Belt::Cord;
    if b.who.person.over != Over::Tabard || !cord {
        let sash = g.kind == Belt::Sash;
        let (half, lift) = (g.half, g.lift);
        b.trunk.layer(
            scene,
            "belt",
            g.mat,
            [-180.0, 180.0],
            [BELT + half, BELT - half],
            1.0,
            |a, y| {
                lift + folds(&b.trunk, a, y)
                    + if sash {
                        0.005 * bump(y - BELT, half * 0.6)
                    } else {
                        0.0
                    }
            },
        );
    }
    if g.kind == Belt::Cord || g.kind == Belt::Sash {
        knot(scene, b, &g);
        return;
    }
    buckle(scene, b, &g);
    pouch(scene, b, &g);
}

pub fn trimmings(scene: &mut Scene, b: &mut Build) {
    collar(scene, b);
    if b.clothes.fur {
        fur(scene, b);
    }
    if b.clothes.coat == Coat::Plate {
        gorget(scene, b);
    }
    front_pieces(scene, b);
    belt(scene, b);
}
