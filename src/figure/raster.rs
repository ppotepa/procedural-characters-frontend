//! Which sheet is nearest at each point of a picture.
use super::scene::Scene;

/// How far back an empty point lies.
const EMPTY: f32 = -9.0;

/// The points of a picture, kept between pictures so that they are not made anew.
#[derive(Default)]
pub(super) struct Points {
    pub width: usize,
    pub height: usize,
    pub depth: Vec<f32>,
    pub slope: Vec<[f32; 3]>,
    /// The place on the sheet.
    pub on: Vec<[f32; 2]>,
    pub mat: Vec<u16>,
    pub part: Vec<u16>,
    /// What is drawn on: x from, to, y from, to.
    pub drawn: [usize; 4],
}

impl Points {
    pub fn filled(&self, i: usize) -> bool {
        self.depth[i] > -8.0
    }
    pub fn empty(&self) -> bool {
        self.drawn[0] > self.drawn[1]
    }

    /// Draws all sheets, `scale` points to a body's height, with the body's own zero at `zero`.
    pub fn raster(
        &mut self,
        scene: &Scene,
        width: usize,
        height: usize,
        scale: f64,
        zero: [f64; 2],
    ) {
        let n = width * height;
        (self.width, self.height) = (width, height);
        self.depth.clear();
        self.depth.resize(n, EMPTY);
        self.slope.resize(n, [0.0; 3]);
        self.on.resize(n, [0.0; 2]);
        self.mat.resize(n, 0);
        self.part.resize(n, 0);
        self.drawn = [width, 0, height, 0];
        if n == 0 {
            return;
        }
        let flat: Vec<[f64; 2]> = scene
            .vertices
            .iter()
            .map(|v| {
                [
                    zero[0] + f64::from(v.at[0]) * scale,
                    zero[1] - f64::from(v.at[1]) * scale,
                ]
            })
            .collect();
        for t in &scene.triangles {
            let of = t.of.map(|i| i as usize);
            let [a, b, c] = of.map(|i| flat[i]);
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if area.abs() < 1e-7 {
                continue;
            }
            // the points whose middle lies within the bounds
            let span = |k: usize, most: usize| {
                let from = (a[k].min(b[k]).min(c[k]) - 0.5).ceil().max(0.0);
                let to = (a[k].max(b[k]).max(c[k]) - 0.5)
                    .floor()
                    .min(most as f64 - 1.0);
                (from <= to).then_some((from as usize, to as usize))
            };
            let (Some((x0, x1)), Some((y0, y1))) = (span(0, width), span(1, height)) else {
                continue;
            };
            let [xa, xb, ya, yb] = &mut self.drawn;
            (*xa, *xb, *ya, *yb) = ((*xa).min(x0), (*xb).max(x1), (*ya).min(y0), (*yb).max(y1));
            let k = 1.0 / area;
            let [va, vb, vc] = of.map(|i| &scene.vertices[i]);
            for y in y0..=y1 {
                let py = y as f64 + 0.5;
                for x in x0..=x1 {
                    let px = x as f64 + 0.5;
                    let w0 = ((b[0] - px) * (c[1] - py) - (b[1] - py) * (c[0] - px)) * k;
                    let w1 = ((c[0] - px) * (a[1] - py) - (c[1] - py) * (a[0] - px)) * k;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let (w0, w1, w2) = (w0 as f32, w1 as f32, w2 as f32);
                    let z = w0 * va.at[2] + w1 * vb.at[2] + w2 * vc.at[2];
                    let i = y * width + x;
                    if z <= self.depth[i] {
                        continue;
                    }
                    self.depth[i] = z;
                    self.mat[i] = t.mat;
                    self.part[i] = t.part;
                    self.slope[i] = std::array::from_fn(|q| {
                        w0 * va.slope[q] + w1 * vb.slope[q] + w2 * vc.slope[q]
                    });
                    self.on[i] =
                        std::array::from_fn(|q| w0 * va.on[q] + w1 * vb.on[q] + w2 * vc.on[q]);
                }
            }
        }
    }
}
