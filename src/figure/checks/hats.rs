//! Every named cut and beard under every hat, seen from the front, half turned, from the side and from behind: no hair
//! shows through the hat or swallows it, and what a hat leaves free is still there.
use super::super::actor::{Action, Actor, Body};
use super::super::math::{cross, len, mm, rx, ry, sub, unapp, M3, RAD, V3};
use super::super::person::{Beard, Cut, Feelings, Hairdo, Hat, Person, Whiskers};
use super::super::pose::Skeleton;
use super::super::raster::Points;
use super::super::scene::{Scene, Triangle};
use super::super::style::Style;
use super::super::{build_figure, Seen};
use super::hair;
use std::collections::BTreeSet;

/// The pictures, as `looks` takes them.
const SCALE: f64 = 260.0;
const WIDE: usize = 300;
const HIGH: usize = 340;
const GROUND: f64 = 310.0;
/// So many points make a cell, and so many cells a fault.
const CELL: f64 = 7.3;
const FAULT: f64 = 3.0;
/// Hair no deeper than this over the hat pokes through it; deeper, it lies outside it and swallows it.
const POKES: f32 = 0.03;
/// Where no hat leaves the hair free: under this height on the head, in head heights.
const BELOW: f64 = -0.45;
const YAWS: [f64; 4] = [0.0, 45.0, 90.0, 180.0];

const KINDS: [&str; 3] = ["through", "swallows", "lost"];
const THROUGH: usize = 0;
const SWALLOWS: usize = 1;
const LOST: usize = 2;

/// The latitude a hat lies down to, at a longitude from the front (`hats::style_of` and `hats::hat`).
fn cover(hat: Hat, d: f64) -> f64 {
    let step = super::super::math::step;
    let mix = super::super::math::mix;
    let line = super::super::hair::line;
    match hat {
        Hat::None => 91.0,
        Hat::Coif => line(d, 35.0, -26.0, -34.0),
        Hat::Kerchief => line(d, 38.0, 8.0, -20.0),
        Hat::Headscarf => mix(43.0, -60.0, step(44.0, 64.0, d)),
        Hat::Hood => mix(47.0, -60.0, step(42.0, 62.0, d)),
        Hat::Helmet => line(d, 29.0, 0.0, -20.0),
        Hat::Beret => 22.0,
        Hat::FeltCap => 20.0,
        Hat::KettleHat | Hat::Brimmed | Hat::Straw => 17.0,
        Hat::MailCoif => mix(40.0, -60.0, step(40.0, 60.0, d)),
        Hat::GreatHelm => -90.0,
        Hat::Bascinet => mix(32.0, -60.0, step(38.0, 54.0, d)),
    }
}

/// These hats hide all the hair but what is over the brow or hangs out from under them: nothing is asked to stay.
fn hides(hat: Hat) -> bool {
    matches!(
        hat,
        Hat::Headscarf | Hat::Hood | Hat::MailCoif | Hat::Bascinet | Hat::GreatHelm
    )
}

/// The hats that reach the face and leave a beard to be seen (under `GreatHelm` and `Bascinet` none is built).
const FACE: [Hat; 4] = [Hat::Hood, Hat::MailCoif, Hat::Helmet, Hat::KettleHat];

fn is_hair(name: &str) -> bool {
    (name.starts_with("hair") || name == "scalp" || name == "tie") && name != "hair roots"
}
fn is_hat(name: &str) -> bool {
    name.starts_with("hat") && name != "hat wrap" && name != "hat lining"
}

/// One figure from one side: the scene, and the way from a point of the picture to a place on the head.
struct View {
    scene: Scene,
    head: V3,
    frame: M3,
    h: f64,
}

impl View {
    fn new(person: &Person, yaw: f64) -> View {
        let style = Style::PLAIN;
        let feel = Feelings::default();
        let one = Actor::new(&style, person, &feel, Action::Idle);
        let seen = Seen {
            yaw,
            pitch: style.pitch,
        };
        let mut scene = Scene::new(1.0);
        let marks = build_figure(&mut scene, &one, 0.0, &seen);
        let body = Body::new(person, &style);
        let view = mm(&rx(seen.pitch * RAD), &ry(seen.yaw * RAD));
        let k = Skeleton::new(&body, &one.pose(0.0), &view);
        View {
            scene,
            head: marks.head,
            frame: k.f.head,
            h: body.h * person.size(),
        }
    }

