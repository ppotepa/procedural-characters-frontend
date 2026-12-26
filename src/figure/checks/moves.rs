//! Every named cut and beard while a person moves, in plain clothes and in a cloak: no body and no cloth shows through
//! the hair from just under it, and no hair goes into the body.
use super::super::actor::{Action, Actor};
use super::super::math::{app, ry, RAD};
use super::super::person::{Beard, Cut, Feelings, Hairdo, Over, Person, Tie, Whiskers};
use super::super::raster::Points;
use super::super::scene::{Scene, Triangle};
use super::super::sit::Seat;
use super::super::style::Style;
use super::super::{build_figure, Seen};
use super::crowd::armed;
use super::hair::Built;
use super::of_the_mock_up;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;

/// The pictures, as `looks` takes them.
const SCALE: f64 = 260.0;
const WIDE: usize = 300;
const HIGH: usize = 340;
const GROUND: f64 = 310.0;
/// So many points make a cell, and so many cells a fault.
const CELL: f64 = 7.3;
const FAULT: f64 = 3.0;
/// Hair and body that share more depth than this are inside each other (as in `looks`).
const SHARED: f32 = 0.012;
/// From the front, from both sides and from behind.
const YAWS: [f64; 4] = [0.0, 90.0, 180.0, 270.0];
const MOMENTS: [f64; 2] = [0.2, 0.7];
/// The two actions a short cut and a short beard are looked at in.
const SHORT_IN: [&str; 2] = ["run", "dig"];

/// What may not be seen through hair from just behind it, and what through a beard.
const UNDER_HAIR: [&str; 6] = ["trunk", "collar", "fur", "cloak", "hat wrap", "arm"];
const UNDER_BEARD: [&str; 3] = ["trunk", "collar", "cloak"];
/// What hair may not go into, each looked at by itself, as each is one straight thing: the trunk, and the halves of the
/// sleeves without the shoulder (as `resting` halves them).
const SOLIDS: [(&str, &[&str]); 5] = [
    ("trunk", &["trunk", "collar", "belt"]),
    ("upper arm L", &["upper L"]),
    ("lower arm L", &["lower L"]),
    ("upper arm R", &["upper R"]),
    ("lower arm R", &["lower R"]),
];

/// Names the sleeves by their halves and leaves the shoulder and the elbow out.
fn halved(scene: &mut Scene) {
    for side in ["L", "R"] {
        let arm = scene.part(&format!("arm {side}"));
        let halves = ["upper", "lower"].map(|half| scene.part(&format!("{half} {side}")));
        for t in scene.triangles.iter_mut().filter(|t| t.part == arm) {
            let along = t.of.map(|i| scene.vertices[i as usize].on[1]);
            let least = along.into_iter().fold(f32::MAX, f32::min);
            let most = along.into_iter().fold(f32::MIN, f32::max);
            if least > 0.55 {
                t.part = halves[1];
            } else if least > 0.35 && most < 0.52 {
                t.part = halves[0];
            }
        }
    }
}

/// A thing a person does: an action of the mock-up, or sitting.
#[derive(Clone, Copy)]
struct Doing {
    say: &'static str,
    action: Action,
    sits: bool,
}

fn doings() -> Vec<Doing> {
    let mut all: Vec<Doing> = of_the_mock_up()
        .map(|action| Doing {
            say: action.word(),
            action,
            sits: false,
        })
        .collect();
    all.push(Doing {
        say: "sit",
        action: Action::Idle,
        sits: true,
    });
    all
}

/// A named cut or beard, and whether it hangs far enough to be looked at in every action.
struct Worn {
    name: String,
    hair: Hairdo,
    whiskers: Whiskers,
    beard: bool,
    long: bool,
}

