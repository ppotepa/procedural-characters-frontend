//! How hair and beard are cut and worn, as plain measures: a hairdo is a row of numbers and small choices, and any of
//! them can be set by itself. Lengths are in head heights, lines on the head in degrees up from its middle.
use super::math::{mix, step};
use super::style::words;

words!(
    /// Which way hair is combed over the head.
    Run {
        /// From the crown down all round.
        Down "down",
        Back "back",
        /// Away from a parting at the side.
        Side "side",
        /// Away from a parting in the middle.
        Centre "centre",
        Forward "forward",
    }
);
words!(
    /// What the hair does over the brow.
    Front {
        /// Combed away with the rest.
        Away "away",
        /// Cut to a line over the brow.
        Fringe "fringe",
        /// Two lobes from a parting in the middle, down to the cheekbones.
        Curtains "curtains",
        /// One sweep across the brow to a side.
        Swept "swept",
        /// A few thin strands that leave the brow to be seen.
        Wisps "wisps",
        /// Stood up from the brow and rolled back.
        Quiff "quiff",
        /// One lock that falls on the brow.
        Lock "lock",
        /// Combed away, but for one thin strand before each ear that hangs beside the face.
        Tendrils "tendrils",
    }
);
words!(
    /// How hair is tied or plaited.
    Tie {
        None "none",
        /// One tail at the back of the head.
        Tail "tail",
        /// Two tails, one at each side.
        Tails "tails",
        /// One tail at a side.
        SideTail "sideTail",
        /// A knot at the back of the head or on top of it.
        Bun "bun",
        /// Two knots, one at each side.
        Buns "buns",
        /// The hair of the top in a tail, the rest loose.
        HalfTail "halfTail",
        /// The hair of the top in a knot, the rest loose.
        HalfBun "halfBun",
        /// One plait down the back.
        Plait "plait",
        /// Two plaits, one over each shoulder.
        Plaits "plaits",
        /// One plait over a shoulder.
        SidePlait "sidePlait",
        /// A plait round the head.
        Crown "crown",
        /// Two thin plaits that hang from the temples before the ears; the rest of the hair is worn loose.
        TemplePlaits "templePlaits",
        /// A tail at the nape, bound round with a band from its root down most of its length.
        BoundTail "boundTail",
        /// Two plaits, one before each ear, that hang beside the cheek and are looped back up to where they begin.
        Loops "loops",
        /// One knot at the side of the head, over the ear.
        SideKnot "sideKnot",
    }
);
words!(
    /// What of the head is shaven short beside the rest.
    Shave {
        None "none",
        /// The sides and the back, up to a line.
        Sides "sides",
        /// The back of the neck, up to a line.
        Nape "nape",
        /// The crown, in a ring of hair.
        Crown "crown",
        /// All but a strip from the brow over the top to the nape.
        Strip "strip",
        /// All but a tuft over the brow and a wreath round the head.
        Tuft "tuft",
        /// One side of the head, from the temple to behind the ear, up to a line: the side the hair is not combed to.
        OneSide "oneSide",
    }
);
words!(
    /// How the ends of hair are cut.
    Ends {
        /// In points, as they grow.
        Points "points",
        /// To one line.
        Line "line",
        /// To one line and turned under.
        Under "under",
        /// To one line and flicked outward.
        Out "out",
    }
);

