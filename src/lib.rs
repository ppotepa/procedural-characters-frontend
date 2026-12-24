//! In-place processing of tightly packed RGBA8 portraits.
pub mod animation;
pub mod articulation;
pub mod atlas;
pub mod character;
mod color;
mod diffusion;
pub mod emotion;
mod features;
#[cfg(feature = "figure")]
pub mod figure;
#[cfg(feature = "solid")]
pub mod geometry;
#[cfg(feature = "solid")]
pub mod materials;
/// Material identifiers shared with the JS renderer and PCGE records.
pub mod material_ids {
    include!(concat!(env!("OUT_DIR"), "/material_ids.rs"));
}
pub mod performance;
#[cfg(feature = "solid")]
pub mod postfx;
#[cfg(feature = "solid")]
pub mod renderer;
pub mod scene;
#[cfg(feature = "solid")]
pub mod sculpt;
pub mod speech;
mod stabilization;
#[cfg(feature = "flat")]
pub mod svg;
#[cfg(target_arch = "wasm32")]
mod wasm_scene;
mod window;
pub use color::ColorPalette;
pub use features::{feature_map, Feature};
pub use stabilization::{stabilize, Reference};
pub use window::View as Window;
const LCD: [[u8; 3]; 4] = [[16, 47, 50], [50, 96, 81], [135, 172, 103], [231, 239, 172]];
const INK: [[u8; 3]; 2] = [[24, 23, 36], [248, 237, 211]];
const MONO: [[u8; 3]; 6] = [[18; 3], [65; 3], [115; 3], [163; 3], [208; 3], [250; 3]];
const TRI3: [[u8; 3]; 3] = [[24, 34, 56], [181, 113, 88], [255, 231, 176]];

#[derive(Clone, Copy)]
pub enum MonochromePalette {
    Handheld,
    Ink,
    Mono,
    Tri3,
}
#[derive(Clone, Copy)]
pub enum Dither {
    None,
    Bayer2,
    Bayer4,
    BlueNoise32,
    Floyd,
    Atkinson,
}

/// Compatibility name for callers using ordered patterns.
pub type OrderedDither = Dither;

impl Dither {
    fn threshold(self, x: usize, y: usize) -> f64 {
        match self {
            Self::None | Self::Floyd | Self::Atkinson => 0.5,
            Self::Bayer2 => (f64::from(BAYER2[(y % 2) * 2 + x % 2]) + 0.5) / 4.0,
            Self::Bayer4 => (f64::from(BAYER4[(y % 4) * 4 + x % 4]) + 0.5) / 16.0,
            Self::BlueNoise32 => {
                let ranks = include_bytes!("../blue-ranks.bin").as_chunks::<2>().0;
                let rank = u16::from_le_bytes(ranks[(y % 32) * 32 + x % 32]);
                (f64::from(rank) + 0.5) / 1024.0
            }
        }
    }
}

include!(concat!(env!("OUT_DIR"), "/dither_matrices.rs"));

fn light(rgb: &[u8]) -> f64 {
    (0.2126 * rgb[0] as f64 + 0.7152 * rgb[1] as f64 + 0.0722 * rgb[2] as f64) / 255.0
}

fn row_stride(rgba: &[u8], width: usize, amount: u32) -> Result<usize, &'static str> {
    let stride = width.checked_mul(4).ok_or("width overflow")?;
    if stride == 0 || rgba.is_empty() || !rgba.len().is_multiple_of(stride) || amount > 100 {
        return Err("invalid dimensions or strength");
    }
    Ok(stride)
}

/// Apply the handheld palette and a 4x4 Bayer screen. Amount is a percentage.
/// Alpha and fully transparent pixels remain untouched. Errors precede writes.
pub fn lcd_bayer(rgba: &mut [u8], width: usize, amount: u32) -> Result<(), &'static str> {
    monochrome(
        rgba,
        width,
        amount,
        MonochromePalette::Handheld,
        Dither::Bayer4,
    )
}

