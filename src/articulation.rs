//! Sample timed mouth shapes and activity gestures from an authored cue sequence.
use std::f64::consts::PI;

#[derive(Clone, Copy, Default)]
pub struct Mouth {
    pub open: f64,
    pub round: f64,
    pub seal: f64,
    pub jaw: f64,
    pub spread: f64,
    pub tongue: f64,
    pub bite: f64,
}

impl Mouth {
    pub fn from_channels([open, round, seal, jaw, spread, tongue, bite]: [f64; 7]) -> Self {
        Self {
            open,
            round,
            seal,
            jaw,
            spread,
            tongue,
            bite,
        }
    }
    pub fn channels(self) -> [f64; 7] {
        [
            self.open,
            self.round,
            self.seal,
            self.jaw,
            self.spread,
            self.tongue,
            self.bite,
        ]
    }
    pub fn articulated(self, amount: f64) -> Self {
        let gain = finite(amount).clamp(0.0, 100.0) / 100.0;
        let sealed = self.seal == 100.0;
        Self {
            open: if sealed {
                0.0
            } else {
                (self.open * gain).clamp(0.0, 100.0)
            },
            jaw: if sealed {
                0.0
            } else {
                (self.jaw * gain).clamp(0.0, 100.0)
            },
            seal: if sealed {
                100.0
            } else {
                (self.seal * gain).clamp(0.0, 100.0)
            },
            round: (self.round * gain).clamp(-25.0, 100.0),
            spread: (self.spread * gain).clamp(0.0, 100.0),
            tongue: (self.tongue * gain).clamp(0.0, 100.0),
            bite: (self.bite * gain).clamp(0.0, 100.0),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Cue {
    pub start: f64,
    pub duration: f64,
    pub mouth: Mouth,
    pub pause: bool,
    pub boundary: bool,
    pub sentence_end: bool,
    pub word_index: usize,
}

#[derive(Clone, Copy, Default)]
pub struct ActivityPose {
    pub mouth: Mouth,
    pub gaze: f64,
    pub vertical: f64,
    pub lids: f64,
    pub tilt: f64,
    pub brow: f64,
    pub nod: f64,
    pub cheek: f64,
}

#[derive(Clone, Copy)]
pub enum Activity {
    Speech,
    Typing,
}

pub struct ActivityOptions {
    pub mode: Activity,
    pub articulation: f64,
    pub gestures: f64,
    pub actor_index: usize,
    pub repeat: bool,
    pub muted: bool,
}

fn finite(value: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}
fn smooth(value: f64) -> f64 {
    let t = finite(value).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Apply activity if the clock is inside the cue sequence. Return progress
/// during an active sequence and None outside it.
pub fn sample_activity(
    pose: &mut ActivityPose,
    cues: &[Cue],
    duration: f64,
    elapsed: f64,
    options: &ActivityOptions,
) -> Option<f64> {
    if !duration.is_finite()
        || duration <= 0.0
        || cues.is_empty()
        || !elapsed.is_finite()
        || elapsed < 0.0
        || (!options.repeat && elapsed >= duration)
        || (options.muted && matches!(options.mode, Activity::Speech))
    {
        return None;
    }
    let time = elapsed % duration;
    let index = cues
        .iter()
        .position(|cue| time < cue.start + cue.duration)
        .unwrap_or(cues.len() - 1);
    let cue = cues[index];
    let previous = cues[index.saturating_sub(1)];
    let local = (time - cue.start).max(0.0);
    let raw = (local / cue.duration.max(1.0)).clamp(0.0, 1.0);
    if matches!(options.mode, Activity::Typing) {
        let was = f64::from(index > 0 && !previous.pause);
        let focus = was + (f64::from(!cue.pause) - was) * smooth(local / 100.0);
        pose.vertical += (86.0 - pose.vertical) * focus;
        pose.gaze += (24.0 * (time / 370.0).sin() - pose.gaze) * focus;
        pose.lids -= 24.0 * focus;
        pose.tilt += 26.0 * focus;
        pose.brow -= 12.0 * focus;
        pose.nod = focus * (9.0 + 1.5 * (time / 39.0).sin());
        pose.mouth = Mouth::default();
        return Some(time / duration);
    }
    let actor = options.actor_index;
    let next = cues.get(index + 1);
    let baseline = Mouth {
        open: pose.mouth.open,
        jaw: pose.mouth.jaw,
        round: pose.mouth.round,
        ..Mouth::default()
    };
    let lead = |c: &Cue| {
        if c.mouth.seal == 100.0 {
            36.0
        } else {
            17.0 + (actor % 4) as f64 * 2.0
        }
    };
    let release = |c: &Cue| {
        if c.mouth.seal == 100.0 {
            0.0
        } else {
            (c.duration * 0.46).min(60.0)
        }
    };
    let current = cue.mouth.articulated(options.articulation);
    let (from, to, blend) = if local < release(&cue) {
        let (from, ahead) = if index == 0 {
            (baseline, 0.0)
        } else {
            (previous.mouth.articulated(options.articulation), lead(&cue))
        };
        (
            from,
            current,
            smooth((local + ahead) / (release(&cue) + ahead)),
        )
    } else if let Some(next) = next {
        if local > cue.duration - lead(next) {
            (
                current,
                next.mouth.articulated(options.articulation),
                smooth((local - cue.duration + lead(next)) / (lead(next) + release(next))),
            )
        } else {
            (current, current, 0.0)
        }
    } else {
        (current, baseline, smooth((raw - 0.45) / 0.55))
    };
    let from = from.channels();
    let to = to.channels();
    pose.mouth = Mouth::from_channels(std::array::from_fn(|i| from[i] + (to[i] - from[i]) * blend));
    let gain = finite(options.gestures).clamp(0.0, 100.0) / 100.0;
    let period = 3 + actor % 2;
    let sparse =
        cue.sentence_end || (cue.word_index % period + actor % period).is_multiple_of(period);
    if gain != 0.0 && cue.boundary && sparse && cue.duration >= 150.0 {
        let pulse = (PI * (local / cue.duration).clamp(0.0, 100.0))
            .sin()
            .powi(2);
        let restraint = 0.65 + (actor % 4) as f64 * 0.1;
        pose.gaze += ((actor % 3) as f64 - 1.0) * 23.0 * gain * pulse;
        pose.nod += if cue.sentence_end { 5.0 } else { 2.5 } * gain * restraint * pulse;
        pose.cheek += if cue.sentence_end { 11.0 } else { 4.0 } * gain * restraint * pulse;
        pose.brow += if cue.sentence_end { 17.0 } else { 9.0 } * gain * pulse;
    }
    Some(time / duration)
}

#[test]
fn matches_javascript_polish_english_and_typing() {
    let mut cues = Vec::new();
    let mut duration = 0.0;
    let mut options = ActivityOptions {
        mode: Activity::Speech,
        articulation: 81.0,
        gestures: 62.0,
        actor_index: 3,
        repeat: true,
        muted: false,
    };
    for line in include_str!("../../fixtures/articulation.tsv").lines() {
        let mut fields = line.split('\t');
        let kind = fields.next().unwrap();
        let data: Vec<f64> = fields.map(|s| s.parse().unwrap()).collect();
        match kind {
            "timeline" => {
                duration = data[0];
                options.mode = if data[1] == 0.0 {
                    Activity::Speech
                } else {
                    Activity::Typing
                };
                cues.clear();
            }
            "cue" => cues.push(Cue {
                start: data[0],
                duration: data[1],
                mouth: Mouth::from_channels(data[2..9].try_into().unwrap()),
                pause: data[9] != 0.0,
                boundary: data[10] != 0.0,
                sentence_end: data[11] != 0.0,
                word_index: data[12] as usize,
            }),
            "sample" => {
                let mut pose = ActivityPose {
                    mouth: Mouth {
                        open: 14.0,
                        round: 2.0,
                        jaw: 11.0,
                        ..Mouth::default()
                    },
                    gaze: 8.0,
                    vertical: 2.0,
                    lids: -4.0,
                    tilt: 1.0,
                    brow: 2.0,
                    nod: 0.0,
                    cheek: 5.0,
                };
                let progress =
                    sample_activity(&mut pose, &cues, duration, data[0], &options).unwrap();
                let actual = [
                    pose.gaze,
                    pose.vertical,
                    pose.lids,
                    pose.tilt,
                    pose.brow,
                    pose.nod,
                    pose.cheek,
                ];
                for (a, b) in [progress]
                    .into_iter()
                    .chain(pose.mouth.channels())
                    .chain(actual)
                    .zip(&data[1..])
                {
                    assert!((a - b).abs() < 1e-10, "at {}: {a} vs {b}", data[0]);
                }
            }
            _ => panic!("invalid fixture"),
        }
    }
}
