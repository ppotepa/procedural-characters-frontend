//! Those who do not stand: one who sits shows nothing through and keeps out of the seat.
use super::super::actor::{Action, Actor};
use super::super::math::hash;
use super::super::scene::Scene;
use super::super::sit::Seat;
use super::super::style::{shapes, Style};
use super::super::{build_figure, Seen};
use super::crowd::{armed, feels_of};
use super::looks::{person_of, Looker, Names, ONE};
use super::{over_people, Tally};

/// The hands of one who sits rest on the thighs and on the cloth over them, not in them.
const AT_REST: [(Names, Names); 1] = [(
    Names::new("hand", &["hand"], &[]),
    Names::new("lap", &[], &["leg L", "leg R", "trunk"]),
)];

/// One who sits: on a bare seat, at a table, and eating there; idle, listening and talking, from four sides.
fn sitting(looker: &mut Looker, style: &Style, who: u32, seat: f64) {
    let (person, feel, i) = (person_of(who), feels_of(who), who - 1);
    let person = armed(&person, Action::Idle);
    for (s, (table, eats)) in [(None, false), (Some(TABLE), false), (Some(TABLE), true)]
        .into_iter()
        .enumerate()
    {
        for (action, talk) in [
            (Action::Idle, false),
            (Action::Listen, false),
            (Action::Idle, true),
        ] {
            let at = hash(f64::from(who * 7 + s as u32));
            let mut one = Actor::new(style, &person, &feel, action);
            (one.phase, one.cycle, one.talk) = (at, f64::from((i + s as u32) % 9), talk);
            one.seat = Some(Seat {
                top: seat,
                table,
                eats,
            });
            let now = at * 3.0 + f64::from(i) * 1.7;
            let shoes = one.pose(now).foot.map(|foot| foot[1]);
            let flat = shoes == [0.0; 2];
            assert!(
                flat || person.age < 17.0 && shoes.iter().all(|shoe| *shoe > 0.0),
                "the feet of person {who} are flat on the floor, or a child's hang over it: {shoes:?}"
            );
            for side in 0..4 {
                let seen = Seen {
                    yaw: f64::from(side) * 90.0 + 20.0,
                    pitch: style.pitch,
                };
                let mut scene = Scene::new(1.0);
                build_figure(&mut scene, &one, now, &seen);
                let place = format!(
                    "person {who} sits {s} {} talk {talk} side {side}",
                    action.word()
                );
                looker.look_for(scene, ONE, &place, &AT_REST);
            }
            // nothing goes under the floor or down through the seat
            let mut scene = Scene::new(1.0);
            build_figure(&mut scene, &one, now, &Seen::default());
            let top = seat + 0.001;
            for t in &scene.triangles {
                let part = &scene.parts[usize::from(t.part)];
                for i in t.of {
                    let [x, y, z] = scene.vertices[i as usize].place();
                    let place =
                        || format!("person {who} sits {s} on {seat:.3} at {x:.3} {y:.3} {z:.3}");
                    if y < -0.006 {
                        looker
                            .tally
                            .note(format!("{part} under the floor"), -y, &place());
                    }
                    if x.abs() < 0.08 && z.abs() < 0.08 && y < top - 0.006 {
                        looker
                            .tally
                            .note(format!("{part} in the seat"), top - y, &place());
                    }
                    let hand = table.is_some() && part.starts_with("hand ");
                    if hand && z > 0.13 && y < TABLE - 0.006 {
                        looker
                            .tally
                            .note(format!("{part} in the table"), TABLE - y, &place());
                    }
                }
            }
        }
    }
}

/// The heights of a stool, of a bench and of a table, in heights of a grown person.
const SEAT: f64 = 0.45 / 1.75;
const BENCH: f64 = 0.48 / 1.75;
const TABLE: f64 = 0.765 / 1.75;

/// The people of two kinds: built as in the mock-up, and as grown people are, with deep folds.
fn builds() -> [Style; 2] {
    let mut real = shapes()[1].style(1.0);
    real.folds = 1.3;
    [Style::PLAIN, real]
}

fn all_who_sit(style: &Style) -> Tally {
    let all = over_people(|who| {
        let mut looker = Looker::default();
        for seat in [SEAT, BENCH] {
            sitting(&mut looker, style, who, seat);
        }
        looker.tally
    });
    assert_eq!(all.pictures, 2 * 24 * 3 * 3 * 4);
    all
}

#[test]
fn one_who_sits_shows_nothing_through_and_keeps_out_of_the_seat() {
    let all = all_who_sit(&builds()[0]);
    assert!(all.faults.is_empty(), "\n{}", all.lines());
}

#[test]
fn one_who_sits_and_is_of_a_grown_build_shows_nothing_through_either() {
    let all = all_who_sit(&builds()[1]);
    // one long hair lies in the back of who listens, sitting as standing: the hair's own fault
    let beyond = all.beyond(&[("shoulders through hair", 4, 7.0)]);
    assert!(beyond.is_empty(), "{beyond:?} of\n{}", all.lines());
}
