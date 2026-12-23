//! The scalp: where the hair grows, how high it stands and the shell that follows from that.
use super::super::head::Head;
use super::super::mesh::{bump, mix, smooth};
use crate::character::{Cut, Hat};
use std::f64::consts::PI;

/// The choices of one head of hair, shared by the shell and the roots of every strand.
pub(super) struct Scalp<'a> {
    pub head: &'a Head,
    pub cut: Cut,
    pub hat: Option<Hat>,
    pub start: f64,
    pub clear: f64,
    pub phase: f64,
    pub sign: f64,
    pub part: f64,
    pub lift: f64,
    pub front_y: f64,
    pub temple: f64,
    pub offset: f64,
    /// How far the hairline has gone back.
    pub recede: f64,
}

impl Scalp<'_> {
    pub fn tied(&self) -> bool {
        self.cut.is_tied()
    }

    /// The lower boundary of the hair at an angle from the front.
    pub fn edge(&self, a: f64) -> f64 {
        // Two bays open at the temples, with a point left between them.
        let turn = a.sin().atan2(a.cos()).abs();
        let gone = self.recede * (70.0 * bump(turn - 0.55, 0.3) + 16.0 * bump(turn, 0.25));
        self.whole_edge(a) - gone
    }

    fn whole_edge(&self, a: f64) -> f64 {
        if let Some(line) = own_line(self.cut, a) {
            // The hairline of a receding head is two smooth bays.
            let ragged = if self.cut == Cut::Receding { 0.0 } else { 3.0 };
            return (self.start + 1.0).max(line + ragged * (a * 11.0 - self.phase).sin());
        }
        // Some short cuts are left longer at the sides.
        let low = match self.cut {
            Cut::SidePart => 62.0 * smooth(-self.sign * a.sin() * 1.6 - 0.4),
            Cut::Pixie => 42.0 * bump(a.sin().abs() - 1.0, 0.25),
            _ => 0.0,
        };
        let f = a.cos();
        let side = a.sin();
        let angle = f.clamp(-1.0, 1.0).acos();
        let shape = self.front_y
            + side * self.offset
            + 87.0 * smooth((0.73 - f) / 0.68)
            + 98.0 * smooth(-f / 0.91);
        let temples = -self.temple * bump(angle - 0.82, 0.29) + 15.0 * bump(angle - 1.24, 0.14);
        let fringe = 6.0 * (a * 4.0 + self.phase).sin()
            + 3.0 * (a * 11.0 - self.phase).cos()
            + 2.0 * (a * 31.0 + self.phase).sin();
        let notch = if self.tied() || self.cut == Cut::Buzz {
            4.0
        } else {
            -6.0
        };
        (self.start + 1.0).max(shape + temples + fringe + low + notch * bump(a - self.part, 0.17))
    }

    /// The polar angle runs from the front (+Z) through the temple to the nape. Rest roots use exactly the
    /// same sampled face and occiput as the skull.
    pub fn root(&self, a: f64, y: f64) -> [f64; 3] {
        let row = self.head.profile(y);
        let c = a.cos();
        let x = row.center + a.sin() * row.width;
        let z = if c > 0.0 {
            self.head.depth(x, y)
        } else {
            row.side + (row.side - row.back) * c
        };
        [x, y, z]
    }

    pub fn shell(&self, a: f64, v: f64, amount: f64, extra: f64) -> [f64; 3] {
        let buzz = self.cut == Cut::Buzz;
        let curls = self.cut == Cut::Curls;
        let y = mix(self.top(a), self.edge(a), v * v);
        let [x, _, z] = self.root(a, y);
        let s = a.sin();
        let c = a.cos();
        // A wreath is as thick at its upper edge as below.
        let ring = matches!(self.cut, Cut::Tonsure | Cut::Forelock) && self.hat.is_none();
        let t = if ring {
            (v * PI).sin().max(0.0).sqrt()
        } else {
            (v * PI / 2.0).sin()
        };
        let swirl = a * 15.0 + 3.0 * (v * 3.0 + self.phase).sin() + v * self.sign * 2.0;
        let wave = 1.9 * swirl.sin()
            + 1.4 * (a * 31.0 + swirl * 0.6 + v * 5.0).cos()
            + 0.78 * (a * 62.0 + 6.0 * v).sin();
        let curl = 6.0 * (13.0 * a + v * 15.0).sin()
            + 4.0 * (18.0 * a - v * 21.0).cos()
            + 3.0 * (27.0 * a + v * 11.0).cos();
        let grain = if buzz {
            0.48 * (68.0 * a + v * 42.0).sin() + 0.45 * (50.0 * a - 19.0 * v).sin()
        } else {
            0.0
        };
        let flow =
            1.0 + 0.22 * c + 0.12 * s * self.phase.sin() + 0.12 * (3.0 * a + self.phase).cos();
        let parting = if buzz || curls || self.tied() || !self.parted() {
            0.0
        } else {
            self.lift * 0.59 * bump(a - self.part - 0.1 * (v * 4.0).sin(), 0.072) * smooth(c)
        };
        // A bowl keeps its weight down to the line where it is cut.
        let edge = match self.cut {
            Cut::Buzz => 0.81,
            Cut::Bowl => 0.975,
            _ => 0.91,
        };
        let width = match self.cut {
            Cut::Buzz => 0.19,
            Cut::Bowl => 0.025,
            _ => 0.09,
        };
        let taper = 1.0 - smooth((v - edge) / width);
        let rise = if let Some(hat) = self.hat {
            let band = if hat == Hat::Beret {
                210.0 + 15.0 * c.max(0.0) + 6.0 * s
            } else {
                self.start
            };
            4.0 * smooth((y - band) / (self.clear - self.start).max(14.0))
        } else {
            let texture = match self.cut {
                Cut::Curls => curl,
                Cut::CloseCurls => 6.0 * (17.0 * a).sin() * (v * 23.0).sin(),
                Cut::Buzz => wave * 0.23,
                Cut::Bowl => wave * 0.4,
                _ => wave,
            };
            self.lift * self.swell(a) * mix(1.0, flow, t) + t * (texture + grain - parting)
        };
        let h = (rise * self.mask(a) * taper - 0.38 * (1.0 - taper)) * amount + extra;
        let outward = if self.hat.is_some() { 1.0 } else { t };
        let up = if self.hat.is_some() {
            0.0
        } else {
            h * (v * PI / 2.0).cos()
        };
        [x + s * h * outward, y - up, z + c * h * outward]
    }

    fn parted(&self) -> bool {
        !matches!(
            self.cut,
            Cut::CloseCurls | Cut::Bowl | Cut::Undercut | Cut::Tonsure | Cut::Forelock
        )
    }

    /// Where the hair begins from above.
    fn top(&self, a: f64) -> f64 {
        if self.hat.is_some() {
            return self.start;
        }
        match self.cut {
            Cut::Tonsure => 214.0 + 3.0 * (a * 9.0 + self.phase).sin(),
            Cut::Forelock => mix(self.edge(a), 188.0, self.mask(a)),
            _ => self.start,
        }
    }

    /// 1 where there is hair to raise.
    fn mask(&self, a: f64) -> f64 {
        if self.cut == Cut::Forelock {
            smooth((a.sin().atan2(a.cos()).abs() - 0.8) / 0.25)
        } else {
            1.0
        }
    }

    /// How the height of the hair changes round the head.
    fn swell(&self, a: f64) -> f64 {
        match self.cut {
            // Swept over to one side of the parting.
            Cut::SidePart => 1.0 + 1.1 * (-self.sign * a.sin()).max(0.0),
            Cut::Undercut => 1.0 + 0.45 * (-self.sign * a.sin()) + 0.3 * a.cos().max(0.0),
            _ => 1.0,
        }
    }
}

