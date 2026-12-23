//! What a day or a season has left on the face: cold, hunger, sickness, rain and the dust of a trade.
use super::age::lightness;
use super::dom::{Node, Svg};
use crate::character::{random_source, Color, Cut, Dirt, Person};
use std::fmt::Write;

/// A mark shows clearly from a third on and never hides the face.
fn strength(value: f64) -> f64 {
    if value <= 0.0 {
        0.0
    } else {
        0.5 + 0.5 * value.min(1.0)
    }
}

/// Skin with the blood gone from it: a grey pink, as light as the skin itself.
fn pale(skin: Color, share: f64) -> Color {
    let l = lightness(skin);
    skin.mix(
        [l * 0.96 + 8.0, l * 0.9 + 8.0, l * 0.9 + 10.0],
        share * 0.85,
    )
}

/// Colour the skin and the wet hair, before anything is drawn.
pub(super) fn fit(person: &mut Person) {
    person.skin = pale(person.skin, strength(person.marks.pallor));
    let wet = strength(person.marks.wet);
    // Darker by its own colour: grey hair stays grey in the rain.
    let soaked = person.hair_color.0.map(|v| f64::from(v) * 0.5);
    person.hair_color = person.hair_color.mix(soaked, 0.6 * wet);
}

/// The lips lose their colour with the skin.
pub(super) fn pale_lips(svg: &mut Svg, lips: Node, person: &Person) {
    let share = strength(person.marks.pallor);
    if share == 0.0 {
        return;
    }
    for node in svg.descendants(lips) {
        for key in ["fill", "stroke", "stop-color"] {
            if let Some(color) = svg.get(node, key).and_then(Color::parse) {
                svg.set(node, key, pale(color, share));
            }
        }
    }
}

fn fill(svg: &mut Svg, parent: Node, name: &str, d: &str, color: Color, opacity: f64) {
    let node = svg.add(parent, "path", &[("d", &d), ("fill", &color)]);
    svg.set(node, "data-layer", name);
    svg.opacity(node, opacity);
}

fn oval(x: f64, y: f64, rx: f64, ry: f64) -> String {
    format!(
        "M{} {y} a{rx} {ry} 0 1 0 {} 0 a{rx} {ry} 0 1 0 {} 0 Z ",
        x - rx,
        2.0 * rx,
        -2.0 * rx
    )
}

/// An uneven smear about a centre.
fn smear(x: f64, y: f64, w: f64, h: f64) -> String {
    format!(
        "M{} {y} L{} {} L{} {} L{} {} L{} {} L{} {} L{} {} Z ",
        x - w,
        x - w * 0.4,
        y - h,
        x + w * 0.2,
        y - h * 0.6,
        x + w,
        y - h * 0.8,
        x + w * 0.7,
        y + h * 0.2,
        x + w * 0.3,
        y + h,
        x - w * 0.5,
        y + h * 0.6
    )
}

/// Specks of one size, strewn the same way for every person with the same phase.
fn specks(person: &Person, count: u32, size: f64, [left, top, width, height]: [f64; 4]) -> String {
    let mut d = String::new();
    let mut random = random_source(&format!("specks/{}/{count}", person.identity.phase));
    for _ in 0..count {
        let x = left + width * random.next();
        let y = top + height * random.next();
        let _ = write!(d, "M{x:.0} {y:.0}h{size}v{size}h-{size}Z ");
    }
    d
}

fn red(skin: Color) -> Color {
    if lightness(skin) > 140.0 {
        skin.mix([218.0, 58.0, 62.0], 0.62)
    } else {
        skin.mix([140.0, 34.0, 22.0], 0.62)
    }
}

