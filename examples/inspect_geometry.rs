use procedural_characters::geometry::decode_geometry;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected a PCGE geometry file")?;
    let bytes = std::fs::read(path)?;
    for (name, part) in ["body", "skin", "face", "hair", "accessories"]
        .into_iter()
        .zip(decode_geometry(&bytes)?)
    {
        println!(
            "{name}: {} vertices, {} triangles, {} flexibility weights",
            part.vertices.len(),
            part.indices.len() / 3,
            part.flexibility.len()
        );
    }
    Ok(())
}
