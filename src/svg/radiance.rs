//! Shade a head-space height field into an opaque RGBA skin tile.
use super::light::{encode, linear_skin};
use super::style::Light;
use crate::character::Color;
use std::sync::OnceLock;

pub(super) struct ShadeInput<'a> {
    /// `size` by `size` heights, row by row.
    pub height: &'a [f32],
    pub size: usize,
    pub skin: Color,
    pub light: &'a Light,
    pub nose: [f64; 2],
    /// Whether the nose casts a shadow.
    pub cast: bool,
    /// Head roll in degrees: the lamp stays put while the head turns.
    pub tilt: f64,
    pub material: f64,
    pub eyes: [[f64; 2]; 2],
    pub phase: f64,
}

fn smoothstep(edge0: f64, edge1: f64, value: f64) -> f64 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Convert linear radiance exactly once, with one table shared by every complexion.
fn encoded() -> &'static [u8] {
    static TABLE: OnceLock<Vec<u8>> = OnceLock::new();
    TABLE.get_or_init(|| {
        (0..4096)
            .map(|i| (encode(f64::from(i) / 4095.0) * 255.0).round() as u8)
            .collect()
    })
}

/// Pigment zones: broad bells stored per column and row, anchored to the actor.
struct Zones {
    gx: Vec<[f32; 6]>,
    gy: Vec<[f32; 6]>,
    pigment_x: Vec<f32>,
    pigment_y: Vec<f32>,
}

impl Zones {
    fn new(input: &ShadeInput, pitch: f64, phase: f64) -> Self {
        let [left, right] = input.eyes;
        let [nose_x, nose_y] = input.nose;
        // Centre and half-widths.
        let centers = [
            [left[0] - 12.0, left[1] + 54.0, 48.0, 34.0],
            [right[0] + 12.0, right[1] + 54.0, 48.0, 34.0],
            [left[0], left[1] + 7.0, 42.0, 26.0],
            [right[0], right[1] + 7.0, 42.0, 26.0],
            [nose_x, nose_y + 5.0, 23.0, 49.0],
            [200.0, 195.0, 112.0, 48.0],
        ];
        let bells = |origin: f64, axis: usize| -> Vec<[f32; 6]> {
            (0..input.size)
                .map(|i| {
                    centers.map(|center| {
                        let d = (origin + i as f64 * pitch - center[axis]) / center[axis + 2];
                        (-(d * d)).exp() as f32
                    })
                })
                .collect()
        };
        Self {
            gx: bells(-40.0, 0),
            gy: bells(60.0, 1),
            pigment_x: (0..input.size)
                .map(|x| ((-40.0 + x as f64 * pitch + phase * 113.0) * 0.071).sin() as f32)
                .collect(),
            pigment_y: (0..input.size)
                .map(|y| ((60.0 + y as f64 * pitch - phase * 71.0) * 0.067).sin() as f32)
                .collect(),
        }
    }

    /// Cheek, orbit, nose warmth, forehead and pigment at a pixel, in single precision.
    fn at(&self, x: usize, y: usize) -> [f64; 5] {
        let product = |i: usize| f64::from(self.gx[x][i]) * f64::from(self.gy[y][i]);
        [
            product(0).max(product(1)),
            product(2).max(product(3)),
            product(4),
            product(5),
            f64::from(self.pigment_x[x]) * f64::from(self.pigment_y[y]),
        ]
        .map(|v| f64::from(v as f32))
    }
}

