//! Draws people on the jointed skeleton as PPM pictures: `draw_figure PROFILE ACTION OUT_DIR [PEOPLE] [2d|3d]`.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::person::{Feelings, Person};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::style::{ready, Kind};
use procedural_characters::figure::{paint, Seen};
use std::error::Error;
use std::time::Instant;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [profile, action, out, rest @ ..] = args.as_slice() else {
        return Err("draw_figure PROFILE ACTION OUT_DIR [PEOPLE] [2d|3d]".into());
    };
    let profile = ready()
        .into_iter()
        .find(|p| p.name == *profile)
        .ok_or("no such profile")?;
    let action = Action::named(action).ok_or("no such action")?;
    let people = rest.first().map_or(Ok(6), |n| n.parse::<u32>())?;
    let mut style = profile.style(1.0);
    if let Some(kind) = rest.get(1) {
        style.kind = Kind::named(kind).ok_or("2d or 3d")?;
    }
    std::fs::create_dir_all(out)?;
    let tall = style.size as usize;
    let frame = Frame {
        width: tall * 3 / 2,
        height: tall * 7 / 5,
        under: tall / 7,
        tall: style.size,
        close: None,
    };
    let (calm, mut painter) = (Feelings::default(), Painter::default());
    for n in 1..=people {
        let person = Person::someone(n);
        let mut who = Actor::new(&style, &person, &calm, action);
        who.phase = 0.3;
        let begun = Instant::now();
        let seen = Seen {
            yaw: 30.0,
            pitch: style.pitch,
        };
        let picture = paint(&mut painter, &[who], 1.0, &seen, frame).ok_or("nobody to draw")?;
        let took = begun.elapsed();
        let mut ppm = format!("P6 {} {} 255\n", picture.width, picture.height).into_bytes();
        for p in picture.rgba.chunks(4) {
            let solid = u32::from(p[3]);
            let ground = [143, 163, 123];
            ppm.extend(
                (0..3).map(|i| ((u32::from(p[i]) * solid + ground[i] * (255 - solid)) / 255) as u8),
            );
        }
        let path = format!("{out}/{n}.ppm");
        std::fs::write(&path, ppm)?;
        println!("{path}: {:.1} ms", took.as_secs_f64() * 1000.0);
    }
    Ok(())
}
