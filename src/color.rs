//! Prepared OKLab palette for repeated quantization.
type Point = [f64; 3];

struct Pair {
    index: usize,
    delta: Point,
    length2: f64,
    penalty: f64,
}

struct Color {
    rgb: [u8; 3],
    point: Point,
    pairs: Vec<Pair>,
    warm: bool,
}

pub struct ColorPalette {
    linear: [f64; 256],
    colors: Vec<Color>,
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn difference(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}

fn coordinates(linear: &[f64; 256], [r, g, b]: [u8; 3]) -> Point {
    let [r, g, b] = [r, g, b].map(|v| linear[usize::from(v)]);
    let l = (0.41222147 * r + 0.53633254 * g + 0.05144599 * b).cbrt();
    let m = (0.2119035 * r + 0.68069955 * g + 0.10739696 * b).cbrt();
    let s = (0.08830246 * r + 0.28171884 * g + 0.6299787 * b).cbrt();
    [
        0.21045426 * l + 0.79361779 * m - 0.00407205 * s,
        1.2 * (1.9779985 * l - 2.4285922 * m + 0.4505937 * s),
        1.2 * (0.02590404 * l + 0.78277177 * m - 0.80867577 * s),
    ]
}

impl ColorPalette {
    /// Preserve swatch order for resolving ties. The CGA palette uses all
    /// swatches for warm inputs, as does a palette without any warm swatches.
    pub fn new(swatches: &[[u8; 3]], restrict_warm: bool) -> Result<Self, &'static str> {
        if swatches.is_empty() || swatches.len() > 256 {
            return Err("expected 1 to 256 palette swatches");
        }
        let linear = std::array::from_fn(|i| {
            let c = i as f64 / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        let points: Vec<_> = swatches
            .iter()
            .map(|&rgb| coordinates(&linear, rgb))
            .collect();
        let warm = |[r, g, b]: [u8; 3]| {
            i16::from(g) <= i16::from(r) + 4 && i16::from(b) <= i16::from(r) + 24
        };
        let restrict = restrict_warm && swatches.iter().copied().any(warm);
        let colors = swatches
            .iter()
            .zip(&points)
            .enumerate()
            .map(|(i, (&rgb, &point))| {
                let pairs = points
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| i != *j)
                    .map(|(index, &other)| {
                        let delta = difference(other, point);
                        let length2 = dot(delta, delta);
                        let penalty = 0.075 * (delta[1] * delta[1] + delta[2] * delta[2]);
                        Pair {
                            index,
                            delta,
                            length2,
                            penalty,
                        }
                    })
                    .collect();
                Color {
                    rgb,
                    point,
                    pairs,
                    warm: !restrict || warm(rgb),
                }
            })
            .collect();
        Ok(Self { linear, colors })
    }

    /// Select a palette swatch for an RGB input rounded to eight bits.
    /// Warm classification is supplied by the caller before tone or diffusion.
    pub fn quantize(&self, rgb: [u8; 3], threshold: f64, strength: f64, warm: bool) -> [u8; 3] {
        let point = coordinates(&self.linear, rgb);
        let mut closest = 0;
        let mut distance = f64::INFINITY;
        for (i, color) in self.colors.iter().enumerate() {
            if warm && !color.warm {
                continue;
            }
            let delta = difference(point, color.point);
            let d = dot(delta, delta);
            if d < distance {
                distance = d;
                closest = i;
            }
        }
        let base = &self.colors[closest];
        if strength == 0.0 || distance == 0.0 {
            return base.rgb;
        }
        let delta = difference(point, base.point);
        let mut choice = base;
        let mut best = 0.0;
        for pair in &base.pairs {
            let other = &self.colors[pair.index];
            if warm && !other.warm {
                continue;
            }
            let projection = dot(delta, pair.delta);
            if projection <= 0.0 {
                continue;
            }
            let ratio = projection / pair.length2;
            let improvement = projection * ratio - 0.035 * pair.length2 - pair.penalty;
            if improvement > best {
                best = improvement;
                let rank = if pair.delta[0] > 0.0 {
                    threshold
                } else {
                    1.0 - threshold
                };
                choice = if ratio > 0.5 + (rank - 0.5) * strength {
                    other
                } else {
                    base
                };
            }
        }
        choice.rgb
    }
}

#[test]
fn matches_js_color_palettes() {
    let mut reference = include_bytes!("../../fixtures/color-palettes.bin").as_slice();
    while !reference.is_empty() {
        let count = usize::from(reference[0]);
        let restrict = reference[1] != 0;
        let (colors, samples) = reference[2..].split_at(count * 3);
        let (samples, rest) = samples.split_at(256 * 9);
        let palette = ColorPalette::new(colors.as_chunks::<3>().0, restrict).unwrap();
        for row in samples.as_chunks::<9>().0 {
            let [r, g, b, rank, amount, warm, rr, gg, bb] = *row;
            let actual = palette.quantize(
                [r, g, b],
                (f64::from(rank) + 0.5) / 16.0,
                f64::from(amount) / 100.0,
                warm != 0,
            );
            assert_eq!(actual, [rr, gg, bb], "{row:?}");
        }
        reference = rest;
    }
}
