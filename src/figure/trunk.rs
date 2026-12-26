//! The trunk: one cloth from the neck to the hem, and the layers that lie on it.
use super::cloth::{lifted, reach, ridge, taut, Row};
use super::clothes::{Belt, Clothes};
use super::math::{
    add, app, bump, clamp, dot, len, mix, mixv, mul, noise, step, sub, unit, Curve, RAD, ROUND, V3,
};
use super::pose::{Skeleton, L, R};
use super::scene::{Scene, Sheet, Vertex};
use super::style::Style;
use std::ops::Range;

/// Height in trunk lengths above the hips (neck 1, chest 0.52, waist 0.1); half width, half depth, how far forward.
///
/// The ribs are narrower than the shoulders, which the arms bring with them.
const TRUNK: Curve<4, 15> = Curve([
    [1.09, 0.036, 0.036, -0.008],
    [1.05, 0.048, 0.041, -0.008],
    [1.01, 0.071, 0.046, -0.007],
    [0.965, 0.09, 0.051, -0.005],
    [0.9, 0.099, 0.057, -0.002],
    [0.75, 0.094, 0.066, 0.003],
    [0.56, 0.087, 0.064, 0.003],
    [0.36, 0.08, 0.057, 0.001],
    [0.2, 0.079, 0.056, 0.0],
    [0.05, 0.088, 0.064, -0.002],
    [-0.1, 0.094, 0.07, -0.003],
    [-0.26, 0.096, 0.071, -0.002],
    [-0.6, 0.1, 0.075, 0.0],
    [-1.0, 0.106, 0.082, 0.0],
    [-1.7, 0.12, 0.095, 0.0],
]);
/// Columns of the cloth, and how much of its width it keeps from row to row where it falls back below a raised knee.
const COLS: usize = 40;
const FALL: f64 = 0.945;
/// The height of the belt.
pub const BELT: f64 = 0.09;

/// The middle of the trunk at a height in trunk lengths above the hips; below them it hangs down.
pub fn axis(k: &Skeleton, up: V3, y: f64) -> V3 {
    let (j, f, t) = (&k.j, &k.f, k.m.trunk);
    if y >= 0.52 {
        add(j.chest, app(&f.chest, [0.0, (y - 0.52) * t, 0.0]))
    } else if y >= 0.12 {
        mixv(j.spine, j.chest, (y - 0.12) / 0.4)
    } else if y >= 0.0 {
        mixv(j.pelvis, j.spine, y / 0.12)
    } else {
        add(j.pelvis, mul(up, y * t))
    }
}
/// Which way is across and which is forward at that height.
pub fn frame(k: &Skeleton, y: f64) -> [V3; 2] {
    let (f, a, b) = (&k.f, step(0.0, 0.24, y), step(0.36, 0.68, y));
    [0, 2].map(|i| unit(mixv(mixv(f.pelvis[i], f.spine[i], a), f.chest[i], b)))
}

/// Below the hips the heights of what is cut belong to the leg: the same height for legs of the usual length.
pub fn own(k: &Skeleton, y: f64) -> f64 {
    if y < 0.0 {
        y / k.m.fall
    } else {
        y
    }
}

/// What the cloth of the trunk is made for.
pub struct Wearer<'a> {
    pub style: &'a Style,
    pub build: f64,
    pub age: f64,
    /// The person's own bust (0 to 1) and waist (1 is plain).
    pub bust: f64,
    pub waist: f64,
    pub walks: bool,
    /// Half the thickness of the neck, and the two ends of its middle line.
    pub throat: f64,
    pub nape: [V3; 2],
    pub k: &'a Skeleton,
    /// A moment ago: loose cloth is still on its way from there.
    pub past: &'a Skeleton,
    pub up: V3,
    /// How far the body has been laid down, and the way up from the ground.
    pub down: f64,
    pub ground: V3,
    /// The time in the cycle, in radians.
    pub beat: f64,
}
/// How low the hem hangs on this body.
pub fn hem_of(clothes: &Clothes, k: &Skeleton) -> f64 {
    (clothes.hem * k.m.fall).max(-(k.m.hip_y - 0.03) / k.m.trunk)
}

