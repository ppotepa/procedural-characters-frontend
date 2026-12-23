use super::{render, Options, Portrait, Style, View};
use crate::character::{actors, gallery, Pose};

#[test]
fn every_actor_and_guest_draws_in_every_style() {
    let people = actors().into_iter().chain(gallery("garden").unwrap());
    let speaking = Pose {
        open: 60.0,
        smile: 40.0,
        blink: 0.4,
        tilt: 12.0,
        breath: 1.0,
        ..Pose::default()
    };
    for person in people {
        for style in [
            Style::CLASSIC,
            Style::EDITORIAL,
            Style::PAINTED,
            Style::NATURAL,
        ] {
            let svg = render(&person, &speaking, &style, &Options::default());
            // The letters of an embedded picture spell anything: look at the drawing only.
            let mut drawn = svg.split("base64,");
            let start = drawn.next().unwrap_or_default();
            let bad = |text: &str| text.contains("NaN") || text.contains("inf");
            assert!(!bad(start), "{}", person.name);
            for part in drawn {
                let rest = part.split_once('"').map_or("", |(_, rest)| rest);
                assert!(!bad(rest), "{}", person.name);
            }
            assert_eq!(
                svg,
                render(&person, &speaking, &style, &Options::default()),
                "{}",
                person.name
            );
        }
    }
}

#[test]
fn a_portrait_is_painted_on_nothing_and_the_same_every_time() {
    let person = &actors()[0];
    let mut portrait = Portrait::new(person, &Options::default());
    portrait.set_style(&Style::NATURAL);
    portrait.draw(&Pose::default());
    let view = View::whole(64);
    let rgba = portrait.paint(&view);
    assert_eq!(rgba.len(), 64 * 64 * 4);
    assert_eq!(rgba, portrait.paint(&view));
    let at = |x: usize, y: usize| &rgba[(y * 64 + x) * 4..][..4];
    assert_eq!(at(1, 1)[3], 0, "the corner is empty");
    // the middle of the forehead is skin, lit or shaded
    let skin = at(32, 21);
    assert_eq!(skin[3], 255);
    for (channel, own) in skin.iter().zip(person.skin.0) {
        assert!(channel.abs_diff(own) < 60, "{skin:?} {:?}", person.skin);
    }
    portrait.draw(&Pose {
        blink: 1.0,
        ..Pose::default()
    });
    assert_ne!(rgba, portrait.paint(&view), "a blink shows");
}

#[test]
fn what_is_worn_and_the_first_marks_change_the_picture() {
    use crate::character::{Neckwear, Over, Person, Weave};
    let mut changes: Vec<fn(&mut Person)> = vec![
        |p| p.wear.weave = Weave::Stripes,
        |p| p.wear.weave = Weave::Check,
        |p| p.wear.weave = Weave::Patches,
        |p| p.marks.scar = 1.0,
        |p| p.marks.bandage = 1.0,
        |p| p.marks.bruise = 1.0,
    ];
    changes.extend::<[fn(&mut Person); 9]>([
        |p| p.wear.over = Some(Over::Apron),
        |p| p.wear.over = Some(Over::LeatherApron),
        |p| p.wear.over = Some(Over::Smock),
        |p| p.wear.over = Some(Over::Tabard),
        |p| p.wear.over = Some(Over::Waistcoat),
        |p| p.wear.neck = Some(Neckwear::Scarf),
        |p| p.wear.neck = Some(Neckwear::Tape),
        |p| p.wear.neck = Some(Neckwear::Chain),
        |p| p.wear.neck = Some(Neckwear::Strap),
    ]);
    let paint = |person: &Person| {
        let mut portrait = Portrait::new(person, &Options::default());
        portrait.set_style(&Style::NATURAL);
        portrait.draw(&Pose::default());
        portrait.paint(&View::whole(64))
    };
    let mut seen = vec![paint(&actors()[0])];
    for change in changes {
        let mut person = actors()[0].clone();
        change(&mut person);
        let picture = paint(&person);
        assert!(!seen.contains(&picture));
        seen.push(picture);
    }
}

#[test]
fn every_cut_hat_and_beard_has_its_own_picture() {
    use crate::character::{Beard, Cut, Hat, Person};
    use Cut::*;
    let cuts = [
        Buzz, Crop, SidePart, Pixie, CloseCurls, Curls, Bowl, Undercut, Long, Waves, Ringlets,
        CentrePart, HalfUp, Bob, Ponytail, HighTail, Braid, TwinBraids, Crown, LowBun, Bun,
        Receding, Tonsure, Forelock, Shaved,
    ];
    let hats = [
        Hat::Coif,
        Hat::Kerchief,
        Hat::Headscarf,
        Hat::Hood,
        Hat::FeltCap,
        Hat::Brimmed,
        Hat::Straw,
        Hat::Helmet,
    ];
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
    let paint = |change: &dyn Fn(&mut Person)| {
        let mut person = actors()[0].clone();
        (person.hat, person.beard, person.glasses) = (None, None, None);
        change(&mut person);
        let mut portrait = Portrait::new(&person, &Options::default());
        portrait.set_style(&Style::NATURAL);
        portrait.draw(&Pose::default());
        portrait.paint(&View::whole(64))
    };
    let mut seen: Vec<Vec<u8>> = cuts.map(|cut| paint(&|p| p.cut = cut)).to_vec();
    seen.extend(hats.map(|hat| paint(&|p| p.hat = Some(hat))));
    seen.extend(beards.map(|beard| paint(&|p| p.beard = Some(beard))));
    for (i, picture) in seen.iter().enumerate() {
        assert!(!seen[..i].contains(picture), "{i}");
    }
}

