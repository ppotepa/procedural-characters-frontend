//! A sheet of heads to judge hair and beards by: `hair_lab OUT.ppm [PROFILE]`. Each row is one person seen from the
//! front, half turned, from the side and from behind; a last row shows one cut going bald.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::person::{Beard, Cut, Feelings, Hat, Person};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::style::ready;
use procedural_characters::figure::{paint, Seen};
use std::error::Error;

const CELL: [usize; 2] = [150, 170];
const TURNS: [f64; 4] = [0.0, 40.0, 90.0, 180.0];

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().ok_or("hair_lab OUT.ppm [PROFILE]")?;
    let name = args.get(1).map_or("prerender", String::as_str);
    let profile = ready()
        .into_iter()
        .find(|p| p.name == name)
        .ok_or("no such profile")?;
    let style = profile.style(1.0);
    let who = |cut: Cut, beard: Beard, hair: u32, bald: f64, age: f64| {
        let mut p = Person::someone(3);
        (p.hair, p.whiskers, p.hat, p.age, p.balding) =
            (cut.hairdo(), beard.whiskers(), Hat::None, age, bald);
        p.colors.hair = [(hair >> 16) as u8, (hair >> 8) as u8, hair as u8];
        p.grey = Some(0.0);
        p
    };
    let (brown, red, black, fair) = (0x6b4a2e, 0x9a4526, 0x2a211c, 0xc9a35c);
    let mut rows: Vec<Vec<(Person, f64)>> = Vec::new();
    let people = [
        who(Cut::Crop, Beard::None, brown, 0.0, 28.0),
        who(Cut::HighTail, Beard::None, red, 0.0, 24.0),
        who(Cut::SidePart, Beard::Trimmed, black, 0.0, 35.0),
        who(Cut::Bowl, Beard::Moustache, fair, 0.0, 30.0),
        who(Cut::Long, Beard::None, brown, 0.0, 26.0),
        who(Cut::Bob, Beard::None, black, 0.0, 30.0),
        who(Cut::Curls, Beard::Full, red, 0.0, 40.0),
        who(Cut::Waves, Beard::Long, fair, 0.0, 50.0),
        who(Cut::CloseCurls, Beard::Goatee, black, 0.0, 30.0),
        who(Cut::Ponytail, Beard::LongMoustache, brown, 0.0, 33.0),
    ];
    for p in people {
        rows.push(TURNS.iter().map(|t| (p.clone(), *t)).collect());
    }
    // one cut, going bald
    for cut in [Cut::SidePart, Cut::Long] {
        for turn in [0.0, 140.0] {
            rows.push(
                [0.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]
                    .iter()
                    .map(|s| (who(cut, Beard::None, brown, *s, 45.0), turn))
                    .collect(),
            );
        }
    }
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
                tall: 760.0,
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
