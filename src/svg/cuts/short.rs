//! Short cuts.
use super::{bumpy, Paths};
use crate::character::{random_source, Cut};
use std::fmt::Write;

/// Where the undercut is shorn.
pub(super) const SHORN_SIDES: &str =
    "M30 150 L100 140 Q92 220 86 320 L30 330 Z M370 150 L300 140 Q308 220 314 320 L370 330 Z";

/// Strands swept from a parting on the left.
const SWEPT: &[[f64; 8]] = &[
    [251., 108., 159., 57., 79., 147., 42., 225.],
    [242., 113., 179., 93., 136., 188., 65., 191.],
    [249., 124., 201., 125., 179., 219., 75., 225.],
    [246., 122., 232., 193., 210., 210., 157., 228.],
    [244., 105., 303., 85., 358., 146., 340., 270.],
    [249., 117., 302., 135., 305., 201., 348., 237.],
];
/// Strands combed down from the crown.
const FALLING: &[[f64; 8]] = &[
    [200., 80., 90., 90., 50., 190., 55., 320.],
    [200., 80., 130., 110., 110., 180., 105., 250.],
    [200., 80., 200., 140., 195., 200., 190., 255.],
    [200., 80., 275., 110., 295., 180., 300., 250.],
    [200., 80., 320., 90., 355., 190., 345., 320.],
];
const BRUSHED_UP: &[[f64; 8]] = &[
    [90., 210., 80., 90., 180., 40., 320., 80.],
    [140., 200., 140., 100., 230., 50., 335., 110.],
    [200., 195., 210., 120., 280., 90., 340., 150.],
    [260., 190., 280., 140., 320., 130., 340., 190.],
];

/// The curls differ from person to person; everything else is one shape.
fn curly_shape(phase: f64) -> String {
    const CROWN: [[f64; 2]; 7] = [
        [26.0, 140.0],
        [64.0, 82.0],
        [122.0, 54.0],
        [194.0, 44.0],
        [262.0, 52.0],
        [330.0, 80.0],
        [372.0, 138.0],
    ];
    const FRINGE: [[f64; 2]; 6] = [
        [317.0, 218.0],
        [284.0, 209.0],
        [233.0, 201.0],
        [193.0, 212.0],
        [131.0, 203.0],
        [83.0, 215.0],
    ];
    let mut random = random_source(&format!("curl/{phase}"));
    let mut vary = |n: f64| ((random.next() * 2.0 - 1.0) * n).round();
    // Each lock arcs out from neighbouring roots on a common dome, so its depth never exposes the scalp.
    let mut edge = |roots: &[[f64; 2]], side: f64| {
        let mut path = String::new();
        let [mut x, mut y] = roots[0];
        for (i, &[rx, ry]) in roots.iter().enumerate().skip(1) {
            let last = i == roots.len() - 1;
            let u = rx + if last { 0.0 } else { vary(8.0) };
            let v = ry + if last { 0.0 } else { vary(7.0) };
            let height = 22.0 + vary(9.0);
            let lean = vary(10.0);
            let slope = (v - y) * 0.35;
            let _ = write!(
                path,
                " C{} {} {} {} {u} {v}",
                x + lean + slope,
                y + side * height,
                u + lean + slope,
                v + side * (height + vary(9.0))
            );
            (x, y) = (u, v);
        }
        path
    };
    let crown = edge(&CROWN, -1.0);
    let fringe = edge(&FRINGE, 1.0);
    format!("M59 300 Q-4 283 20 229 Q-26 171 26 140{crown} Q424 160 388 218 Q412 273 341 300 L317 218{fringe} Q67 250 59 300Z")
}

/// Small tight curls: a low cap of many little bumps.
fn close_curls() -> String {
    bumpy(
        &[
            [45.4, 306.0],
            [29.8, 266.8],
            [27.5, 225.4],
            [34.2, 183.9],
            [49.9, 144.7],
            [76.8, 112.2],
            [112.6, 87.6],
            [155.2, 74.2],
            [200.0, 69.7],
            [244.8, 74.2],
            [287.4, 87.6],
            [323.2, 112.2],
            [350.1, 144.7],
            [365.8, 183.9],
            [372.5, 225.4],
            [370.2, 266.8],
            [354.6, 306.0],
            [318.0, 270.0],
            [314.0, 236.0],
            [290.0, 214.0],
            [255.0, 206.0],
            [220.0, 210.0],
            [182.0, 206.0],
            [146.0, 210.0],
            [110.0, 216.0],
            [86.0, 238.0],
            [82.0, 270.0],
            [45.4, 306.0],
        ],
        15.0,
    )
}

