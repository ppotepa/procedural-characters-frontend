//! What the light makes of eyes, hair, neck and clothes.
mod bust;

use super::accessories::FacialHair;
use super::dom::{Node, Svg};
use super::eye::EyeDetail;
use super::light::{light_axis, palette, Palette};
use super::paint::{Gradient, WithPaint};
use super::strands::Strands;
use super::style::{Light, Style};
use super::Eye;
use crate::character::{Color, Cut, Person, Pose};
use bust::BustMaterial;

#[derive(Clone, Copy)]
pub(super) struct MaterialParts {
    pub hair: Node,
    pub hair_back: Node,
    pub surface: Node,
    pub silhouette: Node,
    pub neck: Node,
    pub shirt: Node,
    pub defs: Node,
}

struct EyeMaterial {
    sclera: Node,
    old_glint: Node,
    iris_color: Color,
    white: Gradient,
    color: Gradient,
    lid_shade: Gradient,
    apply_white: WithPaint,
    apply_color: WithPaint,
    contact: Node,
    reflections: Node,
    glint: Node,
}

const SCLERA: Color = Color::hex(0xfff9ee);

impl EyeMaterial {
    fn new(svg: &mut Svg, eye: &Eye, defs: Node, person: &Person, id: &str) -> Self {
        let [lid_clip, sclera, lid_line] = eye.paths;
        let parts = svg.children(eye.iris);
        let iris = parts.first().copied().unwrap_or(eye.iris);
        let old_glint = parts.last().copied().unwrap_or(eye.iris);
        let white = Gradient::new(
            svg,
            defs,
            &format!("{id}-white"),
            "linearGradient",
            &[0.0, 43.0, 74.0, 100.0],
            &[],
        );
        let color = Gradient::new(
            svg,
            defs,
            &format!("{id}-iris"),
            "radialGradient",
            &[0.0, 48.0, 73.0, 100.0],
            &[],
        );
        let lid_shade = Gradient::new(
            svg,
            defs,
            &format!("{id}-lid-contact"),
            "linearGradient",
            &[0.0, 32.0, 63.0, 100.0],
            &[("x1", &0), ("y1", &0), ("x2", &0), ("y2", &1)],
        );
        let apply_white = WithPaint::new(svg, &[sclera], &white.fill);
        let apply_color = WithPaint::new(svg, &[iris], &color.fill);
        let clip = svg.parent(lid_clip).map(|p| svg.text(p, "id"));
        let clip = format!("url(#{})", clip.unwrap_or_default());
        let contact = svg.layer(
            "path",
            "sclera-contact",
            &[
                ("fill", &lid_shade.fill),
                ("opacity", &0),
                ("pointer-events", &"none"),
            ],
        );
        let reflections = svg.layer(
            "g",
            "corneal-reflection",
            &[
                ("clip-path", &clip),
                ("opacity", &0),
                ("pointer-events", &"none"),
            ],
        );
        let glint = svg.add(reflections, "g", &[]);
        svg.add(
            glint,
            "ellipse",
            &[
                ("cx", &0),
                ("cy", &0),
                ("rx", &3.8),
                ("ry", &2.45),
                ("fill", &"#fff8e9"),
                ("transform", &"rotate(-19)"),
            ],
        );
        svg.add(
            glint,
            "circle",
            &[
                ("cx", &4.6),
                ("cy", &4.5),
                ("r", &1.15),
                ("fill", &"#edf4ff"),
                ("opacity", &0.63),
            ],
        );
        svg.before(lid_line, &[contact, reflections]);
        Self {
            sclera,
            old_glint,
            iris_color: person.iris_color,
            white,
            color,
            lid_shade,
            apply_white,
            apply_color,
            contact,
            reflections,
            glint,
        }
    }