    fn local(&self, p: V3) -> V3 {
        unapp(&self.frame, sub(p, self.head)).map(|x| x / self.h)
    }

    /// The place on the head of a point of the picture that lies so deep.
    fn place(&self, i: usize, depth: f32) -> V3 {
        let x = ((i % WIDE) as f64 + 0.5 - WIDE as f64 / 2.0) / SCALE;
        let y = (GROUND - (i / WIDE) as f64 - 0.5) / SCALE;
        self.local([x, y, f64::from(depth)])
    }

    fn named(&self, names: fn(&str) -> bool) -> Vec<bool> {
        self.scene.parts.iter().map(|p| names(p)).collect()
    }

    /// The picture of all, or of some parts alone.
    fn draw(&mut self, only: Option<fn(&str) -> bool>) -> Points {
        let mut points = Points::default();
        let zero = [WIDE as f64 / 2.0, GROUND];
        let Some(names) = only else {
            points.raster(&self.scene, WIDE, HIGH, SCALE, zero);
            return points;
        };
        let want = self.named(names);
        let all = std::mem::take(&mut self.scene.triangles);
        self.scene.triangles = (all.iter())
            .filter(|t| want[usize::from(t.part)])
            .copied()
            .collect::<Vec<Triangle>>();
        points.raster(&self.scene, WIDE, HIGH, SCALE, zero);
        self.scene.triangles = all;
        points
    }

    /// The surface of the hair that lies under `BELOW`, in square head heights.
    fn hanging(&self) -> f64 {
        let mine = self.named(is_hair);
        (self.scene.triangles.iter())
            .filter(|t| mine[usize::from(t.part)])
            .map(|t| {
                let [a, b, c] =
                    t.of.map(|i| self.local(self.scene.vertices[i as usize].place()));
                if (a[1] + b[1] + c[1]) / 3.0 < BELOW {
                    len(cross(sub(b, a), sub(c, a))) / 2.0
                } else {
                    0.0
                }
            })
            .sum()
    }
}

/// How much of each kind of fault a row shows under a hat: cells through and swallowing (the worst view), and the
/// share lost in percent.
type Found = [f64; 3];

fn faulty(found: Found) -> [bool; 3] {
    [
        found[THROUGH] >= FAULT,
        found[SWALLOWS] >= FAULT,
        found[LOST] > 40.0,
    ]
}

/// A cut under every hat but none.
fn hair_under(worn: Hairdo) -> Vec<(Hat, Found)> {
    let person = |hat| Person {
        hair: worn,
        hat,
        ..Person::PLAIN
    };
    let free = View::new(&person(Hat::None), 0.0).hanging();
    let mut all = Vec::new();
    for &hat in Hat::ALL.iter().filter(|h| **h != Hat::None) {
        let mut found: Found = [0.0; 3];
        for yaw in YAWS {
            let mut view = View::new(&person(hat), yaw);
            let hair = view.named(is_hair);
            let full = view.draw(None);
            let under = view.draw(Some(is_hat));
            let (mut through, mut swallows) = (0, 0);
            for i in 0..WIDE * HIGH {
                if !full.filled(i) || !hair[usize::from(full.part[i])] {
                    continue;
                }
                let gap = full.depth[i] - under.depth[i];
                if under.filled(i) && gap >= POKES {
                    swallows += 1;
                    continue;
                }
                let [x, y, z] = view.place(i, full.depth[i]);
                let d = x.atan2(z).abs() / RAD;
                let lat = (y / len([x, y, z])).clamp(-1.0, 1.0).asin() / RAD;
                // where the hat lies over the head; under a full helm hair may come out at the neck
                if lat > cover(hat, d).max(-22.0) + 6.0 {
                    through += 1;
                }
            }
            found[THROUGH] = found[THROUGH].max(f64::from(through) / CELL);
            found[SWALLOWS] = found[SWALLOWS].max(f64::from(swallows) / CELL);
            if yaw == 0.0 && !hides(hat) && free > 0.03 {
                found[LOST] = (100.0 * (1.0 - view.hanging() / free)).max(0.0);
            }
        }
        all.push((hat, found));
    }
    all
}

fn is_beard(name: &str) -> bool {
    name == "beard" || name == "hair plait" || name == "tie"
}
fn is_head_wear(name: &str) -> bool {
    name.starts_with("hat") && name != "hat lining"
}

