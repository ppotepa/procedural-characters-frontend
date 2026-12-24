//! What is worn on the head: what each hat is, and the caps, brims and ribbons it is made of. Helmets are in
//! `helms`. A bandage goes over the hair.
use super::build::{blend, Build};
use super::cloth::ridge;
use super::coat::{grain, grained};
use super::hair::{line, place, Hairline};
use super::headcloth::{coif, hood, kerchief};
use super::math::{app, mix, noise, step, unit, Curve, RAD, V3};
use super::person::{Colors, Hat, Rgb};
use super::scene::{Hit, Scene, Sheet, Stuff};
use super::{helms, plume::plume};
use std::f64::consts::TAU;

pub use super::headcloth::bandage;

/// The whole head is inside this hat: no face and no beard are seen.
pub fn full(hat: Hat) -> bool {
    matches!(hat, Hat::GreatHelm | Hat::Bascinet)
}

/// What a hat is like.
struct HatStyle {
    color: Option<fn(&Colors) -> Rgb>,
    /// The hairline it leaves free.
    low: Option<Hairline>,
    /// How low a cloth goes on from it over neck and shoulders, in trunk lengths above the hips.
    wrap: Option<f64>,
}

fn style_of(hat: Hat) -> HatStyle {
    let plain = HatStyle {
        color: None,
        low: None,
        wrap: None,
    };
    let of = |color: fn(&Colors) -> Rgb| HatStyle {
        color: Some(color),
        ..plain
    };
    match hat {
        Hat::None => plain,
        Hat::Coif => HatStyle {
            low: Some(|d| line(d, 35.0, -14.0, -34.0)),
            ..of(|c| c.linen)
        },
        Hat::Kerchief => HatStyle {
            low: Some(|d| line(d, 38.0, 8.0, -20.0)),
            ..of(|c| c.cloth)
        },
        Hat::Headscarf => HatStyle {
            low: Some(|d| mix(43.0, -60.0, step(44.0, 64.0, d))),
            wrap: Some(0.8),
            ..of(|c| c.cloth)
        },
        Hat::Hood => HatStyle {
            low: Some(|d| mix(47.0, -60.0, step(42.0, 62.0, d))),
            wrap: Some(0.68),
            ..of(|c| c.wool)
        },
        Hat::FeltCap => of(|c| c.felt),
        Hat::Beret => of(|c| c.cloth),
        Hat::Brimmed => of(|c| c.felt),
        Hat::Straw => of(|c| c.straw),
        Hat::Helmet => HatStyle {
            low: Some(|d| line(d, 29.0, 0.0, -20.0)),
            ..of(|c| c.steel)
        },
        Hat::KettleHat => of(|c| c.steel),
        Hat::MailCoif => HatStyle {
            low: Some(|d| mix(40.0, -60.0, step(40.0, 60.0, d))),
            wrap: Some(0.74),
            ..of(|c| c.steel)
        },
        Hat::GreatHelm => of(|c| c.steel),
        Hat::Bascinet => HatStyle {
            low: Some(|d| mix(32.0, -60.0, step(38.0, 54.0, d))),
            wrap: Some(0.8),
            ..of(|c| c.steel)
        },
    }
}

/// A cloth goes on from this hat round the neck.
pub fn wraps(hat: Hat) -> bool {
    style_of(hat).wrap.is_some()
}
/// Something of its own colour sits on the head.
pub fn colored(hat: Hat) -> bool {
    style_of(hat).color.is_some()
}
/// The latitude a bandage is wound between, at a longitude in radians.
pub fn held(l: f64) -> [f64; 2] {
    [37.0 + 3.0 * (l * 2.0).sin(), 16.0 + 3.0 * (l * 2.0).sin()]
}

/// What a hat leaves of the hair.
#[derive(Clone, Copy, Debug, Default)]
pub struct Covered {
    /// Up to which latitude the hair stays free.
    pub cover: Option<Hairline>,
    /// Only the hair over the brow is seen.
    pub hidden: bool,
}

