//! What shows through what lies over it, and what is inside what it must not be in: people one by one and in twos, drawn
//! from all sides.
use super::super::actor::{Action, Actor};
use super::super::math::{hash, RAD};
use super::super::pair::pair_up;
use super::super::person::{Over, Person};
use super::super::raster::Points;
use super::super::scene::{Scene, Triangle};
use super::super::sit::Seat;
use super::super::style::Style;
use super::super::{build_figure, Seen};
use super::crowd::{armed, feels_of, ties};
use super::{of_the_mock_up, over_people, Known, Tally};
use std::sync::OnceLock;

/// The size of the pictures: points to a body's height, the height, the ground, the width for one and for two.
const SCALE: f64 = 260.0;
const HIGH: usize = 340;
const GROUND: f64 = 310.0;
const ONE: usize = 300;
const TWO: usize = 420;
/// So many points make a cell, a point of the picture as the game shows it, and so many cells a fault.
const CELL: f64 = 7.3;
const FAULT: f64 = 3.0;

/// Names of parts: those that begin so, and those that are just so.
struct Names {
    say: &'static str,
    begin: &'static [&'static str],
    whole: &'static [&'static str],
}
impl Names {
    const fn new(
        say: &'static str,
        begin: &'static [&'static str],
        whole: &'static [&'static str],
    ) -> Self {
        Self { say, begin, whole }
    }
    fn holds(&self, name: &str) -> bool {
        self.whole.contains(&name) || self.begin.iter().any(|b| name.starts_with(b))
    }
}

const TRUNK: Names = Names::new("trunk", &[], &["trunk"]);
const ARM: Names = Names::new("arm", &["arm"], &[]);
const CLOAK: Names = Names::new("cloak", &[], &["cloak"]);
/// What must stay beneath, what covers it, and how much of the lower one counts, along it. A leak is a place where the
/// lower one is nearest, yet the cover lies close behind it.
const COVERS: [(Names, Names, f64); 13] = [
    (
        Names::new("leg", &["leg", "boot", "cuff boot", "strap boot"], &[]),
        TRUNK,
        9.0,
    ),
    (
        TRUNK,
        Names::new("front", &[], &["apron", "tabard", "waistcoat", "collar"]),
        9.0,
    ),
    // a bent belly hangs over it
    (TRUNK, Names::new("belt", &[], &["belt"]), 0.13),
    (
        Names::new("arm", &["arm", "pauldron"], &[]),
        Names::new("collar", &[], &["collar"]),
        0.08,
    ),
    (
        Names::new(
            "clothes",
            &[
                "trunk",
                "belt",
                "arm",
                "apron",
                "tabard",
                "waistcoat",
                "leg",
                "boot",
            ],
            &[],
        ),
        CLOAK,
        9.0,
    ),
    (
        Names::new("head", &[], &["head", "ear", "hair"]),
        Names::new("hat", &[], &["hat", "hat band", "hat roll"]),
        9.0,
    ),
    (
        Names::new("back", &["trunk", "arm", "cloak", "hair"], &[]),
        Names::new("pack", &[], &["pack", "pack flap", "bedroll"]),
        9.0,
    ),
    (
        TRUNK,
        Names::new("hood or fur", &[], &["hat wrap", "fur"]),
        9.0,
    ),
    (Names::new("hood", &[], &["hat wrap"]), CLOAK, 9.0),
    (ARM, Names::new("cuff", &["cuff "], &[]), 9.0),
    (
        Names::new(
            "shoulders",
            &["trunk", "collar", "fur", "arm", "cloak", "hat wrap"],
            &[],
        ),
        Names::new("hair", &[], &["hair", "hair tail", "hair plait"]),
        9.0,
    ),
    (
        Names::new("breast", &["trunk", "collar", "cloak", "hat wrap"], &[]),
        Names::new("beard", &[], &["beard"]),
        9.0,
    ),
    (
        Names::new("hair", &["hair"], &[]),
        Names::new("bandage", &[], &["bandage"]),
        9.0,
    ),
];

