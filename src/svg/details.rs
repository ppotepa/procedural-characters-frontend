//! The small parts that follow speech and blinking: eyelid folds, lips, teeth, tongue and mouth corners.
use super::dom::{Node, Svg};
use super::style::Style;
use super::Eye;
use crate::character::{mouth_landmarks, Color, MouthLandmarks, Person, Pose};
use std::f64::consts::PI;

struct Eyelid {
    shade: Node,
    fold: Node,
    contour: Node,
    upper: Node,
}

struct LipColors {
    upper: Color,
    lower: Color,
    light: Color,
    shade: Color,
    seam: Color,
    tooth: Color,
    tooth_shade: Color,
}

struct Mouth {
    upper_lip: Node,
    lower_lip: Node,
    lower_lip_bounds: Node,
    opening: Node,
    cavity: Node,
    teeth: Node,
    tongue: Node,
    shine: Node,
    seam: Node,
    corners: [Node; 2],
}

pub(super) struct Details {
    eyelids: [Eyelid; 2],
    mouth: Mouth,
    colors: LipColors,
    phase: f64,
}

fn lip_colors(person: &Person) -> LipColors {
    let phase = person.identity.phase;
    let hue = (phase * PI * 2.0).sin();
    let warmth = (phase * PI * 2.0).cos();
    let base = [112.0 + hue * 9.0, 48.0 + warmth * 5.0, 58.0 + hue * 6.0];
    let light = [171.0 + hue * 7.0, 94.0 + warmth * 8.0, 99.0 + hue * 5.0];
    let skin = person.skin;
    LipColors {
        upper: skin.mix(base, 0.54),
        lower: skin.mix([base[0] + 22.0, base[1] + 16.0, base[2] + 16.0], 0.48),
        light: skin.mix(light, 0.46),
        shade: skin.mix(
            [77.0 + hue * 5.0, 37.0 + warmth * 3.0, 43.0 + hue * 4.0],
            0.56,
        ),
        seam: skin.mix([62.0, 33.0, 37.0], 0.66),
        tooth: skin.mix([253.0, 244.0, 224.0], 0.82),
        tooth_shade: skin.mix([182.0, 152.0, 137.0], 0.47),
    }
}

/// One edge of a lip from corner to corner, drawn either way round.
struct Arc {
    start: String,
    forward: String,
    reverse: String,
}

fn lip_arc(half: f64, [left, middle, right]: [f64; 3], rounding: f64, bow: f64) -> Arc {
    let outer = 200.0 - half;
    let inner = half * 0.42;
    let shoulder = half * (0.35 - rounding * 0.29);
    let from_left = left + (middle - left) * 0.54;
    let from_right = right + (middle - right) * 0.54;
    Arc {
        start: format!("M{outer} {left}"),
        forward: format!(
            "C{} {from_left} {} {} 200 {middle} C{} {} {} {from_right} {} {right}",
            outer + shoulder,
            200.0 - inner,
            middle + bow,
            200.0 + inner,
            middle + bow,
            200.0 + half - shoulder,
            200.0 + half
        ),
        reverse: format!(
            "C{} {from_right} {} {} 200 {middle} C{} {} {} {from_left} {outer} {left}",
            200.0 + half - shoulder,
            200.0 + inner,
            middle + bow,
            200.0 - inner,
            middle + bow,
            outer + shoulder
        ),
    }
}

fn between(top: &Arc, bottom: &Arc) -> String {
    format!("{} {} {} Z", top.start, top.forward, bottom.reverse)
}

/// A gradient in `defs`; each stop is offset, colour and opacity.
fn gradient(svg: &mut Svg, defs: Node, id: &str, across: bool, stops: &[(&str, Color, f64)]) {
    let (x2, y2) = if across {
        ("100%", "0%")
    } else {
        ("0%", "100%")
    };
    let node = svg.add(
        defs,
        "linearGradient",
        &[
            ("id", &id),
            ("x1", &"0%"),
            ("y1", &"0%"),
            ("x2", &x2),
            ("y2", &y2),
        ],
    );
    for (offset, color, opacity) in stops {
        svg.add(
            node,
            "stop",
            &[
                ("offset", offset),
                ("stop-color", color),
                ("stop-opacity", opacity),
            ],
        );
    }
}

