//! Light on the face in head coordinates: key gradient, soft shadows, highlights and the relief skin.
mod parts;

use super::dom::{Node, Svg};
use super::light::{face_light_ramp, light_axis, nose_shadow, palette, NoseShadowInput};
use super::relief::ReliefSkin;
use super::style::{Light, Style};
use super::Eye;
use crate::character::{Hat, Person, Pose};
use parts::{hair_outline, Ramp};

pub(super) struct ShadingParts<'a> {
    pub shadow: Node,
    pub nose: Node,
    pub eyes: &'a [Eye; 2],
    pub hair: Node,
    pub head: Node,
    pub defs: Node,
    pub mouth: [f64; 2],
}

struct Orbit {
    sign: f64,
    anchor: [f64; 2],
    socket: Node,
    cheek: Node,
    cheek_plane: Node,
    temple: Node,
}

fn ellipse(svg: &mut Svg, lamp: Node, name: &str, shape: [f64; 4], ramp: &Ramp) -> Node {
    let [cx, cy, rx, ry] = shape;
    let node = svg.layer(
        "ellipse",
        name,
        &[
            ("cx", &cx),
            ("cy", &cy),
            ("rx", &rx),
            ("ry", &ry),
            ("fill", &ramp.url),
        ],
    );
    svg.append(lamp, &[node]);
    node
}

