//! The cloak: a cloth from the shoulders that rests on all beneath it, opens where an arm comes out, hangs after the
//! body and lies flat under a load.
use super::actor::Action;
use super::build::{blend, Build};
use super::cloth::{lifted, reach, taut, Row};
use super::coat::{grain, grained, material};
use super::headcloth::rise;
use super::math::{
    add, app, clamp, cross, dot, mix, mixv, mul, noise, step, sub, unit, Curve, RAD, V3,
};
use super::person::Over;
use super::scene::{Hit, Scene, Sheet, Stuff};
use super::trunk::{axis, own};

/// The height (in trunk lengths above the hips), half width and half depth.
const CLOAK: Curve<3, 8> = Curve([
    [1.03, 0.052, 0.046],
    [0.97, 0.09, 0.06],
    [0.88, 0.126, 0.075],
    [0.7, 0.136, 0.088],
    [0.4, 0.137, 0.095],
    [0.0, 0.142, 0.104],
    [-0.6, 0.152, 0.116],
    [-1.3, 0.166, 0.13],
]);
/// The angle of its front edges by height.
const FRONT: Curve<2, 6> = Curve([
    [1.03, 24.0],
    [0.93, 30.0],
    [0.8, 52.0],
    [0.62, 92.0],
    [0.4, 103.0],
    [-1.3, 106.0],
]);
const COLUMNS: usize = 34;
/// Its hem, for legs of the usual length beside the trunk.
const LOW: f64 = -1.22;

/// The cloth of the cloak row by row, with the angle of each of its two edges and how far down the row is.
struct Cloth {
    rows: Vec<Row>,
    edges: Vec<[f64; 2]>,
    down: Vec<f64>,
}

impl Cloth {
    fn new(b: &Build, last: usize) -> Self {
        let (j, f, up) = (&b.k.j, &b.k.f, b.up);
        let late = b.who.style.drag;
        let moved = sub(b.past.j.chest, j.chest);
        let slip = mul(sub(moved, mul(up, dot(moved, up))), late);
        let front = unit(sub(f.chest[2], mul(up, dot(f.chest[2], up))));
        let across = cross(up, front);
        let low = LOW * b.k.m.fall;
        let mut cloth = Cloth {
            rows: Vec::new(),
            edges: Vec::new(),
            down: Vec::new(),
        };
        for i in 0..=last {
            let y = mix(1.03, low, (i as f64 / last as f64).powf(1.35));
            let h = step(0.8, 0.4, y);
            let down = clamp((0.7 - own(&b.k, y)) / 1.9, 0.0, 1.0);
            let g = late.min(1.0) * step(0.7, -0.6, y);
            let middle = if y > 0.52 {
                // it lies on the shoulders, whose rows near the neck move with their slope
                add(axis(&b.k, up, y), mul(f.chest[1], rise(b, y)))
            } else {
                add(j.chest, mul(up, (y - 0.52) * b.k.m.trunk))
            };
            let past = &b.past.f.chest;
            let x = unit(mixv(mixv(f.chest[0], across, h), past[0], g));
            let z = unit(mixv(mixv(f.chest[2], front, h), past[2], g));
            let [edge] = FRONT.at::<1>(y);
            cloth.rows.push(Row {
                y,
                c: add(middle, mul(slip, down)),
                x,
                z,
                ..Row::default()
            });
            cloth.edges.push([edge; 2]);
            cloth.down.push(down);
        }
        cloth
    }

    /// An arm that goes out of the cloak pushes its edge back.
    fn open_for(&mut self, scene: &Scene, b: &Build) {
        let last = self.rows.len() - 1;
        let low = LOW * b.k.m.fall;
        for range in &b.sleeves {
            for vertex in scene.vertices[range.clone()].iter().step_by(2) {
                let p = vertex.place();
                let y = 0.52 + dot(sub(p, b.k.j.chest), b.up) / b.k.m.trunk;
                if y > 1.03 {
                    continue;
                }
                let i = (((1.03 - y) / (1.03 - low)).powf(1.0 / 1.35) * last as f64 + 0.5).floor();
                if i > last as f64 {
                    continue;
                }
                let i = i.max(0.0) as usize;
                let row = &self.rows[i];
                let v = sub(p, row.c);
                let (x, z) = (dot(v, row.x), dot(v, row.z));
                let out = if row.y > 0.94 {
                    0.15
                } else if row.y > 0.6 {
                    0.2
                } else {
                    0.23
                };
                if x.hypot(z) < out {
                    continue;
                }
                let a = x.atan2(z) / RAD;
                let e = usize::from(x <= 0.0);
                if a.abs() < 148.0 {
                    self.edges[i][e] = self.edges[i][e].max(a.abs() + 9.0);
                }
            }
        }
        for e in 0..2 {
            for i in 1..=last {
                self.edges[i][e] = self.edges[i][e].max(self.edges[i - 1][e] - 5.0);
            }
            for i in (0..last).rev() {
                self.edges[i][e] = self.edges[i][e].max(self.edges[i + 1][e] - 5.0);
            }
        }
    }