/// Solid things that must not go into each other: a body into what stands or is held, and one body into another.
const BODY: Names = Names::new(
    "body",
    &[],
    &[
        "trunk", "head", "arm L", "arm R", "leg L", "leg R", "boot L", "boot R",
    ],
);
const CORE: Names = Names::new(
    "body without arms",
    &[],
    &["trunk", "head", "leg L", "leg R", "boot L", "boot R"],
);
const SOLID: Names = Names::new(
    "station",
    &[],
    &[
        "anvil", "block", "table", "trestle", "board", "log", "hot iron",
    ],
);
const TOOL: Names = Names::new("tool", &[], &["hammer", "hoe", "axe", "saw", "blade"]);
const SACK: Names = Names::new("sack", &[], &["sack load"]);
const OTHER: Names = Names::new(
    "the other one",
    &[],
    &[
        "2:trunk", "2:head", "2:arm L", "2:arm R", "2:leg L", "2:leg R", "2:boot L", "2:boot R",
    ],
);
const APART: [(Names, Names); 5] = [
    (BODY, SOLID),
    (CORE, TOOL),
    (CORE, SACK),
    (BODY, OTHER),
    (TOOL, OTHER),
];

/// How deep one part is at each point it covers: its front, and its back as seen from behind.
struct Depth {
    front: Vec<f32>,
    back: Vec<f32>,
}

/// One picture, and what was found in all so far.
#[derive(Default)]
struct Looker {
    points: Points,
    tally: Tally,
}
impl Looker {
    fn draw(&mut self, scene: &Scene, width: usize) {
        let zero = [width as f64 / 2.0, GROUND];
        self.points.raster(scene, width, HIGH, SCALE, zero);
    }
    /// Draws nothing but some parts.
    fn only(&mut self, scene: &mut Scene, of: &[Vec<Triangle>], want: &[bool], width: usize) {
        scene.triangles.clear();
        for (part, _) in of.iter().zip(want).filter(|(_, want)| **want) {
            scene.triangles.extend_from_slice(part);
        }
        self.draw(scene, width);
    }

    fn look(&mut self, scene: Scene, width: usize, place: &str) {
        self.look_for(scene, width, place, &APART);
    }

    /// Looks for what shows through, and for the pairs that must stay apart.
    fn look_for(
        &mut self,
        mut scene: Scene,
        width: usize,
        place: &str,
        pairs: &[(Names, Names)],
    ) {
        self.tally.pictures += 1;
        if scene
            .vertices
            .iter()
            .any(|v| v.at.iter().any(|x| x.is_nan()))
        {
            self.tally.note("not a number".into(), 999.0, place);
        }
        self.draw(&scene, width);
        let top = self.points.part.clone();
        let depth = self.points.depth.clone();
        let along: Vec<f32> = self.points.on.iter().map(|on| on[1]).collect();
        let mut of = vec![Vec::new(); scene.parts.len()];
        for t in &scene.triangles {
            of[usize::from(t.part)].push(*t);
        }
        for (under, over, most) in &COVERS {
            let named = |names: &Names| -> Vec<bool> {
                scene.parts.iter().map(|part| names.holds(part)).collect()
            };
            let (low, up) = (named(under), named(over));
            if !low.contains(&true) || !up.contains(&true) {
                continue;
            }
            self.only(&mut scene, &of, &up, width);
            let leaks = |k: &usize| {
                let k = *k;
                let gap = f64::from(depth[k]) - f64::from(self.points.depth[k]);
                depth[k] > -8.0
                    && low[usize::from(top[k])]
                    && f64::from(along[k]) < *most
                    && self.points.filled(k)
                    && self.points.slope[k][2] > 0.25
                    && gap < 0.02
                    && gap > 0.0008
            };
            let count = (0..top.len()).filter(leaks).count();
            let what = || format!("{} through {}", under.say, over.say);
            found(&mut self.tally, what, count, place);
        }
        self.apart(&mut scene, &of, width, place, pairs);
    }

