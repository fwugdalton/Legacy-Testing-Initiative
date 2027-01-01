//! Builds each element out of the pieces the original maps use.
//!
//! Portal has no single entity for a button or an elevator. The entities, sizes
//! and delays below were read from the original maps: `testchmb_a_02` for the
//! button, the door, the elevator and the dropper, `testchmb_a_08_advanced` for
//! the end of the level, `testchmb_a_07` for the pedestal, and `testchmb_a_10`
//! and `testchmb_a_13` for the pedestal button, and `testchmb_a_10` for the
//! emancipation grid. The launcher and the catcher of energy balls come from
//! `testchmb_a_04` and `testchmb_a_08`, the stairs from `testchmb_a_09`, and the
//! fixed portals from `testchmb_a_00` and `testchmb_a_01`, the platforms from
//! `testchmb_a_04`, and the lifts from `testchmb_a_03` and `testchmb_a_13`. The
//! observation rooms come from `testchmb_a_00` and `testchmb_a_02`.
//!
//! Positions are relative to the middle of the face, with X pointing where the
//! element looks. For elements on walls, X goes into the wall and zero is the
//! height of the floor.

use std::collections::{BTreeMap, BTreeSet};

use lti_level::{
    BLOCK_SIZE, Cell, CubeType, Element, ElementKind, Face, Facing, GOO_DEPTH, Hazard, Level,
    Light, MAX_BUTTONS, MAX_NUMBER, Side, Song, StartingGun, Surface,
};

use crate::brush::Brush;
use crate::export::{Ids, entity, prism, prism_with, side_node, side_points, solid, soundscape};
use crate::keyvalues::Node;
use crate::lights::{DIGITS, Sign, changing, first_frames};
use crate::material::{self, Covers};

/// Start of the name of every cube, so that one filter recognizes them all.
const CUBE: &str = "box";

/// Name of the filter that only lets cubes through.
const CUBE_FILTER: &str = "filter_boxes";

/// Name of the filter that only lets rockets through.
const ROCKET_FILTER: &str = "filter_rockets";

/// Start of the names of the turrets, which begins like the one of the cubes.
const TURRET: &str = "boxturret";

/// Names of the filters that tell cubes and turrets apart.
const APART_FILTERS: [&str; 2] = ["filter_cubes", "filter_turrets"];

/// Name of the filter that only lets energy balls through.
const BALL_FILTER: &str = "filter_balls";

/// Name of what the start of the level triggers when the player is in the chamber. Each
/// element that waits for it has one of its own.
const ENTERED: &str = "chamber_entered";

/// End of the name of the lights that go from a button to what it opens.
pub const LIGHTS: &str = "lights";

/// The two halves of every door.
const LEAVES: [&str; 2] = ["left", "right"];

/// Where a door keeps the buttons it waits for. Their number is the largest one
/// that [`Level::toggle_connection`] accepts.
const BRANCHES: [&str; MAX_BUTTONS] = [
    "Branch01", "Branch02", "Branch03", "Branch04", "Branch05", "Branch06", "Branch07", "Branch08",
    "Branch09", "Branch10", "Branch11", "Branch12", "Branch13", "Branch14", "Branch15", "Branch16",
];

/// Color and brightness of the lamps in elevators, from the original maps.
const LAMP: [(&str, &str); 4] = [
    ("_light", "183 204 218 60"),
    ("_lightHDR", "183 204 218 40"),
    ("_lightscaleHDR", "1"),
    ("_quadratic_attn", "1"),
];

/// Distance the exit elevator goes up. The shaft ends right above it.
const RIDE: i32 = 184;

/// Half of the wall around a door, by the corners of its pieces: distance to the
/// middle and height. The round frame of the door covers the inner edge.
const ARCH: [&[[i32; 2]]; 3] = [
    &[[44, 0], [64, 0], [64, 44]],
    &[[64, 44], [64, 92], [42, 92]],
    &[[42, 92], [64, 92], [64, 128], [0, 128], [0, 108]],
];

/// Number of steps of the stairs.
const STEPS: i32 = 8;

/// Length and height of a step. Together they go up one block in two.
const STEP: [i32; 2] = [32, 16];

/// How far below the floor the grate and the lamp in that pit are.
const PIT_DEPTHS: [i32; 2] = [112, 240];

/// Corners of the round parts of an incinerator, for a radius of 64.
const OCTAGON: [[i32; 2]; 8] = [
    [64, 27],
    [27, 64],
    [-27, 64],
    [-64, 27],
    [-64, -27],
    [-27, -64],
    [27, -64],
    [64, -27],
];

/// Signs with the number of a chamber, by number.
pub const CHAMBER_SIGNS: [&str; MAX_NUMBER as usize + 1] = [
    "models/props_animsigns/signage_num00.mdl",
    "models/props_animsigns/signage_num01.mdl",
    "models/props_animsigns/signage_num02.mdl",
    "models/props_animsigns/signage_num03.mdl",
    "models/props_animsigns/signage_num04.mdl",
    "models/props_animsigns/signage_num05.mdl",
    "models/props_animsigns/signage_num06.mdl",
    "models/props_animsigns/signage_num07.mdl",
    "models/props_animsigns/signage_num08.mdl",
    "models/props_animsigns/signage_num09.mdl",
    "models/props_animsigns/signage_num10.mdl",
    "models/props_animsigns/signage_num11.mdl",
    "models/props_animsigns/signage_num12.mdl",
    "models/props_animsigns/signage_num13.mdl",
    "models/props_animsigns/signage_num14.mdl",
    "models/props_animsigns/signage_num15.mdl",
    "models/props_animsigns/signage_num16.mdl",
    "models/props_animsigns/signage_num17.mdl",
    "models/props_animsigns/signage_num18.mdl",
    "models/props_animsigns/signage_num19.mdl",
];

/// Look of the sign of a chamber with its lamps on and all its pictures gray. In the
/// second one, the lamps are off and it is blank.
pub const CHAMBER_SIGN_SKIN: usize = 4;

/// What is along a side wall of an observation room: model, place and direction. The
/// place is how far it is from the window, from the wall and from the floor.
const FURNITURE: [(&str, [i32; 3], i32); 5] = [
    ("models/props/lab_desk02/lab_desk02.mdl", [88, 24, 38], 90),
    (
        "models/props/lab_monitor_pose01/lab_monitor_pose01.mdl",
        [66, 23, 80],
        -90,
    ),
    (
        "models/props/lab_monitor_pose01/lab_monitor_pose01.mdl",
        [114, 23, 80],
        -90,
    ),
    ("models/props_bts/bts_chair_static.mdl", [77, 58, 20], 135),
    ("models/props_bts/bts_chair_static.mdl", [40, 94, 20], 165),
];

/// How far the middle of the lamp of a large observation room is from its window.
const LAMP_PLACE: i32 = 104;

/// Radius of the hole of that lamp.
const LAMP_HOLE: i32 = 48;

/// Light of an observation room that shines through its window, for each size: how
/// bright it is without and with HDR, its pitch and its cone.
const WINDOW_LIGHTS: [(i32, i32, i32, i32); 3] = [
    (1500, 800, -27, 40),
    (1200, 1200, -27, 40),
    (1000, 800, -23, 30),
];

/// Keeps a light almost as bright from afar. It is what makes the ones of the observation
/// rooms reach the whole chamber without a glare around the window.
const EVEN_ATTENUATION: [(&str, i32); 3] = [
    ("_constant_attn", 200_000),
    ("_linear_attn", 0),
    ("_quadratic_attn", 1),
];

/// How the sign of a chamber flickers when it turns on: which look it has after how
/// many tenths of a second.
const FLICKER: [(usize, i32); 5] = [(4, 3), (3, 4), (4, 6), (3, 8), (4, 9)];

/// Tells whether an element turns on a picture.
type Shows = fn(Element) -> bool;

/// Pictures that turn on in the sign of a chamber: their place in its two rows of
/// five, their material, and the elements any of which turns them on. The sign has
/// none for the last two, so they take the places of the fountain and of the cake.
pub const ICONS: [(i32, &str, Shows); 8] = [
    (0, "SIGNAGE/SIGNAGE_OVERLAY_BOXDISPENSER", |element| {
        element.kind == ElementKind::CubeDropper
    }),
    (1, "SIGNAGE/SIGNAGE_OVERLAY_BOXHURT", has_cube),
    (2, "SIGNAGE/SIGNAGE_OVERLAY_ENERGYBALL", |element| {
        element.kind == ElementKind::BallLauncher
    }),
    (3, "SIGNAGE/SIGNAGE_OVERLAY_CATCHER", |element| {
        element.kind == ElementKind::BallCatcher
    }),
    (4, "SIGNAGE/SIGNAGE_OVERLAY_TOXIC", |element| {
        element.kind == ElementKind::Goo
    }),
    (7, "SIGNAGE/SIGNAGE_OVERLAY_TURRET", |element| {
        matches!(
            element.kind,
            ElementKind::Turret | ElementKind::RocketTurret
        )
    }),
    (8, "SIGNAGE/SIGNAGE_OVERLAY_INCINERATOR", |element| {
        element.kind == ElementKind::Incinerator
    }),
    (9, "SIGNAGE/SIGNAGE_OVERLAY_COMPANIONCUBE", |element| {
        has_cube(element) && element.cube == CubeType::Companion
    }),
];

/// Tells whether an element brings a cube to the level.
fn has_cube(element: Element) -> bool {
    matches!(element.kind, ElementKind::Cube | ElementKind::CubeDropper)
}

/// Where the pictures of the sign of a chamber are: the left of each column and the
/// bottom of each row, from the middle of the sign.
const ICON_PLACES: ([i32; 5], [i32; 2]) = ([-28, -13, 1, 16, 30], [-53, -67]);

/// Edge of each of those pictures.
const ICON_SIZE: i32 = 13;

/// Corridor between the elevator and the door of the chamber, by two corners. The door is
/// two blocks away from the elevator, at the end of a lower part.
const LOBBY: [[i32; 3]; 2] = [[64, -64, 0], [288, 64, 240]];

/// Radius of the sections of a piston: the one that carries something, the one that goes half
/// as far, and the one that does not move.
const PISTON: [i32; 3] = [12, 16, 20];

/// Height of the rings between them.
const COLLAR: i32 = 8;

/// Outline of the round parts of machines, with the twelve sides of the original pistons.
fn round(radius: i32) -> [[i32; 2]; 12] {
    let (less, more) = (radius / 2, radius * 7 / 8);
    let quarter = [[0, radius], [less, more], [more, less]];
    std::array::from_fn(|index| {
        let [x, y] = quarter[index % 3];
        match index / 3 {
            0 => [x, y],
            1 => [y, -x],
            2 => [-x, -y],
            _ => [-y, x],
        }
    })
}

/// A flat piece of wall that is part of an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    /// Corners in Source units. The outline is convex.
    pub corners: Vec<[i32; 3]>,
    /// Direction it faces.
    pub side: Side,
    /// What covers it, one of [`material::SURFACE_MATERIALS`] or
    /// [`material::EXTRA_MATERIALS`].
    pub material: &'static str,
}

/// What an element looks like, for showing it outside the game.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Look {
    /// Models of the game.
    pub models: Vec<Model>,
    /// Pieces of wall.
    pub panels: Vec<Panel>,
    /// Flat pictures.
    pub signs: Vec<Sign>,
    /// Bars around the glass of a window, by their two corners.
    pub bars: Vec<[[i32; 3]; 2]>,
    /// Glass of a window, lamp in a hole, or field of an emancipation grid that is part of the element.
    pub glass: Option<[[i32; 3]; 2]>,
}

/// A model that is part of an element, placed in the world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    /// Path inside the game.
    pub path: &'static str,
    /// Which set of textures to use.
    pub skin: usize,
    /// Position in Source units.
    pub origin: [i32; 3],
    /// Pitch, yaw and roll, in degrees.
    pub angles: [i32; 3],
}

/// Everything the elements of a level add to the map.
#[derive(Default)]
pub struct Parts {
    /// Boxes to dig out of the solid blocks, by their two corners, and what covers
    /// their sides.
    pub holes: Vec<([[i32; 3]; 2], Covers)>,
    /// Solids of the world that people can enter.
    pub liquids: Vec<Brush>,
    /// Entities.
    pub entities: Vec<Node>,
    /// What can be seen of those entities.
    look: Look,
}

/// Start of the names of the entities of each element.
pub fn names(level: &Level) -> BTreeMap<Face, String> {
    let faces = level.elements().enumerate();
    faces
        .map(|(index, (face, _))| (face, format!("e{index}")))
        .collect()
}

/// Builds every element of a level.
pub fn build(level: &Level, ids: &mut Ids) -> Parts {
    let mut parts = Parts::default();
    let names = names(level);
    for (face, element) in level.elements() {
        let element = level.settled(face, element);
        let others = level.buttons(face);
        let buttons: Vec<_> = others
            .map(|other| format!("{}_pressed", names[&other]))
            .collect();
        // Only one portal of each color can be open.
        let rivals = level.elements().filter(|(other, rival)| {
            element.kind.is_portal() && rival.kind == element.kind && *other != face
        });
        Builder {
            rivals: rivals
                .map(|(other, _)| format!("{}_portal", names[&other]))
                .collect(),
            ids: &mut *ids,
            parts: &mut parts,
            origin: origin(face, element),
            side: face.side,
            edge: element.top(face),
            reach: reach(level, face),
            yaw: yaw(face, element),
            wall: level.surface(face),
            tile: element.shift(face).map(|part| -part),
            tiles: tiles(level, face, element),
            weave: element.weave(face),
            active: level.starts_active(face),
            icons: icons(level),
            prefix: names[&face].clone(),
            music: level.music,
        }
        .element(element, level.starting_gun, &buttons);
    }
    goo(level, &mut parts, ids);
    glass_and_grates(level, &mut parts, ids);
    if level.elements().any(|(_, e)| needs_filter(e.kind)) {
        parts.entities.push(
            entity("filter_activator_name", [0; 3], ids)
                .with("targetname", CUBE_FILTER)
                .with("filtername", format_args!("{CUBE}*"))
                .with("Negated", "Allow entities that match criteria"),
        );
    }
    if level
        .elements()
        .any(|(_, e)| e.kind == ElementKind::Incinerator)
    {
        for (filter, name) in APART_FILTERS.into_iter().zip([CUBE, TURRET]) {
            parts.entities.push(
                entity("filter_activator_name", [0; 3], ids)
                    .with("targetname", filter)
                    .with("filtername", format_args!("{name}_*"))
                    .with("Negated", "Allow entities that match criteria"),
            );
        }
    }
    let has_balls = |kind| matches!(kind, ElementKind::BallLauncher | ElementKind::BallCatcher);
    if level.elements().any(|(_, e)| has_balls(e.kind)) {
        parts.entities.push(
            entity("filter_combineball_type", [0; 3], ids)
                .with("targetname", BALL_FILTER)
                .with("Negated", "Allow entities that match criteria")
                // The ones from launchers.
                .with("balltype", 3),
        );
    }
    parts
}

/// Pictures of the elements a level has.
fn icons(level: &Level) -> Vec<(i32, &'static str)> {
    let used = ICONS
        .into_iter()
        .filter(|(_, _, shows)| level.elements().any(|(_, element)| shows(element)));
    used.map(|(place, material, _)| (place, material)).collect()
}

/// Returns what one element looks like.
#[must_use]
pub fn look(level: &Level, face: Face, element: Element) -> Look {
    let mut parts = Parts::default();
    let element = level.settled(face, element);
    Builder {
        rivals: Vec::new(),
        ids: &mut Ids::default(),
        parts: &mut parts,
        origin: origin(face, element),
        side: face.side,
        edge: element.top(face),
        reach: reach(level, face),
        yaw: yaw(face, element),
        wall: level.surface(face),
        tile: element.shift(face).map(|part| -part),
        tiles: tiles(level, face, element),
        weave: element.weave(face),
        active: true,
        icons: icons(level),
        prefix: String::new(),
        music: None,
    }
    .element(element, StartingGun::None, &[]);
    parts.look
}

/// Middle of the field of an emancipation grid or of a wall with a hole in each of its
/// blocks, in Source units. The wall starts with its own block.
fn tiles(level: &Level, face: Face, element: Element) -> Vec<[i32; 3]> {
    let cells = match element.kind {
        ElementKind::EmancipationGrid => level.grid(face, element).unwrap_or_default(),
        kind if kind.is_holed() => std::iter::once(face.cell)
            .chain(element.blocks(face))
            .collect(),
        _ => return Vec::new(),
    };
    let shift = element.shift(face);
    let cells = cells.into_iter();
    let middle = |Cell { x, y, z }: Cell| {
        let cell = [x, y, z];
        [0, 1, 2].map(|axis| cell[axis] * BLOCK_SIZE + BLOCK_SIZE / 2 + shift[axis])
    };
    cells.map(middle).collect()
}

/// Joins the blocks side by side of a field: the middles of the first and of the last one of
/// each row that goes `across`.
fn rows(tiles: &[[i32; 3]], across: Side) -> Vec<[[i32; 3]; 2]> {
    let next = |at: [i32; 3], by: i32| {
        [0, 1, 2].map(|axis| at[axis] + across.normal()[axis] * by * BLOCK_SIZE)
    };
    let firsts = tiles.iter().filter(|at| !tiles.contains(&next(**at, -1)));
    let row = |first: &[i32; 3]| {
        let mut last = *first;
        while tiles.contains(&next(last, 1)) {
            last = next(last, 1);
        }
        [*first, last]
    };
    firsts.map(row).collect()
}

/// What one sees of a row of a laser field or of a force field, from [`rows`].
fn sheet(row: [[i32; 3]; 2], across: Side, next: Side, hazard: Hazard, ids: &mut Ids) -> Node {
    let is_flat = |axis: usize| across.normal()[axis] == 0 && next.normal()[axis] == 0;
    let half = |axis: usize| if is_flat(axis) { 1 } else { BLOCK_SIZE / 2 };
    let [first, last] = row;
    let min = [0, 1, 2].map(|axis| first[axis].min(last[axis]) - half(axis));
    let max = [0, 1, 2].map(|axis| first[axis].max(last[axis]) + half(axis));
    let brush = Brush::plain(min, max, material::NODRAW);
    let id = ids.next();
    let sides = Side::ALL.map(|side| {
        let points = side_points(&brush, side);
        let axis = side.normal().iter().position(|part| *part != 0);
        if !axis.is_some_and(is_flat) {
            return side_node(points, side, material::NODRAW, ids);
        }
        if hazard == Hazard::Force {
            return side_node(points, side, material::FORCE_FIELD, ids);
        }
        // The picture has 128 pixels and goes once from post to post. Up, it has a block.
        let along = |[x, y, z]: [i32; 3]| {
            let [a, b, c] = across.normal();
            a * x + b * y + c * z
        };
        let ends = [along(min), along(max)];
        let start = ends[0].min(ends[1]);
        let scale = f64::from((ends[1] - ends[0]).abs()) / 128.0;
        let shift = -f64::from(start) / scale;
        let axis =
            |[x, y, z]: [i32; 3], shift: f64, scale: f64| format!("[{x} {y} {z} {shift}] {scale}");
        side_node(points, side, material::LASER_FIELD, ids)
            .replace("uaxis", axis(across.normal(), shift, scale))
            .replace("vaxis", axis(next.normal(), 0.0, 1.0))
    });
    Node::new("solid").with("id", id).with_children(sides)
}

/// Distance from a face to the one across from it, in Source units.
fn reach(level: &Level, face: Face) -> i32 {
    let (from, to) = (face.cell, level.across_from(face).cell);
    let blocks = (from.x - to.x).abs() + (from.y - to.y).abs() + (from.z - to.z).abs();
    (blocks + 1) * BLOCK_SIZE
}

/// Tells whether the element reacts to cubes only.
const fn needs_filter(kind: ElementKind) -> bool {
    matches!(
        kind,
        ElementKind::FloorButton
            | ElementKind::CubeDropper
            | ElementKind::Goo
            | ElementKind::Incinerator
    )
}

/// Destroys the cube that touches a trigger.
fn destroy() -> Vec<(&'static str, String)> {
    vec![
        // The ones from a dropper ask for another one.
        output("OnStartTouch", "!activator", "FireUser1", 0),
        ("OnStartTouch", "!activator,Kill,,0.1,-1".to_owned()),
    ]
}

/// Creates solids that become part of the world, which is why they have no origin.
pub fn detail(solids: Vec<Node>, ids: &mut Ids) -> Node {
    Node::new("entity")
        .with("id", ids.next())
        .with("classname", "func_detail")
        .with_children(solids)
}

/// Glass or a grate on one side of a block or through its middle, in Source units.
pub struct Pane {
    /// Which of them it is.
    pub kind: ElementKind,
    /// Side of the block it is on, or one of the two it looks at.
    pub edge: Side,
    /// The part one sees through.
    pub middle: [[i32; 3]; 2],
    /// Bars around it, where it does not continue in the next block.
    pub frame: Vec<[[i32; 3]; 2]>,
}

/// Cuts a slice off one side of a box and returns it.
fn cut(area: &mut [[i32; 3]; 2], side: Side, thickness: i32) -> [[i32; 3]; 2] {
    let mut slice = *area;
    for (axis, direction) in side.normal().into_iter().enumerate() {
        if direction > 0 {
            area[1][axis] -= thickness;
            slice[0][axis] = area[1][axis];
        } else if direction < 0 {
            area[0][axis] += thickness;
            slice[1][axis] = area[0][axis];
        }
    }
    slice
}

