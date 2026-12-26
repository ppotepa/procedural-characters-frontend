//! Angles of the legs beside those of measured people, whether tools reach what they strike and hands what they hold, and
//! whether an arm runs inside the trunk.
use super::super::actor::{Action, Actor, Body};
use super::super::gait::{beat_of, stride_of, tempo_of};
use super::super::leg::gait_of;
use super::super::math::{add, clamp, cross, dot, len, mixv, mul, rx, sub, unapp, unit, RAD, V3};
use super::super::person::{Carry, Feelings, Outfit, Over, Person};
use super::super::pose::{Pose, Skeleton, L, R};
use super::super::style::Style;
use super::super::work::{Bench, Measures};
use super::crowd::armed;
use super::{over_people, Tally};

/// The joints of a pose in the figure's own space.
fn joints(who: &Actor, clock: f64) -> (Pose, Skeleton) {
    let pose = who.pose(clock);
    let k = Skeleton::new(&Body::new(who.person, who.style), &pose, &rx(0.0));
    (pose, k)
}
/// The person at a time in cycles, and the seconds that go with it.
fn moment<'a>(who: &Actor<'a>, time: f64) -> (Actor<'a>, f64) {
    (who.when(time), time * who.action.time() / tempo_of(who))
}

/// The ranges of one gait; what is out of its range is named.
#[derive(Default)]
struct Ranges(Vec<String>);
impl Ranges {
    fn within(&mut self, what: &str, x: f64, least: f64, most: f64) {
        if !(least - 1e-9..=most + 1e-9).contains(&x) {
            self.0.push(format!("{what}: {x:.3}, not {least}..{most}"));
        }
    }
}

/// A moment of a step: is the foot down, the angles of the right side in degrees, the height of the hips in hundredths.
#[derive(Clone, Copy)]
struct Moment {
    at: f64,
    down: bool,
    knee: f64,
    hip: f64,
    elbow: f64,
    height: f64,
    lean: f64,
}
/// A whole step of a calm grown person who leaves nothing to chance.
struct Cycle(Vec<Moment>);
impl Cycle {
    const STEPS: usize = 200;

    fn new(who: &Actor) -> Self {
        let angle = |a: V3, b: V3| clamp(dot(unit(a), unit(b)), -1.0, 1.0).acos() / RAD;
        let one = |i: usize| {
            let at = i as f64 / Self::STEPS as f64;
            let (now, clock) = moment(who, 3.0 + at);
            let (_, k) = joints(&now, clock);
            let j = &k.j;
            let (hip, knee, elbow) = (j.hip[R], j.knee[R], j.elbow[R]);
            Moment {
                at,
                down: k.tread[R][1] < 1e-5,
                knee: 180.0 - angle(sub(hip, knee), sub(j.foot[R], knee)),
                hip: (knee[2] - hip[2]).atan2(hip[1] - knee[1]) / RAD,
                elbow: 180.0 - angle(sub(j.shoulder[R], elbow), sub(j.hand[R], elbow)),
                height: j.pelvis[1] * 100.0,
                lean: (j.neck[2] - j.pelvis[2]).atan2(j.neck[1] - j.pelvis[1]) / RAD,
            }
        };
        Self((0..Self::STEPS).map(one).collect())
    }
    fn knee_at(&self, at: f64) -> f64 {
        let i = (at * Self::STEPS as f64 + 0.5).floor() as usize;
        self.0[i.min(Self::STEPS - 1)].knee
    }
    /// The least and the most of a measure between two moments.
    fn span(&self, from: f64, to: f64, of: impl Fn(&Moment) -> f64) -> [f64; 2] {
        let among = self.0.iter().filter(|m| m.at >= from && m.at <= to).map(of);
        among.fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], x| {
            [a.min(x), b.max(x)]
        })
    }
    /// How much of the step the foot is down, in hundredths.
    fn down(&self) -> f64 {
        self.0.iter().filter(|m| m.down).count() as f64 / Self::STEPS as f64 * 100.0
    }
    /// When in a half step the hips are lowest and highest: of equal ones the first.
    fn turns(&self) -> [f64; 2] {
        let mut ends = [self.0[0]; 2];
        for m in &self.0 {
            if m.height < ends[0].height {
                ends[0] = *m;
            }
            if m.height > ends[1].height {
                ends[1] = *m;
            }
        }
        ends.map(|m| m.at % 0.5)
    }
}

fn plain() -> (Style, Person) {
    let style = Style {
        manner: 0.0,
        vary: 0.0,
        ..Style::PLAIN
    };
    let person = Person {
        age: 30.0,
        build: 1.0,
        outfit: Outfit::Tunic,
        over: Over::None,
        carry: Carry::None,
        skill: 80.0,
        ..Person::someone(2)
    };
    (style, person)
}

