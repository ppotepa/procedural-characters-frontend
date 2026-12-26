//! The cuts of hair and of beard that have a name, each as a row of measures.
use super::hairdo::{Ends, Front, Hairdo, Moustache, Run, Shave, Tie, Whiskers};
use super::person::{Beard, Cut};

/// A head of hair of one length, combed one way.
const fn locks(line: [f64; 3], run: Run, len: f64, lock: f64, lift: f64) -> Hairdo {
    Hairdo {
        line,
        run,
        top: len,
        sides: len,
        back: len,
        lock,
        lift,
        ..Hairdo::PLAIN
    }
}

/// A head cropped to its roots: how much of the skin shows through them.
const fn roots(line: [f64; 3], temples: f64, skin: f64) -> Hairdo {
    Hairdo {
        line,
        temples,
        skin,
        ..Hairdo::PLAIN
    }
}

impl Cut {
    /// The cut whose measures these are, if they are those of one with a name.
    pub fn of(hair: &Hairdo) -> Option<Cut> {
        Cut::ALL.iter().copied().find(|cut| cut.hairdo() == *hair)
    }

    /// The measures of the cut of this name.
    pub const fn hairdo(self) -> Hairdo {
        use Run::{Back, Centre, Down, Forward, Side};
        match self {
            Cut::Crop => Hairdo {
                temples: 7.0,
                front: Front::Curtains,
                messy: 0.3,
                hem: Some(-0.06),
                ends: Ends::Line,
                ..locks([42.0, 12.0, -26.0], Side, 0.34, 0.034, 0.08)
            },
            Cut::Buzz => roots([45.0, 12.0, -22.0], 7.0, 0.3),
            Cut::Bob => Hairdo {
                fall: 1.0,
                ..locks([40.0, 0.0, -30.0], Centre, 0.86, 0.04, 0.09)
            },
            Cut::Ponytail => Hairdo {
                front: Front::Curtains,
                tie: Tie::Tail,
                tie_at: 6.0,
                tail: 0.9,
                ..locks([44.0, 6.0, -28.0], Back, 0.62, 0.036, 0.03)
            },
            Cut::Waves => Hairdo {
                fall: 1.0,
                wave: 0.03,
                turns: 1.79,
                ..locks([38.0, 0.0, -30.0], Side, 1.25, 0.042, 0.11)
            },
            Cut::Curls => Hairdo {
                messy: 0.55,
                wave: 0.03,
                turns: 2.15,
                curl: 0.6,
                ..locks([40.0, 0.0, -32.0], Down, 0.5, 0.07, 0.15)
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
            Cut::Long => Hairdo {
                fall: 1.0,
                ..locks([40.0, 2.0, -30.0], Centre, 1.75, 0.042, 0.07)
            },
            Cut::Bun => Hairdo {
                tie: Tie::Bun,
                tie_at: 48.0,
                ..locks([43.0, 6.0, -28.0], Back, 0.55, 0.036, 0.03)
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
            Cut::Ringlets => Hairdo {
                fall: 1.0,
                wave: 0.05,
                turns: 3.11,
                curl: 0.3,
                ..locks([38.0, 0.0, -28.0], Centre, 1.15, 0.05, 0.08)
            },
            Cut::CentrePart => Hairdo {
                fall: 1.0,
                ..locks([41.0, 6.0, -30.0], Centre, 1.05, 0.04, 0.08)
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
            Cut::Receding => Hairdo {
                temples: 7.0,
                gone: 3.0,
                messy: 0.08,
                ..locks([44.0, 10.0, -26.0], Back, 0.4, 0.034, 0.03)
            },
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
            Cut::Shaved => roots([47.0, 14.0, -20.0], 0.0, 0.68),
        }
    }
}

/// A beard on cheeks and chin with its moustache: how high on the cheeks, how long on the cheeks and at the chin,
/// and how far the moustache goes to the side and down.
const fn grown(high: f64, [cheeks, chin]: [f64; 2], [wide, droop]: [f64; 2]) -> Whiskers {
    Whiskers {
        lip: 1.0,
        wide,
        droop,
        chin,
        jaw: cheeks,
        cheeks,
        high,
        ..Whiskers::NONE
    }
}

impl Beard {
    /// The beard whose measures these are, if they are those of one with a name.
    pub fn of(whiskers: &Whiskers) -> Option<Beard> {
        Beard::ALL
            .iter()
            .copied()
            .find(|beard| beard.whiskers() == *whiskers)
    }

    /// The measures of the beard of this name.
    pub const fn whiskers(self) -> Whiskers {
        match self {
            Beard::None => Whiskers::NONE,
            Beard::Stubble => Whiskers {
                high: -4.0,
                shade: 1.0,
                ..Whiskers::NONE
            },
            Beard::Moustache => Whiskers {
                lip: 1.0,
                ..Whiskers::NONE
            },
            Beard::LongMoustache => Whiskers {
                lip: 1.0,
                moustache: Moustache::Drooping,
                wide: 0.3,
                droop: 0.24,
                ..Whiskers::NONE
            },
            Beard::Sideburns => Whiskers {
                burns: 0.09,
                ..Whiskers::NONE
            },
            Beard::Goatee => Whiskers {
                lip: 1.0,
                wide: 0.16,
                droop: 0.04,
                chin: 0.26,
                ..Whiskers::NONE
            },
            Beard::Trimmed => grown(-6.0, [0.07, 0.1], [0.17, 0.03]),
            Beard::Full => grown(-2.0, [0.13, 0.34], [0.2, 0.06]),
            Beard::Long => grown(-2.0, [0.18, 0.95], [0.22, 0.12]),
            Beard::Braided => Whiskers {
                plaits: 1,
                ..grown(-2.0, [0.14, 0.24], [0.24, 0.16])
            },
        }
    }
}
