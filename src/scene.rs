//! Native deterministic scene sampling from authored settings.
use crate::{
    articulation::{Activity, ActivityOptions},
    emotion::{emotional_pose, known_mood, known_reaction, ExpressionSettings, Relation},
    performance::{
        ActivityTrack, IdleWeights, MotionOptions, PerformanceOptions, PerformancePose,
        PerformanceSampler, RestingExpression,
    },
    speech::{phrase_timeline, Language, PhraseTimeline},
};

#[derive(Clone, Copy)]
pub struct IdleProfile {
    pub weights: IdleWeights,
    pub spacing: f64,
    pub snap: bool,
    pub hair: f64,
}

impl Default for IdleProfile {
    fn default() -> Self {
        Self {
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
            spacing: 1.0,
            snap: false,
            hair: 1.0,
        }
    }
}

impl IdleProfile {
    pub fn preset(name: &str) -> Self {
        match name {
            "noBreath" => {
                let mut profile = Self::default();
                profile.weights.breath = 0.0;
                profile.weights.echo = 0.0;
                profile
            }
            "retro" | "turns" | "eyes" | "still" => {
                let turn = matches!(name, "retro" | "turns");
                Self {
                    weights: IdleWeights {
                        eyes: if name == "retro" { 0.55 } else { 0.0 },
                        turn: f64::from(turn),
                        blink: f64::from(name != "still"),
                        tilt: 0.0,
                        brow: 0.0,
                        breath: 0.0,
                        nod: 0.0,
                        echo: 0.0,
                    },
                    spacing: if turn { 2.0 } else { 1.0 },
                    snap: name != "still",
                    hair: 0.0,
                }
            }
            _ => Self::default(),
        }
    }
}

pub struct SceneSettings<'a> {
    pub mood: &'a str,
    pub reaction: Option<&'a str>,
    pub reaction_at: f64,
    pub activity: Option<Activity>,
    pub text: &'a str,
    pub language: Language,
    pub activity_at: f64,
    pub energy: f64,
    pub stress: f64,
    pub intensity: f64,
    pub relation: Relation,
    pub idle: bool,
    pub idle_profile: IdleProfile,
    pub repeat: bool,
    pub muted: bool,
    pub aim: Option<[f64; 2]>,
}

impl Default for SceneSettings<'_> {
    fn default() -> Self {
        Self {
            mood: "Spokój",
            reaction: None,
            reaction_at: 0.0,
            activity: None,
            text: "",
            language: Language::Polish,
            activity_at: 0.0,
            energy: 65.0,
            stress: 10.0,
            intensity: 85.0,
            relation: Relation::default(),
            idle: true,
            idle_profile: IdleProfile::default(),
            repeat: false,
            muted: false,
            aim: None,
        }
    }
}

pub struct Scene {
    settings: SceneSettings<'static>,
    expression: ExpressionSettings<'static>,
    timeline: Option<PhraseTimeline>,
    duration: f64,
}

impl Scene {
    pub fn new(settings: SceneSettings<'_>) -> Result<Self, &'static str> {
        let mood = known_mood(settings.mood).ok_or("unknown mood")?;
        let reaction = settings
            .reaction
            .map(|name| known_reaction(name).ok_or("unknown reaction"))
            .transpose()?;
        let relation = &settings.relation;
        if [
            settings.energy,
            settings.stress,
            settings.intensity,
            relation.trust,
            relation.close,
            relation.mask,
        ]
        .iter()
        .any(|v| !(0.0..=100.0).contains(v))
        {
            return Err("expected percentages from zero to one hundred");
        }
        let profile = settings.idle_profile;
        let w = profile.weights;
        if ![1.0, 2.0, 3.0].contains(&profile.spacing)
            || [
                w.eyes,
                w.turn,
                w.blink,
                w.tilt,
                w.brow,
                w.breath,
                w.nod,
                w.echo,
                profile.hair,
            ]
            .iter()
            .any(|v| !(0.0..=1.0).contains(v))
        {
            return Err("invalid idle profile");
        }
        if !valid_time(settings.reaction_at)
            || !valid_time(settings.activity_at)
            || settings
                .aim
                .is_some_and(|aim| aim.iter().any(|v| !(-100.0..=100.0).contains(v)))
        {
            return Err("invalid scene time or aim");
        }
        if settings.activity.is_some() && settings.text.trim().is_empty() {
            return Err("activity requires text");
        }
        let timeline = settings.activity.map(|mode| {
            phrase_timeline(
                settings.text,
                matches!(mode, Activity::Typing),
                settings.language,
            )
        });
        let expression = ExpressionSettings {
            mood,
            energy: settings.energy,
            stress: settings.stress,
            intensity: settings.intensity,
            ..ExpressionSettings::default()
        };
        let activity_end = timeline
            .as_ref()
            .map_or(0.0, |t| settings.activity_at + t.duration);
        let reaction_end = settings.reaction.map_or(0.0, |_| {
            settings.reaction_at + expression.onset + expression.hold + expression.release
        });
        Ok(Self {
            settings: SceneSettings {
                mood,
                reaction,
                text: "",
                ..settings
            },
            expression,
            timeline,
            duration: activity_end.max(reaction_end),
        })
    }
    pub fn duration(&self) -> f64 {
        self.duration
    }
    pub fn timeline(&self) -> Option<&PhraseTimeline> {
        self.timeline.as_ref()
    }
}

fn valid_time(time: f64) -> bool {
    time.is_finite() && time >= 0.0
}

pub struct Frame {
    pub time_ms: f64,
    pub pose: PerformancePose,
    pub hair_swing: Option<[f64; 2]>,
}

pub struct SceneSampler {
    phase: f64,
    actor_index: usize,
    performance: PerformanceSampler,
}

impl SceneSampler {
    pub fn new(identity: RestingExpression, actor_index: usize) -> Result<Self, &'static str> {
        Ok(Self {
            phase: identity.phase,
            actor_index,
            performance: PerformanceSampler::new(identity)?,
        })
    }

