//! Turns a [`Level`](sgm_level::Level) into a Valve Map Format document.
//!
//! `brush` merges solid blocks into as few boxes as possible, `prefab` builds the
//! elements, `lights` draws the lines between them, `export` puts everything
//! together, and `keyvalues` writes the text. The output depends only on the level, so it can be compared with
//! golden files.

mod brush;
mod export;
mod keyvalues;
mod lights;
mod material;
mod prefab;

pub use export::{ExportError, export};
pub use lights::{
    EXIT_SIGN, SIGN, SIGN_DEPTH, Sign, exit_frame, picture_material, sign_frame, signs,
};
pub use material::{SURFACE_MATERIALS, for_surface as material_name};
pub use prefab::{CHAMBER_SIGN_SKIN, CHAMBER_SIGNS, Look, Model, Panel, look, panes};
