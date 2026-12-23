//! Long hair: loose, tied and plaited. The plaits themselves are in `plaits`.
use super::{bumpy, Paths};
use crate::character::Cut;

/// Loose hair beside the neck and on the shoulders.
const HANGING: &[[f64; 8]] = &[
    [91., 184., 9., 333., 100., 372., 45., 559.],
    [291., 166., 425., 270., 271., 469., 385., 611.],
    [111., 196., 31., 353., 155., 432., 62., 534.],
    [278., 223., 352., 368., 243., 493., 348., 561.],
];
const KNOT_HIGH: &[[f64; 8]] = &[
    [180., 112., 142., 36., 309., 28., 318., 114.],
    [193., 106., 180., 59., 290., 56., 306., 117.],
];
const KNOT_LOW: &[[f64; 8]] = &[
    [20., 420., 30., 360., 120., 370., 115., 450.],
    [5., 450., 40., 520., 100., 520., 110., 470.],
];
const TAIL: &[[f64; 8]] = &[
    [230., 90., 420., 20., 420., 250., 400., 430.],
    [250., 120., 390., 100., 380., 280., 380., 400.],
];
/// Brushed back from the brow to the crown.
const SLICK: &[[f64; 8]] = &[
    [70., 250., 70., 140., 140., 100., 220., 95.],
    [110., 205., 140., 130., 200., 105., 270., 105.],
    [190., 195., 215., 140., 260., 120., 315., 140.],
    [280., 200., 300., 150., 325., 160., 340., 240.],
];
/// Falling from a parting in the middle.
const FROM_MIDDLE: &[[f64; 8]] = &[
    [200., 95., 90., 110., 90., 250., 50., 500.],
    [200., 95., 130., 130., 100., 220., 75., 300.],
    [200., 95., 310., 110., 310., 250., 350., 500.],
    [200., 95., 270., 130., 300., 220., 325., 300.],
];
/// Falling from a parting at the side.
const FROM_SIDE: &[[f64; 8]] = &[
    [156., 104., 57., 70., 2., 270., 78., 434.],
    [156., 109., 109., 115., 23., 274., 76., 399.],
    [156., 117., 139., 205., 37., 220., 82., 323.],
    [156., 108., 261., 8., 407., 219., 333., 423.],
    [156., 109., 262., 68., 335., 220., 350., 393.],
    [156., 129., 212., 221., 294., 299., 342., 385.],
    [156., 96., 207., 67., 304., 58., 367., 211.],
    [156., 94., 153., 155., 261., 218., 316., 258.],
];

/// Brushed close to the head, for hair that is gathered behind.
const SLICK_FRONT: &str =
    "M64 290 Q34 178 90 130 Q135 90 200 92 Q278 90 320 134 Q368 184 336 290 Q318 214 270 186 Q232 168 160 196 Q92 210 64 290 Z";
const SLICK_LOCKS: &str =
    "M70 205 Q100 112 200 104 Q112 138 70 205 M236 106 Q310 122 330 200 Q295 140 236 106";

fn slick(back: &str, back_guides: &'static [[f64; 8]]) -> Paths {
    Paths {
        front: SLICK_FRONT.to_owned(),
        back: back.to_owned(),
        locks: SLICK_LOCKS,
        guides: SLICK,
        back_guides,
    }
}

/// Corkscrews: two ragged curtains to the shoulders.
fn ringlets() -> Paths {
    let back = bumpy(
        &[
            [70.0, 170.0],
            [36.0, 225.0],
            [28.0, 285.0],
            [16.0, 345.0],
            [22.0, 405.0],
            [8.0, 465.0],
            [18.0, 525.0],
            [30.0, 585.0],
            [85.0, 578.0],
            [128.0, 540.0],
            [120.0, 470.0],
            [140.0, 420.0],
            [260.0, 420.0],
            [280.0, 470.0],
            [272.0, 540.0],
            [315.0, 578.0],
            [370.0, 585.0],
            [382.0, 525.0],
            [392.0, 465.0],
            [378.0, 405.0],
            [384.0, 345.0],
            [372.0, 285.0],
            [364.0, 225.0],
            [330.0, 170.0],
        ],
        -15.0,
    );
    let front = bumpy(
        &[
            [86.0, 390.0],
            [44.0, 360.0],
            [50.0, 300.0],
            [30.0, 245.0],
            [48.0, 188.0],
            [70.0, 135.0],
            [128.0, 96.0],
            [196.0, 78.0],
            [268.0, 90.0],
            [326.0, 128.0],
            [354.0, 186.0],
            [370.0, 245.0],
            [350.0, 300.0],
            [356.0, 360.0],
            [314.0, 390.0],
            [322.0, 320.0],
            [312.0, 250.0],
            [262.0, 216.0],
            [190.0, 196.0],
            [130.0, 222.0],
            [88.0, 260.0],
            [78.0, 325.0],
            [86.0, 390.0],
        ],
        16.0,
    );
    Paths {
        front,
        back,
        locks: "M62 300 q-14 -50 26 -80 q-20 44 -26 80 M110 140 q40 -40 92 -30 q-52 4 -92 30 M322 160 q34 36 28 90 q-6 -52 -28 -90",
        guides: FROM_MIDDLE,
        back_guides: HANGING,
    }
}

