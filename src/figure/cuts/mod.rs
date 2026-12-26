//! The cuts of hair and of beard that have a name, each as a row of measures. The rows are kept by family.
mod beards;
mod cropped;
mod long;
mod medium;
mod short;
mod tied;

use super::hairdo::{Hairdo, Run, Whiskers};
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
        let families = [
            cropped::row(self),
            short::row(self),
            medium::row(self),
            long::row(self),
            tied::row(self),
        ];
        let mut i = 0;
        while i < families.len() {
            if let Some(hair) = families[i] {
                return hair;
            }
            i += 1;
        }
        Hairdo::PLAIN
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
        match beards::row(self) {
            Some(whiskers) => whiskers,
            None => Whiskers::NONE,
        }
    }
}
