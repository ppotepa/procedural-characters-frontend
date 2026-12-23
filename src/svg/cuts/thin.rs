//! Thinning hair and none. The bare skull is the head's own outline.
use super::{bumpy, Paths};
use crate::character::Cut;

/// The scalp above the brow.
pub(super) const SCALP: &str =
    "M20 60 H380 V250 Q330 210 280 196 Q200 180 120 196 Q70 210 20 250 Z";

const SIDES: &[[f64; 8]] = &[
    [90., 190., 50., 220., 45., 270., 60., 320.],
    [310., 190., 350., 220., 355., 270., 340., 320.],
];
const BACK_FROM_PEAK: &[[f64; 8]] = &[
    [200., 180., 190., 130., 200., 105., 230., 95.],
    [180., 120., 130., 120., 80., 170., 60., 290.],
    [220., 120., 270., 120., 320., 170., 340., 290.],
];

pub(super) fn paths(cut: Cut) -> Paths {
    match cut {
        // Short hair far back: two smooth bays at the temples, one soft point between them.
        Cut::Receding => Paths {
            front: "M54 312 Q12 160 84 108 Q128 76 200 76 Q272 76 316 108 Q388 160 346 312 Q322 272 318 232 Q320 150 280 128 Q242 112 232 148 Q224 180 200 180 Q176 180 168 148 Q158 112 120 128 Q80 150 82 232 Q78 272 60 300 Z".to_owned(),
            locks: "M96 130 Q140 98 200 100 Q140 112 96 130 M232 108 Q290 112 322 160 Q284 126 232 108",
            guides: BACK_FROM_PEAK,
            ..Paths::default()
        },
        // A thick wreath at the level of the brow and over the ears; the crown bare.
        Cut::Tonsure => Paths {
            front: bumpy(
                &[
                    [66.0, 336.0],
                    [30.0, 300.0],
                    [22.0, 244.0],
                    [34.0, 190.0],
                    [70.0, 172.0],
                    [130.0, 182.0],
                    [200.0, 186.0],
                    [270.0, 182.0],
                    [330.0, 172.0],
                    [366.0, 190.0],
                    [378.0, 244.0],
                    [370.0, 300.0],
                    [334.0, 336.0],
                    [320.0, 262.0],
                    [270.0, 236.0],
                    [200.0, 240.0],
                    [130.0, 236.0],
                    [80.0, 262.0],
                    [66.0, 336.0],
                ],
                9.0,
            ),
            locks: "M44 244 Q50 204 96 194 Q58 214 44 244 M304 194 Q350 204 356 244 Q342 214 304 194",
            guides: SIDES,
            ..Paths::default()
        },
        // One lock stands in front; the sides are cropped short.
        Cut::Forelock => Paths {
            front: "M134 104 Q190 36 286 80 Q244 96 254 126 Q268 190 196 238 Q204 172 164 154 Q134 134 134 104 Z M62 318 Q42 230 74 178 Q92 200 94 232 Q82 260 82 318 Z M338 318 Q358 230 326 178 Q308 200 306 232 Q318 260 318 318 Z".to_owned(),
            locks: "M170 104 Q196 76 232 86 Q190 96 170 104",
            guides: &[[240., 90., 180., 100., 215., 160., 200., 220.]],
            ..Paths::default()
        },
        _ => Paths::default(),
    }
}
