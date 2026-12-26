//! The beards and moustaches that have a name.
#![allow(unused_imports)]
use crate::figure::hairdo::{Moustache, Outline, Whiskers};
use crate::figure::person::Beard;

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

/// The measures of a beard with a name; none for one that has no measures of its own yet.
pub(super) const fn row(beard: Beard) -> Option<Whiskers> {
    Some(match beard {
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
        // still without measures of their own: Shadow, HeavyStubble, Pencil, Walrus, Handlebar, Horseshoe, WideMoustache, BushyMoustache, SoulPatch, ChinBeard, PointAndMoustache, CircleBeard, Anchor, WideChin, ChinStrap, ChinCurtain, MuttonChops, JoinedChops, LongSideburns, ShortBoxed, Ducktail, Forked, Spade, SquareBeard, Stiletto, RoundBeard, TwinBraided, Hermit, NeckBeard, LongForked, MoustacheAndStubble, HandlebarAndChin
        _ => return None,
    })
}
