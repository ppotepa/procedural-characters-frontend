//! What is painted on the cloth and the skin rather than built: weaves, the details of over-clothes and the
//! marks on a face. Everything is placed by the rest position, so that it stays put when the body moves.
use super::bust;
use super::years::strength;
use crate::character::{Cut, Dirt, Hat, Hurt, Outfit, Over, Person, Weave};
use std::f32::consts::TAU;

/// The choices of a person that the renderer paints.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Painted {
    pub weave: Weave,
    pub over: Option<Over>,
    /// Strengths, 0 to 1.
    pub scar: f32,
    pub bruise: f32,
    /// The side of the parting: 1 is the picture's left.
    pub side: f32,
    /// How dark the shorn hair shades the skin of a bare scalp, and whether only at the sides.
    pub shorn: f32,
    pub sides_only: bool,
    pub hat: Option<Hat>,
    pub outfit: Option<Outfit>,
    /// Half the width of the neckline and how far it drops in front.
    pub neck: [f32; 2],
    /// The shares of age.
    pub lines: f32,
    pub lids: f32,
    pub cheeks: f32,
    pub cords: f32,
    /// Strengths of the marks of life.
    pub rings: f32,
    pub hollow: f32,
    pub flush: f32,
    pub wet: f32,
    pub dirt: f32,
    pub dirt_kind: Option<Dirt>,
    /// The person's own place for strewn specks.
    pub seed: f32,
    pub hurts: [Hurt; 3],
    pub sling: f32,
    pub sling_side: f32,
}

impl Painted {
    pub(super) fn of(person: &Person) -> Self {
        Self {
            weave: person.wear.weave,
            over: person.wear.over,
            scar: person.marks.scar as f32,
            bruise: person.marks.bruise as f32,
            side: person.part_side as f32,
            shorn: match person.cut {
                Cut::Shaved => 0.2,
                Cut::Tonsure | Cut::Forelock => 0.15,
                Cut::Receding => 0.12,
                Cut::Undercut => 0.45,
                _ => 0.0,
            },
            sides_only: person.cut == Cut::Undercut,
            hat: person.hat,
            outfit: Some(person.outfit),
            neck: {
                let ring = bust::frame(person).ring;
                [ring.collar as f32, ring.drop as f32]
            },
            lines: person.aging.lines as f32,
            lids: person.aging.lids as f32,
            cheeks: person.aging.cheeks as f32,
            cords: person.aging.neck as f32,
            rings: strength(person.marks.rings) as f32,
            hollow: strength(person.marks.hollow) as f32,
            flush: strength(person.marks.flush) as f32,
            wet: strength(person.marks.wet) as f32,
            dirt: strength(person.marks.dirt) as f32,
            dirt_kind: Some(person.marks.dirt_kind),
            seed: person.identity.phase as f32,
            hurts: person.marks.hurts,
            sling: person.marks.sling as f32,
            sling_side: if person.marks.sling_side < 0.0 {
                -1.0
            } else {
                1.0
            },
        }
    }
}

pub(super) fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// 1 inside, 0 outside, with a soft step `soft` wide around the edge at distance 0.
pub(super) fn inside(distance: f32, soft: f32) -> f32 {
    (0.5 - distance / soft).clamp(0.0, 1.0)
}

/// A band of the given width that comes again every `period` units.
pub(super) fn band(at: f32, period: f32, width: f32) -> f32 {
    let from_middle = (at - period * (at / period).round()).abs();
    inside(from_middle - width * 0.5, 4.0)
}

/// Three squares sewn on: middle, half side and whether the cloth is the lighter one.
const PATCHES: [([f32; 2], f32, bool); 3] = [
    ([260.0, 624.0], 36.0, true),
    ([94.0, 612.0], 35.0, false),
    ([166.0, 668.0], 31.0, true),
];

/// The pattern of the garment's cloth over its own colour. `drape` is the height along the fall of the cloth.
pub(crate) fn cloth(
    weave: Weave,
    x: f32,
    drape: f32,
    albedo: [f32; 3],
    accent: [f32; 3],
) -> [f32; 3] {
    match weave {
        Weave::Plain => albedo,
        Weave::Stripes => mix(albedo, accent, band(drape, 56.0, 28.0)),
        Weave::Check => {
            let across = band(drape - 20.0, 68.0, 26.0);
            let down = band(x - 200.0, 68.0, 26.0);
            mix(albedo, accent, 0.5 * (across + down))
        }
        Weave::Patches => PATCHES
            .iter()
            .fold(albedo, |color, &([cx, cy], half, light)| {
                let out = (x - cx).abs().max((drape - cy).abs()) - half;
                if out > 0.0 {
                    return color;
                }
                let patch = if light {
                    mix(albedo, [0.72, 0.6, 0.36], 0.55)
                } else {
                    albedo.map(|v| v * 0.36)
                };
                // The stitched edge.
                if out > -7.0 {
                    patch.map(|v| v * 0.55)
                } else {
                    patch
                }
            }),
    }
}

