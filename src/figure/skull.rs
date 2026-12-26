//! The head, built on a skull, and the ears on it. The face is painted on the head's skin (`face`).
use super::build::{blend, Build};
use super::math::{add, app, bump, clamp, mix, mixv, mm, mul, ry, rz, step, unit, RAD, V3};
use super::person::{Nose, Person, Rgb};
use super::scene::{Scene, Sheet, Stuff};
use super::style::Style;
use super::{face, hats, state};

/// Seen from the side, level by level, in head heights: height, front, back, half width.
const LEVELS: [[f64; 4]; 15] = [
    [0.5, -0.04, -0.06, 0.01],
    [0.488, 0.12, -0.21, 0.165],
    [0.44, 0.235, -0.325, 0.255],
    [0.36, 0.33, -0.41, 0.32],
    [0.25, 0.385, -0.455, 0.348],
    [0.14, 0.408, -0.468, 0.352],
    [0.06, 0.408, -0.455, 0.345],
    [-0.03, 0.398, -0.42, 0.332],
    [-0.11, 0.402, -0.365, 0.318],
    [-0.19, 0.4, -0.285, 0.298],
    [-0.27, 0.396, -0.215, 0.27],
    [-0.34, 0.388, -0.165, 0.238],
    [-0.4, 0.376, -0.09, 0.196],
    [-0.46, 0.35, 0.03, 0.135],
    [-0.5, 0.28, 0.14, 0.05],
];
/// Rows of points from the crown to the chin.
const ROWS: usize = 60;

/// What makes a bone or a hollow of the face stronger in one person than in another.
#[derive(Clone, Copy)]
enum Force {
    Socket,
    Brow,
    Cheeks,
    Hollow,
    Temple,
    Mouth,
    Chin,
    Jaw,
    Nose,
}
/// A bone that stands out, or a hollow between: longitude, height, their spreads, how far out, and its force.
type Bone = (f64, f64, f64, f64, f64, Force);
const BONES: [Bone; 12] = [
    (24.0, -0.03, 12.0, 0.05, -0.034, Force::Socket),
    (23.0, 0.075, 15.0, 0.032, 0.02, Force::Brow),
    (0.0, 0.05, 7.0, 0.03, -0.006, Force::Brow),
    (50.0, -0.1, 26.0, 0.085, 0.018, Force::Cheeks),
    (56.0, -0.25, 30.0, 0.11, -0.012, Force::Hollow),
    (74.0, 0.07, 16.0, 0.09, -0.018, Force::Temple),
    (0.0, -0.29, 19.0, 0.05, 0.014, Force::Mouth),
    (0.0, -0.325, 14.0, 0.012, -0.012, Force::Mouth),
    (0.0, -0.385, 14.0, 0.02, -0.012, Force::Mouth),
    (0.0, -0.44, 16.0, 0.04, 0.03, Force::Chin),
    (96.0, -0.29, 24.0, 0.055, 0.024, Force::Jaw),
    (180.0, 0.02, 40.0, 0.13, 0.012, Force::Temple),
];

/// The shape of a nose.
pub struct NoseShape {
    pub bridge: f64,
    pub tip: f64,
    /// How low the tip is.
    pub low: f64,
    pub wings: f64,
    pub hump: f64,
}
pub fn nose_shape(nose: Nose) -> NoseShape {
    let [bridge, tip, low, wings, hump] = match nose {
        Nose::Straight => [0.034, 0.082, -0.18, 0.022, 0.0],
        Nose::Hooked => [0.044, 0.088, -0.21, 0.02, 0.03],
        Nose::Button => [0.018, 0.07, -0.155, 0.024, 0.0],
        Nose::Broad => [0.026, 0.074, -0.17, 0.042, 0.0],
        Nose::Long => [0.036, 0.098, -0.225, 0.02, 0.012],
    };
    NoseShape {
        bridge,
        tip,
        low,
        wings,
        hump,
    }
}

/// One person's skull: a grid of points, in head heights from the middle of the head.
#[derive(Clone, Debug)]
pub struct Skull {
    jaw: f64,
    /// Above 0 a full face, below 0 a pointed one.
    round: f64,
    /// Longitudes of the columns, from -180 to 180: closer together on the face.
    pub lons: Vec<f64>,
    /// Heights of the rows, from the crown down.
    pub ys: Vec<f64>,
    points: Vec<V3>,
}

