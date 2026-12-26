//! How a body stands: a pose, and the nineteen joints that follow from it.
use super::actor::{Actor, Body};
use super::math::{
    add, app, clamp, cross, dot, len, mix, mixv, mm, mul, rx, ry, step, sub, turn, unapp, unit, M3,
    RAD, V3,
};

/// Left and right, everywhere: pairs hold the left one first.
pub const L: usize = 0;
pub const R: usize = 1;
/// Which way is outward on each side.
pub const SIDE: [f64; 2] = [1.0, -1.0];

/// How a hand is held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fingers {
    /// From 0, open, to 1, a fist.
    Curl(f64),
    /// Laid flat: where the fingers point, and where the palm looks.
    Flat(V3, V3),
    /// Round something that runs this way.
    Round(V3),
    /// Round the tool that the right hand holds.
    Tool,
}

/// How the arms of this person hang when nothing asks anything of them, in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stance {
    /// How much of it there is, 0 to 1: 0 leaves the arm to the pose alone, as at work.
    pub much: f64,
    /// How far the upper arm leans out.
    pub out: f64,
    /// How far the forearm comes forward.
    pub bend: f64,
}
impl Stance {
    pub const NONE: Stance = Stance {
        much: 0.0,
        out: 0.0,
        bend: 0.0,
    };
    /// Of a person in a style. A full chest is what tells a grown woman apart.
    pub fn of(who: &Actor) -> Stance {
        let (style, woman) = (who.style, step(0.0, 0.4, who.person.bust));
        let out = mix(style.arm_out, style.arm_out_woman, woman);
        if out <= 0.0 {
            return Stance::NONE;
        }
        Stance {
            much: 1.0,
            out: out * RAD,
            bend: style.arm_bend * RAD,
        }
    }

    /// Between two of them, `t` from 0 to 1. Where one asks nothing the other's angles hold, and there is less of it.
    pub fn between(a: Stance, b: Stance, t: f64) -> Stance {
        let (from, to) = match (a.much > 0.0, b.much > 0.0) {
            (true, false) => (a, a),
            (false, true) => (b, b),
            _ => (a, b),
        };
        Stance {
            much: mix(a.much, b.much, t),
            out: mix(from.out, to.out, t),
            bend: mix(from.bend, to.bend, t),
        }
    }

    /// What a hand that is asked to hang (arm lengths, outward, up, forward) is asked instead, which way its elbow
    /// points, and how much the arm is left straight. `bones` are shares of the arm.
    fn hung(self, hand: V3, pole: V3, bones: [f64; 2]) -> (V3, V3, f64) {
        if self.much <= 0.0 {
            return (hand, pole, 0.0);
        }
        let rest = Pose::REST.hand[L];
        // low and not far to the side: the arm hangs. Near the middle of its swing as well: it rests.
        let low = self.low(hand);
        let hangs = low * (1.0 - step(0.15, 0.4, (hand[0] - rest[0]).abs()));
        let rests = hangs * (1.0 - step(0.08, 0.3, (hand[2] - rest[2]).abs()));
        let upper = [self.out.sin(), -self.out.cos(), 0.0];
        // the forearm comes forward, and in toward the thigh
        let aside = self.out * 0.25;
        let fore = unit([aside.sin(), -self.bend.cos(), self.bend.sin()]);
        let to = add(mul(upper, bones[0]), mul(fore, bones[1]));
        let line = unit(to);
        let off = sub(upper, mul(line, dot(upper, line)));
        let back = if len(off) > 1e-4 {
            unit(off)
        } else {
            [0.0, 0.0, -1.0]
        };
        let shift = sub(to, rest);
        let hand = add(
            hand,
            [shift[0] * hangs, shift[1] * rests, shift[2] * rests],
        );
        // a swinging arm has its elbow behind, not out
        let swung = [pole[0] * (1.0 - hangs), pole[1], pole[2]];
        (hand, unit(mixv(swung, back, rests)), rests)
    }

