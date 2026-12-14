use procedural_characters::{
    atlas::AtlasPlan,
    geometry::decode_record,
    renderer::{render_character, View},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let output = args.next().ok_or("expected an output PNG")?;
    let inputs: Vec<_> = args.collect();
    let plan = AtlasPlan::new(inputs.len() as f64 * 125.0, 128, inputs.len(), 8)?;
    let mut frames = inputs.iter();
    let atlas = plan.bake(|_, _, pixels| {
        let path = frames.next().ok_or("missing geometry frame")?;
        let geometry = decode_record(&std::fs::read(path)?)?;
        let tile = render_character(&geometry, 128, View::default())?;
        pixels.copy_from_slice(&tile.rgba);
        Ok::<(), Box<dyn std::error::Error>>(())
    })?;
    std::fs::write(output, atlas.png())?;
    println!(
        "{} frames, {} × {} pixels",
        plan.cells().len(),
        atlas.width(),
        atlas.height()
    );
    Ok(())
}
