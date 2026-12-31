//! Turns a [`Level`](lti_level::Level) into a Valve Map Format document.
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
pub use lights::{PLATES, SIGN, SIGN_DEPTH, Sign, plate_material, sign_frame, signs};
pub use material::{BOLTED_FRAME, EXTRA_MATERIALS, SURFACE_MATERIALS};
pub use prefab::{CHAMBER_SIGN_SKIN, CHAMBER_SIGNS, ICONS, Look, Model, Panel, look, panes};
