//! From a moment to a pose: the action itself, then all that a living body adds to it, layer by layer.
use super::actor::{Action, Actor};
use super::math::mixv;
use super::pass::pass_over;
use super::person::{Held, WoundPart};
use super::pose::{Pose, Stance, L, R};
use super::{flow, gait, pair, plight, sit, state, work};

impl Action {
    /// How long a cycle takes at an even pace, in seconds.
    pub fn time(self) -> f64 {
        match self {
            Action::Idle => flow::STAND_TIME,
            Action::Walk | Action::Run => gait::time(self),
            _ if self.befalls() => plight::time(self),
            _ => work::time(self),
        }
    }
    /// The body goes over the ground.
    pub fn moves(self) -> bool {
        matches!(self, Action::Walk | Action::Run | Action::Haul)
    }
    /// The hands are busy.
    pub fn busy(self) -> bool {
        use Action::{Death, Hit, Idle, Listen, Run, Sleep, Stunned, Walk};
        !matches!(
            self,
            Idle | Walk | Run | Listen | Hit | Stunned | Sleep | Death
        )
    }
    /// A work with a place where it is done, unlike a blow with a sword.
    pub fn works(self) -> bool {
        self.busy() && !matches!(self, Action::Strike | Action::Defend | Action::Serve)
    }
    /// The body is on the ground.
    pub fn lies(self) -> bool {
        matches!(self, Action::Sleep | Action::Death)
    }
    /// It moves the whole body itself, without the small habits of one who waits.
    pub fn takes_all(self) -> bool {
        self.lies() || matches!(self, Action::Hit | Action::Stunned)
    }
    fn befalls(self) -> bool {
        self.takes_all() || matches!(self, Action::Listen | Action::Defend)
    }

    /// The bare action at a phase; `beat` is the time in cycles.
    pub(super) fn pose(self, phase: f64, who: &Actor, beat: f64) -> Pose {
        match self {
            Action::Idle => flow::stand(phase, who, beat),
            Action::Walk | Action::Run => gait::pose(self, phase, who, beat),
            _ if self.befalls() => plight::pose(self, phase, who, beat),
            _ => work::pose(self, phase, who, beat),
        }
    }
}

impl Actor<'_> {
    /// All but the last layer. `steps`: false leaves out the placing of a walker's legs, which is dear, for the
    /// moments that [`flow`] looks at, where only the upper body counts.
    pub(super) fn plain_pose(&self, clock: f64, steps: bool) -> Pose {
        let beat = gait::beat_of(self, self.time());
        let now = Actor {
            phase: beat - beat.floor(),
            ..self.clone()
        };
        let mut p = self.action.pose(now.phase, &now, beat);
        if self.action.lies() {
            // the load has been put down, and nothing is left of what was felt but the breath
            p.work.get_or_insert_with(Default::default).laid = Some(1.0);
            return p;
        }
        if !self.action.busy() {
            p.stance = Stance::of(&now);
        }
        flow::livened(&mut p, &now, beat, clock);
        state::felt(&mut p, &now, beat, clock);
        if now.partner.is_some() {
            pair::bonded(&mut p, &now, self, beat, clock);
        }
        if steps || !self.action.moves() {
            now.layered(&mut p, clock);
        } else {
            let swing = self.style.swing * now.manner().swing;
            for hand in &mut p.hand {
                hand[2] = 0.1 + (hand[2] - 0.1) * swing;
            }
        }
        work::worked(&mut p, &now, beat, clock);
        now.holding(&mut p);
        p
    }

    /// How the body stands at this moment; `clock` runs in seconds and drives what does not follow the steps.
    pub fn pose(&self, clock: f64) -> Pose {
        let mut p = self.posed(clock);
        if let Some(seat) = self
            .seat
            .filter(|_| !self.action.moves() && !self.action.lies())
        {
            sit::seated(&mut p, self, &seat);
        }
        p
    }

    fn posed(&self, clock: f64) -> Pose {
        if let Some(from) = &self.from {
            let now = Actor {
                from: None,
                seat: None,
                ..self.clone()
            };
            let (old, new) = (from.was.pose(clock), now.pose(clock));
            return pass_over(&now, &from.was, clock, &old, &new, from.share);
        }
        let mut p = self.plain_pose(clock, true);
        if self.style.flow > 0.0 && !self.action.lies() {
            flow::flow(&mut p, self, clock);
        }
        p
    }

    /// The same person some seconds later, or before.
    pub fn after(&self, seconds: f64) -> Self {
        self.when(self.time() + seconds * gait::tempo_of(self) / self.action.time())
    }

    /// How the right hand carries what a person has about them.
    fn holding(&self, p: &mut Pose) {
        if self.action.busy() || self.seat.is_some() || self.person.held == Held::None {
            return;
        }
        // a long thing is kept still beside the body while the other arm swings
        let (tool, hand) = match self.person.held {
            Held::Spear => ([0.1, 1.0, 0.1], Some([0.2, -0.74, 0.36])),
            Held::Bow => ([0.12, 1.0, 0.16], Some([0.24, -0.78, 0.34])),
            _ => ([0.06, -0.3, 0.95], None),
        };
        p.tool = tool;
        if let Some(hand) = hand {
            p.hand[R] = mixv(p.hand[R], hand, 0.85);
        }
    }

    pub(super) fn layered(&self, p: &mut Pose, clock: f64) {
        if self.action.moves() {
            gait::strode(p, self);
        }
        if !self.talk {
            return;
        }
        let (a, r) = (clock * 3.1, self.style.vary);
        if !self.action.busy() {
            // the hand that hurts less speaks
            let sore = |right: bool| {
                let on = self
                    .feel
                    .wounds
                    .iter()
                    .filter(|w| w.part == WoundPart::Arm && w.right == right);
                on.map(|w| w.depth).max().unwrap_or(0)
            };
            let full = self.person.held != Held::None;
            let hand = if full || sore(true) > sore(false) {
                L
            } else {
                R
            };
            let to = [
                0.12 + 0.12 * a.sin() + 0.08 * r * self.drift(90.0, clock * 0.9),
                -0.42 + 0.1 * (a * 1.7).sin() + 0.12 * r * self.drift(91.0, clock * 0.7),
                0.62,
            ];
            p.hand[hand] = mixv(p.hand[hand], to, 0.9);
        }
        p.head[0] += 0.05 * (a * 1.3).sin();
        p.head[1] += 0.07 * (a * 0.7).sin();
    }
}
