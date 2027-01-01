//! Material names used by generated geometry.
//!
//! These are only references. The files stay in the user's Portal install.
//! Metal materials carry `%noportal` in the game files, which is what makes the
//! engine reject portals on them.

use lti_level::{Side, Squares, Surface};

/// Covers faces nobody can see. `vbsp` removes them from the final map.
pub const NODRAW: &str = "TOOLS/TOOLSNODRAW";

/// Invisible volume that detects what touches it.
pub const TRIGGER: &str = "TOOLS/TOOLSTRIGGER";

/// Solid that cannot be seen.
pub const INVISIBLE: &str = "TOOLS/TOOLSINVISIBLE";

/// Stops the light, and nothing else.
pub const BLOCK_LIGHT: &str = "TOOLS/TOOLSBLOCKLIGHT";

/// Stops only people.
pub const PLAYER_CLIP: &str = "TOOLS/TOOLSPLAYERCLIP";

/// Lamp at the bottom of pits and of holes in walls. The tools make it shine.
pub const ORANGE_LAMP: &str = "LIGHTS/LIGHT_ORANGE001";

/// Lamp at the bottom of the holes in walls. The tools make it shine.
pub const WHITE_LAMP: &str = "LIGHTS/WHITE007";

/// Cold light hidden in the edges of a ceiling or of a floor. The tools make it light
/// what is around.
pub const HIDDEN_LAMP: &str = "LIGHTS/LIGHT_RECESSEDCOOL002";

/// Frame around a pit, 16 units high.
pub const PIT_FRAME: &str = "METAL/METALWALL061F";

/// Metal of a pit, which glows at the bottom. It is 256 units high.
pub const PIT_GLOW: &str = "METAL/METALWALL048C_GRADIENT";

/// Surface of the toxic goo. It makes the brush liquid.
pub const GOO: &str = "NATURE/HAZARD_LIQUID";

/// Red beams that go from one side of the picture to the other.
pub const LASER_FIELD: &str = "EFFECTS/LASERPLANE";

/// Net of light, which shows less from afar.
pub const FORCE_FIELD: &str = "EFFECTS/COMBINESHIELD/COMSHIELDWALL3";

/// Glass, also the one on the platforms. Their model is only the frame.
pub const GLASS: &str = "GLASS/GLASSWINDOW_FROSTED_003";

/// Grate one sees through.
pub const GRATE: &str = "METAL/METALGRATE018";

/// Frame around glass and grates.
pub const PANE_FRAME: &str = "PLASTIC/PLASTICWALL001A";

/// Frame of the windows of the observation rooms.
pub const WINDOW_FRAME: &str = "PLASTIC/PLASTICWALL004A";

/// Height of the picture of [`WINDOW_FRAME`], in pixels.
pub const FRAME_HEIGHT: i32 = 16;

/// Bolted sides of the largest of those windows, 16 by 128 units.
pub const BOLTED_FRAME: &str = "PLASTIC/PLASTICWALL003A";

/// Ribbed glass of those windows. What is behind looks bent.
pub const WINDOW_GLASS: &str = "GLASS/GLASSWINDOW_REFRACT01";

/// Large lamp on the ceiling of the largest observation rooms. This is around its hole, whose
/// edge is in the picture too.
pub const LAMP_PANEL: &str = "PLASTIC/PLASTIC_LIGHT002A";

/// Outside of that lamp.
pub const LAMP_EDGE: &str = "PLASTIC/PLASTICWALL002A";

/// Inside of the hole of that lamp, brighter at the top.
pub const LAMP_SHADE: &str = "PLASTIC/PLASTIC_LIGHT002C";

/// Bottom of the hole of that lamp. The tools make it shine a little.
pub const COOL_LAMP: &str = "LIGHTS/WHITE009";

/// Materials that elements have besides [`SURFACE_MATERIALS`] when they are shown outside the
/// game.
pub const EXTRA_MATERIALS: [&str; 2] = [LAMP_EDGE, COOL_LAMP];

/// Walls of the observation rooms, up to the height of a block and above it.
pub const ROOM_WALLS: [&str; 2] = [
    "CONCRETE/OBSERVATIONWALL_001B",
    "CONCRETE/OBSERVATIONWALL_001A",
];

