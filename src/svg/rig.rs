//! Builds the layered tree of a portrait and moves it.
use super::accessories::{add_glasses, GlassesLight};
use super::age;
use super::base::draw_base;
use super::beards::{add_beard, BeardFit};
use super::bust::draw_bust;
use super::cuts::draw_scalp;
use super::details::Details;
use super::dom::{Node, Svg};
use super::eye::{add_rig_eyes, draw_rig_eyes, EyeParts};
use super::features::draw_features;
use super::geometry::{Geometry, GeometryParts};
use super::hair::custom_hair;
use super::hats::draw_hat;
use super::life;
use super::marks::{draw_bandage, draw_skin_marks};
use super::materials::{MaterialParts, Materials};
use super::plaits::hide_plaits;
use super::shading::{Shading, ShadingParts};
use super::shape;
use super::specks::{add_freckles, grain_path};
use super::style::Style;
use super::village_hats::cover_hair;
use super::wounds;
use super::Eye;
use crate::character::{Beard, Cut, Identity, Person, Pose};

#[derive(Clone, Debug)]
pub struct Options {
    pub hair: bool,
    /// Hat and glasses.
    pub extras: bool,
    /// `None` keeps the person's own beard, which goes with the hair; `Some` puts this one, or none, in its place.
    pub beard: Option<Option<Beard>>,
    /// Prefix of every id in the document. Portraits placed inline on one page need different ones.
    pub id: String,
    /// Width and height of the picture; it fills its place when `None`.
    pub size: Option<u32>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            hair: true,
            extras: true,
            beard: None,
            id: "portrait".to_owned(),
            size: None,
        }
    }
}

/// Draw one person in one pose.
pub fn render(person: &Person, pose: &Pose, style: &Style, options: &Options) -> String {
    let mut portrait = Portrait::new(person, options);
    portrait.set_style(style);
    portrait.draw(pose);
    portrait.to_string()
}

const HEAD: [f64; 2] = [200.0, 440.0];
const MOUTH: [f64; 2] = [200.0, 436.0];

/// A drawn line and the width and colour it was authored with.
struct Stroke {
    node: Node,
    width: f64,
    ink: String,
}

struct Creases {
    forehead: Node,
    frown: Node,
    squint: Node,
    folds: Node,
}

pub struct Portrait {
    svg: Svg,
    person: Person,
    style: Style,
    head: Node,
    hair_back: Node,
    hair_fall: Node,
    /// Whether the hair behind the head swings; short hair and a knot do not.
    swings: bool,
    shirt: Node,
    neck: Node,
    eyes: [Eye; 2],
    creases: Creases,
    grain: Node,
    contours: Vec<(Node, Option<String>)>,
    strokes: Vec<Stroke>,
    geometry: Geometry,
    beard: Option<BeardFit>,
    details: Details,
    shading: Shading,
    materials: Materials,
    glasses: Option<GlassesLight>,
}

/// The person as the flat rig measures them: features are scaled so that the natural style gives the shared proportions.
fn fitted(source: &Person, options: &Options) -> Person {
    let a = &source.anatomy;
    let mut person = source.clone();
    person.identity = Identity {
        spacing: a.eye_half_span - 60.0,
        eye_y: a.eye_y * 1.25,
        eye_width: a.eye_half_width / (30.0 * Style::NATURAL.eyes),
        nose_width: a.nose_width
            / ((if a.wide { 1.17 } else { 0.96 }) * (0.42 + 0.65 * a.nose_size)),
        mouth_y: a.mouth_y - 9.0 + 0.31 * a.face_length + 0.32 * a.nose_y,
        mouth_width: a.mouth_span * (a.eye_half_span + a.eye_half_width)
            / (35.0 * Style::NATURAL.mouth),
        ..source.identity
    };
    if !options.extras {
        person.hat = None;
        person.glasses = None;
    }
    person.beard = options
        .beard
        .unwrap_or(person.beard.filter(|_| options.hair));
    shape::fit(&mut person);
    age::fit(&mut person);
    life::fit(&mut person);
    person
}

