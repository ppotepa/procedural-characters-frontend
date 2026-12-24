//! From light to colour: tones, shades, pen lines and brush strokes.
use super::math::{clamp, mix, noise, step};
use super::raster::Points;
use super::scene::{Material, Stuff};
use super::style::Style;

pub(super) type Color = [f64; 3];
/// The black of a pen.
pub(super) const PEN: Color = [18.0, 14.0, 20.0];

pub(super) fn mixc(a: Color, b: Color, t: f64) -> Color {
    super::math::mixv(a, b, t)
}

/// From dark to light: shadows go cool (skin goes red), lights go warm.
pub(super) fn ramp(m: &Material, light: f64, style: &Style) -> Color {
    let l = clamp(light, 0.0, 1.3);
    let c = m.color;
    if l < 0.62 {
        let deep = match m.stuff {
            Stuff::Skin => [74.0, 22.0, 34.0],
            Stuff::Metal => [22.0, 24.0, 40.0],
            _ => [30.0, 20.0, 46.0],
        };
        let d = mixc([26.0, 24.0, 28.0], deep, style.shade);
        let t = l / 0.62;
        let (share, dim) = (t.powf(0.85), 0.92 + 0.08 * (0.2 + 0.8 * t));
        std::array::from_fn(|i| mix(d[i] * 0.55 + c[i] * 0.16, c[i], share) * dim)
    } else {
        let t = (l - 0.62) / 0.68;
        let (w, k) = match m.stuff {
            Stuff::Metal => ([255.0; 3], 0.95),
            Stuff::Hair => ([255.0, 240.0, 208.0], 0.5),
            _ => ([255.0, 240.0, 208.0], 0.42),
        };
        mixc(c, w, t * k)
    }
}

const BAYER: [f64; 16] = [
    0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.,
];

/// A light in steps; `soft` says how wide the way from one step to the next is.
pub(super) fn banded(l: f64, x: usize, y: usize, style: &Style) -> f64 {
    if style.tones == 0.0 && style.dither == 0.0 {
        return l;
    }
    let n = if style.tones == 0.0 { 8.0 } else { style.tones };
    let v = l * n + ((BAYER[(y & 3) * 4 + (x & 3)] + 0.5) / 16.0 - 0.5) * style.dither;
    let (f, s) = (v.floor(), style.soft / 2.0);
    let r = v - f;
    let up = if s > 0.0 {
        step(0.5 - s, 0.5 + s, r)
    } else if r >= 0.5 {
        1.0
    } else {
        0.0
    };
    (f + up) / n
}

/// The marks of a brush, in the measures of the figure.
pub(super) fn brushed(l: f64, x: usize, y: usize, px: f64, style: &Style) -> f64 {
    if style.brush == 0.0 {
        return l;
    }
    let (x, y) = (x as f64, y as f64);
    let (a, b) = ((x * 0.8 + y * 0.6) * px, (x * 0.6 - y * 0.8) * px);
    l + style.brush
        * ((noise(a * 26.0 + 7.0, b * 150.0) - 0.5) * 0.3
            + (noise(a * 14.0, b * 60.0 + 9.0) - 0.5) * 0.22)
}

/// How much of a point is covered by pen lines that lie on the figure: they wind round each limb and fold with it.
///
/// Twice as many lines always contain the ones before, so more grow in between as a limb comes nearer or turns, and
/// none ever jumps. How dark a place is says how wide its lines are and when a second set crosses the first.
pub(super) fn hatched(
    points: &Points,
    i: usize,
    dark: f64,
    px: f64,
    stuff: Stuff,
    style: &Style,
) -> f64 {
    let (hair, skin) = (stuff == Stuff::Hair, stuff == Stuff::Skin);
    let dark = if skin {
        (dark - 0.22) * 0.8
    } else if hair {
        (dark - 0.3) * 0.7
    } else {
        dark
    };
    if dark <= 0.04 {
        return 0.0;
    }
    let (w, all) = (points.width, points.width * points.height);
    let same = |k: usize| points.part[k] == points.part[i];
    let near = if i % w < w - 1 && same(i + 1) && points.filled(i + 1) {
        i + 1
    } else if !i.is_multiple_of(w) && same(i - 1) {
        i - 1
    } else {
        return 0.0;
    };
    let below = if i + w < all && same(i + w) && points.filled(i + w) {
        i + w
    } else if i >= w && same(i - w) {
        i - w
    } else {
        return 0.0;
    };
    let on = |k: usize| points.on[k].map(f64::from);
    let turned = |x: f64| x - (x + 0.5).floor();
    let gap = ((if skin || hair { 0.0085 } else { 0.0125 }) * style.hatch_gap / px).max(5.0);
    let ([around, v], beside, under) = (on(i), on(near), on(below));
    let a = around / 360.0;
    let mut ink: f64 = 0.0;
    for (set, s) in [(0.0, 1.0), (1.0, -1.0)] {
        let much = dark - 0.62 * set;
        if much <= 0.04 || (set > 0.0 && hair) {
            continue;
        }
        let at = if hair { around * 0.25 } else { v * 0.8 + s * a };
        let change = |q: [f64; 2]| {
            if hair {
                q[0] * 0.25 - at
            } else {
                turned(q[1] * 0.8 + s * q[0] / 360.0 - at)
            }
        };
        let g = change(beside).hypot(change(under));
        if !(1e-7..=0.2).contains(&g) {
            continue;
        }
        let fine = (1.0 / (gap * g)).log2();
        let k = fine.floor();
        let (grow, n) = (fine - k, k.exp2());
        let f = at * n;
        let (d1, d2) = (turned(f).abs() / (g * n), turned(f - 0.5).abs() / (g * n));
        if d1.min(d2) > gap * 0.61 + 0.5 {
            continue;
        }
        let free = noise(at * n * 0.37 + set * 40.0, v * 21.0 + a * 13.0);
        let width = gap * clamp(much * 0.62, 0.0, 0.42) * (0.55 + 0.9 * free);
        let between = if grow > 0.12 {
            width * step(0.1, 0.95, grow)
        } else {
            0.0
        };
        let line = |width: f64, d: f64| clamp(width - d + 0.5, 0.0, 1.0) * (width * 2.0).min(1.0);
        ink = ink.max(line(width, d1)).max(line(between, d2));
    }
    ink
}

/// The last word on a colour: how strong it is, and the palette.
pub(super) fn finish(mut c: Color, style: &Style) -> [u8; 3] {
    if style.saturation != 1.0 {
        let grey = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15;
        c = c.map(|x| clamp(grey + (x - grey) * style.saturation, 0.0, 255.0));
    }
    if style.levels > 0.0 {
        let q = 255.0 / (style.levels + 1.0);
        c = c.map(|x| ((x / q).round() * q).min(255.0));
    }
    c.map(|x| x.round() as u8)
}
