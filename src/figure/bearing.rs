//! The layer of feeling over a pose: the stoop, the weight, the hands, the wounds and what each footfall does to them.
use super::actor::{Action, Actor};
use super::gait::pace_size;
use super::math::{add, clamp, mix, mixv, mul, step, ROUND, V3};
use super::person::WoundPart;
use super::pose::{Fingers, Pose, L, R, SIDE};
use super::state::{feelings_of, Felt};

/// A wish for a hand to be somewhere: the place, how strong, and how much of the arm's swing it keeps.
pub(super) type Wish = (V3, f64, f64);
/// A place that wins over every feeling: where, how much, and whether the hand rises out and forward on its way.
pub(super) type Hold = (V3, f64, bool);

/// Turns of the body, summed and then held within what a back and a neck can do.
#[derive(Default)]
pub(super) struct Turns {
    pub(super) spine: f64,
    pub(super) chest: f64,
    pub(super) neck: f64,
    pub(super) head: f64,
}
impl Turns {
    fn bow(&mut self, [spine, chest, neck, head]: [f64; 4], k: f64) {
        self.spine += spine * k;
        self.chest += chest * k;
        self.neck += neck * k;
        self.head += head * k;
    }
}

/// All that feeling and wounds add to one pose, gathered before it is put together.
pub(super) struct Feeling<'a, 'b> {
    pub(super) who: &'b Actor<'a>,
    pub(super) a: Felt,
    pub(super) beat: f64,
    pub(super) sec: f64,
    pub(super) moving: bool,
    pub(super) busy: bool,
    pub(super) run: bool,
    pub(super) turns: Turns,
    pub(super) hip: V3,
    pub(super) wide: f64,
    pub(super) toes: f64,
    pub(super) wishes: [Vec<Wish>; 2],
    pub(super) hold: [Option<Hold>; 2],
    /// The weight thrown on a hurt leg, and the side of that leg.
    pub(super) flung: Option<(f64, usize)>,
}

/// Adds what is felt and suffered to a pose; `clock` runs in seconds.
pub fn felt(p: &mut Pose, who: &Actor, beat: f64, clock: f64) {
    let Some(a) = feelings_of(who) else { return };
    let mut f = Feeling {
        who,
        beat,
        sec: clock + 40.0 * (who.lot(200.0, 0.0) + 1.0),
        moving: who.action.moves(),
        busy: who.action.busy(),
        run: who.action == Action::Run,
        turns: Turns::default(),
        hip: [0.0; 3],
        wide: 0.0,
        toes: 0.0,
        wishes: [Vec::new(), Vec::new()],
        hold: [None; 2],
        flung: None,
        a,
    };
    f.bearing();
    f.head(p);
    f.weight(p);
    if !f.moving && !f.busy {
        f.anger(p);
        f.sigh(p);
    }
    let swing = [p.hand[L][2] - 0.1, p.hand[R][2] - 0.1];
    f.hands();
    f.shoulders(p);
    f.wounds(p);
    f.join_hands(p, swing);
    f.footfalls(p);
    f.finish(p);
}

impl Feeling<'_, '_> {
    fn lot(&self, channel: f64) -> f64 {
        self.who.lot(channel, 0.0)
    }
    fn sign(&self, channel: f64) -> f64 {
        if self.lot(channel) > 0.0 {
            1.0
        } else {
            -1.0
        }
    }
    fn drift(&self, channel: f64, rate: f64) -> f64 {
        self.who.drift(channel, self.sec * rate)
    }

    /// The stoop, the sink, the width of the stance.
    fn bearing(&mut self) {
        let a = &self.a;
        let t = &mut self.turns;
        t.bow([-0.07, -0.13, 0.26, 0.04], a.anger);
        t.bow([-0.17, -0.07, 0.3, -0.08], a.fear);
        t.bow([0.09, 0.2, 0.2, 0.1], a.sadness);
        if self.moving {
            t.bow([0.0, 0.02, 0.06, 0.14], a.sadness);
        }
        t.bow([0.06, 0.12, 0.34, 0.38], a.shame);
        t.bow([0.05, 0.04, 0.1, -0.04], a.anxiety);
        t.bow([0.29, 0.16, 0.14, -0.2], a.tired);
        t.bow([0.1, 0.17, 0.3, -0.08], a.cold);
        t.bow([0.23, 0.1, -0.02, -0.05], a.hungry);
        self.hip = [
            0.0,
            -0.012 * a.anger
                - 0.085 * a.fear
                - 0.022 * a.sadness
                - 0.018 * a.shame
                - 0.075 * a.tired
                - 0.045 * a.cold
                - 0.02 * a.hungry,
            -0.07 * a.fear - 0.02 * a.shame,
        ];
        let narrow = if self.moving { 0.022 * a.sadness } else { 0.0 };
        self.wide = 0.14 * a.anger + 0.035 * a.fear - 0.028 * a.shame - 0.035 * a.cold
            + 0.05 * a.tired
            - 0.012 * a.sadness
            - narrow;
        self.toes = 0.12 * a.anger - 0.3 * a.shame - 0.12 * a.fear - 0.1 * a.cold + 0.14 * a.tired;
    }