#[test]
fn every_village_garment_has_its_own_picture() {
    use crate::character::{Neckline, Outfit};
    use Outfit::*;
    let all = [
        Plain(Neckline::Crew),
        Tunic,
        LacedShirt,
        Kaftan,
        Gown,
        Robe,
        FurCoat,
        Jerkin,
        Mail,
    ];
    let pictures = all.map(|outfit| {
        let mut person = actors()[0].clone();
        person.outfit = outfit;
        let mut portrait = Portrait::new(&person, &Options::default());
        portrait.set_style(&Style::NATURAL);
        portrait.draw(&Pose::default());
        portrait.paint(&View::whole(64))
    });
    for (i, picture) in pictures.iter().enumerate() {
        assert!(!pictures[..i].contains(picture), "{:?}", all[i]);
    }
}

#[test]
fn age_and_every_mark_of_life_change_the_picture() {
    use crate::character::{Aging, Dirt, Person};
    let paint = |change: &dyn Fn(&mut Person)| {
        let mut person = actors()[0].clone();
        change(&mut person);
        let mut portrait = Portrait::new(&person, &Options::default());
        portrait.set_style(&Style::NATURAL);
        portrait.draw(&Pose::default());
        portrait.paint(&View::whole(64))
    };
    let marks: [fn(&mut Person); 5] = [
        |p| p.marks.pallor = 0.67,
        |p| p.marks.rings = 0.67,
        |p| p.marks.hollow = 0.67,
        |p| p.marks.flush = 0.67,
        |p| p.marks.wet = 0.67,
    ];
    let mut seen = vec![paint(&|_| {})];
    seen.extend(marks.map(|mark| paint(&mark)));
    use Dirt::*;
    seen.extend(
        [Soot, Flour, Clay, Sawdust, Ink, Soil]
            .map(|kind| paint(&|p| (p.marks.dirt, p.marks.dirt_kind) = (0.67, kind))),
    );
    seen.extend([8.0, 45.0, 75.0].map(|years| paint(&|p| p.aging = Aging::at(years, &p.identity))));
    for (i, picture) in seen.iter().enumerate() {
        assert!(!seen[..i].contains(picture), "{i}");
    }
}

#[test]
fn each_end_of_every_shape_of_the_features_has_its_own_picture() {
    use crate::character::Shape;
    let ends: [fn(&mut Shape, f64); 5] = [
        |s, v| s.bridge = v,
        |s, v| s.lips = v,
        |s, v| s.eye_tilt = v,
        |s, v| s.chin = v,
        |s, v| s.ears = v,
    ];
    let mut seen = Vec::new();
    for set in ends {
        for end in [-1.0, 1.0] {
            let mut person = actors()[0].clone();
            set(&mut person.face.shape, end);
            let mut portrait = Portrait::new(&person, &Options::default());
            portrait.set_style(&Style::NATURAL);
            portrait.draw(&Pose::default());
            let picture = portrait.paint(&View::whole(64));
            assert!(!seen.contains(&picture), "{end}");
            seen.push(picture);
        }
    }
}

#[test]
fn every_healing_of_each_part_and_every_face_changes_the_picture() {
    use crate::character::{Feeling, Healing, Hurt, HurtKind, HurtPart, Person};
    let paint = |change: &dyn Fn(&mut Person), pose: &Pose| {
        let mut person = actors()[0].clone();
        change(&mut person);
        let mut portrait = Portrait::new(&person, &Options::default());
        portrait.set_style(&Style::NATURAL);
        portrait.draw(pose);
        portrait.paint(&View::whole(64))
    };
    let mut seen = vec![paint(&|_| {}, &Pose::default())];
    use Healing::*;
    for part in [HurtPart::Brow, HurtPart::Cheek, HurtPart::Jaw] {
        for healing in [Fresh, Dressed, Scab, Fading, Scar] {
            let hurt = Hurt {
                kind: HurtKind::Cut,
                part,
                side: 1.0,
                depth: 0.67,
                healing,
            };
            seen.push(paint(&|p| p.marks.hurts[0] = hurt, &Pose::default()));
        }
    }
    seen.push(paint(&|p| p.marks.sling = 1.0, &Pose::default()));
    use Feeling::*;
    for feeling in [Pain, Fear, Sadness, Shame, Weariness] {
        seen.push(paint(&|_| {}, &Pose::of(feeling)));
    }
    for (i, picture) in seen.iter().enumerate() {
        assert!(!seen[..i].contains(picture), "{i}");
    }
}