/// The cloth of the trunk, and what lies on it later.
#[derive(Clone, Debug, Default)]
pub struct Trunk {
    pub hem: f64,
    /// The heights of its rows, from the neck down.
    pub ys: Vec<f64>,
    /// Its place among the vertices of the scene.
    pub range: Range<usize>,
    /// What lies on it reads the cloth from here; after `cover` with the beginning of the sleeves.
    sheet: Vec<Vertex>,
    rows: Vec<Row>,
    /// How far the front of the neckline is below the rest of it, and which way.
    dip: V3,
}

impl Trunk {
    /// `limbs`: the legs, which push the skirt out.
    pub fn new(
        scene: &mut Scene,
        who: &Wearer,
        clothes: &Clothes,
        mat: usize,
        limbs: &[Range<usize>],
    ) -> Self {
        let hem = hem_of(clothes, who.k);
        let mut ys = Vec::new();
        let mut y = 1.075;
        while y > -0.02 {
            ys.push(y);
            y -= if y > 0.84 { 0.03 } else { 0.045 } / scene.fine;
        }
        let m = (-hem / (0.062 / scene.fine) + 0.5).floor().max(4.0) as usize;
        ys.extend((0..=m).map(|i| mix(-0.03, hem, i as f64 / m as f64)));
        let mut rows: Vec<Row> = Folds::new(who, clothes, hem).rows(&ys);
        // on one who lies, a skirt sinks down on the legs
        for q in &mut rows {
            let k = 0.75 * who.down * step(BELT - 0.07, -0.4, own(who.k, q.y));
            for (r, way) in q.r.iter_mut().zip(&q.dirs) {
                *r *= 1.0 - k * dot(*way, who.ground).max(0.0);
            }
        }
        let from = rows.iter().position(|q| q.y < 0.4).unwrap_or(0);
        rest_on(scene, &mut rows[from..], limbs, who);
        if who.down > 0.0 && who.down < 1.0 {
            fall_from(&mut rows, step(0.0, 0.15, who.down * (1.0 - who.down)));
        }
        let mut trunk = Self {
            hem,
            ys,
            rows,
            dip: mul(who.up, -who.style.neckline * who.k.m.trunk),
            ..Self::default()
        };
        trunk.range = trunk.sew(scene, mat);
        trunk
    }

    /// Makes the cloth of the rows as they are, and reads from it from now on.
    fn sew(&mut self, scene: &mut Scene, mat: usize) -> Range<usize> {
        let cols = (0..=COLS).map(|k| (k * 360 / COLS) as f64 - 180.0);
        let sheet = Sheet {
            rows_at: Some(self.ys.clone()),
            cols_at: Some(cols.collect()),
            ..Sheet::new(0.0, 0.0)
        };
        let start = scene.surf("trunk", mat, &sheet, |_, _, i, k| {
            let (q, e) = (&self.rows[i], k % COLS);
            let round = e as f64 * ROUND / COLS as f64 - std::f64::consts::PI;
            let front = (0.5 + 0.5 * round.cos()).powi(2);
            let low = front * step(0.9, 1.075, q.y);
            add(add(q.c, mul(q.dirs[e], q.r[e])), mul(self.dip, low))
        });
        let range = start..scene.vertices.len();
        self.sheet = scene.vertices[range.clone()].to_vec();
        range
    }

    /// What lies on the shoulders lies on the trunk and on the beginning of the sleeves together: one sheet over both,
    /// which is not drawn. `up` is the way of the chest, `most` how much of a sleeve belongs to it.
    pub fn cover(
        &mut self,
        scene: &mut Scene,
        mat: usize,
        sleeves: &[Range<usize>],
        up: V3,
        most: f64,
    ) -> Range<usize> {
        let high: Vec<f64> = self.rows.iter().map(|q| dot(q.c, up)).collect();
        let last = self.rows.partition_point(|q| q.y >= 0.7);
        let mut far = vec![[0.0_f32; COLS]; last];
        for v in sleeves.iter().flat_map(|r| &scene.vertices[r.clone()]) {
            if f64::from(v.on[1]) > most {
                continue;
            }
            let p = v.place();
            let h = dot(p, up);
            for i in (0..last).filter(|i| high[*i] <= h) {
                let (x, z) = self.rows[i].flat(p);
                let k = ((x.atan2(z) / ROUND + 0.5) * COLS as f64).floor() as usize;
                let r = (x.hypot(z) + 0.0015) as f32;
                for c in [k % COLS, (k + 1) % COLS] {
                    far[i][c] = far[i][c].max(r);
                }
            }
        }
        for (row, far) in self.rows.iter_mut().zip(&far) {
            let much = step(0.72, 0.82, row.y);
            for (r, far) in row.r.iter_mut().zip(far) {
                *r = mix(*r, r.max(f64::from(*far)), much);
            }
        }
        let drawn = scene.triangles.len();
        let range = self.sew(scene, mat);
        scene.triangles.truncate(drawn);
        range
    }

