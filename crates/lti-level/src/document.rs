//! An open level with its unlimited undo history.

use std::collections::BTreeSet;

use crate::element::{Element, StartingGun};
use crate::grid::Cell;
use crate::level::{Face, Level, Surface};
use crate::link::Connection;
use crate::music::Song;

/// A level being edited.
///
/// The level can only be changed through [`Document::edit`], so every change is
/// recorded and can be reversed.
#[derive(Debug, Clone, Default)]
pub struct Document {
    /// Current state.
    level: Level,
    /// Every change made or undone, oldest first.
    changes: Vec<Change>,
    /// How many of the changes are applied. The ones after it can be redone.
    applied: usize,
    /// Value of `applied` when the document was saved, or `None` if that state
    /// can no longer be reached.
    saved: Option<usize>,
}

/// A value before and after a change.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Swap<T> {
    before: T,
    after: T,
}

/// The difference between two states of a level.
///
/// Only what changed is stored, so a long history of a large level stays small.
#[derive(Debug, Clone, Default)]
struct Change {
    name: Option<Swap<String>>,
    starting_gun: Option<Swap<StartingGun>>,
    music: Option<Swap<Option<Song>>>,
    /// Cells that went from solid to open.
    opened: Vec<Cell>,
    /// Cells that went from open to solid.
    closed: Vec<Cell>,
    surfaces: Vec<(Face, Swap<Surface>)>,
    elements: Vec<(Face, Swap<Option<Element>>)>,
    connected: Vec<Connection>,
    disconnected: Vec<Connection>,
}

/// Compares what two levels have on their faces. `list` gives the faces worth
/// looking at, and `value` what is on one of them.
fn swaps<T: PartialEq>(
    list: impl Fn(&Level) -> BTreeSet<Face>,
    value: impl Fn(&Level, Face) -> T,
    [before, after]: [&Level; 2],
) -> Vec<(Face, Swap<T>)> {
    (&list(before) | &list(after))
        .into_iter()
        .map(|face| {
            let swap = Swap {
                before: value(before, face),
                after: value(after, face),
            };
            (face, swap)
        })
        .filter(|(_, swap)| swap.before != swap.after)
        .collect()
}

impl Change {
    /// Compares two states. Returns `None` if they are equal.
    fn between(before: &Level, after: &Level) -> Option<Self> {
        if before == after {
            return None;
        }
        let missing = |from: &Level, other: &Level| {
            from.open_cells()
                .filter(|cell| !other.is_open(*cell))
                .collect()
        };
        let unlinked = |from: &Level, other: &Level| {
            from.connections()
                .filter(|connection| !other.has_connection(*connection))
                .collect()
        };
        let painted = |level: &Level| level.painted_faces().map(|(f, _)| f).collect();
        let surfaces = swaps(painted, Level::surface, [before, after]);
        let holding = |level: &Level| level.elements().map(|(f, _)| f).collect();
        let elements = swaps(holding, Level::element, [before, after]);
        Some(Self {
            name: (before.name != after.name).then(|| Swap {
                before: before.name.clone(),
                after: after.name.clone(),
            }),
            starting_gun: (before.starting_gun != after.starting_gun).then_some(Swap {
                before: before.starting_gun,
                after: after.starting_gun,
            }),
            music: (before.music != after.music).then_some(Swap {
                before: before.music,
                after: after.music,
            }),
            opened: missing(after, before),
            closed: missing(before, after),
            surfaces,
            elements,
            connected: unlinked(after, before),
            disconnected: unlinked(before, after),
        })
    }

    /// Applies the change, or reverts it if `forward` is false.
    fn apply(&self, level: &mut Level, forward: bool) {
        /// Chooses the value that must be in place afterwards.
        fn pick<T>(swap: &Swap<T>, forward: bool) -> &T {
            if forward { &swap.after } else { &swap.before }
        }
        if let Some(swap) = &self.name {
            level.name.clone_from(pick(swap, forward));
        }
        if let Some(swap) = &self.starting_gun {
            level.starting_gun = *pick(swap, forward);
        }
        if let Some(swap) = &self.music {
            level.music = *pick(swap, forward);
        }
        let (open, close) = if forward {
            (&self.opened, &self.closed)
        } else {
            (&self.closed, &self.opened)
        };
        for cell in open {
            level.open_cell(*cell);
        }
        for cell in close {
            level.close_cell(*cell);
        }
        for (face, swap) in &self.surfaces {
            level.set_surface(*face, *pick(swap, forward));
        }
        for (face, swap) in &self.elements {
            level.set_element(*face, *pick(swap, forward));
        }
        for (connections, connected) in [(&self.connected, forward), (&self.disconnected, !forward)]
        {
            for connection in connections {
                level.set_connection(*connection, connected);
            }
        }
    }
}

impl Document {
    /// Opens a level that matches the file it came from.
    #[must_use]
    pub fn new(level: Level) -> Self {
        Self {
            level,
            changes: Vec::new(),
            applied: 0,
            saved: Some(0),
        }
    }

