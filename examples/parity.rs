//! Builds the figures that the mock-up in JavaScript wrote (`node fixtures.mjs OUT_DIR`) once more and says what
//! differs: `parity OUT_DIR [PART OF A CASE'S NAME]`. The files are described in that script.
//!
//! A line for each case, then the largest of each difference, then `parity: N cases, M differ`. The exit code is 1 if
//! any case is beyond the tolerance. The mock-up counts in 64 bits and keeps its corners in 32, so nothing is compared
//! bit by bit.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::scene::{Material, Scene};
use procedural_characters::figure::style::{Style, View};
use procedural_characters::figure::{build_figure, paint, Seen, Settings};
use std::collections::HashMap;
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;
use std::str::FromStr;

/// How far a corner may lie from its place, in heights of the body.
const PLACE: f64 = 1e-4;
/// How many points of a picture may differ by more than `SHADE` of 255.
const POINTS: usize = 16;
const SHADE: u8 = 2;

type Res<T> = Result<T, Box<dyn Error>>;

/// The `key=value` lines of a case; a key may come more than once.
struct Lines(HashMap<String, Vec<String>>);
impl Lines {
    fn read(path: &Path) -> Res<Self> {
        let mut all: HashMap<String, Vec<String>> = HashMap::new();
        for line in std::fs::read_to_string(path)?.lines() {
            let (key, value) = line.split_once('=').ok_or("a line without =")?;
            all.entry(key.into()).or_default().push(value.into());
        }
        Ok(Self(all))
    }
    fn all(&self, key: &str) -> &[String] {
        self.0.get(key).map_or(&[], Vec::as_slice)
    }
    fn one<T: FromStr>(&self, key: &str) -> Res<T> {
        let value = self.all(key).first();
        let value = value.and_then(|v| v.parse().ok());
        value.ok_or_else(|| format!("no good value for {key}").into())
    }
}

/// The numbers of a file, `N` bytes each.
fn numbers<const N: usize, T>(path: &Path, of: impl Fn([u8; N]) -> T) -> Res<Vec<T>> {
    let bytes = std::fs::read(path)?;
    let (chunks, []) = bytes.as_chunks::<N>() else {
        return Err("a file cut short".into());
    };
    Ok(chunks.iter().map(|c| of(*c)).collect())
}

/// What a material is, as the mock-up writes it: colour, kind, weight.
fn named(m: &Material) -> (Vec<f64>, String, f64) {
    let kind = format!("{:?}", m.stuff).to_lowercase();
    (m.color.to_vec(), kind, f64::from(m.weight))
}
fn named_there(line: &str) -> Res<(Vec<f64>, String, f64)> {
    let words: Vec<&str> = line.split(' ').collect();
    let [r, g, b, kind, weight] = words[..] else {
        return Err("a material needs five words".into());
    };
    // a drawing without a shine of its own is cloth here
    let kind = if kind == "flat" { "cloth" } else { kind };
    let color = [r, g, b].into_iter().map(str::parse);
    let color = color.collect::<Result<Vec<f64>, _>>()?;
    Ok((color, kind.into(), weight.parse()?))
}
fn same(a: &(Vec<f64>, String, f64), b: &(Vec<f64>, String, f64)) -> bool {
    let near = |x: f64, y: f64| (x - y).abs() < 1e-3;
    a.0.iter().zip(&b.0).all(|(x, y)| near(*x, *y)) && a.1 == b.1 && near(a.2, b.2)
}

/// The largest differences so far, each with the case where it is.
#[derive(Default)]
struct Worst(Vec<(&'static str, f64, String)>);
impl Worst {
    fn note(&mut self, what: &'static str, much: f64, case: &str) {
        match self.0.iter_mut().find(|w| w.0 == what) {
            Some(w) if much > w.1 => *w = (what, much, case.into()),
            Some(_) => {}
            None => self.0.push((what, much, case.into())),
        }
    }
}

/// How many triangles each part has, for a case whose counts differ.
fn by_part<'a>(parts: impl Iterator<Item = &'a str>) -> HashMap<&'a str, i64> {
    let mut count = HashMap::new();
    for part in parts {
        *count.entry(part).or_default() += 1;
    }
    count
}