    /// The place on the cloth and its slope there, at an angle in degrees (0 is the front) and a height.
    pub fn at(&self, a: f64, y: f64) -> [V3; 2] {
        let nc = COLS + 1;
        let x = (a + 180.0).rem_euclid(360.0) / 360.0 * COLS as f64;
        let k = (x.floor() as usize).min(COLS - 1);
        let x = x - k as f64;
        let last = self.ys.len() - 1;
        let y = clamp(y, self.ys[last], self.ys[0]);
        let i = self.ys.partition_point(|q| *q >= y).clamp(1, last) - 1;
        let gap = self.ys[i] - self.ys[i + 1];
        let t = (self.ys[i] - y) / if gap == 0.0 { 1.0 } else { gap };
        let of = |get: fn(&Vertex) -> [f32; 3]| {
            let [p, q, r, s] =
                [0, 1, nc, nc + 1].map(|e| get(&self.sheet[i * nc + k + e]).map(f64::from));
            mixv(mixv(p, q, x), mixv(r, s, x), t)
        };
        [of(|v| v.at), unit(of(|v| v.slope))]
    }

    /// A layer on the cloth: it keeps the rows and columns of what is under it, so the two cannot cross. `a` and `y`
    /// are from, to (y from above); `lift` is how far it stands off; `soft` how far its edges come down (1: wholly).
    #[allow(clippy::too_many_arguments)]
    pub fn layer(
        &self,
        scene: &mut Scene,
        name: &str,
        mat: usize,
        [a0, a1]: [f64; 2],
        [y0, y1]: [f64; 2],
        soft: f64,
        lift: impl Fn(f64, f64) -> f64,
    ) -> usize {
        let tall = y0 - y1 > 0.06;
        let mut rows_at = vec![y0];
        rows_at.extend(tall.then_some(y0 - 0.012));
        rows_at.extend(
            self.ys
                .iter()
                .filter(|y| **y < y0 - 0.014 && **y > y1 + 0.014),
        );
        rows_at.extend(tall.then_some(y1 + 0.012));
        rows_at.push(y1);
        let wide = 360.0 / COLS as f64;
        let mut cols_at = vec![a0];
        let mut k = ((a0 + 0.5) / wide).ceil();
        while k * wide < a1 - 0.5 {
            cols_at.push(k * wide);
            k += 1.0;
        }
        cols_at.push(a1);
        if a1 - a0 < 359.0 {
            cols_at.insert(1, (a0 + 1.5).min((a0 + cols_at[1]) / 2.0));
            let n = cols_at.len();
            cols_at.insert(n - 1, (a1 - 1.5).max((a1 + cols_at[n - 2]) / 2.0));
        }
        let round = a1 - a0 >= 359.9;
        let sheet = Sheet {
            a: [a0, a1],
            rows_at: Some(rows_at),
            cols_at: Some(cols_at),
            ..Sheet::new(0.0, 0.0)
        };
        scene.surf(name, mat, &sheet, |y, a, _, _| {
            let a = a / RAD;
            let [p, n] = self.at(a, y);
            let edge = (y - y0).abs().min((y - y1).abs()) / 0.012;
            let side = if round {
                1.0
            } else {
                (a - a0).min(a1 - a) / 1.5
            };
            let e = soft * edge.min(side).min(1.0);
            add(p, mul(n, lift(a, y) * (1.0 - soft + e.max(0.2 * soft))))
        })
    }

    /// A strap on the cloth through places: angle, height, and how much further it stands off there.
    #[allow(clippy::too_many_arguments)]
    pub fn strap(
        &self,
        scene: &mut Scene,
        name: &str,
        mat: usize,
        places: &[V3],
        width: f64,
        lift: f64,
        id: f64,
    ) {
        let (pts, outs): (Vec<V3>, Vec<V3>) = places
            .iter()
            .map(|[a, y, more]| {
                let [p, n] = self.at(*a, *y);
                (add(p, mul(n, lift + more)), n)
            })
            .unzip();
        scene.lock(name, mat, &pts, &outs, |_| width, id, 0.16);
    }
}

