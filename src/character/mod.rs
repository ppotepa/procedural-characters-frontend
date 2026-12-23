//! Seeded people: identity, facial proportions, appearance and the sampled pose that both renderers consume.
mod anatomy;
mod cast;
mod color;
mod face;
mod pose;

pub use anatomy::Anatomy;
pub use cast::{actors, gallery};
pub use color::Color;
pub use face::{cheek_action, lid_bounds, lid_slope, mouth_landmarks, CheekAction, MouthLandmarks};
pub use pose::Pose;

use crate::animation::{hash_key, Stream};
use crate::performance::RestingExpression;

/// A named random stream: the same key always gives the same draws.
pub(crate) fn random_source(key: &str) -> Stream {
    Stream(hash_key(key))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    Slim,
    Athletic,
    Stocky,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stature {
    Short,
    Average,
    Tall,
}

/// The first four cuts have their own base art; the others are drawn by the hair module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    Crop,
    Buzz,
    Bob,
    Ponytail,
    Waves,
    Curls,
    SidePart,
    Pixie,
    Long,
    Bun,
}

impl Cut {
    pub fn name(self) -> &'static str {
        match self {
            Self::Crop => "crop",
            Self::Buzz => "buzz",
            Self::Bob => "bob",
            Self::Ponytail => "ponytail",
            Self::Waves => "waves",
            Self::Curls => "curls",
            Self::SidePart => "sidepart",
            Self::Pixie => "pixie",
            Self::Long => "long",
            Self::Bun => "bun",
        }
    }
    pub fn is_base(self) -> bool {
        matches!(self, Self::Crop | Self::Buzz | Self::Bob | Self::Ponytail)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beard {
    Full,
    Goatee,
    Stubble,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glasses {
    Round,
    Square,
    Oval,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hat {
    Beanie,
    Cap,
    Beret,
    Bucket,
    FlatCap,
    Fedora,
}

impl Hat {
    pub fn name(self) -> &'static str {
        match self {
            Self::Beanie => "beanie",
            Self::Cap => "cap",
            Self::Beret => "beret",
            Self::Bucket => "bucket",
            Self::FlatCap => "flatcap",
            Self::Fedora => "fedora",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Neckline {
    Crew,
    V,
    Scoop,
}

/// What is worn on the body: a plain shirt cut by its neckline, or a named outfit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outfit {
    Plain(Neckline),
    Hoodie,
    Blazer,
    Zip,
    Stripes,
    Scarf,
    Polo,
    Sweater,
    Denim,
}

impl Outfit {
    pub fn neckline(self) -> Neckline {
        match self {
            Self::Plain(line) => line,
            Self::Blazer | Self::Denim => Neckline::V,
            Self::Polo => Neckline::Scoop,
            _ => Neckline::Crew,
        }
    }
    /// The fabric pattern of the 3D material (see `materials::Outfit`).
    pub fn shading(self) -> u8 {
        match self {
            Self::Stripes => 1,
            Self::Zip => 2,
            Self::Sweater => 3,
            _ => 0,
        }
    }
}

/// Outline of the base head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    /// `head17`
    Narrow,
    /// `female1`
    Soft,
    /// `head7`
    Tapered,
    /// `head13`
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eyebrow {
    /// 0: `eyebrow1`, 1: `female10`, 2: `eyebrow7`, 3: `eyebrow20`.
    pub shape: u8,
    pub angle: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nose {
    /// The broad nose (`nose3`); otherwise `nose2`.
    pub wide: bool,
    pub size: f64,
    pub flip: bool,
}

/// The preset traits a person is mixed from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub fatness: f64,
    pub head: Head,
    pub eyebrow: Eyebrow,
    pub eye_size: f64,
    pub ear_size: f64,
    pub nose: Nose,
    pub freckles: bool,
}

/// Stable resting face traits derived from a persistent key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Identity {
    pub spacing: f64,
    pub eye_y: f64,
    pub eye_skew: f64,
    pub eye_width: f64,
    pub lid_skew: f64,
    pub nose_y: f64,
    pub nose_x: f64,
    pub nose_width: f64,
    pub mouth_y: f64,
    pub mouth_width: f64,
    pub jaw_width: f64,
    pub smile: f64,
    pub lids: f64,
    pub brow: f64,
    pub asym: f64,
    pub corner: f64,
    pub phase: f64,
}

impl Identity {
    pub fn new(key: &str) -> Result<Self, &'static str> {
        if key.trim().is_empty() {
            return Err("a person's key must not be empty");
        }
        let mut random = random_source(key);
        let mut centered = || random.next() + random.next() + random.next() - 1.5;
        let mut traits = [0.0; 16];
        for trait_draw in &mut traits {
            *trait_draw = centered();
        }
        let [spacing, eye_y, eye_skew, eye_width, lid_skew, nose_y, nose_x, nose_width, mouth_y, mouth_width, jaw_width, smile, lids, brow, asym, corner] =
            traits;
        Ok(Self {
            spacing: clamped(spacing, 9.0),
            eye_y: clamped(eye_y, 8.0),
            eye_skew: clamped(eye_skew, 3.0),
            eye_width: (0.99 + clamped(eye_width, 0.13)).clamp(0.86, 1.12),
            lid_skew: clamped(lid_skew, 8.0),
            nose_y: clamped(nose_y, 6.0),
            nose_x: clamped(nose_x, 3.0),
            nose_width: (1.005 + clamped(nose_width, 0.15)).clamp(0.85, 1.16),
            mouth_y: (mouth_y * 6.5 - 0.5).clamp(-7.0, 6.0),
            mouth_width: (1.005 + clamped(mouth_width, 0.18)).clamp(0.82, 1.19),
            jaw_width: (1.0 + clamped(jaw_width, 0.07)).clamp(0.93, 1.07),
            smile: clamped(smile, 22.0),
            lids: clamped(lids, 20.0) * 0.875 - 2.5,
            brow: clamped(brow, 16.0),
            asym: clamped(asym, 16.0),
            corner: clamped(corner, 20.0),
            phase: random.next(),
        })
    }

    /// What the motion sampler ([`crate::scene::SceneSampler`]) needs of this person.
    pub fn resting(&self) -> RestingExpression {
        RestingExpression {
            phase: self.phase,
            smile: self.smile,
            lids: self.lids,
            brow: self.brow,
            asym: self.asym,
            corner: self.corner,
        }
    }
}

fn clamped(centered: f64, range: f64) -> f64 {
    (centered * range).clamp(-range, range)
}

/// Everything about a person that does not change from frame to frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub actor_index: usize,
    pub gender: Gender,
    pub identity: Identity,
    pub anatomy: Anatomy,
    pub face: Face,
    pub build: Build,
    pub stature: Stature,
    pub cut: Cut,
    /// -1 or 1: the side the hair is parted on.
    pub part_side: f64,
    pub hair_phase: f64,
    pub beard: Option<Beard>,
    pub glasses: Option<Glasses>,
    pub hat: Option<Hat>,
    pub freckles: bool,
    pub outfit: Outfit,
    pub skin: Color,
    pub hair_color: Color,
    pub iris_color: Color,
    pub hat_color: Color,
    pub top: Color,
    pub accent: Color,
}

/// The choices a person is made from; `Person::new` derives the rest from the key.
#[derive(Clone, Debug)]
pub struct Traits {
    pub name: String,
    pub gender: Gender,
    pub face: Face,
    pub build: Build,
    pub stature: Stature,
    pub cut: Cut,
    pub beard: Option<Beard>,
    pub glasses: Option<Glasses>,
    pub hat: Option<Hat>,
    pub outfit: Option<Outfit>,
    pub skin: Color,
    pub hair_color: Color,
    pub iris_color: Color,
    pub hat_color: Option<Color>,
    pub top: Color,
    pub accent: Color,
}

impl Person {
    pub fn new(id: &str, actor_index: usize, traits: Traits) -> Result<Self, &'static str> {
        let identity = Identity::new(id)?;
        let anatomy = Anatomy::new(&identity, &traits.face, traits.gender);
        let mut hair = random_source(&format!("hair3d/{}", identity.phase));
        let hair_phase = hair.next() * std::f64::consts::TAU;
        let part_side = if hair.next() > 0.5 { 1.0 } else { -1.0 };
        let outfit = traits
            .outfit
            .unwrap_or(Outfit::Plain(match (traits.gender, traits.build) {
                (Gender::Male, _) => Neckline::Crew,
                (Gender::Female, Build::Slim) => Neckline::V,
                (Gender::Female, _) => Neckline::Scoop,
            }));
        Ok(Self {
            id: id.to_owned(),
            name: traits.name,
            actor_index,
            gender: traits.gender,
            identity,
            anatomy,
            face: traits.face,
            build: traits.build,
            stature: traits.stature,
            cut: traits.cut,
            part_side,
            hair_phase,
            beard: traits.beard,
            glasses: traits.glasses,
            hat: traits.hat,
            freckles: traits.face.freckles,
            outfit,
            skin: traits.skin,
            hair_color: traits.hair_color,
            iris_color: traits.iris_color,
            hat_color: traits.hat_color.unwrap_or(traits.top),
            top: traits.top,
            accent: traits.accent,
        })
    }

    /// The cut when it is one the hair module draws itself, not one with base art.
    pub fn custom_cut(&self) -> Option<Cut> {
        (!self.cut.is_base()).then_some(self.cut)
    }

    /// The base art under the hair: a custom cut is drawn over the crop.
    pub fn base_cut(&self) -> Cut {
        if self.cut.is_base() {
            self.cut
        } else {
            Cut::Crop
        }
    }

    /// Lens half-width and half-height, line width and line colour, in frontal face units.
    pub fn spectacle_fit(&self) -> Option<(f64, f64, f64, Color)> {
        let glasses = self.glasses?;
        let scale = self.anatomy.eye_half_width / 27.78;
        let (rx, ry, stroke, ink) = match glasses {
            Glasses::Square => (44.0, 28.0, 5.8, Color([0x27, 0x23, 0x29])),
            Glasses::Round => (42.0, 39.0, 4.0, Color([0x57, 0x40, 0x2d])),
            Glasses::Oval => (42.0, 31.0, 4.0, Color([0x49, 0x32, 0x3e])),
        };
        let widest = self.anatomy.eye_half_span - 7.0;
        Some((widest.min(rx * scale), ry * scale, stroke, ink))
    }
}
