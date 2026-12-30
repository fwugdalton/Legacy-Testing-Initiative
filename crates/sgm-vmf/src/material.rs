//! Material names used by generated geometry.
//!
//! These are only references. The files stay in the user's Portal install.
//! Metal materials carry `%noportal` in the game files, which is what makes the
//! engine reject portals on them.

use sgm_level::{Side, Surface};

/// Covers faces nobody can see. `vbsp` removes them from the final map.
pub const NODRAW: &str = "TOOLS/TOOLSNODRAW";

/// Texture scale that maps one 512 pixel texture to one 128 unit block.
pub const TEXTURE_SCALE: &str = "0.25";

/// Chooses the material of a visible brush side.
///
/// `side` is the side of the solid block, so [`Side::Up`] is a floor.
#[must_use]
pub const fn for_surface(surface: Surface, side: Side) -> &'static str {
    match (surface, side) {
        (Surface::Portal, Side::Up) => "CONCRETE/CONCRETE_MODULAR_FLOOR001A",
        (Surface::Portal, Side::Down) => "CONCRETE/CONCRETE_MODULAR_CEILING001A",
        (Surface::Portal, _) => "CONCRETE/CONCRETE_MODULAR_WALL001A",
        (Surface::NoPortal, Side::Up) => "METAL/METAL_MODULAR_FLOOR001",
        (Surface::NoPortal, _) => "METAL/METALWALL048B",
    }
}
