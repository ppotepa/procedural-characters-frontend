//! Two people together: where they stand and what they do to each other.
//!
//! Places and turns stay put while the clock runs: the feet never slide, only the body drifts over them.
use super::actor::{Action, Actor, Body, Partner};
use super::clothes::{Clothes, ANKLE};
use super::gait::{stride_of, tempo_of};
use super::math::{
    add, app, clamp, hash, len, mix, mixv, mul, ry, step, sub, unit, RAD, ROUND, V3,
};
use super::person::{Bond, Carry, Feelings, Over, Person};
use super::pose::{Pose, Skeleton, L, R};

/// What one holds toward the other, as shares.
struct Toward {
    like: f64,
    dislike: f64,
    trust: f64,
    doubt: f64,
    respect: f64,
    scorn: f64,
    fear: f64,
    host: f64,
    grudge: f64,
    fam: f64,
    close: f64,
}
fn toward(b: Bond) -> Toward {
    let v = |x: f64| x / 100.0;
    let (like, trust, fam) = (v(b.liking).max(0.0), v(b.trust), v(b.familiarity));
    Toward {
        like,
        dislike: (-v(b.liking)).max(0.0),
        trust: trust.max(0.0),
        doubt: (-trust).max(0.0),
        respect: v(b.respect).max(0.0),
        scorn: (-v(b.respect)).max(0.0),
        fear: v(b.fear),
        host: v(b.hostility),
        grudge: v(b.resentment),
        fam,
        close: clamp(
            like * (0.6 + 0.4 * fam) + 0.3 * trust.max(0.0) * fam,
            0.0,
            1.0,
        ),
    }
}

/// How far the clothes and what is carried reach from the middle: aside, ahead, behind.
fn room(who: &Actor) -> [f64; 3] {
    let p = who.person;
    let clothes = Clothes::of(p.outfit);
    let g = 0.6 + 0.4 * who.style.shown(p.build, who.style.girth, Person::BUILD);
    let full = if clothes.hem == ANKLE { 0.022 } else { 0.0 }
        + if clothes.wide > 1.0 { 0.012 } else { 0.0 }
        + if p.over == Over::Cloak { 0.022 } else { 0.0 };
    let pack = match p.carry {
        Carry::Shield => 0.05,
        Carry::None => 0.0,
        _ => 0.085,
    };
    [
        0.158 * g + full,
        0.1 * g + full * 0.7,
        0.095 * g + full + pack,
    ]
}
fn reach(who: &Actor, turn: f64) -> f64 {
    let [side, front, back] = room(who);
    let (s, c) = turn.sin_cos();
    (side * c).hypot(if s > 0.0 { front } else { back } * s)
}

const AS_SEEN: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
fn skeleton(who: &Actor, p: &Pose) -> Skeleton {
    Skeleton::new(&Body::new(who.person, who.style), p, &AS_SEEN)
}
/// How far a bowed head comes forward toward the one faced.
fn bow(who: &Actor, turn: f64) -> f64 {
    let alone = Actor {
        phase: 0.0,
        cycle: 0.0,
        partner: None,
        ..who.clone()
    };
    skeleton(who, &alone.pose(0.0)).j.head[2].max(0.0) * turn.sin().max(0.0)
}
/// The larger of two, without a corner.
fn soft(x: f64, y: f64) -> f64 {
    let k = 0.03;
    let h = (k - (x - y).abs()).max(0.0);
    x.max(y) + h * h / (4.0 * k)
}

/// Each turns by what they themselves hold: the hostile squarely, who dislikes or is ashamed away.
fn facing(s: &Toward, who: &Actor, k: f64) -> f64 {
    let shame = who.feel.shame / 100.0;
    let away = clamp(
        s.dislike.max(s.grudge).max(shame).max(0.6 * s.scorn),
        0.0,
        1.0,
    );
    let mut t = 45.0 + 7.0 * s.close - 10.0 * s.fear;
    t = mix(t, -12.0, away);
    t = mix(t, 86.0, s.host);
    clamp(45.0 + (t - 45.0) * k, -30.0, 86.0) * RAD
}

