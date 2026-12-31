//! Elements placed on the faces of a level, and where each one fits.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::grid::{Cell, Facing, MAX_COORDINATE, Side};
use crate::level::{Face, Level, Surface};

/// Largest distance between the walls that hold an emancipation grid, in blocks.
const MAX_GRID_WIDTH: usize = 8;

/// Everything that can be placed in a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementKind {
    /// The player simply appears here.
    Start,
    /// Elevator that brings the player, behind a wall. A corridor with the sign of the
    /// chamber comes after it.
    Entrance,
    /// Door and elevator that end the level, behind a wall. There is a sign over the door.
    Exit,
    /// Door that closes a corridor one block wide.
    Door,
    /// Large button for cubes and people.
    FloorButton,
    /// Small button on a stand, which people press by hand.
    PedestalButton,
    /// Cube on the floor, of any [`CubeType`].
    Cube,
    /// Tube in the ceiling that drops cubes, one at a time.
    CubeDropper,
    /// Pedestal with a portal gun that only fires blue portals.
    BlueGunPedestal,
    /// Pedestal with a portal gun that fires both portals.
    FullGunPedestal,
    /// Field that destroys cubes and portals, from wall to wall. On a floor, one walks
    /// through it the way it faces. On a wall, it can also be level with the floor.
    EmancipationGrid,
    /// Machine that fires high energy pellets, on any surface.
    BallLauncher,
    /// Machine that catches a pellet and keeps it, on any surface.
    BallCatcher,
    /// Steps that rise out of the floor, two blocks long and one block high.
    /// They go up the way they face.
    Stairs,
    /// Blue portal that is already there, on any surface that accepts portals.
    BluePortal,
    /// The same, but orange.
    OrangePortal,
    /// Platform that goes back and forth between a wall and the one across from it,
    /// level with the floor of the block above.
    Platform,
    /// Piston with a platform on top, which goes up to a higher floor. One leaves it
    /// the way it faces.
    Lift,
    /// Piece of any surface that a piston pushes into the room.
    Panel,
    /// The same, but the piece is as thick as the way it goes.
    Pillar,
    /// Toxic liquid, which fills its block and what [`Level::goo`] says.
    Goo,
    /// Pit with fire under a leaning hatch, two blocks wide and two long. The lower
    /// edge is on the side it faces.
    Incinerator,
    /// Sentry turret, which shoots at the people it sees in front of it.
    Turret,
    /// Turret that follows people with a laser and fires rockets at them.
    RocketTurret,
    /// Camera on a wall that follows people. It falls when a portal opens behind it.
    SecurityCamera,
    /// Glass one block wide on an edge of any face, which nothing goes through until
    /// a rocket breaks it.
    Glass,
    /// The same, but a grate, which portals can be fired through.
    Grate,
    /// Panel level with its face that rises around one of its edges, on a floor or a
    /// wall. It goes up towards [`Element::edge`].
    AngledPanel,
    /// The same shape as a raised [`Self::AngledPanel`], but solid and always there.
    Ramp,
    /// Clock on a wall. It gives its order when it gets to zero.
    Countdown,
    /// Room behind a window, from where the chamber gets most of its light.
    ObservationRoom,
    /// Square hole in a wall or ceiling, with a white lamp at the bottom.
    WhiteLight,
    /// The same, with an orange lamp.
    OrangeLight,
    /// Thin wall of concrete on any face, with a square hole one fires portals through. It
    /// is where glass would be, and only its own block has the hole.
    HoledConcrete,
    /// The same, but of metal, which does not accept portals.
    HoledMetal,
    /// Panel level with its face that turns around and shows the other surface.
    FlipPanel,
    /// Half of a block, cut from corner to corner, up to some blocks high. The solid corner
    /// is between the edge it looks at and the one to its left. It is of concrete.
    DiagonalConcrete,
    /// The same, but of metal, which does not accept portals.
    DiagonalMetal,
}

/// Portal gun the player has at the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartingGun {
    /// No portal gun.
    #[default]
    None,
    /// Only blue portals.
    Blue,
    /// Both portals.
    Full,
}

/// What a cube is, and what a dropper drops.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CubeType {
    /// Weighted storage cube.
    #[default]
    Storage,
    /// Weighted companion cube.
    Companion,
    /// Ball that does everything a cube does.
    Sphere,
}

/// What the field of an emancipation grid does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hazard {
    /// Destroys cubes and closes portals. People can go through.
    #[default]
    Emancipation,
    /// Kills people. Cubes and portals can go through.
    Laser,
    /// Stops people and cubes. Portals can be fired through.
    Force,
}

/// How the game shows a connection. The last ones show less.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trace {
    /// With a line of lights that ends at a sign, beside a door, or at a plate.
    #[default]
    Lights,
    /// Only with signs and plates, which have as many dots at both ends.
    Sign,
    /// Not at all.
    Hidden,
}

/// An element attached to a face. The level stores which one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Element {
    /// What it is.
    pub kind: ElementKind,
    /// Which way it looks, or where the top of a portal is. Ignored by most of the ones that
    /// go on walls.
    pub facing: Facing,
    /// How long a pedestal button stays down. Zero means forever. Ignored by the
    /// other elements.
    #[serde(default)]
    pub seconds: u8,
    /// How many blocks a lift goes up, a panel comes out, or what [`ElementKind::is_pane`]
    /// goes away from its face. For an observation room, how wide its window is, where zero is
    /// less than a block. For an emancipation grid, how many rows of blocks it has from
    /// its own on, where zero is all there is room for. Ignored by the other elements.
    #[serde(default = "one")]
    pub height: u8,
    /// What a cube is, or what a dropper drops. Ignored by the other elements.
    #[serde(default)]
    pub cube: CubeType,
    /// Whether a dropper drops another cube when something destroys the last one. Ignored
    /// by the other elements.
    #[serde(default = "always")]
    pub respawn: bool,
    /// How many degrees a turret is turned to the left of `facing`. Ignored by the
    /// other elements.
    #[serde(default)]
    pub angle: u16,
    /// Number of the chamber, on the sign in the entrance, up to [`MAX_NUMBER`]. Ignored by the other
    /// elements.
    #[serde(default)]
    pub number: u8,
    /// How steep an angled panel or a ramp is, in degrees. See [`Element::slope`].
    /// Ignored by the other elements.
    #[serde(default = "usual_tilt")]
    pub tilt: u8,
    /// How many blocks out of its face a lift or a panel still is at the end of its way
    /// back, or how many rows an emancipation grid has on the other side of its own.
    /// Ignored by the other elements.
    #[serde(default)]
    pub low: u8,
    /// How many blocks what [`ElementKind::is_pane`] goes on beside its own, towards
    /// [`Element::across`] and to the other side. Ignored by the other elements.
    #[serde(default)]
    pub sides: [u8; 2],
    /// Whether it is active at the start, in which case the buttons turn it off. For a
    /// dropper, whether the first cube falls without waiting for them. See
    /// [`Level::starts_active`] for when nobody chose. Only for targets.
    #[serde(default)]
    pub active: Option<bool>,
    /// Edge of the face the element is next to, given like `facing`. In the middle if there
    /// is none. Glass, grates and emancipation grids are always next to [`Element::edge`]
    /// if there is one.
    #[serde(default)]
    pub aside: Option<Facing>,
    /// How its connections are shown.
    #[serde(default)]
    pub trace: Trace,
    /// What an emancipation grid does. Ignored by the other elements.
    #[serde(default)]
    pub hazard: Hazard,
}

/// Slope of an angled panel or a ramp in files that say nothing about it.
pub(crate) const fn usual_tilt() -> u8 {
    45
}

/// What droppers do in files that say nothing about it.
pub(crate) const fn always() -> bool {
    true
}

/// Height of a lift in files that say nothing about it.
pub(crate) const fn one() -> u8 {
    1
}

impl Hazard {
    /// Every one of them, in the order of the menu.
    pub const ALL: [Self; 3] = [Self::Emancipation, Self::Laser, Self::Force];
}

impl CubeType {
    /// Every type, in the order of the menu.
    pub const ALL: [Self; 3] = [Self::Storage, Self::Companion, Self::Sphere];
}

impl Element {
    /// Creates an element with the usual settings.
    #[must_use]
    pub const fn new(kind: ElementKind, facing: Facing) -> Self {
        Self {
            kind,
            facing,
            seconds: match kind {
                ElementKind::Countdown => 30,
                _ => 0,
            },
            height: match kind {
                ElementKind::EmancipationGrid => 0,
                _ => 1,
            },
            cube: CubeType::Storage,
            respawn: true,
            angle: 0,
            number: 0,
            tilt: usual_tilt(),
            low: 0,
            sides: [0; 2],
            active: None,
            aside: match kind {
                ElementKind::Glass | ElementKind::Grate => Some(facing),
                _ => None,
            },
            trace: Trace::Lights,
            hazard: Hazard::Emancipation,
        }
    }

