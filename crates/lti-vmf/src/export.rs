//! Assembles the complete map document.

use std::collections::{BTreeMap, BTreeSet};

use lti_level::{
    BLOCK_SIZE, Cell, Connection, Element, ElementKind, Face, Hazard, Level, Problem, Side,
};

use crate::brush::{self, Brush};
use crate::keyvalues::Node;
use crate::lights;
use crate::material;
use crate::prefab;

/// Height of the cubemap sample above the floor: the eyes of the player.
const EYE_HEIGHT: i32 = 64;

/// Height above the floor of what plays the background sound. Ramps would cover it
/// if it was lower.
const SOUND_HEIGHT: i32 = 96;

/// Background sound of a chamber, and how far it reaches.
const CHAMBER_SOUND: (&str, i32) = ("explore_space", 512);

/// How far the sound of an element reaches, and the least distance between two that
/// are the same.
const ELEMENT_SOUND: (i32, i32) = (384, 256);

/// The level cannot be exported because it has problems.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the level has {} problem(s) that must be fixed first", .0.len())]
pub struct ExportError(pub Vec<Problem>);

/// Hands out the unique identifiers every VMF object needs.
#[derive(Default)]
pub struct Ids(u32);

impl Ids {
    /// Returns the next unused identifier.
    pub const fn next(&mut self) -> u32 {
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
    let mut problems = level.validate();
    problems.retain(|problem| problem.is_blocking());
    if !problems.is_empty() {
        return Err(ExportError(problems));
    }

    let mut ids = Ids::default();
    let elements = prefab::build(level, &mut ids);
    let version = Node::new("versioninfo")
        .with("editorversion", 400)
        .with("editorbuild", 0)
        .with("mapversion", 1)
        .with("formatversion", 100)
        .with("prefab", 0);
    let mut brushes = Vec::new();
    let mut solids = Vec::new();
    let world_id = ids.next();
    for brush in brush::build(level, &elements.holes) {
        // The solid takes the next identifier, and its sides the ones after it.
        let first_side = ids.0 + 2;
        solids.push(solid(&brush, &mut ids));
        brushes.push((brush, first_side));
    }
    for brush in &elements.liquids {
        solids.push(solid(brush, &mut ids));
    }
    let world = Node::new("world")
        .with("id", world_id)
        .with("mapversion", 1)
        .with("classname", "worldspawn")
        .with("detailmaterial", "detail/detailsprites")
        .with("detailvbsp", "detail.vbsp")
        .with("maxpropscreenwidth", -1)
        .with("skyname", "sky_day01_01")
        .with_children(solids);
    let names = prefab::names(level);
    let mut overlays = Vec::new();
    for (Connection { from, .. }, line) in level.lights() {
        let name = format!("{}_{}", names[&from], prefab::LIGHTS);
        for light in line.lights {
            overlays.push(lights::overlay(&light, &name, &brushes, &mut ids));
        }
        if let Some(place) = line.sign {
            overlays.extend(lights::sign(&place, &name, &mut ids));
        }
        for plate in line.plates {
            overlays.push(lights::plate(&plate, &brushes, &mut ids));
        }
    }

    for (face, element) in level.elements() {
        if element.kind == ElementKind::BallCatcher {
            let name = format!("{}_{}", names[&face], prefab::LIGHTS);
            let target = level.across_from(face);
            overlays.push(lights::spot(target, &name, &brushes, &mut ids));
        }
        let signs = lights::signs(face, element);
        if element.kind == ElementKind::Exit {
            overlays.push(lights::still(&signs, &mut ids));
        } else if element.kind == ElementKind::Countdown {
            overlays.extend(lights::countdown(&names[&face], &signs, &mut ids));
        }
    }

    let mut out = String::new();
    version.write(&mut out);
    world.write(&mut out);
    let cubemaps = cubemaps(level, &mut ids);
    let sounds = soundscapes(level, &mut ids);
    let entities = elements.entities.iter().chain(&overlays);
    for entity in entities.chain(&cubemaps).chain(&sounds) {
        entity.write(&mut out);
    }
    Ok(out)
}

/// Creates the cubemaps of the rooms.
fn cubemaps(level: &Level, ids: &mut Ids) -> Vec<Node> {
    let cells = spread(level).into_iter();
    cells
        .map(|cell| entity("env_cubemap", point_in(cell, EYE_HEIGHT), ids))
        .collect()
}

/// Background sound the original maps have around an element, if any.
fn element_sound(element: Element) -> Option<&'static str> {
    match element.kind {
        // The other fields have a sound of their own.
        ElementKind::EmancipationGrid if element.hazard != Hazard::Emancipation => None,
        ElementKind::Turret | ElementKind::RocketTurret => Some("turret_danger"),
        ElementKind::BallLauncher | ElementKind::BallCatcher => Some("energy_ball"),
        ElementKind::EmancipationGrid => Some("cleanser"),
        ElementKind::Incinerator => Some("fire_pit"),
        ElementKind::Platform => Some("track_train"),
        _ => None,
    }
}

