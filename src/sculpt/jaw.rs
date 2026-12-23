//! The mandible hinges around a transverse condylar axis, with a short forward and downward slide. Skin
//! blends progressively from the upper lip to the chin; dental surfaces use the full rigid transform.
use super::mesh::smooth;

const PIVOT_Y: f64 = 339.0;
const PIVOT_Z: f64 = -26.0;

#[derive(Clone, Copy)]
pub(super) struct Jaw {
    amount: f64,
    seam_y: f64,
    cos: f64,
    sin: f64,
}

impl Jaw {
    pub fn new(amount: f64, seam_y: f64) -> Self {
        let angle = 0.17 * amount;
        Self {
            amount,
            seam_y,
            cos: angle.cos(),
            sin: angle.sin(),
        }
    }

    /// The mobile tissue blends over a longer vertical span out on the cheeks. The inverse depth sampler
    /// must start on this same unmoved boundary.
    fn start(&self, x: f64) -> f64 {
        self.seam_y - 21.0 - 19.0 * smooth(((x - 200.0).abs() - 26.0) / 66.0)
    }

    fn weighted(&self, [x, y, z]: [f64; 3], weight: f64) -> [f64; 3] {
        let (c, s) = (self.cos, self.sin);
        let dy = (c - 1.0) * (y - PIVOT_Y) + s * (z - PIVOT_Z) + 5.4 * self.amount;
        let dz = (c - 1.0) * (z - PIVOT_Z) - s * (y - PIVOT_Y) + 6.2 * self.amount;
        [x, y + dy * weight, z + dz * weight]
    }

    pub fn transform(&self, p: [f64; 3]) -> [f64; 3] {
        self.weighted(p, 1.0)
    }

    pub fn skin(&self, p: [f64; 3]) -> [f64; 3] {
        let start = self.start(p[0]);
        if self.amount == 0.0 || p[1] <= start {
            return p;
        }
        self.weighted(p, smooth((p[1] - start) / (self.seam_y + 27.0 - start)))
    }

    /// Invert the deformed frontal strip so that anatomy attached at a requested screen row in local head
    /// space stays flush with the skin.
    pub fn depth(&self, x: f64, y: f64, rest_depth: impl Fn(f64, f64) -> f64) -> f64 {
        let start = self.start(x);
        if self.amount == 0.0 || y <= start {
            return rest_depth(x, y);
        }
        let mut hi = y;
        let mut lo = start.max(y - self.amount * 40.0);
        let mut low = self.skin([x, lo, rest_depth(x, lo)]);
        let mut high = self.skin([x, hi, rest_depth(x, hi)]);
        if low[1] >= y {
            return low[2];
        }
        if high[1] <= y {
            return high[2];
        }
        // Near a narrow jawline the projected rows bunch up at full opening.
        for _ in 0..16 {
            let t = (y - low[1]) / (high[1] - low[1]);
            let row = lo + t * (hi - lo);
            let sample = self.skin([x, row, rest_depth(x, row)]);
            if (sample[1] - y).abs() < 0.003 {
                return sample[2];
            }
            if sample[1] < y {
                lo = row;
                low = sample;
            } else {
                hi = row;
                high = sample;
            }
        }
        low[2] + (high[2] - low[2]) * (y - low[1]) / (high[1] - low[1])
    }
}
