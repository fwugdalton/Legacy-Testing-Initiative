//! The level itself: open cells, surfaces and elements.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::element::{Element, ElementKind, StartingGun};
use crate::grid::{Cell, Facing, Side};
use crate::link::Connection;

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Face {
    /// Open cell from which the face is seen.
    pub cell: Cell,
    /// Side of the open cell where the face is.
    pub side: Side,
}

/// A complete level.
///
/// Ordered collections keep every export deterministic, which golden files and
/// version control depend on.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Level {
    /// Name shown to the user. It is not used as a file name directly.
    pub name: String,
    /// Portal gun the player has at the start.
    pub starting_gun: StartingGun,
    /// Cells that hold air. Everything else is solid.
    open: BTreeSet<Cell>,
    /// Faces whose surface differs from the default.
    surfaces: BTreeMap<Face, Surface>,
    /// Elements, by the face they are attached to.
    elements: BTreeMap<Face, Element>,
    /// Which element each button works on.
    connections: BTreeSet<Connection>,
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
        let floor = Face {
            cell: Cell::new(0, depth / 2, 0),
            side: Side::Down,
        };
        level.set_element(floor, Some(Element::new(ElementKind::Start, Facing::East)));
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

    /// Element attached to a face.
    #[must_use]
    pub fn element(&self, face: Face) -> Option<Element> {
        self.elements.get(&face).copied()
    }

    /// Changes what is attached to a face, without checking if it fits.
    /// [`Level::place`] does check.
    pub fn set_element(&mut self, face: Face, element: Option<Element>) {
        match element {
            Some(element) => self.elements.insert(face, element),
            None => self.elements.remove(&face),
        };
    }

    /// Iterates over the elements in a stable order.
    pub fn elements(&self) -> impl Iterator<Item = (Face, Element)> + '_ {
        self.elements
            .iter()
            .map(|(face, element)| (*face, *element))
    }

    /// Takes elements to other faces, all at the same time, along with their
    /// connections. Faces without an element are ignored.
    pub fn relocate(&mut self, moves: &[(Face, Face)]) {
        // All are lifted first, because a new place may be the old one of
        // another element.
        let moves: BTreeMap<Face, Face> = moves.iter().copied().collect();
        let mut lifted = Vec::new();
        for (from, to) in &moves {
            if let Some(element) = self.elements.remove(from) {
                lifted.push((*to, element));
            }
        }
        self.elements.extend(lifted);
        let place = |face: Face| moves.get(&face).copied().unwrap_or(face);
        self.connections = std::mem::take(&mut self.connections)
            .into_iter()
            .map(|Connection { from, to }| Connection {
                from: place(from),
                to: place(to),
            })
            .collect();
    }

    /// Tells whether a connection exists.
    #[must_use]
    pub fn has_connection(&self, connection: Connection) -> bool {
        self.connections.contains(&connection)
    }

    /// Adds or removes a connection, without checking if it makes sense.
    /// [`Level::toggle_connection`] does check.
    pub fn set_connection(&mut self, connection: Connection, connected: bool) {
        if connected {
            self.connections.insert(connection);
        } else {
            self.connections.remove(&connection);
        }
    }

    /// Iterates over the connections in a stable order.
    pub fn connections(&self) -> impl Iterator<Item = Connection> + '_ {
        self.connections.iter().copied()
    }

    /// Forgets the paint and the elements of faces that no longer exist, so
    /// carving a place again does not bring them back. Connections without one
    /// of their elements are forgotten as well.
    pub fn prune(&mut self) {
        let open = &self.open;
        let exists = |face: &Face| {
            open.contains(&face.cell) && !open.contains(&face.cell.neighbor(face.side))
        };
        self.surfaces.retain(|face, _| exists(face));
        self.elements.retain(|face, _| exists(face));
        let kind = |face: &Face| self.elements.get(face).map(|element| element.kind);
        self.connections.retain(|Connection { from, to }| {
            kind(from).is_some_and(ElementKind::is_activator)
                && kind(to).is_some_and(ElementKind::is_target)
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
