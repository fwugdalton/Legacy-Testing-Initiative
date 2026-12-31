//! Connections: which button opens which door.

use serde::{Deserialize, Serialize};

use crate::element::{ElementKind, Trace};
use crate::level::{Face, Level};

/// Largest number of buttons one door can wait for: what the entity that watches
/// them in the game accepts.
pub const MAX_BUTTONS: usize = 16;

/// A connection between two elements, given by the faces they are attached to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Connection {
    /// The element that gives the order, such as a button.
    pub from: Face,
    /// The element that obeys, such as a door.
    pub to: Face,
}

impl ElementKind {
    /// Tells whether the element can give orders to others.
    #[must_use]
    pub const fn is_activator(self) -> bool {
        matches!(
            self,
            Self::FloorButton
                | Self::PedestalButton
                | Self::BallCatcher
                | Self::Incinerator
                | Self::Countdown
        )
    }

    /// Tells whether the element can obey a button.
    #[must_use]
    pub const fn is_target(self) -> bool {
        matches!(
            self,
            Self::Door
                | Self::Exit
                | Self::Stairs
                | Self::Platform
                | Self::Lift
                | Self::Panel
                | Self::Pillar
                | Self::CubeDropper
                | Self::AngledPanel
                | Self::FlipPanel
                | Self::Incinerator
                | Self::RocketTurret
                | Self::Countdown
                | Self::EmancipationGrid
        ) || self.is_portal()
    }
}

impl Level {
    /// Finds the connection two elements have or can have, whichever comes
    /// first. If both can give orders, `a` does. A door has a limit of
    /// [`MAX_BUTTONS`].
    #[must_use]
    pub fn connection(&self, a: Face, b: Face) -> Option<Connection> {
        let possible = |(from, to)| {
            let activator = self.element(from)?.kind.is_activator() && from != to;
            (activator && self.element(to)?.kind.is_target()).then_some(Connection { from, to })
        };
        let connection = [(a, b), (b, a)]
            .into_iter()
            .filter_map(possible)
            .min_by_key(|connection| !self.has_connection(*connection))?;
        let free = self.buttons(connection.to).count() < MAX_BUTTONS;
        (free || self.has_connection(connection)).then_some(connection)
    }

    /// Connects two elements, or disconnects them if they already were.
    /// Returns whether that was possible.
    pub fn toggle_connection(&mut self, a: Face, b: Face) -> bool {
        let Some(connection) = self.connection(a, b) else {
            return false;
        };
        self.set_connection(connection, !self.has_connection(connection));
        true
    }

