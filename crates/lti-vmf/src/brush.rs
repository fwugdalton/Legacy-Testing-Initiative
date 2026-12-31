//! Merges the solid blocks around the open space into boxes, and digs into
//! them the holes that elements need.

use std::collections::{BTreeMap, BTreeSet};

use lti_level::{BLOCK_SIZE, Cell, ElementKind, Face, Level, Side, Surface, starts_section};

use crate::material::{self, Covers};

/// Material shown by each side of a piece of a block, in the order of [`Side::ALL`].
/// `None` means the side touches something solid and is never seen.
type SideMaterials = [Option<&'static str>; 6];

/// Edge of the pieces blocks are made of, in Source units. The squares of a metal wall
/// may change from one piece to the next.
const PIECE: i32 = BLOCK_SIZE / 2;

/// An axis-aligned solid, in Source units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brush {
    /// Corner with the smallest coordinates.
    pub min: [i32; 3],
    /// Corner with the largest coordinates.
    pub max: [i32; 3],
    /// Material of each side, in the order of [`Side::ALL`].
    pub sides: [&'static str; 6],
}

impl Brush {
    /// Creates a solid with the same material on every side.
    #[must_use]
    pub const fn plain(min: [i32; 3], max: [i32; 3], material: &'static str) -> Self {
        Self {
            min,
            max,
            sides: [material; 6],
        }
    }

    /// Returns what is left of the solid after digging a hole, which is given by
    /// its two corners and by what covers its sides.
    fn dig(self, [min, max]: [[i32; 3]; 2], covers: Covers) -> Vec<Self> {
        if (0..3).any(|axis| max[axis] <= self.min[axis] || min[axis] >= self.max[axis]) {
            return vec![self];
        }
        let mut pieces = Vec::new();
        // Each step cuts off what sticks out of the hole on one side. Both sides
        // of the cut are covered, because a later hole may remove one of them.
        let mut rest = self;
        for axis in 0..3 {
            let (positive, negative) = (axis * 2, axis * 2 + 1);
            if rest.min[axis] < min[axis] {
                let mut piece = rest.clone();
                piece.max[axis] = min[axis];
                piece.sides[positive] = covers[positive];
                pieces.push(piece);
                rest.min[axis] = min[axis];
                rest.sides[negative] = covers[negative];
            }
            if rest.max[axis] > max[axis] {
                let mut piece = rest.clone();
                piece.min[axis] = max[axis];
                piece.sides[negative] = covers[negative];
                pieces.push(piece);
                rest.max[axis] = max[axis];
                rest.sides[positive] = covers[positive];
            }
        }
        pieces
    }
}

/// Solid pieces that form a box and can become one brush. Their coordinates count
/// halves of a block.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pieces {
    /// Piece with the smallest coordinates.
    min: Cell,
    /// Piece with the largest coordinates, included in the box.
    max: Cell,
    /// What each side shows, in the order of [`Side::ALL`].
    sides: SideMaterials,
}

impl From<Pieces> for Brush {
    fn from(Pieces { min, max, sides }: Pieces) -> Self {
        Self {
            min: [min.x, min.y, min.z].map(|piece| piece * PIECE),
            max: [max.x, max.y, max.z].map(|piece| (piece + 1) * PIECE),
            sides: sides.map(|shown| shown.unwrap_or(material::NODRAW)),
        }
    }
}

/// Builds the brushes that enclose the open space of a level.
///
/// `holes` are boxes to dig, given by their two corners in Source units and by what
/// covers their sides. They must stay inside the blocks reserved by the elements.
#[must_use]
pub fn build(level: &Level, holes: &[([[i32; 3]; 2], Covers)]) -> Vec<Brush> {
    let shell = shell(level, holes);
    let mut brushes: Vec<Brush> = merged(shell).into_iter().map(Brush::from).collect();
    for (hole, covers) in holes {
        let [min, max] = hole;
        // What was hidden may become a side of the hole.
        for brush in &mut brushes {
            if (0..3).all(|axis| brush.min[axis] <= max[axis] && brush.max[axis] >= min[axis]) {
                for (material, cover) in brush.sides.iter_mut().zip(covers) {
                    if *material == material::NODRAW {
                        *material = cover;
                    }
                }
            }
        }
        brushes = brushes
            .into_iter()
            .flat_map(|brush| brush.dig(*hole, *covers))
            .collect();
    }
    brushes
}

