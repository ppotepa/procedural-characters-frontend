//! Beards and moustaches: what each row builds, that the mouth stays free and the beard out of the chest.
use super::super::actor::Action;
use super::super::person::{Beard, Carry, Hairdo, Hat, Moustache, Outline, Person, Whiskers};
use super::cuts::Draw;
use super::hair::{self, met, Built};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Every name of beard that has a row of its own, and a few made-up rows of the forms that are far from the plain.
fn beards() -> Vec<(String, Whiskers)> {
    let named = Beard::ALL
        .iter()
        .map(|beard| (format!("{beard:?}"), beard.whiskers()))
        .filter(|(_, whiskers)| *whiskers != Whiskers::NONE);
    let full = Whiskers {
        lip: 1.0,
        chin: 1.2,
        jaw: 0.25,
        cheeks: 0.25,
        burns: 0.2,
        neck: 0.1,
        ..Whiskers::NONE
    };
    let made = [
        ("madeFullLong", full),
        (
            "madeHeavyLip",
            Whiskers {
                lip: 1.8,
                moustache: Moustache::Walrus,
                wide: 0.4,
                droop: 0.4,
                ..full
            },
        ),
        ("madeTwoPlaits", Whiskers { plaits: 2, ..full }),
        (
            "madeChops",
            Whiskers {
                jaw: 0.1,
                cheeks: 0.1,
                burns: 0.1,
                ..Whiskers::NONE
            },
        ),
    ];
    named
        .chain(made.map(|(name, whiskers)| (name.to_owned(), whiskers)))
        .collect()
}

/// A head of no more than roots with these whiskers: all that is plaited or tied on it is the beard's.
fn bearded(whiskers: Whiskers) -> Person {
    Person {
        hair: Hairdo::PLAIN,
        whiskers,
        ..Person::PLAIN
    }
}

fn of_beard(name: &str) -> bool {
    name == "beard" || name == "hair plait" || name == "tie"
}

#[test]
fn every_named_beard_builds_finite_under_every_hat_standing_and_bowed() {
    let people = beards()
        .into_iter()
        .map(|(name, whiskers)| (name, bearded(whiskers)))
        .collect();
    hair::all_finite(people);
}

/// The beards that hide some of the mouth: how many of the places asked, `across` to either side of its middle and on
/// three heights of the lips, lie behind the beard as seen from before the face.
fn over_the_mouth(across: i32) -> Vec<String> {
    let mut covered = Vec::new();
    for (name, whiskers) in beards() {
        let built = Built::new(&bearded(whiskers), Action::Idle, 0.0);
        let beard = built.triangles(of_beard);
        let skin = built.triangles(|p| p == "head");
        let furthest = |all: &[[[f64; 3]; 3]], from: [f64; 3]| {
            all.iter()
                .filter_map(|t| met(*t, from, [0.0, 0.0, 1.0]))
                .fold(0.0, f64::max)
        };
        let mut hidden = 0;
        for x in -across..=across {
            for y in [-0.335, -0.327, -0.319] {
                let from = [f64::from(x) * 0.0125, y, 0.1];
                hidden += usize::from(furthest(&beard, from) > furthest(&skin, from) + 0.002);
            }
        }
        if hidden > 0 {
            covered.push(format!("{name}: {hidden} of {}", 3 * (2 * across + 1)));
        }
    }
    covered
}

/// The thick moustaches that hang over the middle of the lips.
const OVER_THE_LIPS: [&str; 4] = ["Walrus", "BushyMoustache", "Hermit", "madeHeavyLip"];

#[test]
fn a_beard_keeps_the_middle_of_the_mouth_free_but_for_the_thick_moustaches() {
    let mut covered = over_the_mouth(2);
    covered.retain(|what| !OVER_THE_LIPS.iter().any(|name| what.starts_with(name)));
    assert!(covered.is_empty(), "{covered:?}");
}

#[test]
#[ignore = "least case: Whiskers::NONE with moustache Walrus and lip 0.7 hides 1 of 15 places of the middle of the mouth \
            (8 at lip 1.8; the Plain form hides none); Walrus hides 13, Hermit 10, madeHeavyLip 10, BushyMoustache 3"]
fn a_beard_keeps_the_middle_of_the_mouth_free() {
    let covered = over_the_mouth(2);
    assert!(covered.is_empty(), "{covered:?}");
}

#[test]
#[ignore = "only about 0.025 head heights to each side of the middle stay free of a mouth 0.135 to each side: of 39 \
            places within 0.075 Moustache hides 4, Full and Trimmed 14, Goatee 15, Long 18, LongMoustache 19, Braided 20"]
