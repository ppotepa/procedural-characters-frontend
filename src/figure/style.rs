//! How people are drawn: a style is a set of named numbers, plain data that a program can read, change and keep.
//!
//! A game has two styles set apart from each other, one for portraits and one for figures. Each follows a named
//! [`Profile`] by so much, and holds beside it only what differs. Both may follow the same profile.
use super::math::clamp;
use std::borrow::Cow;

/// A setting by its name: a number or one of a few words.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    Word(Cow<'static, str>),
}

/// What there is to know of a number of a style.
pub struct Number {
    pub group: &'static str,
    pub name: &'static str,
    pub label: &'static str,
    pub plain: f64,
    pub least: f64,
    pub most: f64,
    pub step: f64,
}

macro_rules! words {
    ($(#[$note:meta])* $kind:ident { $($(#[$n:meta])* $item:ident $word:literal,)* }) => {
        $(#[$note])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $kind { $($(#[$n])* $item,)* }
        impl $kind {
            pub const ALL: &'static [$kind] = &[$($kind::$item,)*];
            pub fn word(self) -> &'static str {
                match self { $($kind::$item => $word,)* }
            }
            pub fn named(word: &str) -> Option<Self> {
                match word { $($word => Some($kind::$item),)* _ => None }
            }
        }
    };
}
pub(super) use words;

words!(
    /// A flat picture has colour, grain and lines; a solid one has light and shadow as well.
    Kind {
        Flat "2d",
        Solid "3d",
    }
);
words!(
    /// Points with a few tones each, or averaged points.
    Draw {
        Pixels "pixels",
        Smooth "smooth",
    }
);
words!(
    /// Which edges are drawn. Seams and strands are not edges; they belong to the grain.
    Edges {
        None "none",
        /// One line round the whole figure.
        Outer "outer",
        /// A full dark line round every part, joints too.
        All "all",
        /// A strong line outside, a thin soft one round every part.
        Mixed "mixed",
        /// Strong outside and where one part stands well before another, soft between parts that touch, none where a
        /// limb grows out of the body.
        Smart "smart",
    }
);

macro_rules! style {
    ($($group:ident { $($field:ident $name:literal $label:literal $plain:literal $least:literal $most:literal $step:literal,)* })*) => {
        #[derive(Clone, Debug, PartialEq)]
        pub struct Style {
            pub kind: Kind,
            pub draw: Draw,
            pub edges: Edges,
            /// Into how many directions a figure turns; 0: freely.
            pub directions: u32,
            /// How many pictures a cycle of motion has; 0: as many as there are.
            pub frames: u32,
            $($(#[doc = $label] pub $field: f64,)*)*
        }
        impl Style {
            pub const PLAIN: Style = Style {
                kind: Kind::Solid, draw: Draw::Pixels, edges: Edges::Smart, directions: 8, frames: 8,
                $($($field: $plain,)*)*
            };
            pub const NUMBERS: &'static [Number] = &[$($(Number {
                group: stringify!($group), name: $name, label: $label, plain: $plain, least: $least, most: $most, step: $step,
            },)*)*];
            fn number(&mut self, name: &str) -> Option<&mut f64> {
                match name { $($($name => Some(&mut self.$field),)*)* _ => None }
            }
        }
    };
}
style! {
    picture {
        size "size" "Pixels tall" 96.0 24.0 192.0 1.0,
        pitch "pitch" "Camera above" 14.0 0.0 45.0 1.0,
        tones "tones" "Tones of one colour; 0: all" 11.0 0.0 20.0 1.0,
    }
    light {
        light_x "lightX" "Light from the side" 0.8 -1.5 1.5 0.05,
        light_y "lightY" "Light from above" 0.8 -0.5 1.5 0.05,
        contrast "contrast" "Contrast" 1.1 0.3 2.0 0.05,
        cast "cast" "Cast shadows" 0.8 0.0 1.5 0.05,
        corners "corners" "Dark corners" 0.9 0.0 1.5 0.05,
        shine "shine" "Shine" 1.0 0.0 2.0 0.05,
        rim "rim" "Light round the edge" 0.0 0.0 1.0 0.05,
    }
    colour {
        saturation "saturation" "Strength of colours" 1.0 0.0 2.0 0.05,
        shade "shade" "Colour in the shadows" 1.0 0.0 2.0 0.05,
        soft "soft" "Soft steps between tones" 0.0 0.0 1.0 0.05,
        levels "levels" "Colours in the palette; 0: all" 0.0 0.0 16.0 1.0,
        paper "paper" "Bare paper" 0.0 0.0 1.0 0.05,
    }
    strokes {
        dither "dither" "Chequered shade" 0.0 0.0 1.5 0.05,
        hatch "hatch" "Drawn lines in the shade" 0.0 0.0 1.5 0.05,
        hatch_gap "hatchGap" "Space between the lines" 1.0 0.5 2.5 0.05,
        hatch_hue "hatchHue" "Colour in the lines" 0.3 0.0 1.0 0.05,
        brush "brush" "Brush strokes" 0.0 0.0 1.5 0.05,
    }
    edges {
        outline "outline" "Outer width" 1.0 0.0 2.0 0.05,
        outer_dark "outerDark" "Outer darkness" 0.86 0.2 1.0 0.01,
        inner "inner" "Inner width" 1.0 0.0 1.0 0.05,
        inner_dark "innerDark" "Inner darkness" 0.3 0.0 0.6 0.01,
        step "step" "Depth for a strong line" 0.035 0.0 0.15 0.005,
        joint "joint" "Joints left open" 1.0 0.0 2.5 0.05,
        ink "ink" "Black in the line" 0.0 0.0 1.0 0.05,
    }
    detail {
        texture "texture" "Grain of cloth and skin" 1.0 0.0 2.0 0.05,
        strands "strands" "Locks of hair" 1.0 0.3 2.0 0.05,
        folds "folds" "Folds" 1.0 0.0 2.5 0.05,
        eye_size "eyeSize" "Eyes" 1.15 0.6 2.0 0.05,
    }
    body {
        heads "heads" "Heads tall" 5.5 3.5 8.0 0.1,
        hands "hands" "Hands" 1.0 0.6 1.8 0.05,
        feet "feet" "Feet" 1.0 0.6 1.8 0.05,
        limbs "limbs" "Limb thickness" 1.0 0.6 1.5 0.02,
        legs "legs" "Leg length" 1.0 0.88 1.1 0.01,
    }
    motion {
        speed "speed" "Speed" 1.0 0.0 2.0 0.05,
        stride "stride" "Stride" 1.0 0.3 1.5 0.05,
        swing "swing" "Arm swing" 1.0 0.0 2.0 0.05,
        bounce "bounce" "Bounce" 1.0 0.0 2.5 0.05,
        wind "wind" "Hair and cloth sway" 1.0 0.0 3.0 0.05,
        drag "drag" "Cloth comes after" 1.0 0.0 2.0 0.05,
        manner "manner" "Everyone has their own gait" 1.0 0.0 2.0 0.05,
        vary "vary" "No two steps alike" 1.0 0.0 2.0 0.05,
        flow "flow" "Movement runs through the body" 1.0 0.0 2.0 0.05,
        weight "weight" "Weight felt in landing and blows" 1.0 0.0 2.0 0.05,
        feeling "feeling" "Feelings seen in the body" 1.0 0.0 2.0 0.05,
        bonds "bonds" "Bonds seen between people" 1.0 0.0 2.0 0.05,
    }
}

