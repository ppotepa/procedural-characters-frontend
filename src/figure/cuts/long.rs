//! Long hair worn loose.
#![allow(unused_imports)]
use super::{locks, roots};
use crate::figure::hairdo::{Ends, Front, Hairdo, Run, Shave, Tie};
use crate::figure::person::Cut;
use Run::{Back, Centre, Down, Forward, Side};

/// The measures of a cut of this family; none for a cut of another.
pub(super) const fn row(cut: Cut) -> Option<Hairdo> {
    Some(match cut {
        Cut::Long => Hairdo {
            fall: 1.0,
            ..locks([40.0, 2.0, -30.0], Centre, 1.75, 0.042, 0.07)
        },
        Cut::Waves => Hairdo {
            fall: 1.0,
            wave: 0.03,
            turns: 1.79,
            ..locks([38.0, 0.0, -30.0], Side, 1.25, 0.042, 0.11)
        },
        Cut::Ringlets => Hairdo {
            fall: 1.0,
            wave: 0.05,
            turns: 3.11,
            curl: 0.3,
            ..locks([38.0, 0.0, -28.0], Centre, 1.15, 0.05, 0.08)
        },
        // still without measures of their own: LongFringe, LongSidePart, DeepWaves, LongCurtains, LongSweptBack, VeryLong, LongLayers, LongSwept, Wild, LongCurls
        _ => return None,
    })
}