    /// One part takes the depth from its back to its front; two parts that share much of it are inside each other.
    fn apart(
        &mut self,
        scene: &mut Scene,
        of: &[Vec<Triangle>],
        width: usize,
        place: &str,
        pairs: &[(Names, Names)],
    ) {
        let parts = scene.parts.clone();
        let mut depths: Vec<Option<Depth>> = parts.iter().map(|_| None).collect();
        let named = |names: &Names| -> Vec<usize> {
            (0..parts.len())
                .filter(|i| names.holds(&parts[*i]))
                .collect()
        };
        for (one, other) in pairs {
            let (one, other) = (named(one), named(other));
            if other.is_empty() {
                continue;
            }
            for i in one.iter().chain(&other) {
                if depths[*i].is_none() {
                    depths[*i] = Some(self.depth(scene, of, *i, width));
                }
            }
            for i in &one {
                for j in &other {
                    let (Some(p), Some(q)) = (&depths[*i], &depths[*j]) else {
                        continue;
                    };
                    let shared = |k: &usize| {
                        let k = *k;
                        let front = f64::from(p.front[k].min(q.front[k]));
                        let back = f64::from((-p.back[k]).max(-q.back[k]));
                        p.front[k] > -8.0 && q.front[k] > -8.0 && front - back > 0.012
                    };
                    let count = (0..p.front.len()).filter(shared).count();
                    let what = || format!("{} into {}", parts[*i], parts[*j]);
                    found(&mut self.tally, what, count, place);
                }
            }
        }
    }
    fn depth(
        &mut self,
        scene: &mut Scene,
        of: &[Vec<Triangle>],
        part: usize,
        width: usize,
    ) -> Depth {
        let want: Vec<bool> = (0..of.len()).map(|i| i == part).collect();
        self.only(scene, of, &want, width);
        let front = self.points.depth.clone();
        let turn = |scene: &mut Scene| scene.vertices.iter_mut().for_each(|v| v.at[2] = -v.at[2]);
        turn(scene);
        self.draw(scene, width);
        turn(scene);
        Depth {
            front,
            back: self.points.depth.clone(),
        }
    }
}

fn found(to: &mut Tally, what: impl Fn() -> String, points: usize, place: &str) {
    let cells = (points as f64 / CELL + 0.5).floor();
    if cells >= FAULT {
        to.note(what(), cells, place);
    }
}

/// What is looked at from more sides, as it is seen most.
fn often(action: Action) -> bool {
    matches!(
        action,
        Action::Idle | Action::Walk | Action::Run | Action::Strike
    )
}

/// The person of a number as the mock-up changes them for this check: a third in cloaks, some children.
fn person_of(who: u32) -> Person {
    let mut person = Person::someone(who);
    if (who - 1).is_multiple_of(3) {
        person.over = Over::Cloak;
    }
    if who % 7 == 5 {
        person.age = f64::from(3 + who % 12);
    }
    person
}

fn alone(looker: &mut Looker, style: &Style, who: u32) {
    let (person, feel, i) = (person_of(who), feels_of(who), who - 1);
    for (a, action) in of_the_mock_up().enumerate() {
        let person = armed(&person, action);
        for q in 0..2 {
            let sides: Vec<u32> = if often(action) {
                [0, 2, 4, 6].map(|x| x + q).into()
            } else {
                [0, 3, 5].map(|x| (x + who + a as u32 + q) % 8).into()
            };
            for side in sides {
                let at = (f64::from(q) + hash(f64::from(i))) / 2.0 % 1.0;
                let mut one = Actor::new(style, &person, &feel, action);
                (one.phase, one.cycle) = (at, f64::from((i * 7 + q * 3) % 11));
                one.talk = i % 5 == 0;
                let seen = Seen {
                    yaw: f64::from(side) * 45.0,
                    pitch: style.pitch,
                };
                let mut scene = Scene::new(1.0);
                build_figure(&mut scene, &one, at * 2.0 + f64::from(i) * 1.7, &seen);
                let place = format!("person {who} {} {at:.2} yaw {}", action.word(), side * 45);
                looker.look_for(scene, ONE, &place, &AT_REST);
            }
        }
    }
}

