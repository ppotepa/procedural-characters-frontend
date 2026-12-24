//! A scene as a picture: light, shadow, edges and lines, worked out from the nearest sheet at each point.
use super::light::{banded, brushed, finish, hatched, mixc, ramp, Color, PEN};
use super::math::{add, clamp, dot, mix, step, unit, V3};
use super::raster::Points;
use super::scene::{Hit, Scene, Stuff};
use super::style::{Draw, Edges, Kind, Style};

/// How large a picture is and where the body stands in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    /// Points left under the place where the body stands. The steeper the camera looks down, the further one who lies or
    /// holds a tool reaches below it.
    pub under: usize,
    /// Points to a body's height.
    pub tall: f64,
    /// For a picture of the head: where in it the middle of the head lies, as a share of the height from above.
    pub close: Option<f64>,
}

/// The places on a body that a drawing asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marks {
    pub head: V3,
    pub shoulders: [V3; 2],
    /// How thick the limbs are.
    pub thick: f64,
}

/// Rows of points, four bytes each: red, green, blue and how solid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

/// One point of the picture, from the finer points under it.
#[derive(Clone, Copy, Default)]
struct Dot {
    /// One more than the material; 0: nothing here.
    mat: u16,
    part: u16,
    depth: f32,
    light: f32,
    /// How much of the point is covered.
    full: f32,
    /// The colour averaged over its materials, for smooth pictures.
    color: [f32; 3],
}

/// Draws scenes. It keeps its room between pictures.
#[derive(Default)]
pub struct Painter {
    points: Points,
    lit: Vec<f32>,
    dots: Vec<Dot>,
    dim: Vec<f32>,
    rows: Vec<bool>,
    close: Vec<bool>,
}

/// What the steps of one picture share.
struct Work<'a> {
    scene: &'a Scene,
    style: &'a Style,
    frame: Frame,
    /// Finer points to a side of a point.
    fine: usize,
    /// A point in the measures of the body.
    px: f64,
    light: V3,
    smooth: bool,
    /// The points drawn on: x from, to, y from, to.
    drawn: [usize; 4],
}
impl Work<'_> {
    fn ramp(&self, mat: usize, light: f64) -> Color {
        ramp(&self.scene.materials[mat], light, self.style)
    }
    /// The point beside one, if it lies in the picture.
    fn beside(&self, x: usize, y: usize, a: i32, b: i32) -> Option<usize> {
        let (x, y) = (x as i64 + i64::from(a), y as i64 + i64::from(b));
        let inside =
            x >= 0 && y >= 0 && x < self.frame.width as i64 && y < self.frame.height as i64;
        inside.then(|| y as usize * self.frame.width + x as usize)
    }
    fn all(&self) -> impl Iterator<Item = (usize, usize)> {
        let [x0, x1, y0, y1] = self.drawn;
        (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| (x, y)))
    }
}

impl Painter {
    pub fn paint(
        &mut self,
        scene: &Scene,
        marks: &[Marks],
        style: &Style,
        frame: Frame,
    ) -> Picture {
        let smooth = style.draw == Draw::Smooth;
        let fine = if smooth || frame.tall >= 100.0 { 2 } else { 3 };
        let q = fine as f64;
        let (w, h) = (frame.width * fine, frame.height * fine);
        let scale = frame.tall * q;
        let zero = match (frame.close, marks.first()) {
            (Some(share), Some(m)) => [
                w as f64 / 2.0 - m.head[0] * scale,
                h as f64 * share + m.head[1] * scale,
            ],
            _ => [w as f64 / 2.0, h as f64 - q * frame.under as f64],
        };
        let mut out = Picture {
            width: frame.width,
            height: frame.height,
            rgba: vec![0; frame.width * frame.height * 4],
        };
        self.points.raster(scene, w, h, scale, zero);
        if self.points.empty() {
            return out;
        }
        let light = unit([-style.light_x * 0.75, style.light_y * 0.95, 0.95]);
        let drawn = self.points.drawn.map(|x| x / fine);
        let work = Work {
            scene,
            style,
            frame,
            fine,
            px: q / scale,
            light,
            smooth,
            drawn,
        };
        self.light(&work);
        self.gather(&work);
        self.shadow(&work);
        let joints: Vec<[f64; 3]> = if style.edges == Edges::Smart && style.joint > 0.0 {
            let open = |m: &Marks| (0.05 * m.thick * style.joint / work.px).powi(2);
            let at = |p: V3, r: f64| {
                [
                    (zero[0] + p[0] * scale) / q,
                    (zero[1] - p[1] * scale) / q,
                    r,
                ]
            };
            marks
                .iter()
                .flat_map(|m| m.shoulders.map(|p| at(p, open(m))))
                .collect()
        } else {
            Vec::new()
        };
        self.color(&work, &joints, &mut out);
        out
    }

