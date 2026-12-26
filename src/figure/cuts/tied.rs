//! Hair that is tied: tails, knots and plaits.
#![allow(unused_imports)]
use super::{locks, roots};
use crate::figure::hairdo::{Ends, Front, Hairdo, Run, Shave, Tie};
use crate::figure::person::Cut;
use Run::{Back, Centre, Down, Forward, Side};

/// The measures of a cut of this family; none for a cut of another.
pub(super) const fn row(cut: Cut) -> Option<Hairdo> {
    Some(match cut {
        Cut::Ponytail => Hairdo {
            front: Front::Curtains,
            tie: Tie::Tail,
            tie_at: 6.0,
            tail: 0.9,
            ..locks([44.0, 6.0, -28.0], Back, 0.62, 0.036, 0.03)
        },
        Cut::Bun => Hairdo {
            tie: Tie::Bun,
            tie_at: 48.0,
            ..locks([43.0, 6.0, -28.0], Back, 0.55, 0.036, 0.03)
        },
        Cut::HalfUp => Hairdo {
            fall: 0.6,
            tie: Tie::HalfTail,
            tie_at: 22.0,
            tail: 0.85,
            thick: 0.7,
            ..locks([43.0, 4.0, -28.0], Back, 1.45, 0.04, 0.05)
        },
        Cut::HighTail => Hairdo {
            front: Front::Curtains,
            tie: Tie::Tail,
            tie_at: 45.0,
            tail: 1.0,
            thick: 1.2,
            ..locks([44.0, 8.0, -24.0], Back, 0.55, 0.036, 0.02)
        },
        Cut::Braid => Hairdo {
            tie: Tie::Plait,
            tie_at: -6.0,
            tail: 1.35,
            ..locks([43.0, 4.0, -30.0], Back, 0.62, 0.036, 0.04)
        },
        Cut::TwinBraids => Hairdo {
            tie: Tie::Plaits,
            tie_at: -12.0,
            tail: 1.2,
            ..locks([42.0, 0.0, -30.0], Centre, 0.5, 0.036, 0.04)
        },
        Cut::Crown => Hairdo {
            tie: Tie::Crown,
            tie_at: 44.0,
            ..locks([44.0, 4.0, -28.0], Centre, 0.45, 0.036, 0.03)
        },
        Cut::LowBun => Hairdo {
            tie: Tie::Bun,
            tie_at: -15.0,
            thick: 0.85,
            ..locks([43.0, 2.0, -32.0], Centre, 0.6, 0.036, 0.05)
        },
        // still without measures of their own: LowTail, TopTail, SideTail, TwinTails, HighTwinTails, LongTail, StubTail, Queue, RatTail, HalfBun, FringeTail, MidBun, TwinBuns, EarBuns, TopKnot, BigBun, FringeBun, LongBraid, SideBraid, ShortTwinBraids, HighBraid, FringeBraid, ShavenBraid, CrownAndLong, HalfUpWaves
        _ => return None,
    })
}
