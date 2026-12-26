use super::actor::{Action, Actor, Body, Passing};
use super::math::{len, rx, sub};
use super::person::{
    Bearing, Bond, Carry, Cut, Feelings, Hat, Held, Outfit, Over, Person, Wound, WoundPart,
};
use super::picture::{Frame, Marks, Painter};
use super::pose::{Pose, Skeleton, L, LEG, R};
use super::scene::{Scene, Sheet, Stuff};
use super::style::{is_of_shape, ready, shapes, Edges, Kind, Style, Styles, Value, View};
use super::{paint, pair::pair_up, Seen, Settings};

#[test]
fn the_two_views_are_set_apart_and_share_what_they_follow() {
    let mut styles = Styles::default();
    let both = |s: &Styles| (s.style(View::Portrait), s.style(View::Figure));
    let (portrait, figure) = both(&styles);
    assert_ne!(portrait.heads, figure.heads);
    let mut drawn = ready().remove(5);
    drawn.name = "ours".into();
    drawn.set.push(("tones".into(), Value::Number(7.0)));
    styles.profiles.push(drawn);
    let mut built = shapes().remove(5);
    built.name = "ours".into();
    built.set.push(("heads".into(), Value::Number(5.0)));
    styles.shapes.push(built);
    for view in [&mut styles.portrait, &mut styles.figure] {
        (view.profile, view.shape) = ("ours".into(), "ours".into());
    }
    let flat = ("kind".into(), Value::Word("2d".into()));
    styles.figure.own.push(flat);
    let (portrait, figure) = both(&styles);
    assert_eq!((portrait.heads, figure.heads), (5.0, 5.0));
    assert_eq!((portrait.tones, figure.tones), (7.0, 7.0));
    assert_eq!((portrait.kind, figure.kind), (Kind::Solid, Kind::Flat));
    assert_eq!((portrait.directions, figure.directions), (0, 8));
}

#[test]
fn every_ready_profile_holds_only_known_values_of_its_list() {
    for (list, of_shape) in [(ready(), false), (shapes(), true)] {
        for profile in list {
            let mut style = Style::PLAIN;
            for (name, value) in &profile.set {
                assert!(style.put(name, value), "{}: {name}", profile.name);
                assert_eq!(is_of_shape(name), of_shape, "{}: {name}", profile.name);
            }
            assert_eq!(profile.style(1.0), style, "{}", profile.name);
            assert_eq!(profile.style(0.0), Style::PLAIN, "{}", profile.name);
        }
    }
    let mut style = Style::PLAIN;
    assert!(
        !style.put("heads", &Value::Number(99.0)) && !style.put("nothing", &Value::Number(1.0))
    );
    assert_eq!(style, Style::PLAIN);
}

#[test]
fn a_child_steps_faster_and_an_old_person_slower_and_a_calling_shows() {
    let (style, calm) = (Style::PLAIN, Feelings::default());
    let walker = |age: f64, bearing: Bearing| {
        let person = Person {
            age,
            bearing,
            ..Person::PLAIN
        };
        let who = Actor::new(&style, &person, &calm, Action::Walk);
        (super::tempo_of(&who), super::stride_of(&who), who.manner())
    };
    let [child, grown, old] = [6.0, 30.0, 80.0].map(|age| walker(age, Bearing::Plain));
    assert!(child.0 > grown.0 && grown.0 > old.0 && grown.1 > old.1);
    assert!(child.2.bounce > grown.2.bounce && grown.2.swing > old.2.swing);
    let guard = walker(30.0, Bearing::Guard);
    let scholar = walker(30.0, Bearing::Scholar);
    assert!(guard.1 > grown.1 && scholar.1 < grown.1);
    // the same for all who are to move alike
    let even = Style {
        manner: 0.0,
        ..Style::PLAIN
    };
    let who = Person {
        age: 6.0,
        bearing: Bearing::Labourer,
        ..Person::PLAIN
    };
    let who = Actor::new(&even, &who, &calm, Action::Walk).manner();
    assert_eq!((who.tempo, who.swing, who.back), (0.0, 1.0, 0.0));
}

