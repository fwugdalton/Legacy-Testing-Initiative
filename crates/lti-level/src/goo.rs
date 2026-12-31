//! Toxic goo: what it fills from the block where it was put, as in the editor of Portal 2.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::element::ElementKind;
use crate::grid::{Cell, Side};
use crate::level::{Face, Level};

/// Distance from the surface of the goo to the top of its block, in Source units.
pub const GOO_DEPTH: i32 = 24;

impl Level {
    /// Every block with toxic goo, and whether its surface is there. The others are full.
    ///
    /// It goes from its own block to everything it can reach without going up.
    #[must_use]
    pub fn goo(&self) -> BTreeMap<Cell, bool> {
        let sources = self.elements().filter(|(_, e)| e.kind == ElementKind::Goo);
        let mut sources: Vec<Cell> = sources.map(|(face, _)| face.cell).collect();
        // The highest ones fill everything the others below them would.
        sources.sort_by_key(|cell| -cell.z);
        let mut goo = BTreeMap::new();
        for source in sources {
            if !self.is_open(source) || goo.contains_key(&source) {
                continue;
            }
            let mut queue = VecDeque::from([source]);
            goo.insert(source, true);
            while let Some(cell) = queue.pop_front() {
                for next in Side::ALL.map(|side| cell.neighbor(side)) {
                    if next.z <= source.z && self.is_open(next) && !goo.contains_key(&next) {
                        goo.insert(next, next.z == source.z);
                        queue.push_back(next);
                    }
                }
            }
        }
        goo
    }

    /// Elements that toxic goo covers, except for the ones that can be in it.
    #[must_use]
    pub fn submerged(&self) -> BTreeSet<Face> {
        let goo = self.goo();
        let elements = self.elements().filter(|(face, element)| {
            let kind = element.kind;
            goo.contains_key(&face.cell) && kind != ElementKind::Goo && !kind.is_thin()
        });
        elements.map(|(face, _)| face).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::Element;
    use crate::grid::Facing;
    use crate::validate::Problem;

    /// Puts goo on a face.
    fn pour(level: &mut Level, cell: Cell, side: Side) {
        let goo = Element::new(ElementKind::Goo, Facing::East);
        assert!(level.place(Face { cell, side }, goo));
    }

    #[test]
    fn goo_fills_its_pit_and_everything_below() {
        // Two pits side by side under a room, and the first one has a deeper part.
        let mut level = Level::room("test", [5, 1, 2]);
        for (x, z) in [(1, -1), (2, -1), (2, -2), (4, -1)] {
            level.open_cell(Cell::new(x, 0, z));
        }
        pour(&mut level, Cell::new(1, 0, -1), Side::Down);
        let goo = |level: &Level| level.goo().into_iter().collect::<Vec<_>>();
        let pit = [
            (Cell::new(1, 0, -1), true),
            (Cell::new(2, 0, -2), false),
            (Cell::new(2, 0, -1), true),
        ];
        assert_eq!(goo(&level), pit);
        assert!(level.submerged().is_empty());

        // From a wall of the room, it covers the floor too, with a single surface.
        pour(&mut level, Cell::new(4, 0, 0), Side::East);
        let goo = level.goo();
        assert_eq!(goo.len(), 5 + 4);
        assert!(goo.iter().all(|(cell, surface)| (cell.z == 0) == *surface));
        let start = Face {
            cell: Cell::new(0, 0, 0),
            side: Side::Down,
        };
        assert_eq!(level.submerged(), [start].into());
        let problem = Problem::Submerged(start, ElementKind::Start);
        assert!(problem.is_blocking() && level.validate().contains(&problem));
        assert_eq!(level.affected(&[problem]), [start].into());
    }
}
