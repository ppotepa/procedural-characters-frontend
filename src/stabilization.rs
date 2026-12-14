/// Reference colors and material regions from an independently rendered rest pose.
pub struct Reference<'a> {
    pub raw: &'a [[u8; 4]],
    pub printed: &'a [[u8; 4]],
    pub regions: &'a [u8],
}

/// Keep stable palette colors while protecting expressive regions and silhouette alpha.
pub fn stabilize(
    source: &[[u8; 4]],
    output: &mut [[u8; 4]],
    regions: &[u8],
    reference: Reference<'_>,
    strength: f64,
    width: usize,
) -> Result<(), &'static str> {
    let count = output.len();
    if width == 0
        || !count.is_multiple_of(width)
        || [
            source.len(),
            regions.len(),
            reference.raw.len(),
            reference.printed.len(),
            reference.regions.len(),
        ]
        .iter()
        .any(|&len| len != count)
        || !(0.0..=100.0).contains(&strength)
    {
        return Err("invalid stabilization inputs");
    }
    if strength == 0.0 {
        return Ok(());
    }
    for (p, pixel) in output.iter_mut().enumerate() {
        let region = regions[p];
        let raw = reference.raw[p];
        let printed = reference.printed[p];
        if region == 1 || region != reference.regions[p] || pixel[3] == 0 || pixel[3] != printed[3]
        {
            continue;
        }
        let mut tolerance = match region {
            2 => 24.0,
            0 => 7.0,
            _ => 11.0,
        };
        let rgba = source[p];
        let delta = f64::from(rgba[0].abs_diff(raw[0]))
            .max(f64::from(rgba[1].abs_diff(raw[1])))
            .max(f64::from(rgba[2].abs_diff(raw[2])))
            .max(f64::from(rgba[3].abs_diff(raw[3])) * 0.4);
        if region == 2 && delta > tolerance * strength / 100.0 {
            let gradient = [p.checked_sub(width), p.checked_add(width)]
                .into_iter()
                .flatten()
                .filter(|&q| reference.regions.get(q) == Some(&2))
                .flat_map(|q| (0..3).map(move |c| raw[c].abs_diff(reference.raw[q][c])))
                .max()
                .unwrap_or(0);
            tolerance += (f64::from(gradient) * 0.78).min(62.0);
        }
        if delta <= tolerance * strength / 100.0 {
            pixel[..3].copy_from_slice(&printed[..3]);
        }
    }
    Ok(())
}
