use procedural_characters::{
    geometry::decode_record,
    renderer::{render_character, render_record, View},
};
use std::{fs, io::Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let input = args.next().ok_or("expected PCGE input")?;
    let output = args.next().ok_or("expected PPM output")?;
    let flags: Vec<_> = args.collect();
    let shadows = flags.iter().any(|arg| arg == "--shadows");
    let retro = flags.iter().any(|arg| arg == "--psx");
    let parts = decode_record(&fs::read(input)?)?;
    let pigments = [
        [165, 111, 76],
        [213, 206, 194],
        [105, 72, 48],
        [33, 26, 27],
        [45, 31, 25],
        [78, 42, 38],
        [146, 96, 81],
        [133, 62, 70],
        [228, 214, 178],
        [112, 67, 61],
        [155, 95, 89],
        [55, 28, 30],
        [229, 211, 182],
        [146, 61, 75],
        [39, 28, 26],
        [28, 25, 24],
        [177, 132, 62],
        [62, 34, 29],
    ];
    let mut tile = if parts.appearance.is_some() {
        render_character(
            &parts,
            512,
            View {
                shadows,
                ..View::default()
            },
        )?
    } else {
        render_record(
            &parts,
            512,
            View {
                shadows,
                ..View::default()
            },
            &pigments,
        )?
    };
    if retro {
        use procedural_characters::{
            postfx::{apply, Options, Quantizer},
            TonalAdjustments,
        };
        apply(
            &mut tile,
            Quantizer::Psx,
            &Options {
                tone: TonalAdjustments {
                    amount: 100,
                    contrast: 12.0,
                    saturation: 14.0,
                    alpha: 128,
                },
                edges: 28.0,
                use_depth: true,
                features: 25.0,
            },
            None,
        )?;
    }
    let visible = tile
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[3] != 0)
        .count();
    if visible == 0 {
        return Err("empty portrait".into());
    }
    let mut file = std::io::BufWriter::new(fs::File::create(output)?);
    write!(file, "P6\n{} {}\n255\n", tile.size, tile.size)?;
    for pixel in tile.rgba.as_chunks::<4>().0 {
        if pixel[3] == 0 {
            file.write_all(&[49, 66, 76])?;
        } else {
            file.write_all(&pixel[..3])?;
        }
    }
    file.flush()?;
    println!("{visible} visible pixels");
    Ok(())
}
