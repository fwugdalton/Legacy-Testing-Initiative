//! Lines of lights that go from each button to what it opens.
//!
//! They run over floors, walls and ceilings, and end under a sign beside the
//! door. Each connection has its own line, and each line its own lane, so they
//! can go side by side without covering each other.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use crate::element::{Element, ElementKind, Trace};
use crate::grid::{BLOCK_SIZE, Cell, Side, starts_section};
use crate::level::{Face, Level};
use crate::link::Connection;

/// Half of the width of a line, in Source units, as in the original maps.
const HALF_WIDTH: i32 = 4;

/// Where the signs go on a block of wall, from the nearest to the door to the
/// farthest, as a distance to the middle. The first is for walls that go away
/// from the door towards larger coordinates. Both leave the door at the same
/// distance, which is the one of the original maps.
const COLUMNS: [[i32; 3]; 2] = [[-40, 0, 40], [32, -8, -48]];

/// Distance from the floor to the lower edge of the signs, by how many rows of
/// them are needed. The original maps have only one.
const ROWS: [&[i32]; 3] = [&[64], &[64, 24], &[88, 48, 8]];

/// How far the line of each row is from the middle of its sign. The lines to the
/// upper signs go behind the lower ones.
const ROW_LANES: [i32; 3] = [0, 8, -8];

/// Smallest distance between the middles of two signs: the width of the frame.
const SIGN_SPACE: i32 = 36;

/// Half of the width of a sign.
const HALF_SIGN: i32 = 16;

/// How many blocks away from a door its signs can be. Only the first one touches
/// the door, and the others are used when it cannot hold more signs.
const SIGN_REACH: i32 = 4;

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

/// Everything that shows whether the button of a connection is down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Pieces of the line itself.
    pub lights: Vec<Light>,
    /// Sign on the wall beside the door: a square without an axis. There is none
    /// if no wall near the door is free.
    pub sign: Option<Light>,
}

/// Place for a sign on a block of wall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Slot {
    /// Distance to the middle of the block.
    column: i32,
    /// Distance from the floor to the lower edge.
    height: i32,
    /// Lane of the line that ends here.
    lane: i32,
}

/// A face, and the direction in which the line enters it.
type Step = (Face, Side);

/// Faces a line goes over, with the directions in which it leaves the middle of
/// each one.
type Route = BTreeMap<Face, BTreeSet<Side>>;

impl Level {
    /// The line of lights of every connection.
    ///
    /// A line ends under a sign beside the door. Without a free wall there it
    /// ends at the door, and without a way over the surfaces there is no line.
    ///
    /// shortcut: every call looks for every way again, which takes almost a second
    /// for 16 lines in a room of 60 x 60 blocks. Keep the lines that did not
    /// change if editing levels like that gets slow.
    #[must_use]
    pub fn lights(&self) -> BTreeMap<Connection, Line> {
        let mut signs: BTreeMap<Face, Vec<Slot>> = BTreeMap::new();
        let mut lines: BTreeMap<Connection, Line> = BTreeMap::new();
        let elements = self.elements();
        let covered: BTreeSet<Face> = elements
            .flat_map(|(face, element)| self.covered(face, element))
            .collect();
        let goo = self.goo();
        for connection in self.connections() {
            let Connection { from, to } = connection;
            let trace = self.trace(connection);
            if trace == Trace::Hidden {
                continue;
            }
            // The free slots of each wall, and how good the best one is.
            let mut free = BTreeMap::new();
            let mut goals = BTreeMap::new();
            for (face, (slots, distance)) in self.sign_places(to, &covered) {
                let taken = signs.get(&face).map_or(&[][..], Vec::as_slice);
                let slots: Vec<Slot> = slots
                    .into_iter()
                    .filter(|slot| {
                        taken.iter().all(|other| {
                            (slot.column - other.column).abs() >= SIGN_SPACE
                                || (slot.height - other.height).abs() >= SIGN_SPACE
                        })
                    })
                    .collect();
                if let Some(best) = slots.first() {
                    let row = ROW_LANES
                        .iter()
                        .position(|lane| best.lane == best.column + lane);
                    let row = row.map_or(0, |row| row as i32);
                    goals.insert((face, Side::Up), distance * 1000 + row * 100);
                    free.insert(face, slots);
                }
            }
            // The line of a small element has to begin right at it, and end there if it is not
            // in the middle.
            let mut ends = BTreeMap::new();
            for face in [from, to] {
                let Some(element) = self.element(face) else {
                    continue;
                };
                let shift = element.shift(face);
                let is_small = face == from && element.kind == ElementKind::PedestalButton;
                if is_small || (shift != [0; 3] && element.kind.is_activator()) {
                    ends.insert(face, shift);
                }
            }
            let mut line = if let Some((face, route)) = self.route(from, &goals, &signs, &goo) {
                let slots = free.remove(&face).unwrap_or_default();
                let options = slots.into_iter().map(|slot| {
                    let line = pieces(&route, &ends, Some((face, slot)), slot.lane);
                    (slot, line)
                });
                let Some((slot, line)) = clearest(options, &lines) else {
                    continue;
                };
                signs.entry(face).or_default().push(slot);
                line
            } else {
                let faces = self.element(to).map(|element| self.covered(to, element));
                let faces = faces.unwrap_or_default().into_iter();
                let goals = faces.flat_map(|face| Side::ALL.map(|side| ((face, side), 0)));
                let goals = goals.collect();
                let Some((_, route)) = self.route(from, &goals, &signs, &goo) else {
                    continue;
                };
                let lanes = COLUMNS[0].into_iter();
                let options = lanes.map(|lane| ((), pieces(&route, &ends, None, lane)));
                let Some((_, line)) = clearest(options, &lines) else {
                    continue;
                };
                line
            };
            if trace == Trace::Sign {
                line.lights.clear();
            }
            lines.insert(connection, line);
        }
        lines
    }

