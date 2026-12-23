//! The lit skin surface: a height field shaded into a still image under the features.
use super::dom::{Node, Svg};
use super::height::{build_height, HeightInput};
use super::radiance::{shade_height, ShadeInput};
use super::style::{Light, Relief, Style};
use crate::atlas::encode_png;
use crate::character::{Person, Pose};

const SIZE: usize = 128;

pub(super) struct ReliefSkin {
    person: Person,
    eyes: [[f64; 2]; 2],
    nose: [f64; 2],
    mouth: [f64; 2],
    image: Node,
    style: Style,
    geometry: [f64; 4],
    illumination: Option<(Light, Relief, f64)>,
    height: Vec<f32>,
    /// The quantised pose the height field was built for.
    shape: Option<Pose>,
    /// Pose and head roll of the tile in the image.
    last: Option<(Pose, f64)>,
}

fn step(value: f64, units: f64) -> f64 {
    (value / units).round() * units
}

/// Quantize only the soft underlying surface: the features still move continuously,
/// and repeated visemes and the resting pose reuse a tile.
fn quantised(pose: &Pose, blink: f64) -> Pose {
    Pose {
        open: step(pose.open, 8.0),
        jaw: Some(step(pose.jaw(), 8.0)),
        round: step(pose.round, 12.0),
        smile: step(pose.smile, 8.0),
        brow: step(pose.brow, 8.0),
        blink: step(blink, 0.5),
        asym: step(pose.asym, 8.0),
        bite: step(pose.bite, 10.0),
        seal: step(pose.seal, 10.0),
        tongue: step(pose.tongue, 10.0),
        cheek_left: Some(step(pose.cheek_of(-1.0), 8.0)),
        cheek_right: Some(step(pose.cheek_of(1.0), 8.0)),
        spread: step(pose.spread, 10.0),
        corner_left: step(pose.corner_left, 8.0),
        corner_right: step(pose.corner_right, 8.0),
        ..Pose::default()
    }
}

fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let mut group = [0; 3];
        group[..chunk.len()].copy_from_slice(chunk);
        let value = u32::from_be_bytes([0, group[0], group[1], group[2]]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(DIGITS[(value >> (18 - 6 * i) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

impl ReliefSkin {
    pub fn new(
        svg: &mut Svg,
        person: &Person,
        eyes: [[f64; 2]; 2],
        nose: [f64; 2],
        mouth: [f64; 2],
    ) -> Self {
        let image = svg.layer(
            "image",
            "skin-relief",
            &[
                ("x", &-40),
                ("y", &60),
                ("width", &480),
                ("height", &480),
                ("pointer-events", &"none"),
            ],
        );
        Self {
            person: person.clone(),
            eyes,
            nose,
            mouth,
            image,
            style: Style::CLASSIC,
            geometry: [f64::NAN; 4],
            illumination: None,
            height: vec![0.0; SIZE * SIZE],
            shape: None,
            last: None,
        }
    }

    /// Whether the style models the skin, in which case the painted shading gives way.
    pub fn set_style(&mut self, svg: &mut Svg, style: &Style) -> bool {
        self.style = *style;
        if style.relief == Relief::Paint || style.light.power == 0.0 {
            svg.remove(self.image);
            return false;
        }
        let geometry = [style.nose, style.jaw, style.mouth, style.eyes];
        if self.geometry != geometry {
            self.geometry = geometry;
            self.shape = None;
            self.last = None;
        }
        let illumination = Some((style.light, style.relief, style.skin_detail));
        if self.illumination != illumination {
            self.illumination = illumination;
            self.last = None;
        }
        true
    }

    /// Shade the surface of a pose and put the image right after `lamp`.
    pub fn draw(&mut self, svg: &mut Svg, lamp: Node, pose: &Pose, blink: f64) {
        let sample = quantised(pose, blink);
        let tilt = step(pose.tilt * 0.075, 1.0);
        let frame = Some((sample, tilt));
        if self.last != frame {
            if self.shape != Some(sample) {
                let input = HeightInput {
                    person: &self.person,
                    style: &self.style,
                    eyes: self.eyes,
                    nose: self.nose,
                    mouth: self.mouth,
                    size: SIZE,
                };
                build_height(&input, &sample, &mut self.height);
                self.shape = Some(sample);
            }
            let mut pixels = vec![0; SIZE * SIZE * 4];
            shade_height(
                &ShadeInput {
                    height: &self.height,
                    size: SIZE,
                    skin: self.person.skin,
                    light: &self.style.light,
                    nose: self.nose,
                    cast: self.style.relief == Relief::Cast,
                    tilt,
                    material: self.style.skin_detail,
                    eyes: self.eyes,
                    phase: self.person.identity.phase,
                },
                &mut pixels,
            );
            let png = encode_png(SIZE, SIZE, &pixels);
            svg.set(
                self.image,
                "href",
                format_args!("data:image/png;base64,{}", base64(&png)),
            );
            self.last = frame;
        }
        if svg.parent(self.image).is_none() {
            svg.after(lamp, &[self.image]);
        }
    }
}
