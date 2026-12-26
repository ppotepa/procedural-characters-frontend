//! The named cuts of hair or beards on one sheet: `hair_catalogue OUT.ppm cuts|beards [FIRST [COUNT] | NAME,NAME,...]`.
//! Each row is one name seen from the front, half turned, from the side and from behind; the names are printed in
//! their order.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::person::{Beard, Cut, Feelings, Hat, Person, Whiskers};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::style::ready;
use procedural_characters::figure::{paint, Seen};
use std::error::Error;

const CELL: [usize; 2] = [150, 170];
const TURNS: [f64; 4] = [0.0, 40.0, 90.0, 180.0];
/// Colours of hair, so that neighbours on a sheet are told apart.
const COLOURS: [u32; 5] = [0x6b4a2e, 0x9a4526, 0x2a211c, 0xc9a35c, 0x4a3524];

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "hair_catalogue OUT.ppm cuts|beards [FIRST [COUNT] | NAME,NAME,...]";
    let (out, what) = (args.first().ok_or(usage)?, args.get(1).ok_or(usage)?);
    // the rows asked for: a run of them by number, or some by name
    let asked = args.get(2).map_or("0", String::as_str);
    let names: Vec<&str> = match asked.parse::<usize>() {
        Ok(_) => Vec::new(),
        Err(_) => asked.split(',').collect(),
    };
    let first: usize = asked.parse().unwrap_or(0);
    let count: usize = args.get(3).map_or(Ok(usize::MAX), |a| a.parse())?;
    let wanted = |n: usize, word: &str| {
        if names.is_empty() {
            n >= first && n - first < count
        } else {
            names.contains(&word)
        }
    };
    let profile = ready()
        .into_iter()
        .find(|p| p.name == "prerender")
        .ok_or("no such profile")?;
    let style = profile.style(1.0);
    let plain = |n: usize| {
        let mut p = Person::someone(3);
        (p.hat, p.age, p.balding, p.grey) = (Hat::None, 30.0, 0.0, Some(0.0));
        let c = COLOURS[n % COLOURS.len()];
        p.colors.hair = [(c >> 16) as u8, (c >> 8) as u8, c as u8];
        p
    };
    let mut rows: Vec<(&str, Person)> = Vec::new();
    match what.as_str() {
        "cuts" => {
            for (n, cut) in Cut::ALL.iter().enumerate() {
                if !wanted(n, cut.word()) {
                    continue;
                }
                let mut p = plain(n);
                (p.hair, p.whiskers) = (cut.hairdo(), Whiskers::NONE);
                rows.push((cut.word(), p));
            }
        }
        "beards" => {
            for (n, beard) in Beard::ALL.iter().enumerate() {
                if !wanted(n, beard.word()) {
                    continue;
                }
                let mut p = plain(n);
                (p.hair, p.whiskers) = (Cut::Buzz.hairdo(), beard.whiskers());
                rows.push((beard.word(), p));
            }
        }
        _ => return Err(usage.into()),
    }
    if let Some(name) = names
        .iter()
        .find(|name| !rows.iter().any(|row| row.0 == **name))
    {
        return Err(format!("no such name: {name}").into());
    }
    let [w, h] = [TURNS.len() * CELL[0], rows.len() * CELL[1]];
    let mut sheet = vec![[196u8, 201, 196]; w * h];
    let (calm, mut painter) = (Feelings::default(), Painter::default());
    for (r, (name, person)) in rows.iter().enumerate() {
        println!("{r:3} {name}");
        for (c, turn) in TURNS.iter().enumerate() {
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
