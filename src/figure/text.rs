//! Styles and people as text (JSON), the same that the studio page of the prototype writes and reads.
use super::json::{parse, print, Json};
use super::person::{
    Beard, Bearing, Bond, Carry, Cut, Eyes, Feelings, Hat, Held, Mouth, Nose, Outfit, Over, Person,
    Rgb, Weave, Wound, WoundPart,
};
use super::style::{is_of_shape, ready, shapes, Follow, Profile, Style, Styles, Value, View};
use std::borrow::Cow;

/// All that the studio page keeps: the two styles and the people shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub styles: Styles,
    pub person: Person,
    pub feel: Feelings,
    /// The second one, if there is one.
    pub other: Option<(Person, Feelings)>,
    pub bond: Bond,
    pub back: Bond,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            styles: Styles::default(),
            person: Person::PLAIN,
            feel: Feelings::default(),
            other: None,
            bond: Bond::default(),
            back: Bond::default(),
        }
    }
}

// ---------------------------------------------------------------- reading
/// The names of what was unknown or out of range, and so left out.
type Left = Vec<String>;

fn settings_of(src: &Json, at: &str, left: &mut Left) -> Vec<(Cow<'static, str>, Value)> {
    let mut to = Vec::new();
    for (name, v) in src.entries() {
        let value = match v {
            Json::Number(n) => Some(Value::Number(*n)),
            Json::Text(t) => Some(Value::Word(Cow::Owned(t.clone()))),
            _ => None,
        };
        match value.filter(|value| Style::PLAIN.clone().put(name, value)) {
            Some(value) => to.push((Cow::Owned(name.clone()), value)),
            None => left.push(format!("{at}.{name}")),
        }
    }
    to
}
/// The two lists of profiles a view follows: ways to draw, and kinds of character.
#[derive(Clone, Copy, PartialEq)]
enum List {
    Drawing,
    Shape,
}
impl List {
    fn ready(self) -> Vec<Profile> {
        match self {
            List::Drawing => ready(),
            List::Shape => shapes(),
        }
    }
    fn name(self) -> &'static str {
        match self {
            List::Drawing => "profiles",
            List::Shape => "shapes",
        }
    }
    fn of(self, styles: &mut Styles) -> &mut Vec<Profile> {
        match self {
            List::Drawing => &mut styles.profiles,
            List::Shape => &mut styles.shapes,
        }
    }
    fn holds(self, styles: &Styles, name: &str) -> bool {
        let own = match self {
            List::Drawing => &styles.profiles,
            List::Shape => &styles.shapes,
        };
        self.ready().iter().chain(own).any(|p| p.name == name)
    }
}
fn read_profiles(styles: &mut Styles, list: List, from: &Json, left: &mut Left) {
    let Some(from) = from.get(list.name()).filter(|p| p.truthy()) else {
        return;
    };
    let ready = list.ready();
    let to = list.of(styles);
    to.clear();
    for (name, set) in from.entries() {
        let at = format!("{}.{name}", list.name());
        let taken = ready.iter().any(|p| p.name == *name);
        if name.is_empty() || taken || name.encode_utf16().count() > 24 {
            left.push(at);
            continue;
        }
        let mut set = settings_of(set, &at, left);
        set.retain(|(k, _)| {
            let fits = is_of_shape(k) == (list == List::Shape);
            if !fits {
                left.push(format!("{at}.{k}"));
            }
            fits
        });
        to.push(Profile {
            name: Cow::Owned(name.clone()),
            title: Cow::Owned(name.clone()),
            set,
        });
    }
}
fn read_view(styles: &mut Styles, view: View, from: &Json, left: &mut Left) {
    let name = match view {
        View::Portrait => "portrait",
        View::Figure => "figure",
    };
    let Some(from) = from.get(name).filter(|v| v.truthy()) else {
        return;
    };
    let usual = Styles::default().follow(view).clone();
    let mut follows = |key: &str, much: &str, list: List, usual: Cow<'static, str>| {
        let word = match from.get(key) {
            None => Some(usual),
            Some(v) => v.text().map(|t| Cow::Owned(t.to_owned())),
        };
        let much = from.get(much).map_or(Some(1.0), |m| m.number(0.0, 1.5));
        let found = word.filter(|w| list.holds(styles, w)).zip(much);
        if found.is_none() {
            left.push(format!("{name}.{key}"));
        }
        found
    };
    let Some((profile, much)) = follows("profile", "much", List::Drawing, usual.profile) else {
        return;
    };
    let Some((shape, shape_much)) = follows("shape", "shapeMuch", List::Shape, usual.shape) else {
        return;
    };
    let own = from.get("own").map_or_else(Vec::new, |own| {
        settings_of(own, &format!("{name}.own"), left)
    });
    let follow = Follow {
        profile,
        much,
        shape,
        shape_much,
        own,
    };
    match view {
        View::Portrait => styles.portrait = follow,
        View::Figure => styles.figure = follow,
    }
}