    fn angle(&self, i: usize, k: usize) -> f64 {
        let [left, right] = self.edges[i];
        mix(left, 360.0 - right, k as f64 / COLUMNS as f64)
    }

    /// The width of every row on its own, before anything holds it out.
    fn hang(&mut self, b: &Build) {
        let w = b.k.m.w;
        let wind = b.who.style.wind;
        // the speed of the gait, no more than 1: walking and running are faster than that
        let speed = match b.who.action {
            Action::Walk | Action::Run => 1.0,
            Action::Haul => 2.0 * 0.21 / 0.64 / 1.3,
            _ => 0.0,
        };
        for i in 0..self.rows.len() {
            let down = self.down[i];
            let [wide, deep] = CLOAK.at::<2>(own(&b.k, self.rows[i].y));
            // over the shoulders it is cut to their joints, which a slight or a stout body moves by little
            let broad = mix(w, b.k.m.frame, step(0.2, 0.7, self.rows[i].y));
            let lag = speed * 0.05 * down + 0.004 * wind * down * (b.beat - down * 3.0).sin();
            for k in 0..=COLUMNS {
                let (sin, cos) = (self.angle(i, k) * RAD).sin_cos();
                let (x, z) = (sin * wide * broad, cos * deep * w);
                let l = x.hypot(z);
                let row = &mut self.rows[i];
                let dir = add(mul(row.x, x / l), mul(row.z, z / l));
                row.dirs.push(dir);
                row.r.push(l + (-z / l).max(0.0) * lag);
            }
        }
    }

    /// Rests the cloth on what is beneath it, draws it taut and folds it; returns how far what is beneath reaches.
    fn rest(&mut self, scene: &Scene, b: &Build) -> Vec<Vec<f64>> {
        let ranges: Vec<_> = b
            .worn()
            .into_iter()
            .chain(b.sleeves.iter().cloned())
            .chain(b.fringes.iter().cloned())
            .chain(b.limbs.iter().cloned())
            .chain(b.wrapped.clone())
            .map(|r| (r, 9.0))
            .collect();
        let w = b.k.m.w.max(1.0);
        let wrapped = b.wrapped.is_some();
        let mut beneath = reach(
            scene,
            &ranges,
            &self.rows,
            b.up,
            |y| {
                let cap = if y > 0.94 {
                    if wrapped {
                        0.2
                    } else {
                        0.16
                    }
                } else if y > 0.6 {
                    0.27
                } else if y > 0.0 {
                    0.36
                } else {
                    0.6
                };
                cap * w
            },
            false,
        );
        if let Some(from) = self.rows.iter().position(|q| q.y < 0.72) {
            lifted(&self.rows, &mut beneath, from);
        }
        let mut before: Option<Vec<f64>> = None;
        for (i, under) in beneath.iter().enumerate() {
            let [left, right] = self.edges[i];
            let (down, y) = (self.down[i], self.rows[i].y);
            let r = &mut self.rows[i].r;
            for (r, n) in r.iter_mut().zip(under) {
                if *n > 0.0 {
                    *r = r.max(n + 0.008);
                }
            }
            let turn = (COLUMNS as f64 * 360.0 / (360.0 - left - right) + 0.5).floor() as usize;
            taut(r, turn, false);
            if let Some(before) = &before {
                for (r, up) in r.iter_mut().zip(before) {
                    *r = r.max(if y > 0.75 { 0.0 } else { up * 0.96 });
                }
            }
            before = Some(r.clone());
            self.fold(b, i, down, y);
        }
        beneath
    }

    fn fold(&mut self, b: &Build, i: usize, down: f64, y: f64) {
        let style = b.who.style;
        for k in 0..=COLUMNS {
            let a = self.angle(i, k);
            let wave = a * RAD * 13.0
                + 2.0 * noise(a * 0.03, y + 4.0)
                + style.wind * 0.25 * (b.beat - down * 4.0).sin();
            let deep = (0.5 + 0.5 * wave.sin()).powf(1.3);
            self.rows[i].r[k] += style.folds * (0.007 + 0.024 * down) * deep;
        }
    }

