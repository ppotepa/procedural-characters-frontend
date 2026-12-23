//! What is worn besides the garment itself, the same for both portraits.
use super::Color;

/// The pattern of the garment's cloth, in the top's colour and the accent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weave {
    #[default]
    Plain,
    Stripes,
    Check,
    /// A few sewn-on squares of another cloth.
    Patches,
}

/// What a trade wears over the garment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    /// A bib and its two straps.
    Apron,
    /// A heavier bib, darker, with rivets at the straps.
    LeatherApron,
    /// A loose overgarment gathered at a yoke, that hides the garment.
    Smock,
    /// A broad panel down the front with a border and a sign.
    Tabard,
    /// Two open fronts, the garment seen between them.
    Waistcoat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Neckwear {
    Scarf,
    /// A tailor's tape round the neck, both ends down the front.
    Tape,
    /// A chain of office with a medal.
    Chain,
    /// The strap of a pouch across the chest.
    Strap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wear {
    pub weave: Weave,
    pub over: Option<Over>,
    pub over_color: Color,
    pub neck: Option<Neckwear>,
    pub neck_color: Color,
}

impl Default for Wear {
    fn default() -> Self {
        Self {
            weave: Weave::Plain,
            over: None,
            over_color: Color::hex(0xd8cdb4),
            neck: None,
            neck_color: Color::hex(0xc6b79f),
        }
    }
}
