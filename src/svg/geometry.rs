//! The jaw that follows speech and the body of the face: outline resampling and the base-hair texture.
use super::dom::{Node, Svg};
use super::path::points_along;
use super::style::Style;
use crate::character::{Cut, Person};
use std::fmt::Write;

pub(super) struct GeometryParts {
    pub skin_shape: Node,
    pub silhouette: Node,
    pub nose: Node,
    pub hair: Node,
    /// The highlight layer of a custom cut; a base cut gets its texture here instead.
    pub highlights: Option<Node>,
}

/// One point of the outline and how much each movement reaches it.
struct Sample {
    x: f64,
    y: f64,
    weight: f64,
    offset: f64,
    cheek: f64,
    lower: f64,
    chin: f64,
    center: f64,
}

pub(super) struct Geometry {
    skin_shape: Node,
    silhouette: Node,
    nose: Node,
    nose_base: String,
    detail: Node,
    samples: Vec<Sample>,
    cheek_width: f64,
    chin_taper: f64,
    jaw_angle: f64,
    cranial_shape: f64,
    chin_shape: f64,
    cant: f64,
    face_length: f64,
    /// Width and drop of the outline last written.
    last: Option<(f64, f64)>,
}

/// Locks of light and shade, in the coordinates of the base hair before mirroring.
fn locks(cut: Cut) -> [&'static str; 2] {
    match cut {
        Cut::Bob => [
            "M58 249 Q54 112 202 87 Q82 135 58 249 M117 185 Q188 86 264 117 Q177 123 117 185 M279 138 Q365 216 329 356 Q345 211 279 138",
            "M95 374 Q34 225 142 122 Q68 239 95 374 M234 108 Q335 220 378 218 Q314 235 234 108",
        ],
        Cut::Ponytail => [
            "M46 300 Q62 122 199 83 Q91 143 46 300 M115 201 Q137 106 250 98 Q160 126 115 201 M250 111 Q330 163 354 287 Q299 150 250 111",
            "M38 278 Q136 221 162 119 Q139 249 38 278 M253 119 Q281 251 368 307 Q279 274 253 119",
        ],
        _ => [
            "M78 192 Q122 102 222 108 Q135 128 78 192 M140 175 Q202 97 285 138 Q199 125 140 175",
            "M81 209 Q139 163 186 166 Q120 187 107 215 M214 194 Q289 162 328 206 Q273 183 214 207",
        ],
    }
}

/// Short, staggered strokes follow the scalp without changing the hairline.
fn stubble_path() -> String {
    let mut seed = 173_u32;
    let mut random = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(seed) / 4_294_967_296.0
    };
    let mut d = String::new();
    for _ in 0..900 {
        let x = (50.0 + random() * 300.0).round();
        let y = (95.0 + random() * 215.0).round();
        let _ = write!(d, "M{x} {y}l{} -3", ((200.0 - x) / 75.0).round());
    }
    d
}

fn hair_texture(svg: &mut Svg, hair: Node, cut: Cut, id: &str) -> Node {
    let clip = svg.create("clipPath", &[("id", &format!("{id}-locks"))]);
    for path in svg.all(hair, "path") {
        let d = svg.text(path, "d");
        svg.add(clip, "path", &[("d", &d)]);
    }
    let detail = svg.layer(
        "g",
        "hair-detail",
        &[("clip-path", &format!("url(#{id}-locks)"))],
    );
    if cut == Cut::Buzz {
        svg.add(
            detail,
            "path",
            &[
                ("d", &stubble_path()),
                ("stroke", &"#241b18"),
                ("stroke-width", &2),
                ("opacity", &0.35),
            ],
        );
    } else {
        let [light, dark] = locks(cut);
        for (d, fill, opacity) in [(light, "#ffe5bf", 0.32), (dark, "#130c13", 0.38)] {
            svg.add(
                detail,
                "path",
                &[("d", &d), ("fill", &fill), ("opacity", &opacity)],
            );
        }
    }
    svg.append(hair, &[clip, detail]);
    detail
}

