//! What life has left on a person, the same for both portraits. Every strength is 0 (none) to 1.

/// What the hands and face of a trade are dusted with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dirt {
    /// Dark smudges on the cheek, the forehead and the nose.
    #[default]
    Soot,
    /// Pale dust on the cheeks, the brow and the front of the hair.
    Flour,
    /// Grey-brown smears and drops.
    Clay,
    /// Fine light specks, also in the hair and on the shoulders.
    Sawdust,
    /// One or two small dark blue spots.
    Ink,
    /// Brown earth on the cheeks and the chin.
    Soil,
}

/// What made a hurt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HurtKind {
    Bruise,
    #[default]
    Cut,
    /// Torn by a tusk: broad and ragged.
    Gore,
}

/// Where a hurt sits in a portrait.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HurtPart {
    #[default]
    Brow,
    Cheek,
    Jaw,
}

/// How far a hurt has healed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Healing {
    /// Open and red.
    #[default]
    Fresh,
    /// Under a linen dressing: a band round the brow, a patch on the cheek, a cloth under the chin.
    Dressed,
    /// A dark crust.
    Scab,
    /// A pink mark.
    Fading,
    /// A pale line that stays.
    Scar,
}

/// One hurt on the face; none when `depth` is 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hurt {
    pub kind: HurtKind,
    pub part: HurtPart,
    /// The side of the picture: -1 the left, 1 the right.
    pub side: f64,
    /// 0 none, 1 heavy.
    pub depth: f64,
    pub healing: Healing,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marks {
    /// A scar down one cheek, on the side of the parting: at 1 long and pale, at 0.3 short and faint.
    pub scar: f64,
    /// A linen band round the forehead, over the hair and under a hat.
    pub bandage: f64,
    /// A bruise at the cheekbone under one eye.
    pub bruise: f64,
    /// Blood gone from the skin and the lips.
    pub pallor: f64,
    /// Dark rings under the eyes.
    pub rings: f64,
    /// Hollow cheeks of hunger.
    pub hollow: f64,
    /// Red cheeks, nose and ears of the cold.
    pub flush: f64,
    /// Hair darker, flatter and in strings, drops on the skin.
    pub wet: f64,
    pub dirt: f64,
    pub dirt_kind: Dirt,
    /// The hurts on the face. They come beside `scar`, `bandage` and `bruise`, which stay.
    pub hurts: [Hurt; 3],
    /// An arm in a linen sling over the garment, 0 or 1, and the side it is on as in `Hurt::side`.
    pub sling: f64,
    pub sling_side: f64,
}
