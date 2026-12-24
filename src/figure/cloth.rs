//! Limbs and cloth as sheets: ways through space, tubes along them, and cloth that lies on what is beneath it.
use super::math::{add, clamp, cross, dot, len, mix, mixv, mul, sub, unit, RAD, ROUND, V3};
use super::scene::{Scene, Sheet, Vertex};
use std::ops::Range;

/// A way through space: at a share of its length it gives a place and a direction.
pub trait Way {
    fn at(&self, v: f64) -> [V3; 2];
}
impl<F: Fn(f64) -> [V3; 2]> Way for F {
    fn at(&self, v: f64) -> [V3; 2] {
        self(v)
    }
}

/// Two bones as one bent way, round at the joint.
#[derive(Clone, Copy, Debug)]
pub struct Bent {
    a: V3,
    b: V3,
    c: V3,
    d: [V3; 2],
    l1: f64,
    /// Across both bones, to the outer side of the joint.
    pub side: V3,
    /// The share of the way at which the joint lies.
    pub mid: f64,
    pub long: f64,
}
impl Bent {
    pub fn new(a: V3, b: V3, c: V3) -> Self {
        let (l1, l2) = (len(sub(b, a)), len(sub(c, b)));
        let d = [unit(sub(b, a)), unit(sub(c, b))];
        Self {
            a,
            b,
            c,
            d,
            l1,
            side: unit(cross(d[0], d[1])),
            mid: l1 / (l1 + l2),
            long: l1 + l2,
        }
    }
}
impl Way for Bent {
    fn at(&self, v: f64) -> [V3; 2] {
        let (x, l1, [d1, d2], b) = (v * self.long, self.l1, self.d, self.b);
        let s = 0.3 * l1.min(len(sub(self.c, b)));
        if x < l1 - s {
            return [add(self.a, mul(d1, x)), d1];
        }
        if x > l1 + s {
            return [add(b, mul(d2, x - l1)), d2];
        }
        let t = (x - l1 + s) / (2.0 * s);
        let (p, q) = (add(b, mul(d1, -s)), add(b, mul(d2, s)));
        [mixv(mixv(p, b, t), mixv(b, q, t), t), unit(mixv(d1, d2, t))]
    }
}

/// `n` points of a smooth way through the given ones.
pub fn smooth_path(path: &[V3], n: usize) -> Vec<V3> {
    let last = path.len() - 1;
    let at = |i: usize| {
        let x = i as f64 / (n - 1) as f64 * last as f64;
        let k = (x.floor() as usize).min(last - 1);
        let t = x - k as f64;
        let p = [
            path[k.saturating_sub(1)],
            path[k],
            path[k + 1],
            path[(k + 2).min(last)],
        ];
        std::array::from_fn(|a| {
            let [p0, p1, p2, p3] = p.map(|p| p[a]);
            0.5 * (2.0 * p1
                + (p2 - p0) * t
                + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
                + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t * t * t)
        })
    };
    (0..n).map(at).collect()
}

/// A smooth way through points.
pub struct Curved(Vec<V3>);
impl Curved {
    /// Fourteen steps are enough for most ways.
    pub fn new(path: &[V3], n: usize) -> Self {
        Self(smooth_path(path, n))
    }
}
impl Way for Curved {
    fn at(&self, v: f64) -> [V3; 2] {
        let p = &self.0;
        let x = clamp(v, 0.0, 1.0) * (p.len() - 1) as f64;
        let i = (x.floor() as usize).min(p.len() - 2);
        [
            mixv(p[i], p[i + 1], x - i as f64),
            unit(sub(p[i + 1], p[i])),
        ]
    }
}

/// How a tube is made; the rest comes from its way and its width.
#[derive(Clone, Debug)]
pub struct Tube {
    pub rows: f64,
    pub cols: f64,
    /// Where the angle 0 is.
    pub side: V3,
    pub v: [f64; 2],
}
impl Tube {
    pub fn new(rows: f64, cols: f64, side: V3) -> Self {
        Self {
            rows,
            cols,
            side,
            v: [0.0, 1.0],
        }
    }
}