/// How a head of hair is cut and worn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hairdo {
    /// The hairline, in degrees up the head: over the brow, at the side and at the nape.
    pub line: [f64; 3],
    /// How many degrees the hairline is drawn back at the temples, as a short cut shows it.
    pub temples: f64,
    /// How many degrees it comes down in a point over the middle of the brow.
    pub peak: f64,
    /// How far the hair is gone at the least, as a head goes bald: 0 to 7 (see `Person::balding`).
    pub gone: f64,
    /// How much of the skin shows through the roots, 0 to 1: 0.08 a full head, 0.3 cropped close, 0.7 shaven. Hair
    /// that has a length and is thin (over 0.1) lets the skin show between its strands.
    pub skin: f64,
    pub shave: Shave,
    /// The line what is shaven goes to, in degrees up the head; for a strip, half its width in degrees.
    pub shave_to: f64,
    /// How much of the skin shows through what is shaven, 0 to 1.
    pub stubble: f64,
    /// Over how many degrees up the head what is shaven passes into the hair over its line, as a barber fades it;
    /// 0: the line of a razor.
    pub fade: f64,
    /// How long the hair is on the top of the head, at the sides and at the back; 0: no more than roots.
    pub top: f64,
    pub sides: f64,
    pub back: f64,
    pub run: Run,
    /// 1: parted, swept and tied on the person's left; -1: on the right.
    pub side: f64,
    /// How far the hair stands off the head, in shares of the head's width.
    pub lift: f64,
    /// How far it stands on end instead of lying, 0 to 1: at 1 the mass on the head is as deep as the hair is long.
    pub stand: f64,
    /// How soon it hangs instead of following the head: 0 follows, 1 hangs.
    pub fall: f64,
    /// How far its ways stray from one another.
    pub messy: f64,
    /// How far a wave goes to the side, and how many waves a way has along its length.
    pub wave: f64,
    pub turns: f64,
    /// How much it curls on the head itself: 0 lies smooth, 1 is a mass of curls.
    pub curl: f64,
    /// How wide a lock is.
    pub lock: f64,
    pub ends: Ends,
    /// The height all of it is cut to, from the middle of the head; none: as long as it grows.
    pub hem: Option<f64>,
    pub front: Front,
    /// How low the front comes over the brow, as a height from the middle of the head: lower is longer.
    pub brow: f64,
    pub tie: Tie,
    /// Where it is tied, in degrees up the back of the head: -15 at the nape, 6 at the middle, 45 high, 80 on top.
    pub tie_at: f64,
    /// How long a tail or a plait hangs from where it is tied.
    pub tail: f64,
    /// How thick a tail, a plait or a knot is beside the usual.
    pub thick: f64,
    /// How strongly the hair shines beside the usual: 0 dull, 1 plain, 2 oiled or wet.
    pub sheen: f64,
    /// How much paler the ends of loose hair are than its roots, as the sun leaves them.
    pub tips: f64,
    /// How far grey comes in strands of its own among hair that keeps its colour, instead of evenly over the whole
    /// head: 0 to 1. How grey the head is, the person says (`Person::grey`).
    pub salt: f64,
    /// How far the strands are twisted into ropes, each as wide as a lock: 0 loose hair, 1 locks or small plaits all
    /// their length; on the skull, rows of them with the skin between.
    pub ropes: f64,
    /// A band of cloth or leather round the head over the hair, across the top of the brow: its width in head
    /// heights, 0 none.
    pub band: f64,
    /// How wide the line of scalp along a parting is, in head heights: 0 none, the hair closes over it. Only hair
    /// that is parted has one (`Run::Centre`, `Run::Side`).
    pub parting: f64,
}

impl Hairdo {
    /// Least and most of each measure, for whoever sets one by itself.
    pub const LINE: [f64; 2] = [-40.0, 60.0];
    pub const TEMPLES: [f64; 2] = [0.0, 14.0];
    pub const PEAK: [f64; 2] = [0.0, 10.0];
    pub const GONE: [f64; 2] = [0.0, 7.0];
    pub const SHARE: [f64; 2] = [0.0, 1.0];
    pub const SHAVE_TO: [f64; 2] = [-30.0, 70.0];
    pub const LENGTH: [f64; 2] = [0.0, 2.2];
    pub const LIFT: [f64; 2] = [0.0, 0.4];
    pub const MESSY: [f64; 2] = [0.0, 1.5];
    pub const WAVE: [f64; 2] = [0.0, 0.08];
    pub const TURNS: [f64; 2] = [0.0, 5.0];
    pub const LOCK: [f64; 2] = [0.02, 0.09];
    pub const HEM: [f64; 2] = [-1.6, 0.3];
    pub const BROW: [f64; 2] = [0.0, 0.3];
    pub const TIE_AT: [f64; 2] = [-25.0, 85.0];
    pub const TAIL: [f64; 2] = [0.1, 2.0];
    pub const THICK: [f64; 2] = [0.5, 1.6];
    pub const FADE: [f64; 2] = [0.0, 40.0];
    pub const SHEEN: [f64; 2] = [0.0, 2.0];
    pub const TIPS: [f64; 2] = [0.0, 0.4];
    pub const BAND: [f64; 2] = [0.0, 0.07];
    pub const PARTING: [f64; 2] = [0.0, 0.02];

