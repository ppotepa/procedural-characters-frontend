//! Beards: what grows on the face, clipped to the skin, and what hangs before the garment.
use super::dom::{Node, Svg};
use super::plaits::draw_beard_plait;
use crate::character::{mouth_landmarks, Beard, Person, Pose};
use std::fmt::Write;

/// The parts of a beard that follow the mouth.
pub(super) struct BeardFit {
    gap: Node,
    /// The edge of the jaw and the outline it is taken from.
    rim: Option<(Node, Node)>,
    moustache: Option<Node>,
    mouth_y: f64,
    mouth_width: f64,
    /// Where the moustache grows from; none without one.
    root: Option<f64>,
    /// A moustache that is all the beard there is has its own, thicker shape.
    full_moustache: bool,
}

impl BeardFit {
    pub(super) fn fit(&self, svg: &mut Svg, style_width: f64, pose: &Pose) {
        if let Some((rim, jaw)) = self.rim {
            let d = svg.text(jaw, "d");
            svg.set(rim, "d", d);
        }
        let lip = mouth_landmarks(pose, style_width);
        let half = lip.half * self.mouth_width + 12.0;
        let left_y = lip.left + self.mouth_y;
        let right_y = lip.right + self.mouth_y;
        let upper = lip.upper_mid + self.mouth_y;
        let lower = lip.lower_mid + self.mouth_y;
        let edge_y = lower + 10.0;
        // Follow the lip corners and jaw aperture. The short closed-mouth notch leaves a natural moustache
        // break instead of a fixed oval in the beard.
        let gap = [
            format!("M{} {}", 200.0 - half, left_y - 9.0),
            format!(
                "Q{} {} 200 {}",
                200.0 - half * 0.72,
                upper - 10.0,
                upper - 10.0
            ),
            format!(
                "Q{} {} {} {}",
                200.0 + half * 0.72,
                upper - 10.0,
                200.0 + half,
                right_y - 9.0
            ),
            format!(
                "C{} {} {} {} {} {}",
                200.0 + half + 5.0,
                right_y + 5.0,
                200.0 + half * 0.76,
                edge_y + 6.0,
                200.0 + half * 0.52,
                edge_y + 5.0
            ),
            format!(
                "Q200 {} {} {}",
                edge_y - 3.0,
                200.0 - half * 0.52,
                edge_y + 5.0
            ),
            format!(
                "C{} {} {} {} {} {}Z",
                200.0 - half * 0.76,
                edge_y + 6.0,
                200.0 - half - 5.0,
                left_y + 5.0,
                200.0 - half,
                left_y - 9.0
            ),
        ]
        .join(" ");
        svg.set(self.gap, "d", gap);
        let (Some(node), Some(root)) = (self.moustache, self.root) else {
            return;
        };
        if self.full_moustache {
            // As wide as the mouth, thick in the middle, the ends tapering and a little turned down.
            let span = half + 6.0;
            let (top, low, end) = (upper - 34.0, upper - 1.0, upper + 9.0);
            let x = |t: f64| 200.0 + span * t;
            let d = format!(
                "M{} {end} Q{} {top} 200 {} Q{} {top} {} {end} Q{} {low} 200 {} Q{} {low} {} {end}Z",
                x(-1.0),
                x(-0.6),
                top + 6.0,
                x(0.6),
                x(1.0),
                x(0.45),
                low - 7.0,
                x(-0.45),
                x(-1.0)
            );
            svg.set(node, "d", d);
            return;
        }
        // The roots stay below the nostrils, each tip follows its own corner and the common mask trims the
        // strands at the lip edge.
        let span = (half - 10.0).max(32.0);
        let center = (root + 4.0).max(upper - 12.0);
        let crown = root.max(center - 11.0);
        let moustache = [-1.0, 1.0]
            .map(|side| {
                let x = |t: f64| 200.0 + side * span * t;
                let tip = if side < 0.0 { left_y } else { right_y } - 4.0;
                format!(
                    "M{} {} Q{} {crown} {} {crown} Q{} {crown} {} {tip} Q{} {} {} {center} Q{} {} {} {}Z",
                    x(0.035),
                    center - 1.0,
                    x(0.12),
                    x(0.36),
                    x(0.72),
                    x(1.0),
                    x(0.78),
                    tip + 3.0,
                    x(0.60),
                    x(0.31),
                    center - 2.0,
                    x(0.045),
                    center + 4.0
                )
            })
            .join(" ");
        svg.set(node, "d", moustache);
    }
}

