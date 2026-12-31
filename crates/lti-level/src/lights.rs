//! Lines of lights that go from each button to what it opens.
//!
//! They run over floors, walls and ceilings, and end under a sign beside the
//! door. Each connection has its own line, and each line its own lane, so they
//! can go side by side without covering each other.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use crate::element::{ElementKind, Trace};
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

/// How far from its best lane a line can go so that it does not run over another one, from
/// the best to the worst.
const ASIDE: [i32; 7] = [0, 16, -16, 32, -32, 48, -48];

/// The last lane of a block.
const LAST_LANE: i32 = BLOCK_SIZE / 2 - 2 * HALF_WIDTH;

/// Extra cost of a way that ends at a grid without touching the side of a post. The
/// others may take a few blocks more.
const NOT_BESIDE_POST: i32 = 60;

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

/// Plate with some dots, as in the original maps. Every plate of what gives the order has as
/// many, so one can tell what it is connected to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plate {
    /// The square it takes, without an axis.
    pub place: Light,
    /// Where the upper side of its picture is.
    pub up: Side,
    /// How many dots it has, from one to [`MAX_DOTS`].
    pub dots: u8,
}

/// Most dots a plate of the game has.
pub const MAX_DOTS: u8 = 4;

/// Everything that shows whether the button of a connection is down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Pieces of the line itself.
    pub lights: Vec<Light>,
    /// Sign on the wall beside the door: a square without an axis. There is none
    /// if no wall near the door is free.
    pub sign: Option<Light>,
    /// Plates at its ends. With a line, there is only one, where it gets to something that
    /// is not a door. There is none where it does not fit.
    pub plates: Vec<Plate>,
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

impl Slot {
    /// Place for a plate right under the sign.
    fn under(self) -> Self {
        Self {
            height: self.height - 40,
            ..self
        }
    }
}

/// A face, and the direction in which the line enters it.
type Step = (Face, Side);

/// Faces a line goes over, in order, with the directions in which it leaves the middle of
/// each one: first the way back, and then the way on.
type Route = Vec<(Face, Vec<Side>)>;

/// Where a line touches an element on one of its faces.
#[derive(Debug, Clone, Copy)]
struct End {
    /// Distance from the middle of the face to the one of the element.
    shift: [i32; 3],
    /// How far the element goes from its middle, along each axis.
    reach: [i32; 3],
    /// Whether a line can go on under it.
    is_over: bool,
}