    fn pose(
        &self,
        scene: &Scene,
        time: f64,
        step_ms: f64,
    ) -> Result<PerformancePose, &'static str> {
        let s = &scene.settings;
        let elapsed = time - s.reaction_at;
        let base = emotional_pose(
            &scene.expression,
            &s.relation,
            s.reaction.unwrap_or("Powitanie"),
            s.reaction.filter(|_| elapsed >= 0.0).map(|_| elapsed),
            Some(self.phase),
        );
        let profile = s.idle_profile;
        let activity = s.activity.map(|mode| ActivityOptions {
            mode,
            articulation: 100.0,
            gestures: 65.0,
            actor_index: self.actor_index,
            repeat: s.repeat,
            muted: s.muted,
        });
        let track = scene
            .timeline
            .as_ref()
            .zip(activity.as_ref())
            .map(|(timeline, options)| ActivityTrack {
                cues: &timeline.cues,
                duration: timeline.duration,
                elapsed: time - s.activity_at,
                options,
            });
        self.performance.sample(
            base,
            &PerformanceOptions {
                time: s.idle.then_some(time),
                activity: track,
                expression: 1.0,
                jaw_range: 100.0,
                aim: s.aim,
                motion: MotionOptions {
                    spacing: profile.spacing,
                    snap: profile.snap,
                    weights: profile.weights,
                    gain: 1.0,
                    blink_speed: 1.0,
                    step_ms,
                    motion_rate: 1.0,
                },
            },
        )
    }

    pub fn sample(&self, scene: &Scene, time_ms: f64, step_ms: f64) -> Result<Frame, &'static str> {
        if !valid_time(time_ms) || !valid_time(step_ms) {
            return Err("invalid sample time");
        }
        let pose = self.pose(scene, time_ms, step_ms)?;
        let hair_swing = if !scene.settings.idle {
            None
        } else {
            let weight = scene.settings.idle_profile.hair;
            let (mut yaw, mut pitch) = (0.0, 0.0);
            let mut previous = pose;
            if weight != 0.0 {
                for (delay, gain) in [
                    (80.0, 1.0),
                    (170.0, 0.72),
                    (270.0, 0.16),
                    (390.0, -0.19),
                    (540.0, -0.065),
                ] {
                    let next = self.pose(scene, (time_ms - delay).max(0.0), step_ms)?;
                    yaw += (next.follow_yaw - previous.follow_yaw) * gain;
                    pitch += ((next.follow_pitch + next.activity.nod * 0.32)
                        - (previous.follow_pitch + previous.activity.nod * 0.32))
                        * gain;
                    previous = next;
                }
            }
            Some([
                0.081 * (yaw * 0.19).tanh() * weight,
                0.047 * (pitch * 0.25).tanh() * weight,
            ])
        };
        Ok(Frame {
            time_ms,
            pose,
            hair_swing,
        })
    }
}

#[test]
fn matches_javascript_complete_scene() {
    let identity = RestingExpression {
        phase: 0.23991,
        smile: 7.0,
        lids: -4.0,
        brow: 6.0,
        asym: 2.0,
        corner: 3.0,
    };
    let sampler = SceneSampler::new(identity, 3).unwrap();
    let mut scene = None;
    for line in include_str!("../../fixtures/scenes.tsv").lines() {
        let fields: Vec<_> = line.split(char::from(9)).collect();
        if fields[0] == "scene" {
            let item = Scene::new(SceneSettings {
                activity: match fields[1] {
                    "speech" => Some(Activity::Speech),
                    "typing" => Some(Activity::Typing),
                    _ => None,
                },
                idle_profile: IdleProfile::preset(fields[2]),
                repeat: fields[3] == "1",
                muted: fields[4] == "1",
                idle: fields[5] == "1",
                mood: "Ciepło",
                reaction: Some("Zaskoczenie"),
                reaction_at: 460.0,
                activity_at: 850.0,
                text: "Mamo, bądź tu.",
                energy: 42.0,
                stress: 17.0,
                intensity: 93.0,
                relation: Relation {
                    trust: 30.0,
                    close: 85.0,
                    mask: 45.0,
                },
                ..SceneSettings::default()
            })
            .unwrap();
            assert_eq!(item.duration(), fields[6].parse::<f64>().unwrap());
            scene = Some(item);
        } else {
            let time = fields[1].parse::<f64>().unwrap();
            let frame = sampler
                .sample(scene.as_ref().unwrap(), time, 125.0)
                .unwrap();
            let p = frame.pose;
            let a = p.activity;
            let values: Vec<_> = a
                .mouth
                .channels()
                .into_iter()
                .chain([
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
                    p.worry,
                    p.teeth,
                    p.tension,
                ])
                .chain(frame.hair_swing.into_iter().flatten())
                .collect();
            assert_eq!(values.len(), fields.len() - 2);
            for (i, (a, b)) in values
                .into_iter()
                .zip(fields[2..].iter().map(|s| s.parse::<f64>().unwrap()))
                .enumerate()
            {
                assert!((a - b).abs() < 1e-10, "{time} channel {i}: {a} versus {b}");
            }
        }
    }
}