#[test]
fn bones_keep_their_length() {
    let body = Body::new(&Person::PLAIN, &Style::PLAIN);
    let mut pose = Pose::REST;
    pose.foot[L] = [0.0, 0.3, 0.4, 0.2];
    pose.grip[R] = Some([-0.1, 0.7, 0.25]);
    let s = Skeleton::new(&body, &pose, &rx(0.2));
    let long = |a, b| len(sub(a, b));
    for n in [L, R] {
        assert!((long(s.j.shoulder[n], s.j.elbow[n]) - 0.178 * body.k).abs() < 1e-9);
        assert!((long(s.j.elbow[n], s.j.hand[n]) - 0.158 * body.k).abs() < 1e-9);
        let (thigh, shin) = (
            long(s.j.hip[n], s.j.knee[n]),
            long(s.j.knee[n], s.j.foot[n]),
        );
        assert!((thigh - shin).abs() < 1e-9 && thigh < LEG * body.leg * 1.031);
    }
    let held = super::math::app(&rx(0.2), [-0.1, 0.7, 0.25]);
    assert!(long(s.j.hand[R], held) < 1e-9);
}

#[test]
fn a_ball_is_round_and_flat_only_without_light() {
    let mut scene = Scene::new(1.0);
    let red = scene.material([200.0, 40.0, 40.0], Stuff::Cloth, None);
    scene.ball(
        "ball",
        red,
        [0.0, 0.5, 0.0],
        &rx(0.0),
        [0.3; 3],
        2.0,
        24.0,
        32.0,
    );
    assert!(
        scene.surf("none", red, &Sheet::new(2.0, 3.0), |_, _, _, _| [
            0.0, 0.5, -1.0
        ]) > 0
    );
    let marks = Marks {
        head: [0.0; 3],
        shoulders: [[0.0; 3]; 2],
        thick: 1.0,
    };
    let frame = Frame {
        width: 64,
        height: 64,
        under: 6,
        tall: 48.0,
        close: None,
    };
    let tones = |style: &Style| {
        let picture = Painter::default().paint(&scene, &[marks], style, frame);
        assert_eq!(picture.rgba[3], 0);
        let mut seen: Vec<_> = picture
            .rgba
            .chunks(4)
            .filter(|p| p[3] > 0)
            .map(|p| [p[0], p[1], p[2]])
            .collect();
        assert!((600..900).contains(&seen.len()), "{}", seen.len());
        seen.sort_unstable();
        seen.dedup();
        seen.len()
    };
    let mut style = Style::PLAIN;
    assert!(tones(&style) > 4);
    (style.kind, style.edges) = (Kind::Flat, Edges::Outer);
    // the colour and the line round it
    assert_eq!(tones(&style), 2);
}

fn picture(who: &[Actor], close: bool) -> Vec<u8> {
    let frame = Frame {
        width: 72,
        height: 68,
        under: 7,
        tall: 48.0,
        close: close.then_some(0.5),
    };
    let seen = Seen {
        yaw: 30.0,
        pitch: 14.0,
    };
    paint(&mut Painter::default(), who, 2.5, &seen, frame)
        .expect("somebody to draw")
        .rgba
}
fn covered(rgba: &[u8]) -> usize {
    rgba.chunks(4).filter(|p| p[3] > 0).count()
}

/// Every kind of thing on a person is drawn once, with every action, and none leaves the body out.
#[test]
fn every_kind_is_drawn() {
    let style = ready()[1].style(1.0);
    let calm = Feelings::default();
    let hurt = Feelings {
        anger: 80.0,
        tired: 60.0,
        wounds: vec![Wound {
            part: WoundPart::Leg,
            right: true,
            depth: 2,
        }],
        ..Feelings::default()
    };
    for i in 0..Cut::ALL.len() {
        let mut person = Person::someone(i as u32 + 1);
        person.hair = Cut::ALL[i].hairdo();
        person.hat = Hat::ALL[i % Hat::ALL.len()];
        person.outfit = Outfit::ALL[i % Outfit::ALL.len()];
        person.over = Over::ALL[i % Over::ALL.len()];
        person.carry = Carry::ALL[i % Carry::ALL.len()];
        person.bandage = i % 4 == 0;
        let feel = if i % 3 == 0 { &hurt } else { &calm };
        let mut who = Actor::new(&style, &person, feel, Action::ALL[i % Action::ALL.len()]);
        (who.phase, who.talk) = (0.1 * (i % 10) as f64, i % 5 == 0);
        let drawn = covered(&picture(&[who], false));
        assert!(
            (350..2200).contains(&drawn),
            "{i}: {drawn} points of {person:?}"
        );
    }
}

