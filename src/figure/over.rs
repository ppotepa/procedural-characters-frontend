//! What is worn over the clothes and carried on the back: where a load rests. The cloak and the loads are drawn in
//! their own files.
pub use super::cloak::over;
pub use super::packs::carry;

use super::build::Build;
use super::math::{add, clamp, cross, dot, mix, mul, step, sub, unit, M3, V3};
use super::person::{Carry, Over};
use super::trunk::frame;

/// The size of a load beside its own measure.
pub const BIG: f64 = 1.3;

/// Where a load rests on the back, and how the cloth under it lies.
#[derive(Clone, Copy, Debug, Default)]
pub struct Load {
    /// Across the load, up along it, and out from the back.
    pub frame: M3,
    pub at: V3,
    /// The two places of its near side, upper and lower, as (height, depth).
    near: [[f64; 2]; 2],
    /// How far the load is on its way to the ground.
    laid: f64,
}

/// The near side of each load, upper and lower place, as (height, depth) of its own measure.
fn near_side(carry: Carry) -> Option<[[f64; 2]; 2]> {
    let places = match carry {
        Carry::Backpack => [[0.06, -0.002], [-0.07, 0.008]],
        Carry::Basket => [[0.06, -0.007], [-0.09, -0.022]],
        Carry::Sack => [[0.018, -0.01], [-0.055, -0.014]],
        Carry::Shield => [[0.05, -0.016], [-0.07, -0.016]],
        Carry::None => return None,
    };
    Some(places.map(|[y, z]| [y * BIG - 0.012, z * BIG + 0.004]))
}

/// How far the load is on its way from the back (0) to the ground (1).
pub fn laid_of(b: &Build) -> f64 {
    let work = b.pose.work.as_deref();
    work.and_then(|w| w.laid).unwrap_or_else(|| {
        if work.and_then(|w| w.bench).is_some() {
            1.0
        } else {
            0.0
        }
    })
}

/// How deep the near side lies at a height.
fn depth([a, c]: [[f64; 2]; 2], y: f64) -> f64 {
    a[1] + (y - a[0]) * (a[1] - c[1]) / (a[0] - c[0])
}

/// Lays the near side of the load on the shoulder blades and the lower back, a cloak's thickness off, and leans the
/// load to match.
pub fn load_place(b: &Build) -> Option<Load> {
    let near = near_side(b.who.person.carry)?;
    let laid = laid_of(b);
    if laid >= 1.0 {
        return None;
    }
    let (f, trunk, t) = (&b.k.f, &b.trunk, b.k.m.trunk);
    let [a, c] = near;
    let upper = 0.82;
    let lower = upper - (a[0] - c[0]) / t;
    let [top, _] = trunk.at(180.0, upper);
    let u = unit(sub(top, trunk.at(180.0, lower)[0]));
    // half the twist of the waist
    let x = add(f.chest[0], frame(&b.k, lower)[0]);
    let x = unit(sub(x, mul(u, dot(x, u))));
    let mut z = cross(x, u);
    if dot(z, f.chest[2]) < 0.0 {
        z = mul(z, -1.0);
    }
    let lean = (a[1] - c[1]).atan2(a[0] - c[0]);
    let (sin, cos) = lean.sin_cos();
    let y1 = sub(mul(u, cos), mul(z, sin));
    let z1 = add(mul(u, sin), mul(z, cos));
    let gap = if b.who.person.over == Over::Cloak {
        0.0135
    } else {
        0.0015
    };
    let mut at = sub(sub(top, mul(z, gap)), add(mul(y1, a[0]), mul(z1, a[1])));
    // a round back presses a little into the load, and no deeper
    let mut over = 0.0_f64;
    for i in 0..=8 {
        for angle in [146.0, 163.0, 180.0, 197.0, 214.0] {
            let height = mix(lower - 0.06, upper + 0.1, f64::from(i) / 8.0);
            let d = sub(trunk.at(angle, height)[0], at);
            let y = dot(d, y1);
            if y > c[0] - 0.02 && y < a[0] + 0.02 && dot(d, x).abs() < 0.066 {
                over = over.max(depth(near, y) + gap - dot(d, z1) - 0.008);
            }
        }
    }
    at = sub(at, mul(z1, over));
    // it lags behind the body and bounces, sliding along the back
    let lag = dot(sub(b.past.j.chest, b.k.j.chest), b.up) * 0.9 * b.who.style.weight;
    at = add(at, mul(y1, clamp(lag, -0.012, 0.012)));
    Some(Load {
        frame: [x, y1, z1],
        at,
        near,
        laid,
    })
}

impl Load {
    /// Cloth under the load lies flat against the back, and as it was beside and below it. Nothing where the point
    /// does not reach into the load.
    pub fn press(&self, p: V3, under: f64) -> Option<V3> {
        let d = sub(p, self.at);
        let [x, y, z] = self.frame.map(|axis| dot(d, axis));
        let [a, c] = self.near;
        let n = depth(self.near, clamp(y, c[0], a[0])) + under;
        if z >= n {
            return None;
        }
        let w = (1.0 - step(0.0, 0.4, self.laid))
            // beside the load the cloth hangs free, or it would be drawn into an arm that swings back there
            * (1.0 - step(0.085, 0.125, x.abs()))
            * step(c[0] - 0.09, c[0] - 0.035, y)
            * (1.0 - step(a[0] + 0.04, a[0] + 0.085, y));
        Some(add(p, mul(self.frame[2], (n - z) * w)))
    }
}