    /// The head that will not turn, or will not stop turning, and the nod of the weary.
    fn head(&mut self, p: &mut Pose) {
        let (who, sec, moving) = (self.who, self.sec, self.moving);
        let (fear, shame, sad, worry) = (self.a.fear, self.a.shame, self.a.sadness, self.a.anxiety);
        if !self.busy {
            let angry = self.a.anger.min(1.0);
            p.head[1] *= 1.0 - 0.85 * angry;
            p.chest[1] *= 1.0 - 0.5 * angry;
            p.head[1] *= 1.0 - 0.6 * sad.min(1.0);
        }
        let (glance, rate, share) = if moving {
            (1.15, 2.3, 0.22)
        } else {
            (0.9, 1.5, 0.3)
        };
        let ashamed = if self.busy { 0.15 } else { 0.62 };
        p.head[1] += glance * fear * who.stay(202.0, sec * rate, share)
            + 0.45 * worry * who.stay(203.0, sec * 1.15, 0.3)
            + ashamed * shame * self.sign(204.0);
        p.head[2] += 0.14 * sad * self.sign(205.0) + 0.1 * shame;
        p.chest[1] += 0.12 * fear * who.stay(202.0, sec * 1.5 - 0.15, 0.4);
        let tired = self.a.tired;
        if tired != 0.0 {
            let x = sec / 4.3 + 0.09 * self.drift(206.0, 0.2);
            let f = x - x.floor();
            let nod = step(0.05, 0.72, f) * (1.0 - step(0.74, 0.94, f));
            self.turns.neck += 0.2 * tired * nod;
            self.turns.head += 0.4 * tired * nod;
            let to = if who.lot(207.0, x.floor()) > 0.0 {
                1.0
            } else {
                -1.0
            };
            p.head[2] += 0.12 * tired * nod * to;
        }
    }

    /// Where the weight goes: worry, weariness, the cold.
    fn weight(&mut self, p: &mut Pose) {
        let standing = !self.moving && !self.busy;
        let worry = self.a.anxiety;
        if worry != 0.0 {
            self.hip[0] += 0.042 * worry * self.drift(208.0, 1.6);
            p.spine[2] += 0.035 * worry * self.drift(209.0, 1.3);
            if standing {
                p.pelvis[1] += 0.1 * worry * self.drift(210.0, 0.9);
            }
        }
        // the weary stand on one leg and hang to that side
        let tired = self.a.tired;
        if tired != 0.0 && standing {
            let s = self.sign(218.0);
            self.hip[0] += 0.05 * s * tired;
            p.spine[2] += 0.05 * s * tired;
            p.pelvis[2] -= 0.04 * s * tired;
            p.head[2] += 0.08 * s * tired;
        }
        if self.a.cold != 0.0 {
            self.shiver(p);
        }
    }

    fn shiver(&mut self, p: &mut Pose) {
        let (who, sec, cold) = (self.who, self.sec, self.a.cold.min(1.0));
        let q = cold * (1.0 + 0.5 * self.drift(211.0, 2.3));
        p.chest[2] += 0.018 * q * (sec * 47.0).sin();
        p.head[2] += 0.022 * q * (sec * 53.0 + 1.0).sin();
        self.hip[0] += 0.006 * q * (sec * 44.0).sin();
        if self.moving || self.busy {
            return;
        }
        // now and then a foot is stamped
        let x = sec * (1.25 + 0.2 * self.lot(212.0)) + self.lot(221.0);
        let i = x.floor();
        let up = if who.lot(212.0, i) < 0.5 {
            (std::f64::consts::PI * step(0.2, 0.8, x - i)).sin() * cold
        } else {
            0.0
        };
        let (foot, lean) = if i % 2.0 != 0.0 {
            (L, -0.04)
        } else {
            (R, 0.04)
        };
        p.foot[foot][1] += 0.17 * up;
        p.foot[foot][3] += 0.3 * up;
        self.hip[0] += lean * up;
        self.hip[1] -= 0.012 * up;
    }

