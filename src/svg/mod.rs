//! The frontal vector portrait: a tree built once per person, then restyled and posed.
//!
//! ```
//! use procedural_characters::{character::{actors, Pose}, svg::{render, Options, Style}};
//! let svg = render(&actors()[0], &Pose::default(), &Style::NATURAL, &Options::default());
//! assert!(svg.starts_with("<svg"));
//! ```
mod accessories;
mod age;
mod art;
mod base;
mod beards;
mod bust;
mod cuts;
mod details;
pub mod dom;
mod eye;
mod features;
mod garments;
mod geometry;
mod hair;
mod hats;
mod height;
mod life;
pub mod light;
mod marks;
mod materials;
mod paint;
pub mod path;
mod plaits;
mod radiance;
pub mod raster;
mod relief;
mod rig;
mod shading;
mod shape;
mod specks;
mod strands;
pub mod style;
#[cfg(test)]
mod tests;
mod village_hats;
mod wear;
mod wounds;

pub use crate::window::View;
pub use rig::{render, Options, Portrait};
pub use style::{EyeShape, Light, Relief, Style};

use dom::Node;

/// One eye of the rig and the nodes the pose moves.
pub(crate) struct Eye {
    /// Centre of the eye in portrait units.
    pub anchor: [f64; 2],
    /// Centre before the person's own offsets, and those offsets.
    pub base: [f64; 2],
    pub dx: f64,
    pub dy: f64,
    /// Image-left -1, image-right 1.
    pub sign: f64,
    /// Transform that fits the eyebrow to the width of the eye.
    pub brow_width: String,
    pub cheek: Node,
    /// Group around the eyebrow.
    pub wrapper: Node,
    pub lid: Node,
    pub iris: Node,
    /// Outline in the clip path, the white, the line of the upper lid.
    pub paths: [Node; 3],
}
