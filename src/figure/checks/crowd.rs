//! The people of the checks: who they are, what they feel and what two of them hold toward each other, all by number.
use super::super::actor::Action;
use super::super::math::hash;
use super::super::person::{Bond, Feelings, Held, Person, Wound, WoundPart};

/// Feelings and wounds by number: every fourth is calm, some feel two things, some are hurt.
pub fn feels_of(n: u32) -> Feelings {
    let mut f = Feelings::default();
    if !n.is_multiple_of(4) {
        let mut feel = |k: u32, much: f64| {
            let slot = match k % 8 {
                0 => &mut f.anger,
                1 => &mut f.fear,
                2 => &mut f.sadness,
                3 => &mut f.shame,
                4 => &mut f.anxiety,
                5 => &mut f.tired,
                6 => &mut f.cold,
                _ => &mut f.hungry,
            };
            *slot = much;
        };
        feel(n, (40.0 + 60.0 * hash(f64::from(n) * 3.3) + 0.5).floor());
        if n.is_multiple_of(3) {
            feel(n * 5 + 3, 75.0);
        }
    }
    if n % 3 == 1 {
        f.wounds.push(Wound {
            part: WoundPart::ALL[n as usize % 5],
            right: n.is_multiple_of(2),
            depth: 1 + (n % 3) as u8,
        });
    }
    if n % 7 == 2 {
        f.wounds.push(Wound {
            part: WoundPart::Leg,
            right: n % 2 == 1,
            depth: 3,
        });
    }
    f
}

/// The mock-up gives a sword to whoever strikes with one or is on guard; here they have to have it.
pub fn armed(person: &Person, action: Action) -> Person {
    let held = match action {
        Action::Strike | Action::Defend => Held::Sword,
        _ => Held::None,
    };
    Person {
        held,
        ..person.clone()
    }
}

/// What two hold toward each other: friends, strangers, one who fears the other, foes, two who do not feel alike.
pub fn ties(n: u32) -> [Bond; 2] {
    let none = Bond::default();
    let friend = Bond {
        familiarity: 85.0,
        liking: 75.0,
        trust: 65.0,
        respect: 35.0,
        ..none
    };
    let foe = Bond {
        familiarity: 70.0,
        liking: -80.0,
        trust: -70.0,
        hostility: 85.0,
        resentment: 60.0,
        ..none
    };
    let known = |familiarity: f64, liking: f64| Bond {
        familiarity,
        liking,
        ..none
    };
    match n % 6 {
        0 => [friend; 2],
        1 => [none; 2],
        2 => [
            Bond {
                fear: 90.0,
                ..known(40.0, -20.0)
            },
            Bond {
                respect: -40.0,
                hostility: 40.0,
                ..known(40.0, 0.0)
            },
        ],
        3 => [foe; 2],
        4 => [
            Bond {
                trust: 50.0,
                ..known(60.0, 90.0)
            },
            known(60.0, -30.0),
        ],
        _ => [
            Bond {
                resentment: 90.0,
                ..known(70.0, -40.0)
            },
            known(70.0, 15.0),
        ],
    }
}