    /// Rage throws its weight from foot to foot, clenches and pushes the chin out.
    fn anger(&mut self, p: &mut Pose) {
        if self.a.anger == 0.0 {
            return;
        }
        let (who, sec, k) = (self.who, self.sec, self.a.anger.min(1.0));
        let s = who.stay(219.0, sec * (1.15 + 0.15 * self.lot(222.0)), 0.4);
        self.hip[0] += 0.125 * k * s;
        p.pelvis[2] -= 0.06 * k * s;
        p.spine[2] += 0.07 * k * s;
        p.pelvis[1] += 0.16 * k * who.stay(220.0, sec * 0.8, 0.3);
        self.turns.neck += 0.16 * k;
        self.turns.head -= 0.2 * k;
        self.hip[1] -= 0.012 * k * s.abs();
        let fist = |channel, rate| {
            let to = clamp(0.62 + 1.3 * who.stay(channel, sec * rate, 0.35), 0.1, 1.0);
            Some(Fingers::Curl(mix(0.2, to, k)))
        };
        p.fingers = [fist(223.0, 1.7), fist(224.0, 1.6)];
    }

    /// Sorrow sighs.
    fn sigh(&mut self, p: &mut Pose) {
        if self.a.sadness == 0.0 {
            return;
        }
        let (who, sec, k) = (self.who, self.sec, self.a.sadness.min(1.0));
        let x = sec / (5.4 + 1.3 * self.lot(225.0)) + self.lot(226.0);
        let f = x - x.floor();
        let up = step(0.02, 0.2, f) * (1.0 - step(0.24, 0.36, f));
        let fall = step(0.24, 0.36, f) * (1.0 - step(0.5, 0.8, f));
        for shoulder in &mut p.shoulder {
            *shoulder = [
                shoulder[0] + (0.13 * up - 0.04 * fall) * k,
                shoulder[1] - 0.03 * up * k,
            ];
        }
        self.turns.chest -= 0.16 * up * k - 0.07 * fall * k;
        self.turns.head += (0.16 * fall - 0.14 * up) * k;
        self.turns.spine += 0.04 * fall * k;
        self.hip[1] += (0.008 * up - 0.012 * fall) * k;
        self.hip[0] += 0.03 * k * who.stay(227.0, sec * 0.3, 0.5);
    }

    /// A busy right hand keeps to its work; a busy left one and a runner's give less way.
    pub(super) fn want(&mut self, n: usize, at: V3, k: f64, keep: f64) {
        if k > 0.0 && !(self.busy && n == R) {
            let way = if self.busy {
                0.25
            } else if self.run {
                0.55
            } else {
                1.0
            };
            self.wishes[n].push((at, k.min(1.0) * way, keep));
        }
    }
    fn both(&mut self, at: V3, k: f64, keep: f64) {
        self.want(L, at, k, keep);
        self.want(R, at, k, keep);
    }
    /// Arms that hang go down, not along a bent chest.
    fn lean(&self) -> f64 {
        clamp(self.turns.spine + self.turns.chest, -0.3, 0.6)
    }