/// The marks that lie on the skin, under the features.
pub(super) fn draw_skin(svg: &mut Svg, surface: Node, person: &Person) {
    let marks = &person.marks;
    let skin = person.skin;
    let eye = 320.0 + person.identity.eye_y;
    let spacing = person.identity.spacing;
    let eyes = [140.0 - spacing, 260.0 + spacing];
    if marks.hollow > 0.0 {
        // Under each cheekbone, slanting from the ear towards the corner of the mouth.
        let d = "M84 346 Q150 362 166 414 Q98 408 84 346 Z M316 346 Q250 362 234 414 Q302 408 316 346 Z";
        let shade = skin.mix([52.0, 24.0, 38.0], 0.4);
        fill(svg, surface, "hollow", d, shade, strength(marks.hollow));
    }
    if marks.flush > 0.0 {
        // Two soft rings of colour, the inner one about half red.
        for [rx, ry, opacity] in [[52.0, 36.0, 0.4], [36.0, 24.0, 0.55]] {
            let d = oval(118.0, eye + 62.0, rx, ry) + &oval(282.0, eye + 62.0, rx, ry);
            fill(
                svg,
                surface,
                "flush",
                &d,
                red(skin),
                opacity * strength(marks.flush),
            );
        }
    }
    if marks.rings > 0.0 {
        let d = eyes
            .map(|x| {
                format!(
                    "M{} {} Q{x} {} {} {} Q{x} {} {} {} Z ",
                    x - 40.0,
                    eye + 6.0,
                    eye + 24.0,
                    x + 40.0,
                    eye + 6.0,
                    eye + 74.0,
                    x - 40.0,
                    eye + 6.0
                )
            })
            .concat();
        let dark = skin.mix([58.0, 30.0, 76.0], 0.6);
        fill(svg, surface, "rings", &d, dark, strength(marks.rings));
    }
    draw_dirt(svg, surface, person);
}

fn draw_dirt(svg: &mut Svg, surface: Node, person: &Person) {
    let amount = strength(person.marks.dirt);
    if amount == 0.0 {
        return;
    }
    let name = "dirt";
    let cheeks = |w: f64, h: f64| smear(122.0, 392.0, w, h) + &smear(270.0, 408.0, w * 0.8, h);
    match person.marks.dirt_kind {
        Dirt::Soot => {
            let d = cheeks(36.0, 20.0)
                + &smear(232.0, 232.0, 40.0, 15.0)
                + &smear(196.0, 372.0, 15.0, 11.0);
            // On dark skin a light edge sets the grey apart.
            if lightness(person.skin) < 140.0 {
                let edge = cheeks(44.0, 27.0) + &smear(232.0, 232.0, 48.0, 22.0);
                fill(
                    svg,
                    surface,
                    name,
                    &edge,
                    Color::hex(0xb5a69a),
                    0.55 * amount,
                );
            }
            fill(svg, surface, name, &d, Color::hex(0x3a3436), 0.92 * amount);
        }
        Dirt::Flour => {
            let d = smear(122.0, 388.0, 24.0, 13.0)
                + &smear(166.0, 236.0, 34.0, 13.0)
                + &specks(person, 8, 11.0, [112.0, 204.0, 176.0, 44.0])
                + &specks(person, 3, 11.0, [96.0, 366.0, 48.0, 40.0])
                + &specks(person, 2, 11.0, [262.0, 376.0, 40.0, 40.0]);
            fill(svg, surface, name, &d, Color::hex(0xfbf7ec), 0.95 * amount);
        }
        Dirt::Clay => {
            let d = cheeks(38.0, 18.0)
                + &smear(226.0, 236.0, 30.0, 12.0)
                + &oval(172.0, 462.0, 11.0, 14.0)
                + &oval(292.0, 350.0, 10.0, 12.0)
                + &oval(150.0, 244.0, 10.0, 10.0);
            fill(svg, surface, name, &d, Color::hex(0x8d8272), amount);
        }
        Dirt::Sawdust => {
            let d = specks(person, 13, 12.0, [110.0, 200.0, 180.0, 48.0])
                + &specks(person, 5, 12.0, [92.0, 362.0, 52.0, 56.0])
                + &specks(person, 4, 12.0, [258.0, 368.0, 48.0, 56.0]);
            let color = if lightness(person.skin) > 140.0 {
                Color::hex(0x9c7434)
            } else {
                Color::hex(0xf2d08c)
            };
            fill(svg, surface, name, &d, color, amount);
        }
        Dirt::Ink => {
            let d = oval(126.0, 398.0, 17.0, 14.0)
                + &oval(252.0, 236.0, 12.0, 12.0)
                + &oval(146.0, 424.0, 8.0, 8.0);
            fill(svg, surface, name, &d, Color::hex(0x1f2f7a), amount);
        }
        Dirt::Soil => {
            let d = cheeks(34.0, 22.0) + &smear(272.0, 446.0, 30.0, 18.0);
            fill(svg, surface, name, &d, Color::hex(0x5c3a1e), 0.9 * amount);
        }
    }
}