#[test]
fn the_same_moment_gives_the_same_picture() {
    let style = Style::PLAIN;
    let (person, feel) = (Person::someone(7), Feelings::default());
    let mut who = Actor::new(&style, &person, &feel, Action::Run);
    who.phase = 0.4;
    let later = who.after(0.2);
    let first = picture(&[who.clone()], true);
    assert_eq!(first, picture(&[who], true));
    assert_ne!(first, picture(&[later], true));
}

#[test]
fn two_people_stand_beside_each_other() {
    let style = Style::PLAIN;
    let (one, two, feel) = (Person::someone(3), Person::someone(4), Feelings::default());
    let (a, b) = (
        Actor::new(&style, &one, &feel, Action::Idle),
        Actor::new(&style, &two, &feel, Action::Idle),
    );
    let friends = Bond {
        liking: 90.0,
        trust: 90.0,
        familiarity: 90.0,
        ..Bond::default()
    };
    let far = |bond: Bond| {
        let [a, b] = pair_up(&a, &b, bond, bond, 1.0);
        assert!(
            covered(&picture(&[a.clone(), b.clone()], false))
                > covered(&picture(std::slice::from_ref(&a), false))
        );
        b.at.expect("a place")[0] - a.at.expect("a place")[0]
    };
    assert!(
        far(friends)
            < far(Bond {
                fear: 90.0,
                liking: -60.0,
                ..Bond::default()
            })
    );
}

#[test]
fn a_walker_does_not_slide() {
    let (style, person, feel) = (Style::PLAIN, Person::someone(12), Feelings::default());
    let body = Body::new(&person, &style);
    let mut who = Actor::new(&style, &person, &feel, Action::Walk);
    who.cycle = 3.0;
    let place = |phase: f64| {
        let now = who.when(3.0 + phase);
        let k = Skeleton::new(&body, &now.pose(1.0), &rx(0.0));
        k.tread[R][2] + super::travel(&now, now.time())
    };
    // the right foot lands at the beginning of a cycle and stands for more than half of it
    let first = place(0.12);
    for i in 1..8 {
        let slid = (place(0.12 + 0.04 * f64::from(i)) - first).abs();
        assert!(slid < 2e-3, "{slid}");
    }
}

#[test]
fn measures_of_hair_and_beard_come_back_from_text() {
    use super::person::{Beard, Brows, Front, Hairdo, Moustache, Tie, Whiskers};
    let mut settings = Settings::default();
    settings.person.brows = Brows {
        arch: 0.03,
        apart: 0.0,
        bushy: 0.5,
        ..Brows::PLAIN
    };
    settings.person.hair = Hairdo {
        top: 0.4,
        sides: 0.05,
        front: Front::Quiff,
        hem: Some(-0.1),
        side: -1.0,
        tie: Tie::Bun,
        fade: 12.0,
        sheen: 1.6,
        tips: 0.2,
        salt: 0.7,
        ropes: 0.5,
        band: 0.03,
        parting: 0.01,
        ..Cut::Bob.hairdo()
    };
    settings.person.whiskers = Whiskers {
        lip: 1.2,
        moustache: Moustache::Handlebar,
        droop: -0.04,
        chin: 0.3,
        join: 0.25,
        grey: 0.4,
        flare: 0.3,
        curl: 0.4,
        plaits: 2,
        ..Whiskers::NONE
    };
    let mut again = Settings::default();
    assert_eq!(again.read(&settings.write()), Some(Vec::new()));
    assert_eq!(again, settings);
    // a name, and one measure set over it; what is unknown or out of range is left out and named
    let one = r#"{"person":{"cut":"bob","hair":{"top":0.3,"nothing":1},"beard":"full","whiskers":{"chin":9},"brows":{"thick":1.5,"arch":1}}}"#;
    let left = again.read(one).expect("it is JSON");
    assert_eq!(
        left,
        [
            "person.hair.nothing",
            "person.whiskers.chin",
            "person.brows.arch"
        ]
    );
    assert_eq!(again.person.brows.thick, 1.5);
    assert_eq!(
        again.person.hair,
        Hairdo {
            top: 0.3,
            ..Cut::Bob.hairdo()
        }
    );
    assert_eq!(again.person.whiskers, Beard::Full.whiskers());
    // every cut and beard with a name has measures of its own, and is written as its name
    for cut in Cut::ALL {
        assert_eq!(Cut::of(&cut.hairdo()), Some(*cut));
    }
    for beard in Beard::ALL {
        assert_eq!(Beard::of(&beard.whiskers()), Some(*beard));
    }
}

