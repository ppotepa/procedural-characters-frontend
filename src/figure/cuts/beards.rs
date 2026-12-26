//! The beards and moustaches that have a name.
use crate::figure::hairdo::{Moustache, Outline, Whiskers};
use crate::figure::person::Beard;

/// The measures of a beard with a name; none for one that has no measures of its own yet (now every one has).
#[allow(unreachable_patterns)]
pub(super) const fn row(beard: Beard) -> Option<Whiskers> {
    Some(match beard {
        Beard::None => Whiskers { ..Whiskers::NONE },
        Beard::Stubble => Whiskers {
            high: -4.0,
            shade: 0.65,
            ..Whiskers::NONE
        },
        Beard::Moustache => Whiskers {
            lip: 1.0,
            ..Whiskers::NONE
        },
        Beard::LongMoustache => Whiskers {
            lip: 0.8,
            moustache: Moustache::Drooping,
            wide: 0.24,
            droop: 0.14,
            ..Whiskers::NONE
        },
        Beard::Sideburns => Whiskers {
            burns: 0.018,
            ..Whiskers::NONE
        },
        Beard::Goatee => Whiskers {
            lip: 0.9,
            wide: 0.15,
            droop: 0.03,
            chin: 0.13,
            ..Whiskers::NONE
        },
        Beard::Trimmed => Whiskers {
            lip: 0.8,
            wide: 0.17,
            droop: 0.03,
            chin: 0.028,
            jaw: 0.028,
            cheeks: 0.028,
            burns: 0.028,
            high: -8.0,
            ..Whiskers::NONE
        },
        Beard::Full => Whiskers {
            lip: 1.1,
            droop: 0.06,
            chin: 0.18,
            jaw: 0.15,
            cheeks: 0.14,
            burns: 0.1,
            outline: Outline::Square,
            ..Whiskers::NONE
        },
        Beard::Long => Whiskers {
            lip: 1.0,
            wide: 0.22,
            droop: 0.12,
            chin: 0.95,
            jaw: 0.18,
            cheeks: 0.18,
            burns: 0.12,
            ..Whiskers::NONE
        },
        Beard::Braided => Whiskers {
            lip: 1.0,
            moustache: Moustache::Drooping,
            wide: 0.24,
            droop: 0.16,
            chin: 0.3,
            jaw: 0.14,
            cheeks: 0.14,
            burns: 0.1,
            plaits: 1,
            ..Whiskers::NONE
        },
        Beard::Shadow => Whiskers {
            high: -4.0,
            shade: 0.3,
            ..Whiskers::NONE
        },
        Beard::HeavyStubble => Whiskers {
            neck: 0.012,
            high: 2.0,
            shade: 1.0,
            ..Whiskers::NONE
        },
        Beard::Pencil => Whiskers {
            lip: 0.9,
            moustache: Moustache::Pencil,
            wide: 0.17,
            ..Whiskers::NONE
        },
        Beard::Walrus => Whiskers {
            lip: 1.8,
            moustache: Moustache::Walrus,
            wide: 0.18,
            droop: 0.11,
            ..Whiskers::NONE
        },
        Beard::Handlebar => Whiskers {
            lip: 1.15,
            moustache: Moustache::Handlebar,
            wide: 0.26,
            droop: -0.08,
            ..Whiskers::NONE
        },
        Beard::Horseshoe => Whiskers {
            lip: 1.1,
            moustache: Moustache::Horseshoe,
            wide: 0.18,
            droop: 0.3,
            ..Whiskers::NONE
        },
        Beard::WideMoustache => Whiskers {
            lip: 0.9,
            wide: 0.34,
            droop: 0.0,
            ..Whiskers::NONE
        },
        Beard::BushyMoustache => Whiskers {
            lip: 1.8,
            moustache: Moustache::Walrus,
            wide: 0.32,
            droop: -0.04,
            ..Whiskers::NONE
        },
        Beard::SoulPatch => Whiskers {
            patch: 0.3,
            ..Whiskers::NONE
        },
        Beard::ChinBeard => Whiskers {
            chin: 0.13,
            ..Whiskers::NONE
        },
        Beard::CircleBeard => Whiskers {
            lip: 1.3,
            moustache: Moustache::Drooping,
            wide: 0.15,
            droop: 0.12,
            patch: 0.06,
            chin: 0.06,
            ..Whiskers::NONE
        },
        Beard::Anchor => Whiskers {
            lip: 1.1,
            wide: 0.19,
            droop: -0.02,
            patch: 0.1,
            chin: 0.14,
            jaw: 0.045,
            join: 0.0,
            outline: Outline::Point,
            ..Whiskers::NONE
        },
        Beard::ChinStrap => Whiskers {
            jaw: 0.03,
            ..Whiskers::NONE
        },
        Beard::ChinCurtain => Whiskers {
            chin: 0.11,
            jaw: 0.18,
            cheeks: 0.07,
            burns: 0.08,
            high: -24.0,
            outline: Outline::Square,
            ..Whiskers::NONE
        },
        Beard::MuttonChops => Whiskers {
            cheeks: 0.12,
            burns: 0.14,
            high: -24.0,
            ..Whiskers::NONE
        },
        Beard::JoinedChops => Whiskers {
            lip: 1.4,
            wide: 0.24,
            droop: 0.05,
            cheeks: 0.12,
            burns: 0.14,
            high: -24.0,
            ..Whiskers::NONE
        },
        Beard::LongSideburns => Whiskers {
            burns: 0.13,
            ..Whiskers::NONE
        },
        Beard::ShortBoxed => Whiskers {
            lip: 1.0,
            wide: 0.17,
            chin: 0.07,
            jaw: 0.07,
            cheeks: 0.05,
            burns: 0.05,
            high: -28.0,
            outline: Outline::Square,
            ..Whiskers::NONE
        },
        Beard::Ducktail => Whiskers {
            lip: 1.0,
            wide: 0.18,
            chin: 0.42,
            jaw: 0.12,
            cheeks: 0.1,
            burns: 0.07,
            high: -10.0,
            outline: Outline::Point,
            ..Whiskers::NONE
        },
        Beard::Forked => Whiskers {
            lip: 1.0,
            moustache: Moustache::Drooping,
            wide: 0.25,
            droop: 0.12,
            chin: 0.6,
            jaw: 0.15,
            cheeks: 0.12,
            burns: 0.09,
            outline: Outline::Fork,
            ..Whiskers::NONE
        },
        Beard::Spade => Whiskers {
            lip: 1.0,
            droop: 0.1,
            chin: 0.55,
            jaw: 0.3,
            cheeks: 0.06,
            burns: 0.04,
            high: -16.0,
            ..Whiskers::NONE
        },
        Beard::SquareBeard => Whiskers {
            lip: 1.2,
            wide: 0.24,
            droop: 0.05,
            chin: 0.55,
            jaw: 0.24,
            cheeks: 0.18,
            burns: 0.1,
            high: -6.0,
            outline: Outline::Square,
            ..Whiskers::NONE
        },
        Beard::Stiletto => Whiskers {
            lip: 0.7,
            moustache: Moustache::Handlebar,
            droop: -0.06,
            chin: 0.45,
            outline: Outline::Point,
            ..Whiskers::NONE
        },
        Beard::RoundBeard => Whiskers {
            lip: 1.1,
            droop: 0.08,
            chin: 0.12,
            jaw: 0.3,
            cheeks: 0.24,
            burns: 0.14,
            high: 4.0,
            ..Whiskers::NONE
        },
        Beard::TwinBraided => Whiskers {
            lip: 1.4,
            moustache: Moustache::Horseshoe,
            wide: 0.18,
            droop: 0.3,
            chin: 0.22,
            jaw: 0.18,
            cheeks: 0.1,
            burns: 0.08,
            high: -12.0,
            plaits: 2,
            ..Whiskers::NONE
        },
        Beard::Hermit => Whiskers {
            lip: 1.8,
            moustache: Moustache::Walrus,
            wide: 0.24,
            droop: 0.36,
            chin: 1.4,
            jaw: 0.4,
            cheeks: 0.3,
            burns: 0.3,
            neck: 0.3,
            high: 6.0,
            ..Whiskers::NONE
        },
        Beard::NeckBeard => Whiskers {
            neck: 0.12,
            ..Whiskers::NONE
        },
        Beard::LongForked => Whiskers {
            lip: 1.2,
            moustache: Moustache::Handlebar,
            wide: 0.26,
            droop: -0.05,
            chin: 1.3,
            jaw: 0.1,
            cheeks: 0.05,
            burns: 0.04,
            high: -12.0,
            outline: Outline::Fork,
            ..Whiskers::NONE
        },
        Beard::MoustacheAndStubble => Whiskers {
            lip: 1.3,
            wide: 0.22,
            droop: 0.05,
            high: -4.0,
            shade: 0.8,
            ..Whiskers::NONE
        },
        Beard::HandlebarAndChin => Whiskers {
            lip: 1.15,
            moustache: Moustache::Handlebar,
            wide: 0.26,
            droop: -0.08,
            chin: 0.07,
            ..Whiskers::NONE
        },
        Beard::PointAndMoustache => Whiskers {
            lip: 0.9,
            wide: 0.18,
            chin: 0.16,
            join: 0.0,
            outline: Outline::Point,
            ..Whiskers::NONE
        },
        Beard::WideChin => Whiskers {
            lip: 1.0,
            wide: 0.16,
            chin: 0.3,
            join: 0.0,
            outline: Outline::Square,
            ..Whiskers::NONE
        },
        Beard::HangingMoustache => Whiskers {
            lip: 0.55,
            moustache: Moustache::Drooping,
            wide: 0.24,
            droop: 0.4,
            ..Whiskers::NONE
        },
        Beard::LongMoustacheAndPatch => Whiskers {
            lip: 1.0,
            moustache: Moustache::Drooping,
            wide: 0.24,
            droop: 0.2,
            patch: 0.1,
            join: 0.0,
            ..Whiskers::NONE
        },
        Beard::LongMoustacheAndStubble => Whiskers {
            lip: 1.1,
            moustache: Moustache::Drooping,
            wide: 0.24,
            droop: 0.2,
            high: -4.0,
            shade: 0.85,
            ..Whiskers::NONE
        },
        Beard::ShortBraided => Whiskers {
            chin: 0.3,
            join: 0.0,
            plaits: 1,
            ..Whiskers::NONE
        },
        Beard::BraidedAndMoustache => Whiskers {
            lip: 1.5,
            wide: 0.28,
            droop: 0.1,
            chin: 0.55,
            jaw: 0.05,
            cheeks: 0.03,
            high: -12.0,
            plaits: 1,
            ..Whiskers::NONE
        },
        Beard::LongPointed => Whiskers {
            lip: 0.9,
            wide: 0.18,
            droop: 0.1,
            chin: 0.85,
            high: -26.0,
            outline: Outline::Point,
            ..Whiskers::NONE
        },
        Beard::LongAndWide => Whiskers {
            lip: 1.2,
            wide: 0.3,
            droop: 0.1,
            chin: 0.65,
            jaw: 0.65,
            cheeks: 0.35,
            burns: 0.15,
            outline: Outline::Square,
            ..Whiskers::NONE
        },
        Beard::Patriarch => Whiskers {
            lip: 1.4,
            moustache: Moustache::Drooping,
            wide: 0.3,
            droop: 0.25,
            chin: 1.4,
            jaw: 0.4,
            cheeks: 0.3,
            burns: 0.2,
            high: 4.0,
            ..Whiskers::NONE
        },
        Beard::SideburnsAndStubble => Whiskers {
            burns: 0.11,
            high: -4.0,
            shade: 0.8,
            ..Whiskers::NONE
        },
        Beard::StubbleAndPatch => Whiskers {
            patch: 0.25,
            high: -4.0,
            shade: 0.75,
            ..Whiskers::NONE
        },
        Beard::ShortFull => Whiskers {
            lip: 1.0,
            wide: 0.19,
            chin: 0.09,
            jaw: 0.09,
            cheeks: 0.09,
            burns: 0.07,
            ..Whiskers::NONE
        },
        Beard::BushyFull => Whiskers {
            lip: 1.4,
            wide: 0.26,
            droop: 0.06,
            chin: 0.2,
            jaw: 0.2,
            cheeks: 0.24,
            burns: 0.2,
            high: 6.0,
            ..Whiskers::NONE
        },
        Beard::JawLine => Whiskers {
            lip: 0.6,
            wide: 0.17,
            chin: 0.016,
            jaw: 0.016,
            high: -28.0,
            ..Whiskers::NONE
        },
        Beard::Chevron => Whiskers {
            lip: 1.3,
            moustache: Moustache::Chevron,
            wide: 0.19,
            droop: 0.04,
            ..Whiskers::NONE
        },
        Beard::WaxedPoints => Whiskers {
            lip: 0.8,
            moustache: Moustache::Points,
            wide: 0.36,
            droop: -0.03,
            ..Whiskers::NONE
        },
        Beard::PointsAndChin => Whiskers {
            lip: 0.8,
            moustache: Moustache::Points,
            wide: 0.32,
            droop: -0.02,
            chin: 0.3,
            join: 0.0,
            ..Whiskers::NONE
        },
        Beard::ChevronAndStubble => Whiskers {
            lip: 1.2,
            moustache: Moustache::Chevron,
            wide: 0.18,
            shade: 0.5,
            ..Whiskers::NONE
        },
        Beard::FlaredSideburns => Whiskers {
            burns: 0.14,
            flare: 0.8,
            ..Whiskers::NONE
        },
        Beard::FlaredAndMoustache => Whiskers {
            lip: 1.0,
            burns: 0.16,
            join: 0.0,
            flare: 1.0,
            ..Whiskers::NONE
        },
        Beard::CurlyBeard => Whiskers {
            lip: 1.1,
            droop: 0.06,
            chin: 0.18,
            jaw: 0.15,
            cheeks: 0.14,
            burns: 0.1,
            outline: Outline::Square,
            curl: 0.8,
            ..Whiskers::NONE
        },
        Beard::ShortCurly => Whiskers {
            lip: 1.0,
            wide: 0.19,
            chin: 0.09,
            jaw: 0.09,
            cheeks: 0.09,
            burns: 0.07,
            curl: 1.0,
            ..Whiskers::NONE
        },
        Beard::LongCurly => Whiskers {
            lip: 1.0,
            wide: 0.22,
            droop: 0.12,
            chin: 0.95,
            jaw: 0.18,
            cheeks: 0.18,
            burns: 0.12,
            curl: 0.7,
            ..Whiskers::NONE
        },
        Beard::CurlyChops => Whiskers {
            cheeks: 0.12,
            burns: 0.14,
            high: -24.0,
            curl: 0.9,
            ..Whiskers::NONE
        },
        _ => return None,
    })
}
