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

/// Half the width of the trunk within a band about a height, in trunk lengths above the hips.
fn half_width(person: &Person, y: f64) -> f64 {
    let scene = standing(person);
    let body = Body::new(person, &grown());
    let part = scene.parts.iter().position(|p| p == "trunk");
    let (mut least, mut most) = (f64::MAX, f64::MIN);
    for t in &scene.triangles {
        if Some(t.part as usize) != part {
            continue;
        }
        for i in t.of {
            let [x, high, _] = scene.vertices[i as usize].place();
            if (high - body.hip_y - y * body.trunk).abs() < 0.04 * body.trunk {
                (least, most) = (least.min(x), most.max(x));
            }
        }
    }
    assert!(most > least, "no trunk at {y}");
    (most - least) / 2.0
}

#[test]
fn a_narrow_waist_is_narrower_at_the_waist_only() {
    let narrow = Person {
        waist: 0.8,
        ..Person::PLAIN
    };
    let share = |y| half_width(&narrow, y) / half_width(&Person::PLAIN, y);
    let (waist, hips) = (share(0.2), share(-0.22));
    assert!((0.78..=0.9).contains(&waist), "waist {waist}");
    assert!((0.97..=1.03).contains(&hips), "hips {hips}");
}

#[test]
fn an_old_person_is_a_little_smaller_and_narrower() {
    let at = |age| Person {
        age,
        ..Person::PLAIN
    };
    let (old, young) = (at(80.0), at(30.0));
    let size = old.size() / young.size();
    let broad = Body::new(&old, &grown()).broad / Body::new(&young, &grown()).broad;
    assert!((0.96..=0.98).contains(&size), "size {size}");
    assert!((0.94..=0.96).contains(&broad), "broad {broad}");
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