    /// How far from the middle of its face the element can go towards an edge, in Source
    /// units. It stays inside the block.
    fn room_aside(self, face: Face, edge: Side) -> i32 {
        let is_along = |side: Side| edge == side || edge == side.opposite();
        match self.kind {
            ElementKind::Cube | ElementKind::SecurityCamera => 40,
            ElementKind::Start => 44,
            // Its feet go 28 units away from its middle, in any direction it looks.
            ElementKind::Turret => 32,
            ElementKind::PedestalButton => 48,
            ElementKind::BlueGunPedestal | ElementKind::FullGunPedestal => 24,
            ElementKind::WhiteLight | ElementKind::OrangeLight => 32,
            ElementKind::EmancipationGrid => 52,
            // The middle of its four units.
            ElementKind::Glass | ElementKind::Grate => 62,
            // The same for its 32 units.
            ElementKind::HoledConcrete | ElementKind::HoledMetal => 48,
            // Along the corridor.
            ElementKind::Door if is_along(self.facing.side()) => 44,
            ElementKind::Countdown if is_along(Side::Up) => 44,
            ElementKind::Countdown => 20,
            ElementKind::BluePortal | ElementKind::OrangePortal => {
                // It is almost as long as the block.
                if is_along(self.top(face)) { 0 } else { 24 }
            }
            _ => 0,
        }
    }

    /// Edge the element is next to, if it is not in the middle.
    fn edge_aside(self, face: Face) -> Option<Side> {
        let facing = self.aside?;
        let is_thin = self.kind.is_thin();
        let facing = if is_thin { self.facing } else { facing };
        Some(Self { facing, ..self }.edge(face))
    }

    /// Distance from the middle of the face to where the element is, in Source units.
    #[must_use]
    pub fn shift(self, face: Face) -> [i32; 3] {
        self.edge_aside(face).map_or([0; 3], |edge| {
            edge.normal().map(|part| part * self.room_aside(face, edge))
        })
    }

    /// Point that stands for the place of the element in its block, by its distance from
    /// the middle of the face in Source units. Together, the points of all the places make
    /// a cross. What is thin and in the middle still shows which way it looks.
    #[must_use]
    pub fn spot(self, face: Face) -> [i32; 3] {
        if self.kind.is_portal() {
            // Beside the portal, like the ones of glass.
            let moved = self.aside.filter(|_| self.shift(face) != [0; 3]);
            let away = if moved.is_some() { 48 } else { 20 };
            let facing = moved.unwrap_or(self.facing.turned_left());
            let edge = Self { facing, ..self }.edge(face);
            return edge.normal().map(|part| part * away);
        }
        if !self.kind.is_thin() {
            return self.shift(face);
        }
        let away = if self.aside.is_some() { 48 } else { 20 };
        self.edge(face).normal().map(|part| part * away)
    }

    /// Directions of an emancipation grid: from one of the walls that hold it to the other
    /// one, and from each of its rows to the next.
    #[must_use]
    pub fn weave(self, face: Face) -> [Side; 2] {
        match face.side {
            Side::Up | Side::Down => [self.facing.turned_left().side(), Side::Up],
            across => {
                let facing = Facing::North;
                let next = match self.edge(face) {
                    Side::Up | Side::Down => Self { facing, ..self }.edge(face),
                    _ => Side::Up,
                };
                [across, next]
            }
        }
    }

    /// Seconds a countdown takes.
    #[must_use]
    pub fn countdown(self) -> u8 {
        self.seconds.clamp(1, MAX_SECONDS)
    }

    /// Slope of an angled panel or a ramp, in degrees. People slide down from ramps
    /// that are steeper than the limit here.
    #[must_use]
    pub fn slope(self) -> u8 {
        let most = match self.kind {
            ElementKind::Ramp => 45,
            _ => 90,
        };
        self.tilt.clamp(MIN_TILT, most)
    }

    /// Direction a turret looks at, in degrees counted from the X axis.
    #[must_use]
    pub fn yaw(self) -> i32 {
        (self.facing.yaw() + i32::from(self.angle)) % 360
    }

    /// The same turret, looking at another direction.
    #[must_use]
    pub fn with_yaw(self, yaw: i32) -> Self {
        let angle = (yaw - self.facing.yaw()).rem_euclid(360) as u16;
        Self { angle, ..self }
    }

    /// Side of the blocks in front of the face where glass or a grate is. On walls,
    /// the first one is level with the floor of the block above. Arrows have
    /// their top there.
    #[must_use]
    pub const fn edge(self, face: Face) -> Side {
        let left = match face.side {
            Side::East => Side::North,
            Side::North => Side::West,
            Side::West => Side::South,
            Side::South => Side::East,
            Side::Up | Side::Down => return self.facing.side(),
        };
        match self.facing {
            Facing::East => Side::Up,
            Facing::North => left,
            Facing::West => Side::Down,
            Facing::South => left.opposite(),
        }
    }

    /// Side where the top of a portal is. On walls, it is never upside down.
    #[must_use]
    pub fn top(self, face: Face) -> Side {
        match self.edge(face) {
            Side::Down if self.kind.is_portal() => Side::Up,
            edge => edge,
        }
    }

    /// Direction in which glass or a grate gets wider: along its face and its edge.
    #[must_use]
    pub fn across(self, face: Face) -> Side {
        let edge = self.edge(face);
        let is_free =
            |side: &Side| ![face.side, face.side.opposite(), edge, edge.opposite()].contains(side);
        let mut sides = [Side::East, Side::North].into_iter();
        sides.find(is_free).unwrap_or(Side::Up)
    }

    /// Blocks along which glass or a grate goes.
    pub fn blocks(self, face: Face) -> impl Iterator<Item = Cell> {
        // Damaged files may have any number.
        let [ahead, behind] = self.sides.map(|side| i32::from(side.min(MAX_PANE)));
        let height = i32::from(self.height.min(MAX_PANE));
        let across = Face {
            side: self.across(face),
            ..face
        };
        (-behind..=ahead).flat_map(move |beside| {
            let cell = beyond(across, beside);
            (0..height).map(move |away| beyond(Face { cell, ..face }, -away))
        })
    }

    /// Edges of the face around the solid corner of a diagonal wall.
    #[must_use]
    pub fn corner(self, face: Face) -> [Side; 2] {
        let facing = self.facing.turned_left();
        [self.edge(face), Self { facing, ..self }.edge(face)]
    }

    /// Solid cells behind the face that the element takes for itself, and solid
    /// cells that only have to stay solid.
    #[must_use]
    pub fn footprint(self, face: Face) -> (Vec<Cell>, Vec<Cell>) {
        let (depth, height) = match self.kind {
            ElementKind::Entrance => (5, 2),
            ElementKind::Exit => (4, 3),
            ElementKind::CubeDropper => {
                let first = face.cell.neighbor(Side::Up);
                return (vec![first, first.neighbor(Side::Up)], Vec::new());
            }
            ElementKind::Stairs | ElementKind::Incinerator => {
                // The pit under every block, deep enough for the pillars and the lamp.
                let pit = self.floors(face).into_iter().flat_map(|floor| {
                    let first = floor.cell.neighbor(Side::Down);
                    [first, first.neighbor(Side::Down)]
                });
                return (pit.collect(), Vec::new());
            }
            ElementKind::Lift | ElementKind::Panel | ElementKind::Pillar => {
                // The pit, and behind it the piston while the element is in.
                let hole = (1..=i32::from(self.height) + 1).map(|depth| beyond(face, depth));
                return (hole.collect(), Vec::new());
            }
            ElementKind::ObservationRoom => {
                let room = self.floors(face).into_iter().flat_map(|part| {
                    let [near, far] = [1, 2].map(|away| beyond(part, away));
                    [near, far, near.neighbor(Side::Up), far.neighbor(Side::Up)]
                });
                return (room.collect(), Vec::new());
            }
            ElementKind::BallCatcher | ElementKind::AngledPanel | ElementKind::FlipPanel => {
                return (vec![face.cell.neighbor(face.side)], Vec::new());
            }
            ElementKind::WhiteLight | ElementKind::OrangeLight => {
                let hole = face.cell.neighbor(face.side);
                // At an edge, the next block is one of its sides.
                let beside = self.edge_aside(face).map(|edge| hole.neighbor(edge));
                return (vec![hole], beside.into_iter().collect());
            }
            _ => return (Vec::new(), Vec::new()),
        };
        let [dx, dy, _] = face.side.normal();
        let cells = |heights: std::ops::Range<i32>| {
            let mut cells = Vec::new();
            for up in heights {
                for away in 1..=depth {
                    for across in -1..=1 {
                        // Saturating, because damaged files may have any number.
                        cells.push(Cell::new(
                            face.cell.x.saturating_add(dx * away - dy * across),
                            face.cell.y.saturating_add(dy * away + dx * across),
                            face.cell.z.saturating_add(up),
                        ));
                    }
                }
            }
            cells
        };
        // The floor of the shaft needs something under it.
        (cells(0..height), cells(-1..0))
    }