    /// How much a hand that is asked to be there is asked to hang.
    fn low(self, hand: V3) -> f64 {
        self.much * step(0.55, 0.9, -hand[1])
    }
}

/// Feet are in leg lengths from where they stand: outward, height of the lowest point of the sole, forward, pitch.
/// Hands are in arm lengths from the shoulder at rest (outward, up, forward); shoulders up and forward in arm
/// lengths; wrists toward the palm and the thumb. All turns are in radians.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub hip: V3,
    pub pelvis: V3,
    pub spine: V3,
    pub chest: V3,
    pub neck: V3,
    pub head: V3,
    pub foot: [[f64; 4]; 2],
    /// How far the toes point outward beside the usual.
    pub toes: [f64; 2],
    pub shoulder: [[f64; 2]; 2],
    pub wrist: [[f64; 2]; 2],
    pub hand: [V3; 2],
    /// How the arms of this person hang.
    pub stance: Stance,
    pub tool: V3,
    /// A place a hand holds on to, in the figure's own space.
    pub grip: [Option<V3>; 2],
    /// How far along the tool the left hand holds it.
    pub both: Option<f64>,
    /// What the tool points at.
    pub aim: Option<V3>,
    pub fingers: [Option<Fingers>; 2],
    /// Where the eyes look beside where the head does: across, up.
    pub eyes: [f64; 2],
    /// On the ground: how far the body has tipped back, and how far it is rolled to its left side.
    pub lie: Option<[f64; 2]>,
    /// The face beside what is felt: eyes shut, the mouth open, the lids heavy.
    pub shut: bool,
    pub open: f64,
    pub lid: f64,
    /// The time in the walk (in cycles) and how much it bounces, for the legs, which are placed last.
    pub beat: Option<f64>,
    pub spring: f64,
    /// The height of the hips over the floor of one who sits, in the body's own heights.
    pub seat: Option<f64>,
    /// What the work needs beside the body: its place, the tool, the piece.
    pub work: Option<Box<super::work::Work>>,
}

impl Pose {
    pub const REST: Pose = Pose {
        hip: [0.0, -0.012, 0.0],
        pelvis: [0.0; 3],
        spine: [0.0; 3],
        chest: [0.0; 3],
        neck: [0.0; 3],
        head: [0.0; 3],
        foot: [[0.0; 4]; 2],
        toes: [0.0; 2],
        shoulder: [[0.0; 2]; 2],
        wrist: [[0.0; 2]; 2],
        hand: [[0.07, -0.96, 0.08]; 2],
        stance: Stance::NONE,
        tool: [0.0, 0.2, 1.0],
        grip: [None; 2],
        both: None,
        aim: None,
        fingers: [None; 2],
        eyes: [0.0; 2],
        lie: None,
        shut: false,
        open: 0.0,
        lid: 0.0,
        beat: None,
        spring: 1.0,
        seat: None,
        work: None,
    };

    /// Between two poses, for the joints; what the hands hold is taken from the second.
    pub fn blend(a: &Pose, b: &Pose, t: f64) -> Pose {
        Pose {
            hip: mixv(a.hip, b.hip, t),
            pelvis: mixv(a.pelvis, b.pelvis, t),
            spine: mixv(a.spine, b.spine, t),
            chest: mixv(a.chest, b.chest, t),
            neck: mixv(a.neck, b.neck, t),
            head: mixv(a.head, b.head, t),
            foot: [mixv(a.foot[L], b.foot[L], t), mixv(a.foot[R], b.foot[R], t)],
            toes: mixv(a.toes, b.toes, t),
            shoulder: [
                mixv(a.shoulder[L], b.shoulder[L], t),
                mixv(a.shoulder[R], b.shoulder[R], t),
            ],
            wrist: [
                mixv(a.wrist[L], b.wrist[L], t),
                mixv(a.wrist[R], b.wrist[R], t),
            ],
            hand: [mixv(a.hand[L], b.hand[L], t), mixv(a.hand[R], b.hand[R], t)],
            tool: mixv(a.tool, b.tool, t),
            ..b.clone()
        }
    }
}