fn worn() -> Vec<Worn> {
    let mut all: Vec<Worn> = Cut::ALL
        .iter()
        .filter(|c| c.hairdo() != Hairdo::PLAIN)
        .map(|c| Worn {
            name: c.word().to_owned(),
            hair: c.hairdo(),
            whiskers: Whiskers::NONE,
            beard: false,
            long: false,
        })
        .collect();
    all.extend(
        Beard::ALL
            .iter()
            .filter(|b| b.whiskers() != Whiskers::NONE)
            .map(|b| Worn {
                name: format!("beard:{}", b.word()),
                hair: Hairdo::PLAIN,
                whiskers: b.whiskers(),
                beard: true,
                long: false,
            }),
    );
    for one in &mut all {
        let person = Person {
            hair: one.hair,
            whiskers: one.whiskers,
            ..Person::PLAIN
        };
        let built = Built::new(&person, Action::Idle, 0.0);
        let beard = one.beard;
        let lowest = built
            .points(|p| is_worn(p, beard) && p != "scalp")
            .iter()
            .fold(0.0, |low: f64, p| low.min(p[1]));
        // under the jaw, or a beard down to the chest
        one.long = if beard {
            lowest < -0.6
        } else {
            lowest < -0.4 || one.hair.tie != Tie::None
        };
    }
    all
}

/// The parts that are the hair looked at, or the beard on a head of no more than roots.
fn is_worn(name: &str, beard: bool) -> bool {
    if beard {
        name == "beard" || name == "hair plait" || name == "tie"
    } else {
        name == "tie" || name.starts_with("hair") && name != "hair roots"
    }
}

fn figure(hair: Hairdo, whiskers: Whiskers, over: Over, doing: Doing, moment: f64) -> Scene {
    let person = Person {
        hair,
        whiskers,
        over,
        ..Person::PLAIN
    };
    let person = armed(&person, doing.action);
    let (style, feel) = (Style::PLAIN, Feelings::default());
    let mut one = Actor::new(&style, &person, &feel, doing.action);
    one.phase = moment;
    one.seat = doing.sits.then_some(Seat {
        top: 0.45 / 1.75,
        table: None,
        eats: false,
    });
    let mut scene = Scene::new(1.0);
    build_figure(&mut scene, &one, moment * 2.0, &Seen::default());
    scene
}

/// Some parts of a scene alone, turned about the upright.
fn alone(scene: &Scene, names: impl Fn(&str) -> bool, yaw: f64, back: bool) -> Scene {
    let want: Vec<bool> = scene.parts.iter().map(|p| names(p)).collect();
    let mut out = Scene::new(1.0);
    out.parts = scene.parts.clone();
    let turn = ry(yaw * RAD);
    let mut at = vec![u32::MAX; scene.vertices.len()];
    for t in &scene.triangles {
        if !want[usize::from(t.part)] {
            continue;
        }
        let of = t.of.map(|i| {
            let i = i as usize;
            if at[i] == u32::MAX {
                at[i] = out.vertices.len() as u32;
                let mut v = scene.vertices[i];
                v.at = app(&turn, v.place()).map(|x| x as f32);
                v.slope = app(&turn, v.slope.map(f64::from)).map(|x| x as f32);
                if back {
                    v.at[2] = -v.at[2];
                }
                out.vertices.push(v);
            }
            at[i]
        });
        out.triangles.push(Triangle { of, ..*t });
    }
    out
}

fn drawn(scene: &Scene, points: &mut Points) {
    let zero = [WIDE as f64 / 2.0, GROUND];
    points.raster(scene, WIDE, HIGH, SCALE, zero);
}

/// The figure without hair and beard, from one side: all of it, and the front and back of each solid.
struct Body {
    all: Points,
    parts: Vec<String>,
    solids: Vec<[Vec<f32>; 2]>,
}

fn bodies(over: Over, doing: Doing, moment: f64) -> Vec<Body> {
    let scene = figure(Hairdo::PLAIN, Whiskers::NONE, over, doing, moment);
    let not_hair = |p: &str| !is_worn(p, false) && p != "scalp" && p != "beard";
    let mut halves = figure(Hairdo::PLAIN, Whiskers::NONE, over, doing, moment);
    halved(&mut halves);
    YAWS.iter()
        .map(|&yaw| {
            let mut all = Points::default();
            drawn(&alone(&scene, not_hair, yaw, false), &mut all);
            let solids = SOLIDS
                .iter()
                .map(|(_, names)| {
                    [false, true].map(|back| {
                        let mut points = Points::default();
                        drawn(
                            &alone(&halves, |p| names.contains(&p), yaw, back),
                            &mut points,
                        );
                        points.depth
                    })
                })
                .collect();
            Body {
                all,
                parts: scene.parts.clone(),
                solids,
            }
        })
        .collect()
}

