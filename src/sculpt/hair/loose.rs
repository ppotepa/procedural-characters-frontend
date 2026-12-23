//! Hair that hangs or coils free: curls, sweeps, the strands round the back and the smooth falls.
use super::super::mesh::{mix, smooth, Mesh};
use super::scalp::Scalp;
use super::{strand, Lock};
use crate::character::{Cut, Gender};
use crate::material_ids as material;
use std::f64::consts::{PI, TAU};

/// Spirals in the tangent plane of the skull; the distal arc folds inward again to keep a soft scalloped
/// outline instead of spikes.
pub(super) fn add_curls(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let count = 78 + (rand() * 16.0).floor() as u32;
    for i in 0..count {
        let a = f64::from(i) * 2.39996323 + rand() * 0.3;
        let centre = 0.23 + 0.69 * ((f64::from(i) + 0.5) / f64::from(count)).sqrt();
        let radius = 9.0 + rand() * 11.0;
        let turns = (0.68 + rand() * 0.61) * TAU;
        let phase = rand() * TAU;
        let way = if rand() < 0.25 { -1.0 } else { 1.0 };
        let size = 5.8 + rand() * 6.1;
        let thickness = 8.0 + rand() * 12.0;
        let lock = Lock {
            width: size,
            depth: size * 0.86,
            weight: 0.11,
            phase,
            rows: 21,
            cols: 10,
        };
        strand(mesh, lock, |t| {
            let angle = phase + t * turns * way;
            let az = a + angle.cos() * radius / (45.0 + 90.0 * centre);
            let v = centre + angle.sin() * radius / (2.0 * centre * (scalp.edge(az) - 95.0));
            let growth = smooth(t * 3.4);
            let h = thickness * (PI * t).sin() * growth;
            scalp.shell(az, v.clamp(0.09, 1.0), growth, h)
        });
    }
}

/// Broad sweeps; the lighter side of the part has a different length.
pub(super) fn add_sweeps(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let crop = scalp.cut == Cut::Crop;
    let pixie = scalp.cut == Cut::Pixie;
    let phase = scalp.phase;
    for s in [-1.0, 1.0] {
        let across = s == -scalp.sign;
        let n = if across { 19 } else { 12 };
        for j in 0..n {
            let d = (f64::from(j) + 0.75 * rand()) / f64::from(n);
            let root = scalp.part + 0.035 * s + 0.09 * (phase + 2.0 * d).sin();
            let sweep = if crop {
                0.55
            } else if pixie {
                1.25
            } else if across {
                1.92
            } else {
                1.13
            } * (0.65 + 0.53 * rand());
            let from = 0.21 + 0.57 * d;
            let to = 0.58 + 0.39 * d + 0.07 * rand();
            let height = if crop {
                9.0
            } else if pixie {
                15.0
            } else {
                19.0
            } * (0.56 + 0.66 * rand());
            let width = 7.0 + rand() * 11.0;
            let bend = rand() * TAU;
            let lock = Lock {
                width,
                depth: width * 0.54,
                weight: if crop { 0.11 } else { 0.18 },
                phase: bend,
                rows: 19,
                cols: 10,
            };
            strand(mesh, lock, |t| {
                let a = root + s * sweep * t + 0.045 * (bend + 7.0 * t).sin();
                let f = (PI * t).sin();
                let stray = if pixie {
                    0.13 * d
                } else if crop {
                    0.06
                } else {
                    -0.04
                };
                let v = mix(from, to, t) + f * stray + 0.024 * (bend + 5.0 * t).sin();
                scalp.shell(a, v.min(1.0), smooth(t * 4.0), f * height)
            });
        }
    }
}