impl End {
    /// Lane that points at the element, for lines that run across an axis.
    fn lane(&self, axis: usize) -> i32 {
        self.shift[axis].min(LAST_LANE)
    }
}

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
        // shortcut: the game has only plates with up to four dots, so a fifth button with
        // plates begins again at one. Use other pictures if levels need more.
        let mut dots: BTreeMap<Face, u8> = BTreeMap::new();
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
            // Only plates, without a line.
            let is_plain = trace == Trace::Sign;
            // The free slots of each wall, and how good the best one is.
            let mut free = BTreeMap::new();
            let mut goals = BTreeMap::new();
            for (face, (slots, distance)) in self.sign_places(to, &covered, is_plain) {
                let taken = signs.get(&face).map_or(&[][..], Vec::as_slice);
                let slots: Vec<Slot> = slots
                    .into_iter()
                    .filter(|slot| {
                        let under = is_plain.then(|| slot.under());
                        let mut parts = [*slot].into_iter().chain(under);
                        parts.all(|slot| {
                            taken.iter().all(|other| {
                                (slot.column - other.column).abs() >= SIGN_SPACE
                                    || (slot.height - other.height).abs() >= SIGN_SPACE
                            })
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
            let mut line = if let Some(route) = self.route(from, &goals, &signs, &goo) {
                let Some((face, _)) = route.last() else {
                    continue;
                };
                let slots = free.remove(face).unwrap_or_default();
                let start = self.end(from, route[0].0);
                let options = slots.into_iter().flat_map(|slot| {
                    let stop = Stop::Sign(slot);
                    lanes(&route, start, stop).map(move |lanes| (slot, stop, lanes))
                });
                let options = options
                    .map(|(slot, stop, lanes)| (slot, pieces(&route, start, stop, lanes, trace)));
                let Some((slot, line)) = clearest(options, &lines) else {
                    continue;
                };
                let taken = signs.entry(*face).or_default();
                taken.push(slot);
                if is_plain {
                    taken.push(slot.under());
                }
                line
            } else {
                let goals = self.touches(to);
                let Some(route) = self.route(from, &goals, &signs, &goo) else {
                    continue;
                };
                let Some((face, _)) = route.last() else {
                    continue;
                };
                let start = self.end(from, route[0].0);
                let end = self.end(to, *face);
                let line = |has_plate| {
                    let stop = Stop::Element(end, has_plate);
                    let options = lanes(&route, start, stop);
                    let options =
                        options.map(|lanes| ((), pieces(&route, start, stop, lanes, trace)));
                    clearest(options, &lines)
                };
                // Without room for another plate, the line goes all the way.
                let is_free = |line: &Line| {
                    let others = lines.values().flat_map(|line| &line.plates);
                    let mut others = others
                        .flat_map(|other| line.plates.iter().map(move |plate| (plate, other)));
                    !others.any(|(plate, other)| overlap(&plate.place, &other.place))
                };
                let with_plate = line(true).filter(|(_, line)| is_plain || is_free(line));
                let Some((_, line)) = with_plate.or_else(|| line(false)) else {
                    continue;
                };
                line
            };
            if is_plain {
                line.lights.clear();
            }
            // The first plate beside a button is enough for everything it is connected to.
            let old = lines.iter().filter(|(other, _)| other.from == from);
            let old: Vec<Plate> = old.flat_map(|(_, line)| line.plates.clone()).collect();
            if is_plain && !old.is_empty() && line.plates.len() > 1 {
                let same = |plate: &Plate| old.iter().any(|old| old.place == plate.place);
                line.plates.retain(|plate| !same(plate));
            }
            for plate in &mut line.plates {
                let next = dots.len() as u8 % MAX_DOTS + 1;
                plate.dots = *dots.entry(from).or_insert(next);
            }
            lines.insert(connection, line);
        }
        lines
    }

    /// Ways in which a line can get to an element without a sign, with their extra cost.
    fn touches(&self, to: Face) -> BTreeMap<Step, i32> {
        let Some(element) = self.element(to) else {
            return BTreeMap::new();
        };
        let faces = self.covered(to, element).into_iter();
        if element.kind != ElementKind::EmancipationGrid {
            let steps = faces.flat_map(|face| Side::ALL.map(|side| ((face, side), 0)));
            return steps.collect();
        }
        let [across, next] = element.weave(to);
        let steps = faces.flat_map(|face| {
            let is_post = axis_of(face.side) == axis_of(across);
            Side::ALL.map(|side| {
                let is_beside = is_post && axis_of(side) != axis_of(next);
                ((face, side), if is_beside { 0 } else { NOT_BESIDE_POST })
            })
        });
        steps.collect()
    }

    /// Where lines touch an element on one of the faces it covers.
    fn end(&self, place: Face, face: Face) -> End {
        let half = BLOCK_SIZE / 2;
        let mut end = End {
            shift: [0; 3],
            reach: [half; 3],
            is_over: false,
        };
        let Some(element) = self.element(place) else {
            return end;
        };
        // The dots of all pieces stay in step.
        end.shift = element.shift(place).map(|part| part / 8 * 8);
        match element.kind {
            ElementKind::FloorButton | ElementKind::Door => end.is_over = true,
            ElementKind::BallCatcher => (end.reach, end.is_over) = ([48; 3], true),
            ElementKind::PedestalButton => (end.reach, end.is_over) = ([16; 3], true),
            // Its long side lies along the wall.
            ElementKind::Countdown => (end.reach, end.is_over) = ([48, 48, 16], true),
            // Its posts, on the walls.
            ElementKind::EmancipationGrid => {
                let [_, next] = element.weave(place);
                end.reach = [16; 3];
                end.reach[axis_of(next)] = half;
                end.is_over = true;
            }
            ElementKind::CubeDropper => end.reach = [56; 3],
            // The tube in the middle of its four blocks.
            ElementKind::Incinerator => {
                let at = |cell: Cell| [cell.x, cell.y, cell.z];
                let floors = element.floors(place).into_iter();
                let aside = floors
                    .map(|floor| [0, 1, 2].map(|axis| at(floor.cell)[axis] - at(face.cell)[axis]));
                let sum = aside.fold([0; 3], |sum, aside| {
                    [0, 1, 2].map(|axis| sum[axis] + aside[axis])
                });
                end.shift = sum.map(|part| part.signum() * half);
                end.reach = [72; 3];
            }
            // What sends its beam is over the middle.
            ElementKind::Platform => {
                end.shift[2] = 32;
                (end.reach, end.is_over) = ([16; 3], true);
            }
            kind if kind.is_portal() => {
                end.reach = [40; 3];
                end.reach[axis_of(element.top(place))] = half;
            }
            // These take the whole face.
            _ => {}
        }
        end
    }

    /// Walls near a door where signs can be, with their slots from the best to
    /// the worst, and how many blocks away from the door they are. `covered` are
    /// the faces that are not free. `is_single` asks for only one row, which has room for
    /// plates under it.
    fn sign_places(
        &self,
        to: Face,
        covered: &BTreeSet<Face>,
        is_single: bool,
    ) -> BTreeMap<Face, (Vec<Slot>, i32)> {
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
                        | ElementKind::FlipPanel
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
            let rows = if is_single {
                ROWS[0]
            } else {
                ROWS[buttons.div_ceil(columns).clamp(1, ROWS.len()) - 1]
            };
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
    /// Returns the way there.
    fn route(
        &self,
        from: Face,
        goals: &BTreeMap<Step, i32>,
        signs: &BTreeMap<Face, Vec<Slot>>,
        goo: &BTreeMap<Cell, bool>,
    ) -> Option<Route> {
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
        let mut current = reached?;
        let mut route = vec![(current.0, vec![current.1.opposite()])];
        while let Some(before) = previous.get(&current) {
            let (face, entered) = *before;
            let back = previous.contains_key(before).then(|| entered.opposite());
            let on = Side::ALL
                .into_iter()
                .find(|side| along(face, *side) && self.across(face, *side) == current);
            let arms = back.into_iter().chain(on).collect();
            route.push((face, arms));
            current = *before;
        }
        route.reverse();
        // It has to go somewhere.
        (route.len() > 1).then_some(route)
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
    let mut best = None;
    for (tag, line) in options {
        let lights = others.values().flat_map(|other| &other.lights);
        let cost = lights
            .flat_map(|other| line.lights.iter().map(|light| covered(light, other)))
            .sum::<i32>();
        // Plates cover what is under them, too.
        let squares = |line: &'_ Line| -> Vec<Light> {
            line.plates.iter().map(|plate| plate.place).collect()
        };
        let mine = squares(&line);
        let hidden = others.values().flat_map(|other| {
            let theirs = squares(other).into_iter();
            let both = theirs.chain(other.lights.iter().copied());
            both.filter(|other| mine.iter().any(|plate| overlap(plate, other)))
                .collect::<Vec<_>>()
        });
        let cost = cost + hidden.count() as i32 * BLOCK_SIZE;
        if best.as_ref().is_none_or(|(least, _)| cost < *least) {
            best = Some((cost, (tag, line)));
        }
        if cost == 0 {
            break;
        }
    }
    best.map(|(_, option)| option)
}

/// Tells whether two pieces have an area in common.
fn overlap(a: &Light, b: &Light) -> bool {
    let flat = axis_of(a.side);
    a.side == b.side
        && (0..3).all(|axis| {
            let common = a.max[axis].min(b.max[axis]) - a.min[axis].max(b.min[axis]);
            common > 0 || axis == flat && common == 0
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

/// What is at the end of a line.
#[derive(Debug, Clone, Copy)]
enum Stop {
    /// The last face has a sign.
    Sign(Slot),
    /// The last face has what the line turns on, with or without a plate.
    Element(End, bool),
}

/// Axis that a line which leaves a face in some direction runs across.
fn cross_axis(face: Face, arm: Side) -> usize {
    3 - axis_of(face.side) - axis_of(arm)
}

/// Lanes a line can take, from the best to the worst: for each axis, how far from the middle
/// of the blocks the pieces that run across it are. A line keeps its lanes from face to face,
/// also up the walls, and a turn changes the axis. So the way out of the first element and
/// the way into the last one can both have the lane that points at the middle.
fn lanes(route: &Route, start: End, stop: Stop) -> impl Iterator<Item = [i32; 3]> + use<> {
    let axis = |place: Option<&(Face, Vec<Side>)>| {
        let (face, arms) = place?;
        arms.first().map(|arm| cross_axis(*face, *arm))
    };
    let mut best = [0; 3];
    if let Some(axis) = axis(route.first()) {
        best[axis] = start.lane(axis);
    }
    let mut fixed = None;
    if let Some(axis) = axis(route.last()) {
        best[axis] = match stop {
            Stop::Sign(slot) => {
                fixed = Some(axis);
                slot.lane
            }
            Stop::Element(end, _) => end.lane(axis),
        };
    }
    let options = ASIDE.into_iter().flat_map(|x| {
        let rest = ASIDE.into_iter();
        rest.flat_map(move |y| ASIDE.map(|z| [x, y, z]))
    });
    let mut options: Vec<[i32; 3]> = options
        .filter(|aside| fixed.is_none_or(|axis| aside[axis] == 0))
        .map(|aside| [0, 1, 2].map(|axis| best[axis] + aside[axis]))
        .filter(|lanes| {
            let is_inside = |lane: &i32| (-BLOCK_SIZE / 2..=LAST_LANE).contains(lane);
            lanes.iter().all(is_inside)
        })
        .collect();
    options.sort_by_key(|lanes| {
        let away = [0, 1, 2].map(|axis| (lanes[axis] - best[axis]).abs());
        away.iter().sum::<i32>()
    });
    options.into_iter()
}

/// Plate right beside an element at one end of a line, given by the face of the element and
/// by the next one of the line, with the ways between them. `lane` is the one of the line
/// there. There is none if `other`, what is on the next face, leaves no room for it.
fn plate(
    (face, mut arm): (Face, Side),
    (next, back): (Face, Side),
    end: End,
    lane: i32,
    other: Option<End>,
) -> Option<Plate> {
    let half = BLOCK_SIZE / 2;
    let size = 2 * HALF_SIGN;
    let ahead = |arm: Side, at: [i32; 3]| {
        let axis = axis_of(arm);
        at[axis] * arm.normal()[axis]
    };
    let mut near = ahead(arm, end.shift) + end.reach[axis_of(arm)];
    let mut place = face;
    let mut inside = None;
    if near + size > half {
        // It goes on over the edge, or begins there if there is a corner.
        let is_flat = next.side == face.side && next.cell == face.cell.neighbor(arm);
        let taken = if is_flat { near + size - half } else { size };
        inside = Some(taken);
        if !is_flat {
            (place, near) = (next, half - size);
            arm = back;
        }
    }
    if let (Some(taken), Some(other)) = (inside, other) {
        let free = half - ahead(back, other.shift) - other.reach[axis_of(back)];
        if free < taken {
            return None;
        }
    }
    let axis = axis_of(arm);
    let across = cross_axis(place, arm);
    let flat = axis_of(place.side);
    let middle = [place.cell.x, place.cell.y, place.cell.z].map(|block| block * BLOCK_SIZE + half);
    let mut min = middle;
    min[across] += lane + HALF_WIDTH - HALF_SIGN;
    min[axis] += if arm.normal()[axis] > 0 {
        near
    } else {
        -near - size
    };
    let mut max = min.map(|min| min + size);
    let height = middle[flat] + place.side.normal()[flat] * half;
    (min[flat], max[flat]) = (height, height);
    // On floors and ceilings, for who comes along the line.
    let up = match (place.side, place == face) {
        (Side::Up | Side::Down, true) => arm.opposite(),
        (Side::Up | Side::Down, false) => arm,
        _ => Side::Up,
    };
    Some(Plate {
        place: Light {
            side: place.side,
            min,
            max,
            axis: None,
        },
        up,
        dots: 1,
    })
}

/// Turns the directions on each face into pieces, as long as a section allows.
///
/// Where the line needs one lane at an element and has another one on the way, it steps
/// aside on the next face, or right at the element if it turns there.
fn pieces(route: &Route, start: End, stop: Stop, lanes: [i32; 3], trace: Trace) -> Line {
    let mut corners = Vec::new();
    let mut sign = None;
    // Ends of the straight pieces, by side, axis and smallest corner on the
    // other two axes. The value on the axis itself is left as zero.
    let mut lines: BTreeMap<(Side, usize, [i32; 3]), Vec<[i32; 2]>> = BTreeMap::new();

    let is_straight = |index: usize| {
        let arms = &route[index].1;
        arms.len() == 2 && arms.iter().all(|arm| arms.contains(&arm.opposite()))
    };
    let last = route.len() - 1;
    // The face where the line steps aside for each of its ends, if it has to.
    let step = |index: usize, beside: usize, end: Option<End>| {
        let (face, arms) = &route[index];
        let axis = cross_axis(*face, *arms.first()?);
        let is_off = end.is_some_and(|end| end.lane(axis) != lanes[axis]);
        is_off.then_some(if is_straight(beside) { beside } else { index })
    };
    let ending = match stop {
        Stop::Sign(_) => None,
        Stop::Element(end, _) => Some(end),
    };
    let first_step = step(0, 1, Some(start));
    let last_step = step(last, last - 1, ending)
        // One step on each face.
        .map(|place| {
            if first_step == Some(place) {
                last
            } else {
                place
            }
        });

    let mut plates = Vec::new();
    // What is at an end, seen from the other one.
    let end_plate = |index: usize, beside: usize, end: End, step: Option<usize>| {
        let (face, arms) = &route[index];
        let (next, next_arms) = &route[beside];
        let arm = *arms.first()?;
        // The start is behind the next face, and the end is after it.
        let back = if index == 0 {
            *next_arms.first()?
        } else {
            *next_arms.last()?
        };
        let across = cross_axis(*face, arm);
        let lane = if step == Some(index) {
            lanes[across]
        } else {
            end.lane(across)
        };
        let other = match beside {
            0 => Some(start),
            _ if beside == last => ending,
            _ => None,
        };
        plate((*face, arm), (*next, back), end, lane, other)
    };
    if let Stop::Element(end, true) = stop {
        plates.extend(end_plate(last, last - 1, end, last_step));
    }
    if trace == Trace::Sign {
        plates.extend(end_plate(0, 1, start, first_step));
    }

    for (index, (face, arms)) in route.iter().enumerate() {
        let origin = [face.cell.x, face.cell.y, face.cell.z].map(|block| block * BLOCK_SIZE);
        let flat = axis_of(face.side);
        let height = origin[flat] + face.side.normal()[flat].max(0) * BLOCK_SIZE;
        let middle = origin.map(|origin| origin + BLOCK_SIZE / 2);
        // Adds a straight piece in a lane.
        let mut add = |axis: usize, lane: i32, [from, to]: [i32; 2]| {
            let mut line = middle.map(|middle| middle + lane);
            (line[axis], line[flat]) = (0, height);
            let mut area = Light {
                side: face.side,
                min: line,
                max: line.map(|line| line + 2 * HALF_WIDTH),
                axis: Some(axis),
            };
            (area.min[axis], area.max[axis]) = (from, to);
            area.max[flat] = height;
            // It stops at the plate.
            let plate = plates.iter().find(|plate| overlap(&plate.place, &area));
            let parts = plate.map_or([[from, to], [to, to]], |plate| {
                [[from, plate.place.min[axis]], [plate.place.max[axis], to]]
            });
            let parts = parts.into_iter().filter(|[from, to]| from < to);
            let key = (face.side, axis, line);
            lines.entry(key).or_default().extend(parts);
        };
        // Square where the line turns, by its place on both axes of the face.
        let mut turn = |places: [i32; 3]| {
            let mut min = places;
            let mut max = places.map(|place| place + 2 * HALF_WIDTH);
            (min[flat], max[flat]) = (height, height);
            corners.push(Light {
                side: face.side,
                min,
                max,
                axis: None,
            });
        };
        let Some(arm) = arms.first() else {
            continue;
        };
        let (axis, across) = (axis_of(*arm), cross_axis(*face, *arm));
        let edges = [origin[axis], origin[axis] + BLOCK_SIZE];
        let end = match (index, ending) {
            (0, _) => Some(start),
            (index, Some(end)) if index == last => Some(end),
            _ => None,
        };
        // Lanes at the lower and at the higher edge of the face, and the place between them
        // where the line goes from one to the other.
        let mut ends = [lanes[across]; 2];
        let mut place = middle[axis];
        if let (Stop::Sign(slot), true) = (stop, index == last) {
            // From the floor to the sign.
            add(axis, slot.lane, [edges[0], edges[0] + slot.height]);
            let mut min = middle.map(|middle| middle + HALF_WIDTH + slot.column - HALF_SIGN);
            min[2] = origin[2] + slot.height;
            let mut max = min.map(|min| min + 2 * HALF_SIGN);
            (min[flat], max[flat]) = (height, height);
            sign = Some(Light {
                side: face.side,
                min,
                max,
                axis: None,
            });
            if trace == Trace::Sign {
                let lower = |mut corner: [i32; 3]| {
                    corner[2] += slot.under().height - slot.height;
                    corner
                };
                plates.push(Plate {
                    place: Light {
                        side: face.side,
                        min: lower(min),
                        max: lower(max),
                        axis: None,
                    },
                    up: Side::Up,
                    dots: 1,
                });
            }
            continue;
        } else if let Some(end) = end {
            let is_off = if index == 0 { first_step } else { last_step } == Some(index);
            // With a plate, and beside what is large, any lane is good.
            let has_plate = index > 0 && matches!(stop, Stop::Element(_, true));
            let steps_here = is_off && end.is_over && !has_plate;
            let lane = if is_off && !steps_here {
                lanes[across]
            } else {
                end.lane(across)
            };
            place += end.shift[axis];
            let is_up = arm.normal()[axis] > 0;
            if !steps_here {
                // Round things do not fill their square, so it goes a bit under them.
                let reach = end.reach[axis] - if end.is_over { 2 * HALF_WIDTH } else { 0 };
                let (before, after) = (place - reach, place + reach);
                let piece = if is_up {
                    [after, edges[1]]
                } else {
                    [edges[0], before]
                };
                add(axis, lane, piece);
                continue;
            }
            // From the middle of the element to the lane, and then away.
            ends = [lane; 2];
            ends[usize::from(is_up)] = lanes[across];
            let away = lanes[across];
            if is_up {
                add(axis, away, [place + 2 * HALF_WIDTH, edges[1]]);
            } else {
                add(axis, away, [edges[0], place]);
            }
        } else if is_straight(index) {
            for (step, end, beside) in [(first_step, Some(start), 0), (last_step, ending, last)] {
                if step == Some(index)
                    && let Some(end) = end
                {
                    // The way to the element.
                    let towards = arms[usize::from(beside == last)];
                    let is_up = towards.normal()[axis] > 0;
                    ends[usize::from(is_up)] = end.lane(across);
                }
            }
            if ends[0] == ends[1] {
                add(axis, ends[0], edges);
                continue;
            }
            add(axis, ends[0], [edges[0], place]);
            add(axis, ends[1], [place + 2 * HALF_WIDTH, edges[1]]);
        } else {
            // The lanes of both directions meet here.
            let corner = [0, 1, 2].map(|axis| middle[axis] + lanes[axis]);
            turn(corner);
            for arm in arms {
                let axis = axis_of(*arm);
                let lane = lanes[cross_axis(*face, *arm)];
                let piece = if arm.normal()[axis] > 0 {
                    [corner[axis] + 2 * HALF_WIDTH, origin[axis] + BLOCK_SIZE]
                } else {
                    [origin[axis], corner[axis]]
                };
                add(axis, lane, piece);
            }
            continue;
        }
        // The step aside, with its two corners.
        let mut at = middle;
        at[axis] = place;
        for lane in ends {
            at[across] = middle[across] + lane;
            turn(at);
        }
        let [low, high] = [ends[0].min(ends[1]), ends[0].max(ends[1])];
        let between = [low + 2 * HALF_WIDTH, high].map(|lane| middle[across] + lane);
        add(across, place - middle[axis], between);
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
        plates,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::Element;
    use crate::grid::Facing;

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
        let Line { lights, sign, .. } = &level.lights()[&line(button, exit)];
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
            // It touches the button on one side, and nothing is missing up to the lane.
            let [dx, dy, _] = element.shift(button);
            let middle = [2 * 128 + 64 + dx, 128 + 64 + dy];
            let has = |x, y| {
                lights.iter().any(|light| {
                    let inside = |axis: usize, at| light.min[axis] <= at && at < light.max[axis];
                    light.side == Side::Down && inside(0, x) && inside(1, y)
                })
            };
            let step =
                |x, y| [(12, 0), (-12, 0), (0, 12), (0, -12)].map(|(dx, dy)| (x + dx, y + dy));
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

    /// Tells whether two pieces touch.
    fn touch(a: &Light, b: &Light) -> bool {
        (0..3).all(|axis| a.min[axis] <= b.max[axis] && b.min[axis] <= a.max[axis])
    }

    #[test]
    fn every_line_goes_from_one_element_to_the_other() {
        let face = |x, y, z, side| Face {
            cell: Cell::new(x, y, z),
            side,
        };
        let starts = [face(1, 1, 0, Side::Down), face(3, 0, 1, Side::South)];
        let stops = [
            face(5, 5, 0, Side::Down),
            face(3, 4, 0, Side::Down),
            face(4, 6, 0, Side::North),
            face(4, 6, 1, Side::North),
            face(4, 3, 2, Side::Up),
        ];
        let mut count = 0;
        for (from, to) in starts
            .into_iter()
            .flat_map(|from| stops.map(|to| (from, to)))
        {
            let kinds = ElementKind::ALL.into_iter();
            let kinds = kinds.filter(|kind| kind.is_activator());
            let pairs = kinds.flat_map(|a| ElementKind::ALL.map(|b| (a, b)));
            for ((a, b), trace) in pairs
                .filter(|(_, b)| b.is_target())
                .flat_map(|pair| [Trace::Lights, Trace::Sign].map(|trace| (pair, trace)))
            {
                let mut level = Level::room("test", [8, 7, 3]);
                if !level.place(from, level.suited(from, a)) {
                    continue;
                }
                let target = Element {
                    trace,
                    ..level.suited(to, b)
                };
                // Also beside the middle, if it can be there.
                let places = level.places(to, target);
                for target in places.into_iter().chain([target]) {
                    let mut level = level.clone();
                    if !level.place(to, target) || !level.toggle_connection(from, to) {
                        continue;
                    }
                    let what = format!("{a:?} {from:?} {target:?} {to:?}");
                    let line = &level.lights()[&line(from, to)];
                    let is_door = b == ElementKind::Exit;
                    assert_eq!(line.sign.is_some(), is_door, "{what}");
                    if trace == Trace::Sign {
                        assert!(line.lights.is_empty());
                        assert!(line.plates.len() <= 2, "{what}");
                        assert!(line.plates.iter().all(|plate| plate.dots == 1));
                        continue;
                    }
                    count += 1;
                    // All the pieces are together, and the dots are in step.
                    let mut rest = line.lights.clone();
                    let end = line.sign.or(line.plates.first().map(|plate| plate.place));
                    let mut joined: Vec<Light> = end.or_else(|| rest.pop()).into_iter().collect();
                    while let Some(index) = rest
                        .iter()
                        .position(|light| joined.iter().any(|other| touch(light, other)))
                    {
                        joined.push(rest.swap_remove(index));
                    }
                    assert!(rest.is_empty(), "{what}: {line:?}");
                    for light in &line.lights {
                        assert!(light.min.iter().chain(&light.max).all(|part| part % 8 == 0));
                    }
                    assert!(line.plates.len() <= 1);
                }
            }
        }
        assert!(count > 100, "{count}");
    }

    #[test]
    fn plates_have_as_many_dots_at_both_ends() {
        let mut level = Level::room("test", [8, 8, 3]);
        let floor = |x, y| Face {
            cell: Cell::new(x, y, 0),
            side: Side::Down,
        };
        let buttons = [floor(1, 1), floor(1, 5)];
        let targets = [floor(4, 1), floor(4, 5)];
        for (kind, faces) in [
            (ElementKind::FloorButton, buttons),
            (ElementKind::Lift, targets),
        ] {
            for face in faces {
                let element = Element {
                    trace: Trace::Sign,
                    ..Element::new(kind, Facing::East)
                };
                assert!(level.place(face, element));
            }
        }
        for (from, to) in [(0, 0), (1, 0), (1, 1)] {
            assert!(level.toggle_connection(buttons[from], targets[to]));
        }
        let lines = level.lights();
        for (index, button) in buttons.into_iter().enumerate() {
            let mine = lines
                .iter()
                .filter(|(connection, _)| connection.from == button);
            let plates: Vec<Plate> = mine.flat_map(|(_, line)| line.plates.clone()).collect();
            assert!(
                plates
                    .iter()
                    .all(|plate| usize::from(plate.dots) == index + 1)
            );
        }
        let plates: Vec<Light> = lines
            .values()
            .flat_map(|line| line.plates.iter().map(|plate| plate.place))
            .collect();
        for (index, a) in plates.iter().enumerate() {
            assert!(
                plates[index + 1..].iter().all(|b| !overlap(a, b)),
                "{plates:?}"
            );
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
        let Line { lights, sign, .. } = &level.lights()[&line(button, stairs)];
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