/// Thigh and shin are each this many leg lengths. Near its full length a leg gives a little, so that a knee never
/// snaps straight.
pub const LEG: f64 = 0.51;
const GIVE: [f64; 2] = [0.985, 0.9995];

/// How far apart hip and ankle are, in leg lengths, with the knee bent by so much (radians; 0.07 is as straight as
/// it gets).
pub fn leg_span(flex: f64) -> f64 {
    let [r, most] = GIVE;
    let m = (flex / 2.0).cos().min(most - 1e-5);
    let far = if m > r {
        r - (most - r) * (1.0 - (m - r) / (most - r)).ln()
    } else {
        m
    };
    2.0 * LEG * far
}

/// Where a foot of the pose puts the ankle.
pub struct Ankle {
    pub at: V3,
    /// The place on the ground.
    pub tread: V3,
    /// How far the toes bend up.
    pub toe: f64,
}
/// `out`: how far the toes point outward.
pub fn ankle_of(m: &Body, foot: [f64; 4], side: usize, out: f64) -> Ankle {
    let [boot, heel, ball] = m.sole;
    let s = SIDE[side];
    let [aside, up, ahead, pitch] = foot;
    let z = if pitch > 0.0 { ball } else { heel };
    let (q, c) = pitch.sin_cos();
    let on = z + m.ankle * q - z * c;
    let way = s * out;
    let toe = if pitch > 0.0 {
        (pitch - clamp(up * m.leg / (0.28 * boot), 0.0, 1.0).asin()).max(0.0)
    } else {
        0.0
    };
    let tread = [
        s * 0.05 * m.w + s * aside * m.leg,
        up * m.leg,
        ahead * m.leg,
    ];
    Ankle {
        at: add(tread, [way.sin() * on, m.ankle * c + z * q, way.cos() * on]),
        tread,
        toe,
    }
}

/// The joints, in body heights.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Joints {
    pub pelvis: V3,
    pub spine: V3,
    pub chest: V3,
    pub neck: V3,
    pub skull: V3,
    pub head: V3,
    pub shoulder: [V3; 2],
    pub elbow: [V3; 2],
    pub hand: [V3; 2],
    pub hip: [V3; 2],
    pub knee: [V3; 2],
    pub foot: [V3; 2],
}
/// How the parts are turned.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frames {
    pub pelvis: M3,
    pub spine: M3,
    pub chest: M3,
    pub neck: M3,
    pub head: M3,
    pub foot: [M3; 2],
}
#[derive(Clone, Debug, PartialEq)]
pub struct Skeleton {
    pub m: Body,
    pub j: Joints,
    pub f: Frames,
    pub tool: V3,
    pub tread: [V3; 2],
    pub toe: [f64; 2],
    pub palm: [V3; 2],
}

/// Two bones from `a` toward `to`, bent to the side of `pole`: the joint between them and the end.
/// `soft`: an arm gives before it is straight; 0 as much as it usually does, 1 hardly at all. A leg gives elsewhere.
fn bend(a: V3, mut to: V3, l1: f64, l2: f64, pole: V3, soft: Option<f64>) -> [V3; 2] {
    let mut d = sub(to, a);
    let mut n = len(d);
    if let Some(firm) = soft {
        // an arm never snaps straight
        let (r, most) = (
            (l1 + l2) * mix(0.86, 0.998, firm),
            (l1 + l2) * mix(0.985, 0.999, firm),
        );
        if n > r {
            let m = r + (most - r) * (1.0 - ((r - n) / (most - r)).exp());
            to = add(a, mul(d, m / n));
            (d, n) = (sub(to, a), m);
        }
    }
    let reach = (l1 + l2) * 0.999;
    if n > reach {
        to = add(a, mul(d, reach / n));
        (d, n) = (sub(to, a), reach);
    }
    let n = n.max((l1 - l2).abs() + 1e-4);
    let dir = unit(d);
    let x = (l1 * l1 - l2 * l2 + n * n) / (2.0 * n);
    let y = (l1 * l1 - x * x).max(0.0).sqrt();
    let side = unit(sub(pole, mul(dir, dot(pole, dir))));
    [add(a, add(mul(dir, x), mul(side, y))), to]
}

