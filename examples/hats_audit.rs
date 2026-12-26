//! Named cuts and beards under hats on one sheet, to look at what `checks/hats.rs` counts.
//!
//! `hats_audit OUT.ppm PAIRS`: `PAIRS` is `hat:cut` or `hat:beard:NAME`, parted by commas; `hat` may be `none`. Each
//! pair is drawn from the front and from the side, four pairs a line; the pairs are printed in their order.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::person::{Beard, Cut, Feelings, Hairdo, Hat, Person, Whiskers};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::style::ready;
use procedural_characters::figure::{paint, Seen};
use std::error::Error;

const CELL: [usize; 2] = [170, 250];
const TURNS: [f64; 2] = [0.0, 90.0];
const PAIRS: usize = 4;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "hats_audit OUT.ppm hat:cut,hat:beard:NAME,...";
    let (out, asked) = (args.first().ok_or(usage)?, args.get(1).ok_or(usage)?);
    let profile = ready()
        .into_iter()
        .find(|p| p.name == "prerender")
        .ok_or("no such profile")?;
    let style = profile.style(1.0);
    let pairs: Vec<&str> = asked.split(',').collect();
    let cell = [CELL[0] * TURNS.len(), CELL[1]];
    let [w, h] = [PAIRS * cell[0], pairs.len().div_ceil(PAIRS) * cell[1]];
    let mut sheet = vec![[196u8, 201, 196]; w * h];
    let (calm, mut painter) = (Feelings::default(), Painter::default());
    for (n, pair) in pairs.iter().enumerate() {
        println!("{n} {pair}");
        let mut person = Person::someone(3);
        (person.age, person.balding, person.grey) = (30.0, 0.0, Some(0.0));
        person.colors.hair = [0x9a, 0x45, 0x26];
        (person.hair, person.whiskers) = (Hairdo::PLAIN, Whiskers::NONE);
        let (hat, worn) = pair.split_once(':').ok_or(usage)?;
        person.hat = Hat::named(hat).ok_or("no such hat")?;
        match worn.strip_prefix("beard:") {
            Some(name) => person.whiskers = Beard::named(name).ok_or("no such beard")?.whiskers(),
            None => person.hair = Cut::named(worn).ok_or("no such cut")?.hairdo(),
        }
        for (c, turn) in TURNS.iter().enumerate() {
            let mut actor = Actor::new(&style, &person, &calm, Action::Idle);
            actor.phase = 0.3;
            let frame = Frame {
                width: CELL[0],
                height: CELL[1],
                under: 0,
                tall: 700.0,
                close: Some(0.36),
            };
            let seen = Seen {
                yaw: *turn,
                pitch: 6.0,
            };
            let Some(picture) = paint(&mut painter, &[actor], 1.0, &seen, frame) else {
                continue;
            };
            let [left, top] = [(n % PAIRS) * cell[0] + c * CELL[0], n / PAIRS * cell[1]];
            for y in 0..CELL[1] {
                for x in 0..CELL[0] {
                    let p = &picture.rgba[(y * CELL[0] + x) * 4..][..4];
                    let to = &mut sheet[(top + y) * w + left + x];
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
    Ok(())
}
