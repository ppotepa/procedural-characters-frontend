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
}