    /// How light each finer point is, with what is drawn on its material.
    fn light(&mut self, work: &Work) {
        let (points, style, l) = (&mut self.points, work.style, work.light);
        let half = unit(add(l, [0.0, 0.0, 1.0]));
        self.lit.resize(points.depth.len(), 0.0);
        let [_, _, y0, y1] = points.drawn;
        for i in y0 * points.width..(y1 + 1) * points.width {
            if !points.filled(i) {
                continue;
            }
            let [mut x, mut y, mut z] = unit(points.slope[i].map(f64::from));
            let mut inner = 1.0;
            if z < 0.0 {
                // the inside of a sheet
                if z < -0.3 {
                    inner = 0.55;
                }
                (x, y, z) = (-x, -y, -z);
            }
            let mut hit = Hit {
                mat: points.mat[i] as usize,
                light: 0.0,
            };
            if let Some(drawing) = &work.scene.materials[hit.mat].drawing {
                let [u, v] = points.on[i];
                drawing(f64::from(u), f64::from(v), &mut hit);
                points.mat[i] = hit.mat as u16;
            }
            let stuff = work.scene.materials[hit.mat].stuff;
            let light = if style.kind == Kind::Flat {
                // a flat picture has colour and grain but no light on it
                if stuff == Stuff::Metal {
                    0.74
                } else {
                    0.66
                }
            } else {
                let (d, s) = (dot([x, y, z], l), dot([x, y, z], half).max(0.0));
                let mut to = if stuff == Stuff::Metal {
                    let (up, side) = (2.0 * z * y, 2.0 * z * x);
                    let dark = (up - side * 0.2 + 0.22) / 0.13;
                    0.3 + 0.42 * step(-0.25, 0.35, up - side * 0.25) - 0.3 * (-dark * dark).exp()
                        + 0.75 * style.shine * s.powi(22)
                        + 0.12 * d
                } else {
                    let plain = 0.2 + 0.56 * ((d + 0.22) / 1.22).max(0.0) + 0.07 * y;
                    plain
                        + match stuff {
                            Stuff::Hair => 0.3 * style.shine * s.powi(16),
                            Stuff::Leather => 0.2 * style.shine * s.powi(12),
                            Stuff::Skin => 0.05 + 0.1 * style.shine * s.powi(10),
                            _ => 0.0,
                        }
                };
                if style.rim > 0.0 {
                    to += style.rim * (1.0 - z).powf(2.5) * step(-0.5, 0.6, x * 0.8 + y * 0.6);
                }
                to
            };
            self.lit[i] = ((light + hit.light * style.texture) * inner) as f32;
        }
    }

