//! The key light and what its depth map hides from it.
use super::{cross, dot, unit, Tile};

pub(super) struct LightSpace {
    horizontal: [f32; 3],
    vertical: [f32; 3],
    pub(super) key: [f32; 3],
}
impl LightSpace {
    pub(super) fn new(key: [f32; 3]) -> Self {
        let key = unit(key);
        let up = if key[1].abs() > 0.999 {
            [0.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let horizontal = unit(cross(up, key));
        let vertical = cross(key, horizontal);
        Self {
            horizontal,
            vertical,
            key,
        }
    }
    pub(super) fn project(&self, [x, y, z]: [f32; 3], size: usize) -> ([f32; 2], f32) {
        let q = [x, y - 400.0, z];
        let scale = size as f32 * 0.5;
        (
            [
                (1.0 + dot(self.horizontal, q) / 520.0) * scale,
                (1.0 - dot(self.vertical, q) / 520.0) * scale,
            ],
            dot(self.key, q),
        )
    }
    pub(super) fn visibility(&self, map: &Tile, world: [f32; 3], cosine: f32) -> f32 {
        let ([x, y], depth) = self.project(world, map.size);
        let limit = map.size as f32;
        if x < 0.0 || y < 0.0 || x >= limit || y >= limit || depth.abs() > 680.0 {
            return 1.0;
        }
        // A coarser map needs more room before a surface shades itself.
        let coarse = (512.0 / limit).max(1.0);
        let bias = (0.0008 + 0.0025 * (1.0 - cosine)) * 1360.0 * coarse;
        let mut lit = 0.0;
        for dy in -2..=2 {
            for dx in -2..=2 {
                let sx = (x + dx as f32 * 0.00115 * limit)
                    .floor()
                    .clamp(0.0, limit - 1.0) as usize;
                let sy = (y + dy as f32 * 0.00115 * limit)
                    .floor()
                    .clamp(0.0, limit - 1.0) as usize;
                lit += f32::from(depth + bias >= map.depth[sy * map.size + sx]);
            }
        }
        lit / 25.0
    }
}