/// Creates what plays the background sounds of the rooms. The player hears the closest
/// one in sight.
fn soundscapes(level: &Level, ids: &mut Ids) -> Vec<Node> {
    let (reach, apart) = ELEMENT_SOUND;
    let mut places: BTreeMap<Cell, (&str, i32)> = BTreeMap::new();
    let sources = level.elements().filter_map(|(face, element)| {
        let sound = element_sound(element)?;
        Some((face.cell, sound))
    });
    // The sound of toxic goo comes from right over its surface.
    let goo = level.goo().into_iter().filter(|(_, surface)| *surface);
    let goo = goo.map(|(cell, _)| (cell.neighbor(Side::Up), "goo_pit"));
    for (cell, sound) in sources.chain(goo.filter(|(cell, _)| level.is_open(*cell))) {
        let at = point_in(cell, 0);
        let is_near = |(cell, (other, _)): (&Cell, &(&str, i32))| {
            let other_at = point_in(*cell, 0);
            *other == sound && (0..3).all(|axis| (at[axis] - other_at[axis]).abs() < apart)
        };
        if !places.iter().any(is_near) {
            places.entry(cell).or_insert((sound, reach));
        }
    }
    for cell in spread(level) {
        places.entry(cell).or_insert(CHAMBER_SOUND);
    }
    places
        .into_iter()
        .map(|(cell, (sound, radius))| soundscape(point_in(cell, SOUND_HEIGHT), sound, radius, ids))
        .collect()
}

/// Plays one of the background sounds that the game has for its test chambers.
pub fn soundscape(at: [i32; 3], sound: &str, radius: i32, ids: &mut Ids) -> Node {
    entity("env_soundscape", at, ids)
        .with("soundscape", format_args!("portal_testchmb.{sound}"))
        .with("radius", radius)
        .with("StartDisabled", 0)
}