impl Style {
    /// Reads one setting.
    pub fn get(&self, name: &str) -> Option<Value> {
        let word = |w: &'static str| Some(Value::Word(Cow::Borrowed(w)));
        match name {
            "kind" => word(self.kind.word()),
            "draw" => word(self.draw.word()),
            "edges" => word(self.edges.word()),
            "directions" => Some(Value::Number(self.directions.into())),
            "frames" => Some(Value::Number(self.frames.into())),
            _ => self.clone().number(name).map(|n| Value::Number(*n)),
        }
    }

    /// Changes one setting; false, and nothing changed, for an unknown name or a value out of its range.
    pub fn put(&mut self, name: &str, value: &Value) -> bool {
        match value {
            Value::Word(w) => match name {
                "kind" => Kind::named(w).map(|k| self.kind = k).is_some(),
                "draw" => Draw::named(w).map(|d| self.draw = d).is_some(),
                "edges" => Edges::named(w).map(|e| self.edges = e).is_some(),
                _ => false,
            },
            Value::Number(n) => {
                let whole = |of: &[u32]| of.iter().copied().find(|k| f64::from(*k) == *n);
                match name {
                    "directions" => whole(&[0, 4, 8, 16]).map(|k| self.directions = k).is_some(),
                    "frames" => whole(&[0, 4, 6, 8, 12]).map(|k| self.frames = k).is_some(),
                    _ => {
                        let known = Self::NUMBERS.iter().find(|k| k.name == name);
                        let fits = known.is_some_and(|k| (k.least..=k.most).contains(n));
                        fits && self.number(name).map(|to| *to = *n).is_some()
                    }
                }
            }
        }
    }
}

