//! The cuts of hair, as data: where each grows, how its locks run and what it has besides them.
use super::hair::{line, line_temples, Hairline, Run};
use super::math::{mix, step};
use super::person::Cut;

/// What a cut has besides its locks.
#[derive(Clone, Copy)]
pub(super) enum Extra {
    None,
    Ponytail,
    Bun,
    HalfUp,
    HighTail,
    Braid,
    TwinBraids,
    Crown,
    LowBun,
}

/// What a cut has over the brow besides what its locks do there.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Bangs {
    None,
    /// Two lobes from a parting in the middle, down to the cheekbones.
    Curtains,
}

/// How a cut grows: `count` locks of `len` and `width` (none: only roots); `lift`: how full; `fall`: how soon it hangs;
/// `fringe`: how low over the brow.
#[derive(Clone, Copy)]
pub(super) struct CutStyle {
    pub low: Hairline,
    pub high: Option<Hairline>,
    pub thin: Option<f64>,
    /// A shorter cut beneath: its hairline and how much skin shows.
    pub under: Option<(Hairline, f64)>,
    pub run: Run,
    pub count: f64,
    pub len: f64,
    pub width: f64,
    pub lift: f64,
    pub fall: f64,
    pub messy: f64,
    pub fringe: Option<f64>,
    pub stop: Option<f64>,
    pub wave: Option<[f64; 2]>,
    pub steps: usize,
    pub extra: Extra,
    pub bangs: Bangs,
    /// How far the person has gone bald, 0 to 7: it is the person's, whatever the cut.
    pub bald: f64,
}

fn locks(low: Hairline, run: Run, count: f64, len: f64, width: f64, lift: f64) -> CutStyle {
    CutStyle {
        low,
        high: None,
        thin: None,
        under: None,
        run,
        count,
        len,
        width,
        lift,
        fall: 0.0,
        messy: 0.12,
        fringe: None,
        stop: None,
        wave: None,
        steps: 0,
        extra: Extra::None,
        bangs: Bangs::None,
        bald: 0.0,
    }
}

fn roots(low: Hairline, thin: f64) -> CutStyle {
    CutStyle {
        thin: Some(thin),
        ..locks(low, Run::Down, 0.0, 0.0, 0.0, 0.0)
    }
}