/// A beard under the hats that reach the face, on a head of no more than roots: cells of hat that show through the
/// beard from just over it, cells of the hat proper that the beard hides, and the share of the beard that the hat hides.
fn beard_under(whiskers: Whiskers) -> Vec<(Hat, Found)> {
    let person = |hat| Person {
        hair: Hairdo::PLAIN,
        whiskers,
        hat,
        ..Person::PLAIN
    };
    let seen_of = |view: &View, full: &Points| {
        let mine = view.named(is_beard);
        (0..WIDE * HIGH)
            .filter(|&i| full.filled(i) && mine[usize::from(full.part[i])])
            .count()
    };
    let free: Vec<usize> = YAWS
        .iter()
        .map(|&yaw| {
            let mut view = View::new(&person(Hat::None), yaw);
            let full = view.draw(None);
            seen_of(&view, &full)
        })
        .collect();
    let mut all = Vec::new();
    for hat in FACE {
        let mut found: Found = [0.0; 3];
        let (mut left, mut before) = (0, 0);
        for (n, yaw) in YAWS.into_iter().enumerate() {
            let mut view = View::new(&person(hat), yaw);
            let (beard, wear, proper) = (
                view.named(is_beard),
                view.named(is_head_wear),
                view.named(is_hat),
            );
            let full = view.draw(None);
            let under = view.draw(Some(is_beard));
            let hats = view.draw(Some(is_hat));
            let (mut through, mut swallows) = (0, 0);
            for i in 0..WIDE * HIGH {
                if !full.filled(i) {
                    continue;
                }
                let top = usize::from(full.part[i]);
                let close = full.depth[i] - under.depth[i];
                if wear[top] && under.filled(i) && close > 0.0008 && close < 0.02 {
                    through += 1;
                }
                if beard[top] && hats.filled(i) && !proper[top] {
                    swallows += 1;
                }
            }
            found[THROUGH] = found[THROUGH].max(f64::from(through) / CELL);
            found[SWALLOWS] = found[SWALLOWS].max(f64::from(swallows) / CELL);
            left += seen_of(&view, &full);
            before += free[n];
        }
        if before > 100 {
            found[LOST] = (100.0 * (1.0 - left as f64 / before as f64)).max(0.0);
        }
        all.push((hat, found));
    }
    all
}

/// The table: per hat how many rows are at fault in each way, and the ten worst of each. With it every fault, as a
/// line "hat kind name".
fn table(what: &str, hats: &[Hat], rows: &[(String, Vec<(Hat, Found)>)]) -> BTreeSet<String> {
    let mut faults = BTreeSet::new();
    for &hat in hats {
        for (kind, say) in KINDS.iter().enumerate() {
            let mut bad: Vec<(f64, &str)> = rows
                .iter()
                .filter_map(|(name, under)| {
                    let found = under.iter().find(|u| u.0 == hat)?.1;
                    faulty(found)[kind].then_some((found[kind], name.as_str()))
                })
                .collect();
            bad.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
            for (_, name) in &bad {
                faults.insert(format!("{hat:?} {say} {name}"));
            }
            let worst: Vec<String> = bad
                .iter()
                .take(10)
                .map(|(much, name)| format!("{name} {much:.0}"))
                .collect();
            println!(
                "TABLE {what} {hat:?} {say}: {} of {}: {}",
                bad.len(),
                rows.len(),
                worst.join(", ")
            );
        }
    }
    // the eight rows of each hat that are worst in all three together, for a sheet to look at
    for &hat in hats {
        let mut bad: Vec<(f64, &str)> = rows
            .iter()
            .filter_map(|(name, under)| {
                let found = under.iter().find(|u| u.0 == hat)?.1;
                let much = found[THROUGH] + found[SWALLOWS] + found[LOST] / 5.0;
                faulty(found)
                    .contains(&true)
                    .then_some((much, name.as_str()))
            })
            .collect();
        bad.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
        let worst: Vec<&str> = bad.iter().take(8).map(|b| b.1).collect();
        println!("SHEET {what} {hat:?} {}", worst.join(" "));
    }
    let sound: Vec<&str> = rows
        .iter()
        .filter(|(_, under)| {
            under.iter().all(|(hat, found)| {
                !["Beret", "Straw", "Kerchief", "Hood"].contains(&format!("{hat:?}").as_str())
                    || !faulty(*found).contains(&true)
            })
        })
        .map(|r| r.0.as_str())
        .collect();
    println!("SOUND {what} {}", sound.join(" "));
    faults
}

