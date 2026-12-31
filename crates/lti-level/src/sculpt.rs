//! Shaping the room: pushing and pulling faces, and selecting whole walls.

use std::collections::{BTreeSet, VecDeque};

use crate::grid::{Cell, Side};
use crate::level::{Face, Level, Surface};

impl Level {
    /// Moves faces along the direction they point to, one block at a time.
    ///
    /// Positive `steps` push the faces away from the open space, which enlarges
    /// the room. Negative ones pull them into it, which fills it. Every face
    /// created on the way gets the surface of the face that moved.
    ///
    /// The movement stops early at the engine limit or before the last open
    /// cell disappears. Returns the faces at their new places and the number of
    /// steps taken. Faces that met open space no longer exist and are left out.
    pub fn move_faces(&mut self, faces: &BTreeSet<Face>, steps: i32) -> (BTreeSet<Face>, i32) {
        let mut current: BTreeSet<Face> = faces
            .iter()
            .copied()
            .filter(|face| self.has_face(*face))
            .collect();
        let mut taken = 0;
        while taken != steps && !current.is_empty() {
            let next = if steps > 0 {
                self.push_once(&current)
            } else {
                self.pull_once(&current)
            };
            let Some(next) = next else { break };
            self.prune();
            current = next;
            taken += steps.signum();
        }
        (current, taken)
    }

    /// Opens the block behind each face. Returns `None` if a block is off limits.
    fn push_once(&mut self, faces: &BTreeSet<Face>) -> Option<BTreeSet<Face>> {
        let carved: Vec<(Face, Surface)> = faces
            .iter()
            .map(|face| {
                let moved = Face {
                    cell: face.cell.neighbor(face.side),
                    side: face.side,
                };
                (moved, self.surface(*face))
            })
            .collect();
        if carved.iter().any(|(face, _)| !face.cell.in_bounds()) {
            return None;
        }
        // Every block is opened before any face is painted, because blocks next
        // to each other have no face in between.
        for (face, _) in &carved {
            self.open_cell(face.cell);
        }
        for (Face { cell, .. }, surface) in &carved {
            for side in Side::ALL {
                let face = Face { cell: *cell, side };
                if self.has_face(face) {
                    self.set_surface(face, *surface);
                }
            }
        }
        self.relocate_all(faces, |face| Face {
            cell: face.cell.neighbor(face.side),
            side: face.side,
        });
        Some(self.existing(carved.into_iter().map(|(face, _)| face)))
    }

    /// Fills the open cell in front of each face. Returns `None` if nothing
    /// would remain open.
    fn pull_once(&mut self, faces: &BTreeSet<Face>) -> Option<BTreeSet<Face>> {
        let filled: Vec<(Face, Surface)> = faces
            .iter()
            .map(|face| (*face, self.surface(*face)))
            .collect();
        let cells: BTreeSet<Cell> = faces.iter().map(|face| face.cell).collect();
        if cells.len() == self.open_cells().len() {
            return None;
        }
        for cell in &cells {
            self.close_cell(*cell);
        }
        for (Face { cell, .. }, surface) in &filled {
            for side in Side::ALL {
                let face = Face {
                    cell: cell.neighbor(side),
                    side: side.opposite(),
                };
                if self.has_face(face) {
                    self.set_surface(face, *surface);
                }
            }
        }
        let moved = filled.iter().map(|(face, _)| Face {
            cell: face.cell.neighbor(face.side.opposite()),
            side: face.side,
        });
        self.relocate_all(faces, |face| Face {
            cell: face.cell.neighbor(face.side.opposite()),
            side: face.side,
        });
        // The elements on the other faces of a filled cell go ahead of it.
        for pulled in faces {
            for side in Side::ALL {
                let from = Face {
                    cell: pulled.cell,
                    side,
                };
                let to = Face {
                    cell: pulled.cell.neighbor(pulled.side.opposite()),
                    side,
                };
                if self.has_face(to) && self.element(to).is_none() {
                    self.relocate(&[(from, to)]);
                }
            }
        }
        Some(self.existing(moved))
    }

    /// Takes the elements of moved faces to their new places.
    fn relocate_all(&mut self, faces: &BTreeSet<Face>, moved: impl Fn(&Face) -> Face) {
        let moves: Vec<_> = faces.iter().map(|face| (*face, moved(face))).collect();
        self.relocate(&moves);
    }