fn colour(v: &Json) -> Option<Rgb> {
    let hex = v.text()?.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let c = u32::from_str_radix(hex, 16).ok()?;
    Some([(c >> 16) as u8, (c >> 8) as u8, c as u8])
}
fn set<T>(to: &mut T, value: Option<T>) -> bool {
    value.map(|v| *to = v).is_some()
}
/// One entry of a person, the colours apart; false when it is unknown or out of range.
fn read_trait(to: &mut Person, name: &str, v: &Json) -> bool {
    let word = v.text();
    let within = |[least, most]: [f64; 2]| v.number(least, most);
    let flag = match v {
        Json::Bool(b) => Some(*b),
        _ => None,
    };
    match name {
        "build" => set(&mut to.build, within(Person::BUILD)),
        "shoulders" => set(&mut to.shoulders, within(Person::SHOULDERS)),
        "hips" => set(&mut to.hips, within(Person::HIPS)),
        "height" => set(&mut to.height, within(Person::HEIGHT)),
        "bust" => set(&mut to.bust, within(Person::BUST)),
        "waist" => set(&mut to.waist, within(Person::WAIST)),
        "neck" => set(&mut to.neck, within(Person::NECK)),
        "age" => set(&mut to.age, v.number(3.0, 85.0)),
        "grey" => match v {
            Json::Null => set(&mut to.grey, Some(None)),
            _ => set(&mut to.grey, v.number(0.0, 1.0).map(Some)),
        },
        "gait" => set(&mut to.gait, v.number(0.0, 999.0)),
        "bearing" => set(&mut to.bearing, word.and_then(Bearing::named)),
        "skill" => set(&mut to.skill, v.number(0.0, 100.0)),
        "brows" => set(&mut to.brows, within(Person::BROWS)),
        "jawline" => set(&mut to.jawline, within(Person::JAW)),
        "cheeks" => set(&mut to.cheeks, within(Person::CHEEKS)),
        "chin" => set(&mut to.chin, within(Person::CHIN)),
        "cut" => set(&mut to.hair, word.and_then(Cut::named).map(Cut::hairdo)),
        "hat" => set(&mut to.hat, word.and_then(Hat::named)),
        "beard" => set(
            &mut to.whiskers,
            word.and_then(Beard::named).map(Beard::whiskers),
        ),
        "outfit" => set(&mut to.outfit, word.and_then(Outfit::named)),
        "over" => set(&mut to.over, word.and_then(Over::named)),
        "weave" => set(&mut to.weave, word.and_then(Weave::named)),
        "eyes" => set(&mut to.eyes, word.and_then(Eyes::named)),
        "nose" => set(&mut to.nose, word.and_then(Nose::named)),
        "mouth" => set(&mut to.mouth, word.and_then(Mouth::named)),
        "carry" => set(&mut to.carry, word.and_then(Carry::named)),
        "held" => set(&mut to.held, word.and_then(Held::named)),
        "scar" => set(&mut to.scar, flag),
        "bandage" => set(&mut to.bandage, flag),
        "freckles" => set(&mut to.freckles, flag),
        "flush" => set(&mut to.flush, flag),
        _ => false,
    }
}
fn read_person(to: &mut Person, src: Option<&Json>, at: &str, left: &mut Left) {
    for (name, v) in src.map_or(&[][..], Json::entries) {
        if name == "colors" {
            for (part, c) in v.entries() {
                let done = colour(c).zip(to.colors.named(part)).map(|(c, to)| *to = c);
                if done.is_none() {
                    left.push(format!("{at}.colors.{part}"));
                }
            }
        } else if !read_trait(to, name, v) {
            left.push(format!("{at}.{name}"));
        }
    }
}

