//! Beards and moustaches: shade on the cheeks, locks that grow on the jaw and hang from it, and a plait.
use super::build::Build;
use super::clump::{clump, Shape, BUNDLE, PLAIN};
use super::hair::{free, place, plait};
use super::hairdo::Whiskers;
use super::lying::Fall;
use super::math::{add, app, bump, clamp, mix, mul, step, unit, RAD, V3};
use super::scene::{Scene, Sheet};

/// What the face shows of a beard: where it grows on the cheeks, and whether as a shade of stubble alone.
#[derive(Clone, Copy, Debug)]
pub struct OnFace {
    whiskers: Whiskers,
}
impl OnFace {
    /// How high it grows at a longitude away from the front, in degrees, if any of it grows.
    pub fn high(&self, d: f64) -> Option<f64> {
        let w = &self.whiskers;
        (w.grown() || w.shade > 0.0).then(|| high(w, d))
    }

    /// Whether it is no longer than a shade on the skin.
    pub fn shade(&self) -> bool {
        !self.whiskers.grown()
    }
}

pub fn on_face(whiskers: Whiskers) -> OnFace {
    OnFace { whiskers }
}

fn jaw(d: f64, a: f64, b: f64) -> f64 {
    mix(a, if d < 88.0 { b } else { -90.0 }, step(20.0, 72.0, d))
}

/// How high a beard grows at a longitude away from the front, in degrees; -90 where it does not.
fn high(w: &Whiskers, d: f64) -> f64 {
    let mut at = -90.0_f64;
    if w.cheeks > 0.0 || w.jaw > 0.0 || w.shade > 0.0 {
        at = at.max(jaw(d, -31.0, w.high));
    }
    if w.burns > 0.0 && d > 60.0 && d < 98.0 {
        at = at.max(2.0);
    }
    if w.chin > 0.0 && d < 17.0 {
        at = at.max(-49.0);
    }
    at
}

pub fn beard(scene: &mut Scene, b: &mut Build) {
    let b: &Build = b;
    let w = b.who.person.whiskers;
    if w.grown() {
        cheeks(scene, b, &w);
    }
    if w.lip > 0.0 {
        moustache(scene, b, [w.wide, w.droop]);
    }
    if w.plaits > 0 {
        let path = [[0.0, -0.5, 0.38], [0.0, -0.75, 0.42], [0.0, -1.1, 0.42]];
        plait(scene, b, &path, 0.075, 3.5, false);
    }
}

/// The most a beard hangs as one mass, in head heights; what is longer hangs from it in clumps.
const MASS: f64 = 0.2;

/// The beard on cheeks and chin as one mass: the skin of the jaw moved out and down by how long the hair is there.
fn cheeks(scene: &mut Scene, b: &Build, w: &Whiskers) {
    // as long at the side as the longest of what grows there
    let side = w.cheeks.max(w.jaw).max(w.burns);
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
        let edge = high(w, d) - lat_of(p[1]);
        let mouth = d < 15.0 && p[1] > -0.375 && p[1] < -0.28;
        bare.push(edge <= 0.0 || mouth);
        if edge <= 0.0 || mouth {
            // inside the head: the rim of the beard goes into the skin
            return free(b, mul(p, 0.96));
        }
        let chin = bump(lon, 46.0) * step(-0.24, -0.42, p[1]);
        let long = mix(
            side * mix(1.0, 0.55, step(55.0, 90.0, d)),
            w.chin.min(MASS),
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
    if w.chin <= MASS {
        return;
    }
    // a long beard: clumps from the chin down to the chest
    for j in -2..=2 {
        let n = f64::from(j);
        if high(w, n.abs() * 13.0) < -60.0 {
            continue;
        }
        let root = skull.on(n * 13.0, -60.0);
        let long = (w.chin - 0.12) * (1.0 - 0.14 * n.abs());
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
