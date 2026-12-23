use super::*;
use crate::character::{actors, gallery, Neckwear, Over, Weave};

fn small() -> SculptOptions {
    SculptOptions {
        detail: 0.35,
        ..SculptOptions::default()
    }
}

fn picture(person: &Person) -> Vec<u8> {
    Sculpture::new(person, &small()).paint(&crate::window::View::whole(96))
}

fn triangles(person: &Person) -> usize {
    let solid = sculpt(person, &Pose::default(), &small());
    solid.parts.iter().map(|p| p.indices.len() / 3).sum()
}

#[test]
fn every_thing_worn_and_every_first_mark_changes_the_picture() {
    let plain = actors()[0].clone();
    let base = picture(&plain);
    let differs = |change: &dyn Fn(&mut Person)| {
        let mut person = plain.clone();
        change(&mut person);
        assert_ne!(picture(&person), base);
    };
    for weave in [Weave::Stripes, Weave::Check, Weave::Patches] {
        differs(&|p| p.wear.weave = weave);
    }
    use Over::*;
    for over in [Apron, LeatherApron, Smock, Tabard, Waistcoat] {
        differs(&|p| p.wear.over = Some(over));
    }
    use Neckwear::*;
    for neck in [Scarf, Tape, Chain, Strap] {
        differs(&|p| p.wear.neck = Some(neck));
    }
    differs(&|p| p.marks.scar = 1.0);
    differs(&|p| p.marks.bandage = 1.0);
    differs(&|p| p.marks.bruise = 1.0);
}

#[test]
fn the_four_eyebrows_differ_and_turn_with_their_angle() {
    let mut person = actors()[0].clone();
    let mut seen: Vec<Vec<u8>> = Vec::new();
    for (shape, angle) in [(0, 0.0), (1, 0.0), (2, 0.0), (3, 0.0), (3, 8.0)] {
        (person.face.eyebrow.shape, person.face.eyebrow.angle) = (shape, angle);
        let next = picture(&person);
        assert!(!seen.contains(&next), "eyebrow {shape} at {angle}");
        seen.push(next);
    }
}

#[test]
fn what_is_worn_adds_little_to_the_mesh() {
    for person in actors().into_iter().chain(gallery("garden").unwrap()) {
        let before = triangles(&person);
        let mut dressed = person.clone();
        dressed.wear.over = Some(Over::Smock);
        dressed.wear.neck = Some(Neckwear::Scarf);
        dressed.marks.bandage = 1.0;
        let after = triangles(&dressed);
        assert!(
            after * 10 <= before * 11,
            "{}: {before} {after}",
            person.name
        );
    }
}

#[test]
fn every_cut_hat_and_beard_has_a_drawing_of_its_own() {
    use crate::character::{Beard, Cut, Hat};
    let mut base = actors()[0].clone();
    (base.hat, base.glasses, base.beard) = (None, None, None);
    let differ = |changes: Vec<Person>| {
        let pictures: Vec<_> = changes.iter().map(picture).collect();
        for (i, a) in pictures.iter().enumerate() {
            assert!(!pictures[..i].contains(a), "variant {i}");
        }
    };
    let with = |change: &dyn Fn(&mut Person)| {
        let mut person = base.clone();
        change(&mut person);
        person
    };
    use Cut::*;
    let cuts = [
        Buzz, Crop, SidePart, Pixie, CloseCurls, Curls, Bowl, Undercut, Long, Waves, Ringlets,
        CentrePart, HalfUp, Bob, Ponytail, HighTail, Braid, TwinBraids, Crown, LowBun, Bun,
        Receding, Tonsure, Forelock, Shaved,
    ];
    differ(cuts.map(|cut| with(&|p| p.cut = cut)).to_vec());
    use Hat::*;
    let hats = [
        Coif, Kerchief, Headscarf, Hood, FeltCap, Beret, Brimmed, Straw, Helmet,
    ];
    differ(hats.map(|hat| with(&|p| p.hat = Some(hat))).to_vec());
    let beards = [
        Beard::Stubble,
        Beard::Moustache,
        Beard::LongMoustache,
        Beard::Sideburns,
        Beard::Goatee,
        Beard::Trimmed,
        Beard::Full,
        Beard::Long,
        Beard::Braided,
    ];
    differ(
        beards
            .map(|beard| with(&|p| p.beard = Some(beard)))
            .to_vec(),
    );
}

