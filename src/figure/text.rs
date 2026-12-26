//! Styles and people as text (JSON), the same that the studio page of the prototype writes and reads.
use super::json::{parse, print, Json};
use super::person::{
    Beard, Bearing, Bond, Brows, Carry, Cut, Ends, Eyes, Feelings, Front, Hairdo, Hat, Held,
    Moustache, Mouth, Nose, Outfit, Outline, Over, Person, Rgb, Run, Shave, Tie, Weave, Whiskers,
    Wound, WoundPart,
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
        "jawline" => set(&mut to.jawline, within(Person::JAW)),
        "cheeks" => set(&mut to.cheeks, within(Person::CHEEKS)),
        "chin" => set(&mut to.chin, within(Person::CHIN)),
        // a name sets every measure; measures given beside it are set over that
        "cut" => v.is_null() || set(&mut to.hair, word.and_then(Cut::named).map(Cut::hairdo)),
        "hat" => set(&mut to.hat, word.and_then(Hat::named)),
        "beard" => {
            v.is_null()
                || set(
                    &mut to.whiskers,
                    word.and_then(Beard::named).map(Beard::whiskers),
                )
        }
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
/// One measure of a hairdo; false when it is unknown or out of range.
fn read_hair(to: &mut Hairdo, name: &str, v: &Json) -> bool {
    let word = v.text();
    let within = |[least, most]: [f64; 2]| v.number(least, most);
    match name {
        "lineFront" => set(&mut to.line[0], within(Hairdo::LINE)),
        "lineSide" => set(&mut to.line[1], within(Hairdo::LINE)),
        "lineNape" => set(&mut to.line[2], within(Hairdo::LINE)),
        "temples" => set(&mut to.temples, within(Hairdo::TEMPLES)),
        "peak" => set(&mut to.peak, within(Hairdo::PEAK)),
        "gone" => set(&mut to.gone, within(Hairdo::GONE)),
        "skin" => set(&mut to.skin, within(Hairdo::SHARE)),
        "shave" => set(&mut to.shave, word.and_then(Shave::named)),
        "shaveTo" => set(&mut to.shave_to, within(Hairdo::SHAVE_TO)),
        "stubble" => set(&mut to.stubble, within(Hairdo::SHARE)),
        "fade" => set(&mut to.fade, within(Hairdo::FADE)),
        "top" => set(&mut to.top, within(Hairdo::LENGTH)),
        "sides" => set(&mut to.sides, within(Hairdo::LENGTH)),
        "back" => set(&mut to.back, within(Hairdo::LENGTH)),
        "run" => set(&mut to.run, word.and_then(Run::named)),
        "side" => set(&mut to.side, v.number(-1.0, 1.0).filter(|s| s.abs() == 1.0)),
        "lift" => set(&mut to.lift, within(Hairdo::LIFT)),
        "stand" => set(&mut to.stand, within(Hairdo::SHARE)),
        "fall" => set(&mut to.fall, within(Hairdo::SHARE)),
        "messy" => set(&mut to.messy, within(Hairdo::MESSY)),
        "wave" => set(&mut to.wave, within(Hairdo::WAVE)),
        "turns" => set(&mut to.turns, within(Hairdo::TURNS)),
        "curl" => set(&mut to.curl, within(Hairdo::SHARE)),
        "lock" => set(&mut to.lock, within(Hairdo::LOCK)),
        "ends" => set(&mut to.ends, word.and_then(Ends::named)),
        "hem" if v.is_null() => set(&mut to.hem, Some(None)),
        "hem" => set(&mut to.hem, within(Hairdo::HEM).map(Some)),
        "front" => set(&mut to.front, word.and_then(Front::named)),
        "brow" => set(&mut to.brow, within(Hairdo::BROW)),
        "tie" => set(&mut to.tie, word.and_then(Tie::named)),
        "tieAt" => set(&mut to.tie_at, within(Hairdo::TIE_AT)),
        "tail" => set(&mut to.tail, within(Hairdo::TAIL)),
        "thick" => set(&mut to.thick, within(Hairdo::THICK)),
        "sheen" => set(&mut to.sheen, within(Hairdo::SHEEN)),
        "tips" => set(&mut to.tips, within(Hairdo::TIPS)),
        "salt" => set(&mut to.salt, within(Hairdo::SHARE)),
        "ropes" => set(&mut to.ropes, within(Hairdo::SHARE)),
        "band" => set(&mut to.band, within(Hairdo::BAND)),
        "parting" => set(&mut to.parting, within(Hairdo::PARTING)),
        _ => false,
    }
}

/// One measure of the hair of a face; false when it is unknown or out of range.
fn read_whiskers(to: &mut Whiskers, name: &str, v: &Json) -> bool {
    let word = v.text();
    let within = |[least, most]: [f64; 2]| v.number(least, most);
    match name {
        "lip" => set(&mut to.lip, within(Whiskers::LIP)),
        "moustache" => set(&mut to.moustache, word.and_then(Moustache::named)),
        "wide" => set(&mut to.wide, within(Whiskers::WIDE)),
        "droop" => set(&mut to.droop, within(Whiskers::DROOP)),
        "patch" => set(&mut to.patch, within(Whiskers::LENGTH)),
        "chin" => set(&mut to.chin, within(Whiskers::LENGTH)),
        "jaw" => set(&mut to.jaw, within(Whiskers::LENGTH)),
        "cheeks" => set(&mut to.cheeks, within(Whiskers::LENGTH)),
        "burns" => set(&mut to.burns, within(Whiskers::LENGTH)),
        "neck" => set(&mut to.neck, within(Whiskers::LENGTH)),
        "high" => set(&mut to.high, within(Whiskers::HIGH)),
        "join" => set(&mut to.join, within(Whiskers::SHARE)),
        "grey" => set(&mut to.grey, within(Whiskers::GREY)),
        "flare" => set(&mut to.flare, within(Whiskers::SHARE)),
        "curl" => set(&mut to.curl, within(Whiskers::SHARE)),
        "outline" => set(&mut to.outline, word.and_then(Outline::named)),
        "shade" => set(&mut to.shade, within(Whiskers::SHARE)),
        "plaits" => set(
            &mut to.plaits,
            v.number(0.0, 2.0)
                .filter(|n| n.fract() == 0.0)
                .map(|n| n as u8),
        ),
        _ => false,
    }
}

/// One measure of the brows; false when it is unknown or out of range.
fn read_brows(to: &mut Brows, name: &str, v: &Json) -> bool {
    let within = |[least, most]: [f64; 2]| v.number(least, most);
    match name {
        "thick" => set(&mut to.thick, within(Brows::THICK)),
        "arch" => set(&mut to.arch, within(Brows::ARCH)),
        "slant" => set(&mut to.slant, within(Brows::SLANT)),
        "long" => set(&mut to.long, within(Brows::LONG)),
        "apart" => set(&mut to.apart, within(Brows::APART)),
        "bushy" => set(&mut to.bushy, within(Brows::BUSHY)),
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
        } else if matches!(name.as_str(), "hair" | "whiskers" | "brows") && v.is_map() {
            // measure by measure, so that the one that is unknown or out of range is named
            for (measure, v) in v.entries() {
                let done = match name.as_str() {
                    "hair" => read_hair(&mut to.hair, measure, v),
                    "brows" => read_brows(&mut to.brows, measure, v),
                    _ => read_whiskers(&mut to.whiskers, measure, v),
                };
                if !done {
                    left.push(format!("{at}.{name}.{measure}"));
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
fn hair_of(h: &Hairdo) -> Json {
    object([
        ("lineFront", Json::Number(h.line[0])),
        ("lineSide", Json::Number(h.line[1])),
        ("lineNape", Json::Number(h.line[2])),
        ("temples", Json::Number(h.temples)),
        ("peak", Json::Number(h.peak)),
        ("gone", Json::Number(h.gone)),
        ("skin", Json::Number(h.skin)),
        ("shave", word(h.shave.word())),
        ("shaveTo", Json::Number(h.shave_to)),
        ("stubble", Json::Number(h.stubble)),
        ("fade", Json::Number(h.fade)),
        ("top", Json::Number(h.top)),
        ("sides", Json::Number(h.sides)),
        ("back", Json::Number(h.back)),
        ("run", word(h.run.word())),
        ("side", Json::Number(h.side)),
        ("lift", Json::Number(h.lift)),
        ("stand", Json::Number(h.stand)),
        ("fall", Json::Number(h.fall)),
        ("messy", Json::Number(h.messy)),
        ("wave", Json::Number(h.wave)),
        ("turns", Json::Number(h.turns)),
        ("curl", Json::Number(h.curl)),
        ("lock", Json::Number(h.lock)),
        ("ends", word(h.ends.word())),
        ("hem", h.hem.map_or(Json::Null, Json::Number)),
        ("front", word(h.front.word())),
        ("brow", Json::Number(h.brow)),
        ("tie", word(h.tie.word())),
        ("tieAt", Json::Number(h.tie_at)),
        ("tail", Json::Number(h.tail)),
        ("thick", Json::Number(h.thick)),
        ("sheen", Json::Number(h.sheen)),
        ("tips", Json::Number(h.tips)),
        ("salt", Json::Number(h.salt)),
        ("ropes", Json::Number(h.ropes)),
        ("band", Json::Number(h.band)),
        ("parting", Json::Number(h.parting)),
    ])
}
fn whiskers_of(w: &Whiskers) -> Json {
    object([
        ("lip", Json::Number(w.lip)),
        ("moustache", word(w.moustache.word())),
        ("wide", Json::Number(w.wide)),
        ("droop", Json::Number(w.droop)),
        ("patch", Json::Number(w.patch)),
        ("chin", Json::Number(w.chin)),
        ("jaw", Json::Number(w.jaw)),
        ("cheeks", Json::Number(w.cheeks)),
        ("burns", Json::Number(w.burns)),
        ("neck", Json::Number(w.neck)),
        ("high", Json::Number(w.high)),
        ("join", Json::Number(w.join)),
        ("grey", Json::Number(w.grey)),
        ("flare", Json::Number(w.flare)),
        ("curl", Json::Number(w.curl)),
        ("outline", word(w.outline.word())),
        ("shade", Json::Number(w.shade)),
        ("plaits", Json::Number(f64::from(w.plaits))),
    ])
}
fn brows_of(b: &Brows) -> Json {
    object([
        ("thick", Json::Number(b.thick)),
        ("arch", Json::Number(b.arch)),
        ("slant", Json::Number(b.slant)),
        ("long", Json::Number(b.long)),
        ("apart", Json::Number(b.apart)),
        ("bushy", Json::Number(b.bushy)),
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
    // a cut with a name is written as its name alone, any other as its measures
    let (cut, hair) = match Cut::of(&p.hair) {
        Some(cut) => (word(cut.word()), Json::Map(Vec::new())),
        None => (Json::Null, hair_of(&p.hair)),
    };
    let (beard, whiskers) = match Beard::of(&p.whiskers) {
        Some(beard) => (word(beard.word()), Json::Map(Vec::new())),
        None => (Json::Null, whiskers_of(&p.whiskers)),
    };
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
        ("brows", brows_of(&p.brows)),
        ("jawline", Json::Number(p.jawline)),
        ("cheeks", Json::Number(p.cheeks)),
        ("chin", Json::Number(p.chin)),
        ("cut", cut),
        ("hair", hair),
        ("hat", word(p.hat.word())),
        ("beard", beard),
        ("whiskers", whiskers),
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
