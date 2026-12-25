//! What hair, beards and packs lie on: how far the clothes reach from the middle of the chest, all round.
use super::math::{add, app, clamp, len, mix, mixv, mul, sub, unapp, unit, M3, RAD, ROUND, V3};
use super::scene::Scene;
use std::ops::Range;

const AROUND: usize = 72;
const HIGH: usize = 76;
/// The height of a row, the lowest one, and how far behind the chest the middle lies.
const ROW: f64 = 0.01;
const LOW: f64 = -0.52;
const BACK: f64 = -0.005;

#[derive(Clone, Debug, Default)]
pub struct Lying {
    chest: V3,
    frame: M3,
    trunk: f64,
    raw: Vec<f32>,
    far: Vec<f32>,
}

/// How a lock falls. `part`: the angle in degrees (0 is the front) that parts what falls before the shoulder from
/// what falls behind it; 0: it stays where it is.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    pub gap: f64,
    pub part: f64,
}

/// A place round the chest: how far from the middle, how high, and at which angle.
#[derive(Clone, Copy)]
struct Round {
    r: f64,
    y: f64,
    a: f64,
}

impl Lying {
    pub fn new(chest: V3, frame: M3, trunk: f64) -> Self {
        let none = vec![0.0; AROUND * HIGH];
        Self {
            chest,
            frame,
            trunk,
            raw: none.clone(),
            far: none,
        }
    }

    /// A place as the chest sees it.
    pub fn local(&self, p: V3) -> V3 {
        unapp(&self.frame, sub(p, self.chest))
    }
    fn round(&self, p: V3) -> Round {
        let [x, y, z] = self.local(p);
        Round {
            r: x.hypot(z - BACK),
            y,
            a: x.atan2(z - BACK),
        }
    }
    fn world(&self, q: Round) -> V3 {
        add(
            self.chest,
            app(&self.frame, [q.a.sin() * q.r, q.y, BACK + q.a.cos() * q.r]),
        )
    }

    /// Takes in what has been made; with `near`, only what lies close to one of those places.
    pub fn mark(&mut self, scene: &Scene, range: Range<usize>, near: Option<&[V3]>) {
        for v in &scene.vertices[range] {
            let p = v.place();
            let close = |s: &V3| (0..3).map(|i| (p[i] - s[i]).powi(2)).sum::<f64>() < 0.0046;
            if near.is_some_and(|n| !n.iter().any(close)) {
                continue;
            }
            let q = self.round(p);
            let row = ((q.y - LOW) / ROW + 0.5).floor() as i64;
            let g = (q.a / ROUND * AROUND as f64 + 0.5).floor() as i64;
            for e in (row - 1).max(0)..=(row + 1).min(HIGH as i64 - 1) {
                for g in g - 1..=g + 1 {
                    let i = e as usize * AROUND + g.rem_euclid(AROUND as i64) as usize;
                    self.raw[i] = self.raw[i].max(q.r as f32);
                }
            }
        }
    }

    /// Evens out what has been taken in. To be called before anything is laid on it.
    pub fn settle(&mut self) {
        for e in 0..HIGH {
            for g in 0..AROUND {
                let (mut s, mut n) = (0.0, 0.0);
                for row in [e.saturating_sub(1), e, (e + 1).min(HIGH - 1)]
                    .into_iter()
                    .enumerate()
                {
                    for (v, side) in [AROUND - 1, 0, 1].into_iter().enumerate() {
                        let k = if row.0 == 1 && v == 1 { 2.0 } else { 1.0 };
                        s += k * f64::from(self.raw[row.1 * AROUND + (g + side) % AROUND]);
                        n += k;
                    }
                }
                let i = e * AROUND + g;
                self.far[i] = (s / n).max(f64::from(self.raw[i]) - 0.004) as f32;
            }
        }
        let soft = self.far.clone();
        for i in 2 * AROUND..(HIGH - 2) * AROUND {
            let five = [i - 2 * AROUND, i - AROUND, i, i + AROUND, i + 2 * AROUND];
            let mean = five.iter().map(|k| f64::from(soft[*k])).sum::<f64>() / 5.0;
            self.far[i] = soft[i].max(mean as f32);
        }
    }

    /// How far the clothes reach at a height and an angle.
    fn out(&self, y: f64, a: f64) -> f64 {
        let e = (y - LOW) / ROW;
        if e < 0.0 || e >= (HIGH - 1) as f64 {
            return 0.0;
        }
        let g = (a / ROUND * AROUND as f64).rem_euclid(AROUND as f64);
        let (row, col) = (e as usize, (g as usize).min(AROUND - 1));
        let (u, v) = (e - row as f64, g - col as f64);
        let at = |e: usize, g: usize| f64::from(self.far[e * AROUND + g % AROUND]);
        mix(
            mix(at(row, col), at(row, col + 1), v),
            mix(at(row + 1, col), at(row + 1, col + 1), v),
            u,
        )
    }

