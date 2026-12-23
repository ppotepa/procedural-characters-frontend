//! The light on the neck, the cast shadow of the chin and the folds of the clothes.
use super::MaterialParts;
use crate::character::{Color, Person, Pose};
use crate::svg::dom::{Node, Svg};
use crate::svg::light::{light_axis, palette, Palette};
use crate::svg::paint::{Gradient, WithPaint};
use crate::svg::style::Light;

/// Raised cloth panels take a separate value so seams read without an ink border.
const RAISED: [&str; 4] = ["denim-pocket", "denim-collar", "left-lapel", "right-lapel"];

struct Volume {
    tone: Gradient,
    shape: Node,
}

fn volume(svg: &mut Svg, defs: Node, id: &str, name: &str, contour: &str, stops: &[f64]) -> Volume {
    let tone = Gradient::new(
        svg,
        defs,
        &format!("{id}-{name}"),
        "radialGradient",
        stops,
        &[
            ("gradientUnits", &"userSpaceOnUse"),
            ("cx", &0),
            ("cy", &0),
            ("r", &1),
        ],
    );
    let shape = svg.layer(
        "path",
        name,
        &[
            ("d", &contour),
            ("fill", &tone.fill),
            ("opacity", &0),
            ("pointer-events", &"none"),
        ],
    );
    Volume { tone, shape }
}

pub(super) struct BustMaterial {
    neck_light: Gradient,
    top_light: Gradient,
    trim_light: Gradient,
    panel: Option<(Gradient, WithPaint)>,
    neck_paint: Option<WithPaint>,
    top_paint: WithPaint,
    trim_paint: WithPaint,
    neck_volume: Volume,
    shoulders: [(f64, Volume); 2],
    cast: Node,
    moving_jaw: Node,
    projections: [(Node, f64); 3],
    /// Painted shadows and lights of the base art, their opacity and how much the lamp takes over.
    painted: Vec<(Node, f64, f64)>,
}