/// Floor of the observation rooms.
pub const ROOM_FLOOR: &str = "TILE/OBSERVATION_TILEFLOOR001A";

/// Pistons. It only shows reflections, so it is black in a map without cubemaps.
pub const PISTON: &str = "METAL/METAL_LIFT001";

/// The same for the ones in a pit, which glow at the bottom. It is 128 units high.
pub const PISTON_GLOW: &str = "METAL/METAL_LIFT001_GRADIENT";

/// Rusty rings between the sections of a piston.
pub const COLLAR: &str = "METAL/METALWALL_BTS_006A";

/// Bottom of steps and platforms.
pub const PLATE: &str = "METAL/METALWALL060A";

/// Orange stripes on the edge of steps, which take [`HAZARD_HEIGHT`].
pub const HAZARD: &str = "SIGNAGE/HAZARD_ORANGE_03B";

/// Height of [`HAZARD`] in Source units.
pub const HAZARD_HEIGHT: i32 = 8;

/// Texture scale that maps one 512 pixel texture to one 128 unit block.
pub const TEXTURE_SCALE: &str = "0.25";

/// Every material a surface can have, in the order the renderer expects: floor, ceiling
/// and wall of concrete, floor of metal, and the squares of metal from small to large.
pub const SURFACE_MATERIALS: [(Surface, &str); 7] = [
    (Surface::Portal, for_surface(Surface::Portal, Side::Up)),
    (Surface::Portal, for_surface(Surface::Portal, Side::Down)),
    (Surface::Portal, for_surface(Surface::Portal, Side::East)),
    (Surface::NoPortal, for_surface(Surface::NoPortal, Side::Up)),
    (Surface::NoPortal, METAL),
    (Surface::NoPortal, MEDIUM_METAL),
    (Surface::NoPortal, LARGE_METAL),
];

/// Metal wall with small squares.
const METAL: &str = "METAL/METALWALL048B";

/// The same with medium ones.
const MEDIUM_METAL: &str = "METAL/METALWALL048B_MED";

/// The same with large ones.
const LARGE_METAL: &str = "METAL/METALWALL048B_LRG";

/// Materials of the sides of a brush, in the order of [`Side::ALL`].
pub type Covers = [&'static str; 6];

/// What covers the sides of a hole in a surface.
pub const fn covers(surface: Surface) -> Covers {
    let [east, west, north, south, up, down] = Side::ALL;
    [
        for_surface(surface, east),
        for_surface(surface, west),
        for_surface(surface, north),
        for_surface(surface, south),
        for_surface(surface, up),
        for_surface(surface, down),
    ]
}

/// The same for light holes and for the wall around them. The slabs of the concrete
/// walls meet in the middle of a block, where the hole is, so concrete gets the squares
/// of the floor.
pub const fn light_covers(surface: Surface) -> Covers {
    match surface {
        Surface::Portal => [for_surface(surface, Side::Up); 6],
        Surface::NoPortal => covers(surface),
    }
}

/// Material of a visible side of the blocks of a level, whose metal has squares of
/// several sizes.
#[must_use]
pub const fn for_block(surface: Surface, side: Side, squares: Squares) -> &'static str {
    match (surface, side, squares) {
        (Surface::Portal, ..) | (_, Side::Up, _) | (.., Squares::Small) => {
            for_surface(surface, side)
        }
        (.., Squares::Medium) => MEDIUM_METAL,
        (.., Squares::Large) => LARGE_METAL,
    }
}

/// Chooses the material of a visible brush side. Metal has small squares.
///
/// `side` is the side of the solid block, so [`Side::Up`] is a floor.
#[must_use]
pub const fn for_surface(surface: Surface, side: Side) -> &'static str {
    match (surface, side) {
        (Surface::Portal, Side::Up) => "CONCRETE/CONCRETE_MODULAR_FLOOR001A",
        (Surface::Portal, Side::Down) => "CONCRETE/CONCRETE_MODULAR_CEILING001A",
        (Surface::Portal, _) => "CONCRETE/CONCRETE_MODULAR_WALL001A",
        (Surface::NoPortal, Side::Up) => "METAL/METAL_MODULAR_FLOOR001",
        (Surface::NoPortal, _) => METAL,
    }
}