/// The hairline of a cut that is shaped by it, at an angle from the front.
fn own_line(cut: Cut, a: f64) -> Option<f64> {
    let turn = a.sin().atan2(a.cos()).abs();
    let step = |from: f64, to: f64| smooth((turn - from) / (to - from));
    Some(match cut {
        // Straight round at the brows and over the ears.
        Cut::Bowl => mix(mix(256.0, 352.0, step(0.8, 1.0)), 385.0, step(1.8, 2.6)),
        // Only the top is left long.
        // Down over the ears, with a low fringe.
        Cut::CloseCurls => mix(mix(236.0, 338.0, step(0.8, 1.1)), 385.0, step(1.8, 2.6)),
        Cut::Undercut => mix(mix(200.0, 150.0, step(0.6, 1.0)), 165.0, step(2.0, 2.8)),
        // Two curtains drawn from the middle of the forehead to the sides.
        Cut::CentrePart => mix(168.0, 350.0, step(0.05, 1.15)) + 30.0 * step(1.8, 2.6),
        // A tongue in the middle and a deep bay on each side of it.
        Cut::Receding => {
            let bays = mix(188.0, 112.0, step(0.12, 0.42));
            mix(mix(bays, 292.0, step(0.75, 1.15)), 382.0, step(1.7, 2.5))
        }
        Cut::Tonsure => mix(mix(262.0, 332.0, step(0.75, 1.1)), 385.0, step(1.8, 2.6)),
        _ => return None,
    })
}