    /// A full head of hair cropped to its roots: what every other hairdo is told apart from.
    pub const PLAIN: Hairdo = Hairdo {
        line: [42.0, 10.0, -28.0],
        temples: 0.0,
        peak: 0.0,
        gone: 0.0,
        skin: 0.08,
        shave: Shave::None,
        shave_to: 40.0,
        stubble: 0.4,
        fade: 0.0,
        top: 0.0,
        sides: 0.0,
        back: 0.0,
        run: Run::Down,
        side: 1.0,
        lift: 0.08,
        stand: 0.0,
        fall: 0.0,
        messy: 0.12,
        wave: 0.0,
        turns: 0.0,
        curl: 0.0,
        lock: 0.04,
        ends: Ends::Points,
        hem: None,
        front: Front::Away,
        brow: 0.2,
        tie: Tie::None,
        tie_at: 6.0,
        tail: 0.9,
        thick: 1.0,
        sheen: 1.0,
        tips: 0.0,
        salt: 0.0,
        ropes: 0.0,
        band: 0.0,
        parting: 0.0,
    };

    /// Whether any of it is longer than its roots.
    pub fn grown(&self) -> bool {
        self.long() > 0.0
    }

    /// Its greatest length.
    pub fn long(&self) -> f64 {
        self.top.max(self.sides).max(self.back)
    }

    /// This hairdo a share of the way toward another: at 0 itself, at 1 the other's measures on its own choices. Every
    /// measure lies between the two. The choices stay its own (how it is combed, worn in front, tied, shaven, how it
    /// ends, the side of its parting), and a measure that belongs to a choice moves only where both chose alike: where
    /// the knot sits and how long the tail is, how far up the head is shaven, how low a fringe hangs. Where one of the
    /// two is cut to a line and the other grows as it will, the other's line is taken as lying under all its hair.
    pub fn toward(&self, other: &Hairdo, share: f64) -> Hairdo {
        let t = share.clamp(0.0, 1.0);
        let m = |a: f64, b: f64| mix(a, b, t);
        let alike = |same: bool, a: f64, b: f64| if same { m(a, b) } else { a };
        if t == 0.0 {
            return *self;
        }
        let ends_at = |hair: &Hairdo| {
            hair.hem
                .unwrap_or((0.2 - hair.long()).clamp(Self::HEM[0], Self::HEM[1]))
        };
        let (tied, shaven, worn) = (
            self.tie == other.tie,
            self.shave == other.shave,
            self.front == other.front,
        );
        Hairdo {
            line: [0, 1, 2].map(|n| m(self.line[n], other.line[n])),
            temples: m(self.temples, other.temples),
            peak: m(self.peak, other.peak),
            gone: m(self.gone, other.gone),
            skin: m(self.skin, other.skin),
            shave_to: alike(shaven, self.shave_to, other.shave_to),
            stubble: alike(shaven, self.stubble, other.stubble),
            fade: alike(shaven, self.fade, other.fade),
            top: m(self.top, other.top),
            sides: m(self.sides, other.sides),
            back: m(self.back, other.back),
            lift: m(self.lift, other.lift),
            stand: m(self.stand, other.stand),
            fall: m(self.fall, other.fall),
            messy: m(self.messy, other.messy),
            wave: m(self.wave, other.wave),
            turns: m(self.turns, other.turns),
            curl: m(self.curl, other.curl),
            lock: m(self.lock, other.lock),
            hem: match (self.hem, other.hem) {
                (None, None) => None,
                _ => Some(m(ends_at(self), ends_at(other))),
            },
            brow: alike(worn, self.brow, other.brow),
            tie_at: alike(tied, self.tie_at, other.tie_at),
            tail: alike(tied, self.tail, other.tail),
            thick: m(self.thick, other.thick),
            sheen: m(self.sheen, other.sheen),
            tips: m(self.tips, other.tips),
            salt: m(self.salt, other.salt),
            ropes: m(self.ropes, other.ropes),
            band: m(self.band, other.band),
            parting: m(self.parting, other.parting),
            ..*self
        }
    }