pub(super) fn paths(cut: Cut) -> Paths {
    match cut {
        Cut::Waves => Paths {
            back: "M64 172 Q-4 230 32 340 C-8 418 58 432 30 495 Q114 493 122 447 H284 Q350 487 380 453 Q332 420 366 347 Q385 257 325 159Z".to_owned(),
            front: "M62 352 C18 317 43 257 34 210 Q30 148 76 129 Q86 76 151 87 Q206 48 259 87 Q330 78 349 161 Q380 196 341 320 Q328 253 315 219 Q252 238 162 169 Q153 210 79 242 Q90 308 62 352Z".to_owned(),
            locks: "M56 228 Q46 119 141 117 Q76 155 56 228 M135 115 Q238 36 308 145 Q241 83 135 115 M180 152 Q242 187 299 179 Q266 210 180 152",
            guides: FROM_SIDE,
            back_guides: HANGING,
        },
        Cut::Long => Paths {
            back: "M53 210 C-20 330 40 445 -28 600 L113 570 Q143 513 141 446 L252 414 Q250 544 307 600 L430 640 Q362 526 382 381 Q400 190 288 121Z".to_owned(),
            front: "M51 474 Q62 388 33 293 C8 81 154 66 203 91 C307 64 379 166 351 324 Q334 405 364 524 Q299 426 322 288 Q242 259 202 157 Q178 235 79 264 Q101 372 51 474Z".to_owned(),
            locks: "M52 316 Q20 123 180 108 Q62 155 52 316 M222 104 Q345 121 341 271 Q309 148 222 104 M213 134 Q264 210 301 229 Q249 218 213 134",
            guides: FROM_SIDE,
            back_guides: HANGING,
        },
        Cut::Ringlets => ringlets(),
        // Smooth, two curtains from a parting that opens the forehead.
        Cut::CentrePart => Paths {
            back: "M70 170 Q30 300 44 540 L150 545 L150 420 L250 420 L250 545 L356 540 Q370 300 330 170 Z".to_owned(),
            front: "M62 530 L36 290 Q30 84 200 88 Q370 84 364 290 L338 530 L310 500 Q330 370 310 270 Q232 232 200 128 Q168 232 90 270 Q70 370 90 500 Z".to_owned(),
            locks: "M48 320 Q42 126 188 102 Q76 164 48 320 M212 102 Q358 126 352 320 Q324 164 212 102",
            guides: FROM_MIDDLE,
            back_guides: HANGING,
        },
        // The crown gathered in a small knot above, the rest loose behind the shoulders.
        Cut::HalfUp => slick(
            "M60 180 Q10 330 30 540 Q90 575 140 520 L260 520 Q310 575 370 540 Q390 330 340 180 Q330 120 262 108 Q270 36 200 34 Q130 36 138 108 Q70 120 60 180 Z",
            HANGING,
        ),
        // A full tail from high on the crown, arching out and down one side.
        Cut::HighTail => slick(
            "M190 110 Q230 6 340 34 Q452 76 450 240 Q448 370 404 470 Q372 408 384 320 Q396 180 318 140 Q250 150 190 110 Z",
            TAIL,
        ),
        Cut::LowBun => slick(
            "M96 360 Q30 340 4 408 Q-24 490 44 530 Q106 558 140 500 Q156 452 134 400 Z",
            KNOT_LOW,
        ),
        Cut::Bun => slick(
            "M180 132 C106 104 132 -30 242 -30 Q378 -26 330 134 Z",
            KNOT_HIGH,
        ),
        // Parted in the middle down to the brow, drawn back to the two plaits.
        Cut::TwinBraids => Paths {
            front: "M58 330 Q28 190 78 134 Q122 86 194 92 L200 150 L206 92 Q278 86 322 134 Q372 190 342 330 Q322 250 300 222 Q244 196 208 150 L200 176 L192 150 Q156 196 100 222 Q78 250 58 330 Z".to_owned(),
            locks: SLICK_LOCKS,
            guides: FROM_MIDDLE,
            ..Paths::default()
        },
        // Swept across from a side parting towards the one plait.
        Cut::Braid => Paths {
            front: "M60 300 Q30 180 86 128 Q150 76 232 92 Q330 92 350 190 Q366 270 336 372 Q316 300 318 244 Q250 236 150 150 Q136 200 84 232 Q72 260 60 300 Z".to_owned(),
            back: "M270 190 Q372 220 372 340 Q370 420 312 440 L250 300 Z".to_owned(),
            locks: SLICK_LOCKS,
            guides: FROM_SIDE,
            back_guides: HANGING,
        },
        // Smooth hair from a middle parting, down over the ears, under the plait that goes round.
        _ => Paths {
            front: "M58 318 Q34 90 200 92 Q366 90 342 318 Q326 250 310 222 Q250 192 200 188 Q150 192 90 222 Q74 250 58 318 Z".to_owned(),
            locks: SLICK_LOCKS,
            guides: FROM_MIDDLE,
            ..Paths::default()
        },
    }
}
