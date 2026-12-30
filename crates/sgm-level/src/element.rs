//! Elements placed on the faces of a level, and where each one fits.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::grid::{Cell, Facing, Side};
use crate::level::{Face, Level, Surface};

/// Largest distance between the walls that hold an emancipation grid, in blocks.
const MAX_GRID_WIDTH: usize = 8;

/// Everything that can be placed in a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementKind {
    /// The player simply appears here.
    Start,
    /// Elevator that brings the player, behind a wall.
    Entrance,
    /// Door and elevator that end the level, behind a wall.
    Exit,
    /// Door that closes a corridor one block wide.
    Door,
    /// Large button for cubes and people.
    FloorButton,
    /// Small button on a stand, which people press by hand.
    PedestalButton,
    /// Weighted storage cube.
    Cube,
    /// Weighted companion cube.
    CompanionCube,
    /// Tube in the ceiling that drops cubes.
    CubeDropper,
    /// Pedestal with a portal gun that only fires blue portals.
    BlueGunPedestal,
    /// Pedestal with a portal gun that fires both portals.
    FullGunPedestal,
    /// Field that destroys cubes and portals, from wall to wall and from the
    /// floor to the ceiling. One walks through it the way it faces.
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
    /// Piece of a wall that a piston pushes into the room, or of a floor that
    /// rises as a solid pillar.
    Panel,
    /// Piece of floor that is a pool of toxic liquid. The ones side by side are the
    /// same pool.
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
    /// Narrow floor made of a grate that comes out of a wall, level with the floor of
    /// the block above. It has handrails where people could fall.
    Catwalk,
    /// Wedge that goes up one block the way it faces. It has the surface of the
    /// floor it is on.
    Ramp,
    /// Tall sign with the number of the chamber, two blocks high.
    ChamberSign,
    /// Sign that shows the way out, with an arrow.
    ExitSign,
    /// Small picture on any face, mostly warnings.
    Picture,
    /// Clock on a wall. It gives its order when it gets to zero.
    Countdown,
}

/// What a picture shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Picture {
    /// An arrow.
    #[default]
    Arrow,
    /// A dropper and the cube it drops.
    BoxDispenser,
    /// A cube that falls on a person.
    BoxHurt,
    /// A slice of cake.
    Cake,
    /// A catcher and the energy ball that goes into it.
    Catcher,
    /// An energy ball that hits a person.
    EnergyBall,
    /// A person who loves a companion cube.
    CompanionCube,
    /// A person who has to leave it.
    BrokenHeart,
    /// An incinerator.
    Incinerator,
    /// A person in toxic goo.
    Toxic,
    /// A turret that shoots at a person.
    Turret,
    /// How to be flung: the jump.
    Fling1,
    /// How to be flung: the flight.
    Fling2,
    /// How to fire a portal in the air: the shot.
    Midair1,
    /// How to fire a portal in the air: the landing.
    Midair2,
    /// A crossed out drinking fountain.
    Fountain,
    /// One dot. Dots show the order of places.
    Dots1,
    /// Two dots.
    Dots2,
    /// Three dots.
    Dots3,
    /// Four dots.
    Dots4,
}

impl Picture {
    /// Every picture, in the order of the menu.
    pub const ALL: [Self; 20] = [
        Self::Arrow,
        Self::BoxDispenser,
        Self::BoxHurt,
        Self::Cake,
        Self::Catcher,
        Self::EnergyBall,
        Self::CompanionCube,
        Self::BrokenHeart,
        Self::Incinerator,
        Self::Toxic,
        Self::Turret,
        Self::Fling1,
        Self::Fling2,
        Self::Midair1,
        Self::Midair2,
        Self::Fountain,
        Self::Dots1,
        Self::Dots2,
        Self::Dots3,
        Self::Dots4,
    ];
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

/// An element attached to a face. The level stores which one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Element {
    /// What it is.
    pub kind: ElementKind,
    /// Which way it looks. Ignored by the ones that go on walls.
    pub facing: Facing,
    /// How long a pedestal button stays down. Zero means forever. Ignored by the
    /// other elements.
    #[serde(default)]
    pub seconds: u8,
    /// How many blocks a lift goes up, a panel comes out, or glass and grates go away
    /// from their face. Ignored by the other elements.
    #[serde(default = "one")]
    pub height: u8,
    /// Whether a lift has a floor of concrete, which accepts portals, instead of
    /// glass. Ignored by the other elements.
    #[serde(default)]
    pub concrete: bool,
    /// How many degrees a turret is turned to the left of `facing`. Ignored by the
    /// other elements.
    #[serde(default)]
    pub angle: u16,
    /// Number on the sign of a chamber, up to [`MAX_NUMBER`]. Ignored by the other
    /// elements.
    #[serde(default)]
    pub number: u8,
    /// What a picture shows. Ignored by the other elements.
    #[serde(default)]
    pub picture: Picture,
}

