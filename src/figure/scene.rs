//! Curved sheets, in the measures of a body's height, and what they are made of.
use super::math::{cross, len, mix, mul, RAD, V3};

/// How a material takes the light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Cloth,
    Skin,
    Hair,
    Leather,
    Metal,
}

/// What a drawing on a material changes at one place.
pub struct Hit {
    pub mat: usize,
    pub light: f64,
}

/// What is drawn on a material: called with the place on the sheet (degrees around, share along).
pub type Drawing = Box<dyn Fn(f64, f64, &mut Hit)>;

pub struct Material {
    pub color: [f64; 3],
    pub stuff: Stuff,
    pub drawing: Option<Drawing>,
    /// How much its points count where several materials share one point of the picture.
    pub weight: f32,
}

/// A place, its slope, and its place on the sheet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex {
    pub at: [f32; 3],
    pub slope: [f32; 3],
    pub on: [f32; 2],
}
impl Vertex {
    pub fn place(&self) -> V3 {
        self.at.map(f64::from)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle {
    pub of: [u32; 3],
    pub mat: u16,
    pub part: u16,
}

/// Which stretch of a sheet is made, and where its rows and columns lie if not evenly.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub rows: f64,
    pub cols: f64,
    /// Around, in degrees.
    pub a: [f64; 2],
    /// Along.
    pub v: [f64; 2],
    pub rows_at: Option<Vec<f64>>,
    pub cols_at: Option<Vec<f64>>,
}
impl Sheet {
    pub fn new(rows: f64, cols: f64) -> Self {
        Self {
            rows,
            cols,
            a: [-180.0, 180.0],
            v: [0.0, 1.0],
            rows_at: None,
            cols_at: None,
        }
    }
}

pub struct Scene {
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<Triangle>,
    pub materials: Vec<Material>,
    pub parts: Vec<String>,
    /// The share of the steps of every sheet that is made, for small pictures.
    pub fine: f64,
    /// Set before the names of parts, so that two people do not share any.
    pub prefix: String,
}

impl Scene {
    pub fn new(fine: f64) -> Self {
        Self {
            vertices: Vec::new(),
            triangles: Vec::new(),
            materials: Vec::new(),
            parts: Vec::new(),
            fine,
            prefix: String::new(),
        }
    }

    pub fn material(&mut self, color: [f64; 3], stuff: Stuff, drawing: Option<Drawing>) -> usize {
        self.materials.push(Material {
            color,
            stuff,
            drawing,
            weight: 1.0,
        });
        self.materials.len() - 1
    }

    pub fn part(&mut self, name: &str) -> u16 {
        let name = format!("{}{name}", self.prefix);
        let found = self
            .parts
            .iter()
            .position(|p| *p == name)
            .unwrap_or_else(|| {
                self.parts.push(name);
                self.parts.len() - 1
            });
        found as u16
    }

    pub fn tri(&mut self, of: [usize; 3], mat: usize, part: u16) {
        self.triangles.push(Triangle {
            of: of.map(|i| i as u32),
            mat: mat as u16,
            part,
        });
    }

    /// A sheet given by a function of the share along and the angle around in radians (and the row and column).
    /// Returns its first vertex; rows follow each other, each of the same number of columns.
    pub fn surf(
        &mut self,
        name: &str,
        mat: usize,
        sheet: &Sheet,
        mut place: impl FnMut(f64, f64, usize, usize) -> V3,
    ) -> usize {
        let steps = |least: f64, n: f64| (n * self.fine).round().max(least) as usize;
        let nr = sheet
            .rows_at
            .as_ref()
            .map_or_else(|| steps(2.0, sheet.rows), Vec::len);
        let nc = sheet
            .cols_at
            .as_ref()
            .map_or_else(|| steps(3.0, sheet.cols) + 1, Vec::len);
        let [a0, a1] = sheet.a;
        let wrap = (a1 - a0 - 360.0).abs() < 1e-6;
        let start = self.vertices.len();
        self.vertices.reserve(nr * nc);
        for r in 0..nr {
            let v = sheet.rows_at.as_ref().map_or_else(
                || mix(sheet.v[0], sheet.v[1], r as f64 / (nr - 1) as f64),
                |at| at[r],
            );
            for c in 0..nc {
                let a = sheet
                    .cols_at
                    .as_ref()
                    .map_or_else(|| mix(a0, a1, c as f64 / (nc - 1) as f64), |at| at[c]);
                let at = place(v, a * RAD, r, c).map(|x| x as f32);
                self.vertices.push(Vertex {
                    at,
                    slope: [0.0; 3],
                    on: [a as f32, v as f32],
                });
            }
        }
        self.slopes(start, nr, nc, wrap);
        let part = self.part(name);
        self.triangles.reserve((nr - 1) * (nc - 1) * 2);
        for r in 0..nr - 1 {
            for c in 0..nc - 1 {
                let a = start + r * nc + c;
                self.tri([a, a + 1, a + nc], mat, part);
                self.tri([a + 1, a + nc + 1, a + nc], mat, part);
            }
        }
        start
    }

