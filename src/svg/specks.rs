//! Specks on the face: the grain of the paint and freckles.
use super::dom::{Node, Svg};
use crate::character::{random_source, Person};
use std::fmt::Write;

/// A fixed field of specks, the same for everyone.
pub(super) fn grain_path() -> String {
    let mut state = 193_u32;
    let mut sample = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(state) / 4_294_967_296.0
    };
    let mut d = String::new();
    for _ in 0..360 {
        let x = (50.0 + sample() * 300.0).round();
        let y = (100.0 + sample() * 400.0).round();
        let size = if sample() < 0.76 { 2 } else { 4 };
        let _ = write!(d, "M{x} {y}h{size}v{size}h-{size}z");
    }
    d
}

pub(super) fn add_freckles(svg: &mut Svg, surface: Node, person: &Person) {
    let mut random = random_source(&format!("freckles/{}", person.identity.phase));
    let mut dots: [Vec<String>; 3] = Default::default();
    for sign in [-1.0, 1.0] {
        let count = 18 + (random.next() * 27.0) as usize;
        for i in 0..count {
            let distance = if i < 6 {
                random.next() * 48.0
            } else {
                38.0 + (random.next() + random.next()) * 35.0
            };
            let x = 200.0 + sign * distance;
            let y = 349.0
                + person.identity.eye_y * 0.55
                + (random.next() + random.next() - 1.0) * 31.0
                + distance * 0.15;
            let r = 0.65 + random.next().powi(2) * 1.85;
            dots[(random.next() * 3.0) as usize]
                .push(format!("M{x:.1} {y:.1}a{r:.2} {r:.2} 0 1 0 .1 0Z"));
        }
    }
    let marks = svg.layer("g", "freckles", &[]);
    for (i, paths) in dots.iter().enumerate() {
        svg.add(
            marks,
            "path",
            &[
                ("d", &paths.join(" ")),
                ("fill", &"#54261c"),
                ("opacity", &(0.105 + i as f64 * 0.066)),
            ],
        );
    }
    svg.append(surface, &[marks]);
}