/// How much wider cloth over raised thighs grows at most, for each length down.
const STEEPEST: f64 = 0.9;

/// The cloth rests on what is beneath it, and falls back below a raised knee.
fn rest_on(scene: &Scene, part: &mut [Row], limbs: &[Range<usize>], who: &Wearer) {
    let limbs: Vec<_> = limbs.iter().map(|r| (r.clone(), 9.0)).collect();
    // a raised thigh lies under the skirt, it does not push the belt out
    let cap = |y: f64| {
        let [wide, deep, _] = TRUNK.at::<3>(y.max(0.0));
        let body = wide.max(deep) * who.k.m.w * 1.12 + 0.12;
        mix(0.5, body, step(-0.07, 0.03, y))
    };
    let mut need = reach(scene, &limbs, part, who.up, cap, true);
    if let Some(from) = part.iter().position(|q| q.y < 0.03) {
        lifted(part, &mut need, from);
    }
    for (i, row) in part.iter_mut().enumerate() {
        let (before, rest) = need.split_at_mut(i);
        let n = &mut rest[0];
        for r in n.iter_mut().filter(|r| **r > 0.0) {
            *r = f64::from((*r + 0.0065) as f32);
        }
        taut(n, COLS, true);
        let above = before.last().filter(|_| row.y < -0.1);
        for k in 0..COLS {
            if let Some(above) = above {
                n[k] = n[k].max(above[k] * FALL);
            }
            row.r[k] = row.r[k].max(n[k] + row.fold[k].max(0.0));
        }
    }
}

/// On one who crouches on the way down to lie, or up again, the cloth goes from the chest to the raised thighs in one
/// slope; it does not lie on them as on a shelf. `much` of it is done.
fn fall_from(rows: &mut [Row], much: f64) {
    for i in (0..rows.len() - 1).rev().filter(|i| *i > 0) {
        let (above, below) = rows.split_at_mut(i + 1);
        let (row, next) = (&mut above[i], &below[0]);
        if row.y > 0.75 {
            break;
        }
        let far = len(sub(row.c, next.c)) * STEEPEST;
        for (r, under) in row.r.iter_mut().zip(&next.r) {
            *r = mix(*r, r.max(under - far), much);
        }
    }
}

/// The top of the trunk seen from the front: one straight slope from the side of the neck to the shoulder.
#[derive(Clone, Copy)]
struct Slope {
    /// The height where the slope meets the neck, and the half width there.
    top: f64,
    neck: f64,
    /// The height of the point of the shoulder, over the joint.
    point: f64,
    /// How much wider it grows for each trunk length down.
    out: f64,
}

/// How far the top of a sleeve is over the shoulder joint, for limbs of the usual thickness.
const OVER_JOINT: f64 = 0.022;
/// How much higher the collar lies than the cloth it is sewn on.
const COLLAR: f64 = 0.006;
/// How far from the chest to the point of the shoulder the point's width is held.
const HELD: f64 = 0.5;
/// What the cloth stands off the body.
const OFF: f64 = 0.003;

impl Slope {
    fn new(who: &Wearer) -> Option<Self> {
        let (m, angle) = (&who.k.m, who.style.slope);
        if angle <= 0.0 {
            return None;
        }
        let [joint, up, _] = m.socket(1.0);
        let point = 0.52 + (up + OVER_JOINT * m.thick) / m.trunk;
        let neck = who.throat + 0.001;
        let fall = (angle * RAD).tan();
        // what is seen beside the neck is the collar, so the cloth under it starts that much lower
        let top = point + ((joint - neck).max(0.0) * fall - COLLAR) / m.trunk;
        Some(Self {
            top: clamp(top, 1.0, 1.1),
            neck,
            point,
            out: m.trunk / fall,
        })
    }
    /// The height in the body of a row of the sheet: the rows near the neck move with the top of the slope.
    fn height(&self, y: f64) -> f64 {
        if y <= 0.9 {
            y
        } else {
            0.9 + (y - 0.9) * (self.top - 0.9) / 0.175
        }
    }
    /// The half width the slope asks for at a height; below the point it goes over into `under`.
    fn half(&self, h: f64, under: f64) -> f64 {
        let at = |h: f64| self.neck + (self.top - h).max(0.0) * self.out;
        if h >= self.point {
            at(h)
        } else {
            // the point is held some way down: the rows are far apart and would cut the corner off
            let held = mix(0.9, self.point, HELD);
            mix(under, at(self.point), step(0.9, held, h))
        }
    }
}

