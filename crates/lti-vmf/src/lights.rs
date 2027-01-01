//! Writes the lines of lights that go from each button to what it opens, and the
//! signs on the walls.
//!
//! They are the same overlays the original maps use. All the pieces of a line
//! have one name, so that one entity turns them on and off together.

use lti_level::{BLOCK_SIZE, Cell, Element, ElementKind, Face, Light, MAX_DOTS, Plate, Side};

use crate::brush::Brush;
use crate::export::{Ids, entity, side_node, side_points};
use crate::keyvalues::Node;
use crate::material;
use crate::prefab::{Model, cross, detail};

/// Length of line one repetition of the texture covers, in Source units.
const TEXTURE_LENGTH: i32 = 32;

/// Shows a cross, or a check mark while the button is down.
pub const SIGN: &str = "SIGNAGE/SIGNAGE_DOORSTATE";

/// Edge of a sign.
const SIGN_EDGE: &str = "SIGNAGE/SIGNAGE_BORDER";

/// How far a sign stands out from the wall.
pub const SIGN_DEPTH: i32 = 4;

/// Width and height of the texture of a sign, in pixels.
const SIGN_PIXELS: i32 = 128;

/// How far the digits of a countdown stand out from the wall.
const CLOCK_DEPTH: i32 = 5;

/// Something flat to look at, for showing it outside the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sign {
    /// Area it takes on its surface.
    pub place: Light,
    /// How far it stands out from the surface.
    pub depth: i32,
    /// What it shows.
    pub material: &'static str,
    /// Which image of an animated material it shows.
    pub frame: usize,
}

/// Parts of a countdown that change, from left to right: name and material.
pub const DIGITS: [(&str, &str); 4] = [
    ("minutes", "SIGNAGE/CLOCK/CLOCK_MINUTES"),
    ("seconds", "SIGNAGE/CLOCK/CLOCK_SECONDS"),
    ("centiseconds", "SIGNAGE/CLOCK/CLOCK_CENTISECONDS"),
    ("milliseconds", "SIGNAGE/CLOCK/CLOCK_MILLISECONDS"),
];

/// Material of what separates the digits of a countdown.
const DOTS: &str = "SIGNAGE/CLOCK/CLOCK_DOTS";

/// Images of the parts of a countdown before it starts. They go down, so the last
/// image of each material is zero.
#[must_use]
pub fn first_frames(element: Element) -> [usize; 4] {
    match element.countdown() {
        60 => [0, 59, 59, 9],
        seconds => [1, 59 - usize::from(seconds), 59, 9],
    }
}

/// How far the middle of the exit sign is over the middle of its block.
const EXIT_SIGN_HEIGHT: i32 = 54;

/// Materials of the exit sign: the arrow and the person who leaves.
const EXIT_SIGN: [&str; 2] = ["SIGNAGE/SIGNAGE_ARROW", "SIGNAGE/SIGNAGE_EXIT"];

/// Direction that goes to the right for who looks at a wall on this side.
fn right_of(side: Side) -> [i32; 3] {
    let [x, y, _] = side.normal();
    [y, -x, 0]
}

/// Area in the middle of a face, moved some units to the right, with a width and a
/// height.
fn area(face: Face, moved: i32, [width, height]: [i32; 2]) -> Light {
    let Cell { x, y, z } = face.cell;
    let right = right_of(face.side);
    let normal = face.side.normal();
    let half = BLOCK_SIZE / 2;
    let middle = [0, 1, 2].map(|axis| {
        [x, y, z][axis] * BLOCK_SIZE + half + normal[axis] * half + right[axis] * moved
    });
    let size = [width, width, if normal[2] == 0 { height } else { width }];
    let part = |sign: i32| {
        [0, 1, 2].map(|axis| middle[axis] + sign * size[axis] / 2 * (1 - normal[axis].abs()))
    };
    Light {
        side: face.side,
        min: part(-1),
        max: part(1),
        axis: None,
    }
}