/// Places two people for a scene: `bond` is what the first holds toward the second, `back` the other way.
pub fn pair_up<'a>(
    a: &Actor<'a>,
    b: &Actor<'a>,
    bond: Bond,
    back: Bond,
    _clock: f64,
) -> [Actor<'a>; 2] {
    let k = a.style.bonds;
    let (ta, tb) = (toward(bond), toward(back));
    let mut one = Actor {
        partner: None,
        ..a.clone()
    };
    let mut two = Actor {
        partner: None,
        ..b.clone()
    };
    // the gap follows from both: the one who fears backs off, the hostile one presses nearer
    let push = |s: &Toward| {
        (0.33 * s.fear)
            .max(0.18 * s.host)
            .max(0.1 * s.dislike)
            .max(0.1 * s.grudge)
    };
    let (pa, pb) = (push(&ta), push(&tb));
    let want = 0.6 - 0.092 * (ta.close + tb.close) + pa.max(pb) + 0.2 * pa.min(pb)
        - 0.07 * (ta.host * tb.fear + tb.host * ta.fear);
    let mut d = clamp(0.6 + (want - 0.6) * k, 0.3, 1.05);
    if a.action.moves() && b.action.moves() {
        // side by side, one way, in one step, with room for swinging arms
        (two.action, two.cycle, two.phase) = (a.action, a.cycle, a.phase);
        d = soft(d, room(a)[0] + room(b)[0] + 0.115);
        (one.at, one.turn) = (Some([-d / 2.0, -0.11 * ta.fear * k]), 0.0);
        (two.at, two.turn) = (Some([d / 2.0, -0.11 * tb.fear * k]), 0.0);
    } else if a.action.busy() || b.action.busy() {
        // one works, the other watches from where no tool reaches
        let both = a.action.busy() && b.action.busy();
        let (worker, other) = if a.action.busy() {
            (&mut one, &mut two)
        } else {
            (&mut two, &mut one)
        };
        let least = if matches!(worker.action, Action::Strike | Action::Defend) {
            0.95
        } else {
            0.72
        };
        let far = d.max(least);
        (worker.at, worker.turn) = (Some([-far / 2.0, 0.0]), 0.2);
        other.at = Some([far / 2.0, -0.08]);
        other.turn = if both { -0.2 } else { -1.1 };
    } else {
        let (wa, wb) = (facing(&ta, a, k), facing(&tb, b, k));
        d = soft(d, reach(a, wa) + reach(b, wb) + 0.035);
        d = soft(d, bow(a, wa) + bow(b, wb) + 0.215); // bowed heads need room as well
        (one.at, one.turn) = (Some([-d / 2.0, 0.0]), wa);
        (two.at, two.turn) = (Some([d / 2.0, 0.0]), -wb);
    }
    let with = |other: &Actor<'a>, bond, back| Partner {
        other: Box::new(other.clone()),
        bond,
        back,
        quiet: false,
    };
    let first = with(&two, bond, back);
    let second = with(&one, back, bond);
    one.partner = Some(first);
    two.partner = Some(second);
    [one, two]
}

// ---------------------------------------------------------------- what the body does toward the other
static CALM: Feelings = Feelings {
    anger: 0.0,
    fear: 0.0,
    sadness: 0.0,
    shame: 0.0,
    anxiety: 0.0,
    tired: 0.0,
    cold: 0.0,
    hungry: 0.0,
    wounds: Vec::new(),
};
/// Where the head is, roughly: from the action alone, so that it asks nothing of the other's feelings toward us.
fn head_of(who: &Actor) -> V3 {
    let plain = Actor {
        feel: &CALM,
        pace: None,
        ..who.clone()
    };
    let p = who.action.pose(who.phase, &plain, who.time());
    if p.lie.is_none() {
        return who.to_scene(skeleton(who, &p).j.head);
    }
    // of one who lies: near the ground, away from the hips
    let (m, lay) = (Body::new(who.person, who.style), p.lay());
    let head = Skeleton::new(&m, &p, &lay).j.head;
    let head = sub(head, mul(lay[1], m.hip_y));
    who.to_scene([head[0], m.h * 0.5, head[2]])
}
/// The other as they stand, without any touch; `alone`: without any thought of us.
fn posed(x: &Actor, clock: f64, alone: bool) -> Pose {
    let mut x = x.clone();
    if alone {
        x.partner = None;
    } else if let Some(p) = &mut x.partner {
        p.quiet = true;
    }
    x.pose(clock)
}
/// A thing done once in each spell: `share` is how much of the spell it lasts, `soft` the time to come and go.
fn spell(who: &Actor, channel: f64, clock: f64, every: f64, share: f64, soft: f64) -> f64 {
    let x = clock / every + (who.lot(channel, 0.0) + 1.0) * 3.0;
    let i = x.floor();
    let f = x - i;
    let r = soft / every;
    let s = (1.0 - share - r).max(0.0) * (who.lot(channel + 1.0, i) + 1.0) / 2.0;
    step(s, s + r, f) * (1.0 - step(s + share, s + share + r, f))
}

