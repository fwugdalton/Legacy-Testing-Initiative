//! Elements placed on the faces of a level, and where each one fits.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::grid::{Cell, Facing, Side};
use crate::level::{Face, Level};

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
}

impl Element {
    /// Creates an element with the usual settings.
    #[must_use]
    pub const fn new(kind: ElementKind, facing: Facing) -> Self {
        Self {
            kind,
            facing,
            seconds: 0,
        }
    }
}

impl ElementKind {
    /// Every kind, in the order of the palette.
    pub const ALL: [Self; 14] = [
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

    /// Tells whether placing this takes the other one away.
    const fn excludes(self, other: Self) -> bool {
        self.is_unique() && other.is_unique() && self.is_start() == other.is_start()
    }

    /// Tells whether the element goes on faces that point to this side.
    #[must_use]
    pub const fn goes_on(self, side: Side) -> bool {
        match self {
            Self::Entrance | Self::Exit => !matches!(side, Side::Up | Side::Down),
            Self::CubeDropper => matches!(side, Side::Up),
            Self::BallLauncher | Self::BallCatcher => true,
            _ => matches!(side, Side::Down),
        }
    }

    /// Solid cells behind the face that the element takes for itself, and solid
    /// cells that only have to stay solid.
    #[must_use]
    pub fn footprint(self, face: Face) -> (Vec<Cell>, Vec<Cell>) {
        let (depth, height) = match self {
            Self::Entrance => (3, 2),
            Self::Exit => (4, 3),
            Self::CubeDropper => {
                let first = face.cell.neighbor(Side::Up);
                return (vec![first, first.neighbor(Side::Up)], Vec::new());
            }
            Self::BallCatcher => return (vec![face.cell.neighbor(face.side)], Vec::new()),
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
}

impl Level {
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
        faces
    }

    /// A new element for this face, looking the way it usually makes sense
    /// there.
    #[must_use]
    pub fn suited(&self, face: Face, kind: ElementKind) -> Element {
        let width = |facing: &Facing| {
            self.grid(face, *facing)
                .map_or(usize::MAX, |cells| cells.len())
        };
        let facing = match kind {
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
    fn has_room(&self, face: Face, Element { kind, facing, .. }: Element) -> bool {
        let walled = |a: Side, b: Side| {
            !self.is_open(face.cell.neighbor(a)) && !self.is_open(face.cell.neighbor(b))
        };
        let (taken, support) = kind.footprint(face);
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
        let (taken, support) = kind.footprint(face);
        let covered = self.covered(face, element);
        self.has_room(face, element)
            && self.elements().all(|(other_face, other)| {
                if Some(other_face) == moving || kind.excludes(other.kind) {
                    return true;
                }
                let (other_taken, other_support) = other.kind.footprint(other_face);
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
            ElementKind::BallLauncher | ElementKind::BallCatcher => return face,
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
                let (own, support) = element.kind.footprint(*face);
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
    fn a_new_start_replaces_the_old_one() {
        let mut level = Level::room("test", [6, 6, 3]);
        assert!(level.place(face(0, 3, 0, Side::West), element(ElementKind::Entrance)));
        let kinds: Vec<_> = level.elements().map(|(_, e)| e.kind).collect();
        assert_eq!(kinds, [ElementKind::Entrance]);
    }
}
