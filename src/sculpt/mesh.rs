//! Parametric grids: the only primitive of the solid portrait, plus the few curves every builder shares.
use crate::geometry::{Part, Vertex};
use crate::material_ids;
use std::f64::consts::PI;

pub(super) fn unit(t: f64) -> f64 {
    t.clamp(0.0, 1.0)
}
pub(super) fn smooth(t: f64) -> f64 {
    let w = unit(t);
    w * w * (3.0 - 2.0 * w)
}
pub(super) fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// A Gaussian of the given width.
pub(super) fn bump(x: f64, width: f64) -> f64 {
    let u = x / width;
    (-u * u).exp()
}

/// Vertices are kept in single precision, so that every later lookup reads what the renderer draws.
pub(super) struct Mesh {
    pub part: Part,
    /// The share of the steps of every grid that is kept, for small pictures.
    detail: f64,
}

impl Mesh {
    pub fn new(detail: f64) -> Self {
        Self {
            detail,
            part: Part {
                vertices: Vec::new(),
                indices: Vec::new(),
                flexibility: Vec::new(),
            },
        }
    }

    pub fn grid(
        &mut self,
        material: u8,
        columns: usize,
        rows: usize,
        mut position: impl FnMut(f64, f64) -> [f64; 3],
    ) {
        self.grid_flex(material, columns, rows, |u, v| {
            let [x, y, z] = position(u, v);
            [x, y, z, 0.0]
        });
    }

    /// The fourth coordinate is the flexibility, which only hair carries.
    pub fn grid_flex(
        &mut self,
        material: u8,
        columns: usize,
        rows: usize,
        mut position: impl FnMut(f64, f64) -> [f64; 4],
    ) {
        let (columns, rows) = (steps(columns, self.detail), steps(rows, self.detail));
        let start = self.part.vertices.len();
        let stride = columns + 1;
        for j in 0..=rows {
            for i in 0..=columns {
                let [x, y, z, flex] = position(i as f64 / columns as f64, j as f64 / rows as f64);
                let d = self.part.vertices.len() as u32;
                self.part.vertices.push(Vertex {
                    position: [x as f32, y as f32, z as f32],
                    normal: [0.0; 3],
                    material,
                });
                // A band in the hair moves like it, so it has its place in the list too.
                if material == material_ids::HAIR || !self.part.flexibility.is_empty() {
                    self.part.flexibility.push(flex as f32);
                }
                if i > 0 && j > 0 {
                    let a = d - stride as u32 - 1;
                    self.part.indices.extend([a, a + 1, d, a, d, d - 1]);
                }
            }
        }
        self.normals(start, columns, rows);
    }

    fn normals(&mut self, start: usize, columns: usize, rows: usize) {
        let stride = columns + 1;
        let vertices = &mut self.part.vertices;
        for j in 0..=rows {
            let first = start + j * stride;
            let last = first + columns;
            let wrap = gap(vertices, first, last) < 0.001;
            for i in 0..=columns {
                let k = first + i;
                let mut l = if i > 0 {
                    k - 1
                } else if wrap {
                    last - 1
                } else {
                    k
                };
                let mut r = if i < columns {
                    k + 1
                } else if wrap {
                    first + 1
                } else {
                    k
                };
                let t = if j > 0 { k - stride } else { k };
                let b = if j < rows { k + stride } else { k };
                // A collapsed end ring borrows its tangent from the next row.
                if (j == 0 || j == rows) && gap(vertices, l, r) < 0.001 {
                    if j == 0 {
                        l += stride;
                        r += stride;
                    } else {
                        l -= stride;
                        r -= stride;
                    }
                }
                let delta = |to: usize, from: usize| -> [f64; 3] {
                    std::array::from_fn(|c| {
                        f64::from(vertices[to].position[c]) - f64::from(vertices[from].position[c])
                    })
                };
                let [x, y, z] = cross(delta(r, l), delta(b, t));
                let length = (x * x + y * y + z * z).sqrt();
                let norm = 1.0 / if length > 0.0 { length } else { 1.0 };
                vertices[k].normal = [(x * norm) as f32, (y * norm) as f32, (z * norm) as f32];
            }
        }
    }

    pub fn oval(&mut self, material: u8, center: [f64; 3], radii: [f64; 3], steps: usize) {
        let rows = (steps as f64 * 0.6).ceil() as usize;
        self.grid(material, steps, rows, |u, v| {
            let a = 2.0 * PI * u;
            let angle = PI * v;
            [
                center[0] + radii[0] * angle.sin() * a.sin(),
                center[1] - radii[1] * angle.cos(),
                center[2] + radii[2] * angle.sin() * a.cos(),
            ]
        });
    }
}

/// A grid of `n` steps at the given detail: never fewer than five, so that tubes stay round.
pub(super) fn steps(n: usize, detail: f64) -> usize {
    ((n as f64 * detail).round() as usize).clamp(n.min(5), n)
}

fn gap(vertices: &[Vertex], a: usize, b: usize) -> f64 {
    (0..3)
        .map(|c| (f64::from(vertices[a].position[c]) - f64::from(vertices[b].position[c])).abs())
        .sum()
}

pub(super) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The direction of a vector; a null vector stays null.
pub(super) fn direction(a: [f64; 3]) -> [f64; 3] {
    let length = a[0].hypot(a[1]).hypot(a[2]);
    let length = if length > 0.0 { length } else { 1.0 };
    a.map(|x| x / length)
}
