//! The viewer of the choreographies: a battle with the Pokémon that attacks and its target, the place of the battle,
//! the camera, the models and the particles, played frame after frame as the game plays the file.

mod assets;
mod clip;
mod cutscene;
mod debris;
mod layout;
mod math;
mod raster;
mod rest;
mod scene;
mod sim;
mod viewer;

pub use clip::{CameraClip, Shot};
pub use assets::{place_from_bytes, Choice, Library, Place};
pub use cutscene::{Cutscene, CutsceneViewer, BOTTOM, TOP};
pub use raster::Canvas;
pub use scene::{picture, piece_kind, piece_picture, piece_start, PieceKind, Surroundings, PLACES};
pub use sim::{default_camera, Run, Setup, State, ATTACKER, TARGET};
pub use rest::CameraPreview;
pub use viewer::StageViewer;

#[cfg(test)]
mod test;