/// The materials every hat may use.
#[derive(Clone, Copy)]
pub(super) struct Cloths {
    pub color: Rgb,
    pub felt: usize,
    pub dark: usize,
    pub band: usize,
}

fn cloths(scene: &mut Scene, b: &Build, color: Rgb) -> Cloths {
    let felt = scene.material(
        color.map(f64::from),
        Stuff::Cloth,
        Some(Box::new(|u, v, hit| {
            grain(u, v, hit);
            hit.light += (noise(u * 0.04, v * 5.0) - 0.5) * 0.16;
        })),
    );
    let dark = grained(
        scene,
        blend(color, [0x24, 0x1a, 0x2c], 0.32),
        Stuff::Cloth,
        1.0,
    );
    let band = scene.material(
        b.colors.ribbon.map(f64::from),
        Stuff::Cloth,
        Some(Box::new(|u, v, hit| {
            grain(u, v, hit);
            if !(0.2..=0.8).contains(&v) {
                hit.light -= 0.1;
            }
        })),
    );
    Cloths {
        color,
        felt,
        dark,
        band,
    }
}

/// A material of its own drawing.
pub(super) fn drawn(
    scene: &mut Scene,
    color: Rgb,
    stuff: Stuff,
    drawing: impl Fn(f64, f64, &mut Hit) + 'static,
) -> usize {
    scene.material(color.map(f64::from), stuff, Some(Box::new(drawing)))
}

/// A material with nothing drawn on it, with its weight among others at one point.
pub(super) fn bare(scene: &mut Scene, color: Rgb, stuff: Stuff, weight: f32) -> usize {
    let at = scene.material(color.map(f64::from), stuff, None);
    scene.materials[at].weight = weight;
    at
}

/// A cap that follows the skull down to `low`; `grow` says how far off it lies at (longitude from the front,
/// latitude, longitude, share along).
pub(super) fn cap(
    scene: &mut Scene,
    b: &Build,
    (mat, part): (usize, &str),
    (rows, cols): (f64, f64),
    low: impl Fn(f64) -> f64,
    grow: impl Fn(f64, f64, f64, f64) -> f64,
) {
    scene.surf(part, mat, &Sheet::new(rows, cols), |v, a, _, _| {
        let l = a / RAD;
        let d = l.abs();
        let lat = mix(90.0, low(d), v);
        let p = b.skull.on(l, lat);
        let g = grow(d, lat, l, v);
        b.at(p[0] * g, p[1] * g, p[2] * g)
    });
}

/// A body of turning: rows of radius, height and how far forward, from the top down.
pub(super) fn turned<const K: usize>(
    scene: &mut Scene,
    b: &Build,
    (mat, part): (usize, &str),
    rows: [[f64; 3]; K],
    (nr, nc): (f64, f64),
) {
    let table = Curve::<4, K>(std::array::from_fn(|i| {
        let [r, y, z] = rows[i];
        [-(i as f64) / (K - 1) as f64, r, y, z]
    }));
    scene.surf(part, mat, &Sheet::new(nr, nc), |v, a, _, _| {
        let [r, y, z] = table.at::<3>(-v);
        b.at(a.sin() * r, y, -0.032 + z + a.cos() * r * 1.07)
    });
}

/// A band of cloth or leather through places on the head.
pub(super) fn ribbon(
    scene: &mut Scene,
    b: &Build,
    (mat, part): (usize, &str),
    pts: &[V3],
    wide: f64,
    flat: f64,
) {
    let (head, h) = (b.k.f.head, b.k.m.h);
    let placed: Vec<V3> = pts.iter().map(|p| place(b, *p)).collect();
    let outs: Vec<V3> = pts
        .iter()
        .map(|p| app(&head, unit([p[0], p[1] * 0.3, p[2]])))
        .collect();
    scene.lock(part, mat, &placed, &outs, |_| wide * h, 0.0, flat);
}

