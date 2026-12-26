//! Hair that is shaven, cropped to its roots or standing on end.
#![allow(unused_imports)]
use super::{locks, roots};
use crate::figure::hairdo::{Ends, Front, Hairdo, Run, Shave, Tie};
use crate::figure::person::Cut;
use Run::{Back, Centre, Down, Forward, Side};

/// The measures of a cut of this family; none for a cut of another.
pub(super) const fn row(cut: Cut) -> Option<Hairdo> {
    Some(match cut {
        Cut::Buzz => roots([45.0, 12.0, -22.0], 7.0, 0.3),
        Cut::Shaved => roots([47.0, 14.0, -20.0], 0.0, 0.68),
        Cut::Tonsure => Hairdo {
            shave: Shave::Crown,
            shave_to: 44.0,
            messy: 0.08,
            front: Front::Fringe,
            brow: 0.17,
            ends: Ends::Line,
            ..locks([26.0, 2.0, -28.0], Down, 0.26, 0.034, 0.03)
        },
        Cut::Forelock => Hairdo {
            shave: Shave::Tuft,
            front: Front::Fringe,
            brow: 0.2,
            ends: Ends::Line,
            ..locks([34.0, 4.0, -26.0], Forward, 0.3, 0.034, 0.06)
        },
        Cut::Receding => Hairdo {
            temples: 7.0,
            gone: 3.0,
            messy: 0.08,
            ..locks([44.0, 10.0, -26.0], Back, 0.4, 0.034, 0.03)
        },
        // still without measures of their own: Stubbled, BrushCut, FlatTop, HighAndTight, SmallTonsure, Wreath, LongWreath, CombOver, Spikes, Mohawk, Crest, FadedCrop, WidowsPeak
        _ => return None,
    })
}