fn wound(v: &Json) -> Option<Wound> {
    Some(Wound {
        part: WoundPart::named(v.get("part")?.text()?)?,
        right: match v.get("right")? {
            Json::Bool(b) => *b,
            _ => return None,
        },
        depth: match v.get("depth")?.number(1.0, 3.0)? {
            d if d.fract() == 0.0 => d as u8,
            _ => return None,
        },
    })
}
const FEELINGS: [&str; 8] = [
    "anger", "fear", "sadness", "shame", "anxiety", "tired", "cold", "hungry",
];
fn feelings(of: &mut Feelings) -> [&mut f64; 8] {
    [
        &mut of.anger,
        &mut of.fear,
        &mut of.sadness,
        &mut of.shame,
        &mut of.anxiety,
        &mut of.tired,
        &mut of.cold,
        &mut of.hungry,
    ]
}
fn read_feel(to: &mut Feelings, src: Option<&Json>, at: &str, left: &mut Left) {
    for (name, v) in src.map_or(&[][..], Json::entries) {
        let done = if let ("wounds", Json::List(list)) = (name.as_str(), v) {
            let all: Option<Vec<Wound>> = list.iter().map(wound).collect();
            set(&mut to.wounds, all)
        } else {
            let slot = FEELINGS.iter().position(|f| f == name);
            match slot.zip(v.number(0.0, 100.0)) {
                Some((i, x)) => {
                    *feelings(to)[i] = x;
                    true
                }
                None => false,
            }
        };
        if !done {
            left.push(format!("{at}.{name}"));
        }
    }
}

/// Name, least and most of what one holds toward another.
const BONDS: [(&str, f64); 7] = [
    ("familiarity", 0.0),
    ("liking", -100.0),
    ("trust", -100.0),
    ("respect", -100.0),
    ("fear", 0.0),
    ("hostility", 0.0),
    ("resentment", 0.0),
];
fn bonds(of: &mut Bond) -> [&mut f64; 7] {
    [
        &mut of.familiarity,
        &mut of.liking,
        &mut of.trust,
        &mut of.respect,
        &mut of.fear,
        &mut of.hostility,
        &mut of.resentment,
    ]
}
fn read_bond(to: &mut Bond, src: Option<&Json>, at: &str, left: &mut Left) {
    for (name, v) in src.map_or(&[][..], Json::entries) {
        let slot = BONDS.iter().position(|b| b.0 == name);
        match slot.and_then(|i| Some((i, v.number(BONDS[i].1, 100.0)?))) {
            Some((i, x)) => *bonds(to)[i] = x,
            None => left.push(format!("{at}.{name}")),
        }
    }
}

impl Settings {
    /// Takes over what a text holds and names what it left out; none, and nothing changed, when the text is not a
    /// JSON object.
    pub fn read(&mut self, text: &str) -> Option<Vec<String>> {
        let from = parse(text).filter(|j| matches!(j, Json::Map(_)))?;
        let mut left = Vec::new();
        for list in [List::Drawing, List::Shape] {
            read_profiles(&mut self.styles, list, &from, &mut left);
        }
        for view in [View::Portrait, View::Figure] {
            read_view(&mut self.styles, view, &from, &mut left);
        }
        // a view whose profile is gone falls back to the plain one
        for view in [View::Portrait, View::Figure] {
            let follow = self.styles.follow(view);
            let drawn = List::Drawing.holds(&self.styles, &follow.profile);
            let built = List::Shape.holds(&self.styles, &follow.shape);
            let follow = match view {
                View::Portrait => &mut self.styles.portrait,
                View::Figure => &mut self.styles.figure,
            };
            if !drawn {
                follow.profile = Cow::Borrowed("pixels");
            }
            if !built {
                follow.shape = Cow::Borrowed("game");
            }
        }
        read_person(&mut self.person, from.get("person"), "person", &mut left);
        read_feel(&mut self.feel, from.get("feel"), "feel", &mut left);
        match from.get("other") {
            Some(Json::Null) => self.other = None,
            Some(other) if other.truthy() => {
                let (person, feel) = self
                    .other
                    .get_or_insert_with(|| (Person::PLAIN, Feelings::default()));
                read_person(person, other.get("person"), "other.person", &mut left);
                read_feel(feel, other.get("feel"), "other.feel", &mut left);
            }
            _ => {}
        }
        read_bond(&mut self.bond, from.get("bond"), "bond", &mut left);
        read_bond(&mut self.back, from.get("back"), "back", &mut left);
        Some(left)
    }