fn go(p: &mut Pose, n: usize, to: V3, t: f64) {
    if t > 0.0 {
        p.hand[n] = mixv(p.hand[n], to, t.min(1.0));
    }
}

/// The moment of one of two: who they are now, who they are as the scene has them, and the other.
struct Meeting<'a, 'b> {
    now: &'b Actor<'a>,
    you: Actor<'a>,
    s: Toward,
    k: f64,
    walks: bool,
    free: bool,
    /// The way to the other, across and to the front, in the figure's own space.
    dx: f64,
    dz: f64,
}
impl Meeting<'_, '_> {
    fn weigh(&self, x: f64) -> f64 {
        clamp(x * self.k, 0.0, 1.0)
    }
    /// The side of us that the other stands on, and the far one.
    fn near(&self) -> (usize, usize) {
        if self.dx > 0.0 {
            (L, R)
        } else {
            (R, L)
        }
    }
    fn side(&self) -> f64 {
        if self.dx > 0.0 {
            1.0
        } else {
            -1.0
        }
    }

    /// Known friends take on a little of each other's bearing, a moment later.
    fn mirror(&self, p: &mut Pose, clock: f64) {
        let by = 0.6 * step(0.2, 0.8, self.s.fam) * step(0.15, 0.7, self.s.like) * self.weigh(1.0);
        if by <= 0.0 || self.walks || !self.free || self.you.action.busy() {
            return;
        }
        let late = 1.3;
        let cycle = self.you.action.time() / tempo_of(&self.you);
        let q = posed(
            &self.you.when(self.you.time() - late / cycle),
            clock - late,
            true,
        );
        p.spine[2] -= by * q.spine[2];
        p.head[2] -= by * q.head[2];
        p.hip[0] -= by * 0.6 * q.hip[0];
        p.spine[0] += by * 0.5 * q.spine[0];
        go(p, L, q.hand[R], by * 0.6);
        go(p, R, q.hand[L], by * 0.6);
    }

    /// The weight drifts, and the trunk goes toward who is liked and away from who is feared; the chest is put forward
    /// in anger, drawn in by fear, a shoulder turned in a grudge.
    fn lean(&self, p: &mut Pose, clock: f64) {
        let (s, k, who) = (&self.s, self.k, self.now);
        let lean = k
            * (0.085 * s.like * (0.5 + 0.5 * s.fam) - 0.14 * s.fear + 0.055 * s.host
                - 0.035 * s.grudge
                - 0.02 * s.dislike)
            * if self.walks { 0.4 } else { 1.0 };
        let sec = clock + 17.0 * (who.lot(300.0, 0.0) + 1.0);
        p.spine[0] += lean * self.dz;
        p.spine[2] -= lean * self.dx;
        p.chest[0] += 0.4 * lean * self.dz;
        if !self.walks {
            let w = k.min(1.0);
            p.hip[0] += 0.25 * lean * self.dx + 0.022 * w * who.drift(301.0, sec / 4.3);
            p.hip[2] += 0.25 * lean * self.dz + 0.018 * w * who.drift(302.0, sec / 5.1);
            p.chest[1] += 0.06 * w * who.drift(303.0, sec / 3.7);
        }
        p.spine[0] += k * (-0.06 * s.host + 0.07 * s.fear);
        p.chest[0] += k * (-0.09 * s.host + 0.05 * s.fear);
        p.chest[1] -= k * self.side() * (0.2 * s.grudge * (1.0 - s.host) + 0.1 * s.fear);
        if !self.walks && self.free {
            // set to stand their ground
            let f = self.weigh(s.host);
            p.foot[L][0] += 0.09 * f;
            p.foot[R][0] += 0.09 * f;
            p.foot[L][2] += 0.1 * f;
            p.foot[R][2] -= 0.08 * f;
            p.hip[1] -= 0.025 * f;
        }
    }

