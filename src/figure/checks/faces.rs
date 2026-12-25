//! What is painted on a face: the eyes, the mouth, the nose.
use super::super::actor::{Action, Actor};
use super::super::face::lips;
use super::super::person::{Eyes, Feelings, Mouth, Person};
use super::super::scene::{Hit, Scene, Stuff};
use super::super::style::Style;
use super::super::{build_figure, Seen};

/// The game's style, as far as the head goes.
const STYLE: Style = Style {
    heads: 7.5,
    relief: 1.1,
    ..Style::PLAIN
};

#[test]
fn a_face_at_rest_shows_no_white_over_the_iris() {
    let feel = Feelings::default();
    for &eyes in Eyes::ALL {
        let person = Person {
            eyes,
            ..Person::PLAIN
        };
        let one = Actor::new(&STYLE, &person, &feel, Action::Idle);
        let mut scene = Scene::new(0.8);
        build_figure(&mut scene, &one, 0.0, &Seen::default());
        let part = scene.parts.iter().position(|p| p == "head");
        let skin = scene
            .triangles
            .iter()
            .filter(|t| Some(t.part as usize) == part)
            .find_map(|t| scene.materials[t.mat as usize].drawing.as_ref())
            .expect("a face is painted on the head");
        // the materials of the eye are told apart by their weight and stuff
        let at = |u: f64, y: f64| {
            let mut hit = Hit {
                mat: usize::MAX,
                light: 0.0,
            };
            skin(u, y, &mut hit);
            scene
                .materials
                .get(hit.mat)
                .map(|m| (m.weight, m.stuff))
        };
        let iris = Some((2.2, Stuff::Leather));
        let white = Some((1.5, Stuff::Skin));
        let lash = Some((1.7, Stuff::Cloth));
        let mut seen = Vec::new();
        for i in 40..160 {
            for j in -120..60 {
                let (u, y) = (f64::from(i) * 0.25, f64::from(j) * 0.001);
                if at(u, y) == iris {
                    seen.push((u, y));
                }
            }
        }
        assert!(!seen.is_empty(), "no iris is seen with {eyes:?} eyes");
        let count = seen.len() as f64;
        let u = seen.iter().map(|p| p.0).sum::<f64>() / count;
        let mut y = seen.iter().map(|p| p.1).sum::<f64>() / count;
        while at(u, y) != lash {
            assert!(at(u, y) != white, "{eyes:?} eyes show white at {y:.3}");
            y += 0.0005;
            assert!(y < 0.1, "no lid over {eyes:?} eyes");
        }
    }
}

#[test]
fn the_mouth_is_as_wide_as_the_eyes_are_apart() {
    // the eyes stand 0.168 to each side of the middle
    let share = lips(Mouth::Plain)[0] / 0.168;
    assert!((0.75..=0.95).contains(&share), "{share:.2}");
}
