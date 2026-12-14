//! Deterministic idle animation sampled in milliseconds.
use std::f64::consts::PI;

pub fn hash_key(key: &str) -> u32 {
    let value = key.chars().fold(0x811c9dc5_u32, |state, c| {
        (state ^ c as u32).wrapping_mul(0x01000193)
    });
    if value == 0 {
        0x6d2b79f5
    } else {
        value
    }
}

pub(crate) struct Stream(pub(crate) u32);
impl Stream {
    pub(crate) fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut v = self.0;
        v = (v ^ (v >> 15)).wrapping_mul(v | 1);
        v ^= v.wrapping_add((v ^ (v >> 7)).wrapping_mul(v | 61));
        f64::from(v ^ (v >> 14)) / 4294967296.0
    }

    fn between(&mut self, min: f64, max: f64) -> f64 {
        min + self.next() * (max - min)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct IdleOffsets {
    pub blink: f64,
    pub gaze: f64,
    pub vertical: f64,
    pub tilt: f64,
    pub nod: f64,
    pub brow: f64,
    pub breath: f64,
}

struct Event {
    start: f64,
    duration: f64,
    target: f64,
    vertical: f64,
    accent: f64,
}
struct Schedule {
    cycle: f64,
    events: [Event; 24],
}

pub(crate) fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn pulse(local: f64, duration: f64, attack: f64, release: f64) -> f64 {
    if local < 0.0 || local > duration {
        return 0.0;
    }
    ease(local / attack) * (1.0 - ease((local - (duration - release)) / release))
}

impl Schedule {
    fn new(phase: f64, blink: bool) -> Self {
        let kind = if blink { "blink" } else { "focus" };
        let rounded = (phase * 100_000_000.0).round() as u64;
        let key = format!(
            "{}.{:08}:{kind}",
            rounded / 100_000_000,
            rounded % 100_000_000
        );
        let mut stream = Stream(hash_key(&key));
        let mut start = 0.0;
        let events = std::array::from_fn(|_| {
            let interval = stream.between(2850.0, if blink { 5100.0 } else { 6250.0 });
            let duration = if blink {
                stream.between(115.0, 175.0)
            } else {
                stream.between(380.0, 920.0)
            };
            let target = if blink {
                1.0
            } else {
                let sign = if stream.next() < 0.5 { -1.0 } else { 1.0 };
                sign * stream.between(8.0, 24.0)
            };
            let vertical = if blink {
                0.0
            } else {
                stream.between(-12.0, 12.0)
            };
            start += interval;
            let (mut low, mut high) = (0.0, 44.0);
            if blink {
                for _ in 0..36 {
                    let mid = (low + high) / 2.0;
                    if pulse(mid, duration, 44.0, 80.0) < 0.8 {
                        low = mid;
                    } else {
                        high = mid;
                    }
                }
            }
            Event {
                start,
                duration,
                target,
                vertical,
                accent: start + high,
            }
        });
        Self {
            cycle: start + stream.between(2800.0, 5100.0),
            events,
        }
    }

    fn sample(&self, phase: f64, time: f64, spacing: f64) -> Option<(&Event, f64)> {
        let cycle = self.cycle * spacing;
        let local = (time + phase * cycle) % cycle;
        for entry in &self.events {
            let start = entry.start * spacing;
            if local < start {
                break;
            }
            if local <= start + entry.duration {
                return Some((entry, local - start));
            }
        }
        None
    }
}

pub struct IdleSampler {
    phase: f64,
    blink: Schedule,
    focus: Schedule,
}

impl IdleSampler {
    /// Use the persistent identity phase, in the range [0, 1).
    pub fn new(phase: f64) -> Result<Self, &'static str> {
        if !(0.0..1.0).contains(&phase) {
            return Err("invalid identity phase");
        }
        Ok(Self {
            phase,
            blink: Schedule::new(phase, true),
            focus: Schedule::new(phase, false),
        })
    }

    pub fn sample(
        &self,
        elapsed_ms: f64,
        blink_speed: f64,
        spacing: f64,
    ) -> Result<IdleOffsets, &'static str> {
        if !elapsed_ms.is_finite()
            || !blink_speed.is_finite()
            || blink_speed < 0.0
            || !spacing.is_finite()
            || spacing <= 0.0
        {
            return Err("invalid idle timing");
        }
        let phase = self.phase;
        let time = elapsed_ms.max(0.0);
        let breath_phase = 2.0 * PI * time / (3650.0 + phase * 1150.0) + phase * PI * 2.0;
        let breath = 2.45 * breath_phase.sin() + 0.45 * (breath_phase * 2.07 + 0.4).sin();
        let blink = self
            .blink
            .sample(phase, time * blink_speed, 1.0)
            .map_or(0.0, |(entry, local)| {
                pulse(local, entry.duration, 44.0, 80.0)
            });
        let (target, vertical, focus) =
            self.focus
                .sample(phase, time, spacing)
                .map_or((0.0, 0.0, 0.0), |(entry, local)| {
                    (
                        entry.target,
                        entry.vertical,
                        pulse(local, entry.duration, 160.0, 260.0),
                    )
                });
        let drift = (time / 1900.0 + phase * PI * 2.0).sin() * 3.2;
        Ok(IdleOffsets {
            blink: blink.clamp(0.0, 1.0),
            gaze: (drift + target * focus).clamp(-30.0, 30.0),
            vertical: (vertical * focus + (time / 5100.0 + phase).sin() * 2.0).clamp(-30.0, 30.0),
            tilt: ((time / 2300.0 + phase * 6.0).sin() * 6.0 + target * focus * 0.22)
                .clamp(-12.0, 12.0),
            nod: ((blink * 1.3 + focus * vertical * 0.16) * (time / 440.0 + phase * 4.0).sin())
                .clamp(-3.0, 3.0),
            brow: ((time / 5900.0 + phase * 3.0).sin() * 2.7 + focus * target * 0.1)
                .clamp(-5.0, 5.0),
            breath: breath.clamp(-3.0, 3.0),
        })
    }

    /// Check the half-open display interval for a strong blink accent.
    pub fn snapped_blink(&self, time: f64, speed: f64, step_ms: f64) -> bool {
        let cycle = self.blink.cycle;
        let phase = self.phase * cycle;
        let start = (time - step_ms / 2.0).max(0.0) * speed + phase;
        let end = (time + step_ms / 2.0) * speed + phase;
        let local = start % cycle;
        let limit = local + end - start;
        let margin = 4.0 * f64::EPSILON * end;
        self.blink.events.iter().any(|entry| {
            (entry.accent >= local - margin && entry.accent < limit - margin)
                || entry.accent + cycle < limit - margin
        })
    }
}