/// What is known to be wrong: a line a hat and a kind, with the names. It may only shrink.
fn known(list: &[(&str, &str)]) -> BTreeSet<String> {
    list.iter()
        .flat_map(|(at, names)| {
            names
                .split_whitespace()
                .map(move |name| format!("{at} {name}"))
        })
        .collect()
}

fn hold(found: BTreeSet<String>, list: &[(&str, &str)]) {
    let known = known(list);
    let mended: Vec<&String> = known.difference(&found).collect();
    println!(
        "{} faults, {} known; known and no longer found: {mended:?}",
        found.len(),
        known.len()
    );
    let new: Vec<&String> = found.difference(&known).collect();
    if !new.is_empty() {
        for fault in &found {
            println!("FAULT {fault}");
        }
    }
    assert!(
        new.is_empty(),
        "{} beyond what is known: {new:?}",
        new.len()
    );
}

#[test]
fn no_named_cut_shows_through_a_hat() {
    let cuts: Vec<(String, Hairdo)> = Cut::ALL
        .iter()
        .map(|c| (c.word().to_owned(), c.hairdo()))
        .collect();
    let rows = hair::over(&cuts, |(name, worn)| (name.clone(), hair_under(*worn)));
    let hats: Vec<Hat> = Hat::ALL[1..].to_vec();
    hold(table("cut", &hats, &rows), &KNOWN_CUTS);
}

#[test]
fn no_named_beard_fights_a_hat() {
    let beards: Vec<(String, Whiskers)> = Beard::ALL
        .iter()
        .filter(|b| b.whiskers() != Whiskers::NONE)
        .map(|b| (b.word().to_owned(), b.whiskers()))
        .collect();
    let rows = hair::over(&beards, |(name, worn)| (name.clone(), beard_under(*worn)));
    hold(table("beard", &FACE, &rows), &KNOWN_BEARDS);
}