#[test]
fn a_walk_bends_the_legs_as_measured_people_do() {
    let ((style, person), calm) = (plain(), Feelings::default());
    let who = Actor::new(&style, &person, &calm, Action::Walk);
    let (c, g, mut of) = (Cycle::new(&who), gait_of(Action::Walk), Ranges::default());
    let [hip, _] = c.span(0.0, 1.0, |m| m.hip);
    let [low, high] = c.span(0.0, 1.0, |m| m.height);
    let [least, most] = c.span(0.0, 1.0, |m| m.elbow);
    of.within("knee at contact", c.knee_at(0.0), 0.0, 10.0);
    of.within(
        "knee in loading",
        c.span(0.04, 0.25, |m| m.knee)[1],
        15.0,
        20.0,
    );
    of.within(
        "knee in mid support",
        c.span(0.25, 0.5, |m| m.knee)[0],
        0.0,
        10.0,
    );
    of.within(
        "knee most in the air",
        c.span(g.duty, 1.0, |m| m.knee)[1],
        55.0,
        65.0,
    );
    of.within("thigh behind the hip", -hip, 10.0, 15.0);
    let step = (g.front + g.back) / g.duty * stride_of(&who) / 2.0;
    of.within("step in leg lengths", step, 0.7, 0.8);
    of.within("foot down %", c.down(), 58.0, 64.0);
    of.within("hips highest at", c.turns()[1], 0.25, 0.36);
    of.within("hips rise %", high - low, 1.5, 3.2);
    of.within("elbow least", least, 5.0, 30.0);
    of.within("elbow most", most, 15.0, 50.0);
    assert!(of.0.is_empty(), "{:#?}", of.0);
}

#[test]
fn a_run_bends_the_legs_as_measured_people_do() {
    let ((style, person), calm) = (plain(), Feelings::default());
    let who = Actor::new(&style, &person, &calm, Action::Run);
    let (c, mut of) = (Cycle::new(&who), Ranges::default());
    let duty = gait_of(Action::Run).duty;
    let [hip, _] = c.span(0.0, 1.0, |m| m.hip);
    let [low, high] = c.span(0.0, 1.0, |m| m.height);
    let [least, most] = c.span(0.0, 1.0, |m| m.elbow);
    let [lowest, highest] = c.turns();
    of.within("knee at contact", c.knee_at(0.0), 20.0, 30.0);
    of.within(
        "knee most in support",
        c.span(0.0, duty, |m| m.knee)[1],
        36.0,
        48.0,
    );
    of.within("knee at push-off", c.knee_at(duty - 0.005), 10.0, 32.0);
    of.within(
        "knee most in the air",
        c.span(duty, 1.0, |m| m.knee)[1],
        85.0,
        115.0,
    );
    of.within("thigh behind the hip", -hip, 5.0, 12.0);
    of.within("elbow least", least, 70.0, 110.0);
    of.within("elbow most", most, 70.0, 110.0);
    of.within("foot down %", c.down(), 33.0, 38.0);
    of.within("hips lowest at", lowest, duty * 0.3, duty * 0.65);
    of.within("hips highest at", highest, duty, 0.5);
    of.within("hips rise %", high - low, 3.5, 5.5);
    let lean = c.0.iter().map(|m| m.lean).sum::<f64>() / c.0.len() as f64;
    of.within("lean", lean, 5.0, 14.0);
    assert!(of.0.is_empty(), "{:#?}", of.0);
}

/// The phase of the hit, or of the moment that is looked at instead.
fn blow_of(action: Action) -> f64 {
    match action {
        Action::Hammer | Action::Chop | Action::Tend | Action::Sew => 0.66,
        Action::Dig => 0.56,
        Action::Saw => 0.25,
        _ => 0.3,
    }
}
/// How far the tool ends from what it strikes; for the dough, how far the hands are off it.
fn miss(who: &Actor, pose: &Pose, k: &Skeleton) -> f64 {
    let Some(work) = &pose.work else { return 9.0 };
    let face = unit(cross([1.0, 0.0, 0.0], k.tool));
    let (a, f) = (work.tool_a.unwrap_or(0.0), work.tool_f.unwrap_or(0.0));
    let side = add(k.j.hand[R], mul(face, f));
    let end = add(side, mul(k.tool, a));
    match work.bench {
        Some(Bench::Hammer { piece, .. }) => len(sub(end, piece)),
        Some(Bench::Dig { spot, .. } | Bench::Chop { spot, .. }) => len(sub(end, spot)),
        Some(Bench::Sew { stitch }) => len(sub(end, stitch)),
        Some(Bench::Saw { cut, .. }) => {
            let v = sub(cut, side);
            let along = dot(v, k.tool);
            let on = (0.03..=a + 0.12).contains(&along);
            len(sub(v, mul(k.tool, along))) + if on { 0.0 } else { 1.0 }
        }
        Some(Bench::Tend { .. }) => {
            let Some(dough) = &work.dough else { return 9.0 };
            let palm = 0.014 * Measures::new(who).hand;
            let off = |n: usize| (k.j.hand[n][1] - palm - dough.top).abs();
            off(L).max(off(R))
        }
        Some(Bench::Haul) => 0.0,
        None => 9.0,
    }
}
/// How far the hands are from what they hold on to.
fn off_hold(pose: &Pose, k: &Skeleton) -> f64 {
    let along = pose.both.filter(|_| pose.grip[R].is_some());
    let along = along.map(|both| add(k.j.hand[R], mul(k.tool, both)));
    let to = [(L, pose.grip[L].or(along)), (R, pose.grip[R])];
    let gaps = to
        .iter()
        .filter_map(|(n, to)| Some(len(sub(k.j.hand[*n], (*to)?))));
    gaps.fold(0.0, f64::max)
}