fn set(svg: &mut Svg, node: Node, attrs: &[(&'static str, f64)]) {
    for &(name, value) in attrs {
        svg.set(node, name, value);
    }
}

/// The nose layers the light recolours and mirrors.
struct NoseParts {
    tip: Option<(Node, Option<String>)>,
    bridge: Option<Node>,
    near: Option<Node>,
    highlight: Option<Node>,
    painted: Vec<Node>,
}

pub(super) struct Shading {
    shadow: Node,
    lamp: Node,
    key: Ramp,
    occlusion: Ramp,
    gleam: Ramp,
    volume: Node,
    forehead: Node,
    orbits: [Orbit; 2],
    casts: [(Node, f64); 3],
    lip_shadow: Node,
    chin: Node,
    nose: NoseParts,
    hat: bool,
    brim_depth: f64,
    brim: Option<Ramp>,
    crown: Option<Node>,
    fringe: Node,
    outline: Node,
    edge: Node,
    flush: Node,
    relief: ReliefSkin,
    sculpted: bool,
    light: Light,
    mouth_y: f64,
}

impl Shading {
    pub fn new(svg: &mut Svg, parts: &ShadingParts, person: &Person, id: &str) -> Self {
        let ShadingParts {
            shadow,
            nose,
            eyes,
            hair,
            head,
            defs,
            mouth,
        } = *parts;
        let nose_x = person.identity.nose_x;
        let nose_y = person.identity.nose_y;
        let nose_width = person.identity.nose_width;
        let fatness = person.face.fatness;
        let opaque = [
            (0.0, 1.0),
            (0.35, 1.0),
            (0.55, 1.0),
            (0.87, 1.0),
            (1.0, 1.0),
        ];
        let key = Ramp::new(svg, defs, id, "key-light", &opaque, false);
        let soft = [(0.0, 1.0), (0.55, 0.47), (1.0, 0.0)];
        let occlusion = Ramp::new(svg, defs, id, "occlusion", &soft, true);
        let spot = [(0.0, 1.0), (0.65, 0.23), (1.0, 0.0)];
        let gleam = Ramp::new(svg, defs, id, "gleam", &spot, true);
        let lamp = svg.layer("g", "face-light", &[]);
        svg.after(shadow, &[lamp]);
        // Fill the clip itself, so the same gradient continues across the entire face.
        svg.add(
            lamp,
            "rect",
            &[
                ("x", &0),
                ("y", &50),
                ("width", &400),
                ("height", &510),
                ("fill", &key.url),
            ],
        );
        // A soft edge falloff rounds the jaw independently of the directional key.
        let edges = [(0.0, 0.0), (0.57, 0.0), (0.83, 0.34), (1.0, 1.0)];
        let rolloff = Ramp::new(svg, defs, id, "skin-falloff", &edges, true);
        rolloff.paint(svg, "#48212a");
        let volume = ellipse(
            svg,
            lamp,
            "face-volume",
            [200.0, 308.0, 172.0, 221.0],
            &rolloff,
        );
        let forehead = ellipse(
            svg,
            lamp,
            "forehead-light",
            [180.0, 219.0, 95.0, 88.0],
            &gleam,
        );
        let orbits = std::array::from_fn(|i| {
            let (anchor, sign) = (eyes[i].anchor, eyes[i].sign);
            let [x, y] = anchor;
            Orbit {
                sign,
                anchor,
                socket: ellipse(
                    svg,
                    lamp,
                    "eye-socket",
                    [x, y - 10.0, 63.0, 40.0],
                    &occlusion,
                ),
                cheek: ellipse(svg, lamp, "cheek-light", [x, y + 42.0, 59.0, 32.0], &gleam),
                cheek_plane: ellipse(
                    svg,
                    lamp,
                    "cheek-plane",
                    [
                        x + sign * (25.0 + fatness * 10.0),
                        y + 65.0,
                        38.0 + fatness * 12.0,
                        32.0,
                    ],
                    &occlusion,
                ),
                temple: ellipse(
                    svg,
                    lamp,
                    "temple-plane",
                    [x + sign * (62.0 + fatness * 9.0), y - 4.0, 24.0, 49.0],
                    &occlusion,
                ),
            }
        });
        let fade = [(0.0, 0.2), (0.24, 0.17), (0.62, 0.06), (1.0, 0.0)];
        let cast_ramp = Ramp::new(svg, defs, id, "nose-cast", &fade, false);
        set(
            svg,
            cast_ramp.node,
            &[("x1", 0.0), ("y1", 0.0), ("x2", 1.0), ("y2", 0.0)],
        );
        cast_ramp.paint(svg, "#452027");
        let casts = [(0.95, 0), (0.62, 1), (0.34, 2)].map(|(scale, index)| {
            let node = svg.layer(
                "path",
                &format!("nose-cast-{index}"),
                &[
                    ("d", &"M0 -1 Q.45 -.86 1 -.15 Q1.1 0 1 .15 Q.45 .86 0 1 Z"),
                    ("fill", &cast_ramp.url),
                    ("opacity", &0),
                ],
            );
            svg.append(lamp, &[node]);
            (node, scale)
        });
        let lip_shadow = ellipse(
            svg,
            lamp,
            "lip-shadow",
            [200.0, 449.0, 35.0, 11.0],
            &occlusion,
        );
        let chin = ellipse(svg, lamp, "chin-light", [200.0, 472.0, 47.0, 25.0], &gleam);
        let tip = svg
            .find(nose, "tip")
            .map(|n| (n, svg.get(n, "fill").map(str::to_owned)));
        let bridge = svg.find(nose, "bridge");
        let near = svg.find(nose, "bridge-glint");
        let highlight = svg.find(nose, "tip-glint");
        let hat = svg.find(head, "headwear");
        let brim_depth = match person.hat {
            Some(Hat::Cap) => 78.0,
            Some(Hat::Fedora) => 64.0,
            Some(Hat::Bucket) => 55.0,
            Some(Hat::FlatCap) => 49.0,
            Some(Hat::Beret) => 25.0,
            Some(Hat::Beanie) => 17.0,
            Some(Hat::Brimmed | Hat::Straw) => 70.0,
            Some(Hat::Helmet) => 40.0,
            Some(Hat::FeltCap) => 20.0,
            Some(Hat::Coif | Hat::Kerchief | Hat::Headscarf | Hat::Hood) | None => 0.0,
        };
        let brim = hat.map(|_| {
            let fall = [(0.0, 1.0), (0.35, 0.86), (0.7, 0.35), (1.0, 0.0)];
            Ramp::new(svg, defs, id, "brim-falloff", &fall, false)
        });
        let crown = hat.and_then(|hat| svg.first(hat, "linearGradient"));
        let fringe = svg.layer("g", "fringe-shadow", &[]);
        let outline = hair_outline(svg, hair);
        svg.append(fringe, &[outline]);
        if let Some(brim) = &brim {
            brim.paint(svg, "#321c27");
            svg.add(
                fringe,
                "rect",
                &[
                    ("x", &0),
                    ("y", &120),
                    ("width", &400),
                    ("height", &260),
                    ("fill", &brim.url),
                ],
            );
        }
        svg.after(lamp, &[fringe]);
        // Keep a soft contour at the temples and under the chin; the height field has the rest.
        let edge = svg.copy(volume);
        svg.set(edge, "data-layer", "relief-edge");
        svg.before(fringe, &[edge]);
        let flush = ellipse(
            svg,
            lamp,
            "nose-warmth",
            [200.0 + nose_x, 376.0 + nose_y, 31.0 * nose_width, 27.0],
            &occlusion,
        );
        let warm = [(0.0, 1.0), (0.55, 0.4), (1.0, 0.0)];
        let tint = Ramp::new(svg, defs, id, "skin-tint", &warm, true);
        tint.paint(svg, "#b34236");
        svg.set(flush, "fill", &tint.url);
        svg.before(fringe, &[flush]);
        let relief = ReliefSkin::new(
            svg,
            person,
            [eyes[0].anchor, eyes[1].anchor],
            [200.0 + nose_x, 370.0 + nose_y],
            mouth,
        );
        let mut painted = svg.all(nose, "path");
        painted.retain(|n| !svg.is_layer(*n, "nostrils") && !svg.is_layer(*n, "nose-shape"));
        Self {
            shadow,
            lamp,
            key,
            occlusion,
            gleam,
            volume,
            forehead,
            orbits,
            casts,
            lip_shadow,
            chin,
            nose: NoseParts {
                tip,
                bridge,
                near,
                highlight,
                painted,
            },
            hat: hat.is_some(),
            brim_depth,
            brim,
            crown,
            fringe,
            outline,
            edge,
            flush,
            relief,
            sculpted: false,
            light: Light::FLAT,
            mouth_y: person.identity.mouth_y,
        }
    }

    pub fn set_style(&mut self, svg: &mut Svg, style: &Style, person: &Person) {
        self.light = style.light;
        let Light {
            direction: x,
            elevation: y,
            power,
            softness,
            fill,
            contact,
            sheen,
            warmth,
            ..
        } = style.light;
        let nose_x = person.identity.nose_x;
        let nose_y = person.identity.nose_y;
        let fatness = person.face.fatness;
        self.sculpted = self.relief.set_style(svg, style);
        let sculpted = self.sculpted;
        for &path in &self.nose.painted {
            if sculpted {
                svg.set(path, "display", "none");
            } else {
                svg.unset(path, "display");
            }
        }
        let flat = if sculpted {
            0.0
        } else {
            style.shadow * 0.32 * (1.0 - power)
        };
        svg.opacity(self.shadow, flat);
        svg.opacity(self.lamp, if sculpted { 0.0 } else { power * 5.0 });
        let colors = palette(person.skin, &style.light);
        let ramp = face_light_ramp(x, y, softness, &colors);
        let [x1, y1, x2, y2] = ramp.axis;
        set(
            svg,
            self.key.node,
            &[("x1", x1), ("y1", y1), ("x2", x2), ("y2", y2)],
        );
        for (&stop, (offset, color)) in self.key.stops.iter().zip(ramp.stops) {
            svg.set(stop, "offset", offset);
            svg.set(stop, "stop-color", color);
        }
        let warm = if warmth >= 0.0 { "#fff0cd" } else { "#cbeaff" };
        self.gleam.paint(svg, warm);
        self.occlusion.paint(svg, "#3c202a");
        let shadow_gain = power * contact * (1.0 - 0.45 * fill) * (0.7 + style.shadow);
        let glow = power * sheen;
        set(
            svg,
            self.forehead,
            &[
                ("cx", 200.0 + 65.0 * x),
                ("cy", 233.0 - 22.0 * y),
                ("rx", 62.0 + softness * 58.0),
            ],
        );
        svg.opacity(self.forehead, glow * 0.42);
        for o in &self.orbits {
            let (sign, [ax, ay]) = (o.sign, o.anchor);
            svg.opacity(o.socket, shadow_gain * (0.47 - 0.13 * sign * x));
            svg.opacity(o.cheek, glow * (0.42 + 0.3 * sign * x));
            svg.set(o.cheek, "rx", 40.0 + softness * 28.0);
            let away = (0.5 - sign * x * 0.5).clamp(0.08, 1.0);
            svg.opacity(o.cheek_plane, shadow_gain * away * 0.23);
            svg.opacity(o.temple, shadow_gain * away * 0.15);
            set(
                svg,
                o.cheek_plane,
                &[
                    ("cx", ax + sign * (22.0 + fatness * 14.0) + x * 5.0),
                    ("cy", ay + 64.0 + style.mouth * 2.0),
                    ("rx", 32.0 + fatness * 15.0 + softness * 8.0),
                    ("ry", 27.0 + softness * 8.0),
                ],
            );
            set(
                svg,
                o.temple,
                &[
                    ("cx", ax + sign * (58.0 + fatness * 11.0) + x * 3.0),
                    ("cy", ay - 5.0 - y * 5.0),
                    ("rx", 18.0 + softness * 9.0),
                    ("ry", 39.0 + softness * 13.0),
                ],
            );
        }
        // The projected shadow begins at the actor's nose tip and extends away from
        // the key light: larger noses cast longer, broader shadows.
        set(
            svg,
            self.volume,
            &[
                ("cx", 200.0 + 22.0 * x),
                ("cy", 309.0 - 14.0 * y),
                ("rx", 160.0 + fatness * 30.0),
            ],
        );
        svg.opacity(self.volume, power * (0.3 - 0.14 * fill));
        set(
            svg,
            self.edge,
            &[
                ("cx", 200.0 + 18.0 * x),
                ("cy", 306.0 - 10.0 * y),
                ("rx", 143.0 + fatness * 30.0),
                ("ry", 216.0),
            ],
        );
        let edge = if sculpted {
            power * (0.29 - 0.14 * fill)
        } else {
            0.0
        };
        svg.opacity(self.edge, edge);
        let flush = if sculpted {
            power * style.blush * 0.16
        } else {
            0.0
        };
        svg.opacity(self.flush, flush);
        let cast = nose_shadow(&NoseShadowInput {
            nose: person.face.nose,
            nose_x,
            nose_y,
            stretch: style.nose * person.identity.nose_width,
            nose_style: style.nose,
            x,
            y,
            length: ramp.length,
            softness,
            shadow_gain,
        });
        for &(node, scale) in &self.casts {
            let width = cast.width * scale * cast.softness_scale;
            svg.set(
                node,
                "transform",
                format_args!(
                    "translate({} {}) rotate({}) scale({} {width})",
                    cast.cx, cast.cy, cast.angle, cast.reach
                ),
            );
            svg.opacity(node, cast.opacity);
        }
        svg.opacity(self.lip_shadow, shadow_gain * 0.65);
        set(
            svg,
            self.lip_shadow,
            &[
                ("rx", 34.0 * person.identity.mouth_width * style.mouth),
                ("cx", 200.0 - x * 4.0),
            ],
        );
        svg.set(self.chin, "cx", 200.0 + x * 19.0);
        svg.opacity(self.chin, glow * 0.29);
        let overhead = y.max(0.0);
        svg.set(self.fringe, "fill", "#331f29");
        svg.set(
            self.fringe,
            "transform",
            format_args!("translate({} {})", -x * 12.0, overhead * 17.0),
        );
        svg.opacity(self.outline, if self.hat { 0.45 } else { 1.0 });
        let fringe = if self.hat {
            0.38 + 0.74 * overhead
        } else {
            0.13 + 0.33 * overhead
        };
        svg.opacity(self.fringe, shadow_gain * fringe);
        if let Some(brim) = &self.brim {
            let fall = 14.0 + self.brim_depth * overhead + softness * 23.0;
            set(
                svg,
                brim.node,
                &[
                    ("x1", 200.0),
                    ("y1", 215.0),
                    ("x2", 200.0 - x * fall * 0.2),
                    ("y2", 215.0 + fall),
                ],
            );
        }
        if let Some(crown) = self.crown {
            // The unlit fabric uses its original painted highlight.
            if power == 0.0 {
                for (name, value) in [("x1", "20%"), ("y1", "5%"), ("x2", "75%"), ("y2", "98%")] {
                    svg.set(crown, name, value);
                }
            } else {
                let [x1, y1, x2, y2] = light_axis(0.5, 0.46, x, -y, 0.47);
                set(
                    svg,
                    crown,
                    &[("x1", x1), ("y1", y1), ("x2", x2), ("y2", y2)],
                );
            }
        }
        if let Some((tip, original)) = &self.nose.tip {
            match original {
                _ if power != 0.0 => svg.set(*tip, "fill", colors.mid),
                Some(original) => svg.set(*tip, "fill", original),
                None => svg.unset(*tip, "fill"),
            }
        }
        let mirrored = power != 0.0 && (x > 0.0) != person.face.nose.flip;
        let mirror = if mirrored { -1 } else { 1 };
        let NoseParts {
            bridge,
            near,
            highlight,
            ..
        } = self.nose;
        for part in [bridge, near, highlight].into_iter().flatten() {
            svg.set(part, "transform", format_args!("scale({mirror} 1)"));
        }
        let lit = power != 0.0;
        if let Some(near) = near {
            svg.opacity(near, if lit { 0.15 + glow * 0.58 } else { 0.32 });
        }
        if let Some(highlight) = highlight {
            svg.opacity(highlight, if lit { 0.2 + glow * 0.75 } else { 0.32 });
        }
        if let Some(bridge) = bridge {
            svg.opacity(bridge, 0.17 + shadow_gain * 0.19);
        }
    }

    pub fn draw(&mut self, svg: &mut Svg, pose: &Pose, blink: f64) {
        if self.light.power == 0.0 {
            return;
        }
        if self.sculpted {
            self.relief.draw(svg, self.lamp, pose, blink);
            return;
        }
        let (open, jaw) = (pose.open, pose.jaw());
        svg.set(
            self.key.node,
            "gradientTransform",
            format_args!("rotate({} 200 316)", -pose.tilt * 0.075),
        );
        let gap = open * 0.01 * (16.0 + 0.34 * open + 0.09 * jaw + 0.12 * pose.round.max(0.0));
        let drop = ((gap * (0.7 - 0.0016 * pose.round) + jaw * 0.04) * 2.0).round() / 2.0;
        svg.set(self.lip_shadow, "cy", 449.0 + self.mouth_y + drop);
        svg.set(self.chin, "cy", 474.0 + jaw * 0.22);
        for o in &self.orbits {
            let y = o.anchor[1];
            svg.set(o.socket, "cy", y - 12.0 - (pose.brow * 0.15).round());
            svg.set(o.cheek, "cy", y + 46.0 - (pose.smile * 0.12).round());
            svg.set(
                o.cheek_plane,
                "cy",
                y + 64.0 - (pose.smile * 0.08).round() + jaw * 0.06,
            );
        }
    }
}
