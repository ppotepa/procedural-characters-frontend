//! How a portrait is drawn: line, proportions, materials and the light it stands in.
use crate::character::Color;

/// Direction runs from the viewer's left (-1) to right (1), elevation from below (-1) to above (1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub power: f64,
    pub direction: f64,
    pub elevation: f64,
    pub softness: f64,
    pub fill: f64,
    pub warmth: f64,
    pub exposure: f64,
    pub rim: f64,
    pub contact: f64,
    pub sheen: f64,
    /// The part of the ray that points at the face.
    pub ray_depth: f64,
}

#[allow(clippy::too_many_arguments)]
const fn light(
    power: f64,
    direction: f64,
    elevation: f64,
    softness: f64,
    fill: f64,
    warmth: f64,
    exposure: f64,
    rim: f64,
    contact: f64,
    sheen: f64,
) -> Light {
    Light {
        power,
        direction,
        elevation,
        softness,
        fill,
        warmth,
        exposure,
        rim,
        contact,
        sheen,
        ray_depth: 0.6,
    }
}

impl Light {
    pub const FLAT: Self = light(0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    pub const STUDIO: Self = light(0.58, -0.15, 0.42, 0.78, 0.76, 0.08, 0.0, 0.2, 0.28, 0.16);
    pub const WINDOW: Self = light(0.85, -0.62, 0.55, 0.48, 0.4, 0.12, -0.04, 0.1, 0.54, 0.18);
    pub const AUTUMN: Self = light(0.72, -0.66, 0.28, 0.4, 0.25, 0.72, -0.08, 0.2, 0.48, 0.26);
    pub const MONITOR: Self = light(0.69, 0.2, -0.68, 0.82, 0.68, -0.92, -0.24, 0.0, 0.16, 0.05);
    pub const LAMP: Self = light(0.64, 0.68, 0.2, 0.56, 0.32, 0.78, -0.16, 0.18, 0.5, 0.38);
    pub const FLUORESCENT: Self = light(0.48, 0.12, 0.82, 0.66, 0.48, -0.52, 0.04, 0.08, 0.42, 0.1);
    pub const EVENING: Self = light(
        0.62, -0.35, -0.32, 0.64, 0.22, 0.42, -0.36, 0.28, 0.38, 0.08,
    );
    pub const CINEMATIC: Self = light(0.9, -0.72, 0.34, 0.28, 0.28, 0.16, -0.12, 0.56, 0.7, 0.44);
}

/// How the skin is modelled: painted gradients, a lit surface, or a lit surface with cast shadows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relief {
    Paint,
    Surface,
    Cast,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EyeShape {
    Classic,
    Angular,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub skin_detail: f64,
    pub eye_detail: f64,
    pub strands: f64,
    pub relief: Relief,
    pub outlines: bool,
    pub outline: f64,
    pub eyes: f64,
    pub mouth: f64,
    pub blush: f64,
    pub creases: f64,
    /// The lines an old face keeps at rest, 0 to 1; `creases` says how dark any line may be.
    pub age: f64,
    pub shadow: f64,
    pub saturation: f64,
    pub contrast: f64,
    pub grain: f64,
    pub ink: Color,
    pub eye_shape: EyeShape,
    pub jaw: f64,
    pub nose: f64,
    pub eyelid: f64,
    pub lips: f64,
    pub hair_detail: f64,
    pub light: Light,
}

impl Style {
    /// Flat colour with drawn lines.
    pub const CLASSIC: Self = Self {
        skin_detail: 0.0,
        eye_detail: 0.0,
        strands: 0.0,
        relief: Relief::Paint,
        outlines: true,
        outline: 1.0,
        eyes: 1.0,
        mouth: 1.0,
        blush: 1.0,
        creases: 0.0,
        age: 0.0,
        shadow: 0.0,
        saturation: 1.0,
        contrast: 1.0,
        grain: 0.0,
        ink: Color::hex(0x382622),
        eye_shape: EyeShape::Classic,
        jaw: 1.0,
        nose: 1.0,
        eyelid: 0.0,
        lips: 0.0,
        hair_detail: 0.0,
        light: Light::FLAT,
    };
    pub const EDITORIAL: Self = Self {
        outline: 1.18,
        eyes: 0.93,
        mouth: 0.96,
        blush: 0.48,
        creases: 0.28,
        age: 0.0,
        shadow: 0.48,
        saturation: 0.84,
        contrast: 1.14,
        grain: 0.06,
        ink: Color::hex(0x29252b),
        eye_shape: EyeShape::Angular,
        jaw: 1.12,
        nose: 0.87,
        eyelid: 0.45,
        lips: 0.5,
        hair_detail: 0.5,
        light: Light::STUDIO,
        ..Self::CLASSIC
    };
    pub const PAINTED: Self = Self {
        outline: 1.12,
        eyes: 0.96,
        mouth: 1.02,
        blush: 0.62,
        creases: 0.42,
        age: 0.0,
        shadow: 0.32,
        saturation: 0.78,
        contrast: 1.04,
        grain: 0.18,
        ink: Color::hex(0x352d2b),
        jaw: 0.94,
        nose: 1.08,
        eyelid: 0.7,
        lips: 0.75,
        hair_detail: 0.85,
        light: Light::WINDOW,
        ..Self::CLASSIC
    };
    /// Lit skin, hair strands and no outlines: the default look.
    pub const NATURAL: Self = Self {
        outlines: false,
        relief: Relief::Cast,
        skin_detail: 0.9,
        eye_detail: 0.85,
        strands: 0.9,
        ..Self::PAINTED
    };
}

impl Default for Style {
    fn default() -> Self {
        Self::NATURAL
    }
}
