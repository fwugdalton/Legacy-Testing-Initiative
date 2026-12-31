//! Copying and pasting what is on the faces, as text for the clipboard.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::element::Element;
use crate::grid::{Cell, Side};
use crate::level::{Face, Level, Surface};
use crate::link::Connection;

/// Value of the `format` field, which tells our text from any other.
const FORMAT: &str = "legacy-testing-initiative-clip-2";

/// What was copied. The first face is the one that lands where the user pastes.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Clip {
    format: String,
    faces: Vec<ClipFace>,
    /// Connections between the copied elements, by their position in `faces`.
    connections: Vec<[usize; 2]>,
}

/// A copied face, with the place it had in the level.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClipFace {
    cell: Cell,
    side: Side,
    surface: Surface,
    element: Option<Element>,
}

impl Level {
    /// Copies the surfaces and the elements of some faces.
    ///
    /// Returns `None` if there is nothing to copy.
    #[must_use]
    pub fn copy(&self, faces: &BTreeSet<Face>) -> Option<String> {
        if faces.is_empty() {
            return None;
        }
        let position = |face| faces.iter().position(|other| *other == face);
        let clip = Clip {
            format: FORMAT.to_owned(),
            faces: faces
                .iter()
                .map(|face| ClipFace {
                    cell: face.cell,
                    side: face.side,
                    surface: self.surface(*face),
                    element: self.element(*face),
                })
                .collect(),
            connections: self
                .connections()
                .filter_map(|Connection { from, to }| Some([position(from)?, position(to)?]))
                .collect(),
        };
        serde_json::to_string(&clip).ok()
    }

    /// Pastes copied faces with the first one at `target`, and returns the
    /// faces that changed.
    ///
    /// Faces and elements without a place are left out, and so are the start
    /// and the exit, which a level only has once. Nothing happens if the text
    /// has another origin or if `target` points to another side.
    pub fn paste(&mut self, text: &str, target: Face) -> BTreeSet<Face> {
        let mut pasted = BTreeSet::new();
        let Ok(clip) = serde_json::from_str::<Clip>(text) else {
            return pasted;
        };
        let first = clip
            .faces
            .first()
            .filter(|first| clip.format == FORMAT && first.side == target.side);
        let Some(first) = first.map(|first| first.cell) else {
            return pasted;
        };
        let shift = |from: i32, first: i32, to: i32| from.saturating_sub(first).saturating_add(to);
        let mut placed = vec![None; clip.faces.len()];
        for (copied, placed) in clip.faces.iter().zip(&mut placed) {
            let face = Face {
                cell: Cell::new(
                    shift(copied.cell.x, first.x, target.cell.x),
                    shift(copied.cell.y, first.y, target.cell.y),
                    shift(copied.cell.z, first.z, target.cell.z),
                ),
                side: copied.side,
            };
            if !self.has_face(face) {
                continue;
            }
            self.set_surface(face, copied.surface);
            pasted.insert(face);
            if let Some(element) = copied.element
                && !element.kind.is_unique()
                && self.place(face, element)
            {
                *placed = Some(face);
            }
        }
        for ends in clip.connections {
            if let [Some(a), Some(b)] = ends.map(|index| placed.get(index).copied().flatten())
                && let Some(connection) = self.connection(a, b)
            {
                self.set_connection(connection, true);
            }
        }
        pasted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::ElementKind;
    use crate::grid::Facing;

    #[test]
    fn surfaces_and_elements_are_pasted_together() {
        let mut level = Level::room("test", [6, 6, 2]);
        let floor = |x, y| Face {
            cell: Cell::new(x, y, 0),
            side: Side::Down,
        };
        let cube = Element::new(ElementKind::Cube, Facing::North);
        assert!(level.place(floor(1, 1), cube));
        level.set_surface(floor(2, 1), Surface::NoPortal);
        let clip = level.copy(&[floor(1, 1), floor(2, 1)].into()).unwrap();

        let pasted = level.paste(&clip, floor(5, 4));
        // The second face would be outside the room.
        assert_eq!(pasted, [floor(5, 4)].into());
        assert_eq!(level.element(floor(5, 4)), Some(cube));
        level.paste(&clip, floor(3, 4));
        assert_eq!(level.surface(floor(4, 4)), Surface::NoPortal);

        // Elements copied together stay connected.
        let [button, door] = [floor(0, 0), floor(0, 1)];
        for (face, kind) in [
            (button, ElementKind::FloorButton),
            (door, ElementKind::Door),
        ] {
            level.set_element(face, Some(Element::new(kind, Facing::North)));
        }
        level.toggle_connection(button, door);
        let pair = level.copy(&[button, door].into()).unwrap();
        // A corridor for the second door.
        for cell in [Cell::new(-5, 0, 0), Cell::new(-5, 1, 0)] {
            level.open_cell(cell);
        }
        level.paste(&pair, floor(-5, 0));
        assert_eq!(
            level.connected(floor(-5, 0)).collect::<Vec<_>>(),
            [floor(-5, 1)]
        );

        // The start stays where it is.
        let start = level.copy(&[floor(0, 3)].into()).unwrap();
        level.paste(&start, floor(3, 0));
        assert_eq!(level.element(floor(3, 0)), None);
    }

    #[test]
    fn other_texts_are_ignored() {
        let mut level = Level::room("test", [2, 2, 1]);
        let face = level.faces().next().unwrap();
        for text in ["", "hello", "{}", r#"{"format":"other","faces":[]}"#] {
            assert!(level.paste(text, face).is_empty());
        }
        assert_eq!(level.copy(&BTreeSet::new()), None);
    }
}
