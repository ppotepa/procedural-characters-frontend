//! How people are drawn: a style is a set of named numbers, plain data that a program can read, change and keep.
//!
//! A game has two styles set apart from each other, one for portraits and one for figures. Each follows two named
//! [`Profile`]s, each by so much: one for how it is drawn ([`ready`]) and one for how people are built ([`shapes`]). It
//! holds beside them only what differs. Both views may follow the same.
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

words!(
    /// Eyes with a white and an iris, or two dots.
    EyeKind {
        Drawn "drawn",
        Dots "dots",
    }
);

macro_rules! style {
    ($($group:ident { $($field:ident $name:literal $label:literal $plain:literal $least:literal $most:literal $step:literal,)* })*) => {
        #[derive(Clone, Debug, PartialEq)]
        pub struct Style {
            pub kind: Kind,
            pub draw: Draw,
            pub edges: Edges,
            pub eye_kind: EyeKind,
            /// Into how many directions a figure turns; 0: freely.
            pub directions: u32,
            /// How many pictures a cycle of motion has; 0: as many as there are.
            pub frames: u32,
            $($(#[doc = $label] pub $field: f64,)*)*
        }
        impl Style {
            pub const PLAIN: Style = Style {
                kind: Kind::Solid, draw: Draw::Pixels, edges: Edges::Smart, eye_kind: EyeKind::Drawn,
                directions: 8, frames: 8,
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
    }
    body {
        heads "heads" "Heads tall" 5.5 2.8 8.0 0.1,
        legs "legs" "Leg length" 1.0 0.88 1.1 0.01,
        girth "girth" "Stoutness" 1.0 0.8 1.25 0.01,
        broad "broad" "Shoulders" 1.0 0.88 1.18 0.01,
        bones "bones" "Build in the shoulder joints" 0.06 0.0 0.5 0.01,
        slope "slope" "Slope of the shoulders" 25.0 0.0 35.0 1.0,
        throat "throat" "Neck thickness" 1.2 0.8 1.5 0.05,
        stoop "stoop" "Neck leans forward" 11.0 0.0 20.0 1.0,
        neckline "neckline" "Neckline lower in front" 0.02 0.0 0.08 0.005,
        hip_wide "hipWide" "Hips" 1.0 0.88 1.2 0.01,
        limbs "limbs" "Limb thickness" 1.0 0.6 1.5 0.02,
        arm_out "armOut" "Men's arms lean out at rest" 8.0 0.0 30.0 1.0,
        arm_out_woman "armOutWoman" "Women's arms lean out at rest" 6.0 0.0 30.0 1.0,
        arm_bend "armBend" "Forearm forward at rest" 10.0 0.0 30.0 1.0,
        sleeve_ease "sleeveEase" "Room in a sleeve" 0.15 0.0 0.6 0.01,
        neck "neck" "Neck length" 1.0 0.5 1.6 0.05,
        hands "hands" "Hands" 1.0 0.6 1.8 0.05,
        feet "feet" "Feet" 1.0 0.6 1.8 0.05,
        differ "differ" "How much people differ" 1.0 0.0 2.5 0.05,
    }
    face {
        round "round" "Pointed or round" 0.0 -1.0 1.0 0.05,
        eye_size "eyeSize" "Eyes" 1.15 0.6 2.0 0.05,
        eye_tall "eyeTall" "Eye height" 1.0 0.6 1.6 0.05,
        iris "iris" "Iris" 1.0 0.6 2.4 0.05,
        eye_low "eyeLow" "Eyes set low" 0.0 0.0 0.08 0.005,
        brow_size "browSize" "Eyebrows" 1.0 0.4 1.8 0.05,
        nose_size "noseSize" "Nose" 1.0 0.2 1.8 0.05,
        mouth_size "mouthSize" "Mouth" 1.0 0.5 1.6 0.05,
        eye_norm "eyeNorm" "Eyes by a person's measures" 1.0 0.0 1.0 0.05,
        iris_norm "irisNorm" "Iris by a person's measures" 1.0 0.0 1.0 0.05,
        mouth_norm "mouthNorm" "Mouth by a person's measures" 1.0 0.0 1.0 0.05,
        teeth "teeth" "Teeth in an open mouth" 1.0 0.0 1.5 0.05,
        jaw "jaw" "Jaw" 1.0 0.82 1.18 0.01,
        relief "relief" "Bones of the face" 1.0 0.0 1.8 0.05,
        lines "lines" "Lines of age" 1.0 0.0 1.6 0.05,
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
            "eyeKind" => word(self.eye_kind.word()),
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
                "eyeKind" => EyeKind::named(w).map(|e| self.eye_kind = e).is_some(),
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

    /// A measure of a person as this style shows it. People are 1 on the average; `more` is what the style adds for
    /// everybody.
    pub fn shown(&self, own: f64, more: f64, [least, most]: [f64; 2]) -> f64 {
        clamp(
            (own + (own - 1.0) * (self.differ - 1.0)) * more,
            least,
            most,
        )
    }
}

/// Whether a setting says how people are built, and not how they are drawn.
pub fn is_of_shape(name: &str) -> bool {
    let of = |k: &Number| k.name == name && matches!(k.group, "body" | "face");
    name == "eyeKind" || Style::NUMBERS.iter().any(of)
}

/// A named way to draw or a kind of character, shared by every view that follows it: what in it differs from
/// [`Style::PLAIN`].
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub name: Cow<'static, str>,
    pub title: Cow<'static, str>,
    pub set: Vec<(Cow<'static, str>, Value)>,
}

impl Profile {
    /// The plain style with this profile.
    pub fn style(&self, much: f64) -> Style {
        let mut to = Style::PLAIN;
        self.lay(&mut to, much);
        to
    }

    /// Lays this profile on a style: 0 is the plain one, 1 the profile as it is meant, more goes too far on purpose.
    /// Motion, the kind and how a figure turns are no part of a profile.
    pub fn lay(&self, to: &mut Style, much: f64) {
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
    }
}

macro_rules! profiles {
    ($(#[$note:meta])* $list:ident: $($name:literal $title:literal { $($key:literal: $value:tt,)* })*) => {
        $(#[$note])*
        pub fn $list() -> Vec<Profile> {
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
    ((- $n:literal)) => {
        Value::Number(-$n)
    };
    ($n:literal) => {
        Value::Number($n)
    };
}
profiles! {
    /// The ready ways to draw.
    ready:
    "pixels" "Pixel art" {}
    "console" "Old console" {
        "size": 48.0, "tones": 4.0, "levels": 10.0, "dither": 0.8, "ink": 0.6, "innerDark": 0.45,
        "texture": 0.3, "saturation": 1.25, "corners": 0.4, "strands": 0.7,
    }
    "puppet" "Bright toy" {
        "size": 64.0, "tones": 5.0, "saturation": 1.25, "texture": 0.35, "ink": 0.35, "folds": 0.7,
        "corners": 0.5, "cast": 0.5,
    }
    "cartoon" "Cartoon" {
        "draw": (word "smooth"), "edges": (word "mixed"), "tones": 3.0, "soft": 0.15, "texture": 0.1,
        "cast": 0.3, "corners": 0.2, "shine": 0.4, "outline": 1.7, "outerDark": 1.0, "ink": 0.85,
        "innerDark": 0.55, "saturation": 1.35, "shade": 0.8, "folds": 0.7, "strands": 0.7,
    }
    "comic" "Comic" {
        "draw": (word "smooth"), "edges": (word "all"), "tones": 3.0, "soft": 0.0, "texture": 0.25,
        "contrast": 1.35, "cast": 0.7, "corners": 0.5, "shine": 0.8, "hatch": 0.9, "outline": 1.6,
        "outerDark": 1.0, "ink": 1.0, "saturation": 1.1,
    }
    "wash" "Coloured ink" {
        "draw": (word "smooth"), "edges": (word "smart"), "tones": 3.0, "soft": 0.3, "texture": 0.4,
        "contrast": 0.5, "cast": 1.05, "corners": 0.7, "shine": 0.5, "saturation": 1.1, "shade": 0.3,
        "paper": 0.35, "hatch": 1.2, "outline": 1.2, "outerDark": 1.0, "ink": 1.0, "innerDark": 0.6,
    }
    "ink" "Ink drawing" {
        "draw": (word "smooth"), "edges": (word "smart"), "tones": 3.0, "soft": 0.3, "texture": 0.4,
        "contrast": 1.2, "saturation": 0.1, "shade": 0.3, "paper": 0.75, "hatch": 1.3, "outline": 1.2,
        "outerDark": 1.0, "ink": 1.0, "innerDark": 0.6,
    }
    "painting" "Painting" {
        "draw": (word "smooth"), "edges": (word "none"), "tones": 7.0, "soft": 0.7, "texture": 0.6,
        "contrast": 1.2, "brush": 1.0, "saturation": 1.1, "shade": 1.5, "corners": 1.1,
    }
    "prerender" "Prerender in points" {
        "size": 144.0, "edges": (word "none"), "tones": 0.0, "texture": 1.1, "contrast": 1.2, "cast": 1.1,
        "corners": 1.3, "shine": 1.5, "rim": 0.45,
    }
    "model" "Prerender, smooth" {
        "draw": (word "smooth"), "edges": (word "none"), "tones": 0.0, "texture": 1.1, "contrast": 1.2,
        "cast": 1.1, "corners": 1.3, "shine": 1.5, "rim": 0.45,
    }
}
profiles! {
    /// The ready kinds of character: how people are built and what faces they have, whatever the way they are drawn.
    shapes:
    "game" "Game figure" {}
    "real" "Realistic" {
        "heads": 7.5, "eyeSize": 1.0, "relief": 1.1,
    }
    "hero" "Hero" {
        "heads": 7.9, "legs": 1.04, "broad": 1.14, "hipWide": 0.95, "limbs": 1.18, "hands": 1.1,
        "feet": 1.05, "neck": 1.1, "jaw": 1.1, "relief": 1.35, "eyeSize": 0.9, "browSize": 1.25,
        "noseSize": 1.05,
    }
    "slender" "Storybook" {
        "heads": 7.7, "legs": 1.1, "girth": 0.84, "limbs": 0.76, "neck": 1.35, "hands": 1.1, "feet": 0.95,
        "jaw": 0.9, "relief": 0.8, "round": (-0.45), "eyeSize": 1.1, "eyeTall": 0.95, "iris": 1.1,
        "noseSize": 1.15, "mouthSize": 0.85, "lines": 0.7,
    }
    "bigEyes" "Big eyes" {
        "heads": 6.2, "legs": 1.08, "girth": 0.9, "limbs": 0.84, "hands": 0.9, "feet": 0.9, "neck": 1.15,
        "jaw": 0.92, "relief": 0.3, "round": (-0.45), "eyeLow": 0.03, "eyeSize": 1.5, "eyeTall": 1.5,
        "iris": 2.0, "noseSize": 0.35, "mouthSize": 0.65, "browSize": 0.7, "lines": 0.25,
    }
    "cartoon" "Cartoon" {
        "heads": 4.0, "legs": 0.95, "limbs": 0.86, "hands": 1.35, "feet": 1.35, "differ": 1.5, "relief": 0.4,
        "round": 0.45, "eyeLow": 0.015, "eyeSize": 1.45, "eyeTall": 1.5, "iris": 1.7, "noseSize": 1.25,
        "mouthSize": 1.2, "browSize": 1.2, "lines": 0.5,
    }
    "simple" "Simple" {
        "heads": 3.7, "legs": 0.92, "limbs": 0.96, "hands": 1.0, "feet": 1.1, "differ": 0.7, "relief": 0.1,
        "round": 0.7, "eyeLow": 0.03, "eyeKind": (word "dots"), "eyeSize": 1.2, "noseSize": 0.6,
        "mouthSize": 0.8, "browSize": 0.8, "lines": 0.0,
    }
    "small" "Small and round" {
        "heads": 3.0, "legs": 0.89, "limbs": 1.0, "hands": 1.2, "feet": 1.3, "neck": 0.6, "relief": 0.25,
        "round": 0.8, "eyeLow": 0.045, "eyeSize": 1.4, "eyeTall": 1.5, "iris": 1.95, "noseSize": 0.55,
        "mouthSize": 0.8, "lines": 0.2,
    }
    "stout" "Stocky" {
        "heads": 4.8, "legs": 0.89, "girth": 1.2, "broad": 1.08, "limbs": 1.2, "hands": 1.35, "feet": 1.3,
        "neck": 0.55, "jaw": 1.12, "relief": 1.2, "round": 0.4, "eyeSize": 1.05, "noseSize": 1.4,
        "browSize": 1.4, "mouthSize": 1.1,
    }
    "caricature" "Caricature" {
        "heads": 4.1, "legs": 0.97, "limbs": 0.84, "hands": 1.3, "feet": 1.25, "neck": 1.2, "differ": 2.4,
        "relief": 1.6, "eyeSize": 1.2, "noseSize": 1.75, "mouthSize": 1.35, "browSize": 1.35, "lines": 1.5,
    }
}

/// What one view is made of: the way to draw and the kind of character it follows, each by how much, and what it has of
/// its own beside them.
#[derive(Clone, Debug, PartialEq)]
pub struct Follow {
    pub profile: Cow<'static, str>,
    pub much: f64,
    pub shape: Cow<'static, str>,
    pub shape_much: f64,
    pub own: Vec<(Cow<'static, str>, Value)>,
}

/// The two views of a person that a game shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum View {
    Portrait,
    Figure,
}

/// The styles of a game: shared profiles, shared kinds of character and the two views, which are set apart from each other.
#[derive(Clone, Debug, PartialEq)]
pub struct Styles {
    /// Profiles beside the ready ones.
    pub profiles: Vec<Profile>,
    /// Kinds of character beside the ready ones.
    pub shapes: Vec<Profile>,
    pub portrait: Follow,
    pub figure: Follow,
}

impl Default for Styles {
    fn default() -> Self {
        let free = |name| (Cow::Borrowed(name), Value::Number(0.0));
        let follow = |profile, shape, own| Follow {
            profile: Cow::Borrowed(profile),
            much: 1.0,
            shape: Cow::Borrowed(shape),
            shape_much: 1.0,
            own,
        };
        Self {
            profiles: Vec::new(),
            shapes: Vec::new(),
            portrait: follow("wash", "real", vec![free("directions"), free("frames")]),
            figure: follow("pixels", "game", Vec::new()),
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
        let mut style = Style::PLAIN;
        let mut lay = |ready: Vec<Profile>, own: &[Profile], name: &str, much| {
            if let Some(p) = ready.iter().chain(own).find(|p| p.name == name) {
                p.lay(&mut style, much);
            }
        };
        lay(ready(), &self.profiles, &follow.profile, follow.much);
        lay(shapes(), &self.shapes, &follow.shape, follow.shape_much);
        for (name, value) in &follow.own {
            style.put(name, value);
        }
        style
    }
}
