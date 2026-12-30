//! Lines of lights that go from each button to what it opens.
//!
//! They run over floors, walls and ceilings. Each button has its own lane, so
//! the lines of two buttons can go side by side without covering each other.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use crate::element::ElementKind;
use crate::grid::{BLOCK_SIZE, Side, starts_section};
use crate::level::{Face, Level};

/// Half of the width of a line, in Source units, as in the original maps.
const HALF_WIDTH: i32 = 4;

/// Distance between lanes, and how many there are.
///
/// shortcut: the sixth button shares the lane of the first. Add lanes or look
/// for free ones if levels with that many lines in one place become common.
const LANES: [i32; 5] = [0, 16, -16, 32, -32];

/// A straight piece of a line, or one of its corners.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Light {
    /// Side of the open space where the surface under the light is.
    pub side: Side,
    /// Corner with the smallest coordinates, in Source units.
    pub min: [i32; 3],
    /// Corner with the largest coordinates.
    pub max: [i32; 3],
    /// Axis the piece runs along: 0 for X, 1 for Y and 2 for Z. `None` for the
    /// square where a line turns.
    pub axis: Option<usize>,
}

/// A face, and the direction in which the line enters it.
type Step = (Face, Side);

impl Level {
    /// Every line of lights, by the button it starts at.
    ///
    /// A connection gets no line if there is no way over the surfaces.
    #[must_use]
    pub fn lights(&self) -> BTreeMap<Face, Vec<Light>> {
        let mut targets: BTreeMap<Face, Vec<Face>> = BTreeMap::new();
        for connection in self.connections() {
            targets
                .entry(connection.from)
                .or_default()
                .push(connection.to);
        }
        let lanes = LANES.into_iter().cycle();
        let lines = targets
            .into_iter()
            .zip(lanes)
            .map(|((from, targets), lane)| {
                // For each face, the directions in which the line leaves its middle.
                let mut arms = BTreeMap::from([(from, BTreeSet::new())]);
                for to in targets {
                    self.extend_line(from, to, &mut arms);
                }
                (from, pieces(&arms, lane))
            });
        lines.collect()
    }

    /// Adds to a line the shortest way to one more target.
    fn extend_line(&self, from: Face, to: Face, arms: &mut BTreeMap<Face, BTreeSet<Side>>) {
        let mut best: BTreeMap<Step, i32> = BTreeMap::new();
        let mut previous: BTreeMap<Step, Step> = BTreeMap::new();
        let mut queue = BinaryHeap::new();
        for side in Side::ALL.into_iter().filter(|side| along(from, *side)) {
            best.insert((from, side), 0);
            queue.push(Reverse((0, (from, side))));
        }
        let mut reached = None;
        while let Some(Reverse((cost, step))) = queue.pop() {
            if step.0 == to {
                reached = Some(step);
                break;
            }
            if best.get(&step).is_some_and(|best| *best < cost) {
                continue;
            }
            let (face, entered) = step;
            for leaving in Side::ALL.into_iter().filter(|side| along(face, *side)) {
                // Going back over the same way is never shorter.
                if leaving == entered.opposite() && face != from {
                    continue;
                }
                let next = self.across(face, leaving);
                let Some(entering) = self.light_cost(next.0, to, arms) else {
                    continue;
                };
                // Few corners look better than the very shortest way.
                let turn = if leaving == entered { 0 } else { 4 };
                let cost = cost + entering + turn;
                if best.get(&next).is_none_or(|best| cost < *best) {
                    best.insert(next, cost);
                    previous.insert(next, step);
                    queue.push(Reverse((cost, next)));
                }
            }
        }
        let mut current = reached;
        while let Some(step) = current {
            current = previous.get(&step).copied();
            if let Some((face, _)) = current {
                // The face of the exit is an opening, so the line stops before.
                if self.has_floor_for_lights(step.0) {
                    let back = step.1.opposite();
                    arms.entry(step.0).or_default().insert(back);
                }
                let leaving = Side::ALL
                    .into_iter()
                    .find(|side| along(face, *side) && self.across(face, *side) == step);
                arms.entry(face).or_default().extend(leaving);
            }
        }
    }

    /// Tells whether the middle of a face can hold lights.
    fn has_floor_for_lights(&self, face: Face) -> bool {
        self.element(face)
            .is_none_or(|element| element.kind != ElementKind::Exit)
    }