    /// The text of it all, two spaces a level.
    pub fn write(&self) -> String {
        let named = |of: &[Profile]| {
            let sets = of.iter().map(|p| (p.name.to_string(), map_of(&p.set)));
            Json::Map(sets.collect())
        };
        let other = self.other.as_ref().map_or(Json::Null, |(person, feel)| {
            object([("person", person_of(person)), ("feel", feel_of(feel))])
        });
        let all = object([
            ("profiles", named(&self.styles.profiles)),
            ("shapes", named(&self.styles.shapes)),
            ("portrait", follow_of(&self.styles.portrait)),
            ("figure", follow_of(&self.styles.figure)),
            ("person", person_of(&self.person)),
            ("feel", feel_of(&self.feel)),
            ("other", other),
            ("bond", bond_of(self.bond)),
            ("back", bond_of(self.back)),
        ]);
        let mut out = String::new();
        print(&all, 0, &mut out);
        out
    }
}

// ---------------------------------------------------------------- writing
fn object<const N: usize>(entries: [(&str, Json); N]) -> Json {
    Json::Map(entries.map(|(k, v)| (k.to_owned(), v)).into())
}
fn word(w: &str) -> Json {
    Json::Text(w.to_owned())
}
fn map_of(set: &[(Cow<'static, str>, Value)]) -> Json {
    let entries = set.iter().map(|(name, value)| {
        let value = match value {
            Value::Number(n) => Json::Number(*n),
            Value::Word(w) => word(w),
        };
        (name.to_string(), value)
    });
    Json::Map(entries.collect())
}
fn follow_of(f: &Follow) -> Json {
    object([
        ("profile", word(&f.profile)),
        ("much", Json::Number(f.much)),
        ("shape", word(&f.shape)),
        ("shapeMuch", Json::Number(f.shape_much)),
        ("own", map_of(&f.own)),
    ])
}
fn person_of(p: &Person) -> Json {
    let mut colors = p.colors;
    let colors = super::person::Colors::NAMES.iter().filter_map(|&name| {
        let [r, g, b] = *colors.named(name)?;
        Some((
            name.to_owned(),
            Json::Text(format!("#{r:02x}{g:02x}{b:02x}")),
        ))
    });
    object([
        ("build", Json::Number(p.build)),
        ("shoulders", Json::Number(p.shoulders)),
        ("hips", Json::Number(p.hips)),
        ("height", Json::Number(p.height)),
        ("bust", Json::Number(p.bust)),
        ("waist", Json::Number(p.waist)),
        ("neck", Json::Number(p.neck)),
        ("age", Json::Number(p.age)),
        ("grey", p.grey.map_or(Json::Null, Json::Number)),
        ("gait", Json::Number(p.gait)),
        ("bearing", word(p.bearing.word())),
        ("skill", Json::Number(p.skill)),
        ("brows", Json::Number(p.brows)),
        ("jawline", Json::Number(p.jawline)),
        ("cheeks", Json::Number(p.cheeks)),
        ("chin", Json::Number(p.chin)),
        (
            "cut",
            Cut::of(&p.hair).map_or(Json::Null, |cut| word(cut.word())),
        ),
        ("hat", word(p.hat.word())),
        (
            "beard",
            Beard::of(&p.whiskers).map_or(Json::Null, |beard| word(beard.word())),
        ),
        ("outfit", word(p.outfit.word())),
        ("over", word(p.over.word())),
        ("weave", word(p.weave.word())),
        ("eyes", word(p.eyes.word())),
        ("nose", word(p.nose.word())),
        ("mouth", word(p.mouth.word())),
        ("scar", Json::Bool(p.scar)),
        ("bandage", Json::Bool(p.bandage)),
        ("freckles", Json::Bool(p.freckles)),
        ("flush", Json::Bool(p.flush)),
        ("carry", word(p.carry.word())),
        ("held", word(p.held.word())),
        ("colors", Json::Map(colors.collect())),
    ])
}
fn feel_of(f: &Feelings) -> Json {
    let mut all = f.clone();
    let mut entries: Vec<(String, Json)> = FEELINGS
        .iter()
        .zip(feelings(&mut all))
        .map(|(name, x)| ((*name).to_owned(), Json::Number(*x)))
        .collect();
    let wounds = f.wounds.iter().map(|w| {
        object([
            ("part", word(w.part.word())),
            ("right", Json::Bool(w.right)),
            ("depth", Json::Number(w.depth.into())),
        ])
    });
    entries.push(("wounds".to_owned(), Json::List(wounds.collect())));
    Json::Map(entries)
}
fn bond_of(mut b: Bond) -> Json {
    let entries = BONDS.iter().zip(bonds(&mut b));
    Json::Map(
        entries
            .map(|((name, _), x)| ((*name).to_owned(), Json::Number(*x)))
            .collect(),
    )
}
