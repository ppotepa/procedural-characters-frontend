//! Sheets of heads for the hair that leaves the head: `lab_sheets OUT.ppm SET`. Each row is one hairdo seen from
//! the front, half turned, from the side and from behind.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::hairdo::{Ends, Front, Hairdo, Run, Shave};
use procedural_characters::figure::person::{Cut, Feelings, Hat, Person, Whiskers};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::style::ready;
use procedural_characters::figure::{paint, Seen};
use std::error::Error;

const CELL: [usize; 2] = [210, 270];
const TURNS: [f64; 4] = [0.0, 40.0, 90.0, 180.0];

fn zones(of: Hairdo, top: f64, sides: f64, back: f64) -> Hairdo {
    Hairdo {
        top,
        sides,
        back,
        ..of
    }
}

fn all(of: Hairdo, len: f64) -> Hairdo {
    zones(of, len, len, len)
}

/// The rows of a set, each with the hat it is seen under.
fn set(name: &str) -> Vec<(Hairdo, Hat)> {
    let base = Hairdo {
        front: Front::Away,
        ..Cut::CentrePart.hairdo()
    };
    let calm = Hairdo { fall: 0.0, ..base };
    let bare = |h: Vec<Hairdo>| h.into_iter().map(|h| (h, Hat::None)).collect();
    match name {
        "zones" => bare(vec![
            zones(
                Hairdo {
                    run: Run::Back,
                    ..calm
                },
                0.7,
                0.1,
                0.1,
            ),
            zones(
                Hairdo {
                    run: Run::Side,
                    ..calm
                },
                0.6,
                0.16,
                0.16,
            ),
            zones(calm, 0.1, 0.1, 0.9),
            zones(
                Hairdo {
                    run: Run::Forward,
                    ..calm
                },
                0.3,
                0.12,
                1.2,
            ),
            zones(base, 0.1, 0.9, 0.9),
            zones(base, 0.0, 0.7, 0.7),
            all(base, 1.6),
            zones(base, 0.6, 1.0, 1.5),
        ]),
        "ends" => bare(
            [0.8, 1.25]
                .into_iter()
                .flat_map(|len| {
                    [Ends::Points, Ends::Line, Ends::Under, Ends::Out]
                        .into_iter()
                        .map(move |ends| all(Hairdo { ends, ..base }, len))
                })
                .collect(),
        ),
        "hem" => bare(
            [-0.2, -0.4, -0.6, -0.9]
                .into_iter()
                .map(|h| {
                    all(
                        Hairdo {
                            hem: Some(h),
                            ends: Ends::Line,
                            ..base
                        },
                        1.5,
                    )
                })
                .chain([0.0, 0.33, 0.66, 1.0].map(|fall| {
                    all(
                        Hairdo {
                            fall,
                            run: Run::Back,
                            ..base
                        },
                        0.8,
                    )
                }))
                .collect(),
        ),
        "wave" => bare(
            [
                (0.015, 2.0),
                (0.03, 2.0),
                (0.06, 2.0),
                (0.05, 2.6),
                (0.05, 3.2),
                (0.05, 4.0),
                (0.075, 5.0),
            ]
            .into_iter()
            .map(|(wave, turns)| {
                all(
                    Hairdo {
                        wave,
                        turns,
                        ..base
                    },
                    1.15,
                )
            })
            .chain([all(
                Hairdo {
                    wave: 0.04,
                    turns: 3.5,
                    ..base
                },
                0.6,
            )])
            .collect(),
        ),
        "side" => vec![
            (
                all(
                    Hairdo {
                        run: Run::Side,
                        side: 1.0,
                        ..calm
                    },
                    0.55,
                ),
                Hat::None,
            ),
            (
                all(
                    Hairdo {
                        run: Run::Side,
                        side: -1.0,
                        ..calm
                    },
                    0.55,
                ),
                Hat::None,
            ),
            (
                all(
                    Hairdo {
                        run: Run::Side,
                        side: 1.0,
                        ..base
                    },
                    1.2,
                ),
                Hat::None,
            ),
            (
                all(
                    Hairdo {
                        run: Run::Side,
                        side: -1.0,
                        ..base
                    },
                    1.2,
                ),
                Hat::None,
            ),
            (Cut::Bowl.hairdo(), Hat::None),
            (zones(base, 0.5, 0.9, 1.6), Hat::None),
            (all(Hairdo { messy: 0.7, ..base }, 0.8), Hat::None),
            (all(base, 1.3), Hat::Kerchief),
        ],
        "shave" => bare(vec![
            Cut::Undercut.hairdo(),
            all(
                Hairdo {
                    ..Cut::Undercut.hairdo()
                },
                1.1,
            ),
            Hairdo {
                shave: Shave::Strip,
                shave_to: 14.0,
                ..all(Cut::Undercut.hairdo(), 0.9)
            },
            Hairdo {
                shave: Shave::Strip,
                shave_to: 14.0,
                stand: 0.8,
                ..all(Cut::Undercut.hairdo(), 0.4)
            },
            Cut::Tonsure.hairdo(),
            Hairdo {
                stand: 0.25,
                ..all(Cut::CentrePart.hairdo(), 0.6)
            },
            Hairdo {
                stand: 0.6,
                ..all(Cut::CentrePart.hairdo(), 0.4)
            },
            Hairdo {
                gone: 5.0,
                ..all(Cut::CentrePart.hairdo(), 0.7)
            },
        ]),
        "named" => bare(
            [
                Cut::Crop,
                Cut::Pixie,
                Cut::SidePart,
                Cut::Bob,
                Cut::Long,
                Cut::Waves,
                Cut::Ringlets,
                Cut::Curls,
            ]
            .map(|c| c.hairdo())
            .to_vec(),
        ),
        _ => bare(vec![]),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().ok_or("lab_sheets OUT.ppm SET")?;
    let style = ready()
        .into_iter()
        .find(|p| p.name == "prerender")
        .ok_or("no such profile")?
        .style(1.0);
    let rows: Vec<Vec<(Person, f64)>> = set(args.get(1).map_or("zones", String::as_str))
        .into_iter()
        .map(|(hair, hat)| {
            let mut p = Person::someone(3);
            (p.hair, p.whiskers, p.hat, p.age, p.balding) = (hair, Whiskers::NONE, hat, 28.0, 0.0);
            p.colors.hair = [0x8a, 0x5e, 0x38];
            p.grey = Some(0.0);
            TURNS.iter().map(|t| (p.clone(), *t)).collect()
        })
        .collect();
    let across = rows.iter().map(Vec::len).max().unwrap_or(1);
    let [w, h] = [across * CELL[0], rows.len() * CELL[1]];
    let mut sheet = vec![[196u8, 201, 196]; w * h];
    let (calm, mut painter) = (Feelings::default(), Painter::default());
    for (r, row) in rows.iter().enumerate() {
        for (c, (person, turn)) in row.iter().enumerate() {
            let mut actor = Actor::new(&style, person, &calm, Action::Idle);
            actor.phase = 0.3;
            let frame = Frame {
                width: CELL[0],
                height: CELL[1],
                under: 0,
                tall: 640.0,
                close: Some(0.36),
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