    /// Elements that give orders to the one on this face.
    pub fn buttons(&self, face: Face) -> impl Iterator<Item = Face> + '_ {
        self.connections()
            .filter_map(move |Connection { from, to }| (to == face).then_some(from))
    }

    /// Tells whether a target is active when the level starts. Without a choice, the ones
    /// with buttons wait for them and the others are active, except for lifts, which wait
    /// for somebody to step on them, flip panels, which only turn with buttons, and emancipation grids and droppers, which are always
    /// active.
    #[must_use]
    pub fn starts_active(&self, face: Face) -> bool {
        let Some(element) = self.element(face) else {
            return false;
        };
        element.active.unwrap_or_else(|| match element.kind {
            ElementKind::EmancipationGrid | ElementKind::CubeDropper => true,
            ElementKind::Lift | ElementKind::FlipPanel => false,
            _ => self.buttons(face).next().is_none(),
        })
    }

    /// Tells whether nothing ever makes a target active.
    #[must_use]
    pub fn is_idle(&self, face: Face) -> bool {
        let obeys = |kind: ElementKind| kind.is_target() && kind != ElementKind::Lift;
        self.element(face).is_some_and(|e| obeys(e.kind))
            && !self.starts_active(face)
            && self.buttons(face).next().is_none()
    }

    /// How the game shows a connection: the least of what its two elements ask for.
    #[must_use]
    pub fn trace(&self, Connection { from, to }: Connection) -> Trace {
        let ends = [from, to].into_iter().filter_map(|face| self.element(face));
        ends.map(|element| element.trace).max().unwrap_or_default()
    }

    /// Elements connected to the one on this face, whichever gives the orders.
    pub fn connected(&self, face: Face) -> impl Iterator<Item = Face> + '_ {
        self.connections()
            .filter_map(move |Connection { from, to }| {
                if from == face {
                    Some(to)
                } else if to == face {
                    Some(from)
                } else {
                    None
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::Element;
    use crate::grid::{Cell, Facing, Side};

    #[test]
    fn a_door_has_a_limit_of_buttons() {
        let mut level = Level::room("test", [6, 6, 3]);
        let floor = |x, y| Face {
            cell: Cell::new(x, y, 0),
            side: Side::Down,
        };
        level.set_element(
            floor(5, 5),
            Some(Element::new(ElementKind::Door, Facing::East)),
        );
        for index in 0..17 {
            let button = floor(index % 5, index / 5);
            let element = Element::new(ElementKind::FloorButton, Facing::East);
            level.set_element(button, Some(element));
            assert_eq!(level.toggle_connection(button, floor(5, 5)), index < 16);
        }
        // The ones already there can still be removed.
        assert!(level.toggle_connection(floor(0, 0), floor(5, 5)));
        assert_eq!(level.connected(floor(5, 5)).count(), 15);
    }

    #[test]
    fn targets_without_buttons_can_be_idle() {
        let mut level = Level::room("test", [6, 6, 3]);
        let [button, target] = [1, 3].map(|x| Face {
            cell: Cell::new(x, 1, 0),
            side: Side::Down,
        });
        let element = Element::new(ElementKind::FloorButton, Facing::East);
        level.set_element(button, Some(element));
        for (kind, alone, connected) in [
            (ElementKind::Panel, true, false),
            (ElementKind::EmancipationGrid, true, true),
            (ElementKind::Lift, false, false),
        ] {
            let mut element = Element::new(kind, Facing::East);
            level.set_element(target, Some(element));
            assert_eq!(level.starts_active(target), alone);
            assert!(!level.is_idle(target));
            assert!(level.toggle_connection(button, target));
            assert_eq!(level.starts_active(target), connected);
            assert!(level.toggle_connection(button, target));
            element.active = Some(false);
            level.set_element(target, Some(element));
            assert!(!level.starts_active(target));
            // A lift goes up when somebody steps on it.
            assert_eq!(level.is_idle(target), kind != ElementKind::Lift);
        }
    }

    #[test]
    fn incinerators_obey_and_give_orders() {
        let mut level = Level::room("test", [8, 6, 3]);
        let floor = |x, y| Face {
            cell: Cell::new(x, y, 0),
            side: Side::Down,
        };
        let [button, first, second] = [floor(1, 1), floor(2, 2), floor(5, 2)];
        level.set_element(
            button,
            Some(Element::new(ElementKind::FloorButton, Facing::East)),
        );
        for face in [first, second] {
            let element = Element::new(ElementKind::Incinerator, Facing::East);
            assert!(level.place(face, element));
        }
        assert!(!level.toggle_connection(first, first));
        assert!(level.toggle_connection(first, button));
        assert!(level.toggle_connection(first, second));
        assert!(level.buttons(first).eq([button]));
        assert!(level.buttons(second).eq([first]));
        // The line leaves from the edge of the tube, in the middle of its four blocks.
        let connection = Connection {
            from: first,
            to: second,
        };
        let line = &level.lights()[&connection];
        assert!(!line.lights.is_empty());
        for light in &line.lights {
            assert!(
                light.max[0] <= 3 * 128 - 72
                    || light.min[0] >= 3 * 128 + 72
                    || light.max[1] <= 3 * 128 - 72
                    || light.min[1] >= 3 * 128 + 72,
                "{light:?}"
            );
        }
        // Either order disconnects.
        assert!(level.toggle_connection(second, first));
        assert_eq!(level.connections().count(), 1);
    }

    #[test]
    fn connections_follow_the_elements() {
        let mut level = Level::room("test", [6, 6, 3]);
        let face = |x, y, side| Face {
            cell: Cell::new(x, y, 0),
            side,
        };
        let button = face(2, 2, Side::Down);
        let exit = face(5, 3, Side::East);
        for (face, kind) in [
            (button, ElementKind::FloorButton),
            (exit, ElementKind::Exit),
        ] {
            assert!(level.place(face, Element::new(kind, Facing::East)));
        }
        // The order does not matter, and doing it again disconnects.
        for connected in [true, false, true] {
            assert!(level.toggle_connection(exit, button));
            assert_eq!(level.connected(button).count(), usize::from(connected));
        }
        let start = level.elements().next().unwrap().0;
        assert!(!level.toggle_connection(start, exit));

        // Moving the button, pushing the wall and replacing the exit.
        let moved = face(3, 1, Side::Down);
        assert!(level.move_element(button, moved));
        level.move_faces(&level.wall(exit), 1);
        let pushed = face(6, 3, Side::East);
        assert_eq!(level.connected(moved).collect::<Vec<_>>(), [pushed]);
        let other = face(3, 5, Side::North);
        assert!(level.place(other, Element::new(ElementKind::Exit, Facing::East)));
        assert_eq!(level.connected(moved).collect::<Vec<_>>(), [other]);

        level.set_element(moved, None);
        level.prune();
        assert_eq!(level.connections().count(), 0);
    }
}