/// Where the elbow points for a hand in this direction from the shoulder (outward, up, forward).
///
/// From an arm at ease, elbow back and out, by the shortest turn to where the hand is. So it is behind a hanging arm,
/// below one that reaches out, before one that is raised, and flips only for a hand behind the neck.
fn elbow_way(d: V3) -> V3 {
    let arm = unit([0.4, -0.5, 0.8]);
    let lean = [0.56, -0.6, -0.7];
    let out = unit(sub(lean, mul(arm, dot(lean, arm))));
    sub(
        out,
        mul(add(arm, d), dot(d, out) / (1.0 + dot(arm, d)).max(1e-3)),
    )
}

impl Skeleton {
    /// The joints of a body in a pose; `view` turns the whole.
    pub fn new(m: &Body, p: &Pose, view: &M3) -> Self {
        let (mut j, mut f) = (Joints::default(), Frames::default());
        f.pelvis = turn(p.pelvis);
        j.pelvis = [
            p.hip[0] * m.leg,
            m.hip_y + p.hip[1] * m.leg,
            p.hip[2] * m.leg,
        ];
        f.spine = mm(&f.pelvis, &turn(p.spine));
        j.spine = add(j.pelvis, app(&f.pelvis, [0.0, m.trunk * 0.12, 0.0]));
        f.chest = mm(&f.spine, &turn(p.chest));
        j.chest = add(j.spine, app(&f.spine, [0.0, m.trunk * 0.4, 0.0]));
        f.neck = mm(&f.chest, &turn(p.neck));
        j.neck = add(j.chest, app(&f.chest, [0.0, m.trunk * 0.48, 0.0]));
        f.head = mm(&f.neck, &turn(p.head));
        j.skull = add(j.neck, app(&f.neck, [0.0, m.neck, 0.0]));
        j.head = add(j.skull, app(&f.head, [0.0, m.h * 0.5, m.h * 0.04]));
        let tool = unit(app(&f.chest, [-p.tool[0], p.tool[1], p.tool[2]]));
        let mut all = Skeleton {
            m: *m,
            j,
            f,
            tool,
            tread: [[0.0; 3]; 2],
            toe: [0.0; 2],
            palm: [[0.0; 3]; 2],
        };
        // the right one first: the left hand may hold what the right one holds
        for side in [R, L] {
            all.leg(p, side);
            all.arm(p, side);
        }
        all.seen(view);
        all
    }

    fn leg(&mut self, p: &Pose, n: usize) {
        let (m, s) = (self.m, SIDE[n]);
        let hip = add(self.j.pelvis, app(&self.f.pelvis, m.hip(s)));
        let out = 0.14 + p.toes[n];
        let step = ankle_of(&m, p.foot[n], n, out);
        self.f.foot[n] = mm(&ry(s * out), &rx(p.foot[n][3]));
        (self.tread[n], self.toe[n]) = (step.tread, step.toe);
        let far = len(sub(step.at, hip)) / (2.0 * LEG * m.leg);
        let [g0, g1] = GIVE;
        let give = if far > g0 {
            (far / (g0 + (g1 - g0) * (1.0 - ((g0 - far) / (g1 - g0)).exp()))).min(1.03)
        } else {
            1.0
        };
        let bone = m.leg * LEG * give;
        let [knee, foot] = bend(
            hip,
            step.at,
            bone,
            bone,
            app(&self.f.pelvis, [s * 0.12, 0.0, 1.0]),
            None,
        );
        (self.j.hip[n], self.j.knee[n], self.j.foot[n]) = (hip, knee, foot);
    }

