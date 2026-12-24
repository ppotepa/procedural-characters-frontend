//! What the clothes are made of: grain, weaves, mail, plate and everything sewn on the coat.
use super::build::{blend, Build};
use super::clothes::{Clothes, Coat, Front, Trim};
use super::math::{apart, mix, noise, step};
use super::person::{Rgb, Weave};
use super::scene::{Drawing, Hit, Scene, Stuff};
use super::trunk::hem_of;

/// A material with its weight and what is drawn on it.
pub fn material(
    scene: &mut Scene,
    color: Rgb,
    stuff: Stuff,
    weight: f32,
    drawing: Option<Drawing>,
) -> usize {
    let at = scene.material(color.map(f64::from), stuff, drawing);
    scene.materials[at].weight = weight;
    at
}

/// The unevenness of spun thread and hide.
pub fn grain(u: f64, v: f64, hit: &mut Hit) {
    hit.light +=
        (noise(u * 0.11 + 40.0, v * 7.0) - 0.5) * 0.13 + (noise(u * 1.3, v * 75.0) - 0.5) * 0.09;
}

/// A material with grain and a drawing over it.
pub fn textured(
    scene: &mut Scene,
    color: Rgb,
    stuff: Stuff,
    more: impl Fn(f64, f64, &mut Hit) + 'static,
) -> usize {
    let drawing: Drawing = Box::new(move |u, v, hit| {
        grain(u, v, hit);
        more(u, v, hit);
    });
    material(scene, color, stuff, 1.0, Some(drawing))
}

/// A material with grain alone.
pub fn grained(scene: &mut Scene, color: Rgb, stuff: Stuff, weight: f32) -> usize {
    material(scene, color, stuff, weight, Some(Box::new(grain)))
}

/// The colour a coat of this kind has: its own, the leather's or the steel's.
pub fn coat_color(b: &Build) -> Rgb {
    match b.clothes.coat {
        Coat::Cloth => b.colors.coat,
        Coat::Leather => b.colors.leather,
        Coat::Plate | Coat::Mail => b.colors.steel,
    }
}

/// The rings of mail.
pub fn rings(u: f64, v: f64, hit: &mut Hit) {
    let row = (v / 0.034).floor();
    let x = u / 7.5 + f64::from((row as i64) & 1 == 1) * 0.5;
    let a = x - x.floor() - 0.5;
    let b = v / 0.034 - row - 0.5;
    let d = (a * 1.1).hypot(b);
    hit.light += if d < 0.2 {
        -0.34
    } else if d < 0.42 {
        0.14
    } else {
        -0.12
    } - 0.1
        + (noise(u * 0.1, v * 6.0) - 0.5) * 0.16;
}

pub fn mail(scene: &mut Scene, b: &Build) -> usize {
    material(
        scene,
        b.colors.steel,
        Stuff::Leather,
        1.0,
        Some(Box::new(rings)),
    )
}

/// Plates: a breastplate with a ridge and a rolled edge, hoops below the belt, mail under the hoops.
fn plate(scene: &mut Scene, b: &Build) -> usize {
    let c = &b.colors;
    let mail = mail(scene, b);
    let edge = material(
        scene,
        blend(c.metal, c.steel, 0.35),
        Stuff::Metal,
        1.0,
        None,
    );
    let gap = material(
        scene,
        blend(c.steel, [0x0c, 0x0a, 0x18], 0.75),
        Stuff::Cloth,
        1.0,
        None,
    );
    let drawing = move |u: f64, v: f64, hit: &mut Hit| {
        let d = u.abs();
        hit.light += (noise(u * 0.03, v * 4.0) - 0.5) * 0.16;
        if noise(u * 0.4 + 3.0, v * 34.0) > 0.87 {
            hit.light -= 0.12;
        }
        if v < -0.34 {
            hit.mat = mail;
            rings(u, v, hit);
        } else if (d - 90.0).abs() < 1.6 {
            hit.mat = gap;
        } else if v < 0.16 {
            hoops(u, v, edge, hit);
        } else {
            breast(u, v, [mail, edge], hit);
        }
    };
    material(scene, c.steel, Stuff::Metal, 1.0, Some(Box::new(drawing)))
}