    /// How long the hair is that is rooted at a place: `d` degrees round the head from the front, `lat` degrees up.
    /// The top reaches down to the hairline in front; the sides and the back begin under the crown.
    pub fn length(&self, d: f64, lat: f64) -> f64 {
        let around = mix(self.sides, self.back, step(100.0, 135.0, d));
        let low = mix(self.top, around, step(45.0, 75.0, d));
        mix(low, self.top, step(25.0, 50.0, lat))
    }
}

words!(
    /// The form of a moustache.
    Moustache {
        /// As it grows, to the corners of the mouth.
        Plain "plain",
        /// Its ends hang down beside the mouth.
        Drooping "drooping",
        /// Thick, over the upper lip.
        Walrus "walrus",
        /// Its ends turned up.
        Handlebar "handlebar",
        /// A thin line.
        Pencil "pencil",
        /// Down both sides of the mouth to the jaw.
        Horseshoe "horseshoe",
        /// Thick and straight over the whole upper lip, cut level along the lip and slanting down to the corners.
        Chevron "chevron",
        /// Long thin ends drawn straight out to the sides into points, as wax holds them.
        Points "points",
    }
);
words!(
    /// The lower outline of a beard.
    Outline {
        Round "round",
        Square "square",
        Point "point",
        Fork "fork",
    }
);

/// The hair of the face: how long it is in each place; 0 is shaven.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Whiskers {
    /// How thick the moustache is beside the usual; 0: none.
    pub lip: f64,
    pub moustache: Moustache,
    /// How far the moustache goes to the side, and how far its ends go down.
    pub wide: f64,
    pub droop: f64,
    /// Under the lower lip.
    pub patch: f64,
    pub chin: f64,
    /// Along the jaw, on the cheeks over it, before the ears, and on the neck under the jaw.
    pub jaw: f64,
    pub cheeks: f64,
    pub burns: f64,
    pub neck: f64,
    /// How high on the cheeks it grows, in degrees: -2 as it grows, -6 trimmed to a line.
    pub high: f64,
    /// How far a moustache and a beard grow together round the corners of the mouth, 0 to 1: at 0 the corners are
    /// bare and the moustache stands over a beard of its own, at 1 the ring round the mouth is closed.
    pub join: f64,
    pub outline: Outline,
    /// How much greyer the beard is than the hair of the head, as a share added to the head's; under 0 it greys later.
    pub grey: f64,
    /// How far sideburns widen toward their lower end, 0 to 1: at 0 a strip of one width, at 1 about three times as
    /// wide at the jaw as before the ear.
    pub flare: f64,
    /// How curly the beard is, 0 to 1: at 0 its strands are straight, at 1 it is tight curls, rounder and
    /// shorter for the same length, its edge in lobes.
    pub curl: f64,
    /// How dark the shade of stubble is where the face is not shaven clean, 0 to 1.
    pub shade: f64,
    /// How many plaits its end is in.
    pub plaits: u8,
}

