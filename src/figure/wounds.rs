//! What wounds do to a body: the limp and the flung arm, the hands that go to the sore place.
use super::bearing::Feeling;
use super::gait::pace_size;
use super::leg::gait_leg;
use super::math::{mix, mixv, step, ROUND};
use super::person::{Over, WoundPart};
use super::pose::Pose;
use super::state::{mood_of, Hurt};

impl Feeling<'_, '_> {
    /// What the wounds add: each part has its own way.
    pub(super) fn wounds(&mut self, p: &mut Pose) {
        let arm = self.a.wound(WoundPart::Arm);
        if let Some(leg) = self.a.wound(WoundPart::Leg) {
            self.hurt_leg(p, leg);
        }
        if let Some(arm) = arm {
            self.hurt_arm(p, arm);
        }
        if let Some(body) = self.a.wound(WoundPart::Body) {
            self.hurt_body(p, body, arm);
        }
        for (part, face) in [(WoundPart::Head, false), (WoundPart::Face, true)] {
            if let Some(wound) = self.a.wound(part) {
                self.hurt_head(p, wound, face, arm);
            }
        }
    }

    fn hurt_leg(&mut self, p: &mut Pose, leg: Hurt) {
        let (d, s, n) = (leg.depth, leg.away(), leg.side);
        if self.moving {
            // the weight on it, as a smooth swell round the middle of its short time down; the step itself is shorter
            // from the start (`mood_of`)
            let l = gait_leg(self.who.action, n, self.beat, mood_of(self.who).as_ref());
            let size = pace_size(self.who, self.beat);
            let load = ((1.0 + (ROUND * (l.u - l.duty / 2.0)).cos()) / 2.0).powi(3)
                * size
                * if self.run { 0.6 } else { 1.0 };
            // the body drops onto the hurt leg and the trunk is thrown over it, to take the weight off the hip
            self.hip[1] -= 0.064 * d * load;
            self.hip[0] -= s * 0.038 * d * load;
            self.turns.spine += 0.11 * d * load;
            self.turns.head += 0.05 * d * load;
            p.spine[2] += s * 0.22 * d * load;
            p.head[2] -= s * 0.09 * d * load;
            let cloak = if self.who.person.over == Over::Cloak {
                0.3 // a cloak holds the arm in
            } else {
                1.0
            };
            self.flung = Some((load * d * size * cloak, n));
        } else {
            self.hip[0] += s * 0.045 * d;
            self.hip[1] -= 0.007 * d;
            p.foot[n][0] += 0.028 * d;
            if !self.busy {
                p.foot[n][2] += 0.075 * d;
                p.foot[n][3] += 0.13 * d;
                p.foot[n][1] += 0.006 * d;
            }
        }
        p.pelvis[2] += s * 0.035 * d;
        p.spine[2] -= s * 0.04 * d;
        p.head[2] += s * 0.025 * d;
        if !self.busy && d > 1.5 {
            // the hand on the hurt side is the free one
            self.want(n, [0.06, -0.86, 0.22], (d - 1.0) * 0.4, 0.0);
            self.want(1 - n, [0.45, -0.8, 0.1], (d - 1.0) * 0.3, 0.4);
        }
    }

    fn hurt_arm(&mut self, p: &mut Pose, arm: Hurt) {
        let (d, s, n) = (arm.depth, arm.away(), arm.side);
        if self.busy {
            p.hand[n][1] -= 0.06 * d;
            p.hand[n][2] -= 0.035 * d;
        } else {
            let at = [-0.24, -0.73 + 0.055 * d, 0.53 + 0.012 * d];
            self.hold[n] = Some((at, (0.45 + 0.2 * d).min(1.0), false));
            if d > 1.5 {
                // badly hurt, the other hand bears it up
                self.want(1 - n, [-0.23, -0.8, 0.5], (d - 1.5) * 0.7, 0.0);
            }
        }
        self.turns.spine += 0.035 * d;
        self.turns.head += 0.04 * d;
        p.spine[2] += s * 0.03 * d;
        p.head[1] -= s * 0.07 * d;
    }

    fn hurt_body(&mut self, p: &mut Pose, body: Hurt, arm: Option<Hurt>) {
        let (d, s, side) = (body.depth, body.away(), body.side);
        let n = if arm.is_some_and(|a| a.side == side) {
            1 - side
        } else {
            side
        };
        self.turns.spine += 0.07 * d;
        self.turns.chest += 0.045 * d;
        self.turns.head += 0.03 * d;
        self.hip[1] -= 0.012 * d;
        p.spine[2] += s * 0.085 * d;
        p.chest[2] += s * 0.04 * d;
        p.neck[2] -= s * 0.06 * d;
        if !self.busy {
            let at = if n == side {
                [-0.1, -0.6, 0.42]
            } else {
                [-0.66, -0.57, 0.5]
            };
            self.hold[n] = Some((at, (0.4 + 0.22 * d).min(1.0), false));
        }
    }

    /// The hand goes to the place, stays a while and comes back; never aimed straight against the elbow's lean, or it
    /// flips over.
    fn hurt_head(&mut self, p: &mut Pose, wound: Hurt, face: bool, arm: Option<Hurt>) {
        let (d, s) = (wound.depth, wound.away());
        let mut n = wound.side;
        p.head[2] += s * 0.09 * d;
        p.head[1] *= 1.0 - 0.2 * d;
        self.turns.neck += 0.05 * d;
        self.turns.head += 0.05 * d;
        if arm.is_some_and(|a| a.side == n) {
            n = 1 - n;
        }
        let x = self.sec / (7.4 - 0.9 * d) + if face { 0.5 } else { 0.0 };
        let f = x - x.floor();
        let on = step(0.02, 0.28, f) * (1.0 - step(0.34 + 0.1 * d, 0.62 + 0.1 * d, f));
        if self.busy || on <= 0.0 {
            return;
        }
        let own = n == wound.side;
        let at = if face {
            [
                if own { 0.0 } else { -0.52 },
                0.46,
                if own { 0.22 } else { 0.3 },
            ]
        } else {
            [
                if own { 0.06 } else { -0.62 },
                0.54,
                if own { 0.1 } else { 0.3 },
            ]
        };
        if self.hold[n].is_none() || on > 0.001 {
            self.hold[n] = Some(match self.hold[n] {
                Some((from, k, _)) => (mixv(from, at, on), mix(k, 1.0, on), true),
                None => (at, on, true),
            });
        }
        self.turns.head += 0.1 * on * (d / 3.0);
        p.head[2] += s * 0.08 * on;
    }
}
