//! Hair that is tied: brushed back, knotted, plaited or in a tail.
use super::super::mesh::{bump, cross, direction, mix, smooth, Mesh};
use super::plait::{plait, ON_HAIR, TWO_TONE};
use super::scalp::Scalp;
use super::{strand, Lock};
use crate::material_ids as material;
use std::f64::consts::{PI, TAU};

/// Brushed bands run upward from the hairline to the gathering point.
pub(super) fn add_bands(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    for i in 0..29 {
        let a = TAU * ((f64::from(i) + rand() * 0.4) / 29.0 - 0.5);
        let turn = a.signum() * (0.34 + rand() * 0.42);
        let lock = Lock {
            width: 6.0 + rand() * 10.0,
            depth: 4.0,
            weight: 0.0,
            phase: a,
            rows: 16,
            cols: 8,
        };
        strand(mesh, lock, |t| {
            scalp.shell(
                a + t * turn,
                0.97 - t * 0.75,
                smooth(t * 5.0),
                (t * PI).sin() * 4.0,
            )
        });
    }
}

/// Coils emerge at the crown and wrap a raised, asymmetric knot.
pub(super) fn add_bun(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let cx = 200.0 + scalp.sign * (17.0 + rand() * 27.0);
    let cy = 58.0 + rand() * 17.0;
    let r = 48.0 + rand() * 13.0;
    for i in 0..19 {
        let a = TAU * f64::from(i) / 19.0;
        let root = scalp.root(PI + 0.33 * a.sin(), 119.0 + 9.0 * a.cos());
        let radius = r * (0.81 + 0.22 * rand());
        let lock = Lock {
            width: 13.0,
            depth: 11.0,
            weight: 0.0,
            phase: a,
            rows: 20,
            cols: 10,
        };
        strand(mesh, lock, |t| {
            let angle = a + 1.86 * t;
            let phi = t * PI;
            let arc = radius * phi.sin();
            let h = smooth(t / 0.36);
            [
                mix(root[0], cx + arc * angle.cos(), h),
                mix(root[1], cy + radius * 0.84 * phi.cos(), h),
                mix(root[2], -45.0 + arc * 0.83 * angle.sin(), h),
            ]
        });
    }
}

