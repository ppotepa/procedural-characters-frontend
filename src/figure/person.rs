//! Who is drawn: what a person looks like and wears, what they feel, and how they stand to another. Plain data.
use super::style::words;

pub use super::hairdo::{
    Brows, Ends, Front, Hairdo, Moustache, Outline, Run, Shave, Tie, Whiskers,
};

words!(
    /// The cuts of hair that have a name. The first 25 are those the people of the checks are drawn from.
    Cut {
        Crop "crop",
        Buzz "buzz",
        Bob "bob",
        Ponytail "ponytail",
        Waves "waves",
        Curls "curls",
        SidePart "sidePart",
        Pixie "pixie",
        Long "long",
        Bun "bun",
        CloseCurls "closeCurls",
        Bowl "bowl",
        Undercut "undercut",
        Ringlets "ringlets",
        CentrePart "centrePart",
        HalfUp "halfUp",
        HighTail "highTail",
        Braid "braid",
        TwinBraids "twinBraids",
        Crown "crown",
        LowBun "lowBun",
        Receding "receding",
        Tonsure "tonsure",
        Forelock "forelock",
        Shaved "shaved",
        // hair that is shaven, cropped to its roots or standing on end.
        Stubbled "stubbled",
        BrushCut "brushCut",
        FlatTop "flatTop",
        HighAndTight "highAndTight",
        SmallTonsure "smallTonsure",
        Wreath "wreath",
        LongWreath "longWreath",
        CombOver "combOver",
        Spikes "spikes",
        Mohawk "mohawk",
        Crest "crest",
        FadedCrop "fadedCrop",
        WidowsPeak "widowsPeak",
        // short hair: above the jaw.
        ShortFringe "shortFringe",
        ForwardCrop "forwardCrop",
        TaperedPart "taperedPart",
        SlickBack "slickBack",
        Tousled "tousled",
        Cowlick "cowlick",
        SweptPixie "sweptPixie",
        Quiff "quiff",
        Pompadour "pompadour",
        Curtains "curtains",
        MopTop "mopTop",
        HighBowl "highBowl",
        UndercutSwept "undercutSwept",
        Mullet "mullet",
        ShortWaves "shortWaves",
        SideSweep "sideSweep",
        Wispy "wispy",
        // hair from the jaw to the shoulders, and hair that is a mass of curls.
        BluntBob "bluntBob",
        Pageboy "pageboy",
        FlickBob "flickBob",
        AngledBob "angledBob",
        WavyBob "wavyBob",
        FringeBob "fringeBob",
        CurlyBob "curlyBob",
        LongBob "longBob",
        ShoulderFringe "shoulderFringe",
        SweptBack "sweptBack",
        Shag "shag",
        CurledEnds "curledEnds",
        Unkempt "unkempt",
        Mane "mane",
        RoundCurls "roundCurls",
        BigRoundCurls "bigRoundCurls",
        TaperedCurls "taperedCurls",
        // long hair worn loose.
        LongFringe "longFringe",
        LongSidePart "longSidePart",
        DeepWaves "deepWaves",
        LongCurtains "longCurtains",
        LongSweptBack "longSweptBack",
        VeryLong "veryLong",
        LongLayers "longLayers",
        LongSwept "longSwept",
        Wild "wild",
        LongCurls "longCurls",
        // hair that is tied: tails, knots and plaits.
        LowTail "lowTail",
        TopTail "topTail",
        SideTail "sideTail",
        TwinTails "twinTails",
        HighTwinTails "highTwinTails",
        LongTail "longTail",
        StubTail "stubTail",
        Queue "queue",
        RatTail "ratTail",
        HalfBun "halfBun",
        FringeTail "fringeTail",
        MidBun "midBun",
        TwinBuns "twinBuns",
        EarBuns "earBuns",
        TopKnot "topKnot",
        BigBun "bigBun",
        FringeBun "fringeBun",
        LongBraid "longBraid",
        SideBraid "sideBraid",
        ShortTwinBraids "shortTwinBraids",
        HighBraid "highBraid",
        FringeBraid "fringeBraid",
        ShavenBraid "shavenBraid",
        CrownAndLong "crownAndLong",
        HalfUpWaves "halfUpWaves",
        /// Shaven sides that pass into the hair without a line: low, at the middle and high on the head, down to
        /// the bare skin, at the nape alone, and under close curls.
        LowFade "lowFade",
        MidFade "midFade",
        HighFade "highFade",
        SkinFade "skinFade",
        Taper "taper",
        FadedCurls "fadedCurls",
        LongTwinBraids "longTwinBraids",
        FringeTwinBraids "fringeTwinBraids",
        LowTwinBraids "lowTwinBraids",
        CrownAndFringe "crownAndFringe",
        HalfUpFringe "halfUpFringe",
        HalfUpCurls "halfUpCurls",
        LooseRinglets "looseRinglets",
        FringeRinglets "fringeRinglets",
        ShoulderRinglets "shoulderRinglets",
        ShavenTail "shavenTail",
        ShortPlait "shortPlait",
        FringeLowBun "fringeLowBun",
        LooseLowBun "looseLowBun",
        SmallBun "smallBun",
        MessyBun "messyBun",
        FadedSidePart "fadedSidePart",
        RaggedCrop "raggedCrop",
        RecedingCrop "recedingCrop",
        ThinOnTop "thinOnTop",
        RecedingSwept "recedingSwept",
        ScalpLock "scalpLock",
        ForelockAndStubble "forelockAndStubble",
        ShavenShadow "shavenShadow",
        ShavenReceded "shavenReceded",
        TemplePlaits "templePlaits",
        TemplePlaitsWaves "templePlaitsWaves",
        TemplePlaitsMane "templePlaitsMane",
        TemplePlaitsShort "templePlaitsShort",
        CrownAndWaves "crownAndWaves",
        Locks "locks",
        SmallBraids "smallBraids",
        ShoulderLocks "shoulderLocks",
        RowBraids "rowBraids",
        Twists "twists",
        RowBraidsTail "rowBraidsTail",
        RowBraidsBun "rowBraidsBun",
        LocksHalfUp "locksHalfUp",
        BoundTail "boundTail",
        LongBoundTail "longBoundTail",
        ShavenBoundTail "shavenBoundTail",
        TendrilBun "tendrilBun",
        TendrilLowBun "tendrilLowBun",
        TendrilBraid "tendrilBraid",
        TendrilTail "tendrilTail",
        TendrilCrown "tendrilCrown",
        OneSideShaven "oneSideShaven",
        OneSideBraid "oneSideBraid",
        Loops "loops",
        LongLoops "longLoops",
        FringeLoops "fringeLoops",
        SideKnot "sideKnot",
        SideKnotAndEnd "sideKnotAndEnd",
        BandLong "bandLong",
        BandWaves "bandWaves",
        BandBob "bandBob",
        BandCrop "bandCrop",
    }
);
words!(
    Hat {
        None "none",
        Coif "coif",
        Kerchief "kerchief",
        Headscarf "headscarf",
        Hood "hood",
        FeltCap "feltCap",
        Beret "beret",
        Brimmed "brimmed",
        Straw "straw",
        Helmet "helmet",
        KettleHat "kettleHat",
        MailCoif "mailCoif",
        GreatHelm "greatHelm",
        Bascinet "bascinet",
    }
);
words!(
    /// The beards and moustaches that have a name. The first 10 are those the people of the checks are drawn from.
    Beard {
        None "none",
        Stubble "stubble",
        Moustache "moustache",
        LongMoustache "longMoustache",
        Sideburns "sideburns",
        Goatee "goatee",
        Trimmed "trimmed",
        Full "full",
        Long "long",
        Braided "braided",
        Shadow "shadow",
        HeavyStubble "heavyStubble",
        Pencil "pencil",
        Walrus "walrus",
        Handlebar "handlebar",
        Horseshoe "horseshoe",
        WideMoustache "wideMoustache",
        BushyMoustache "bushyMoustache",
        SoulPatch "soulPatch",
        ChinBeard "chinBeard",
        PointAndMoustache "pointAndMoustache",
        CircleBeard "circleBeard",
        Anchor "anchor",
        WideChin "wideChin",
        ChinStrap "chinStrap",
        ChinCurtain "chinCurtain",
        MuttonChops "muttonChops",
        JoinedChops "joinedChops",
        LongSideburns "longSideburns",
        ShortBoxed "shortBoxed",
        Ducktail "ducktail",
        Forked "forked",
        Spade "spade",
        SquareBeard "squareBeard",
        Stiletto "stiletto",
        RoundBeard "roundBeard",
        TwinBraided "twinBraided",
        Hermit "hermit",
        NeckBeard "neckBeard",
        LongForked "longForked",
        MoustacheAndStubble "moustacheAndStubble",
        HandlebarAndChin "handlebarAndChin",
        HangingMoustache "hangingMoustache",
        LongMoustacheAndPatch "longMoustacheAndPatch",
        LongMoustacheAndStubble "longMoustacheAndStubble",
        ShortBraided "shortBraided",
        BraidedAndMoustache "braidedAndMoustache",
        LongPointed "longPointed",
        LongAndWide "longAndWide",
        Patriarch "patriarch",
        SideburnsAndStubble "sideburnsAndStubble",
        StubbleAndPatch "stubbleAndPatch",
        ShortFull "shortFull",
        BushyFull "bushyFull",
        JawLine "jawLine",
        Chevron "chevron",
        WaxedPoints "waxedPoints",
        PointsAndChin "pointsAndChin",
        ChevronAndStubble "chevronAndStubble",
        FlaredSideburns "flaredSideburns",
        FlaredAndMoustache "flaredAndMoustache",
        CurlyBeard "curlyBeard",
        ShortCurly "shortCurly",
        LongCurly "longCurly",
        CurlyChops "curlyChops",
    }
);
words!(
    Outfit {
        Tunic "tunic",
        LacedShirt "lacedShirt",
        Kaftan "kaftan",
        Gown "gown",
        Robe "robe",
        FurCoat "furCoat",
        Jerkin "jerkin",
        Gambeson "gambeson",
        Plate "plate",
        Mail "mail",
    }
);
words!(
    /// What is worn over the clothes.
    Over {
        None "none",
        Apron "apron",
        LeatherApron "leatherApron",
        Tabard "tabard",
        Waistcoat "waistcoat",
        Cloak "cloak",
    }
);
words!(
    Carry {
        None "none",
        Backpack "backpack",
        Basket "basket",
        Sack "sack",
        Shield "shield",
    }
);
words!(
    /// What the right hand holds when no work calls for a tool.
    Held {
        None "none",
        Sword "sword",
        Knife "knife",
        Spear "spear",
        Bow "bow",
    }
);
words!(
    /// How a person of a calling carries themselves and moves.
    Bearing {
        Plain "plain",
        Guard "guard",
        Labourer "labourer",
        Trader "trader",
        Scholar "scholar",
        Proud "proud",
    }
);
words!(
    Weave {
        Plain "plain",
        Stripes "stripes",
        Check "check",
        Patches "patches",
    }
);
words!(
    Eyes {
        Round "round",
        Almond "almond",
        Narrow "narrow",
        Drooping "drooping",
        Wide "wide",
    }
);
words!(
    Nose {
        Straight "straight",
        Hooked "hooked",
        Button "button",
        Broad "broad",
        Long "long",
    }
);
words!(
    Mouth {
        Plain "plain",
        Full "full",
        Thin "thin",
        Smile "smile",
        Stern "stern",
    }
);

