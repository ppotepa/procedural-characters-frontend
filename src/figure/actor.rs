//! A person in a moment: who they are, what they do and where in it they are.
//!
//! Nothing is remembered and nothing is drawn by lot anew: the same moment always gives the same pose.
use super::math::{add, app, clamp, ease, hash, mix, mul, ry, step, sub, unapp, V3};
use super::person::{Bond, Feelings, Person};
use super::sit::Seat;
use super::style::{words, Style};

words!(
    /// What a body can do.
    Action {
        Idle "idle",
        Walk "walk",
        Run "run",
        Strike "strike",
        Hammer "hammer",
        Dig "dig",
        Chop "chop",
        Saw "saw",
        Tend "tend",
        Sew "sew",
        Haul "haul",
        Serve "serve",
        Listen "listen",
        Defend "defend",
        Hit "hit",
        Stunned "stunned",
        Sleep "sleep",
        Death "death",
    }
);

/// Shares of full speed: `from` until the time `at` (in cycles), then over `over` cycles to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    pub from: f64,
    pub to: f64,
    pub at: f64,
    pub over: f64,
}

/// The one a person stands with (who carries no partner here, see [`Actor::other`]), what this person holds toward
/// them and what they hold back.
#[derive(Clone, Debug)]
pub struct Partner<'a> {
    pub other: Box<Actor<'a>>,
    pub bond: Bond,
    pub back: Bond,
    /// They do not touch: for a look at how the other one stands before any touch.
    pub quiet: bool,
    /// The other one is whoever looks at the picture through their own eyes: this person stands turned to them and
    /// looks at them as one does at whom one talks with.
    pub met: bool,
}

#[derive(Clone, Debug)]
pub struct Actor<'a> {
    pub style: &'a Style,
    pub person: &'a Person,
    pub feel: &'a Feelings,
    pub action: Action,
    /// Whole cycles of the action gone by, and how far the present one has come (0 to 1).
    pub cycle: f64,
    pub phase: f64,
    pub talk: bool,
    /// Missing: full speed.
    pub pace: Option<Pace>,
    /// How sharply the way bends, to the left above 0.
    pub veer: f64,
    /// In a scene of several: the place in heights of a grown person, across and to the front; and the way they face, in radians.
    pub at: Option<[f64; 2]>,
    pub turn: f64,
    pub partner: Option<Partner<'a>>,
    /// What this person did before, still going on, while they pass from it to `action`.
    pub from: Option<Passing<'a>>,
    /// The place of the work is drawn: the anvil, the stump, the table. Without it a scene brings its own.
    pub place: bool,
    /// What they sit on. It does not count for one who walks or lies.
    pub seat: Option<Seat>,
    /// The top of the counter they serve behind, over the floor, in heights of a grown person. The counter itself is not drawn.
    pub counter: Option<f64>,
}

/// A change from one action to another: the same person at the old one, and how far the change has come, 0 to 1 in even
/// time ([`super::pass_time`] says how long it takes).
#[derive(Clone, Debug)]
pub struct Passing<'a> {
    pub was: Box<Actor<'a>>,
    pub share: f64,
}

impl<'a> Actor<'a> {
    pub fn new(style: &'a Style, person: &'a Person, feel: &'a Feelings, action: Action) -> Self {
        Self {
            style,
            person,
            feel,
            action,
            cycle: 0.0,
            phase: 0.0,
            talk: false,
            pace: None,
            veer: 0.0,
            at: None,
            turn: 0.0,
            partner: None,
            from: None,
            place: true,
            seat: None,
            counter: None,
        }
    }

    /// A number from -1 to 1 that belongs to this person, a channel and a count.
    pub fn lot(&self, channel: f64, n: f64) -> f64 {
        hash(self.person.gait * 1.713 + channel * 37.7 + n * 7.31) * 2.0 - 1.0
    }
    /// What this person always does.
    pub fn habit(&self, channel: f64) -> f64 {
        self.style.manner * self.lot(channel, 0.0)
    }
    /// Wanders without a stop.
    pub fn drift(&self, channel: f64, x: f64) -> f64 {
        let i = x.floor();
        mix(
            self.lot(channel, i),
            self.lot(channel, i + 1.0),
            ease(x - i),
        )
    }
    /// Rests, then goes to another place in the last `share` of each count.
    pub fn stay(&self, channel: f64, x: f64, share: f64) -> f64 {
        let i = x.floor();
        mix(
            self.lot(channel, i),
            self.lot(channel, i + 1.0),
            step(1.0 - share, 1.0, x - i),
        )
    }
    /// How far age is felt in the movement.
    pub fn old(&self) -> f64 {
        self.style.manner * step(50.0, 82.0, self.person.age)
    }
    /// The time in cycles.
    pub fn time(&self) -> f64 {
        self.cycle + self.phase
    }
    /// The same person at another time in cycles.
    pub fn when(&self, time: f64) -> Self {
        let cycle = time.floor();
        Self {
            cycle,
            phase: time - cycle,
            ..self.clone()
        }
    }