fn hoops(u: f64, v: f64, edge: usize, hit: &mut Hit) {
    let q = ((0.16 - v) % 0.1) / 0.1;
    hit.light += if q < 0.13 {
        -0.42
    } else if q < 0.3 {
        0.2
    } else {
        0.0
    };
    if q > 0.3 && q < 0.62 && ((u + 720.0) % 30.0) < 4.5 {
        hit.mat = edge;
    }
    if v < -0.31 {
        hit.mat = edge;
    }
}

fn breast(u: f64, v: f64, [mail, edge]: [usize; 2], hit: &mut Hit) {
    let d = u.abs();
    if d < 90.0 {
        if d < 1.6 {
            hit.light += 0.25;
        } else if d < 5.0 {
            hit.light -= 0.1;
        }
        let e = 0.9 - 0.0011 * d;
        if v > e {
            hit.mat = if v > e + 0.035 { mail } else { edge };
            if v > e + 0.035 {
                rings(u, v, hit);
            }
        }
        if (v - 0.3 - 0.0012 * d).abs() < 0.012 {
            hit.light -= 0.35;
        }
    } else {
        if d > 178.0 {
            hit.light -= 0.35;
        }
        if (v - 0.5 - 0.0012 * (180.0 - d)).abs() < 0.012 {
            hit.light -= 0.35;
        }
        if v > 0.93 {
            hit.mat = edge;
        }
    }
}

/// A pattern woven or sewn into cloth.
#[derive(Clone, Copy)]
pub struct Woven {
    weave: Weave,
    second: usize,
    dark: usize,
    patches: [usize; 2],
}

/// Where each patch lies, its width and which of the two cloths it is.
const PATCHES: [(f64, f64, f64, usize); 5] = [
    (-36.0, -0.28, 13.0, 0),
    (31.0, 0.62, 10.0, 1),
    (150.0, 0.55, 14.0, 0),
    (-122.0, -0.32, 13.0, 1),
    (64.0, -0.4, 11.0, 0),
];

impl Woven {
    pub fn new(scene: &mut Scene, b: &Build, color: Rgb) -> Self {
        let c = &b.colors;
        let mut make = |rgb| grained(scene, rgb, Stuff::Cloth, 1.1);
        let second = make(blend(color, c.trim, 0.5));
        let dark = make(blend(color, [0x1c, 0x14, 0x24], 0.35));
        let patches = [make(c.patch), make(c.cloth)];
        Self {
            weave: b.who.person.weave,
            second,
            dark,
            patches,
        }
    }

    pub fn paint(&self, u: f64, v: f64, hit: &mut Hit) {
        match self.weave {
            Weave::Stripes => {
                if (u + 720.0) % 24.0 < 7.0 {
                    hit.mat = self.second;
                }
            }
            Weave::Check => {
                let a = (u + 720.0) % 30.0 < 9.0;
                let b = (v + 20.0) % 0.17 < 0.05;
                if a && b {
                    hit.mat = self.dark;
                } else if a || b {
                    hit.mat = self.second;
                }
            }
            Weave::Patches => self.patch(u, v, hit),
            Weave::Plain => {}
        }
    }

    fn patch(&self, u: f64, v: f64, hit: &mut Hit) {
        for (l, y, s, k) in PATCHES {
            let a = apart(u, l).abs() / s;
            let b = (v - y).abs() / 0.085;
            let e = a.max(b);
            if e < 1.0 {
                hit.mat = self.patches[k];
                hit.light += 0.05;
                if e > 0.86 {
                    hit.light -= 0.18;
                } else if e > 0.68 && ((u * 1.1 + v * 160.0) as i64 & 3) == 0 {
                    hit.light += 0.22;
                }
            } else if e < 1.12 {
                hit.light -= 0.14;
            }
        }
    }
}