pub type Rgb = [u8; 3];
const fn hex(c: u32) -> Rgb {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

macro_rules! colors {
    ($($field:ident $plain:literal,)*) => {
        /// The colour of everything on a person.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub struct Colors { $(pub $field: Rgb,)* }
        impl Colors {
            pub const PLAIN: Colors = Colors { $($field: hex($plain),)* };
            pub const NAMES: &'static [&'static str] = &[$(stringify!($field),)*];
            pub fn named(&mut self, name: &str) -> Option<&mut Rgb> {
                match name { $(stringify!($field) => Some(&mut self.$field),)* _ => None }
            }
        }
    };
}
colors! {
    skin 0xe2b08c, hair 0x5b3a26, coat 0x4d7a5a, trousers 0x6b5a48, boots 0x4a3428, leather 0x7a4f2c, metal 0xd9b45a,
    steel 0xaab6c0, wood 0x8a5f38, basket 0xb98a4e, straw 0xd8b365, eyes 0x2f4a6a, trim 0xd9b45a, band 0xa8483e,
    patch 0x6a5a86, linen 0xd9cdb2, canvas 0x8f7d58, wool 0x6a5a48, felt 0x6d5638, ribbon 0x8a3a34, cloth 0x4a6c94,
    plume 0xe9e2d0, fur 0xa98a68, cloak 0x5a3040,
}