/// Groups the solid blocks around the open space into boxes.
///
/// Every solid block that touches an open cell is included, even if only by an
/// edge or a corner. That makes the shell watertight by construction.
fn merged(mut pending: BTreeMap<Cell, SideMaterials>) -> Vec<Pieces> {
    let mut boxes = Vec::new();
    while let Some((&start, &sides)) = pending.first_key_value() {
        let mut blocks = Pieces {
            min: start,
            max: start,
            sides,
        };
        // Grow along each axis for as long as the whole next layer fits.
        for side in [Side::East, Side::North, Side::Up] {
            while let Some(grown) = grow(&blocks, side, &pending) {
                blocks = grown;
            }
        }
        for cell in cells(blocks.min, blocks.max) {
            pending.remove(&cell);
        }
        boxes.push(blocks);
    }
    boxes
}

/// Finds the solid blocks around the open cells, the ones the elements need, and
/// what each side shows, which includes the ones a hole ends at. They are cut into pieces.
fn shell(level: &Level, holes: &[([[i32; 3]; 2], Covers)]) -> BTreeMap<Cell, SideMaterials> {
    let solids: BTreeSet<Cell> = level
        .open_cells()
        .flat_map(|c| {
            cells(
                Cell::new(c.x - 1, c.y - 1, c.z - 1),
                Cell::new(c.x + 1, c.y + 1, c.z + 1),
            )
        })
        .chain(level.elements().flat_map(|(face, element)| {
            let (taken, support) = element.footprint(face);
            taken.into_iter().chain(support)
        }))
        .filter(|cell| !level.is_open(*cell))
        .collect();
    let goo = level.goo();
    solids
        .into_iter()
        .flat_map(|solid| {
            let first = Cell::new(solid.x * 2, solid.y * 2, solid.z * 2);
            let last = Cell::new(first.x + 1, first.y + 1, first.z + 1);
            cells(first, last).map(move |piece| (solid, piece))
        })
        .map(|(solid, piece)| {
            let sides = Side::ALL.map(|side| {
                // The face belongs to the open cell, seen from the other side.
                let face = Face {
                    cell: solid.neighbor(side),
                    side: side.opposite(),
                };
                let is_shown = block(piece.neighbor(side)) != solid && level.has_face(face);
                if !is_shown {
                    let mut holes = holes.iter();
                    let hole = holes.find(|(hole, _)| is_at_edge(piece, side, hole));
                    return hole.map(|(_, covers)| covers[side as usize]);
                }
                let kind = level.element(face).map(|element| element.kind);
                if kind.is_some_and(ElementKind::is_light) {
                    return Some(material::light_covers(level.surface(face))[side as usize]);
                }
                let squares = level.squares(face, piece);
                // Portals do not open in toxic goo.
                let surface = if goo.contains_key(&face.cell) {
                    Surface::NoPortal
                } else {
                    level.surface(face)
                };
                Some(material::for_block(surface, side, squares))
            });
            (piece, sides)
        })
        .collect()
}

/// Tells whether a hole ends right where a piece begins, on one of its sides.
fn is_at_edge(piece: Cell, side: Side, [min, max]: &[[i32; 3]; 2]) -> bool {
    let start = [piece.x, piece.y, piece.z].map(|piece| piece * PIECE);
    (0..3).all(|axis| match side.normal()[axis] {
        0 => start[axis] < max[axis] && start[axis] + PIECE > min[axis],
        1 => start[axis] + PIECE == min[axis],
        _ => start[axis] == max[axis],
    })
}

/// Block a piece belongs to.
const fn block(piece: Cell) -> Cell {
    let [x, y, z] = [piece.x, piece.y, piece.z];
    Cell::new(x.div_euclid(2), y.div_euclid(2), z.div_euclid(2))
}

/// Extends the box by one layer, or returns `None` if the layer does not fit.
fn grow(blocks: &Pieces, side: Side, pending: &BTreeMap<Cell, SideMaterials>) -> Option<Pieces> {
    let max = blocks.max.neighbor(side);
    let ahead = match side {
        Side::East | Side::West => max.x,
        Side::North | Side::South => max.y,
        Side::Up | Side::Down => max.z,
    };
    if ahead.rem_euclid(2) == 0 && starts_section(ahead / 2) {
        return None;
    }
    // The new layer has the shape of the box, flattened along `side`.
    let min = match side {
        Side::East | Side::West => Cell::new(max.x, blocks.min.y, blocks.min.z),
        Side::North | Side::South => Cell::new(blocks.min.x, max.y, blocks.min.z),
        Side::Up | Side::Down => Cell::new(blocks.min.x, blocks.min.y, max.z),
    };
    let mut sides = blocks.sides;
    for cell in cells(min, max) {
        sides = merge(sides, *pending.get(&cell)?)?;
    }
    Some(Pieces {
        min: blocks.min,
        max,
        sides,
    })
}

