use procedural_characters::{
    geometry::decode_record,
    materials::Lighting,
    renderer::{render_character, View},
};
use std::io::{BufWriter, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("expected PCGE input")?;
    let size = args.next().ok_or("expected size")?.parse()?;
    let yaw = args.next().ok_or("expected yaw")?.parse()?;
    let shadows = args.next().is_some_and(|arg| arg == "1");
    fn number(args: &mut impl Iterator<Item = String>) -> Result<f32, Box<dyn std::error::Error>> {
        Ok(args.next().unwrap_or_else(|| "0".to_owned()).parse()?)
    }
    let pitch = number(&mut args)?;
    let roll = number(&mut args)?;
    let nod = number(&mut args)?;
    let breath = number(&mut args)?;
    let hair_swing = [number(&mut args)?, number(&mut args)?];
    let record = decode_record(&std::fs::read(path)?)?;
    let tile = render_character(
        &record,
        size,
        View {
            yaw,
            pitch,
            roll,
            nod,
            breath,
            hair_swing,
            shadows,
            key_light: [-0.62, -0.55, 0.6],
            lighting: Lighting {
                fill: 0.4,
                ..Lighting::default()
            },
            ..View::default()
        },
    )?;
    let mut output = BufWriter::new(std::io::stdout().lock());
    output.write_all(&tile.rgba)?;
    output.write_all(&tile.materials)?;
    for v in tile.depth {
        output.write_all(&v.to_le_bytes())?;
    }
    output.flush()?;
    Ok(())
}
