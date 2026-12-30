//! Writes the lines of lights that go from each button to what it opens.
//!
//! They are the same overlays the original maps use. All the pieces of a line
//! have one name, so that one entity turns them on and off together.

use sgm_level::{Light, Side};

use crate::brush::Brush;
use crate::export::{Ids, entity};
use crate::keyvalues::Node;

/// Length of line one repetition of the texture covers, in Source units.
const TEXTURE_LENGTH: i32 = 32;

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