    /// A place moved out of the clothes, if it is in them; 0.012 is a usual gap.
    pub fn press(&self, p: V3, gap: f64) -> V3 {
        let q = self.round(p);
        let need = self.out(q.y, q.a) + gap;
        if q.y < self.trunk * 0.6 && q.r < need && need > gap + 0.01 {
            self.world(Round { r: need, ..q })
        } else {
            p
        }
    }

    /// The middle of the body beside a place.
    pub fn lean(&self, p: V3) -> V3 {
        let y = self.local(p)[1];
        add(
            self.chest,
            add(mul(self.frame[1], y), mul(self.frame[2], -0.01)),
        )
    }

    /// A lock falls until it touches, then slides down the slope it lies on; over a shoulder it goes to the front or
    /// to the back. Takes and gives its points and which way is outward at each.
    pub fn hang(&self, pts: &[V3], outs: &[V3], fall: Fall) -> [Vec<V3>; 2] {
        let (n, gap) = (pts.len(), fall.gap);
        let top = self.trunk * 0.62;
        let first = pts.iter().position(|p| self.local(*p)[1] <= top);
        let Some(first) = first.map(|i| i.max(1)) else {
            return [pts.to_vec(), outs.to_vec()];
        };
        let (mut path, mut ways) = (pts[..first].to_vec(), outs[..first].to_vec());
        let mut at = vec![0.0];
        for k in first..n {
            at.push(at[at.len() - 1] + len(sub(pts[k], pts[k - 1])));
        }
        let long = at[at.len() - 1];
        let steps = (long / 0.019 + 0.5).floor().max(2.0);
        let ds = long / steps;
        let (mut p, mut k, mut side) = (path[first - 1], 0, 0.0);
        let mut aside = |a: f64, much: f64, most: f64| {
            let d = a.abs() / RAD;
            if side == 0.0 {
                side = if d < fall.part { 1.0 } else { -1.0 };
            }
            let goal = if side > 0.0 {
                d.min(20.0 + d * 0.36)
            } else {
                d.max(136.0 + (d - 90.0) * 0.45)
            };
            let way = if a < 0.0 { -1.0 } else { 1.0 };
            a + way * clamp((goal - d) * much, -most, most) * RAD
        };
        for s in 1..=steps as usize {
            let w = (s as f64 - 0.5) * ds;
            while k + 2 < at.len() && at[k + 1] < w {
                k += 1;
            }
            let d = unit(sub(pts[first + k], pts[first + k - 1]));
            let mut q = add(p, mul(d, ds));
            let mut o = outs[first + k];
            let mut to = self.round(q);
            if fall.part > 0.0 {
                to.a = aside(to.a, 0.16, 9.0);
                q = self.world(to);
            }
            let need = self.out(to.y, to.a);
            if need > 0.01 && to.r < need + gap {
                let was = self.round(p);
                let slope =
                    (self.out(was.y - 0.016, was.a) - self.out(was.y + 0.008, was.a)) / 0.024;
                let slope = clamp(slope, 0.0, 2.6);
                let l = slope.hypot(1.0);
                to = Round {
                    r: was.r + ds * slope / l,
                    y: was.y - ds / l,
                    a: was.a,
                };
                if fall.part > 0.0 {
                    to.a = aside(was.a, 0.5, 26.0);
                }
                let need = self.out(to.y, to.a) + gap;
                if to.r < need {
                    to.r = need.min(was.r + ds * 1.6);
                }
                if to.r < need - 0.002 {
                    to.r = need;
                }
                q = self.world(to);
                o = app(&self.frame, unit([to.a.sin(), slope * 0.8, to.a.cos()]));
            }
            path.push(q);
            ways.push(o);
            p = q;
        }
        for _ in 0..3 {
            for k in first..path.len() - 1 {
                path[k] = mixv(path[k], mixv(path[k - 1], path[k + 1], 0.5), 0.6);
                // a lock that touches here and there does not turn over at each touch
                ways[k] = unit(mixv(ways[k], mixv(ways[k - 1], ways[k + 1], 0.5), 0.6));
            }
        }
        for p in &mut path[first..] {
            let q = self.round(*p);
            let need = self.out(q.y, q.a);
            if need > 0.01 && q.r < need + gap {
                *p = self.world(Round { r: need + gap, ..q });
            }
        }
        [path, ways]
    }
}