/// A button or a knot of a hat, a rounded body in head heights.
pub(super) fn button(
    scene: &mut Scene,
    b: &Build,
    mat: usize,
    at: V3,
    [x, y, z]: V3,
    power: f64,
    (rows, cols): (f64, f64),
) {
    let h = b.k.m.h;
    let middle = b.at(at[0], at[1], at[2]);
    let size = [h * x, h * y, h * z];
    scene.ball("hat", mat, middle, &b.k.f.head, size, power, rows, cols);
}

pub fn hat(scene: &mut Scene, b: &mut Build) -> Covered {
    let hat = b.who.person.hat;
    let style = style_of(hat);
    let Some(color) = style.color else {
        return Covered::default();
    };
    let c = cloths(scene, b, color(&b.colors));
    let low = style.low.unwrap_or(|_| 0.0);
    let free = Covered {
        cover: Some(low),
        hidden: false,
    };
    let under = Covered {
        cover: Some(low),
        hidden: true,
    };
    let covered = |cover: Hairline| Covered {
        cover: Some(cover),
        hidden: false,
    };
    match hat {
        Hat::Coif => {
            coif(scene, b, &c, low);
            free
        }
        Hat::Kerchief => {
            kerchief(scene, b, &c, low, None);
            free
        }
        Hat::Headscarf => {
            kerchief(scene, b, &c, low, style.wrap);
            under
        }
        Hat::Hood => {
            hood(scene, b, &c, low, style.wrap);
            under
        }
        Hat::Helmet => {
            helms::helmet(scene, b, &c, low);
            free
        }
        Hat::Beret => {
            beret(scene, b, &c);
            covered(|_| 22.0)
        }
        Hat::FeltCap => {
            felt_cap(scene, b, &c);
            covered(|_| 20.0)
        }
        Hat::KettleHat => {
            helms::kettle_hat(scene, b);
            covered(|_| 17.0)
        }
        Hat::MailCoif => {
            helms::mail_coif(scene, b, low, style.wrap);
            under
        }
        Hat::Bascinet => {
            helms::bascinet(scene, b, low, style.wrap);
            Covered {
                cover: Some(|_| -90.0),
                hidden: true,
            }
        }
        Hat::GreatHelm => {
            helms::great_helm(scene, b);
            Covered {
                cover: Some(|_| -90.0),
                hidden: true,
            }
        }
        Hat::Brimmed | Hat::Straw => {
            brimmed(scene, b, &c, hat == Hat::Straw);
            covered(|_| 17.0)
        }
        Hat::None => Covered::default(),
    }
}

fn beret(scene: &mut Scene, b: &Build, c: &Cloths) {
    let folds = b.who.style.folds;
    let top = drawn(scene, c.color, Stuff::Cloth, move |u, v, hit| {
        grain(u, v, hit);
        hit.light += (ridge(noise(u * 0.035, v * 3.0 + 2.0)) - 0.4) * 0.24 * folds;
    });
    let rows = [
        [0.02, 0.6, -0.04],
        [0.3, 0.6, -0.05],
        [0.53, 0.5, -0.06],
        [0.585, 0.38, -0.06],
        [0.52, 0.29, -0.04],
        [0.445, 0.255, 0.0],
    ];
    turned(scene, b, (top, "hat"), rows, (20.0, 34.0));
    let band = [[0.45, 0.28, 0.0], [0.462, 0.24, 0.0], [0.45, 0.2, 0.0]];
    turned(scene, b, (c.dark, "hat band"), band, (4.0, 30.0));
    button(
        scene,
        b,
        c.dark,
        [0.0, 0.61, -0.07],
        [0.02, 0.035, 0.02],
        2.0,
        (5.0, 7.0),
    );
}

