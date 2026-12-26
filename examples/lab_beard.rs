//! A sheet of beards: `lab_beard OUT.ppm [SET]`. Each row is one person seen from the front, half turned, from the side
//! and from behind.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::person::{
    Beard, Cut, Feelings, Hat, Moustache, Outline, Person, Whiskers,
};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::scene::Scene;
use procedural_characters::figure::style::ready;
use procedural_characters::figure::{build_figure, paint, Seen};
use std::error::Error;

const SCALE: usize = 1;
const CELL: [usize; 2] = [220 * SCALE, 250 * SCALE];
const TURNS: [f64; 4] = [0.0, 40.0, 90.0, 180.0];

fn rows(set: &str) -> Vec<Whiskers> {
    let none = Whiskers::NONE;
    let full = Whiskers {
        lip: 1.0,
        chin: 0.2,
        jaw: 0.13,
        cheeks: 0.12,
        burns: 0.1,
        ..none
    };
    match set {
        "big" => vec![full, Whiskers { jaw: 0.06, ..none }],
        "one" => vec![
            Whiskers { chin: 0.13, ..none },
            Whiskers { chin: 0.2, ..none },
            Whiskers {
                lip: 1.1,
                chin: 0.18,
                jaw: 0.15,
                cheeks: 0.14,
                burns: 0.1,
                outline: Outline::Square,
                ..none
            },
        ],
        "zones" => vec![
            full,
            Whiskers {
                chin: 0.08,
                jaw: 0.05,
                cheeks: 0.04,
                burns: 0.04,
                high: -8.0,
                outline: Outline::Square,
                ..full
            },
            Whiskers {
                lip: 1.0,
                wide: 0.17,
                chin: 0.16,
                ..none
            },
            Whiskers { chin: 0.16, ..none },
            Whiskers { jaw: 0.06, ..none },
            Whiskers {
                lip: 1.2,
                wide: 0.24,
                droop: 0.08,
                cheeks: 0.11,
                burns: 0.11,
                ..none
            },
            Whiskers {
                burns: 0.04,
                ..none
            },
            Whiskers {
                burns: 0.14,
                ..none
            },
            Whiskers {
                patch: 0.07,
                ..none
            },
            Whiskers { neck: 0.12, ..none },
        ],
        "long" => [
            Outline::Round,
            Outline::Square,
            Outline::Point,
            Outline::Fork,
        ]
        .into_iter()
        .flat_map(|outline| {
            [
                Whiskers {
                    chin: 0.34,
                    outline,
                    ..full
                },
                Whiskers {
                    chin: 0.9,
                    jaw: 0.18,
                    cheeks: 0.16,
                    lip: 1.2,
                    wide: 0.22,
                    droop: 0.12,
                    outline,
                    ..full
                },
            ]
        })
        .collect(),
        "lips" => {
            let m = |moustache, lip, wide, droop| Whiskers {
                moustache,
                lip,
                wide,
                droop,
                ..none
            };
            vec![
                m(Moustache::Plain, 1.0, 0.2, 0.02),
                m(Moustache::Drooping, 1.0, 0.24, 0.2),
                m(Moustache::Walrus, 1.4, 0.22, 0.1),
                m(Moustache::Handlebar, 1.0, 0.3, -0.06),
                m(Moustache::Pencil, 1.0, 0.17, 0.02),
                m(Moustache::Horseshoe, 1.0, 0.18, 0.18),
                Whiskers {
                    moustache: Moustache::Walrus,
                    lip: 1.3,
                    ..full
                },
                Whiskers {
                    moustache: Moustache::Horseshoe,
                    droop: 0.2,
                    shade: 0.5,
                    ..m(Moustache::Horseshoe, 1.2, 0.18, 0.2)
                },
            ]
        }
        "wide" => [Moustache::Plain, Moustache::Handlebar]
            .into_iter()
            .flat_map(|moustache| {
                [0.1, 0.2, 0.3, 0.4].map(|wide| Whiskers {
                    moustache,
                    lip: 1.0,
                    wide,
                    ..none
                })
            })
            .collect(),
        "forms" => [
            (Moustache::Chevron, 1.3, 0.19, 0.04),
            (Moustache::Chevron, 1.8, 0.3, 0.3),
            (Moustache::Chevron, 0.4, 0.1, -0.08),
            (Moustache::Points, 0.8, 0.36, -0.03),
            (Moustache::Points, 1.8, 0.4, 0.3),
        ]
        .map(|(moustache, lip, wide, droop)| Whiskers {
            moustache,
            lip,
            wide,
            droop,
            ..none
        })
        .into(),
        _ => {
            let mut v: Vec<Whiskers> = [0.15, 0.3, 0.6, 1.0]
                .into_iter()
                .map(|shade| Whiskers { shade, ..none })
                .collect();
            v.push(Whiskers {
                lip: 1.0,
                chin: 0.14,
                shade: 0.5,
                ..none
            });
            v.push(Whiskers {
                chin: 0.6,
                plaits: 1,
                ..full
            });
            v.push(Whiskers {
                chin: 0.6,
                plaits: 2,
                ..full
            });
            v.push(Beard::Braided.whiskers());
            v.push(Whiskers {
                chin: 1.4,
                outline: Outline::Point,
                ..full
            });
            v
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().ok_or("lab_beard OUT.ppm [SET]")?;
    let set = args.get(1).map_or("zones", String::as_str);
    let profile = ready()
        .into_iter()
        .find(|p| p.name == "prerender")
        .ok_or("no such profile")?;
    let mut style = profile.style(1.0);
    // to tell a shadow of the picture from a turn of the surface: `SET noshadow`
    if args.get(2).is_some_and(|a| a == "noshadow") {
        (style.cast, style.corners) = (0.0, 0.0);
    }
    let people: Vec<Person> = rows(if set == "hash" { "one" } else { set })
        .into_iter()
        .map(|w| {
            let mut p = Person::someone(3);
            (p.hair, p.whiskers, p.hat, p.age, p.balding) =
                (Cut::Shaved.hairdo(), w, Hat::None, 35.0, 0.0);
            p.colors.hair = [0x8a, 0x52, 0x2c];
            p.grey = Some(0.0);
            p
        })
        .collect();
    // `OUT hash`: one line a named beard, a sum over all that is built, to compare before and after a change
    if set == "hash" {
        for beard in Beard::ALL {
            let mut p = Person::someone(3);
            p.whiskers = beard.whiskers();
            let calm = Feelings::default();
            let actor = Actor::new(&style, &p, &calm, Action::Idle);
            let mut scene = Scene::new(1.0);
            build_figure(
                &mut scene,
                &actor,
                1.0,
                &Seen {
                    yaw: 0.0,
                    pitch: 0.0,
                },
            );
            let mut sum = 0xcbf2_9ce4_8422_2325_u64;
            let mut add = |x: u64| sum = (sum ^ x).wrapping_mul(0x0100_0000_01b3);
            for v in &scene.vertices {
                for x in v.place() {
                    add(x.to_bits());
                }
                for x in v.slope.iter().chain(&v.on) {
                    add(u64::from(x.to_bits()));
                }
            }
            for t in &scene.triangles {
                t.of.iter().for_each(|&i| add(u64::from(i)));
            }
            println!("{beard:?} {sum:016x}");
        }
        return Ok(());
    }
    // triangles of each beard of the sheet
    let counts: Vec<usize> = people
        .iter()
        .map(|p| {
            let calm = Feelings::default();
            let actor = Actor::new(&style, p, &calm, Action::Idle);
            let mut scene = Scene::new(1.0);
            let seen = Seen {
                yaw: 0.0,
                pitch: 0.0,
            };
            build_figure(&mut scene, &actor, 1.0, &seen);
            let of = |t: &&procedural_characters::figure::scene::Triangle| {
                scene.parts[usize::from(t.part)].starts_with("beard")
            };
            scene.triangles.iter().filter(of).count()
        })
        .collect();
    println!("beard triangles: {counts:?}");
    let [w, h] = [TURNS.len() * CELL[0], people.len() * CELL[1]];
    let mut sheet = vec![[196u8, 201, 196]; w * h];
    let (calm, mut painter) = (Feelings::default(), Painter::default());
    for (r, person) in people.iter().enumerate() {
        for (c, turn) in TURNS.iter().enumerate() {
            let mut actor = Actor::new(&style, person, &calm, Action::Idle);
            actor.phase = 0.3;
            // a long beard needs the chest in the picture
            let long = person.whiskers.chin > 0.3;
            let frame = Frame {
                width: CELL[0],
                height: CELL[1],
                under: 0,
                tall: if long { 660.0 } else { 920.0 } * SCALE as f64,
                close: Some(if long { 0.36 } else { 0.44 }),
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
