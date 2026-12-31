//! Checks that a level can be compiled and played.
//!
//! Problems are plain data. The front end turns them into translated text.

use std::collections::{BTreeSet, VecDeque};

use crate::element::{ElementKind, StartingGun};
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
    /// Nothing lights the level up, because it has neither observation rooms nor lamps.
    Dark,
    /// The button does nothing.
    Unconnected(Face, ElementKind),
    /// The element starts inactive and nothing makes it active.
    Idle(Face, ElementKind),
    /// There are more catchers than launchers. Each launcher only fills one.
    TooFewLaunchers,
    /// Several portals of this color are open from the start, but the game links
    /// only one of them.
    TooManyOpenPortals(ElementKind),
    /// Nothing can open the portal of the other color, so this one leads nowhere.
    UnpairedPortal(Face, ElementKind),
    /// The connections need more lights than the engine supports.
    TooManyLights,
    /// The element does not fit where it is.
    Misplaced(Face, ElementKind),
    /// The element is under toxic goo.
    Submerged(Face, ElementKind),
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
            Self::MissingExit
                | Self::Dark
                | Self::Unconnected(..)
                | Self::Idle(..)
                | Self::TooFewLaunchers
                | Self::TooManyOpenPortals(_)
                | Self::UnpairedPortal(..)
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
        let submerged = self.submerged();
        let submerged = self.elements().filter(|(f, _)| submerged.contains(f));
        problems.extend(submerged.map(|(face, e)| Problem::Submerged(face, e.kind)));
        let idle = self.elements().filter(|(face, element)| {
            // The ones that obey do something by themselves.
            let kind = element.kind;
            kind.is_activator() && !kind.is_target() && self.connected(*face).next().is_none()
        });
        problems.extend(idle.map(|(face, element)| Problem::Unconnected(face, element.kind)));
        let idle = self.elements().filter(|(face, _)| self.is_idle(*face));
        problems.extend(idle.map(|(face, element)| Problem::Idle(face, element.kind)));
        let count = |kind| self.elements().filter(|(_, e)| e.kind == kind).count();
        let catchers = count(ElementKind::BallCatcher);
        if catchers > count(ElementKind::BallLauncher) {
            problems.push(Problem::TooFewLaunchers);
        }
        self.check_portals(&mut problems);
        let lights = self.lights();
        let lights = lights
            .values()
            .map(|line| line.lights.len() + line.plates.len());
        // Every catcher shines on the wall across from it.
        if lights.sum::<usize>() + catchers > MAX_LIGHTS {
            problems.push(Problem::TooManyLights);
        }
        if count(ElementKind::Exit) == 0 {
            problems.push(Problem::MissingExit);
        }
        let lights = |kind: ElementKind| kind == ElementKind::ObservationRoom || kind.is_light();
        if !self.elements().any(|(_, element)| lights(element.kind)) {
            problems.push(Problem::Dark);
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
        // A portal is a way in too.
        for (face, _) in self.elements().filter(|(_, e)| e.kind.is_portal()) {
            if self.is_open(face.cell) {
                self.flood(face.cell, &mut visited);
            }
        }
        for cell in self.open_cells() {
            if !visited.contains(&cell) {
                problems.push(Problem::Unreachable(cell));
                self.flood(cell, &mut visited);
            }
        }
        problems
    }

    /// Faces of the elements that some problems are about.
    #[must_use]
    pub fn affected(&self, problems: &[Problem]) -> BTreeSet<Face> {
        let is_affected = |face: Face, kind: ElementKind, problem: Problem| match problem {
            Problem::Misplaced(place, _)
            | Problem::Submerged(place, _)
            | Problem::Unconnected(place, _)
            | Problem::Idle(place, _)
            | Problem::UnpairedPortal(place, _) => place == face,
            Problem::OutOfBounds(cell) => cell == face.cell,
            Problem::Unreachable(cell) => {
                let mut space = BTreeSet::new();
                self.flood(cell, &mut space);
                space.contains(&face.cell)
            }
            Problem::TooFewLaunchers => kind == ElementKind::BallCatcher,
            Problem::TooManyOpenPortals(color) => kind == color && self.starts_active(face),
            Problem::Empty
            | Problem::MissingStart
            | Problem::MissingExit
            | Problem::Dark
            | Problem::TooManyLights => false,
        };
        let elements = self.elements().filter(|(face, element)| {
            let mut problems = problems.iter();
            problems.any(|problem| is_affected(*face, element.kind, *problem))
        });
        elements.map(|(face, _)| face).collect()
    }

    /// Finds the fixed portals that cannot work.
    fn check_portals(&self, problems: &mut Vec<Problem>) {
        let has = |kind| self.elements().any(|(_, e)| e.kind == kind);
        let full = self.starting_gun == StartingGun::Full || has(ElementKind::FullGunPedestal);
        let blue =
            full || self.starting_gun == StartingGun::Blue || has(ElementKind::BlueGunPedestal);
        for (kind, other, fired) in [
            (ElementKind::BluePortal, ElementKind::OrangePortal, full),
            (ElementKind::OrangePortal, ElementKind::BluePortal, blue),
        ] {
            let faces = self.elements().filter(|(_, e)| e.kind == kind);
            let faces: Vec<_> = faces.map(|(face, _)| face).collect();
            let open = |face: &&Face| self.starts_active(**face);
            if faces.iter().filter(open).count() > 1 {
                problems.push(Problem::TooManyOpenPortals(kind));
            }
            if !fired && !has(other) {
                let alone = faces.into_iter();
                problems.extend(alone.map(|face| Problem::UnpairedPortal(face, kind)));
            }
        }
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
        assert_eq!(level.validate(), [Problem::MissingExit, Problem::Dark]);
        assert!(!Problem::MissingExit.is_blocking() && !Problem::Dark.is_blocking());
        let exit = Element::new(ElementKind::Exit, Facing::East);
        let wall = Face {
            cell: Cell::new(3, 1, 0),
            side: Side::East,
        };
        assert!(level.place(wall, exit));
        assert_eq!(level.validate(), [Problem::Dark]);
        let window = Face {
            cell: Cell::new(1, 0, 1),
            side: Side::South,
        };
        let room = Element::new(ElementKind::ObservationRoom, Facing::East);
        assert!(level.place(window, room));
        assert_eq!(level.validate(), []);
        // Lamps in the walls are enough too.
        let lamp = Element::new(ElementKind::OrangeLight, Facing::East);
        level.set_element(window, Some(lamp));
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
    fn portals_need_another_one_and_lead_to_other_rooms() {
        let mut level = Level::room("test", [4, 4, 2]);
        level.open_cell(Cell::new(9, 0, 0));
        let face = |x, y| Face {
            cell: Cell::new(x, y, 0),
            side: Side::South,
        };
        let mut place = |x, kind| {
            assert!(level.place(face(x, 0), Element::new(kind, Facing::East)));
            level.validate()
        };
        // The room on the other side can be reached now.
        let alone = Problem::UnpairedPortal(face(9, 0), ElementKind::OrangePortal);
        let [exit, dark] = [Problem::MissingExit, Problem::Dark];
        assert_eq!(place(9, ElementKind::OrangePortal), [alone, exit, dark]);
        assert_eq!(place(0, ElementKind::BluePortal), [exit, dark]);
        let both = Problem::TooManyOpenPortals(ElementKind::BluePortal);
        assert_eq!(place(2, ElementKind::BluePortal), [both, exit, dark]);
        assert_eq!(level.affected(&[both]), [face(0, 0), face(2, 0)].into());
        assert_eq!(level.affected(&[alone, exit, dark]), [face(9, 0)].into());
        let apart = Problem::Unreachable(Cell::new(9, 0, 0));
        assert_eq!(level.affected(&[apart]), [face(9, 0)].into());
        assert!(!both.is_blocking() && !alone.is_blocking());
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
            [Problem::MissingExit, Problem::Dark, Problem::MissingStart]
        );
        for z in [1, 5] {
            let face = Face {
                cell: Cell::new(0, 0, z),
                side: Side::Down,
            };
            let mut level = level.clone();
            level.set_element(face, Some(start));
            let expected = Problem::Misplaced(face, ElementKind::Start);
            assert_eq!(
                level.validate(),
                [expected, Problem::MissingExit, Problem::Dark]
            );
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
                Problem::Dark,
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