/// Two of them: walking together, standing, and one who works while the other stands by.
fn together(looker: &mut Looker, style: &Style, who: u32) {
    let works: Vec<Action> = of_the_mock_up().filter(|a| !often(*a)).collect();
    let persons = [person_of(who), Person::someone(who + 500)];
    let feels = [feels_of(who), feels_of(who + 500)];
    for s in 0..6 {
        let action = match s {
            0 | 3 => Action::Walk,
            4 => works[who as usize % works.len()],
            _ => Action::Idle,
        };
        let turned = f64::from((who + s * 3) % 8 * 45);
        let at = (hash(f64::from(who * 5 + s)) + f64::from(s) / 6.0) % 1.0;
        let now = at * 3.0 + f64::from(who);
        let first = armed(&persons[0], action);
        let mut a = Actor::new(style, &first, &feels[0], action);
        (a.phase, a.cycle, a.talk) = (at, f64::from(s), s == 1);
        let beside = if action.moves() { action } else { Action::Idle };
        let mut b = Actor::new(style, &persons[1], &feels[1], beside);
        (b.phase, b.cycle) = ((at + 0.37) % 1.0, f64::from(s + 1));
        let [bond, back] = ties(who + s);
        let mut scene = Scene::new(1.0);
        for (i, one) in pair_up(&a, &b, bond, back, now).iter().enumerate() {
            scene.prefix = if i == 0 { "" } else { "2:" }.into();
            let seen = Seen {
                yaw: turned + one.turn / RAD,
                pitch: style.pitch,
            };
            build_figure(&mut scene, one, now, &seen);
        }
        let place = format!(
            "persons {who}+{} {} {at:.2} cam {turned}",
            who + 500,
            action.word()
        );
        looker.look(scene, TWO, &place);
    }
}

/// All pictures, looked at once for all the tests.
fn all() -> &'static Tally {
    static ALL: OnceLock<Tally> = OnceLock::new();
    ALL.get_or_init(|| {
        over_people(|who| {
            let mut looker = Looker::default();
            alone(&mut looker, &Style::PLAIN, who);
            together(&mut looker, &Style::PLAIN, who);
            looker.tally
        })
    })
}

/// The faults that the mock-up has as well: the same numbers at the same places. None may be added, and none may grow; one
/// that is mended leaves this list.
const KNOWN: [Known; 12] = [
    ("arm L into table", 6, 9.0),
    ("arm R into board", 3, 7.0),
    ("arm through collar", 6, 4.0),
    ("arm through cuff", 7, 9.0),
    ("back through pack", 32, 19.0),
    ("clothes through cloak", 7, 23.0),
    ("head through hat", 1, 3.0),
    ("leg through trunk", 17, 38.0),
    ("shoulders through hair", 13, 5.0),
    ("trunk into table", 1, 9.0),
    ("trunk through belt", 11, 8.0),
    ("trunk through front", 2, 5.0),
];

#[test]
fn nothing_shows_through_or_goes_into_another_beyond_what_is_known() {
    let all = all();
    assert_eq!(all.pictures, 2784);
    let beyond = all.beyond(&KNOWN);
    assert!(beyond.is_empty(), "{beyond:?} of\n{}", all.lines());
}

#[test]
#[ignore = "96 times in 2784 pictures, as in the mock-up: leg through trunk 17 times up to 38 cells, clothes through cloak \
            7 up to 23, back through pack 32 up to 19, arm through cuff 7 up to 9, trunk through belt 11 up to 8, \
            shoulders through hair 13 up to 5, trunk through front 2 up to 5, arm through collar 6 up to 4, head \
            through hat 1 up to 3"]
