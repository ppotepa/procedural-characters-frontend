//! Compose native idle, articulation and gaze into one sampled pose.
use crate::animation::{ease, hash_key, IdleSampler, Stream};
use crate::articulation::{sample_activity, ActivityOptions, ActivityPose, Cue};

#[derive(Clone, Copy, Default)]
pub struct Attention {
    pub gaze: f64,
    pub vertical: f64,
    pub yaw: f64,
    pub pitch: f64,
}

pub(crate) fn phase_key(phase: f64) -> String {
    if phase > 0.0 && phase < 1e-6 {
        format!("{phase:e}")
    } else {
        phase.to_string()
    }
}

pub fn attention_at(phase: f64, time: f64, spacing: f64) -> Attention {
    if !time.is_finite()
        || time <= 0.0
        || !(0.0..1.0).contains(&phase)
        || !spacing.is_finite()
        || spacing <= 0.0
    {
        return Attention::default();
    }
    let period = (3650.0 + phase * 480.0) * spacing;
    let slot = (time / period).floor();
    let phase = phase_key(phase);
    let mut random = Stream(hash_key(&format!("attention/{phase}/{slot}")));
    let t = time - slot * period - 550.0 - 1430.0 * random.next();
    let hold = 440.0 + 575.0 * random.next();
    if t <= 0.0 || t >= hold + 525.0 {
        return Attention::default();
    }
    let group = (slot / 3.0).floor();
    let first = if Stream(hash_key(&format!("side/{phase}/{group}"))).next() < 0.5 {
        -1.0
    } else {
        1.0
    };
    let side = slot % 3.0;
    let sign = if side == 2.0 {
        if random.next() < 0.5 {
            -1.0
        } else {
            1.0
        }
    } else if side == 0.0 {
        first
    } else {
        -first
    };
    let horizontal = sign
        * if side == 0.0 {
            73.0 + 5.0 * random.next()
        } else {
            28.0 + 43.0 * random.next()
        };
    let vertical = random.next() * 45.0 - 18.0;
    let shift = 68.0 + random.next() * 39.0;
    let release = 78.0 + random.next() * 38.0;
    let eyes = ease(t / shift) * (1.0 - ease((t - hold) / release));
    let delay = 110.0 + 55.0 * random.next();
    let turn = ease((t - delay) / 247.0) * (1.0 - ease((t - hold - delay) / 355.0));
    let yaw = turn * horizontal * 0.038;
    let pitch = turn * vertical * 0.044;
    Attention {
        gaze: horizontal * eyes - yaw * 4.0,
        vertical: vertical * eyes - pitch * 6.0,
        yaw,
        pitch,
    }
}

#[derive(Clone, Copy, Default)]
pub struct RestingExpression {
    pub phase: f64,
    pub smile: f64,
    pub lids: f64,
    pub brow: f64,
    pub asym: f64,
    pub corner: f64,
}

#[derive(Clone, Copy, Default)]
pub struct PerformancePose {
    pub activity: ActivityPose,
    pub smile: f64,
    pub worry: f64,
    pub tension: f64,
    pub teeth: f64,
    pub asym: f64,
    pub corner_left: f64,
    pub corner_right: f64,
    pub breath: f64,
    pub blink: f64,
    pub follow_yaw: f64,
    pub follow_pitch: f64,
}

#[derive(Clone, Copy)]
pub struct IdleWeights {
    pub eyes: f64,
    pub turn: f64,
    pub blink: f64,
    pub tilt: f64,
    pub brow: f64,
    pub breath: f64,
    pub nod: f64,
    pub echo: f64,
}

pub struct MotionOptions {
    pub spacing: f64,
    pub snap: bool,
    pub weights: IdleWeights,
    pub gain: f64,
    pub blink_speed: f64,
    pub step_ms: f64,
    pub motion_rate: f64,
}

pub struct ActivityTrack<'a> {
    pub cues: &'a [Cue],
    pub duration: f64,
    pub elapsed: f64,
    pub options: &'a ActivityOptions,
}

pub struct PerformanceOptions<'a> {
    pub time: Option<f64>,
    pub activity: Option<ActivityTrack<'a>>,
    pub expression: f64,
    pub jaw_range: f64,
    pub aim: Option<[f64; 2]>,
    pub motion: MotionOptions,
}

pub struct PerformanceSampler {
    identity: RestingExpression,
    idle: IdleSampler,
}

fn signed(value: f64) -> f64 {
    value.clamp(-100.0, 100.0)
}