/// The most cells of each pair of parts over the sides, and the side that has them.
fn found(bodies: &[Body], scene: &Scene, beard: bool) -> BTreeMap<String, (f64, f64)> {
    let under: &[&str] = if beard { &UNDER_BEARD } else { &UNDER_HAIR };
    let what = if beard { "beard" } else { "hair" };
    let mut most: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    let (mut front, mut back) = (Points::default(), Points::default());
    for (yaw, body) in YAWS.into_iter().zip(bodies) {
        drawn(&alone(scene, |p| is_worn(p, beard), yaw, false), &mut front);
        if front.empty() {
            continue;
        }
        drawn(&alone(scene, |p| is_worn(p, beard), yaw, true), &mut back);
        let low: Vec<Option<&str>> = body
            .parts
            .iter()
            .map(|p| under.iter().copied().find(|u| p.starts_with(u)))
            .collect();
        let mut count: BTreeMap<String, usize> = BTreeMap::new();
        let [x0, x1, y0, y1] = front.drawn;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = y * WIDE + x;
                if !front.filled(i) {
                    continue;
                }
                let part = || scene.parts[usize::from(front.part[i])].as_str();
                // the body is nearest, and the hair lies close behind it
                if body.all.filled(i) && body.all.slope[i][2] > 0.25 {
                    let gap = body.all.depth[i] - front.depth[i];
                    if gap > 0.0008 && gap < 0.02 {
                        if let Some(low) = low[usize::from(body.all.part[i])] {
                            *count
                                .entry(format!("{low} through {}", part()))
                                .or_default() += 1;
                        }
                    }
                }
                for ((name, _), [near, far]) in SOLIDS.iter().zip(&body.solids) {
                    // seen from behind, the depths are turned about
                    let (near, far) = (near[i], -far[i]);
                    let inside = |z: f32| near - z > SHARED && z - far > SHARED;
                    if near > -8.0 && (inside(front.depth[i]) || inside(-back.depth[i])) {
                        *count.entry(format!("{what} into {name}")).or_default() += 1;
                        break;
                    }
                }
            }
        }
        for (pair, points) in count {
            let cells = (points as f64 / CELL + 0.5).floor();
            let worst = most.entry(pair).or_default();
            if cells > worst.0 {
                *worst = (cells, yaw);
            }
        }
    }
    most.retain(|_, worst| worst.0 >= FAULT);
    most
}

/// One fault: of which name, in which doing, in or out of a cloak, of which pair, and how many cells.
struct Fault {
    name: usize,
    doing: &'static str,
    cloak: bool,
    moment: f64,
    pair: String,
    cells: f64,
    yaw: f64,
}

/// Every name in every doing: the bodies are drawn once for all the names, as hair changes nothing of them.
fn look_all(all: &[Worn]) -> Vec<Fault> {
    let mut keys = Vec::new();
    for over in [Over::None, Over::Cloak] {
        for doing in doings() {
            for moment in MOMENTS {
                keys.push((over, doing, moment));
            }
        }
    }
    let next = AtomicUsize::new(0);
    let faults = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..thread::available_parallelism().map_or(1, usize::from) {
            scope.spawn(|| {
                while let Some(&(over, doing, moment)) =
                    keys.get(next.fetch_add(1, Ordering::Relaxed))
                {
                    let bodies = bodies(over, doing, moment);
                    for (name, one) in all.iter().enumerate() {
                        if !one.long && !SHORT_IN.contains(&doing.say) {
                            continue;
                        }
                        let scene = figure(one.hair, one.whiskers, over, doing, moment);
                        for (pair, (cells, yaw)) in found(&bodies, &scene, one.beard) {
                            faults.lock().expect("no one fails").push(Fault {
                                name,
                                doing: doing.say,
                                cloak: over == Over::Cloak,
                                moment,
                                pair,
                                cells,
                                yaw,
                            });
                        }
                    }
                }
            });
        }
    });
    let mut faults = faults.into_inner().expect("no one fails");
    // the same order on every run
    faults.sort_by(|a, b| {
        b.cells
            .total_cmp(&a.cells)
            .then(a.name.cmp(&b.name))
            .then(a.pair.cmp(&b.pair))
            .then(a.doing.cmp(b.doing))
            .then(a.cloak.cmp(&b.cloak))
            .then(a.moment.total_cmp(&b.moment))
    });
    faults
}