/// Chooses cells spread over the floor and over toxic goo, so that each one serves itself and the cells
/// around it.
///
/// A cell is skipped only if a chosen one is next to it with nothing but open
/// space in between, so no corner of the level is ever left out.
fn spread(level: &Level) -> BTreeSet<Cell> {
    let mut chosen = BTreeSet::new();
    let goo = level.goo();
    for cell in level.open_cells() {
        let below = cell.neighbor(Side::Down);
        // It would be inside these.
        let floor = Face {
            cell,
            side: Side::Down,
        };
        let is_solid =
            |element: Element| element.kind.is_diagonal() || element.kind == ElementKind::Ramp;
        if level.element(floor).is_some_and(is_solid) {
            continue;
        }
        if goo.contains_key(&cell) || (level.is_open(below) && !goo.contains_key(&below)) {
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

/// Creates an entity with the fields they all share.
pub fn entity(class: &'static str, [x, y, z]: [i32; 3], ids: &mut Ids) -> Node {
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
pub fn solid(brush: &Brush, ids: &mut Ids) -> Node {
    let id = ids.next();
    let sides = Side::ALL
        .into_iter()
        .zip(brush.sides)
        .map(|(side, material)| side_node(side_points(brush, side), side, material, ids));
    // Collected first because the closure above borrows `ids`.
    let sides: Vec<_> = sides.collect();
    Node::new("solid").with("id", id).with_children(sides)
}

/// Writes a solid that has the same outline at both ends.
///
/// The ends are convex and list their corners in the same order. The sides
/// between them have the last material.
pub fn prism(ends: [&[[i32; 3]]; 2], materials: [&'static str; 3], ids: &mut Ids) -> Node {
    prism_with(ends, |index| (materials[index.min(2)], [0; 2]), ids)
}

/// The same, with a material for each side and how far its texture is moved, in pixels. They
/// are the front, the back, and the ones between them in the order of the corners.
pub fn prism_with(
    ends: [&[[i32; 3]]; 2],
    cover: impl Fn(usize) -> (&'static str, [i32; 2]),
    ids: &mut Ids,
) -> Node {
    let id = ids.next();
    let [front, back] = ends;
    let mut planes = vec![
        ([front[0], front[1], front[2]], cover(0)),
        ([back[0], back[1], back[2]], cover(1)),
    ];
    for (index, corner) in front.iter().enumerate() {
        let next = front[(index + 1) % front.len()];
        planes.push(([*corner, next, back[index]], cover(index + 2)));
    }
    let corners = front.iter().chain(back);
    let count = (front.len() + back.len()) as i32;
    let sum = [0, 1, 2].map(|axis| corners.clone().map(|corner| corner[axis]).sum::<i32>());
    let sides = planes.into_iter().map(|([a, b, c], (material, shift))| {
        // Which way the points turn depends on where the solid is.
        let normal = normal([a, b, c]);
        let inwards: i32 = (0..3)
            .map(|axis| normal[axis] * (sum[axis] - count * a[axis]))
            .sum();
        let points = if inwards > 0 { [a, c, b] } else { [a, b, c] };
        // The texture is projected along the axis closest to the normal.
        let side = Side::ALL
            .into_iter()
            .max_by_key(|side| -> i32 {
                (0..3).map(|axis| side.normal()[axis] * normal[axis]).sum()
            })
            .unwrap_or(Side::Up);
        shifted_side(points, side, material, shift, ids)
    });
    let sides: Vec<_> = sides.collect();
    Node::new("solid").with("id", id).with_children(sides)
}

/// Direction a plane faces, given by three points in the order the engine uses.
fn normal([a, b, c]: [[i32; 3]; 3]) -> [i32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    // Clockwise winding: the outward normal is v x u.
    [
        v[1] * u[2] - v[2] * u[1],
        v[2] * u[0] - v[0] * u[2],
        v[0] * u[1] - v[1] * u[0],
    ]
}

/// Writes one side of a solid. `side` chooses the direction of the texture.
pub fn side_node(points: [[i32; 3]; 3], side: Side, material: &'static str, ids: &mut Ids) -> Node {
    shifted_side(points, side, material, [0; 2], ids)
}

/// The same, with the texture moved by some pixels.
fn shifted_side(
    points: [[i32; 3]; 3],
    side: Side,
    material: &'static str,
    [u, mut v]: [i32; 2],
    ids: &mut Ids,
) -> Node {
    let (u_axis, v_axis) = match side {
        Side::Up | Side::Down => ("1 0 0", "0 -1 0"),
        Side::East | Side::West => ("0 1 0", "0 0 -1"),
        Side::North | Side::South => ("1 0 0", "0 0 -1"),
    };
    let [along, down] = match side {
        Side::Up | Side::Down => [0, 1],
        Side::East | Side::West => [1, 2],
        Side::North | Side::South => [0, 2],
    };
    let [wide, high] = [along, down].map(|axis| {
        let [a, b, c] = points.map(|point| point[axis]);
        [a.min(b).min(c), a.max(b).max(c)]
    });
    let [width, height] = [wide, high].map(|[least, most]| most - least);
    let scale = material::TEXTURE_SCALE;
    let mut v_scale = scale.to_owned();
    // The stripes and the bars go along the edge, so the height of the texture has to cross it.
    let is_bar = material == material::WINDOW_FRAME;
    let is_across = material == material::HAZARD && width == material::HAZARD_HEIGHT
        || is_bar && width < height;
    let (u_axis, v_axis) = if is_across {
        (v_axis, u_axis)
    } else {
        (u_axis, v_axis)
    };
    // The picture of a bar has edges, so all of it has to fit in the thin ones. The others
    // have the size of the original maps.
    let thickness = width.min(height);
    if is_bar {
        let pixels = match thickness {
            1..=4 => material::FRAME_HEIGHT / thickness,
            _ => 2,
        };
        v = if is_across { -wide[0] } else { high[1] } * pixels;
        v = v.rem_euclid(material::FRAME_HEIGHT);
        v_scale = (1.0 / f64::from(pixels)).to_string();
    }
    let plane = points.map(|[x, y, z]| format!("({x} {y} {z})")).join(" ");
    Node::new("side")
        .with("id", ids.next())
        .with("plane", plane)
        .with("material", material)
        .with("uaxis", format_args!("[{u_axis} {u}] {scale}"))
        .with("vaxis", format_args!("[{v_axis} {v}] {v_scale}"))
        .with("rotation", 0)
        .with("lightmapscale", 16)
        .with("smoothing_groups", 0)
}

/// Returns three points of one side of a brush.
///
/// They must turn clockwise when seen from outside the brush, otherwise `vbsp`
/// takes the inside for the outside.
pub const fn side_points(brush: &Brush, side: Side) -> [[i32; 3]; 3] {
    let [x0, y0, z0] = brush.min;
    let [x1, y1, z1] = brush.max;
    match side {
        Side::Up => [[x0, y1, z1], [x1, y1, z1], [x1, y0, z1]],
        Side::Down => [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0]],
        Side::West => [[x0, y1, z1], [x0, y0, z1], [x0, y0, z0]],
        Side::East => [[x1, y1, z0], [x1, y0, z0], [x1, y0, z1]],
        Side::North => [[x1, y1, z1], [x0, y1, z1], [x0, y1, z0]],
        Side::South => [[x1, y0, z0], [x0, y0, z0], [x0, y0, z1]],
    }
}

#[cfg(test)]
mod tests {
    use lti_level::{Face, Facing};

    use super::*;

    #[test]
    fn every_plane_faces_outwards() {
        let brush = Brush::plain([-128, 256, 0], [512, 384, 256], material::NODRAW);
        for side in Side::ALL {
            let normal = normal(side_points(&brush, side)).map(i32::signum);
            assert_eq!(normal, side.normal(), "{side:?}");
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
    fn elements_have_their_background_sound() {
        let mut level = Level::room("test", [6, 1, 1]);
        for x in [2, 3] {
            level.open_cell(Cell::new(x, 0, -1));
        }
        for (cell, kind) in [
            (Cell::new(2, 0, -1), ElementKind::Goo),
            (Cell::new(5, 0, 0), ElementKind::Turret),
        ] {
            let side = Side::Down;
            let element = Element::new(kind, Facing::East);
            level.set_element(Face { cell, side }, Some(element));
        }
        let nodes = soundscapes(&level, &mut Ids::default());
        let count = |sound: &str| {
            let name = format!("portal_testchmb.{sound}");
            let has = |node: &&Node| node.has("soundscape", &name);
            nodes.iter().filter(has).count()
        };
        // The pool is a single place, and the rest of the room is not silent.
        assert_eq!((count("goo_pit"), count("turret_danger")), (1, 1));
        assert!(count("explore_space") > 0);
    }

    #[test]
    fn music_starts_with_the_level_when_there_is_no_door() {
        let mut level = Level::room("test", [4, 4, 2]);
        let silent = export(&level).unwrap();
        level.music = Some(lti_level::Song::StillAlive);
        let vmf = export(&level).unwrap();
        for text in ["Portal.song_credits", "music,PlaySound,,0,-1"] {
            assert!(vmf.contains(text) && !silent.contains(text), "{text}");
        }
    }

    #[test]
    fn no_corridor_is_left_without_cubemaps() {
        // A bent corridor: every cell must have a cubemap in it or next to it.
        let mut level = Level::new("corridor");
        for (x, y) in [(1, 1), (2, 1), (3, 1), (3, 2), (3, 3), (4, 3)] {
            level.open_cell(Cell::new(x, y, 0));
        }
        let chosen = spread(&level);
        for cell in level.open_cells() {
            let near = |other: Cell| (other.x - cell.x).abs() <= 1 && (other.y - cell.y).abs() <= 1;
            assert!(chosen.iter().copied().any(near), "{cell:?} has none");
        }
    }
}