/// Quantize to a brightness ramp, preserving alpha and transparent pixels.
pub fn monochrome(
    rgba: &mut [u8],
    width: usize,
    amount: u32,
    palette: MonochromePalette,
    dither: Dither,
) -> Result<(), &'static str> {
    if matches!(dither, Dither::Floyd | Dither::Atkinson) {
        return monochrome_guided(
            rgba,
            width,
            TonalAdjustments {
                amount,
                contrast: 0.0,
                saturation: 0.0,
                alpha: 0,
            },
            None,
            palette,
            dither,
        );
    }
    let stride = row_stride(rgba, width, amount)?;
    let ramp = Ramp::new(palette, dither);
    let strength = amount as f64 / 100.0;
    for (y, row) in rgba.chunks_exact_mut(stride).enumerate() {
        for (x, p) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            if p[3] == 0 {
                continue;
            }
            let l = light(p);
            let color = ramp.color(l, x, y, strength);
            p[..3].copy_from_slice(&color);
        }
    }
    Ok(())
}

struct Ramp {
    colors: &'static [[u8; 3]],
    levels: [f64; 6],
    dither: Dither,
}
impl Ramp {
    fn new(palette: MonochromePalette, dither: Dither) -> Self {
        let colors: &[[u8; 3]] = match palette {
            MonochromePalette::Handheld => &LCD,
            MonochromePalette::Ink => &INK,
            MonochromePalette::Mono => &MONO,
            MonochromePalette::Tri3 => &TRI3,
        };
        let mut levels = [0.0; 6];
        for (level, color) in levels.iter_mut().zip(colors) {
            *level = light(color);
        }

        Self {
            colors,
            levels,
            dither,
        }
    }
    fn color(&self, l: f64, x: usize, y: usize, strength: f64) -> [u8; 3] {
        let mut i = 0;
        while i + 1 < self.colors.len() && l > self.levels[i + 1] {
            i += 1;
        }
        if i + 1 < self.colors.len() && l > self.levels[i] {
            // In one dimension the closest segment has the smallest pair penalty.
            let high = l - self.levels[i] > self.levels[i + 1] - l;
            let base = i + usize::from(high);
            let other = i + usize::from(!high);
            let delta = self.levels[other] - self.levels[base];
            let dot = (l - self.levels[base]) * delta;
            let ratio = dot / (delta * delta);
            let t = self.dither.threshold(x, y);
            let rank = if high { 1.0 - t } else { t };
            i = if dot * ratio > 0.035 * (delta * delta) && ratio > 0.5 + (rank - 0.5) * strength {
                other
            } else {
                base
            };
        }
        self.colors[i]
    }
}

/// Quantize RGB channels to five bits using the PSX ordered matrix.
pub fn psx(rgba: &mut [u8], width: usize, amount: u32) -> Result<(), &'static str> {
    psx_adjusted(rgba, width, amount, 0.0, 0.0, 0)
}

/// Apply tonal adjustments and an optional alpha cutoff before PSX quantization.
pub fn psx_adjusted(
    rgba: &mut [u8],
    width: usize,
    amount: u32,
    contrast: f64,
    saturation: f64,
    alpha: u8,
) -> Result<(), &'static str> {
    psx_guided(rgba, width, amount, contrast, saturation, alpha, None)
}

/// Per-pixel contour shade, contour detail, feature ink and feature lift,
/// followed by contour and feature strengths (0 to 1).
pub type Guidance<'a> = (&'a [[f32; 4]], f64, f64);

/// Quantize RGB555 with optional contour and feature inputs.
pub fn psx_guided(
    rgba: &mut [u8],
    width: usize,
    amount: u32,
    contrast: f64,
    saturation: f64,
    alpha: u8,
    guidance: Option<Guidance<'_>>,
) -> Result<(), &'static str> {
    quantize_adjusted(
        rgba,
        width,
        TonalAdjustments {
            amount,
            contrast,
            saturation,
            alpha,
        },
        guidance,
        PalettePass::Psx,
    )
}

