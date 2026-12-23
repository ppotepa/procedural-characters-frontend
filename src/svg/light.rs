//! Light on paint: the tones of a swatch, gradient axes and the shadow of the nose.
use super::style::{Light, Relief, Style};
use crate::character::{Color, Nose};

pub(super) fn decode(channel: f64) -> f64 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

pub(super) fn encode(channel: f64) -> f64 {
    let c = channel.clamp(0.0, 0.985);
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// A colour in linear light under the exposure and warmth of a lamp.
pub(super) fn linear_skin(color: Color, light: &Light) -> [f64; 3] {
    let exposure = light.exposure.exp2();
    let warmth = light.warmth;
    let temperature = [
        1.0 + warmth * 0.18,
        1.0 + warmth * 0.016,
        1.0 - warmth * 0.23,
    ];
    std::array::from_fn(|i| decode(color.channels()[i] / 255.0) * exposure * temperature[i])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub lit: Color,
    pub mid: Color,
    pub shade: Color,
    pub bounce: Color,
}

/// The four tones one swatch takes in a light.
pub fn palette(color: Color, light: &Light) -> Palette {
    if light.power == 0.0 {
        return Palette {
            lit: color,
            mid: color,
            shade: color,
            bounce: color,
        };
    }
    let base = linear_skin(color, light);
    let luminance = |[r, g, b]: [f64; 3]| 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let cap = 0.985 / base[0].max(base[1]).max(base[2]);
    let wanted = 1.0 + light.power * (0.34 - 0.06 * light.softness) * (1.0 - 0.08 * light.fill);
    let lit = wanted.min(cap);
    let ratio = 1.0 + light.power * (1.55 - light.softness * 0.26 - light.fill * 0.6);
    let lit_luminance = luminance(base.map(|c| c * lit));
    let shade = (lit_luminance / (luminance(base).max(1e-8) * ratio)).min(cap);
    let tone = |factor: f64| Color(base.map(|c| (encode(c * factor) * 255.0).round() as u8));
    Palette {
        lit: tone(lit),
        mid: tone(((lit + shade) * 0.55).min(1.0)),
        shade: tone(shade),
        bounce: tone(shade + (lit - shade) * (0.17 * light.fill + 0.83 * light.rim)),
    }
}

/// Degrees left or right and up of a lamp.
pub fn light_angles(light: &Light) -> [f64; 2] {
    let across = light.direction.hypot(light.ray_depth);
    [
        light.direction.atan2(light.ray_depth).to_degrees(),
        light.elevation.atan2(across).to_degrees(),
    ]
}

pub fn light_vector(azimuth: f64, elevation: f64) -> [f64; 3] {
    let (a, b) = (azimuth.to_radians(), elevation.to_radians());
    [a.sin() * b.cos(), -b.sin(), a.cos() * b.cos()]
}

/// `[x1, y1, x2, y2]` of a gradient along the light. Near the front the ramp widens instead of flipping.
pub(super) fn light_axis(cx: f64, cy: f64, dx: f64, dy: f64, span: f64) -> [f64; 4] {
    let magnitude = dx.hypot(dy);
    let radius = span / magnitude.clamp(0.001, 1.0);
    let (x, y) = if magnitude > 0.0 {
        (dx * radius / magnitude, dy * radius / magnitude)
    } else {
        (0.0, -radius)
    };
    [cx + x, cy + y, cx - x, cy - y]
}

/// The style lit from an azimuth and elevation in degrees, as the solid portrait is.
pub fn lit_from(style: &Style, azimuth: f64, elevation: f64, fill: f64, shadows: bool) -> Style {
    let [x, y, z] = light_vector(azimuth, elevation);
    // A frontal height field cannot show the back of the skull: keep a shallow front ray and fade the lamp.
    let scale = (1.0 / x.abs().max(y.abs()).max(0.001)).min(0.6 / z.max(0.05));
    Style {
        relief: if !shadows && style.relief == Relief::Cast {
            Relief::Surface
        } else {
            style.relief
        },
        light: Light {
            direction: x * scale,
            elevation: -y * scale,
            ray_depth: (z * scale).max(0.05),
            power: style.light.power * (1.0 + z * 2.0).clamp(0.0, 1.0),
            fill,
            ..style.light
        },
        ..*style
    }
}

pub(super) struct FaceRamp {
    /// x1, y1, x2, y2 in portrait units.
    pub axis: [f64; 4],
    pub stops: [(f64, Color); 5],
    pub length: f64,
}

pub(super) fn face_light_ramp(x: f64, y: f64, softness: f64, colors: &Palette) -> FaceRamp {
    let range = 94.0 + softness * 80.0;
    let length = x.hypot(y);
    // Widen the transition near frontal light to avoid a sudden flip.
    let scale = range / length.max(0.001) * (0.35 / length.clamp(0.02, 0.35));
    let dx = x * scale;
    let dy = if length > 0.0 {
        -y * scale
    } else {
        -range * 18.0
    };
    let bias = 0.08 * (1.0 - softness);
    FaceRamp {
        axis: [200.0 + dx, 316.0 + dy, 200.0 - dx, 316.0 - dy],
        stops: [
            (0.0, colors.lit),
            (0.29 + bias, colors.lit),
            (0.53, colors.mid),
            (0.86 - bias, colors.shade),
            (1.0, colors.bounce),
        ],
        length,
    }
}

pub(super) struct NoseShadow {
    pub cx: f64,
    pub cy: f64,
    pub angle: f64,
    pub reach: f64,
    pub width: f64,
    pub softness_scale: f64,
    pub opacity: f64,
}

pub(super) struct NoseShadowInput {
    pub nose: Nose,
    pub nose_x: f64,
    pub nose_y: f64,
    /// The style's nose times the person's nose width.
    pub stretch: f64,
    pub nose_style: f64,
    /// Direction and elevation of the light, and the length of the two.
    pub x: f64,
    pub y: f64,
    pub length: f64,
    pub softness: f64,
    pub shadow_gain: f64,
}

pub(super) fn nose_shadow(i: &NoseShadowInput) -> NoseShadow {
    let depth = (0.42 + 0.65 * i.nose.size) * i.stretch;
    let tip = (if i.nose.wide { 0.91 } else { 1.04 })
        * (0.46 + 0.6 * i.nose.size)
        * (1.0 + (i.nose_style - 1.0) * 0.65);
    NoseShadow {
        cx: 200.0 + i.nose_x,
        cy: 370.0 + i.nose_y + tip * 19.0,
        angle: i.y.atan2(-i.x).to_degrees(),
        reach: 6.0 + i.length.min(1.3) * depth * (62.0 - 20.0 * i.softness),
        width: 9.0 + depth * 7.0,
        softness_scale: 1.0 + i.softness * 0.45,
        opacity: i.shadow_gain * (i.length * 2.0).min(1.0) * (1.3 - i.softness * 0.7),
    }
}

#[test]
fn light_orders_the_tones_and_none_changes_nothing() {
    let skin = Color::hex(0xb8764a);
    assert_eq!(palette(skin, &Light::FLAT).shade, skin);
    let p = palette(skin, &Light::WINDOW);
    let sum = |c: Color| c.0.iter().map(|v| u32::from(*v)).sum::<u32>();
    assert!(sum(p.lit) > sum(p.mid) && sum(p.mid) > sum(p.shade));
}
