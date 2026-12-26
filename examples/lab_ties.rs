//! Sheets for what is tied: `lab_ties OUT.ppm SHEET`. Each row is one hairdo seen from behind, half turned from
//! behind, from the side and from the front.
use procedural_characters::figure::actor::{Action, Actor, Body};
use procedural_characters::figure::hairdo::{Front, Hairdo, Run, Tie};
use procedural_characters::figure::person::{Beard, Cut, Feelings, Hat, Person, Whiskers};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::scene::Scene;
use procedural_characters::figure::style::{ready, Style};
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
        // worn with a hat (row 1 to 4 and 6) and in a braided beard (row 5)
        "hat" => vec![
            tied(Tie::Tail, 6.0),
            tied(Tie::Bun, -12.0),
            tied(Tie::Plait, -8.0),
            tied(Tie::Tails, 6.0),
            tied(Tie::None, 6.0),
            loose(Tie::TemplePlaits, 6.0),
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
        "bound" => [
            (1.0, -16.0, 1.0),
            (1.7, -16.0, 1.2),
            (0.2, 6.0, 0.6),
            (2.0, 40.0, 1.6),
        ]
        .iter()
        .map(|&(tail, at, thick)| Hairdo {
            tail,
            thick,
            ..tied(Tie::BoundTail, at)
        })
        .collect(),
        "low" => [-20.0, -5.0, 10.0, 24.0, 25.0, 35.0]
            .iter()
            .map(|&at| Hairdo {
                tie_at: at,
                ..Cut::LowTwinBraids.hairdo()
            })
            .collect(),
        "new" => vec![
            parted(Tie::Loops, -12.0),
            Hairdo {
                tail: 0.3,
                ..parted(Tie::Loops, 30.0)
            },
            tied(Tie::SideKnot, 38.0),
            Hairdo {
                band: 0.05,
                ..tied(Tie::Tail, 6.0)
            },
        ],
        "temple" => [(0.7, 6.0), (2.0, 30.0)]
            .iter()
            .map(|&(tail, at)| Hairdo {
                tail,
                ..loose(Tie::TemplePlaits, at)
            })
            .collect(),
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

/// The points of what is tied, in head heights.
fn tied_points(style: &Style, hair: Hairdo) -> Vec<[f64; 3]> {
    let person = Person {
        hair,
        ..Person::PLAIN
    };
    let calm = Feelings::default();
    let actor = Actor::new(style, &person, &calm, Action::Idle);
    let mut scene = Scene::new(0.8);
    let marks = build_figure(&mut scene, &actor, 0.0, &Seen::default());
    let h = Body::new(&person, style).h;
    let tied = ["hair tail", "hair knot", "hair plait", "tie"];
    let mut used: Vec<usize> = scene
        .triangles
        .iter()
        .filter(|t| tied.contains(&scene.parts[usize::from(t.part)].as_str()))
        .flat_map(|t| t.of)
        .map(|i| i as usize)
        .collect();
    used.sort_unstable();
    used.dedup();
    used.into_iter()
        .map(|i| {
            let p = scene.vertices[i].place();
            std::array::from_fn(|a| (p[a] - marks.head[a]) / h)
        })
        .collect()
}

/// The largest move of a point: paired by order where the count stays, else to the nearest of the other figure.
fn moved(a: &[[f64; 3]], b: &[[f64; 3]]) -> f64 {
    let d = |p: &[f64; 3], q: &[f64; 3]| (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>();
    if a.len() == b.len() {
        return a
            .iter()
            .zip(b)
            .map(|(p, q)| d(p, q))
            .fold(0.0, f64::max)
            .sqrt();
    }
    let one = |a: &[[f64; 3]], b: &[[f64; 3]]| {
        a.iter()
            .map(|p| b.iter().map(|q| d(p, q)).fold(f64::MAX, f64::min))
            .fold(0.0, f64::max)
    };
    one(a, b).max(one(b, a)).sqrt()
}

/// Every measure turned in steps of a thousandth over its range, on a row of every kind of tie.
fn sweep(style: &Style, only: Option<&str>) {
    type Of = fn(&mut Hairdo, f64);
    let measures: [(&str, [f64; 2], f64, Of); 7] = [
        ("tail", Hairdo::TAIL, 0.001, |h, v| h.tail = v),
        ("thick", Hairdo::THICK, 0.001, |h, v| h.thick = v),
        ("tie_at", Hairdo::TIE_AT, 0.1, |h, v| h.tie_at = v),
        ("lock", Hairdo::LOCK, 0.001, |h, v| h.lock = v),
        ("wave", Hairdo::WAVE, 0.001, |h, v| h.wave = v),
        ("turns", Hairdo::TURNS, 0.01, |h, v| h.turns = v),
        ("curl", Hairdo::SHARE, 0.01, |h, v| h.curl = v),
    ];
    let row = |tie: Tie, tie_at: f64, base: Cut| Hairdo {
        tie,
        tie_at,
        ..base.hairdo()
    };
    let kinds = [
        ("Tail", row(Tie::Tail, 10.0, Cut::Ponytail)),
        ("TopTail", row(Tie::Tail, 76.0, Cut::Ponytail)),
        ("Tails", row(Tie::Tails, 30.0, Cut::Ponytail)),
        ("SideTail", row(Tie::SideTail, 30.0, Cut::Ponytail)),
        ("SideTailHigh", row(Tie::SideTail, 60.0, Cut::Ponytail)),
        ("HalfTail", row(Tie::HalfTail, 22.0, Cut::HalfUp)),
        ("Bun", row(Tie::Bun, 38.0, Cut::Bun)),
        ("Buns", row(Tie::Buns, 48.0, Cut::Bun)),
        ("HalfBun", row(Tie::HalfBun, 42.0, Cut::HalfUp)),
        ("Plait", row(Tie::Plait, -6.0, Cut::Braid)),
        ("HighPlait", row(Tie::Plait, 50.0, Cut::Braid)),
        ("Plaits", row(Tie::Plaits, -12.0, Cut::TwinBraids)),
        ("PlaitsBack", row(Tie::Plaits, 32.0, Cut::TwinBraids)),
        ("SidePlait", row(Tie::SidePlait, 15.0, Cut::SideBraid)),
        ("Crown", row(Tie::Crown, 44.0, Cut::Crown)),
        ("TemplePlaits", row(Tie::TemplePlaits, 8.0, Cut::HalfUp)),
        ("BoundTail", row(Tie::BoundTail, -10.0, Cut::LowTail)),
        ("RopeTail", row(Tie::Tail, 10.0, Cut::RowBraidsTail)),
        ("Loops", row(Tie::Loops, -12.0, Cut::TwinBraids)),
        ("SideKnot", row(Tie::SideKnot, 20.0, Cut::Bun)),
    ];
    let mut jobs = Vec::new();
    for (kind, hair) in kinds {
        for m in measures {
            if only.is_none_or(|o| o == m.0) {
                jobs.push((kind, hair, m));
            }
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let found = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..12 {
            scope.spawn(|| loop {
                let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&(kind, hair, (what, [lo, hi], by, set))) = jobs.get(n) else {
                    break;
                };
                let (mut most, mut at) = (0.0, lo);
                let mut was: Vec<[f64; 3]> = Vec::new();
                let steps = ((hi - lo) / by).round() as usize;
                for i in 0..=steps {
                    let v = lo + (hi - lo) * i as f64 / steps as f64;
                    let mut hair = hair;
                    set(&mut hair, v);
                    let now = tied_points(style, hair);
                    // where the form itself changes, at a stated threshold, nothing is measured
                    let edge = what == "tie_at"
                        && [20.0, 25.0, 30.0, 40.0]
                            .iter()
                            .any(|e| v - by * 1.01 < *e && v + by * 0.01 >= *e)
                        && matches!(hair.tie, Tie::SideTail | Tie::Plaits);
                    if i > 0 && !edge {
                        let d = moved(&was, &now);
                        if d > most {
                            (most, at) = (d, v);
                        }
                    }
                    was = now;
                }
                found
                    .lock()
                    .unwrap()
                    .push((n, format!("{kind:<13} {what:<7} {most:.4} at {at:.3}")));
            });
        }
    });
    let mut found = found.into_inner().unwrap();
    found.sort();
    for (_, line) in found {
        println!("{line}");
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().ok_or("lab_ties OUT.ppm SHEET [close]")?;
    let name = args.get(1).map_or("cuts", String::as_str);
    let close: f64 = args.get(2).map_or(Ok(0.32), |s| s.parse()).unwrap_or(0.32);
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
    if name == "sweep" {
        sweep(&style, args.get(2).map(String::as_str));
        return Ok(());
    }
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