/// Input adjustments shared by the ordered quantizers.
#[derive(Clone, Copy)]
pub struct TonalAdjustments {
    pub amount: u32,
    pub contrast: f64,
    pub saturation: f64,
    pub alpha: u8,
}

/// Quantize a brightness ramp using tonal adjustments and optional guidance.
pub fn monochrome_guided(
    rgba: &mut [u8],
    width: usize,
    tone: TonalAdjustments,
    guidance: Option<Guidance<'_>>,
    palette: MonochromePalette,
    dither: Dither,
) -> Result<(), &'static str> {
    quantize_adjusted(
        rgba,
        width,
        tone,
        guidance,
        PalettePass::Monochrome(Ramp::new(palette, dither)),
    )
}

/// Quantize a tile with a prepared OKLab palette.
pub fn color_guided(
    rgba: &mut [u8],
    width: usize,
    tone: TonalAdjustments,
    guidance: Option<Guidance<'_>>,
    palette: &ColorPalette,
    dither: Dither,
) -> Result<(), &'static str> {
    quantize_adjusted(
        rgba,
        width,
        tone,
        guidance,
        PalettePass::Color(palette, dither),
    )
}

/// Quantize each channel to uniform levels, or use zero levels for tone only.
pub fn channel_levels(
    rgba: &mut [u8],
    width: usize,
    tone: TonalAdjustments,
    guidance: Option<Guidance<'_>>,
    levels: u32,
    dither: Dither,
) -> Result<(), &'static str> {
    if levels == 1 || levels > 256 {
        return Err("invalid number of channel levels");
    }
    let step = if levels >= 2 {
        255.0 / f64::from(levels - 1)
    } else {
        0.0
    };
    quantize_adjusted(
        rgba,
        width,
        tone,
        guidance,
        PalettePass::Levels(step, dither),
    )
}

enum PalettePass<'a> {
    Levels(f64, Dither),
    Psx,
    Monochrome(Ramp),
    Color(&'a ColorPalette, Dither),
}

