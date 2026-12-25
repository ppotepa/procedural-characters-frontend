//! The measures of a body: its height, its shoulders, its neck, its waist.
use super::super::actor::{Action, Actor, Body};
use super::super::person::{Feelings, Person};
use super::super::scene::Scene;
use super::super::style::Style;
use super::super::{build_figure, Seen};

fn grown() -> Style {
    Style {
        heads: 7.5,
        ..Style::PLAIN
    }
}

/// A person as they stand, put into a scene.
fn standing(person: &Person) -> Scene {
    let (style, feel) = (grown(), Feelings::default());
    let one = Actor::new(&style, person, &feel, Action::Idle);
    let mut scene = Scene::new(0.8);
    build_figure(&mut scene, &one, 0.0, &Seen::default());
    scene
}

#[test]
fn shoulder_joints_are_a_head_and_a_half_apart() {
    let body = Body::new(&Person::PLAIN, &grown());
    let apart = 2.0 * body.socket(1.0)[0] / body.h;
    assert!((1.45..=1.65).contains(&apart), "{apart} heads");
}

#[test]
fn a_shorter_person_is_drawn_smaller() {
    let top = |height| {
        let scene = standing(&Person {
            height,
            ..Person::PLAIN
        });
        scene
            .vertices
            .iter()
            .fold(0.0, |top: f64, v| top.max(v.place()[1]))
    };
    let share = top(0.9) / top(1.0);
    assert!((0.89..=0.91).contains(&share), "{share}");
}