/// A named way to draw, shared by every view that follows it: what in it differs from [`Style::PLAIN`].
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub name: Cow<'static, str>,
    pub title: Cow<'static, str>,
    pub set: Vec<(Cow<'static, str>, Value)>,
}

impl Profile {
    /// The style of this profile: 0 is the plain style, 1 the profile as it is meant, more goes too far on purpose.
    /// Motion, the kind and how a figure turns are no part of a profile.
    pub fn style(&self, much: f64) -> Style {
        let mut to = Style::PLAIN;
        for (name, value) in &self.set {
            match value {
                Value::Word(_) if much < 0.5 || name == "kind" => {}
                Value::Word(_) => {
                    to.put(name, value);
                }
                Value::Number(n) => {
                    let Some(k) = Style::NUMBERS
                        .iter()
                        .find(|k| k.name == name && k.group != "motion")
                    else {
                        continue;
                    };
                    let near = ((k.plain + (n - k.plain) * much) / k.step).round() * k.step;
                    let near = (clamp(near, k.least, k.most) * 1e4).round() / 1e4;
                    to.put(name, &Value::Number(near));
                }
            }
        }
        to
    }
}

macro_rules! profiles {
    ($($name:literal $title:literal { $($key:literal: $value:tt,)* })*) => {
        /// The ready profiles.
        pub fn ready() -> Vec<Profile> {
            vec![$(Profile {
                name: Cow::Borrowed($name),
                title: Cow::Borrowed($title),
                set: vec![$((Cow::Borrowed($key), value!($value)),)*],
            },)*]
        }
    };
}
macro_rules! value {
    ((word $w:literal)) => {
        Value::Word(Cow::Borrowed($w))
    };
    ($n:literal) => {
        Value::Number($n)
    };
}
profiles! {
    "pixels" "Pixel art" {}
    "console" "Old console" {
        "size": 48.0, "tones": 4.0, "levels": 10.0, "dither": 0.8, "ink": 0.6, "innerDark": 0.45, "texture": 0.3,
        "saturation": 1.25, "heads": 4.6, "eyeSize": 1.5, "hands": 1.2, "feet": 1.2, "corners": 0.4, "strands": 0.7,
    }
    "puppet" "Small and round" {
        "size": 64.0, "tones": 5.0, "heads": 3.7, "eyeSize": 1.7, "saturation": 1.25, "texture": 0.35, "hands": 1.3,
        "feet": 1.3, "ink": 0.35, "folds": 0.7, "corners": 0.5, "cast": 0.5,
    }
    "cartoon" "Cartoon" {
        "draw": (word "smooth"), "edges": (word "mixed"), "tones": 3.0, "soft": 0.15, "texture": 0.1, "cast": 0.3,
        "corners": 0.2, "shine": 0.4, "outline": 1.7, "outerDark": 1.0, "ink": 0.85, "innerDark": 0.55,
        "saturation": 1.35, "shade": 0.8, "heads": 4.4, "eyeSize": 1.55, "hands": 1.2, "feet": 1.15, "folds": 0.7,
        "strands": 0.7,
    }
    "comic" "Comic" {
        "draw": (word "smooth"), "edges": (word "all"), "tones": 3.0, "soft": 0.0, "texture": 0.25, "contrast": 1.35,
        "cast": 0.7, "corners": 0.5, "shine": 0.8, "hatch": 0.9, "outline": 1.6, "outerDark": 1.0, "ink": 1.0,
        "saturation": 1.1, "heads": 6.0, "eyeSize": 1.15,
    }
    "wash" "Coloured ink" {
        "draw": (word "smooth"), "edges": (word "smart"), "tones": 3.0, "soft": 0.3, "texture": 0.4, "contrast": 0.5,
        "cast": 1.05, "corners": 0.7, "shine": 0.5, "saturation": 1.1, "shade": 0.3, "paper": 0.35, "hatch": 1.2,
        "outline": 1.2, "outerDark": 1.0, "ink": 1.0, "innerDark": 0.6, "heads": 6.2, "eyeSize": 1.05,
    }
    "ink" "Ink drawing" {
        "draw": (word "smooth"), "edges": (word "smart"), "tones": 3.0, "soft": 0.3, "texture": 0.4, "contrast": 1.2,
        "saturation": 0.1, "shade": 0.3, "paper": 0.75, "hatch": 1.3, "outline": 1.2, "outerDark": 1.0, "ink": 1.0,
        "innerDark": 0.6, "heads": 6.2, "eyeSize": 1.05,
    }
    "painting" "Painting" {
        "draw": (word "smooth"), "edges": (word "none"), "tones": 7.0, "soft": 0.7, "texture": 0.6, "contrast": 1.2,
        "brush": 1.0, "saturation": 1.1, "shade": 1.5, "heads": 6.2, "eyeSize": 1.0, "corners": 1.1,
    }
    "prerender" "Prerender in points" {
        "size": 144.0, "edges": (word "none"), "tones": 0.0, "texture": 1.1, "contrast": 1.2, "cast": 1.1,
        "corners": 1.3, "shine": 1.5, "rim": 0.45, "heads": 6.4, "eyeSize": 1.0,
    }
    "model" "Prerender, smooth" {
        "draw": (word "smooth"), "edges": (word "none"), "tones": 0.0, "texture": 1.1, "contrast": 1.2, "cast": 1.1,
        "corners": 1.3, "shine": 1.5, "rim": 0.45, "heads": 6.4, "eyeSize": 1.0,
    }
}