/// A tube along a way; its width may depend on the share along and the angle in degrees.
pub fn tube(
    scene: &mut Scene,
    name: &str,
    mat: usize,
    way: &dyn Way,
    make: &Tube,
    width: impl Fn(f64, f64) -> f64,
) -> usize {
    tube_dropped(scene, name, mat, way, make, width, |_, p| p)
}

/// The same, with a last word on each point, given the share along and its place from the middle of the tube.
pub fn tube_dropped(
    scene: &mut Scene,
    name: &str,
    mat: usize,
    way: &dyn Way,
    make: &Tube,
    width: impl Fn(f64, f64) -> f64,
    drop: impl Fn(f64, V3) -> V3,
) -> usize {
    let sheet = Sheet {
        v: make.v,
        ..Sheet::new(make.rows, make.cols)
    };
    let mut row = (f64::NAN, [[0.0; 3]; 3]);
    scene.surf(name, mat, &sheet, |v, a, _, _| {
        if row.0 != v {
            let [c, t] = way.at(v.min(1.0));
            let s = unit(sub(make.side, mul(t, dot(make.side, t))));
            row = (v, [c, s, cross(t, s)]);
        }
        let [c, s, f] = row.1;
        let r = width(v, a / RAD);
        add(c, drop(v, add(mul(s, a.sin() * r), mul(f, a.cos() * r))))
    })
}

/// Closes both ends of a tube roundly, over the shares `a` and `b` of its length (0.06 is usual).
pub fn capped(v: f64, a: f64, b: f64) -> f64 {
    let end = |x: f64| (1.0 - (1.0 - x).max(0.0).powi(2)).max(0.0).sqrt();
    end(v / a) * end((1.0 - v) / b)
}

/// Cloth does not follow a hollow: it goes straight from one rise to the next. `r` are widths, `n` to a full turn.
pub fn taut(r: &mut [f64], n: usize, closed: bool) {
    for k in [9, 6, 4, 2, 1, 3, 1] {
        let c = (k as f64 * ROUND / n as f64).cos();
        for i in 0..r.len() {
            let (a, b) = if closed {
                ((i + n - k) % n, (i + k) % n)
            } else if i >= k && i + k < r.len() {
                (i - k, i + k)
            } else {
                continue;
            };
            let s = 2.0 * r[a] * r[b] * c / (r[a] + r[b]);
            if s > r[i] {
                r[i] = s;
            }
        }
    }
}

/// One row of a cloth round the body: its middle, its two axes, and how far it reaches in each direction.
#[derive(Clone, Debug, Default)]
pub struct Row {
    /// The height, in trunk lengths above the hips.
    pub y: f64,
    pub c: V3,
    pub x: V3,
    pub z: V3,
    pub dirs: Vec<V3>,
    pub r: Vec<f64>,
    pub fold: Vec<f64>,
}

impl Row {
    /// A place across and before the middle of this row.
    pub fn flat(&self, p: V3) -> (f64, f64) {
        let v = sub(p, self.c);
        (dot(v, self.x), dot(v, self.z))
    }
    /// The angles of its directions in degrees, rising.
    fn angles(&self) -> Vec<f64> {
        let mut last = f64::NEG_INFINITY;
        let on = |d: &V3| {
            let mut a = dot(*d, self.x).atan2(dot(*d, self.z)) / RAD;
            while a < last - 1.0 {
                a += 360.0;
            }
            last = a;
            a
        };
        self.dirs.iter().map(on).collect()
    }
}

/// What lies beneath a cloth: a run of vertices, and up to which share along it (of a sleeve only its beginning).
pub type Beneath = (Range<usize>, f64);