/// Overlapping bundles around the occiput. A common wave field connects neighbouring locks, while each
/// layer has its own hemline.
pub(super) fn add_hanging(
    mesh: &mut Mesh,
    scalp: &Scalp,
    gender: Gender,
    rand: &mut impl FnMut() -> f64,
) {
    let bob = scalp.cut == Cut::Bob;
    let waves = scalp.cut == Cut::Waves;
    let (hat, clear, phase) = (scalp.hat.is_some(), scalp.clear, scalp.phase);
    let bottom = if bob {
        458.0
    } else if waves {
        if gender == Gender::Male {
            384.0
        } else {
            484.0
        }
    } else {
        532.0
    } + rand() * 36.0
        - 18.0;
    let slope = rand() * 44.0 - 22.0;
    let width = rand() * 12.0 + 9.0;
    let fringe = 1.04 + rand() * 0.16;
    let count = 51;
    for i in 0..count {
        let fraction = (f64::from(i) + 0.65 * rand()) / f64::from(count);
        let a = mix(fringe, TAU - fringe, fraction);
        let side = a.sin();
        let depth = if i % 3 == 0 { 1.0 } else { 0.45 * rand() };
        let around = rand() * 0.15 - 0.075;
        let sway = rand() * 0.6 + phase;
        let start_y = if hat {
            scalp.start + 4.0
        } else {
            149.0 + rand() * 65.0
        };
        let fall = bottom + slope * side + rand() * if bob { 22.0 } else { 47.0 }
            - 17.0
            - if bob { 23.0 } else { 38.0 } * depth
            + (a * 4.0 + phase).cos() * if bob { 11.0 } else { 18.0 };
        // Shorten the side layers above the shoulder; keep extra length behind the collar.
        let end_y = fall.min(528.0 + 39.0 * smooth(-a.cos()) + 0.23 * (fall - bottom));
        let thickness = rand() * 7.0 + 10.0;
        let reach = if i % 3 == 0 { 0.73 } else { 0.97 } * if bob { 0.66 } else { 1.0 };
        let root = scalp.root(a, start_y);
        let radius = scalp.head.profile(268.0).width;
        let lock = Lock {
            width: thickness,
            depth: thickness * 0.86,
            weight: reach,
            phase: sway,
            rows: 24,
            cols: 10,
        };
        strand(mesh, lock, |t| {
            if t == 0.0 {
                return root;
            }
            let y = mix(start_y, end_y, t);
            let turn = a
                + around * t
                + 0.066 * (phase + a * 4.0 + 5.0 * t).sin() * smooth((t - 0.52) / 0.48);
            let sn = turn.sin();
            let cs = turn.cos();
            let arc = (t * PI).sin();
            let wave = if waves {
                14.0 * (10.0 * t + sway + a * 3.0).sin()
            } else {
                5.0 * (6.0 * t + sway + 4.0 * a).sin()
            };
            let curl = if bob {
                -18.0
            } else {
                14.0 * (phase + a * 6.0 + around * 15.0).sin()
            } * smooth((t - 0.7) / 0.3);
            // A bob hugs the head more than hair that falls further.
            let spread = if bob {
                0.35
            } else if waves {
                0.93
            } else {
                1.0
            };
            let outward = spread * (width + 20.0 * depth + 10.0 * arc) + wave + curl;
            let x = 200.0 + sn * (radius + outward);
            let z = -10.0
                + cs * (153.0 + outward * 0.9)
                + if waves { 10.0 } else { 4.0 } * (7.0 * t + sway).sin()
                - 13.0 * t;
            let h = if hat {
                smooth((y - clear) / 40.0)
            } else {
                smooth(t / 0.36)
            };
            if h >= 1.0 {
                return [x, y, z];
            }
            let [sx, _, sz] = scalp.root(turn, y);
            [mix(sx, x, h), y, mix(sz, z, h)]
        });
    }
    // Looser temple wisps near the ears taper in front of the side mass.
    for side in [-1.0, 1.0] {
        for _ in 0..6 {
            let a = side * (0.98 + rand() * 0.23);
            let y0 = if hat {
                clear + 3.0
            } else {
                181.0 + rand() * 34.0
            };
            let root = scalp.root(a, y0);
            let wave = rand() * TAU;
            let end_y = bottom - (26.0 + rand() * 65.0);
            let tip = rand() * 23.0;
            let lock = Lock {
                width: 3.0 + rand() * 4.0,
                depth: 3.0,
                weight: 0.83,
                phase: wave,
                rows: 17,
                cols: 7,
            };
            strand(mesh, lock, |t| {
                let arc = (t * PI).sin();
                [
                    root[0] + side * (33.0 * arc + tip * t + 6.0 * (t * 7.0 + wave).sin() * arc),
                    mix(y0, end_y, t),
                    root[2] + 9.0 * arc + 10.0 * (wave + t * 5.0).sin() * t,
                ]
            });
        }
    }
}