/// Which glass or grate is where: the side it looks at, its block, and whether it is at
/// that side of the block instead of in the middle.
type Place = (ElementKind, Side, Cell, bool);

/// All the glass and the grates of a level. The ones side by side are joined, with one
/// frame around them, as in the original maps. Each list is one of those groups.
#[must_use]
pub fn panes(level: &Level) -> Vec<Vec<Pane>> {
    let elements = level
        .elements()
        .filter(|(_, e)| e.kind.is_pane() && !e.kind.is_holed());
    let mut all: BTreeSet<Place> = elements
        .flat_map(|(face, element)| {
            let is_aside = element.aside.is_some();
            // In the middle, both ways to look are the same.
            let edge = match element.edge(face) {
                Side::West if !is_aside => Side::East,
                Side::South if !is_aside => Side::North,
                Side::Down if !is_aside => Side::Up,
                edge => edge,
            };
            let blocks = element.blocks(face);
            blocks.map(move |cell| (element.kind, edge, cell, is_aside))
        })
        .collect();
    // Two of them do not fit in the same place.
    let glass = all.clone();
    all.retain(|(kind, edge, cell, is_aside)| {
        *kind == ElementKind::Glass
            || !glass.contains(&(ElementKind::Glass, *edge, *cell, *is_aside))
    });
    // Where the same glass or grate may continue.
    let around = |(kind, edge, cell, is_aside): Place| {
        Side::ALL
            .into_iter()
            .filter(move |side| *side != edge && *side != edge.opposite())
            .map(move |side| (side, (kind, edge, cell.neighbor(side), is_aside)))
    };
    let pane = |place: Place| {
        let (kind, edge, cell, is_aside) = place;
        let back = if is_aside { 0 } else { BLOCK_SIZE / 2 - 2 };
        let cell = [cell.x, cell.y, cell.z];
        let min = [0, 1, 2].map(|axis| cell[axis] * BLOCK_SIZE - edge.normal()[axis] * back);
        let mut middle = cut(&mut [min, min.map(|part| part + BLOCK_SIZE)], edge, 4);
        let ends = around(place).filter(|(_, next)| !all.contains(next));
        let frame = ends.map(|(side, _)| cut(&mut middle, side, 4)).collect();
        Pane {
            kind,
            edge,
            middle: cut(&mut middle, edge, 1),
            frame,
        }
    };
    let mut left = all.clone();
    let mut groups = Vec::new();
    while let Some(first) = left.pop_first() {
        let mut group = vec![first];
        let mut index = 0;
        while let Some(place) = group.get(index).copied() {
            group.extend(around(place).filter_map(|(_, next)| left.take(&next)));
            index += 1;
        }
        groups.push(group.into_iter().map(pane).collect());
    }
    groups
}

/// Builds the glass and the grates. Glass breaks when a rocket hits it, and only then:
/// turrets do not break the glass one hides behind.
fn glass_and_grates(level: &Level, parts: &mut Parts, ids: &mut Ids) {
    let mut fixed = Vec::new();
    let mut has_glass = false;
    for (index, group) in panes(level).into_iter().enumerate() {
        let (mut glass, mut near) = (Vec::new(), Vec::new());
        let middle = |[min, max]: [[i32; 3]; 2]| {
            [0, 1, 2].map(|axis: usize| i32::midpoint(min[axis], max[axis]))
        };
        let at = group.first().map_or([0; 3], |pane| middle(pane.middle));
        for pane in group {
            let [mut min, mut max] = pane.middle;
            let frame = pane.frame.into_iter();
            let frame = frame.map(|[min, max]| Brush::plain(min, max, material::PANE_FRAME));
            fixed.extend(frame.map(|brush| solid(&brush, ids)));
            let is_glass = pane.kind == ElementKind::Glass;
            let mut brush = Brush::plain(min, max, material::NODRAW);
            for (material, side) in brush.sides.iter_mut().zip(Side::ALL) {
                if side == pane.edge || side == pane.edge.opposite() {
                    *material = if is_glass {
                        material::GLASS
                    } else {
                        material::GRATE
                    };
                }
            }
            if !is_glass {
                fixed.push(solid(&brush, ids));
                continue;
            }
            glass.push(solid(&brush, ids));
            for (axis, part) in pane.edge.normal().into_iter().enumerate() {
                min[axis] -= 16 * part.abs();
                max[axis] += 16 * part.abs();
            }
            near.push(solid(&Brush::plain(min, max, material::TRIGGER), ids));
        }
        if glass.is_empty() {
            continue;
        }
        has_glass = true;
        let name = format!("window_{index}");
        let window = entity("func_breakable", at, ids)
            .with("targetname", &name)
            // Only breaks when it is told to.
            .with("spawnflags", 1)
            .with("material", 0)
            .with("health", 1)
            .with_children(glass);
        let hit = entity("trigger_once", at, ids)
            // Everything, because rockets are none of the other choices.
            .with("spawnflags", 64)
            .with("StartDisabled", 0)
            .with("filtername", ROCKET_FILTER)
            .with_children(near);
        // The rocket has to explode on the glass first, or it would fly through.
        let shatter = ("OnStartTouch", format!("{name},Break,,0.1,-1"));
        parts.entities.extend([window, connect(hit, [shatter])]);
    }
    if !fixed.is_empty() {
        parts.entities.push(detail(fixed, ids));
    }
    if has_glass {
        parts.entities.push(
            entity("filter_activator_class", [0; 3], ids)
                .with("targetname", ROCKET_FILTER)
                .with("filterclass", "rocket_turret_projectile")
                .with("Negated", 0),
        );
    }
}

/// Fills the pools of toxic goo, which kills people and destroys cubes.
fn goo(level: &Level, parts: &mut Parts, ids: &mut Ids) {
    let goo = level.goo();
    // Columns of goo with nothing but goo in them, in rows that go east: the first and last
    // ones of each row, by where the row is and how high it goes.
    let mut rows: BTreeMap<(i32, [i32; 2], bool), Vec<[i32; 2]>> = BTreeMap::new();
    let mut misty = BTreeSet::new();
    for (&cell, &is_surface) in &goo {
        if goo.contains_key(&cell.neighbor(Side::Up)) {
            continue;
        }
        let mut bottom = cell;
        while goo.contains_key(&bottom.neighbor(Side::Down)) {
            bottom = bottom.neighbor(Side::Down);
        }
        let row = (cell.y, [bottom.z, cell.z], is_surface);
        let columns = rows.entry(row).or_default();
        match columns.last_mut() {
            Some([_, last]) if *last + 1 == cell.x => *last = cell.x,
            _ => columns.push([cell.x; 2]),
        }
        // Mist over two by two blocks, which is its size.
        let Cell { x, y, z } = cell;
        let square = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| Cell::new(x + dx, y + dy, z));
        let mut square_cells = square.iter();
        if square_cells.all(|cell| goo.get(cell) == Some(&true) && !misty.contains(cell)) {
            misty.extend(square);
            let [x, y, z] = [x + 1, y + 1, z + 1].map(|block| block * BLOCK_SIZE);
            let mist = entity("info_particle_system", [x, y, z - GOO_DEPTH], ids)
                .with("angles", "0 0 0")
                .with("effect_name", "water_mist_256")
                .with("start_active", 1);
            parts.entities.push(mist);
        }
    }
    let (mut deadly, mut destroying) = (Vec::new(), Vec::new());
    for ((y, [bottom, top], is_surface), columns) in rows {
        for [west, east] in columns {
            let min = [west, y, bottom].map(|block| block * BLOCK_SIZE);
            let [east, north, ceiling] = [east + 1, y + 1, top + 1].map(|block| block * BLOCK_SIZE);
            let top = ceiling - if is_surface { GOO_DEPTH } else { 0 };
            let mut liquid = Brush::plain(min, [east, north, top], material::NODRAW);
            liquid.sides[4] = material::GOO;
            parts.liquids.push(liquid);
            // Cubes sink a little before they are destroyed.
            let sunk = top - if is_surface { 48 } else { 0 };
            for (height, solids) in [(top, &mut deadly), (sunk, &mut destroying)] {
                let area = Brush::plain(min, [east, north, height], material::TRIGGER);
                solids.push(solid(&area, ids));
            }
        }
    }
    if deadly.is_empty() {
        return;
    }
    let hurt = entity("trigger_hurt", [0; 3], ids)
        .with("spawnflags", 1)
        .with("StartDisabled", 0)
        .with("damage", 100)
        .with("damagecap", 20)
        .with("damagemodel", 0)
        // Radiation, as in the original maps.
        .with("damagetype", 1_048_576)
        .with("nodmgforce", 1)
        .with_children(deadly);
    let cubes = entity("trigger_multiple", [0; 3], ids)
        .with("spawnflags", 8)
        .with("StartDisabled", 0)
        .with("wait", 1)
        .with("filtername", CUBE_FILTER)
        .with_children(destroying);
    let quality = entity("water_lod_control", [0; 3], ids)
        .with("cheapwaterstartdistance", 1000)
        .with("cheapwaterenddistance", 2000);
    parts
        .entities
        .extend([hurt, connect(cubes, destroy()), quality]);
}

/// Middle of a face in Source units. For walls, at the height of the floor.
fn middle(face: Face) -> [i32; 3] {
    let [dx, dy, dz] = face.side.normal();
    let Cell { x, y, z } = face.cell;
    let half = BLOCK_SIZE / 2;
    [
        x * BLOCK_SIZE + half + dx * half,
        y * BLOCK_SIZE + half + dy * half,
        z * BLOCK_SIZE + dz.max(0) * BLOCK_SIZE,
    ]
}

/// The same, moved to where the element is.
fn origin(face: Face, element: Element) -> [i32; 3] {
    let (middle, shift) = (middle(face), element.shift(face));
    [0, 1, 2].map(|axis| middle[axis] + shift[axis])
}

/// Angles of something that looks at one side, with its top at another one.
const fn angles_of(forward: Side, up: Side) -> [i32; 3] {
    const fn yaw(side: Side) -> i32 {
        match side {
            Side::North => 90,
            Side::West => 180,
            Side::South => 270,
            _ => 0,
        }
    }
    match (forward, up) {
        (Side::Up, _) => [-90, yaw(up.opposite()), 0],
        (Side::Down, _) => [90, yaw(up), 0],
        (_, Side::Up) => [0, yaw(forward), 0],
        (_, Side::Down) => [0, yaw(forward), 180],
        // Lying on one of its sides.
        _ if (yaw(up) - yaw(forward)).rem_euclid(360) == 90 => [0, yaw(forward), -90],
        _ => [0, yaw(forward), 90],
    }
}

/// Direction of the X axis of an element, in degrees.
fn yaw(face: Face, element: Element) -> i32 {
    match (face.side, element.kind) {
        (Side::East, _) => 0,
        (Side::North, _) => 90,
        (Side::West, _) => 180,
        (Side::South, _) => 270,
        (_, ElementKind::Door) => element.facing.yaw(),
        (side, kind) if kind.turns_on(side) => element.facing.yaw(),
        // Turrets look at any direction, and add it themselves.
        _ => Facing::East.yaw(),
    }
}

/// Names of the parts of a field: what it does, what one sees and what one hears.
const FIELD: [&str; 3] = ["field", "haze", "hum"];

/// Color of the beam of a platform that does not move.
const DIM_BEAM: &str = "38 50 68";

/// One line of the connections of an entity: when `event` happens, `target`
/// receives `input` after `delay` seconds.
///
/// `input` may include a parameter, separated by a comma.
fn output(event: &'static str, target: &str, input: &str, delay: i32) -> (&'static str, String) {
    let comma = if input.contains(',') { "" } else { "," };
    (event, format!("{target},{input}{comma},{delay},-1"))
}

