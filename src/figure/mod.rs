//! A whole person on a jointed skeleton: walking, working, feeling, dressed, drawn as pixels, ink or a painting.
//!
//! A [`person::Person`] in a moment ([`actor::Actor`]) takes a [`pose::Pose`]; its [`pose::Skeleton`] carries curved
//! sheets ([`scene::Scene`]), and a [`picture::Painter`] draws them in a [`style::Style`]. The portrait and the figure
//! of a game each have a style of their own over shared profiles ([`style::Styles`]), and each is flat or solid.
//!
//! Every picture is a function of what goes in: no lots are drawn and nothing is remembered.
pub mod actor;
mod arms;
mod beard;
mod bearing;
mod bench;
mod blow;
mod bodies;
mod build;
mod cap;
#[cfg(test)]
mod checks;
mod cloak;
mod cloth;
mod clothes;
mod clump;
mod coat;
mod cuts;
mod drape;
mod dress;
mod face;
mod flow;
mod front;
mod gait;
mod hair;
pub mod hairdo;
mod hands;
mod hats;
mod headcloth;
mod helms;
mod json;
mod leg;
mod light;
mod lying;
mod manner;
pub mod math;
mod mood;
mod motion;
mod over;
mod packs;
pub mod pair;
pub mod pass;
mod people;
pub mod person;
pub mod picture;
mod plight;
mod plume;
pub mod pose;
mod props;
mod raster;
pub mod scene;
pub mod sit;
mod scalp;
mod sheets;
mod skull;
mod standing;
mod state;
mod stride;
pub mod style;
mod text;
mod ties;
mod tools;
mod trim;
mod trunk;
mod work;
mod worn;
mod wounds;
pub use build::{build_figure, paint, Seen};
pub use gait::{beat_of, pace_time, start_phase, stride_of, tempo_of, travel};
pub use pass::{pass_over, pass_time};
pub use text::Settings;
#[cfg(test)]
mod tests;