    /// Walls near a door where signs can be, with their slots from the best to
    /// the worst, and how many blocks away from the door they are. `covered` are
    /// the faces that are not free.
    fn sign_places(&self, to: Face, covered: &BTreeSet<Face>) -> BTreeMap<Face, (Vec<Slot>, i32)> {
        // Where one stands in front of the door, and the way to it from there.
        let fronts = match self.element(to) {
            Some(element) if element.kind == ElementKind::Door => {
                let ahead = self.door_facing(to.cell, element.facing).side();
                let sides = [ahead, ahead.opposite()];
                sides
                    .map(|side| (to.cell.neighbor(side), side.opposite()))
                    .to_vec()
            }
            // One sees from afar whether these are open or move.
            Some(element)
                if matches!(
                    element.kind,
                    ElementKind::Stairs
                        | ElementKind::Incinerator
                        | ElementKind::Platform
                        | ElementKind::Lift
                        | ElementKind::Panel
                        | ElementKind::Pillar
                        | ElementKind::CubeDropper
                        | ElementKind::AngledPanel
                        | ElementKind::RocketTurret
                        | ElementKind::Countdown
                        | ElementKind::EmancipationGrid
                ) || element.kind.is_portal() =>
            {
                return BTreeMap::new();
            }
            _ => vec![(to.cell, to.side)],
        };
        let buttons = self.buttons(to).count();
        let mut places = BTreeMap::new();
        for (front, towards) in fronts {
            let across = Side::ALL.into_iter().filter(|side| {
                !matches!(side, Side::Up | Side::Down)
                    && *side != towards
                    && *side != towards.opposite()
            });
            let walls = across.filter(|_| self.is_open(front)).map(|side| {
                let beside = front.neighbor(side);
                // The wall the door is in, or the one of a narrow corridor.
                if self.is_open(beside) {
                    let face = Face {
                        cell: beside,
                        side: towards,
                    };
                    (face, side)
                } else {
                    (Face { cell: front, side }, towards.opposite())
                }
            });
            let is_free = |face: &Face| self.has_face(*face) && !covered.contains(face);
            let walls: Vec<_> = walls.filter(|(face, _)| is_free(face)).collect();
            // More rows only if the blocks that touch the door need them.
            let columns = COLUMNS[0].len() * walls.len().max(1);
            let rows = ROWS[buttons.div_ceil(columns).clamp(1, ROWS.len()) - 1];
            for (mut face, away) in walls {
                let columns = COLUMNS[usize::from(away.normal()[axis_of(away)] < 0)];
                let slots = rows.iter().zip(ROW_LANES).flat_map(|(height, lane)| {
                    columns.map(|column| Slot {
                        column,
                        height: *height,
                        lane: column + lane,
                    })
                });
                let slots: Vec<Slot> = slots.collect();
                for distance in 0..SIGN_REACH {
                    if !is_free(&face) {
                        break;
                    }
                    places.insert(face, (slots.clone(), distance));
                    face.cell = face.cell.neighbor(away);
                }
            }
        }
        places
    }