/// Everything sewn on a coat of cloth or leather.
#[derive(Clone, Copy)]
struct Sewing {
    clothes: Clothes,
    plain: bool,
    hem: f64,
    wide: f64,
    pattern: Option<Woven>,
    trim: usize,
    trim_dark: usize,
    linen: usize,
    skin: usize,
    metal: usize,
    lace: usize,
}

impl Sewing {
    fn paint(&self, u: f64, v: f64, hit: &mut Hit) {
        let d = u.abs();
        let across = u * 0.0017 * self.wide;
        if let Some(pattern) = self.pattern {
            pattern.paint(u, v, hit);
        }
        grain(u, v, hit);
        if self.clothes.coat == Coat::Leather {
            hit.light += (noise(u * 0.4, v * 24.0) - 0.5) * 0.16;
        }
        if self.border(u, v, across, hit) {
            return;
        }
        self.front(v, across, hit);
        if self.clothes.quilted {
            let q = ((u + 720.0) % 15.0) / 15.0;
            let b = ((v + 9.0) % 0.13) / 0.13;
            hit.light += 0.16 * (q * std::f64::consts::PI).sin()
                - 0.12
                - if !(0.1..=0.9).contains(&q) { 0.2 } else { 0.0 }
                - if b < 0.1 { 0.1 } else { 0.0 };
        }
        if self.clothes.seams && ((d - 62.0).abs() < 2.4 || (d - 118.0).abs() < 2.4) {
            hit.light -= 0.25;
        }
        if !self.clothes.seams && (d - 91.0).abs() < 1.6 {
            hit.light -= 0.1;
        }
    }

    /// The hem and the border down the front; true where the hem covers all else.
    fn border(&self, u: f64, v: f64, across: f64, hit: &mut Hit) -> bool {
        let x = across.abs();
        let low = v - self.hem;
        if self.clothes.trim != Trim::None {
            if low < 0.075 {
                hit.mat = self.trim;
                if (low - 0.037).abs() < 0.02 && ((u + 720.0) % 11.0) < 5.5 {
                    hit.mat = self.trim_dark;
                }
                return true;
            }
            if low < 0.095 {
                hit.light -= 0.2;
            }
        } else if low < 0.03 {
            hit.light -= 0.1;
        } else if low < 0.045 {
            hit.light -= 0.16;
        }
        if matches!(self.clothes.trim, Trim::All | Trim::Front) && x < 0.0125 {
            hit.mat = self.trim;
            if x < 0.0022 {
                hit.light -= 0.3;
            } else if ((v + 9.0) % 0.07) < 0.03 && x < 0.009 && x > 0.0045 {
                hit.mat = self.trim_dark;
            }
        }
        false
    }

    fn front(&self, v: f64, across: f64, hit: &mut Hit) {
        let x = across.abs();
        match self.clothes.front {
            Front::Neck => self.neck(v, across, hit),
            Front::Laces => self.laces(v, across, [0.5, 0.0], hit),
            Front::Bodice => self.laces(v, across, [0.2, 0.0165], hit),
            Front::Clasps => {
                for y in [0.86, 0.74, 0.62, 0.5, 0.38, 0.26] {
                    if (v - y).abs() < 0.017 && x < 0.026 {
                        hit.mat = self.metal;
                        hit.light = if x > 0.021 { 0.2 } else { 0.0 };
                    }
                }
            }
            Front::Fold => {
                let z = if v > 0.12 {
                    -mix(0.004, -0.05, step(0.95, 0.12, v))
                } else {
                    0.045
                };
                let q = across - z * self.wide;
                if q.abs() < 0.012 {
                    hit.mat = self.trim;
                } else if q > 0.0 && q < 0.018 {
                    hit.light -= 0.25;
                }
                if v > 0.86 && x < (v - 0.86) * 0.16 {
                    hit.mat = self.skin;
                    hit.light -= 0.1;
                }
            }
            Front::Open => {
                if x < 0.02 {
                    hit.mat = self.linen;
                    if x > 0.016 {
                        hit.light -= 0.25;
                    } else if ((v + 9.0) % 0.13) < 0.03 && x < 0.004 {
                        hit.mat = self.metal;
                    }
                }
            }
            Front::None => {}
        }
    }

