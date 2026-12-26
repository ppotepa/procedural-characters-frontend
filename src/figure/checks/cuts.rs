//! The cuts of hair: where the hairline runs and where the locks lie.
use super::super::actor::{Action, Actor, Body};
use super::super::math::sub;
use super::super::person::{Cut, Feelings, Person};
use super::super::scalp::low;
use super::super::scene::Scene;
use super::super::style::Style;
use super::super::{build_figure, Seen};

#[test]
fn a_centre_part_leaves_no_bare_strip() {
    let brow = low(&Cut::CentrePart.hairdo(), 0.0);
    assert!(brow <= 44.0, "{brow}");
}

#[test]
fn short_hair_recedes_at_the_temples() {
    let low = |d| low(&Cut::Crop.hairdo(), d);
    let (temple, around) = (low(38.0), (low(20.0) + low(56.0)) / 2.0);
    assert!(temple >= around + 5.0, "{temple} over {around}");
}

/// The share of the points of the hair that lie before the cheeks and the jaw.
fn before_the_face(cut: Cut) -> f64 {
    let style = Style::PLAIN;
    let person = Person {
        hair: cut.hairdo(),
        ..Person::PLAIN
    };
    let feel = Feelings::default();
    let one = Actor::new(&style, &person, &feel, Action::Idle);
    let mut scene = Scene::new(0.8);
    let marks = build_figure(&mut scene, &one, 0.0, &Seen::default());
    let h = Body::new(&person, &style).h;
    let part = scene.parts.iter().position(|p| p == "hair");
    let mut points: Vec<usize> = (scene.triangles.iter())
        .filter(|t| Some(t.part as usize) == part)
        .flat_map(|t| t.of.map(|i| i as usize))
        .collect();
    points.sort_unstable();
    points.dedup();
    let before = points.iter().filter(|&&i| {
        let [x, y, z] = sub(scene.vertices[i].place(), marks.head).map(|v| v / h);
        z > 0.15 && x.abs() < 0.45 && (-0.6..=0.1).contains(&y)
    });
    before.count() as f64 / points.len() as f64
}

#[test]
fn long_hair_keeps_off_the_face() {
    for cut in [
        Cut::Long,
        Cut::Waves,
        Cut::CentrePart,
        Cut::Ringlets,
        Cut::Bob,
    ] {
        let share = before_the_face(cut);
        assert!(share < 0.05, "{cut:?}: {:.1}%", share * 100.0);
    }
}