/// Seams, edges, rivets and signs of an over-garment.
pub(crate) fn over(
    kind: Option<Over>,
    [x, y]: [f32; 2],
    albedo: [f32; 3],
    accent: [f32; 3],
) -> [f32; 3] {
    let aside = (x - 200.0).abs();
    match kind {
        Some(Over::Apron) => {
            // A waist seam and the edge of the bib.
            let edge = inside(78.0 - 12.0 - aside, 3.0).max(inside(y - 602.0, 3.0));
            albedo.map(|v| v * (1.0 - 0.18 * edge))
        }
        Some(Over::LeatherApron) => {
            let edge = inside(95.0 - 16.0 - aside, 3.0).max(inside(y - 588.0, 3.0));
            let color = albedo.map(|v| v * (1.0 - 0.6 * edge));
            let rivet = (aside - 66.0).hypot(y - 598.0) - 11.0;
            mix(color, [0.55, 0.58, 0.62], inside(rivet, 4.0))
        }
        Some(Over::Smock) => {
            let yoke = 628.0 + 0.0009 * aside * aside;
            let seam = inside((y - yoke).abs() - 5.0, 4.0);
            let gathers = if y > yoke && y < yoke + 62.0 && aside < 150.0 {
                (0.5 + 0.5 * (x * TAU / 34.0).cos()) * (1.0 - (y - yoke) / 62.0)
            } else {
                0.0
            };
            albedo.map(|v| v * (1.0 - 0.48 * seam.max(gathers)))
        }
        Some(Over::Tabard) => {
            // An accent close to the cloth would not be seen.
            let apart: f32 = (0..3).map(|i| (accent[i] - albedo[i]).abs()).sum();
            let ink = if apart > 0.6 {
                accent
            } else {
                albedo.map(|v| v * 0.22)
            };
            let border = inside(60.0 - aside, 3.0);
            let sign = inside((x - 200.0).hypot(y - 642.0) - 35.0, 4.0);
            mix(albedo, ink, border.max(sign))
        }
        Some(Over::Waistcoat) | None => albedo,
    }
}

/// The shade of shorn hair on the skin of the scalp, at a rest position of the head.
pub(crate) fn scalp(
    painted: Painted,
    [x, y, z]: [f32; 3],
    albedo: [f32; 3],
    hair: [f32; 3],
) -> [f32; 3] {
    if painted.shorn <= 0.0 {
        return albedo;
    }
    let turn = (x - 200.0).atan2(z + 12.0);
    let (sin, cos) = turn.sin_cos();
    let ease = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let line = 208.0 + 87.0 * ease((0.73 - cos) / 0.68) + 98.0 * ease(-cos / 0.91);
    let mut cover = inside(y - line, 10.0);
    if painted.sides_only {
        cover *= ease((sin.abs() - 0.6) / 0.2) * ease((y - 130.0) / 20.0);
    }
    mix(albedo, hair, painted.shorn * cover)
}

/// The bands, the weave and the ridge of the newer hats, as a factor of the hat's colour.
pub(crate) fn hat(kind: Option<Hat>, [x, y, z]: [f32; 3]) -> f32 {
    let around = (x - 200.0).atan2(z + 10.0);
    let lies = |from: f32, to: f32| inside((y - 0.5 * (from + to)).abs() - 0.5 * (to - from), 4.0);
    match kind {
        // A turned-up edge, lighter than the cap.
        Some(Hat::FeltCap) => 1.0 + 0.85 * lies(188.0, 228.0),
        Some(Hat::Brimmed) => 1.0 + 1.6 * lies(188.0, 209.0),
        Some(Hat::Straw) => {
            let plait = (around * 34.0 + (y * 0.2).floor() * 1.6).sin() * (y * 0.63).sin();
            (1.0 + 0.24 * plait) * (1.0 - 0.55 * lies(178.0, 209.0))
        }
        Some(Hat::Helmet) => {
            let ridge = inside((x - 200.0).abs() - 8.0, 3.0) * inside(y - 196.0, 3.0);
            (1.0 - 0.4 * ridge) * (1.0 - 0.3 * lies(198.0, 224.0))
        }
        _ => 1.0,
    }
}