/// The ten worst names among some faults, which come worst first, and how many cuts and beards are among them.
fn line<'a>(all: &[Worn], faults: impl Iterator<Item = &'a Fault>) -> String {
    let mut seen = BTreeSet::new();
    let mut counts = [0, 0];
    let mut worst = Vec::new();
    for f in faults {
        if !seen.insert(f.name) {
            continue;
        }
        counts[usize::from(all[f.name].beard)] += 1;
        if worst.len() < 10 {
            worst.push(format!(
                "{} {:.0} ({}, {}{} {} at {:.0})",
                all[f.name].name,
                f.cells,
                f.pair,
                f.doing,
                if f.cloak { " cloak" } else { "" },
                f.moment,
                f.yaw
            ));
        }
    }
    format!(
        "{} cuts, {} beards: {}",
        counts[0],
        counts[1],
        worst.join("; ")
    )
}

fn length_of(one: &Worn) -> &'static str {
    let long = if one.beard {
        one.whiskers.long()
    } else {
        one.hair.long()
    };
    match long {
        l if l <= 0.0 => "none",
        l if l < 0.3 => "short",
        l if l < 0.9 => "medium",
        _ => "long",
    }
}

fn table(all: &[Worn], faults: &[Fault]) {
    println!("TABLE all: {}", line(all, faults.iter()));
    for doing in doings() {
        let some = faults.iter().filter(|f| f.doing == doing.say);
        println!("TABLE action {}: {}", doing.say, line(all, some));
    }
    for &tie in Tie::ALL {
        let some = faults
            .iter()
            .filter(|f| !all[f.name].beard && all[f.name].hair.tie == tie);
        println!("TABLE tie {}: {}", tie.word(), line(all, some));
    }
    for length in ["none", "short", "medium", "long"] {
        let some = faults.iter().filter(|f| length_of(&all[f.name]) == length);
        println!("TABLE length {length}: {}", line(all, some));
    }
    let mut pairs: BTreeMap<&str, Vec<&Fault>> = BTreeMap::new();
    for f in faults {
        pairs.entry(&f.pair).or_default().push(f);
    }
    for (pair, some) in pairs {
        println!("TABLE pair {pair}: {}", line(all, some.into_iter()));
    }
}

/// What is known to be wrong: a line a pair of parts, with the names. It may only shrink.
const KNOWN: [(&str, &str); 10] = [
    (
        "arm through hair plait",
        "longTwinBraids oneSideBraid sideBraid twinBraids",
    ),
    (
        "arm through hair tail",
        "longBoundTail",
    ),
    (
        "beard into lower arm L",
        "beard:hermit beard:long beard:longForked beard:longPointed beard:patriarch",
    ),
    (
        "beard into trunk",
        "beard:hermit beard:neckBeard",
    ),
    (
        "beard into upper arm L",
        "beard:hermit beard:patriarch",
    ),
    (
        "cloak through hair",
        "wild",
    ),
    (
        "hair into lower arm L",
        "fringeTwinBraids longTwinBraids oneSideBraid sideBraid twinBraids",
    ),
    (
        "hair into lower arm R",
        "longTwinBraids",
    ),
    (
        "hair into trunk",
        "bandLong bandWaves deepWaves long longCurtains longFringe longLayers longSidePart longSwept longSweptBack looseRinglets smallBraids templePlaits templePlaitsWaves veryLong waves wild",
    ),
    (
        "trunk through hair",
        "bandWaves longSwept looseRinglets templePlaitsWaves waves wild",
    ),
];

#[test]
fn nothing_passes_between_hair_and_body_while_a_person_moves() {
    let start = std::time::Instant::now();
    let all = worn();
    let faults = look_all(&all);
    table(&all, &faults);
    let found: BTreeSet<String> = faults
        .iter()
        .map(|f| format!("{}|{}", f.pair, all[f.name].name))
        .collect();
    let known: BTreeSet<String> = KNOWN
        .iter()
        .flat_map(|(pair, names)| {
            names
                .split_whitespace()
                .map(move |name| format!("{pair}|{name}"))
        })
        .collect();
    let new: Vec<&String> = found.difference(&known).collect();
    let mended = known.difference(&found).count();
    println!(
        "{} names ({} in every doing), {} faults, {} known, {mended} known and no longer found, {:?}",
        all.len(),
        all.iter().filter(|w| w.long).count(),
        found.len(),
        known.len(),
        start.elapsed()
    );
    if !new.is_empty() || mended > 0 {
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
