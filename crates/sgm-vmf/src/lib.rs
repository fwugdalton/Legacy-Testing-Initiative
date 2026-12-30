//! Turns a [`Level`](sgm_level::Level) into a Valve Map Format document.
//!
//! The work is split in three steps: `brush` merges solid blocks into as few
//! boxes as possible, `export` adds the entities, and `keyvalues` writes the
//! text. The output depends only on the level, so it can be compared with
//! golden files.

mod brush;
mod export;
mod keyvalues;
mod material;

pub use export::{ExportError, export};
pub use material::{SURFACE_MATERIALS, for_surface as material_name};