    /// Tells whether the window of an observation room goes on to the right of its face,
    /// for who looks at the wall, when it takes two blocks. Turning it changes that.
    #[must_use]
    pub const fn goes_right(self) -> bool {
        matches!(self.facing, Facing::North | Facing::South)
    }

    /// Faces that become the element, for the ones larger than a block. Only the first
    /// one for the others.
    #[must_use]
    pub fn floors(self, face: Face) -> Vec<Face> {
        let next = |face: Face, facing: Facing| Face {
            cell: face.cell.neighbor(facing.side()),
            ..face
        };
        let mut floors = vec![face];
        if let ElementKind::Stairs | ElementKind::Incinerator = self.kind {
            floors.push(next(face, self.facing));
        }
        if self.kind == ElementKind::Incinerator {
            let left = self.facing.turned_left();
            floors.extend([next(floors[0], left), next(floors[1], left)]);
        }
        if self.kind == ElementKind::ObservationRoom && self.height > 1 {
            // The edge of an arrow that points to that side.
            let facing = if self.goes_right() {
                Facing::South
            } else {
                Facing::North
            };
            let cell = face.cell.neighbor(Self { facing, ..self }.edge(face));
            floors.push(Face { cell, ..face });
        }
        floors
    }
}

impl ElementKind {
    /// Every kind, in the order of the palette.
    pub const ALL: [Self; 38] = [
        Self::Start,
        Self::Entrance,
        Self::Exit,
        Self::Door,
        Self::FloorButton,
        Self::PedestalButton,
        Self::Cube,
        Self::CubeDropper,
        Self::BlueGunPedestal,
        Self::FullGunPedestal,
        Self::EmancipationGrid,
        Self::BallLauncher,
        Self::BallCatcher,
        Self::Stairs,
        Self::BluePortal,
        Self::OrangePortal,
        Self::Platform,
        Self::Lift,
        Self::Panel,
        Self::Pillar,
        Self::AngledPanel,
        Self::Goo,
        Self::Incinerator,
        Self::Turret,
        Self::RocketTurret,
        Self::SecurityCamera,
        Self::Glass,
        Self::Grate,
        Self::Ramp,
        Self::Countdown,
        Self::ObservationRoom,
        Self::WhiteLight,
        Self::OrangeLight,
        Self::HoledConcrete,
        Self::HoledMetal,
        Self::FlipPanel,
        Self::DiagonalConcrete,
        Self::DiagonalMetal,
    ];

    /// Tells whether the element is where the player appears.
    #[must_use]
    pub const fn is_start(self) -> bool {
        matches!(self, Self::Start | Self::Entrance)
    }

    /// Tells whether a level has only one of these.
    #[must_use]
    pub const fn is_unique(self) -> bool {
        self.is_start() || matches!(self, Self::Exit)
    }

    /// Tells whether this is a portal that is already there.
    #[must_use]
    pub const fn is_portal(self) -> bool {
        matches!(self, Self::BluePortal | Self::OrangePortal)
    }

    /// Tells whether this can look at any direction, and not only along the grid.
    #[must_use]
    pub const fn turns_freely(self) -> bool {
        matches!(self, Self::Turret | Self::RocketTurret)
    }

    /// Tells whether this can look at any of the four edges of a face on this side,
    /// see [`Element::edge`]. The others are always upright, or look the same.
    #[must_use]
    pub const fn turns_on(self, side: Side) -> bool {
        match self {
            Self::Turret
            | Self::RocketTurret
            | Self::Goo
            | Self::Door
            | Self::FlipPanel
            | Self::WhiteLight
            | Self::OrangeLight => false,
            Self::EmancipationGrid | Self::AngledPanel | Self::Ramp => true,
            Self::BluePortal | Self::OrangePortal => true,
            _ => self.is_pane() || matches!(side, Side::Up | Side::Down),
        }
    }

    /// Tells whether this is a thin wall or floor one sees through.
    #[must_use]
    pub const fn is_pane(self) -> bool {
        matches!(self, Self::Glass | Self::Grate) || self.is_holed()
    }

    /// Tells whether this is a thin wall with a hole.
    #[must_use]
    pub const fn is_holed(self) -> bool {
        matches!(self, Self::HoledConcrete | Self::HoledMetal)
    }

    /// Tells whether this is a wall that cuts its block from corner to corner.
    #[must_use]
    pub const fn is_diagonal(self) -> bool {
        matches!(self, Self::DiagonalConcrete | Self::DiagonalMetal)
    }

    /// Tells whether this is flat and goes from one side of the space to another, so that its
    /// place in a block is only along the way it looks.
    #[must_use]
    pub const fn is_thin(self) -> bool {
        self.is_pane() || matches!(self, Self::EmancipationGrid)
    }

    /// Tells whether this is a lamp in a hole.
    #[must_use]
    pub const fn is_light(self) -> bool {
        matches!(self, Self::WhiteLight | Self::OrangeLight)
    }

    /// Tells whether placing this takes the other one away.
    const fn excludes(self, other: Self) -> bool {
        self.is_unique() && other.is_unique() && self.is_start() == other.is_start()
    }

    /// Tells whether the element goes on faces that point to this side.
    #[must_use]
    pub const fn goes_on(self, side: Side) -> bool {
        match self {
            Self::Entrance
            | Self::Exit
            | Self::Platform
            | Self::SecurityCamera
            | Self::Countdown
            | Self::ObservationRoom => !matches!(side, Side::Up | Side::Down),
            Self::CubeDropper => matches!(side, Side::Up),
            Self::AngledPanel | Self::Ramp | Self::EmancipationGrid | Self::Goo => {
                !matches!(side, Side::Up)
            }
            Self::BallLauncher | Self::BallCatcher | Self::BluePortal | Self::OrangePortal => true,
            Self::Glass | Self::Grate | Self::Panel | Self::Pillar | Self::FlipPanel => true,
            Self::HoledConcrete | Self::HoledMetal => true,
            Self::WhiteLight | Self::OrangeLight => !matches!(side, Side::Down),
            _ => matches!(side, Side::Down),
        }
    }
}

/// Highest a lift goes and farthest a panel comes out, in blocks. They are slow, so
/// more would take too long.
pub const MAX_LIFT: u8 = 8;

/// Longest time of a pedestal button or a countdown, in seconds. The clock does not fit
/// more.
pub const MAX_SECONDS: u8 = 60;

/// Every way an element can look along the grid.
const FACINGS: [Facing; 4] = [Facing::East, Facing::North, Facing::West, Facing::South];

/// Widest window of an observation room, in blocks.
pub const MAX_WINDOW: u8 = 2;

/// Gentlest slope of an angled panel or a ramp, in degrees.
pub const MIN_TILT: u8 = 10;

/// Largest number there is a sign for.
pub const MAX_NUMBER: u8 = 19;

/// Longest glass or grate, how far it goes on to each side, and the highest diagonal wall,
/// in blocks.
pub const MAX_PANE: u8 = 16;

/// A cell behind a face, or in front of it if the distance is not positive: zero
/// is the open cell of the face.
fn beyond(Face { cell, side }: Face, distance: i32) -> Cell {
    let [dx, dy, dz] = side.normal();
    // Saturating, because damaged files may have any number.
    Cell::new(
        cell.x.saturating_add(dx * distance),
        cell.y.saturating_add(dy * distance),
        cell.z.saturating_add(dz * distance),
    )
}

impl Level {
    /// The face one sees by looking straight away from another one.
    #[must_use]
    pub fn across_from(&self, face: Face) -> Face {
        let side = face.side.opposite();
        let mut cell = face.cell;
        // Damaged files may have blocks where there is no next one.
        while cell.in_bounds() && self.is_open(cell.neighbor(side)) {
            cell = cell.neighbor(side);
        }
        Face { cell, side }
    }

