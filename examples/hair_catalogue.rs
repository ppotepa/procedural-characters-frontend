//! The named cuts of hair or beards on one sheet, and rows tried out from a file before they go into the table.
//!
//! `hair_catalogue OUT.ppm cuts|beards [FIRST [COUNT] | NAME,NAME,...]`: rows of the table;
//! `hair_catalogue OUT.ppm cuts|beards @FILE [NAME,NAME,...]`: rows of a file;
//! `hair_catalogue rust cuts|beards @FILE`: the rows of a file as lines of the table;
//! `hair_catalogue OUT.ppm long ...`: as `cuts`, seen down to the waist;
//! `hair_catalogue OUT.ppm faces @FILE`: the rows of a file with the face from near, from the front and half turned;
//! `hair_catalogue OUT.ppm way|beardway NAME,NAME [STEPS]`: the way from one cut or beard of the table toward another,
//! a row a step (six if none is given).
//!
//! Each row is one name seen from the front, half turned, from the side and from behind; the names are printed in
//! their order. A file holds one row a line: a name, then traits of a person as the text of the settings has them,
//! for example `bluntBob {"cut": "bob", "hair": {"ends": "line", "back": 0.55}}` or
//! `chinBeard {"beard": "goatee", "whiskers": {"lip": 0}}`. A name of the table comes before the measures set over
//! it; a line that begins with `#` is a note.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::person::{
    Beard, Cut, Ends, Feelings, Front, Hairdo, Hat, Moustache, Outline, Person, Run, Shave, Tie,
    Whiskers,
};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::style::ready;
use procedural_characters::figure::{paint, Seen, Settings};
use std::error::Error;

const CELL: [usize; 2] = [150, 200];
const TURNS: [f64; 4] = [0.0, 40.0, 90.0, 180.0];
/// Colours of hair, so that neighbours on a sheet are told apart.
const COLOURS: [u32; 5] = [0x6b4a2e, 0x9a4526, 0x2a211c, 0xc9a35c, 0x4a3524];
const USAGE: &str = "hair_catalogue OUT.ppm|rust cuts|beards|long|faces [FIRST [COUNT] | NAME,NAME,... | @FILE [NAME,NAME,...]]\nhair_catalogue OUT.ppm way|beardway NAME,NAME [STEPS]";

/// A value as it is written in the table.
trait Written {
    fn written(&self) -> String;
}
impl Written for f64 {
    fn written(&self) -> String {
        format!("{self:?}")
    }
}
impl Written for u8 {
    fn written(&self) -> String {
        self.to_string()
    }
}
impl Written for [f64; 3] {
    fn written(&self) -> String {
        format!("{self:?}")
    }
}
impl Written for Option<f64> {
    fn written(&self) -> String {
        format!("{self:?}")
    }
}
macro_rules! written {
    ($($kind:ident),*) => {$(
        impl Written for $kind {
            fn written(&self) -> String {
                format!("{}::{self:?}", stringify!($kind))
            }
        }
    )*};
}
written!(Run, Front, Tie, Shave, Ends, Moustache, Outline);

/// The measures in which a record is not the plain one, as the fields of a row.
macro_rules! unlike {
    ($row:expr, $plain:expr, $($field:ident),*) => {{
        let mut out: Vec<String> = Vec::new();
        $(if $row.$field != $plain.$field {
            out.push(format!("{}: {}", stringify!($field), $row.$field.written()));
        })*
        out
    }};
}

fn hair_row(hair: &Hairdo) -> Vec<String> {
    unlike!(
        hair,
        Hairdo::PLAIN,
        line,
        temples,
        peak,
        gone,
        skin,
        shave,
        shave_to,
        stubble,
        fade,
        top,
        sides,
        back,
        run,
        side,
        lift,
        stand,
        fall,
        messy,
        wave,
        turns,
        curl,
        lock,
        ends,
        hem,
        front,
        brow,
        tie,
        tie_at,
        tail,
        thick,
        sheen,
        tips,
        salt,
        ropes,
        band,
        parting
    )
}

