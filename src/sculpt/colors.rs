//! The pigment of every material for one person.
use super::years::{brow_color, greyed, hair_color, lip_color, pale, strength};
use crate::character::{Color, Hat, Neckwear, Over, Person};
use crate::material_ids as material;

pub(super) fn pigments(person: &Person, clay: bool) -> [[u8; 3]; material::COUNT] {
    let hair = hair_color(person);
    let pallor = strength(person.marks.pallor);
    let skin = pale(person.skin, pallor);
    std::array::from_fn(|index| {
        let id = index as u8;
        if clay {
            let dark = id == material::NOSTRIL || id == material::MOUTH;
            return Color::hex(if dark { 0x706d69 } else { 0xc4c0b9 }).0;
        }
        let color = match id {
            material::SKIN => skin,
            material::SCLERA => Color::hex(0xd5cec2),
            material::IRIS => person.iris_color,
            material::PUPIL => Color::hex(0x211a1b),
            material::BROW => brow_color(person),
            material::HAIR => hair,
            material::GREYS => greyed(person.hair_color, 0.8),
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
            material::HAT => match person.hat {
                Some(Hat::Coif) => toward(person.hat_color, 0xece6d4, 0.82),
                Some(Hat::Straw) => toward(person.hat_color, 0xd8b35a, 0.9),
                Some(Hat::Helmet) => toward(person.hat_color, 0x868d98, 0.92),
                _ => person.hat_color,
            },
            material::NOSTRIL => Color::hex(0x52332e),
            material::OVER => match person.wear.over {
                Some(Over::LeatherApron) => toward(person.wear.over_color, 0x4a2c17, 0.65),
                _ => person.wear.over_color,
            },
            material::NECK => match person.wear.neck {
                Some(Neckwear::Chain) => toward(person.wear.neck_color, 0xe0a81e, 0.85),
                Some(Neckwear::Strap) => toward(person.wear.neck_color, 0x6b3f1c, 0.8),
                _ => person.wear.neck_color,
            },
            // Every other lobe of a plait catches the light, on black hair too.
            material::PLAIT => toward(hair, 0xc29a72, 0.36),
            material::FUR => Color::hex(0xb89a6a),
            _ => Color::hex(0x8f7461),
        };
        // Lips take some of the skin tone.
        if id == material::UPPER || id == material::LOWER {
            let tinted = Color(std::array::from_fn(|i| {
                let tone = f64::from(color.0[i]) / 255.0;
                let skin = f64::from(person.skin.0[i]) / 255.0;
                ((tone * 0.62 + skin * 0.38) * 255.0).round() as u8
            }));
            pale(lip_color(tinted, person), pallor).0
        } else {
            color.0
        }
    })
}

/// A colour of the wearer's mixed with the colour of the thing's own stuff.
fn toward(color: Color, stuff: u32, share: f64) -> Color {
    let stuff = Color::hex(stuff).0;
    Color(std::array::from_fn(|i| {
        let from = f64::from(color.0[i]);
        (from + (f64::from(stuff[i]) - from) * share).round() as u8
    }))
}
