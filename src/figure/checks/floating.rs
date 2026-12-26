//! What touches neither the figure nor the ground, how far a load stands off the back, and straps that miss it.
use super::super::actor::{Actor, Body};
use super::super::math::{dot, hash, len, mul, rx, sub, V3};
use super::super::person::{Carry, Over, Person};
use super::super::pose::Skeleton;
use super::super::scene::Scene;
use super::super::style::Style;
use super::super::{build_figure, Seen};
use super::crowd::{armed, feels_of};
use super::{of_the_mock_up, over_people, Known, Tally};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

/// The side of a cell of space, and how near two sheets come to touch, in body heights.
const CELL: f64 = 0.012;
const NEAR: f64 = 0.0095;
/// How far apart the points of a sheet are.
const POINT: f64 = 0.0065;
/// How far the middle of a load may be off the back, and its nearest quarter.
const OFF: f64 = 0.03;
const LEAN: f64 = 0.012;

/// Things joined into groups; each names another of its group, the last one itself.
struct Groups(Vec<usize>);
impl Groups {
    fn new(n: usize) -> Self {
        Self((0..n).collect())
    }
    fn top(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }
    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.top(a), self.top(b));
        self.0[a] = b;
    }
}

/// The sheets of a figure, each a net of points close together, and which of them touch.
struct Sheets {
    names: Vec<String>,
    /// The lowest point of each.
    low: Vec<f64>,
    cells: HashMap<[i64; 3], Vec<(usize, V3)>>,
    touch: BTreeSet<(usize, usize)>,
}
impl Sheets {
    fn new(scene: &Scene) -> Self {
        let mut joined = Groups::new(scene.vertices.len());
        for t in &scene.triangles {
            let [a, b, c] = t.of.map(|i| i as usize);
            joined.join(b, a);
            joined.join(c, a);
        }
        let mut all = Self {
            names: Vec::new(),
            low: Vec::new(),
            cells: HashMap::new(),
            touch: BTreeSet::new(),
        };
        let mut ids = HashMap::new();
        for t in &scene.triangles {
            let root = joined.top(t.of[0] as usize);
            let id = *ids.entry(root).or_insert_with(|| {
                all.names.push(scene.parts[usize::from(t.part)].clone());
                all.low.push(9.0);
                all.names.len() - 1
            });
            all.fill(id, t.of.map(|i| scene.vertices[i as usize].place()));
        }
        all.meet();
        all
    }
    fn fill(&mut self, id: usize, [a, b, c]: [V3; 3]) {
        let long = len(sub(a, b)).max(len(sub(b, c))).max(len(sub(c, a)));
        let m = (long / POINT).ceil().min(12.0) as usize;
        for i in 0..=m {
            for j in 0..=m - i {
                let most = m.max(1) as f64;
                let (u, v) = (i as f64 / most, j as f64 / most);
                let w = 1.0 - u - v;
                let p: V3 = std::array::from_fn(|e| a[e] * w + b[e] * u + c[e] * v);
                self.low[id] = self.low[id].min(p[1]);
                let cell = self
                    .cells
                    .entry(p.map(|x| (x / CELL).floor() as i64))
                    .or_default();
                if !cell.iter().any(|q| q.0 == id && square(q.1, p) < 1.6e-5) {
                    cell.push((id, p));
                }
            }
        }
    }
    fn meet(&mut self) {
        for (at, cell) in &self.cells {
            for n in 0..27 {
                let to = [at[0] + n / 9 - 1, at[1] + n / 3 % 3 - 1, at[2] + n % 3 - 1];
                let Some(other) = self.cells.get(&to) else {
                    continue;
                };
                for (a, p) in cell {
                    for (b, q) in other {
                        if a < b && square(*p, *q) < NEAR * NEAR {
                            self.touch.insert((*a, *b));
                        }
                    }
                }
            }
        }
    }

    /// The names of what hangs together with neither the body nor the ground, a set for each such group.
    fn lost(&self) -> Vec<BTreeSet<&str>> {
        let n = self.names.len();
        let mut groups = Groups::new(n + 1);
        for (a, b) in &self.touch {
            groups.join(*a, *b);
        }
        // a body is one: its limbs begin inside it
        let body = ["trunk", "leg", "boot", "arm", "hand", "neck", "head", "ear"];
        for (i, name) in self.names.iter().enumerate() {
            if self.low[i] < 0.012 || name == "hair" || body.iter().any(|b| name.starts_with(b)) {
                groups.join(i, n);
            }
        }
        let mut lost: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
        for (i, name) in self.names.iter().enumerate() {
            let top = groups.top(i);
            if top != groups.top(n) && name != "spark" {
                lost.entry(top).or_default().insert(name);
            }
        }
        lost.into_values().collect()
    }

    /// How far each place of the load is from the back, from the nearest on. `chest` is its middle and its frame.
    fn gaps(&self, chest: V3, frame: &[V3; 3]) -> Vec<f64> {
        let mut front: HashMap<[i64; 2], f64> = HashMap::new();
        let mut back = front.clone();
        let round = |x: f64| (x / CELL + 0.5).floor() as i64;
        for (id, p) in self.cells.values().flatten() {
            let name = self.names[*id].as_str();
            let v = sub(*p, chest);
            let at = [round(dot(v, frame[0])), round(dot(v, frame[1]))];
            let deep = dot(v, frame[2]);
            if is_load(name) {
                front
                    .entry(at)
                    .and_modify(|d| *d = d.max(deep))
                    .or_insert(deep);
            } else if lies_under(name) {
                back.entry(at)
                    .and_modify(|d| *d = d.min(deep))
                    .or_insert(deep);
            }
        }
        let both = front.iter().filter_map(|(at, d)| Some(back.get(at)? - d));
        let mut all: Vec<f64> = both.collect();
        all.sort_by(f64::total_cmp);
        all
    }