    fn arm(&mut self, p: &Pose, n: usize) {
        let (m, s, chest) = (self.m, SIDE[n], self.f.chest);
        let bones = [0.178 * m.k, 0.158 * m.k];
        let long = bones[0] + bones[1];
        let [up, ahead] = p.shoulder[n];
        let socket = m.socket(s);
        let shoulder = add(
            self.j.chest,
            app(&chest, add(socket, [0.0, up * long, ahead * long])),
        );
        let along = p
            .both
            .filter(|_| n == L)
            .map(|k| add(self.j.hand[R], mul(self.tool, k)));
        let held = p.grip[n].or(along);
        // the way the elbow goes is read off the hand as the pose asks for it
        let asked = [p.hand[n][0], p.hand[n][1], p.hand[n][2]];
        let usual = elbow_way(unit(sub(mul(asked, long), [0.0, up * long, ahead * long])));
        let shares = [bones[0] / long, bones[1] / long];
        // half the breadth of the ribs and of the sleeve on an arm beside them
        let flank = 0.092 * m.w * m.ribs() + 0.02 * m.thick;
        let (hand, mut pole, rests) = if held.is_some() {
            (asked, usual, 0.0)
        } else {
            // wide ribs under narrow joints hold the arm further out than it would hang by itself
            let room = (flank - socket[0].abs()) / (0.6 * bones[0]);
            let out = p.stance.out.max(room.clamp(0.0, 0.5).asin());
            Stance { out, ..p.stance }.hung(asked, usual, shares)
        };
        // a hand that hangs goes up and forward with its shoulder, or a raised shoulder would pull the arm straight
        let carried = [0.0, up * long * rests, ahead * long * rests];
        let mut q = add(
            add(socket, carried),
            mul([s * hand[0], hand[1], hand[2]], long),
        );
        // a hand stays outside the trunk
        let (wide, deep) = (0.1 * m.wide + 0.03 * m.thick, 0.068 * m.w + 0.036 * m.thick);
        if q[1] < m.trunk * 0.4 && (q[0] / wide).powi(2) + (q[2] / deep).powi(2) < 1.0 {
            q[0] = s * wide * (1.0 - (q[2] / deep).powi(2)).sqrt();
        }
        let goal = held.unwrap_or_else(|| add(self.j.chest, app(&chest, q)));
        let much = if held.is_some() { 0.0 } else { p.stance.much };
        if much < 1.0 {
            let to = sub(goal, shoulder);
            let plain = elbow_way(unit([
                s * dot(chest[0], to),
                dot(chest[1], to),
                dot(chest[2], to),
            ]));
            pole = unit(mixv(plain, pole, much));
        }
        let bent = |pole: V3| {
            let pole = app(&chest, [s * pole[0], pole[1], pole[2]]);
            let soft = held.is_none().then_some(rests);
            bend(shoulder, goal, bones[0], bones[1], pole, soft)
        };
        let [mut elbow, mut hand] = bent(pole);
        // an upper arm that would go into the trunk turns its elbow outward, round the line from shoulder to hand
        // An arm that hangs passes much closer to the ribs than the hips are wide: it is pushed out only so far as the
        // ribs and the sleeve on it ask.
        let hangs = if held.is_some() { 0.0 } else { p.stance.low(asked) };
        let wide = mix(wide, flank, hangs);
        for _ in 0..3 {
            let inside = [0.6, 1.0].map(|k| {
                let [a, b, c] = unapp(&chest, sub(mixv(shoulder, elbow, k), self.j.chest));
                let off = step(m.trunk * 0.3, m.trunk * 0.42, b.abs());
                (1.0 - (a / wide).powi(2) - (c / deep).powi(2)) * (1.0 - off)
            });
            let x = inside[0].max(inside[1]);
            if x <= 0.0 {
                break;
            }
            pole[0] += 1.6 * x;
            pole[1] -= 0.4 * x;
            [elbow, hand] = bent(pole);
        }
        // the hand goes on from the forearm, bent at the wrist
        let fore = unit(sub(hand, elbow));
        let off = |v: V3| unit(sub(v, mul(fore, dot(v, fore))));
        let [inward, thumb] = p.wrist[n].map(f64::tan);
        let bent = add(
            mul(off(mul(chest[0], -s)), inward),
            mul(off(chest[2]), thumb),
        );
        self.palm[n] = unit(add(fore, bent));
        (self.j.shoulder[n], self.j.elbow[n], self.j.hand[n]) = (shoulder, elbow, hand);
        if let (R, Some(aim)) = (n, p.aim) {
            self.tool = unit(sub(aim, hand));
        }
    }