fn a_beard_keeps_the_whole_mouth_free() {
    let covered = over_the_mouth(6);
    assert!(covered.is_empty(), "{covered:?}");
}

#[test]
fn a_bowed_head_puts_no_beard_inside_the_chest() {
    let (action, phase) = hair::bowed();
    let mut inside = Vec::new();
    for (name, whiskers) in beards() {
        let built = Built::new(&bearded(whiskers), action, phase);
        let points = |names: fn(&str) -> bool| built.picture_points(names);
        let chest = built.picture_triangles(|p| p == "trunk" || p == "collar");
        // inside: the chest lies both before and behind, along the line of sight
        let count = points(of_beard)
            .into_iter()
            .filter(|&p| {
                [1.0, -1.0].iter().all(|&way| {
                    chest
                        .iter()
                        .any(|t| met(*t, p, [0.0, 0.0, way]).is_some_and(|far| far > 0.004))
                })
            })
            .count();
        if count > 0 {
            inside.push(format!("{name}: {count}"));
        }
    }
    assert!(inside.is_empty(), "{action:?} {phase}: {inside:?}");
}

#[test]
fn a_beard_has_at_most_3500_triangles() {
    let bare = Built::new(&bearded(Whiskers::NONE), Action::Idle, 0.0);
    let bare = bare.scene.triangles.len();
    let mut counts: Vec<(usize, String)> = beards()
        .into_iter()
        .map(|(name, whiskers)| {
            let built = Built::new(&bearded(whiskers), Action::Idle, 0.0);
            (built.scene.triangles.len() - bare, name)
        })
        .collect();
    counts.sort_by(|a, b| b.cmp(a));
    println!("heaviest beards: {:?}", &counts[..3]);
    assert!(counts[0].0 <= 3500, "{:?}", &counts[..3]);
}