fn beard_strokes(goatee: bool) -> String {
    let mut d = String::new();
    for i in 0..320_i32 {
        let x = 68 + (i * 179) % 263;
        let y = 372 + (i * i * 31 + i * 11) % 147;
        if goatee && (x - 200).abs() > 39 {
            continue;
        }
        if f64::from(y) < 425.0 - f64::from((x - 200).abs()) * 0.39 {
            continue;
        }
        let _ = write!(d, "M{x} {y}l{} 4", (200 - x).signum());
    }
    d
}

/// Where the hair grows on the skin; `None` for a moustache alone.
fn edge(kind: Beard) -> Option<&'static str> {
    Some(match kind {
        Beard::Goatee => "M155 447 Q178 455 200 448 Q222 455 245 447 Q239 475 257 495 Q242 529 200 540 Q158 529 143 495 Q161 475 155 447Z",
        Beard::Moustache | Beard::LongMoustache => return None,
        // Two strips before the ears down to the jaw.
        Beard::Sideburns => "M20 270 L104 270 L108 370 Q116 416 148 448 L90 486 L20 440 Z M380 270 L296 270 L292 370 Q284 416 252 448 L310 486 L380 440 Z",
        // Close along the jaw, the cheeks bare.
        Beard::Trimmed => "M30 318 L70 322 Q84 418 144 446 Q156 431 200 431 Q244 431 256 446 Q316 418 330 322 L370 318 V550 H30 Z",
        _ => "M30 304 Q60 321 79 333 C78 373 100 411 138 415 Q146 416 155 411 Q168 405 182 417 Q200 424 218 417 Q231 406 245 411 Q258 419 275 410 Q316 390 321 333 Q345 321 370 304 V550 H30 Z",
    })
}

/// What stands out under the chin, its top edge below the mouth; it follows the head but not the words.
fn hanging(svg: &mut Svg, before: Node, person: &Person, kind: Beard) {
    let body = match kind {
        Beard::Goatee => "M160 482 Q200 474 240 482 Q232 526 200 560 Q168 526 160 482 Z",
        Beard::Full => "M104 432 Q132 484 200 486 Q268 484 296 432 Q306 510 246 540 Q200 562 154 540 Q94 510 104 432 Z",
        Beard::Long => "M92 430 Q128 482 200 486 Q272 482 308 430 Q308 520 264 572 Q244 626 200 634 Q156 626 136 572 Q92 520 92 430 Z",
        Beard::Braided => "M96 430 Q128 482 200 486 Q272 482 304 430 Q308 508 238 536 L162 536 Q92 508 96 430 Z",
        _ => return,
    };
    let group = svg.layer("g", "beard-fall", &[]);
    svg.before(before, &[group]);
    svg.add(group, "path", &[("d", &body), ("fill", &person.hair_color)]);
    if kind != Beard::Goatee {
        let strands = "M128 488 Q140 520 168 552 M200 500 V540 M272 488 Q260 520 232 552";
        svg.add(
            group,
            "path",
            &[
                ("d", &strands),
                ("fill", &"none"),
                ("stroke", &"#271e21"),
                ("stroke-width", &5),
                ("opacity", &0.5),
            ],
        );
    }
    if kind == Beard::Braided {
        draw_beard_plait(svg, group, person);
    }
}