/// The shape of the cloth before it touches anything.
struct Folds<'a> {
    who: &'a Wearer<'a>,
    clothes: &'a Clothes,
    much: f64,
    fat: f64,
    old: f64,
    /// How far the hem lags behind, and how it sways.
    slip: V3,
    sway: f64,
    /// When the body sinks, a long hem comes to rest on the ground: the cloth below the belt draws together by this.
    short: f64,
    waist: f64,
    slope: Option<Slope>,
}
impl<'a> Folds<'a> {
    fn new(who: &'a Wearer, clothes: &'a Clothes, hem: f64) -> Self {
        let legs = |k: &Skeleton| {
            let j = &k.j;
            mul(
                add(add(j.knee[L], j.knee[R]), add(j.foot[L], j.foot[R])),
                0.25,
            )
        };
        let late = who.style.drag;
        let waist = dot(axis(who.k, who.up, BELT), who.up);
        let drop = waist - dot(axis(who.k, who.up, hem), who.up);
        Self {
            who,
            clothes,
            much: who.style.folds * if clothes.stiff() { 0.25 } else { 1.0 },
            fat: clamp(who.build - 1.0, -0.2, 0.5),
            old: step(45.0, 80.0, who.age),
            slip: mul(sub(legs(who.past), legs(who.k)), 0.5 * late),
            sway: who.style.wind * if who.walks { 0.7 } else { 0.3 },
            short: if drop > 0.0 {
                clamp((waist - 0.028) / drop, 0.4, 1.0)
            } else {
                1.0
            },
            waist,
            slope: Slope::new(who),
        }
    }

    fn rows(&self, ys: &[f64]) -> Vec<Row> {
        ys.iter().map(|y| self.row(*y)).collect()
    }

    fn row(&self, real: f64) -> Row {
        let (who, clothes) = (self.who, self.clothes);
        let y = own(who.k, real);
        let (up, w) = (who.up, who.k.m.w);
        let hang = if clothes.stiff() {
            0.0
        } else {
            step(BELT, -1.0, y)
        };
        let high = self.slope.map_or(real, |s| s.height(real));
        let mut c = axis(who.k, up, high);
        let [mut ax, mut az] = frame(who.k, real);
        if y < BELT && self.short < 1.0 {
            c = add(
                c,
                mul(up, (self.waist - dot(c, up)).max(0.0) * (1.0 - self.short)),
            );
        }
        if hang > 0.0 {
            c = add(c, mul(sub(self.slip, mul(up, dot(self.slip, up))), hang));
            let g = (who.style.drag * 0.9).min(1.0) * hang;
            ax = unit(mixv(ax, who.past.f.pelvis[0], g));
            az = unit(mixv(az, who.past.f.pelvis[2], g));
        }
        let [wide, deep, ahead] = TRUNK.at::<3>(y);
        let m = &who.k.m;
        // a waist of one's own draws the trunk in between ribs and hips, at the sides more than before and behind
        let narrow = bump(y - 0.2, 0.22);
        // the ribs of a stout body are wider than its joints, but by less than it is deeper
        let ribs = mix(1.0, m.ribs(), step(0.2, 0.45, y));
        let mut wide = wide
            * mix(m.wide / w, 1.0, step(-0.1, 0.3, y))
            * mix(ribs, m.broad / w, step(0.45, 0.9, y))
            * mix(1.0, who.waist, narrow);
        let mut deep = deep * mix(1.0, 0.5 + 0.5 * who.waist, narrow);
        let mut middle = add(c, mul(az, ahead * w));
        if let Some(s) = self.slope.filter(|_| high > 0.9) {
            let under = TRUNK.at::<3>(high)[0] * m.broad;
            wide = mix(wide, (s.half(high, under) - OFF) / w, step(0.9, 0.95, high));
            // the cloth goes round the neck, wherever that leans
            let round = step(0.9, s.top, high);
            deep = mix(deep, deep.max((s.neck - OFF) / w), round);
            let [a, b] = who.nape;
            let rise = dot(sub(b, a), up);
            let t = if rise.abs() > 1e-6 {
                clamp(dot(sub(c, a), up) / rise, 0.0, 1.0)
            } else {
                0.0
            };
            middle = mixv(middle, mixv(a, b, t), round);
        }
        let grow = if y < BELT {
            1.0 + (clothes.wide - 1.0) * step(BELT, -0.5, y)
        } else {
            1.0
        };
        let power = mix(1.0, 0.86, step(0.3, 0.7, y));
        let bent = |x: f64| x.signum() * x.abs().powf(power);
        let mut row = Row {
            y: real,
            c: middle,
            x: ax,
            z: az,
            ..Row::default()
        };
        for k in 0..COLS {
            let a = k as f64 * ROUND / COLS as f64 - std::f64::consts::PI;
            let (x, z) = (
                bent(a.sin()) * wide * w * grow,
                bent(a.cos()) * deep * w * grow,
            );
            let l = x.hypot(z);
            row.dirs.push(add(mul(ax, x / l), mul(az, z / l)));
            let (rise, fold) = self.rise(a / RAD, y, hang);
            let fold = f64::from(fold as f32);
            row.fold.push(fold);
            row.r.push(l + rise + fold);
        }
        row
    }