    /// Finer points become points. They vote for a material; a smooth picture also averages their colours.
    fn gather(&mut self, work: &Work) {
        let (points, lit, fine) = (&self.points, &self.lit, work.fine);
        self.dots.clear();
        self.dots
            .resize(work.frame.width * work.frame.height, Dot::default());
        /// One material under a point.
        #[derive(Clone, Copy, Default)]
        struct Vote {
            mat: u16,
            count: f32,
            weight: f32,
            light: f32,
        }
        for (x, y) in work.all() {
            let mut votes = [Vote::default(); 9];
            let (mut kinds, mut n) = (0, 0.0_f32);
            let under = || {
                (0..fine * fine).map(|k| (y * fine + k / fine) * points.width + x * fine + k % fine)
            };
            let mut nearest = usize::MAX;
            for i in under().filter(|i| points.filled(*i)) {
                n += 1.0;
                let mat = points.mat[i];
                let at = votes[..kinds]
                    .iter()
                    .position(|v| v.mat == mat)
                    .unwrap_or_else(|| {
                        votes[kinds].mat = mat;
                        kinds += 1;
                        kinds - 1
                    });
                votes[at].count += 1.0;
                votes[at].weight += work.scene.materials[mat as usize].weight;
                votes[at].light += lit[i];
                if nearest == usize::MAX || points.depth[i] > points.depth[nearest] {
                    nearest = i;
                }
            }
            let all = (fine * fine) as f32;
            if n * 2.0 < all && !(work.smooth && n > 0.0) {
                continue;
            }
            let votes = &votes[..kinds];
            let best = votes
                .iter()
                .fold(votes[0], |a, b| if b.weight > a.weight { *b } else { a });
            let mut dot = Dot {
                mat: best.mat + 1,
                light: best.light / best.count,
                full: n / all,
                ..Dot::default()
            };
            dot.part = points.part[nearest];
            for i in under().filter(|i| points.filled(*i) && points.mat[*i] == best.mat) {
                dot.depth += points.depth[i] / best.count;
                dot.part = points.part[i];
            }
            if work.smooth {
                for v in votes {
                    let c = work.ramp(v.mat as usize, f64::from(v.light / v.count));
                    for (to, c) in dot.color.iter_mut().zip(c) {
                        *to += c as f32 * v.count / n;
                    }
                }
            }
            self.dots[y * work.frame.width + x] = dot;
        }
    }