fn quantize_adjusted(
    rgba: &mut [u8],
    width: usize,
    tone: TonalAdjustments,
    guidance: Option<Guidance<'_>>,
    mode: PalettePass<'_>,
) -> Result<(), &'static str> {
    let TonalAdjustments {
        amount,
        contrast,
        saturation,
        alpha,
    } = tone;
    let stride = row_stride(rgba, width, amount)?;
    if !(-100.0..=100.0).contains(&contrast) || !(-100.0..=100.0).contains(&saturation) {
        return Err("invalid tonal adjustments");
    }
    if guidance.is_some_and(|(mask, _, _)| mask.len() != rgba.len() / 4) {
        return Err("invalid guidance dimensions");
    }
    let gain = 1.0 + contrast / 100.0;
    let chroma = gain * (1.0 + saturation / 100.0);
    let strength = amount as f64 / 100.0;
    let dither = match &mode {
        PalettePass::Psx => Dither::None,
        PalettePass::Monochrome(ramp) => ramp.dither,
        PalettePass::Color(_, dither) | PalettePass::Levels(_, dither) => *dither,
    };
    let mut diffusion = diffusion::Diffusion::new(width, strength, dither);
    let cutoff = alpha.max(1);
    let height = rgba.len() / stride;
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) * 4;
            let across = x + 1 < width && rgba[i + 7] >= cutoff;
            let below = y + 1 < height && rgba[i + stride + 3] >= cutoff;
            let pixel = &mut rgba[i..i + 4];
            if alpha != 0 {
                pixel[3] = if pixel[3] >= alpha { 255 } else { 0 };
            }
            if pixel[3] == 0 {
                continue;
            }
            let tone = 0.2126 * f64::from(pixel[0])
                + 0.7152 * f64::from(pixel[1])
                + 0.0722 * f64::from(pixel[2]);
            let mut bias = 127.5 * (1.0 - gain) + tone * (gain - chroma);
            let mut protect = 1.0;
            if let Some((mask, edges, emphasis)) = guidance {
                let [shade, detail, ink, lift] = mask[y * width + x].map(f64::from);
                protect -= edges * detail;
                bias += edges * shade;
                if emphasis != 0.0 {
                    let level = tone * chroma + bias;
                    let highlight = if lift == 0.0 {
                        0.0
                    } else {
                        (60.0 + 172.0 * lift - level).max(0.0)
                    };
                    bias += emphasis * (ink * (20.0 - level).min(0.0) + highlight);
                    protect *= 1.0 - emphasis * (2.0 * (ink + lift)).min(1.0);
                }
            }
            let rgb = std::array::from_fn(|c| {
                let error = diffusion.as_ref().map_or(0.0, |d| d.error(x, c) * protect);
                (f64::from(pixel[c]) * chroma + bias + error).clamp(0.0, 255.0)
            });
            let adjusted = match &mode {
                PalettePass::Monochrome(ramp) => {
                    let [r, g, b] = rgb;
                    ramp.color(
                        (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0,
                        x,
                        y,
                        strength * protect,
                    )
                }
                PalettePass::Color(palette, dither) => {
                    let warm =
                        (f64::from(pixel[0]) - f64::from(pixel[1].max(pixel[2]))) * chroma > 4.0;
                    let weight =
                        if matches!(dither, Dither::None | Dither::Floyd | Dither::Atkinson) {
                            0.0
                        } else {
                            strength * protect
                        };
                    palette.quantize(
                        rgb.map(|v| v.round() as u8),
                        dither.threshold(x, y),
                        weight,
                        warm,
                    )
                }
                PalettePass::Levels(step, dither) => {
                    let offset = (dither.threshold(x, y) - 0.5) * step * (strength * protect);
                    rgb.map(|value| {
                        let level = if *step == 0.0 {
                            value
                        } else {
                            ((value + offset) / step).round() * step
                        };
                        level.clamp(0.0, 255.0).round_ties_even() as u8
                    })
                }
                PalettePass::Psx => {
                    let rank = f64::from(PSX[(y % 4) * 4 + x % 4]);
                    let offset = (rank * (strength * protect) + 0.5).floor() as i16;
                    rgb.map(|channel| {
                        let bits = (channel.round() as i16 + offset).clamp(0, 255) as u8 >> 3;
                        (bits << 3) | (bits >> 2)
                    })
                }
            };
            pixel[..3].copy_from_slice(&adjusted);
            if let Some(d) = &mut diffusion {
                let errors = std::array::from_fn(|c| rgb[c] - f64::from(adjusted[c]));
                d.spread(x, errors, protect, across, below);
            }
        }
        if let Some(d) = &mut diffusion {
            d.advance();
        }
    }
    Ok(())
}