/// How far out what lies beneath reaches, from its real points: for each row and each of its directions.
///
/// The rows go downward. `cap` says at each height how far away a point still belongs to the body; with `lap` what
/// sticks out further lies under a lower row.
pub fn reach(
    scene: &Scene,
    beneath: &[Beneath],
    rows: &[Row],
    up: V3,
    cap: impl Fn(f64) -> f64,
    lap: bool,
) -> Vec<Vec<f64>> {
    let (nr, nk) = (rows.len(), rows[0].dirs.len());
    let mut need = vec![vec![0.0; nk]; nr];
    let high: Vec<f64> = rows.iter().map(|q| dot(q.c, up)).collect();
    let axis: Vec<V3> = rows.iter().map(|q| cross(q.z, q.x)).collect();
    let angles: Vec<Vec<f64>> = rows.iter().map(Row::angles).collect();
    let points = beneath.iter().flat_map(|(range, most)| {
        let near = |v: &&Vertex| f64::from(v.on[1]) <= *most;
        scene.vertices[range.clone()].iter().filter(near)
    });
    for p in points.map(Vertex::place) {
        let h = dot(p, up);
        // measured along the back: bowed, it is higher than the neck
        if dot(sub(p, rows[0].c), axis[0]) > 0.03 || h < high[nr - 1] - 0.03 {
            continue;
        }
        let mut i = 0;
        while i < nr - 1 && high[i + 1] > h {
            i += 1;
        }
        for _ in 0..6 {
            let s = dot(sub(p, rows[i].c), axis[i]);
            let gap = if i < nr - 1 {
                dot(sub(rows[i].c, rows[i + 1].c), axis[i])
            } else {
                0.02
            };
            let j = i as f64 - (s / gap.max(0.004) + 0.5).floor();
            let j = clamp(j, 0.0, (nr - 1) as f64) as usize;
            if j == i {
                break;
            }
            i = j;
        }
        let (mut x, mut z) = rows[i].flat(p);
        while lap && i < nr - 1 && x.hypot(z) > cap(rows[i].y) {
            i += 1;
            (x, z) = rows[i].flat(p);
        }
        let (r, a) = (x.hypot(z), &angles[i]);
        if r > cap(rows[i].y) {
            continue;
        }
        let mut t = x.atan2(z) / RAD;
        while t < a[0] - 3.0 {
            t += 360.0;
        }
        if t > a[nk - 1] + 3.0 {
            continue;
        }
        let k = a.partition_point(|a| *a <= t).clamp(1, nk - 1) - 1;
        for near in &mut need[i.saturating_sub(1)..=(i + 1).min(nr - 1)] {
            for to in &mut near[k..=k + 1] {
                *to = f64::from(f64::max(*to, r) as f32);
            }
        }
        // in the crease of a bent body the rows meet: whatever passes by this point has to go around it as well
        let mut beside = |g: usize| {
            let d = sub(p, rows[g].c);
            if dot(d, axis[g]).abs() > 0.007 {
                return false;
            }
            let (x, z) = rows[g].flat(p);
            let (l, a) = (x.hypot(z), &angles[g]);
            let wide = (a[nk - 1] - a[0]) / (nk - 1) as f64;
            let c = ((x.atan2(z) / RAD - a[0]).rem_euclid(360.0) / wide + 0.5).floor() as usize;
            if c < nk && l > need[g][c] && l <= cap(rows[g].y) {
                need[g][c] = f64::from(l as f32);
            }
            true
        };
        let _ = (i.saturating_sub(8)..i.saturating_sub(1))
            .rev()
            .all(&mut beside);
        let _ = (i + 2..nr.min(i + 9)).all(&mut beside);
    }
    need
}

/// Cloth held up from below hangs straight between that place and the row where it starts to fall.
pub fn lifted(rows: &[Row], need: &mut [Vec<f64>], from: usize) {
    let (y0, n) = (rows[from].y, rows[0].dirs.len());
    for m in from + 1..rows.len() {
        for k in 0..n {
            let e = need[m][k];
            if e <= rows[m].r[k] {
                continue;
            }
            let a = rows[from].r[k];
            for (row, need) in rows[..m].iter().zip(&mut need[..m]).skip(from + 1) {
                let r = mix(a, e, (y0 - row.y) / (y0 - rows[m].y));
                if r > need[k] && r > row.r[k] {
                    need[k] = r;
                }
            }
        }
    }
}

/// 1 in the middle between two whole numbers, 0 at both, with a sharp top.
pub fn ridge(x: f64) -> f64 {
    let t = 1.0 - (2.0 * x - 1.0).abs();
    t * t
}