/// What stays with a person.
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    /// 0.75 slight, 1.5 heavy.
    pub build: f64,
    /// Width of the shoulders, 0.85 to 1.2, and of the hips, 0.85 to 1.25, beside the rest.
    pub shoulders: f64,
    pub hips: f64,
    /// Height beside the average grown person, 0.88 to 1.08.
    pub height: f64,
    /// How full the chest of a woman is, 0 none to 1.
    pub bust: f64,
    /// Width of the waist beside the rest, 0.78 to 1.1.
    pub waist: f64,
    /// Thickness of the neck beside the rest, 0.7 to 1.2.
    pub neck: f64,
    /// In years, 3 to 85.
    pub age: f64,
    /// How grey the hair is, 0 to 1; without it the age says.
    pub grey: Option<f64>,
    /// How far the hair has gone, whatever the cut: 0 none, 3 deep temples, 5 a narrow bridge, 7 a wreath.
    pub balding: f64,
    /// Their own way of moving: any number from 0 to 999. All that differs by chance follows from it.
    pub gait: f64,
    pub bearing: Bearing,
    /// Skill at work, 0 to 100.
    pub skill: f64,
    pub brows: Brows,
    pub jawline: f64,
    pub cheeks: f64,
    pub chin: f64,
    /// How the hair is cut and worn: the measures of a [`Cut`] with a name, or any others.
    pub hair: Hairdo,
    pub hat: Hat,
    /// The hair of the face: the measures of a [`Beard`] with a name, or any others.
    pub whiskers: Whiskers,
    pub outfit: Outfit,
    pub over: Over,
    pub weave: Weave,
    pub eyes: Eyes,
    pub nose: Nose,
    pub mouth: Mouth,
    pub scar: bool,
    pub bandage: bool,
    pub freckles: bool,
    pub flush: bool,
    pub carry: Carry,
    pub held: Held,
    pub colors: Colors,
}
impl Person {
    /// Least and most of what a person may have, and of what a style may make of it.
    pub const BUILD: [f64; 2] = [0.75, 1.5];
    pub const SHOULDERS: [f64; 2] = [0.85, 1.2];
    pub const HIPS: [f64; 2] = [0.85, 1.25];
    pub const HEIGHT: [f64; 2] = [0.88, 1.08];
    pub const BUST: [f64; 2] = [0.0, 1.0];
    pub const WAIST: [f64; 2] = [0.78, 1.1];
    pub const NECK: [f64; 2] = [0.7, 1.2];
    pub const JAW: [f64; 2] = [0.8, 1.2];
    pub const CHEEKS: [f64; 2] = [0.0, 2.0];
    pub const CHIN: [f64; 2] = [0.3, 1.8];