#[test]
fn settings_come_back_from_text() {
    let mut settings = Settings::default();
    settings
        .styles
        .figure
        .own
        .push(("heads".into(), Value::Number(4.5)));
    settings.other = Some((
        Person::someone(9),
        Feelings {
            fear: 40.0,
            ..Feelings::default()
        },
    ));
    let mut again = Settings::default();
    assert_eq!(again.read(&settings.write()), Some(Vec::new()));
    assert_eq!(again, settings);
    let bad = r#"{"portrait":{"profile":"nothing"},"feel":{"fear":900,"cold":20}}"#;
    assert_eq!(again.read(bad).map(|left| left.len()), Some(2));
    assert_eq!((again.feel.fear, again.feel.cold), (0.0, 20.0));
}

/// The lowest and the highest point of a drawn figure, in heights of a grown person.
fn reach_of(person: &Person, action: Action, phase: f64) -> [f64; 2] {
    let (style, calm) = (Style::PLAIN, Feelings::default());
    let mut who = Actor::new(&style, person, &calm, action);
    who.phase = phase;
    let mut scene = Scene::new(0.8);
    super::build_figure(&mut scene, &who, 1.0, &Seen::default());
    let ys = scene.vertices.iter().map(|v| v.place()[1]);
    ys.fold([9.0, -9.0], |[low, high], y| [low.min(y), high.max(y)])
}

#[test]
fn who_lies_rests_on_the_ground() {
    for n in [1, 4, 9, 13] {
        let person = Person::someone(n);
        for action in [Action::Sleep, Action::Death] {
            let [low, high] = reach_of(&person, action, 0.4);
            assert!(low.abs() < 0.02, "{n} {action:?}: lowest at {low}");
            assert!(high < 0.45, "{n} {action:?}: highest at {high}");
        }
    }
}

#[test]
fn a_child_is_smaller_and_has_a_larger_head_for_its_height() {
    let mut person = Person {
        hat: Hat::None,
        ..Person::PLAIN
    };
    let mut last = (0.0, 9.0);
    for age in [4.0, 8.0, 12.0, 30.0] {
        person.age = age;
        let [_, high] = reach_of(&person, Action::Idle, 0.2);
        let head = Body::new(&person, &Style::PLAIN).h;
        assert!(high > last.0 && head < last.1, "{age}: {high}, {head}");
        last = (high, head);
    }
}

#[test]
fn a_fall_begins_and_ends_where_the_two_poses_are() {
    let (style, calm, person) = (Style::PLAIN, Feelings::default(), Person::someone(9));
    let was = Actor::new(&style, &person, &calm, Action::Hit);
    let now = Actor::new(&style, &person, &calm, Action::Death);
    let (from, to) = (was.pose(1.0), now.pose(1.0));
    let at = |t: f64| super::pass_over(&now, &was, 1.0, &from, &to, t).down();
    assert_eq!((at(0.0), at(1.0)), (0.0, 1.0));
    assert!((1..20).all(|i| at(f64::from(i) / 20.0) >= at(f64::from(i - 1) / 20.0)));
}

