//! Material names used by generated geometry.
//!
//! These are only references. The files stay in the user's Portal install.
//! Metal materials carry `%noportal` in the game files, which is what makes the
//! engine reject portals on them.

use sgm_level::{Side, Surface};

/// Covers faces nobody can see. `vbsp` removes them from the final map.
pub const NODRAW: &str = "TOOLS/TOOLSNODRAW";

/// Invisible volume that detects what touches it.
pub const TRIGGER: &str = "TOOLS/TOOLSTRIGGER";

/// Solid that cannot be seen.
pub const INVISIBLE: &str = "TOOLS/TOOLSINVISIBLE";

/// Stops the light, and nothing else.
pub const BLOCK_LIGHT: &str = "TOOLS/TOOLSBLOCKLIGHT";

/// Lamp at the bottom of pits. The tools make it shine.
pub const ORANGE_LAMP: &str = "LIGHTS/LIGHT_ORANGE001";

/// Frame around a pit, 16 units high.
pub const PIT_FRAME: &str = "METAL/METALWALL061F";

/// Walls of a pit.
pub const PIT_WALL: &str = "METAL/METALWALL_BTS_006A";

/// Walls that glow near the lamp. The glow is at the top of the texture, so it
/// goes upside down.
pub const PIT_GLOW: &str = "METAL/METALWALL_BTS_006B_GRADIENT";

/// Pillar that glows near the lamp.
pub const PILLAR_GLOW: &str = "METAL/METAL_LIFT001_GRADIENT";

/// Glass on the platforms. The model is only their frame.
pub const GLASS: &str = "GLASS/GLASSWINDOW_FROSTED_003";

/// Grate one sees through.
pub const GRATE: &str = "METAL/METALGRATE018";

/// Pillars of machines. The original one, `metal_lift001`, only shows reflections,
/// so it is black in a map without cubemaps.
pub const PILLAR: &str = "METAL/METALWALL005B";

/// Bottom of steps and platforms.
pub const PLATE: &str = "METAL/METALWALL060A";

/// Orange stripes on the edge of steps, which take [`HAZARD_HEIGHT`].
pub const HAZARD: &str = "SIGNAGE/HAZARD_ORANGE_03B";

/// Height of [`HAZARD`] in Source units.
pub const HAZARD_HEIGHT: i32 = 8;

/// Texture scale that maps one 512 pixel texture to one 128 unit block.
pub const TEXTURE_SCALE: &str = "0.25";

/// One representative of every material a surface can have, as arguments for
/// [`for_surface`]. The walls stand for the four horizontal sides.
pub const SURFACE_MATERIALS: [(Surface, Side); 5] = [
    (Surface::Portal, Side::Up),
    (Surface::Portal, Side::Down),
    (Surface::Portal, Side::East),
    (Surface::NoPortal, Side::Up),
    (Surface::NoPortal, Side::East),
];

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
