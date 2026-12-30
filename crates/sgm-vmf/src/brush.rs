//! Merges the solid blocks around the open space into boxes.

use std::collections::{BTreeMap, BTreeSet};

use sgm_level::{BLOCK_SIZE, Cell, Face, Level, Side, Surface};

/// Surface shown by each side of a block, in the order of [`Side::ALL`].
/// `None` means the side touches another solid block and is never seen.
type SideSurfaces = [Option<Surface>; 6];

/// An axis-aligned solid made of one or more blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brush {
    /// Block with the smallest coordinates.
    pub min: Cell,
    /// Block with the largest coordinates, included in the brush.
    pub max: Cell,
    /// Visible surface of each side, in the order of [`Side::ALL`].
    pub sides: SideSurfaces,
}

impl Brush {
    /// Corner with the smallest coordinates, in Source units.
    #[must_use]
    pub const fn min_units(&self) -> [i32; 3] {
        [
            self.min.x * BLOCK_SIZE,
            self.min.y * BLOCK_SIZE,
            self.min.z * BLOCK_SIZE,
        ]
    }

    /// Corner with the largest coordinates, in Source units.
    #[must_use]
    pub const fn max_units(&self) -> [i32; 3] {
        [
            (self.max.x + 1) * BLOCK_SIZE,
            (self.max.y + 1) * BLOCK_SIZE,
            (self.max.z + 1) * BLOCK_SIZE,
        ]
    }
}

/// Builds the brushes that enclose the open space of a level.
///
/// Every solid block that touches an open cell is included, even if only by an
/// edge or a corner. That makes the shell watertight by construction.
#[must_use]
pub fn build(level: &Level) -> Vec<Brush> {
    let mut pending = shell(level);
    let mut brushes = Vec::new();
    while let Some((&start, &sides)) = pending.first_key_value() {
        let mut brush = Brush {
            min: start,
            max: start,
            sides,
        };
        // Grow along each axis for as long as the whole next layer fits.
        for side in [Side::East, Side::North, Side::Up] {
            while let Some(grown) = grow(&brush, side, &pending) {
                brush = grown;
            }
        }
        for cell in cells(brush.min, brush.max) {
            pending.remove(&cell);
        }
        brushes.push(brush);
    }
    brushes
}

/// Finds the solid blocks around the open cells and what each side shows.
fn shell(level: &Level) -> BTreeMap<Cell, SideSurfaces> {
    let solids: BTreeSet<Cell> = level
        .open_cells()
        .flat_map(|c| {
            cells(
                Cell::new(c.x - 1, c.y - 1, c.z - 1),
                Cell::new(c.x + 1, c.y + 1, c.z + 1),
            )
        })
        .filter(|cell| !level.is_open(*cell))
        .collect();
    solids
        .into_iter()
        .map(|solid| {
            let sides = Side::ALL.map(|side| {
                // The face belongs to the open cell, seen from the other side.
                let face = Face {
                    cell: solid.neighbor(side),
                    side: side.opposite(),
                };
                level.has_face(face).then(|| level.surface(face))
            });
            (solid, sides)
        })
        .collect()
}

/// Extends the brush by one layer, or returns `None` if the layer does not fit.
fn grow(brush: &Brush, side: Side, pending: &BTreeMap<Cell, SideSurfaces>) -> Option<Brush> {
    let max = brush.max.neighbor(side);
    // The new layer has the shape of the brush, flattened along `side`.
    let min = match side {
        Side::East | Side::West => Cell::new(max.x, brush.min.y, brush.min.z),
        Side::North | Side::South => Cell::new(brush.min.x, max.y, brush.min.z),
        Side::Up | Side::Down => Cell::new(brush.min.x, brush.min.y, max.z),
    };
    let mut sides = brush.sides;
    for cell in cells(min, max) {
        sides = merge(sides, *pending.get(&cell)?)?;
    }
    Some(Brush {
        min: brush.min,
        max,
        sides,
    })
}

/// Combines two sets of sides, or returns `None` if they show different
/// surfaces. A hidden side accepts anything.
fn merge(a: SideSurfaces, b: SideSurfaces) -> Option<SideSurfaces> {
    let mut merged = a;
    for (slot, other) in merged.iter_mut().zip(b) {
        match (*slot, other) {
            (Some(x), Some(y)) if x != y => return None,
            (None, Some(_)) => *slot = other,
            _ => {}
        }
    }
    Some(merged)
}

/// Iterates over every cell of a box, corners included.
fn cells(min: Cell, max: Cell) -> impl Iterator<Item = Cell> {
    (min.x..=max.x).flat_map(move |x| {
        (min.y..=max.y).flat_map(move |y| (min.z..=max.z).map(move |z| Cell::new(x, y, z)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An L-shaped level with one metal face, enough to exercise merging.
    fn sample() -> Level {
        let mut level = Level::room("test", [3, 2, 2]);
        level.open_cell(Cell::new(0, 2, 0));
        level.set_surface(
            Face {
                cell: Cell::new(1, 0, 0),
                side: Side::South,
            },
            Surface::NoPortal,
        );
        level
    }

    #[test]
    fn brushes_fill_the_shell_exactly_once() {
        let level = sample();
        let mut covered = BTreeSet::new();
        for brush in build(&level) {
            for cell in cells(brush.min, brush.max) {
                assert!(!level.is_open(cell), "brush covers open cell {cell:?}");
                assert!(covered.insert(cell), "overlap at {cell:?}");
            }
        }
        assert!(covered.into_iter().eq(shell(&level).into_keys()));
    }

    #[test]
    fn merging_preserves_every_visible_surface() {
        let level = sample();
        for brush in build(&level) {
            for cell in cells(brush.min, brush.max) {
                for (side, shown) in Side::ALL.into_iter().zip(brush.sides) {
                    let face = Face {
                        cell: cell.neighbor(side),
                        side: side.opposite(),
                    };
                    if level.has_face(face) {
                        assert_eq!(shown, Some(level.surface(face)));
                    }
                }
            }
        }
    }

    #[test]
    fn plain_room_needs_only_six_brushes() {
        assert_eq!(build(&Level::room("test", [5, 4, 3])).len(), 6);
    }
}