    /// How far a place lies outside what is beneath the cloak, near row `i`.
    fn under(&self, beneath: &[Vec<f64>], i: usize, p: V3) -> f64 {
        let (row, [left, right]) = (&self.rows[i], self.edges[i]);
        let v = sub(p, row.c);
        let (x, z) = (dot(v, row.x), dot(v, row.z));
        let mut a = x.atan2(z) / RAD;
        if a < 0.0 {
            a += 360.0;
        }
        let k = ((a - left) / (360.0 - right - left) * COLUMNS as f64 + 0.5).floor() as i64;
        let mut n = 0.0_f64;
        for near in &beneath[i.saturating_sub(1)..=(i + 1).min(beneath.len() - 1)] {
            for c in (k - 1).max(0)..=(k + 1).min(COLUMNS as i64) {
                n = n.max(near[c as usize]);
            }
        }
        x.hypot(z) - n
    }

    /// A point of the cloth, `thin` inside it: pressed flat by a load, but only as far as a sleeve leaves room.
    fn flat(&self, b: &Build, beneath: &[Vec<f64>], i: usize, k: usize, thin: f64) -> V3 {
        let row = &self.rows[i];
        let p = add(row.c, mul(row.dirs[k], row.r[k] - thin));
        let Some(q) = b.load.as_ref().and_then(|load| load.press(p, thin)) else {
            return p;
        };
        let mut t = 1.0;
        while t > 0.05 {
            let m = mixv(p, q, t);
            if self.under(beneath, i, m) > 0.006 - thin {
                return m;
            }
            t -= 0.125;
        }
        p
    }
}

fn clasps(scene: &mut Scene, b: &Build, cloth: &Cloth) {
    let metal = material(scene, b.colors.metal, Stuff::Metal, 1.8, None);
    let chest = b.k.f.chest;
    let row = ((cloth.rows.len() - 1) as f64 * 0.045 + 0.5).floor() as usize;
    let ends = [0, COLUMNS].map(|k| {
        let q = &cloth.rows[row];
        // on the cloak's own two edges, which it holds
        let p = add(q.c, mul(q.dirs[k], q.r[k]));
        scene.ball(
            "clasp",
            metal,
            p,
            &chest,
            [0.0115, 0.0115, 0.007],
            2.0,
            7.0,
            10.0,
        );
        p
    });
    let middle = add(
        mixv(ends[0], ends[1], 0.5),
        app(&chest, [0.0, -0.012, 0.012]),
    );
    let chain = [ends[0], middle, ends[1]];
    scene.lock("clasp", metal, &chain, &[chest[2]; 3], |_| 0.004, 0.0, 0.7);
}

/// The cloak, where one is worn; the rest of what is worn over the clothes is sewn on the trunk.
pub fn over(scene: &mut Scene, b: &mut Build) {
    if b.who.person.over != Over::Cloak {
        return;
    }
    let last = (30.0 * scene.fine + 0.5).floor() as usize;
    let mut cloth = Cloth::new(b, last);
    cloth.open_for(scene, b);
    cloth.hang(b);
    let beneath = cloth.rest(scene, b);
    let c = &b.colors;
    let trim = grained(scene, c.trim, Stuff::Cloth, 1.3);
    let pale = blend(c.cloak, [0xd8, 0xb8, 0x90], 0.18);
    let lining = grained(scene, pale, Stuff::Cloth, 1.0);
    let drawing = move |u: f64, v: f64, hit: &mut Hit| {
        grain(u, v, hit);
        if (v > 0.955 && v < 0.99) || !(3.0..=97.0).contains(&u) {
            hit.mat = trim;
        }
    };
    let outer = material(scene, c.cloak, Stuff::Cloth, 1.0, Some(Box::new(drawing)));
    let from = scene.vertices.len();
    let sheet = Sheet {
        rows_at: Some((0..=last).map(|i| i as f64 / last as f64).collect()),
        cols_at: Some(
            (0..=COLUMNS)
                .map(|k| (k * 100) as f64 / COLUMNS as f64)
                .collect(),
        ),
        ..Sheet::new(0.0, 0.0)
    };
    for (mat, thin) in [(outer, 0.0), (lining, 0.0045)] {
        scene.surf("cloak", mat, &sheet, |_, _, i, k| {
            cloth.flat(b, &beneath, i, k, thin)
        });
    }
    b.marks.push(from..scene.vertices.len());
    clasps(scene, b, &cloth);
}
