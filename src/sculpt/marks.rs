//! What age, a day or a trade leave on the skin, the hair and the shoulders. Flat areas of clear contrast, for
//! the picture is reduced to few colours; a mark that takes one side takes the near one, of the parting.
use super::paint::{inside, mix, Painted};
use crate::character::Dirt;
use crate::materials::hash;

const SHADE: [f32; 3] = [0.107, 0.025, 0.025];
const PURPLE: [f32; 3] = [0.042, 0.013, 0.072];

/// Where on the person a point is.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Spot {
    Face,
    Ear,
    Neck,
    Hair,
    Cloth,
}

/// The distance from a point to a stroke from `a` to `b`, and how far along it the nearest point lies.
fn stroke([x, y]: [f32; 2], a: [f32; 2], b: [f32; 2]) -> (f32, f32) {
    let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    let t = (((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((x - a[0] - t * dx).hypot(y - a[1] - t * dy), t)
}

/// 1 inside an ellipse, with a soft edge.
fn blot([x, y]: [f32; 2], [cx, cy]: [f32; 2], [rx, ry]: [f32; 2]) -> f32 {
    let d = ((x - cx) / rx).hypot((y - cy) / ry);
    inside((d - 1.0) * rx.min(ry), 5.0)
}

/// A smear with an uneven edge.
fn smear(at: [f32; 2], centre: [f32; 2], [rx, ry]: [f32; 2]) -> f32 {
    let wobble = 5.0 * (at[0] * 0.19 + at[1] * 0.07).sin() + 4.0 * (at[1] * 0.27).cos();
    blot([at[0] + wobble, at[1] - wobble * 0.6], centre, [rx, ry])
}

/// Round specks strewn one to a cell, the same way for the same person.
fn specks([x, y]: [f32; 2], seed: f32, share: f32) -> f32 {
    let cell = [(x / 26.0).floor(), (y / 26.0).floor()];
    let key = [cell[0] + 17.0 * seed, cell[1]];
    if hash(key) > share {
        return 0.0;
    }
    let off = |d: f32| 8.0 + 10.0 * hash([key[1] + d, key[0]]);
    let distance = (x - cell[0] * 26.0 - off(1.0)).hypot(y - cell[1] * 26.0 - off(2.0));
    inside(distance - 9.0, 4.0)
}

/// Lines, lids, sunken cheeks and the cords of the neck.
fn age(
    painted: Painted,
    eyes: [[f32; 2]; 2],
    spot: Spot,
    at: [f32; 2],
    mut c: [f32; 3],
) -> [f32; 3] {
    let [x, y] = at;
    let right = x >= 200.0;
    let [ex, ey] = eyes[usize::from(right)];
    if spot == Spot::Neck && painted.cords > 0.05 {
        let t = ((y - 506.0) / 72.0).clamp(0.0, 1.0);
        let cord = ((x - 200.0).abs() - 30.0 + 18.0 * t).abs();
        let span = inside((y - 542.0).abs() - 36.0, 6.0);
        c = mix(
            c,
            SHADE,
            inside(cord - 6.0, 4.0) * span * 0.7 * painted.cords,
        );
    }
    if spot != Spot::Face {
        return c;
    }
    if painted.lids > 0.05 {
        let dx = x - ex;
        let bag = inside((y - ey - 30.0 + (dx / 11.0).powi(2)).abs() - 4.5, 4.0);
        let t = bag * inside(dx.abs() - 28.0, 6.0) * (0.25 + 0.55 * painted.lids);
        c = mix(c, SHADE, t);
    }
    if painted.lines > 0.05 {
        // The crow's feet at the outer corners.
        let out = if right { 1.0 } else { -1.0 };
        let from = [ex + out * 34.0, ey];
        let feet = [-9.0, 11.0]
            .map(|down| {
                let (d, _) = stroke(at, from, [from[0] + out * 20.0, ey + down]);
                inside(d - 4.0, 4.0)
            })
            .into_iter()
            .fold(0.0, f32::max);
        c = mix(
            c,
            SHADE,
            feet * (0.3 + 0.5 * painted.lines) * painted.lines.sqrt(),
        );
    }
    if painted.cheeks > 0.05 {
        let side = if right { 1.0 } else { -1.0 };
        let (d, _) = stroke(
            at,
            [200.0 + side * 108.0, ey + 52.0],
            [200.0 + side * 52.0, ey + 102.0],
        );
        let jowl = blot(at, [200.0 + side * 56.0, 468.0], [20.0, 8.0]);
        let t = inside(d - 15.0, 10.0).max(jowl);
        c = mix(c, SHADE, t * 0.34 * painted.cheeks);
    }
    c
}

/// The marks of the face that are older than a day, and those of cold, hunger and want of sleep.
fn skin(
    painted: Painted,
    eyes: [[f32; 2]; 2],
    nose: [f32; 4],
    spot: Spot,
    at: [f32; 2],
    mut c: [f32; 3],
) -> [f32; 3] {
    let [x, y] = at;
    let right = x >= 200.0;
    let [ex, ey] = eyes[usize::from(right)];
    let out = if right { 1.0 } else { -1.0 };
    // Skin that is not pale needs a deeper red to differ.
    let red = if c[1] > 0.3 {
        [0.62, 0.05, 0.06]
    } else {
        [0.3, 0.012, 0.008]
    };
    if painted.flush > 0.0 {
        let t = match spot {
            Spot::Ear => 1.0,
            Spot::Face => {
                let cheek = ((x - 200.0 - out * 80.0) / 48.0).hypot((y - ey - 60.0) / 32.0);
                let tip = blot(at, [nose[0], nose[1] + 6.0], [17.0, 14.0]);
                (1.8 - 1.8 * cheek).clamp(0.0, 1.0).max(tip)
            }
            _ => 0.0,
        };
        c = mix(c, red, 0.65 * t * painted.flush);
    }
    if spot != Spot::Face {
        return c;
    }
    if painted.hollow > 0.0 {
        let (d, along) = stroke(
            at,
            [200.0 + out * 112.0, ey + 46.0],
            [200.0 + out * 48.0, ey + 94.0],
        );
        // Deepest under the bone and gone before the mouth.
        let dark = mix(c, [0.035, 0.009, 0.019], 0.55 - 0.25 * along);
        c = mix(
            c,
            dark,
            inside(d - 20.0 + 9.0 * along, 9.0) * painted.hollow,
        );
    }
    if painted.rings > 0.0 {
        let t = blot(at, [ex, ey + 27.0], [31.0, 13.0]) * inside(ey + 17.0 - y, 4.0);
        c = mix(c, PURPLE, 0.85 * t * painted.rings);
    }
    if painted.bruise > 0.0 {
        // On the cheek away from the scar.
        let [_, by] = eyes[usize::from(painted.side > 0.0)];
        let d = ((x - 200.0 - painted.side * 68.0) / 38.0).hypot((y - by - 42.0) / 25.0);
        let t = (0.45 + 0.55 * painted.bruise) * (2.6 - 2.6 * d).clamp(0.0, 0.88);
        c = mix(c, [0.12, 0.028, 0.1], t);
    }
    if painted.scar > 0.0 {
        let side = painted.side;
        let half = 18.0 + 42.0 * painted.scar;
        let lean = side * half * 0.3;
        let middle = 200.0 - side * 62.0;
        let (distance, along) = stroke(
            at,
            [middle - lean, 385.0 - half],
            [middle + lean, 385.0 + half],
        );
        let taper = 1.0 - 0.45 * (2.0 * along - 1.0).powi(4);
        let strength = 0.3 + 0.7 * painted.scar;
        // A raw rim keeps the pale line visible on pale skin.
        let rim = inside(distance - 18.0 * taper, 4.0);
        c = mix(c, [0.22, 0.022, 0.03], 0.85 * rim * strength);
        let pale = mix(c, [0.93, 0.83, 0.8], 0.9);
        c = mix(c, pale, inside(distance - 8.0 * taper, 4.0) * strength);
    }
    c
}

/// Soot, flour, clay, sawdust, ink or soil, and the drops of rain.
fn dirt(painted: Painted, spot: Spot, at: [f32; 2], mut c: [f32; 3]) -> [f32; 3] {
    let [_, y] = at;
    let near = |dx: f32| 200.0 + painted.side * dx;
    let face = spot == Spot::Face;
    if face && painted.wet > 0.0 {
        let drop = [
            [70.0, 246.0],
            [96.0, 368.0],
            [-62.0, 398.0],
            [34.0, 468.0],
            [-84.0, 302.0],
            [58.0, 424.0],
        ]
        .iter()
        .map(|&[dx, dy]| blot(at, [near(dx), dy], [9.0, 13.0]))
        .fold(0.0, f32::max);
        c = mix(c, [0.72, 0.82, 0.95], 0.9 * drop * painted.wet);
    }
    let Some(kind) = painted.dirt_kind.filter(|_| painted.dirt > 0.0) else {
        return c;
    };
    let all = |places: &[[f32; 4]]| {
        places
            .iter()
            .map(|&[dx, dy, rx, ry]| smear(at, [near(dx), dy], [rx, ry]))
            .fold(0.0, f32::max)
    };
    // Dust falls on the hair, the brow and the shoulders.
    let falls = match spot {
        Spot::Hair => inside(y - 280.0, 6.0) * specks(at, painted.seed, 0.3),
        Spot::Face => inside((y - 232.0).abs() - 36.0, 6.0) * specks(at, painted.seed, 0.25),
        Spot::Cloth => inside(540.0 - y, 6.0) * specks(at, painted.seed, 0.18),
        _ => 0.0,
    };
    let dark_skin = c[0] < 0.25;
    let (color, on_face, dust) = match kind {
        Dirt::Soot => (
            if dark_skin {
                [0.012, 0.011, 0.012]
            } else {
                [0.045, 0.037, 0.04]
            },
            all(&[
                [78.0, 392.0, 36.0, 21.0],
                [-72.0, 408.0, 28.0, 18.0],
                [34.0, 232.0, 40.0, 15.0],
                [0.0, 372.0, 15.0, 11.0],
            ]),
            0.0,
        ),
        Dirt::Flour => (
            [0.95, 0.92, 0.84],
            all(&[[76.0, 390.0, 26.0, 15.0], [38.0, 234.0, 34.0, 13.0]]),
            falls,
        ),
        Dirt::Clay => (
            [0.22, 0.17, 0.1],
            all(&[
                [78.0, 394.0, 38.0, 20.0],
                [-74.0, 410.0, 28.0, 17.0],
                [28.0, 236.0, 30.0, 13.0],
                [26.0, 466.0, 13.0, 14.0],
            ]),
            0.0,
        ),
        Dirt::Sawdust => (
            if dark_skin {
                [0.86, 0.62, 0.26]
            } else {
                [0.3, 0.16, 0.03]
            },
            blot(at, [near(80.0), 392.0], [42.0, 36.0]) * specks(at, painted.seed + 3.0, 0.8),
            falls,
        ),
        Dirt::Ink => (
            [0.008, 0.015, 0.19],
            all(&[
                [86.0, 394.0, 17.0, 16.0],
                [64.0, 424.0, 10.0, 10.0],
                [54.0, 228.0, 12.0, 12.0],
            ]),
            0.0,
        ),
        Dirt::Soil => (
            [0.1, 0.038, 0.008],
            all(&[[78.0, 440.0, 34.0, 20.0], [104.0, 402.0, 17.0, 14.0]]),
            0.0,
        ),
    };
    let on_face = if face { on_face } else { 0.0 };
    mix(c, color, on_face.max(dust) * painted.dirt)
}

/// All that is painted over a point: age first, then the marks, then what only lies on top.
pub(crate) fn marks(
    painted: Painted,
    eyes: [[f32; 2]; 2],
    nose: [f32; 4],
    spot: Spot,
    at: [f32; 2],
    mut albedo: [f32; 3],
) -> [f32; 3] {
    if matches!(spot, Spot::Face | Spot::Ear | Spot::Neck) {
        albedo = age(painted, eyes, spot, at, albedo);
        albedo = skin(painted, eyes, nose, spot, at, albedo);
    }
    if spot == Spot::Face {
        albedo = super::wounds::wounds(painted, eyes, at, albedo);
    }
    dirt(painted, spot, at, albedo)
}
