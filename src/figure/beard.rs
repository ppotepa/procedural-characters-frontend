//! Beards and moustaches: shade on the cheeks, locks that grow on the jaw and hang from it, and a plait.
use super::build::Build;
use super::clump::{clump, Shape, BUNDLE, PLAIN};
use super::hair::{free, place, plait, Hairline};
use super::lying::Fall;
use super::math::{add, app, bump, clamp, mix, mul, step, unit, RAD, V3};
use super::person::Beard;
use super::scene::{Scene, Sheet};

/// What the face shows of a beard: how far up the cheeks, and whether as stubble alone.
#[derive(Clone, Copy, Debug)]
pub struct OnFace {
    pub high: Option<Hairline>,
    pub shade: bool,
}

/// `high`: how far up the cheeks; `len`: on the cheeks and at the chin; `lip`: how far the moustache goes to the side
/// and down; `shade`: it is no longer than a shade on the skin.
#[derive(Clone, Copy)]
struct BeardStyle {
    high: Option<Hairline>,
    len: [f64; 2],
    lip: Option<[f64; 2]>,
    shade: bool,
    plait: bool,
}

const NONE: BeardStyle = BeardStyle {
    high: None,
    len: [0.0; 2],
    lip: None,
    shade: false,
    plait: false,
};

fn jaw(d: f64, a: f64, b: f64) -> f64 {
    mix(a, if d < 88.0 { b } else { -90.0 }, step(20.0, 72.0, d))
}

