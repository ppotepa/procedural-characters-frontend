//! Hair from the jaw to the shoulders, and hair that is a mass of curls.
#![allow(unused_imports)]
use super::{locks, roots};
use crate::figure::hairdo::{Ends, Front, Hairdo, Run, Shave, Tie};
use crate::figure::person::Cut;
use Run::{Back, Centre, Down, Forward, Side};

/// The measures of a cut of this family; none for a cut of another.
pub(super) const fn row(cut: Cut) -> Option<Hairdo> {
    Some(match cut {
        Cut::Bob => Hairdo {
            fall: 1.0,
            ..locks([40.0, 0.0, -30.0], Centre, 0.86, 0.04, 0.09)
        },
        Cut::CentrePart => Hairdo {
            fall: 1.0,
            ..locks([41.0, 6.0, -30.0], Centre, 1.05, 0.04, 0.08)
        },
        // still without measures of their own: BluntBob, Pageboy, FlickBob, AngledBob, WavyBob, FringeBob, CurlyBob, LongBob, ShoulderFringe, SweptBack, Shag, CurledEnds, Unkempt, Mane, RoundCurls, BigRoundCurls, TaperedCurls
        _ => return None,
    })
}
