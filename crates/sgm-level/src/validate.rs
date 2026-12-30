//! Checks that a level can be compiled and played.
//!
//! Problems are plain data. The front end turns them into translated text.

use std::collections::{BTreeSet, VecDeque};

use crate::grid::{Cell, Side};
use crate::level::Level;

/// Something that prevents the level from being compiled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// No cell was opened.
    Empty,
    /// A cell lies outside the area the engine supports.
    OutOfBounds(Cell),
    /// The player start was not placed.
    MissingPlayerStart,
    /// The player start is inside a solid block.
    PlayerStartInSolid(Cell),
    /// There is no floor under the player start.
    PlayerStartWithoutFloor(Cell),
    /// The cell belongs to a space the player start does not connect to.
    /// Only one cell is reported for each separate space.
    Unreachable(Cell),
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

        let Some(start) = self.player_start.map(|start| start.cell) else {
            problems.push(Problem::MissingPlayerStart);
            return problems;
        };
        if !self.is_open(start) {
            problems.push(Problem::PlayerStartInSolid(start));
            return problems;
        }
        if self.is_open(start.neighbor(Side::Down)) {
            problems.push(Problem::PlayerStartWithoutFloor(start));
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
    use crate::grid::{Facing, MAX_COORDINATE};
    use crate::level::PlayerStart;

    #[test]
    fn plain_room_is_valid() {
        assert_eq!(Level::room("test", [4, 4, 2]).validate(), []);
    }

    #[test]
    fn empty_level_is_reported_once() {
        assert_eq!(Level::new("test").validate(), [Problem::Empty]);
    }

    #[test]
    fn player_start_must_exist_and_stand_on_a_floor() {
        let mut level = Level::room("test", [2, 2, 2]);
        level.player_start = None;
        assert_eq!(level.validate(), [Problem::MissingPlayerStart]);

        for (z, expected) in [
            (1, Problem::PlayerStartWithoutFloor(Cell::new(0, 0, 1))),
            (5, Problem::PlayerStartInSolid(Cell::new(0, 0, 5))),
        ] {
            level.player_start = Some(PlayerStart {
                cell: Cell::new(0, 0, z),
                facing: Facing::East,
            });
            assert_eq!(level.validate(), [expected]);
        }
    }

    #[test]
    fn each_isolated_space_is_reported_once() {
        let mut level = Level::room("test", [2, 2, 1]);
        level.open_cell(Cell::new(10, 0, 0));
        level.open_cell(Cell::new(11, 0, 0));
        assert_eq!(
            level.validate(),
            [Problem::Unreachable(Cell::new(10, 0, 0))]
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