fn nothing_shows_through_what_lies_over_it() {
    let all = all().of(" through ");
    assert!(all.faults.is_empty(), "\n{}", all.lines());
}

#[test]
#[ignore = "10 times in 2784 pictures, as in the mock-up: arm L into table 6 times up to 9 cells, trunk into table 1 up to \
            9, arm R into board 3 up to 7"]
fn nothing_solid_goes_into_another() {
    let all = all().of(" into ");
    assert!(all.faults.is_empty(), "\n{}", all.lines());
}

/// The hands of one who sits rest on the thighs, not in them.
const AT_REST: [(Names, Names); 1] = [(
    Names::new("hand", &["hand"], &[]),
    Names::new("thigh", &[], &["leg L", "leg R"]),
)];

/// One who sits: on a bare seat, at a table, and eating there; idle, listening and talking, from four sides.
fn sitting(looker: &mut Looker, style: &Style, who: u32, seat: f64) {
    let (person, feel, i) = (person_of(who), feels_of(who), who - 1);
    let person = armed(&person, Action::Idle);
    for (s, (table, eats)) in [(None, false), (Some(TABLE), false), (Some(TABLE), true)]
        .into_iter()
        .enumerate()
    {
        for (action, talk) in [
            (Action::Idle, false),
            (Action::Listen, false),
            (Action::Idle, true),
        ] {
            let at = hash(f64::from(who * 7 + s as u32));
            let mut one = Actor::new(style, &person, &feel, action);
            (one.phase, one.cycle, one.talk) = (at, f64::from((i + s as u32) % 9), talk);
            one.seat = Some(Seat {
                top: seat,
                table,
                eats,
            });
            let now = at * 3.0 + f64::from(i) * 1.7;
            let shoes = one.pose(now).foot.map(|foot| foot[1]);
            assert_eq!(
                shoes, [0.0; 2],
                "the feet of person {who} are flat on the floor"
            );
            for side in 0..4 {
                let seen = Seen {
                    yaw: f64::from(side) * 90.0 + 20.0,
                    pitch: style.pitch,
                };
                let mut scene = Scene::new(1.0);
                build_figure(&mut scene, &one, now, &seen);
                let place = format!(
                    "person {who} sits {s} {} talk {talk} side {side}",
                    action.word()
                );
                looker.look(scene, ONE, &place);
            }
            // nothing goes under the floor or down through the seat
            let mut scene = Scene::new(1.0);
            build_figure(&mut scene, &one, now, &Seen::default());
            let top = seat + 0.001;
            if table.is_some() {
                for t in &scene.triangles {
                    if scene.parts[usize::from(t.part)].starts_with("hand ") {
                        for i in t.of {
                            let [_, y, z] = scene.vertices[i as usize].place();
                            assert!(
                                !(z > 0.13 && y < TABLE - 0.006),
                                "person {who} has a {} in the table at {y} {z}, seat {table:?} eats {eats} {talk}",
                                scene.parts[usize::from(t.part)]
                            );
                        }
                    }
                }
            }
            for v in &scene.vertices {
                let [x, y, z] = v.place();
                assert!(y > -0.006, "person {who} under the floor by {y}");
                assert!(
                    !(x.abs() < 0.08 && z.abs() < 0.08 && y < top - 0.006),
                    "person {who} in the seat at {x} {y} {z}"
                );
            }
        }
    }
}

/// The heights of a stool, of a bench and of a table, in heights of a grown person.
const SEAT: f64 = 0.45 / 1.75;
const BENCH: f64 = 0.48 / 1.75;
const TABLE: f64 = 0.765 / 1.75;