impl Whiskers {
    /// Least and most of each measure.
    pub const LIP: [f64; 2] = [0.0, 1.8];
    pub const WIDE: [f64; 2] = [0.08, 0.4];
    pub const DROOP: [f64; 2] = [-0.08, 0.4];
    pub const LENGTH: [f64; 2] = [0.0, 1.4];
    pub const HIGH: [f64; 2] = [-30.0, 6.0];
    pub const SHARE: [f64; 2] = [0.0, 1.0];
    pub const GREY: [f64; 2] = [-1.0, 1.0];

    /// A face shaven clean.
    pub const NONE: Whiskers = Whiskers {
        lip: 0.0,
        moustache: Moustache::Plain,
        wide: 0.2,
        droop: 0.02,
        patch: 0.0,
        chin: 0.0,
        jaw: 0.0,
        cheeks: 0.0,
        burns: 0.0,
        neck: 0.0,
        high: -2.0,
        join: 1.0,
        outline: Outline::Round,
        grey: 0.0,
        flare: 0.0,
        curl: 0.0,
        shade: 0.0,
        plaits: 0,
    };

    /// Whether any of it is longer than a shade on the skin, the moustache apart.
    pub fn grown(&self) -> bool {
        self.long() > 0.0
    }

    /// Its greatest length, the moustache apart.
    pub fn long(&self) -> f64 {
        [self.patch, self.chin, self.jaw, self.cheeks, self.burns]
            .into_iter()
            .fold(self.neck, f64::max)
    }

    /// These whiskers a share of the way toward others: at 0 themselves. Every measure lies between the two; the form
    /// of the moustache, the outline of the beard and its plaits stay their own. Hair on the lip moves only where both
    /// wear it there, so nobody gains a moustache or loses one on the way.
    pub fn toward(&self, other: &Whiskers, share: f64) -> Whiskers {
        let t = share.clamp(0.0, 1.0);
        let m = |a: f64, b: f64| mix(a, b, t);
        let lipped = self.lip > 0.0 && other.lip > 0.0;
        let alike = |a: f64, b: f64| if lipped { m(a, b) } else { a };
        Whiskers {
            lip: alike(self.lip, other.lip),
            wide: alike(self.wide, other.wide),
            droop: alike(self.droop, other.droop),
            patch: m(self.patch, other.patch),
            chin: m(self.chin, other.chin),
            jaw: m(self.jaw, other.jaw),
            cheeks: m(self.cheeks, other.cheeks),
            burns: m(self.burns, other.burns),
            neck: m(self.neck, other.neck),
            high: m(self.high, other.high),
            join: m(self.join, other.join),
            grey: m(self.grey, other.grey),
            flare: m(self.flare, other.flare),
            curl: m(self.curl, other.curl),
            shade: m(self.shade, other.shade),
            ..*self
        }
    }
}

/// The eyebrows: hair of the face, and a person's own as the cut is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brows {
    /// How thick, as a share of the usual.
    pub thick: f64,
    /// How far the brow rises between its ends, in head heights: a straight one at nothing.
    pub arch: f64,
    /// How far the outer end lies above the inner one, in head heights; below it when negative.
    pub slant: f64,
    /// How far to the side the brow runs, as a share of the usual.
    pub long: f64,
    /// How far from the middle of the face a brow begins, in head heights: the two meet at nothing.
    pub apart: f64,
    /// How unruly, 0 to 1: an uneven edge and hairs that stand out of the line.
    pub bushy: f64,
}

impl Brows {
    pub const THICK: [f64; 2] = [0.5, 1.8];
    pub const ARCH: [f64; 2] = [0.0, 0.04];
    pub const SLANT: [f64; 2] = [-0.02, 0.02];
    pub const LONG: [f64; 2] = [0.75, 1.15];
    pub const APART: [f64; 2] = [0.0, 0.1];
    pub const BUSHY: [f64; 2] = [0.0, 1.0];
    /// The usual brows.
    pub const PLAIN: Brows = Brows {
        thick: 1.0,
        arch: 0.018,
        slant: 0.0,
        long: 1.0,
        apart: 0.07,
        bushy: 0.0,
    };
}