/// Combines two sets of sides, or returns `None` if they show different
/// materials. A hidden side accepts anything.
fn merge(a: SideMaterials, b: SideMaterials) -> Option<SideMaterials> {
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
    use lti_level::Surface;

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
        for brush in merged(shell(&level, &[])) {
            for cell in cells(brush.min, brush.max) {
                assert!(!level.is_open(block(cell)), "brush covers open {cell:?}");
                assert!(covered.insert(cell), "overlap at {cell:?}");
            }
        }
        assert!(covered.into_iter().eq(shell(&level, &[]).into_keys()));
    }

    #[test]
    fn merging_preserves_every_visible_surface() {
        let mut level = sample();
        let faces: Vec<Face> = level.faces().collect();
        for face in faces.into_iter().filter(|face| face.side == Side::East) {
            level.set_surface(face, Surface::NoPortal);
        }
        for brush in merged(shell(&level, &[])) {
            for piece in cells(brush.min, brush.max) {
                for (side, shown) in Side::ALL.into_iter().zip(brush.sides) {
                    let face = Face {
                        cell: block(piece.neighbor(side)),
                        side: side.opposite(),
                    };
                    if level.has_face(face) {
                        let squares = level.squares(face, piece);
                        let material = material::for_block(level.surface(face), side, squares);
                        assert_eq!(shown, Some(material));
                    }
                }
            }
        }
    }

    #[test]
    fn plain_room_needs_only_six_brushes() {
        assert_eq!(build(&Level::room("test", [5, 4, 3]), &[]).len(), 6);
    }

    #[test]
    fn holes_have_no_invisible_sides() {
        // Two holes that share a side, like a passage and its elevator shaft,
        // and that also end where the blocks do.
        let level = Level::room("test", [3, 3, 2]);
        let holes = [
            [[-64, 128, 0], [0, 256, 128]],
            [[-100, 100, 0], [-64, 280, 128]],
        ]
        .map(|hole| (hole, material::covers(Surface::NoPortal)));
        for brush in build(&level, &holes) {
            for (material, side) in brush.sides.iter().zip(Side::ALL) {
                // A thin layer outside this side of the brush.
                let (mut min, mut max) = (brush.min, brush.max);
                let axis = (0..3).find(|axis| side.normal()[*axis] != 0).unwrap();
                if side.normal()[axis] > 0 {
                    (min[axis], max[axis]) = (max[axis], max[axis] + 1);
                } else {
                    (min[axis], max[axis]) = (min[axis] - 1, min[axis]);
                }
                let exposed = holes.iter().any(|(hole, _)| {
                    (0..3).all(|axis| min[axis] < hole[1][axis] && max[axis] > hole[0][axis])
                });
                assert!(
                    !exposed || *material != material::NODRAW,
                    "{brush:?} {side:?}"
                );
            }
        }
    }

    #[test]
    fn walls_over_a_hole_do_not_go_down_into_it() {
        // A pit in the corner of a room of concrete, as wide as a block.
        let level = Level::room("test", [3, 3, 2]);
        let covers = material::covers(Surface::NoPortal);
        let brushes = build(&level, &[([[256, 256, -112], [384, 384, 0]], covers)]);
        let mut walls = 0;
        for brush in brushes {
            for (axis, side) in [(0, Side::West), (1, Side::South)] {
                let other = 1 - axis;
                let borders = brush.min[axis] == 384 && brush.min[other] < 384;
                if borders && brush.max[other] > 256 && brush.min[2] < 0 && brush.max[2] > -112 {
                    assert_eq!(brush.sides[side as usize], covers[side as usize]);
                    walls += 1;
                }
            }
        }
        assert!(walls >= 2);
    }

    #[test]
    fn digging_leaves_everything_but_the_hole() {
        let volume = |brush: &Brush| -> i32 {
            (0..3)
                .map(|axis| brush.max[axis] - brush.min[axis])
                .product()
        };
        let brush = Brush::plain([0; 3], [10; 3], "WALL");
        // Through one side, so there are five pieces around it.
        let pieces = brush
            .clone()
            .dig([[-5, 2, 2], [6, 8, 8]], material::covers(Surface::NoPortal));
        assert_eq!(pieces.len(), 5);
        assert_eq!(pieces.iter().map(volume).sum::<i32>(), 1000 - 6 * 6 * 6);
        // The end of the hole is covered, and the rest of the wall is not.
        assert_eq!(pieces[0].min, [6, 0, 0]);
        assert_eq!(pieces[0].sides[0], "WALL");
        assert_ne!(pieces[0].sides[1], "WALL");
        assert_eq!(
            brush.clone().dig(
                [[10, 0, 0], [20, 10, 10]],
                material::covers(Surface::NoPortal)
            ),
            [brush]
        );
    }
}