    fn arms(&self, p: &mut Pose) {
        let (s, walks) = (&self.s, self.walks);
        let pace = if walks { 0.4 } else { 1.0 };
        let open = s.trust * (0.4 + 0.6 * s.like);
        let shut = s.doubt * (1.0 - s.host);
        let cross = s.grudge * (1.0 - s.host) * (1.0 - s.fear);
        for n in [L, R] {
            if !walks {
                go(p, n, [0.26, -0.86, 0.24], self.weigh(open) * 0.85);
            }
            go(p, n, [-0.12, -0.7, 0.36], self.weigh(shut) * pace);
        }
        let (near, off) = self.near();
        // one fist drawn up, the other elbow out
        go(p, off, [0.34, -0.8, 0.02], self.weigh(s.host) * pace);
        let fist = self.weigh(s.host) * if walks { 0.5 } else { 1.0 };
        go(p, near, [-0.08, -0.45, 0.46], fist);
        // crossed: the hands go forward first and only then across, so that they never dip into the trunk
        let c = self.weigh(cross) * if walks { 0.6 } else { 1.0 };
        let style = self.now.style;
        let build = style.shown(self.now.person.build, style.girth, Person::BUILD);
        let round = clamp((7.5 - style.heads) / 3.5, 0.0, 1.0);
        let deep = (0.068 * (1.0 + 0.12 * round) * build
            + 0.036 * (1.0 + 0.4 * round) * (0.55 + 0.45 * build) * style.limbs)
            / 0.32
            + 0.03;
        if c > 0.0 {
            for (n, y, z) in [(L, -0.36, deep), (R, -0.45, deep + 0.09)] {
                let h = p.hand[n];
                p.hand[n] = [
                    mix(h[0], -0.54, c * c),
                    mix(h[1], y, c),
                    mix(h[2], z.max(h[2]), (2.5 * c).min(1.0)),
                ];
            }
        }
        go(
            p,
            off,
            [-0.14, -0.66, 0.34],
            self.weigh(s.fear) * pace * 0.8,
        );
        let guard = self.weigh(s.fear) * if walks { 0.6 } else { 1.0 };
        go(p, near, [0.34 * self.dx.abs() - 0.1, -0.2, 0.62], guard);
    }