/// Height of a lift in files that say nothing about it.
pub(crate) const fn one() -> u8 {
    1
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
            height: 1,
            concrete: false,
            angle: 0,
            number: 0,
            picture: Picture::Arrow,
        }
    }

    /// Seconds a countdown takes. Its clock does not fit more than a minute.
    #[must_use]
    pub fn countdown(self) -> u8 {
        self.seconds.clamp(1, 60)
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
    /// the first one is level with the floor of the block above. Pictures and arrows
    /// have their top there.
    #[must_use]
    pub const fn edge(self, face: Face) -> Side {
        if matches!(self.kind, ElementKind::Catwalk) {
            return Side::Up;
        }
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

    /// Blocks along which glass or a grate goes.
    pub fn blocks(self, face: Face) -> impl Iterator<Item = Cell> {
        (0..i32::from(self.height)).map(move |away| beyond(face, -away))
    }

    /// Solid cells behind the face that the element takes for itself, and solid
    /// cells that only have to stay solid.
    #[must_use]
    pub fn footprint(self, face: Face) -> (Vec<Cell>, Vec<Cell>) {
        let (depth, height) = match self.kind {
            ElementKind::Entrance => (3, 2),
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
            ElementKind::Lift | ElementKind::Panel => {
                // The pit, and behind it the piston while the element is in.
                let hole = (1..=i32::from(self.height) + 1).map(|depth| beyond(face, depth));
                return (hole.collect(), Vec::new());
            }
            ElementKind::BallCatcher | ElementKind::Goo => {
                return (vec![face.cell.neighbor(face.side)], Vec::new());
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

    /// Pieces of floor that become the element, for the ones larger than a block.
    /// Only the first one for the others.
    fn floors(self, face: Face) -> Vec<Face> {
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
        floors
    }
}

impl ElementKind {
    /// Every kind, in the order of the palette.
    pub const ALL: [Self; 33] = [
        Self::Start,
        Self::Entrance,
        Self::Exit,
        Self::Door,
        Self::FloorButton,
        Self::PedestalButton,
        Self::Cube,
        Self::CompanionCube,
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
        Self::Goo,
        Self::Incinerator,
        Self::Turret,
        Self::RocketTurret,
        Self::SecurityCamera,
        Self::Glass,
        Self::Grate,
        Self::Catwalk,
        Self::Ramp,
        Self::ChamberSign,
        Self::ExitSign,
        Self::Picture,
        Self::Countdown,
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

    /// Tells whether this is a thin wall or floor one sees through.
    #[must_use]
    pub const fn is_pane(self) -> bool {
        matches!(self, Self::Glass | Self::Grate | Self::Catwalk)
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
            | Self::Catwalk
            | Self::ChamberSign
            | Self::ExitSign
            | Self::Countdown => !matches!(side, Side::Up | Side::Down),
            Self::CubeDropper => matches!(side, Side::Up),
            Self::Panel => !matches!(side, Side::Up),
            Self::BallLauncher | Self::BallCatcher | Self::BluePortal | Self::OrangePortal => true,
            Self::Glass | Self::Grate | Self::Picture => true,
            _ => matches!(side, Side::Down),
        }
    }
}

/// Highest a lift goes and farthest a panel comes out, in blocks. They are slow, so
/// more would take too long.
pub const MAX_LIFT: u8 = 4;

/// Largest number there is a sign for.
pub const MAX_NUMBER: u8 = 19;

/// Longest glass or grate, in blocks.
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

    /// Tells whether this piece of floor is part of stairs or of an incinerator.
    pub(crate) fn is_opening(&self, face: Face) -> bool {
        // It begins on the face itself or on one of those around it.
        let begins = |from: Face| {
            self.element(from).is_some_and(|element| {
                matches!(element.kind, ElementKind::Stairs | ElementKind::Incinerator)
                    && element.floors(from).contains(&face)
            })
        };
        let row = |cell: Cell| [cell, cell.neighbor(Side::East), cell.neighbor(Side::West)];
        row(face.cell)
            .into_iter()
            .flat_map(|cell| [cell, cell.neighbor(Side::North), cell.neighbor(Side::South)])
            .any(|cell| begins(Face { cell, ..face }))
    }

    /// Blocks an emancipation grid fills, or `None` if there are no walls on both
    /// sides to hold it.
    #[must_use]
    pub fn grid(&self, face: Face, facing: Facing) -> Option<Vec<Cell>> {
        let run = |from: Cell, side: Side| {
            std::iter::successors(Some(from), move |cell| Some(cell.neighbor(side)))
                // Damaged files may have blocks where there is no next one.
                .take_while(|cell| cell.in_bounds() && self.is_open(*cell))
        };
        let left = facing.turned_left().side();
        let row: Vec<Cell> = run(face.cell, left)
            .chain(run(face.cell, left.opposite()).skip(1))
            .take(MAX_GRID_WIDTH + 1)
            .collect();
        (row.len() <= MAX_GRID_WIDTH).then(|| {
            // Each column has its own floor and ceiling.
            row.into_iter()
                .flat_map(|cell| run(cell, Side::Up).chain(run(cell, Side::Down).skip(1)))
                .collect()
        })
    }

    /// Faces where nothing else can be because of an element.
    pub(crate) fn covered(&self, face: Face, element: Element) -> BTreeSet<Face> {
        let mut faces = BTreeSet::from([face]);
        if element.kind == ElementKind::EmancipationGrid {
            let through = element.facing.side();
            for cell in self.grid(face, element.facing).unwrap_or_default() {
                let sides = Side::ALL.into_iter();
                let sides = sides.filter(|side| *side != through && *side != through.opposite());
                faces.extend(sides.map(|side| Face { cell, side }));
            }
        }
        faces.extend(element.floors(face));
        if element.kind == ElementKind::Platform {
            faces.insert(self.across_from(face));
        }
        if element.kind == ElementKind::ChamberSign {
            let cell = face.cell.neighbor(Side::Up);
            faces.insert(Face { cell, ..face });
        }
        if element.kind == ElementKind::Ramp {
            // The walls it hides.
            let left = element.facing.turned_left().side();
            let sides = [element.facing.side(), left, left.opposite()];
            faces.extend(sides.map(|side| Face { side, ..face }));
        }
        faces
    }

    /// Tells whether people who are level with the floor above this block can come
    /// from there to the block beside it, on the way `towards`. A catwalk has no
    /// handrail there.
    #[must_use]
    pub fn leads(&self, cell: Cell, towards: Side) -> bool {
        !self.is_open(cell)
            || self.elements().any(|(face, element)| match element.kind {
                ElementKind::Ramp => face.cell == cell && element.facing.side() == towards,
                ElementKind::Stairs => {
                    let last = element.floors(face).last().map(|floor| floor.cell);
                    last == Some(cell) && element.facing.side() == towards
                }
                ElementKind::Lift => beyond(face, 1 - i32::from(element.height)) == cell,
                ElementKind::Platform => {
                    let ends = [face.cell, self.across_from(face).cell];
                    let within = |part: fn(Cell) -> i32| {
                        let [a, b] = ends.map(part);
                        (a.min(b)..=a.max(b)).contains(&part(cell))
                    };
                    within(|cell| cell.x) && within(|cell| cell.y) && within(|cell| cell.z)
                }
                _ => false,
            })
    }

    /// Tells whether glass, a grate or a catwalk can be in a block.
    fn holds_pane(&self, kind: ElementKind, cell: Cell) -> bool {
        // People walk over the last one.
        self.is_open(cell)
            && (kind != ElementKind::Catwalk || self.is_open(cell.neighbor(Side::Up)))
    }

    /// The way to a floor that is some blocks higher, right beside this one.
    fn ledge(&self, face: Face, height: u8) -> Option<Facing> {
        [Facing::East, Facing::North, Facing::West, Facing::South]
            .into_iter()
            .find(|facing| {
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
            self.grid(face, *facing)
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
        if kind.is_pane() {
            // Goes all the way to the other side.
            let mut pane = Element {
                height: MAX_PANE,
                ..Element::new(kind, Facing::East)
            };
            let room = pane
                .blocks(face)
                .take_while(|cell| self.holds_pane(kind, *cell));
            pane.height = room.count().max(1) as u8;
            return pane;
        }
        let every = [Facing::East, Facing::North, Facing::West, Facing::South];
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
            // Goes up to a higher floor, or at least to a wall.
            ElementKind::Ramp => self.ledge(face, 1).unwrap_or_else(|| {
                every
                    .into_iter()
                    .find(|facing| !self.is_open(face.cell.neighbor(facing.side())))
                    .unwrap_or(Facing::East)
            }),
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
        let Element { kind, facing, .. } = element;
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
                ElementKind::EmancipationGrid => self.grid(face, facing).is_some(),
                ElementKind::ChamberSign => self.has_face(Face {
                    cell: face.cell.neighbor(Side::Up),
                    ..face
                }),
                ElementKind::Incinerator => element
                    .floors(face)
                    .into_iter()
                    .all(|floor| self.has_face(floor)),
                ElementKind::Stairs => element.floors(face).into_iter().all(|floor| {
                    // People go up to the height of the next block.
                    self.has_face(floor) && self.is_open(floor.cell.neighbor(Side::Up))
                }),
                ElementKind::Lift | ElementKind::Panel => {
                    // The last one of a lift is for the people on it.
                    let people = i32::from(kind == ElementKind::Lift);
                    let last = i32::from(element.height) - 1 + people;
                    element.height > 0 && (0..=last).all(|away| self.is_open(beyond(face, -away)))
                }
                ElementKind::Glass | ElementKind::Grate | ElementKind::Catwalk => {
                    let mut blocks = element.blocks(face);
                    element.height > 0 && blocks.all(|cell| self.holds_pane(kind, cell))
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
        let (side, direction) = match kind {
            ElementKind::BallLauncher
            | ElementKind::BallCatcher
            | ElementKind::BluePortal
            | ElementKind::OrangePortal
            | ElementKind::Platform
            | ElementKind::Panel
            | ElementKind::SecurityCamera
            | ElementKind::Glass
            | ElementKind::Grate
            | ElementKind::Catwalk
            | ElementKind::ExitSign
            | ElementKind::Picture
            | ElementKind::Countdown => return face,
            ElementKind::Entrance | ElementKind::Exit | ElementKind::ChamberSign => {
                (face.side, Side::Down)
            }
            ElementKind::CubeDropper => (Side::Up, Side::Up),
            _ => (Side::Down, Side::Down),
        };
        let mut cell = face.cell;
        while self.is_open(cell.neighbor(direction)) {
            cell = cell.neighbor(direction);
        }
        Face { cell, side }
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
        assert_eq!(level.grid(place, Facing::North), None);
        // A pit in one of the columns.
        level.open_cell(Cell::new(4, 0, -1));
        assert_eq!(level.grid(place, Facing::East).unwrap().len(), 11);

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
    fn glass_goes_to_the_other_side() {
        let mut level = Level::room("test", [5, 3, 2]);
        let floor = face(1, 1, 0, Side::Down);
        let glass = level.suited(floor, ElementKind::Glass);
        assert_eq!((glass.height, glass.edge(floor)), (2, Side::East));
        assert!(level.place(floor, glass));
        // On a wall it is something to walk on, until it is turned.
        let wall = face(0, 2, 0, Side::West);
        let grate = level.suited(wall, ElementKind::Grate);
        assert_eq!((grate.height, grate.edge(wall)), (5, Side::Up));
        let turned = Element {
            facing: Facing::North,
            ..grate
        };
        assert_eq!(turned.edge(wall), Side::South);
        level.close_cell(Cell::new(1, 1, 1));
        assert_eq!(level.misplaced(), [(floor, ElementKind::Glass)]);
    }

    #[test]
    fn catwalks_need_room_for_people() {
        let mut level = Level::room("test", [5, 3, 3]);
        let kind = ElementKind::Catwalk;
        let wall = face(0, 1, 0, Side::West);
        let catwalk = level.suited(wall, kind);
        assert_eq!((catwalk.height, catwalk.edge(wall)), (5, Side::Up));
        assert!(!level.can_place(face(0, 1, 2, Side::West), kind, None));
        assert!(!level.can_place(face(0, 1, 0, Side::Down), kind, None));
        assert!(level.place(wall, catwalk));
        level.close_cell(Cell::new(3, 1, 1));
        assert_eq!(level.misplaced(), [(wall, kind)]);
    }

    #[test]
    fn ways_up_lead_to_the_block_above() {
        let mut level = Level::room("test", [6, 6, 3]);
        let ramp = Element::new(ElementKind::Ramp, Facing::North);
        assert!(level.place(face(1, 1, 0, Side::Down), ramp));
        assert!(level.place(
            face(3, 0, 0, Side::Down),
            Element::new(ElementKind::Stairs, Facing::North)
        ));
        let lift = Element {
            height: 2,
            ..element(ElementKind::Lift)
        };
        assert!(level.place(face(5, 5, 0, Side::Down), lift));
        assert!(level.place(face(0, 3, 1, Side::West), element(ElementKind::Platform)));
        for (x, y, z, towards, leads) in [
            (1, 1, 0, Side::North, true),
            (1, 1, 0, Side::South, false),
            (3, 1, 0, Side::North, true),
            (3, 0, 0, Side::North, false),
            (5, 5, 1, Side::West, true),
            (5, 5, 0, Side::West, false),
            (4, 3, 1, Side::North, true),
            (4, 3, 0, Side::North, false),
            (2, 2, 0, Side::North, false),
            (2, 2, -1, Side::North, true),
        ] {
            assert_eq!(
                level.leads(Cell::new(x, y, z), towards),
                leads,
                "{x} {y} {z}"
            );
        }
    }

    #[test]
    fn chamber_signs_take_two_blocks_of_wall() {
        let mut level = Level::room("test", [4, 4, 2]);
        let kind = ElementKind::ChamberSign;
        let wall = level.landing(face(3, 1, 1, Side::East), kind);
        assert_eq!(wall, face(3, 1, 0, Side::East));
        assert!(level.place(wall, element(kind)));
        assert!(!level.can_place(face(3, 1, 1, Side::East), ElementKind::Picture, None));
        level.open_cell(Cell::new(4, 1, 1));
        assert_eq!(level.misplaced(), [(wall, kind)]);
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
    fn panels_need_room_to_come_out_and_to_go_in() {
        let mut level = Level::room("test", [3, 3, 2]);
        let kind = ElementKind::Panel;
        assert!(!level.can_place(face(1, 1, 1, Side::Up), kind, None));
        for (place, limit) in [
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
    fn a_new_start_replaces_the_old_one() {
        let mut level = Level::room("test", [6, 6, 3]);
        assert!(level.place(face(0, 3, 0, Side::West), element(ElementKind::Entrance)));
        let kinds: Vec<_> = level.elements().map(|(_, e)| e.kind).collect();
        assert_eq!(kinds, [ElementKind::Entrance]);
    }
}