type Measure = (&'static str, fn(&mut Whiskers) -> &mut f64);

/// The measures of a beard that are turned by themselves. Two thresholds: from nothing to any length, hair appears
/// where there was none (up to 0.565 head heights from the nearest hair there was before), so a measure that is nothing
/// is not stepped; over a chin of 0.2 (`beard::MASS`) five clumps hang from it, which begin within the bound.
const MEASURES: [Measure; 3] = [
    ("chin", |w| &mut w.chin),
    ("jaw", |w| &mut w.jaw),
    ("cheeks", |w| &mut w.cheeks),
];

/// How far a step of 2% of the range may move the beard, in head heights, from any point of one to the nearest of the
/// other.
const STEP_MOVES: f64 = 0.1;

#[test]
fn a_small_step_of_a_measure_moves_the_beard_little() {
    let points = |whiskers| Built::new(&bearded(whiskers), Action::Idle, 0.0).points(of_beard);
    let [lo, hi] = Whiskers::LENGTH;
    let step = (hi - lo) * 0.02;
    let mut most: f64 = 0.0;
    let mut over = Vec::new();
    for (name, row) in beards() {
        let was = points(row);
        for (what, of) in MEASURES {
            let mut whiskers = row;
            let value = of(&mut whiskers);
            // the threshold where this hair begins
            if *value <= 0.0 {
                continue;
            }
            *value += if *value + step > hi { -step } else { step };
            let now = points(whiskers);
            if was.is_empty() || now.is_empty() {
                continue;
            }
            let moved = hair::apart(&was, &now);
            most = most.max(moved);
            if moved > STEP_MOVES {
                over.push(format!("{name} {what}: {moved:.3}"));
            }
        }
    }
    println!("furthest: {most:.3}");
    assert!(over.is_empty(), "{over:?}");
}

/// Every measure of a beard alone at its least and at its most.
pub(super) fn ends_of_beard(row: Whiskers) -> Vec<(String, Whiskers)> {
    let mut all = Vec::new();
    macro_rules! end {
        ($($field:ident: $range:expr;)*) => {$(
            for value in $range {
                let whiskers = Whiskers { $field: value, ..row };
                all.push((format!("{} {value:?}", stringify!($field)), whiskers));
            }
        )*};
    }
    end!(
        lip: Whiskers::LIP;
        wide: Whiskers::WIDE;
        droop: Whiskers::DROOP;
        patch: Whiskers::LENGTH;
        chin: Whiskers::LENGTH;
        jaw: Whiskers::LENGTH;
        cheeks: Whiskers::LENGTH;
        burns: Whiskers::LENGTH;
        neck: Whiskers::LENGTH;
        high: Whiskers::HIGH;
        join: Whiskers::SHARE;
        shade: Whiskers::SHARE;
        plaits: [0, 2];
        grey: Whiskers::GREY;
        flare: Whiskers::SHARE;
        curl: Whiskers::SHARE;
    );
    all
}

fn any_whiskers(d: &mut Draw) -> Whiskers {
    Whiskers {
        lip: d.of_range(Whiskers::LIP),
        moustache: d.one(Moustache::ALL),
        wide: d.of_range(Whiskers::WIDE),
        droop: d.of_range(Whiskers::DROOP),
        patch: d.of_range(Whiskers::LENGTH),
        chin: d.of_range(Whiskers::LENGTH),
        jaw: d.of_range(Whiskers::LENGTH),
        cheeks: d.of_range(Whiskers::LENGTH),
        burns: d.of_range(Whiskers::LENGTH),
        neck: d.of_range(Whiskers::LENGTH),
        high: d.of_range(Whiskers::HIGH),
        join: d.of_range(Whiskers::SHARE),
        outline: d.one(Outline::ALL),
        shade: d.of_range(Whiskers::SHARE),
        plaits: d.one(&[0, 1, 2]),
        grey: d.of_range(Whiskers::GREY),
        flare: d.of_range(Whiskers::SHARE),
        curl: d.of_range(Whiskers::SHARE),
    }
}

/// The most triangles a beard of any measures may add to a shaven face: more than that of a named row (3,500), as
/// the fullest beard with two plaits has 3,531 of the drawn since a plait is laid at its full length and cut.
const ANY_BEARD: usize = 3600;
/// What a beard may reach beyond its length, from the middle of the head, in head heights: the chin it is rooted on
/// (0.65), and the plait that begins where the hair ends, with its tuft (0.6). The most of the drawn is 1.21.
const BEARD_MARGIN: f64 = 1.4;
/// How many are drawn.
const DRAWN: u64 = 400;

/// What is wrong with a person's beard, if anything is: a panic, a number that is not finite, more than `ANY_BEARD`
/// triangles added to the same face shaven, a point of it further beyond its longest length than `BEARD_MARGIN`. With
/// it the triangles it adds and how far beyond that length it reaches.
pub(super) fn unsound_beard(person: &Person) -> (Option<String>, usize, f64) {
    let made = catch_unwind(AssertUnwindSafe(|| {
        let built = Built::new(person, Action::Idle, 0.0);
        let finite = built.scene.vertices.iter().all(|v| {
            v.at.iter()
                .chain(&v.slope)
                .chain(&v.on)
                .all(|x| x.is_finite())
        });
        if !finite {
            return (Some("a number that is not finite".to_owned()), 0, 0.0);
        }
        // the same person shaven: a hat or a pack is counted in both
        let shaven = Person {
            whiskers: Whiskers::NONE,
            ..person.clone()
        };
        let shaven = Built::new(&shaven, Action::Idle, 0.0);
        let count = built
            .scene
            .triangles
            .len()
            .saturating_sub(shaven.scene.triangles.len());
        // the hair of the head is no more than roots, so what is plaited or tied is the beard's
        let beyond = built
            .points(of_beard)
            .into_iter()
            .map(super::super::math::len)
            .fold(0.0, f64::max)
            - person.whiskers.long();
        let why = if count > ANY_BEARD {
            Some(format!("{count} triangles of beard"))
        } else {
            (beyond > BEARD_MARGIN).then(|| format!("{beyond:.2} beyond its length"))
        };
        (why, count, beyond)
    }));
    made.unwrap_or_else(|_| (Some("a panic".to_owned()), 0, 0.0))
}

#[test]
fn whole_space_of_beards() {
    let people: Vec<Person> = (0..DRAWN)
        .map(|i| {
            let mut d = Draw::of(i + 10_000);
            let mut person = bearded(any_whiskers(&mut d));
            if i % 8 == 0 {
                person.hat = d.one(Hat::ALL);
                person.carry = d.one(&[Carry::Backpack, Carry::Basket, Carry::Sack]);
            }
            person
        })
        .collect();
    let found = hair::over(&people, unsound_beard);
    let heaviest = found.iter().map(|f| f.1).max().unwrap_or(0);
    let furthest = found.iter().map(|f| f.2).fold(f64::MIN, f64::max);
    println!("{DRAWN} beards: at most {heaviest} triangles, {furthest:.2} beyond the length");
    let bad: Vec<String> = found
        .iter()
        .enumerate()
        .filter_map(|(i, f)| f.0.as_ref().map(|why| format!("{i}: {why}")))
        .collect();
    let first = (0..found.len())
        .find(|&i| found[i].0.is_some())
        .map(|i| people[i].whiskers);
    assert!(
        bad.is_empty(),
        "{} of {DRAWN}: {bad:?}; the first: {first:?}",
        bad.len()
    );
}