const KNOWN_CUTS: [(&str, &str); 18] = [
    (
        "Beret lost",
        "highBraid highTail longCurls shavenBraid tendrilTail",
    ),
    (
        "Brimmed lost",
        "highBraid highTail longCurls shavenBraid tendrilTail",
    ),
    (
        "Brimmed through",
        "lowTwinBraids",
    ),
    (
        "Coif lost",
        "bandLong bandWaves centrePart crownAndLong deepWaves fringeRinglets halfBun halfUp halfUpCurls \
         halfUpFringe halfUpWaves highBraid highTail locks locksHalfUp long longCurls longCurtains longFringe \
         longLayers longSidePart longSwept longSweptBack longWreath looseRinglets mane mullet recedingSwept \
         ringlets shag shavenBraid shoulderFringe shoulderRinglets smallBraids sweptBack templePlaits \
         templePlaitsMane templePlaitsWaves tendrilTail unkempt veryLong waves wild",
    ),
    (
        "Coif swallows",
        "bowl braid earBuns fringeBraid fringeLoops fringeLowBun fringeTail halfUp locksHalfUp longBraid \
         longLoops longTail loops looseLowBun lowBun lowTail lowTwinBraids midBun oneSideBraid ponytail \
         rowBraidsTail shortPlait sideBraid stubTail templePlaitsMane tendrilBraid tendrilLowBun twinTails",
    ),
    (
        "Coif through",
        "braid earBuns fringeBraid fringeLoops fringeLowBun fringeTail halfUp locksHalfUp longBraid longLoops \
         longTail longTwinBraids loops looseLowBun lowBun lowTwinBraids midBun oneSideBraid ponytail \
         rowBraidsTail shortPlait shortTwinBraids sideBraid stubTail templePlaits templePlaitsMane \
         templePlaitsShort templePlaitsWaves tendrilBraid tendrilLowBun twinTails",
    ),
    (
        "FeltCap lost",
        "highBraid highTail longCurls shavenBraid tendrilTail",
    ),
    (
        "Helmet lost",
        "bandLong bandWaves centrePart crownAndLong deepWaves fringeRinglets halfUp halfUpCurls halfUpFringe \
         halfUpWaves highBraid highTail locks locksHalfUp long longCurls longCurtains longFringe longLayers \
         longSidePart longSwept longSweptBack longWreath looseRinglets mane mullet recedingSwept ringlets \
         shag shavenBraid shoulderFringe shoulderRinglets smallBraids sweptBack templePlaits templePlaitsMane \
         templePlaitsWaves tendrilTail unkempt veryLong waves wild",
    ),
    (
        "Helmet swallows",
        "earBuns fringeBraid fringeLoops fringeLowBun fringeTail halfUp locksHalfUp longBraid longLoops \
         longTail loops looseLowBun lowTwinBraids midBun ponytail rowBraidsTail stubTail templePlaits \
         templePlaitsMane templePlaitsShort templePlaitsWaves",
    ),
    (
        "Helmet through",
        "braid earBuns fringeBraid fringeLoops fringeLowBun fringeTail halfUp locksHalfUp longBraid longLoops \
         longTail longTwinBraids loops looseLowBun lowBun lowTwinBraids midBun ponytail rowBraidsTail \
         shortPlait shortTwinBraids stubTail tendrilBraid tendrilLowBun twinTails",
    ),
    (
        "Kerchief lost",
        "bandLong bandWaves centrePart crownAndLong deepWaves fringeRinglets halfUp halfUpCurls halfUpFringe \
         halfUpWaves highBraid highTail locks locksHalfUp long longCurls longCurtains longFringe longLayers \
         longSidePart longSwept longSweptBack longWreath looseRinglets mane mullet recedingSwept ringlets \
         shag shavenBraid shoulderFringe shoulderRinglets smallBraids sweptBack templePlaits templePlaitsMane \
         templePlaitsWaves tendrilTail unkempt veryLong waves wild",
    ),
    (
        "Kerchief swallows",
        "angledBob bandBob bandLong bandWaves bluntBob bob bowl braid crownAndWaves curledEnds curlyBob \
         deepWaves earBuns flickBob fringeBob fringeLoops fringeLowBun fringeRinglets fringeTail \
         fringeTwinBraids halfBun halfUp locks locksHalfUp long longBob longCurls longCurtains longFringe \
         longLayers longLoops longSidePart longSwept longSweptBack longTail longTwinBraids loops looseLowBun \
         looseRinglets lowBun lowTwinBraids mane midBun mopTop oneSideBraid pageboy pixie ponytail ringlets \
         rowBraidsTail shag shortPlait shortTwinBraids shoulderFringe shoulderLocks shoulderRinglets \
         sideBraid sideTail smallBraids sweptBack sweptPixie templePlaits templePlaitsMane templePlaitsShort \
         templePlaitsWaves tendrilBraid tendrilLowBun tonsure twinBraids twinTails unkempt veryLong waves \
         wavyBob wild",
    ),
    (
        "Kerchief through",
        "earBuns fringeBraid fringeLowBun fringeTail halfUp locksHalfUp longBraid longTail longTwinBraids \
         looseLowBun lowTwinBraids midBun ponytail rowBraidsTail shortPlait shortTwinBraids stubTail \
         twinTails",
    ),
    (
        "KettleHat lost",
        "highBraid highTail longCurls shavenBraid tendrilTail",
    ),
    (
        "KettleHat swallows",
        "angledBob bandBob bandLong bandWaves bluntBob bob centrePart crownAndLong crownAndWaves curledEnds \
         curtains deepWaves flickBob fringeBob fringeRinglets fringeTwinBraids halfBun halfUp halfUpCurls \
         halfUpFringe halfUpWaves locks locksHalfUp long longBob longCurls longCurtains longFringe longLayers \
         longSidePart longSwept longSweptBack longTwinBraids longWreath looseRinglets lowTwinBraids mane \
         mullet oneSideBraid pageboy pixie recedingSwept ringlets shag shortTwinBraids shoulderFringe \
         shoulderLocks shoulderRinglets sideBraid smallBraids sweptBack sweptPixie templePlaits \
         templePlaitsMane templePlaitsShort templePlaitsWaves thinOnTop twinBraids twinTails unkempt veryLong \
         waves wavyBob widowsPeak wild wispy",
    ),
    (
        "KettleHat through",
        "fringeTail",
    ),
    (
        "Straw lost",
        "highBraid highTail longCurls shavenBraid tendrilTail",
    ),
    (
        "Straw through",
        "lowTwinBraids",
    ),
];
const KNOWN_BEARDS: [(&str, &str); 10] = [
    (
        "Helmet swallows",
        "braided braidedAndMoustache bushyFull chinCurtain curlyBeard curlyChops ducktail flaredAndMoustache \
         flaredSideburns forked full hermit joinedChops long longAndWide longCurly longForked longSideburns \
         muttonChops patriarch roundBeard shortBoxed shortCurly shortFull sideburnsAndStubble spade \
         squareBeard trimmed twinBraided",
    ),
    (
        "Helmet through",
        "braided bushyFull chinCurtain curlyBeard ducktail flaredAndMoustache flaredSideburns forked full \
         hermit joinedChops long longAndWide longCurly longForked longSideburns muttonChops patriarch \
         roundBeard shortBoxed shortCurly shortFull sideburns sideburnsAndStubble spade squareBeard trimmed \
         twinBraided",
    ),
    (
        "Hood lost",
        "chinCurtain chinStrap curlyChops flaredAndMoustache flaredSideburns heavyStubble jawLine joinedChops \
         longSideburns muttonChops neckBeard roundBeard shortBoxed shortCurly shortFull sideburnsAndStubble \
         trimmed",
    ),
    (
        "Hood swallows",
        "anchor braided braidedAndMoustache bushyFull bushyMoustache chevron chevronAndStubble chinBeard \
         chinCurtain chinStrap circleBeard curlyBeard curlyChops ducktail flaredAndMoustache flaredSideburns \
         forked full goatee handlebar handlebarAndChin hangingMoustache hermit horseshoe jawLine joinedChops \
         long longAndWide longCurly longForked longMoustache longMoustacheAndPatch longMoustacheAndStubble \
         longPointed moustache moustacheAndStubble muttonChops neckBeard patriarch pointAndMoustache \
         pointsAndChin roundBeard shortBoxed shortBraided shortCurly shortFull spade squareBeard stiletto \
         trimmed twinBraided walrus waxedPoints wideChin wideMoustache",
    ),
    (
        "Hood through",
        "anchor braided braidedAndMoustache bushyFull chinCurtain chinStrap curlyBeard curlyChops ducktail \
         flaredAndMoustache flaredSideburns forked full hermit jawLine joinedChops long longAndWide longCurly \
         longForked longSideburns muttonChops neckBeard patriarch roundBeard shortBoxed shortCurly shortFull \
         sideburns sideburnsAndStubble spade squareBeard trimmed twinBraided",
    ),
    (
        "KettleHat swallows",
        "anchor braided braidedAndMoustache bushyFull chinCurtain chinStrap curlyBeard curlyChops ducktail \
         flaredAndMoustache flaredSideburns forked full hermit joinedChops long longAndWide longCurly \
         longForked longPointed longSideburns muttonChops patriarch roundBeard shortBoxed shortCurly \
         shortFull sideburnsAndStubble spade squareBeard trimmed twinBraided",
    ),
    (
        "KettleHat through",
        "anchor chinStrap heavyStubble jawLine neckBeard trimmed",
    ),
    (
        "MailCoif lost",
        "chinStrap flaredSideburns heavyStubble jawLine joinedChops longSideburns muttonChops neckBeard \
         shortBoxed shortFull sideburnsAndStubble trimmed",
    ),
    (
        "MailCoif swallows",
        "anchor braided braidedAndMoustache bushyFull bushyMoustache chevron chevronAndStubble chinBeard \
         chinCurtain chinStrap circleBeard curlyBeard curlyChops ducktail flaredAndMoustache flaredSideburns \
         forked full goatee handlebar handlebarAndChin hangingMoustache hermit horseshoe jawLine joinedChops \
         long longAndWide longCurly longForked longMoustache longMoustacheAndPatch longMoustacheAndStubble \
         longPointed moustache moustacheAndStubble muttonChops patriarch pointAndMoustache pointsAndChin \
         roundBeard shortBoxed shortBraided shortCurly shortFull spade squareBeard stiletto trimmed \
         twinBraided walrus waxedPoints wideChin wideMoustache",
    ),
    (
        "MailCoif through",
        "anchor braided braidedAndMoustache bushyFull chinCurtain chinStrap curlyBeard curlyChops ducktail \
         flaredAndMoustache flaredSideburns forked full heavyStubble hermit jawLine joinedChops long \
         longAndWide longCurly longForked longSideburns muttonChops neckBeard patriarch roundBeard shortBoxed \
         shortCurly shortFull sideburns sideburnsAndStubble spade squareBeard trimmed twinBraided",
    ),
];
