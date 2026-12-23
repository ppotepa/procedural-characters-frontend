//! The four authored actors and a balanced gallery of twenty people mixed from them.
use super::{
    random_source, Beard, Build, Color, Cut, Eyebrow, Face, Gender, Glasses, Hat, Head, Marks,
    Nose, Outfit, Person, Shape, Stature, Traits, Wear,
};
use crate::animation::Stream;

const IRIS: [u32; 20] = [
    0x493126, 0x63432f, 0x77533b, 0x8a6244, 0x3e2b24, 0x51402b, 0x6e5933, 0x897141, 0xa1844e,
    0x544a35, 0x46533a, 0x596b42, 0x718250, 0x85885b, 0x445c58, 0x52736d, 0x63827a, 0x526b85,
    0x6f8494, 0x798078,
];
const CLOTHES: [(u32, u32); 12] = [
    (0x384f68, 0xd7b983),
    (0x843c48, 0xedd4af),
    (0x436457, 0xd1c488),
    (0x67547a, 0xc8bad1),
    (0xa25532, 0xeedcc0),
    (0x405563, 0x97bec3),
    (0xb08444, 0x423035),
    (0x56543d, 0xd8d1b3),
    (0x3b3948, 0xb96c61),
    (0x397178, 0xdedcc6),
    (0x794f42, 0xe5b075),
    (0x766966, 0xe4d7b8),
];
const HAIR: [u32; 9] = [
    0x35251f, 0x825236, 0x4e3427, 0xaa693e, 0xb7905b, 0x282026, 0x773b2c, 0x625049, 0xc3a472,
];
const HATS: [Hat; 6] = [
    Hat::Beanie,
    Hat::Cap,
    Hat::Beret,
    Hat::Bucket,
    Hat::FlatCap,
    Hat::Fedora,
];
const OUTFITS: [Outfit; 8] = [
    Outfit::Hoodie,
    Outfit::Blazer,
    Outfit::Zip,
    Outfit::Stripes,
    Outfit::Scarf,
    Outfit::Polo,
    Outfit::Sweater,
    Outfit::Denim,
];

fn face(
    fatness: f64,
    head: Head,
    ear_size: f64,
    eyebrow: (u8, f64),
    nose: (bool, f64),
    freckles: bool,
) -> Face {
    Face {
        fatness,
        head,
        eyebrow: Eyebrow {
            shape: eyebrow.0,
            angle: eyebrow.1,
        },
        eye_size: 0.88,
        ear_size,
        nose: Nose {
            wide: nose.0,
            size: nose.1,
            flip: false,
        },
        freckles,
        shape: Shape::default(),
    }
}

#[allow(clippy::too_many_arguments)]
fn actor(
    index: usize,
    name: &str,
    gender: Gender,
    cut: Cut,
    [hair, skin, top]: [u32; 3],
    build: Build,
    stature: Stature,
    face: Face,
) -> Person {
    let traits = Traits {
        name: name.to_owned(),
        gender,
        face,
        build,
        stature,
        cut,
        beard: None,
        glasses: None,
        hat: None,
        outfit: None,
        skin: Color::hex(skin),
        hair_color: Color::hex(hair),
        iris_color: Color::hex(0x50392d),
        hat_color: None,
        top: Color::hex(top),
        accent: Color::hex(0xc6b79f),
        wear: Wear::default(),
        marks: Marks::default(),
        years: 30.0,
        family: None,
    };
    Person::new(name, index, traits).expect("an authored actor has a key")
}

/// The authored prototypes.
pub fn actors() -> [Person; 4] {
    use Gender::{Female, Male};
    [
        actor(
            0,
            "Marek",
            Male,
            Cut::Crop,
            [0x735337, 0xeab98f, 0x48667b],
            Build::Slim,
            Stature::Tall,
            face(0.34, Head::Narrow, 0.57, (0, 2.0), (false, 0.9), false),
        ),
        actor(
            1,
            "Marta",
            Female,
            Cut::Bob,
            [0x302320, 0xf6d2b4, 0x873f43],
            Build::Athletic,
            Stature::Average,
            face(0.42, Head::Soft, 0.98, (1, 3.0), (false, 0.78), true),
        ),
        actor(
            2,
            "Robert",
            Male,
            Cut::Buzz,
            [0x222020, 0xb8764a, 0x646d43],
            Build::Stocky,
            Stature::Average,
            face(0.76, Head::Tapered, 1.18, (2, -3.0), (true, 1.0), false),
        ),
        actor(
            3,
            "Ania",
            Female,
            Cut::Ponytail,
            [0x8b432d, 0xd69a6b, 0x77598c],
            Build::Slim,
            Stature::Short,
            face(0.28, Head::Square, 0.79, (3, -2.0), (false, 0.75), true),
        ),
    ]
}

fn pick<T>(pool: &[T], draw: f64) -> &T {
    &pool[(draw * pool.len() as f64) as usize]
}

fn size(draw: f64, min: f64, max: f64) -> f64 {
    ((min + draw * (max - min)) * 100.0).round() / 100.0
}

/// Every family of traits has a fixed place in the seed's draws, so changing one deal cannot move the others.
struct Deal {
    draws: Vec<f64>,
}

