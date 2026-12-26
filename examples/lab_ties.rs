//! Sheets for what is tied: `lab_ties OUT.ppm SHEET`. Each row is one hairdo seen from behind, half turned from
//! behind, from the side and from the front.
use procedural_characters::figure::actor::{Action, Actor, Body};
use procedural_characters::figure::hairdo::{Front, Hairdo, Run, Tie};
use procedural_characters::figure::person::{Beard, Cut, Feelings, Hat, Person, Whiskers};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::scene::Scene;
use procedural_characters::figure::style::ready;
use procedural_characters::figure::{build_figure, paint, Seen};
use std::error::Error;

const CELL: [usize; 2] = [240, 330];

fn rows(sheet: &str) -> Vec<Hairdo> {
    let tied = |tie: Tie, tie_at: f64| Hairdo {
        tie,
        tie_at,
        tail: 0.9,
        thick: 1.0,
        front: Front::Away,
        ..Cut::HighTail.hairdo()
    };
    let loose = |tie: Tie, tie_at: f64| Hairdo {
        tie,
        tie_at,
        front: Front::Away,
        ..Cut::HalfUp.hairdo()
    };
    let parted = |tie: Tie, tie_at: f64| Hairdo {
        run: Run::Centre,
        ..tied(tie, tie_at)
    };
    match sheet {
        "tail" => [-15.0, 6.0, 30.0, 45.0, 70.0]
            .iter()
            .map(|a| tied(Tie::Tail, *a))
            .collect(),
        "length" => [0.2, 0.5, 0.9, 1.4, 2.0]
            .iter()
            .map(|t| Hairdo {
                tail: *t,
                ..tied(Tie::Tail, 20.0)
            })
            .chain([0.5, 1.6].iter().map(|k| Hairdo {
                thick: *k,
                ..tied(Tie::Tail, 20.0)
            }))
            .collect(),
        "bun" => [-15.0, 6.0, 45.0, 80.0]
            .iter()
            .map(|a| tied(Tie::Bun, *a))
            .chain([0.6, 1.5].iter().map(|k| Hairdo {
                thick: *k,
                ..tied(Tie::Bun, 30.0)
            }))
            .collect(),
        "pairs" => vec![
            parted(Tie::Tails, 6.0),
            parted(Tie::Tails, 45.0),
            parted(Tie::Buns, 45.0),
            parted(Tie::Buns, -10.0),
            loose(Tie::HalfTail, 25.0),
            loose(Tie::HalfBun, 40.0),
            loose(Tie::SideTail, 6.0),
        ],
        "side" => vec![
            tied(Tie::SideTail, 6.0),
            Hairdo {
                side: -1.0,
                ..tied(Tie::SideTail, 6.0)
            },
            tied(Tie::SideTail, 40.0),
            tied(Tie::SidePlait, -8.0),
            Hairdo {
                side: -1.0,
                ..tied(Tie::SidePlait, -8.0)
            },
        ],
        // worn with a hat (row 1 to 4) and in a braided beard (row 5)
        "hat" => vec![
            tied(Tie::Tail, 6.0),
            tied(Tie::Bun, -12.0),
            tied(Tie::Plait, -8.0),
            tied(Tie::Tails, 6.0),
            tied(Tie::None, 6.0),
        ],
        // every kind at the ends of the ranges
        "ends" => [
            (Tie::Tail, -25.0, 2.0, 1.6),
            (Tie::Tail, 85.0, 0.1, 0.5),
            (Tie::Tails, 85.0, 2.0, 1.6),
            (Tie::SideTail, -25.0, 2.0, 1.6),
            (Tie::Buns, 85.0, 1.0, 1.6),
            (Tie::Plaits, 85.0, 2.0, 1.6),
            (Tie::Plaits, -25.0, 2.0, 0.5),
            (Tie::Crown, -25.0, 1.0, 1.6),
        ]
        .iter()
        .map(|&(tie, at, long, thick)| Hairdo {
            tail: long,
            thick,
            ..tied(tie, at)
        })
        .collect(),
        "big" => vec![Hairdo {
            thick: 1.6,
            lift: 0.14,
            ..tied(Tie::Bun, 80.0)
        }],
        "plait" => vec![
            Cut::Braid.hairdo(),
            tied(Tie::Plait, 45.0),
            Hairdo {
                tail: 0.5,
                thick: 1.5,
                ..tied(Tie::Plait, 6.0)
            },
            Cut::TwinBraids.hairdo(),
            Cut::Crown.hairdo(),
        ],
        _ => [
            Cut::Ponytail,
            Cut::HighTail,
            Cut::Bun,
            Cut::LowBun,
            Cut::HalfUp,
            Cut::Braid,
            Cut::TwinBraids,
            Cut::Crown,
        ]
        .iter()
        .map(|c| c.hairdo())
        .collect(),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().ok_or("lab_ties OUT.ppm SHEET [close]")?;
    let name = args.get(1).map_or("cuts", String::as_str);
    let close: f64 = args.get(2).map_or(Ok(0.32), |s| s.parse())?;
    if name == "who" {
        for n in 1..=24 {
            let p = Person::someone(n);
            println!(
                "{n} {:?} {:?} {} {:?} {:?}",
                p.hair.tie, p.carry, p.hair.tail, p.over, p.hat
            );
        }
    }
    let profile = ready()
        .into_iter()
        .find(|p| p.name == "prerender")
        .ok_or("no such profile")?;
    let style = profile.style(1.0);
    let people: Vec<Person> = rows(name)
        .into_iter()
        .map(|hair| {
            let mut p = Person::someone(3);
            (p.hair, p.whiskers, p.hat, p.age, p.balding) =
                (hair, Whiskers::NONE, Hat::None, 28.0, 0.0);
            p.colors.hair = [0x9a, 0x55, 0x2e];
            p.grey = Some(0.0);
            if name == "hat" {
                p.hat = Hat::FeltCap;
                p.whiskers = Beard::Braided.whiskers();
            }
            p
        })
        .collect();
    // the triangles of what is tied, a row each
    for person in &people {
        let calm = Feelings::default();
        let actor = Actor::new(&style, person, &calm, Action::Idle);
        let mut scene = Scene::new(1.0);
        let marks = build_figure(&mut scene, &actor, 1.0, &Seen::default());
        let h = Body::new(person, &style).h;
        let top = scene
            .triangles
            .iter()
            .filter(|t| scene.parts[usize::from(t.part)] == "hair knot")
            .flat_map(|t| t.of)
            .map(|i| (scene.vertices[i as usize].place()[1] - marks.head[1]) / h)
            .fold(f64::MIN, f64::max);
        if top > f64::MIN {
            println!(
                "knot top {top:.3} head heights, thick {}",
                person.hair.thick
            );
        }
        let tied = ["hair tail", "hair knot", "hair plait", "tie"];
        let count = scene
            .triangles
            .iter()
            .filter(|t| tied.contains(&scene.parts[usize::from(t.part)].as_str()))
            .count();
        println!(
            "{:?} {}: {count} triangles",
            person.hair.tie, person.hair.tie_at
        );
    }
    let turns: [f64; 4] = [180.0, 135.0, 90.0, 0.0];
    let [w, h] = [turns.len() * CELL[0], people.len() * CELL[1]];
    let mut sheet = vec![[196u8, 201, 196]; w * h];
    let (calm, mut painter) = (Feelings::default(), Painter::default());
    for (r, person) in people.iter().enumerate() {
        for (c, turn) in turns.iter().enumerate() {
            let mut actor = Actor::new(&style, person, &calm, Action::Idle);
            actor.phase = 0.3;
            let frame = Frame {
                width: CELL[0],
                height: CELL[1],
                under: 0,
                tall: 760.0,
                close: Some(close),
            };
            let seen = Seen {
                yaw: *turn,
                pitch: 6.0,
            };
            let Some(picture) = paint(&mut painter, &[actor], 1.0, &seen, frame) else {
                continue;
            };
            for y in 0..CELL[1] {
                for x in 0..CELL[0] {
                    let p = &picture.rgba[(y * CELL[0] + x) * 4..][..4];
                    let to = &mut sheet[(r * CELL[1] + y) * w + c * CELL[0] + x];
                    let solid = u32::from(p[3]);
                    for i in 0..3 {
                        to[i] = ((u32::from(p[i]) * solid + u32::from(to[i]) * (255 - solid)) / 255)
                            as u8;
                    }
                }
            }
        }
    }
    let mut ppm = format!("P6 {w} {h} 255\n").into_bytes();
    ppm.extend(sheet.iter().flatten());
    std::fs::write(out, ppm)?;
    println!("{out}: {} rows", people.len());
    Ok(())
}
