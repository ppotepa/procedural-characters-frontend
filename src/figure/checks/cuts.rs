//! The cuts of hair: where the hairline runs and where the locks lie, what each row builds and how it follows its
//! measures.
use super::super::actor::Action;
use super::super::math::len;
use super::super::person::{
    Carry, Cut, Ends, Front, Hairdo, Hat, Person, Run, Shave, Tie, Whiskers,
};
use super::super::scalp::low;
use super::hair::{self, apart, hairdos, of_hair, Built};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn a_centre_part_leaves_no_bare_strip() {
    let brow = low(&Cut::CentrePart.hairdo(), 0.0);
    assert!(brow <= 44.0, "{brow}");
}

#[test]
fn short_hair_recedes_at_the_temples() {
    let low = |d| low(&Cut::Crop.hairdo(), d);
    let (temple, around) = (low(38.0), (low(20.0) + low(56.0)) / 2.0);
    assert!(temple >= around + 5.0, "{temple} over {around}");
}

#[test]
fn every_named_cut_builds_finite_under_every_hat_standing_and_bowed() {
    let people = hairdos()
        .into_iter()
        .map(|(name, hair)| {
            let person = Person {
                hair,
                ..Person::PLAIN
            };
            (name, person)
        })
        .collect();
    hair::all_finite(people);
}

#[test]
fn the_hair_of_a_row_has_at_most_14000_triangles() {
    let mut counts: Vec<(usize, String)> = hairdos()
        .into_iter()
        .map(|(name, hair)| (Built::hair(hair).triangles(of_hair).len(), name))
        .collect();
    counts.sort_by(|a, b| b.cmp(a));
    println!("heaviest cuts: {:?}", &counts[..3]);
    assert!(counts[0].0 <= 14_000, "{:?}", &counts[..3]);
}