/// What the sign over an exit and the countdowns show, and where. A countdown has its
/// digits first, in the order of [`DIGITS`].
#[must_use]
pub fn signs(face: Face, element: Element) -> Vec<Sign> {
    match element.kind {
        ElementKind::Exit => {
            // In the space between the door and the block above. The arrow points to the
            // door.
            let part = |moved, size, depth, material| {
                let mut place = area(face, moved, size);
                for corner in [&mut place.min, &mut place.max] {
                    corner[2] += EXIT_SIGN_HEIGHT;
                }
                Sign {
                    place,
                    depth,
                    material,
                    frame: 0,
                }
            };
            let [arrow, leaving] = EXIT_SIGN;
            vec![
                part(-9, [16; 2], 4, arrow),
                part(9, [16; 2], 4, leaving),
                part(0, [38, 18], 3, SIGN_EDGE),
            ]
        }
        ElementKind::Countdown => {
            // As in testchmb_a_00.
            let shift = element.shift(face);
            let part = |moved, size, material, frame| {
                let mut place = area(face, moved, size);
                for axis in 0..3 {
                    place.min[axis] += shift[axis];
                    place.max[axis] += shift[axis];
                }
                Sign {
                    place,
                    depth: CLOCK_DEPTH,
                    material,
                    frame,
                }
            };
            let digits = [-18, -6, 6, 18].into_iter().zip(DIGITS);
            let digits = digits.zip(first_frames(element));
            digits
                .map(|((moved, (_, material)), frame)| part(moved, [10; 2], material, frame))
                .chain([-12, 0, 12].map(|moved| part(moved, [2, 10], DOTS, 0)))
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Writes one piece of a line. `brushes` are the solids of the world, each with
/// the identifier of its first side.
pub fn overlay(light: &Light, name: &str, brushes: &[(Brush, u32)], ids: &mut Ids) -> Node {
    let normal = light.side.opposite().normal();
    // A turn looks the same from every side, so it may follow any direction.
    let along = light
        .axis
        .or_else(|| (0..3).find(|axis| normal[*axis] == 0))
        .unwrap_or_default();
    let mut u = [0; 3];
    u[along] = 1;
    let v = [
        normal[1] * u[2] - normal[2] * u[1],
        normal[2] * u[0] - normal[0] * u[2],
        normal[0] * u[1] - normal[1] * u[0],
    ];
    let half = (light.max[along] - light.min[along]) / 2;
    let (material, repetitions) = match (light.axis.is_some(), light.side) {
        (true, Side::Down) => ("INDICATOR_LIGHTS_FLOOR", f64::from(2 * half)),
        (true, _) => ("INDICATOR_LIGHTS_WALL", f64::from(2 * half)),
        (false, Side::Down) => ("INDICATOR_LIGHTS_CORNER_FLOOR", f64::from(TEXTURE_LENGTH)),
        (false, _) => ("INDICATOR_LIGHTS_CORNER_WALL", f64::from(TEXTURE_LENGTH)),
    };
    let picture = Picture {
        material: format!("SIGNAGE/INDICATOR_LIGHTS/{material}"),
        axes: [u, v],
        half: [half, 4],
        repetitions: repetitions / f64::from(TEXTURE_LENGTH),
    };
    picture.node(light, Some(name), brushes, ids)
}

/// What an overlay shows, and how it lies.
struct Picture {
    /// Its material.
    material: String,
    /// Directions to its right and to its upper side.
    axes: [[i32; 3]; 2],
    /// Half of its width and of its height.
    half: [i32; 2],
    /// How many times it is there from left to right.
    repetitions: f64,
}

impl Picture {
    /// Writes it in the middle of a place. Other entities can only change it if it has a name.
    fn node(
        self,
        place: &Light,
        name: Option<&str>,
        brushes: &[(Brush, u32)],
        ids: &mut Ids,
    ) -> Node {
        let middle = [0, 1, 2].map(|axis| i32::midpoint(place.min[axis], place.max[axis]));
        let [u, v] = self.axes;
        let [width, height] = self.half;
        let text = |[x, y, z]: [i32; 3]| format!("{x} {y} {z}");
        let mut node = entity("info_overlay", middle, ids);
        if let Some(name) = name {
            node = node.with("targetname", name);
        }
        node.with("material", self.material)
            .with("sides", sides_under(place, brushes).join(" "))
            .with("RenderOrder", 0)
            .with("StartU", 0)
            .with("EndU", self.repetitions)
            .with("StartV", 1)
            .with("EndV", 0)
            .with("BasisOrigin", text(middle))
            .with("BasisU", text(u))
            .with("BasisV", text(v))
            .with("BasisNormal", text(place.side.opposite().normal()))
            .with("uv0", text([-width, -height, 0]))
            .with("uv1", text([-width, height, 0]))
            .with("uv2", text([width, height, 0]))
            .with("uv3", text([width, -height, 0]))
            .with("fademindist", -1)
            .with("fademaxdist", 0)
    }
}

/// Half of the width of a plate.
const HALF_PLATE: i32 = 16;

/// Material of the plates, by how many dots they have.
pub const PLATES: [&str; MAX_DOTS as usize] = [
    "SIGNAGE/SIGNAGE_OVERLAY_DOTS1",
    "SIGNAGE/SIGNAGE_OVERLAY_DOTS2",
    "SIGNAGE/SIGNAGE_OVERLAY_DOTS3",
    "SIGNAGE/SIGNAGE_OVERLAY_DOTS4",
];

/// Material of a plate.
#[must_use]
pub fn plate_material(plate: &Plate) -> &'static str {
    let index = usize::from(plate.dots.clamp(1, MAX_DOTS)) - 1;
    PLATES[index]
}

/// Writes a plate, which never changes.
pub fn plate(plate: &Plate, brushes: &[(Brush, u32)], ids: &mut Ids) -> Node {
    let up = plate.up.normal();
    let picture = Picture {
        material: plate_material(plate).to_owned(),
        axes: [cross(up, plate.place.side.opposite().normal()), up],
        half: [HALF_PLATE; 2],
        repetitions: 1.0,
    };
    let node = picture.node(&plate.place, None, brushes, ids);
    // Over the line of lights that ends under it.
    node.replace("RenderOrder", 1)
}

/// Writes the spot of light a catcher makes on the face across from it, where a
/// portal has to be. It has the name of the lights of the catcher, so that it
/// goes away with the ball in place.
pub fn spot(face: Face, name: &str, brushes: &[(Brush, u32)], ids: &mut Ids) -> Node {
    let Cell { x, y, z } = face.cell;
    let mut light = Light {
        side: face.side,
        min: [x, y, z].map(|block| block * BLOCK_SIZE),
        max: [x, y, z].map(|block| (block + 1) * BLOCK_SIZE),
        axis: None,
    };
    for axis in 0..3 {
        match face.side.normal()[axis] {
            1 => light.min[axis] = light.max[axis],
            -1 => light.max[axis] = light.min[axis],
            _ => {}
        }
    }
    overlay(&light, name, brushes, ids)
        .replace("material", "DECALS/ORANGE_SPOT")
        .replace("uv0", "-64 -64 0")
        .replace("uv1", "-64 64 0")
        .replace("uv2", "64 64 0")
        .replace("uv3", "64 -64 0")
}

/// Writes signs that never change.
pub fn still(signs: &[Sign], ids: &mut Ids) -> Node {
    let solids = signs.iter().map(|sign| square_solid(sign, ids)).collect();
    detail(solids, ids)
}

/// Writes what a countdown shows, given by its signs. The digits have names that
/// begin with `prefix`, so that they can change.
pub fn countdown(prefix: &str, signs: &[Sign], ids: &mut Ids) -> Vec<Node> {
    let (digits, dots) = signs.split_at(DIGITS.len().min(signs.len()));
    let mut nodes = vec![still(dots, ids)];
    for (sign, (name, _)) in digits.iter().zip(DIGITS) {
        nodes.push(changing(sign, &format!("{prefix}_{name}"), ids));
    }
    nodes
}

/// Writes a frame.
fn frame_node(frame: &Model, ids: &mut Ids) -> Node {
    let [_, yaw, _] = frame.angles;
    entity("prop_static", frame.origin, ids)
        .with("angles", format_args!("0 {yaw} 0"))
        .with("model", frame.path)
        .with("skin", frame.skin)
        .with("solid", 6)
}

/// Frame around a sign, given by the square it takes on the wall.
#[must_use]
pub fn sign_frame(place: &Light) -> Model {
    let normal = place.side.opposite().normal();
    let yaw = match place.side.opposite() {
        Side::North => 90,
        Side::West => 180,
        Side::South => 270,
        _ => 0,
    };
    Model {
        path: "models/props/sign_frame01/sign_frame01.mdl",
        skin: 0,
        origin: [0, 1, 2].map(|axis| {
            i32::midpoint(place.min[axis], place.max[axis]) + normal[axis] * SIGN_DEPTH
        }),
        angles: [0, yaw, 0],
    }
}

/// Writes a sign and its frame. It has the name of the line, so that both change
/// together.
pub fn sign(place: &Light, name: &str, ids: &mut Ids) -> [Node; 2] {
    let sign = Sign {
        place: *place,
        depth: SIGN_DEPTH,
        material: SIGN,
        frame: 0,
    };
    [
        changing(&sign, name, ids),
        frame_node(&sign_frame(place), ids),
    ]
}

/// Writes a sign that other entities can change.
pub fn changing(sign: &Sign, name: &str, ids: &mut Ids) -> Node {
    let Light { min, max, .. } = sign.place;
    let middle = [0, 1, 2].map(|axis| i32::midpoint(min[axis], max[axis]));
    let node = entity("func_brush", middle, ids)
        .with("targetname", name)
        .with("StartDisabled", 0)
        .with("Solidity", 0)
        .with("spawnflags", 2);
    node.with_children([square_solid(sign, ids)])
}

/// Writes the solid of a sign that is on a wall.
fn square_solid(sign: &Sign, ids: &mut Ids) -> Node {
    let place = &sign.place;
    let front = place.side.opposite();
    let mut brush = Brush::plain(place.min, place.max, SIGN_EDGE);
    for axis in 0..3 {
        match front.normal()[axis] {
            1 => brush.max[axis] += sign.depth,
            -1 => brush.min[axis] -= sign.depth,
            _ => {}
        }
    }
    let solid = Node::new("solid").with("id", ids.next());
    let sides = Side::ALL.map(|side| {
        let points = side_points(&brush, side);
        if side == front {
            let [u, v] = sign_axes(place, sign.material);
            side_node(points, side, sign.material, ids)
                .replace("uaxis", u)
                .replace("vaxis", v)
        } else if side == place.side {
            side_node(points, side, material::NODRAW, ids)
        } else {
            // Thin ones have no edge to show.
            let edge = if sign.depth > 1 {
                SIGN_EDGE
            } else {
                material::NODRAW
            };
            side_node(points, side, edge, ids)
        }
    });
    solid.with_children(sides)
}

/// Position of the texture on the front of a sign: it goes from left to right for who
/// looks at the wall, and from top to bottom.
fn sign_axes(place: &Light, material: &str) -> [String; 2] {
    let width = if material == DOTS { 16 } else { SIGN_PIXELS };
    let axes = [
        (right_of(place.side), width),
        (Side::Down.normal(), SIGN_PIXELS),
    ];
    axes.map(|(axis, pixels)| {
        // It starts at the edge with the smallest value along that direction.
        let along = |corner: [i32; 3]| -> i32 { (0..3).map(|i| corner[i] * axis[i]).sum() };
        let (a, b) = (along(place.min), along(place.max));
        let size = (a - b).abs();
        let shift = f64::from((-a.min(b)).rem_euclid(size) * pixels) / f64::from(size);
        let scale = f64::from(size) / f64::from(pixels);
        let [x, y, z] = axis;
        format!("[{x} {y} {z} {shift}] {scale}")
    })
}

/// Identifiers of the brush sides a piece lies on.
fn sides_under(light: &Light, brushes: &[(Brush, u32)]) -> Vec<String> {
    let facing = light.side.opposite();
    let touching = brushes.iter().filter(|(brush, _)| {
        (0..3).all(|axis| match facing.normal()[axis] {
            0 => brush.min[axis] < light.max[axis] && brush.max[axis] > light.min[axis],
            1 => brush.max[axis] == light.min[axis],
            _ => brush.min[axis] == light.min[axis],
        })
    });
    let position = Side::ALL
        .into_iter()
        .zip(0..)
        .find(|(side, _)| *side == facing);
    let position = position.map_or(0, |(_, position)| position);
    touching
        .map(|(_, first)| (first + position).to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_are_not_mirrored() {
        // The sign of testchmb_a_02, on a wall seen by who looks east.
        let place = Light {
            side: Side::East,
            min: [256, 268, 64],
            max: [256, 300, 96],
            axis: None,
        };
        // The left edge, at 300, and the top must give a multiple of 128.
        let [u, v] = sign_axes(&place, SIGN);
        assert_eq!(u, "[0 -1 0 48] 0.25");
        assert_eq!(v, "[0 0 -1 0] 0.25");
        assert_eq!((-300 * 4 + 48) % 128, 0);
        assert_eq!(sign_frame(&place).origin, [252, 284, 80]);
        assert_eq!(sign_frame(&place).angles, [0, 180, 0]);
    }

    #[test]
    fn the_exit_sign_is_over_the_door() {
        let face = Face {
            cell: Cell::new(2, 1, 0),
            side: Side::West,
        };
        let element = Element::new(ElementKind::Exit, lti_level::Facing::East);
        let [arrow, leaving, edge] = signs(face, element).try_into().unwrap();
        // To the left and to the right of who looks west, over the frame of the door,
        // which ends at 109, and inside the block.
        assert_eq!(
            (arrow.place.min, arrow.place.max),
            ([256, 175, 110], [256, 191, 126])
        );
        assert_eq!(leaving.place.min, [256, 193, 110]);
        assert_eq!(
            (edge.place.min, edge.place.max),
            ([256, 173, 109], [256, 211, 127])
        );
        // The whole picture fits in the square.
        assert_eq!(
            sign_axes(&arrow.place, arrow.material),
            ["[0 1 0 8] 0.125", "[0 0 -1 112] 0.125"]
        );
    }

    #[test]
    fn countdowns_show_their_time() {
        let face = Face {
            cell: Cell::new(0, 0, 0),
            side: Side::North,
        };
        let element = |seconds| Element {
            seconds,
            ..Element::new(ElementKind::Countdown, lti_level::Facing::East)
        };
        // 00:30 and 01:00, because the images go from 59 to 0.
        assert_eq!(first_frames(element(30)), [1, 29, 59, 9]);
        assert_eq!(first_frames(element(60)), [0, 59, 59, 9]);
        let signs = signs(face, element(30));
        let places: Vec<_> = signs.iter().map(|sign| sign.place.min[0]).collect();
        // From left to right for who looks north, and the dots between them.
        assert_eq!(places, [41, 53, 65, 77, 51, 63, 75]);
        // The texture covers each of them once.
        let dots = signs[4];
        assert_eq!(dots.place.max, [53, 128, 69]);
        let [u, v] = sign_axes(&dots.place, dots.material);
        assert_eq!(u, "[1 0 0 8] 0.125");
        assert_eq!(v, "[0 0 -1 115.2] 0.078125");
    }

    #[test]
    fn overlays_know_what_is_under_them() {
        let floor = |x| Brush::plain([x, 0, -128], [x + 128, 128, 0], "FLOOR");
        let brushes = [(floor(0), 2), (floor(128), 9), (floor(256), 16)];
        let light = Light {
            side: Side::Down,
            min: [64, 64, 0],
            max: [256, 72, 0],
            axis: Some(0),
        };
        // The top is the fifth side, and the third brush only touches the end.
        assert_eq!(sides_under(&light, &brushes), ["6", "13"]);
        let node = overlay(&light, "lights", &brushes, &mut Ids::default());
        // As in the original maps: see the strips of testchmb_a_02.
        for (key, value) in [
            ("origin", "160 68 0"),
            ("BasisU", "1 0 0"),
            ("BasisV", "0 1 0"),
            ("BasisNormal", "0 0 1"),
            ("uv2", "96 4 0"),
            ("EndU", "6"),
        ] {
            assert!(node.has(key, value), "{key} {node:?}");
        }
    }
}