    fn set_light(&self, svg: &mut Svg, light: &Light, skin: &Palette) {
        let enabled = light.power > 0.0;
        self.apply_white.apply(svg, enabled);
        self.apply_color.apply(svg, enabled);
        if !enabled {
            svg.unset(self.old_glint, "opacity");
            svg.set(self.contact, "opacity", 0);
            svg.set(self.reflections, "opacity", 0);
            return;
        }
        let sclera = palette(SCLERA, light);
        let iris = palette(self.iris_color, light);
        let axis = light_axis(50.0, 50.0, light.direction, -light.elevation, 48.0);
        self.white.axis(svg, axis, "%");
        self.white.set(
            svg,
            &[
                (sclera.lit, 1.0),
                (sclera.mid, 1.0),
                (sclera.mid, 1.0),
                (sclera.shade, 1.0),
            ],
        );
        self.color.focus(
            svg,
            50.0 - light.direction * 14.0,
            53.0 + light.elevation * 15.0,
        );
        self.color.set(
            svg,
            &[
                (iris.shade, 1.0),
                (iris.lit, 1.0),
                (iris.mid, 1.0),
                (iris.shade, 1.0),
            ],
        );
        self.lid_shade.set(
            svg,
            &[
                (skin.shade, 0.69),
                (skin.shade, 0.29 + light.softness * 0.13),
                (skin.bounce, 0.04),
                (skin.bounce, 0.0),
            ],
        );
        svg.set(self.old_glint, "opacity", 1.0 - light.power);
    }

    fn draw(&self, svg: &mut Svg, light: &Light, pose: &Pose, blink: f64) {
        if light.power == 0.0 {
            return;
        }
        let d = svg.text(self.sclera, "d");
        svg.set(self.contact, "d", d);
        svg.set(
            self.contact,
            "opacity",
            light.power * light.contact * (1.0 - light.fill * 0.46) * (1.0 - blink * 0.45),
        );
        // The corneal reflection follows illumination more than iris tracking.
        svg.set(
            self.glint,
            "transform",
            format_args!(
                "translate({} {})",
                light.direction * 4.8 + pose.gaze * 0.045,
                -3.0 - light.elevation * 3.3 + pose.vertical * 0.026
            ),
        );
        svg.set(
            self.reflections,
            "opacity",
            light.power * (0.45 + light.sheen * 0.55) * (1.0 - blink),
        );
    }
}

struct HairMaterial {
    color: Gradient,
    shine: Gradient,
    overlay: Node,
}

impl HairMaterial {
    fn new(svg: &mut Svg, hair: Node, defs: Node, person: &Person, id: &str) -> Self {
        let mass = match person.custom_cut() {
            Some(_) => svg.first_child(hair).unwrap_or(hair),
            None => hair,
        };
        let base = svg.first(mass, "path");
        let color = Gradient::new(
            svg,
            defs,
            &format!("{id}-hair-volume"),
            "linearGradient",
            &[0.0, 49.0, 100.0],
            &[],
        );
        let shine = Gradient::new(
            svg,
            defs,
            &format!("{id}-hair-sheen"),
            "linearGradient",
            &[0.0, 22.0, 38.0, 51.0, 61.0, 71.0, 100.0],
            &[],
        );
        let overlay = svg.layer(
            "g",
            "hair-light",
            &[("opacity", &0), ("pointer-events", &"none")],
        );
        if let Some(base) = base {
            let d = svg.text(base, "d");
            for fill in [&color.fill, &shine.fill] {
                svg.add(
                    overlay,
                    "path",
                    &[("d", &d), ("stroke", &"none"), ("fill", fill)],
                );
            }
            svg.after(base, &[overlay]);
        }
        Self {
            color,
            shine,
            overlay,
        }
    }