impl PerformanceSampler {
    pub fn new(identity: RestingExpression) -> Result<Self, &'static str> {
        Ok(Self {
            identity,
            idle: IdleSampler::new(identity.phase)?,
        })
    }

    /// Build a frame from caller-authored expression and a reusable timeline.
    pub fn sample(
        &self,
        mut pose: PerformancePose,
        options: &PerformanceOptions<'_>,
    ) -> Result<PerformancePose, &'static str> {
        use crate::articulation::Activity;
        let active = options.activity.as_ref().and_then(|track| {
            sample_activity(
                &mut pose.activity,
                track.cues,
                track.duration,
                track.elapsed,
                track.options,
            )
            .map(|_| track.options.mode)
        });
        let p = &mut pose.activity;
        p.mouth.jaw = (p.mouth.jaw * (options.jaw_range / 100.0)).clamp(0.0, 100.0);
        if p.mouth.seal == 100.0 {
            p.mouth.open = 0.0;
            p.mouth.jaw = 0.0;
        }
        let (gaze, vertical) = (p.gaze, p.vertical);
        let expression = options.expression;
        let id = self.identity;
        pose.smile = signed(pose.smile + id.smile * expression);
        p.lids = signed(p.lids + id.lids * expression);
        p.brow = signed(p.brow + id.brow * expression);
        pose.asym = signed(pose.asym + id.asym * expression);
        pose.corner_left = signed(pose.corner_left + id.corner * expression);
        pose.corner_right = signed(pose.corner_right - id.corner * expression);
        let motion = &options.motion;
        let w = motion.weights;
        pose.blink = 0.0;
        if let Some(time) = options.time.filter(|_| motion.gain != 0.0) {
            let idle = self.idle.sample(time, motion.blink_speed, motion.spacing)?;
            let attention = match active {
                Some(Activity::Typing) => 0.16,
                Some(Activity::Speech) => 0.55,
                None => 1.0,
            };
            p.tilt = signed(p.tilt + idle.tilt * motion.gain * attention * w.tilt);
            p.brow = signed(p.brow + idle.brow * motion.gain * attention * w.brow);
            pose.breath += idle.breath * motion.gain * w.breath;
            if w.nod != 0.0 || w.echo != 0.0 {
                p.nod = signed(
                    p.nod
                        + (idle.nod * attention * w.nod + idle.breath * 0.42 * w.echo)
                            * motion.gain,
                );
            }
            if w.blink != 0.0 {
                let stepped = motion.snap
                    && (1000.0 / 12.0..=1000.0 / 4.0).contains(&motion.step_ms)
                    && motion.blink_speed > 0.0;
                let blink = if stepped {
                    f64::from(self.idle.snapped_blink(
                        time.max(0.0),
                        motion.blink_speed,
                        motion.step_ms * motion.motion_rate,
                    ))
                } else {
                    idle.blink
                };
                pose.blink = blink * w.blink;
            }
        }
        let focus = attention_at(id.phase, options.time.unwrap_or(0.0), motion.spacing);
        let attention = motion.gain
            * match active {
                Some(Activity::Typing) => 0.09,
                Some(Activity::Speech) => 0.52,
                None => 1.0,
            };
        let aim = if matches!(active, Some(Activity::Typing)) {
            None
        } else {
            options.aim
        };
        p.gaze = aim.map_or_else(
            || signed(gaze + focus.gaze * attention * w.eyes),
            |aim| aim[0],
        );
        p.vertical = aim.map_or_else(
            || signed(vertical + focus.vertical * attention * w.eyes),
            |aim| aim[1],
        );
        pose.follow_yaw = if aim.is_some() {
            0.0
        } else {
            focus.yaw * attention * w.turn
        };
        pose.follow_pitch = if aim.is_some() {
            0.0
        } else {
            focus.pitch * attention * w.turn
        };
        p.tilt = signed(p.tilt);
        Ok(pose)
    }
}

#[test]
fn composed_performance_matches_javascript() {
    use crate::{
        articulation::{Activity, Mouth},
        speech::{phrase_timeline, Language},
    };
    let sampler = PerformanceSampler::new(RestingExpression {
        phase: 0.23991,
        smile: 7.0,
        lids: -4.0,
        brow: 6.0,
        asym: 2.0,
        corner: 3.0,
    })
    .unwrap();
    let base = PerformancePose {
        activity: ActivityPose {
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
        },
        ..PerformancePose::default()
    };
    let speech = phrase_timeline("Mamo, bądź tu.", false, Language::Polish);
    let typing = phrase_timeline("Mamo, bądź tu.", true, Language::Polish);
    for line in include_str!("../../fixtures/performance.tsv").lines() {
        let mut fields = line.split(char::from(9));
        let mode = fields.next().unwrap();
        let i = fields.next().unwrap().parse::<usize>().unwrap();
        let time = i as f64 * 1250.0 / 3.0;
        let (mode, timeline) = if mode == "typing" {
            (Some(Activity::Typing), &typing)
        } else if mode == "speech" {
            (Some(Activity::Speech), &speech)
        } else {
            (None, &speech)
        };
        let activity = ActivityOptions {
            mode: mode.unwrap_or(Activity::Speech),
            articulation: 81.0,
            gestures: 62.0,
            actor_index: 3,
            repeat: true,
            muted: false,
        };
        let options = PerformanceOptions {
            time: Some(time),
            expression: 0.73,
            jaw_range: 83.0,
            activity: mode.map(|_| ActivityTrack {
                cues: &timeline.cues,
                duration: timeline.duration,
                elapsed: time,
                options: &activity,
            }),
            aim: if i % 3 == 0 { Some([12.0, -8.0]) } else { None },
            motion: MotionOptions {
                spacing: 1.0,
                snap: true,
                gain: 0.85,
                blink_speed: 1.0,
                step_ms: 125.0,
                motion_rate: 1.0,
                weights: IdleWeights {
                    eyes: 1.0,
                    turn: 1.0,
                    blink: 1.0,
                    tilt: 1.0,
                    brow: 1.0,
                    breath: 1.0,
                    nod: 1.0,
                    echo: 1.0,
                },
            },
        };
        let p = sampler.sample(base, &options).unwrap();
        let a = p.activity;
        let actual = a.mouth.channels().into_iter().chain([
            a.gaze,
            a.vertical,
            a.lids,
            a.tilt,
            a.brow,
            a.nod,
            a.cheek,
            p.smile,
            p.asym,
            p.corner_left,
            p.corner_right,
            p.breath,
            p.blink,
            p.follow_yaw,
            p.follow_pitch,
        ]);
        for (channel, (a, b)) in actual
            .zip(fields.map(|s| s.parse::<f64>().unwrap()))
            .enumerate()
        {
            assert!(
                (a - b).abs() < 1e-10,
                "{i}, channel {channel}: {a} versus {b}"
            );
        }
    }
}