/// The columns of the skull, from behind round the face to behind: close together over the face, and the same on
/// both sides of the head.
fn longitudes() -> Vec<f64> {
    let mut half = Vec::new();
    let mut l: f64 = 0.0;
    while l < 180.0 {
        l += if l < 30.0 {
            2.5
        } else if l < 80.0 {
            5.0
        } else {
            10.0
        };
        half.push(l);
    }
    let left = half.iter().rev().map(|l| -l);
    left.chain([0.0]).chain(half.iter().copied()).collect()
}

impl Skull {
    pub fn new(person: &Person, style: &Style) -> Self {
        let jaw = style.shown(person.jawline, style.jaw, Person::JAW);
        let cheeks = style.shown(person.cheeks, 1.0, Person::CHEEKS);
        let chin = style.shown(person.chin, 1.0, Person::CHIN);
        let build = style.shown(person.build, style.girth, Person::BUILD);
        let relief = style.relief;
        let (old, young) = (step(40.0, 85.0, person.age), person.young());
        let force = |f: Force| match f {
            Force::Socket => relief * (1.0 + 0.4 * old),
            Force::Brow => relief * (0.6 + 0.6 * jaw) * (1.0 - 0.6 * young),
            Force::Cheeks => relief * cheeks * (1.0 + 0.3 * old),
            Force::Hollow => {
                relief
                    * cheeks
                    * (1.0 + 0.45 * old)
                    * clamp(2.2 - 1.2 * build, 0.2, 1.6)
                    * (1.0 - 1.5 * young)
            }
            Force::Temple => relief * (1.0 + 0.7 * old),
            Force::Mouth => 1.0,
            Force::Nose => style.nose_size * (1.0 - 0.38 * young),
            Force::Chin => chin * (1.0 - 0.5 * young),
            Force::Jaw => relief * jaw,
        };
        let n = nose_shape(person.nose);
        let mut bones = BONES.to_vec();
        bones.extend([
            (0.0, -0.03, 4.6, 0.055, n.bridge, Force::Nose),
            (
                0.0,
                (n.low - 0.02) / 2.0,
                4.2,
                0.05,
                (n.bridge + n.tip) * 0.42 + n.hump,
                Force::Nose,
            ),
            (0.0, n.low, 5.2, 0.03, n.tip, Force::Nose),
            (8.5, n.low - 0.012, 4.0, 0.02, n.wings, Force::Nose),
            (0.0, n.low - 0.055, 6.0, 0.014, -0.01, Force::Nose),
        ]);
        let mut skull = Self {
            jaw: jaw * (1.0 - 0.05 * young) * (1.0 - 0.04 * old),
            round: style.round,
            lons: longitudes(),
            ys: (0..=ROWS)
                .map(|q| 0.5 * (mix(90.0, -90.0, q as f64 / ROWS as f64) * RAD).sin())
                .collect(),
            points: Vec::new(),
        };
        let mut points = Vec::with_capacity(skull.ys.len() * skull.lons.len());
        for &y in &skull.ys {
            let [front, back, wide] = skull.level(y);
            let deep = (front - back) / 2.0;
            for &lon in &skull.lons {
                let (s, c) = (lon * RAD).sin_cos();
                let mut out = 0.0;
                for &(at, high, across, tall, height, kind) in &bones {
                    let d = lon.abs() - at;
                    let low = match kind {
                        Force::Socket | Force::Brow => style.eye_low,
                        _ => 0.0,
                    };
                    let e = (d / across).powi(2) + ((y - high + low) / tall).powi(2);
                    if e < 9.0 {
                        out += height * force(kind) * (-e / 2.0).exp();
                    }
                }
                let way = unit([s / wide, 0.0, c / deep]);
                points.push([
                    wide * s + way[0] * out,
                    y,
                    (front + back) / 2.0 + deep * c + way[2] * out,
                ]);
            }
        }
        skull.points = points;
        skull
    }

    /// Front, back and half width at a height.
    fn level(&self, y: f64) -> [f64; 3] {
        let mut i = 0;
        while i < LEVELS.len() - 2 && y < LEVELS[i + 1][0] {
            i += 1;
        }
        let (a, b) = (LEVELS[i], LEVELS[i + 1]);
        let t = clamp((a[0] - y) / (a[0] - b[0]), 0.0, 1.0);
        let full = if self.round > 0.0 {
            0.17 * self.round * bump(y + 0.27, 0.13)
        } else {
            0.3 * self.round * step(-0.14, -0.42, y)
        };
        let narrow = mix(1.0, self.jaw, step(-0.12, -0.34, y)) * (1.0 + full);
        [
            mix(a[1], b[1], t),
            mix(a[2], b[2], t),
            mix(a[3], b[3], t) * narrow,
        ]
    }