#[test]
fn a_tool_reaches_what_it_strikes_and_a_hand_what_it_holds() {
    let all = over_people(|who| {
        let (mut tally, calm) = (Tally::default(), Feelings::default());
        for &action in Action::ALL.iter().filter(|a| a.works()) {
            for (skill, most) in [(90.0, 0.012), (10.0, 0.04)] {
                let person = Person {
                    skill,
                    ..Person::someone(who)
                };
                let one = Actor::new(&Style::PLAIN, &person, &calm, action);
                let place = format!("person {who} skill {skill}");
                for c in 2..8 {
                    // the moment at which this body, a little ahead or behind, has come to the hit
                    let hit = f64::from(c) + blow_of(action);
                    let time = (0..12).fold(hit, |t, _| t + hit - beat_of(&one, t));
                    let (now, clock) = moment(&one, time);
                    let (pose, k) = joints(&now, clock);
                    let x = miss(&now, &pose, &k);
                    if x > most || x.is_nan() {
                        tally.note(format!("{} misses", action.word()), x, &place);
                    }
                    for f in 0..8 {
                        let (now, clock) = moment(&one, f64::from(c) + f64::from(f) / 8.0);
                        let (pose, k) = joints(&now, clock);
                        let x = off_hold(&pose, &k);
                        if x > 0.002 || x.is_nan() {
                            tally.note(
                                format!("{}: a hand off its hold", action.word()),
                                x,
                                &place,
                            );
                        }
                    }
                }
            }
        }
        tally
    });
    assert!(all.faults.is_empty(), "\n{}", all.lines());
}

/// How deep the parts of an arm are in the trunk: below 0 not at all, 1 in the middle of it.
pub(super) fn deep_in(k: &Skeleton, from: V3, to: V3, at: &[f64]) -> f64 {
    let wide = 0.092 * k.m.w * k.m.ribs() + 0.018 * k.m.thick;
    let deep = 0.068 * k.m.w + 0.02 * k.m.thick;
    let one = |share: &f64| {
        let [x, y, z] = mixv(from, to, *share);
        if y.abs() < k.m.trunk * 0.3 {
            1.0 - (x / wide).powi(2) - (z / deep).powi(2)
        } else {
            -1.0
        }
    };
    at.iter().map(one).fold(-1.0, f64::max)
}

#[test]
fn an_arm_stays_out_of_the_trunk() {
    const TIMES: u32 = 150;
    let calm = Feelings::default();
    let much = 90.0;
    let moods = [
        ("calm", calm.clone()),
        (
            "cold",
            Feelings {
                cold: much,
                ..calm.clone()
            },
        ),
        (
            "fear",
            Feelings {
                fear: much,
                ..calm.clone()
            },
        ),
        (
            "anger",
            Feelings {
                anger: much,
                ..calm.clone()
            },
        ),
        (
            "shame",
            Feelings {
                shame: much,
                ..calm.clone()
            },
        ),
        (
            "hungry",
            Feelings {
                hungry: much,
                ..calm
            },
        ),
    ];
    let all = over_people(|who| {
        let mut tally = Tally::default();
        for &action in Action::ALL {
            let person = armed(&Person::someone(who), action);
            let free = !action.busy();
            for (mood, feel) in &moods[..if free { moods.len() } else { 1 }] {
                let one = Actor::new(&Style::PLAIN, &person, feel, action);
                for i in 0..TIMES {
                    let clock = 2.0 + f64::from(i) / 19.0;
                    let now = one.when(clock * tempo_of(&one) / action.time());
                    let (_, k) = joints(&now, clock);
                    for n in [L, R] {
                        let at = |p: V3| unapp(&k.f.chest, sub(p, k.j.chest));
                        let [a, b, h] = [k.j.shoulder[n], k.j.elbow[n], k.j.hand[n]].map(at);
                        for (part, x) in [
                            ("upper arm", deep_in(&k, a, b, &[0.6, 1.0])),
                            ("forearm", deep_in(&k, b, h, &[0.25, 0.5, 0.75])),
                        ] {
                            if x > 0.0 {
                                let what = format!("{} {mood}: {part} in the trunk", action.word());
                                tally.note(what, x, &format!("person {who} at {clock:.2}"));
                            }
                        }
                    }
                }
            }
        }
        tally
    });
    // two of a hundred moments, both arms counted, may touch
    let most = f64::from(super::PEOPLE * TIMES * 2) * 0.02;
    let over: Vec<_> = all
        .faults
        .iter()
        .filter(|(_, f)| f.times as f64 > most)
        .collect();
    assert!(over.is_empty(), "more than {most} times: {over:#?}");
}