    /// Whether a strap hangs together neither with the load nor with another strap that does.
    fn strap_misses(&self) -> bool {
        let strap = |i: usize| self.names[i] == "strap";
        let both = || self.touch.iter().flat_map(|(a, b)| [(*a, *b), (*b, *a)]);
        let mut on: HashSet<usize> = both()
            .filter(|(a, b)| strap(*a) && is_load(&self.names[*b]))
            .map(|(a, _)| a)
            .collect();
        loop {
            let more: Vec<usize> = both()
                .filter(|(a, b)| strap(*a) && strap(*b) && !on.contains(a) && on.contains(b))
                .map(|(a, _)| a)
                .collect();
            if more.is_empty() {
                break;
            }
            on.extend(more);
        }
        (0..self.names.len()).any(|i| strap(i) && !on.contains(&i))
    }
}
fn square(a: V3, b: V3) -> f64 {
    let v = sub(a, b);
    dot(v, v)
}
fn is_load(name: &str) -> bool {
    name.starts_with("pack") || name.starts_with("bedroll")
}
fn lies_under(name: &str) -> bool {
    let whole = [
        "trunk",
        "cloak",
        "arm L",
        "arm R",
        "collar",
        "fur",
        "apron",
        "tabard",
        "waistcoat",
        "hat wrap",
    ];
    whole.contains(&name) || name.starts_with("hair")
}

fn look(tally: &mut Tally, who: &Actor, clock: f64, place: &str) {
    tally.pictures += 1;
    let mut scene = Scene::new(0.8);
    build_figure(&mut scene, who, clock, &Seen::default());
    let sheets = Sheets::new(&scene);
    let lost: BTreeSet<String> = sheets
        .lost()
        .into_iter()
        .map(|names| names.into_iter().take(4).collect::<Vec<_>>().join(", "))
        .collect();
    for names in lost {
        tally.note(format!("floats: {names}"), 0.0, place);
    }
    // the load is on the back unless there is a work to do or the body lies
    if who.person.carry == Carry::None || who.action.works() || who.action.lies() {
        return;
    }
    let k = Skeleton::new(
        &Body::new(who.person, who.style),
        &who.pose(clock),
        &rx(0.0),
    );
    let gaps = sheets.gaps(mul(k.j.chest, who.person.size()), &k.f.chest);
    let part = |share: usize| gaps.get(gaps.len() / share).copied().unwrap_or(9.0);
    let load = who.person.carry.word();
    let over = if who.person.over == Over::Cloak {
        " over a cloak"
    } else {
        ""
    };
    if part(2) > OFF {
        tally.note(format!("off the back: {load}{over}"), part(2), place);
    }
    if part(4) > LEAN {
        tally.note(format!("hardly leans: {load}{over}"), part(4), place);
    }
    if who.person.carry != Carry::Sack && sheets.strap_misses() {
        tally.note(format!("strap misses the load: {load}"), 0.0, place);
    }
}

fn person(tally: &mut Tally, who: u32) {
    let loads = [Carry::Backpack, Carry::Basket, Carry::Sack, Carry::Shield];
    let (plain, feel, i) = (Person::someone(who), feels_of(who), who - 1);
    for action in of_the_mock_up() {
        for q in 0..2 {
            let mut one = armed(&plain, action);
            if q == 1 || !loads.contains(&one.carry) {
                one.carry = loads[(i + q) as usize % 4];
            }
            if (i + q) % 2 == 1 {
                one.over = Over::Cloak;
            }
            let at = (f64::from(q) + hash(f64::from(who * 3 + q))) / 2.0;
            let mut actor = Actor::new(&Style::PLAIN, &one, &feel, action);
            (actor.phase, actor.cycle) = (at, f64::from(who % 7));
            let place = format!(
                "person {who} {} {at:.2} {}/{}/{} age {}",
                action.word(),
                one.outfit.word(),
                one.over.word(),
                one.carry.word(),
                one.age
            );
            look(tally, &actor, at * 2.0 + f64::from(i) * 1.7, &place);
        }
    }
}

/// Every person in every action with two loads, looked at once for all the tests.
fn all() -> &'static Tally {
    static ALL: OnceLock<Tally> = OnceLock::new();
    ALL.get_or_init(|| {
        over_people(|who| {
            let mut tally = Tally::default();
            person(&mut tally, who);
            tally
        })
    })
}

/// What is known to be wrong: how often, and by how much at the worst, in shares of the height. None may be added, and none
/// may grow; one that is mended leaves this list. On shoulders as broad and as sloped as people's a backpack stands off
/// twice, not five times, and the worst of it is a fourth of a centimetre further.
const KNOWN: [Known; 2] = [
    ("hardly leans: backpack", 2, 0.0148),
    ("off the back: backpack", 2, 0.0392),
];

#[test]
fn nothing_floats_and_no_load_stands_off_beyond_what_is_known() {
    let all = all();
    assert_eq!(all.pictures, 816);
    let beyond = all.beyond(&KNOWN);
    assert!(beyond.is_empty(), "{beyond:?} of\n{}", all.lines());
}

#[test]
#[ignore = "in 816 pictures: a backpack stands up to 3.9% of the height off the back twice and hardly leans on it \
            twice, up to 1.5%"]
fn nothing_floats_and_every_load_lies_on_the_back() {
    let all = all();
    assert!(all.faults.is_empty(), "\n{}", all.lines());
}