    /// Opens a level that has no file with the same content, such as one
    /// recovered after a crash.
    #[must_use]
    pub fn unsaved(level: Level) -> Self {
        Self {
            saved: None,
            ..Self::new(level)
        }
    }

    /// Current state of the level.
    #[must_use]
    pub const fn level(&self) -> &Level {
        &self.level
    }

    /// Changes the level and records the difference as one step.
    ///
    /// Nothing is recorded if the level ends up the same. Returns whether it
    /// changed.
    pub fn edit(&mut self, change: impl FnOnce(&mut Level)) -> bool {
        let mut after = self.level.clone();
        change(&mut after);
        after.prune();
        let Some(change) = Change::between(&self.level, &after) else {
            return false;
        };
        // Undone changes are replaced by the new one. If the saved state was
        // among them, it is gone.
        self.changes.truncate(self.applied);
        self.saved = self.saved.filter(|saved| *saved <= self.applied);
        self.changes.push(change);
        self.applied += 1;
        self.level = after;
        true
    }

    /// Tells whether there is something to undo.
    #[must_use]
    pub const fn can_undo(&self) -> bool {
        self.applied > 0
    }

    /// Tells whether there is something to redo.
    #[must_use]
    pub const fn can_redo(&self) -> bool {
        self.applied < self.changes.len()
    }

    /// Reverts the last change. Does nothing if there is none.
    pub fn undo(&mut self) {
        if let Some(index) = self.applied.checked_sub(1)
            && let Some(change) = self.changes.get(index)
        {
            change.apply(&mut self.level, false);
            self.applied = index;
        }
    }

    /// Applies again the last change that was undone.
    pub fn redo(&mut self) {
        if let Some(change) = self.changes.get(self.applied) {
            change.apply(&mut self.level, true);
            self.applied += 1;
        }
    }

    /// Tells whether the level differs from what was saved.
    #[must_use]
    pub fn is_modified(&self) -> bool {
        self.saved != Some(self.applied)
    }

    /// Records that the current state is the one on disk.
    pub const fn mark_saved(&mut self) {
        self.saved = Some(self.applied);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::ElementKind;
    use crate::grid::{Facing, Side};

    /// Makes a series of different edits and returns every state.
    fn edited() -> (Document, Vec<Level>) {
        let mut document = Document::new(Level::room("test", [3, 3, 2]));
        let mut states = vec![document.level().clone()];
        let face = Face {
            cell: Cell::new(2, 1, 0),
            side: Side::East,
        };
        let button = Face {
            cell: Cell::new(1, 1, 0),
            side: Side::Down,
        };
        let exit = Face {
            cell: Cell::new(1, 2, 0),
            side: Side::North,
        };
        let edits: [&dyn Fn(&mut Level); 7] = [
            &|level| level.set_surface(face, Surface::NoPortal),
            &|level| {
                let wall = level.wall(face);
                level.move_faces(&wall, 2);
            },
            &|level| level.name = "renamed".to_owned(),
            &|level| {
                for (face, kind) in [
                    (button, ElementKind::FloorButton),
                    (exit, ElementKind::Exit),
                ] {
                    level.set_element(face, Some(Element::new(kind, Facing::East)));
                    level.toggle_connection(button, face);
                }
            },
            // Takes the connection away with it.
            &|level| level.set_element(button, None),
            &|level| {
                let mut elements = level.elements();
                let start = elements.find(|(_, element)| element.kind.is_start());
                let start = start.unwrap().0;
                drop(elements);
                level.set_element(start, None);
                level.starting_gun = StartingGun::Full;
                level.music = Some(Song::StillAlive);
            },
            &|level| {
                level.move_faces(&[face].into(), -1);
                level.close_cell(Cell::new(0, 0, 0));
            },
        ];
        for edit in edits {
            assert!(document.edit(edit));
            states.push(document.level().clone());
        }
        (document, states)
    }

    #[test]
    fn undo_and_redo_visit_every_state() {
        let (mut document, states) = edited();
        for state in states.iter().rev() {
            assert_eq!(document.level(), state);
            document.undo();
        }
        assert!(!document.can_undo());
        for state in &states {
            assert_eq!(document.level(), state);
            document.redo();
        }
        assert!(!document.can_redo());
    }

    #[test]
    fn edits_without_effect_are_not_recorded() {
        let mut document = Document::new(Level::room("test", [1, 1, 1]));
        assert!(!document.edit(|level| level.open_cell(Cell::new(0, 0, 0))));
        assert!(!document.can_undo());
    }

    #[test]
    fn modified_follows_the_saved_state() {
        let (mut document, _) = edited();
        assert!(document.is_modified());
        document.mark_saved();
        document.undo();
        assert!(document.is_modified());
        document.redo();
        assert!(!document.is_modified());

        // A new edit after an undo makes the saved state unreachable.
        document.undo();
        document.edit(|level| level.name = "other".to_owned());
        assert!(document.is_modified());
        document.undo();
        assert!(document.is_modified());
        assert!(Document::unsaved(Level::default()).is_modified());
    }
}