    /// What stands between a place and the light, and how deep it lies among its neighbours.
    fn shadow(&mut self, work: &Work) {
        let (style, dots, px, l) = (work.style, &self.dots, work.px, work.light);
        self.dim.clear();
        self.dim.resize(dots.len(), 1.0);
        if style.kind == Kind::Flat || (style.cast == 0.0 && style.corners == 0.0) {
            return;
        }
        let way: [(i32, i32, f32); 11] = std::array::from_fn(|k| {
            let s = 0.007 * (k + 1) as f64 + 0.0009 * ((k + 1) * (k + 1)) as f64;
            (
                (l[0] * s / px).round() as i32,
                (-l[1] * s / px).round() as i32,
                (l[2] * s) as f32,
            )
        });
        let ring = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
        ];
        let radii = [
            (0.013 / px).round().max(1.0) as i32,
            (0.032 / px).round().max(2.0) as i32,
        ];
        let depth = |i: usize| {
            if dots[i].mat == 0 {
                -9.0
            } else {
                dots[i].depth
            }
        };
        for (x, y) in work.all() {
            let i = y * work.frame.width + x;
            if dots[i].mat == 0 {
                continue;
            }
            let z = dots[i].depth;
            let (mut cast, mut deep) = (0.0, 0.0);
            if style.cast > 0.0 {
                for (k, (a, b, up)) in way.iter().enumerate() {
                    let Some(at) = work.beside(x, y, *a, *b) else {
                        break;
                    };
                    let over = depth(at) - (z + up);
                    if over > 0.006 && over < 0.16 {
                        cast = 1.0 - (k + 1) as f64 / 18.0;
                        break;
                    }
                }
            }
            if style.corners > 0.0 {
                for r in radii {
                    for at in ring
                        .iter()
                        .filter_map(|(a, b)| work.beside(x, y, a * r, b * r))
                    {
                        let over = f64::from(depth(at) - z);
                        if over > 0.004 {
                            deep += 0.0625
                                * (over / 0.03).min(1.0)
                                * if over > 0.2 { 0.3 } else { 1.0 };
                        }
                    }
                }
            }
            self.dim[i] =
                ((1.0 - 0.5 * style.cast * cast) * (1.0 - 0.62 * style.corners * deep)) as f32;
        }
    }

    /// Marks the points that have something solid within `reach`: by rows, then by columns.
    fn near(&mut self, work: &Work, reach: usize) {
        let (w, h) = (work.frame.width, work.frame.height);
        let [x0, x1, y0, y1] = work.drawn;
        for to in [&mut self.rows, &mut self.close] {
            to.clear();
            to.resize(w * h, false);
        }
        let solid = |i: usize| self.dots[i].mat > 0 && !(work.smooth && self.dots[i].full < 1.0);
        for y in y0..=y1 {
            for x in (x0..=x1).filter(|x| solid(y * w + x)) {
                self.rows[y * w + x.saturating_sub(reach)..=y * w + (x + reach).min(w - 1)]
                    .fill(true);
            }
        }
        for y in y0..=y1 {
            for x in x0.saturating_sub(reach)..=(x1 + reach).min(w - 1) {
                if self.rows[y * w + x] {
                    for b in y.saturating_sub(reach)..=(y + reach).min(h - 1) {
                        self.close[b * w + x] = true;
                    }
                }
            }
        }
    }

    fn color(&mut self, work: &Work, joints: &[[f64; 3]], out: &mut Picture) {
        let (style, w, h) = (work.style, work.frame.width, work.frame.height);
        let near = if work.smooth {
            (0.0036 / work.px).max(0.8)
        } else {
            1.0
        };
        let width = if style.edges == Edges::None {
            0.0
        } else {
            style.outline * near
        };
        let reach = width.ceil() as usize;
        if width > 0.0 {
            self.near(work, reach);
        } else {
            self.close.clear();
            self.close.resize(w * h, false);
        }
        let [x0, x1, y0, y1] = work.drawn;
        for y in y0.saturating_sub(reach)..=(y1 + reach).min(h - 1) {
            for x in x0.saturating_sub(reach)..=(x1 + reach).min(w - 1) {
                let i = y * w + x;
                let dot = self.dots[i];
                let done = if dot.mat == 0 || (work.smooth && dot.full < 1.0) {
                    if dot.mat == 0 && !self.close[i] {
                        continue;
                    }
                    self.rim(work, x, y, width, reach as i32)
                } else {
                    Some((self.inside(work, joints, x, y), 1.0))
                };
                if let Some((c, solid)) = done {
                    let [r, g, b] = finish(c, style);
                    out.rgba[i * 4..i * 4 + 4].copy_from_slice(&[
                        r,
                        g,
                        b,
                        (solid * 255.0).round() as u8,
                    ]);
                }
            }
        }
    }

    /// A point at the outer edge: the line round the figure, and what of the figure still covers it.
    fn rim(&self, work: &Work, x: usize, y: usize, width: f64, reach: i32) -> Option<(Color, f64)> {
        let (style, i) = (work.style, y * work.frame.width + x);
        let (mut most, mut from) = (0.0, None);
        if self.close[i] {
            for b in -reach..=reach {
                for a in -reach..=reach {
                    if !work.smooth && reach == 1 && a != 0 && b != 0 {
                        continue;
                    }
                    let Some(at) = work.beside(x, y, a, b) else {
                        continue;
                    };
                    if self.dots[at].mat == 0 || (work.smooth && self.dots[at].full < 1.0) {
                        continue;
                    }
                    let far = f64::from(a).hypot(f64::from(b));
                    let k = clamp(width + if work.smooth { 0.5 } else { 1.0 } - far, 0.0, 1.0);
                    if k > most {
                        (most, from) = (k, Some(at));
                    }
                }
            }
        }
        let line = from.map(|at| {
            let dark = banded(0.62 - 0.62 * style.outer_dark * style.contrast, 0, 0, style);
            let c = mixc(
                work.ramp(self.dots[at].mat as usize - 1, dark),
                PEN,
                style.ink,
            );
            (c, if work.smooth { most } else { width.min(1.0) })
        });
        let dot = self.dots[i];
        if dot.mat == 0 {
            return line;
        }
        let (own, full) = (dot.color.map(f64::from), f64::from(dot.full));
        Some(match line {
            Some((c, solid)) => {
                let own = own.map(|x| x * f64::from(self.dim[i]));
                (mixc(c, own, full * 0.6), solid.max(full))
            }
            None => (own, full),
        })
    }

    /// How dark the line is where parts meet.
    fn seam(&self, work: &Work, joints: &[[f64; 3]], x: usize, y: usize) -> f64 {
        let (style, dot) = (work.style, self.dots[y * work.frame.width + x]);
        if matches!(style.edges, Edges::None | Edges::Outer) {
            return 0.0;
        }
        let mut line: f64 = 0.0;
        for at in [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .filter_map(|(a, b)| work.beside(x, y, *a, *b))
        {
            let next = self.dots[at];
            if next.mat == 0 {
                continue;
            }
            let over = f64::from(next.depth - dot.depth);
            let meets = next.part != dot.part && over > 0.0;
            let open = |j: &[f64; 3]| (x as f64 - j[0]).powi(2) + (y as f64 - j[1]).powi(2) < j[2];
            line = line.max(match style.edges {
                Edges::All if meets => style.outer_dark,
                Edges::Mixed if meets => style.inner_dark,
                Edges::Smart if over > style.step => style.inner_dark * 1.7,
                Edges::Smart if meets && !joints.iter().any(open) => style.inner_dark * 0.75,
                _ => 0.0,
            });
        }
        (line * style.inner.min(1.0) * if work.smooth { 0.8 } else { 1.0 }).min(0.95)
    }

    fn inside(&self, work: &Work, joints: &[[f64; 3]], x: usize, y: usize) -> Color {
        let (style, i, fine) = (work.style, y * work.frame.width + x, work.fine);
        let dot = self.dots[i];
        let mat = dot.mat as usize - 1;
        let line = self.seam(work, joints, x, y);
        let light = f64::from(dot.light) * f64::from(self.dim[i]);
        let lines = if style.hatch > 0.0 {
            let at = (y * fine + fine / 2) * self.points.width + x * fine + fine / 2;
            let dark = clamp((0.66 - light) * 2.1 * style.hatch.max(1.0), 0.0, 1.0);
            let stuff = work.scene.materials[mat].stuff;
            style.hatch.min(1.0) * hatched(&self.points, at, dark, work.px, stuff, style)
        } else {
            0.0
        };
        let toned = brushed(0.62 + (light - 0.62) * style.contrast, x, y, work.px, style);
        let l = banded(toned, x, y, style) * (1.0 - line);
        let mut c = work.ramp(mat, l);
        if work.smooth {
            let base = work.ramp(
                mat,
                if dot.light == 0.0 {
                    1.0
                } else {
                    f64::from(dot.light)
                },
            );
            c = std::array::from_fn(|k| {
                clamp(
                    f64::from(dot.color[k]) * (c[k] + 4.0) / (base[k] + 4.0),
                    0.0,
                    255.0,
                )
            });
        }
        if style.paper > 0.0 {
            c = mixc(c, [242.0, 234.0, 216.0], style.paper * step(0.08, 0.55, l));
        }
        c = mixc(c, PEN, (style.ink * line * 1.25).min(1.0));
        if lines > 0.0 {
            let own = work.ramp(mat, 0.12);
            c = std::array::from_fn(|k| {
                mix(
                    c[k],
                    mix([24.0, 18.0, 26.0][k], own[k], style.hatch_hue),
                    lines * 0.88,
                )
            });
        }
        c
    }
}
