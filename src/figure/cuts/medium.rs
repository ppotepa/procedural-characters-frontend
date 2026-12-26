//! Hair from the jaw to the shoulders, and hair that is a mass of curls.
#![allow(unused_imports)]
use crate::figure::hairdo::{Ends, Front, Hairdo, Run, Shave, Tie};
use crate::figure::person::Cut;
use Run::{Back, Centre, Down, Forward, Side};

/// The measures of a cut of this family; none for a cut of another.
pub(super) const fn row(cut: Cut) -> Option<Hairdo> {
    Some(match cut {
        Cut::Bob => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.86,
            sides: 0.86,
            back: 0.86,
            run: Run::Centre,
            lift: 0.09,
            fall: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::CentrePart => Hairdo {
            line: [41.0, 6.0, -30.0],
            top: 1.05,
            sides: 1.05,
            back: 1.05,
            run: Run::Centre,
            fall: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::BluntBob => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.86,
            sides: 0.86,
            back: 0.86,
            run: Run::Centre,
            lift: 0.04,
            fall: 1.0,
            ends: Ends::Line,
            ..Hairdo::PLAIN
        },
        Cut::Pageboy => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.9,
            sides: 0.9,
            back: 0.9,
            lift: 0.25,
            fall: 1.0,
            ends: Ends::Under,
            front: Front::Fringe,
            brow: 0.13,
            ..Hairdo::PLAIN
        },
        Cut::FlickBob => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.88,
            sides: 0.88,
            back: 0.88,
            run: Run::Side,
            lift: 0.1,
            fall: 1.0,
            ends: Ends::Out,
            ..Hairdo::PLAIN
        },
        Cut::AngledBob => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.0,
            sides: 1.0,
            back: 0.72,
            run: Run::Centre,
            lift: 0.09,
            fall: 1.0,
            ends: Ends::Line,
            ..Hairdo::PLAIN
        },
        Cut::WavyBob => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.9,
            sides: 0.9,
            back: 0.9,
            run: Run::Side,
            lift: 0.09,
            fall: 1.0,
            wave: 0.06,
            turns: 2.0,
            lock: 0.06,
            ends: Ends::Line,
            ..Hairdo::PLAIN
        },
        Cut::FringeBob => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.8,
            sides: 0.8,
            back: 0.8,
            lift: 0.05,
            fall: 1.0,
            ends: Ends::Line,
            front: Front::Fringe,
            brow: 0.22,
            ..Hairdo::PLAIN
        },
        Cut::CurlyBob => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.68,
            sides: 0.68,
            back: 0.68,
            run: Run::Side,
            lift: 0.3,
            fall: 1.0,
            wave: 0.06,
            turns: 2.5,
            curl: 1.0,
            lock: 0.07,
            ..Hairdo::PLAIN
        },
        Cut::LongBob => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.05,
            sides: 1.05,
            back: 1.05,
            run: Run::Side,
            lift: 0.1,
            fall: 1.0,
            ends: Ends::Line,
            ..Hairdo::PLAIN
        },
        Cut::ShoulderFringe => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.2,
            sides: 1.2,
            back: 1.2,
            lift: 0.1,
            fall: 1.0,
            front: Front::Fringe,
            brow: 0.18,
            ..Hairdo::PLAIN
        },
        Cut::SweptBack => Hairdo {
            line: [46.0, 0.0, -30.0],
            top: 1.15,
            sides: 1.15,
            back: 1.15,
            run: Run::Back,
            lift: 0.15,
            fall: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::Shag => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.55,
            sides: 0.85,
            back: 1.15,
            run: Run::Side,
            lift: 0.3,
            fall: 1.0,
            messy: 0.5,
            ends: Ends::Out,
            ..Hairdo::PLAIN
        },
        Cut::CurledEnds => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.05,
            sides: 1.05,
            back: 1.05,
            run: Run::Side,
            lift: 0.2,
            fall: 1.0,
            lock: 0.07,
            ends: Ends::Out,
            ..Hairdo::PLAIN
        },
        Cut::Unkempt => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.1,
            sides: 1.1,
            back: 1.1,
            lift: 0.09,
            fall: 1.0,
            messy: 1.5,
            lock: 0.06,
            ..Hairdo::PLAIN
        },
        Cut::Mane => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.15,
            sides: 1.15,
            back: 1.15,
            run: Run::Side,
            lift: 0.4,
            fall: 1.0,
            wave: 0.06,
            turns: 2.0,
            lock: 0.09,
            ..Hairdo::PLAIN
        },
        Cut::RoundCurls => Hairdo {
            top: 0.22,
            sides: 0.22,
            back: 0.22,
            stand: 1.0,
            curl: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::BigRoundCurls => Hairdo {
            top: 0.5,
            sides: 0.5,
            back: 0.5,
            lift: 0.2,
            stand: 1.0,
            curl: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::TaperedCurls => Hairdo {
            top: 0.4,
            sides: 0.06,
            back: 0.06,
            lift: 0.2,
            stand: 1.0,
            curl: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::ShoulderLocks => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.86,
            sides: 0.86,
            back: 0.86,
            run: Run::Centre,
            lift: 0.09,
            fall: 1.0,
            lock: 0.08,
            ropes: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::BandBob => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.86,
            sides: 0.86,
            back: 0.86,
            run: Run::Centre,
            lift: 0.09,
            fall: 1.0,
            band: 0.03,
            ..Hairdo::PLAIN
        },
        _ => return None,
    })
}