#[test]
fn no_head_is_much_heavier_than_long_hair_was() {
    use crate::character::{Beard, Cut};
    // The heaviest of the people with long hair before the newer cuts, with a tenth to spare.
    for person in actors().into_iter().chain(gallery("garden").unwrap()) {
        let mut long = person.clone();
        long.cut = Cut::Long;
        long.beard = None;
        let limit = triangles(&long);
        for cut in [Cut::Ringlets, Cut::CloseCurls, Cut::Crown, Cut::TwinBraids] {
            let mut other = person.clone();
            other.cut = cut;
            other.beard = Some(Beard::Braided);
            let count = triangles(&other);
            assert!(
                count * 100 <= limit * 120,
                "{} {cut:?}: {count} {limit}",
                person.name
            );
        }
    }
}

#[test]
fn every_garment_of_the_village_has_a_picture_of_its_own() {
    use crate::character::{Neckline, Outfit::*};
    let mut person = actors()[0].clone();
    let mut seen: Vec<Vec<u8>> = Vec::new();
    for outfit in [
        Plain(Neckline::Crew),
        Tunic,
        LacedShirt,
        Kaftan,
        Gown,
        Robe,
        FurCoat,
        Jerkin,
        Mail,
    ] {
        person.outfit = outfit;
        let next = picture(&person);
        assert!(!seen.contains(&next), "{outfit:?}");
        seen.push(next);
    }
}

#[test]
fn age_every_mark_of_life_and_every_chosen_feature_change_the_picture() {
    use crate::character::Dirt::*;
    let plain = actors()[0].clone();
    let changed = |change: &dyn Fn(&mut Person)| {
        let mut person = plain.clone();
        (person.aging, person.marks) = Default::default();
        let base = picture(&person);
        change(&mut person);
        assert_ne!(picture(&person), base);
    };
    changed(&|p| p.aging.grey_temples = 0.7);
    changed(&|p| p.aging.recede = 1.0);
    changed(&|p| p.aging.lines = 1.0);
    changed(&|p| p.aging.lids = 1.0);
    changed(&|p| p.aging.cheeks = 1.0);
    changed(&|p| p.aging.neck = 1.0);
    changed(&|p| p.aging.youth = 1.0);
    changed(&|p| p.marks.pallor = 0.3);
    changed(&|p| p.marks.rings = 0.3);
    changed(&|p| p.marks.hollow = 0.3);
    changed(&|p| p.marks.flush = 0.3);
    changed(&|p| p.marks.wet = 0.3);
    for kind in [Soot, Flour, Clay, Sawdust, Ink, Soil] {
        changed(&|p| (p.marks.dirt, p.marks.dirt_kind) = (0.3, kind));
    }
    for end in [-1.0, 1.0] {
        changed(&|p| p.face.shape.bridge = end);
        changed(&|p| p.face.shape.lips = end);
        changed(&|p| p.face.shape.eye_tilt = end);
        changed(&|p| p.face.shape.chin = end);
        changed(&|p| p.face.shape.ears = end);
    }
}

#[test]
fn every_stage_of_a_hurt_a_sling_and_every_feeling_change_the_picture() {
    use crate::character::{Feeling, Healing, Hurt, HurtKind, HurtPart};
    let mut plain = actors()[0].clone();
    plain.marks = Default::default();
    let base = picture(&plain);
    for part in [HurtPart::Brow, HurtPart::Cheek, HurtPart::Jaw] {
        let mut seen = vec![base.clone()];
        for healing in [
            Healing::Fresh,
            Healing::Dressed,
            Healing::Scab,
            Healing::Fading,
            Healing::Scar,
        ] {
            let mut person = plain.clone();
            person.marks.hurts[0] = Hurt {
                kind: HurtKind::Gore,
                part,
                side: -1.0,
                depth: 0.67,
                healing,
            };
            let next = picture(&person);
            assert!(!seen.contains(&next), "{part:?} {healing:?}");
            seen.push(next);
        }
    }
    let mut person = plain.clone();
    person.marks.sling = 1.0;
    assert_ne!(picture(&person), base);
    let mut solid = Sculpture::new(&plain, &small());
    let mut seen = vec![base];
    for feeling in [
        Feeling::Pain,
        Feeling::Fear,
        Feeling::Sadness,
        Feeling::Shame,
        Feeling::Weariness,
    ] {
        solid.draw(&Pose::of(feeling));
        let next = solid.paint(&crate::window::View::whole(96));
        assert!(!seen.contains(&next), "{feeling:?}");
        seen.push(next);
    }
}