impl Deal {
    fn new(random: &mut Stream) -> Self {
        Self {
            draws: (0..78).map(|_| random.next()).collect(),
        }
    }
    fn shuffle<T: Copy>(&self, offset: usize, items: &[T]) -> Vec<T> {
        let mut list = items.to_vec();
        for (draw, i) in (1..list.len()).rev().enumerate() {
            let j = (self.draws[offset + draw] * (i + 1) as f64) as usize;
            list.swap(i, j);
        }
        list
    }
}

/// Twenty people with evenly dealt hair, clothes, hats, glasses and beards. The same seed gives the same people.
pub fn gallery(seed: &str) -> Result<Vec<Person>, &'static str> {
    if seed.trim().is_empty() {
        return Err("the seed must not be empty");
    }
    let presets = actors();
    let mut random = random_source(seed);
    let deal = Deal::new(&mut random);

    let iris = deal.shuffle(0, &IRIS);
    let first_hat = (deal.draws[24] * 3.0) as usize;
    let mut headwear = [None; 20];
    for (i, hat) in deal.shuffle(19, &HATS).into_iter().enumerate() {
        headwear[first_hat + 3 * i] = Some(hat);
    }
    let wardrobe = deal.shuffle(25, &OUTFITS);
    let clothes = deal.shuffle(32, &CLOTHES);
    use Cut::*;
    let men = deal.shuffle(
        43,
        &[
            Crop, Buzz, Waves, Curls, SidePart, Pixie, Crop, Buzz, SidePart, Waves,
        ],
    );
    let women = deal.shuffle(
        52,
        &[
            Bob, Ponytail, Waves, Curls, Long, Bun, Pixie, Long, Bob, Ponytail,
        ],
    );
    let mut lenses = deal.shuffle(
        61,
        &[
            Glasses::Round,
            Glasses::Square,
            Glasses::Oval,
            Glasses::Round,
            Glasses::Square,
        ],
    );
    lenses.reverse();
    let mut lenses_at = deal.shuffle(65, &[0, 1, 2, 3]);
    lenses_at.push((deal.draws[68] * 4.0) as usize);
    let mut chins = [None; 10];
    chins[0] = Some(Beard::Stubble);
    chins[1] = Some(Beard::Full);
    chins[2] = Some(Beard::Goatee);
    let beards = deal.shuffle(69, &chins);

    (0..20)
        .map(|index| {
            let man = index % 2 == 0;
            let gender = if man { Gender::Male } else { Gender::Female };
            let slot = index / 2;
            let group = index / 4;
            let shift = [0, 3, 5][index / OUTFITS.len()];
            let beard = if man { beards[slot] } else { None };
            let mut draw = || random.next();
            let [base, skin, hair, hat_color] = [draw(), draw(), draw(), draw()];
            let dark_hair = beard.map(|_| draw());
            let [head, nose, eyebrow, fatness, eye_size, nose_size] =
                [draw(), draw(), draw(), draw(), draw(), draw()];

            let same: Vec<&Person> = presets.iter().filter(|p| p.gender == gender).collect();
            let base = *pick(&same, base);
            let face = Face {
                fatness: size(fatness, 0.2, 0.76),
                head: pick(&presets, head).face.head,
                eyebrow: pick(&presets, eyebrow).face.eyebrow,
                eye_size: size(eye_size, 0.82, 1.02),
                nose: Nose {
                    size: size(nose_size, 0.72, 1.08),
                    ..pick(&presets, nose).face.nose
                },
                ..base.face
            };
            let worn = clothes[if index < CLOTHES.len() {
                index
            } else {
                index - CLOTHES.len() + 3
            }];
            let traits = Traits {
                name: format!("NPC {:02}", index + 1),
                gender,
                face,
                build: base.build,
                stature: base.stature,
                cut: if man { men[slot] } else { women[slot] },
                beard,
                glasses: (index % 4 == lenses_at[group]).then(|| lenses[group]),
                hat: headwear[index],
                outfit: Some(wardrobe[(index + shift) % OUTFITS.len()]),
                skin: pick(&presets, skin).skin,
                hair_color: Color::hex(match dark_hair {
                    Some(draw) => *pick(&HAIR[..4], draw),
                    None => *pick(&HAIR, hair),
                }),
                iris_color: Color::hex(iris[index]),
                hat_color: Some(Color::hex(pick(&CLOTHES, hat_color).0)),
                top: Color::hex(worn.0),
                accent: Color::hex(worn.1),
                wear: Wear::default(),
                marks: Marks::default(),
                years: 30.0,
                family: None,
            };
            Person::new(&format!("{seed}/{index}"), index, traits)
        })
        .collect()
}

#[test]
fn a_seed_deals_the_same_balanced_gallery() {
    let people = gallery("garden").unwrap();
    assert_eq!(people, gallery("garden").unwrap());
    assert_ne!(people, gallery("harbour").unwrap());
    assert_eq!(people.len(), 20);
    assert_eq!(people.iter().filter(|p| p.hat.is_some()).count(), 6);
    assert_eq!(people.iter().filter(|p| p.beard.is_some()).count(), 3);
    assert_eq!(people.iter().filter(|p| p.glasses.is_some()).count(), 5);
    assert!(gallery(" ").is_err());
}