fn add_creases(svg: &mut Svg, person: &Person) -> Creases {
    let i = &person.identity;
    let mut line = |name: &str, d: &str| {
        svg.layer(
            "path",
            name,
            &[
                ("d", &d),
                ("fill", &"none"),
                ("stroke", &Style::CLASSIC.ink),
                ("stroke-width", &3),
                ("stroke-linecap", &"round"),
                ("opacity", &0),
            ],
        )
    };
    let forehead = line(
        "forehead-lines",
        "M151 244 Q195 231 248 244 M164 228 Q195 219 234 228",
    );
    let frown = line(
        "frown-lines",
        "M189 267 Q193 274 192 286 M211 267 Q207 274 208 286",
    );
    let squint = line(
        "eye-lines",
        &format!(
            "M{} {} q-9 5 -12 11 M{} {} q9 5 12 11",
            140.0 - 34.0 * i.eye_width - i.spacing,
            320.0 + i.eye_y - i.eye_skew,
            260.0 + 34.0 * i.eye_width + i.spacing,
            320.0 + i.eye_y + i.eye_skew
        ),
    );
    let folds = line(
        "smile-lines",
        "M175 391 Q159 402 155 419 M225 391 Q241 402 245 419",
    );
    svg.set(
        forehead,
        "transform",
        format_args!("translate(0 {})", i.eye_y * 0.65),
    );
    svg.set(frown, "transform", format_args!("translate(0 {})", i.eye_y));
    Creases {
        forehead,
        frown,
        squint,
        folds,
    }
}