fn mesh(base: &str, name: &str, case: &Lines, who: &Actor, worst: &mut Worst) -> Res<bool> {
    let file = |end: &str| format!("{base}.{end}");
    let mut scene = Scene::new(case.one("fine")?);
    let seen = Seen {
        yaw: case.one("yaw")?,
        pitch: case.one("pitch")?,
    };
    build_figure(&mut scene, who, case.one("clock")?, &seen);
    let corners = numbers(file("vertices.f32").as_ref(), f32::from_le_bytes)?;
    let of = numbers(file("triangles.u32").as_ref(), u32::from_le_bytes)?;
    let mats = numbers(file("material.u16").as_ref(), u16::from_le_bytes)?;
    let parts = numbers(file("part.u16").as_ref(), u16::from_le_bytes)?;
    let part_names = case.all("part");
    let materials: Vec<_> = case
        .all("material")
        .iter()
        .map(|m| named_there(m))
        .collect::<Res<_>>()?;
    let ours: Vec<_> = scene.materials.iter().map(named).collect();
    let counts = [scene.vertices.len(), scene.triangles.len()];
    let there = [case.one("vertices")?, case.one("triangles")?];
    if [corners.len() / 8, of.len() / 3] != there || [mats.len(), parts.len()] != [there[1]; 2] {
        return Err("the files do not hold what the counts say".into());
    }
    let part_there = |t: usize| part_names[usize::from(parts[t])].as_str();
    if counts != there {
        print!("{name}: counts differ, corners and triangles {counts:?}, there {there:?};");
        let here = by_part(
            scene
                .triangles
                .iter()
                .map(|t| scene.parts[usize::from(t.part)].as_str()),
        );
        let other = by_part((0..parts.len()).map(part_there));
        let mut keys: Vec<_> = here.keys().chain(other.keys()).collect();
        keys.sort_unstable();
        keys.dedup();
        for key in keys {
            let more = here.get(*key).unwrap_or(&0) - other.get(*key).unwrap_or(&0);
            if more != 0 {
                print!(" {key} {more:+}");
            }
        }
        println!();
        return Ok(false);
    }
    // place, slope, place on the sheet: how much, and at which corner
    let mut most = [(0.0_f64, 0_usize); 3];
    for (i, (v, w)) in scene
        .vertices
        .iter()
        .zip(corners.as_chunks::<8>().0)
        .enumerate()
    {
        let gap = |a: &[f32], b: &[f32]| {
            let gaps = a.iter().zip(b).map(|(a, b)| f64::from(a - b).abs());
            // what is not a number is as far off as can be
            gaps.fold(
                0.0,
                |m, g| if g.is_nan() { f64::INFINITY } else { g.max(m) },
            )
        };
        let gaps = [
            gap(&v.at, &w[..3]),
            gap(&v.slope, &w[3..6]),
            gap(&v.on, &w[6..]),
        ];
        for (m, g) in most.iter_mut().zip(gaps) {
            if g > m.0 {
                *m = (g, i);
            }
        }
    }
    let (mut shapes, mut looks, mut names) = (0, 0, 0);
    for (t, tri) in scene.triangles.iter().enumerate() {
        shapes += usize::from(tri.of != of[t * 3..t * 3 + 3]);
        looks += usize::from(!same(
            &ours[usize::from(tri.mat)],
            &materials[usize::from(mats[t])],
        ));
        names += usize::from(scene.parts[usize::from(tri.part)] != part_there(t));
    }
    let lists = [ours.len() == materials.len(), scene.parts == part_names];
    let part_at = |corner: usize| {
        let found = scene
            .triangles
            .iter()
            .find(|t| t.of.contains(&(corner as u32)));
        found.map_or("no part", |t| &scene.parts[usize::from(t.part)])
    };
    let [place, slope, on] = most;
    println!(
        "{name}: counts equal; at most: place {:.1e} ({}), slope {:.1e} ({}), on the sheet {:.1e}; triangles that \
         differ: corners {shapes}, material {looks}, part {names}{}{}",
        place.0,
        part_at(place.1),
        slope.0,
        part_at(slope.1),
        on.0,
        if lists[0] { "" } else { "; another number of materials" },
        if lists[1] { "" } else { "; another list of parts" },
    );
    worst.note("place of a corner", place.0, name);
    worst.note("slope at a corner", slope.0, name);
    worst.note("place on the sheet", on.0, name);
    worst.note("triangles of another material", looks as f64, name);
    worst.note("triangles of another part", names as f64, name);
    Ok(place.0 <= PLACE && shapes + looks + names == 0)
}

