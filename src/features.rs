//! Reduce supersampled portrait material IDs to feature coverage.
use crate::material_ids;
#[derive(Clone, Copy, Default)]
pub struct Feature {
    pub ink: f32,
    pub lift: f32,
    pub region: u8,
}

pub fn feature_map(
    kinds: &[u8],
    size: usize,
    samples: usize,
) -> Result<Vec<Feature>, &'static str> {
    let side = size
        .checked_mul(samples)
        .ok_or("guide dimensions overflow")?;
    if size == 0 || samples == 0 || side.checked_mul(side) != Some(kinds.len()) {
        return Err("invalid guide dimensions");
    }
    let count = size * size;
    let weights: Vec<_> = (0..samples)
        .map(|i| 1.0 - ((i as f64 + 0.5) / samples as f64 - 0.5).abs() * 1.5)
        .collect();
    let sum = weights.iter().sum::<f64>();
    let total = sum * sum;
    let mut coverage = vec![[0.0_f32; 4]; count];
    let mut out = vec![Feature::default(); count];
    for y in 0..size {
        for x in 0..size {
            let mut bins = [0.0_f32; material_ids::COUNT];
            for v in 0..samples {
                let start = (y * samples + v) * side + x * samples;
                for u in 0..samples {
                    if let Some(bin) = bins.get_mut(usize::from(kinds[start + u])) {
                        *bin = (f64::from(*bin) + weights[u] * weights[v] / total) as f32;
                    }
                }
            }
            let coverage_of = |id: u8| f64::from(bins[id as usize]);
            let sclera = coverage_of(material_ids::SCLERA);
            let iris = coverage_of(material_ids::IRIS);
            let pupil = coverage_of(material_ids::PUPIL);
            let brow = coverage_of(material_ids::BROW);
            let crease = coverage_of(material_ids::CREASE);
            let fabric = coverage_of(material_ids::FABRIC);
            let trim = coverage_of(material_ids::TRIM);
            let upper = coverage_of(material_ids::UPPER);
            let lower = coverage_of(material_ids::LOWER);
            let mouth = coverage_of(material_ids::MOUTH);
            let teeth = coverage_of(material_ids::TEETH);
            let hair = coverage_of(material_ids::HAIR);
            let frame = coverage_of(material_ids::FRAME);
            let hat = coverage_of(material_ids::HAT);
            let nostril = coverage_of(material_ids::NOSTRIL);
            let dark = (pupil * 2.0 + iris * 0.65)
                .max(brow * 0.62)
                .max(crease * 1.4)
                .max(nostril * 2.2)
                .max(mouth * 1.4) as f32;
            let light = (sclera * 1.9).max(teeth * 1.35).max(lower * 0.35) as f32;
            let i = y * size + x;
            coverage[i] = [frame as f32, upper as f32, dark, light];
            out[i].region = if f64::from(dark) + f64::from(light) + frame + upper > 0.025 {
                1
            } else if fabric + trim > 0.5 {
                2
            } else if hair > 0.5 {
                3
            } else if hat > 0.5 {
                4
            } else {
                0
            };
        }
    }
    for i in 0..count {
        let x = i % size;
        let l = if x > 0 { i - 1 } else { i };
        let r = if x + 1 < size { i + 1 } else { i };
        let u = if i >= size { i - size } else { i };
        let d = if i + size < count { i + size } else { i };
        let [edge, lips, dark, light] = coverage[i].map(f64::from);
        let rim = |j: usize| f64::from(coverage[j][0]);
        let ridge = (edge > rim(l) && edge >= rim(r)) || (edge > rim(u) && edge >= rim(d));
        let region = out[i].region;
        if edge > 0.44 || (ridge && edge > 0.115) {
            out[i].ink = 1.0;
        } else if lips > 0.13
            && lips > f64::from(coverage[u][1])
            && lips >= f64::from(coverage[d][1])
        {
            out[i].ink = 0.93;
        } else if dark > 0.19 && dark >= light * 0.72 {
            out[i].ink = (dark * 1.22).min(0.94) as f32;
        } else if light > 0.16 {
            out[i].lift = light.min(1.0) as f32;
        } else if rim(l).max(rim(r)).max(rim(u)).max(rim(d)) > 0.24 {
            out[i].lift = if region == 3 { 0.16 } else { 0.32 };
        } else if matches!(region, 3 | 4) && [l, r, u, d].iter().any(|&j| out[j].region != region) {
            out[i].ink = 0.25;
        }
    }
    Ok(out)
}