/// What one view is made of: the profile it follows, by how much, and what it has of its own beside that.
#[derive(Clone, Debug, PartialEq)]
pub struct Follow {
    pub profile: Cow<'static, str>,
    pub much: f64,
    pub own: Vec<(Cow<'static, str>, Value)>,
}

/// The two views of a person that a game shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum View {
    Portrait,
    Figure,
}

/// The styles of a game: shared profiles and the two views, which are set apart from each other.
#[derive(Clone, Debug, PartialEq)]
pub struct Styles {
    /// Profiles beside the ready ones.
    pub profiles: Vec<Profile>,
    pub portrait: Follow,
    pub figure: Follow,
}

impl Default for Styles {
    fn default() -> Self {
        let free = |name| (Cow::Borrowed(name), Value::Number(0.0));
        let follow = |profile, own| Follow {
            profile: Cow::Borrowed(profile),
            much: 1.0,
            own,
        };
        Self {
            profiles: Vec::new(),
            portrait: follow("wash", vec![free("directions"), free("frames")]),
            figure: follow("pixels", Vec::new()),
        }
    }
}

impl Styles {
    pub fn follow(&self, view: View) -> &Follow {
        match view {
            View::Portrait => &self.portrait,
            View::Figure => &self.figure,
        }
    }

    /// The whole style of a view. A profile that is not there counts as the plain style.
    pub fn style(&self, view: View) -> Style {
        let follow = self.follow(view);
        let ready = ready();
        let found = ready
            .iter()
            .chain(&self.profiles)
            .find(|p| p.name == follow.profile);
        let mut style = found.map_or(Style::PLAIN, |p| p.style(follow.much));
        for (name, value) in &follow.own {
            style.put(name, value);
        }
        style
    }
}
