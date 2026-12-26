//! Sheets for the lane `cap`: `lab_cap OUT.ppm [SHEET]...` writes OUT-SHEET.ppm for each sheet (all if none named).
//! Columns: front, half turned, side, behind; the sheet `bald` has one column per stage.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::hairdo::{Front, Hairdo, Run, Shave};
use procedural_characters::figure::person::{Beard, Cut, Feelings, Hat, Person};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::style::ready;
use procedural_characters::figure::{paint, Seen};
use std::error::Error;

const CELL: [usize; 2] = [200, 210];
const TURNS: [f64; 4] = [0.0, 40.0, 90.0, 180.0];
const SHEETS: [&str; 8] = [
    "zones", "stand", "curl", "shave", "line", "cuts", "bald", "parting",
];

fn cut(top: f64, sides: f64, back: f64) -> Hairdo {
    Hairdo {
        top,
        sides,
        back,
        run: Run::Back,
        lift: 0.08,
        front: Front::Away,
        line: [43.0, 8.0, -28.0],
        ..Hairdo::PLAIN
    }
}

/// Rows with a parting that shows, then one of them at several widths of it.
fn partings() -> Vec<Hairdo> {
    let parted = |cut: Cut, run, parting| Hairdo {
        run,
        parting,
        ..cut.hairdo()
    };
    let mut rows = vec![
        parted(Cut::Long, Run::Centre, 0.014),
        parted(Cut::Crop, Run::Side, 0.012),
        parted(Cut::Bob, Run::Side, 0.016),
        parted(Cut::TwinBraids, Run::Centre, 0.014),
        parted(Cut::Waves, Run::Side, 0.014),
    ];
    rows.extend([0.0, 0.005, 0.01, 0.02].map(|w| parted(Cut::SidePart, Run::Side, w)));
    rows
}