    pub const PLAIN: Person = Person {
        build: 1.0,
        shoulders: 1.0,
        hips: 1.0,
        height: 1.0,
        bust: 0.0,
        waist: 1.0,
        neck: 1.0,
        age: 30.0,
        grey: None,
        balding: 0.0,
        gait: 0.0,
        bearing: Bearing::Plain,
        skill: 60.0,
        brows: Brows::PLAIN,
        jawline: 1.0,
        cheeks: 1.0,
        chin: 1.0,
        hair: Cut::Crop.hairdo(),
        hat: Hat::None,
        whiskers: Whiskers::NONE,
        outfit: Outfit::Tunic,
        over: Over::None,
        weave: Weave::Plain,
        eyes: Eyes::Almond,
        nose: Nose::Straight,
        mouth: Mouth::Plain,
        scar: false,
        bandage: false,
        freckles: false,
        flush: false,
        carry: Carry::None,
        held: Held::None,
        colors: Colors::PLAIN,
    };
}

words!(
    WoundPart {
        Head "head",
        Face "face",
        Arm "arm",
        Body "body",
        Leg "leg",
    }
);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Wound {
    pub part: WoundPart,
    pub right: bool,
    /// 1 light, 2 middling, 3 heavy.
    pub depth: u8,
}

/// What passes: feelings and wants, 0 to 100, and wounds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feelings {
    pub anger: f64,
    pub fear: f64,
    pub sadness: f64,
    pub shame: f64,
    pub anxiety: f64,
    pub tired: f64,
    pub cold: f64,
    pub hungry: f64,
    pub wounds: Vec<Wound>,
}

/// What one person holds toward another.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bond {
    /// 0 to 100.
    pub familiarity: f64,
    /// -100 to 100, as are trust and respect.
    pub liking: f64,
    pub trust: f64,
    pub respect: f64,
    /// 0 to 100, as are the last two.
    pub fear: f64,
    pub hostility: f64,
    pub resentment: f64,
}