/// `pixels` holds `size * size` RGBA values.
pub(super) fn shade_height(input: &ShadeInput, pixels: &mut [u8]) {
    let ShadeInput {
        height,
        size,
        skin,
        light,
        nose,
        ..
    } = *input;
    if light.power == 0.0 {
        let [r, g, b] = skin.0;
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.copy_from_slice(&[r, g, b, 255]);
        }
        return;
    }
    let pitch = 480.0 / size as f64;
    let radians = input.tilt.to_radians();
    let (sin, cos) = radians.sin_cos();
    let screen_x = light.direction;
    let screen_y = -light.elevation;
    let lx0 = cos * screen_x + sin * screen_y;
    let ly0 = -sin * screen_x + cos * screen_y;
    let ray_depth = light.ray_depth;
    let light_length = (lx0 * lx0 + ly0 * ly0 + ray_depth * ray_depth).sqrt();
    let (lx, ly, lz) = (
        lx0 / light_length,
        ly0 / light_length,
        ray_depth / light_length,
    );
    let base = linear_skin(skin, light);
    let ceiling = 0.985 / base[0].max(base[1]).max(base[2]).max(1e-8);
    let unit = |v: f64| v.clamp(0.0, 1.0);
    let power = unit(light.power);
    let softness = unit(light.softness);
    let shadow_scale = 1.0 - 0.38 * softness;
    let fill = unit(light.fill);
    let rim = unit(light.rim);
    let contact = unit(light.contact);
    let sheen = unit(light.sheen);
    let skin_material = unit(input.material);
    // Half vector for a viewer looking down the front axis.
    let half_scale = 1.0 / (2.0 + 2.0 * lz).sqrt();
    let stride = 68.0 / pitch / 12.0;
    let ambient = 0.24 + fill * 0.34;
    let direct = 1.12 * (1.0 - fill * 0.4) * (1.0 - softness * 0.12);
    let table = encoded();
    let lookup = |value: f64| table[(value.clamp(0.0, 0.985) * 4095.0).round() as usize];
    // Pigment stays anchored to the actor even as the expression changes.
    let zones = (skin_material > 0.0).then(|| Zones::new(input, pitch, unit(input.phase)));
    let at = |x: usize, y: usize| f64::from(height[y * size + x]);

    for (i, pixel) in pixels
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .take(size * size)
        .enumerate()
    {
        let (x, y) = (i % size, i / size);
        let (ym, yp) = (y.saturating_sub(1), (y + 1).min(size - 1));
        let (xm, xp) = (x.saturating_sub(1), (x + 1).min(size - 1));
        let dzdx = (at(xp, y) - at(xm, y)) / ((xp - xm) as f64 * pitch);
        let dzdy = (at(x, yp) - at(x, ym)) / ((yp - ym) as f64 * pitch);
        let (mut nx, mut ny, mut nz) = (-dzdx, -dzdy, 1.0);
        let normal_length = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
        nx *= normal_length;
        ny *= normal_length;
        nz *= normal_length;
        let diffuse = (nx * lx + ny * ly + nz * lz).max(0.0);

        let mut visibility = 1.0;
        let px = -40.0 + x as f64 * pitch;
        let py = 60.0 + y as f64 * pitch;
        if input.cast && (px - nose[0]).abs() <= 72.0 && (py - nose[1]).abs() <= 65.0 {
            let receiver = at(x, y);
            let mut blocker: f64 = 0.0;
            for k in 1..=12 {
                let step = f64::from(k) * stride;
                let sx = (x as f64 + lx0 * step).round();
                let sy = (y as f64 + ly0 * step).round();
                if sx < 0.0 || sx >= size as f64 || sy < 0.0 || sy >= size as f64 {
                    break;
                }
                let rise = (at(sx as usize, sy as usize) - receiver) / (step * pitch) - ray_depth;
                blocker = blocker.max(rise);
            }
            let occlusion = smoothstep(0.005, 0.045 + softness * 0.065, blocker);
            visibility = 1.0 - 0.65 * contact * shadow_scale * occlusion;
        }

        // Keep the palette's exposure range while giving the relief a visible key/fill range.
        let grade = ambient + direct * diffuse * visibility;
        let mut factor = 1.0 + power * (grade - 1.0);

        let (mut red, mut green, mut blue) = (1.0, 1.0, 1.0);
        let mut scatter = 0.0;
        let mut local_sheen = 0.0;
        if let Some(zones) = &zones {
            let [cheek, orbit, nose_warmth, forehead, pigment] = zones.at(x, y);
            // A broad orbital recess receives less skylight, even on the lit side.
            factor -= power * contact * skin_material * orbit * 0.18;
            let warmth = skin_material
                * (cheek * 0.035 + nose_warmth * 0.035 + forehead * 0.008 + pigment * 0.006);
            let cool = skin_material * orbit * 0.055;
            red += warmth - cool * 0.9;
            green += warmth * 0.12 + cool * 0.06 + skin_material * forehead * 0.003;
            blue += cool * 0.95 - warmth * 0.46;
            local_sheen = skin_material * (nose_warmth * 0.13 + forehead * 0.065);

            // A small red-biased lift around the terminator approximates shallow skin
            // diffusion without blurring speculars or shadow visibility.
            let t = unit((diffuse - 0.015) / 0.765);
            let terminator = 4.0 * t * (1.0 - t);
            scatter = skin_material * terminator * 0.055 * (1.0 - diffuse) * direct * visibility;
        }

        // A restrained broad highlight follows the nose and forehead curvature.
        let spec_dot = ((nx * lx + ny * ly + nz * (1.0 + lz)) * half_scale).max(0.0);
        let spec2 = spec_dot * spec_dot;
        let spec4 = spec2 * spec2;
        let spec8 = spec4 * spec4;
        let spec16 = spec8 * spec8;
        let skin_lobe = spec8 * spec4;
        let spec = (sheen * 0.14 * spec16 * spec8 + local_sheen * skin_lobe) * diffuse;
        let edge = rim * 0.24 * (1.0 - nz) * (1.0 - nz);
        factor = (factor + power * (spec * visibility + edge))
            .max(0.0)
            .min(ceiling);
        pixel.copy_from_slice(&[
            lookup(base[0] * (factor + scatter) * red),
            lookup(base[1] * (factor + scatter * 0.24) * green),
            lookup(base[2] * factor * blue),
            255,
        ]);
    }
}
