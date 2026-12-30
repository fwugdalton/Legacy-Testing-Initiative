//! Checks that a level can be compiled and played.
//!
//! Problems are plain data. The front end turns them into translated text.

use std::collections::{BTreeSet, VecDeque};

use crate::element::ElementKind;
use crate::grid::{Cell, Side};
use crate::level::{Face, Level};

/// Largest number of overlays in a map. Each piece of a line of lights is one.
const MAX_LIGHTS: usize = 512;

/// Something wrong with the level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// No cell was opened.
    Empty,
    /// A cell lies outside the area the engine supports.
    OutOfBounds(Cell),
    /// There is no place for the player to appear.
    MissingStart,
    /// There is no exit. The level can still be tested.
    MissingExit,
    /// The button does nothing.
    Unconnected(Face, ElementKind),
    /// There are more catchers than launchers. Each launcher only fills one.
    TooFewLaunchers,
    /// The connections need more lights than the engine supports.
    TooManyLights,
    /// The element does not fit where it is.
    Misplaced(Face, ElementKind),
    /// The cell belongs to a space the player start does not connect to.
    /// Only one cell is reported for each separate space.
    Unreachable(Cell),
}

impl Problem {
    /// Tells whether the level cannot be compiled because of this.
    #[must_use]
    pub const fn is_blocking(self) -> bool {
        !matches!(
            self,
            Self::MissingExit | Self::Unconnected(..) | Self::TooFewLaunchers
        )
    }
}

impl Level {
    /// Returns every problem found, or an empty list for a valid level.
    #[must_use]
    pub fn validate(&self) -> Vec<Problem> {
        if self.open_cells().len() == 0 {
            return vec![Problem::Empty];
        }
        let mut problems: Vec<_> = self
            .open_cells()
            .filter(|cell| !cell.in_bounds())
            .map(Problem::OutOfBounds)
            .collect();

        problems.extend(
            self.misplaced()
                .into_iter()
                .map(|(face, kind)| Problem::Misplaced(face, kind)),
        );
        let idle = self.elements().filter(|(face, element)| {
            element.kind.is_activator() && self.connected(*face).next().is_none()
        });
        problems.extend(idle.map(|(face, element)| Problem::Unconnected(face, element.kind)));
        let count = |kind| self.elements().filter(|(_, e)| e.kind == kind).count();
        let catchers = count(ElementKind::BallCatcher);
        if catchers > count(ElementKind::BallLauncher) {
            problems.push(Problem::TooFewLaunchers);
        }
        let lights = self.lights();
        let lights = lights.values().map(|line| line.lights.len());
        // Every catcher shines on the wall across from it.
        if lights.sum::<usize>() + catchers > MAX_LIGHTS {
            problems.push(Problem::TooManyLights);
        }
        let has_exit = self.elements().any(|(_, e)| e.kind == ElementKind::Exit);
        if !has_exit {
            problems.push(Problem::MissingExit);
        }

        let start = self.elements().find(|(_, e)| e.kind.is_start());
        let Some(start) = start.map(|(face, _)| face.cell) else {
            problems.push(Problem::MissingStart);
            return problems;
        };
        if !self.is_open(start) {
            return problems;
        }

        // Spaces without any entity count as "outside" for vbsp and vanish from
        // the map, so they must be reported instead of silently dropped.
        let mut visited = BTreeSet::new();
        self.flood(start, &mut visited);
        for cell in self.open_cells() {
            if !visited.contains(&cell) {
                problems.push(Problem::Unreachable(cell));
                self.flood(cell, &mut visited);
            }
        }
        problems
    }

    /// Adds to `visited` every open cell connected to `from`.
    fn flood(&self, from: Cell, visited: &mut BTreeSet<Cell>) {
        let mut queue = VecDeque::from([from]);
        visited.insert(from);
        while let Some(cell) = queue.pop_front() {
            for next in Side::ALL.map(|side| cell.neighbor(side)) {
                if self.is_open(next) && visited.insert(next) {
                    queue.push_back(next);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::Element;
    use crate::grid::{Facing, MAX_COORDINATE};

    #[test]
    fn plain_room_is_valid() {
        let mut level = Level::room("test", [4, 4, 2]);
        assert_eq!(level.validate(), [Problem::MissingExit]);
        assert!(!Problem::MissingExit.is_blocking());
        let exit = Element::new(ElementKind::Exit, Facing::East);
        let wall = Face {
            cell: Cell::new(3, 1, 0),
            side: Side::East,
        };
        assert!(level.place(wall, exit));
        assert_eq!(level.validate(), []);

        // Digging into the elevator shaft.
        level.open_cell(Cell::new(6, 0, 1));
        assert!(
            level
                .validate()
                .contains(&Problem::Misplaced(wall, ElementKind::Exit))
        );
    }

    #[test]
    fn every_catcher_needs_a_launcher() {
        let mut level = Level::room("test", [4, 4, 2]);
        for (y, kind) in [
            (0, ElementKind::BallCatcher),
            (2, ElementKind::BallLauncher),
        ] {
            let wall = Face {
                cell: Cell::new(3, y, 0),
                side: Side::East,
            };
            assert!(level.place(wall, Element::new(kind, Facing::East)));
            let missing = level.validate().contains(&Problem::TooFewLaunchers);
            assert_eq!(missing, kind == ElementKind::BallCatcher);
        }
        assert!(!Problem::TooFewLaunchers.is_blocking());
    }

    #[test]
    fn empty_level_is_reported_once() {
        assert_eq!(Level::new("test").validate(), [Problem::Empty]);
    }

    #[test]
    fn the_start_must_exist_and_stand_on_a_floor() {
        let mut level = Level::room("test", [2, 2, 2]);
        let (floor, start) = level.elements().next().unwrap();
        level.set_element(floor, None);
        assert_eq!(
            level.validate(),
            [Problem::MissingExit, Problem::MissingStart]
        );
        for z in [1, 5] {
            let face = Face {
                cell: Cell::new(0, 0, z),
                side: Side::Down,
            };
            let mut level = level.clone();
            level.set_element(face, Some(start));
            let expected = Problem::Misplaced(face, ElementKind::Start);
            assert_eq!(level.validate(), [expected, Problem::MissingExit]);
        }
    }

    #[test]
    fn each_isolated_space_is_reported_once() {
        let mut level = Level::room("test", [2, 2, 1]);
        level.open_cell(Cell::new(10, 0, 0));
        level.open_cell(Cell::new(11, 0, 0));
        assert_eq!(
            level.validate(),
            [
                Problem::MissingExit,
                Problem::Unreachable(Cell::new(10, 0, 0))
            ]
        );
    }

    #[test]
    fn cells_beyond_the_engine_limit_are_reported() {
        let mut level = Level::room("test", [1, 1, 1]);
        let far = Cell::new(MAX_COORDINATE + 1, 0, 0);
        level.open_cell(far);
        assert!(level.validate().contains(&Problem::OutOfBounds(far)));
    }
}