/// How a smooth fall of hair lies.
pub(super) struct Fall {
    /// Half the angle left open before the face.
    pub open: f64,
    pub bottom: f64,
    /// How far out of the skull it hangs, and how much further at the ends.
    pub out: f64,
    pub flare: f64,
}

/// One smooth surface from the sides of the head down, grooved like combed hair.
pub(super) fn add_fall(mesh: &mut Mesh, scalp: &Scalp, fall: Fall) {
    let start = if scalp.hat.is_some() {
        scalp.clear
    } else {
        150.0
    };
    let radius = scalp.head.profile(268.0).width;
    mesh.grid_flex(material::HAIR, 96, 40, |u, v| {
        let turn = mix(fall.open, TAU - fall.open, u);
        let (sn, cs) = turn.sin_cos();
        let y = mix(start, fall.bottom + 14.0 * (turn * 17.0).sin(), v);
        let outward = fall.out + fall.flare * v * v + 4.0 * (turn * 34.0 + v * 2.0).sin();
        let x = 200.0 + sn * (radius + outward);
        let z = -10.0 + cs * (153.0 + outward * 0.9) - 13.0 * v;
        let h = smooth(v / 0.36);
        let [sx, _, sz] = scalp.root(turn, y.min(380.0));
        [
            mix(sx, x, h),
            y,
            mix(sz, z, h),
            0.45 * smooth((v - 0.4) / 0.6),
        ]
    });
}

/// What of long hair hangs behind the neck and shows on both sides of it.
pub(super) fn add_back(mesh: &mut Mesh, width: f64, bottom: f64) {
    mesh.grid(material::HAIR, 48, 24, |u, v| {
        let t = 2.0 * u - 1.0;
        let x = t * (width * (0.82 + 0.18 * v) + 4.0 * (t * 23.0).sin());
        let y = mix(280.0, bottom + 12.0 * (t * 19.0).sin(), v);
        [200.0 + x, y, -75.0 - 30.0 * (1.0 - t * t)]
    });
}

/// Corkscrew curls down both sides to the shoulders.
pub(super) fn add_ringlets(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let start = if scalp.hat.is_some() {
        scalp.clear
    } else {
        170.0
    };
    for i in 0..22 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let turn = side * (0.95 + 1.35 * f64::from(i / 2) / 10.0 + rand() * 0.1);
        let bottom = 500.0 + rand() * 55.0;
        let phase = rand() * TAU;
        let out = 22.0 + rand() * 24.0;
        let root = scalp.root(turn, start);
        let radius = scalp.head.profile(268.0).width;
        let lock = Lock {
            width: 14.0,
            depth: 13.0,
            weight: 0.25,
            phase,
            rows: 30,
            cols: 7,
        };
        strand(mesh, lock, |t| {
            let spin = phase + t * 28.0 * side;
            let h = smooth(t / 0.3);
            let x = 200.0 + turn.sin() * (radius + out) + 14.0 * spin.cos() * h;
            let z = -10.0 + turn.cos() * (153.0 + out) + 14.0 * spin.sin() * h;
            [
                mix(root[0], x, h),
                mix(start, bottom, t),
                mix(root[2], z, h),
            ]
        });
    }
}