    /// Where each feeling would have the hands; they meet at the weighted middle.
    fn hands(&mut self) {
        let (sec, moving) = (self.sec, self.moving);
        let (anger, sad, tired) = (self.a.anger, self.a.sadness, self.a.tired);
        let angry = if moving {
            ([0.24, -0.97, 0.06], 0.8, 1.3)
        } else {
            ([0.4, -0.86, 0.08], 0.92, 0.3)
        };
        self.both(angry.0, angry.1 * anger, angry.2);
        self.both([0.08, -0.98, 0.04 + 0.9 * self.lean()], 0.9 * sad, 0.12);
        self.both([0.12, -0.96, 0.02 + 0.9 * self.lean()], 0.85 * tired, 0.6);
        let fear = self.a.fear;
        if fear != 0.0 {
            let q = 0.012 * (sec * 17.0).sin() * fear;
            self.want(R, [-0.13, -0.36 + q, 0.53], 0.95 * fear, 0.1);
            self.want(L, [-0.1, -0.46 - q, 0.52], 0.95 * fear, 0.1);
        }
        let shame = self.a.shame;
        self.want(R, [-0.02, -0.89, 0.44], 0.95 * shame, 0.06);
        self.want(L, [-0.04, -0.86, 0.46], 0.95 * shame, 0.06);
        self.wringing();
        let cold = self.a.cold;
        if cold != 0.0 {
            let rub = 0.085
                * (sec * (9.0 + self.lot(215.0))).sin()
                * step(-0.5, 0.0, self.drift(215.0, 0.4));
            self.want(R, [-0.3, -0.16 + rub, 0.55], 1.6 * cold, 0.0);
            self.want(L, [-0.25, -0.4 - rub, 0.52], 1.6 * cold, 0.0);
        }
        self.hunger();
    }
    /// Worried hands work at each other.
    fn wringing(&mut self) {
        let worry = self.a.anxiety;
        if worry == 0.0 {
            return;
        }
        let on =
            (worry * 1.25).min(1.0) * step(-0.6, 0.3, self.drift(213.0, 0.3) + 0.5 * (worry - 0.6));
        let r = self.sec * 5.5 + self.drift(214.0, 1.0);
        let (s, c) = r.sin_cos();
        self.want(R, [-0.24 + 0.04 * s, -0.45 + 0.04 * c, 0.58], on, 0.1);
        self.want(L, [-0.24 - 0.04 * s, -0.53 - 0.04 * c, 0.53], on, 0.1);
    }
    /// A hand on the hungry belly.
    fn hunger(&mut self) {
        let hungry = self.a.hungry;
        if hungry == 0.0 {
            return;
        }
        let (n, other) = if self.lot(216.0) > 0.0 {
            (L, R)
        } else {
            (R, L)
        };
        let on = step(-0.8, -0.35, self.drift(217.0, 0.33) + 0.6 * (hungry - 0.6));
        let (s, c) = (self.sec * 3.1).sin_cos();
        let belly = [-0.14 + 0.03 * s, -0.63 + 0.03 * c, 0.65];
        self.want(n, belly, (hungry * 1.2).min(1.0) * on * 1.3, 0.0);
        self.want(other, [0.3, -0.89, 0.18], 0.8 * hungry * on, 0.6);
    }
    /// Shame holds the elbows out, clear of the sides.
    fn shoulders(&mut self, p: &mut Pose) {
        let shame = self.a.shame;
        if shame != 0.0 && !self.busy {
            for shoulder in &mut p.shoulder {
                *shoulder = [shoulder[0] + 0.09 * shame, shoulder[1] + 0.03 * shame];
            }
        }
    }

    fn join_hands(&self, p: &mut Pose, swing: [f64; 2]) {
        for n in [L, R] {
            let (mut sum, mut rest, mut keep, mut at) = (0.0, 1.0, 0.0, [0.0; 3]);
            for &(to, k, kp) in &self.wishes[n] {
                sum += k;
                rest *= 1.0 - k;
                at = add(at, mul(to, k));
                keep += kp * k;
            }
            let base = p.hand[n];
            let mut out = base;
            if sum > 0.0 {
                at = mul(at, 1.0 / sum);
                at[2] += swing[n] * keep / sum;
                let k = 1.0 - rest;
                out = mixv(base, at, k);
                // out in front on the way across
                out[2] += 0.16
                    * (std::f64::consts::PI * k).sin()
                    * clamp((base[0] - at[0]) * 2.0, 0.0, 1.0);
            }
            if let Some((to, k, up)) = self.hold[n] {
                out = mixv(out, to, k);
                let arc = (std::f64::consts::PI * k).sin();
                if up {
                    out[0] += 0.38 * arc;
                    out[2] += 0.1 * arc;
                } else {
                    out[2] += 0.14 * arc;
                }
            }
            p.hand[n] = out;
        }
    }

