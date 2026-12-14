//! Native post-processing of rendered portrait tiles.
use crate::{
    channel_levels, color_guided, contours, feature_map, monochrome_guided, psx_guided,
    renderer::Tile, ColorPalette, Dither, MonochromePalette, TonalAdjustments,
};

pub enum Quantizer<'a> {
    Psx,
    Monochrome(MonochromePalette, Dither),
    Color(&'a ColorPalette, Dither),
    Levels(u32, Dither),
}

pub struct Options {
    pub tone: TonalAdjustments,
    /// Percentage of contour shading.
    pub edges: f64,
    pub use_depth: bool,
    /// Percentage of feature emphasis.
    pub features: f64,
}

pub struct MaterialGuide<'a> {
    pub materials: &'a [u8],
    pub samples: usize,
}

/// Apply PostFX in place and return the semantic regions for stabilization.
/// A supersampled guide is optional, with the tile material IDs used by default.
pub fn apply(
    tile: &mut Tile,
    quantizer: Quantizer<'_>,
    options: &Options,
    guide: Option<MaterialGuide<'_>>,
) -> Result<Vec<u8>, &'static str> {
    let count = tile
        .size
        .checked_mul(tile.size)
        .ok_or("tile dimensions overflow")?;
    if count == 0
        || count.checked_mul(4) != Some(tile.rgba.len())
        || tile.depth.len() != count
        || tile.materials.len() != count
        || [options.edges, options.features]
            .iter()
            .any(|v| !(0.0..=100.0).contains(v))
    {
        return Err("invalid tile or post-processing strength");
    }
    let guide = guide.unwrap_or(MaterialGuide {
        materials: &tile.materials,
        samples: 1,
    });
    let features = feature_map(guide.materials, tile.size, guide.samples)?;
    let regions = features.iter().map(|f| f.region).collect();
    let mut mask: Vec<_> = features
        .iter()
        .zip(&tile.depth)
        .map(|(f, &z)| [z, 0.0, f.ink, f.lift])
        .collect();
    let edge_strength = options.edges / 100.0;
    let emphasis = options.features / 100.0 * (128.0 / tile.size as f64).min(1.0);
    if edge_strength != 0.0 {
        mask = contours(
            &tile.rgba,
            tile.size,
            &mask,
            options.use_depth,
            options.tone.alpha.max(1),
        );
    }
    let guidance = (edge_strength != 0.0 || emphasis != 0.0).then_some((
        mask.as_slice(),
        edge_strength,
        emphasis,
    ));
    let tone = options.tone;
    match quantizer {
        Quantizer::Psx => psx_guided(
            &mut tile.rgba,
            tile.size,
            tone.amount,
            tone.contrast,
            tone.saturation,
            tone.alpha,
            guidance,
        ),
        Quantizer::Monochrome(palette, dither) => {
            monochrome_guided(&mut tile.rgba, tile.size, tone, guidance, palette, dither)
        }
        Quantizer::Color(palette, dither) => {
            color_guided(&mut tile.rgba, tile.size, tone, guidance, palette, dither)
        }
        Quantizer::Levels(levels, dither) => {
            channel_levels(&mut tile.rgba, tile.size, tone, guidance, levels, dither)
        }
    }?;
    Ok(regions)
}

#[test]
fn native_tile_preserves_alpha_and_reports_feature_regions() {
    let mut tile = Tile {
        size: 2,
        rgba: vec![
            110, 120, 130, 255, 90, 100, 110, 255, 17, 18, 19, 0, 105, 110, 115, 255,
        ],
        depth: vec![110.0, 65.0, f32::NEG_INFINITY, 75.0],
        materials: vec![15, 7, 0, 12],
    };
    let regions = apply(
        &mut tile,
        Quantizer::Psx,
        &Options {
            tone: TonalAdjustments {
                amount: 100,
                contrast: 12.0,
                saturation: 14.0,
                alpha: 128,
            },
            edges: 28.0,
            use_depth: true,
            features: 25.0,
        },
        None,
    )
    .unwrap();
    assert_eq!(regions, [1, 2, 0, 1]);
    assert_eq!(&tile.rgba[8..12], &[17, 18, 19, 0]);
    assert_eq!(tile.rgba[3], 255);
    assert_eq!(tile.rgba[0], (tile.rgba[0] & 248) | (tile.rgba[0] >> 5));
}