#[cfg(feature = "solid")]
/// Convert interleaved depth, unused, ink and lift into contour guidance.
/// Supply one sample per pixel from a validated RGBA8 tile.
fn contours(
    rgba: &[u8],
    width: usize,
    mask: &[[f32; 4]],
    use_depth: bool,
    cutoff: u8,
) -> Vec<[f32; 4]> {
    let light: Vec<f32> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            (0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2])) as f32
        })
        .collect();
    let mut result = mask.to_vec();
    let depth_step = (1200.0 / width as f64).max(5.0);
    for (i, out) in result.iter_mut().enumerate() {
        out[0] = 0.0;
        out[1] = 0.0;
        if rgba[4 * i + 3] < cutoff {
            continue;
        }
        let x = i % width;
        let left = if x > 0 { i - 1 } else { i };
        let right = if x + 1 < width { i + 1 } else { i };
        let up = if i >= width { i - width } else { i };
        let down = if i + width < mask.len() { i + width } else { i };
        let mut rim: f64 = 0.0;
        let mut contrast: f64 = 0.0;
        let mut sum = 0.0;
        for j in [left, right, up, down] {
            if rgba[4 * j + 3] < cutoff {
                rim = 1.0;
                continue;
            }
            let delta = f64::from(light[i]) - f64::from(light[j]);
            sum += delta;
            contrast = contrast.max(delta.abs());
        }
        let z = |j: usize| f64::from(mask[j][0]);
        if use_depth && z(i).is_finite() {
            let dx = 2.0 * z(i) - z(left) - z(right);
            let dy = 2.0 * z(i) - z(up) - z(down);
            let dx = if dx.is_nan() { 0.0 } else { dx };
            let dy = if dy.is_nan() { 0.0 } else { dy };
            rim = rim.max(((dx.max(dy) / depth_step - 1.0) * 0.55).clamp(0.0, 1.0));
        }
        out[0] =
            ((sum * 0.22).clamp(-65.0, 18.0) - rim * (16.0 + 0.29 * f64::from(light[i]))) as f32;
        out[1] = rim.max(((contrast - 10.0) / 60.0).clamp(0.0, 1.0)) as f32;
    }
    result
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    use std::cell::RefCell;
    thread_local! { static TILE: RefCell<Vec<u8>> = const {RefCell::new(Vec::new())}; }

    thread_local! {
        static KINDS: RefCell<Vec<u8>> = const {RefCell::new(Vec::new())};
        static FEATURES: RefCell<Vec<[f32;3]>> = const {RefCell::new(Vec::new())};
    }

    #[no_mangle]
    pub extern "C" fn reserve_kinds(len: usize) -> *mut u8 {
        if len == 0 || len > 4096 * 4096 {
            return std::ptr::null_mut();
        }
        KINDS.with_borrow_mut(|kinds| {
            kinds.resize(len, 0);
            kinds.as_mut_ptr()
        })
    }

    #[no_mangle]
    pub extern "C" fn apply_features(size: usize, samples: usize) -> *const [f32; 3] {
        let Ok(features) = KINDS.with_borrow(|kinds| super::feature_map(kinds, size, samples))
        else {
            return std::ptr::null();
        };
        FEATURES.with_borrow_mut(|out| {
            out.clear();
            out.extend(
                features
                    .into_iter()
                    .map(|f| [f.ink, f.lift, f32::from(f.region)]),
            );
            out.as_ptr()
        })
    }

    thread_local! { static STABILITY: RefCell<Vec<u8>> = const {RefCell::new(Vec::new())}; }

    #[no_mangle]
    pub extern "C" fn reserve_stability(count: usize) -> *mut u8 {
        if count == 0 || count > 512 * 512 {
            return std::ptr::null_mut();
        }
        STABILITY.with_borrow_mut(|bytes| {
            bytes.resize(count * 14, 0);
            bytes.as_mut_ptr()
        })
    }

    #[no_mangle]
    pub extern "C" fn apply_stability(width: usize, strength: f64) -> bool {
        STABILITY.with_borrow_mut(|bytes| {
            let count = bytes.len() / 14;
            let (output, rest) = bytes.split_at_mut(count * 4);
            let (source, rest) = rest.split_at(count * 4);
            let (raw, rest) = rest.split_at(count * 4);
            // Keep the printed tile in the existing pixel staging buffer.
            let (regions, parts) = rest.split_at(count);
            TILE.with_borrow(|printed| {
                super::stabilize(
                    source.as_chunks::<4>().0,
                    output.as_chunks_mut::<4>().0,
                    regions,
                    super::Reference {
                        raw: raw.as_chunks::<4>().0,
                        printed: printed.as_chunks::<4>().0,
                        regions: parts,
                    },
                    strength,
                    width,
                )
                .is_ok()
            })
        })
    }

    thread_local! { static MASK: RefCell<Vec<[f32;4]>> = const {RefCell::new(Vec::new())}; }

    #[no_mangle]
    pub extern "C" fn reserve_mask(pixels: usize) -> *mut [f32; 4] {
        MASK.with_borrow_mut(|mask| {
            if pixels == 0 || pixels > 512 * 512 {
                return std::ptr::null_mut();
            }
            mask.resize(pixels, [0.0; 4]);
            mask.as_mut_ptr()
        })
    }

    // The returned view expires on the next reserve call.
    #[no_mangle]
    pub extern "C" fn reserve(len: usize) -> *mut u8 {
        TILE.with_borrow_mut(|tile| {
            if len == 0 || len > 4 * 4096 * 4096 {
                tile.clear();
                return std::ptr::null_mut();
            }
            tile.resize(len, 0);
            tile.as_mut_ptr()
        })
    }

    #[no_mangle]
    pub extern "C" fn apply_psx(
        width: usize,
        amount: u32,
        contrast: f64,
        saturation: f64,
        alpha: u32,
        edges: f64,
        emphasis: f64,
        use_depth: u32,
    ) -> bool {
        let Ok(alpha) = u8::try_from(alpha) else {
            return false;
        };
        apply_adjusted(
            width,
            super::TonalAdjustments {
                amount,
                contrast,
                saturation,
                alpha,
            },
            edges,
            emphasis,
            use_depth,
            super::PalettePass::Psx,
        )
    }

    fn apply_adjusted(
        width: usize,
        tone: super::TonalAdjustments,
        edges: f64,
        emphasis: f64,
        use_depth: u32,
        mode: super::PalettePass<'_>,
    ) -> bool {
        TILE.with_borrow_mut(|tile| {
            if edges == 0.0 && emphasis == 0.0 {
                super::quantize_adjusted(tile, width, tone, None, mode).is_ok()
            } else {
                MASK.with_borrow(|mask| {
                    if super::row_stride(tile, width, tone.amount).is_err()
                        || tile.len() / 4 != mask.len()
                    {
                        return false;
                    }
                    let prepared;
                    let mask = if edges != 0.0 {
                        prepared =
                            super::contours(tile, width, mask, use_depth != 0, tone.alpha.max(1));
                        &prepared[..]
                    } else {
                        &mask[..]
                    };
                    super::quantize_adjusted(tile, width, tone, Some((mask, edges, emphasis)), mode)
                        .is_ok()
                })
            }
        })
    }

    #[no_mangle]
    pub extern "C" fn apply_monochrome(
        width: usize,
        amount: u32,
        palette: u32,
        dither: u32,
        contrast: f64,
        saturation: f64,
        alpha: u32,
        edges: f64,
        emphasis: f64,
        use_depth: u32,
    ) -> bool {
        use super::MonochromePalette::*;
        let palette = match palette {
            0 => Handheld,
            1 => Ink,
            2 => Mono,
            3 => Tri3,
            _ => return false,
        };
        let Some(dither) = decode_dither(dither) else {
            return false;
        };
        let Ok(alpha) = u8::try_from(alpha) else {
            return false;
        };
        if contrast == 0.0 && saturation == 0.0 && alpha == 0 && edges == 0.0 && emphasis == 0.0 {
            return TILE.with_borrow_mut(|tile| {
                super::monochrome(tile, width, amount, palette, dither).is_ok()
            });
        }
        apply_adjusted(
            width,
            super::TonalAdjustments {
                amount,
                contrast,
                saturation,
                alpha,
            },
            edges,
            emphasis,
            use_depth,
            super::PalettePass::Monochrome(super::Ramp::new(palette, dither)),
        )
    }

    thread_local! {
        static SWATCHES: RefCell<[[u8;3];256]> = const {RefCell::new([[0;3];256])};
        static COLOR: RefCell<Option<super::ColorPalette>> = const {RefCell::new(None)};
    }

    #[no_mangle]
    pub extern "C" fn swatches() -> *mut [u8; 3] {
        SWATCHES.with_borrow_mut(|swatches| swatches.as_mut_ptr())
    }

    #[no_mangle]
    pub extern "C" fn prepare_color(count: usize, restrict_warm: u32) -> bool {
        if count == 0 || count > 256 {
            return false;
        }
        SWATCHES.with_borrow(|swatches| {
            let Ok(palette) = super::ColorPalette::new(&swatches[..count], restrict_warm != 0)
            else {
                return false;
            };
            COLOR.with_borrow_mut(|slot| *slot = Some(palette));
            true
        })
    }

    #[no_mangle]
    pub extern "C" fn apply_color(
        width: usize,
        amount: u32,
        dither: u32,
        contrast: f64,
        saturation: f64,
        alpha: u32,
        edges: f64,
        emphasis: f64,
        use_depth: u32,
    ) -> bool {
        let Some(dither) = decode_dither(dither) else {
            return false;
        };
        let Ok(alpha) = u8::try_from(alpha) else {
            return false;
        };
        let tone = super::TonalAdjustments {
            amount,
            contrast,
            saturation,
            alpha,
        };
        COLOR.with_borrow(|palette| {
            palette.as_ref().is_some_and(|palette| {
                apply_adjusted(
                    width,
                    tone,
                    edges,
                    emphasis,
                    use_depth,
                    super::PalettePass::Color(palette, dither),
                )
            })
        })
    }

    #[no_mangle]
    pub extern "C" fn apply_levels(
        width: usize,
        amount: u32,
        levels: u32,
        dither: u32,
        contrast: f64,
        saturation: f64,
        alpha: u32,
        edges: f64,
        emphasis: f64,
        use_depth: u32,
    ) -> bool {
        let Some(dither) = decode_dither(dither) else {
            return false;
        };
        let Ok(alpha) = u8::try_from(alpha) else {
            return false;
        };
        if levels == 1 || levels > 256 {
            return false;
        }
        let step = if levels >= 2 {
            255.0 / f64::from(levels - 1)
        } else {
            0.0
        };
        let tone = super::TonalAdjustments {
            amount,
            contrast,
            saturation,
            alpha,
        };
        apply_adjusted(
            width,
            tone,
            edges,
            emphasis,
            use_depth,
            super::PalettePass::Levels(step, dither),
        )
    }

    fn decode_dither(dither: u32) -> Option<super::Dither> {
        use super::Dither;
        Some(match dither {
            0 => Dither::None,
            1 => Dither::Bayer2,
            2 => Dither::Bayer4,
            3 => Dither::BlueNoise32,
            4 => Dither::Floyd,
            5 => Dither::Atkinson,
            _ => return None,
        })
    }

    #[no_mangle]
    pub extern "C" fn apply(width: usize, amount: u32) -> bool {
        TILE.with_borrow_mut(|tile| super::lcd_bayer(tile, width, amount).is_ok())
    }
}

#[test]
fn npc14() {
    let mut tile = *include_bytes!("../fixtures/lcd96/input.rgba");
    lcd_bayer(&mut tile, 96, 72).unwrap();
    let expected = include_bytes!("../fixtures/lcd96/expected.rgba");
    assert_eq!(tile.iter().zip(expected).position(|(a, b)| a != b), None);
}

#[test]
fn rejects_partial_rows() {
    let mut data = [42; 7];
    for width in [0, 1, usize::MAX] {
        assert!(lcd_bayer(&mut data, width, 50).is_err());
    }
    assert_eq!(data, [42; 7]);
}

#[test]
fn psx_rounds_negative_ties_towards_positive_infinity() {
    // At 50%, matrix rank -3 maps to -1 just like Math.round(-1.5).
    let mut tile = [8, 8, 8, 255, 8, 8, 8, 128, 9, 8, 0, 255, 9, 8, 0, 0];
    psx(&mut tile, 4, 50).unwrap();
    assert_eq!(tile, [0, 0, 0, 255, 8, 8, 8, 128, 8, 0, 0, 255, 9, 8, 0, 0]);
}