    /// Cost of taking a line over a face, or `None` if something is in the way.
    fn light_cost(
        &self,
        face: Face,
        to: Face,
        arms: &BTreeMap<Face, BTreeSet<Side>>,
    ) -> Option<i32> {
        // Sharing the way with another target of the same button.
        if arms.contains_key(&face) {
            return Some(1);
        }
        let place = match face.side {
            Side::Down => 10,
            Side::Up => 20,
            _ => 13,
        };
        match self.element(face).map(|element| element.kind) {
            _ if face == to => Some(place),
            None | Some(ElementKind::Start | ElementKind::Cube | ElementKind::CompanionCube) => {
                Some(place)
            }
            Some(ElementKind::Door) => Some(place + 5),
            Some(_) => None,
        }
    }

    /// Finds the face reached by leaving another one through an edge, and the
    /// direction in which it is entered.
    fn across(&self, face: Face, leaving: Side) -> Step {
        let ahead = face.cell.neighbor(leaving);
        let beyond = ahead.neighbor(face.side);
        if !self.is_open(ahead) {
            // Up a wall, seen from the floor.
            let wall = Face {
                cell: face.cell,
                side: leaving,
            };
            (wall, face.side.opposite())
        } else if self.is_open(beyond) {
            // Over the edge of a step.
            let wall = Face {
                cell: beyond,
                side: leaving.opposite(),
            };
            (wall, face.side)
        } else {
            let next = Face {
                cell: ahead,
                side: face.side,
            };
            (next, leaving)
        }
    }
}

/// Tells whether a direction runs along a face.
fn along(face: Face, side: Side) -> bool {
    side != face.side && side != face.side.opposite()
}

/// Position in [`Light::axis`] of the axis a side points along.
fn axis_of(side: Side) -> usize {
    match side {
        Side::East | Side::West => 0,
        Side::North | Side::South => 1,
        Side::Up | Side::Down => 2,
    }
}