    fn set_light(&self, svg: &mut Svg, light: &Light, person: &Person) {
        let Light {
            power,
            direction,
            elevation,
            softness,
            sheen,
            rim,
            fill,
            ..
        } = *light;
        svg.set(self.overlay, "opacity", power);
        if power == 0.0 {
            return;
        }
        let tone = palette(person.hair_color, light);
        let weak = if person.cut == Cut::Buzz { 0.36 } else { 1.0 };
        self.color.axis(
            svg,
            [
                50.0 + direction * 46.0,
                28.0 - elevation * 24.0,
                50.0 - direction * 46.0,
                80.0 + elevation * 20.0,
            ],
            "%",
        );
        self.color.set(
            svg,
            &[
                (tone.lit, 0.38 * weak),
                (tone.mid, 0.14 * weak),
                (tone.shade, (0.54 - fill * 0.29) * weak),
            ],
        );
        let tilt = direction * 31.0
            + if person.cut == Cut::SidePart {
                14.0
            } else {
                0.0
            };
        let height = 50.0 - elevation * 23.0;
        self.shine.axis(
            svg,
            [50.0 - tilt, height - 33.0, 50.0 + tilt, height + 36.0],
            "%",
        );
        let bright = sheen * weak;
        self.shine.set(
            svg,
            &[
                (tone.lit, 0.0),
                (tone.lit, bright * 0.05),
                (tone.lit, bright * (0.19 + softness * 0.11)),
                (tone.lit, bright * 0.58),
                (tone.bounce, bright * 0.13),
                (tone.bounce, bright * (0.18 + rim * 0.21)),
                (tone.bounce, 0.0),
            ],
        );
    }
}

pub(super) struct Materials {
    parts: MaterialParts,
    id: String,
    eye_surfaces: [EyeMaterial; 2],
    hair: HairMaterial,
    bust: BustMaterial,
    lighting: Light,
    details: Option<[EyeDetail; 2]>,
    strands: Option<(Strands, FacialHair)>,
}

impl Materials {
    pub fn new(
        svg: &mut Svg,
        parts: MaterialParts,
        eyes: &[Eye; 2],
        person: &Person,
        id: &str,
    ) -> Self {
        let eye_surfaces = std::array::from_fn(|i| {
            EyeMaterial::new(svg, &eyes[i], parts.defs, person, &format!("{id}-eye-{i}"))
        });
        let hair = HairMaterial::new(svg, parts.hair, parts.defs, person, id);
        let bust = BustMaterial::new(svg, &parts, person, id);
        Self {
            parts,
            id: id.to_owned(),
            eye_surfaces,
            hair,
            bust,
            lighting: Light::FLAT,
            details: None,
            strands: None,
        }
    }

    pub fn set_style(&mut self, svg: &mut Svg, style: &Style, eyes: &[Eye; 2], person: &Person) {
        let light = &style.light;
        self.lighting = *light;
        let MaterialParts {
            hair,
            hair_back,
            surface,
            defs,
            ..
        } = self.parts;
        let id = &self.id;
        if style.eye_detail != 0.0 && self.details.is_none() {
            self.details = Some(std::array::from_fn(|i| {
                EyeDetail::new(svg, &eyes[i], defs, person, &format!("{id}-detail-{i}"))
            }));
        }
        if style.strands != 0.0 && self.strands.is_none() {
            let strands = Strands::new(svg, hair, hair_back, defs, person, id);
            let fibers = FacialHair::new(svg, eyes, surface, defs, person, id);
            self.strands = Some((strands, fibers));
        }
        // With the lamp off the palette is the skin itself, and nothing reads it.
        let skin = palette(person.skin, light);
        for surface in &self.eye_surfaces {
            surface.set_light(svg, light, &skin);
        }
        self.hair.set_light(svg, light, person);
        self.bust.set_light(svg, light, &skin, person);
        if let Some(details) = &mut self.details {
            for (detail, eye) in details.iter_mut().zip(eyes) {
                detail.set_style(svg, eye, style, person);
            }
        }
        if let Some((strands, fibers)) = &self.strands {
            strands.set_style(svg, style);
            fibers.set_style(svg, style, person);
        }
    }

    pub fn draw(&self, svg: &mut Svg, eyes: &[Eye; 2], pose: &Pose, blink: f64) {
        for surface in &self.eye_surfaces {
            surface.draw(svg, &self.lighting, pose, blink);
        }
        if let Some(details) = &self.details {
            for (detail, eye) in details.iter().zip(eyes) {
                detail.draw(svg, eye, blink);
            }
        }
        self.bust.draw(svg, &self.lighting, pose);
    }
}