/// What lies over the features but moves only with the head: the red nose and ears, and drops of water.
pub(super) fn draw_face(svg: &mut Svg, before: Node, ears: [Node; 2], person: &Person) {
    let marks = &person.marks;
    let group = svg.layer("g", "life", &[]);
    svg.before(before, &[group]);
    if marks.flush > 0.0 {
        let share = strength(marks.flush);
        let nose = oval(200.0, 374.0 + person.identity.nose_y, 21.0, 17.0);
        fill(
            svg,
            group,
            "flush-nose",
            &nose,
            red(person.skin),
            0.35 * share,
        );
        for ear in ears {
            for path in svg.all(ear, "path") {
                if svg.get(path, "fill") != Some("none") {
                    let tint = red(person.skin).0.map(f64::from);
                    svg.set(path, "fill", person.skin.mix(tint, 0.45));
                }
            }
        }
    }
    if marks.wet > 0.0 {
        let drops = [
            [142.0, 232.0],
            [262.0, 222.0],
            [112.0, 374.0],
            [282.0, 398.0],
            [216.0, 474.0],
            [126.0, 428.0],
        ];
        let share = strength(marks.wet);
        let [mut shade, mut water] = [String::new(), String::new()];
        for [x, y] in drops {
            let drop = |x: f64, y: f64| {
                format!(
                    "M{x} {} Q{} {} {x} {} Q{} {} {x} {} Z ",
                    y - 17.0,
                    x + 15.0,
                    y + 8.0,
                    y + 11.0,
                    x - 15.0,
                    y + 8.0,
                    y - 17.0
                )
            };
            shade += &drop(x + 3.0, y + 5.0);
            water += &drop(x, y);
        }
        fill(
            svg,
            group,
            "drop-shade",
            &shade,
            Color::hex(0x41505e),
            0.6 * share,
        );
        fill(svg, group, "drops", &water, Color::hex(0xe4f2fa), share);
    }
}

/// What lies over the hair: wet strings, flour and sawdust in the front of it.
pub(super) fn draw_hair(svg: &mut Svg, after: Node, person: &Person) {
    let marks = &person.marks;
    let group = svg.layer("g", "life-hair", &[]);
    svg.after(after, &[group]);
    let bare = matches!(
        person.cut,
        Cut::Shaved | Cut::Tonsure | Cut::Receding | Cut::Forelock
    );
    if marks.wet > 0.0 && !bare {
        // Strings stuck to the brow and the temples.
        let d = "M112 180 Q122 222 110 262 Q134 226 132 182 Z M150 168 Q154 204 170 236 Q174 196 172 170 Z M240 170 Q238 214 224 246 Q258 214 262 176 Z M92 210 Q76 280 92 338 Q100 270 110 216 Z M308 210 Q324 280 308 338 Q300 270 290 216 Z";
        fill(
            svg,
            group,
            "strings",
            d,
            person.hair_color,
            strength(marks.wet),
        );
    }
    let share = strength(marks.dirt);
    if share == 0.0 || bare || person.hat.is_some() {
        return;
    }
    let (color, count) = match marks.dirt_kind {
        Dirt::Flour => (Color::hex(0xfbf7ec), 18),
        Dirt::Sawdust => (Color::hex(0xf2d08c), 14),
        Dirt::Soot | Dirt::Clay | Dirt::Ink | Dirt::Soil => return,
    };
    let d = specks(person, count, 11.0, [115.0, 118.0, 170.0, 66.0]);
    fill(svg, group, "dust-in-hair", &d, color, share);
}

/// Flour and sawdust settle on the shoulders too.
pub(super) fn draw_shoulders(svg: &mut Svg, shirt: Node, person: &Person) {
    let share = strength(person.marks.dirt);
    let (name, color) = match person.marks.dirt_kind {
        Dirt::Flour => ("flour", Color::hex(0xfbf7ec)),
        Dirt::Sawdust => ("sawdust", Color::hex(0xf2d08c)),
        Dirt::Soot | Dirt::Clay | Dirt::Ink | Dirt::Soil => return,
    };
    if share > 0.0 {
        let d = specks(person, 17, 12.0, [40.0, 570.0, 320.0, 110.0]);
        fill(svg, shirt, name, &d, color, share);
    }
}
