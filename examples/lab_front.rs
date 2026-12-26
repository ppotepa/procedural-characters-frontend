//! Sheets for what the hair does over the brow: `lab_front OUT.ppm [SET]`. Each row is one hairdo seen from the front,
//! half turned, from the side and from behind.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::hairdo::{Front, Hairdo, Run};
use procedural_characters::figure::person::{Beard, Cut, Feelings, Hat, Person};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::style::ready;
use procedural_characters::figure::{paint, Seen};
use std::error::Error;

const CELL: [usize; 2] = [260, 250];
const TURNS: [f64; 4] = [0.0, 40.0, 90.0, 180.0];

fn sets(set: &str) -> Vec<Hairdo> {
    let short = Cut::SidePart.hairdo();
    let long = Hairdo {
        front: Front::Away,
        ..Cut::Long.hairdo()
    };
    let kind = |base: Hairdo, front, brow| Hairdo {
        front,
        brow,
        hem: None,
        ..base
    };
    use Front::*;
    match set {
        "kinds" => [Fringe, Curtains, Swept, Wisps, Quiff, Lock]
            .iter()
            .flat_map(|f| [kind(short, *f, 0.12), kind(long, *f, 0.12)])
            .take(10)
            .collect(),
        "kinds2" => vec![
            kind(short, Quiff, 0.12),
            kind(long, Quiff, 0.12),
            kind(short, Lock, 0.1),
            kind(long, Lock, 0.1),
            kind(short, Wisps, 0.11),
            kind(long, Wisps, 0.11),
        ],
        "fringe" => vec![
            kind(Cut::Bob.hairdo(), Fringe, 0.08),
            kind(Cut::Bob.hairdo(), Fringe, 0.12),
            kind(Cut::Bob.hairdo(), Fringe, 0.18),
            kind(Cut::Bob.hairdo(), Fringe, 0.24),
            Hairdo {
                messy: 1.0,
                ..kind(Cut::Bob.hairdo(), Fringe, 0.12)
            },
            Hairdo {
                curl: 0.7,
                ..kind(Cut::Bob.hairdo(), Fringe, 0.14)
            },
            Cut::Bowl.hairdo(),
            Cut::Pixie.hairdo(),
            Cut::Forelock.hairdo(),
            Cut::Tonsure.hairdo(),
        ],
        "cones" => vec![
            Cut::Pixie.hairdo(),
            Hairdo {
                front: Away,
                ..Cut::Pixie.hairdo()
            },
            Cut::Forelock.hairdo(),
            Hairdo {
                front: Away,
                ..Cut::Forelock.hairdo()
            },
            Cut::Tonsure.hairdo(),
            Hairdo {
                front: Away,
                ..Cut::Tonsure.hairdo()
            },
        ],
        "edge" => [Fringe, Curtains, Swept, Wisps, Quiff, Lock]
            .iter()
            .enumerate()
            .map(|(i, f)| Hairdo {
                lift: 0.4,
                messy: 1.5,
                curl: 1.0,
                lock: 0.09,
                gone: if i % 2 == 0 { 0.0 } else { 2.9 },
                ..kind(long, *f, if i % 2 == 0 { 0.0 } else { 0.3 })
            })
            .chain([Fringe, Quiff, Swept].map(|f| Hairdo {
                top: 0.04,
                sides: 0.04,
                back: 0.04,
                line: [60.0, 10.0, -28.0],
                ..kind(short, f, 0.1)
            }))
            .collect(),
        "wisps" => vec![
            kind(short, Wisps, 0.12),
            kind(long, Wisps, 0.12),
            Hairdo {
                messy: 0.5,
                ..kind(long, Wisps, 0.1)
            },
            Hairdo {
                messy: 1.0,
                lock: 0.07,
                curl: 0.5,
                ..kind(Cut::Bob.hairdo(), Wisps, 0.1)
            },
            Hairdo {
                side: -1.0,
                ..kind(Cut::Ponytail.hairdo(), Wisps, 0.08)
            },
        ],
        "curtains" => vec![
            kind(Cut::Crop.hairdo(), Curtains, 0.08),
            kind(Cut::Crop.hairdo(), Curtains, 0.14),
            kind(Cut::Crop.hairdo(), Curtains, 0.2),
            kind(Cut::Bob.hairdo(), Curtains, 0.08),
            kind(Cut::Bob.hairdo(), Curtains, 0.18),
            Hairdo {
                run: Run::Side,
                side: -1.0,
                ..kind(Cut::Long.hairdo(), Curtains, 0.14)
            },
            Cut::Ponytail.hairdo(),
            Cut::HighTail.hairdo(),
        ],
        "sides" => [1.0, -1.0]
            .iter()
            .flat_map(|s| {
                [(short, Swept), (long, Swept), (short, Lock), (long, Lock)].map(|(h, f)| Hairdo {
                    side: *s,
                    ..kind(h, f, 0.12)
                })
            })
            .collect(),
        "lift" => [0.0, 0.1, 0.2, 0.3, 0.4]
            .iter()
            .map(|l| Hairdo {
                lift: *l,
                ..kind(Cut::SidePart.hairdo(), Quiff, 0.14)
            })
            .chain([
                Hairdo {
                    lift: 0.3,
                    ..kind(Cut::Undercut.hairdo(), Away, 0.14)
                },
                Hairdo {
                    lift: 0.3,
                    ..kind(Cut::Undercut.hairdo(), Quiff, 0.14)
                },
                Hairdo {
                    lift: 0.13,
                    ..kind(Cut::Undercut.hairdo(), Quiff, 0.14)
                },
            ])
            .collect(),
        _ => vec![
            kind(Cut::Bob.hairdo(), Fringe, 0.12),
            kind(Cut::Bob.hairdo(), Curtains, 0.12),
            kind(short, Swept, 0.12),
            kind(long, Wisps, 0.1),
            kind(Cut::Undercut.hairdo(), Quiff, 0.14),
            kind(short, Lock, 0.1),
            Hairdo {
                gone: 2.0,
                ..kind(short, Fringe, 0.14)
            },
        ],
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().ok_or("lab_front OUT.ppm [SET]")?;
    let set = args.get(1).map_or("mix", String::as_str);
    let profile = ready()
        .into_iter()
        .find(|p| p.name == "prerender")
        .ok_or("no such profile")?;
    let style = profile.style(1.0);
    let colors = [0x6b4a2eu32, 0x9a4526, 0x4a3a2e, 0xc9a35c];
    let rows: Vec<Person> = sets(set)
        .into_iter()
        .enumerate()
        .map(|(i, hair)| {
            let mut p = Person::someone(3);
            (p.hair, p.whiskers, p.hat, p.age, p.balding) =
                (hair, Beard::None.whiskers(), Hat::None, 28.0, 0.0);
            let c = colors[i % colors.len()];
            p.colors.hair = [(c >> 16) as u8, (c >> 8) as u8, c as u8];
            p.grey = Some(0.0);
            p
        })
        .collect();
    let [w, h] = [TURNS.len() * CELL[0], rows.len() * CELL[1]];
    let mut sheet = vec![[196u8, 201, 196]; w * h];
    let (calm, mut painter) = (Feelings::default(), Painter::default());
    for (r, person) in rows.iter().enumerate() {
        for (c, turn) in TURNS.iter().enumerate() {
            let mut actor = Actor::new(&style, person, &calm, Action::Idle);
            actor.phase = 0.3;
            let frame = Frame {
                width: CELL[0],
                height: CELL[1],
                under: 0,
                tall: 1100.0,
                close: Some(0.46),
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
    println!("{out}: {} rows", rows.len());
    Ok(())
}
