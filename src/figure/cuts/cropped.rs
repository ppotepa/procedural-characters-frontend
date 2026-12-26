//! Hair that is shaven, cropped to its roots or standing on end.
#![allow(unused_imports)]
use crate::figure::hairdo::{Ends, Front, Hairdo, Run, Shave, Tie};
use crate::figure::person::Cut;
use Run::{Back, Centre, Down, Forward, Side};

/// The measures of a cut of this family; none for a cut of another.
pub(super) const fn row(cut: Cut) -> Option<Hairdo> {
    Some(match cut {
        Cut::Buzz => Hairdo {
            line: [45.0, 12.0, -22.0],
            temples: 7.0,
            skin: 0.3,
            ..Hairdo::PLAIN
        },
        Cut::Shaved => Hairdo {
            line: [47.0, 14.0, -20.0],
            skin: 0.68,
            ..Hairdo::PLAIN
        },
        Cut::Tonsure => Hairdo {
            line: [30.0, 2.0, -28.0],
            shave: Shave::Crown,
            shave_to: 44.0,
            top: 0.035,
            sides: 0.035,
            back: 0.035,
            lift: 0.03,
            stand: 1.0,
            messy: 0.08,
            lock: 0.034,
            ends: Ends::Line,
            brow: 0.17,
            ..Hairdo::PLAIN
        },
        Cut::Forelock => Hairdo {
            line: [44.0, 10.0, -28.0],
            temples: 6.0,
            skin: 0.55,
            top: 0.02,
            sides: 0.02,
            back: 0.02,
            stand: 1.0,
            lock: 0.07,
            front: Front::Lock,
            brow: 0.27,
            ..Hairdo::PLAIN
        },
        Cut::Receding => Hairdo {
            line: [44.0, 10.0, -26.0],
            temples: 7.0,
            gone: 3.0,
            top: 0.4,
            sides: 0.4,
            back: 0.4,
            run: Run::Back,
            lift: 0.03,
            messy: 0.08,
            lock: 0.034,
            ..Hairdo::PLAIN
        },
        Cut::Stubbled => Hairdo {
            line: [44.0, 14.0, -20.0],
            temples: 8.0,
            skin: 0.48,
            ..Hairdo::PLAIN
        },
        Cut::BrushCut => Hairdo {
            line: [44.0, 10.0, -28.0],
            temples: 5.0,
            top: 0.07,
            sides: 0.025,
            back: 0.025,
            stand: 1.0,
            messy: 0.25,
            ..Hairdo::PLAIN
        },
        Cut::FlatTop => Hairdo {
            top: 0.07,
            sides: 0.02,
            back: 0.02,
            lift: 0.3,
            stand: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::HighAndTight => Hairdo {
            shave: Shave::Sides,
            shave_to: 52.0,
            stubble: 0.55,
            top: 0.07,
            sides: 0.02,
            back: 0.02,
            stand: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::SmallTonsure => Hairdo {
            line: [40.0, 2.0, -28.0],
            shave: Shave::Crown,
            shave_to: 58.0,
            stubble: 1.0,
            top: 0.55,
            sides: 0.55,
            back: 0.55,
            ends: Ends::Under,
            hem: Some(-0.12),
            ..Hairdo::PLAIN
        },
        Cut::Wreath => Hairdo {
            gone: 7.0,
            skin: 0.2,
            top: 0.05,
            sides: 0.05,
            back: 0.05,
            stand: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::LongWreath => Hairdo {
            gone: 6.0,
            top: 0.3,
            sides: 1.05,
            back: 1.1,
            run: Run::Back,
            ends: Ends::Line,
            hem: Some(-0.95),
            ..Hairdo::PLAIN
        },
        Cut::CombOver => Hairdo {
            line: [50.0, 10.0, -28.0],
            gone: 3.0,
            skin: 0.9,
            top: 0.9,
            sides: 0.12,
            back: 0.12,
            run: Run::Side,
            lift: 0.0,
            lock: 0.02,
            ..Hairdo::PLAIN
        },
        Cut::Spikes => Hairdo {
            line: [44.0, 10.0, -28.0],
            temples: 4.0,
            top: 0.09,
            sides: 0.035,
            back: 0.035,
            stand: 1.0,
            messy: 1.4,
            lock: 0.07,
            ..Hairdo::PLAIN
        },
        Cut::Mohawk => Hairdo {
            shave: Shave::Strip,
            shave_to: 20.0,
            stubble: 1.0,
            top: 0.08,
            sides: 0.08,
            back: 0.08,
            stand: 1.0,
            messy: 0.6,
            ..Hairdo::PLAIN
        },
        Cut::Crest => Hairdo {
            shave: Shave::Strip,
            shave_to: 9.0,
            stubble: 1.0,
            top: 0.19,
            sides: 0.19,
            back: 0.18,
            stand: 1.0,
            messy: 0.8,
            ..Hairdo::PLAIN
        },
        Cut::FadedCrop => Hairdo {
            shave: Shave::Sides,
            shave_to: 22.0,
            stubble: 0.9,
            fade: 18.0,
            top: 0.06,
            sides: 0.04,
            back: 0.04,
            stand: 1.0,
            messy: 0.3,
            ..Hairdo::PLAIN
        },
        Cut::WidowsPeak => Hairdo {
            temples: 11.0,
            peak: 10.0,
            top: 0.3,
            sides: 0.3,
            back: 0.3,
            run: Run::Back,
            ..Hairdo::PLAIN
        },
        Cut::LowFade => Hairdo {
            line: [44.0, 10.0, -28.0],
            temples: 5.0,
            shave: Shave::Sides,
            shave_to: 16.0,
            stubble: 0.95,
            fade: 18.0,
            top: 0.07,
            sides: 0.025,
            back: 0.025,
            stand: 1.0,
            messy: 0.25,
            ..Hairdo::PLAIN
        },
        Cut::SkinFade => Hairdo {
            shave: Shave::Sides,
            shave_to: 44.0,
            stubble: 1.0,
            fade: 34.0,
            top: 0.07,
            sides: 0.02,
            back: 0.02,
            stand: 1.0,
            ..Hairdo::PLAIN
        },
        Cut::RecedingCrop => Hairdo {
            line: [52.0, 10.0, -26.0],
            temples: 13.0,
            gone: 4.5,
            top: 0.08,
            sides: 0.08,
            back: 0.08,
            run: Run::Forward,
            lift: 0.02,
            messy: 0.08,
            lock: 0.034,
            ..Hairdo::PLAIN
        },
        Cut::ThinOnTop => Hairdo {
            line: [50.0, 10.0, -28.0],
            gone: 3.0,
            skin: 0.85,
            top: 0.1,
            sides: 0.55,
            back: 0.75,
            lift: 0.14,
            messy: 0.3,
            lock: 0.02,
            ..Hairdo::PLAIN
        },
        Cut::RecedingSwept => Hairdo {
            line: [44.0, 10.0, -26.0],
            temples: 12.0,
            gone: 3.5,
            top: 0.55,
            sides: 0.55,
            back: 0.85,
            run: Run::Back,
            lift: 0.1,
            fall: 0.3,
            messy: 0.08,
            lock: 0.06,
            ..Hairdo::PLAIN
        },
        Cut::ForelockAndStubble => Hairdo {
            line: [44.0, 10.0, -28.0],
            temples: 6.0,
            skin: 0.25,
            shave: Shave::Strip,
            stubble: 0.25,
            top: 0.01,
            stand: 1.0,
            lock: 0.08,
            front: Front::Lock,
            brow: 0.18,
            ..Hairdo::PLAIN
        },
        Cut::ShavenShadow => Hairdo {
            line: [36.0, 2.0, -20.0],
            temples: 13.0,
            peak: 10.0,
            skin: 0.14,
            ..Hairdo::PLAIN
        },
        Cut::ShavenReceded => Hairdo {
            line: [47.0, 14.0, -20.0],
            gone: 5.0,
            skin: 0.35,
            ..Hairdo::PLAIN
        },
        _ => return None,
    })
}
