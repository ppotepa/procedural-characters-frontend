//! Short hair: above the jaw.
#![allow(unused_imports)]
use super::{locks, roots};
use crate::figure::hairdo::{Ends, Front, Hairdo, Run, Shave, Tie};
use crate::figure::person::Cut;
use Run::{Back, Centre, Down, Forward, Side};

/// The measures of a cut of this family; none for a cut of another.
pub(super) const fn row(cut: Cut) -> Option<Hairdo> {
    Some(match cut {
        Cut::Crop => Hairdo {
            temples: 7.0,
            front: Front::Curtains,
            messy: 0.3,
            hem: Some(-0.06),
            ends: Ends::Line,
            ..locks([42.0, 12.0, -26.0], Side, 0.34, 0.034, 0.08)
        },
        Cut::SidePart => Hairdo {
            temples: 7.0,
            hem: Some(-0.1),
            ends: Ends::Line,
            ..locks([42.0, 10.0, -28.0], Side, 0.52, 0.036, 0.1)
        },
        Cut::Pixie => Hairdo {
            messy: 0.55,
            front: Front::Fringe,
            brow: 0.17,
            ends: Ends::Line,
            ..locks([38.0, 0.0, -32.0], Forward, 0.36, 0.06, 0.1)
        },
        Cut::Curls => Hairdo {
            messy: 0.55,
            wave: 0.03,
            turns: 2.15,
            curl: 0.6,
            ..locks([40.0, 0.0, -32.0], Down, 0.5, 0.07, 0.15)
        },
        Cut::CloseCurls => Hairdo {
            messy: 1.4,
            wave: 0.026,
            turns: 1.4,
            curl: 1.0,
            ..locks([43.0, 9.0, -26.0], Down, 0.13, 0.044, 0.07)
        },
        Cut::Bowl => Hairdo {
            front: Front::Fringe,
            brow: 0.12,
            hem: Some(-0.02),
            ends: Ends::Line,
            ..locks([30.0, 2.0, -6.0], Down, 0.58, 0.042, 0.1)
        },
        Cut::Undercut => Hairdo {
            shave: Shave::Sides,
            shave_to: 44.0,
            stubble: 0.4,
            ..locks([46.0, 12.0, -22.0], Back, 0.6, 0.038, 0.13)
        },
        // still without measures of their own: ShortFringe, ForwardCrop, TaperedPart, SlickBack, Tousled, Cowlick, SweptPixie, Quiff, Pompadour, Curtains, MopTop, HighBowl, UndercutSwept, Mullet, ShortWaves, SideSweep, Wispy
        _ => return None,
    })
}