#[test]
fn matches_javascript_idle_across_cycles_and_accent_windows() {
    let bytes = include_bytes!("../../fixtures/idle-sampler.bin");
    let mut last_phase = f64::NAN;
    let mut sampler = None;
    for row in bytes.as_chunks::<104>().0 {
        let values = row.as_chunks::<8>().0;
        let [phase, time, speed, spacing, step, snap, blink, gaze, vertical, tilt, nod, brow, breath] =
            <&[[u8; 8]; 13]>::try_from(values)
                .unwrap()
                .map(f64::from_le_bytes);
        if phase != last_phase {
            sampler = Some(IdleSampler::new(phase).unwrap());
            last_phase = phase;
        }
        let sampler = sampler.as_ref().unwrap();
        let actual = sampler.sample(time, speed, spacing).unwrap();
        assert_eq!(sampler.snapped_blink(time, speed, step), snap != 0.0);
        for (observed, expected) in [
            actual.blink,
            actual.gaze,
            actual.vertical,
            actual.tilt,
            actual.nod,
            actual.brow,
            actual.breath,
        ]
        .into_iter()
        .zip([blink, gaze, vertical, tilt, nod, brow, breath])
        {
            assert!(
                (observed - expected).abs() < 1e-10,
                "{phase} at {time}: {observed} vs {expected}"
            );
        }
    }
}