    fn seen(&mut self, view: &M3) {
        let (j, f) = (&mut self.j, &mut self.f);
        for v in [
            &mut j.pelvis,
            &mut j.spine,
            &mut j.chest,
            &mut j.neck,
            &mut j.skull,
            &mut j.head,
            &mut self.tool,
        ]
        .into_iter()
        .chain(j.shoulder.iter_mut().chain(&mut j.elbow).chain(&mut j.hand))
        .chain(j.hip.iter_mut().chain(&mut j.knee).chain(&mut j.foot))
        .chain(self.tread.iter_mut().chain(&mut self.palm))
        {
            *v = app(view, *v);
        }
        for m in [
            &mut f.pelvis,
            &mut f.spine,
            &mut f.chest,
            &mut f.neck,
            &mut f.head,
        ]
        .into_iter()
        .chain(&mut f.foot)
        {
            *m = mm(view, m);
        }
    }
}

/// A frame from the way something runs and one direction across it.
pub fn frame_of(along: V3, across: V3) -> M3 {
    let y = unit(along);
    let x = unit(sub(across, mul(y, dot(across, y))));
    [x, y, cross(x, y)]
}

#[cfg(test)]
mod tests {
    use super::super::person::Person;
    use super::super::style::Style;
    use super::*;

    /// The lean of the upper arm and the bend of the elbow, in degrees, of the left arm of a pose.
    fn arm_of(stance: Stance) -> [f64; 3] {
        let pose = Pose {
            stance,
            ..Pose::REST
        };
        let body = Body::new(&Person::PLAIN, &Style::PLAIN);
        let j = Skeleton::new(&body, &pose, &rx(0.0)).j;
        let (upper, fore) = (
            sub(j.elbow[L], j.shoulder[L]),
            sub(j.hand[L], j.elbow[L]),
        );
        [
            upper[0].atan2(-upper[1]) / RAD,
            dot(unit(upper), unit(fore)).clamp(-1.0, 1.0).acos() / RAD,
            fore[2].atan2(-fore[1]) / RAD,
        ]
    }

    #[test]
    fn a_hanging_arm_leans_out_and_bends_as_its_stance_says() {
        for out in [6.0, 8.0] {
            let [lean, bend, forward] = arm_of(Stance {
                much: 1.0,
                out: out * RAD,
                bend: 10.0 * RAD,
            });
            assert!((lean - out).abs() < 1.0, "leans {lean}, asked {out}");
            assert!((8.0..15.0).contains(&bend), "bends {bend}");
            assert!((8.0..12.0).contains(&forward), "forearm forward {forward}");
        }
    }

    #[test]
    fn an_arm_goes_over_from_work_to_rest_without_a_jump() {
        let rest = Stance {
            much: 1.0,
            out: 8.0 * RAD,
            bend: 10.0 * RAD,
        };
        let steps: Vec<_> = (0..=50)
            .map(|i| arm_of(Stance::between(Stance::NONE, rest, f64::from(i) / 50.0)))
            .collect();
        assert_eq!((steps[0], steps[50]), (arm_of(Stance::NONE), arm_of(rest)));
        for pair in steps.windows(2) {
            for (a, b) in pair[0].iter().zip(&pair[1]) {
                assert!((a - b).abs() < 3.0, "{pair:?}");
            }
        }
    }

    #[test]
    fn without_a_stance_the_arm_hangs_as_the_pose_alone_has_it() {
        let [lean, bend, _] = arm_of(Stance::NONE);
        assert!(lean > 10.0 && bend > 30.0, "leans {lean}, bends {bend}");
    }
}