/// Sample the outline once. The temples stay; movement blends in below the ears.
fn sample_outline(d: &str) -> Vec<Sample> {
    let raw = points_along(d, 256);
    let count = raw.len() as i64;
    raw.iter()
        .enumerate()
        .map(|(i, &[px, py])| {
            // Round the angular jaw of the authored path once in arc-length space, keeping the hairline,
            // temples and ear attachments.
            let softness = ((py - 352.0) / 68.0).clamp(0.0, 1.0);
            let (mut x, mut y) = (px, py);
            if softness != 0.0 {
                for step in -7_i64..=7 {
                    let [nx, ny] = raw[(i as i64 + step).rem_euclid(count) as usize];
                    // Never blend across a subpath jump or a disconnected segment.
                    let distance = (nx - px).hypot(ny - py);
                    let nearby = ((48.0 - distance) / 14.0).clamp(0.0, 1.0);
                    let amount = softness * nearby * (8 - step.abs()) as f64 / 64.0;
                    x += amount * (nx - px);
                    y += amount * (ny - py);
                }
            }
            let t = ((y - 326.0) / 110.0).clamp(0.0, 1.0);
            let weight = ((py - 348.0) / 152.0).clamp(0.0, 1.0);
            Sample {
                x,
                y,
                weight: weight * weight,
                offset: (x - 200.0) * t * t * (3.0 - 2.0 * t),
                cheek: (-((y - 378.0) / 37.0).powi(2)).exp(),
                lower: ((y - 365.0) / 100.0).clamp(0.0, 1.0),
                chin: ((y - 410.0) / 70.0).clamp(0.0, 1.0),
                center: (1.0 - (x - 200.0).abs() / 42.0).max(0.0),
            }
        })
        .collect()
}

impl Geometry {
    pub(super) fn new(svg: &mut Svg, parts: &GeometryParts, person: &Person, id: &str) -> Self {
        let detail = match parts.highlights {
            Some(node) => node,
            None => hair_texture(svg, parts.hair, person.base_cut(), id),
        };
        // The silhouette already carries the preset's head shape and build; the common lower-face
        // proportions are blended into it without moving the hairline.
        let a = &person.anatomy;
        Self {
            skin_shape: parts.skin_shape,
            silhouette: parts.silhouette,
            nose: parts.nose,
            nose_base: svg.text(parts.nose, "transform"),
            detail,
            samples: sample_outline(&svg.text(parts.skin_shape, "d")),
            cheek_width: 0.018 * a.cranial_shape + 0.027 * a.cheek_shape,
            chin_taper: 0.073 * a.chin_shape,
            jaw_angle: a.jaw_angle,
            cranial_shape: a.cranial_shape,
            chin_shape: a.chin_shape,
            cant: a.cant,
            face_length: a.face_length,
            last: None,
        }
    }

    fn jaw_path(&self, width: f64, drop: f64) -> String {
        let mut d = String::new();
        for (i, s) in self.samples.iter().enumerate() {
            let profile = 1.0
                + self.cheek_width * s.cheek
                + (self.jaw_angle + 0.04 * self.cranial_shape) * s.lower * (1.0 - s.lower * 0.55)
                + self.chin_taper * s.chin;
            let asym = self.cant * s.lower;
            let round = 4.0 * self.chin_shape * s.chin * s.center;
            let x = (s.x - 200.0) * profile + 200.0 + asym + (width - 1.0) * s.offset;
            let y = s.y + (drop + self.face_length) * s.weight + round;
            let letter = if i == 0 { "M" } else { "L" };
            let _ = write!(d, "{letter}{x:.2} {y:.2}");
        }
        d.push('Z');
        d
    }

    pub(super) fn move_jaw(&mut self, svg: &mut Svg, width: f64, opening: f64) {
        // Half-unit increments are below a pixel even in the 512 px export.
        let drop = (opening * 0.44).round() / 2.0;
        if self.last == Some((width, drop)) {
            return;
        }
        let path = self.jaw_path(width, drop);
        svg.set(self.skin_shape, "d", &path);
        svg.set(self.silhouette, "d", &path);
        self.last = Some((width, drop));
    }

    pub(super) fn apply_style(&self, svg: &mut Svg, style: &Style) {
        let scale = style.nose;
        svg.set(
            self.nose,
            "transform",
            format_args!(
                "{} scale({scale} {})",
                self.nose_base,
                1.0 + (scale - 1.0) * 0.65
            ),
        );
        svg.set(self.detail, "opacity", style.hair_detail);
    }
}