    /// Slopes from the neighbours; the sign is chosen once, so that a closed sheet faces outward.
    fn slopes(&mut self, start: usize, nr: usize, nc: usize, wrap: bool) {
        let sheet = &mut self.vertices[start..];
        let mut out = 0.0;
        for r in 0..nr {
            let row = &sheet[r * nc..(r + 1) * nc];
            let mut mid = [0.0; 3];
            for v in row {
                for (m, x) in mid.iter_mut().zip(v.at) {
                    *m += f64::from(x);
                }
            }
            let mid = mul(mid, 1.0 / nc as f64);
            for c in 0..nc {
                let left = if c > 0 {
                    c - 1
                } else if wrap {
                    nc - 2
                } else {
                    0
                };
                let right = if c < nc - 1 {
                    c + 1
                } else if wrap {
                    1
                } else {
                    nc - 1
                };
                let at = |r: usize, c: usize| sheet[r * nc + c].place();
                let across: V3 = std::array::from_fn(|i| at(r, right)[i] - at(r, left)[i]);
                let (up, down) = (at(r.saturating_sub(1), c), at((r + 1).min(nr - 1), c));
                let along: V3 = std::array::from_fn(|i| down[i] - up[i]);
                let n = cross(along, across);
                let m = len(n);
                if m >= 1e-10 {
                    let (n, p) = (mul(n, 1.0 / m), at(r, c));
                    out += n[0] * (p[0] - mid[0]) + n[1] * (p[1] - mid[1]) + n[2] * (p[2] - mid[2]);
                    sheet[r * nc + c].slope = n.map(|x| x as f32);
                }
            }
        }
        // a row drawn together to a point takes the slope of the next one
        for (r, next) in [(0, 1), (nr - 1, nr - 2)] {
            for c in 0..nc {
                if sheet[r * nc + c].slope == [0.0; 3] {
                    sheet[r * nc + c].slope = sheet[next * nc + c].slope;
                }
            }
        }
        if out < 0.0 {
            for v in sheet {
                v.slope = v.slope.map(|x| -x);
            }
        }
    }

    /// A ball, or with another power than 2 a rounder or squarer body, in the space of `m` (its columns).
    #[allow(clippy::too_many_arguments)]
    pub fn ball(
        &mut self,
        name: &str,
        mat: usize,
        at: V3,
        m: &super::math::M3,
        r: V3,
        power: f64,
        rows: f64,
        cols: f64,
    ) -> usize {
        let bent = |x: f64| x.signum() * x.abs().powf(2.0 / power);
        self.surf(name, mat, &Sheet::new(rows, cols), |v, a, _, _| {
            let (s, c) = (v * std::f64::consts::PI).sin_cos();
            let on = [
                bent(a.sin()) * bent(s) * r[0],
                bent(c) * r[1],
                bent(a.cos()) * bent(s) * r[2],
            ];
            super::math::add(at, super::math::app(m, on))
        })
    }

    /// A tuft of hair: a ribbon with a raised middle along points, with the way outward given for each. `width` is
    /// read along it, `flat` is how high its middle stands. Around it, the place keeps its number and the edge.
    #[allow(clippy::too_many_arguments)]
    pub fn lock(
        &mut self,
        name: &str,
        mat: usize,
        pts: &[V3],
        outs: &[V3],
        width: impl Fn(f64) -> f64,
        id: f64,
        flat: f64,
    ) {
        let (n, start) = (pts.len(), self.vertices.len());
        if n < 2 {
            return;
        }
        let part = self.part(name);
        for i in 0..n {
            let (p, o) = (pts[i], outs[i]);
            let along = super::math::sub(pts[(i + 1).min(n - 1)], pts[i.saturating_sub(1)]);
            let side = super::math::unit(cross(along, o));
            let v = i as f64 / (n - 1) as f64;
            let k = width(v);
            for e in [-1.0, 0.0, 1.0] {
                let (up, lean) = if e == 0.0 {
                    (k * flat, 1.0)
                } else {
                    (0.0, 0.62)
                };
                self.vertices.push(Vertex {
                    at: std::array::from_fn(|q| (p[q] + side[q] * k * e + o[q] * up) as f32),
                    slope: std::array::from_fn(|q| (o[q] * lean + side[q] * e * 0.78) as f32),
                    on: [(id * 4.0 + e + 1.0) as f32, v as f32],
                });
            }
            if i > 0 {
                for e in 0..2 {
                    let c = start + i * 3 + e;
                    let u = c - 3;
                    self.tri([u, u + 1, c], mat, part);
                    self.tri([u + 1, c + 1, c], mat, part);
                }
            }
        }
    }
}
