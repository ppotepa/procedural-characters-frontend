//! Whoever serves at a counter: the hands stay on its top, and nothing shows through that does not on one who waits.
use super::super::actor::{Action, Actor, Body};
use super::super::bodies::{EDGE, STRIP};
use super::super::gait::tempo_of;
use super::super::math::{len, rx, sub, unapp};
use super::super::person::{Feelings, Person};
use super::super::pose::{Skeleton, L, R};
use super::super::scene::Scene;
use super::super::style::Style;
use super::super::work::Measures;
use super::super::{build_figure, Seen};
use super::crowd::{armed, feels_of};
use super::looks::{person_of, Looker, ONE};
use super::moving::deep_in;
use super::{over_people, Known, Tally};

/// The height of a grown person, in metres: the tops are given in it.
const TALL: f64 = 1.75;
/// The steps of a round of four movements.
const STEPS: u32 = 32;

/// One who serves at a counter of this top (metres), at a step of the round, and the seconds that go with it.
fn at_step<'a>(who: &Actor<'a>, top: f64, step: u32) -> (Actor<'a>, f64) {
    let time = f64::from(step) / 8.0;
    let mut one = who.when(time);
    one.counter = Some(top / TALL);
    (one, time * Action::Serve.time() / tempo_of(who))
}

#[test]
fn hands_at_a_counter_stay_on_it() {
    let all = over_people(|who| {
        let (mut tally, calm) = (Tally::default(), Feelings::default());
        let person = Person::someone(who);
        let size = person.size();
        for metres in [0.95, 1.05] {
            let one = Actor::new(&Style::PLAIN, &person, &calm, Action::Serve);
            let top = metres / TALL / size;
            let steps: Vec<_> = (0..STEPS)
                .map(|step| {
                    let (now, clock) = at_step(&one, metres, step);
                    let body = Body::new(now.person, now.style);
                    Skeleton::new(&body, &now.pose(clock), &rx(0.0))
                })
                .collect();
            let palm = 0.014 * Measures::new(&one).hand;
            for (step, k) in steps.iter().enumerate() {
                let place = format!("person {who} top {metres} step {step}");
                for n in [L, R] {
                    let [_, y, z] = k.j.hand[n];
                    let under = top + palm - y;
                    if under > 0.004 {
                        tally.note("a hand under the top".into(), under, &place);
                    }
                    let near = EDGE / size - z;
                    let far = z - (EDGE + STRIP) / size;
                    let high = y - top >= 0.12 / size;
                    if near > 0.004 || far > 0.004 && !high {
                        tally.note("a hand out of the strip".into(), near.max(far), &place);
                    }
                    let at = |p| unapp(&k.f.chest, sub(p, k.j.chest));
                    let [elbow, hand] = [k.j.elbow[n], k.j.hand[n]].map(at);
                    let x = deep_in(k, elbow, hand, &[0.25, 0.5, 0.75]);
                    if x > 0.0 {
                        tally.note("a forearm in the trunk".into(), x, &place);
                    }
                }
            }
            for n in [L, R] {
                let moved = |a: usize, b: usize| len(sub(steps[a].j.hand[n], steps[b].j.hand[n]));
                let most = (1..steps.len()).map(|i| moved(i - 1, i)).fold(0.0, f64::max);
                let over = moved(steps.len() - 1, 0) - most;
                if over > 1e-6 {
                    let place = format!("person {who} top {metres}");
                    tally.note("a jump into the next round".into(), over, &place);
                }
            }
        }
        tally
    });
    assert!(all.faults.is_empty(), "\n{}", all.lines());
}

/// What bent arms and a bowed back still show in the 1536 pictures of serving, as they do at other works; none may be
/// added, and none may grow.
const KNOWN: [Known; 5] = [
    ("arm through cuff", 11, 5.0),
    ("back through pack", 5, 3.0),
    ("clothes through cloak", 1, 3.0),
    ("shoulders through hair", 42, 12.0),
    ("trunk through belt", 1, 3.0),
];

/// The faults of one person in pictures from eight sides at the middle of each movement, serving or waiting.
fn looked(looker: &mut Looker, who: u32, action: Action) -> Tally {
    let (person, feel) = (person_of(who), feels_of(who));
    let person = armed(&person, action);
    let one = Actor::new(&Style::PLAIN, &person, &feel, action);
    for movement in 0..4 {
        for step in [movement * 8 + 2, movement * 8 + 4] {
            let (now, clock) = at_step(&one, 1.0, step);
            for side in 0..8 {
                let seen = Seen {
                    yaw: f64::from(side) * 45.0,
                    pitch: Style::PLAIN.pitch,
                };
                let mut scene = Scene::new(1.0);
                build_figure(&mut scene, &now, clock, &seen);
                let place = format!("person {who} step {step} yaw {}", side * 45);
                looker.look(scene, ONE, &place);
            }
        }
    }
    std::mem::take(&mut looker.tally)
}

#[test]
fn one_who_serves_shows_nothing_through_that_one_who_waits_does_not() {
    let all = over_people(|who| {
        let mut looker = Looker::default();
        let idle = looked(&mut looker, who, Action::Idle);
        let mut serves = looked(&mut looker, who, Action::Serve);
        serves.faults.retain(|what, _| !idle.faults.contains_key(what));
        serves
    });
    assert_eq!(all.pictures, 24 * 4 * 2 * 8);
    let beyond = all.beyond(&KNOWN);
    assert!(beyond.is_empty(), "{beyond:?} of\n{}", all.lines());
}
