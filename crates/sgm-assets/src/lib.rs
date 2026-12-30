//! Reads game files straight from the user's own Portal installation.
//!
//! Nothing is ever extracted to disk or shipped with the program. [`GameFiles`]
//! finds a file in the VPK packages, `vmt` reads which texture a material uses,
//! `vtf` decodes it into plain RGBA pixels, and `mdl` reads the shape of models.

mod bytes;
mod files;
mod mdl;
mod vmt;
mod vpk;
mod vtf;

pub use files::{AssetError, GameFiles};
pub use mdl::{ModelMesh, ModelVertex};
pub use vtf::Image;