impl Portrait {
    /// Build the tree in the classic style and at rest.
    pub fn new(source: &Person, options: &Options) -> Self {
        let person = fitted(source, options);
        let id = options.id.as_str();
        let Identity {
            nose_x,
            nose_y,
            nose_width,
            mouth_y,
            mouth_width,
            eye_width,
            ..
        } = person.identity;
        let mut tree = Svg::new();
        let svg = &mut tree;
        let root = svg.root();
        svg.set(root, "viewBox", "-135 20 670 670");
        svg.set(root, "preserveAspectRatio", "xMidYMid meet");
        if let Some(size) = options.size {
            svg.set(root, "width", size);
            svg.set(root, "height", size);
        }

        let base = draw_base(svg, &person);
        draw_bust(svg, base.neck, base.shirt, &person, id);
        age::draw_neck(svg, base.neck, &person);
        life::draw_shoulders(svg, base.shirt, &person);
        wounds::draw_sling(svg, base.shirt, &person);
        age::grey_brows(svg, base.brows, source.hair_color, &person);
        draw_features(svg, base.nose, base.ears, &person);
        let placed = svg.text(base.nose, "transform");
        svg.set(
            base.nose,
            "transform",
            format_args!("translate({nose_x} {nose_y}) {placed} scale({nose_width} 1)"),
        );

        let head = svg.layer("g", "head", &[]);
        svg.append(head, &base.ears);
        svg.append(head, &[base.skin]);
        svg.append(head, &base.eyes);
        svg.append(head, &base.brows);
        svg.append(head, &[base.mouth, base.nose, base.hair]);
        svg.append(root, &[head]);

        // Everything painted on the skin is cut to the outline of the face, which follows the jaw.
        let clip = svg.create("clipPath", &[("id", &format!("{id}-skin"))]);
        let silhouette = svg.copy(base.skin_shape);
        svg.unset(silhouette, "stroke");
        svg.unset(silhouette, "stroke-width");
        let placed = svg.text(base.skin, "transform");
        svg.set(silhouette, "transform", placed);
        svg.append(clip, &[silhouette]);
        let surface = svg.layer(
            "g",
            "skin-effects",
            &[("clip-path", &format!("url(#{id}-skin)"))],
        );
        let shadow = svg.layer(
            "path",
            "shadow",
            &[
                ("d", &"M264 142 Q356 174 374 261 V508 H112 Q211 482 263 429 Q293 399 293 335 Q301 308 285 273 Q311 218 264 142 Z"),
                ("fill", &"#473040"),
                ("opacity", &0),
            ],
        );
        let grain = svg.layer(
            "path",
            "grain",
            &[("d", &grain_path()), ("fill", &"#382622"), ("opacity", &0)],
        );
        let creases = add_creases(svg, &person);
        svg.append(
            surface,
            &[
                shadow,
                grain,
                creases.forehead,
                creases.frown,
                creases.squint,
                creases.folds,
            ],
        );
        if person.freckles {
            add_freckles(svg, surface, &person);
        }
        draw_scalp(svg, surface, &person);
        age::draw_skin(svg, surface, &person);
        life::draw_skin(svg, surface, &person);
        draw_skin_marks(svg, surface, &person);
        wounds::draw_skin(svg, surface, &person);
        svg.after(base.skin, &[clip, surface]);
        let beard = add_beard(svg, surface, [base.hair, silhouette], &person, id);

        let eyes = add_rig_eyes(
            svg,
            &EyeParts {
                eyes: base.eyes,
                brows: base.brows,
            },
            &person,
            id,
        );
        let lips = svg.layer("g", "mouth", &[]);
        svg.replace(base.mouth, lips);
        let [wide, tall] = shape::lips(person.face.shape);
        svg.set(
            lips,
            "transform",
            format_args!(
                "translate({} {}) scale({} {tall}) translate({} {})",
                MOUTH[0],
                MOUTH[1] + mouth_y,
                mouth_width * wide,
                -MOUTH[0],
                -MOUTH[1]
            ),
        );
        life::pale_lips(svg, lips, &person);
        let strokes = svg
            .descendants(root)
            .into_iter()
            .filter_map(|node| {
                let ink = svg.get(node, "stroke").filter(|ink| *ink != "none")?;
                let width = svg.get(node, "stroke-width")?.parse().ok()?;
                Some(Stroke {
                    node,
                    width,
                    ink: ink.to_owned(),
                })
            })
            .collect();

        let highlights = person
            .custom_cut()
            .map(|_| custom_hair(svg, base.hair, base.hair_back, &person, HEAD));
        let geometry = Geometry::new(
            svg,
            &GeometryParts {
                skin_shape: base.skin_shape,
                silhouette,
                nose: base.nose,
                hair: base.hair,
                highlights,
            },
            &person,
            id,
        );
        life::draw_face(svg, base.hair, base.ears, &person);
        life::draw_hair(svg, base.hair, &person);
        let anchors = [eyes[0].anchor, eyes[1].anchor];
        let glasses = add_glasses(svg, base.hair, surface, &person, anchors, eye_width);
        draw_bandage(svg, head, &person);
        wounds::draw_dressings(svg, head, &person);
        draw_hat(svg, head, &person, id);
        cover_hair(
            svg,
            &person,
            base.shirt,
            [head, base.hair, base.hair_back, base.hair_fall],
            id,
        );
        let details = Details::new(svg, &eyes, lips, &person, id);
        shape::colour_lips(svg, lips, &person);
        let defs = svg.create("defs", &[]);
        svg.prepend(root, defs);
        let shading = Shading::new(
            svg,
            &ShadingParts {
                shadow,
                nose: base.nose,
                eyes: &eyes,
                hair: base.hair,
                head,
                defs,
                mouth: [MOUTH[0], MOUTH[1] + mouth_y],
            },
            &person,
            id,
        );
        let materials = Materials::new(
            svg,
            MaterialParts {
                hair: base.hair,
                hair_back: base.hair_back,
                surface,
                silhouette,
                neck: base.neck,
                shirt: base.shirt,
                defs,
            },
            &eyes,
            &person,
            id,
        );
        age::recede(svg, base.hair, defs, &person, id);
        age::temples(svg, base.hair, source.hair_color, &person, id);
        // Filled shapes carry drawn contours; open paths are expression, seams and frames.
        let contours = svg
            .descendants(root)
            .into_iter()
            .filter(|node| {
                svg.get(*node, "stroke").is_some_and(|s| s != "none")
                    && svg.get(*node, "fill") != Some("none")
                    && !svg.within(*node, |svg, n| {
                        svg.tag(n) == "defs" || svg.is_layer(n, "glasses")
                    })
            })
            .map(|node| (node, svg.get(node, "stroke-opacity").map(str::to_owned)))
            .collect();
        if !options.hair {
            svg.set(base.hair, "display", "none");
            svg.set(base.hair_back, "display", "none");
            hide_plaits(svg, base.hair_fall);
        }

        let mut portrait = Self {
            style: Style::CLASSIC,
            head,
            hair_back: base.hair_back,
            hair_fall: base.hair_fall,
            swings: matches!(
                person.cut,
                Cut::Long
                    | Cut::Waves
                    | Cut::Bob
                    | Cut::Ponytail
                    | Cut::Ringlets
                    | Cut::CentrePart
                    | Cut::HalfUp
                    | Cut::HighTail
            ),
            shirt: base.shirt,
            neck: base.neck,
            eyes,
            creases,
            grain,
            contours,
            strokes,
            geometry,
            beard,
            details,
            shading,
            materials,
            glasses,
            person,
            svg: tree,
        };
        portrait.set_style(&Style::CLASSIC);
        portrait.draw(&Pose::default());
        portrait
    }