    /// Where the eyes go, and the head after them.
    fn gaze(&self, p: &mut Pose, clock: f64) {
        let (s, k, who) = (&self.s, self.k, self.now);
        let mut share = 0.24 + 0.58 * s.like + 0.1 * s.fam;
        share = mix(share, 0.12, s.dislike);
        share = mix(share, 0.14, s.grudge);
        share = mix(share, 0.18, s.fear);
        share = mix(share, 1.0, s.host);
        let see = spell(who, 310.0, clock, 5.6, share, 0.45).max(s.host * s.host);
        let shy = (s.fear.max(0.7 * s.grudge).max(0.5 * s.dislike) * (1.0 - s.host)).min(1.0);
        let seeing = self.weigh(see * (0.92 + 0.08 * s.like));
        let away = self.weigh((1.0 - see) * shy);
        let eye = who.from_scene(head_of(&self.you));
        let mine = who.from_scene(head_of(who));
        let v = sub(eye, mine);
        let past = s.scorn * (1.0 - s.host);
        let now =
            |p: &Pose, n: usize| p.pelvis[n] + p.spine[n] + p.chest[n] + p.neck[n] + p.head[n];
        let side = self.side();
        let wy = v[0].atan2(v[2]) + side * 0.5 * past * k.min(1.0);
        let wx = -v[1].atan2(v[0].hypot(v[2])) - 0.12 * past * k + 0.1 * s.host * k;
        let (cy, cx) = (now(p, 1), now(p, 0));
        let wrap = |a: f64| a - ROUND * (a / ROUND + 0.5).floor();
        let turn = wrap(wy - cy) * seeing + wrap(wy - side * 1.25 - cy) * away;
        let nod = (wx - cx) * seeing + (0.3 - cx) * away;
        // the neck goes 65 degrees and no further; the chest takes the rest
        let turn = clamp(turn, -2.0, 2.0);
        let rel = p.neck[1] + p.head[1] + turn * 0.82;
        let (most, knee) = (1.13, 0.85);
        let m = rel.abs();
        let held = if m < knee {
            rel
        } else {
            rel.signum() * (knee + (most - knee) * ((m - knee) / (most - knee)).tanh())
        };
        p.chest[1] += turn * 0.18 + 0.7 * (rel - held);
        p.spine[1] += 0.3 * (rel - held);
        p.head[1] += held - p.neck[1] - p.head[1];
        p.head[0] += clamp(nod, -0.45, 0.45);
        // a small bow of respect, and the nods of one who listens
        p.head[0] += k * 0.2 * s.respect * spell(who, 320.0, clock, 9.0, 0.14, 0.5);
        if self.you.talk && !who.talk {
            let on = spell(who, 330.0, clock, 4.1, 0.3, 0.25)
                * (1.0 - 0.8 * s.host.max(s.scorn).max(s.grudge));
            if on > 0.0 {
                p.head[0] += 0.13 * k.min(1.0) * on * (clock * 8.5).sin();
            }
        }
    }
}

/// What the other's presence does to a pose. `now` is this one with the time as the body keeps it, `given` as the
/// scene has them.
pub(super) fn bonded(p: &mut Pose, now: &Actor, given: &Actor, _beat: f64, clock: f64) {
    let k = now.style.bonds;
    let (Some(partner), Some(you)) = (&now.partner, given.other()) else {
        return;
    };
    if k <= 0.0 {
        return;
    }
    let walks = now.action.moves();
    let place = you.at.unwrap_or_default();
    let dir = now.from_scene([place[0], 0.0, place[1]]);
    let far = dir[0].hypot(dir[2]);
    let far = if far == 0.0 { 1.0 } else { far };
    let meeting = Meeting {
        now,
        s: toward(partner.bond),
        k,
        walks,
        free: !now.action.busy(),
        dx: dir[0] / far,
        dz: dir[2] / far,
        you,
    };
    // in step, and with steps of one length, so that both walk over one ground
    let you = &meeting.you;
    if walks && you.action.moves() && given.at.unwrap_or_default()[0] > place[0] {
        let long =
            |who: &Actor| stride_of(who) * Body::new(who.person, who.style).leg * who.person.size();
        let r = clamp(long(you) / long(now), 0.6, 1.6);
        let m = mix(1.0, r, meeting.weigh(1.0));
        for foot in &mut p.foot {
            foot[2] += foot[2] * (m - 1.0);
        }
    }
    meeting.mirror(p, clock);
    meeting.lean(p, clock);
    if meeting.free {
        meeting.arms(p);
    }
    meeting.gaze(p, clock);
    if !partner.quiet {
        if let Some((hand, at)) = touch(now, given, p, clock) {
            p.grip[hand] = Some(at);
        }
    }
}

