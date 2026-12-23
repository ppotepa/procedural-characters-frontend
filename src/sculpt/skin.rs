//! The drawn skin grid as a depth lookup: lids and lips attach to the same triangles that are rendered,
//! without repeatedly evaluating and inverting the cranial deformation.
use super::mesh::{unit, Mesh};
use crate::geometry::Part;
use crate::material_ids;

const COLUMNS: usize = 176;
const ROWS: usize = 128;
const STRIDE: usize = COLUMNS + 1;

pub(super) struct SkinSurface {
    pub part: Part,
    /// The span of each row, around its middle, in which x grows with the column.
    left: [usize; ROWS + 1],
    right: [usize; ROWS + 1],
}

impl SkinSurface {
    pub fn new(point: impl FnMut(f64, f64) -> [f64; 3]) -> Self {
        let mut mesh = Mesh::new();
        mesh.grid(material_ids::SKIN, COLUMNS, ROWS, point);
        let mut surface = Self {
            part: mesh.part,
            left: [0; ROWS + 1],
            right: [0; ROWS + 1],
        };
        for j in 0..=ROWS {
            let mut a = COLUMNS / 2;
            let mut b = a;
            let row = j * STRIDE;
            while a > 0 && surface.at(row + a - 1)[0] < surface.at(row + a)[0] {
                a -= 1;
            }
            while b < COLUMNS && surface.at(row + b + 1)[0] > surface.at(row + b)[0] {
                b += 1;
            }
            surface.left[j] = a;
            surface.right[j] = b;
        }
        surface
    }

    fn at(&self, vertex: usize) -> [f64; 3] {
        self.part.vertices[vertex].position.map(f64::from)
    }

    /// Columns, first row height and row step. The top two rings stay fixed as the mandible moves, so the
    /// facial hair material gets the undeformed row spacing.
    pub fn grid(&self) -> (usize, f64, f64) {
        let first = self.at(0)[1];
        (STRIDE, first, self.at(STRIDE)[1] - first)
    }

    fn cell(&self, j: usize, x: f64) -> usize {
        let (mut a, mut b) = (self.left[j], self.right[j]);
        let start = j * STRIDE;
        while b > a + 1 {
            let i = (a + b) / 2;
            if self.at(start + i)[0] < x {
                a = i;
            } else {
                b = i;
            }
        }
        start + a
    }

    fn triangle(&self, x: f64, y: f64, [a, b, c]: [usize; 3]) -> Option<f64> {
        let (a, b, c) = (self.at(a), self.at(b), self.at(c));
        let (bx, by) = (b[0] - a[0], b[1] - a[1]);
        let (cx, cy) = (c[0] - a[0], c[1] - a[1]);
        let det = bx * cy - cx * by;
        if det < 1e-8 {
            return None;
        }
        let (dx, dy) = (x - a[0], y - a[1]);
        let u = (dx * cy - dy * cx) / det;
        let w = (dy * bx - dx * by) / det;
        (u >= -1e-6 && w >= -1e-6 && u + w <= 1.000001)
            .then(|| a[2] + u * (b[2] - a[2]) + w * (c[2] - a[2]))
    }

    fn strip_depth(&self, j: usize, x: f64, y: f64) -> Option<f64> {
        if j >= ROWS {
            return None;
        }
        let first = self.cell(j, x);
        let last = self.cell(j + 1, x) - STRIDE;
        (first.min(last)..=first.max(last)).find_map(|a| {
            let c = a + STRIDE;
            let d = c + 1;
            self.triangle(x, y, [a, a + 1, d])
                .or_else(|| self.triangle(x, y, [a, d, c]))
        })
    }

    pub fn depth(&self, x: f64, y: f64, analytic: impl FnOnce(f64, f64) -> f64) -> f64 {
        let (mut low, mut high) = (0, ROWS);
        while high - low > 1 {
            let j = (low + high) / 2;
            let k = self.cell(j, x);
            let (a, b) = (self.at(k), self.at(k + 1));
            let t = unit((x - a[0]) / (b[0] - a[0]));
            if a[1] + t * (b[1] - a[1]) < y {
                low = j;
            } else {
                high = j;
            }
        }
        if let Some(z) = self.strip_depth(low, x, y) {
            return z;
        }
        // Near the edge of a rotating jaw a row may end before reaching x.
        for d in 1..=3 {
            let near = low
                .checked_sub(d)
                .and_then(|j| self.strip_depth(j, x, y))
                .or_else(|| self.strip_depth(low + d, x, y));
            if let Some(z) = near {
                return z;
            }
        }
        analytic(x, y)
    }
}