    /// Finds the shortest way to one of the goals, given with their extra cost.
    /// Returns the face it reached and the way there.
    fn route(
        &self,
        from: Face,
        goals: &BTreeMap<Step, i32>,
        signs: &BTreeMap<Face, Vec<Slot>>,
        goo: &BTreeMap<Cell, bool>,
    ) -> Option<(Face, Route)> {
        let mut best: BTreeMap<Step, i32> = BTreeMap::new();
        let mut previous: BTreeMap<Step, Step> = BTreeMap::new();
        let mut queue = BinaryHeap::new();
        // A large element has several faces, and the line may leave from any of them.
        let starts = self
            .element(from)
            .map(|element| self.covered(from, element));
        let starts = starts.unwrap_or_default();
        for face in &starts {
            for side in Side::ALL.into_iter().filter(|side| along(*face, *side)) {
                best.insert((*face, side), 0);
                queue.push(Reverse((0, (*face, side))));
            }
        }
        let mut reached = None;
        while let Some(Reverse((cost, step))) = queue.pop() {
            if goals.contains_key(&step) {
                reached = Some(step);
                break;
            }
            if best.get(&step).is_some_and(|best| *best < cost) {
                continue;
            }
            let (face, entered) = step;
            for leaving in Side::ALL.into_iter().filter(|side| along(face, *side)) {
                // Going back over the same way is never shorter.
                if leaving == entered.opposite() && !starts.contains(&face) {
                    continue;
                }
                let next = self.across(face, leaving);
                let entering = match goals.get(&next) {
                    Some(extra) => 10 + extra,
                    None if signs.contains_key(&next.0) => continue,
                    // Nobody would see it there.
                    None if goo.contains_key(&next.0.cell) => continue,
                    None => match self.light_cost(next.0) {
                        Some(cost) => cost,
                        None => continue,
                    },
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
        let mut arms = Route::from([(from, BTreeSet::new())]);
        let mut current = reached;
        while let Some(step) = current {
            current = previous.get(&step).copied();
            if let Some((face, _)) = current {
                // Some faces are openings, so the line stops before.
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
        // A hatch is an opening too, so its line begins at the edge.
        arms.retain(|face, _| !self.is_opening(*face));
        reached.map(|(face, _)| (face, arms))
    }

    /// Tells whether the middle of a face can hold lights.
    fn has_floor_for_lights(&self, face: Face) -> bool {
        let is_opening = |element: Element| {
            matches!(
                element.kind,
                ElementKind::Exit
                    | ElementKind::Lift
                    | ElementKind::Panel
                    | ElementKind::Pillar
                    | ElementKind::CubeDropper
                    | ElementKind::AngledPanel
                    | ElementKind::RocketTurret
            ) || element.kind.is_portal()
        };
        !self.element(face).is_some_and(is_opening) && !self.is_opening(face)
    }

    /// Cost of taking a line over a face, or `None` if something is in the way.
    fn light_cost(&self, face: Face) -> Option<i32> {
        if self.is_opening(face) {
            return None;
        }
        let place = match face.side {
            Side::Down => 10,
            Side::Up => 20,
            _ => 13,
        };
        match self.element(face).map(|element| element.kind) {
            None
            | Some(
                ElementKind::Start
                | ElementKind::Cube
                | ElementKind::Turret
                | ElementKind::SecurityCamera
                | ElementKind::Glass
                | ElementKind::Grate
                | ElementKind::HoledConcrete
                | ElementKind::HoledMetal,
            ) => Some(place),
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

/// Chooses the line that runs the least over the ones already there. The first
/// one wins if there are several.
fn clearest<T>(
    options: impl Iterator<Item = (T, Line)>,
    others: &BTreeMap<Connection, Line>,
) -> Option<(T, Line)> {
    options.min_by_key(|(_, line)| {
        let others = others.values().flat_map(|other| &other.lights);
        others
            .flat_map(|other| line.lights.iter().map(|light| covered(light, other)))
            .sum::<i32>()
    })
}

/// Length two pieces have in common if they run over each other.
fn covered(a: &Light, b: &Light) -> i32 {
    // Lines that only cross do not count.
    let Some(along) = a.axis.filter(|_| a.axis == b.axis && a.side == b.side) else {
        return 0;
    };
    let common = [0, 1, 2].map(|axis| a.max[axis].min(b.max[axis]) - a.min[axis].max(b.min[axis]));
    let flat = axis_of(a.side);
    let over = (0..3).all(|axis| common[axis] > 0 || axis == flat && common[axis] == 0);
    if over { common[along] } else { 0 }
}

/// Turns the directions on each face into pieces, as long as a section allows.
/// `ends` are the faces where the line begins or ends right at an element instead of in its
/// lane, with how far from the middle each one is. `sign_at` is where the sign goes.
fn pieces(
    arms: &Route,
    ends: &BTreeMap<Face, [i32; 3]>,
    sign_at: Option<(Face, Slot)>,
    lane: i32,
) -> Line {
    let mut corners = Vec::new();
    let mut sign = None;
    // Ends of the straight pieces, by side, axis and smallest corner on the
    // other two axes. The value on the axis itself is left as zero.
    let mut lines: BTreeMap<(Side, usize, [i32; 3]), Vec<[i32; 2]>> = BTreeMap::new();
    for (face, arms) in arms {
        let slot = sign_at
            .filter(|(place, _)| place == face)
            .map(|(_, slot)| slot);
        let start = [face.cell.x, face.cell.y, face.cell.z].map(|block| block * BLOCK_SIZE);
        // Four units off the middle, so the dots of all pieces are in step.
        let mut middle = start.map(|start| start + BLOCK_SIZE / 2 + HALF_WIDTH + lane);
        let flat = axis_of(face.side);
        let mut min = middle.map(|middle| middle - HALF_WIDTH);
        min[flat] = start[flat] + face.side.normal()[flat].max(0) * BLOCK_SIZE;
        // Goes from the element to the lane before anything else.
        let shift = ends.get(face).copied().filter(|_| slot.is_none());
        let shift = shift.filter(|shift| lane != 0 || *shift != [0; 3]);
        let aside = arms.first().zip(shift);
        if let Some((arm, shift)) = aside {
            let axis = axis_of(*arm);
            middle[axis] += shift[axis] - lane;
            min[axis] += shift[axis] - lane;
            let across = 3 - flat - axis;
            let lane = start[across] + BLOCK_SIZE / 2 + lane;
            let from = start[across] + BLOCK_SIZE / 2 + shift[across];
            let mut line = min;
            line[across] = 0;
            let ends = if lane > from {
                [from, lane]
            } else {
                [lane + 2 * HALF_WIDTH, from + 2 * HALF_WIDTH]
            };
            if lane != from {
                let key = (face.side, across, line);
                lines.entry(key).or_default().push(ends);
            }
        }
        let straight = arms.len() == 2 && arms.iter().all(|arm| arms.contains(&arm.opposite()));
        for arm in arms {
            let axis = axis_of(*arm);
            let ends = if let Some(slot) = slot {
                // From the floor to the sign.
                [start[axis], start[axis] + slot.height]
            } else if straight {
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
        if let Some(slot) = slot {
            let mut min = middle.map(|middle| middle - lane + slot.column - HALF_SIGN);
            min[2] = start[2] + slot.height;
            let mut max = min.map(|min| min + 2 * HALF_SIGN);
            min[flat] = start[flat] + face.side.normal()[flat].max(0) * BLOCK_SIZE;
            max[flat] = min[flat];
            sign = Some(Light {
                side: face.side,
                min,
                max,
                axis: None,
            });
        }
        if aside.is_some() || arms.len() > 1 && !straight {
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
    Line {
        lights: corners,
        sign,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

    /// Shorthand for a connection.
    fn line(from: Face, to: Face) -> Connection {
        Connection { from, to }
    }

    #[test]
    fn a_line_turns_once_and_ends_at_a_sign() {
        let (level, button, exit) = level();
        let Line { lights, sign } = &level.lights()[&line(button, exit)];
        // Two straight pieces, the corner between them, and the way up.
        assert_eq!(lights.len(), 4, "{lights:?}");
        assert_eq!(
            lights.iter().filter(|light| light.axis.is_none()).count(),
            1
        );
        // On the wall of the exit, 92 units away from its middle.
        let expected = Light {
            side: Side::East,
            min: [768, 448 - 92 - 16, 64],
            max: [768, 448 - 92 + 16, 96],
            axis: None,
        };
        assert_eq!(*sign, Some(expected));
        assert!(
            lights
                .iter()
                .any(|light| light.min == [768, 352, 0] && light.max == [768, 360, 64])
        );
        for light in lights {
            if let Some(axis) = light.axis {
                // The dots repeat every eight units.
                assert_eq!((light.max[axis] - light.min[axis]) % 8, 0);
            }
        }
    }

    #[test]
    fn the_line_of_a_pedestal_begins_at_it() {
        let (mut level, button, exit) = level();
        for aside in [
            None,
            Some(Facing::East),
            Some(Facing::North),
            Some(Facing::West),
            Some(Facing::South),
        ] {
            let element = Element {
                aside,
                ..Element::new(ElementKind::PedestalButton, Facing::East)
            };
            level.set_element(button, Some(element));
            let lights = &level.lights()[&line(button, exit)].lights;
            // Where the button is, and nothing missing between it and the lane.
            let [dx, dy, _] = element.shift(button);
            let middle = [2 * 128 + 64 + dx, 128 + 64 + dy];
            let has = |x, y| {
                lights.iter().any(|light| {
                    let inside = |axis: usize, at| light.min[axis] <= at && at < light.max[axis];
                    light.side == Side::Down && inside(0, x) && inside(1, y)
                })
            };
            assert!(has(middle[0], middle[1]), "{lights:?}");
            let step = |x, y| [(8, 0), (-8, 0), (0, 8), (0, -8)].map(|(dx, dy)| (x + dx, y + dy));
            let around = step(middle[0], middle[1]);
            let around = around.iter().filter(|(x, y)| has(*x, *y));
            assert_eq!(around.count(), 1, "{aside:?} {lights:?}");
        }
        // The line can be left out, with or without the sign.
        for (trace, has_sign) in [(Trace::Sign, Some(true)), (Trace::Hidden, None)] {
            let mut element = level.element(exit).unwrap();
            element.trace = trace;
            level.set_element(exit, Some(element));
            let lines = level.lights();
            let line = lines.get(&line(button, exit));
            assert!(line.is_none_or(|line| line.lights.is_empty()));
            assert_eq!(line.map(|line| line.sign.is_some()), has_sign);
        }
    }

    #[test]
    fn lines_go_around_what_is_in_the_way_and_over_steps() {
        let (mut level, button, exit) = level();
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
        let lights = &level.lights()[&line(button, exit)].lights;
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
    fn lines_end_at_the_edge_of_the_stairs() {
        let (mut level, button, _) = level();
        let stairs = Face {
            cell: Cell::new(4, 0, 0),
            side: Side::Down,
        };
        let element = Element::new(ElementKind::Stairs, Facing::North);
        assert!(level.place(stairs, element));
        assert!(level.toggle_connection(button, stairs));
        let Line { lights, sign } = &level.lights()[&line(button, stairs)];
        assert_eq!(*sign, None);
        assert!(!lights.is_empty());
        // The floor of both blocks moves away.
        for light in lights {
            assert!(
                light.max[0] <= 4 * 128 || light.min[1] >= 2 * 128,
                "{light:?}"
            );
        }
    }

    #[test]
    fn every_sign_is_on_a_block_that_touches_the_door() {
        // The room of the exit, with as many buttons as a door accepts.
        let mut level = Level::room("test", [8, 8, 3]);
        let exit = Face {
            cell: Cell::new(7, 3, 0),
            side: Side::East,
        };
        level.set_element(exit, Some(Element::new(ElementKind::Exit, Facing::East)));
        for index in 0..16 {
            let button = Face {
                cell: Cell::new(1 + index / 8, index % 8, 0),
                side: Side::Down,
            };
            let element = Element::new(ElementKind::FloorButton, Facing::East);
            level.set_element(button, Some(element));
            assert!(level.toggle_connection(button, exit));

            let lines = level.lights();
            let signs: Vec<Light> = lines.values().filter_map(|line| line.sign).collect();
            assert_eq!(signs.len(), index as usize + 1);
            for (index, a) in signs.iter().enumerate() {
                assert_eq!(a.side, Side::East);
                assert!(a.min[1] >= 2 * 128 && a.max[1] <= 5 * 128, "{a:?}");
                for b in &signs[index + 1..] {
                    let apart = (0..3).any(|axis| (a.min[axis] - b.min[axis]).abs() >= SIGN_SPACE);
                    assert!(apart, "{a:?} {b:?}");
                }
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
        let lights = &level.lights()[&line(button, exit)].lights;
        // Only the ones along the floor of the corridor.
        let ends: Vec<_> = lights
            .iter()
            .filter(|light| light.side == Side::Down && light.axis == Some(0))
            .map(|light| light.max[0] / BLOCK_SIZE)
            .collect();
        assert_eq!(ends, [7, 15, 23, 31, 39, 39]);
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
        for a in &lights[&line(first, exit)].lights {
            for b in &lights[&line(second, exit)].lights {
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