    /// Every footfall is felt: arms held to the breast jolt, the weary drop onto each foot and their loose arms swing
    /// late; and the arm on the sound side flies out to keep the balance as a bad step lands.
    fn footfalls(&mut self, p: &mut Pose) {
        let arm = self.a.wound(WoundPart::Arm);
        if let Some((flung, leg)) = self.flung.filter(|f| f.0 != 0.0) {
            let n = 1 - leg;
            if !self.busy && !arm.is_some_and(|a| a.side != leg) {
                p.hand[n][0] += 0.17 * flung;
                p.hand[n][1] += 0.085 * flung;
                p.hand[n][2] += 0.03 * flung;
            }
        }
        if !self.moving {
            return;
        }
        let size = pace_size(self.who, self.beat);
        let j = (2.0 * ROUND * (self.beat - 0.09)).cos().max(0.0).powi(2) * size;
        let (tired, a) = (self.a.tired, &self.a);
        let held = (a.fear + a.shame + a.cold).min(1.0);
        let late = (ROUND * (self.beat - 0.2)).cos() * size;
        self.hip[1] -= 0.055 * tired * j;
        self.turns.head += 0.11 * tired * j;
        self.turns.spine += 0.04 * tired * j;
        if !self.busy {
            for n in [L, R] {
                let s = SIDE[n];
                p.hand[n][1] -= 0.15 * held * j + 0.07 * tired * j;
                p.hand[n][2] +=
                    0.1 * held * j - s * 0.07 * held * late + s * 0.2 * tired.min(1.0) * late;
            }
        }
        for shoulder in &mut p.shoulder {
            *shoulder = [
                shoulder[0] + 0.09 * held * j - 0.03 * tired.min(1.0),
                shoulder[1],
            ];
        }
    }

    fn finish(&self, p: &mut Pose) {
        let a = &self.a;
        let arm = a.wound(WoundPart::Arm);
        // a walking arm that is angry, sad or ashamed swings less even where nothing else moves it
        if self.moving {
            let k = 1.0 - clamp(0.65 * a.sadness + 0.2 * a.shame + 0.2 * a.fear, 0.0, 0.75);
            for n in [L, R] {
                // the hurt arm has its own place already and is not held back here
                let hurt = arm.is_some_and(|w| w.side == n);
                let by = if hurt {
                    1.0
                } else {
                    mix(1.0, k, if self.run { 0.5 } else { 1.0 })
                };
                p.hand[n][2] = 0.1 + (p.hand[n][2] - 0.1) * by;
            }
        }
        // a hand that crosses the body goes in front of it, never through
        if !self.busy {
            for q in &mut p.hand {
                let across = step(0.02, 0.22, -q[0])
                    * step(-1.02, -0.85, q[1])
                    * (1.0 - step(0.3, 0.45, q[1]));
                q[2] = mix(q[2], q[2].max(0.5), across);
            }
        }
        self.put_together(p);
        let wide = lim(self.wide, -0.045, 0.14);
        let drag = clamp(
            0.8 * a.tired + 0.25 * a.sadness + 0.2 * a.hungry + 0.15 * a.cold,
            0.0,
            0.8,
        );
        for foot in &mut p.foot {
            foot[0] += wide;
            if self.moving {
                foot[1] *= 1.0 - drag;
            }
        }
        for toe in &mut p.toes {
            *toe += self.toes;
        }
        if self.moving {
            // anger treads hard, sorrow and weariness have no spring
            let w = |x: f64| x.min(1.0);
            p.spring = 1.0 + 0.6 * w(a.anger) - 0.45 * w(a.sadness) + 0.25 * w(a.tired)
                - 0.3 * w(a.fear)
                - 0.3 * w(a.cold);
            // anger swings straight arms with clenched fists
            if a.anger != 0.0 && !self.busy {
                for fingers in &mut p.fingers {
                    if let Some(Fingers::Curl(c)) = *fingers {
                        *fingers = Some(Fingers::Curl(mix(c, 0.95, w(a.anger))));
                    }
                }
            }
        }
    }

    /// The turns and the shift of the hips, all together still no doubling up.
    fn put_together(&self, p: &mut Pose) {
        let t = &self.turns;
        let sum = lim(t.spine, -0.24, 0.46);
        let chest = lim(t.chest, -0.22, 0.38);
        let neck = lim(t.neck, -0.25, 0.55);
        let head = lim(t.head, -0.35, 0.6);
        let over = sum + chest + neck + head;
        let room = if over > 0.8 {
            (0.8 + 0.5 * ((over - 0.8) / 0.5).tanh() - sum - chest) / (neck + head)
        } else {
            1.0
        };
        p.spine[0] += sum;
        p.chest[0] += chest;
        p.neck[0] += neck * room;
        p.head[0] += head * room;
        p.hip[0] += self.hip[0];
        p.hip[1] += lim(self.hip[1], -0.13, 0.02) * if self.moving { 0.7 } else { 1.0 };
        p.hip[2] += self.hip[2] - 0.05 * clamp(sum, 0.0, 0.5); // a bent back pushes the seat behind
    }
}

/// Held softly within `lo` (below 0) and `hi`.
fn lim(x: f64, lo: f64, hi: f64) -> f64 {
    if x < 0.0 {
        lo * (x / lo).tanh()
    } else {
        hi * (x / hi).tanh()
    }
}
