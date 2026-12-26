//! A named cut or beard in an action, beside the same person standing, to look at what `checks/moves.rs` counts.
//!
//! `moves_audit OUT.ppm CASES`: a case is `name/action/yaw/moment` or with `/cloak` after it, `name` a cut or
//! `beard:NAME`; cases are parted by commas, three a line, and printed in their order.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::person::{Beard, Cut, Feelings, Held, Over, Person};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::style::ready;
use procedural_characters::figure::{paint, Seen};
use std::error::Error;

const CELL: [usize; 2] = [230, 300];
const PAIRS: usize = 3;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "moves_audit OUT.ppm name/action/yaw/moment[/cloak],...";
    let (out, asked) = (args.first().ok_or(usage)?, args.get(1).ok_or(usage)?);
    let profile = ready()
        .into_iter()
        .find(|p| p.name == "prerender")
        .ok_or("no such profile")?;
    let style = profile.style(1.0);
    let cases: Vec<&str> = asked.split(',').collect();
    let cell = [CELL[0] * 2, CELL[1]];
    let [w, h] = [PAIRS * cell[0], cases.len().div_ceil(PAIRS) * cell[1]];
    let mut sheet = vec![[196u8, 201, 196]; w * h];
    let (calm, mut painter) = (Feelings::default(), Painter::default());
    for (n, case) in cases.iter().enumerate() {
        println!("{n} {case}");
        let mut words = case.split('/');
        let mut next = || words.next().ok_or(usage);
        let (worn, does) = (next()?, next()?);
        let (yaw, moment): (f64, f64) = (next()?.parse()?, next()?.parse()?);
        let mut person = Person::PLAIN;
        if words.next() == Some("cloak") {
            person.over = Over::Cloak;
        }
        match worn.strip_prefix("beard:") {
            Some(name) => person.whiskers = Beard::named(name).ok_or("no such beard")?.whiskers(),
            None => person.hair = Cut::named(worn).ok_or("no such cut")?.hairdo(),
        }
        person.colors.hair = [0x9a, 0x45, 0x26];
        let action = *Action::ALL
            .iter()
            .find(|a| a.word() == does)
            .ok_or("no such action")?;
        for (c, (action, moment)) in [(action, moment), (Action::Idle, 0.0)]
            .into_iter()
            .enumerate()
        {
            let mut person = person.clone();
            if matches!(action, Action::Strike | Action::Defend) {
                person.held = Held::Sword;
            }
            let mut actor = Actor::new(&style, &person, &calm, action);
            actor.phase = moment;
            let frame = Frame {
                width: CELL[0],
                height: CELL[1],
                under: 0,
                tall: 620.0,
                close: Some(0.3),
            };
            let seen = Seen { yaw, pitch: 6.0 };
            let Some(picture) = paint(&mut painter, &[actor], moment * 2.0, &seen, frame) else {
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