type Measure = (&'static str, [f64; 2], f64, fn(&mut Hairdo) -> &mut f64);

/// Every measure that is turned by itself, its range, and how far a step of 2% of it may move the hair, in head
/// heights: from any point of the one figure to the nearest point of the other. Points are not paired by their order,
/// as sheets and clumps begin and end at thresholds (a way shorter than 0.12 is not laid, sheets part where the ends
/// of neighbours do, hair over half way on end is all mass), and each shifts all that are numbered after it.
const MEASURES: [Measure; 7] = [
    ("top", Hairdo::LENGTH, 0.4, |h| &mut h.top),
    ("sides", Hairdo::LENGTH, 0.4, |h| &mut h.sides),
    ("back", Hairdo::LENGTH, 0.4, |h| &mut h.back),
    ("lift", Hairdo::LIFT, 0.1, |h| &mut h.lift),
    ("brow", Hairdo::BROW, 0.05, |h| &mut h.brow),
    ("tail", Hairdo::TAIL, 0.15, |h| &mut h.tail),
    ("thick", Hairdo::THICK, 0.1, |h| &mut h.thick),
];

#[test]
fn a_small_step_of_a_measure_moves_the_hair_little() {
    let points = |hair| Built::hair(hair).points(of_hair);
    let rows = hairdos();
    let found = hair::over(&rows, |(name, row)| {
        let was = points(*row);
        let mut most = [0.0; MEASURES.len()];
        let mut over = Vec::new();
        for (i, (what, [lo, hi], bound, of)) in MEASURES.into_iter().enumerate() {
            let mut hair = *row;
            let value = of(&mut hair);
            let step = (hi - lo) * 0.02;
            *value += if *value + step > hi { -step } else { step };
            let now = points(hair);
            // the first length of all is where hair begins: there is nothing to measure from
            if was.is_empty() || now.is_empty() {
                continue;
            }
            most[i] = apart(&was, &now);
            if most[i] > bound {
                over.push(format!("{name} {what}: {:.3}", most[i]));
            }
        }
        (most, over)
    });
    let most: [f64; 7] = std::array::from_fn(|i| found.iter().map(|f| f.0[i]).fold(0.0, f64::max));
    println!("furthest by measure: {most:.3?}");
    let over: Vec<String> = found.into_iter().flat_map(|f| f.1).collect();
    assert!(over.is_empty(), "{over:?}");
}

/// Numbers from 0 to 1 by a fixed rule (SplitMix64), the same for the same index on every run.
pub(super) struct Draw(pub u64);
impl Draw {
    pub fn of(index: u64) -> Draw {
        Draw(index.wrapping_mul(0xd134_2543_de82_ef95))
    }
    pub fn share(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
    }
    /// A number in a range, both ends among them: one draw in twenty lands on each end.
    pub fn of_range(&mut self, [lo, hi]: [f64; 2]) -> f64 {
        lo + (hi - lo) * (self.share() * 1.1 - 0.05).clamp(0.0, 1.0)
    }
    pub fn one<T: Copy>(&mut self, all: &[T]) -> T {
        all[(self.share() * all.len() as f64) as usize]
    }
}

fn any_hairdo(d: &mut Draw) -> Hairdo {
    let share = Hairdo::SHARE;
    Hairdo {
        line: std::array::from_fn(|_| d.of_range(Hairdo::LINE)),
        temples: d.of_range(Hairdo::TEMPLES),
        peak: d.of_range(Hairdo::PEAK),
        gone: d.of_range(Hairdo::GONE),
        skin: d.of_range(share),
        shave: d.one(Shave::ALL),
        shave_to: d.of_range(Hairdo::SHAVE_TO),
        stubble: d.of_range(share),
        top: d.of_range(Hairdo::LENGTH),
        sides: d.of_range(Hairdo::LENGTH),
        back: d.of_range(Hairdo::LENGTH),
        run: d.one(Run::ALL),
        side: d.one(&[1.0, -1.0]),
        lift: d.of_range(Hairdo::LIFT),
        stand: d.of_range(share),
        fall: d.of_range(share),
        messy: d.of_range(Hairdo::MESSY),
        wave: d.of_range(Hairdo::WAVE),
        turns: d.of_range(Hairdo::TURNS),
        curl: d.of_range(share),
        lock: d.of_range(Hairdo::LOCK),
        ends: d.one(Ends::ALL),
        hem: (d.share() < 0.5).then(|| d.of_range(Hairdo::HEM)),
        front: d.one(Front::ALL),
        brow: d.of_range(Hairdo::BROW),
        tie: d.one(Tie::ALL),
        tie_at: d.of_range(Hairdo::TIE_AT),
        tail: d.of_range(Hairdo::TAIL),
        thick: d.of_range(Hairdo::THICK),
        // (drawn last, so that the draws before them stay what they were)
        fade: d.of_range(Hairdo::FADE),
        sheen: d.of_range(Hairdo::SHEEN),
        tips: d.of_range(Hairdo::TIPS),
        salt: d.of_range(share),
        ropes: d.of_range(share),
        band: d.of_range(Hairdo::BAND),
        parting: d.of_range(Hairdo::PARTING),
    }
}

/// The most triangles the hair of any measures may have: more than that of a named row (14,000), as long, waved and
/// straying hair has up to 15,112 of the drawn before what it is tied into and a band round the head, which bring it
/// to 16,880.
const ANY_HAIR: usize = 17_500;
/// What hair may reach beyond its length (and its tail, if tied), from the middle of the head, in head heights: the
/// skull it is rooted on (0.5) and a little for how far it stands off it, a knot, a curl or a wave.
const MARGIN: f64 = 0.6;

/// How far the hair of a figure reaches beyond what its measures give; negative within them.
fn beyond(built: &Built, hair: &Hairdo) -> f64 {
    let tail = if hair.tie == Tie::None {
        0.0
    } else {
        hair.tail
    };
    let furthest = built
        .points(of_hair)
        .into_iter()
        .map(len)
        .fold(0.0, f64::max);
    furthest - hair.long() - tail
}

/// What is wrong with the figure of a person as far as hair and beard go, if anything is: a panic, a number that is
/// not finite, more triangles of hair than `ANY_HAIR`, hair further out than its measures allow.
pub(super) fn unsound(person: &Person) -> Option<String> {
    let made = catch_unwind(AssertUnwindSafe(|| {
        let built = Built::new(person, Action::Idle, 0.0);
        let finite = built.scene.vertices.iter().all(|v| {
            v.at.iter()
                .chain(&v.slope)
                .chain(&v.on)
                .all(|x| x.is_finite())
        });
        if !finite {
            return Some("a number that is not finite".to_owned());
        }
        // the hair alone: what is plaited or tied on a beard is named as hair is
        let shaven = Person {
            whiskers: Whiskers::NONE,
            ..person.clone()
        };
        let built = Built::new(&shaven, Action::Idle, 0.0);
        let count = built.triangles(of_hair).len();
        if count > ANY_HAIR {
            return Some(format!("{count} triangles of hair"));
        }
        let over = beyond(&built, &person.hair) - MARGIN;
        (over > 0.0).then(|| format!("hair {over:.2} further out than its measures allow"))
    }));
    made.unwrap_or_else(|_| Some("a panic".to_owned()))
}

/// The measures of a hairdo that differ from the plain one and are needed for the fault: each is set back to the plain
/// one and left there if the figure is still unsound.
fn least(mut person: Person) -> String {
    macro_rules! back {
        ($($field:ident)*) => {$(
            let mut tried = person.clone();
            tried.hair.$field = Hairdo::PLAIN.$field;
            if unsound(&tried).is_some() {
                person = tried;
            }
        )*};
    }
    back!(line temples peak gone skin shave shave_to stubble top sides back run side lift stand fall messy wave turns
        curl lock ends hem front brow tie tie_at tail thick);
    let worn = format!("{:?}", person.hair);
    let plain = format!("{:?}", Hairdo::PLAIN);
    let differs: Vec<&str> = worn
        .trim_start_matches("Hairdo { ")
        .split(", ")
        .filter(|field| !plain.contains(field))
        .collect();
    format!(
        "{differs:?} balding {} hat {:?} carry {:?}: {:?}",
        person.balding,
        person.hat,
        person.carry,
        unsound(&person)
    )
}

#[test]
fn whole_space_of_hair() {
    let people: Vec<Person> = (0..DRAWN)
        .map(|i| {
            let mut d = Draw::of(i);
            let mut person = Person {
                hair: any_hairdo(&mut d),
                balding: d.of_range(Hairdo::GONE),
                ..Person::PLAIN
            };
            if i % 8 == 0 {
                person.hat = d.one(Hat::ALL);
                person.carry = d.one(&[Carry::Backpack, Carry::Basket, Carry::Sack]);
            }
            person
        })
        .collect();
    let found = hair::over(&people, |person| {
        let built = catch_unwind(AssertUnwindSafe(|| {
            let built = Built::new(person, Action::Idle, 0.0);
            (built.triangles(of_hair).len(), beyond(&built, &person.hair))
        }));
        (unsound(person), built.unwrap_or((0, 0.0)))
    });
    let heaviest = found.iter().map(|f| f.1 .0).max().unwrap_or(0);
    let furthest = found.iter().map(|f| f.1 .1).fold(f64::MIN, f64::max);
    println!("{DRAWN} hairdos: at most {heaviest} triangles, {furthest:.2} beyond length and tail");
    let bad: Vec<usize> = (0..found.len()).filter(|&i| found[i].0.is_some()).collect();
    let first = bad.first().map(|&i| least(people[i].clone()));
    assert!(
        bad.is_empty(),
        "{} of {DRAWN}, draws {bad:?}; least case of the first: {first:?}",
        bad.len()
    );
}

/// How many are drawn.
const DRAWN: u64 = 600;

/// Every measure of a hairdo alone at its least and at its most.
fn ends_of_hair(row: Hairdo) -> Vec<(String, Hairdo)> {
    let mut all = Vec::new();
    macro_rules! end {
        ($($name:literal $($at:tt).+ : $range:expr;)*) => {$(
            for value in $range {
                let mut hair = row;
                hair.$($at).+ = value;
                all.push((format!("{} {value:?}", $name), hair));
            }
        )*};
    }
    let share = Hairdo::SHARE;
    let mut line = row.line;
    for (i, name) in ["line brow", "line side", "line nape"].iter().enumerate() {
        for value in Hairdo::LINE {
            line[i] = value;
            all.push((format!("{name} {value}"), Hairdo { line, ..row }));
            line = row.line;
        }
    }
    end!(
        "temples" temples: Hairdo::TEMPLES;
        "peak" peak: Hairdo::PEAK;
        "gone" gone: Hairdo::GONE;
        "skin" skin: share;
        "shave_to" shave_to: Hairdo::SHAVE_TO;
        "stubble" stubble: share;
        "top" top: Hairdo::LENGTH;
        "sides" sides: Hairdo::LENGTH;
        "back" back: Hairdo::LENGTH;
        "side" side: [-1.0, 1.0];
        "lift" lift: Hairdo::LIFT;
        "stand" stand: share;
        "fall" fall: share;
        "messy" messy: Hairdo::MESSY;
        "wave" wave: Hairdo::WAVE;
        "turns" turns: Hairdo::TURNS;
        "curl" curl: share;
        "lock" lock: Hairdo::LOCK;
        "hem" hem: Hairdo::HEM.map(Some);
        "brow" brow: Hairdo::BROW;
        "tie_at" tie_at: Hairdo::TIE_AT;
        "tail" tail: Hairdo::TAIL;
        "thick" thick: Hairdo::THICK;
        "fade" fade: Hairdo::FADE;
        "sheen" sheen: Hairdo::SHEEN;
        "tips" tips: Hairdo::TIPS;
        "salt" salt: Hairdo::SHARE;
        "ropes" ropes: Hairdo::SHARE;
        "band" band: Hairdo::BAND;
        "parting" parting: Hairdo::PARTING;
    );
    all
}

#[test]
fn the_ends_of_every_range() {
    let mut people: Vec<(String, Person)> = Vec::new();
    let rows = [
        ("plain", Hairdo::PLAIN),
        ("Long", Cut::Long.hairdo()),
        ("HighTail", Cut::HighTail.hairdo()),
    ];
    for (row, hair) in rows {
        for (end, hair) in ends_of_hair(hair) {
            let person = Person {
                hair,
                ..Person::PLAIN
            };
            people.push((format!("{row} {end}"), person));
        }
    }
    let beards = [
        ("shaven", Whiskers::NONE),
        ("Full", super::super::person::Beard::Full.whiskers()),
        (
            "LongMoustache",
            super::super::person::Beard::LongMoustache.whiskers(),
        ),
    ];
    for (row, whiskers) in beards {
        for (end, whiskers) in super::whiskers::ends_of_beard(whiskers) {
            let person = Person {
                whiskers,
                ..Person::PLAIN
            };
            people.push((format!("{row} {end}"), person));
        }
    }
    let found = hair::over(&people, |(name, person)| {
        let why = if person.whiskers == Whiskers::NONE && !name.starts_with("shaven") {
            unsound(person)
        } else {
            super::whiskers::unsound_beard(person).0
        };
        why.map(|why| format!("{name}: {why}"))
    });
    let bad: Vec<String> = found.into_iter().flatten().collect();
    println!("{} ends of ranges", people.len());
    assert!(bad.is_empty(), "{bad:?}");
}