fn picture(
    base: &str,
    name: &str,
    case: &Lines,
    who: Actor,
    painter: &mut Painter,
    worst: &mut Worst,
) -> Res<bool> {
    let frame = Frame {
        width: case.one("width")?,
        height: case.one("height")?,
        under: case.one("under")?,
        tall: case.one("tall")?,
        close: None,
    };
    let seen = Seen {
        yaw: case.one("yaw")?,
        pitch: case.one("pitch")?,
    };
    let ours = paint(painter, &[who], case.one("clock")?, &seen, frame).ok_or("nobody to draw")?;
    let there = std::fs::read(format!("{base}.rgba"))?;
    if there.len() != ours.rgba.len() {
        return Err("a picture of another size".into());
    }
    let (mut any, mut far, mut most, mut full) = (0, 0, 0, 0);
    for (a, b) in ours
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(there.as_chunks::<4>().0)
    {
        let gap = a
            .iter()
            .zip(b)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap_or(0);
        any += usize::from(gap > 0);
        far += usize::from(gap > SHADE);
        most = most.max(gap);
        full += usize::from(b[3] > 0);
    }
    println!(
        "{name}: of {full} points {any} differ, {far} by more than {SHADE}, at most by {most}"
    );
    worst.note("points of a picture that differ", any as f64, name);
    worst.note("points beyond the shade allowed", far as f64, name);
    worst.note("shade of a point", f64::from(most), name);
    Ok(far <= POINTS)
}

fn compare(dir: &str, name: &str, painter: &mut Painter, worst: &mut Worst) -> Res<bool> {
    let base = format!("{dir}/{name}");
    let case = Lines::read(format!("{base}.txt").as_ref())?;
    let mut settings = Settings::default();
    let left = settings.read(&std::fs::read_to_string(format!("{base}.json"))?);
    match left {
        Some(left) if left.is_empty() => {}
        left => return Err(format!("the description was not understood: {left:?}").into()),
    }
    let style: Style = settings.styles.style(View::Figure);
    let action = Action::named(&case.one::<String>("action")?).ok_or("no such action")?;
    let mut who = Actor::new(&style, &settings.person, &settings.feel, action);
    (who.cycle, who.phase, who.talk) = (case.one("cycle")?, case.one("phase")?, case.one("talk")?);
    if case.all("width").is_empty() {
        mesh(&base, name, &case, &who, worst)
    } else {
        picture(&base, name, &case, who, painter, worst)
    }
}

fn run() -> Res<bool> {
    let mut args = std::env::args().skip(1);
    let dir = args
        .next()
        .ok_or("parity OUT_DIR [PART OF A CASE'S NAME]")?;
    let only = args.next().unwrap_or_default();
    println!(
        "tolerance: a corner {PLACE:e} of the body's height, the same triangles, materials and parts; a picture \
         {POINTS} points that differ by more than {SHADE} of 255; slope and place on the sheet are only told"
    );
    let (mut all, mut differ) = (0, Vec::new());
    let (mut painter, mut worst) = (Painter::default(), Worst::default());
    let list = std::fs::read_to_string(format!("{dir}/cases.txt"))?;
    for name in list.lines().filter(|name| name.contains(&only)) {
        all += 1;
        let good = compare(&dir, name, &mut painter, &mut worst);
        if !good.map_err(|e| format!("{name}: {e}"))? {
            differ.push(name);
        }
    }
    if all == 0 {
        return Err("no such case".into());
    }
    for (what, much, case) in &worst.0 {
        println!("largest, {what}: {much:.3e} in {case}");
    }
    for name in &differ {
        println!("beyond the tolerance: {name}");
    }
    println!("parity: {all} cases, {} differ", differ.len());
    Ok(differ.is_empty())
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("parity: {e}");
            ExitCode::from(2)
        }
    }
}