#[test]
fn what_is_held_is_drawn_until_a_work_calls_for_a_tool() {
    let (style, calm) = (Style::PLAIN, Feelings::default());
    let count = |held: Held, action: Action| {
        let person = Person {
            held,
            ..Person::PLAIN
        };
        let who = Actor::new(&style, &person, &calm, action);
        let mut scene = Scene::new(0.8);
        super::build_figure(&mut scene, &who, 1.0, &Seen::default());
        scene.vertices.len()
    };
    for &held in &Held::ALL[1..] {
        for action in [Action::Idle, Action::Walk, Action::Strike, Action::Defend] {
            assert!(
                count(held, action) > count(Held::None, action),
                "{held:?} {action:?}"
            );
        }
        for action in [Action::Hammer, Action::Sleep] {
            assert_eq!(
                count(held, action),
                count(Held::None, action),
                "{held:?} {action:?}"
            );
        }
    }
}

#[test]
fn a_person_on_the_way_from_one_action_to_another_begins_and_ends_with_them() {
    let (style, calm, person) = (Style::PLAIN, Feelings::default(), Person::someone(4));
    let was = Actor::new(&style, &person, &calm, Action::Idle);
    let now = Actor::new(&style, &person, &calm, Action::Hammer);
    let at = |share: f64| {
        let from = Some(Passing {
            was: Box::new(was.clone()),
            share,
        });
        Actor {
            from,
            ..now.clone()
        }
        .pose(1.0)
    };
    assert_eq!((at(0.0), at(1.0)), (was.pose(1.0), now.pose(1.0)));
    assert_ne!(at(0.5), at(0.0));
}

/// A hairdo on the way to another is itself at the start, has the other's measures at the end, and lies between the two
/// all the way: so does a beard.
#[test]
fn a_cut_on_the_way_to_another_lies_between_the_two() {
    use super::person::Beard;
    let between = |a: f64, b: f64, x: f64| x >= a.min(b) - 1e-12 && x <= a.max(b) + 1e-12;
    for (n, cut) in Cut::ALL.iter().enumerate() {
        let (own, other) = (
            cut.hairdo(),
            Cut::ALL[(n * 7 + 3) % Cut::ALL.len()].hairdo(),
        );
        assert_eq!(own.toward(&other, 0.0), own, "{cut:?}");
        let end = own.toward(&other, 1.0);
        for (x, y) in [
            (end.top, other.top),
            (end.sides, other.sides),
            (end.back, other.back),
            (end.gone, other.gone),
        ] {
            assert!((x - y).abs() < 1e-9, "{cut:?}: {x} for {y}");
        }
        assert_eq!(
            (end.run, end.front, end.tie, end.shave, end.ends, end.side),
            (own.run, own.front, own.tie, own.shave, own.ends, own.side)
        );
        for step in 1..8 {
            let at = own.toward(&other, f64::from(step) / 8.0);
            for (a, b, x) in [
                (own.top, other.top, at.top),
                (own.sides, other.sides, at.sides),
                (own.back, other.back, at.back),
                (own.gone, other.gone, at.gone),
                (own.curl, other.curl, at.curl),
                (own.lift, other.lift, at.lift),
                (own.tail, other.tail, at.tail),
                (own.tie_at, other.tie_at, at.tie_at),
                (own.brow, other.brow, at.brow),
            ] {
                assert!(between(a, b, x), "{cut:?} {step}: {x} of {a}..{b}");
            }
            // what belongs to a choice the other did not make is kept
            if own.tie != other.tie {
                assert_eq!((at.tail, at.tie_at), (own.tail, own.tie_at), "{cut:?}");
            }
        }
    }
    for (n, beard) in Beard::ALL.iter().enumerate() {
        let (own, other) = (
            beard.whiskers(),
            Beard::ALL[(n * 5 + 2) % Beard::ALL.len()].whiskers(),
        );
        assert_eq!(own.toward(&other, 0.0), own, "{beard:?}");
        for step in 0..=8 {
            let at = own.toward(&other, f64::from(step) / 8.0);
            assert_eq!(
                at.lip > 0.0,
                own.lip > 0.0,
                "{beard:?}: a moustache neither comes nor goes"
            );
            assert!(
                between(own.chin, other.chin, at.chin)
                    && between(own.cheeks, other.cheeks, at.cheeks)
            );
            assert_eq!(
                (at.moustache, at.outline, at.plaits),
                (own.moustache, own.outline, own.plaits)
            );
        }
    }
}