    /// Keeps only the faces that exist in the level.
    fn existing(&self, faces: impl Iterator<Item = Face>) -> BTreeSet<Face> {
        faces.filter(|face| self.has_face(*face)).collect()
    }

    /// Every face connected to `from` on the same plane: the whole wall.
    #[must_use]
    pub fn wall(&self, from: Face) -> BTreeSet<Face> {
        let mut wall = BTreeSet::new();
        if !self.has_face(from) {
            return wall;
        }
        let mut queue = VecDeque::from([from]);
        wall.insert(from);
        while let Some(face) = queue.pop_front() {
            for side in Side::ALL {
                // Moving along the direction of the face would leave the plane.
                if side == from.side || side == from.side.opposite() {
                    continue;
                }
                let next = Face {
                    cell: face.cell.neighbor(side),
                    side: from.side,
                };
                if self.has_face(next) && wall.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        wall
    }

    /// Faces inside the rectangle that has `a` and `b` as opposite corners.
    ///
    /// `b` is brought to the plane of `a` first.
    #[must_use]
    pub fn rectangle(&self, a: Face, b: Cell) -> BTreeSet<Face> {
        let range = |axis: usize, from: i32, to: i32| {
            // The axis the face points along does not vary.
            let to = if a.side.normal()[axis] == 0 { to } else { from };
            from.min(to)..=from.max(to)
        };
        let mut faces = BTreeSet::new();
        for x in range(0, a.cell.x, b.x) {
            for y in range(1, a.cell.y, b.y) {
                for z in range(2, a.cell.z, b.z) {
                    let face = Face {
                        cell: Cell::new(x, y, z),
                        side: a.side,
                    };
                    if self.has_face(face) {
                        faces.insert(face);
                    }
                }
            }
        }
        faces
    }
}

impl Level {
    /// Faces of the open cells inside the box that has `a` and `b` as opposite corners.
    #[must_use]
    pub fn volume(&self, a: Cell, b: Cell) -> BTreeSet<Face> {
        cells(a, b)
            .flat_map(|cell| Side::ALL.map(|side| Face { cell, side }))
            .filter(|face| self.has_face(*face))
            .collect()
    }

    /// Fills every cell of a box, unless nothing would remain open.
    pub fn fill(&mut self, a: Cell, b: Cell) {
        let filled = cells(a, b).filter(|cell| self.is_open(*cell)).count();
        if filled == self.open_cells().len() {
            return;
        }
        cells(a, b).for_each(|cell| self.close_cell(cell));
        self.prune();
    }

    /// Opens every cell of a box.
    pub fn carve(&mut self, a: Cell, b: Cell) {
        cells(a, b).for_each(|cell| self.open_cell(cell));
        self.prune();
    }
}

/// Cells of the box that has `a` and `b` as opposite corners.
fn cells(a: Cell, b: Cell) -> impl Iterator<Item = Cell> {
    let range = |a: i32, b: i32| a.min(b)..=a.max(b);
    range(a.x, b.x).flat_map(move |x| {
        range(a.y, b.y).flat_map(move |y| range(a.z, b.z).map(move |z| Cell::new(x, y, z)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::MAX_COORDINATE;
    use crate::validate::Problem;

    /// Shorthand for a face.
    fn face(x: i32, y: i32, z: i32, side: Side) -> Face {
        Face {
            cell: Cell::new(x, y, z),
            side,
        }
    }

    #[test]
    fn pushing_a_wall_enlarges_the_room() {
        let mut level = Level::room("test", [2, 2, 1]);
        let wall = level.wall(face(1, 0, 0, Side::East));
        assert_eq!(wall.len(), 2);
        let (moved, steps) = level.move_faces(&wall, 3);
        assert_eq!(steps, 3);
        assert_eq!(level.open_cells().len(), 10);
        assert!(moved.contains(&face(4, 1, 0, Side::East)));
        assert_eq!(level.validate(), [Problem::MissingExit, Problem::Dark]);
    }

    #[test]
    fn volumes_are_filled_and_carved() {
        let original = Level::room("test", [4, 4, 3]);
        let mut level = original.clone();
        // Given by any two opposite corners.
        let [a, b] = [Cell::new(2, 0, 1), Cell::new(1, 1, 0)];
        // The floor and a wall, but not the open sides.
        assert_eq!(level.volume(a, b).len(), 4 + 4);
        level.fill(a, b);
        assert_eq!(level.open_cells().len(), 4 * 4 * 3 - 8);
        assert!(level.volume(a, b).is_empty());
        level.carve(a, b);
        assert_eq!(level, original);
        level.fill(Cell::new(0, 0, 0), Cell::new(9, 9, 9));
        assert_eq!(level, original);
    }

    #[test]
    fn pulling_undoes_pushing() {
        let original = Level::room("test", [3, 3, 2]);
        for side in Side::ALL {
            let mut level = original.clone();
            let first = level.faces().find(|face| face.side == side).unwrap();
            let wall = level.wall(first);
            let (moved, _) = level.move_faces(&wall, 2);
            let (back, _) = level.move_faces(&moved, -2);
            assert_eq!(back, wall, "{side:?}");
            assert_eq!(level, original, "{side:?}");
        }
    }

    #[test]
    fn new_faces_inherit_the_surface() {
        let mut level = Level::room("test", [2, 2, 2]);
        let metal = face(1, 0, 0, Side::East);
        level.set_surface(metal, Surface::NoPortal);
        level.move_faces(&BTreeSet::from([metal]), 1);
        // The end and the four sides of the niche.
        for side in [Side::East, Side::North, Side::South, Side::Up, Side::Down] {
            assert_eq!(level.surface(face(2, 0, 0, side)), Surface::NoPortal);
        }
        assert_eq!(level.painted_faces().count(), 5);
    }

    #[test]
    fn a_pulled_block_shows_its_surface_on_every_side() {
        let mut level = Level::room("test", [3, 3, 3]);
        let metal = face(1, 1, 0, Side::Down);
        level.set_surface(metal, Surface::NoPortal);
        let (moved, _) = level.move_faces(&BTreeSet::from([metal]), -1);
        assert_eq!(moved, BTreeSet::from([face(1, 1, 1, Side::Down)]));
        // The top and the four sides of the pillar.
        assert_eq!(level.painted_faces().count(), 5);
        assert_eq!(level.surface(face(0, 1, 0, Side::East)), Surface::NoPortal);
    }

    #[test]
    fn meeting_another_room_removes_the_face() {
        let mut level = Level::room("test", [2, 1, 1]);
        level.open_cell(Cell::new(3, 0, 0));
        let (moved, steps) = level.move_faces(&BTreeSet::from([face(1, 0, 0, Side::East)]), 5);
        assert!(moved.is_empty());
        assert_eq!(steps, 1);
        assert_eq!(level.open_cells().len(), 4);
        assert_eq!(level.validate(), [Problem::MissingExit, Problem::Dark]);
    }

    #[test]
    fn movement_stops_at_the_limits() {
        let mut level = Level::room("test", [2, 1, 1]);
        let wall = BTreeSet::from([face(1, 0, 0, Side::East)]);
        let (moved, steps) = level.clone().move_faces(&wall, 1000);
        assert_eq!(steps, MAX_COORDINATE - 1);
        assert_eq!(
            moved,
            BTreeSet::from([face(MAX_COORDINATE, 0, 0, Side::East)])
        );
        // The last open cell always remains.
        assert_eq!(level.move_faces(&wall, -5).1, -1);
        assert_eq!(level.open_cells().len(), 1);
    }

    #[test]
    fn the_player_follows_the_floor() {
        let mut level = Level::room("test", [2, 2, 3]);
        let floor = level.wall(face(0, 0, 0, Side::Down));
        let (floor, _) = level.move_faces(&floor, 2);
        let height = |level: &Level| level.elements().next().unwrap().0.cell.z;
        assert_eq!(height(&level), -2);
        level.move_faces(&floor, -3);
        assert_eq!(height(&level), 1);
        assert_eq!(level.validate(), [Problem::MissingExit, Problem::Dark]);
    }

    #[test]
    fn a_wall_pushes_the_player_ahead() {
        let mut level = Level::room("test", [3, 1, 1]);
        let wall = BTreeSet::from([face(0, 0, 0, Side::West)]);
        level.move_faces(&wall, -2);
        let (start, _) = level.elements().next().unwrap();
        assert_eq!(start, face(2, 0, 0, Side::Down));
        assert_eq!(level.validate(), [Problem::MissingExit, Problem::Dark]);
    }

    #[test]
    fn rectangle_stays_on_its_plane() {
        let level = Level::room("test", [4, 4, 2]);
        let found = level.rectangle(face(3, 1, 0, Side::East), Cell::new(0, 2, 1));
        assert_eq!(found.len(), 4);
        assert!(found.iter().all(|f| f.cell.x == 3 && f.side == Side::East));
    }
}
