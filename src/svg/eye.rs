//! The eyes of the rig: lids, iris and brows, and the detail layer the natural styles add.
use super::dom::{Node, Svg};
use super::style::{EyeShape, Relief, Style};
use super::Eye;
use crate::character::{cheek_action, lid_bounds, random_source, Person, Pose};
use std::f64::consts::PI;
use std::fmt::Write;

/// Empty eye groups and brows of the base art, image-left first.
pub(super) struct EyeParts {
    pub eyes: [Node; 2],
    pub brows: [Node; 2],
}

const ANCHORS: [[f64; 2]; 2] = [[140.0, 310.0], [260.0, 310.0]];

/// Swap each empty eye group for a full eye and wrap each brow in a group that the pose moves.
pub(super) fn add_rig_eyes(svg: &mut Svg, parts: &EyeParts, person: &Person, id: &str) -> [Eye; 2] {
    let spacing = person.identity.spacing;
    let eye_y = person.identity.eye_y;
    let eye_skew = person.identity.eye_skew;
    let eye_width = person.identity.eye_width;
    let blush_id = format!("{id}-blush");
    let blush = svg.create("radialGradient", &[("id", &blush_id)]);
    svg.add(blush, "stop", &[("offset", &0), ("stop-color", &"#bd483c")]);
    svg.add(
        blush,
        "stop",
        &[
            ("offset", &1),
            ("stop-color", &"#bd483c"),
            ("stop-opacity", &0),
        ],
    );
    let root = svg.root();
    svg.prepend(root, blush);
    std::array::from_fn(|i| {
        let sign = if i == 0 { -1.0 } else { 1.0 };
        let base = ANCHORS[i];
        let dx = sign * spacing;
        let dy = eye_y + sign * eye_skew;
        let anchor = [base[0] + dx, base[1] + dy];
        let side = if i == 0 { "left" } else { "right" };
        let eye = svg.layer(
            "g",
            &format!("eye-{side}"),
            &[("data-anchor", &format!("{} {}", anchor[0], anchor[1]))],
        );
        svg.replace(parts.eyes[i], eye);
        let cheek = svg.layer(
            "ellipse",
            &format!("cheek-{side}"),
            &[
                ("cx", &(base[0] + sign * 26.0 * eye_width + dx)),
                ("cy", &(369.0 + dy)),
                ("rx", &43),
                ("ry", &26),
                ("fill", &format!("url(#{blush_id})")),
            ],
        );
        let lid = svg.layer("g", &format!("lid-{side}"), &[]);
        svg.set(
            lid,
            "transform",
            format_args!("translate({} {})", anchor[0], anchor[1]),
        );
        svg.append(eye, &[cheek, lid]);
        let (paths, iris) = add_lid(svg, lid, &format!("{id}-lid-{i}"));
        let brow = parts.brows[i];
        let wrapper = svg.layer(
            "g",
            &format!("brow-{side}"),
            &[("data-anchor", &format!("{} {}", anchor[0], 270.0 + dy))],
        );
        svg.before(brow, &[wrapper]);
        svg.append(wrapper, &[brow]);
        // Gaze moves the iris inside the stationary lid aperture.
        svg.set(iris, "data-layer", format_args!("iris-{side}"));
        if let Some(disc) = svg.first_child(iris) {
            svg.set(disc, "fill", person.iris_color);
        }
        let brow_width = format!(
            "translate({} 0) scale({eye_width} 1) translate({} 0)",
            base[0], -base[0]
        );
        Eye {
            anchor,
            base,
            dx,
            dy,
            sign,
            brow_width,
            cheek,
            wrapper,
            lid,
            iris,
            paths,
        }
    })
}