    /// The other one, who stands with this person in turn.
    pub fn other(&self) -> Option<Actor<'a>> {
        let p = self.partner.as_ref()?;
        let me = Box::new(Self {
            partner: None,
            ..self.clone()
        });
        let back = Partner {
            other: me,
            bond: p.back,
            back: p.bond,
            quiet: false,
            met: false,
        };
        Some(Self {
            partner: Some(back),
            ..(*p.other).clone()
        })
    }

    /// From the figure's own space to the scene, and back.
    pub fn to_scene(&self, v: V3) -> V3 {
        let [x, z] = self.at.unwrap_or_default();
        add(mul(app(&ry(self.turn), v), self.person.size()), [x, 0.0, z])
    }
    pub fn from_scene(&self, v: V3) -> V3 {
        let [x, z] = self.at.unwrap_or_default();
        let v = unapp(&ry(self.turn), sub(v, [x, 0.0, z]));
        mul(v, 1.0 / self.person.size())
    }
}

/// The measures of a body, in its own heights.
///
/// The proportions are those of grown people (means of 6068 measured ones), apart from the head, which the style chooses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// Height of the head.
    pub h: f64,
    pub neck: f64,
    /// Height of the hips over the ground.
    pub hip_y: f64,
    /// The trunk, from the hips up.
    pub trunk: f64,
    pub k: f64,
    pub ankle: f64,
    /// The leg, from hip to ankle.
    pub leg: f64,
    pub thick: f64,
    pub w: f64,
    /// The width of the skeleton at the shoulders, before the person's own: build moves joints less than flesh.
    pub frame: f64,
    /// Its width at the shoulders and at the hips.
    pub broad: f64,
    pub wide: f64,
    /// How long the legs are beside the trunk, against the body the clothes were cut for.
    pub fall: f64,
    pub arm: f64,
    /// Length of the boot, the heel behind the ankle, the ball before it.
    pub sole: [f64; 3],
}
impl Body {
    pub fn new(person: &Person, style: &Style) -> Self {
        let [heads, legs] = person.growth();
        let bulk = style.shown(person.build, style.girth, Person::BUILD);
        // a child of a style of big heads is not all head
        let h = 1.0 / (style.heads * heads).max(style.heads.min(2.8));
        let neck = (1.0 - h) * 0.045 * style.neck;
        let up = 1.0 - h - neck;
        let hip_y = up * 0.615 * legs * style.legs;
        let k = up / 0.83;
        let ankle = 0.04 * k;
        let fat = clamp((7.5 - style.heads) / 3.5, 0.0, 1.0);
        let thick = (1.0 + 0.4 * fat) * (0.55 + 0.45 * bulk) * style.limbs;
        let boot = (0.122 * k + 0.012 * thick) * style.feet;
        let (w, trunk) = ((1.0 + 0.12 * fat) * bulk, up - hip_y);
        // a stout body is padded, not built on wider bones
        let joints = clamp(bulk, 1.0 - style.bones, 1.0 + style.bones);
        let frame = (1.0 + 0.12 * fat) * joints;
        Self {
            h,
            neck,
            hip_y,
            trunk,
            k,
            ankle,
            leg: hip_y - ankle,
            thick,
            w,
            frame,
            broad: frame * style.shown(person.shoulders, style.broad, Person::SHOULDERS),
            wide: w * style.shown(person.hips, style.hip_wide, Person::HIPS),
            fall: hip_y / trunk / 1.312,
            arm: 0.336 * k,
            sole: [boot, -0.28 * boot, 0.42 * boot],
        }
    }
    /// The shoulder joint from the middle of the chest, on the side `s`. A thick arm hangs from the same height of the
    /// shoulder.
    pub fn socket(&self, s: f64) -> V3 {
        let up = 0.39 * self.trunk - 0.03 * (self.thick - 1.0);
        [s * 0.114 * self.broad, up, 0.0]
    }
    /// How wide the ribs are beside what the build alone would make them: between the joints and the build.
    pub fn ribs(&self) -> f64 {
        0.5 + 0.5 * self.frame / self.w
    }
    /// The hip joint from the middle of the pelvis, on the side `s`.
    pub fn hip(&self, s: f64) -> V3 {
        [s * 0.049 * self.wide, 0.0, 0.0]
    }
}