pub(super) fn style_of(cut: Cut) -> CutStyle {
    use Run::{Back, Centre, Down, Forward, Side};
    match cut {
        Cut::Crop => CutStyle {
            bangs: Bangs::Curtains,
            messy: 0.3,
            stop: Some(-0.06),
            ..locks(
                |d| line_temples(d, 42.0, 12.0, -26.0),
                Side,
                150.0,
                0.34,
                0.034,
                0.08,
            )
        },
        Cut::Buzz => roots(|d| line_temples(d, 45.0, 12.0, -22.0), 0.3),
        Cut::Bob => CutStyle {
            fall: 1.0,
            ..locks(
                |d| line(d, 40.0, 0.0, -30.0),
                Centre,
                150.0,
                0.86,
                0.04,
                0.09,
            )
        },
        Cut::Ponytail => CutStyle {
            bangs: Bangs::Curtains,
            extra: Extra::Ponytail,
            ..locks(
                |d| line(d, 44.0, 6.0, -28.0),
                Back,
                130.0,
                0.62,
                0.036,
                0.03,
            )
        },
        Cut::Waves => CutStyle {
            fall: 1.0,
            wave: Some([0.03, 1.25]),
            ..locks(
                |d| line(d, 38.0, 0.0, -30.0),
                Side,
                170.0,
                1.25,
                0.042,
                0.11,
            )
        },
        Cut::Curls => CutStyle {
            messy: 0.55,
            wave: Some([0.03, 1.5]),
            steps: 10,
            ..locks(|d| line(d, 40.0, 0.0, -32.0), Down, 299.0, 0.5, 0.05, 0.15)
        },
        Cut::SidePart => CutStyle {
            stop: Some(-0.1),
            ..locks(
                |d| line_temples(d, 42.0, 10.0, -28.0),
                Side,
                160.0,
                0.52,
                0.036,
                0.1,
            )
        },
        Cut::Pixie => CutStyle {
            messy: 0.55,
            fringe: Some(0.17),
            ..locks(
                |d| line(d, 38.0, 0.0, -32.0),
                Forward,
                221.0,
                0.36,
                0.05,
                0.1,
            )
        },
        Cut::Long => CutStyle {
            fall: 1.0,
            steps: 12,
            ..locks(
                |d| line(d, 40.0, 2.0, -30.0),
                Centre,
                180.0,
                1.75,
                0.042,
                0.07,
            )
        },
        Cut::Bun => CutStyle {
            extra: Extra::Bun,
            ..locks(
                |d| line(d, 43.0, 6.0, -28.0),
                Back,
                130.0,
                0.55,
                0.036,
                0.03,
            )
        },
        Cut::CloseCurls => CutStyle {
            messy: 1.4,
            wave: Some([0.026, 2.2]),
            steps: 5,
            ..locks(
                |d| line(d, 43.0, 9.0, -26.0),
                Down,
                420.0,
                0.13,
                0.026,
                0.07,
            )
        },
        Cut::Bowl => CutStyle {
            fringe: Some(0.12),
            stop: Some(-0.02),
            ..locks(|d| line(d, 30.0, 2.0, -6.0), Down, 190.0, 0.58, 0.042, 0.1)
        },
        Cut::Undercut => CutStyle {
            under: Some((|d| line(d, 46.0, 12.0, -22.0), 0.4)),
            ..locks(|d| line(d, 46.0, 44.0, 40.0), Back, 110.0, 0.6, 0.038, 0.13)
        },
        Cut::Ringlets => CutStyle {
            fall: 1.0,
            wave: Some([0.05, 1.15]),
            steps: 18,
            ..locks(
                |d| line(d, 38.0, 0.0, -28.0),
                Centre,
                125.0,
                1.15,
                0.05,
                0.08,
            )
        },
        Cut::CentrePart => CutStyle {
            fall: 1.0,
            ..locks(
                |d| line(d, 41.0, 6.0, -30.0),
                Centre,
                160.0,
                1.05,
                0.04,
                0.08,
            )
        },
        Cut::HalfUp => CutStyle {
            fall: 0.6,
            steps: 11,
            extra: Extra::HalfUp,
            ..locks(|d| line(d, 43.0, 4.0, -28.0), Back, 170.0, 1.45, 0.04, 0.05)
        },
        Cut::HighTail => CutStyle {
            bangs: Bangs::Curtains,
            extra: Extra::HighTail,
            ..locks(
                |d| line(d, 44.0, 8.0, -24.0),
                Back,
                130.0,
                0.55,
                0.036,
                0.02,
            )
        },
        Cut::Braid => CutStyle {
            extra: Extra::Braid,
            ..locks(
                |d| line(d, 43.0, 4.0, -30.0),
                Back,
                140.0,
                0.62,
                0.036,
                0.04,
            )
        },
        Cut::TwinBraids => CutStyle {
            extra: Extra::TwinBraids,
            ..locks(
                |d| line(d, 42.0, 0.0, -30.0),
                Centre,
                140.0,
                0.5,
                0.036,
                0.04,
            )
        },
        Cut::Crown => CutStyle {
            extra: Extra::Crown,
            ..locks(
                |d| line(d, 44.0, 4.0, -28.0),
                Centre,
                140.0,
                0.45,
                0.036,
                0.03,
            )
        },
        Cut::LowBun => CutStyle {
            extra: Extra::LowBun,
            ..locks(
                |d| line(d, 43.0, 2.0, -32.0),
                Centre,
                140.0,
                0.6,
                0.036,
                0.05,
            )
        },
        Cut::Receding => CutStyle {
            messy: 0.08,
            ..locks(
                |d| {
                    mix(
                        mix(
                            mix(52.0, 74.0, step(5.0, 28.0, d)),
                            10.0,
                            step(36.0, 68.0, d),
                        ),
                        -26.0,
                        step(96.0, 126.0, d),
                    )
                },
                Back,
                130.0,
                0.4,
                0.034,
                0.03,
            )
        },
        Cut::Tonsure => CutStyle {
            high: Some(|d| mix(44.0, 50.0, step(60.0, 110.0, d))),
            messy: 0.08,
            fringe: Some(0.17),
            ..locks(
                |d| {
                    mix(
                        mix(26.0, 2.0, step(50.0, 80.0, d)),
                        -28.0,
                        step(96.0, 126.0, d),
                    )
                },
                Down,
                170.0,
                0.26,
                0.034,
                0.03,
            )
        },
        Cut::Forelock => CutStyle {
            high: Some(|d| {
                if d < 30.0 {
                    82.0
                } else {
                    mix(
                        mix(6.0, 20.0, step(52.0, 80.0, d)),
                        34.0,
                        step(90.0, 130.0, d),
                    )
                }
            }),
            fringe: Some(0.2),
            ..locks(
                |d| {
                    if d < 30.0 {
                        62.0
                    } else {
                        mix(
                            mix(34.0, 4.0, step(40.0, 74.0, d)),
                            -26.0,
                            step(96.0, 126.0, d),
                        )
                    }
                },
                Forward,
                190.0,
                0.3,
                0.034,
                0.06,
            )
        },
        Cut::Shaved => roots(|d| line(d, 47.0, 14.0, -20.0), 0.68),
    }
}
