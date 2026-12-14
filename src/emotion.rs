//! Contextual expression and per-channel reaction timing.
use crate::animation::{ease, hash_key, Stream};
use crate::articulation::{ActivityPose, Mouth};
use crate::performance::{phase_key, PerformancePose};

type Targets = &'static [(&'static str, [f64; 15])];
include!("../data/emotions.rs");

pub struct ExpressionSettings<'a> {
    pub mood: &'a str,
    pub express: f64,
    pub energy: f64,
    pub stress: f64,
    pub intensity: f64,
    pub onset: f64,
    pub hold: f64,
    pub release: f64,
    pub base: PerformancePose,
}

impl Default for ExpressionSettings<'_> {
    fn default() -> Self {
        Self {
            mood: "Spokój",
            express: 70.0,
            energy: 65.0,
            stress: 10.0,
            intensity: 85.0,
            onset: 220.0,
            hold: 700.0,
            release: 650.0,
            base: PerformancePose {
                tension: 12.0,
                teeth: 75.0,
                ..PerformancePose::default()
            },
        }
    }
}

pub struct Relation {
    pub trust: f64,
    pub close: f64,
    pub mask: f64,
}
impl Default for Relation {
    fn default() -> Self {
        Self {
            trust: 55.0,
            close: 50.0,
            mask: 10.0,
        }
    }
}

struct Timing {
    eye: f64,
    mouth: f64,
    body: f64,
    linger: f64,
}
impl Timing {
    fn new(phase: Option<f64>) -> Self {
        let Some(phase) = phase else {
            return Self {
                eye: 1.0,
                mouth: 1.0,
                body: 1.0,
                linger: 0.0,
            };
        };
        let mut random = Stream(hash_key(&format!("reaction/{}", phase_key(phase))));
        Self {
            eye: 0.68 + 0.52 * random.next(),
            mouth: 0.8 + 0.5 * random.next(),
            body: 0.76 + 0.47 * random.next(),
            linger: random.next() - 0.5,
        }
    }
    fn mix(&self, elapsed: f64, settings: &ExpressionSettings<'_>, channel: usize) -> f64 {
        if elapsed == f64::INFINITY {
            return 1.0;
        }
        if !elapsed.is_finite()
            || elapsed < 0.0
            || elapsed >= settings.onset + settings.hold + settings.release
        {
            return 0.0;
        }
        let (start, onset_scale, delay) = match channel {
            0..=5 => (0.0, 0.86 * self.eye, -8.0),
            6..=12 => (18.0 * self.mouth, self.mouth, 18.0),
            _ => (0.0, 0.93 * self.body, 8.0),
        };
        let rise_time =
            (settings.onset * onset_scale).min(settings.onset + settings.hold * 0.45 - start);
        let rise = ease((elapsed - start) / rise_time.max(1.0));
        let delay = (-settings.hold * 0.45).max(delay + self.linger * settings.release * 0.38);
        let release_at = settings.onset + settings.hold + delay;
        let fall = 1.0 - ease((elapsed - release_at) / (settings.release - delay).max(1.0));
        rise.min(fall).clamp(0.0, 1.0)
    }
}

pub(crate) fn known_mood(name: &str) -> Option<&'static str> {
    MOODS
        .iter()
        .find(|(label, _)| *label == name)
        .map(|(label, _)| *label)
}
pub(crate) fn known_reaction(name: &str) -> Option<&'static str> {
    REACTIONS
        .iter()
        .find(|(label, _)| *label == name)
        .map(|(label, _)| *label)
}

fn lookup(targets: Targets, name: &str) -> [f64; 15] {
    targets
        .iter()
        .find(|(label, _)| *label == name)
        .map_or([0.0; 15], |(_, pose)| *pose)
}

/// Evaluate the emotional base before speech, gestures and identity offsets.
pub fn emotional_pose(
    settings: &ExpressionSettings<'_>,
    relation: &Relation,
    reaction: &str,
    elapsed: Option<f64>,
    phase: Option<f64>,
) -> PerformancePose {
    let b = settings.base;
    let a = b.activity;
    let base = [
        a.brow,
        b.worry,
        b.asym,
        a.lids,
        a.gaze,
        a.vertical,
        b.smile,
        a.mouth.open,
        a.mouth.round,
        b.corner_left,
        b.corner_right,
        b.tension,
        b.teeth,
        a.cheek,
        a.tilt,
    ];
    let timing = Timing::new(phase);
    let mood = lookup(MOODS, settings.mood);
    let reaction = lookup(REACTIONS, reaction);
    let elapsed = elapsed.unwrap_or(-1.0);
    let gain = settings.express / 70.0 * (1.0 - relation.mask / 115.0);
    let [brow, worry, asym, lids, gaze, vertical, smile, open, round, corner_left, corner_right, tension, teeth, cheek, tilt] =
        std::array::from_fn(|i| {
            let accent = timing.mix(elapsed, settings, i) * settings.intensity / 100.0
                * (0.65 + relation.trust * 0.005);
            let min = if matches!(i, 7 | 8 | 11 | 12 | 13) {
                0.0
            } else {
                -100.0
            };
            (base[i] + gain * (mood[i] + accent * reaction[i])).clamp(min, 100.0)
        });
    PerformancePose {
        activity: ActivityPose {
            mouth: Mouth {
                open,
                jaw: open,
                round,
                ..Mouth::default()
            },
            gaze: (gaze + (50.0 - relation.trust) * 0.28).clamp(-100.0, 100.0),
            lids: (lids + (settings.energy - 65.0) * 0.45).clamp(-100.0, 100.0),
            brow,
            vertical,
            cheek,
            tilt,
            ..ActivityPose::default()
        },
        smile: (smile + (relation.close - 50.0) * 0.29 - settings.stress * 0.09)
            .clamp(-100.0, 100.0),
        worry: (worry - settings.stress * 0.25).clamp(-100.0, 100.0),
        asym,
        corner_left,
        corner_right,
        tension,
        teeth,
        ..PerformancePose::default()
    }
}

#[test]
fn matches_javascript_context_and_reaction_envelopes() {
    let relation = Relation {
        trust: 30.0,
        close: 85.0,
        mask: 45.0,
    };
    for line in include_str!("../../fixtures/emotion.tsv").lines() {
        let mut fields = line.split(char::from(9));
        let mood = fields.next().unwrap();
        let reaction = fields.next().unwrap();
        let elapsed = fields.next().unwrap().parse::<f64>().unwrap();
        let settings = ExpressionSettings {
            mood,
            energy: 42.0,
            stress: 17.0,
            intensity: 93.0,
            ..ExpressionSettings::default()
        };
        let p = emotional_pose(&settings, &relation, reaction, Some(elapsed), Some(0.23991));
        let a = p.activity;
        let actual = [
            a.brow,
            p.worry,
            p.asym,
            a.lids,
            a.gaze,
            a.vertical,
            p.smile,
            a.mouth.open,
            a.mouth.round,
            p.corner_left,
            p.corner_right,
            p.tension,
            p.teeth,
            a.cheek,
            a.tilt,
        ];
        for (i, (a, b)) in actual
            .into_iter()
            .zip(fields.map(|s| s.parse::<f64>().unwrap()))
            .enumerate()
        {
            assert!(
                (a - b).abs() < 1e-10,
                "{mood} {reaction} at {elapsed} index {i}: {a} versus {b}"
            );
        }
    }
}