pub(super) fn paths(cut: Cut, phase: f64) -> Paths {
    match cut {
        Cut::Curls => Paths {
            back: "M48 182 Q13 248 68 309 L308 305 Q380 264 338 185Z".to_owned(),
            front: curly_shape(phase),
            locks: "M63 187 Q22 141 89 137 Q54 153 63 187 M101 133 Q94 80 152 98 Q121 100 101 133 M159 151 Q171 86 228 137 Q188 115 159 151 M233 92 Q292 77 284 135 Q269 97 233 92 M293 178 Q319 131 341 186 Q314 161 293 178",
            ..Paths::default()
        },
        Cut::CloseCurls => Paths {
            front: close_curls(),
            locks: "M88 180 q10 -30 40 -26 q-28 8 -40 26 M150 135 q14 -28 44 -18 q-28 0 -44 18 M226 130 q28 -14 44 14 q-20 -16 -44 -14 M290 176 q26 4 28 34 q-10 -22 -28 -34",
            guides: FALLING,
            ..Paths::default()
        },
        Cut::SidePart => Paths {
            front: "M63 287 Q29 200 62 140 Q77 88 132 98 Q172 36 268 50 Q386 62 378 180 Q382 240 340 300 L312 212 Q273 191 261 153 Q205 218 88 209Z".to_owned(),
            locks: "M68 187 Q123 75 250 106 Q137 106 68 187 M96 190 Q194 158 235 123 Q210 172 96 190 M280 125 Q323 143 325 200 Q307 149 280 125",
            guides: SWEPT,
            ..Paths::default()
        },
        Cut::Pixie => Paths {
            front: "M60 348 Q34 300 46 250 L6 262 Q24 214 40 190 L-6 170 Q46 122 104 106 L66 48 Q130 60 168 76 Q196 36 244 22 L234 70 Q284 58 356 56 L322 108 Q372 122 398 182 L364 184 Q378 240 350 330 L330 250 L306 206 Q277 208 251 165 Q237 214 160 252 L178 214 Q130 246 96 250 Q80 290 60 348Z".to_owned(),
            locks: "M61 176 Q94 103 203 107 Q135 117 61 176 M103 212 Q199 148 227 116 Q207 173 103 212 M257 106 Q315 126 316 184 Q278 131 257 106",
            guides: SWEPT,
            ..Paths::default()
        },
        // One round bowl: a full dome, the edge straight at the brows and over the ears.
        Cut::Bowl => Paths {
            front: "M36 342 Q20 56 200 56 Q380 56 364 342 L316 342 Q322 270 312 262 Q200 252 88 262 Q78 270 84 342 Z".to_owned(),
            locks: "M62 240 Q60 110 180 80 Q92 130 62 240 M230 82 Q320 100 340 210 Q300 120 230 82",
            guides: FALLING,
            ..Paths::default()
        },
        // A tall comb swept to one side over shorn sides.
        Cut::Undercut => Paths {
            front: "M100 215 Q66 150 88 106 Q120 40 225 34 Q345 24 372 104 Q388 150 352 196 Q340 140 300 134 Q300 188 250 196 Q170 190 100 215 Z".to_owned(),
            locks: "M100 160 Q130 62 260 52 Q150 90 100 160 M150 180 Q250 120 340 106 Q270 150 150 180",
            guides: BRUSHED_UP,
            ..Paths::default()
        },
        _ => Paths {
            front: "M62 278 Q28 185 79 136 Q132 73 202 88 Q328 73 345 208 L338 293 Q295 196 235 190 Q139 169 85 226Z".to_owned(),
            locks: "M64 209 Q72 102 189 105 Q100 132 64 209 M106 182 Q149 111 203 106 Q137 150 106 182 M233 104 Q293 101 322 193 Q270 124 233 104",
            guides: SWEPT,
            ..Paths::default()
        },
    }
}