// ---------------------------------------------------------------- a hand on the shoulder, a clasp of hands
// Both reckon the moment from the two gait numbers, the places and the clock, and so come to the same one.
const EVERY: f64 = 13.0;
struct Touch {
    /// How far along, 0 to 1.
    e: f64,
    clasp: bool,
    giver: bool,
}
fn moment(who: &Actor, clock: f64) -> Option<Touch> {
    let partner = who.partner.as_ref()?;
    let you = &*partner.other;
    let mut well = clamp(who.style.bonds, 0.0, 1.0);
    for s in [toward(partner.bond), toward(partner.back)] {
        well *= step(0.45, 0.7, s.like)
            * step(0.45, 0.7, s.trust)
            * (1.0 - step(0.05, 0.4, s.fear.max(s.host).max(s.grudge)));
    }
    if well <= 0.0 || who.action.busy() || you.action.busy() {
        return None;
    }
    let left = who.at.unwrap_or_default()[0] < you.at.unwrap_or_default()[0];
    let (first, second) = if left {
        (who.person, you.person)
    } else {
        (you.person, who.person)
    };
    let gait = first.gait * 1.31 + second.gait * 7.77;
    let lot = |channel: f64, n: f64| hash(gait * 1.713 + channel * 37.7 + n * 7.31) * 2.0 - 1.0;
    let x = clock / EVERY + (lot(340.0, 0.0) + 1.0) * 2.0;
    let i = x.floor();
    let sec = (x - i) * EVERY;
    if lot(341.0, i) > -0.4 {
        return None; // most spells pass without a touch
    }
    let from = 1.0 + (lot(342.0, i) + 1.0) * 2.5;
    let hold = 1.6 + (lot(343.0, i) + 1.0);
    let e = step(from, from + 0.8, sec) * (1.0 - step(from + 0.8 + hold, from + 1.6 + hold, sec));
    (e > 0.0).then(|| Touch {
        e: e * well,
        clasp: lot(344.0, i) > 0.0,
        giver: (lot(345.0, i) > 0.0) == left,
    })
}
/// Whether this moment of the two is one of closeness that `flow` must leave alone, and how far along it is.
pub(super) fn close_moment(who: &Actor, clock: f64) -> Option<f64> {
    moment(who, clock).map(|m| m.e)
}
/// The hand and the place it goes to, in the figure's own space.
fn touch(now: &Actor, given: &Actor, p: &Pose, clock: f64) -> Option<(usize, V3)> {
    let m = moment(now, clock)?;
    if !m.clasp && !m.giver {
        return None;
    }
    let (me, you) = (given, given.other()?);
    let mine = skeleton(me, &posed(me, clock, false));
    let theirs = skeleton(&you, &posed(&you, clock, false));
    let side_of = |x: &Actor, y: &Actor| {
        let at = y.at.unwrap_or_default();
        if x.from_scene([at[0], 0.0, at[1]])[0] > 0.0 {
            L
        } else {
            R
        }
    };
    let (n, yn) = (side_of(me, &you), side_of(&you, me));
    let s = me.to_scene(mine.j.shoulder[n]);
    let ys = you.to_scene(theirs.j.shoulder[yn]);
    let arm = 0.336 * mine.m.k;
    let ahead = |x: &Actor| app(&ry(x.turn), [0.0, 0.0, 1.0]);
    let goal = if m.clasp {
        // the hands meet between the two, low and a little to the front
        let mid = mixv(s, ys, 0.5);
        let front = unit(add(ahead(me), ahead(&you)));
        let meet = add(mid, add(mul(front, 0.07), [0.0, -0.17, 0.0]));
        sub(meet, mul(unit(sub(meet, s)), 0.02))
    } else {
        // on the upper arm, a little below the shoulder, on the side turned to us
        let bone = mixv(ys, you.to_scene(theirs.j.elbow[yn]), 0.22);
        let lift = add(mul(ahead(&you), 0.5), [0.0, 0.35, 0.0]);
        let out = unit(add(unit(sub(s, bone)), lift));
        let skin = add(bone, mul(out, 0.036 * theirs.m.thick));
        sub(skin, mul(unit(sub(skin, s)), 0.024))
    };
    let at = me.from_scene(goal);
    // out of reach: the hand stays where it would be
    let e = m.e * (1.0 - step(arm * 0.97, arm * 1.06, len(sub(goal, s))));
    // from where the hand would have been, along a way that rises a little on the way
    let mut would = p.clone();
    now.layered(&mut would, clock);
    let from = skeleton(me, &would).j.hand[n];
    let rise = if m.clasp { 0.012 } else { 0.035 } * (std::f64::consts::PI * e).sin();
    Some((n, add(mixv(from, at, e), [0.0, rise, 0.0])))
}