/// The clip, white, iris and upper lash line inside a lid group.
fn add_lid(svg: &mut Svg, lid: Node, clip_id: &str) -> ([Node; 3], Node) {
    let clip = svg.add(lid, "clipPath", &[("id", &clip_id)]);
    let outline = svg.add(clip, "path", &[]);
    let white = svg.add(lid, "path", &[("fill", &"#fff9ee")]);
    let clipped = svg.add(lid, "g", &[("clip-path", &format!("url(#{clip_id})"))]);
    let iris = svg.add(clipped, "g", &[]);
    svg.add(iris, "circle", &[("r", &13), ("fill", &"#50392d")]);
    svg.add(iris, "circle", &[("r", &8), ("fill", &"#211e20")]);
    svg.add(
        iris,
        "circle",
        &[("cx", &-4), ("cy", &-4), ("r", &3), ("fill", &"white")],
    );
    let line = svg.add(
        lid,
        "path",
        &[
            ("fill", &"none"),
            ("stroke", &"#382622"),
            ("stroke-linecap", &"round"),
            ("stroke-width", &5),
        ],
    );
    ([outline, white, line], iris)
}

struct Aperture {
    sign: f64,
    width: f64,
    follow: f64,
    blink: f64,
    cheek_lift: f64,
}

/// The upper line and the closing lower line of an eye opening.
fn eye_paths(person: &Person, pose: &Pose, style: &Style, a: &Aperture) -> [String; 2] {
    let bounds = lid_bounds(person, pose, a.sign, 0.0, a.follow, a.blink, a.cheek_lift);
    let count = if style.eye_shape == EyeShape::Angular {
        4
    } else {
        24
    };
    let scale = style.eyes / Style::NATURAL.eyes;
    let mut upper = String::new();
    let mut lower = Vec::with_capacity(count + 1);
    for i in 0..=count {
        let t = -(i as f64 * PI / count as f64).cos();
        let [top, bottom] = bounds(t);
        let x = a.sign * a.width * t;
        upper.push(if i == 0 { 'M' } else { 'L' });
        let _ = write!(upper, "{x:.2} {:.2}", top * scale);
        lower.push(format!("{x:.2} {:.2}", bottom * scale));
    }
    lower.reverse();
    [upper, format!("L{}Z", lower.join("L"))]
}

pub(super) fn draw_rig_eyes(
    svg: &mut Svg,
    eyes: &[Eye; 2],
    person: &Person,
    pose: &Pose,
    style: &Style,
    blink: f64,
) {
    let eye_width = person.identity.eye_width;
    // A shared fixation point is in local head space. A flat rig can
    // represent the direction of gaze, but not perspective foreshortening.
    let (aim_x, aim_y) = match pose.target {
        Some([tx, ty, tz]) => (
            ((tx - 200.0) / ((tz - 110.0) * 0.00385)).clamp(-100.0, 100.0),
            ((ty - 308.0) / ((tz - 110.0) * 0.00265)).clamp(-100.0, 100.0),
        ),
        None => (pose.gaze, pose.vertical),
    };
    for eye in eyes {
        let sign = eye.sign;
        let side_cheek = pose.cheek_of(sign);
        let lift_cheek = side_cheek.max(0.0) + 0.35 * pose.corner_of(sign).max(0.0);
        let [upper, lower] = eye_paths(
            person,
            pose,
            style,
            &Aperture {
                sign,
                width: 30.0 * eye_width * style.eyes,
                follow: aim_y * 0.10,
                blink,
                cheek_lift: cheek_action(pose, sign).cheek_lift,
            },
        );
        let outline = format!("{upper} {lower}");
        svg.set(eye.paths[0], "d", &outline);
        svg.set(eye.paths[1], "d", &outline);
        svg.set(eye.paths[2], "d", &upper);
        svg.set(
            eye.iris,
            "transform",
            format_args!(
                "translate({} {}) scale({})",
                aim_x * 0.14,
                aim_y * 0.10 - 1.6,
                style.eyes
            ),
        );
        svg.set(
            eye.cheek,
            "cy",
            369.0 + eye.dy - lift_cheek * 0.055 - pose.smile.max(0.0) * 0.11 + pose.open * 0.025,
        );
        let flush = if style.relief == Relief::Paint {
            0.0
        } else {
            0.12 * style.light.power
        };
        svg.opacity(eye.cheek, (side_cheek * 0.004 + flush) * style.blush);
        let lift = pose.brow * 0.20 + sign * pose.asym * 0.14;
        let squeeze = (-pose.worry).max(0.0) * 0.075;
        svg.set(
            eye.wrapper,
            "transform",
            format_args!(
                "translate({} {}) rotate({} {} 270) {}",
                eye.dx - sign * squeeze,
                eye.dy - lift,
                sign * pose.worry * 0.2,
                eye.base[0],
                eye.brow_width
            ),
        );
    }
}

