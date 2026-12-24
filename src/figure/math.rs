//! Vectors, turns and the few curves that every part of a figure shares. A matrix is its three columns.
use std::f64::consts::{PI, TAU};

pub type V3 = [f64; 3];
pub type M3 = [V3; 3];
/// One degree in radians.
pub const RAD: f64 = PI / 180.0;

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
pub fn unit(a: V3) -> V3 {
    let l = len(a);
    mul(a, 1.0 / if l == 0.0 { 1.0 } else { l })
}
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn mixv<const N: usize>(a: [f64; N], b: [f64; N], t: f64) -> [f64; N] {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}
/// Holds `x` between two bounds; unlike `f64::clamp` it takes bounds that have crossed (the upper one wins).
pub fn clamp(x: f64, a: f64, b: f64) -> f64 {
    x.max(a).min(b)
}
pub fn ease(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}
/// Goes softly from 0 at `a` to 1 at `b`; `b` may lie before `a`.
pub fn step(a: f64, b: f64, x: f64) -> f64 {
    ease(clamp((x - a) / (b - a), 0.0, 1.0))
}
/// A Gaussian of the given width.
pub fn bump(x: f64, width: f64) -> f64 {
    (-(x * x) / (width * width)).exp()
}
/// How far apart two directions are, in degrees.
pub fn apart(a: f64, b: f64) -> f64 {
    ((a - b + 540.0).rem_euclid(360.0) - 180.0).abs()
}
/// The part after the point, also below zero.
pub fn part1(x: f64) -> f64 {
    x - x.floor()
}

pub fn app(m: &M3, v: V3) -> V3 {
    std::array::from_fn(|i| m[0][i] * v[0] + m[1][i] * v[1] + m[2][i] * v[2])
}
/// Back from a turned space: `app` with the turn undone.
pub fn unapp(m: &M3, v: V3) -> V3 {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}
pub fn mm(a: &M3, b: &M3) -> M3 {
    [app(a, b[0]), app(a, b[1]), app(a, b[2])]
}
pub fn rx(a: f64) -> M3 {
    let (s, c) = a.sin_cos();
    [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]]
}
pub fn ry(a: f64) -> M3 {
    let (s, c) = a.sin_cos();
    [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]
}
pub fn rz(a: f64) -> M3 {
    let (s, c) = a.sin_cos();
    [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]]
}
pub fn turn([x, y, z]: V3) -> M3 {
    mm(&ry(y), &mm(&rx(x), &rz(z)))
}

/// A number between 0 and 1 that belongs to `n`: the only source of chance in a figure.
pub fn hash(n: f64) -> f64 {
    part1((n * 127.1 + 11.7).sin() * 43758.5453)
}
/// Smooth noise between 0 and 1 over a plane.
pub fn noise(x: f64, y: f64) -> f64 {
    use std::sync::OnceLock;
    static TABLE: OnceLock<Box<[f32; 4096]>> = OnceLock::new();
    let table =
        TABLE.get_or_init(|| Box::new(std::array::from_fn(|i| hash(i as f64 * 1.37 + 0.5) as f32)));
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (ease(x - i), ease(y - j));
    let (i, j) = (i as i64, j as i64);
    let at = |p: i64, q: i64| f64::from(table[((p * 57 + q * 131) & 4095) as usize]);
    mix(
        mix(at(i, j), at(i + 1, j), u),
        mix(at(i, j + 1), at(i + 1, j + 1), u),
        v,
    )
}

/// A table of rows that start with a height, read smoothly at any height between them. The rows may go up or down.
pub struct Curve<const N: usize, const K: usize>(pub [[f64; N]; K]);
impl<const N: usize, const K: usize> Curve<N, K> {
    /// The columns after the height; `M` is `N - 1`.
    pub fn at<const M: usize>(&self, y: f64) -> [f64; M] {
        const { assert!(M + 1 == N) };
        let rows = &self.0;
        let down = rows[0][0] > rows[K - 1][0];
        let mut i = 0;
        while i < K - 2
            && (if down {
                y < rows[i + 1][0]
            } else {
                y > rows[i + 1][0]
            })
        {
            i += 1;
        }
        let (a, b) = (&rows[i], &rows[i + 1]);
        let (p, q) = (&rows[i.saturating_sub(1)], &rows[(i + 2).min(K - 1)]);
        let d = b[0] - a[0];
        let t = clamp((y - a[0]) / d, 0.0, 1.0);
        let (t2, t3) = (t * t, t * t * t);
        std::array::from_fn(|k| {
            let k = k + 1;
            let m0 = if i > 0 {
                (b[k] - p[k]) / (b[0] - p[0]) * d
            } else {
                b[k] - a[k]
            };
            let m1 = if i < K - 2 {
                (q[k] - a[k]) / (q[0] - a[0]) * d
            } else {
                b[k] - a[k]
            };
            (2.0 * t3 - 3.0 * t2 + 1.0) * a[k]
                + (t3 - 2.0 * t2 + t) * m0
                + (3.0 * t2 - 2.0 * t3) * b[k]
                + (t3 - t2) * m1
        })
    }
}

/// The angle of a full turn, for the parts that walk round a body.
pub const ROUND: f64 = TAU;