/// Hair along the outline of the jaw, so that neither its light nor its edge shows through a beard on the chin.
fn jaw_rim(
    svg: &mut Svg,
    before: Node,
    jaw: Node,
    person: &Person,
    kind: Beard,
    id: &str,
) -> Option<(Node, Node)> {
    let area = match kind {
        Beard::Goatee => "M162 476 H238 V600 H162 Z",
        Beard::Full | Beard::Long | Beard::Braided => "M0 424 H400 V600 H0 Z",
        _ => return None,
    };
    let clip_id = format!("{id}-jaw-rim");
    let clip = svg.create("clipPath", &[("id", &clip_id)]);
    svg.add(clip, "path", &[("d", &area)]);
    let group = svg.layer(
        "g",
        "beard-rim",
        &[("clip-path", &format!("url(#{clip_id})"))],
    );
    svg.before(before, &[clip, group]);
    let d = svg.text(jaw, "d");
    let transform = svg.text(jaw, "transform");
    let rim = svg.add(
        group,
        "path",
        &[
            ("d", &d),
            ("transform", &transform),
            ("fill", &"none"),
            ("stroke", &person.hair_color),
            ("stroke-width", &18),
        ],
    );
    Some((rim, jaw))
}

/// The skin clip follows the jaw; the central aperture stays clear during speech.
pub(super) fn add_beard(
    svg: &mut Svg,
    surface: Node,
    [before, jaw]: [Node; 2],
    person: &Person,
    id: &str,
) -> Option<BeardFit> {
    let kind = person.beard?;
    let color = person.hair_color;
    let beard = svg.layer("g", "beard", &[]);
    let mask_id = format!("{id}-beard-mouth");
    let mask = svg.add(
        beard,
        "mask",
        &[
            ("id", &mask_id),
            ("maskUnits", &"userSpaceOnUse"),
            ("x", &0),
            ("y", &260),
            ("width", &400),
            ("height", &300),
        ],
    );
    svg.add(
        mask,
        "rect",
        &[
            ("x", &0),
            ("y", &260),
            ("width", &400),
            ("height", &300),
            ("fill", &"#fff"),
        ],
    );
    let gap = svg.add(mask, "path", &[("d", &""), ("fill", &"#000")]);
    let body = svg.add(beard, "g", &[("mask", &format!("url(#{mask_id})"))]);
    if let Some(edge) = edge(kind) {
        let opacity = match kind {
            Beard::Stubble => 0.36,
            Beard::Trimmed => 0.8,
            Beard::Sideburns => 0.9,
            _ => 1.0,
        };
        svg.add(
            body,
            "path",
            &[("d", &edge), ("fill", &color), ("opacity", &opacity)],
        );
    }
    let root = 391.0 + person.identity.nose_y + 19.0 * (person.anatomy.nose_length - 1.0);
    let grown = !matches!(kind, Beard::Stubble | Beard::Sideburns);
    let moustache = grown.then(|| {
        let node = svg.layer("path", "moustache", &[("fill", &color)]);
        // A moustache alone keeps its ends at the corners, which the opening for the mouth would cut off.
        let alone = matches!(kind, Beard::Moustache | Beard::LongMoustache);
        svg.append(if alone { beard } else { body }, &[node]);
        node
    });
    if kind == Beard::LongMoustache {
        // The ends hang past the corners of the mouth to the jaw.
        let tails = [-1.0, 1.0]
            .map(|side| {
                let x = |t: f64| 200.0 + side * t;
                format!(
                    "M{} {root} Q{} {} {} {} Q{} {} {} {}Z",
                    x(24.0),
                    x(122.0),
                    root,
                    x(104.0),
                    root + 126.0,
                    x(46.0),
                    root + 56.0,
                    x(26.0),
                    root + 34.0
                )
            })
            .join(" ");
        svg.add(body, "path", &[("d", &tails), ("fill", &color)]);
    }
    if matches!(
        kind,
        Beard::Full | Beard::Goatee | Beard::Stubble | Beard::Long | Beard::Braided
    ) {
        svg.add(
            body,
            "path",
            &[
                ("d", &beard_strokes(kind == Beard::Goatee)),
                ("stroke", &"#271e21"),
                ("stroke-width", &2.5),
                ("opacity", &0.44),
            ],
        );
    }
    svg.append(surface, &[beard]);
    let rim = jaw_rim(svg, before, jaw, person, kind, id);
    hanging(svg, before, person, kind);
    Some(BeardFit {
        gap,
        moustache,
        mouth_y: person.identity.mouth_y,
        mouth_width: person.identity.mouth_width,
        root: grown.then_some(root),
        full_moustache: matches!(kind, Beard::Moustache | Beard::LongMoustache),
        rim,
    })
}