#[test]
fn one_who_sits_shows_nothing_through_and_keeps_out_of_the_seat() {
    let all = over_people(|who| {
        let mut looker = Looker::default();
        for seat in [SEAT, BENCH] {
            sitting(&mut looker, &Style::PLAIN, who, seat);
        }
        looker.tally
    });
    assert_eq!(all.pictures, 2 * 24 * 3 * 3 * 4);
    assert!(all.faults.is_empty(), "\n{}", all.lines());
}

#[test]
fn tmp_arms() {
    use super::super::actor::Body;
    use super::super::pose::{Skeleton, L, R};
    let style = super::super::style::ready()[1].style(1.0);
    for who in [6_u32, 7, 9] {
        let (person, feel) = (person_of(who), feels_of(who));
        let mut one = Actor::new(&style, &person, &feel, Action::Sleep);
        one.phase = 0.3;
        let pose = one.pose(1.0);
        let body = Body::new(&person, &style);
        let view = pose.lay();
        let k = Skeleton::new(&body, &pose, &view);
        let j = &k.j;
        let y = |v: [f64; 3]| [v[0], v[1] - j.chest[1], v[2]];
        println!("person {who} head {:?} h {} sh {:?} {:?} el {:?} {:?} ha {:?} {:?} hip {:?}", y(j.head), k.m.h, y(j.shoulder[L]), y(j.shoulder[R]), y(j.elbow[L]), y(j.elbow[R]), y(j.hand[L]), y(j.hand[R]), y(j.pelvis));
    }
    for n in [L, R] {
        let mut best: Vec<(f64, [f64; 3], String)> = Vec::new();
        let steps = |a: f64, b: f64| (0..=10).map(move |i| a + (b - a) * f64::from(i) / 10.0);
        for x in steps(-0.6, 0.4) {
            for yy in steps(-0.9, 0.4) {
                for z in steps(0.0, 0.9) {
                    let mut cost = 0.0;
                    let mut say = String::new();
                    for who in [6_u32, 7, 9] {
                        let (person, feel) = (person_of(who), feels_of(who));
                        let mut one = Actor::new(&style, &person, &feel, Action::Sleep);
                        one.phase = 0.3;
                        let mut pose = one.pose(1.0);
                        pose.hand[n] = [x, yy, z];
                        let body = Body::new(&person, &style);
                        let view = pose.lay();
                        let k = Skeleton::new(&body, &pose, &view);
                        let j = &k.j;
                        let c = j.chest[1];
                        let (el, ha, sh) = (j.elbow[n][1] - c, j.hand[n][1] - c, j.shoulder[n][1] - c);
                        let top = sh > 0.0;
                        // the upper arm lies along the body, the lower one puts its hand under the cheek
                        let dist = |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
                        if top {
                            let want = [j.pelvis[0], j.chest[1] - 0.03, j.pelvis[2]];
                            let belly = [0.5 * (j.chest[0] + want[0]), j.chest[1] - 0.02, 0.5 * (j.chest[2] + want[2])];
                            let d = ((j.hand[n][0] - belly[0]).powi(2) + (j.hand[n][2] - belly[2]).powi(2)).sqrt();
                            cost += (el - sh).max(0.0) * 8.0 + (ha - 0.05).max(0.0) * 8.0 + (-0.09 - ha).max(0.0) * 8.0 + (-0.04 - el).max(0.0) * 8.0 + d;
                        } else {
                            let cheek = [j.head[0], j.head[1] - 0.5 * k.m.h, j.head[2]];
                            cost += dist(j.hand[n], cheek) + (el - 0.0).max(0.0) * 8.0 + (ha - 0.0).max(0.0) * 4.0 + (-0.11 - el).max(0.0) * 8.0;
                        }
                        say += &format!(" [{who} top {top} el {el:.3} ha {ha:.3} sh {sh:.3}]");
                    }
                    best.push((cost, [x, yy, z], say));
                }
            }
        }
        best.sort_by(|a, b| a.0.total_cmp(&b.0));
        for b in best.iter().take(3) {
            println!("BEST {n} {:?} {:?}{}", b.0, b.1, b.2);
        }
    }
}