/// A round tube along a path, `radius` wide at each point of it.
pub(in crate::sculpt) fn rope(
    mesh: &mut Mesh,
    kind: u8,
    rows: usize,
    path: impl Fn(f64) -> [f64; 3],
    radius: impl Fn(f64) -> f64,
) {
    mesh.grid(kind, 10, rows, |u, t| {
        let [a, b] = [path((t - 0.01).max(0.0)), path((t + 0.01).min(1.0))];
        let along = direction([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
        let up = if along[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let across = direction(cross(along, up));
        let normal = cross(across, along);
        let (sin, cos) = (TAU * u).sin_cos();
        let r = radius(t);
        let p = path(t);
        std::array::from_fn(|k| p[k] + r * (cos * across[k] + sin * normal[k]))
    });
}

/// A plait from behind the ear, forward over the shoulder and down on the breast, tied with a band in the
/// accent above a tuft.
pub(super) fn add_plait(mesh: &mut Mesh, scalp: &Scalp, side: f64) {
    let start = scalp.root(PI - side * 0.75, 318.0);
    let line = [
        start,
        [200.0 + side * 175.0, 420.0, -10.0],
        [200.0 + side * 185.0, 505.0, 205.0],
        [200.0 + side * 112.0, 626.0, 186.0],
    ];
    let centre = |t: f64| -> [f64; 3] {
        let s = 1.0 - t;
        let weight = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
        std::array::from_fn(|k| line.iter().zip(weight).map(|(p, w)| p[k] * w).sum())
    };
    plait(
        mesh,
        (9, TWO_TONE),
        centre,
        |_| AHEAD,
        |t| 36.0 * (0.55 + 0.45 * smooth(t / 0.3)) * (1.0 - 0.25 * smooth((t - 0.7) / 0.3)),
    );
    let end = line[3];
    let tie = |t: f64| [end[0] - side * 4.0 * t, end[1] - 4.0 + 17.0 * t, end[2]];
    rope(mesh, material::TRIM, 6, tie, |t| {
        17.0 + 4.0 * (PI * t).sin()
    });
    for i in 0..5 {
        let spread = f64::from(i) - 2.0;
        let lock = Lock {
            width: 9.0,
            depth: 7.0,
            weight: 0.0,
            phase: spread,
            rows: 10,
            cols: 6,
        };
        strand(mesh, lock, |t| {
            [
                end[0] + spread * 9.0 * t,
                end[1] + 6.0 + (44.0 - 5.0 * spread.abs()) * t,
                end[2] + 5.0 * (PI * t).sin(),
            ]
        });
    }
}

/// The way a plait that hangs faces.
const AHEAD: [f64; 3] = [0.0, 0.0, 1.0];

/// The plaited end of a long beard, tied in the accent.
pub(in crate::sculpt) fn add_beard_plait(mesh: &mut Mesh, from: [f64; 3], to: [f64; 3]) {
    let line = |t: f64| std::array::from_fn(|k| mix(from[k], to[k], t));
    plait(mesh, (5, TWO_TONE), line, |_| AHEAD, |t| 30.0 - 9.0 * t);
    let tie = |t: f64| [to[0], to[1] - 4.0 + 14.0 * t, to[2]];
    rope(mesh, material::TRIM, 5, tie, |_| 15.0);
    let tuft = |t: f64| [to[0], to[1] + 8.0 + 24.0 * t, to[2]];
    rope(mesh, material::HAIR, 6, tuft, |t| 12.0 * (1.0 - t) + 1.0);
}

/// A plait laid round the head close to the skull, high over the brow and low over the ears.
pub(super) fn add_crown(mesh: &mut Mesh, scalp: &Scalp) {
    let line = |t: f64| {
        let a = TAU * (t - 0.5);
        let level = 184.0 + 42.0 * a.sin() * a.sin() + 30.0 * (-a.cos()).max(0.0);
        let [x, y, z] = scalp.root(a, level);
        [x + 11.0 * a.sin(), y - 4.0, z + 18.0 * a.cos()]
    };
    let out = |t: f64| {
        let a = TAU * (t - 0.5);
        [a.sin(), 0.0, a.cos()]
    };
    plait(mesh, (18, ON_HAIR), line, out, |_| 28.0);
}

/// A round knot of coiled hair.
pub(super) fn add_knot(mesh: &mut Mesh, [cx, cy, cz]: [f64; 3], radius: f64) {
    mesh.grid(material::HAIR, 36, 24, |u, v| {
        let a = TAU * u;
        let b = PI * v;
        let r = radius * (1.0 + 0.09 * (5.0 * a + 9.0 * b).sin() * b.sin());
        [
            cx + r * b.sin() * a.sin(),
            cy - 0.9 * r * b.cos(),
            cz + r * b.sin() * a.cos(),
        ]
    });
}

/// A tail tied high on the crown, that arches out to one side and falls behind.
pub(super) fn add_high_tail(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let side = scalp.sign;
    add_knot(mesh, [200.0 + side * 52.0, 92.0, -30.0], 40.0);
    for _ in 0..16 {
        let phase = rand() * TAU;
        let width = 12.0 + rand() * 10.0;
        let out = 176.0 + rand() * 34.0;
        let end = 405.0 + rand() * 60.0;
        let line = [
            [200.0 + side * 45.0, 96.0, -40.0],
            [200.0 + side * out, 20.0, -35.0],
            [200.0 + side * (out + 40.0), 235.0, -20.0],
            [200.0 + side * (out - 25.0), end, -10.0],
        ];
        let lock = Lock {
            width,
            depth: width * 0.8,
            weight: 0.3,
            phase,
            rows: 24,
            cols: 8,
        };
        strand(mesh, lock, |t| {
            let s = 1.0 - t;
            let weight = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
            let fan = 15.0 * smooth(t / 0.3);
            let mut p: [f64; 3] =
                std::array::from_fn(|k| line.iter().zip(weight).map(|(p, w)| p[k] * w).sum());
            p[0] += fan * phase.cos();
            p[2] += fan * phase.sin();
            p
        });
    }
}

/// Small tight curls: round clumps all over a low cap.
pub(super) fn add_clumps(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let count = 74;
    for i in 0..count {
        let a = f64::from(i) * 2.39996323 + rand() * 0.2;
        let v = 0.2 + 0.72 * ((f64::from(i) + 0.5) / f64::from(count)).sqrt();
        let radius = 12.0 + rand() * 6.0;
        let centre = scalp.shell(a, v, 1.0, 2.0);
        mesh.oval(material::HAIR, centre, [radius; 3], 12);
    }
}

/// The one lock left in the middle of the front.
pub(super) fn add_forelock(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    for _ in 0..17 {
        let spread = rand() * 2.0 - 1.0;
        let root = scalp.root(spread * 0.3, 128.0 + rand() * 25.0);
        let tip = [
            200.0 + spread * 30.0 - scalp.sign * 34.0,
            205.0 + rand() * 35.0,
        ];
        let lock = Lock {
            width: 14.0 + rand() * 9.0,
            depth: 9.0,
            weight: 0.1,
            phase: spread,
            rows: 18,
            cols: 8,
        };
        strand(mesh, lock, |t| {
            let lift = (PI * t).sin();
            [
                mix(root[0], tip[0], t),
                mix(root[1], tip[1], t) - 105.0 * lift * bump(t - 0.4, 0.45),
                mix(root[2], scalp.head.depth(tip[0], tip[1]) + 14.0, t) + 30.0 * lift,
            ]
        });
    }
}

/// Tousled points that stand out of a short cut.
pub(super) fn add_spikes(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    for i in 0..17 {
        let a = (f64::from(i) / 16.0 - 0.5) * 3.9 + rand() * 0.14;
        let v = 0.3 + rand() * 0.45;
        let reach = 48.0 + rand() * 32.0;
        let lock = Lock {
            width: 17.0,
            depth: 12.0,
            weight: 0.1,
            phase: a,
            rows: 10,
            cols: 8,
        };
        let root = scalp.shell(a, v, 1.0, 0.0);
        let out = direction([root[0] - 200.0, root[1] - 260.0, root[2]]);
        strand(mesh, lock, |t| {
            let mut p: [f64; 3] = std::array::from_fn(|k| root[k] + out[k] * reach * 1.35 * t);
            p[1] += 24.0 * t * t;
            p
        });
    }
}

pub(super) fn add_ponytail(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let hat = scalp.hat.is_some();
    let y0 = if hat {
        scalp.clear + 8.0
    } else {
        210.0 + rand() * 48.0
    };
    let tie = scalp.sign * (93.0 + rand() * 50.0);
    // Long enough to come round the neck and lie on the shoulder, as on the vector portrait.
    let length = 292.0 + rand() * 57.0;
    for _ in 0..19 {
        let phase = rand() * TAU;
        let width = 13.0 + rand() * 11.0;
        let root = scalp.root(PI + 0.12 * phase.sin(), y0 + 8.0 * phase.cos());
        let drop = length + rand() * 63.0 - 30.0;
        let curl = rand() * 30.0;
        let lock = Lock {
            width,
            depth: width * 0.82,
            weight: 1.0,
            phase,
            rows: 23,
            cols: 10,
        };
        strand(mesh, lock, |t| {
            let arc = (PI * t).sin();
            let radius = (32.0 + curl * 0.42) * smooth(t / 0.38);
            [
                root[0] + tie * (1.8 * t - 0.8 * t * t) + radius * (phase + 2.0 * t).cos(),
                root[1] + drop * t - if hat { 0.0 } else { 54.0 } * arc,
                root[2] - 55.0 * arc + radius * (phase + 2.0 * t).sin() + 150.0 * t * t,
            ]
        });
    }
}

/// The front of an undercut, raised from the hairline and swept over to one side.
pub(super) fn add_quiff(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let away = -scalp.sign;
    for i in 0..15 {
        let at = f64::from(i) / 14.0 - 0.5;
        let root = scalp.root(at * 1.5, scalp.edge(at * 1.5) - 3.0);
        let rise = 96.0 + rand() * 34.0;
        let reach = 55.0 + rand() * 45.0;
        let lock = Lock {
            width: 14.0 + rand() * 9.0,
            depth: 11.0,
            weight: 0.1,
            phase: at,
            rows: 18,
            cols: 8,
        };
        strand(mesh, lock, |t| {
            let lift = (PI * 0.82 * t).sin();
            [
                root[0] + away * reach * t * t + 12.0 * away * lift,
                root[1] - rise * lift + 20.0 * t * t,
                root[2] - 95.0 * t * t + 16.0 * lift,
            ]
        });
    }
}