    /// Tells whether this face is part of stairs, of an incinerator or of a window.
    pub(crate) fn is_opening(&self, face: Face) -> bool {
        // It begins on the face itself or on one of those around it.
        let begins = |from: Face| {
            self.element(from).is_some_and(|element| {
                matches!(
                    element.kind,
                    ElementKind::Stairs | ElementKind::Incinerator | ElementKind::ObservationRoom
                ) && element.floors(from).contains(&face)
            })
        };
        let row = |cell: Cell| [cell, cell.neighbor(Side::East), cell.neighbor(Side::West)];
        row(face.cell)
            .into_iter()
            .flat_map(|cell| [cell, cell.neighbor(Side::North), cell.neighbor(Side::South)])
            .any(|cell| begins(Face { cell, ..face }))
    }

    /// Open cells one after the other, from this one to the last before something solid.
    fn run(&self, from: Cell, side: Side) -> impl Iterator<Item = Cell> {
        std::iter::successors(Some(from), move |cell| Some(cell.neighbor(side)))
            // Damaged files may have blocks where there is no next one.
            .take_while(|cell| cell.in_bounds() && self.is_open(*cell))
    }

    /// Blocks an emancipation grid fills, or `None` if there are no walls on both
    /// sides to hold it.
    #[must_use]
    pub fn grid(&self, face: Face, element: Element) -> Option<Vec<Cell>> {
        let [across, next] = element.weave(face);
        let row = |cell: Cell| -> Vec<Cell> {
            let row = self.run(cell, across);
            row.chain(self.run(cell, across.opposite()).skip(1))
                .take(MAX_GRID_WIDTH + 1)
                .collect()
        };
        let is_held = |row: &Vec<Cell>| row.len() <= MAX_GRID_WIDTH;
        if element.height == 0 {
            // Each column has its own floor and ceiling.
            let columns = Some(row(face.cell)).filter(is_held)?.into_iter();
            let cells = columns.flat_map(|cell| {
                self.run(cell, next)
                    .chain(self.run(cell, next.opposite()).skip(1))
            });
            return Some(cells.collect());
        }
        let ahead = self.run(face.cell, next).take(element.height.into());
        let behind = self.run(face.cell, next.opposite()).skip(1);
        // Each row has its own walls.
        let rows = ahead.chain(behind.take(element.low.into())).map(row);
        let rows: Vec<_> = rows.collect();
        rows.iter().all(is_held).then(|| rows.concat())
    }

    /// Ends of an element that can be dragged: the direction each one moves along, and how
    /// many blocks along it it is. The first one of a lift or a panel is where it starts,
    /// counted from its face. The rows of a grid are counted from its own. For glass and
    /// grates, they are the one across from the face and the two beside it, counted from
    /// their own block. A diagonal wall only has the first of those.
    #[must_use]
    pub fn ends(&self, face: Face) -> Option<Vec<(Side, i32)>> {
        let element = self.element(face)?;
        match element.kind {
            ElementKind::Lift | ElementKind::Panel | ElementKind::Pillar => {
                let mut ends = vec![element.low.into(), element.height.into()];
                if self.starts_active(face) {
                    ends.reverse();
                }
                let away = face.side.opposite();
                Some(ends.into_iter().map(|end| (away, end)).collect())
            }
            ElementKind::EmancipationGrid => {
                let [_, next] = element.weave(face);
                let [ahead, behind] = if element.height == 0 {
                    [usize::MAX; 2]
                } else {
                    [element.height.into(), usize::from(element.low) + 1]
                };
                let rows = |side, most| self.run(face.cell, side).take(most).count() as i32;
                let mut ends = vec![(next, rows(next, ahead))];
                if face.side != Side::Down {
                    ends.push((next, 1 - rows(next.opposite(), behind)));
                }
                Some(ends)
            }
            kind if kind.is_pane() => {
                let across = element.across(face);
                let [ahead, behind] = element.sides.map(i32::from);
                Some(vec![
                    (face.side.opposite(), element.height.into()),
                    (across, ahead),
                    (across.opposite(), behind),
                ])
            }
            kind if kind.is_diagonal() => Some(vec![(face.side.opposite(), element.height.into())]),
            _ => None,
        }
    }

    /// The element of a face after one of its [`Level::ends`] is dragged to another place,
    /// or as close to it as it fits.
    #[must_use]
    pub fn stretched(&self, face: Face, end: usize, to: i32) -> Option<Element> {
        let element = self.element(face)?;
        let ends = self.ends(face)?;
        let (_, from) = *ends.get(end)?;
        let changed = |to: i32| {
            let mut ends = ends.clone();
            ends[end].1 = to;
            if element.kind.is_diagonal() {
                let height = u8::try_from(to).ok().filter(|to| *to <= MAX_PANE)?;
                return Some(Element { height, ..element });
            }
            if element.kind.is_pane() {
                let size = |end: usize| {
                    let size = u8::try_from(ends.get(end)?.1).ok();
                    size.filter(|size| *size <= MAX_PANE)
                };
                return Some(Element {
                    height: size(0)?,
                    sides: [size(1)?, size(2)?],
                    ..element
                });
            }
            if element.kind == ElementKind::EmancipationGrid {
                let (ahead, behind) = (ends[0].1, ends.get(1).map_or(0, |(_, end)| *end));
                let stretched = Element {
                    height: u8::try_from(ahead).ok().filter(|rows| *rows > 0)?,
                    low: u8::try_from(-behind).ok()?,
                    ..element
                };
                let mut level = self.clone();
                level.set_element(face, Some(stretched));
                // Not farther than the room goes.
                level.ends(face).filter(|reached| *reached == ends)?;
                let last = face.cell.z.saturating_add(ahead);
                let is_full = face.side == Side::Down
                    && !self.is_open(Cell::new(face.cell.x, face.cell.y, last));
                return Some(if is_full {
                    Element {
                        height: 0,
                        ..stretched
                    }
                } else {
                    stretched
                });
            }
            let (start, stop) = (ends[0].1, ends.get(1)?.1);
            let is_up = start > stop;
            Some(Element {
                height: u8::try_from(start.max(stop))
                    .ok()
                    .filter(|h| *h <= MAX_LIFT)?,
                low: u8::try_from(start.min(stop)).ok()?,
                active: if is_up == self.starts_active(face) {
                    element.active
                } else {
                    Some(is_up)
                },
                ..element
            })
        };
        let limit = 2 * MAX_COORDINATE;
        let to = to.clamp(-limit, limit);
        let places = (0..(to - from).abs()).map(|back| to + back * (from - to).signum());
        let mut fitting = places
            .filter_map(changed)
            .filter(|element| self.fits(face, *element, Some(face)));
        Some(fitting.next().unwrap_or(element))
    }

    /// Everything the element can be in its block, by where it is and, if it is thin, by
    /// where it looks. [`Element::spot`] has the point of each one. There are none if it
    /// takes the whole block.
    #[must_use]
    pub fn places(&self, face: Face, element: Element) -> Vec<Element> {
        let element = self.settled(face, element);
        let mut places = Vec::new();
        let is_portal = element.kind.is_portal();
        let is_thin = element.kind.is_thin();
        if !is_thin && !is_portal {
            places.push(Element {
                aside: None,
                ..element
            });
        }
        for facing in FACINGS {
            let mut aside = Element {
                aside: Some(facing),
                facing: if is_thin { facing } else { element.facing },
                ..element
            };
            if is_portal {
                // Along each arm of the cross, it lies across the arm.
                let turned = Element {
                    facing: facing.turned_left().turned_left().turned_left(),
                    ..aside
                };
                places.push(Element {
                    aside: None,
                    ..turned
                });
                if aside.shift(face) == [0; 3] {
                    aside = turned;
                }
            }
            if is_thin {
                places.push(Element {
                    aside: None,
                    ..aside
                });
            }
            if aside.shift(face) != [0; 3] {
                places.push(aside);
            }
        }
        if places.len() == 1 {
            places.clear();
        }
        places.retain(|place| self.has_room(face, *place));
        places
    }

    /// The element, looking the way it does in the game. A door always closes its corridor.
    #[must_use]
    pub fn settled(&self, face: Face, element: Element) -> Element {
        match element.kind {
            ElementKind::Door => Element {
                facing: self.door_facing(face.cell, element.facing),
                ..element
            },
            _ => element,
        }
    }

    /// Faces where nothing else can be because of an element.
    pub(crate) fn covered(&self, face: Face, element: Element) -> BTreeSet<Face> {
        let mut faces = BTreeSet::from([face]);
        if element.kind == ElementKind::EmancipationGrid {
            let through = element.edge(face);
            for cell in self.grid(face, element).unwrap_or_default() {
                let sides = Side::ALL.into_iter();
                let sides = sides.filter(|side| *side != through && *side != through.opposite());
                faces.extend(sides.map(|side| Face { cell, side }));
            }
        }
        faces.extend(element.floors(face));
        if element.kind == ElementKind::Platform {
            faces.insert(self.across_from(face));
        }
        if element.kind == ElementKind::Ramp {
            // The walls it hides.
            let sides = Side::ALL.into_iter().filter(|side| {
                *side != face.side.opposite() && *side != element.edge(face).opposite()
            });
            faces.extend(sides.map(|side| Face { side, ..face }));
        }
        if element.kind.is_diagonal() {
            // The walls it hides, and the ceiling it touches.
            let sides = [element.corner(face), [face.side, face.side.opposite()]].concat();
            let column = element.blocks(face);
            faces.extend(column.flat_map(|cell| {
                sides
                    .clone()
                    .into_iter()
                    .map(move |side| Face { cell, side })
            }));
        }
        faces
    }

