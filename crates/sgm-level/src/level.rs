//! The level itself: open cells, surfaces and the player start.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::grid::{Cell, Facing, Side};

/// Tells whether portals can be placed on a face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    /// Concrete: accepts portals.
    #[default]
    Portal,
    /// Metal: rejects portals.
    NoPortal,
}

/// A visible face, identified from the open side.
///
/// `side` points from the open cell to the solid block that holds the face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Face {
    /// Open cell from which the face is seen.
    pub cell: Cell,
    /// Side of the open cell where the face is.
    pub side: Side,
}

/// Where the player appears and which way they look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerStart {
    /// Open cell that holds the player.
    pub cell: Cell,
    /// Initial look direction.
    pub facing: Facing,
}

/// A complete level.
///
/// Ordered collections keep every export deterministic, which golden files and
/// version control depend on.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Level {
    /// Name shown to the user. It is not used as a file name directly.
    pub name: String,
    /// Player start, or `None` while it was not placed yet.
    pub player_start: Option<PlayerStart>,
    /// Cells that hold air. Everything else is solid.
    open: BTreeSet<Cell>,
    /// Faces whose surface differs from the default.
    surfaces: BTreeMap<Face, Surface>,
}

impl Level {
    /// Creates an empty, fully solid level.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    /// Creates a box-shaped room with one corner at the origin and the player
    /// in the middle of the west wall, looking east.
    ///
    /// `size` holds the width (X), depth (Y) and height (Z) in blocks.
    #[must_use]
    pub fn room(name: impl Into<String>, size: [u8; 3]) -> Self {
        let mut level = Self::new(name);
        let [width, depth, height] = size.map(i32::from);
        for x in 0..width {
            for y in 0..depth {
                for z in 0..height {
                    level.open_cell(Cell::new(x, y, z));
                }
            }
        }
        level.player_start = Some(PlayerStart {
            cell: Cell::new(0, depth / 2, 0),
            facing: Facing::East,
        });
        level
    }

    /// Carves the cell out of the solid.
    pub fn open_cell(&mut self, cell: Cell) {
        self.open.insert(cell);
    }

    /// Fills the cell again.
    pub fn close_cell(&mut self, cell: Cell) {
        self.open.remove(&cell);
    }

    /// Tells whether the cell holds air.
    #[must_use]
    pub fn is_open(&self, cell: Cell) -> bool {
        self.open.contains(&cell)
    }

    /// Iterates over the open cells in a stable order.
    pub fn open_cells(&self) -> impl ExactSizeIterator<Item = Cell> + '_ {
        self.open.iter().copied()
    }

    /// Tells whether the face exists: open on one side and solid on the other.
    #[must_use]
    pub fn has_face(&self, face: Face) -> bool {
        self.is_open(face.cell) && !self.is_open(face.cell.neighbor(face.side))
    }

    /// Iterates over every visible face in a stable order.
    pub fn faces(&self) -> impl Iterator<Item = Face> + '_ {
        self.open_cells()
            .flat_map(|cell| Side::ALL.map(|side| Face { cell, side }))
            .filter(|face| self.has_face(*face))
    }

    /// Surface of a face. Faces never painted accept portals.
    #[must_use]
    pub fn surface(&self, face: Face) -> Surface {
        self.surfaces.get(&face).copied().unwrap_or_default()
    }

    /// Changes the surface of a face.
    pub fn set_surface(&mut self, face: Face, surface: Surface) {
        // Only differences from the default are stored, so painting a face back
        // leaves no trace in the project file.
        if surface == Surface::default() {
            self.surfaces.remove(&face);
        } else {
            self.surfaces.insert(face, surface);
        }
    }

    /// Forgets the paint of faces that no longer exist, so carving a place again
    /// does not bring old surfaces back.
    pub fn prune_surfaces(&mut self) {
        let open = &self.open;
        self.surfaces.retain(|face, _| {
            open.contains(&face.cell) && !open.contains(&face.cell.neighbor(face.side))
        });
    }

    /// Iterates over the faces whose surface differs from the default.
    pub fn painted_faces(&self) -> impl Iterator<Item = (Face, Surface)> + '_ {
        self.surfaces
            .iter()
            .map(|(face, surface)| (*face, *surface))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_exposes_only_its_outer_faces() {
        let level = Level::room("test", [2, 3, 1]);
        assert_eq!(level.open_cells().len(), 6);
        // Surface area of a 2 x 3 x 1 box.
        assert_eq!(level.faces().count(), 2 * (2 * 3 + 2 + 3));
    }

    #[test]
    fn painting_back_to_default_leaves_no_trace() {
        let mut level = Level::room("test", [1, 1, 1]);
        let face = Face {
            cell: Cell::new(0, 0, 0),
            side: Side::Up,
        };
        level.set_surface(face, Surface::NoPortal);
        assert_eq!(level.surface(face), Surface::NoPortal);
        level.set_surface(face, Surface::Portal);
        assert_eq!(level, Level::room("test", [1, 1, 1]));
    }

    #[test]
    fn closing_a_cell_removes_its_faces() {
        let mut level = Level::room("test", [1, 1, 1]);
        level.close_cell(Cell::new(0, 0, 0));
        assert_eq!(level.faces().count(), 0);
    }
}