fn named(svg: &mut Svg, lips: Node, name: &str, fill: &str) -> Node {
    let node = svg.add(lips, "path", &[("fill", &fill)]);
    svg.set(node, "data-layer", name);
    node
}

fn add_mouth(svg: &mut Svg, lips: Node, c: &LipColors, id: &str) -> Mouth {
    let clip_id = format!("{id}-mouth");
    svg.clear(lips);
    let defs = svg.add(lips, "defs", &[]);
    let upper_id = format!("{clip_id}-upper");
    let lower_id = format!("{clip_id}-lower");
    let teeth_id = format!("{clip_id}-teeth");
    gradient(
        svg,
        defs,
        &upper_id,
        false,
        &[
            ("0%", c.light, 0.72),
            ("44%", c.upper, 1.0),
            ("100%", c.shade, 1.0),
        ],
    );
    gradient(
        svg,
        defs,
        &lower_id,
        false,
        &[
            ("0%", c.shade, 0.9),
            ("43%", c.lower, 1.0),
            ("100%", c.light, 0.88),
        ],
    );
    gradient(
        svg,
        defs,
        &teeth_id,
        true,
        &[
            ("0%", c.tooth_shade, 0.58),
            ("19%", c.tooth, 1.0),
            ("50%", Color::hex(0xfff8e9), 1.0),
            ("81%", c.tooth, 1.0),
            ("100%", c.tooth_shade, 0.58),
        ],
    );
    let clip = svg.add(lips, "clipPath", &[("id", &clip_id)]);
    let opening = svg.add(clip, "path", &[]);
    let highlight_id = format!("{clip_id}-highlight");
    let highlight_clip = svg.add(lips, "clipPath", &[("id", &highlight_id)]);
    let lower_lip_bounds = svg.add(highlight_clip, "path", &[]);
    let clipped = format!("url(#{clip_id})");
    let upper_lip = named(svg, lips, "upper-lip", &format!("url(#{upper_id})"));
    let lower_lip = named(svg, lips, "lower-lip", &format!("url(#{lower_id})"));
    let cavity = named(svg, lips, "mouth-interior", "#43282d");
    let tongue = named(svg, lips, "tongue", "#c47376");
    svg.set(tongue, "clip-path", &clipped);
    let teeth = named(svg, lips, "upper-teeth", &format!("url(#{teeth_id})"));
    svg.set(teeth, "clip-path", &clipped);
    let shine = named(svg, lips, "lower-lip-volume", "none");
    svg.set_all(
        shine,
        &[
            ("stroke-linecap", &"round"),
            ("stroke-width", &2.4),
            ("clip-path", &format!("url(#{highlight_id})")),
        ],
    );
    let seam = named(svg, lips, "lip-seam", "none");
    svg.set(seam, "stroke-linecap", "round");
    let corners = ["mouth-corner-left", "mouth-corner-right"].map(|name| {
        let node = named(svg, lips, name, "none");
        svg.set(node, "stroke-linecap", "round");
        svg.set(node, "stroke-linejoin", "round");
        node
    });
    Mouth {
        upper_lip,
        lower_lip,
        lower_lip_bounds,
        opening,
        cavity,
        teeth,
        tongue,
        shine,
        seam,
        corners,
    }
}

impl Details {
    pub(super) fn new(
        svg: &mut Svg,
        eyes: &[Eye; 2],
        lips: Node,
        person: &Person,
        id: &str,
    ) -> Self {
        let eyelids = [(&eyes[0], "left"), (&eyes[1], "right")].map(|(eye, side)| {
            let shade = svg.create(
                "path",
                &[
                    ("transform", &"translate(0 8) scale(.9 1)"),
                    ("opacity", &0),
                ],
            );
            svg.set(shade, "data-layer", format_args!("lower-eye-shade-{side}"));
            let fold = svg.create(
                "path",
                &[
                    ("transform", &"translate(0 -9) scale(.79 .86)"),
                    ("fill", &"none"),
                    ("stroke-width", &3.6),
                    ("stroke-linecap", &"round"),
                    ("opacity", &0),
                ],
            );
            svg.set(fold, "data-layer", format_args!("eyelid-fold-{side}"));
            svg.before(eye.paths[1], &[shade]);
            svg.append(eye.lid, &[fold]);
            Eyelid {
                shade,
                fold,
                contour: eye.paths[1],
                upper: eye.paths[2],
            }
        });
        let colors = lip_colors(person);
        let mouth = add_mouth(svg, lips, &colors, id);
        Self {
            eyelids,
            mouth,
            colors,
            phase: person.identity.phase,
        }
    }