    /// The way to a floor that is some blocks higher, right beside this one.
    fn ledge(&self, face: Face, height: u8) -> Option<Facing> {
        FACINGS.into_iter().find(|facing| {
            let mut cell = face.cell.neighbor(facing.side());
            cell.z = cell.z.saturating_add(i32::from(height));
            self.is_open(cell) && !self.is_open(cell.neighbor(Side::Down))
        })
    }

    /// A new element for this face, looking the way it usually makes sense
    /// there.
    #[must_use]
    pub fn suited(&self, face: Face, kind: ElementKind) -> Element {
        let width = |facing: &Facing| {
            self.grid(face, Element::new(kind, *facing))
                .map_or(usize::MAX, |cells| cells.len())
        };
        if kind == ElementKind::Lift {
            // Goes up to the first floor there is.
            let mut lifts = (1..=MAX_LIFT).filter_map(|height| {
                let facing = self.ledge(face, height)?;
                let lift = Element {
                    height,
                    ..Element::new(kind, facing)
                };
                self.has_room(face, lift).then_some(lift)
            });
            return lifts.next().unwrap_or(Element::new(kind, Facing::East));
        }
        if kind == ElementKind::EmancipationGrid && face.side != Side::Down {
            // One row, upright if it fits.
            let upright = Element {
                height: 1,
                ..Element::new(kind, Facing::North)
            };
            let level = Element {
                facing: Facing::East,
                ..upright
            };
            let is_better = self.has_room(face, upright) || !self.has_room(face, level);
            return if is_better { upright } else { level };
        }
        let every = FACINGS;
        let facing = match kind {
            // Goes up to a higher floor if there is one.
            ElementKind::Stairs => every
                .into_iter()
                .min_by_key(|facing| {
                    let end = face.cell.neighbor(facing.side()).neighbor(facing.side());
                    let fits = self.has_room(face, Element::new(kind, *facing));
                    let useful = !self.is_open(end) && self.is_open(end.neighbor(Side::Up));
                    (!fits, !useful)
                })
                .unwrap_or(Facing::East),
            // On walls, it looks up when it is out.
            ElementKind::AngledPanel | ElementKind::Ramp if face.side != Side::Down => Facing::West,
            // Goes up to a higher floor, or at least to a wall.
            ElementKind::AngledPanel | ElementKind::Ramp => {
                self.ledge(face, 1).unwrap_or_else(|| {
                    every
                        .into_iter()
                        .find(|facing| !self.is_open(face.cell.neighbor(facing.side())))
                        .unwrap_or(Facing::East)
                })
            }
            // Leans on a wall if there is one.
            ElementKind::Incinerator => every
                .into_iter()
                .min_by_key(|facing| {
                    let fits = self.has_room(face, Element::new(kind, *facing));
                    let behind = face.cell.neighbor(facing.side().opposite());
                    (!fits, self.is_open(behind))
                })
                .unwrap_or(Facing::East),
            // Closes the way where it is narrower.
            ElementKind::EmancipationGrid => [Facing::East, Facing::North]
                .into_iter()
                .min_by_key(width)
                .unwrap_or(Facing::East),
            _ => Facing::East,
        };
        Element::new(kind, facing)
    }

    /// Tells whether an element fits on a face, without looking at the ones
    /// already there.
    fn has_room(&self, face: Face, element: Element) -> bool {
        let kind = element.kind;
        let walled = |a: Side, b: Side| {
            !self.is_open(face.cell.neighbor(a)) && !self.is_open(face.cell.neighbor(b))
        };
        let (taken, support) = element.footprint(face);
        self.has_face(face)
            && kind.goes_on(face.side)
            && taken
                .iter()
                .chain(&support)
                .all(|cell| cell.in_bounds() && !self.is_open(*cell))
            && match kind {
                ElementKind::Entrance | ElementKind::Exit => {
                    !self.is_open(face.cell.neighbor(Side::Down))
                }
                ElementKind::Door => {
                    walled(Side::Up, Side::Down)
                        && (walled(Side::East, Side::West) || walled(Side::North, Side::South))
                }
                ElementKind::EmancipationGrid => self.grid(face, element).is_some(),
                ElementKind::Incinerator => element
                    .floors(face)
                    .into_iter()
                    .all(|floor| self.has_face(floor)),
                ElementKind::ObservationRoom => {
                    let mut parts = element.floors(face).into_iter();
                    element.height <= MAX_WINDOW && parts.all(|part| self.has_face(part))
                }
                ElementKind::Stairs => element.floors(face).into_iter().all(|floor| {
                    // People go up to the height of the next block.
                    self.has_face(floor) && self.is_open(floor.cell.neighbor(Side::Up))
                }),
                ElementKind::Lift | ElementKind::Panel | ElementKind::Pillar => {
                    // The last one of a lift is for the people on it.
                    let people = i32::from(kind == ElementKind::Lift);
                    let last = i32::from(element.height) - 1 + people;
                    element.height > element.low
                        && (0..=last).all(|away| self.is_open(beyond(face, -away)))
                }
                _ if kind.is_pane() || kind.is_diagonal() => {
                    let mut blocks = element.blocks(face);
                    element.height > 0 && blocks.all(|cell| self.is_open(cell))
                }
                ElementKind::Platform => {
                    // One block would leave it nowhere to go.
                    let last = self.across_from(face).cell;
                    let next =
                        |cell: &Cell| (*cell != last).then(|| cell.neighbor(face.side.opposite()));
                    last != face.cell
                        && std::iter::successors(Some(face.cell), next)
                            // People ride on it.
                            .all(|cell| self.is_open(cell.neighbor(Side::Up)))
                }
                ElementKind::BluePortal | ElementKind::OrangePortal => {
                    self.surface(face) == Surface::Portal
                }
                _ => true,
            }
    }

    /// Tells whether an element can be placed on a face.
    ///
    /// `moving` is a face whose element does not count as an obstacle, because
    /// it is the one being moved.
    #[must_use]
    pub fn can_place(&self, face: Face, kind: ElementKind, moving: Option<Face>) -> bool {
        let moved = moving.and_then(|from| self.element(from));
        let element = moved.unwrap_or_else(|| self.suited(face, kind));
        self.fits(face, element, moving)
    }

    /// Does the same as [`Level::can_place`] for an element that already exists.
    fn fits(&self, face: Face, element: Element, moving: Option<Face>) -> bool {
        let kind = element.kind;
        let (taken, support) = element.footprint(face);
        let covered = self.covered(face, element);
        self.has_room(face, element)
            && self.elements().all(|(other_face, other)| {
                if Some(other_face) == moving || kind.excludes(other.kind) {
                    return true;
                }
                let (other_taken, other_support) = other.footprint(other_face);
                self.covered(other_face, other).is_disjoint(&covered)
                    && !taken
                        .iter()
                        .any(|cell| other_taken.contains(cell) || other_support.contains(cell))
                    && !support.iter().any(|cell| other_taken.contains(cell))
            })
    }

    /// Face where an element lands if it is dropped on `face`.
    ///
    /// Elements fall to the floor and droppers rise to the ceiling, so any face
    /// of the same column will do. That matters because the faces that point
    /// away from the camera cannot be seen.
    #[must_use]
    pub fn landing(&self, face: Face, kind: ElementKind) -> Face {
        let is_wall = !matches!(face.side, Side::Up | Side::Down);
        let (side, direction) = match kind {
            ElementKind::EmancipationGrid | ElementKind::Goo if is_wall => return face,
            ElementKind::BallLauncher
            | ElementKind::BallCatcher
            | ElementKind::BluePortal
            | ElementKind::OrangePortal
            | ElementKind::Platform
            | ElementKind::Panel
            | ElementKind::Pillar
            | ElementKind::FlipPanel
            | ElementKind::SecurityCamera
            | ElementKind::Glass
            | ElementKind::Grate
            | ElementKind::HoledConcrete
            | ElementKind::HoledMetal
            | ElementKind::AngledPanel
            | ElementKind::Ramp
            | ElementKind::Countdown
            | ElementKind::ObservationRoom
            | ElementKind::WhiteLight
            | ElementKind::OrangeLight => return face,
            ElementKind::Entrance | ElementKind::Exit => (face.side, Side::Down),
            ElementKind::CubeDropper => (Side::Up, Side::Up),
            _ => (Side::Down, Side::Down),
        };
        let mut cell = face.cell;
        while self.is_open(cell.neighbor(direction)) {
            cell = cell.neighbor(direction);
        }
        Face { cell, side }
    }

