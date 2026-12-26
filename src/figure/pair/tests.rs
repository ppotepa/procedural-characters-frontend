use super::super::actor::{Action, Actor, Body};
use super::super::math::{len, rx, sub};
use super::super::person::{Bond, Feelings, Held, Person};
use super::super::pose::{Skeleton, L, R};
use super::super::style::Style;
use super::{facing, pair_at, pair_up, seen, toward};

/// What the first holds toward the second in some scenes: nothing, friendship, fear, a grudge, hostility.
fn ties() -> [Bond; 5] {
    let plain = Bond::default();
    [
        plain,
        Bond {
            familiarity: 90.0,
            liking: 90.0,
            trust: 90.0,
            ..plain
        },
        Bond {
            fear: 90.0,
            ..plain
        },
        Bond {
            resentment: 80.0,
            liking: -40.0,
            ..plain
        },
        Bond {
            hostility: 90.0,
            ..plain
        },
    ]
}

/// The gap that `pair_up` gives two.
fn chosen(two: &[Actor; 2]) -> f64 {
    let [a, b] = [&two[0], &two[1]].map(|one| one.at.expect("a place")[0]);
    b - a
}

#[test]
fn two_who_stay_have_the_turns_of_two_who_are_placed() {
    let (style, feel) = (Style::PLAIN, Feelings::default());
    for (i, bond) in ties().into_iter().enumerate() {
        let persons = [1, 2].map(|n| Person {
            held: Held::None,
            ..Person::someone(n + 2 * i as u32)
        });
        let [a, b] = [&persons[0], &persons[1]].map(|p| Actor::new(&style, p, &feel, Action::Idle));
        let placed = pair_up(&a, &b, bond, Bond::default(), 0.0);
        let gap = chosen(&placed);
        let stay = |gap: f64| pair_at(&a, &b, bond, Bond::default(), gap);
        let near = stay(gap).expect("there is room at the gap they choose");
        for (one, other) in near.iter().zip(&placed) {
            assert_eq!((one.turn, one.at), (other.turn, other.at));
            assert_eq!(one.pose(1.3), other.pose(1.3), "tie {i}");
        }
        let far = stay(gap + 0.5).expect("there is room farther off");
        assert!((chosen(&far) - gap - 0.5).abs() < 1e-12);
        assert!(far.iter().all(|one| one.partner.as_ref().unwrap().quiet));
        assert!(near.iter().all(|one| !one.partner.as_ref().unwrap().quiet));
        assert!(stay(0.2).is_none(), "nobody stands in another");
    }
}

#[test]
fn a_blade_in_the_hand_needs_more_room() {
    let (style, feel) = (Style::PLAIN, Feelings::default());
    let one = Person {
        held: Held::Knife,
        ..Person::someone(3)
    };
    let two = Person {
        held: Held::None,
        ..Person::someone(4)
    };
    let [a, b] = [&one, &two].map(|p| Actor::new(&style, p, &feel, Action::Idle));
    let bond = Bond::default();
    assert!(pair_at(&b, &b, bond, bond, 0.5).is_some());
    assert!(
        pair_at(&a, &b, bond, bond, 0.5).is_none() && pair_at(&b, &a, bond, bond, 0.5).is_none()
    );
    assert!(pair_at(&a, &b, bond, bond, 0.65).is_some());
}

#[test]
fn who_goes_works_or_lies_is_in_no_pair() {
    let (style, feel) = (Style::PLAIN, Feelings::default());
    let (one, two) = (Person::someone(3), Person::someone(4));
    let still = Actor::new(&style, &one, &feel, Action::Listen);
    for &action in Action::ALL {
        let other = Actor::new(&style, &two, &feel, action);
        let free = matches!(
            action,
            Action::Idle | Action::Listen | Action::Hit | Action::Stunned
        );
        let bond = Bond::default();
        assert_eq!(
            pair_at(&still, &other, bond, bond, 0.9).is_some(),
            free,
            "{action:?}"
        );
        assert_eq!(
            pair_at(&other, &still, bond, bond, 0.9).is_some(),
            free,
            "{action:?}"
        );
    }
}

/// Friends who stand too far to touch at ease keep their hands to themselves; near ones touch in some moments.
#[test]
fn hands_meet_only_where_the_gap_lets_them() {
    let (style, feel) = (Style::PLAIN, Feelings::default());
    let persons = [5, 6].map(|n| Person {
        held: Held::None,
        ..Person::someone(n)
    });
    let [a, b] = [&persons[0], &persons[1]].map(|p| Actor::new(&style, p, &feel, Action::Idle));
    let friends = ties()[1];
    let gap = chosen(&pair_up(&a, &b, friends, friends, 0.0));
    let touches = |gap: f64| {
        let two = pair_at(&a, &b, friends, friends, gap).expect("room");
        let mut held = 0;
        for n in 0..200 {
            let clock = f64::from(n) * 0.5;
            let hands = [&two[0], &two[1]].map(|one| {
                let pose = one.pose(clock);
                let body = Body::new(one.person, one.style);
                let k = Skeleton::new(&body, &pose, &rx(0.0));
                let holds = [L, R].into_iter().find(|&n| pose.grip[n].is_some());
                holds.map(|n| one.to_scene(k.j.hand[n]))
            });
            held += usize::from(hands.iter().any(Option::is_some));
            if let [Some(p), Some(q)] = hands {
                assert!(
                    len(sub(p, q)) < 0.6,
                    "hands that clasp go toward each other"
                );
            }
        }
        held
    };
    assert!(touches(gap) > 0);
    assert_eq!(touches(gap + 0.2), 0);
}

#[test]
fn one_who_is_met_turns_to_the_other() {
    let (style, feel) = (Style::PLAIN, Feelings::default());
    let person = Person::someone(3);
    let who = Actor::new(&style, &person, &feel, Action::Idle);
    let degrees = |bond: Bond, met: bool| facing(&toward(bond), &who, 1.0, met).to_degrees();
    assert!((degrees(Bond::default(), false) - 45.0).abs() < 1e-9);
    assert!((degrees(Bond::default(), true) - 75.0).abs() < 1e-9);
    let disliked = Bond {
        liking: -100.0,
        ..Bond::default()
    };
    assert!(degrees(disliked, true) >= 30.0);
}

#[test]
fn one_who_is_met_looks_at_the_other_most_of_the_time() {
    let (style, feel) = (Style::PLAIN, Feelings::default());
    let person = Person::someone(3);
    let mut who = Actor::new(&style, &person, &feel, Action::Idle);
    let s = toward(Bond::default());
    let share = |who: &Actor, met: bool, you_talk: bool| {
        let on = (0..1200)
            .filter(|&n| seen(who, &s, met, you_talk, f64::from(n) * 0.1) > 0.5)
            .count();
        on as f64 / 1200.0
    };
    let (listens, alone) = (share(&who, true, true), share(&who, false, true));
    assert!(listens >= 0.8, "{listens}");
    assert!(alone <= 0.4, "{alone}");
    who.talk = true;
    let speaks = share(&who, true, false);
    assert!((0.6..=0.8).contains(&speaks), "{speaks}");
}
