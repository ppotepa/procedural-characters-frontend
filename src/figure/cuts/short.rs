//! Short hair: above the jaw.
#![allow(unused_imports)]
use crate::figure::hairdo::{Ends, Front, Hairdo, Run, Shave, Tie};
use crate::figure::person::Cut;
use Run::{Back, Centre, Down, Forward, Side};

/// The measures of a cut of this family; none for a cut of another.
pub(super) const fn row(cut: Cut) -> Option<Hairdo> {
    Some(match cut {
        Cut::Crop => Hairdo {
            line: [42.0, 12.0, -26.0],
            temples: 7.0,
            top: 0.34,
            sides: 0.34,
            back: 0.34,
            run: Run::Side,
            messy: 0.3,
            lock: 0.034,
            ends: Ends::Line,
            hem: Some(-0.06),
            front: Front::Curtains,
            ..Hairdo::PLAIN
        },
        Cut::SidePart => Hairdo {
            temples: 7.0,
            top: 0.52,
            sides: 0.52,
            back: 0.52,
            run: Run::Side,
            lift: 0.1,
            lock: 0.036,
            ends: Ends::Line,
            hem: Some(-0.1),
            ..Hairdo::PLAIN
        },
        Cut::Pixie => Hairdo {
            line: [38.0, 0.0, -32.0],
            top: 0.36,
            sides: 0.36,
            back: 0.36,
            run: Run::Forward,
            lift: 0.1,
            messy: 0.8,
            lock: 0.06,
            front: Front::Fringe,
            brow: 0.15,
            ..Hairdo::PLAIN
        },
        Cut::Curls => Hairdo {
            top: 0.18,
            sides: 0.12,
            back: 0.14,
            stand: 1.0,
            messy: 0.55,
            curl: 0.65,
            ..Hairdo::PLAIN
        },
        Cut::CloseCurls => Hairdo {
            line: [43.0, 9.0, -26.0],
            top: 0.13,
            sides: 0.13,
            back: 0.13,
            lift: 0.07,
            messy: 1.4,
            wave: 0.026,
            turns: 1.4,
            curl: 1.0,
            lock: 0.044,
            ..Hairdo::PLAIN
        },
        Cut::Bowl => Hairdo {
            line: [30.0, 2.0, -6.0],
            top: 0.58,
            sides: 0.58,
            back: 0.58,
            lift: 0.1,
            lock: 0.042,
            ends: Ends::Line,
            hem: Some(-0.02),
            front: Front::Fringe,
            brow: 0.12,
            ..Hairdo::PLAIN
        },
        Cut::Undercut => Hairdo {
            shave: Shave::Sides,
            shave_to: 22.0,
            stubble: 0.5,
            top: 0.6,
            sides: 0.3,
            back: 0.3,
            run: Run::Back,
            lift: 0.12,
            ..Hairdo::PLAIN
        },
        Cut::ShortFringe => Hairdo {
            line: [40.0, 10.0, -28.0],
            top: 0.045,
            sides: 0.035,
            back: 0.035,
            stand: 1.0,
            front: Front::Fringe,
            brow: 0.19,
            ..Hairdo::PLAIN
        },
        Cut::ForwardCrop => Hairdo {
            shave: Shave::Sides,
            shave_to: 38.0,
            stubble: 0.5,
            top: 0.35,
            sides: 0.35,
            back: 0.35,
            run: Run::Forward,
            ends: Ends::Line,
            front: Front::Fringe,
            brow: 0.14,
            ..Hairdo::PLAIN
        },
        Cut::TaperedPart => Hairdo {
            line: [44.0, 10.0, -28.0],
            temples: 8.0,
            skin: 0.2,
            top: 0.5,
            sides: 0.06,
            back: 0.06,
            run: Run::Side,
            lift: 0.14,
            ..Hairdo::PLAIN
        },
        Cut::SlickBack => Hairdo {
            line: [46.0, 10.0, -28.0],
            temples: 9.0,
            top: 0.55,
            sides: 0.3,
            back: 0.35,
            run: Run::Back,
            lift: 0.0,
            lock: 0.02,
            ends: Ends::Under,
            ..Hairdo::PLAIN
        },
        Cut::Tousled => Hairdo {
            top: 0.14,
            sides: 0.07,
            back: 0.08,
            stand: 1.0,
            messy: 0.9,
            curl: 0.4,
            front: Front::Wisps,
            brow: 0.16,
            ..Hairdo::PLAIN
        },
        Cut::Cowlick => Hairdo {
            top: 0.14,
            sides: 0.07,
            back: 0.07,
            lift: 0.4,
            stand: 0.55,
            lock: 0.09,
            front: Front::Lock,
            brow: 0.0,
            ..Hairdo::PLAIN
        },
        Cut::SweptPixie => Hairdo {
            line: [38.0, 0.0, -32.0],
            top: 0.36,
            sides: 0.36,
            back: 0.36,
            run: Run::Side,
            lift: 0.1,
            messy: 0.2,
            lock: 0.06,
            front: Front::Swept,
            brow: 0.16,
            ..Hairdo::PLAIN
        },
        Cut::Quiff => Hairdo {
            top: 0.45,
            sides: 0.08,
            back: 0.08,
            run: Run::Back,
            lift: 0.22,
            front: Front::Quiff,
            ..Hairdo::PLAIN
        },
        Cut::Pompadour => Hairdo {
            top: 0.8,
            sides: 0.4,
            back: 0.4,
            run: Run::Back,
            lift: 0.4,
            curl: 0.2,
            lock: 0.08,
            ends: Ends::Under,
            front: Front::Quiff,
            ..Hairdo::PLAIN
        },
        Cut::Curtains => Hairdo {
            top: 0.72,
            sides: 0.55,
            back: 0.45,
            run: Run::Centre,
            lift: 0.14,
            front: Front::Curtains,
            brow: 0.08,
            ..Hairdo::PLAIN
        },
        Cut::MopTop => Hairdo {
            line: [42.0, 2.0, -28.0],
            top: 0.75,
            sides: 0.6,
            back: 0.65,
            lift: 0.18,
            lock: 0.06,
            ends: Ends::Under,
            hem: Some(-0.22),
            front: Front::Fringe,
            brow: 0.22,
            ..Hairdo::PLAIN
        },
        Cut::HighBowl => Hairdo {
            shave: Shave::Sides,
            shave_to: 26.0,
            stubble: 0.55,
            top: 0.6,
            sides: 0.6,
            back: 0.6,
            lift: 0.14,
            ends: Ends::Under,
            hem: Some(0.1),
            front: Front::Fringe,
            brow: 0.14,
            ..Hairdo::PLAIN
        },
        Cut::UndercutSwept => Hairdo {
            line: [46.0, 12.0, -22.0],
            shave: Shave::Sides,
            shave_to: 30.0,
            top: 0.7,
            sides: 0.6,
            back: 0.6,
            run: Run::Side,
            lift: 0.15,
            lock: 0.038,
            front: Front::Swept,
            ..Hairdo::PLAIN
        },
        Cut::Mullet => Hairdo {
            top: 0.14,
            sides: 0.14,
            back: 1.0,
            run: Run::Back,
            ..Hairdo::PLAIN
        },
        Cut::ShortWaves => Hairdo {
            line: [44.0, 10.0, -28.0],
            temples: 5.0,
            top: 0.12,
            sides: 0.07,
            back: 0.09,
            stand: 1.0,
            messy: 0.15,
            wave: 0.05,
            turns: 2.0,
            curl: 0.38,
            ..Hairdo::PLAIN
        },
        Cut::SideSweep => Hairdo {
            top: 0.62,
            sides: 0.14,
            back: 0.2,
            run: Run::Side,
            side: -1.0,
            lift: 0.14,
            front: Front::Swept,
            brow: 0.06,
            ..Hairdo::PLAIN
        },
        Cut::Wispy => Hairdo {
            top: 0.3,
            sides: 0.28,
            back: 0.3,
            run: Run::Forward,
            lift: 0.06,
            messy: 0.6,
            lock: 0.03,
            front: Front::Wisps,
            brow: 0.14,
            ..Hairdo::PLAIN
        },
        _ => return None,
    })
}