    /// The element of a face with another length, see [`Element::height`]. A window that
    /// gets wider goes on to the side that has room for it, and what moves keeps a way to
    /// go.
    #[must_use]
    pub fn resized(&self, face: Face, element: Element, height: u8) -> Element {
        let same = Element {
            height,
            low: element.low.min(height.saturating_sub(1)),
            ..element
        };
        let other = Element {
            facing: element.facing.turned_left(),
            ..same
        };
        let fits = |element| self.fits(face, element, Some(face));
        if element.kind == ElementKind::ObservationRoom && !fits(same) && fits(other) {
            other
        } else {
            same
        }
    }

    /// Places an element, replacing the one a level can only have once. Returns
    /// whether there was a place for it.
    pub fn place(&mut self, face: Face, element: Element) -> bool {
        if !self.fits(face, element, None) {
            return false;
        }
        let replaced: Vec<Face> = self
            .elements()
            .filter(|(_, other)| element.kind.excludes(other.kind))
            .map(|(face, _)| face)
            .collect();
        // What was connected to the old one now belongs to the new one.
        for old in replaced {
            self.relocate(&[(old, face)]);
        }
        self.set_element(face, Some(element));
        true
    }

    /// Moves an element to another face. Returns whether it fits there.
    pub fn move_element(&mut self, from: Face, to: Face) -> bool {
        let Some(element) = self.element(from) else {
            return false;
        };
        if !self.fits(to, element, Some(from)) {
            return false;
        }
        self.relocate(&[(from, to)]);
        true
    }

    /// Puts a dropper over the cube of a face, or takes it away and leaves the cube on the
    /// floor. Returns where the element is now, or `None` if it has no place there.
    pub fn toggle_dropper(&mut self, face: Face) -> Option<Face> {
        let element = self.element(face)?;
        let kind = match element.kind {
            ElementKind::Cube => ElementKind::CubeDropper,
            ElementKind::CubeDropper => ElementKind::Cube,
            _ => return None,
        };
        let element = Element {
            kind,
            aside: None,
            ..element
        };
        let to = self.landing(face, kind);
        if !self.fits(to, element, Some(face)) {
            return None;
        }
        self.set_element(face, None);
        self.set_element(to, Some(element));
        Some(to)
    }

    /// Way a door has to look so that it closes the corridor it is in, which may
    /// have changed since the door was placed.
    #[must_use]
    pub fn door_facing(&self, cell: Cell, preferred: Facing) -> Facing {
        let open = |facing: Facing| {
            let across = facing.turned_left().side();
            self.is_open(cell.neighbor(across)) || self.is_open(cell.neighbor(across.opposite()))
        };
        if open(preferred) {
            preferred.turned_left()
        } else {
            preferred
        }
    }

