//! The pigment of every material for one person.
use crate::character::{Color, Person};
use crate::material_ids as material;

pub(super) fn pigments(person: &Person, clay: bool) -> [[u8; 3]; material::COUNT] {
    std::array::from_fn(|index| {
        let id = index as u8;
        if clay {
            let dark = id == material::NOSTRIL || id == material::MOUTH;
            return Color::hex(if dark { 0x706d69 } else { 0xc4c0b9 }).0;
        }
        let color = match id {
            material::SKIN => person.skin,
            material::SCLERA => Color::hex(0xd5cec2),
            material::IRIS => person.iris_color,
            material::PUPIL => Color::hex(0x211a1b),
            material::BROW | material::HAIR => person.hair_color,
            material::CREASE => Color::hex(0x55322c),
            material::WET => Color::hex(0xb97768),
            material::FABRIC => person.top,
            material::TRIM => person.accent,
            material::UPPER => Color::hex(0x96564d),
            material::LOWER => Color::hex(0xbf776b),
            material::MOUTH => Color::hex(0x391d25),
            material::TEETH => Color::hex(0xeee4d3),
            material::TONGUE => Color::hex(0xa85b5f),
            material::FRAME => person
                .spectacle_fit()
                .map_or(Color::hex(0x49323e), |fit| fit.3),
            material::HAT => person.hat_color,
            material::NOSTRIL => Color::hex(0x52332e),
            _ => Color::hex(0x8f7461),
        };
        // Lips take some of the skin tone.
        if id == material::UPPER || id == material::LOWER {
            std::array::from_fn(|i| {
                let tone = f64::from(color.0[i]) / 255.0;
                let skin = f64::from(person.skin.0[i]) / 255.0;
                ((tone * 0.62 + skin * 0.38) * 255.0).round() as u8
            })
        } else {
            color.0
        }
    })
}