    /// Change the look. The next [`draw`](Self::draw) shows it with a pose.
    pub fn set_style(&mut self, style: &Style) {
        self.style = *style;
        let svg = &mut self.svg;
        let root = svg.root();
        for (node, opacity) in &self.contours {
            match opacity {
                _ if !style.outlines => svg.set(*node, "stroke-opacity", 0),
                Some(value) => svg.set(*node, "stroke-opacity", value),
                None => svg.unset(*node, "stroke-opacity"),
            }
        }
        for Stroke { node, width, ink } in &self.strokes {
            svg.set(*node, "stroke-width", width * style.outline);
            if !style.outlines || style.ink == Style::CLASSIC.ink {
                svg.set(*node, "stroke", ink);
            } else {
                svg.set(*node, "stroke", style.ink);
            }
        }
        self.geometry.apply_style(svg, style);
        let amount = style.eye_detail * style.light.power;
        for eye in &self.eyes {
            let line = eye.paths[2];
            svg.set(line, "stroke-width", (5.0 - 1.6 * amount) * style.outline);
            svg.set(line, "stroke-opacity", 1.0 - 0.25 * amount);
        }
        if let Some(glasses) = &self.glasses {
            glasses.set_light(svg, &style.light);
        }
        self.shading.set_style(svg, style, &self.person);
        self.materials
            .set_style(svg, style, &self.eyes, &self.person);
        svg.set(self.grain, "opacity", style.grain * 0.26);
        if style.saturation == 1.0 && style.contrast == 1.0 {
            svg.unset(root, "style");
        } else {
            svg.set(
                root,
                "style",
                format_args!(
                    "filter:saturate({}) contrast({})",
                    style.saturation, style.contrast
                ),
            );
        }
    }

    /// Move the face to a pose.
    pub fn draw(&mut self, pose: &Pose) {
        let Self {
            svg, person, style, ..
        } = self;
        // Old lids hang lower at rest and a child's eyes are wider.
        let pose = &Pose {
            lids: pose.lids - 22.0 * person.aging.lids + 14.0 * person.aging.youth,
            ..*pose
        };
        let i = &person.identity;
        let blink = pose.blink;
        let transform = format!(
            "translate(0 {}) rotate({} {} {})",
            pose.nod,
            pose.tilt * 0.075,
            HEAD[0],
            HEAD[1]
        );
        svg.set(self.head, "transform", &transform);
        svg.set(self.hair_fall, "transform", &transform);
        let swing = if self.swings { pose.hair_swing[0] } else { 0.0 };
        if swing == 0.0 {
            svg.set(self.hair_back, "transform", &transform);
        } else {
            // Hair behind the head shears around its roots.
            svg.set(
                self.hair_back,
                "transform",
                format_args!(
                    "{transform} translate(0 200) skewX({}) translate(0 -200)",
                    -swing * 24.0
                ),
            );
        }
        let breath = pose.breath.clamp(-3.0, 3.0);
        for (node, share) in [(self.shirt, 1.0), (self.neck, 0.35)] {
            if breath == 0.0 {
                svg.unset(node, "transform");
            } else {
                svg.set(
                    node,
                    "transform",
                    format_args!("translate(0 {})", breath * share),
                );
            }
        }
        draw_rig_eyes(svg, &self.eyes, person, pose, style, blink);
        let jaw = pose.jaw().clamp(0.0, 100.0);
        self.geometry.move_jaw(svg, style.jaw * i.jaw_width, jaw);
        if let Some(beard) = &self.beard {
            beard.fit(svg, style.mouth, pose);
        }
        self.details.draw(svg, pose, style, blink);
        self.shading.draw(svg, pose, blink);
        self.materials.draw(svg, &self.eyes, pose, blink);

        let shift = (i.nose_y + i.mouth_y) * 0.5 + jaw * 0.045 - pose.smile * 0.04;
        svg.set(
            self.creases.folds,
            "transform",
            format_args!(
                "translate({} {shift}) scale({} 1) translate(-200 0)",
                200.0 + i.nose_x * 0.5,
                (i.mouth_width + i.nose_width) * 0.5
            ),
        );
        let old = style.age.max(person.aging.lines);
        let depth = |value: f64| {
            let depth = style.creases.max(person.aging.lines);
            depth * (value / 100.0).clamp(0.0, 0.8)
        };
        let c = &self.creases;
        for (node, value) in [
            (c.forehead, pose.brow.max(old * 70.0)),
            (c.frown, -pose.worry - pose.brow.min(0.0) * 0.6),
            (
                c.squint,
                (pose.cheek * 0.7 + (-pose.lids).max(0.0) * 0.4 + blink * 24.0).max(old * 60.0),
            ),
            (
                c.folds,
                (pose.smile * 0.72 + pose.cheek * 0.24).max(old * 80.0),
            ),
        ] {
            svg.set(node, "opacity", depth(value));
        }
    }
}

impl Portrait {
    /// Paint the portrait as it stands: straight RGBA, see-through around the person.
    pub fn paint(&self, view: &super::View) -> Vec<u8> {
        super::raster::paint(&self.svg, view)
    }
}

impl std::fmt::Display for Portrait {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.svg.fmt(f)
    }
}