fn grown(high: Hairline, len: [f64; 2], lip: [f64; 2]) -> BeardStyle {
    BeardStyle {
        high: Some(high),
        len,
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
            ..NONE
        },
        Beard::Goatee => grown(
            |d| if d < 17.0 { -49.0 } else { -90.0 },
            [0.1, 0.26],
            [0.16, 0.04],
        ),
        Beard::Trimmed => grown(|d| jaw(d, -33.0, -6.0), [0.07, 0.1], [0.17, 0.03]),
        Beard::Full => grown(|d| jaw(d, -31.0, -2.0), [0.13, 0.34], [0.2, 0.06]),
        Beard::Long => grown(|d| jaw(d, -31.0, -2.0), [0.18, 0.95], [0.22, 0.12]),
        Beard::Braided => BeardStyle {
            plait: true,
            ..grown(|d| jaw(d, -31.0, -2.0), [0.14, 0.24], [0.24, 0.16])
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
    if !style.shade {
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

/// The most a beard hangs as one mass, in head heights; what is longer hangs from it in clumps.
const MASS: f64 = 0.2;

/// The beard on cheeks and chin as one mass: the skin of the jaw moved out and down by how long the hair is there.
fn cheeks(scene: &mut Scene, b: &Build, style: &BeardStyle) {
    let Some(high) = style.high else {
        return;
    };
    let (h, head, skull) = (b.k.m.h, b.k.f.head, &b.skull);
    let first = skull.ys.iter().position(|y| *y < 0.06).unwrap_or(0);
    let sheet = Sheet {
        rows_at: Some(skull.ys[first..].to_vec()),
        cols_at: Some(skull.lons.clone()),
        ..Sheet::new(0.0, 0.0)
    };
    let lat_of = |y: f64| clamp(y * 2.0, -1.0, 1.0).asin() / RAD;
    let made = scene.triangles.len();
    let mut bare = Vec::new();
    let start = scene.surf("beard", b.mats.beard, &sheet, |_, _, r, c| {
        let (lon, p) = (skull.lons[c], skull.point(first + r, c));
        let d = lon.abs();
        let edge = high(d) - lat_of(p[1]);
        let mouth = d < 15.0 && p[1] > -0.375 && p[1] < -0.28;
        bare.push(edge <= 0.0 || mouth);
        if edge <= 0.0 || mouth {
            // inside the head: the rim of the beard goes into the skin
            return free(b, mul(p, 0.96));
        }
        let chin = bump(lon, 46.0) * step(-0.24, -0.42, p[1]);
        let long = mix(
            style.len[0] * mix(1.0, 0.55, step(55.0, 90.0, d)),
            style.len[1].min(MASS),
            chin,
        ) * step(0.0, 8.0, edge);
        // on the cheeks it stands off the skin, toward the chin it hangs
        let hang = long * (0.25 + 0.6 * chin) * step(-0.3, -0.5, p[1]);
        let out = unit([p[0], p[1] * 0.4, p[2]]);
        let off = add(
            mul(out, 0.012 + 0.4 * (long - hang)),
            [0.0, -hang, 0.25 * hang],
        );
        // what hangs low lies on the clothes
        place(b, add(p, off))
    });
    // a beard is only where it grows: what lies wholly inside the head is none
    let grown: Vec<_> = scene
        .triangles
        .drain(made..)
        .filter(|t| t.of.iter().any(|&i| !bare[i as usize - start]))
        .collect();
    scene.triangles.extend(grown);
    let nc = skull.lons.len();
    for r in 0..skull.ys.len() - first {
        for c in 0..nc {
            let y = skull.ys[first + r];
            let on = [
                skull.lons[c] * RAD * 0.3 / BUNDLE,
                PLAIN + clamp((-0.1 - y) / 0.4, 0.0, 1.0),
            ];
            scene.vertices[start + r * nc + c].on = on.map(|x| x as f32);
        }
    }
    if style.len[1] <= MASS {
        return;
    }
    // a long beard: clumps from the chin down to the chest
    for j in -2..=2 {
        let n = f64::from(j);
        if high(n.abs() * 13.0) < -60.0 {
            continue;
        }
        let root = skull.on(n * 13.0, -60.0);
        let long = (style.len[1] - 0.12) * (1.0 - 0.14 * n.abs());
        let pts: Vec<V3> = (0..7)
            .map(|k| {
                let t = f64::from(k) / 6.0;
                free(
                    b,
                    [
                        root[0] * (1.0 - 0.45 * t),
                        root[1] - 0.12 - long * t,
                        root[2] + 0.05 - 0.04 * t,
                    ],
                )
            })
            .collect();
        let out = app(&head, unit([root[0] * 0.6, -0.1, 1.0]));
        let fall = Fall {
            gap: 0.014 + 0.004 * n.abs(),
            part: 0.0,
        };
        let [way, outs] = b.lying.hang(&pts, &vec![out; pts.len()], fall);
        let shape = Shape {
            wide: (0.075 - 0.008 * n.abs()) * h,
            head: h,
            thick: 0.6,
            blunt: 0.05,
            merged: 0.35,
            id: 500.0 + n,
            kind: PLAIN,
        };
        clump(scene, "beard", b.mats.beard, &way, &outs, shape);
    }
}

/// A moustache: one clump to each side from under the nose.
fn moustache(scene: &mut Scene, b: &Build, [sx, sy]: [f64; 2]) {
    let (h, head, skull) = (b.k.m.h, b.k.f.head, &b.skull);
    for s in [-1.0, 1.0] {
        let (mut pts, mut outs): (Vec<V3>, Vec<V3>) = (Vec::new(), Vec::new());
        for k in 0..6 {
            let t = f64::from(k) / 5.0;
            let lon = (0.015 + sx * t) / 0.0072 * s;
            let y = -0.268 - 0.02 * t - (sy + 0.025) * t * t;
            let r = skull.on(lon, clamp(y * 2.0, -1.0, 1.0).asin() / RAD);
            let u = unit([r[0], 0.0, r[2]]);
            let g = 0.012 + 0.014 * (t * 3.0).sin();
            pts.push(free(b, [r[0] + u[0] * g, y, r[2] + u[2] * g]));
            outs.push(app(&head, u));
        }
        let shape = Shape {
            wide: 0.036 * h,
            head: h,
            thick: 0.75,
            blunt: 0.0,
            merged: 0.3,
            id: 300.0 + s,
            kind: PLAIN,
        };
        clump(scene, "beard", b.mats.beard, &pts, &outs, shape);
    }
}