    fn neck(&self, v: f64, across: f64, hit: &mut Hit) {
        let x = across.abs();
        let e = (v - 0.77) * 0.075;
        if v > 0.77 && x < e + 0.002 {
            hit.mat = self.skin;
            hit.light -= 0.05;
        } else if v > 0.74 && x < e + 0.0125 {
            hit.mat = self.trim;
        } else if v > 0.5 && v < 0.76 && x < 0.0025 {
            hit.light -= 0.2;
        }
        if self.plain {
            for y in [0.71, 0.62, 0.53] {
                if across.hypot((v - y) * 0.336) < 0.0068 {
                    hit.mat = self.metal;
                    hit.light = 0.1;
                }
            }
        }
    }

    /// Crossed laces from `low` up, over an opening: the shirt below them, or the skin.
    fn laces(&self, v: f64, across: f64, [low, open]: [f64; 2], hit: &mut Hit) {
        let x = across.abs();
        if v <= low {
            return;
        }
        let bodice = self.clothes.front == Front::Bodice;
        let e = if bodice {
            open
        } else {
            0.004 + (v - low) * 0.03
        };
        if x < e {
            hit.mat = if bodice { self.linen } else { self.skin };
            hit.light -= 0.12;
        } else if x < e + 0.005 {
            hit.light -= 0.18;
        }
        let q = ((v - low) / 0.1) % 1.0;
        let odd = ((v - low) / 0.1).floor() as i64 & 1 == 1;
        let z = if odd { 1.0 - 2.0 * q } else { 2.0 * q - 1.0 } * (e + 0.004);
        if v < 0.93 && ((across - z).abs() < 0.0036 || (across + z).abs() < 0.0036) {
            hit.mat = self.lace;
            hit.light += 0.06;
        }
    }
}

fn sewn(scene: &mut Scene, b: &Build) -> usize {
    let (c, clothes) = (&b.colors, b.clothes);
    let color = coat_color(b);
    let trim = grained(scene, c.trim, Stuff::Cloth, 1.2);
    let trim_dark = grained(
        scene,
        blend(c.trim, [0x5a, 0x30, 0x18], 0.4),
        Stuff::Cloth,
        1.2,
    );
    let linen = grained(scene, c.linen, Stuff::Cloth, 1.2);
    let skin = material(scene, c.skin, Stuff::Skin, 1.0, None);
    let metal = material(scene, c.metal, Stuff::Metal, 2.2, None);
    let lace_color = if clothes.front == Front::Bodice {
        c.leather
    } else {
        c.linen
    };
    let lace = grained(scene, lace_color, Stuff::Cloth, 1.8);
    let woven = Woven::new(scene, b, color);
    let plain = b.who.person.weave == Weave::Plain;
    let sewing = Sewing {
        clothes,
        plain,
        hem: hem_of(&clothes, &b.k),
        wide: b.k.m.w,
        pattern: (!plain && clothes.coat == Coat::Cloth).then_some(woven),
        trim,
        trim_dark,
        linen,
        skin,
        metal,
        lace,
    };
    let stuff = if clothes.coat == Coat::Leather {
        Stuff::Leather
    } else {
        Stuff::Cloth
    };
    let drawing: Drawing = Box::new(move |u, v, hit| sewing.paint(u, v, hit));
    material(scene, color, stuff, 1.0, Some(drawing))
}

/// The material of the coat.
pub fn coat(scene: &mut Scene, b: &Build) -> usize {
    match b.clothes.coat {
        Coat::Plate => plate(scene, b),
        Coat::Mail => mail(scene, b),
        Coat::Cloth | Coat::Leather => sewn(scene, b),
    }
}