    /// The point of the grid in a row and a column.
    pub fn point(&self, row: usize, col: usize) -> V3 {
        self.points[row * self.lons.len() + col]
    }

    /// The place on the skull at a longitude and a latitude in degrees, in head heights.
    pub fn on(&self, lon: f64, lat: f64) -> V3 {
        let l = ((lon + 540.0) % 360.0) - 180.0;
        let i = self
            .lons
            .partition_point(|x| *x <= l)
            .clamp(1, self.lons.len() - 1)
            - 1;
        let t = (l - self.lons[i]) / (self.lons[i + 1] - self.lons[i]);
        let v = clamp((90.0 - lat) / 180.0 * ROWS as f64, 0.0, ROWS as f64 - 1e-6);
        let q = v.floor() as usize;
        mixv(
            mixv(self.point(q, i), self.point(q, i + 1), t),
            mixv(self.point(q + 1, i), self.point(q + 1, i + 1), t),
            v - q as f64,
        )
    }
}

/// A place moved out of the head and the neck, to at least `k` times its width.
pub fn outside(skull: &Skull, p: V3, k: f64) -> V3 {
    if p[1] > 0.2 {
        let (x, y, z) = (p[0] / 0.392, (p[1] - 0.1) / 0.402, (p[2] + 0.032) / 0.442);
        let d = (x * x + y * y + z * z).sqrt();
        if d < k && d > 1e-6 {
            let e = k / d;
            return [
                p[0] * e,
                0.1 + (p[1] - 0.1) * e,
                -0.032 + (p[2] + 0.032) * e,
            ];
        }
        return p;
    }
    // below the chin it is the neck
    let [front, back, wide] = if p[1] < -0.44 {
        [0.17, -0.25, 0.21]
    } else {
        skull.level(p[1])
    };
    let (middle, deep) = ((front + back) / 2.0, (front - back) / 2.0);
    let r = (p[0] / wide).hypot((p[2] - middle) / deep);
    if r < k && r > 1e-6 {
        [p[0] * k / r, p[1], middle + (p[2] - middle) * k / r]
    } else {
        p
    }
}

/// The colour of bare skin now: blood gone from the face or risen to it.
fn skin_now(skin: Rgb, mood: &state::FaceMood) -> Rgb {
    let mut skin = skin;
    if mood.pale > 0.0 {
        skin = blend(skin, [0xcd, 0xd0, 0xd4], 0.42 * mood.pale);
    }
    if mood.flush > 0.0 {
        skin = blend(skin, [0xc8, 0x48, 0x3c], 0.22 * mood.flush);
    }
    skin
}

pub fn head(scene: &mut Scene, b: &mut Build) {
    let mood = state::face_mood(b.who);
    // the same colour on neck and hands
    let skin = skin_now(b.colors.skin, &mood);
    if skin != b.colors.skin {
        scene.materials[b.mats.skin].color = skin.map(f64::from);
    }
    let drawing = face::drawing(scene, b, &mood);
    let face = scene.material(skin.map(f64::from), Stuff::Skin, Some(drawing));
    let skull = &b.skull;
    let sheet = Sheet {
        rows_at: Some(skull.ys.clone()),
        cols_at: Some(skull.lons.clone()),
        ..Sheet::new(0.0, 0.0)
    };
    let (frame, middle, h) = (b.k.f.head, b.k.j.head, b.k.m.h);
    scene.surf("head", face, &sheet, |_, _, r, c| {
        add(middle, mul(app(&frame, skull.point(r, c)), h))
    });
    if !hats::wraps(b.who.person.hat) {
        ears(scene, b, skin);
    }
}

/// A rim and a hollow on each side.
fn ears(scene: &mut Scene, b: &Build, skin: Rgb) {
    let ear = scene.material(
        skin.map(f64::from),
        Stuff::Skin,
        Some(Box::new(|u, v, hit| {
            let y = (v * std::f64::consts::PI).cos();
            let z = (v * std::f64::consts::PI).sin() * (u * RAD).cos();
            let r = (y * 0.9).hypot(z);
            hit.light = if r < 0.55 {
                -0.28
            } else if r < 0.72 {
                -0.1
            } else {
                0.04
            };
        })),
    );
    let h = b.k.m.h;
    for s in [-1.0, 1.0] {
        let turned = mm(&mm(&b.k.f.head, &ry(s * -0.42)), &rz(s * -0.12));
        let at = b.at(s * 0.35, -0.055, -0.035);
        let size = [h * 0.026, h * 0.092, h * 0.056];
        scene.ball("ear", ear, at, &turned, size, 2.0, 9.0, 12.0);
    }
}
