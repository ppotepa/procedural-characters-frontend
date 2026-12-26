//! People by number, for a crowd to look at.
use super::math::hash;
use super::person::{
    Beard, Bearing, Carry, Colors, Cut, Eyes, Hat, Mouth, Nose, Outfit, Over, Person, Rgb, Weave,
};

const SKIN: [u32; 5] = [0xe2b08c, 0xc98f68, 0x9a6545, 0xf0c8a6, 0x7a4c34];
const HAIR: [u32; 5] = [0x5b3a26, 0x3a2a28, 0xa8622e, 0xd3a455, 0x7d4630];
const COAT: [u32; 6] = [0x4d7a5a, 0x8a4040, 0x3f618c, 0xb08038, 0x6c5080, 0x7a6a52];
const TROUSERS: [u32; 3] = [0x6b5a48, 0x4a4a5c, 0x7d6a4a];
const EYES: [u32; 3] = [0x2f4a6a, 0x3b5a34, 0x4a3020];
const TRIM: [u32; 4] = [0xd9b45a, 0xc9563c, 0xe6dcc4, 0x3f5a7c];
const CLOTH: [u32; 3] = [0xa8483e, 0x4a6c94, 0xd2b27a];
const CLOAK: [u32; 3] = [0x5a3040, 0x33465e, 0x5c5438];

/// Hats and clothes of the town; armour is for the few.
const HATS: [Hat; 9] = [
    Hat::None,
    Hat::Coif,
    Hat::Kerchief,
    Hat::Headscarf,
    Hat::Hood,
    Hat::FeltCap,
    Hat::Beret,
    Hat::Brimmed,
    Hat::Straw,
];
const OUTFITS: [Outfit; 7] = [
    Outfit::Tunic,
    Outfit::LacedShirt,
    Outfit::Kaftan,
    Outfit::Gown,
    Outfit::Robe,
    Outfit::FurCoat,
    Outfit::Jerkin,
];
const LOADS: [Carry; 3] = [Carry::Backpack, Carry::Basket, Carry::Sack];
const ARMOUR: [Outfit; 4] = [Outfit::Gambeson, Outfit::Mail, Outfit::Mail, Outfit::Plate];
const HELMS: [Hat; 6] = [
    Hat::None,
    Hat::Helmet,
    Hat::KettleHat,
    Hat::MailCoif,
    Hat::Bascinet,
    Hat::GreatHelm,
];
const OVER_ARMOUR: [Over; 4] = [Over::None, Over::None, Over::Tabard, Over::Cloak];
const ARMED: [Carry; 3] = [Carry::None, Carry::Shield, Carry::Shield];

/// The lots of one person, one after another.
struct Draws {
    number: f64,
    count: f64,
}
impl Draws {
    fn next(&mut self) -> f64 {
        self.count += 1.0;
        hash(self.number * 17.3 + self.count * 3.1)
    }
    fn any<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.next() * of.len() as f64) as usize]
    }
    fn colour(&mut self, of: &[u32]) -> Rgb {
        let c = self.any(of);
        [(c >> 16) as u8, (c >> 8) as u8, c as u8]
    }
    /// One of `of` when the lot falls under `share`, else `plain`.
    fn sometimes<T: Copy>(&mut self, share: f64, of: &[T], plain: T) -> T {
        if self.next() < share {
            self.any(of)
        } else {
            plain
        }
    }
    /// From `least`, over `span`, to two places.
    fn measure(&mut self, least: f64, span: f64) -> f64 {
        hundredths(least + self.next() * span)
    }
}

fn hundredths(x: f64) -> f64 {
    format!("{x:.2}").parse().unwrap_or(x)
}

impl Person {
    /// The person of this number.
    pub fn someone(n: u32) -> Person {
        let u = &mut Draws {
            number: f64::from(n),
            count: 0.0,
        };
        let mut p = Person::PLAIN;
        p.colors = Colors {
            skin: u.colour(&SKIN),
            hair: u.colour(&HAIR),
            coat: u.colour(&COAT),
            trousers: u.colour(&TROUSERS),
            eyes: u.colour(&EYES),
            trim: u.colour(&TRIM),
            cloth: u.colour(&CLOTH),
            cloak: u.colour(&CLOAK),
            ..Colors::PLAIN
        };
        p.colors.band = u.colour(&CLOTH);
        p.hair = u.any(&Cut::ALL[..25]).hairdo();
        p.outfit = u.any(&OUTFITS);
        p.eyes = u.any(Eyes::ALL);
        p.nose = u.any(Nose::ALL);
        p.mouth = u.any(Mouth::ALL);
        p.whiskers = u.sometimes(0.5, &Beard::ALL[..10], Beard::None).whiskers();
        p.hat = u.sometimes(0.4, &HATS, Hat::None);
        p.over = u.sometimes(0.45, Over::ALL, Over::None);
        p.weave = u.sometimes(0.45, Weave::ALL, Weave::Plain);
        if u.next() < 0.14 {
            p.outfit = u.any(&ARMOUR);
            p.hat = u.any(&HELMS);
            p.over = u.any(&OVER_ARMOUR);
            p.weave = Weave::Plain;
            u.any(&ARMED); // drawn and then lost to the load below, as the prototype does
        }
        p.age = (18.0 + u.next() * 62.0).round();
        p.build = u.measure(0.84, 0.44);
        p.brows.thick = u.measure(0.7, 0.8);
        p.jawline = u.measure(0.86, 0.3);
        p.cheeks = u.measure(0.4, 1.3);
        p.chin = u.measure(0.5, 1.0);
        p.freckles = u.next() < 0.2;
        p.flush = u.next() < 0.25;
        p.scar = u.next() < 0.15;
        p.carry = u.sometimes(0.2, &LOADS, Carry::None);
        p.gait = (u.next() * 1000.0).floor();
        p.skill = (20.0 + u.next() * 80.0).round();
        // from broad shoulders over narrow hips to the other way round, as far as grown people differ on average
        let mut x = u.next();
        if p.outfit == Outfit::Gown {
            x = 0.5 + 0.5 * x;
        }
        p.shoulders = hundredths(1.03 - 0.085 * x);
        p.hips = hundredths(0.96 + 0.13 * x);
        p.bearing = u.any(Bearing::ALL);
        p
    }
}
