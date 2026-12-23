//! One sampled pose as the renderers read it. Percentages unless said otherwise.
use crate::scene::Frame;

/// A field that is `None` follows another one: the jaw follows `open`, one cheek follows `cheek`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub open: f64,
    pub jaw: Option<f64>,
    pub round: f64,
    pub seal: f64,
    pub spread: f64,
    pub tongue: f64,
    pub bite: f64,
    pub smile: f64,
    pub worry: f64,
    pub tension: f64,
    /// How much of the teeth a smile shows; `None` leaves it to the renderer (the flat one 75, the solid one 100).
    pub teeth: Option<f64>,
    pub brow: f64,
    pub asym: f64,
    pub lids: f64,
    pub cheek: f64,
    pub cheek_left: Option<f64>,
    pub cheek_right: Option<f64>,
    pub corner_left: f64,
    pub corner_right: f64,
    pub gaze: f64,
    pub vertical: f64,
    /// A point in local head space both eyes look at, in place of `gaze` and `vertical`.
    pub target: Option<[f64; 3]>,
    /// 0 open to 1 closed.
    pub blink: f64,
    pub tilt: f64,
    pub nod: f64,
    pub breath: f64,
    /// Degrees the head turns after the eyes.
    pub follow_yaw: f64,
    pub follow_pitch: f64,
    pub hair_swing: [f64; 2],
}

impl Pose {
    pub fn jaw(&self) -> f64 {
        self.jaw.unwrap_or(self.open)
    }
    /// The cheek of one side, image-left (-1) or right (1).
    pub fn cheek_of(&self, sign: f64) -> f64 {
        let side = if sign < 0.0 {
            self.cheek_left
        } else {
            self.cheek_right
        };
        side.unwrap_or(self.cheek)
    }
    pub fn corner_of(&self, sign: f64) -> f64 {
        if sign < 0.0 {
            self.corner_left
        } else {
            self.corner_right
        }
    }
}

impl From<&Frame> for Pose {
    fn from(frame: &Frame) -> Self {
        let p = &frame.pose;
        let a = &p.activity;
        Self {
            open: a.mouth.open,
            jaw: Some(a.mouth.jaw),
            round: a.mouth.round,
            seal: a.mouth.seal,
            spread: a.mouth.spread,
            tongue: a.mouth.tongue,
            bite: a.mouth.bite,
            smile: p.smile,
            worry: p.worry,
            tension: p.tension,
            teeth: Some(p.teeth),
            brow: a.brow,
            asym: p.asym,
            lids: a.lids,
            cheek: a.cheek,
            cheek_left: None,
            cheek_right: None,
            corner_left: p.corner_left,
            corner_right: p.corner_right,
            gaze: a.gaze,
            vertical: a.vertical,
            target: None,
            blink: p.blink,
            tilt: a.tilt,
            nod: a.nod,
            breath: p.breath,
            follow_yaw: p.follow_yaw,
            follow_pitch: p.follow_pitch,
            hair_swing: frame.hair_swing.unwrap_or_default(),
        }
    }
}
