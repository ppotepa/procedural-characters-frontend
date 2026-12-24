//! Beards and moustaches: shade on the cheeks, locks that grow on the jaw and hang from it, and a plait.
use super::build::Build;
use super::hair::{free, plait, taper, Hairline};
use super::lying::Fall;
use super::math::{add, app, clamp, hash, mix, mul, step, unit, RAD, V3};
use super::person::Beard;
use super::scene::Scene;
use super::skull::outside;

/// What the face shows of a beard: how far up the cheeks, and whether as stubble alone.
#[derive(Clone, Copy, Debug)]
pub struct OnFace {
    pub high: Option<Hairline>,
    pub shade: bool,
}

/// `high`: how far up the cheeks; `len`: on the cheeks and at the chin; `count`: locks; `lip`: how far the moustache
/// goes to the side and down.
#[derive(Clone, Copy)]
struct BeardStyle {
    high: Option<Hairline>,
    len: [f64; 2],
    count: f64,
    lip: Option<[f64; 2]>,
    steps: usize,
    shade: bool,
    plait: bool,
}

const NONE: BeardStyle = BeardStyle {
    high: None,
    len: [0.0; 2],
    count: 0.0,
    lip: None,
    steps: 4,
    shade: false,
    plait: false,
};

fn jaw(d: f64, a: f64, b: f64) -> f64 {
    mix(a, if d < 88.0 { b } else { -90.0 }, step(20.0, 72.0, d))
}

fn locks(high: Hairline, len: [f64; 2], count: f64, lip: [f64; 2]) -> BeardStyle {
    BeardStyle {
        high: Some(high),
        len,
        count,
        lip: Some(lip),
        ..NONE
    }
}

fn style_of(beard: Beard) -> BeardStyle {
    match beard {
        Beard::None => NONE,
        Beard::Stubble => BeardStyle {
            high: Some(|d| jaw(d, -29.0, -4.0)),
            shade: true,
            ..NONE
        },
        Beard::Moustache => BeardStyle {
            lip: Some([0.2, 0.02]),
            ..NONE
        },
        Beard::LongMoustache => BeardStyle {
            lip: Some([0.3, 0.24]),
            ..NONE
        },
        Beard::Sideburns => BeardStyle {
            high: Some(|d| if d > 60.0 && d < 98.0 { 2.0 } else { -90.0 }),
            len: [0.09, 0.09],
            count: 70.0,
            ..NONE
        },
        Beard::Goatee => locks(
            |d| if d < 17.0 { -49.0 } else { -90.0 },
            [0.1, 0.26],
            46.0,
            [0.16, 0.04],
        ),
        Beard::Trimmed => locks(|d| jaw(d, -33.0, -6.0), [0.07, 0.1], 190.0, [0.17, 0.03]),
        Beard::Full => locks(|d| jaw(d, -31.0, -2.0), [0.13, 0.34], 200.0, [0.2, 0.06]),
        Beard::Long => BeardStyle {
            steps: 8,
            ..locks(|d| jaw(d, -31.0, -2.0), [0.18, 0.95], 220.0, [0.22, 0.12])
        },
        Beard::Braided => BeardStyle {
            plait: true,
            ..locks(|d| jaw(d, -31.0, -2.0), [0.14, 0.24], 170.0, [0.24, 0.16])
        },
    }
}

pub fn on_face(beard: Beard) -> OnFace {
    let style = style_of(beard);
    OnFace {
        high: style.high,
        shade: style.shade,
    }
}

pub fn beard(scene: &mut Scene, b: &mut Build) {
    let b: &Build = b;
    let style = style_of(b.who.person.beard);
    if style.count > 0.0 {
        cheeks(scene, b, &style);
    }
    if let Some(lip) = style.lip {
        moustache(scene, b, lip);
    }
    if style.plait {
        let path = [[0.0, -0.5, 0.38], [0.0, -0.75, 0.42], [0.0, -1.1, 0.42]];
        plait(scene, b, &path, 0.075, 3.5, false);
    }
}