    /// Faces of the elements that do not fit where they are.
    pub(crate) fn misplaced(&self) -> Vec<(Face, ElementKind)> {
        // The first of two elements that overlap keeps the place.
        let mut taken = BTreeSet::new();
        let mut supporting = BTreeSet::new();
        let mut covered = BTreeSet::new();
        self.elements()
            .filter(|(face, element)| {
                let (own, support) = element.footprint(*face);
                let faces = self.covered(*face, *element);
                let free = faces.is_disjoint(&covered)
                    && !own
                        .iter()
                        .any(|cell| taken.contains(cell) || supporting.contains(cell))
                    && !support.iter().any(|cell| taken.contains(cell));
                let fits = free && self.has_room(*face, *element);
                if fits {
                    taken.extend(own);
                    supporting.extend(support);
                    covered.extend(faces);
                }
                !fits
            })
            .map(|(face, element)| (face, element.kind))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shorthand for a face.
    fn face(x: i32, y: i32, z: i32, side: Side) -> Face {
        Face {
            cell: Cell::new(x, y, z),
            side,
        }
    }

    /// Shorthand for an element that looks east.
    fn element(kind: ElementKind) -> Element {
        Element::new(kind, Facing::East)
    }

    #[test]
    fn elements_only_go_where_they_fit() {
        let mut level = Level::room("test", [6, 6, 3]);
        let wall = face(5, 3, 0, Side::East);
        assert!(level.can_place(wall, ElementKind::Exit, None));
        // Above the floor, on the floor, and on the border between two rooms.
        assert!(!level.can_place(face(5, 3, 1, Side::East), ElementKind::Exit, None));
        assert!(!level.can_place(face(3, 3, 0, Side::Down), ElementKind::Exit, None));
        level.open_cell(Cell::new(9, 4, 2));
        assert!(!level.can_place(wall, ElementKind::Exit, None));
        assert!(level.can_place(wall, ElementKind::Entrance, None));

        assert!(!level.can_place(face(1, 1, 0, Side::Down), ElementKind::Door, None));
        assert!(!level.can_place(face(1, 1, 0, Side::Down), ElementKind::CubeDropper, None));
        let ceiling = level.landing(face(1, 1, 0, Side::Down), ElementKind::CubeDropper);
        assert_eq!(ceiling, face(1, 1, 2, Side::Up));
        assert!(level.can_place(ceiling, ElementKind::CubeDropper, None));
        assert_eq!(
            level.landing(face(5, 3, 2, Side::East), ElementKind::Exit),
            wall
        );
    }

    #[test]
    fn doors_turn_to_close_the_corridor() {
        let mut level = Level::room("test", [1, 4, 1]);
        let middle = face(0, 1, 0, Side::Down);
        assert!(level.can_place(middle, ElementKind::Door, None));
        let facing = level.door_facing(middle.cell, Facing::East);
        assert_eq!(facing, Facing::North);
        level.open_cell(Cell::new(1, 1, 0));
        assert!(!level.can_place(middle, ElementKind::Door, None));
    }

    #[test]
    fn elements_never_share_a_place() {
        let mut level = Level::room("test", [6, 6, 3]);
        assert!(level.place(face(5, 1, 0, Side::East), element(ElementKind::Exit)));
        // Two elevators need six blocks of wall.
        let near = face(5, 3, 0, Side::East);
        assert!(!level.place(near, element(ElementKind::Entrance)));
        // Moving the exit frees its old place.
        assert!(level.move_element(face(5, 1, 0, Side::East), near));
        assert_eq!(level.element(near), Some(element(ElementKind::Exit)));

        let cube = face(2, 2, 0, Side::Down);
        assert!(level.place(cube, element(ElementKind::Cube)));
        assert!(!level.place(cube, element(ElementKind::FloorButton)));
    }

    #[test]
    fn grids_go_from_wall_to_wall() {
        let mut level = Level::room("test", [9, 5, 2]);
        let place = face(4, 2, 0, Side::Down);
        // Across the narrow side. The other one is too long.
        let grid = level.suited(place, ElementKind::EmancipationGrid);
        assert_eq!(grid.facing, Facing::East);
        let across =
            |facing| level.grid(place, Element::new(ElementKind::EmancipationGrid, facing));
        assert_eq!(across(Facing::North), None);
        // A pit in one of the columns.
        level.open_cell(Cell::new(4, 0, -1));
        assert_eq!(level.grid(place, grid).unwrap().len(), 11);

        // Nothing can be on the floor under it, whichever comes first.
        let cube = face(4, 4, 0, Side::Down);
        assert!(level.place(cube, element(ElementKind::Cube)));
        assert!(!level.place(place, grid));
        assert!(level.move_element(cube, face(5, 4, 0, Side::Down)));
        assert!(level.place(place, grid));
        assert!(!level.place(cube, element(ElementKind::Cube)));
        // One more column still fits, but not on top of another element.
        level.set_element(cube, Some(element(ElementKind::Cube)));
        assert_eq!(level.misplaced(), [(cube, ElementKind::Cube)]);
    }

    #[test]
    fn rows_of_a_grid_go_as_far_as_their_own_walls() {
        let mut level = Level::room("test", [5, 3, 4]);
        level.set_element(face(0, 1, 0, Side::Down), None);
        // The row above the first one starts deeper in the wall, and something ends the next.
        level.open_cell(Cell::new(-1, 1, 2));
        level.close_cell(Cell::new(3, 1, 3));
        let wall = face(0, 1, 1, Side::West);
        let grid = level.suited(wall, ElementKind::EmancipationGrid);
        assert_eq!((grid.height, grid.edge(wall)), (1, Side::South));
        assert!(level.place(wall, grid));
        let count = |level: &Level| {
            level
                .grid(wall, level.element(wall).unwrap())
                .unwrap()
                .len()
        };
        assert_eq!(count(&level), 5);
        assert_eq!(level.ends(wall), Some(vec![(Side::Up, 1), (Side::Up, 0)]));
        for (end, to, ends, cells) in [
            (0, 2, [2, 0], 11),
            // No farther than the ceiling and the floor.
            (0, 9, [3, 0], 14),
            (1, -7, [3, -1], 19),
            (0, -5, [1, -1], 10),
        ] {
            let grid = level.stretched(wall, end, to).unwrap();
            level.set_element(wall, Some(grid));
            assert_eq!(level.ends(wall).unwrap(), ends.map(|end| (Side::Up, end)));
            assert_eq!(count(&level), cells);
        }
        // Turned, it is level with the floor and grows to the sides.
        let mut turned = level.element(wall).unwrap();
        (turned.facing, turned.low) = (Facing::East, 0);
        level.set_element(wall, Some(turned));
        let turned = level.stretched(wall, 0, 9).unwrap();
        level.set_element(wall, Some(turned));
        let ends = vec![(Side::South, 2), (Side::South, 0)];
        assert_eq!(level.ends(wall), Some(ends));
        assert!(
            level
                .grid(wall, turned)
                .unwrap()
                .iter()
                .all(|cell| cell.z == 1)
        );

        // On the floor it goes up to the ceiling again after it was lower.
        let floor = face(2, 0, 0, Side::Down);
        level.set_element(wall, None);
        assert!(level.place(floor, element(ElementKind::EmancipationGrid)));
        for (to, height) in [(2, 2), (9, 0)] {
            let grid = level.stretched(floor, 0, to).unwrap();
            assert_eq!(grid.height, height);
            level.set_element(floor, Some(grid));
        }
    }

    #[test]
    fn lifts_and_panels_start_at_the_first_end() {
        let mut level = Level::room("test", [3, 3, 4]);
        let floor = face(1, 1, 0, Side::Down);
        for (kind, up) in [(ElementKind::Lift, false), (ElementKind::Panel, true)] {
            level.set_element(floor, Some(element(kind)));
            assert_eq!(level.starts_active(floor), up);
            for (end, to, low, height, active) in [
                (usize::from(!up), 2, 0, 2, None),
                (usize::from(up), 1, 1, 2, None),
                // Past the other one, and as far as people fit under the ceiling.
                (usize::from(up), 8, 2, 3 + u8::from(up), Some(!up)),
            ] {
                let moved = level.stretched(floor, end, to).unwrap();
                assert_eq!(
                    (moved.low, moved.height, moved.active),
                    (low, height, active)
                );
                level.set_element(floor, Some(moved));
            }
        }
    }

    #[test]
    fn small_elements_go_next_to_the_edges() {
        let mut level = Level::room("test", [3, 3, 2]);
        let (floor, wall) = (face(1, 1, 0, Side::Down), face(2, 1, 1, Side::East));
        let count = |level: &Level, face, kind| level.places(face, element(kind)).len();
        for (place, kind, places) in [
            (floor, ElementKind::Cube, 5),
            (floor, ElementKind::FloorButton, 0),
            (wall, ElementKind::WhiteLight, 5),
            (wall, ElementKind::BluePortal, 8),
            (wall, ElementKind::Glass, 8),
            (wall, ElementKind::EmancipationGrid, 8),
        ] {
            assert_eq!(count(&level, place, kind), places, "{kind:?}");
        }
        let glass = element(ElementKind::Glass);
        assert_eq!(glass.shift(wall), [0, 0, 62]);
        // The feet of a turret stay inside the block.
        for turret in level.places(floor, element(ElementKind::Turret)) {
            assert!(turret.shift(floor).iter().all(|part| part.abs() + 28 < 64));
        }
        // A hole at the edge needs the block beside it.
        level.open_cell(Cell::new(3, 2, 1));
        assert_eq!(count(&level, wall, ElementKind::WhiteLight), 4);
    }

    #[test]
    fn slopes_stay_within_their_limits() {
        let slope = |kind, tilt| {
            Element {
                tilt,
                ..element(kind)
            }
            .slope()
        };
        assert_eq!(slope(ElementKind::AngledPanel, 60), 60);
        assert_eq!(slope(ElementKind::Ramp, 60), 45);
        // Damaged files may have any number.
        assert_eq!(slope(ElementKind::AngledPanel, 0), MIN_TILT);
        assert_eq!(slope(ElementKind::AngledPanel, 200), 90);
    }

    #[test]
    fn catchers_need_a_solid_block_behind() {
        let mut level = Level::room("test", [3, 3, 2]);
        level.open_cell(Cell::new(4, 1, 1));
        for side in Side::ALL {
            let free = level.faces().find(|face| face.side == side).unwrap();
            assert!(level.can_place(free, ElementKind::BallCatcher, None));
        }
        // Two of them on both sides of the same block.
        let [a, b] = [face(2, 1, 1, Side::East), face(4, 1, 1, Side::West)];
        assert!(level.place(a, element(ElementKind::BallCatcher)));
        assert!(!level.place(b, element(ElementKind::BallCatcher)));
        assert!(level.place(b, element(ElementKind::BallLauncher)));
    }

    #[test]
    fn portals_on_walls_stand_or_lie() {
        let level = Level::room("test", [3, 3, 2]);
        let wall = face(2, 1, 1, Side::East);
        let places = level.places(wall, element(ElementKind::BluePortal));
        for (shift, top) in [
            ([0, 24, 0], Side::Up),
            ([0, -24, 0], Side::Up),
            ([0, 0, 24], Side::North),
            ([0, 0, -24], Side::North),
        ] {
            let place = places.iter().find(|place| place.shift(wall) == shift);
            let place = place.unwrap();
            // One that lies has its top to any side.
            let sides = [place.top(wall), place.top(wall).opposite()];
            assert!(sides.contains(&top), "{shift:?}");
            // The point is on the side it moved to.
            assert_eq!(place.spot(wall), shift.map(|part| part * 2));
        }
        // Each one has its own point.
        let spots: BTreeSet<_> = places.iter().map(|place| place.spot(wall)).collect();
        assert_eq!(spots.len(), 8);
        assert!(places.iter().all(|place| place.top(wall) != Side::Down));
    }

    #[test]
    fn glass_is_as_large_as_its_ends_say() {
        let mut level = Level::room("test", [5, 3, 2]);
        let floor = face(1, 1, 0, Side::Down);
        let glass = level.suited(floor, ElementKind::Glass);
        assert_eq!((glass.height, glass.edge(floor)), (1, Side::East));
        assert!(level.place(floor, glass));
        let ends = [Side::Up, Side::North, Side::South];
        for (end, to, reached) in [(0, 9, 2), (1, 9, 1), (2, 1, 1), (1, -3, 0), (1, 1, 1)] {
            let glass = level.stretched(floor, end, to).unwrap();
            level.set_element(floor, Some(glass));
            assert_eq!(level.ends(floor).unwrap()[end], (ends[end], reached));
        }
        assert_eq!(level.element(floor).unwrap().blocks(floor).count(), 3 * 2);
        // On a wall it is something to walk on, until it is turned.
        let wall = face(0, 2, 0, Side::West);
        let grate = level.suited(wall, ElementKind::Grate);
        assert_eq!(
            (grate.edge(wall), grate.across(wall)),
            (Side::Up, Side::North)
        );
        let turned = Element {
            facing: Facing::North,
            ..grate
        };
        assert_eq!(
            (turned.edge(wall), turned.across(wall)),
            (Side::South, Side::Up)
        );
        // Every block of it has to be open.
        level.close_cell(Cell::new(1, 2, 1));
        assert_eq!(level.misplaced(), [(floor, ElementKind::Glass)]);
    }

    #[test]
    fn ramps_go_up_to_a_higher_floor() {
        let mut level = Level::room("test", [4, 4, 2]);
        level.close_cell(Cell::new(1, 2, 0));
        let floor = face(1, 1, 0, Side::Down);
        let ramp = level.suited(floor, ElementKind::Ramp);
        assert_eq!(ramp.facing, Facing::North);
        assert!(level.place(floor, ramp));
        // The wall behind it is hidden.
        assert!(!level.can_place(face(1, 1, 0, Side::North), ElementKind::BallCatcher, None));
        // Beside a wall and nothing else.
        let corner = face(0, 0, 0, Side::Down);
        assert_eq!(level.suited(corner, ElementKind::Ramp).facing, Facing::West);
    }

    #[test]
    fn stairs_take_two_blocks_of_floor() {
        let mut level = Level::room("test", [5, 5, 2]);
        // A higher floor to the north of where the stairs end.
        for x in 0..5 {
            level.set_element(face(x, 4, 0, Side::Down), None);
            level.close_cell(Cell::new(x, 4, 0));
        }
        let place = face(2, 2, 0, Side::Down);
        let element_there = level.suited(place, ElementKind::Stairs);
        assert_eq!(element_there.facing, Facing::North);
        assert!(level.place(place, element_there));
        // Neither the floor nor the pit is free.
        assert!(!level.place(face(2, 3, 0, Side::Down), element(ElementKind::Cube)));
        assert!(level.is_opening(face(2, 3, 0, Side::Down)));
        assert!(!level.is_opening(face(2, 1, 0, Side::Down)));
        // Too close to the wall behind, and under a low ceiling.
        let east = element(ElementKind::Stairs);
        assert!(!level.place(face(4, 0, 0, Side::Down), east));
        assert!(level.place(face(3, 0, 0, Side::Down), east));
        level.close_cell(Cell::new(4, 0, 1));
        assert_eq!(
            level.misplaced(),
            [(face(3, 0, 0, Side::Down), ElementKind::Stairs)]
        );
    }

    #[test]
    fn lifts_go_up_to_the_first_floor_beside_them() {
        let mut level = Level::room("test", [3, 3, 4]);
        for z in 0..2 {
            level.close_cell(Cell::new(1, 2, z));
        }
        let floor = face(1, 1, 0, Side::Down);
        let lift = level.suited(floor, ElementKind::Lift);
        assert_eq!((lift.height, lift.facing), (2, Facing::North));
        assert!(level.place(floor, lift));
        // There has to be room for people up there, and for the piston below.
        level.close_cell(Cell::new(1, 1, 2));
        assert_eq!(level.misplaced(), [(floor, ElementKind::Lift)]);
        level.open_cell(Cell::new(1, 1, 2));
        level.open_cell(Cell::new(1, 1, -3));
        assert_eq!(level.misplaced(), [(floor, ElementKind::Lift)]);
    }

    #[test]
    fn windows_grow_to_the_side_with_room() {
        let mut level = Level::room("test", [3, 3, 2]);
        let kind = ElementKind::ObservationRoom;
        let wall = |x| face(x, 2, 1, Side::North);
        // To the left there is only the corner, and to the right another block.
        assert!(level.place(wall(0), level.suited(wall(0), kind)));
        let room = level.element(wall(0)).unwrap();
        let wide = level.resized(wall(0), room, 2);
        assert_eq!(wide.floors(wall(0)), [wall(0), wall(1)]);
        level.set_element(wall(0), Some(wide));
        assert!(!level.can_place(wall(1), kind, None));
        assert!(level.can_place(wall(2), kind, None));
        // The last one has room only to the left, which another window takes.
        level.place(wall(2), level.suited(wall(2), kind));
        let room = level.element(wall(2)).unwrap();
        let wide = level.resized(wall(2), room, 2);
        assert_eq!(wide.floors(wall(2)), [wall(2), wall(1)]);
        level.set_element(wall(2), Some(wide));
        assert!(!level.misplaced().is_empty());
        // A small one takes a single block.
        assert_eq!(level.resized(wall(2), room, 0).floors(wall(2)), [wall(2)]);
    }

    #[test]
    fn panels_need_room_to_come_out_and_to_go_in() {
        let mut level = Level::room("test", [3, 3, 2]);
        let kind = ElementKind::Panel;
        for (place, limit) in [
            (face(1, 1, 1, Side::Up), 2),
            (face(0, 1, 1, Side::West), 3),
            (face(1, 1, 0, Side::Down), 2),
        ] {
            for height in 0..=4 {
                let panel = Element {
                    height,
                    ..element(kind)
                };
                let fits = (1..=limit).contains(&height);
                assert_eq!(level.has_room(place, panel), fits, "{place:?} {height}");
            }
        }
        level.open_cell(Cell::new(-2, 1, 1));
        assert!(!level.can_place(face(0, 1, 1, Side::West), kind, None));
    }

    #[test]
    fn cubes_get_and_lose_their_dropper() {
        let mut level = Level::room("test", [3, 3, 4]);
        let [floor, ceiling] = [face(1, 1, 0, Side::Down), face(1, 1, 3, Side::Up)];
        let cube = Element {
            cube: CubeType::Sphere,
            aside: Some(Facing::North),
            ..element(ElementKind::Cube)
        };
        level.set_element(floor, Some(cube));
        assert_eq!(level.toggle_dropper(floor), Some(ceiling));
        assert_eq!(level.element(floor), None);
        let dropper = level.element(ceiling).unwrap();
        assert_eq!(dropper.kind, ElementKind::CubeDropper);
        assert_eq!(dropper.cube, CubeType::Sphere);
        assert_eq!(level.toggle_dropper(ceiling), Some(floor));
        // There is no room for the tube in the ceiling.
        level.open_cell(Cell::new(1, 1, 5));
        assert_eq!(level.toggle_dropper(floor), None);
        assert_eq!(level.element(floor).unwrap().kind, ElementKind::Cube);
    }

    #[test]
    fn incinerators_take_four_blocks_and_lean_on_a_wall() {
        let mut level = Level::room("test", [4, 3, 2]);
        level.set_element(face(0, 1, 0, Side::Down), None);
        let kind = ElementKind::Incinerator;
        let place = face(3, 1, 0, Side::Down);
        let element = level.suited(place, kind);
        // Two more would be in the wall if it looked east or north.
        assert_eq!(element.facing, Facing::West);
        assert!(level.place(place, element));
        for (x, y, taken) in [(3, 1, true), (2, 0, true), (1, 0, false), (3, 2, false)] {
            let floor = face(x, y, 0, Side::Down);
            assert_eq!(level.is_opening(floor), taken, "{x} {y}");
            assert_eq!(!level.can_place(floor, ElementKind::Cube, None), taken);
        }
        level.open_cell(Cell::new(2, 0, -2));
        assert_eq!(level.misplaced(), [(place, kind)]);
    }

    #[test]
    fn platforms_need_both_walls_and_room_for_people() {
        let mut level = Level::room("test", [4, 3, 2]);
        let kind = ElementKind::Platform;
        assert!(!level.can_place(face(0, 1, 1, Side::West), kind, None));
        assert!(!level.can_place(face(0, 1, 0, Side::Down), kind, None));
        assert!(level.place(face(0, 1, 0, Side::West), element(kind)));
        // The other end is taken too.
        assert!(!level.can_place(face(3, 1, 0, Side::East), kind, None));
        level.close_cell(Cell::new(2, 1, 1));
        assert_eq!(level.misplaced(), [(face(0, 1, 0, Side::West), kind)]);
    }

    #[test]
    fn portals_need_a_surface_that_accepts_them() {
        let mut level = Level::room("test", [3, 3, 2]);
        let wall = face(2, 1, 1, Side::East);
        assert_eq!(level.landing(wall, ElementKind::BluePortal), wall);
        assert!(level.place(wall, element(ElementKind::BluePortal)));
        level.set_surface(wall, Surface::NoPortal);
        assert_eq!(level.misplaced(), [(wall, ElementKind::BluePortal)]);
        assert!(!level.can_place(wall, ElementKind::OrangePortal, Some(wall)));
    }

    #[test]
    fn diagonal_walls_hide_a_corner_and_reach_the_ceiling() {
        let mut level = Level::room("test", [3, 3, 2]);
        let floor = face(2, 2, 0, Side::Down);
        assert!(level.place(floor, element(ElementKind::DiagonalConcrete)));
        // No higher than the room.
        let taller = level.stretched(floor, 0, 9).unwrap();
        assert_eq!(taller.height, 2);
        level.set_element(floor, Some(taller));
        assert_eq!(level.ends(floor), Some(vec![(Side::Up, 2)]));
        let button = ElementKind::BallCatcher;
        for (x, y, side, is_free) in [
            (2, 2, Side::East, false),
            (2, 2, Side::North, false),
            (2, 2, Side::Up, false),
            (2, 1, Side::East, true),
        ] {
            assert_eq!(level.can_place(face(x, y, 1, side), button, None), is_free);
        }
    }

    #[test]
    fn a_new_start_replaces_the_old_one() {
        let mut level = Level::room("test", [6, 6, 3]);
        assert!(level.place(face(0, 3, 0, Side::West), element(ElementKind::Entrance)));
        let kinds: Vec<_> = level.elements().map(|(_, e)| e.kind).collect();
        assert_eq!(kinds, [ElementKind::Entrance]);
    }
}