    /// How far the body under the cloth and the cloth itself stand out, and the depth of the fold that hangs there.
    fn rise(&self, a: f64, y: f64, hang: f64) -> (f64, f64) {
        let (clothes, d) = (self.clothes, a.abs());
        let mut e = 0.0064 * bump(d - 30.0, 24.0) * bump(y - 0.74, 0.16)
            - 0.004 * bump(d, 9.0) * bump(y - 0.72, 0.2)
            + 0.005 * bump(d - 148.0, 20.0) * bump(y - 0.74, 0.18)
            - 0.006 * bump(d - 180.0, 12.0) * bump(y - 0.5, 0.4)
            + 0.011 * bump(d - 152.0, 24.0) * bump(y + 0.12, 0.17)
            + (0.05 * self.fat.max(0.0) + 0.012 * self.old) * bump(d, 55.0) * bump(y - 0.2, 0.24);
        if clothes.stiff() {
            e += 0.022 * bump(d, 48.0) * bump(y - 0.6, 0.24)
                + 0.008 * bump(d, 7.0) * bump(y - 0.55, 0.3)
                - 0.006 * bump(y - 0.2, 0.08)
                + 0.012 * step(0.12, -0.3, y);
        }
        // the person's own, and no less than what a gown is cut with
        if clothes.bust || self.who.bust > 0.3 {
            let cut = if clothes.bust { 0.4375 } else { 0.0 };
            e += (0.01 + 0.016 * self.who.bust.max(cut))
                * bump(d - 27.0, 19.0)
                * bump(y - 0.66, 0.11);
        }
        e *= self.who.k.m.w;
        if clothes.stiff() {
            return (e, 0.0);
        }
        e += 0.003;
        if clothes.belt != Belt::None {
            let blouse = if y > BELT {
                0.011 * bump(y - BELT - 0.085, 0.06)
            } else {
                0.0
            };
            e += blouse - 0.004 * bump(y - BELT, 0.035);
        }
        if y > BELT {
            let side = if a > 0.0 { 1.0 } else { -1.0 };
            let crease = ridge(noise(
                a * 0.034 + side * (y - 0.5) * 1.4 + 20.0,
                y * 1.5 + 3.0,
            )) - 0.35;
            let much = 0.35
                + 0.65 * bump(y - 0.22, 0.25)
                + 0.5 * bump(d - 75.0, 28.0) * bump(y - 0.7, 0.2);
            return (e + self.much * 0.0115 * crease * much, 0.0);
        }
        let (g, low) = (step(BELT - 0.02, -0.35, y), clamp(-y / 1.2, 0.0, 1.0));
        let round = a * RAD;
        let v = round * clothes.pipes
            + 2.2 * noise(a * 0.03 + 7.0, y * 0.9)
            + self.sway * hang * (self.who.beat * 2.0 - hang * 3.0 + round).sin();
        let pipe = (0.5 + 0.5 * v.sin()).powf(1.5) - 0.22;
        let deep = 0.005 + 0.02 * g * (0.5 + low).min(1.0);
        (
            e,
            self.much * deep * pipe * (0.55 + 0.9 * noise(a * 0.045, 2.3)),
        )
    }
}