fn rows(sheet: &str) -> Vec<Hairdo> {
    let all = |l: f64| cut(l, l, l);
    match sheet {
        "zones" => vec![
            cut(0.3, 0.3, 0.3),
            cut(0.3, 0.11, 0.11),
            cut(0.3, 0.05, 0.05),
            cut(0.3, 0.01, 0.01),
            Hairdo {
                run: Run::Side,
                ..cut(0.11, 0.03, 0.03)
            },
        ],
        "stand" => {
            let brush = cut(0.1, 0.035, 0.035);
            vec![
                Hairdo {
                    stand: 0.33,
                    ..brush
                },
                Hairdo {
                    stand: 0.66,
                    ..brush
                },
                Hairdo {
                    stand: 1.0,
                    ..brush
                },
                Hairdo {
                    stand: 1.0,
                    lift: 0.3,
                    ..brush
                },
                Hairdo {
                    stand: 1.0,
                    messy: 1.3,
                    ..cut(0.11, 0.06, 0.06)
                },
                Hairdo {
                    stand: 1.0,
                    curl: 1.0,
                    ..all(0.18)
                },
                Hairdo {
                    stand: 1.0,
                    curl: 1.0,
                    ..all(0.45)
                },
                Hairdo {
                    stand: 1.0,
                    lift: 0.3,
                    ..cut(0.3, 0.035, 0.035)
                },
            ]
        }
        "curl" => {
            let c = |l: f64, curl: f64| Hairdo {
                curl,
                run: Run::Down,
                ..all(l)
            };
            vec![
                c(0.11, 0.5),
                c(0.11, 1.0),
                c(0.25, 0.5),
                c(0.25, 1.0),
                Cut::Curls.hairdo(),
                Cut::CloseCurls.hairdo(),
            ]
        }
        "shave" => {
            let s = |shave, shave_to| Hairdo {
                shave,
                shave_to,
                ..cut(0.11, 0.11, 0.11)
            };
            vec![
                s(Shave::Sides, 44.0),
                s(Shave::Sides, 10.0),
                s(Shave::Sides, 60.0),
                s(Shave::Nape, 10.0),
                s(Shave::Crown, 44.0),
                s(Shave::Strip, 16.0),
                Hairdo {
                    stand: 1.0,
                    ..s(Shave::Strip, 10.0)
                },
                s(Shave::Tuft, 40.0),
                Hairdo {
                    stand: 1.0,
                    messy: 1.3,
                    ..s(Shave::Strip, 14.0)
                },
                Hairdo {
                    stand: 1.0,
                    ..Hairdo {
                        top: 0.3,
                        ..s(Shave::Strip, 9.0)
                    }
                },
                Hairdo {
                    stubble: 0.15,
                    ..s(Shave::Sides, 46.0)
                },
            ]
        }
        "line" => {
            let b = cut(0.11, 0.11, 0.11);
            vec![
                Hairdo { temples: 14.0, ..b },
                Hairdo {
                    peak: 10.0,
                    temples: 7.0,
                    ..b
                },
                Hairdo {
                    line: [52.0, 10.0, -28.0],
                    ..b
                },
                Hairdo {
                    line: [30.0, 4.0, -28.0],
                    ..b
                },
                Hairdo {
                    run: Run::Side,
                    ..b
                },
                Hairdo {
                    run: Run::Side,
                    side: -1.0,
                    ..b
                },
            ]
        }
        "cuts" => [
            Cut::Crop,
            Cut::Undercut,
            Cut::Tonsure,
            Cut::Forelock,
            Cut::Receding,
            Cut::SidePart,
        ]
        .iter()
        .map(|c| c.hairdo())
        .collect(),
        _ => vec![cut(0.11, 0.11, 0.11), Cut::Long.hairdo()],
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().ok_or("lab_cap OUT.ppm [SHEET]...")?;
    let stem = out.trim_end_matches(".ppm");
    let profile = ready()
        .into_iter()
        .find(|p| p.name == "prerender")
        .ok_or("no such profile")?;
    let style = profile.style(1.0);
    let who = |hair: Hairdo, bald: f64| {
        let mut p = Person::someone(3);
        (p.hair, p.whiskers, p.hat, p.age, p.balding) =
            (hair, Beard::None.whiskers(), Hat::None, 30.0, bald);
        p.colors.hair = [0x6b, 0x4a, 0x2e];
        p.grey = Some(0.0);
        p
    };
    let (calm, mut painter) = (Feelings::default(), Painter::default());
    let named: Vec<&str> = if args.len() > 1 {
        args[1..].iter().map(String::as_str).collect()
    } else {
        SHEETS.to_vec()
    };
    for name in named {
        // the parting is seen from above as well: the last column looks down on the head
        let above = name == "parting";
        let rows: Vec<Vec<(Person, f64)>> = if above {
            partings()
                .into_iter()
                .map(|h| [0.0, 40.0, 90.0, 0.0].map(|t| (who(h, 0.0), t)).to_vec())
                .collect()
        } else if name == "bald" {
            rows(name)
                .into_iter()
                .flat_map(|h| {
                    [0.0, 140.0].map(|turn| {
                        (0..8)
                            .map(|s| (who(h, f64::from(s)), turn))
                            .collect::<Vec<_>>()
                    })
                })
                .collect()
        } else {
            rows(name)
                .into_iter()
                .map(|h| TURNS.iter().map(|t| (who(h, 0.0), *t)).collect())
                .collect()
        };
        let across = rows.iter().map(Vec::len).max().unwrap_or(1);
        let [w, h] = [across * CELL[0], rows.len() * CELL[1]];
        let mut sheet = vec![[196u8, 201, 196]; w * h];
        for (r, row) in rows.iter().enumerate() {
            for (c, (person, turn)) in row.iter().enumerate() {
                let mut actor = Actor::new(&style, person, &calm, Action::Idle);
                actor.phase = 0.3;
                let frame = Frame {
                    width: CELL[0],
                    height: CELL[1],
                    under: 0,
                    tall: 820.0,
                    close: Some(0.46),
                };
                let seen = Seen {
                    yaw: *turn,
                    pitch: if above && c == 3 { 55.0 } else { 8.0 },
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
                            to[i] = ((u32::from(p[i]) * solid + u32::from(to[i]) * (255 - solid))
                                / 255) as u8;
                        }
                    }
                }
            }
        }
        let mut ppm = format!("P6 {w} {h} 255\n").into_bytes();
        ppm.extend(sheet.iter().flatten());
        let file = format!("{stem}-{name}.ppm");
        std::fs::write(&file, ppm)?;
        println!("{file}: {} rows", rows.len());
    }
    Ok(())
}
