//! Long hair worn loose.
#![allow(unused_imports)]
use crate::figure::hairdo::{Ends, Front, Hairdo, Run, Shave, Tie};
use crate::figure::person::Cut;
use Run::{Back, Centre, Down, Forward, Side};

/// The measures of a cut of this family; none for a cut of another.
pub(super) const fn row(cut: Cut) -> Option<Hairdo> {
    Some(match cut {
        Cut::Long => Hairdo {
            line: [40.0, 2.0, -30.0],
            top: 1.75,
            sides: 1.75,
            back: 1.75,
            run: Run::Centre,
            lift: 0.07,
            fall: 1.0,
            lock: 0.042,
            ..Hairdo::PLAIN
        },
        Cut::Waves => Hairdo {
            line: [38.0, 0.0, -30.0],
            top: 1.25,
            sides: 1.25,
            back: 1.25,
            run: Run::Side,
            lift: 0.11,
            fall: 1.0,
            wave: 0.03,
            turns: 1.79,
            lock: 0.042,
            ..Hairdo::PLAIN
        },
        Cut::Ringlets => Hairdo {
            line: [38.0, 0.0, -28.0],
            top: 1.15,
            sides: 1.15,
            back: 1.15,
            run: Run::Centre,
            fall: 1.0,
            wave: 0.05,
            turns: 3.11,
            curl: 0.3,
            lock: 0.05,
            ..Hairdo::PLAIN
        },
        Cut::LongFringe => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.6,
            sides: 1.6,
            back: 1.6,
            lift: 0.1,
            fall: 1.0,
            ends: Ends::Under,
            front: Front::Fringe,
            brow: 0.12,
            ..Hairdo::PLAIN
        },
        Cut::LongSidePart => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.7,
            sides: 1.7,
            back: 1.7,
            run: Run::Side,
            lift: 0.15,
            fall: 1.0,
            lock: 0.06,
            ..Hairdo::PLAIN
        },
        Cut::DeepWaves => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.6,
            sides: 1.6,
            back: 1.6,
            run: Run::Side,
            lift: 0.15,
            fall: 1.0,
            wave: 0.07,
            turns: 2.0,
            lock: 0.07,
            ..Hairdo::PLAIN
        },
        Cut::LongCurtains => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.6,
            sides: 1.6,
            back: 1.6,
            run: Run::Centre,
            lift: 0.3,
            fall: 1.0,
            wave: 0.02,
            turns: 1.2,
            lock: 0.06,
            front: Front::Curtains,
            brow: 0.3,
            ..Hairdo::PLAIN
        },
        Cut::LongSweptBack => Hairdo {
            line: [46.0, 0.0, -30.0],
            top: 1.6,
            sides: 1.6,
            back: 1.6,
            run: Run::Back,
            lift: 0.15,
            fall: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::VeryLong => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.6,
            sides: 2.2,
            back: 2.2,
            run: Run::Centre,
            lift: 0.07,
            fall: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::LongLayers => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.7,
            sides: 1.0,
            back: 1.8,
            run: Run::Centre,
            lift: 0.15,
            fall: 1.0,
            front: Front::Curtains,
            ..Hairdo::PLAIN
        },
        Cut::LongSwept => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.55,
            sides: 1.55,
            back: 1.55,
            run: Run::Side,
            side: -1.0,
            lift: 0.3,
            fall: 1.0,
            lock: 0.06,
            front: Front::Swept,
            brow: 0.24,
            ..Hairdo::PLAIN
        },
        Cut::Wild => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.6,
            sides: 1.6,
            back: 1.6,
            lift: 0.4,
            fall: 1.0,
            messy: 1.5,
            curl: 0.3,
            lock: 0.06,
            ..Hairdo::PLAIN
        },
        Cut::LongCurls => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 0.6,
            sides: 1.3,
            back: 1.3,
            run: Run::Centre,
            lift: 0.35,
            fall: 1.0,
            wave: 0.08,
            turns: 4.0,
            curl: 0.7,
            lock: 0.09,
            ..Hairdo::PLAIN
        },
        Cut::LooseRinglets => Hairdo {
            line: [40.0, 0.0, -30.0],
            top: 1.5,
            sides: 1.5,
            back: 1.5,
            run: Run::Side,
            lift: 0.18,
            fall: 1.0,
            wave: 0.075,
            turns: 2.8,
            curl: 0.15,
            lock: 0.08,
            ..Hairdo::PLAIN
        },
        Cut::FringeRinglets => Hairdo {
            line: [38.0, 0.0, -28.0],
            top: 1.2,
            sides: 1.2,
            back: 1.2,
            run: Run::Centre,
            fall: 1.0,
            wave: 0.05,
            turns: 3.11,
            curl: 0.6,
            lock: 0.05,
            front: Front::Fringe,
            ..Hairdo::PLAIN
        },
        Cut::ShoulderRinglets => Hairdo {
            line: [38.0, 0.0, -28.0],
            top: 1.0,
            sides: 1.0,
            back: 1.0,
            run: Run::Centre,
            lift: 0.18,
            fall: 1.0,
            wave: 0.055,
            turns: 3.6,
            curl: 0.3,
            lock: 0.065,
            hem: Some(-0.85),
            ..Hairdo::PLAIN
        },
        Cut::Locks => Hairdo {
            line: [40.0, 2.0, -30.0],
            top: 1.75,
            sides: 1.75,
            back: 1.75,
            run: Run::Centre,
            lift: 0.07,
            fall: 1.0,
            lock: 0.09,
            ropes: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::SmallBraids => Hairdo {
            line: [40.0, 2.0, -30.0],
            top: 1.75,
            sides: 1.75,
            back: 1.75,
            run: Run::Centre,
            lift: 0.07,
            fall: 1.0,
            lock: 0.03,
            ropes: 1.0,
            ..Hairdo::PLAIN
        },
        _ => return None,
    })
}