/// Sclera volume, lid contact, tear duct and iris fibres of one eye.
pub(super) struct EyeDetail {
    detail: Node,
    sclera_shape: Node,
    upper_contact: Node,
    lower_wet: Node,
    tear_duct: Node,
    volume: Node,
    pupil: Option<Node>,
    pupil_bias: f64,
    fibers: Node,
    strength: f64,
}

impl EyeDetail {
    pub fn new(svg: &mut Svg, eye: &Eye, defs: Node, person: &Person, id: &str) -> Self {
        let [clip_path, sclera, _] = eye.paths;
        let clip = svg.parent(clip_path).map(|p| svg.text(p, "id"));
        let aperture_clip = format!("url(#{})", clip.unwrap_or_default());
        let detail = svg.layer(
            "g",
            "eye-anatomy",
            &[
                ("pointer-events", &"none"),
                ("opacity", &0),
                ("clip-path", &aperture_clip),
            ],
        );
        let sclera_shape = svg.add(
            detail,
            "path",
            &[
                ("d", &""),
                ("fill", &format!("url(#{id}-sclera-volume)")),
                ("clip-path", &aperture_clip),
            ],
        );
        let upper_contact = svg.add(
            detail,
            "path",
            &[
                ("d", &""),
                ("fill", &"none"),
                ("stroke", &"#77534b"),
                ("stroke-width", &3.2),
                ("stroke-linecap", &"round"),
                ("opacity", &0.14),
                ("clip-path", &aperture_clip),
            ],
        );
        let rim_clip = svg.add(defs, "clipPath", &[("id", &format!("{id}-lower-rim"))]);
        svg.add(
            rim_clip,
            "rect",
            &[("x", &-50), ("y", &2), ("width", &100), ("height", &80)],
        );
        let lower_wet = svg.add(
            detail,
            "path",
            &[
                ("d", &""),
                ("fill", &"none"),
                ("stroke", &"#f3d8d1"),
                ("stroke-width", &1.45),
                ("stroke-linecap", &"round"),
                ("opacity", &0.5),
                ("clip-path", &format!("url(#{id}-lower-rim)")),
            ],
        );
        let tear_duct = svg.add(
            detail,
            "path",
            &[
                ("d", &""),
                ("fill", &"#bd746d"),
                ("stroke", &"#a7645e"),
                ("stroke-width", &0.65),
                ("stroke-linecap", &"round"),
                ("stroke-linejoin", &"round"),
                ("opacity", &0.48),
            ],
        );
        // Keep the new surface treatment under the original iris and reflection.
        svg.after(sclera, &[detail]);
        let volume = svg.add(
            defs,
            "radialGradient",
            &[("id", &format!("{id}-sclera-volume")), ("r", &".62")],
        );
        let pupil = svg.children(eye.iris).get(1).copied();
        let mut pupil_random = random_source(&format!("pupil/{}", person.identity.phase));
        let pupil_bias = (pupil_random.next() - 0.5) * 1.4;
        let fibers = add_iris_fibers(svg, eye, person);
        Self {
            detail,
            sclera_shape,
            upper_contact,
            lower_wet,
            tear_duct,
            volume,
            pupil,
            pupil_bias,
            fibers,
            strength: 0.0,
        }
    }

