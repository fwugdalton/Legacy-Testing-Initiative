//! Coordinates of the block grid. Z points up, as in the Source engine.

use serde::{Deserialize, Serialize};

/// Edge length of one block, in Source units.
pub const BLOCK_SIZE: i32 = 128;

/// Largest absolute value a cell coordinate may have.
///
/// The engine accepts positions up to 16384 units from the origin. This limit
/// leaves room for the solid shell generated around the outermost open cell.
pub const MAX_COORDINATE: i32 = 120;

/// Size of the sections that large surfaces are cut into, in blocks.
///
/// The compiler splits surfaces into small faces, and one overlay can touch only
/// 64 of them. Solids and lines of lights both end where a section does, so no
/// line ever touches more than the faces of one section.
const SECTION: i32 = 8;

/// Tells whether a section starts at this block, on any axis.
///
/// Rooms start at zero and their walls right before it, so that is where the
/// first section starts. A usual room is not cut at all.
#[must_use]
pub const fn starts_section(block: i32) -> bool {
    block.rem_euclid(SECTION) == SECTION - 1
}

/// Position of one block in the grid.
///
/// Project files store it as text, such as `"4 0 -1"`, which keeps one cell per
/// line and makes differences easy to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Cell {
    /// Column, growing to the east.
    pub x: i32,
    /// Row, growing to the north.
    pub y: i32,
    /// Floor, growing upwards.
    pub z: i32,
}

impl Cell {
    /// Creates a cell from its three coordinates.
    #[must_use]
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// Returns the cell that touches this one on the given side.
    ///
    /// Saturates at the integer limits, so malformed files cannot overflow.
    #[must_use]
    pub const fn neighbor(self, side: Side) -> Self {
        let [dx, dy, dz] = side.normal();
        Self::new(
            self.x.saturating_add(dx),
            self.y.saturating_add(dy),
            self.z.saturating_add(dz),
        )
    }

    /// Tells whether the cell lies inside the area the engine can represent.
    #[must_use]
    pub fn in_bounds(self) -> bool {
        let range = -MAX_COORDINATE..=MAX_COORDINATE;
        range.contains(&self.x) && range.contains(&self.y) && range.contains(&self.z)
    }
}

/// The text is not three whole numbers separated by spaces.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid cell \"{0}\", expected three whole numbers")]
pub struct ParseCellError(String);

impl TryFrom<String> for Cell {
    type Error = ParseCellError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let numbers: Result<Vec<i32>, _> = text.split(' ').map(str::parse).collect();
        match numbers.as_deref() {
            Ok(&[x, y, z]) => Ok(Self { x, y, z }),
            _ => Err(ParseCellError(text)),
        }
    }
}

impl From<Cell> for String {
    fn from(Cell { x, y, z }: Cell) -> Self {
        format!("{x} {y} {z}")
    }
}

/// One of the six sides of a block, named after the direction it points to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// Towards positive X.
    East,
    /// Towards negative X.
    West,
    /// Towards positive Y.
    North,
    /// Towards negative Y.
    South,
    /// Towards positive Z.
    Up,
    /// Towards negative Z.
    Down,
}

impl Side {
    /// Every side, in a fixed order.
    pub const ALL: [Self; 6] = [
        Self::East,
        Self::West,
        Self::North,
        Self::South,
        Self::Up,
        Self::Down,
    ];

    /// Unit vector that points out of the block through this side.
    #[must_use]
    pub const fn normal(self) -> [i32; 3] {
        match self {
            Self::East => [1, 0, 0],
            Self::West => [-1, 0, 0],
            Self::North => [0, 1, 0],
            Self::South => [0, -1, 0],
            Self::Up => [0, 0, 1],
            Self::Down => [0, 0, -1],
        }
    }

    /// The side that points the other way.
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::East => Self::West,
            Self::West => Self::East,
            Self::North => Self::South,
            Self::South => Self::North,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }
}

/// Horizontal direction the player or an element looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Facing {
    /// Towards positive X.
    #[default]
    East,
    /// Towards positive Y.
    North,
    /// Towards negative X.
    West,
    /// Towards negative Y.
    South,
}

impl Facing {
    /// Yaw angle used by the engine, in degrees counted from the X axis.
    #[must_use]
    pub const fn yaw(self) -> i32 {
        match self {
            Self::East => 0,
            Self::North => 90,
            Self::West => 180,
            Self::South => 270,
        }
    }

    /// The side of a block in this direction.
    #[must_use]
    pub const fn side(self) -> Side {
        match self {
            Self::East => Side::East,
            Self::North => Side::North,
            Self::West => Side::West,
            Self::South => Side::South,
        }
    }

    /// The direction after a quarter turn to the left.
    #[must_use]
    pub const fn turned_left(self) -> Self {
        match self {
            Self::East => Self::North,
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbor_and_opposite_cancel_out() {
        let cell = Cell::new(3, -2, 7);
        for side in Side::ALL {
            assert_eq!(cell.neighbor(side).neighbor(side.opposite()), cell);
        }
    }

    #[test]
    fn cells_are_stored_as_text() {
        let cell = Cell::new(4, 0, -1);
        assert_eq!(String::from(cell), "4 0 -1");
        assert_eq!(Cell::try_from("4 0 -1".to_owned()), Ok(cell));
        for wrong in ["", "1 2", "1 2 3 4", "1.5 0 0", "a b c"] {
            assert!(Cell::try_from(wrong.to_owned()).is_err(), "{wrong}");
        }
    }

    #[test]
    fn bounds_leave_room_for_the_shell() {
        assert!(Cell::new(MAX_COORDINATE, 0, -MAX_COORDINATE).in_bounds());
        assert!(!Cell::new(MAX_COORDINATE + 1, 0, 0).in_bounds());
        // The far side of the shell block must stay inside the engine limit.
        const { assert!((MAX_COORDINATE + 2) * BLOCK_SIZE < 16384) };
    }
}
