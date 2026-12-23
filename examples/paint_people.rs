//! Paint people without a browser: `paint_people <seed> <size> <output-folder>` writes one PPM a person.
use procedural_characters::{
    character::{gallery, Pose},
    svg::{Options, Portrait, Style, View},
};
use std::{fs, path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let seed = args.next().ok_or("expected a seed")?;
    let size: usize = args.next().ok_or("expected a size")?.parse()?;
    let folder = PathBuf::from(args.next().ok_or("expected an output folder")?);
    fs::create_dir_all(&folder)?;
    for (i, person) in gallery(&seed)?.iter().enumerate() {
        let start = Instant::now();
        let mut portrait = Portrait::new(person, &Options::default());
        portrait.set_style(&Style::NATURAL);
        portrait.draw(&Pose::default());
        let built = start.elapsed();
        let rgba = portrait.paint(&View::whole(size));
        println!(
            "{i}: built in {built:.1?}, painted in {:.1?}",
            start.elapsed() - built
        );
        let mut out = format!("P6\n{size} {size}\n255\n").into_bytes();
        for p in rgba.as_chunks::<4>().0 {
            let a = u32::from(p[3]);
            let over = |c: u8, under: u32| ((u32::from(c) * a + under * (255 - a)) / 255) as u8;
            out.extend([over(p[0], 49), over(p[1], 66), over(p[2], 76)]);
        }
        fs::write(folder.join(format!("{i:02}.ppm")), out)?;
    }
    Ok(())
}
