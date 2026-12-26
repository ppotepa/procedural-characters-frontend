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
fn shoulder_joints_are_under_two_heads_apart() {
    let body = Body::new(&Person::PLAIN, &grown());
    let apart = 2.0 * body.socket(1.0)[0] / body.h;
    assert!((1.65..=1.75).contains(&apart), "{apart} heads");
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

/// The highest place of the trunk in a narrow band beside its middle, at `x` across.
fn top_over(scene: &Scene, x: f64) -> f64 {
    let part = scene.parts.iter().position(|p| p == "trunk");
    let mut top = f64::MIN;
    for t in scene.triangles.iter().filter(|t| Some(t.part as usize) == part) {
        let p = t.of.map(|i| scene.vertices[i as usize].place());
        for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
            let s = (x - a[0]) / (b[0] - a[0]);
            if (0.0..=1.0).contains(&s) {
                top = top.max(a[1] + (b[1] - a[1]) * s);
            }
        }
    }
    top
}

#[test]
fn the_shoulder_slopes_evenly_from_the_neck() {
    let style = grown();
    let body = Body::new(&Person::PLAIN, &style);
    let scene = standing(&Person::PLAIN);
    // outside the collar, which stands round the neck, and inside the point of the shoulder
    let (near, far) = (0.55 * body.socket(1.0)[0], 0.8 * body.socket(1.0)[0]);
    // from the middle of the body as it stands, which is not always where x is 0: by its neck, on both sides
    let neck = scene.parts.iter().position(|p| p == "neck");
    let across: Vec<f64> = scene
        .triangles
        .iter()
        .filter(|t| Some(t.part as usize) == neck)
        .flat_map(|t| t.of.map(|i| scene.vertices[i as usize].place()[0]))
        .collect();
    let mid = across.iter().sum::<f64>() / across.len() as f64;
    let sides = [-1.0, 1.0].map(|s| {
        let of = |x: f64| top_over(&scene, mid + s * x);
        let (a, b, between) = (of(near), of(far), of((near + far) / 2.0));
        println!("side {s}: mid {mid:.4}, near {near:.4} {a:.4}, far {far:.4} {b:.4}");
        let slope = (a - b).atan2(far - near).to_degrees();
        [slope, (a + b) / 2.0 - between]
    });
    // a habit of one's own lowers one shoulder a little and lifts the other: both slope, and together as people's do
    assert!(sides.iter().all(|s| (18.0..=33.0).contains(&s[0])), "{sides:?}");
    let slope = (sides[0][0] + sides[1][0]) / 2.0;
    assert!((21.0..=29.0).contains(&slope), "{slope} degrees");
    // and not hollow between the two
    let under = sides[0][1].max(sides[1][1]);
    assert!(under < 0.003, "hollow by {under} of the height");
}

#[test]
fn build_moves_the_shoulder_joints_by_little() {
    let style = grown();
    let of = |build| {
        Body::new(
            &Person {
                build,
                ..Person::PLAIN
            },
            &style,
        )
    };
    let (slight, usual, stocky) = (of(0.86), of(1.0), of(1.24));
    for body in [slight, stocky] {
        let share = body.socket(1.0)[0] / usual.socket(1.0)[0];
        assert!((0.939..=1.061).contains(&share), "{share}");
    }
    assert!(stocky.w > 1.2, "the flesh still grows: {}", stocky.w);
    let as_before = Style {
        bones: 0.5,
        ..style.clone()
    };
    let old = Body::new(
        &Person {
            build: 1.24,
            ..Person::PLAIN
        },
        &as_before,
    );
    assert_eq!(old.frame, old.w);
}

#[test]
fn the_neck_is_as_thick_as_a_neck_and_leans_forward() {
    // with no habit of one's own, which would turn the head
    let style = Style {
        manner: 0.0,
        vary: 0.0,
        ..grown()
    };
    let (person, feel) = (Person::PLAIN, Feelings::default());
    let one = Actor::new(&style, &person, &feel, Action::Idle);
    let mut scene = Scene::new(0.8);
    build_figure(&mut scene, &one, 0.0, &Seen::default());
    let body = Body::new(&Person::PLAIN, &grown());
    let part = scene.parts.iter().position(|p| p == "neck");
    let points: Vec<_> = scene
        .triangles
        .iter()
        .filter(|t| Some(t.part as usize) == part)
        .flat_map(|t| t.of.map(|i| &scene.vertices[i as usize]))
        .map(|v| (v.on[1], v.place()))
        .collect();
    // the rings of the tube, by how far along the neck each of them is
    let ring = |at: f32| {
        let off = |v: f32| (v - at).abs();
        let near = points.iter().map(|p| p.0).min_by(|a, b| off(*a).total_cmp(&off(*b)));
        let near = near.expect("a neck");
        let of: Vec<_> = points.iter().filter(|p| p.0 == near).map(|p| p.1).collect();
        let span = |a: usize| {
            of.iter().fold([f64::MAX, f64::MIN], |s, p| [s[0].min(p[a]), s[1].max(p[a])])
        };
        [span(0), span(1), span(2)]
    };
    let middle = |s: [f64; 2]| (s[0] + s[1]) / 2.0;
    let half = ring(0.6)[0];
    let thick = (half[1] - half[0]) / (2.0 * 0.352 * body.h);
    assert!((0.7..=1.0).contains(&thick), "{thick} of the head");
    let (low, high) = (ring(0.0), ring(1.0));
    let lean = (middle(high[2]) - middle(low[2]))
        .atan2(middle(high[1]) - middle(low[1]))
        .to_degrees();
    assert!((6.0..=14.0).contains(&lean), "{lean} degrees forward");
}