/// Adds connections to an entity.
fn connect(node: Node, outputs: impl IntoIterator<Item = (&'static str, String)>) -> Node {
    let connections = outputs
        .into_iter()
        .fold(Node::new("connections"), |node, (event, action)| {
            node.with(event, action)
        });
    node.with_children([connections])
}

/// Glass seen from above and from below, for the inside of a frame.
const fn pane([min, max]: [[i32; 3]; 2]) -> Brush {
    let mut brush = Brush::plain(min, max, material::NODRAW);
    brush.sides[4] = material::GLASS;
    brush.sides[5] = material::GLASS;
    brush
}

/// Writes a wall of a pit. The texture gets brighter towards the lamp, at the side
/// `deep`, and has to end there.
fn glow(brush: &Brush, deep: Side, ids: &mut Ids) -> Node {
    let id = ids.next();
    let axis_of = |side: Side| side.normal().iter().position(|part| *part != 0);
    let end = [0, 1, 2]
        .map(|axis| {
            (deep.normal()[axis] * brush.min[axis]).max(deep.normal()[axis] * brush.max[axis])
        })
        .into_iter()
        .sum::<i32>();
    let sides = Side::ALL.map(|side| {
        let points = side_points(brush, side);
        if axis_of(side) == axis_of(deep) {
            return side_node(points, side, material::PLATE, ids);
        }
        let across = [0, 1, 2]
            .map(|axis| i32::from(Some(axis) != axis_of(side) && Some(axis) != axis_of(deep)));
        let axis = |[x, y, z]: [i32; 3], shift: i32| {
            format!("[{x} {y} {z} {shift}] {}", material::TEXTURE_SCALE)
        };
        side_node(points, side, material::PIT_GLOW, ids)
            .replace("uaxis", axis(across, 0))
            // There are four pixels in a unit.
            .replace("vaxis", axis(deep.normal(), -4 * end))
    });
    Node::new("solid").with("id", id).with_children(sides)
}

/// Gives a light its brightness, without and with HDR, which it keeps from afar.
fn even(node: Node, bright: i32, hdr: i32) -> Node {
    let node = node
        .with("_light", format_args!("183 204 218 {bright}"))
        .with("_lightHDR", format_args!("183 204 218 {hdr}"))
        .with("_lightscaleHDR", 1);
    let attenuation = EVEN_ATTENUATION.into_iter();
    attenuation.fold(node, |node, (key, value)| node.with(key, value))
}

/// Gives a light the color of the lamps of the pits and its brightness, without and with
/// HDR.
fn orange(node: Node, [ldr, hdr]: [i32; 2]) -> Node {
    node.with("_light", format_args!("236 135 74 {ldr}"))
        .with("_lightHDR", format_args!("255 156 83 {hdr}"))
        .with("_lightscaleHDR", 1)
        .with("_quadratic_attn", 1)
}

/// Direction that is square to two others.
pub fn cross(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Slab with orange stripes around it, [`material::HAZARD_HEIGHT`] thick. Only its
/// front has the surface.
fn slab([min, max]: [[i32; 3]; 2], front: Side, surface: Surface) -> Brush {
    let mut brush = Brush::plain(min, max, material::HAZARD);
    for (material, side) in brush.sides.iter_mut().zip(Side::ALL) {
        if side == front {
            *material = material::for_surface(surface, side);
        } else if side == front.opposite() {
            *material = material::PLATE;
        }
    }
    brush
}

/// Creates the pieces of one element.
struct Builder<'a> {
    ids: &'a mut Ids,
    parts: &'a mut Parts,
    origin: [i32; 3],
    /// Side of the open space it is on.
    side: Side,
    /// Edge of the face the element looks at.
    edge: Side,
    /// Distance to the face across from it.
    reach: i32,
    yaw: i32,
    /// Surface of the face the element is on.
    wall: Surface,
    /// Distance from the origin to the middle of the face, in the world.
    tile: [i32; 3],
    /// Middles of its field or its wall, from [`tiles`].
    tiles: Vec<[i32; 3]>,
    /// Directions of its field, from [`Element::weave`].
    weave: [Side; 2],
    /// Whether it is active at the start.
    active: bool,
    /// Pictures on the sign of the chamber, from [`ICONS`]: place and material.
    icons: Vec<(i32, &'static str)>,
    /// Names of the other portals of the same color.
    rivals: Vec<String>,
    /// Start of the names of the entities, unique for each element.
    prefix: String,
    /// What plays when the player enters the chamber.
    music: Option<Song>,
}

impl Builder<'_> {
    /// Creates everything an element needs. `buttons` are the states of the
    /// buttons connected to it.
    fn element(&mut self, element: Element, gun: StartingGun, buttons: &[String]) {
        if element.kind == ElementKind::Stairs {
            // The doors that move the steps are closed when these are up.
            self.obey(buttons, &["step*"], ["Close", "Open"]);
        } else if let ElementKind::Panel | ElementKind::Pillar = element.kind {
            self.obey(buttons, &["panel"], ["Close", "Open"]);
        } else if let ElementKind::AngledPanel | ElementKind::FlipPanel = element.kind {
            self.obey(buttons, &["panel"], ["Open", "Close"]);
        } else if element.kind.is_portal() {
            self.obey_portal(buttons);
        } else if element.kind == ElementKind::Platform {
            self.obey_platform(buttons);
        } else if element.kind == ElementKind::Incinerator {
            self.obey_incinerator(buttons);
        } else if element.kind == ElementKind::RocketTurret {
            let rocket = self.name("rocket");
            // Once the player is there.
            let delay = i32::from(self.active);
            let on = format!("{rocket},Enable,,{delay},-1");
            self.listen(buttons, &[on], &[format!("{rocket},Disable,,0,-1")]);
        } else if element.kind == ElementKind::Countdown {
            // Goes on to the end, whatever happens to the buttons.
            let delay = i32::from(buttons.is_empty());
            let on = format!("{},Trigger,,{delay},-1", self.name("start"));
            self.listen(buttons, &[on], &[]);
        } else if element.kind == ElementKind::Lift {
            // Without buttons, it also moves when somebody steps on it.
            if self.active || !buttons.is_empty() {
                self.obey(buttons, &["piston"], ["Close", "Open"]);
            }
        } else if element.kind == ElementKind::EmancipationGrid {
            if !buttons.is_empty() {
                let [field, haze, hum] = FIELD.map(|part| self.name(part));
                let turn = |state: &str, particles: &str, sound: &str| {
                    let field = format!("{field},{state},,0,-1");
                    if element.hazard == Hazard::Emancipation {
                        return vec![field, format!("{haze},{particles},,0,-1")];
                    }
                    let haze = format!("{haze},{state},,0,-1");
                    vec![field, haze, format!("{hum},{sound},,0,-1")]
                };
                let on = turn("Enable", "Start", "PlaySound");
                self.listen(buttons, &on, &turn("Disable", "Stop", "StopSound"));
            }
        } else if element.kind == ElementKind::CubeDropper {
            // How it starts is only about the first cube.
            let active = std::mem::take(&mut self.active);
            let on = format!("{},Trigger,,0,-1", self.name("drop"));
            self.listen(buttons, &[on], &[]);
            self.active = active;
        } else if element.kind.is_target() {
            self.obey(buttons, &LEAVES, ["Open", "Close"]);
        }
        match element.kind {
            ElementKind::Start => {
                self.player([0, 0, 1], 0, gun);
                let play = self.music("OnMapSpawn");
                // Once the player can see it.
                let entered = output("OnMapSpawn", ENTERED, "Trigger", 3);
                let node = self.point("logic_auto", [0, 0, 8]).with("spawnflags", 1);
                self.add(connect(node, play.into_iter().chain([entered])));
            }
            ElementKind::Entrance => self.entrance(element, gun),
            ElementKind::Exit => self.exit(),
            ElementKind::Door => {
                self.door(0, [Surface::Portal; 2]);
            }
            ElementKind::FloorButton => self.button(),
            ElementKind::PedestalButton => self.pedestal_button(element.seconds),
            ElementKind::Cube => self.cube([0, 0, 21], element.cube, Vec::new()),
            ElementKind::CubeDropper => self.dropper(element),
            ElementKind::BlueGunPedestal => self.pedestal(false),
            ElementKind::FullGunPedestal => self.pedestal(true),
            ElementKind::EmancipationGrid => self.grid(element.hazard, !buttons.is_empty()),
            ElementKind::BallLauncher => self.launcher(),
            ElementKind::BallCatcher => self.catcher(),
            ElementKind::Stairs => self.stairs(),
            ElementKind::BluePortal => self.portal(false),
            ElementKind::OrangePortal => self.portal(true),
            ElementKind::Platform => self.platform(),
            ElementKind::Lift => self.lift(element, buttons.is_empty()),
            ElementKind::Panel | ElementKind::Pillar => self.panel(element),
            // The ones side by side are built together.
            ElementKind::Goo | ElementKind::Glass | ElementKind::Grate => {}
            ElementKind::HoledConcrete => self.holed_wall(Surface::Portal),
            ElementKind::HoledMetal => self.holed_wall(Surface::NoPortal),
            ElementKind::FlipPanel => self.flip_panel(),
            ElementKind::DiagonalConcrete => self.diagonal_wall(element.height, Surface::Portal),
            ElementKind::DiagonalMetal => self.diagonal_wall(element.height, Surface::NoPortal),
            ElementKind::AngledPanel => self.angled_panel(element.slope()),
            ElementKind::Ramp => self.ramp(element.slope()),
            ElementKind::Countdown => self.countdown(element),
            ElementKind::Incinerator => self.incinerator(),
            ElementKind::Turret => self.turret(element.yaw()),
            ElementKind::RocketTurret => self.rocket_turret(element.yaw()),
            ElementKind::SecurityCamera => self.camera(),
            ElementKind::ObservationRoom => self.observation_room(element),
            ElementKind::WhiteLight => self.light_hole(material::WHITE_LAMP),
            ElementKind::OrangeLight => self.light_hole(material::ORANGE_LAMP),
        }
    }

    // ----- Pieces -----

    /// Name of an entity of this element.
    fn name(&self, name: &str) -> String {
        format!("{}_{name}", self.prefix)
    }

    /// Takes a position to the world.
    fn at(&self, [x, y, z]: [i32; 3]) -> [i32; 3] {
        let (x, y) = match self.yaw {
            90 => (-y, x),
            180 => (-x, -y),
            270 => (y, -x),
            _ => (x, y),
        };
        [self.origin[0] + x, self.origin[1] + y, self.origin[2] + z]
    }

    /// Side of the world that a direction points to.
    fn towards(&self, direction: [i32; 3]) -> Side {
        let end = self.at(direction);
        let normal = [0, 1, 2].map(|axis| end[axis] - self.origin[axis]);
        let is = |side: &Side| side.normal() == normal;
        Side::ALL.into_iter().find(is).unwrap_or(self.side)
    }

    /// Position at some distance from the middle of the face, for elements that
    /// go on any surface. `a` and `b` are the distances along it.
    const fn off(&self, distance: i32, a: i32, b: i32) -> [i32; 3] {
        match self.side {
            Side::Down => [b, a, distance],
            Side::Up => [b, a, -distance],
            _ => [-distance, a, BLOCK_SIZE / 2 + b],
        }
    }

    /// Box in front of the middle of the face, between two distances. It extends
    /// by `half` to all sides.
    const fn block(&self, from: i32, to: i32, half: i32) -> [[i32; 3]; 2] {
        [self.off(from, -half, -half), self.off(to, half, half)]
    }

    /// Angles of something that looks away from the face.
    const fn outwards(&self) -> [i32; 3] {
        match self.side {
            Side::Down => [-90, 0, 0],
            Side::Up => [90, 0, 0],
            _ => [0, 180, 0],
        }
    }

    /// Takes a box to the world.
    fn area(&self, a: [i32; 3], b: [i32; 3]) -> [[i32; 3]; 2] {
        let (a, b) = (self.at(a), self.at(b));
        [
            [0, 1, 2].map(|axis| a[axis].min(b[axis])),
            [0, 1, 2].map(|axis| a[axis].max(b[axis])),
        ]
    }

    /// Digs a box out of the solid blocks. Its sides are of metal.
    fn dig(&mut self, a: [i32; 3], b: [i32; 3]) {
        let hole = self.area(a, b);
        self.parts
            .holes
            .push((hole, material::covers(Surface::NoPortal)));
    }

    /// The same, but with sides of concrete, for the places people walk through.
    fn dig_way(&mut self, a: [i32; 3], b: [i32; 3]) {
        let hole = self.area(a, b);
        self.parts
            .holes
            .push((hole, material::covers(Surface::Portal)));
    }

    /// Text of a direction, relative to the element.
    fn angles(&self, [pitch, yaw, roll]: [i32; 3]) -> String {
        format!("{pitch} {} {roll}", (yaw + self.yaw) % 360)
    }

    /// Creates a point entity.
    fn point(&mut self, class: &'static str, at: [i32; 3]) -> Node {
        entity(class, self.at(at), self.ids)
    }

    /// Creates an entity made of one box.
    fn volume(
        &mut self,
        class: &'static str,
        material: &'static str,
        [a, b]: [[i32; 3]; 2],
    ) -> Node {
        let [min, max] = self.area(a, b);
        let middle = [0, 1, 2].map(|axis| i32::midpoint(min[axis], max[axis]));
        let node = entity(class, middle, self.ids);
        node.with_children([solid(&Brush::plain(min, max, material), self.ids)])
    }

    /// Creates an entity with a model.
    fn model(
        &mut self,
        class: &'static str,
        path: &'static str,
        skin: usize,
        at: [i32; 3],
        angles: [i32; 3],
    ) -> Node {
        self.parts.look.models.push(Model {
            path,
            skin,
            origin: self.at(at),
            angles: [angles[0], (angles[1] + self.yaw) % 360, angles[2]],
        });
        let angles = self.angles(angles);
        self.point(class, at)
            .with("angles", angles)
            .with("model", path)
            .with("skin", skin)
            // Collides with the exact shape of the model.
            .with("solid", 6)
    }

    /// Adds an entity to the map.
    fn add(&mut self, node: Node) {
        self.parts.entities.push(node);
    }

    /// Adds a model that never moves.
    fn scenery(&mut self, path: &'static str, at: [i32; 3], yaw: i32) {
        let node = self.model("prop_static", path, 0, at, [0, yaw, 0]);
        self.add(node);
    }

    /// Adds a sound that other entities can play.
    fn sound(&mut self, name: &str, message: &str, at: [i32; 3]) {
        let node = self
            .point("ambient_generic", at)
            .with("targetname", self.name(name))
            .with("message", message)
            .with("health", 10)
            .with("pitch", 100)
            .with("pitchstart", 100)
            .with("radius", 1250)
            // Starts silent and plays only once.
            .with("spawnflags", 48);
        self.add(node);
    }

    /// Adds the song of the level, if it has one, and returns what makes it play.
    fn music(&mut self, event: &'static str) -> Option<(&'static str, String)> {
        // The names in `level_sounds_music_portal.txt`, which also has their volumes.
        let song = match self.music? {
            Song::SubjectNameHere => "Portal.song1",
            Song::TasteOfBlood => "Portal.song2",
            Song::AndroidHell => "Portal.song3",
            Song::SelfEsteemFund => "Portal.song4",
            Song::ProceduralJiggleBone => "Portal.song5",
            Song::DegreesKelvin => "Portal.room9_OFortuna",
            Song::StopWhatYouAreDoing => "Portal.song7",
            Song::PartyEscort => "Portal.song8",
            Song::NotAGoodPerson => "Portal.song9",
            Song::NoCakeForYou => "Portal.song10",
            Song::YouCantEscape => "Portal.song11",
            Song::StillAlive => "Portal.song_credits",
        };
        self.sound("music", song, [0, 0, 64]);
        // Heard everywhere, besides what the other sounds have.
        if let Some(node) = self.parts.entities.last_mut() {
            *node = node.clone().replace("spawnflags", 49);
        }
        Some(output(event, &self.name("music"), "PlaySound", 0))
    }

    /// Adds a background sound, see [`soundscape`].
    fn background(&mut self, at: [i32; 3], sound: &str, radius: i32) {
        let node = soundscape(self.at(at), sound, radius, self.ids);
        self.add(node);
    }

    /// Lights a corridor from two narrow slots along its walls, between two places. They
    /// are in its floor or in its ceiling, and have the size of the ones in the original
    /// maps.
    fn hidden_lamps(&mut self, [from, to]: [i32; 2], into: Side) {
        let [edge, lamp, end] = if into == Side::Up {
            [128, 144, 146]
        } else {
            [0, -16, -18]
        };
        let mut lamps = Vec::new();
        for y in [-64, 60] {
            self.dig_way([from, y, edge], [to, y + 4, end]);
            let area = self.area([from, y, lamp], [to, y + 4, end]);
            lamps.push(self.shining(area, into, material::HIDDEN_LAMP));
        }
        self.detail(lamps);
    }

    /// Adds a lamp.
    fn lamp(&mut self, at: [i32; 3]) {
        let node = self.point("light", at);
        self.add(
            LAMP.iter()
                .fold(node, |node, (key, value)| node.with(key, value)),
        );
    }

    /// Adds a volume that reacts to what enters it.
    fn trigger(
        &mut self,
        class: &'static str,
        area: [[i32; 3]; 2],
        flags: i32,
        settings: impl FnOnce(Node) -> Node,
        outputs: Vec<(&'static str, String)>,
    ) {
        let node = self
            .volume(class, material::TRIGGER, area)
            .with("spawnflags", flags);
        self.add(connect(settings(node), outputs));
    }

    // ----- Elements -----

    /// The place where the player appears, with the portal gun at hand.
    fn player(&mut self, at: [i32; 3], yaw: i32, gun: StartingGun) {
        let angles = self.angles([0, yaw, 0]);
        let node = self.point("info_player_start", at).with("angles", angles);
        self.add(node);
        if gun != StartingGun::None {
            // Falls on the player, who takes it at once.
            let node = self
                .point("weapon_portalgun", [at[0], at[1], at[2] + 56])
                .with("CanFirePortal1", 1)
                .with("CanFirePortal2", i32::from(gun == StartingGun::Full));
            self.add(node);
        }
    }

    /// Shaft with an elevator, whose opening is at `x`.
    fn elevator(&mut self, x: i32) {
        self.dig_way([x + 64, -128, 0], [x + 320, 128, 192]);
        let shaft = "models/props/elevatorshaft_wall/elevatorshaft_wall.mdl";
        self.scenery(shaft, [x, 0, 96], 180);
        let caps = "models/props/elevator_caps/elevator_caps.mdl";
        self.scenery(caps, [x + 43, 0, 96], 180);
        for (name, path) in [
            ("cabin", "models/props/round_elevator_body.mdl"),
            ("cabin_door", "models/props/round_elevator_doors.mdl"),
        ] {
            let name = self.name(name);
            let node = self
                .model("prop_dynamic", path, 0, [x + 192, 0, 17], [0, 45, 0])
                .with("targetname", name);
            self.add(node);
        }
        self.sound("chime", "Portal.elevator_chime", [x + 152, 0, 70]);
        self.lamp([x + 192, 0, 152]);
        self.background([x + 192, 0, 80], "elevator_shaft", 128);
    }

    /// What opens the door of the elevator, `delay` seconds after `event`.
    fn open_cabin(&self, event: &'static str, delay: i32) -> Vec<(&'static str, String)> {
        let door = self.name("cabin_door");
        vec![
            output(event, &door, "SetAnimation,open", delay),
            output(event, &door, "SetDefaultAnimation,", delay),
            output(event, &door, "DisableCollision", delay),
            output(event, &self.name("chime"), "PlaySound", delay),
        ]
    }

    /// Elevator that brings the player, and a corridor with the sign of the chamber,
    /// whose door opens when somebody enters it and closes behind them in the chamber.
    fn entrance(&mut self, element: Element, gun: StartingGun) {
        let [near, far] = LOBBY;
        self.dig_way([0, -64, 0], [near[0], 64, 128]);
        self.dig_way(near, far);
        self.hidden_lamps([32, far[0]], Side::Down);
        // Weak light all over, as in the corridor these lamps come from.
        let node = self.point("light", [(near[0] + far[0]) / 2, 0, 64]);
        self.add(even(node, 40, 20));
        self.show_lobby();
        self.door(16, [self.wall, Surface::Portal]);
        // Light goes through doors for the tools, and the one of the chamber has to stay out.
        // The floor would vanish where this touches it.
        let [min, max] = self.area([15, -64, 1], [17, 64, 128]);
        let blocker = Brush::plain(min, max, material::BLOCK_LIGHT);
        let blocker = solid(&blocker, self.ids);
        self.detail(vec![blocker]);
        // Its posts almost touch the frame of the door.
        self.field(46);
        let mut outputs: Vec<_> = LEAVES
            .map(|leaf| output("OnStartTouch", &self.name(leaf), "Close", 0))
            .into();
        outputs.extend(self.music("OnStartTouch"));
        outputs.push(output("OnStartTouch", ENTERED, "Trigger", 0));
        // Who touches this is already past the door, even along the wall.
        let past = [[-64, -64, 0], [-24, 64, 104]];
        self.trigger("trigger_once", past, 1, |node| node, outputs);
        self.chamber_sign(element.number);
        self.background([(near[0] + far[0]) / 2, 0, 96], "tight_space", 256);

        let x = far[0];
        self.dig_way([x, -64, 0], [x + 64, 64, 128]);
        self.elevator(x);
        self.player([x + 192, 0, 24], 180, gun);
        let node = self
            .point("logic_auto", [x + 152, 0, 24])
            .with("spawnflags", 1);
        self.add(connect(node, self.open_cabin("OnMapSpawn", 2)));
    }

    /// Shows the inside of the corridor of the entrance outside the game, without its
    /// ceiling, which would never be seen.
    fn show_lobby(&mut self) {
        let [[x0, y0, _], [x1, y1, top]] = LOBBY;
        let pieces = [
            // The floor goes on to the chamber.
            ([0, y0, 0], [x1, y1, 0]),
            ([x0, y0, 0], [x1, y0, top]),
            ([x0, y1, 0], [x1, y1, top]),
            // The lower part, next to the door.
            ([32, y0, 0], [x0, y0, 128]),
            ([32, y1, 0], [x0, y1, 128]),
            // Over the openings.
            ([x0, y0, 128], [x0, y1, top]),
            ([x1, y0, 128], [x1, y1, top]),
        ];
        self.show_inside(&pieces, [96, 0, 120], material::covers(Surface::Portal));
    }

    /// Shows flat pieces of wall outside the game, each given by two of its corners.
    /// They look at the point in the middle.
    fn show_inside(&mut self, pieces: &[([i32; 3], [i32; 3])], middle: [i32; 3], covers: Covers) {
        let middle = self.at(middle);
        for (a, b) in pieces.iter().copied() {
            let [min, max] = self.area(a, b);
            let flat = (0..3).find(|axis| min[*axis] == max[*axis]).unwrap_or(2);
            let inwards = (middle[flat] - min[flat]).signum();
            let is = |side: &Side| side.normal()[flat] == inwards;
            let side = Side::ALL.into_iter().find(is).unwrap_or(Side::Up);
            let (a, b) = ((flat + 1) % 3, (flat + 2) % 3);
            let corners = [(min, min), (max, min), (max, max), (min, max)];
            let corners = corners.map(|(on_a, on_b)| {
                let mut corner = min;
                corner[a] = on_a[a];
                corner[b] = on_b[b];
                corner
            });
            self.parts.look.panels.push(Panel {
                corners: corners.to_vec(),
                side,
                material: covers[side as usize],
            });
        }
    }

    /// Thin wall with a square hole in its first block, with the sizes of the ones in the
    /// Portal: The Flash Version maps. A white frame stands out of it on both sides.
    fn holed_wall(&mut self, surface: Surface) {
        // Half of the hole and of the thickness of the wall, and how far the frame goes.
        const HALF: i32 = 16;
        const EDGE: i32 = 18;
        // The wall is thin along the first axis.
        let axis_of = |side: Side| side.normal().iter().position(|part| *part != 0);
        let thin = axis_of(self.edge).unwrap_or(0);
        let [a, b] = [(thin + 1) % 3, (thin + 2) % 3];
        let Some(hole) = self.tiles.first().copied() else {
            return;
        };
        let [mut min, mut max] = [hole; 2];
        for middle in &self.tiles {
            for axis in 0..3 {
                let half = if axis == thin { HALF } else { BLOCK_SIZE / 2 };
                min[axis] = min[axis].min(middle[axis] - half);
                max[axis] = max[axis].max(middle[axis] + half);
            }
        }

        let side_of = |axis: usize, sign: i32| {
            let is = |side: &Side| side.normal()[axis] == sign;
            Side::ALL.into_iter().find(is).unwrap_or(Side::Up)
        };
        let covers = material::covers(surface);
        // One side of a box, for the editor.
        let flat = |low: [i32; 3], high: [i32; 3], axis: usize, sign: i32| {
            let (next, last) = ((axis + 1) % 3, (axis + 2) % 3);
            let corners = [(low, low), (high, low), (high, high), (low, high)];
            let corners = corners.map(|(on_next, on_last)| {
                let mut corner = if sign < 0 { low } else { high };
                (corner[next], corner[last]) = (on_next[next], on_last[last]);
                corner
            });
            let side = side_of(axis, sign);
            Panel {
                corners: corners.to_vec(),
                side,
                material: covers[side as usize],
            }
        };
        let look = &mut self.parts.look;
        let ends = [(a, -1), (a, 1), (b, -1), (b, 1)];
        let outside = ends.map(|(axis, sign)| flat(min, max, axis, sign));
        look.panels.extend(outside);

        let mut solids = Vec::new();
        for (axis, sign) in ends {
            // Two pieces go all along the wall, and the hole is between the other two.
            let (mut low, mut high) = (min, max);
            if axis == a {
                (low[b], high[b]) = (hole[b] - HALF, hole[b] + HALF);
            }
            if sign < 0 {
                high[axis] = hole[axis] - HALF;
            } else {
                low[axis] = hole[axis] + HALF;
            }
            let mut piece = Brush::plain(low, high, material::NODRAW);
            piece.sides = covers;
            piece.sides[side_of(axis, -sign) as usize] = material::PANE_FRAME;
            solids.push(solid(&piece, self.ids));
            look.panels
                .extend([-1, 1].map(|way| flat(low, high, thin, way)));

            // A bar of the frame on each side of the wall. The bars meet in the corners.
            let rest = 3 - thin - axis;
            let point = |on_thin: i32, away: i32, along: i32| {
                let mut point = hole;
                point[thin] += on_thin;
                point[axis] += sign * away;
                point[rest] += along;
                point
            };
            for way in [-1, 1] {
                let ends = [HALF, EDGE].map(|depth| {
                    let outline = [(HALF, -HALF), (HALF, HALF), (EDGE, EDGE), (EDGE, -EDGE)];
                    outline.map(|(away, along)| point(way * depth, away, along))
                });
                let materials = [material::WINDOW_FRAME; 3];
                solids.push(prism([&ends[0], &ends[1]], materials, self.ids));
            }
            // In the editor, a single one goes through the hole.
            let [from, to] = [point(-EDGE, HALF, -EDGE), point(EDGE, EDGE, EDGE)];
            look.bars.push([
                [0, 1, 2].map(|axis| from[axis].min(to[axis])),
                [0, 1, 2].map(|axis| from[axis].max(to[axis])),
            ]);
        }
        self.detail(solids);
    }

    /// Room behind a window, which lights the chamber up.
    fn observation_room(&mut self, element: Element) {
        // The middle of the window and half of its width, and how far the room is.
        let (middle, half, neck) = match (element.height, element.goes_right()) {
            (0, _) => (0, 32, 48),
            (1, _) => (0, 60, 16),
            (_, false) => (64, 124, 16),
            (_, true) => (-64, 124, 16),
        };
        // The walls stay inside the blocks of the element, so that it can be beside any
        // other one.
        let (left, right) = (middle + half.max(60), middle - half.max(60));
        let (low, high, top, back) = (4, 124, 188, 240);
        let is_large = element.height > 1;
        // The glass of the largest one takes the whole height of the room.
        let (sill, lintel) = if is_large {
            (low - 2, high + 2)
        } else {
            (low, high)
        };
        self.dig_way([0, middle - half, sill], [neck, middle + half, lintel]);
        self.dig_way([neck, right, low], [back, left, top]);
        let mut lining = vec![(
            [neck, right, low],
            [back, left, low + 1],
            material::ROOM_FLOOR,
        )];
        let heights = [(low + 1, BLOCK_SIZE), (BLOCK_SIZE, top - 1)];
        for ((from, to), material) in heights.into_iter().zip(material::ROOM_WALLS) {
            lining.extend([
                ([neck, right, from], [back, right + 1, to], material),
                ([neck, left - 1, from], [back, left, to], material),
                ([back - 1, right + 1, from], [back, left - 1, to], material),
            ]);
        }
        let [_, upper] = material::ROOM_WALLS;
        if is_large {
            // Around the hole of the lamp.
            let [[x0, y0], [x1, y1]] =
                [-1, 1].map(|end| [LAMP_PLACE + end * LAMP_HOLE, middle + end * LAMP_HOLE]);
            lining.extend([
                ([neck, right, top - 1], [x0, left, top], upper),
                ([x1, right, top - 1], [back, left, top], upper),
                ([x0, right, top - 1], [x1, y0, top], upper),
                ([x0, y1, top - 1], [x1, left, top], upper),
            ]);
            self.ceiling_lamp([LAMP_PLACE, middle, top - 1]);
        } else {
            lining.push(([neck, right, top - 1], [back, left, top], upper));
        }

        // The frame goes through the wall, and thin bars cross the glass.
        let [near, far] = [middle - half, middle + half];
        let (inner, below, above) = (if is_large { 12 } else { 2 }, sill + 2, lintel - 2);
        let mut bars = vec![
            ([0, near, sill], [neck, far, below]),
            ([0, near, above], [neck, far, lintel]),
            ([0, near, below], [neck, near + inner, above]),
            ([0, far - inner, below], [neck, far, above]),
        ];
        let (near, far) = (near + inner, far - inner);
        // Where the glass is, and the pieces the bars leave of it.
        let glass_at = if is_large { 0 } else { 2 };
        let mut panes = Vec::new();
        if is_large {
            // It also covers the edges of the wall.
            bars.extend([
                ([-1, near, 0], [0, far, below]),
                ([-1, near, above], [0, far, BLOCK_SIZE]),
            ]);
            let mut from = near;
            for y in [-81, 0, 81].map(|y| middle + y) {
                bars.push(([-1, y - 1, below], [2, y + 1, above]));
                panes.push(([0, from, below], [1, y - 1, above]));
                from = y + 1;
            }
            panes.push(([0, from, below], [1, far, above]));
        } else {
            let mut from = below;
            for z in [48, 74, 100] {
                bars.push(([2, near, z], [3, far, z + 2]));
                panes.push(([2, near, from], [3, far, z]));
                from = z + 2;
            }
            panes.push(([2, near, from], [3, far, above]));
        }
        let glass = self.area([glass_at, near, below], [glass_at + 1, far, above]);
        let areas = bars.iter().map(|(a, b)| self.area(*a, *b)).collect();
        self.parts.look.bars = areas;
        self.parts.look.glass = Some(glass);

        if is_large {
            let sides = [[near - 16, near], [far, far + 16]].map(|[right, left]| {
                let [min, max] = self.area([-1, right, 0], [0, left, BLOCK_SIZE]);
                let place = self.area([0, right, 0], [0, left, BLOCK_SIZE]);
                self.parts.look.signs.push(Sign {
                    place: Light {
                        side: self.side,
                        min: place[0],
                        max: place[1],
                        axis: None,
                    },
                    depth: 1,
                    material: material::BOLTED_FRAME,
                    frame: 0,
                });
                let mut plate = Brush::plain(min, max, material::WINDOW_FRAME);
                plate.sides[self.side.opposite() as usize] = material::BOLTED_FRAME;
                solid(&plate, self.ids)
            });
            self.detail(sides.to_vec());
        }

        let bars = bars.into_iter();
        let bars = bars.map(|(a, b)| (a, b, material::WINDOW_FRAME));
        let solids = lining.into_iter().chain(bars).map(|(a, b, material)| {
            let [min, max] = self.area(a, b);
            solid(&Brush::plain(min, max, material), self.ids)
        });
        let solids = solids.collect();
        self.detail(solids);
        let panes: Vec<_> = panes
            .into_iter()
            .map(|(a, b)| self.shining(self.area(a, b), self.side, material::WINDOW_GLASS))
            .collect();
        let middle_of_glass = [0, 1, 2].map(|axis| i32::midpoint(glass[0][axis], glass[1][axis]));
        let node = entity("func_brush", middle_of_glass, self.ids)
            .with("spawnflags", 2)
            .with_children(panes);
        self.add(node);

        let moved = neck - 16;
        let sides: &[i32] = if is_large { &[1, -1] } else { &[1] };
        for side in sides {
            // Along each of the side walls of a large room.
            let wall = if *side > 0 { left } else { right };
            for (path, [x, y, z], yaw) in FURNITURE {
                self.scenery(path, [x + moved, wall - side * y, low + 1 + z], side * yaw);
            }
        }
        // Shines through the window, down to the floor of the chamber. The other one is
        // for the room itself.
        let (bright, hdr, pitch, cone) = WINDOW_LIGHTS[usize::from(element.height.min(2))];
        let spot = self
            .point("light_spot", [88 + moved, middle, 105])
            .with("angles", self.angles([pitch, 180, 0]))
            .with("pitch", pitch)
            .with("_inner_cone", 15)
            .with("_cone", cone)
            .with("_exponent", 1);
        let lamp = self.point("light", [48 + moved, middle, 96]);
        self.add(even(spot, bright, hdr));
        self.add(even(lamp, 150, 150));

        // What can be seen from the chamber: the wall around the window and the room.
        let sides = |x0: i32, x1: i32, right: i32, left: i32, top: i32| {
            [
                ([x0, right, low], [x1, left, low]),
                ([x0, right, top], [x1, left, top]),
                ([x0, right, low], [x1, right, top]),
                ([x0, left, low], [x1, left, top]),
            ]
        };
        let mut pieces = sides(0, neck, middle - half, middle + half, high).to_vec();
        pieces.extend(sides(neck, back, right, left, top));
        pieces.push(([back, right, low], [back, left, top]));
        self.show_inside(
            &pieces,
            [neck / 2, middle, 64],
            material::covers(Surface::Portal),
        );
        let (start, end) = if is_large {
            (middle - BLOCK_SIZE, middle + BLOCK_SIZE)
        } else {
            (-BLOCK_SIZE / 2, BLOCK_SIZE / 2)
        };
        let wall = [
            ([0, start, 0], [0, end, low]),
            ([0, start, high], [0, end, BLOCK_SIZE]),
            ([0, start, low], [0, middle - half, high]),
            ([0, middle + half, low], [0, end, high]),
        ];
        self.show_inside(&wall, [-64, middle, 64], material::covers(self.wall));
    }

    /// Large lamp on the ceiling of an observation room, as in `testchmb_a_02`: a panel with a
    /// round hole that goes up through the ceiling. `x`, `y` and `z` are the middle of the
    /// ceiling.
    fn ceiling_lamp(&mut self, [x, y, z]: [i32; 3]) {
        const R: i32 = LAMP_HOLE;
        // Halves of the panel, and how far its sides that lean go on.
        const FLAT: i32 = 64;
        const LEAN: i32 = 16;
        // The first corners of a circle with 24 sides, up to an eighth of it.
        const EIGHTH: [[i32; 2]; 4] = [[0, 48], [12, 46], [24, 42], [34, 34]];
        let (bottom, end) = (z - 8, z + 40);
        self.dig_way([x - R, y - R, z + 1], [x + R, y + R, end + 1]);

        // The picture has its circle in the middle.
        let [center_x, center_y, _] = self.at([x, y, 0]);
        let round = [256 - 4 * center_x, 256 + 4 * center_y].map(|shift| shift.rem_euclid(512));
        let brightest = 4 * self.at([x, y, end])[2];
        let cover = |index| match index {
            0 => (material::LAMP_PANEL, round),
            2 => (material::LAMP_SHADE, [0, brightest.rem_euclid(256)]),
            _ => (material::NODRAW, [0; 2]),
        };
        let edge = |index| match index {
            0 => (material::LAMP_PANEL, round),
            1 => (material::NODRAW, [0; 2]),
            _ => (material::LAMP_EDGE, [0; 2]),
        };
        let mut solids = Vec::new();
        let mut add = |outline: &[[i32; 2]], top: i32, cover: &dyn Fn(usize) -> _| {
            let [front, back] = [bottom, top].map(|z| {
                let corners = outline.iter().map(|[dx, dy]| self.at([x + dx, y + dy, z]));
                corners.collect::<Vec<_>>()
            });
            solids.push(prism_with([&front, &back], cover, self.ids));
        };
        // From the circle to the square around it. The outline starts at the circle.
        for (flip_x, flip_y) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            for turned in [false, true] {
                let place = |[a, b]: [i32; 2]| {
                    let [a, b] = if turned { [b, a] } else { [a, b] };
                    [a * flip_x, b * flip_y]
                };
                for pair in EIGHTH.windows(2) {
                    let mut outline = vec![pair[0], pair[1], [pair[1][0], R], [pair[0][0], R]];
                    // The circle touches the square there.
                    if pair[0][1] == R {
                        outline.pop();
                    }
                    add(
                        &outline.into_iter().map(place).collect::<Vec<_>>(),
                        end,
                        &cover,
                    );
                }
            }
            let [_, _, _, [corner, _]] = EIGHTH;
            let square = [[corner, corner], [corner, R], [R, R], [R, corner]];
            let square = square.map(|[a, b]| [a * flip_x, b * flip_y]);
            add(&square, end, &|index| match index {
                0 => (material::LAMP_PANEL, round),
                _ => (material::NODRAW, [0; 2]),
            });
        }
        // The rest of the panel.
        for [x0, y0, x1, y1] in [
            [-FLAT, R, FLAT, FLAT],
            [-FLAT, -FLAT, FLAT, -R],
            [-FLAT, -R, -R, R],
            [R, -R, FLAT, R],
        ] {
            add(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]], z, &edge);
        }
        for way in [-1, 1] {
            let ends = [-FLAT, FLAT].map(|dx| {
                [[FLAT, bottom], [FLAT, z], [FLAT + LEAN, z]]
                    .map(|[dy, z]| self.at([x + dx, y + way * dy, z]))
            });
            let materials = [material::LAMP_EDGE; 3];
            solids.push(prism([&ends[0], &ends[1]], materials, self.ids));
        }
        let lamp = self.area([x - R, y - R, end], [x + R, y + R, end + 1]);
        solids.push(self.shining(lamp, Side::Up, material::COOL_LAMP));
        self.detail(solids);

        // Outside the game, the hole is only a white circle.
        let circle = |quarter: usize| {
            let first = EIGHTH.into_iter();
            let second = EIGHTH.into_iter().rev().skip(1).map(|[a, b]| [b, a]);
            let points: Vec<_> = first.chain(second).take(6).collect();
            points.into_iter().map(move |[a, b]| match quarter {
                0 => [a, b],
                1 => [b, -a],
                2 => [-a, -b],
                _ => [-b, a],
            })
        };
        let circle: Vec<_> = (0..4).flat_map(circle).collect();
        let wide = FLAT + LEAN;
        let square = [[-FLAT, -wide], [FLAT, -wide], [FLAT, wide], [-FLAT, wide]];
        for (outline, z, material) in [
            (&square[..], bottom, material::LAMP_EDGE),
            (&circle[..], bottom - 1, material::COOL_LAMP),
        ] {
            let corners = outline.iter().map(|[dx, dy]| self.at([x + dx, y + dy, z]));
            let corners = corners.collect();
            self.parts.look.panels.push(Panel {
                corners,
                side: Side::Down,
                material,
            });
        }
    }

    /// Square hole in the middle of the face, which fits the squares around it, with a lamp
    /// at the bottom. Its size comes from the ones in the original maps.
    fn light_hole(&mut self, lamp: &'static str) {
        const HALF: i32 = BLOCK_SIZE / 4;
        const DEPTH: i32 = 48;
        let covers = material::light_covers(self.wall);
        let bottom = self.area(
            self.off(-DEPTH, -HALF, -HALF),
            self.off(-DEPTH - 1, HALF, HALF),
        );
        let hole = self.area(self.off(0, -HALF, -HALF), self.off(-DEPTH - 1, HALF, HALF));
        self.parts.holes.push((hole, covers));
        // The brightness of the lamps is fixed by the game and too weak, so this adds to it.
        let down = if self.side == Side::Up { -90 } else { 0 };
        let middle = self.off(4 - DEPTH, 0, 0);
        let spot = self
            .point("light_spot", middle)
            .with("angles", self.angles([down, 180, 0]))
            .with("pitch", down)
            .with("_inner_cone", 0)
            .with("_cone", 90)
            .with("_exponent", 1);
        let spot = if lamp == material::ORANGE_LAMP {
            orange(spot, [1500; 2])
        } else {
            spot.with("_light", "250 240 205 550")
                .with("_lightHDR", "250 240 205 550")
                .with("_lightscaleHDR", 1)
                .with("_quadratic_attn", 1)
        };
        self.add(spot);
        let lamp = self.shining(bottom, self.side, lamp);
        self.detail(vec![lamp]);

        self.parts.look.glass = Some(bottom);
        // The block goes less far to the side where the hole is.
        let edge = BLOCK_SIZE / 2;
        let [a, b] = [[1, 0], [0, 1]].map(|[a, b]| {
            let (from, to) = (self.off(0, 0, 0), self.off(0, a, b));
            let along = self.towards([0, 1, 2].map(|axis| to[axis] - from[axis]));
            let along = along.normal().into_iter().zip(self.tile);
            along.map(|(part, tile)| part * tile).sum::<i32>()
        });
        let ([a0, a1], [b0, b1]) = ([a - edge, a + edge], [b - edge, b + edge]);
        let wall = [
            (self.off(0, a0, b0), self.off(0, -HALF, b1)),
            (self.off(0, HALF, b0), self.off(0, a1, b1)),
            (self.off(0, -HALF, b0), self.off(0, HALF, -HALF)),
            (self.off(0, -HALF, HALF), self.off(0, HALF, b1)),
        ];
        self.show_inside(&wall, self.off(edge, 0, 0), covers);
        let sides = [
            (self.off(0, -HALF, -HALF), self.off(-DEPTH, -HALF, HALF)),
            (self.off(0, HALF, -HALF), self.off(-DEPTH, HALF, HALF)),
            (self.off(0, -HALF, -HALF), self.off(-DEPTH, HALF, -HALF)),
            (self.off(0, -HALF, HALF), self.off(-DEPTH, HALF, HALF)),
        ];
        self.show_inside(&sides, self.off(-DEPTH / 2, 0, 0), covers);
    }

    /// Brush that shines, seen only from the side it looks at. That is the opposite of
    /// the one where it is.
    fn shining(&mut self, [min, max]: [[i32; 3]; 2], side: Side, material: &'static str) -> Node {
        let mut lamp = Brush::plain(min, max, material::NODRAW);
        for (sides, other) in lamp.sides.iter_mut().zip(Side::ALL) {
            if other == side.opposite() {
                *sides = material;
            }
        }
        solid(&lamp, self.ids)
    }

    /// Door, short corridor and elevator that ends the level.
    fn exit(&mut self) {
        self.dig_way([0, -64, 0], [192, 64, 128]);
        self.dig_way([224, -96, 192], [416, 96, 368]);
        self.door(16, [self.wall, Surface::Portal]);
        self.elevator(128);
        // They stop just before the shaft, so its opening keeps a whole edge.
        self.hidden_lamps([32, 188], Side::Up);

        let grid = 64;
        self.field(grid);
        // Past the grid there are no portals to go back through, so the door can stay
        // closed. The lock keeps the buttons from opening it again.
        let closing = LEAVES.into_iter().flat_map(|leaf| {
            let leaf = self.name(leaf);
            ["Close", "Lock"].map(|input| output("OnStartTouch", &leaf, input, 0))
        });
        let closing = closing.collect();
        let past = [[grid + 28, -64, 0], [192, 64, 104]];
        self.trigger("trigger_once", past, 1, |node| node, closing);

        let opening = self.open_cabin("OnStartTouch", 0);
        let corridor = [[48, -64, 0], [112, 64, 104]];
        self.trigger("trigger_once", corridor, 1, |node| node, opening);

        let train = self.name("train");
        let door = self.name("cabin_door");
        let leaving = vec![
            output("OnStartTouch", &door, "SetAnimation,close", 0),
            output("OnStartTouch", &door, "SetDefaultAnimation,idle_closed", 0),
            output("OnStartTouch", &door, "EnableCollision", 0),
            output("OnStartTouch", &self.name("barrier"), "Enable", 0),
            output("OnStartTouch", &train, "StartForward", 3),
            output("OnStartTouch", &self.name("departure"), "PlaySound", 3),
            output("OnStartTouch", &self.name("shake"), "StartShake", 3),
        ];
        let cabin = [[320, -64, 16], [376, 64, 101]];
        self.trigger("trigger_once", cabin, 1, |node| node, leaving);

        // Keeps the player inside while the door closes.
        let barrier = [[256, -48, 16], [272, 48, 144]];
        let node = self
            .volume("func_brush", material::INVISIBLE, barrier)
            .with("targetname", self.name("barrier"))
            .with("StartDisabled", 1)
            .with("spawnflags", 2);
        self.add(node);

        // The elevator hangs from an invisible train on a vertical track.
        let start = [320, 0, 88];
        let floor = [[224, -96, 12], [416, 96, 16]];
        let [x, y, z] = self.at(start);
        let node = self
            .volume("func_tracktrain", material::INVISIBLE, floor)
            .replace("origin", format_args!("{x} {y} {z}"))
            .with("targetname", self.name("train"))
            .with("target", self.name("track_1"))
            .with("startspeed", 65)
            .with("speed", 0)
            .with("wheels", 50)
            .with("height", 0)
            .with("bank", 0)
            .with("dmg", 1)
            .with("volume", "0.85")
            .with("StopSound", "eli_lab.elevator_stop")
            .with("orientationtype", 0)
            .with("velocitytype", 0)
            .with("spawnflags", 651);
        self.add(node);
        for name in ["cabin", "cabin_door"] {
            self.attach(name, "train");
        }
        let node = self
            .point("path_track", start)
            .with("targetname", self.name("track_1"))
            .with("target", self.name("track_2"))
            .with("orientationtype", 1)
            .with("angles", "-90 0 0");
        self.add(node);
        let arrived = [
            output("OnPass", &train, "Stop", 0),
            output("OnPass", &self.name("arrival"), "PlaySound", 0),
            output("OnPass", &self.name("fade"), "Fade", 0),
            output("OnPass", &self.name("console"), "Command,disconnect", 3),
        ];
        let node = self
            .point("path_track", [start[0], 0, start[2] + RIDE])
            .with("targetname", self.name("track_2"))
            .with("orientationtype", 1)
            .with("angles", "-90 0 0");
        self.add(connect(node, arrived));

        self.sound("departure", "Portal.elevator_start", [280, 0, 70]);
        self.sound("arrival", "Doors.FullClose11", [280, 0, 70]);
        let node = self
            .point("env_shake", [300, 0, 40])
            .with("targetname", self.name("shake"))
            .with("amplitude", 4)
            .with("duration", 2)
            .with("frequency", "2.5")
            .with("radius", 500);
        self.add(node);
        let node = self
            .point("env_fade", [300, 0, 60])
            .with("targetname", self.name("fade"))
            .with("duration", 2)
            .with("holdtime", 2)
            .with("rendercolor", "0 0 0")
            .with("renderamt", 255);
        self.add(node);
        let node = self
            .point("point_clientcommand", [300, 0, 80])
            .with("targetname", self.name("console"));
        self.add(node);
    }

    /// Makes an entity of this element move along with another one.
    fn attach(&mut self, name: &str, parent: &str) {
        let (name, parent) = (self.name(name), self.name(parent));
        for node in &mut self.parts.entities {
            if node.has("targetname", &name) {
                *node = node.clone().with("parentname", &parent);
            }
        }
    }

    /// Wall that fills the space between the frame of a door, at `x`, and the
    /// opening it is in. It has one surface for each side.
    fn arch(&mut self, x: i32, surfaces: [Surface; 2]) {
        let forward = self.towards([1, 0, 0]);
        let [front, back] = surfaces.map(|surface| material::for_surface(surface, forward));
        let materials = [front, back, material::NODRAW];
        let mut solids = Vec::new();
        for (outline, mirror) in ARCH.iter().flat_map(|piece| [(piece, 1), (piece, -1)]) {
            let ends = [x - 16, x + 16].map(|x| -> Vec<[i32; 3]> {
                let corners = outline.iter();
                corners.map(|[y, z]| self.at([x, y * mirror, *z])).collect()
            });
            solids.push(prism([&ends[0], &ends[1]], materials, self.ids));
            let sides = [forward.opposite(), forward];
            for ((corners, side), surface) in ends.into_iter().zip(sides).zip(surfaces) {
                self.parts.look.panels.push(Panel {
                    corners,
                    side,
                    material: material::for_surface(surface, side),
                });
            }
        }
        self.detail(solids);
    }

    /// Adds solids that become part of the world, which is why they have no
    /// origin.
    fn detail(&mut self, solids: Vec<Node>) {
        let node = detail(solids, self.ids);
        self.add(node);
    }

    /// Sliding door in its frame, at `x`, with a surface for each side of the
    /// wall around it.
    fn door(&mut self, x: i32, surfaces: [Surface; 2]) {
        self.arch(x, surfaces);
        self.scenery(
            "models/props/door_01_frame_wide_reference.mdl",
            [x, 0, 0],
            0,
        );
        // Invisible doors do the movement and carry the visible leaves.
        for (name, path, side, direction) in [
            (
                LEAVES[0],
                "models/props/door_01_lftdoor_reference.mdl",
                1,
                90,
            ),
            (
                LEAVES[1],
                "models/props/door_01_rtdoor_reference.mdl",
                -1,
                270,
            ),
        ] {
            let area = [[x - 4, 0, 1], [x + 4, side * 56, 104]];
            let movement = self.angles([0, direction, 0]);
            let node = self
                .volume("func_door", material::NODRAW, area)
                .with("targetname", self.name(name))
                .with("movedir", movement)
                .with("speed", 250)
                .with("lip", 12)
                .with("wait", -1)
                .with("dmg", 0)
                .with("noise2", "Doors.FullClose8")
                .with("spawnflags", 0);
            self.add(node);
            let parent = self.name(name);
            let node = self
                .model("prop_dynamic", path, 0, [x, 0, 0], [0; 3])
                .with("parentname", parent);
            self.add(node);
        }
    }

    /// Opens the portal while all of the buttons are down, which closes the others
    /// of its color.
    fn obey_portal(&mut self, buttons: &[String]) {
        let portal = self.name("portal");
        let close = |portal: &String| format!("{portal},SetActivatedState,0,0,-1");
        let mut on: Vec<_> = self.rivals.iter().map(close).collect();
        // Later, because two of the same color are never linked.
        on.push(format!("{portal},SetActivatedState,1,0.1,-1"));
        self.listen(buttons, &on, &[close(&portal)]);
    }

    /// Moves the platform while all of the buttons are down, and stops it where it is
    /// when they are not.
    fn obey_platform(&mut self, buttons: &[String]) {
        let [train, go, beam] = ["train", "go", "beam"].map(|part| self.name(part));
        self.listen(
            buttons,
            &[
                format!("{go},Enable,,0,-1"),
                // Later, because it does nothing before that.
                format!("{go},Trigger,,0.1,-1"),
                format!("{beam},Color,176 217 247,0,-1"),
                format!("{beam},Width,10,0,-1"),
            ],
            &[
                format!("{go},Disable,,0,-1"),
                format!("{train},Stop,,0,-1"),
                format!("{beam},Color,{DIM_BEAM},0,-1"),
                format!("{beam},Width,4,0,-1"),
            ],
        );
    }

    /// Opens the hatch and lights the fire while all of the buttons are down.
    fn obey_incinerator(&mut self, buttons: &[String]) {
        let [lid, hatch, fire, sound] =
            ["lid", "hatch", "fire", "creak"].map(|part| self.name(part));
        let moves = |lids: &str, animation: &str, flames: &str| {
            [
                format!("{lid},{lids},,0,-1"),
                format!("{hatch},SetAnimation,{animation},0,-1"),
                format!("{fire},{flames},,0,-1"),
                format!("{sound},PlaySound,,0,-1"),
            ]
        };
        let (on, off) = (
            moves("Open", "open", "Start"),
            moves("Close", "close", "Stop"),
        );
        self.listen(buttons, &on, &off);
    }

    /// Sends the first input to some parts while all of the buttons are down, and
    /// the second one while they are not.
    fn obey(&mut self, buttons: &[String], parts: &[&str], [on, off]: [&str; 2]) {
        let send = |input: &str| -> Vec<_> {
            let parts = parts.iter().map(|part| self.name(part));
            parts.map(|part| format!("{part},{input},,0,-1")).collect()
        };
        let (on, off) = (send(on), send(off));
        self.listen(buttons, &on, &off);
    }

    /// Does the first actions when all of the buttons are down, and the second ones
    /// when they are not. If the element is active at the start, it does the first ones
    /// then, and the buttons do the opposite.
    fn listen(&mut self, buttons: &[String], on: &[String], off: &[String]) {
        let when = |event, actions: &[String]| -> Vec<_> {
            let actions = actions.iter();
            actions.map(|action| (event, action.clone())).collect()
        };
        if self.active {
            let node = self.point("logic_auto", [0, 0, 8]).with("spawnflags", 1);
            self.add(connect(node, when("OnMapSpawn", on)));
        }
        if buttons.is_empty() {
            return;
        }
        let (on, off) = if self.active { (off, on) } else { (on, off) };
        let outputs = [
            when("OnAllTrue", on),
            when("OnMixed", off),
            when("OnAllFalse", off),
        ];
        let node = self.point("logic_branch_listener", [0, 0, 8]);
        let node = node.with("targetname", self.name("listener"));
        let node =
            (BRANCHES.iter().zip(buttons)).fold(node, |node, (key, button)| node.with(key, button));
        self.add(connect(node, outputs.into_iter().flatten()));
    }

    /// What everything that opens doors has: it remembers its own state for them,
    /// and turns its lights on and off.
    fn state(&mut self) {
        let (pressed, toggle) = (self.name("pressed"), self.name("toggle"));
        let node = self
            .point("logic_branch", [0, 0, 24])
            .with("targetname", &pressed)
            .with("InitialValue", 0);
        self.add(node);
        let lights = self.name(LIGHTS);
        let node = self
            .point("env_texturetoggle", [0, 0, 32])
            .with("targetname", &toggle)
            .with("target", lights);
        self.add(node);
    }

    /// What changes the state of [`Builder::state`] when something happens.
    fn turn(&self, event: &'static str, on: bool) -> [(&'static str, String); 2] {
        let on = i32::from(on);
        let set = |name, input| output(event, &self.name(name), &format!("{input},{on}"), 0);
        [set("pressed", "SetValue"), set("toggle", "SetTextureIndex")]
    }

    /// State and sounds of a button, and what the part that moves has to do.
    fn press(&mut self) -> Vec<(&'static str, String)> {
        self.sound("down", "Portal.button_down", [0, 0, 8]);
        self.sound("up", "Portal.button_up", [0, 0, 8]);
        self.state();
        let mut outputs = vec![
            output("OnOpen", &self.name("down"), "PlaySound", 0),
            output("OnClose", &self.name("up"), "PlaySound", 0),
        ];
        outputs.extend(self.turn("OnOpen", true));
        outputs.extend(self.turn("OnClose", false));
        outputs
    }

    /// Large button that something has to hold down.
    fn button(&mut self) {
        self.scenery("models/props/button_base_reference.mdl", [0; 3], 90);
        let plate = self.name("plate");
        let outputs = self.press();
        let node = self
            .volume("func_door", material::NODRAW, [[-30, -29, 1], [30, 29, 10]])
            .with("targetname", &plate)
            .with("movedir", "90 0 0")
            .with("speed", 25)
            .with("lip", 0)
            .with("wait", -1)
            .with("dmg", 0)
            .with("spawnflags", 0);
        self.add(connect(node, outputs));
        let top = "models/props/button_top_reference.mdl";
        let node = self
            .model("prop_dynamic", top, 0, [0, 0, 2], [0; 3])
            .with("parentname", &plate);
        self.add(node);

        // One volume for cubes and one for people. While one is busy the other
        // is off, so the button does not go up when only one of them leaves.
        let cubes = [[-4, -4, 15], [4, 4, 17]];
        let people = [[-24, -24, 14], [24, 24, 16]];
        for (name, other, area, flags) in [
            ("cubes", "people", cubes, 76),
            ("people", "cubes", people, 1),
        ] {
            let (name, other) = (self.name(name), self.name(other));
            let outputs = vec![
                output("OnStartTouch", &other, "Disable", 0),
                output("OnStartTouch", &plate, "Open", 0),
                output("OnEndTouchAll", &other, "Enable", 0),
                output("OnEndTouchAll", &plate, "Close", 0),
            ];
            let settings = |node: Node| {
                let node = node.with("targetname", name).with("wait", 1);
                if flags == 1 {
                    node
                } else {
                    node.with("filtername", CUBE_FILTER)
                }
            };
            self.trigger("trigger_multiple", area, flags, settings, outputs);
        }
    }

    /// Button that somebody presses by hand. It stays down for some seconds, or
    /// forever if they are zero.
    fn pedestal_button(&mut self, seconds: u8) {
        let switch = self.name("switch");
        let node = self
            .model(
                "prop_dynamic",
                "models/props/switch001.mdl",
                0,
                [0; 3],
                [0; 3],
            )
            .with("targetname", &switch);
        self.add(node);
        let mut outputs = self.press();
        outputs.extend([
            output("OnOpen", &switch, "SetAnimation,down", 0),
            output("OnClose", &switch, "SetAnimation,up", 0),
        ]);
        if seconds > 0 {
            let (timer, tick) = (self.name("timer"), self.name("tick"));
            self.sound("tick", "Portal.room1_TickTock", [0, 0, 40]);
            let node = self
                .point("logic_timer", [0, 0, 56])
                .with("targetname", &timer)
                .with("StartDisabled", 1)
                .with("UseRandomTime", 0)
                .with("RefireTime", 1);
            self.add(connect(node, [output("OnTimer", &tick, "PlaySound", 0)]));
            outputs.extend([
                output("OnOpen", &timer, "Enable", 0),
                output("OnClose", &timer, "Disable", 0),
            ]);
        }
        // An invisible door that does not move is what reacts to the use key and
        // counts the time.
        let wait = if seconds > 0 { i32::from(seconds) } else { -1 };
        let node = self
            .volume(
                "func_door_rotating",
                material::NODRAW,
                [[-12, -16, 32], [12, 16, 64]],
            )
            .with("targetname", self.name("button"))
            .with("angles", "0 0 0")
            .with("distance", 0)
            .with("speed", 500)
            .with("wait", wait)
            .with("lip", 0)
            .with("dmg", 0)
            // Silent, only moves with the use key.
            .with("spawnflags", 4432);
        self.add(connect(node, outputs));
    }

    /// Name of the cube of this element.
    fn cube_name(&self) -> String {
        format!("{CUBE}_{}", self.prefix)
    }

    /// A cube that can be carried.
    fn cube(&mut self, at: [i32; 3], cube: CubeType, outputs: Vec<(&'static str, String)>) {
        let (path, skin) = match cube {
            CubeType::Storage => ("models/props/metal_box.mdl", 0),
            CubeType::Companion => ("models/props/metal_box.mdl", 1),
            CubeType::Sphere => ("models/props/sphere.mdl", 0),
        };
        let name = self.cube_name();
        let node = self
            .model("prop_physics", path, skin, at, [0; 3])
            .with("targetname", name)
            .with("spawnflags", 256)
            .with("physdamagescale", "0.1")
            .with("inertiaScale", "1.0");
        self.add(connect(node, outputs));
    }

    /// Tube that drops a cube, destroys the one from before and prepares the next one.
    fn dropper(&mut self, element: Element) {
        self.dig([-56, -56, 0], [56, 56, 248]);
        let (cover, plug) = (self.name("cover"), self.name("plug"));
        let (exit, maker) = (self.name("mouth"), self.name("maker"));
        let (relay, dissolver) = (self.name("drop"), self.name("dissolver"));
        // Tells the cube in the room from the one that waits in the tube.
        let dropped = format!("{}_out", self.cube_name());
        for (name, path) in [
            ("tube", "models/props/box_dropper.mdl"),
            ("cover", "models/props/box_dropper_cover.mdl"),
        ] {
            let name = self.name(name);
            let node = self
                .model("prop_dynamic", path, 0, [0, 0, -92], [0; 3])
                .with("targetname", name);
            self.add(node);
        }
        // Holds the next cube while the cover closes.
        let node = self
            .volume(
                "func_brush",
                material::NODRAW,
                [[-48, -48, -100], [48, 48, -96]],
            )
            .with("targetname", &plug)
            .with("StartDisabled", 1);
        self.add(node);

        let node = self
            .point("logic_relay", [0, 0, -80])
            .with("targetname", &relay);
        let outputs = [
            output("OnTrigger", &cover, "SetAnimation,open", 0),
            output("OnTrigger", &exit, "Enable", 0),
            output("OnTrigger", &plug, "Disable", 0),
            output("OnTrigger", &dissolver, "Dissolve", 0),
        ];
        self.add(connect(node, outputs));
        let node = self
            .point("env_entity_dissolver", [0, 0, -80])
            .with("targetname", &dissolver)
            .with("target", &dropped)
            // The same as in emancipation grids.
            .with("dissolvetype", 0)
            .with("magnitude", 0);
        self.add(node);
        let rename = format!("AddOutput,targetname {dropped}");
        let outputs = vec![
            output("OnEndTouch", "!activator", &rename, 0),
            output("OnEndTouch", &maker, "ForceSpawn", 0),
            output("OnEndTouch", &cover, "SetAnimation,close", 0),
            output("OnEndTouch", &plug, "Enable", 0),
            output("OnEndTouch", &plug, "Disable", 2),
            output("OnEndTouch", "!self", "Disable", 0),
            output("OnTrigger", "!activator", "Wake", 0),
        ];
        let area = [[-56, -56, -104], [56, 56, 32]];
        let settings = |node: Node| {
            node.with("targetname", &exit)
                .with("filtername", CUBE_FILTER)
                .with("StartDisabled", 1)
                .with("wait", 1)
        };
        self.trigger("trigger_multiple", area, 8, settings, outputs);

        let template = self.name("template");
        // Drops the next one when something destroys this one.
        let outputs = element
            .respawn
            .then(|| output("OnUser1", &relay, "Trigger", 0));
        self.cube([0, 0, 200], element.cube, outputs.into_iter().collect());
        // The editor shows it on the floor, where it falls.
        let floor = self.at([0, 0, 21 - self.reach]);
        if let Some(cube) = self.parts.look.models.last_mut() {
            cube.origin = floor;
        }
        let node = self
            .point("point_template", [0, 0, 200])
            .with("targetname", &template)
            .with("Template01", self.cube_name())
            // Keeps the name of the copies, which the filters look for.
            .with("spawnflags", 2);
        self.add(node);
        let node = self
            .point("env_entity_maker", [0, 0, 200])
            .with("targetname", &maker)
            .with("EntityTemplate", &template)
            .with("angles", "0 0 0")
            .with("spawnflags", 0);
        self.add(node);
        let node = self.point("logic_auto", [0, 0, -72]).with("spawnflags", 1);
        self.add(connect(
            node,
            [output("OnMapSpawn", &maker, "ForceSpawn", 0)],
        ));
        if self.active {
            let node = self
                .point("logic_relay", [0, 0, -64])
                .with("targetname", ENTERED);
            self.add(connect(node, [output("OnTrigger", &relay, "Trigger", 0)]));
        }
    }

    /// Pedestal that offers a portal gun.
    fn pedestal(&mut self, full: bool) {
        let lamp = self.name("light");
        let stand = self.name("stand");
        for (name, path, solid) in [
            ("base", "models/props/pedestal_base_reference.mdl", true),
            ("stand", "models/props/pedestal_center_reference.mdl", false),
        ] {
            let name = self.name(name);
            let node = self
                .model("prop_dynamic", path, 0, [0, 0, -4], [0; 3])
                .replace("solid", if solid { 6 } else { 0 })
                .with("targetname", name)
                // The origin is under the floor, where there is no light.
                .with("lightingorigin", &lamp)
                // The base has parts under the floor, whose shadows would be over it.
                .with("disableshadows", i32::from(solid));
            self.add(node);
        }
        let node = self
            .point("info_lighting_relative", [24, 0, 24])
            .with("targetname", &lamp);
        self.add(node);
        let node = self
            .model(
                "weapon_portalgun",
                "models/weapons/w_portalgun.mdl",
                0,
                [-14, 0, 43],
                [0, 180, -90],
            )
            .with("CanFirePortal1", 1)
            .with("CanFirePortal2", i32::from(full))
            // Stays in the air until somebody takes it.
            .with("spawnflags", 1);
        self.add(node);
        self.sound("opening", "Buttons.snd22", [0, 0, 8]);
        let outputs = vec![
            output("OnStartTouch", &stand, "SetAnimation,open", 0),
            output("OnStartTouch", &self.name("opening"), "PlaySound", 0),
        ];
        let area = [[-96, -96, 0], [96, 96, 52]];
        self.trigger("trigger_once", area, 1, |node| node, outputs);
    }
    /// Field that destroys cubes and portals, with a post at each end of every row. It has
    /// buttons if something turns it on and off.
    fn grid(&mut self, hazard: Hazard, has_buttons: bool) {
        let tiles = std::mem::take(&mut self.tiles);
        let is_named = has_buttons || !self.active;
        self.barrier(&tiles, self.weave, hazard, is_named);
    }

    /// Emancipation grid across a corridor, at `x`.
    fn field(&mut self, x: i32) {
        let weave = [self.towards([0, 1, 0]), Side::Up];
        self.barrier(&[self.at([x, 0, 64])], weave, Hazard::Emancipation, false);
        self.parts.look.glass = Some(self.area([x - 1, -54, 0], [x + 1, 54, 128]));
    }

    /// Field that fills the blocks around some points of the world, with a post at both ends
    /// of each row. The directions are the ones of [`Element::weave`]. What can be turned on
    /// and off has the names of [`FIELD`].
    fn barrier(&mut self, tiles: &[[i32; 3]], weave: [Side; 2], hazard: Hazard, is_named: bool) {
        let [across, next] = weave;
        // The ones in a corridor are always on.
        let is_on = self.active || !is_named;
        let through = cross(across.normal(), next.normal());
        let is = |side: &Side| side.normal() == through;
        let through = Side::ALL.into_iter().find(is).unwrap_or(self.edge);
        let moved = |at: [i32; 3], side: Side, by: i32| {
            [0, 1, 2].map(|axis| at[axis] + side.normal()[axis] * by)
        };
        let named = |node: Node, name: Option<String>| match name {
            Some(name) => node.with("targetname", name),
            None => node,
        };
        let [field, haze, hum] = FIELD.map(|part| is_named.then(|| self.name(part)));
        let inside = match hazard {
            Hazard::Force => material::INVISIBLE,
            _ => material::TRIGGER,
        };
        let mut solids = Vec::new();
        for at in tiles {
            let half = through
                .normal()
                .map(|part| if part == 0 { BLOCK_SIZE / 2 } else { 1 });
            let min = [0, 1, 2].map(|axis| at[axis] - half[axis]);
            let max = [0, 1, 2].map(|axis| at[axis] + half[axis]);
            solids.push(solid(&Brush::plain(min, max, inside), self.ids));
            if hazard == Hazard::Emancipation {
                let [pitch, yaw, roll] = angles_of(across.opposite(), next);
                let node = entity("info_particle_system", *at, self.ids)
                    .with("angles", format_args!("{pitch} {yaw} {roll}"))
                    .with("effect_name", "portal_cleanser")
                    .with("start_active", i32::from(is_on));
                self.add(named(node, haze.clone()));
            }
            for (side, forward) in [(across.opposite(), through), (across, through.opposite())] {
                if tiles.contains(&moved(*at, side, BLOCK_SIZE)) {
                    continue;
                }
                let post = Model {
                    path: "models/props/portal_cleanser_1.mdl",
                    skin: 0,
                    origin: moved(*at, side, 54),
                    angles: angles_of(forward, next),
                };
                let [pitch, yaw, roll] = post.angles;
                let node = entity("prop_static", post.origin, self.ids)
                    .with("angles", format_args!("{pitch} {yaw} {roll}"))
                    .with("model", post.path)
                    .with("skin", post.skin)
                    .with("solid", 6);
                self.add(node);
                self.parts.look.models.push(post);
            }
        }
        let Some(first) = tiles.first() else {
            return;
        };
        let node = match hazard {
            Hazard::Emancipation => entity("trigger_portal_cleanser", *first, self.ids)
                // Players and everything else, except debris.
                .with("spawnflags", 65),
            Hazard::Laser => entity("trigger_hurt", *first, self.ids)
                // Only players.
                .with("spawnflags", 1)
                .with("damage", 900)
                .with("damagecap", 20)
                .with("damagemodel", 0)
                // Energy beam.
                .with("damagetype", 1024)
                .with("nodmgforce", 0),
            // The shots of the portal gun go through this material.
            Hazard::Force => entity("func_brush", *first, self.ids)
                .with("spawnflags", 2)
                .with("Solidity", 0),
        };
        let node = node.with("StartDisabled", i32::from(!is_on));
        self.add(named(node, field).with_children(solids));
        if hazard == Hazard::Emancipation {
            return;
        }

        let sheets = rows(tiles, across)
            .into_iter()
            .map(|row| sheet(row, across, next, hazard, self.ids))
            .collect::<Vec<_>>();
        let node = entity("func_brush", *first, self.ids)
            .with("spawnflags", 2)
            .with("StartDisabled", i32::from(!is_on))
            // Never solid.
            .with("Solidity", 1)
            .with("vrad_brush_cast_shadows", 0)
            // The beams tremble.
            .with("renderfx", if hazard == Hazard::Laser { 15 } else { 0 });
        self.add(named(node, haze).with_children(sheets));

        let middle = [0, 1, 2].map(|axis| {
            let places = tiles.iter().map(|at| at[axis]);
            let ends = places.clone().min().zip(places.max());
            ends.map_or(first[axis], |(min, max)| i32::midpoint(min, max))
        });
        let node = entity("ambient_generic", middle, self.ids)
            .with("message", "ambient/machines/combine_shield_touch_loop1.wav")
            .with("health", 10)
            .with("pitch", 100)
            .with("pitchstart", 100)
            .with("radius", 354)
            // Starts silent if it is off.
            .with("spawnflags", if is_on { 0 } else { 16 });
        self.add(named(node, hum));
        // shortcut: lasers that buttons turn off shine on nothing, because there are few
        // lights that can change. Give them a named light if that is missed.
        if hazard == Hazard::Laser && !is_named {
            let node = entity("light", middle, self.ids)
                .with("_light", "255 70 70 100")
                .with("_lightHDR", "172 95 83 150")
                .with("_lightscaleHDR", 1);
            let attenuation = EVEN_ATTENUATION.into_iter();
            let node = attenuation.fold(node, |node, (key, value)| node.with(key, value));
            self.add(node);
        }
    }

    /// Keeps portals from opening behind a machine.
    fn no_portals(&mut self) {
        let area = self.block(0, 2, 45);
        let node = self.volume("func_noportal_volume", material::INVISIBLE, area);
        self.add(node);
    }

    /// Machine that fires an energy ball, and another one when it is gone. It
    /// stops for good when a catcher takes its ball.
    fn launcher(&mut self) {
        let (housing, launcher) = (self.name("housing"), self.name("launcher"));
        let tag = self.name("tag");
        let angles = self.outwards();
        let path = "models/props/combine_ball_launcher.mdl";
        let node = self
            .model("prop_dynamic", path, 0, self.off(0, 0, 0), angles)
            .with("targetname", &housing)
            .with("disableshadows", 1);
        self.add(node);
        self.no_portals();
        // As in the original maps, people collide with a box and not with the arms.
        let [a, b] = self.block(0, 40, 32);
        let [min, max] = self.area(a, b);
        let clip = solid(&Brush::plain(min, max, material::PLAYER_CLIP), self.ids);
        self.detail(vec![clip]);
        // The shape of the model is a ring, and balls that come back would go into it. New
        // ones appear right ahead of this.
        let plug = self.tube([0; 2], [0, 28], [20; 2], material::INVISIBLE);
        let node = self
            .point("func_brush", self.off(14, 0, 0))
            .with("Solidity", 2)
            .with("disableshadows", 1)
            .with_children([plug]);
        self.add(node);
        let node = self
            .point("point_energy_ball_launcher", self.off(44, 0, 0))
            .with("targetname", &launcher)
            .with("angles", self.angles(angles))
            .with("ballcount", 1)
            .with("minspeed", 200)
            .with("maxspeed", 200)
            .with("ballradius", 12)
            .with("balltype", "Combine Energy Ball 1")
            .with("ballrespawntime", 2)
            .with("BallLifetime", 16)
            .with("MinLifeAfterPortal", 6)
            .with("spawnflags", 0);
        let fired = [
            output("OnPostSpawnBall", &housing, "SetAnimation,close", 0),
            output("OnPostSpawnBall", &tag, "Enable", 0),
        ];
        self.add(connect(node, fired));
        // Each ball learns how to stop the launcher it came from, and the catchers
        // tell it to do so. It works only once for each ball, so balls that come
        // back from somewhere else are left alone.
        let lesson = format!("AddOutput,OnUser1 {launcher}:Disable::0:-1");
        let outputs = vec![
            output("OnTrigger", "!activator", &lesson, 0),
            output("OnTrigger", "!self", "Disable", 0),
        ];
        let settings = |node: Node| {
            node.with("targetname", &tag)
                .with("filtername", BALL_FILTER)
                .with("StartDisabled", 1)
                .with("wait", 1)
        };
        let area = self.block(24, 120, 24);
        self.trigger("trigger_multiple", area, 8, settings, outputs);
        let node = self
            .point("light", self.off(8, 0, 0))
            .with("_light", "218 76 26 200")
            .with("_lightHDR", "218 76 26 50")
            .with("_lightscaleHDR", 1)
            .with("_quadratic_attn", 1);
        self.add(node);
    }

    /// Machine that waits for an energy ball and never lets it go.
    fn catcher(&mut self) {
        // The ball flies into the wall, where the trigger takes it.
        let [a, b] = self.block(-112, 0, 16);
        self.dig(a, b);
        for (from, to) in [
            ([-64, -64], [64, -16]),
            ([-64, 16], [64, 64]),
            ([-64, -16], [-16, 16]),
            ([16, -16], [64, 16]),
        ] {
            let corners = [
                [from[0], from[1]],
                [to[0], from[1]],
                [to[0], to[1]],
                [from[0], to[1]],
            ];
            let corners = corners.map(|[a, b]| self.at(self.off(0, a, b))).to_vec();
            self.parts.look.panels.push(Panel {
                corners,
                side: self.side.opposite(),
                material: material::for_surface(self.wall, self.side.opposite()),
            });
        }
        self.no_portals();
        self.state();

        let (housing, ball) = (self.name("housing"), self.name("ball"));
        let (glow, trap) = (self.name("glow"), self.name("trap"));
        let angles = self.outwards();
        let path = "models/props/combine_ball_catcher.mdl";
        let node = self
            .model("prop_dynamic", path, 0, self.off(-1, 0, 0), angles)
            .with("targetname", &housing)
            // The shadow would be a black square on the wall.
            .with("disableshadows", 1);
        self.add(node);
        // The ball it shows afterwards is a model, which takes the place that
        // the housing has for it when the map starts.
        let path = "models/effects/combineball.mdl";
        let node = self
            .model("prop_dynamic", path, 0, self.off(8, 0, 0), angles)
            .replace("solid", 0)
            .with("targetname", &ball)
            .with("parentname", &housing)
            .with("disableshadows", 1)
            .with("StartDisabled", 1);
        self.add(node);
        // Only seen in the game.
        self.parts.look.models.pop();
        for (sprite, scale, mode) in [
            ("materials/sprites/physring1.vmt", "1.5", 5),
            ("materials/sprites/glow01.vmt", "2", 9),
        ] {
            let node = self
                .point("env_sprite", self.off(8, 0, 0))
                .with("targetname", &glow)
                .with("parentname", &housing)
                .with("model", sprite)
                .with("scale", scale)
                .with("rendermode", mode)
                .with("renderfx", 15)
                .with("rendercolor", "255 255 255")
                .with("renderamt", 255)
                .with("framerate", 30)
                .with("HDRColorScale", "1.0")
                .with("spawnflags", 0);
            self.add(node);
        }
        let node = self
            .point("logic_auto", self.off(24, 0, 0))
            .with("spawnflags", 1);
        let place = "SetParentAttachment,ball_attachment";
        let outputs = [&ball, &glow].map(|part| output("OnMapSpawn", part, place, 0));
        self.add(connect(node, outputs));

        // Shows where the ball has to come from.
        let beam = self.name("beam");
        let node = self
            .point("point_spotlight", self.off(8, 0, 0))
            .with("targetname", &beam)
            .with("angles", self.angles(angles))
            .with("spotlightlength", self.reach)
            .with("spotlightwidth", 32)
            .with("rendercolor", "218 76 26")
            .with("renderamt", 255)
            .with("HDRColorScale", "1.0")
            // On from the start, and without a light that moves.
            .with("spawnflags", 3);
        self.add(node);

        let mut outputs = vec![
            output("OnTrigger", "!activator", "FireUser1", 0),
            // Later, so that the ball still has time to stop its launcher.
            ("OnTrigger", "!activator,Kill,,0.1,-1".to_owned()),
            output("OnTrigger", &beam, "LightOff", 0),
            output("OnTrigger", &trap, "Disable", 0),
            output("OnTrigger", &ball, "Enable", 0),
            output("OnTrigger", &glow, "ShowSprite", 0),
            output("OnTrigger", &housing, "SetAnimation,close", 0),
            output("OnTrigger", &housing, "SetAnimation,closed", 2),
        ];
        outputs.extend(self.turn("OnTrigger", true));
        let settings = |node: Node| {
            node.with("targetname", &trap)
                .with("filtername", BALL_FILTER)
                .with("wait", 1)
        };
        let area = self.block(-77, 11, 39);
        self.trigger("trigger_multiple", area, 8, settings, outputs);
    }

    /// Portal that is already there, between two metal plates. It starts closed, as
    /// in the original maps.
    fn portal(&mut self, is_orange: bool) {
        let mut angles = self.outwards();
        if !matches!(self.side, Side::Up | Side::Down) {
            [_, _, angles[2]] = angles_of(self.side.opposite(), self.edge);
        }
        let frame = "models/props/autoportal_frame/autoportal_frame.mdl";
        let plates = self.model("prop_static", frame, 0, self.off(12, 0, 0), angles);
        self.add(plates);
        // Upright, it is close to the floor, so that one can walk through it.
        let lower = if self.edge == Side::Up { 8 } else { 0 };
        let node = self
            .point("prop_portal", self.off(0, 0, -lower))
            .with("targetname", self.name("portal"))
            .with("angles", self.angles(angles))
            .with("PortalTwo", i32::from(is_orange))
            .with("Activated", 0);
        self.add(node);
    }

    /// Platform that follows a beam of light to the other wall and back. It waits a
    /// moment at each end.
    fn platform(&mut self) {
        // Heights from the original map, where the floor beside it is at zero.
        let floor = BLOCK_SIZE;
        let half = BLOCK_SIZE / 2;
        let far = -self.reach;
        let [train, go, beam, target] =
            ["train", "go", "beam", "target"].map(|part| self.name(part));
        // The glass one stands on. The model is only its frame, which is 7 units wide.
        let glass = self.area([-half - 58, -58, floor + 1], [58 - half, 58, floor + 5]);
        let glass = solid(&pane(glass), self.ids);
        let node = self
            .point("func_tracktrain", [-half, 0, floor + 4])
            .with("targetname", &train)
            .with("target", self.name("near"))
            .with("startspeed", 50)
            .with("speed", 0)
            .with("wheels", 50)
            .with("height", 0)
            .with("dmg", 15)
            // Never turns.
            .with("orientationtype", 0)
            .with("velocitytype", 0)
            // The player cannot drive it.
            .with("spawnflags", 2)
            .with("volume", "0.85")
            .with("MoveSound", "Portal.horizontal_lift_move")
            .with("MoveSoundMinPitch", 80)
            .with("MoveSoundMaxPitch", 100)
            .with_children([glass]);
        self.add(node);
        let path = "models/props/light_rail_platform.mdl";
        let node = self
            .model("prop_dynamic", path, 0, [-half, 0, floor - 37], [0, 0, 0])
            .with("parentname", &train);
        self.add(node);
        for (x, yaw) in [(0, 0), (far, 180)] {
            let emitter = "models/props/light_rail_wall_emitter.mdl";
            self.scenery(emitter, [x, 0, floor - 28], yaw);
        }
        let node = self
            .point("env_beam", [-4, 0, floor - 26])
            .with("targetname", &beam)
            .with("LightningStart", &beam)
            .with("LightningEnd", &target)
            .with("texture", "materials/Effects/laser1.vmt")
            .with("TextureScroll", 15)
            .with("BoltWidth", 4)
            .with("rendercolor", DIM_BEAM)
            .with("renderamt", 255)
            .with("life", 0)
            // Visible from the start.
            .with("spawnflags", 1);
        self.add(node);
        let node = self
            .point("info_target", [far + 4, 0, floor - 26])
            .with("targetname", target);
        self.add(node);

        // Only the relay of the way it goes next is on, so that a platform that was
        // stopped halfway goes on the same way.
        let relay = |builder: &mut Self, name: &str, is_off: bool, outputs: Vec<_>| {
            let node = builder
                .point("logic_relay", [-half, 0, floor + 16])
                .with("targetname", name)
                .with("StartDisabled", i32::from(is_off))
                // Can be triggered again at once.
                .with("spawnflags", 2);
            builder.add(connect(node, outputs));
        };
        let ways = ["forward", "back"].map(|way| self.name(way));
        let both = ways
            .iter()
            .map(|way| output("OnTrigger", way, "Trigger", 0));
        relay(self, &go, true, both.collect());
        for (way, input, is_off) in [
            (&ways[0], "StartForward", false),
            (&ways[1], "StartBackward", true),
        ] {
            let start = output("OnTrigger", &train, input, 0);
            relay(self, way, is_off, vec![start]);
        }
        let [forward, back] = &ways;
        for (name, next, x, leave, arrive) in [
            ("near", Some("far"), -half, forward, back),
            ("far", None, far + half, back, forward),
        ] {
            let mut outputs = vec![
                output("OnPass", arrive, "Disable", 0),
                output("OnPass", leave, "Enable", 0),
                output("OnPass", &go, "Trigger", 3),
            ];
            let mut node = self
                .point("path_track", [x, 0, floor + 4])
                .with("targetname", self.name(name))
                .with("orientationtype", 0);
            if let Some(next) = next {
                node = node.with("target", self.name(next));
            } else {
                // Not at the other end: that one may also say so when it leaves, and
                // the path ends there anyway.
                outputs.push(output("OnPass", &train, "Stop", 0));
            }
            self.add(connect(node, outputs));
        }
    }

    /// Pit behind a lift or a panel, with a grate at the top and a lamp at the bottom.
    /// The distances are the ones to the face. `light` is how strong it is, without
    /// and with HDR.
    fn pit(&mut self, top: i32, lamp: i32, light: [i32; 2]) {
        // What is around the pit holds the element when it is in.
        let half = BLOCK_SIZE / 2 - 4;
        let [a, b] = self.block(-lamp, top, half);
        self.dig(a, b);
        let mut pieces = vec![
            (self.block(-16, -15, half), material::GRATE),
            (self.block(-lamp, 1 - lamp, half), material::ORANGE_LAMP),
        ];
        for (low, high, material) in [
            (-16, top, material::PIT_FRAME),
            (-lamp, -16, material::PIT_GLOW),
        ] {
            for end in [-half, half - 1] {
                let along = [self.off(low, end, -half), self.off(high, end + 1, half)];
                let across = [self.off(low, -half, end), self.off(high, half, end + 1)];
                pieces.extend([(along, material), (across, material)]);
            }
        }
        let solids = pieces.into_iter().map(|([a, b], material)| {
            let [min, max] = self.area(a, b);
            let brush = Brush::plain(min, max, material);
            if material == material::PIT_GLOW {
                glow(&brush, self.side, self.ids)
            } else {
                solid(&brush, self.ids)
            }
        });
        let solids = solids.collect();
        self.detail(solids);
        // Not too close to the grate.
        let node = self.point("light", self.off((92 - lamp).min(-60), 0, -32));
        self.add(orange(node, light));
    }

    /// Round part between two distances from the face, around a point of it. It has a radius
    /// at each end.
    fn tube(
        &mut self,
        [a, b]: [i32; 2],
        ends: [i32; 2],
        radii: [i32; 2],
        material: &'static str,
    ) -> Node {
        let [back, front] = [0, 1]
            .map(|end| round(radii[end]).map(|[x, y]| self.at(self.off(ends[end], a + x, b + y))));
        // The picture of the ones that glow ends where they do.
        let shift = if material == material::PISTON_GLOW {
            [0, front[0][2] * 4]
        } else {
            [0; 2]
        };
        let cover = |index| match index {
            0 | 1 => (material::NODRAW, [0; 2]),
            _ => (material, shift),
        };
        prism_with([&back, &front], cover, self.ids)
    }

    /// Piston as in the original maps, under something that goes `travel` units out of the
    /// wall and is at the distance `top` when it is out. Returns the section that moves with
    /// it, and what the door that moves it at that speed has to tell the section in the middle.
    /// Makes the others: the one that stays in the wall is between the distances `base`.
    fn piston(
        &mut self,
        top: i32,
        travel: i32,
        base: [i32; 2],
        metal: &'static str,
        speed: i32,
    ) -> (Vec<Node>, [(&'static str, String); 2]) {
        let [thin, middle, wide] = PISTON;
        let piston = material::PISTON;
        let collar = material::COLLAR;
        let [bottom, end] = base;
        let fixed = vec![
            self.tube([0; 2], [bottom, end - COLLAR], [wide; 2], metal),
            self.tube([0; 2], [end - COLLAR, end], [wide, middle], collar),
        ];
        self.detail(fixed);

        // In, the rings are right on top of each other.
        let reach = top - COLLAR - travel / 2;
        let foot = end - COLLAR;
        let stage = self.name("stage");
        let solids = [
            self.tube([0; 2], [foot, reach - COLLAR], [middle; 2], piston),
            self.tube([0; 2], [reach - COLLAR, reach], [middle, thin], collar),
        ];
        let inwards = self.inwards();
        let node = self
            .point("func_door", self.off(reach, 0, 0))
            .with("targetname", &stage)
            .with("movedir", inwards)
            .with("spawnflags", 1)
            .with("lip", reach - foot - travel / 2)
            // Half as far in the same time.
            .with("speed", speed / 2)
            .with("wait", -1)
            .with("dmg", 0)
            .with_children(solids);
        self.add(node);

        let moving = vec![
            self.tube([0; 2], [reach - COLLAR, top - COLLAR], [thin; 2], piston),
            self.tube([0; 2], [top - COLLAR, top], [thin, middle], collar),
        ];
        let orders = [("OnOpen", "Open"), ("OnClose", "Close")];
        (
            moving,
            orders.map(|(event, input)| output(event, &stage, input, 0)),
        )
    }

    /// Direction into the wall, for what moves.
    fn inwards(&self) -> String {
        let pitch = match self.side {
            Side::Down => 90,
            Side::Up => -90,
            _ => 0,
        };
        self.angles([pitch, 0, 0])
    }

    /// Platform on a piston, which rests on the floor and goes up some blocks.
    fn lift(&mut self, element: Element, reacts_to_weight: bool) {
        let [pit, lamp] = PIT_DEPTHS;
        self.pit(0, lamp, [100, 150]);
        // As with the stairs, the tools see it up, with the glass level with the
        // higher floor.
        let [low, top] = [element.low, element.height].map(|end| i32::from(end) * BLOCK_SIZE);
        let base = top - 8;
        // Nobody wants to wait that long for the high ones.
        let speed = if top - low > 4 * BLOCK_SIZE { 40 } else { 20 };
        let (mut solids, orders) = self.piston(
            base,
            top - low,
            [-lamp, COLLAR - pit],
            material::PISTON_GLOW,
            speed,
        );
        // Where the part that moves ends.
        let foot = base - 2 * COLLAR - (top - low) / 2;
        // The edges are hidden in the frame, which starts at 56.
        let glass = pane(self.area([-57, -57, top - 4], [57, 57, top]));
        solids.push(solid(&glass, self.ids));
        let piston = self.name("piston");
        let node = self
            .point("func_door", [0, 0, top / 2])
            .with("targetname", &piston)
            // Down, starting there, until it covers the pit. The edge of the floor is
            // under it, so the glass stays one unit below, inside the frame. The distance
            // is the height of the whole thing without the lip.
            .with("movedir", "90 0 0")
            .with("spawnflags", 1)
            .with("lip", low - foot - 1)
            .with("speed", speed)
            .with("wait", -1)
            .with("dmg", 0)
            .with("noise1", "apc_engine_start")
            .with("noise2", "apc_engine_stop")
            .with_children(solids);
        self.add(connect(node, orders));
        // The rails of the model are at the sides of the way out.
        let path = "models/props/lift_platform.mdl";
        let node = self
            .model("prop_dynamic", path, 0, [0, 0, base], [0, 90, 0])
            .with("parentname", &piston);
        self.add(node);
        if reacts_to_weight {
            let area = [[-56, -56, top], [56, 56, top + 92]];
            // To the other end, and back when nobody is there.
            let [away, back] = if self.active {
                ["Open", "Close"]
            } else {
                ["Close", "Open"]
            };
            let outputs = vec![
                output("OnTrigger", &piston, away, 0),
                output("OnEndTouch", &piston, back, 3),
            ];
            let settings = |node: Node| node.with("parentname", &piston).with("wait", 1);
            // Only people.
            self.trigger("trigger_multiple", area, 1, settings, outputs);
        }
    }

    /// Pit behind a panel, with a weak light.
    fn dim_pit(&mut self) {
        let [depth, _] = PIT_DEPTHS;
        self.pit(-material::HAZARD_HEIGHT, depth, [40, 60]);
        // The lamp is close and would be too bright, so only that light shines. The
        // tools take away what this touches, so it stays off the lamp.
        let [a, b] = self.block(4 - depth, 5 - depth, BLOCK_SIZE / 2 - 4);
        let [min, max] = self.area(a, b);
        let blocker = Brush::plain(min, max, material::BLOCK_LIGHT);
        let blocker = solid(&blocker, self.ids);
        self.detail(vec![blocker]);
    }

    /// Panel on a piston, as in the original maps, or a solid pillar.
    fn panel(&mut self, element: Element) {
        let half = BLOCK_SIZE / 2;
        let [low, out] = [element.low, element.height].map(|end| i32::from(end) * BLOCK_SIZE);
        let thick = material::HAZARD_HEIGHT;
        let front = self.side.opposite();
        let wall = self.wall;
        let [a, b] = self.block(-thick, 0, half);
        self.dig(a, b);
        // How far it goes into the solid blocks when it is out. As with the stairs,
        // the tools see it out.
        let speed = 50;
        let mut orders = Vec::new();
        let (root, solids) = if element.kind == ElementKind::Pillar {
            let root = 24;
            let [a, b] = self.block(-root, out, half);
            let [min, max] = self.area(a, b);
            self.show([min, max], front, [wall; 2]);
            let mut brush = Brush::plain(min, max, material::NODRAW);
            brush.sides = Side::ALL.map(|side| material::for_surface(wall, side));
            (root, vec![solid(&brush, self.ids)])
        } else {
            let [root, _] = PIT_DEPTHS;
            self.dim_pit();
            let [a, b] = self.block(out - thick, out, half);
            let plate = self.area(a, b);
            self.show(plate, front, [wall, Surface::NoPortal]);
            // The pit is not deep, so the part that stays in it is short.
            let base = [-root, -root + 40];
            let (mut solids, stage) =
                self.piston(out - thick, out - low, base, material::PISTON, speed);
            orders.extend(stage);
            solids.push(solid(&slab(plate, front, wall), self.ids));
            (root, solids)
        };
        let inwards = self.inwards();
        let name = self.name("panel");
        // As in the original maps, a hidden door that nothing touches moves the part
        // that people see and where portals go. The engine closes the portals on a
        // surface that moves.
        let core = self.block(-root, out - thick, 8);
        let node = self
            .volume("func_door", material::NODRAW, core)
            .with("targetname", &name)
            // In, starting there, until it is level with the surface around it. The
            // distance is the size of the door without the lip.
            .with("movedir", inwards)
            .with("spawnflags", 1 + 4 + 8)
            .with("lip", low + root - thick)
            .with("speed", speed)
            .with("wait", -1)
            .with("dmg", 0)
            .with("noise1", "apc_engine_start")
            .with("noise2", "apc_engine_stop");
        orders.extend(self.guard());
        self.add(connect(node, orders));
        self.refuse_portals(self.block(out - thick, out + 4, 45));
        if element.kind == ElementKind::Pillar {
            // Its sides. The part next to the wall is too short for a portal, and some may
            // be right beside it there.
            self.refuse_portals(self.block(32, out - thick, half + 4));
        }
        let node = self
            .point("func_brush", self.off(out / 2, 0, 0))
            .with("parentname", &name)
            .with("StartDisabled", 0)
            .with("Solidity", 0)
            .with("spawnflags", 2)
            .with_children(solids);
        self.add(node);
    }

    /// What a hidden door does so that no portal opens on what it moves. The engine swaps
    /// the last two in doors that start open, and here they do the same.
    fn guard(&self) -> [(&'static str, String); 4] {
        [
            ("OnOpen", "Activate"),
            ("OnClose", "Activate"),
            ("OnFullyOpen", "Deactivate"),
            ("OnFullyClosed", "Deactivate"),
        ]
        .map(|(event, input)| output(event, &self.name("guard"), input, 0))
    }

    /// Volume that goes with the hidden door `panel` and refuses portals while
    /// [`Self::guard`] says so.
    fn refuse_portals(&mut self, area: [[i32; 3]; 2]) {
        let (name, panel) = (self.name("guard"), self.name("panel"));
        let node = self
            .volume("func_noportal_volume", material::INVISIBLE, area)
            .with("targetname", name)
            .with("parentname", panel)
            // Inactive at the start.
            .with("spawnflags", 1);
        self.add(node);
    }

    /// Steps level with the floor, which rise over a pit with an orange lamp.
    fn stairs(&mut self) {
        let start = -BLOCK_SIZE / 2;
        let [length, height] = STEP;
        let [grate, lamp] = PIT_DEPTHS;
        let end = start + STEPS * length;
        self.dig([start, start, -grate], [end, -start, 0]);
        // Only the blocks right under the floor have others around them, so the
        // hole for the lamp needs its own walls.
        let border = 4;
        let [low, high] = [start + border, end - border];
        self.dig([low, low, -lamp], [high, -low, -grate]);
        // The lamp always shines for the tools, even through the steps. Its light
        // stays under the blocker, and two that can be turned off replace it.
        for (z, border, material) in [
            (-grate, 0, material::GRATE),
            (-lamp + border, border, material::BLOCK_LIGHT),
            (-lamp, border, material::ORANGE_LAMP),
        ] {
            let [low, high] = [start + border, end - border];
            let [min, max] = self.area([low, low, z], [high, -low, z + 1]);
            let solid = solid(&Brush::plain(min, max, material), self.ids);
            self.detail(vec![solid]);
        }
        // shortcut: the tools take 32 lights with different names, so a level
        // with more stairs does not compile. Share names if somebody needs it.
        let glow = self.name("glow");
        for x in [0, BLOCK_SIZE] {
            let node = self
                .point("light", [x, 0, 40 - lamp])
                .with("targetname", &glow)
                .with("_light", "218 76 26 1200")
                .with("_lightHDR", "218 76 26 600")
                .with("_lightscaleHDR", 1)
                .with("_quadratic_attn", 1)
                // Off at the start.
                .with("spawnflags", 1);
            self.add(node);
        }
        for step in 1..=STEPS {
            // The tools see them up, which is how the light has to be.
            let front = start + (step - 1) * length;
            let top = step * height;
            let bottom = top - material::HAZARD_HEIGHT;
            let tread = self.area([front, start, bottom], [front + length, -start, top]);
            self.show(tread, Side::Up, [Surface::Portal, Surface::NoPortal]);

            // Fills what is under the step, so that nothing gets there.
            let filling = [[front, start, 0], [front + length, -start, bottom]];
            let mut node = self
                .volume("func_door", material::INVISIBLE, filling)
                .with("targetname", self.name(&format!("step{step}")))
                // Down, starting there. The distance is the height of the whole
                // thing without the lip.
                .with("movedir", "90 0 0")
                .with("spawnflags", 1)
                .with("lip", grate)
                .with("speed", 100)
                .with("wait", -1)
                .with("dmg", 0);
            if step == STEPS {
                // One sound is enough for all of them. The light is off only while
                // the steps cover the pit, or it would shine through them.
                node = node
                    .with("noise1", "apc_engine_start")
                    .with("noise2", "apc_engine_stop");
                let outputs = [
                    output("OnClose", &glow, "TurnOn", 0),
                    // The engine swaps this one with `OnFullyOpen` in doors that
                    // start open, so it means that the steps are down.
                    output("OnFullyClosed", &glow, "TurnOff", 0),
                ];
                node = connect(node, outputs);
            }
            let mut solids = vec![solid(&slab(tread, Side::Up, Surface::Portal), self.ids)];
            // One pillar and two by turns, so that they are not all in a row.
            let pillars: &[i32] = if step % 2 == 0 { &[-32, 32] } else { &[0] };
            // They come out of wider ones that do not move.
            let (thin, wide, end) = (6, 8, -64);
            let piston = material::PISTON;
            let mut fixed = Vec::new();
            for y in pillars {
                let at = [*y, front + length / 2];
                solids.push(self.tube(at, [-grate, bottom], [thin; 2], piston));
                fixed.push(self.tube(at, [-grate, end - COLLAR], [wide; 2], piston));
                fixed.push(self.tube(at, [end - COLLAR, end], [wide, thin], material::COLLAR));
            }
            self.detail(fixed);
            self.add(node.with_children(solids));
        }
    }

    /// Hatch over a pit with fire, which kills people and destroys cubes. The first
    /// cube it burns turns it on for good, like a button.
    fn incinerator(&mut self) {
        // From here on, everything is around the middle of the four blocks.
        let half = BLOCK_SIZE / 2;
        self.origin = self.at([half, half, 0]);
        let [_, lamp] = PIT_DEPTHS;
        let (hole, pit) = (66, 76);
        self.dig([-hole, -hole, -16], [hole, hole, 0]);
        self.dig([-pit, -pit, -lamp], [pit, pit, -16]);

        // The hatch leans this way: height of its lower side at some distance from the
        // middle. All of its parts are parallel to it.
        let lean = |[x, y]: [i32; 2], up: i32| [x, y, 46 + up - x * 7 / 15];
        let corner = |index: usize, [x, y]: [i32; 2]| {
            let [a, b] = OCTAGON[index % OCTAGON.len()];
            [a * x / 64, b * y / 64]
        };

        // Floor around the round hole.
        let floor = material::for_surface(self.wall, Side::Up);
        let mut solids = Vec::new();
        for [x, y] in [[1, 1], [-1, 1], [-1, -1], [1, -1]] {
            let ends = [0, -16].map(|z| {
                [[hole, hole], [hole, 28], [28, hole]].map(|[a, b]| self.at([a * x, b * y, z]))
            });
            let materials = [floor, material::NODRAW, material::NODRAW];
            solids.push(prism([&ends[0], &ends[1]], materials, self.ids));
        }
        // What stops people and cubes: the tube, and the edge of the hatch.
        for index in 0..OCTAGON.len() {
            let piece = |inner: [i32; 2], outer: [i32; 2]| {
                [
                    corner(index, inner),
                    corner(index + 1, inner),
                    corner(index + 1, outer),
                    corner(index, outer),
                ]
            };
            let tube = piece([64; 2], [72; 2]);
            let edge = piece([64; 2], [88, 98]);
            let bottoms = [tube.map(|[x, y]| [x, y, 0]), edge.map(|at| lean(at, 0))];
            let tops = [tube.map(|at| lean(at, 8)), edge.map(|at| lean(at, 18))];
            for (bottom, top) in bottoms.into_iter().zip(tops) {
                let ends = [bottom, top].map(|end| end.map(|at| self.at(at)));
                let materials = [material::INVISIBLE; 3];
                solids.push(prism([&ends[0], &ends[1]], materials, self.ids));
            }
        }
        // The pit. The light of the lamp stays in it even with the hatch closed.
        for (low, high, half, material) in [
            (-lamp, 1 - lamp, pit, material::ORANGE_LAMP),
            (-20, -19, pit - 2, material::BLOCK_LIGHT),
        ] {
            let [min, max] = self.area([-half, -half, low], [half, half, high]);
            solids.push(solid(&Brush::plain(min, max, material), self.ids));
        }
        for end in [-pit, pit - 1] {
            for (a, b) in [
                ([end, -pit, -lamp], [end + 1, pit, -16]),
                ([-pit, end, -lamp], [pit, end + 1, -16]),
            ] {
                let [min, max] = self.area(a, b);
                let wall = Brush::plain(min, max, material::PIT_GLOW);
                solids.push(glow(&wall, Side::Down, self.ids));
            }
        }
        self.detail(solids);

        // The model has no solid shape, so two hidden doors under it hold what is on
        // the hatch.
        for side in [1, -1] {
            let lid = [[-64, 0], [64, 0], [64, 48], [-64, 48]].map(|[x, y]| [x, y * side]);
            let ends = [-4, 5].map(|up| lid.map(|at| self.at(lean(at, up))));
            let materials = [material::NODRAW; 3];
            let lid = prism([&ends[0], &ends[1]], materials, self.ids);
            let away = self.angles([0, 180 - 90 * side, 0]);
            let node = self
                .point("func_door", [0, 24 * side, 46])
                .with("targetname", self.name("lid"))
                .with("movedir", away)
                .with("speed", 500)
                // Goes 64 units, all the way out of the hole.
                .with("lip", 48 - 64)
                .with("wait", -1)
                .with("dmg", 20)
                .with("spawnflags", 0)
                .with_children([lid]);
            self.add(node);
        }
        let hatch = self.name("hatch");
        let path = "models/props_bts/glados_aperturedoor.mdl";
        let node = self
            .model("prop_dynamic", path, 0, [0, 0, 51], [0, 90, 0])
            .replace("solid", 0)
            .with("targetname", hatch);
        self.add(node);
        let fire = self.name("fire");
        let node = self
            .point("info_particle_system", [0, 0, 48])
            .with("targetname", fire)
            .with("angles", "0 0 0")
            .with("effect_name", "fire_incinerator_door")
            .with("start_active", 0);
        self.add(node);
        self.sound("creak", "Portalgun.pedestal_rotate", [0, 0, 48]);

        // As in the original maps, cubes do not slide off the hatch, and the ones
        // that sleep on it wake up to fall when it opens.
        let near = [[-64, -64], [64, -64], [64, 64], [-64, 64]];
        let push = self.angles([24, 180, 0]);
        for class in ["trigger_push", "trigger_multiple"] {
            let ends = [14, 22].map(|up| near.map(|at| self.at(lean(at, up))));
            let area = prism([&ends[0], &ends[1]], [material::TRIGGER; 3], self.ids);
            let node = self
                .point(class, [0, 0, 64])
                .with("spawnflags", 8)
                .with("StartDisabled", 0)
                .with("filtername", CUBE_FILTER);
            let node = if class == "trigger_push" {
                node.with("speed", 40).with("pushdir", &push)
            } else {
                let wake = output("OnTrigger", "!activator", "Wake", 0);
                connect(node.with("wait", 1), [wake])
            };
            self.add(node.with_children([area]));
        }
        let area = [[-pit, -pit, -lamp], [pit, pit, -32]];
        let settings = |node: Node| {
            node.with("StartDisabled", 0)
                .with("damage", 100)
                .with("damagecap", 100)
                .with("damagemodel", 0)
                // Fire.
                .with("damagetype", 8)
                .with("nodmgforce", 1)
        };
        self.trigger("trigger_hurt", area, 1, settings, Vec::new());
        self.state();
        let mut burn = destroy();
        burn.extend(self.turn("OnStartTouch", true));
        // Turrets explode as soon as they fall in, where people can see it.
        let blast = self.name("blast");
        let node = self
            .point("env_explosion", [0, 0, 16])
            .with("targetname", &blast)
            // Hurts nobody, works more than once and leaves no mark.
            .with("spawnflags", 1 + 2 + 16)
            .with("iMagnitude", 100)
            .with("fireballsprite", "sprites/zerogxplode.spr");
        self.add(node);
        let explode = vec![
            output("OnStartTouch", &blast, "Explode", 0),
            output("OnStartTouch", "!activator", "Kill", 0),
        ];
        let [cubes, turrets] = APART_FILTERS;
        for (top, filter, outputs) in [(48 - lamp, cubes, burn), (-32, turrets, explode)] {
            let area = [[-pit, -pit, -lamp], [pit, pit, top]];
            let settings = |node: Node| {
                node.with("StartDisabled", 0)
                    .with("wait", 1)
                    .with("filtername", filter)
            };
            self.trigger("trigger_multiple", area, 8, settings, outputs);
        }
        // Portals would open in the floor under the hatch.
        let area = [[-96, -96, 0], [96, 96, 2]];
        let node = self.volume("func_noportal_volume", material::INVISIBLE, area);
        self.add(node);
    }

    /// Sentry turret. As in the original maps, it counts as a cube for buttons and
    /// for what destroys cubes.
    fn turret(&mut self, yaw: i32) {
        let at = [0, 0, 1];
        self.parts.look.models.push(Model {
            path: "models/props/turret_01.mdl",
            skin: 0,
            origin: self.at(at),
            angles: [0, yaw, 0],
        });
        let name = format!("{TURRET}_{}", self.prefix);
        let node = self
            .point("npc_portal_turret_floor", at)
            .with("targetname", name)
            .with("angles", format_args!("0 {yaw} 0"))
            .with("spawnflags", 0)
            .with("DamageForce", 1);
        self.add(node);
    }

    /// Security camera. As in the original maps, it falls when a portal connected to
    /// the other one opens behind it.
    fn camera(&mut self) {
        let (name, angles) = (self.name("camera"), self.outwards());
        self.parts.look.models.push(Model {
            path: "models/props/security_camera.mdl",
            skin: 0,
            origin: self.at(self.off(0, 0, 0)),
            angles: [0, (angles[1] + self.yaw) % 360, 0],
        });
        let angles = self.angles(angles);
        let node = self
            .point("npc_security_camera", self.off(0, 0, 0))
            .with("targetname", &name)
            .with("angles", angles)
            // Looks around from the start.
            .with("spawnflags", 32)
            .with("disableshadows", 1);
        self.add(node);
        let area = self.block(0, 4, 2);
        let node = self
            .volume("func_portal_detector", material::TRIGGER, area)
            .with("spawnflags", 0);
        let fall = output("OnStartTouchLinkedPortal", &name, "Ragdoll", 0);
        self.add(connect(node, [fall]));
    }

    /// Turret that fires rockets, on a low platform as in the original maps. It is off
    /// until something turns it on.
    fn rocket_turret(&mut self, yaw: i32) {
        let (half, top) = (BLOCK_SIZE / 2, material::HAZARD_HEIGHT);
        let base = self.area([-half, -half, 0], [half, half, top]);
        self.show(base, Side::Up, [self.wall, Surface::NoPortal]);
        let base = solid(&slab(base, Side::Up, self.wall), self.ids);
        self.detail(vec![base]);
        // Portals would open under the turret.
        let area = self.block(top, top + 2, 45);
        let node = self.volume("func_noportal_volume", material::INVISIBLE, area);
        self.add(node);
        let at = [0, 0, top];
        self.parts.look.models.push(Model {
            path: "models/props_bts/rocket_sentry.mdl",
            skin: 0,
            origin: self.at(at),
            angles: [0, yaw, 0],
        });
        let name = self.name("rocket");
        let node = self
            .point("npc_rocket_turret", at)
            .with("targetname", name)
            .with("angles", format_args!("0 {yaw} 0"))
            .with("spawnflags", 1);
        self.add(node);
    }

    /// Clock that counts down once. When it gets to zero, it opens what is connected
    /// to it, for good. Its digits are written with the signs.
    fn countdown(&mut self, element: Element) {
        let node = self
            .model(
                "prop_dynamic",
                "models/props/clock.mdl",
                0,
                [0, 0, 64],
                [-90, 0, 0],
            )
            .with("disableshadows", 1);
        self.add(node);
        self.state();
        self.sound("tick", "Portal.room1_TickTock", [-8, 0, 64]);

        // The game changes the slow digits through one entity, and moves the images of
        // the fast ones through another.
        let [minutes, seconds, centiseconds, milliseconds] = DIGITS.map(|(part, material)| {
            let (digits, control) = (self.name(part), self.name(&format!("{part}_control")));
            let node = if let "minutes" | "seconds" = part {
                self.point("env_texturetoggle", [-16, 0, 64])
                    .with("target", digits)
            } else {
                self.point("material_modify_control", [-16, 0, 64])
                    .with("parentname", digits)
                    .with("materialName", material.to_lowercase())
                    .with("materialVar", "$frame")
            };
            self.add(node.with("targetname", &control));
            control
        });
        let show = |event, control: &str, input: &str, frame: usize, delay| {
            output(event, control, &format!("{input},{frame}"), delay)
        };
        let [first_minutes, first_seconds, zero, last] = first_frames(element);
        let still = |event| {
            [
                show(event, &centiseconds, "SetMaterialVar", zero, 0),
                show(event, &milliseconds, "SetMaterialVar", last, 0),
            ]
        };
        let index = "SetTextureIndex";
        let mut before = vec![
            show("OnMapSpawn", &minutes, index, first_minutes, 0),
            show("OnMapSpawn", &seconds, index, first_seconds, 0),
        ];
        before.extend(still("OnMapSpawn"));
        let node = self.point("logic_auto", [-16, 0, 72]).with("spawnflags", 1);
        self.add(connect(node, before));

        let (start, end) = (self.name("start"), self.name("end"));
        let length = i32::from(element.countdown());
        let mut steps = vec![
            // Only once.
            output("OnTrigger", &start, "Disable", 0),
            show("OnTrigger", &minutes, index, 1, 0),
            output("OnTrigger", &milliseconds, "StartFloatLerp,0 9 .1 1", 0),
            output("OnTrigger", &end, "Trigger", length),
        ];
        for second in 0..length {
            let left = (length - 1 - second) as usize;
            steps.extend([
                show("OnTrigger", &seconds, index, zero - left, second),
                output(
                    "OnTrigger",
                    &centiseconds,
                    "StartFloatLerp,0 59 1 0",
                    second,
                ),
                output("OnTrigger", &self.name("tick"), "PlaySound", second),
            ]);
        }
        let node = self
            .point("logic_relay", [-16, 0, 80])
            .with("targetname", &start);
        self.add(connect(node, steps));
        let mut done: Vec<_> = self.turn("OnTrigger", true).into();
        done.extend(still("OnTrigger"));
        let node = self
            .point("logic_relay", [-16, 0, 88])
            .with("targetname", &end);
        self.add(connect(node, done));
    }

    /// Sign that turns on when somebody leaves the elevator, with the pictures of what
    /// is in the level.
    fn chamber_sign(&mut self, number: u8) {
        let sign = self.name("sign");
        let path = CHAMBER_SIGNS[usize::from(number.min(MAX_NUMBER))];
        let [near, far] = LOBBY;
        // On the wall to the left of who comes from the elevator, in the middle.
        let (wall, along, height) = (near[1], (near[0] + far[0]) / 2, 112);
        let node = self
            .model(
                "prop_dynamic",
                path,
                CHAMBER_SIGN_SKIN,
                [along, wall + 2, height],
                [0, 90, 0],
            )
            // Dark until somebody comes.
            .replace("skin", 1)
            .with("targetname", &sign);
        self.add(node);
        let icons = self.name("icons");
        let (columns, rows) = ICON_PLACES;
        let side = self.towards([0, -1, 0]);
        for (place, material) in self.icons.clone() {
            let [column, row] = [place % 5, place / 5].map(|index| index as usize);
            let front = wall + 5;
            // The columns go away from the elevator.
            let corner = [along - columns[column], front, height + rows[row]];
            let end = [corner[0] - ICON_SIZE, front, corner[2] + ICON_SIZE];
            // The game draws the picture before the sign and lets the sign cover it, so
            // the part of the sign behind it has to be hidden by something else.
            let [min, max] = self.area([corner[0], wall, corner[2]], end);
            let plate = Brush::plain(min, max, material::PANE_FRAME);
            let plate = solid(&plate, self.ids);
            self.detail(vec![plate]);
            let [min, max] = self.area(corner, end);
            let icon = Sign {
                place: Light {
                    side,
                    min,
                    max,
                    axis: None,
                },
                depth: 1,
                material,
                frame: 0,
            };
            let node = changing(&icon, &icons, self.ids).replace("StartDisabled", 1);
            self.add(node);
            self.parts.look.signs.push(icon);
        }
        // The sign lights a little. The light is some steps away from it, so that the wall
        // around the sign is not black.
        let lamp = self.name("sign_light");
        let node = self
            .point("light", [along, wall + 48, height])
            .with("targetname", &lamp)
            .with("_light", "183 204 218 100")
            .with("_lightHDR", "183 204 218 50")
            .with("_lightscaleHDR", 1)
            // Large, so it does not get weaker as fast as a small lamp.
            .with("_linear_attn", 1)
            // Starts off.
            .with("spawnflags", 1);
        self.add(node);
        let hum = self.name("hum");
        let node = self
            .point("ambient_generic", [along, wall + 20, height])
            .with("targetname", &hum)
            .with("message", "Portal.fluorescent_light_hum")
            .with("health", 10)
            .with("pitch", 100)
            .with("pitchstart", 100)
            .with("radius", 384)
            // Starts silent.
            .with("spawnflags", 16);
        self.add(node);
        let mut lit = vec![output("OnStartTouch", &hum, "PlaySound", 0)];
        lit.push(("OnStartTouch", format!("{icons},Enable,,0.3,-1")));
        for (skin, tenths) in FLICKER {
            let turn = if skin == CHAMBER_SIGN_SKIN {
                "TurnOn"
            } else {
                "TurnOff"
            };
            for order in [format!("{sign},Skin,{skin}"), format!("{lamp},{turn},")] {
                lit.push(("OnStartTouch", format!("{order},0.{tenths},-1")));
            }
        }
        lit.extend(LEAVES.map(|leaf| output("OnStartTouch", &self.name(leaf), "Open", 0)));
        self.trigger(
            "trigger_once",
            [near, [far[0], far[1], 128]],
            1,
            |node| node,
            lit,
        );
    }

    /// Position in the world, relative to the middle of the face: towards the edge
    /// that rises, away from the face, and to one of the other sides.
    fn leaning(&self, [along, away, across]: [i32; 3]) -> [i32; 3] {
        let (edge, out) = (self.edge.normal(), self.side.opposite().normal());
        let (middle, other) = (self.at(self.off(0, 0, 0)), cross(edge, out));
        [0, 1, 2].map(|i| middle[i] + edge[i] * along + out[i] * away + other[i] * across)
    }

    /// Panel that rises around one of its edges, over a pit with an orange lamp.
    fn angled_panel(&mut self, degrees: u8) {
        let half = BLOCK_SIZE / 2;
        let thick = material::HAZARD_HEIGHT;
        let front = self.side.opposite();
        let [a, b] = self.block(-thick, 0, half);
        self.dig(a, b);
        self.dim_pit();
        let plate = solid(&slab(self.area(a, b), front, self.wall), self.ids);
        let [x, y, z] = self.leaning([-half, 0, 0]);
        // It turns from its face to where it rises around this axis.
        let axis = cross(self.edge.normal(), front.normal());
        let around = match axis {
            [0, 0, _] => 0,
            [0, _, _] => 128,
            _ => 64,
        };
        let backwards = if axis.iter().sum::<i32>() < 0 { 2 } else { 0 };
        let name = self.name("panel");
        // Moved by a hidden door, for the same reason as the other panels.
        let core = self.block(2 - thick, -2, 8);
        let node = self
            .volume("func_door_rotating", material::NODRAW, core)
            .replace("origin", format_args!("{x} {y} {z}"))
            .with("targetname", &name)
            .with("spawnflags", 4 + 8 + around + backwards)
            .with("distance", degrees)
            .with("speed", 45)
            .with("wait", -1)
            .with("dmg", 0)
            .with("noise1", "apc_engine_start")
            .with("noise2", "apc_engine_stop");
        let guards = self.guard();
        self.add(connect(node, guards));
        self.refuse_portals(self.block(-thick, 4, 45));
        let node = entity("func_brush", [x, y, z], self.ids)
            .with("parentname", &name)
            .with("StartDisabled", 0)
            .with("Solidity", 0)
            .with("spawnflags", 2)
            // The tools see its edges inside the wall, where there is no light.
            .with("_minlight", "0.3")
            .with_children([plate]);
        self.add(node);
        // Shown the way it is when it is out.
        let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
        let turned =
            [[0, 0], [BLOCK_SIZE, 0], [BLOCK_SIZE, -thick], [0, -thick]].map(|[along, away]| {
                let (along, away) = (f64::from(along), f64::from(away));
                let point = [along * cos - away * sin, along * sin + away * cos];
                point.map(|part| part.round() as i32)
            });
        self.show_leaning(&turned, Surface::NoPortal);
    }

    /// Panel that turns around its middle, level with the wall, and shows its other side.
    fn flip_panel(&mut self) {
        // Half of the panel and of its thickness. A thin edge of the wall stays around it.
        const HALF: i32 = 59;
        const THICK: i32 = 4;
        let front = self.side.opposite();
        let other = self.wall.opposite();
        // As deep as it needs to turn.
        let [a, b] = self.block(-72, 0, HALF + 1);
        self.dig(a, b);
        let axis = self.off(-THICK, 0, 0);
        let is_along_x = matches!(self.side, Side::North | Side::South);
        let name = self.name("panel");
        // Moved by a hidden door, for the same reason as the other panels.
        let core = self.block(1 - 2 * THICK, -1, 8);
        let node = self
            .volume("func_door_rotating", material::NODRAW, core)
            .with("targetname", &name)
            .with("spawnflags", 4 + 8 + if is_along_x { 64 } else { 128 })
            .with("distance", 180)
            .with("speed", 360)
            .with("wait", -1)
            .with("dmg", 0)
            .with("noise1", "apc_engine_start")
            .with("noise2", "apc_engine_stop");
        let guards = self.guard();
        self.add(connect(node, guards));
        self.refuse_portals(self.block(-2 * THICK - 4, 4, 45));
        // The tools see both sides where they face the room, which is how the light has to
        // be. The engine turns the second one around when the level starts.
        let [a, b] = self.block(-THICK, 0, HALF);
        let [min, max] = self.area(a, b);
        let around = if is_along_x { "0 0 180" } else { "180 0 0" };
        for (surface, angles) in [(self.wall, "0 0 0"), (other, around)] {
            let mut brush = Brush::plain(min, max, material::PLATE);
            brush.sides[front as usize] = material::for_surface(surface, front);
            let plate = solid(&brush, self.ids);
            let node = self
                .point("func_brush", axis)
                .with("parentname", &name)
                .with("angles", angles)
                .with("StartDisabled", 0)
                .with("Solidity", 0)
                .with("spawnflags", 2)
                .with_children([plate]);
            self.add(node);
        }
        // Outside the game, the other side is a small square in the middle.
        for (out, half, surface) in [(2, HALF, self.wall), (4, 20, other)] {
            let [a, b] = self.block(0, out, half);
            let area = self.area(a, b);
            self.show(area, front, [surface, Surface::NoPortal]);
        }
    }

    /// Wall that cuts its blocks from corner to corner.
    fn diagonal_wall(&mut self, height: u8, surface: Surface) {
        let half = BLOCK_SIZE / 2;
        // The solid corner is the one in the middle, see [`Element::corner`].
        let corners = [[half, -half], [half, half], [-half, half]];
        let ends =
            [0, i32::from(height) * BLOCK_SIZE].map(|z| corners.map(|[x, y]| self.at([x, y, z])));
        let left = self.towards([0, 1, 0]);
        let cap = material::for_surface(surface, Side::Up);
        let wall = material::for_surface(surface, left);
        let materials = [material::NODRAW, cap, wall];
        let piece = prism([&ends[0], &ends[1]], materials, self.ids);
        self.detail(vec![piece]);

        let [bottom, top] = ends;
        let panels = &mut self.parts.look.panels;
        panels.push(Panel {
            corners: top.to_vec(),
            side: Side::Up,
            material: cap,
        });
        for (index, side) in [self.edge, left, self.edge.opposite()]
            .into_iter()
            .enumerate()
        {
            let next = (index + 1) % 3;
            panels.push(Panel {
                corners: vec![bottom[index], bottom[next], top[next], top[index]],
                side,
                material: wall,
            });
        }
    }

    /// Wedge that goes up along the whole face.
    fn ramp(&mut self, degrees: u8) {
        let height = f64::from(degrees).to_radians().tan() * f64::from(BLOCK_SIZE);
        let height = height.round() as i32;
        let outline = [[0, 0], [BLOCK_SIZE, height], [BLOCK_SIZE, 0]];
        let half = BLOCK_SIZE / 2;
        let ends = [half, -half]
            .map(|across| outline.map(|[along, away]| self.leaning([along - half, away, across])));
        let slope = material::for_surface(self.wall, self.side.opposite());
        let wall = material::for_surface(self.wall, Side::East);
        let solid = prism([&ends[0], &ends[1]], [wall, wall, slope], self.ids);
        self.detail(vec![solid]);
        self.show_leaning(&outline, self.wall);
    }

    /// Shows something that leans outside the game. The outline has distances from the
    /// edge that does not rise and from the face. Its first piece is the slope, and the
    /// others have the second surface.
    fn show_leaning(&mut self, outline: &[[i32; 2]], others: Surface) {
        let half = BLOCK_SIZE / 2;
        let front = self.side.opposite();
        let [near, far] = [half, -half].map(|across| -> Vec<_> {
            let corners = outline.iter();
            corners
                .map(|[along, away]| self.leaning([along - half, *away, across]))
                .collect()
        });
        for (index, [along, away]) in outline.iter().enumerate() {
            let next = (index + 1) % outline.len();
            // Which way it looks, turning like the hands of a clock.
            let [x, y] = [away - outline[next][1], outline[next][0] - along];
            let side = match (x.abs() > y.abs(), x > 0, y > 0) {
                (true, true, _) => self.edge,
                (true, false, _) => self.edge.opposite(),
                (_, _, true) => front,
                _ => self.side,
            };
            self.parts.look.panels.push(Panel {
                corners: vec![near[index], near[next], far[next], far[index]],
                side,
                material: material::for_surface(if index == 0 { self.wall } else { others }, side),
            });
        }
        let other = cross(self.edge.normal(), front.normal());
        let is = |side: &Side| side.normal() == other;
        let side = Side::ALL.into_iter().find(is).unwrap_or(self.edge);
        for (corners, side) in [(near, side), (far, side.opposite())] {
            self.parts.look.panels.push(Panel {
                corners,
                side,
                material: material::for_surface(others, side),
            });
        }
    }

    /// Shows a box outside the game. The surfaces are the ones of the front and of
    /// the other sides.
    fn show(&mut self, [min, max]: [[i32; 3]; 2], front: Side, surfaces: [Surface; 2]) {
        for side in Side::ALL {
            let axis = side.normal().iter().position(|part| *part != 0);
            let axis = axis.unwrap_or_default();
            let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
            let corner = |on_a: i32, on_b: i32| {
                let mut corner = if side.normal()[axis] > 0 { max } else { min };
                corner[a] = on_a;
                corner[b] = on_b;
                corner
            };
            let corners = vec![
                corner(min[a], min[b]),
                corner(max[a], min[b]),
                corner(max[a], max[b]),
                corner(min[a], max[b]),
            ];
            let surface = surfaces[usize::from(side != front)];
            self.parts.look.panels.push(Panel {
                corners,
                side,
                material: material::for_surface(surface, side),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_shows_what_is_in_the_level() {
        let mut level = Level::room("test", [3, 3, 1]);
        let place = |x, side| Face {
            cell: Cell::new(x, 1, 0),
            side,
        };
        let entrance = Element::new(ElementKind::Entrance, Facing::East);
        level.set_element(place(0, Side::West), Some(entrance));
        let shown = |level: &Level| -> Vec<_> {
            let signs = look(level, place(0, Side::West), entrance).signs;
            signs.into_iter().map(|sign| sign.material).collect()
        };
        assert!(shown(&level).is_empty());
        for (x, kind) in [(0, ElementKind::RocketTurret), (1, ElementKind::Cube)] {
            let element = Element {
                cube: CubeType::Companion,
                ..Element::new(kind, Facing::East)
            };
            level.set_element(place(x, Side::Down), Some(element));
        }
        let names = ["BOXHURT", "TURRET", "COMPANIONCUBE"];
        let names = names.map(|name| format!("SIGNAGE/SIGNAGE_OVERLAY_{name}"));
        assert_eq!(shown(&level), names);
    }

    #[test]
    fn walls_with_a_hole_stay_in_their_blocks() {
        let level = Level::room("", [3, 3, 3]);
        let cell = Cell::new(1, 1, 1);
        let [middle, half] = [BLOCK_SIZE * 3 / 2, BLOCK_SIZE / 2];
        for side in Side::ALL {
            for facing in [Facing::East, Facing::North, Facing::West, Facing::South] {
                for aside in [None, Some(facing)] {
                    let element = Element {
                        aside,
                        ..Element::new(ElementKind::HoledMetal, facing)
                    };
                    let face = Face { cell, side };
                    let look = look(&level, face, element);
                    // Two sides of each piece, and the four ends of the wall.
                    assert_eq!(look.panels.len(), 12);
                    for point in look.panels.iter().flat_map(|panel| &panel.corners) {
                        assert!(point.iter().all(|part| (part - middle).abs() <= half));
                    }
                    // The frame is around the hole, in the middle of the block, except
                    // along the way it can be moved.
                    let edge = element.edge(face).normal();
                    for axis in 0..3 {
                        let bars = look.bars.iter();
                        let low = bars.clone().map(|[min, _]| min[axis]).min().unwrap();
                        let high = bars.map(|[_, max]| max[axis]).max().unwrap();
                        let shift = if aside.is_some() { 48 * edge[axis] } else { 0 };
                        assert_eq!([low, high], [-18, 18].map(|end| middle + shift + end));
                    }
                }
            }
        }
    }

    #[test]
    fn flip_panels_have_a_side_of_each_surface() {
        let cell = Cell::new(1, 1, 1);
        for (side, surface) in Side::ALL
            .into_iter()
            .flat_map(|side| [Surface::Portal, Surface::NoPortal].map(|s| (side, s)))
        {
            let mut level = Level::room("", [3, 3, 3]);
            level.close_cell(cell.neighbor(side));
            let face = Face { cell, side };
            level.set_surface(face, surface);
            let panel = Element::new(ElementKind::FlipPanel, Facing::East);
            assert!(level.place(face, panel), "{side:?}");
            let entities = build(&level, &mut Ids::default()).entities;
            let sides = entities
                .iter()
                .filter(|node| node.has("classname", "func_brush"));
            let covers = |surface| material::for_surface(surface, side.opposite());
            for (node, surface) in sides.clone().zip([surface, surface.opposite()]) {
                let mut text = String::new();
                node.write(&mut text);
                assert!(text.contains(covers(surface)), "{side:?}");
                assert!(!text.contains(covers(surface.opposite())), "{side:?}");
            }
            assert_eq!(sides.count(), 2);
        }
    }

    #[test]
    fn diagonal_walls_fill_the_corner_they_say() {
        let level = Level::room("", [1, 1, 1]);
        let face = Face {
            cell: Cell::new(0, 0, 0),
            side: Side::Down,
        };
        for facing in [Facing::East, Facing::North, Facing::West, Facing::South] {
            let wall = Element::new(ElementKind::DiagonalMetal, facing);
            let look = look(&level, face, wall);
            let [a, b] = wall.corner(face).map(Side::normal);
            let corner = [0, 1].map(|axis| (1 + a[axis] + b[axis]) * BLOCK_SIZE / 2);
            assert_eq!(
                look.panels[0].corners[1],
                [corner[0], corner[1], BLOCK_SIZE]
            );
        }
    }

    #[test]
    fn observation_rooms_stay_inside_their_blocks() {
        for side in [Side::East, Side::North, Side::West, Side::South] {
            for (height, facing) in [
                (0, Facing::East),
                (1, Facing::East),
                (2, Facing::East),
                (2, Facing::North),
            ] {
                let mut level = Level::room("test", [3, 3, 2]);
                let cell = Cell::new(1, 1, 1);
                // The walls are a block away from the middle.
                let face = Face {
                    cell: cell.neighbor(side),
                    side,
                };
                let room = Element {
                    height,
                    ..Element::new(ElementKind::ObservationRoom, facing)
                };
                level.set_element(face, Some(room));
                let (taken, _) = room.footprint(face);
                let holes = build(&level, &mut Ids::default()).holes;
                // The lamp of the largest one goes through the ceiling.
                assert_eq!(holes.len(), if height > 1 { 3 } else { 2 });
                let corners = holes.iter().flat_map(|([min, max], _)| [*min, *max]);
                for point in corners.flat_map(|[x, y, z]| [[x - 3, y - 3, z], [x + 3, y + 3, z]]) {
                    // Only the way to the window may leave them.
                    let [x, y, z] = point.map(|part| part.div_euclid(BLOCK_SIZE));
                    let at = Cell::new(x, y, z);
                    assert!(
                        taken.contains(&at) || level.is_open(at),
                        "{side:?} {room:?} {at:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn angles_look_the_right_way() {
        for forward in Side::ALL {
            for up in Side::ALL {
                if forward == up || forward == up.opposite() {
                    continue;
                }
                // How the engine turns angles into directions.
                let [pitch, yaw, roll] = angles_of(forward, up).map(f64::from);
                let [(sp, cp), (sy, cy), (sr, cr)] =
                    [pitch, yaw, roll].map(|part| part.to_radians().sin_cos());
                let ahead = [cp * cy, cp * sy, -sp];
                let top = [cr * sp * cy + sr * sy, cr * sp * sy - sr * cy, cr * cp];
                let round = |part: f64| part.round() as i32;
                assert_eq!(ahead.map(round), forward.normal(), "{forward:?} {up:?}");
                assert_eq!(top.map(round), up.normal(), "{forward:?} {up:?}");
            }
        }
    }

    #[test]
    fn grids_on_walls_fill_their_blocks() {
        let mut level = Level::room("test", [3, 3, 3]);
        let face = Face {
            cell: Cell::new(0, 1, 1),
            side: Side::West,
        };
        for (facing, size) in [
            (Facing::North, [384, 2, 256]),
            (Facing::East, [384, 256, 2]),
        ] {
            for aside in [None, Some(facing)] {
                let grid = Element {
                    height: 2,
                    aside,
                    active: Some(false),
                    ..Element::new(ElementKind::EmancipationGrid, facing)
                };
                level.set_element(face, Some(grid));
                let parts = build(&level, &mut Ids::default());
                let count = |key, value| {
                    let nodes = parts.entities.iter();
                    nodes.filter(|node| node.has(key, value)).count()
                };
                // Off, with two posts for each of the rows.
                assert_eq!(count("start_active", "0"), 6);
                assert_eq!(count("StartDisabled", "1"), 1);
                assert_eq!(count("classname", "prop_static"), 4);
                let tiles = tiles(&level, face, grid);
                let half = size.map(|part| if part == 2 { 1 } else { BLOCK_SIZE / 2 });
                for axis in 0..3 {
                    let places = tiles.iter().map(|at| at[axis]);
                    let (min, max) = (places.clone().min().unwrap(), places.max().unwrap());
                    assert_eq!(max - min + 2 * half[axis], size[axis], "{facing:?}");
                }
            }
        }
    }

    #[test]
    fn fields_do_what_their_type_says() {
        let mut level = Level::room("test", [3, 3, 3]);
        let face = Face {
            cell: Cell::new(1, 1, 0),
            side: Side::Down,
        };
        for (hazard, class, looks) in [
            (Hazard::Emancipation, "trigger_portal_cleanser", None),
            (Hazard::Laser, "trigger_hurt", Some(material::LASER_FIELD)),
            (Hazard::Force, "func_brush", Some(material::FORCE_FIELD)),
        ] {
            let grid = Element {
                height: 2,
                active: Some(false),
                hazard,
                ..Element::new(ElementKind::EmancipationGrid, Facing::East)
            };
            level.set_element(face, Some(grid));
            let parts = build(&level, &mut Ids::default());
            let count = |key, value| {
                let nodes = parts.entities.iter();
                nodes.filter(|node| node.has(key, value)).count()
            };
            assert_eq!(
                count("effect_name", "portal_cleanser") == 0,
                looks.is_some()
            );
            // One for what it does, and one for what one sees.
            assert_eq!(count("Solidity", "1"), usize::from(looks.is_some()));
            assert_eq!(
                count("StartDisabled", "1"),
                1 + usize::from(looks.is_some())
            );
            assert!(count("classname", class) > 0, "{hazard:?}");
            let mut text = String::new();
            for node in &parts.entities {
                node.write(&mut text);
            }
            // Both sides of its two rows, each of which goes from post to post.
            let sides = looks.map_or(0, |looks| text.matches(looks).count());
            assert_eq!(sides, if looks.is_some() { 4 } else { 0 });
            let stretched = text.matches("] 3\"").count();
            assert_eq!(stretched, if hazard == Hazard::Laser { 4 } else { 0 });
        }
    }

    #[test]
    fn lamps_are_where_their_element_says() {
        let level = Level::room("test", [1, 1, 1]);
        for face in level.faces().filter(|face| face.side != Side::Down) {
            let asides = [None, Some(Facing::East), Some(Facing::South)];
            let surfaces = [Surface::Portal, Surface::NoPortal].into_iter();
            for (surface, aside) in
                surfaces.flat_map(|surface| asides.map(|aside| (surface, aside)))
            {
                let mut level = level.clone();
                level.set_surface(face, surface);
                let light = Element {
                    aside,
                    ..Element::new(ElementKind::WhiteLight, Facing::East)
                };
                let shift = light.shift(face);
                level.set_element(face, Some(light));
                let parts = build(&level, &mut Ids::default());
                let [([min, max], covers)] = parts.holes[..] else {
                    panic!("there is one hole");
                };
                assert_eq!(covers, material::light_covers(surface));
                let behind = face.cell.neighbor(face.side);
                for (axis, block) in [behind.x, behind.y, behind.z].into_iter().enumerate() {
                    if face.side.normal()[axis] == 0 {
                        let middle = block * BLOCK_SIZE + BLOCK_SIZE / 2 + shift[axis];
                        assert_eq!([min[axis], max[axis]], [middle - 32, middle + 32]);
                    }
                }
                // The wall around it is the same in the game and outside it.
                let front = face.side.opposite() as usize;
                let around = covers[front];
                let shown = parts.look.panels.iter();
                let mut shown = shown.filter(|panel| panel.side == face.side.opposite());
                assert!(shown.all(|panel| panel.material == around));
                // It stays inside the block, all the way to its edges.
                let wall = parts.look.panels.iter().take(4);
                let corners: Vec<_> = wall.flat_map(|panel| panel.corners.clone()).collect();
                for (axis, block) in [behind.x, behind.y, behind.z].into_iter().enumerate() {
                    if face.side.normal()[axis] == 0 {
                        let along = corners.iter().map(|corner| corner[axis]);
                        assert_eq!(along.clone().min(), Some(block * BLOCK_SIZE));
                        assert_eq!(along.max(), Some((block + 1) * BLOCK_SIZE));
                    }
                }
                let brushes = crate::brush::build(&level, &parts.holes);
                let mut fronts = brushes.iter().map(|brush| brush.sides[front]);
                assert!(fronts.all(|front| [around, material::NODRAW].contains(&front)));
            }
        }
    }

    #[test]
    fn angled_panels_rise_away_from_their_face() {
        let level = Level::room("test", [1, 1, 1]);
        let facings = [Facing::East, Facing::North, Facing::West, Facing::South];
        for face in level.faces().filter(|face| face.side != Side::Up) {
            for facing in facings {
                let mut level = level.clone();
                let panel = Element::new(ElementKind::AngledPanel, facing);
                level.set_element(face, Some(panel));
                let entities = build(&level, &mut Ids::default()).entities;
                let is_door = |node: &&Node| node.has("classname", "func_door_rotating");
                let door = entities.iter().find(is_door).unwrap();
                // How the engine reads these: the axis, which it turns around to the
                // left, and whether it turns to the other side instead.
                let axes = [(0, [0, 0, 1]), (64, [1, 0, 0]), (128, [0, 1, 0])];
                let turned = axes.into_iter().find_map(|(flag, axis)| {
                    let sign = [(12, 1), (14, -1)].into_iter();
                    let mut sign =
                        sign.filter(|(rest, _)| door.has("spawnflags", &(rest + flag).to_string()));
                    Some((axis, sign.next()?.1))
                });
                let (axis, sign) = turned.unwrap();
                let edge = panel.edge(face).normal();
                let ahead = cross(axis, edge).map(|part| part * sign);
                assert_eq!(ahead, face.side.opposite().normal(), "{face:?} {facing:?}");
            }
        }
    }
}