    pub(super) fn draw(&self, svg: &mut Svg, pose: &Pose, style: &Style, blink: f64) {
        let amount = style.eyelid;
        for lid in &self.eyelids {
            let visible = amount * (1.0 - blink);
            svg.set(
                lid.shade,
                "opacity",
                visible * (0.15 + (-pose.lids).max(0.0) * 0.0016),
            );
            svg.set(lid.fold, "opacity", visible * 0.55);
            if visible <= 0.0 {
                continue;
            }
            svg.set(lid.shade, "fill", style.ink);
            let d = svg.text(lid.contour, "d");
            svg.set(lid.shade, "d", d);
            svg.set(lid.fold, "stroke", style.ink);
            let d = svg.text(lid.upper, "d");
            svg.set(lid.fold, "d", d);
        }
        self.draw_mouth(svg, pose, style);
    }

    fn draw_mouth(&self, svg: &mut Svg, pose: &Pose, style: &Style) {
        let m = &self.mouth;
        let c = &self.colors;
        let lip_amount = style.lips.clamp(0.0, 1.0);
        let gape = (pose.open / 100.0).clamp(0.0, 1.0);
        let MouthLandmarks {
            closure,
            rounding,
            bite,
            tongue,
            half,
            left,
            right,
            gap,
            upper_mid,
            lower_mid,
        } = mouth_landmarks(pose, style.mouth);
        let trait_wave = (self.phase * PI * 2.0).sin();
        let corner_lift = trait_wave * 0.62;
        let left_y = left + corner_lift;
        let right_y = right - corner_lift * 0.7;
        let cupid_bow = 0.9 + (self.phase * PI * 2.0).cos() * 0.75;
        let upper = lip_arc(half, [left_y, upper_mid, right_y], rounding, cupid_bow);
        let lower = lip_arc(half, [left_y, lower_mid, right_y], rounding, 0.0);
        let thickness =
            (1.0 - (pose.tension / 100.0).clamp(0.0, 1.0) * 0.55) * (1.0 - closure * 0.42);
        let fullness = 1.0 + trait_wave * 0.055;
        let upper_outer = lip_arc(
            half,
            [
                left_y,
                upper_mid - (4.4 + fullness * 0.65) * thickness,
                right_y,
            ],
            rounding,
            -2.7 * thickness,
        );
        let lower_depth = (6.4 + rounding * 1.8 - bite * 1.8) * thickness * fullness;
        let lower_outer = lip_arc(
            half,
            [left_y, lower_mid + lower_depth, right_y],
            rounding,
            lower_depth * 0.08,
        );
        svg.set(m.upper_lip, "d", between(&upper_outer, &upper));
        let lower_lip_path = between(&lower, &lower_outer);
        svg.set(m.lower_lip, "d", &lower_lip_path);
        svg.set(m.lower_lip_bounds, "d", &lower_lip_path);
        svg.set(m.upper_lip, "opacity", lip_amount * 0.82);
        svg.set(m.lower_lip, "opacity", lip_amount * 0.77);

        let has_gap = gap > 0.15;
        let interior = if has_gap {
            between(&upper, &lower)
        } else {
            String::new()
        };
        svg.set(m.opening, "d", &interior);
        svg.set(m.cavity, "d", &interior);
        svg.set(m.cavity, "opacity", u8::from(has_gap));
        svg.set(
            m.seam,
            "d",
            format_args!("{} {}", upper.start, upper.forward),
        );
        svg.set(m.seam, "stroke", c.seam);
        svg.set(
            m.seam,
            "stroke-width",
            (1.45 + closure * 0.48 + lip_amount * 0.38) * style.outline,
        );
        svg.set(
            m.seam,
            "opacity",
            (1.0 - (gap / 8.0).clamp(0.0, 1.0)) * (0.68 + lip_amount * 0.18),
        );

        // Fit a soft incisor sweep inside the live opening; the clip follows every viseme.
        let tooth_half = (half * (0.74 - rounding * 0.23)).min(33.0);
        let top = (upper_mid + 1.8).max(421.0 + (1.0 - gape) * 8.0);
        let edge = (lower_mid - 1.4).min(upper_mid + gap * (0.30 + bite * 0.34 - tongue * 0.08));
        let height = (edge - top).max(0.0);
        let inset = (height * 0.42).min(2.4);
        let teeth = if height > 0.7 {
            format!(
                "M{} {top} Q200 {} {} {top} C{} {} {} {} {} {edge} Q200 {} {} {edge} C{} {} {} {} {} {top} Z",
                200.0 - tooth_half + 1.8,
                top - 0.8,
                200.0 + tooth_half - 1.8,
                200.0 + tooth_half,
                top + height * 0.3,
                200.0 + tooth_half - inset,
                edge - inset,
                200.0 + tooth_half - inset,
                edge + 0.65,
                200.0 - tooth_half + inset,
                200.0 - tooth_half + inset,
                edge - inset,
                200.0 - tooth_half,
                top + height * 0.3,
                200.0 - tooth_half + 1.8
            )
        } else {
            String::new()
        };
        svg.set(m.teeth, "d", teeth);
        let shown = (pose.teeth.unwrap_or(75.0) / 100.0).clamp(0.0, 1.0);
        let teeth_opacity = if has_gap {
            shown * (gap / 8.0).clamp(0.0, 1.0) * (1.0 - rounding * 0.94) * (1.0 - tongue * 0.38)
        } else {
            0.0
        };
        svg.set(m.teeth, "opacity", teeth_opacity);

        let tongue_half = half * (0.37 + tongue * 0.11);
        let tip = lower_mid - gap * (0.27 + tongue * 0.45);
        svg.set(
            m.tongue,
            "d",
            format_args!(
                "M{} {} Q{} {tip} 200 {tip} Q{} {tip} {} {} Z",
                200.0 - tongue_half,
                lower_mid + 1.0,
                200.0 - tongue_half * 0.66,
                200.0 + tongue_half * 0.69,
                200.0 + tongue_half,
                lower_mid + 1.0
            ),
        );
        let tongue_opacity = if has_gap {
            tongue * (gap / 6.0).clamp(0.0, 1.0) * 0.84
        } else {
            0.0
        };
        svg.set(m.tongue, "opacity", tongue_opacity);

        // The highlight uses the coordinates of the lip arcs and is clipped to the lower lip.
        let low = lower_mid + lower_depth * 0.41;
        let high = lower_mid + lower_depth * 0.58;
        let highlight = lip_arc(half * 0.34, [low, high, low], 0.0, 0.0);
        svg.set(
            m.shine,
            "d",
            format_args!("{} {}", highlight.start, highlight.forward),
        );
        svg.set(m.shine, "stroke", c.light);
        svg.set(m.shine, "stroke-width", 1.55 + fullness * 0.42);
        svg.set(m.shine, "opacity", lip_amount * thickness * 0.32);
        let sides = [
            (-1.0, left_y, pose.corner_left, corner_lift * 0.12),
            (1.0, right_y, pose.corner_right, -corner_lift * 0.12),
        ];
        for (node, (sign, y, corner, lift)) in m.corners.into_iter().zip(sides) {
            let x = 200.0 + sign * half;
            let turn = pose.smile * sign + corner;
            let rise = (turn * -0.018).clamp(-1.5, 1.5) + lift;
            svg.set(
                node,
                "d",
                format_args!(
                    "M{} {} Q{x} {} {} {}",
                    x - sign * 2.2,
                    y + rise * 0.28,
                    y + rise + 1.1,
                    x + sign * 3.2,
                    y + rise + 0.5
                ),
            );
            svg.set(node, "stroke", c.seam);
            svg.set(node, "stroke-width", 1.15 * style.outline);
            svg.set(
                node,
                "opacity",
                lip_amount * (0.4 + closure * 0.22) * (1.0 - (gap / 22.0).clamp(0.0, 0.75)),
            );
        }
    }
}
