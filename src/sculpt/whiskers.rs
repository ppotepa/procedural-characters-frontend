//! Where the hair of a beard that lies close on the face covers the skin, and how thickly.
use crate::materials::{hash, noise};
use crate::renderer::smoothstep;

/// Coverage of a moustache with no beard: as wide as the mouth and tapering, or with ends that hang to the jaw.
fn moustache_alone(long: bool, x: f32, y: f32, upper: f32, half: f32) -> f32 {
    let reach = half.max(32.0) * 1.3;
    let t = x / reach;
    // The lower edge falls towards the ends; the upper one comes down to meet it.
    let above = upper + 4.0 + 12.0 * t * t - y;
    let high = 34.0 * (1.0 - t * t).max(0.0).powf(0.6) * (0.72 + 0.28 * smoothstep(0.0, 9.0, x));
    let lip = smoothstep(-1.5, 1.5, above)
        * (1.0 - smoothstep(high - 2.0, high + 2.0, above))
        * (1.0 - smoothstep(0.92, 1.02, t));
    if !long {
        return 0.97 * lip;
    }
    let along = (y - upper) / (482.0 - upper);
    let strand = 1.0
        - smoothstep(
            -2.0,
            2.0,
            (x - reach - 1.0 - 9.0 * along).abs() - 15.0 + 7.0 * along,
        );
    let strand = strand * smoothstep(-0.2, 0.0, along) * (1.0 - smoothstep(0.85, 1.05, along));
    0.97 * lip.max(strand)
}

/// Whiskers before the ears, broad at the jaw, with the lip and the chin bare.
fn side_whiskers(x: f32, z: f32, rest_y: f32, irregular: f32) -> f32 {
    let turn = x.atan2(z + 10.0) + 0.004 * irregular;
    let front = 0.86 - 0.3 * smoothstep(372.0, 440.0, rest_y);
    0.93 * smoothstep(front - 0.04, front + 0.04, turn)
        * (1.0 - smoothstep(1.5, 1.6, turn))
        * smoothstep(284.0, 306.0, rest_y)
        * (1.0 - smoothstep(462.0, 478.0, rest_y + irregular * 0.5))
}

pub(crate) fn beard_coverage(
    guide: crate::geometry::BeardGuide,
    local: [f32; 3],
    rest_y: f32,
    nose: [f32; 4],
) -> (f32, f32) {
    let [x, y, z] = local;
    if rest_y <= 290.0 {
        return (0.0, 1.0);
    }
    let sx = x - 200.0;
    let x = sx.abs();
    let index = (0.5 + sx / (2.0 * guide.half_width)).clamp(0.0, 1.0) * 48.0;
    let j = (index.floor() as usize).min(47);
    let mix = index - j as f32;
    let [upper, lower] =
        std::array::from_fn(|c| guide.lips[j][c] * (1.0 - mix) + guide.lips[j + 1][c] * mix);
    let (above, below) = (upper - y, y - lower);
    let clearance = (x - guide.half_width)
        .max(0.0)
        .hypot(above.max(below).max(0.0));
    let margin = smoothstep(0.8, 4.2, clearance);
    let u = 128.0 * sx.atan2((z + 28.0).max(1.0));
    let patch = noise([u * 0.047, rest_y * 0.047]);
    let tuft = noise([u * 0.194, rest_y * 0.194]);
    let fleck = hash([
        ((0.83 * u - 0.56 * rest_y) * 1.17).floor(),
        ((0.56 * u + 0.83 * rest_y) * 1.17).floor(),
    ]) - 0.5;
    let irregular = patch * 14.0 + tuft * 6.0 + fleck * 3.0;
    if matches!(guide.style, 4..=6) {
        let hair = if guide.style == 6 {
            side_whiskers(x, z, rest_y, irregular)
        } else {
            moustache_alone(guide.style == 5, x, y, upper, guide.half_width)
                * smoothstep(0.0, 3.5, y - nose[1] - 9.0 * nose[3])
                * smoothstep(-30.0, 7.0, z)
        };
        return (grown(hair), 1.0 + 0.12 * tuft + 0.16 * fleck);
    }
    // A trimmed beard starts lower and keeps off the cheeks.
    let cut = if guide.style == 7 { 22.0 } else { 0.0 };
    let edge = 437.0 + cut - 0.0045 * x * x - 0.000000106 * x.powi(4);
    // A trimmed edge is sharper than a wild one.
    let soft = if guide.style == 7 { 7.0 } else { 14.0 };
    let mut jaw = smoothstep(-soft, soft, rest_y - edge + irregular);
    let hollow = smoothstep(6.0, 21.0, x) * (1.0 - smoothstep(26.0, 52.0, x));
    jaw *= 1.0 - 0.77 * hollow * (1.0 - smoothstep(1.0, 22.0, below));
    if guide.style == 2 {
        let taper = 1.0 - smoothstep(428.0, 485.0, rest_y);
        jaw *= 1.0 - smoothstep(19.0, 44.0, x - 18.0 * taper + irregular * 0.65);
    } else {
        // Up to the ears it narrows to a thin strip.
        let inner = 92.0 + cut + 22.0 * (1.0 - smoothstep(320.0, 430.0, rest_y));
        jaw = jaw.max(smoothstep(inner, inner + 24.0, x) * smoothstep(315.0, 370.0, rest_y));
    }
    let nasal = (sx + 200.0 - nose[0]).abs() / nose[2].max(0.1);
    let base = 19.0 * nose[3] - 7.0 * smoothstep(15.0, 29.0, nasal);
    let guard = (y - nose[1] - base).max(nasal - 26.0);
    let moustache = smoothstep(0.0, 3.2, above)
        * (1.0 - smoothstep(11.0, 23.0, above + irregular * 0.46))
        * (1.0 - smoothstep(0.65, 1.13, x / guide.half_width.max(23.0) + tuft * 0.08))
        * (0.69 + 0.31 * smoothstep(0.0, 8.0, x));
    let coverage = moustache.max(jaw)
        * margin
        * smoothstep(0.0, 3.5, guard + tuft * 1.6)
        * smoothstep(-30.0, 7.0, z)
        * smoothstep(290.0, 340.0, rest_y);
    if guide.style != 3 {
        return (grown(coverage), 1.0 + 0.12 * tuft + 0.16 * fleck);
    }
    (
        coverage * (0.38 * (1.0 + 0.26 * patch + 0.27 * tuft + 0.25 * fleck)).clamp(0.0, 1.0),
        1.0 + 0.28 * tuft + 0.49 * fleck,
    )
}

/// A grown beard hides the skin, and thins only at its edge.
fn grown(coverage: f32) -> f32 {
    0.93 * smoothstep(0.08, 0.55, coverage)
}

#[test]
fn beard_respects_lips_and_distinguishes_stubble_density() {
    let guide = crate::geometry::BeardGuide {
        style: 1,
        skin_columns: 4,
        rest_y: 250.0,
        step_y: 2.0,
        half_width: 40.0,
        lips: [[378.0, 393.0]; 49],
    };
    let nose = [200.0, 342.0, 1.0, 1.0];
    assert_eq!(
        beard_coverage(guide, [200.0, 385.0, 100.0], 385.0, nose).0,
        0.0
    );
    let point = [225.0, 465.0, 80.0];
    let full = beard_coverage(guide, point, 465.0, nose).0;
    let stubble = beard_coverage(
        crate::geometry::BeardGuide { style: 3, ..guide },
        point,
        465.0,
        nose,
    )
    .0;
    assert!(full > stubble && stubble > 0.0);
}