fn felt_cap(scene: &mut Scene, b: &Build, c: &Cloths) {
    let rows = [
        [0.015, 0.74, -0.13],
        [0.1, 0.725, -0.12],
        [0.24, 0.6, -0.07],
        [0.375, 0.42, -0.02],
        [0.45, 0.26, 0.0],
        [0.452, 0.2, 0.0],
    ];
    turned(scene, b, (c.felt, "hat"), rows, (20.0, 32.0));
    scene.surf("hat roll", c.dark, &Sheet::new(7.0, 34.0), |v, a, _, _| {
        let e = v * TAU;
        let r = 0.468 + 0.034 * e.cos();
        b.at(
            a.sin() * r,
            0.215 + 0.055 * e.sin() + 0.012 * (a * 3.0).sin(),
            -0.032 + a.cos() * r * 1.07,
        )
    });
    plume(scene, b, 0.47, 0.24);
}

/// A crown with a dent, a ribbon and a brim that is not quite flat.
fn brimmed(scene: &mut Scene, b: &Build, c: &Cloths, straw: bool) {
    let (top, wide) = if straw {
        let plaited = drawn(scene, c.color, Stuff::Cloth, |u, v, hit| {
            let r = v * 13.0;
            let i = r.floor();
            let a = (u / 7.0 + i * 0.37 + 90.0) % 1.0;
            hit.light += if r - i < 0.22 { -0.3 } else { 0.04 }
                + if a < 0.18 { -0.1 } else { 0.05 }
                + (noise(u * 0.2, v * 30.0) - 0.5) * 0.12;
        });
        (plaited, 0.86)
    } else {
        (c.felt, 0.76)
    };
    let rows = if straw {
        [
            [0.02, 0.6, -0.02],
            [0.22, 0.6, -0.02],
            [0.37, 0.54, -0.01],
            [0.43, 0.38, 0.0],
            [0.45, 0.18, 0.0],
            [0.45, 0.18, 0.0],
        ]
    } else {
        [
            [0.02, 0.63, -0.03],
            [0.16, 0.655, -0.03],
            [0.3, 0.66, -0.02],
            [0.385, 0.58, -0.01],
            [0.42, 0.4, 0.0],
            [0.452, 0.18, 0.0],
        ]
    };
    if straw {
        let five: [[f64; 3]; 5] = std::array::from_fn(|i| rows[i]);
        turned(scene, b, (top, "hat"), five, (20.0, 32.0));
    } else {
        turned(scene, b, (top, "hat"), rows, (20.0, 32.0));
    }
    brim(scene, b, top, 0.012, wide, straw);
    let shade = if straw { 0.25 } else { 0.4 };
    let under = grained(
        scene,
        blend(c.color, [0x24, 0x1a, 0x2c], shade),
        Stuff::Cloth,
        1.0,
    );
    brim(scene, b, under, -0.008, wide, straw);
    let band = [[0.462, 0.295, 0.0], [0.468, 0.25, 0.0], [0.466, 0.2, 0.0]];
    turned(scene, b, (c.band, "hat band"), band, (4.0, 32.0));
    if !straw {
        plume(scene, b, 0.46, 0.25);
        return;
    }
    for s in [0.0, 1.0] {
        let pts = [
            [0.02, 0.24, -0.53],
            [0.05 + s * 0.06, 0.17, -0.66],
            [0.06 + s * 0.1, 0.05, -0.78 + s * 0.05],
        ];
        ribbon(scene, b, (c.band, "hat"), &pts, 0.045, 0.3);
    }
}

fn brim(scene: &mut Scene, b: &Build, mat: usize, lift: f64, wide: f64, straw: bool) {
    scene.surf("hat brim", mat, &Sheet::new(9.0, 40.0), |v, a, _, _| {
        let r = mix(0.44, wide, v);
        let wave = if straw { 0.03 } else { 0.055 }
            * v
            * v
            * ((a * 2.0 + 1.0).sin() + 0.5 * (a * 3.0 + 0.6).sin())
            + if straw { -0.05 } else { 0.03 } * v * v;
        b.at(
            a.sin() * r,
            0.185 + wave + lift,
            -0.032 + a.cos() * r * 1.05,
        )
    });
}
