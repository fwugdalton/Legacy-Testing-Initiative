//! Assembles the complete map document.

use std::collections::BTreeSet;

use sgm_level::{BLOCK_SIZE, Cell, Level, Problem, Side};

use crate::brush::{self, Brush};
use crate::keyvalues::Node;
use crate::material;

/// Distance between a light and the ceiling, in Source units.
const LIGHT_DROP: i32 = 24;

/// Height of the cubemap sample above the floor: the eyes of the player.
const EYE_HEIGHT: i32 = 64;

/// The level cannot be exported because it has problems.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the level has {} problem(s) that must be fixed first", .0.len())]
pub struct ExportError(pub Vec<Problem>);

/// Hands out the unique identifiers every VMF object needs.
#[derive(Default)]
struct Ids(u32);

impl Ids {
    /// Returns the next unused identifier.
    const fn next(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

/// Converts a valid level into the text of a VMF file.
///
/// # Errors
///
/// Returns the list of problems when the level does not pass validation.
pub fn export(level: &Level) -> Result<String, ExportError> {
    let problems = level.validate();
    if !problems.is_empty() {
        return Err(ExportError(problems));
    }

    let mut ids = Ids::default();
    let version = Node::new("versioninfo")
        .with("editorversion", 400)
        .with("editorbuild", 0)
        .with("mapversion", 1)
        .with("formatversion", 100)
        .with("prefab", 0);
    let world = Node::new("world")
        .with("id", ids.next())
        .with("mapversion", 1)
        .with("classname", "worldspawn")
        .with("detailmaterial", "detail/detailsprites")
        .with("detailvbsp", "detail.vbsp")
        .with("maxpropscreenwidth", -1)
        .with("skyname", "sky_day01_01")
        .with_children(
            brush::build(level)
                .iter()
                .map(|brush| solid(brush, &mut ids)),
        );

    let mut out = String::new();
    version.write(&mut out);
    world.write(&mut out);
    for entity in entities(level, &mut ids) {
        entity.write(&mut out);
    }
    Ok(out)
}

/// Creates the point entities: player start, lights and cubemaps.
fn entities(level: &Level, ids: &mut Ids) -> Vec<Node> {
    let mut nodes = Vec::new();
    if let Some(start) = level.player_start {
        // One unit above the floor, so the player never starts inside it.
        let origin = point_in(start.cell, 1);
        nodes.push(
            entity("info_player_start", origin, ids)
                .with("angles", format_args!("0 {} 0", start.facing.yaw())),
        );
    }
    for cell in spread(level, Side::Up) {
        // Color and brightness taken from the lights of the original maps.
        nodes.push(
            entity("light", point_in(cell, BLOCK_SIZE - LIGHT_DROP), ids)
                .with("_light", "183 204 218 300")
                .with("_lightHDR", "183 204 218 150")
                .with("_lightscaleHDR", 1)
                .with("_quadratic_attn", 1),
        );
    }
    for cell in spread(level, Side::Down) {
        nodes.push(entity("env_cubemap", point_in(cell, EYE_HEIGHT), ids));
    }
    nodes
}

/// Chooses cells spread over the ceiling ([`Side::Up`]) or the floor
/// ([`Side::Down`]), so that each one serves itself and the cells around it.
///
/// A cell is skipped only if a chosen one is next to it with nothing but open
/// space in between, so no corner of the level is ever left out.
fn spread(level: &Level, side: Side) -> BTreeSet<Cell> {
    let mut chosen = BTreeSet::new();
    for cell in level.open_cells() {
        if level.is_open(cell.neighbor(side)) {
            continue;
        }
        let served = (-1..=1).any(|dx| {
            (-1..=1).any(|dy| {
                let at = |x, y| Cell::new(cell.x + x, cell.y + y, cell.z);
                chosen.contains(&at(dx, dy)) && level.is_open(at(dx, 0)) && level.is_open(at(0, dy))
            })
        });
        if !served {
            chosen.insert(cell);
        }
    }
    chosen
}

/// Creates a point entity with the fields they all share.
fn entity(class: &'static str, [x, y, z]: [i32; 3], ids: &mut Ids) -> Node {
    Node::new("entity")
        .with("id", ids.next())
        .with("classname", class)
        .with("origin", format_args!("{x} {y} {z}"))
}

/// Position at the center of a cell, `height` units above its floor.
const fn point_in(cell: Cell, height: i32) -> [i32; 3] {
    [
        cell.x * BLOCK_SIZE + BLOCK_SIZE / 2,
        cell.y * BLOCK_SIZE + BLOCK_SIZE / 2,
        cell.z * BLOCK_SIZE + height,
    ]
}

/// Writes one brush with its six sides.
fn solid(brush: &Brush, ids: &mut Ids) -> Node {
    let id = ids.next();
    let sides = Side::ALL.into_iter().zip(brush.sides).map(|(side, shown)| {
        let (plane, u_axis, v_axis) = side_geometry(brush, side);
        Node::new("side")
            .with("id", ids.next())
            .with("plane", plane)
            .with(
                "material",
                shown.map_or(material::NODRAW, |surface| {
                    material::for_surface(surface, side)
                }),
            )
            .with(
                "uaxis",
                format_args!("[{u_axis} 0] {}", material::TEXTURE_SCALE),
            )
            .with(
                "vaxis",
                format_args!("[{v_axis} 0] {}", material::TEXTURE_SCALE),
            )
            .with("rotation", 0)
            .with("lightmapscale", 16)
            .with("smoothing_groups", 0)
    });
    // Collected first because the closure above borrows `ids`.
    let sides: Vec<_> = sides.collect();
    Node::new("solid").with("id", id).with_children(sides)
}

/// Returns the plane and the texture axes of one side of a brush.
///
/// The three points must turn clockwise when seen from outside the brush,
/// otherwise `vbsp` takes the inside for the outside.
fn side_geometry(brush: &Brush, side: Side) -> (String, &'static str, &'static str) {
    let [x0, y0, z0] = brush.min_units();
    let [x1, y1, z1] = brush.max_units();
    let (points, u_axis, v_axis) = match side {
        Side::Up => (
            [[x0, y1, z1], [x1, y1, z1], [x1, y0, z1]],
            "1 0 0",
            "0 -1 0",
        ),
        Side::Down => (
            [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0]],
            "1 0 0",
            "0 -1 0",
        ),
        Side::West => (
            [[x0, y1, z1], [x0, y0, z1], [x0, y0, z0]],
            "0 1 0",
            "0 0 -1",
        ),
        Side::East => (
            [[x1, y1, z0], [x1, y0, z0], [x1, y0, z1]],
            "0 1 0",
            "0 0 -1",
        ),
        Side::North => (
            [[x1, y1, z1], [x0, y1, z1], [x0, y1, z0]],
            "1 0 0",
            "0 0 -1",
        ),
        Side::South => (
            [[x1, y0, z0], [x0, y0, z0], [x0, y0, z1]],
            "1 0 0",
            "0 0 -1",
        ),
    };
    let plane = points.map(|[x, y, z]| format!("({x} {y} {z})")).join(" ");
    (plane, u_axis, v_axis)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads the three points of a plane back from its text.
    fn parse_plane(text: &str) -> [[i64; 3]; 3] {
        let numbers: Vec<i64> = text
            .split(|c: char| "() ".contains(c))
            .filter(|part| !part.is_empty())
            .map(|part| part.parse().unwrap())
            .collect();
        [0, 3, 6].map(|i| [numbers[i], numbers[i + 1], numbers[i + 2]])
    }

    #[test]
    fn every_plane_faces_outwards() {
        let brush = Brush {
            min: Cell::new(-1, 2, 0),
            max: Cell::new(3, 2, 1),
            sides: [None; 6],
        };
        for side in Side::ALL {
            let [a, b, c] = parse_plane(&side_geometry(&brush, side).0);
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            // Clockwise winding: the outward normal is v x u.
            let normal = [
                (v[1] * u[2] - v[2] * u[1]).signum(),
                (v[2] * u[0] - v[0] * u[2]).signum(),
                (v[0] * u[1] - v[1] * u[0]).signum(),
            ];
            assert_eq!(normal, side.normal().map(i64::from), "{side:?}");
        }
    }

    #[test]
    fn invalid_levels_are_refused() {
        assert_eq!(
            export(&Level::new("empty")),
            Err(ExportError(vec![Problem::Empty]))
        );
    }

    #[test]
    fn no_corridor_is_left_without_light() {
        // A bent corridor: every cell must have a light in it or next to it.
        let mut level = Level::new("corridor");
        for (x, y) in [(1, 1), (2, 1), (3, 1), (3, 2), (3, 3), (4, 3)] {
            level.open_cell(Cell::new(x, y, 0));
        }
        let lights = spread(&level, Side::Up);
        for cell in level.open_cells() {
            let near = |other: Cell| (other.x - cell.x).abs() <= 1 && (other.y - cell.y).abs() <= 1;
            assert!(lights.iter().copied().any(near), "{cell:?} is dark");
        }
    }
}