    pub fn set_style(&mut self, svg: &mut Svg, eye: &Eye, style: &Style, person: &Person) {
        let light = &style.light;
        self.strength = style.eye_detail * light.power;
        // Both eyes share a resting diameter and adapt to the same scene.
        let brightness =
            (light.power * light.exposure.exp2() * (0.7 + 0.3 * light.fill)).clamp(0.0, 1.0);
        if let Some(pupil) = self.pupil {
            let change = self.pupil_bias + 1.35 - brightness * 3.6;
            svg.set(pupil, "r", 8.0 + self.strength * change);
        }
        if self.strength == 0.0 {
            return;
        }
        svg.set(self.volume, "fx", 0.5 + light.direction * 0.25);
        svg.set(self.volume, "fy", 0.5 - light.elevation * 0.2);
        svg.clear(self.volume);
        for (offset, color, opacity) in [
            (0, "#fffdf9", 0.06),
            (47, "#fffdf9", 0.015),
            (80, "#9d7874", 0.23),
            (100, "#764a46", 0.49),
        ] {
            svg.add(
                self.volume,
                "stop",
                &[
                    ("offset", &format!("{offset}%")),
                    ("stop-color", &color),
                    ("stop-opacity", &opacity),
                ],
            );
        }
        let wet = if light.warmth < 0.0 {
            "#eef6ff"
        } else {
            "#ffede0"
        };
        svg.set(self.lower_wet, "stroke", wet);
        svg.set(self.upper_contact, "opacity", 0.25 + 0.22 * light.contact);
        let sign = eye.sign;
        let inner = -sign * 30.0 * person.identity.eye_width * style.eyes;
        svg.set(
            self.tear_duct,
            "d",
            format_args!("M{inner} 2q{} -4 {} 1l{} 3Z", sign * 6.0, sign * 7.0, -sign),
        );
    }

    pub fn draw(&self, svg: &mut Svg, eye: &Eye, blink: f64) {
        let opacity = self.strength * (1.0 - blink.clamp(0.0, 1.0));
        svg.set(self.detail, "opacity", opacity);
        svg.set(self.fibers, "opacity", opacity);
        if self.strength == 0.0 {
            return;
        }
        let aperture = svg.text(eye.paths[1], "d");
        svg.set(self.sclera_shape, "d", &aperture);
        svg.set(self.lower_wet, "d", &aperture);
        let upper = svg.text(eye.paths[2], "d");
        svg.set(self.upper_contact, "d", upper);
    }
}

fn add_iris_fibers(svg: &mut Svg, eye: &Eye, person: &Person) -> Node {
    const COUNT: usize = 22;
    let group = svg.layer("g", "iris-fibers", &[("pointer-events", &"none")]);
    let mut rng = random_source(&format!("iris/{}/{}", person.identity.phase, eye.sign));
    let mut fibers: [Vec<String>; 2] = Default::default();
    for i in 0..COUNT {
        let angle = (i as f64 / COUNT as f64) * PI * 2.0 + (rng.next() - 0.5) * 0.17;
        let inner = 8.45 + rng.next() * 0.8;
        let outer = 11.25 + rng.next() * 1.1;
        let bend = (rng.next() - 0.5) * 0.75;
        let x1 = angle.cos() * inner;
        let y1 = angle.sin() * inner;
        let x2 = (angle + bend * 0.035).cos() * outer;
        let y2 = (angle + bend * 0.035).sin() * outer;
        fibers[usize::from(i % 3 != 0)].push(format!(
            "M{x1:.2} {y1:.2} Q{:.2} {:.2} {x2:.2} {y2:.2}",
            (x1 + x2) / 2.0 + bend,
            (y1 + y2) / 2.0 - bend
        ));
    }
    svg.add(
        group,
        "circle",
        &[
            ("r", &12.35),
            ("fill", &"none"),
            ("stroke", &"#241a18"),
            ("stroke-width", &1.24),
            ("opacity", &0.72),
        ],
    );
    for (i, paths) in fibers.iter().enumerate() {
        let (stroke, width, opacity) = if i == 0 {
            ("#ead1a0", 0.92, 0.54)
        } else {
            ("#241b19", 0.78, 0.4)
        };
        svg.add(
            group,
            "path",
            &[
                ("d", &paths.join(" ")),
                ("fill", &"none"),
                ("stroke", &stroke),
                ("stroke-width", &width),
                ("stroke-linecap", &"round"),
                ("opacity", &opacity),
            ],
        );
    }
    if let Some(base) = svg.first_child(eye.iris) {
        svg.after(base, &[group]);
    }
    group
}