impl BustMaterial {
    pub fn new(svg: &mut Svg, parts: &MaterialParts, person: &Person, id: &str) -> Self {
        let MaterialParts {
            neck,
            shirt,
            silhouette,
            defs,
            ..
        } = *parts;
        let neck_skin = svg.find(neck, "neck-skin");
        let painted = [
            (svg.find(neck, "under-chin-shadow"), 1.0),
            (svg.find(neck, "neck-light"), 0.7),
            (svg.find(shirt, "shoulder-light"), 0.7),
        ];
        let shirt_fabric = svg.find(shirt, "shirt-fabric");
        let percent = [0.0, 34.0, 69.0, 100.0];
        let neck_light = Gradient::new(
            svg,
            defs,
            &format!("{id}-neck-light"),
            "linearGradient",
            &[0.0, 45.0, 70.0, 100.0],
            &[],
        );
        let user: &[(&'static str, &dyn std::fmt::Display)] =
            &[("gradientUnits", &"userSpaceOnUse")];
        let top_light = Gradient::new(
            svg,
            defs,
            &format!("{id}-fabric"),
            "linearGradient",
            &percent,
            user,
        );
        let trim_light = Gradient::new(
            svg,
            defs,
            &format!("{id}-fabric-trim"),
            "linearGradient",
            &percent,
            user,
        );
        let neck_paint = neck_skin.map(|node| WithPaint::new(svg, &[node], &neck_light.fill));
        let mut top_nodes = svg.descendants(shirt);
        top_nodes.retain(|n| svg.get(*n, "fill").is_some());
        let (panels, flat): (Vec<Node>, Vec<Node>) = top_nodes
            .into_iter()
            .partition(|n| RAISED.iter().any(|name| svg.is_layer(*n, name)));
        let panel = (!panels.is_empty()).then(|| {
            let light = Gradient::new(
                svg,
                defs,
                &format!("{id}-fabric-panel"),
                "linearGradient",
                &[0.0, 38.0, 100.0],
                &[],
            );
            let paint = WithPaint::new(svg, &panels, &light.fill);
            (light, paint)
        });
        let top = person.top.to_string();
        let of_top: Vec<Node> = flat
            .iter()
            .copied()
            .filter(|n| svg.get(*n, "fill") == Some(top.as_str()))
            .collect();
        let top_paint = WithPaint::new(svg, &of_top, &top_light.fill);
        let accent = person.accent.to_string();
        // The trim is every accent-filled node, raised ones included.
        let mut of_accent = svg.descendants(shirt);
        of_accent.retain(|n| accent != top && svg.get(*n, "fill") == Some(accent.as_str()));
        let trim_paint = WithPaint::new(svg, &of_accent, &trim_light.fill);

        let neck_contour = neck_skin.map(|n| svg.text(n, "d")).unwrap_or_default();
        let neck_volume = volume(
            svg,
            defs,
            id,
            "neck-volume",
            &neck_contour,
            &[0.0, 29.0, 66.0, 100.0],
        );
        let collar = svg.find(shirt, "outfit-collar");
        let fabric = shirt_fabric.map(|n| svg.text(n, "d")).unwrap_or_default();
        let shoulders = [(-1.0, "left"), (1.0, "right")].map(|(side, name)| {
            let highlight = volume(
                svg,
                defs,
                id,
                &format!("shoulder-volume-{name}"),
                &fabric,
                &[0.0, 42.0, 75.0, 100.0],
            );
            match collar {
                Some(collar) => svg.before(collar, &[highlight.shape]),
                None => svg.append(shirt, &[highlight.shape]),
            }
            (side, highlight)
        });
        let clip_id = format!("{id}-neck-clip");
        let clip = svg.add(defs, "clipPath", &[("id", &clip_id)]);
        svg.add(clip, "path", &[("d", &neck_contour)]);
        let cast = svg.layer(
            "g",
            "chin-cast-shadow",
            &[
                ("clip-path", &format!("url(#{clip_id})")),
                ("opacity", &0),
                ("pointer-events", &"none"),
            ],
        );
        // Reuse the animated jaw silhouette: nested offsets form the penumbra without a blur filter.
        let jaw_id = format!("{id}-jaw-caster");
        svg.set(silhouette, "id", &jaw_id);
        svg.unset(silhouette, "fill");
        let moving_jaw = svg.add(cast, "g", &[]);
        let projections = [0.0, 0.45, 1.0].map(|t| {
            let node = svg.add(
                moving_jaw,
                "use",
                &[
                    ("href", &format!("#{jaw_id}")),
                    ("opacity", &(0.43 - 0.26 * t)),
                ],
            );
            (node, t)
        });
        if let Some(neck_skin) = neck_skin {
            svg.after(neck_skin, &[neck_volume.shape, cast]);
        }
        let painted = painted
            .into_iter()
            .filter_map(|(node, share)| {
                let node = node?;
                let opacity = svg.get(node, "opacity").and_then(|o| o.parse().ok());
                Some((node, opacity.unwrap_or(1.0), share))
            })
            .collect();
        Self {
            neck_light,
            top_light,
            trim_light,
            panel,
            neck_paint,
            top_paint,
            trim_paint,
            neck_volume,
            shoulders,
            cast,
            moving_jaw,
            projections,
            painted,
        }
    }

    pub fn set_light(&self, svg: &mut Svg, light: &Light, skin: &Palette, person: &Person) {
        let Light {
            power,
            direction,
            elevation,
            fill,
            softness,
            sheen,
            contact,
            ..
        } = *light;
        let enabled = power > 0.0;
        if let Some((_, paint)) = &self.panel {
            paint.apply(svg, enabled);
        }
        if let Some(paint) = &self.neck_paint {
            paint.apply(svg, enabled);
        }
        self.top_paint.apply(svg, enabled);
        self.trim_paint.apply(svg, enabled);
        for &(node, original, share) in &self.painted {
            let kept = if enabled {
                original * (1.0 - power * share)
            } else {
                original
            };
            svg.set(node, "opacity", kept);
        }
        svg.set(
            self.cast,
            "opacity",
            power * (0.28 + contact * 0.72) * (1.0 - fill * 0.45),
        );
        svg.set(self.neck_volume.shape, "opacity", power);
        for (_, shoulder) in &self.shoulders {
            svg.set(shoulder.shape, "opacity", power);
        }
        if power == 0.0 {
            return;
        }
        self.neck_light.axis(
            svg,
            [
                50.0 + direction * 41.0,
                27.0 - elevation * 17.0,
                50.0 - direction * 41.0,
                82.0,
            ],
            "%",
        );
        self.neck_light.set(
            svg,
            &[
                (skin.lit, 1.0),
                (skin.mid, 1.0),
                (skin.shade, 1.0),
                (skin.bounce, 1.0),
            ],
        );
        self.neck_volume.tone.ellipse(
            svg,
            200.0 + direction * 31.0,
            525.0 - elevation * 10.0,
            -direction * 12.0,
            72.0,
            81.0,
        );
        self.neck_volume.tone.set(
            svg,
            &[
                (skin.lit, 0.29),
                (skin.lit, 0.21),
                (skin.bounce, 0.1),
                (skin.shade, 0.0),
            ],
        );
        let cloth = palette(person.top, light);
        if let Some((panel_light, _)) = &self.panel {
            let lower = Light {
                exposure: light.exposure - 0.52 * power,
                ..*light
            };
            let panel = palette(person.top, &lower);
            panel_light.axis(
                svg,
                [
                    50.0 + direction * 42.0,
                    20.0 - elevation * 18.0,
                    50.0 - direction * 42.0,
                    96.0,
                ],
                "%",
            );
            panel_light.set(
                svg,
                &[(panel.lit, 1.0), (panel.mid, 1.0), (panel.shade, 1.0)],
            );
        }
        let thread = palette(Color::hex(0xe9d8c1), light);
        for (side, shoulder) in &self.shoulders {
            let facing = 0.5 + side * direction * 0.5;
            let glow = 0.025 + facing * (0.055 + sheen * 0.09);
            let falloff = (0.13 - facing * 0.095) * (1.0 - fill * 0.65);
            shoulder.tone.ellipse(
                svg,
                200.0 + side * (154.0 + facing * 10.0),
                613.0 - elevation * 18.0,
                side * 24.0,
                173.0,
                74.0 + softness * 26.0,
            );
            shoulder.tone.set(
                svg,
                &[
                    (thread.lit, glow),
                    (cloth.lit, glow * 0.79),
                    (cloth.shade, falloff),
                    (cloth.shade, 0.0),
                ],
            );
        }
        for (gradient, base) in [
            (&self.top_light, person.top),
            (&self.trim_light, person.accent),
        ] {
            let tone = palette(base, light);
            let axis = light_axis(200.0, 619.0, direction, -elevation * 0.62, 187.0);
            gradient.axis(svg, axis, "");
            gradient.set(
                svg,
                &[
                    (tone.lit, 1.0),
                    (tone.mid, 1.0 - sheen * 0.035),
                    (tone.shade, 1.0),
                    (tone.bounce, 1.0),
                ],
            );
        }
        svg.set(self.cast, "fill", skin.shade);
        for &(node, t) in &self.projections {
            let depth = 14.0 + (t - 0.4) * (6.0 + 16.0 * softness);
            svg.set(
                node,
                "transform",
                format_args!(
                    "translate({} {})",
                    -direction * depth,
                    6.0 + elevation * depth * 1.65 + t * 7.0
                ),
            );
        }
    }

    pub fn draw(&self, svg: &mut Svg, light: &Light, pose: &Pose) {
        if light.power == 0.0 {
            return;
        }
        let y = pose.nod - pose.breath * 0.35;
        svg.set(
            self.moving_jaw,
            "transform",
            format_args!("translate(0 {y}) rotate({} 200 440)", pose.tilt * 0.075),
        );
    }
}
