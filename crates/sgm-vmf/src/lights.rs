//! Writes the lines of lights that go from each button to what it opens.
//!
//! They are the same overlays the original maps use. All the pieces of a line
//! have one name, so that one entity turns them on and off together.

use sgm_level::{BLOCK_SIZE, Cell, Face, Light, Side};

use crate::brush::Brush;
use crate::export::{Ids, entity, side_node, side_points};
use crate::keyvalues::Node;
use crate::material;
use crate::prefab::Model;

/// Length of line one repetition of the texture covers, in Source units.
const TEXTURE_LENGTH: i32 = 32;

/// Shows a cross, or a check mark while the button is down.
pub const SIGN: &str = "SIGNAGE/SIGNAGE_DOORSTATE";

/// Edge of a sign.
const SIGN_EDGE: &str = "SIGNAGE/SIGNAGE_BORDER";

/// How far a sign stands out from the wall.
pub const SIGN_DEPTH: i32 = 4;

/// Pixels of the texture of a sign for each unit.
const SIGN_PIXELS: i32 = 4;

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
    let middle = [0, 1, 2].map(|axis| i32::midpoint(light.min[axis], light.max[axis]));
    let half = (light.max[along] - light.min[along]) / 2;
    let (material, repetitions) = match (light.axis.is_some(), light.side) {
        (true, Side::Down) => ("INDICATOR_LIGHTS_FLOOR", f64::from(2 * half)),
        (true, _) => ("INDICATOR_LIGHTS_WALL", f64::from(2 * half)),
        (false, Side::Down) => ("INDICATOR_LIGHTS_CORNER_FLOOR", f64::from(TEXTURE_LENGTH)),
        (false, _) => ("INDICATOR_LIGHTS_CORNER_WALL", f64::from(TEXTURE_LENGTH)),
    };
    let text = |[x, y, z]: [i32; 3]| format!("{x} {y} {z}");
    entity("info_overlay", middle, ids)
        .with("targetname", name)
        .with(
            "material",
            format_args!("SIGNAGE/INDICATOR_LIGHTS/{material}"),
        )
        .with("sides", sides_under(light, brushes).join(" "))
        .with("RenderOrder", 0)
        .with("StartU", 0)
        .with("EndU", repetitions / f64::from(TEXTURE_LENGTH))
        .with("StartV", 1)
        .with("EndV", 0)
        .with("BasisOrigin", text(middle))
        .with("BasisU", text(u))
        .with("BasisV", text(v))
        .with("BasisNormal", text(normal))
        .with("uv0", text([-half, -4, 0]))
        .with("uv1", text([-half, 4, 0]))
        .with("uv2", text([half, 4, 0]))
        .with("uv3", text([half, -4, 0]))
        .with("fademindist", -1)
        .with("fademaxdist", 0)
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
    let front = place.side.opposite();
    let mut brush = Brush::plain(place.min, place.max, SIGN_EDGE);
    for axis in 0..3 {
        match front.normal()[axis] {
            1 => brush.max[axis] += SIGN_DEPTH,
            -1 => brush.min[axis] -= SIGN_DEPTH,
            _ => {}
        }
    }
    let middle = [0, 1, 2].map(|axis| i32::midpoint(place.min[axis], place.max[axis]));
    let node = entity("func_brush", middle, ids)
        .with("targetname", name)
        .with("StartDisabled", 0)
        .with("Solidity", 0)
        .with("spawnflags", 2);
    let solid = Node::new("solid").with("id", ids.next());
    let sides = Side::ALL.map(|side| {
        let points = side_points(&brush, side);
        if side == front {
            let [u, v] = sign_axes(place);
            side_node(points, side, SIGN, ids)
                .replace("uaxis", u)
                .replace("vaxis", v)
        } else if side == place.side {
            side_node(points, side, material::NODRAW, ids)
        } else {
            side_node(points, side, SIGN_EDGE, ids)
        }
    });
    let frame = sign_frame(place);
    let [_, yaw, _] = frame.angles;
    let frame = entity("prop_static", frame.origin, ids)
        .with("angles", format_args!("0 {yaw} 0"))
        .with("model", frame.path)
        .with("skin", frame.skin)
        .with("solid", 6);
    [node.with_children([solid.with_children(sides)]), frame]
}

/// Position of the texture on the front of a sign: it goes from left to right
/// for who looks at the wall, and from top to bottom.
fn sign_axes(place: &Light) -> [String; 2] {
    let [x, y, _] = place.side.normal();
    let right = [y, -x];
    // The left edge is the one with the smallest value along that direction.
    let along = |corner: [i32; 3]| corner[0] * right[0] + corner[1] * right[1];
    let left = along(place.min).min(along(place.max));
    let size = (place.max[2] - place.min[2]) * SIGN_PIXELS;
    let shift = |start: i32| (-start * SIGN_PIXELS).rem_euclid(size);
    let scale = material::TEXTURE_SCALE;
    [
        format!("[{} {} 0 {}] {scale}", right[0], right[1], shift(left)),
        format!("[0 0 -1 {}] {scale}", shift(-place.max[2])),
    ]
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
        let [u, v] = sign_axes(&place);
        assert_eq!(u, "[0 -1 0 48] 0.25");
        assert_eq!(v, "[0 0 -1 0] 0.25");
        assert_eq!((-300 * 4 + 48) % 128, 0);
        assert_eq!(sign_frame(&place).origin, [252, 284, 80]);
        assert_eq!(sign_frame(&place).angles, [0, 180, 0]);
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