fn whiskers_row(whiskers: &Whiskers) -> Vec<String> {
    unlike!(
        whiskers,
        Whiskers::NONE,
        lip,
        moustache,
        wide,
        droop,
        patch,
        chin,
        jaw,
        cheeks,
        burns,
        neck,
        high,
        join,
        outline,
        shade,
        plaits,
        grey,
        flare,
        curl
    )
}

/// The rows of a file, each set over the plain person of its place.
fn rows_of(
    file: &str,
    plain: &dyn Fn(usize) -> Person,
) -> Result<Vec<(String, Person)>, Box<dyn Error>> {
    let mut rows = Vec::new();
    for (n, line) in std::fs::read_to_string(file)?.lines().enumerate() {
        let (line, at) = (line.trim(), n + 1);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, traits) = line
            .split_once(char::is_whitespace)
            .ok_or_else(|| format!("line {at}: a name, then the traits"))?;
        let mut all = Settings {
            person: plain(rows.len()),
            ..Settings::default()
        };
        let left = all
            .read(&format!("{{\"person\": {traits}}}"))
            .ok_or_else(|| format!("line {at} ({name}): the traits are not an object of JSON"))?;
        if !left.is_empty() {
            return Err(format!(
                "line {at} ({name}): unknown or out of range: {}",
                left.join(", ")
            )
            .into());
        }
        rows.push((name.to_string(), all.person));
    }
    Ok(rows)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (out, what) = (args.first().ok_or(USAGE)?, args.get(1).ok_or(USAGE)?);
    // what is judged, and how it is framed: the room of a view, its turns, points to a body's height, and where the
    // middle of the head lies
    let (cuts, cell, turns, tall, close): (bool, [usize; 2], &[f64], f64, f64) = match what.as_str()
    {
        "cuts" | "way" => (true, CELL, &TURNS, 760.0, 0.42),
        "beards" | "beardway" => (false, CELL, &TURNS, 760.0, 0.42),
        // down to the waist, for long hair, tails and plaits
        "long" => (true, [130, 300], &TURNS, 520.0, 0.2),
        // the face from near, for the brows and what else is painted on it
        "faces" => (true, [230, 250], &TURNS[..2], 1700.0, 0.46),
        _ => return Err(USAGE.into()),
    };
    // the rows asked for: of a file or of the table; a run of them by number, or some by name
    let file = args.get(2).and_then(|a| a.strip_prefix('@'));
    let asked = match file {
        Some(_) => args.get(3).map_or("0", String::as_str),
        None => args.get(2).map_or("0", String::as_str),
    };
    let names: Vec<&str> = match asked.parse::<usize>() {
        Ok(_) => Vec::new(),
        Err(_) => asked.split(',').collect(),
    };
    let first: usize = asked.parse().unwrap_or(0);
    let count: usize = match file {
        Some(_) => usize::MAX,
        None => args.get(3).map_or(Ok(usize::MAX), |a| a.parse())?,
    };
    let wanted = |n: usize, word: &str| {
        if names.is_empty() {
            n >= first && n - first < count
        } else {
            names.contains(&word)
        }
    };
    let plain = |n: usize| {
        let mut p = Person::someone(3);
        (p.hat, p.age, p.balding, p.grey) = (Hat::None, 30.0, 0.0, Some(0.0));
        let c = COLOURS[n % COLOURS.len()];
        p.colors.hair = [(c >> 16) as u8, (c >> 8) as u8, c as u8];
        (p.hair, p.whiskers) = match cuts {
            true => (Hairdo::PLAIN, Whiskers::NONE),
            false => (Cut::Buzz.hairdo(), Whiskers::NONE),
        };
        p
    };
    let mut rows: Vec<(String, Person)> = Vec::new();
    let way = what.ends_with("way");
    match file {
        // the way from one row of the table toward another
        _ if way => {
            let (from, to) = asked.split_once(',').ok_or(USAGE)?;
            let steps = if count == usize::MAX { 6 } else { count.max(2) };
            for step in 0..steps {
                let share = step as f64 / (steps - 1) as f64;
                let mut p = plain(0);
                if cuts {
                    let (a, b) = (Cut::named(from), Cut::named(to));
                    let (a, b) = (a.ok_or("no such cut")?, b.ok_or("no such cut")?);
                    p.hair = a.hairdo().toward(&b.hairdo(), share);
                } else {
                    let (a, b) = (Beard::named(from), Beard::named(to));
                    let (a, b) = (a.ok_or("no such beard")?, b.ok_or("no such beard")?);
                    p.whiskers = a.whiskers().toward(&b.whiskers(), share);
                }
                rows.push((format!("{from} toward {to} {share:.2}"), p));
            }
        }
        Some(file) => rows.extend(
            rows_of(file, &plain)?
                .into_iter()
                .enumerate()
                .filter(|(n, row)| wanted(*n, &row.0))
                .map(|(_, row)| row),
        ),
        None if cuts => {
            for (n, cut) in Cut::ALL.iter().enumerate() {
                if wanted(n, cut.word()) {
                    let mut p = plain(n);
                    p.hair = cut.hairdo();
                    rows.push((cut.word().to_string(), p));
                }
            }
        }
        None => {
            for (n, beard) in Beard::ALL.iter().enumerate() {
                if wanted(n, beard.word()) {
                    let mut p = plain(n);
                    p.whiskers = beard.whiskers();
                    rows.push((beard.word().to_string(), p));
                }
            }
        }
    }
    if let Some(name) = names
        .iter()
        .find(|name| !way && !rows.iter().any(|row| row.0 == **name))
    {
        return Err(format!("no such name: {name}").into());
    }
    if out == "rust" {
        // the lines of the table: every row as what it has unlike the plain record
        for (name, person) in &rows {
            let (kind, of, fields, record, plain) = match cuts {
                true => (
                    "Cut",
                    Cut::named(name).map(|cut| format!("{cut:?}")),
                    hair_row(&person.hair),
                    "Hairdo",
                    "Hairdo::PLAIN",
                ),
                false => (
                    "Beard",
                    Beard::named(name).map(|beard| format!("{beard:?}")),
                    whiskers_row(&person.whiskers),
                    "Whiskers",
                    "Whiskers::NONE",
                ),
            };
            let Some(of) = of else {
                println!("        // {name}: not a name of the table");
                continue;
            };
            println!("        {kind}::{of} => {record} {{");
            for field in fields {
                println!("            {field},");
            }
            println!("            ..{plain}");
            println!("        }},");
        }
        return Ok(());
    }
    let profile = ready()
        .into_iter()
        .find(|p| p.name == "prerender")
        .ok_or("no such profile")?;
    let style = profile.style(1.0);
    let [w, h] = [turns.len() * cell[0], rows.len() * cell[1]];
    let mut sheet = vec![[196u8, 201, 196]; w * h];
    let (calm, mut painter) = (Feelings::default(), Painter::default());
    for (r, (name, person)) in rows.iter().enumerate() {
        println!("{r:3} {name}");
        for (c, turn) in turns.iter().enumerate() {
            let mut actor = Actor::new(&style, person, &calm, Action::Idle);
            actor.phase = 0.3;
            let frame = Frame {
                width: cell[0],
                height: cell[1],
                under: 0,
                tall,
                close: Some(close),
            };
            let seen = Seen {
                yaw: *turn,
                pitch: 6.0,
            };
            let Some(picture) = paint(&mut painter, &[actor], 1.0, &seen, frame) else {
                continue;
            };
            for y in 0..cell[1] {
                for x in 0..cell[0] {
                    let p = &picture.rgba[(y * cell[0] + x) * 4..][..4];
                    let to = &mut sheet[(r * cell[1] + y) * w + c * cell[0] + x];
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