/// The locks on cheeks and chin.
fn cheeks(scene: &mut Scene, b: &Build, style: &BeardStyle) {
    let Some(high) = style.high else {
        return;
    };
    let thin = scene.fine < 1.0;
    let thick = if thin { 1.25 } else { 1.0 };
    let wanted = style.count * b.who.style.strands * if thin { 0.7 } else { 1.0 };
    let (h, head, skull) = (b.k.m.h, b.k.f.head, &b.skull);
    let mut made = 0.0;
    for i in 0..1400 {
        if made >= wanted {
            break;
        }
        let n = f64::from(i);
        let lon = mix(-98.0, 98.0, (n * 0.569_840_3) % 1.0);
        let lat = mix(-84.0, 6.0, (n * 0.754_877_7) % 1.0);
        let d = lon.abs();
        if lat > high(d) + (hash(n) - 0.5) * 5.0 {
            continue;
        }
        let r = skull.on(lon, lat);
        let y = r[1];
        if d < 15.0 && y > -0.375 && y < -0.28 {
            continue;
        }
        made += 1.0;
        let chin = (-((lon / 46.0).powi(2))).exp() * step(-0.24, -0.42, y);
        let long = mix(
            style.len[0] * mix(1.0, 0.55, step(55.0, 90.0, d)),
            style.len[1],
            chin,
        ) * (0.7 + 0.5 * hash(n + 2.0));
        let steps = if style.steps > 4 && chin > 0.25 {
            style.steps
        } else {
            4
        };
        let u = unit([r[0], r[1] * 0.4, r[2]]);
        let (mut pts, mut outs) = (Vec::new(), Vec::new());
        let mut p = r;
        for step_at in 0..steps {
            let k = step_at as f64;
            let t = k / (steps - 1) as f64;
            let at = if step_at > 0 {
                [
                    p[0] + 0.012 * (k * 1.5 + n).sin(),
                    p[1],
                    p[2] + 0.01 * (k * 1.7 + n).cos(),
                ]
            } else {
                p
            };
            pts.push(free(b, at));
            outs.push(app(&head, u));
            let v = unit([
                u[0] * (0.6 - t) * (1.0 - 0.6 * step(50.0, 85.0, d)) - r[0] * 1.1 * t * chin,
                -1.0 + 0.35 * (1.0 - t),
                u[2] * (0.75 - 0.75 * t),
            ]);
            p = outside(skull, add(p, mul(v, long / (steps - 1) as f64)), 1.03);
        }
        let fall = Fall {
            gap: 0.004 + 0.012 * hash(n + 5.0),
            part: 0.0,
        };
        let [way, outs] = b.lying.hang(&pts, &outs, fall);
        let wide = taper((0.03 + 0.012 * chin) * h * thick);
        scene.lock("beard", b.mats.beard, &way, &outs, wide, n + 7.0, 0.5);
    }
}

fn moustache(scene: &mut Scene, b: &Build, [sx, sy]: [f64; 2]) {
    let thick = if scene.fine < 1.0 { 1.25 } else { 1.0 };
    let (h, head, skull) = (b.k.m.h, b.k.f.head, &b.skull);
    for s in [-1.0, 1.0] {
        for i in 0..13 {
            let n = f64::from(i);
            let q = n / 12.0;
            let x0 = 0.012 + 0.07 * q;
            let y0 = -0.258 - 0.02 * q - 0.018 * hash(n);
            let (mut pts, mut outs): (Vec<V3>, Vec<V3>) = (Vec::new(), Vec::new());
            for k in 0..5 {
                let t = f64::from(k) / 4.0;
                let lon = (x0 + sx * t * (0.75 + 0.3 * hash(n + 4.0))) / 0.0072 * s;
                let y = y0 - 0.018 * t - (sy + 0.025) * t * t - 0.012 * hash(n + 9.0);
                let r = skull.on(lon, clamp(y * 2.0, -1.0, 1.0).asin() / RAD);
                let u = unit([r[0], 0.0, r[2]]);
                let g = 0.03 + 0.018 * (t * 3.0).sin();
                pts.push(free(b, [r[0] + u[0] * g, y, r[2] + u[2] * g]));
                outs.push(app(&head, u));
            }
            let id = n + 200.0 + if s > 0.0 { 50.0 } else { 0.0 };
            scene.lock(
                "beard",
                b.mats.beard,
                &pts,
                &outs,
                taper(0.026 * h * thick),
                id,
                0.5,
            );
        }
    }
}