/// Turns the directions on each face into pieces, as long as a section allows.
fn pieces(arms: &BTreeMap<Face, BTreeSet<Side>>, lane: i32) -> Vec<Light> {
    let mut corners = Vec::new();
    // Ends of the straight pieces, by side, axis and smallest corner on the
    // other two axes. The value on the axis itself is left as zero.
    let mut lines: BTreeMap<(Side, usize, [i32; 3]), Vec<[i32; 2]>> = BTreeMap::new();
    for (face, arms) in arms {
        let start = [face.cell.x, face.cell.y, face.cell.z].map(|block| block * BLOCK_SIZE);
        // Four units off the middle, so the dots of all pieces are in step.
        let middle = start.map(|start| start + BLOCK_SIZE / 2 + HALF_WIDTH + lane);
        let flat = axis_of(face.side);
        let mut min = middle.map(|middle| middle - HALF_WIDTH);
        min[flat] = start[flat] + face.side.normal()[flat].max(0) * BLOCK_SIZE;
        let straight = arms.len() == 2 && arms.iter().all(|arm| arms.contains(&arm.opposite()));
        for arm in arms {
            let axis = axis_of(*arm);
            let ends = if straight {
                [start[axis], start[axis] + BLOCK_SIZE]
            } else if arm.normal()[axis] > 0 {
                [middle[axis] + HALF_WIDTH, start[axis] + BLOCK_SIZE]
            } else {
                [start[axis], middle[axis] - HALF_WIDTH]
            };
            let mut line = min;
            line[axis] = 0;
            lines.entry((face.side, axis, line)).or_default().push(ends);
        }
        if arms.len() > 1 && !straight {
            let mut max = min.map(|min| min + 2 * HALF_WIDTH);
            max[flat] = min[flat];
            corners.push(Light {
                side: face.side,
                min,
                max,
                axis: None,
            });
        }
    }
    for ((side, axis, line), mut ends) in lines {
        ends.sort_unstable();
        ends.dedup();
        let mut joined: Vec<[i32; 2]> = Vec::new();
        for [from, to] in ends {
            match joined.last_mut() {
                Some(last) if last[1] == from && !starts_section(from.div_euclid(BLOCK_SIZE)) => {
                    last[1] = to;
                }
                _ => joined.push([from, to]),
            }
        }
        for [from, to] in joined {
            let mut min = line;
            let mut max = line.map(|line| line + 2 * HALF_WIDTH);
            max[axis_of(side)] = line[axis_of(side)];
            (min[axis], max[axis]) = (from, to);
            corners.push(Light {
                side,
                min,
                max,
                axis: Some(axis),
            });
        }
    }
    corners
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::Element;
    use crate::grid::{Cell, Facing};

    /// A room with a button and an exit in the wall.
    fn level() -> (Level, Face, Face) {
        let mut level = Level::room("test", [6, 6, 3]);
        let button = Face {
            cell: Cell::new(2, 1, 0),
            side: Side::Down,
        };
        let exit = Face {
            cell: Cell::new(5, 3, 0),
            side: Side::East,
        };
        for (face, kind) in [
            (button, ElementKind::FloorButton),
            (exit, ElementKind::Exit),
        ] {
            assert!(level.place(face, Element::new(kind, Facing::East)));
        }
        assert!(level.toggle_connection(button, exit));
        (level, button, exit)
    }

    #[test]
    fn a_line_turns_once_and_ends_at_the_exit() {
        let (level, button, _) = level();
        let lights = &level.lights()[&button];
        // Two straight pieces and the corner between them.
        assert_eq!(lights.len(), 3, "{lights:?}");
        assert_eq!(
            lights.iter().filter(|light| light.axis.is_none()).count(),
            1
        );
        assert!(lights.iter().all(|light| light.side == Side::Down));
        // The wall is at the end of the sixth block.
        assert!(lights.iter().any(|light| light.max[0] == 6 * 128));
        for light in lights {
            if let Some(axis) = light.axis {
                // The dots repeat every eight units.
                assert_eq!((light.max[axis] - light.min[axis]) % 8, 0);
            }
        }
    }

    #[test]
    fn lines_go_around_what_is_in_the_way_and_over_steps() {
        let (mut level, button, _) = level();
        let dropped = Element::new(ElementKind::FullGunPedestal, Facing::East);
        for y in 0..6 {
            // A pit across the room, from one wall to the other.
            level.open_cell(Cell::new(3, y, -1));
            if y != 4 {
                let floor = Face {
                    cell: Cell::new(3, y, -1),
                    side: Side::Down,
                };
                level.set_element(floor, Some(dropped));
            }
        }
        let lights = &level.lights()[&button];
        let sides: BTreeSet<Side> = lights.iter().map(|light| light.side).collect();
        assert!(sides.contains(&Side::Down));
        // Whichever way it takes, it never runs over the pedestals.
        for light in lights.iter().filter(|light| light.side == Side::Down) {
            if light.min[2] < 0 {
                assert!(light.min[1] >= 4 * 128 && light.max[1] <= 5 * 128);
            }
        }
    }

    #[test]
    fn long_lines_are_cut_into_sections() {
        let mut level = Level::room("test", [40, 1, 1]);
        let [button, exit] = [(1, Side::Down), (39, Side::East)].map(|(x, side)| Face {
            cell: Cell::new(x, 0, 0),
            side,
        });
        for (face, kind) in [
            (button, ElementKind::FloorButton),
            (exit, ElementKind::Exit),
        ] {
            level.set_element(face, Some(Element::new(kind, Facing::East)));
        }
        level.toggle_connection(button, exit);
        let lights = &level.lights()[&button];
        let ends: Vec<_> = lights
            .iter()
            .map(|light| light.max[0] / BLOCK_SIZE)
            .collect();
        assert_eq!(ends, [7, 15, 23, 31, 39, 40]);
    }

    #[test]
    fn two_buttons_have_separate_lines() {
        let (mut level, first, exit) = level();
        let second = Face {
            cell: Cell::new(1, 1, 0),
            side: Side::Down,
        };
        assert!(level.place(second, Element::new(ElementKind::FloorButton, Facing::East)));
        assert!(level.toggle_connection(second, exit));
        let lights = level.lights();
        for a in &lights[&first] {
            for b in &lights[&second] {
                // Lines may cross, but not run over each other.
                let overlap = [0, 1, 2].map(|i| a.max[i].min(b.max[i]) - a.min[i].max(b.min[i]));
                let covered = a.side == b.side && overlap.iter().all(|size| *size >= 0);
                assert!(
                    !covered || overlap.iter().all(|size| *size <= 8),
                    "{a:?} {b:?}"
                );
            }
        }
    }
}
