//! Converts levels into triangles.

use std::collections::{BTreeMap, BTreeSet};

use bytemuck::{Pod, Zeroable};
use glam::{IVec3, Mat3, Vec2, Vec3};
use lti_assets::ModelVertex;
use lti_level::{
    BLOCK_SIZE, Cell, Element, ElementKind, Face, Facing, GOO_DEPTH, Level, Light, Side, Squares,
    Surface,
};

use crate::pick::{corner, normal};

/// Corner of a textured triangle. The layout matches `shader.wgsl`.
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct SurfaceVertex {
    /// Position in blocks.
    pub position: Vec3,
    /// Texture coordinates. One unit is one block.
    pub uv: Vec2,
    /// Which material to use, see [`material_index`].
    pub material: u32,
    /// Brightness, from 0 to 1. A negative one paints the surface red.
    pub light: f32,
}

/// Corner of a triangle with a plain color. The layout matches `shader.wgsl`.
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct ColorVertex {
    /// Position in blocks.
    pub position: Vec3,
    /// Red, green, blue and opacity, from 0 to 1.
    pub color: [f32; 4],
}

/// Position of a material in the list given to the renderer.
///
/// `side` is the side of the open cell, so [`Side::Down`] is a floor.
const fn material_index(surface: Surface, side: Side, squares: Squares) -> u32 {
    match (surface, side) {
        (Surface::Portal, Side::Down) => 0,
        (Surface::Portal, Side::Up) => 1,
        (Surface::Portal, _) => 2,
        (Surface::NoPortal, Side::Down) => 3,
        (Surface::NoPortal, _) => 4 + squares as u32,
    }
}

/// Fixed light for each direction, so that edges are visible.
const fn light(side: Side) -> f32 {
    match side {
        Side::Down => 1.0,
        Side::East | Side::West => 0.82,
        Side::North | Side::South => 0.66,
        Side::Up => 0.5,
    }
}

/// The four corners of a face, counterclockwise when seen from the open side.
fn corners(face: Face) -> [Vec3; 4] {
    let normal = normal(face);
    // Two axes along the face. Their cross product points at the viewer.
    let (u, v) = match face.side {
        Side::East => (Vec3::Z, Vec3::Y),
        Side::West => (Vec3::Y, Vec3::Z),
        Side::North => (Vec3::X, Vec3::Z),
        Side::South => (Vec3::Z, Vec3::X),
        Side::Up => (Vec3::Y, Vec3::X),
        Side::Down => (Vec3::X, Vec3::Y),
    };
    let start = corner(face.cell) + normal.max(Vec3::ZERO);
    [start, start + u, start + u + v, start + v]
}

/// Edges of a group of faces, without the ones between two of them on the same plane.
#[must_use]
pub fn outline<'a>(faces: impl IntoIterator<Item = &'a Face>) -> Vec<[Vec3; 2]> {
    let edges: BTreeSet<[[i32; 3]; 2]> = faces
        .into_iter()
        .flat_map(|face| {
            let corners = corners(*face).map(|corner| corner.as_ivec3().to_array());
            [0, 1, 2, 3].map(|i| [corners[i], corners[(i + 1) % 4]])
        })
        .collect();
    // Faces side by side go along their common edge in opposite directions.
    let border = edges.iter().filter(|[a, b]| !edges.contains(&[*b, *a]));
    border
        .map(|edge| edge.map(|corner| IVec3::from_array(corner).as_vec3()))
        .collect()
}

/// The twelve edges of a box, given by its two corners.
#[must_use]
pub fn box_edges(corners: [Vec3; 2]) -> [[Vec3; 2]; 12] {
    std::array::from_fn(|index| {
        // Each group of four goes along one axis.
        let axis = index / 4;
        [0, 1].map(|end| {
            let mut point = Vec3::ZERO;
            point[axis] = corners[end][axis];
            point[(axis + 1) % 3] = corners[index % 2][(axis + 1) % 3];
            point[(axis + 2) % 3] = corners[index / 2 % 2][(axis + 2) % 3];
            point
        })
    })
}

/// Order of the corners in the two triangles of a square.
const TRIANGLES: [usize; 6] = [0, 1, 2, 0, 2, 3];

/// Texture coordinates of a point of the level, in the same directions the map
/// generator writes in the VMF.
const fn texture_position(side: Side, p: Vec3) -> Vec2 {
    match side {
        Side::Up | Side::Down => Vec2::new(p.x, -p.y),
        Side::East | Side::West => Vec2::new(p.y, -p.z),
        Side::North | Side::South => Vec2::new(p.x, -p.z),
    }
}

/// Builds a flat piece of wall that faces `side`. The corners use the units of
/// the engine and form a convex outline, in any order of turning. `material` is its
/// position in the list given to the renderer.
#[must_use]
pub fn panel(corners: &[[i32; 3]], side: Side, material: u32) -> Vec<SurfaceVertex> {
    let facing = IVec3::from_array(side.normal()).as_vec3();
    let points: Vec<Vec3> = corners
        .iter()
        .map(|corner| IVec3::from_array(*corner).as_vec3() / BLOCK_SIZE as f32)
        .collect();
    let mut vertices = Vec::new();
    for index in 2..points.len() {
        let [a, b, c] = [points[0], points[index - 1], points[index]];
        let visible = (b - a).cross(c - a).dot(facing) > 0.0;
        let triangle = if visible { [a, b, c] } else { [a, c, b] };
        vertices.extend(triangle.map(|p| SurfaceVertex {
            position: p,
            uv: texture_position(side, p),
            material,
            light: light(side.opposite()),
        }));
    }
    vertices
}

/// Builds the visible faces of a level. The ones around toxic goo are of metal, as in the
/// game.
#[must_use]
pub fn surfaces(level: &Level, faces: &[Face]) -> Vec<SurfaceVertex> {
    let mut vertices = Vec::with_capacity(faces.len() * TRIANGLES.len());
    let goo = level.goo();
    for face in faces {
        let whole = corners(*face);
        let surface = if goo.contains_key(&face.cell) {
            Surface::NoPortal
        } else {
            level.surface(*face)
        };
        let mut add = |corners: [Vec3; 4], squares| {
            vertices.extend(TRIANGLES.map(|i| SurfaceVertex {
                position: corners[i],
                uv: texture_position(face.side, corners[i]),
                material: material_index(surface, face.side, squares),
                light: light(face.side),
            }));
        };
        if surface == Surface::Portal || face.side == Side::Down {
            add(whole, Squares::Small);
            continue;
        }
        for near in whole {
            // The quarter that has this corner of the face.
            let quarter = whole.map(|corner| (corner + near) / 2.0);
            // Twice its middle, which counts halves of a block.
            let half = (quarter[0] + quarter[2]).floor().as_ivec3();
            let half = Cell::new(half.x, half.y, half.z);
            add(quarter, level.squares(*face, half));
        }
    }
    vertices
}

/// Height of the surface of the goo of a block.
fn goo_surface(cell: Cell) -> f32 {
    cell.z as f32 + 1.0 - GOO_DEPTH as f32 / BLOCK_SIZE as f32
}

/// Draws toxic goo, given by [`Level::goo`]. Its sides are seen where the walls that face
/// away from the camera are not.
#[must_use]
pub fn goo(cells: &BTreeMap<Cell, bool>, color: [f32; 4]) -> Vec<ColorVertex> {
    let mut vertices = Vec::new();
    for (cell, is_surface) in cells {
        for side in Side::ALL {
            let beside = cell.neighbor(side);
            if cells.contains_key(&beside) {
                continue;
            }
            // Seen from outside.
            let corners = corners(Face {
                cell: beside,
                side: side.opposite(),
            });
            vertices.extend(TRIANGLES.map(|i| {
                let mut position = corners[i];
                if *is_surface {
                    position.z = position.z.min(goo_surface(*cell));
                }
                ColorVertex { position, color }
            }));
        }
    }
    vertices
}

/// Draws what stands for toxic goo in its block: somebody of the given color who sinks in it,
/// and waves around.
#[must_use]
pub fn swimmer(cell: Cell, [r, g, b]: [f32; 3]) -> Vec<ColorVertex> {
    let middle = Vec3::new(
        cell.x as f32 + 0.5,
        cell.y as f32 + 0.5,
        goo_surface(cell) + 0.005,
    );
    let mut vertices = Vec::new();
    let flat = |angle: f32, radius: f32| {
        let (sin, cos) = angle.sin_cos();
        middle + Vec3::new(cos, sin, 0.0) * radius
    };
    let pieces = 32_u8;
    for radius in [0.14, 0.2, 0.27, 0.34] {
        for piece in 0..pieces {
            let [from, to] = [piece, piece + 1]
                .map(|end| f32::from(end) / f32::from(pieces) * std::f32::consts::TAU);
            let (inner, outer) = (radius, radius + 0.012);
            let corners = [
                flat(from, inner),
                flat(from, outer),
                flat(to, outer),
                flat(to, inner),
            ];
            vertices.extend(TRIANGLES.map(|i| ColorVertex {
                position: corners[i],
                color: [0.7, 0.75, 0.65, 0.6],
            }));
        }
    }
    let (above, sunk) = ([r, g, b, 1.0], [r, g, b, 0.35]);
    for ([min, max], color) in [
        // Legs, body, head, the arm on the goo and the one that waves.
        ([[-0.04, -0.025, -0.18], [0.04, 0.025, 0.0]], sunk),
        ([[-0.045, -0.03, 0.0], [0.045, 0.03, 0.1]], above),
        ([[-0.035, -0.03, 0.12], [0.035, 0.03, 0.19]], above),
        ([[-0.13, -0.02, 0.07], [-0.045, 0.02, 0.1]], above),
        ([[0.05, -0.02, 0.07], [0.08, 0.02, 0.25]], above),
    ] {
        let corners = [min, max].map(|corner| middle + Vec3::from_array(corner));
        vertices.extend(solid_box(corners, color));
    }
    vertices
}

/// Covers faces with a translucent color.
pub fn highlight<'a>(
    faces: impl IntoIterator<Item = &'a Face>,
    color: [f32; 4],
) -> impl Iterator<Item = ColorVertex> {
    faces.into_iter().flat_map(move |face| {
        let corners = corners(*face);
        TRIANGLES.map(|i| ColorVertex {
            position: corners[i],
            color,
        })
    })
}

/// Draws one piece of a line of lights, just over its surface.
pub fn light_strip(light: &Light, color: [f32; 4]) -> [ColorVertex; 6] {
    let [min, max] = [light.min, light.max].map(|c| IVec3::from(c).as_vec3() / BLOCK_SIZE as f32);
    let face = Face {
        cell: lti_level::Cell::new(0, 0, 0),
        side: light.side,
    };
    // The face of a unit cell, squeezed to the size of the piece.
    let corners = corners(face);
    let above = normal(face) * -0.01;
    TRIANGLES.map(|i| ColorVertex {
        position: min + corners[i] * (max - min) + above,
        color,
    })
}

/// Draws the front of a sign, `depth` units away from its surface. `place` is the
/// area it takes there, and `up` is where the upper side of its picture is.
#[must_use]
pub fn sign(place: &Light, up: Side, depth: i32, material: u32) -> [SurfaceVertex; 6] {
    let color = [1.0; 4];
    let away = IVec3::from(place.side.normal()).as_vec3() * -(depth as f32 / BLOCK_SIZE as f32);
    let corners = light_strip(place, color).map(|vertex| vertex.position + away);
    let up = IVec3::from(up.normal()).as_vec3();
    let right = IVec3::from(place.side.normal()).as_vec3().cross(up);
    let middle = (corners[0] + corners[2]) / 2.0;
    // From one side of the picture to the other, along one of its axes.
    let along = |position: Vec3, axis: Vec3| {
        (position - middle).dot(axis) / (corners[2] - corners[0]).dot(axis).abs()
    };
    corners.map(|position| SurfaceVertex {
        position,
        uv: Vec2::new(0.5 + along(position, right), 0.5 - along(position, up)),
        material,
        light: 1.0,
    })
}

/// Space an element takes in the room, by its two corners. It is what the mouse
/// can grab, and what is drawn if the models of the game are not available.
#[must_use]
pub fn element_box(face: Face, element: Element) -> [Vec3; 2] {
    centered_box(face, element).map(|corner| corner + shift(face, element))
}

/// How far an element is from the middle of its face, in blocks.
fn shift(face: Face, element: Element) -> Vec3 {
    IVec3::from_array(element.shift(face)).as_vec3() / BLOCK_SIZE as f32
}

/// Space an element takes if it is in the middle of its face.
fn centered_box(face: Face, element: Element) -> [Vec3; 2] {
    if let ElementKind::BallLauncher | ElementKind::BallCatcher = element.kind {
        // Round, in the middle of any face.
        let depth = normal(face).abs() * 0.17;
        let middle = crate::center(face) - normal(face) * 0.17;
        let half = (Vec3::ONE - normal(face).abs()) * 0.39 + depth;
        return [middle - half, middle + half];
    }
    if element.kind.is_pane() {
        let mut blocks = element.blocks(face);
        let first = blocks.next().unwrap_or(face.cell);
        let [near, far] = [first, blocks.last().unwrap_or(first)].map(corner);
        let (mut min, mut max) = (near.min(far), near.max(far) + Vec3::ONE);
        // Only a thin slice.
        let edge = IVec3::from_array(element.edge(face).normal()).as_vec3();
        let half = if element.kind.is_holed() {
            1.0 / 8.0
        } else {
            1.0 / 64.0
        };
        let rest = edge.abs() * (0.5 - half);
        min += rest;
        max -= rest;
        return [min, max];
    }
    if element.kind == ElementKind::EmancipationGrid {
        // Only its first block.
        let rest = IVec3::from_array(element.edge(face).normal())
            .as_vec3()
            .abs()
            * 0.45;
        let base = corner(face.cell);
        return [base + rest, base + Vec3::ONE - rest];
    }
    if element.kind == ElementKind::ObservationRoom || element.kind.is_light() {
        // The window or the face with the hole, a little in front of the wall.
        let away = normal(face).abs();
        let width = if element.height == 0 { 0.25 } else { 0.47 };
        let half = (Vec3::ONE - away) * Vec3::new(width, width, 0.47) + away * 0.02;
        let middles = element.floors(face).into_iter().map(crate::center);
        return middles.fold(
            [Vec3::INFINITY, Vec3::NEG_INFINITY],
            |[min, max], middle| [min.min(middle - half), max.max(middle + half)],
        );
    }
    if element.kind == ElementKind::Countdown {
        let away = normal(face).abs();
        let half = (Vec3::ONE - away) * Vec3::new(0.34, 0.34, 0.12) + away * 0.03;
        let middle = crate::center(face) - normal(face) * 0.03;
        return [middle - half, middle + half];
    }
    if element.kind == ElementKind::SecurityCamera {
        let middle = crate::center(face) - normal(face) * 0.16;
        let half = Vec3::splat(0.16);
        return [middle - half, middle + half];
    }
    if element.kind == ElementKind::Stairs {
        let [near, far] = [face.cell, face.cell.neighbor(element.facing.side())].map(corner);
        return [near.min(far), near.max(far) + Vec3::ONE];
    }
    if let ElementKind::AngledPanel | ElementKind::Ramp = element.kind {
        // Up, from the edge it turns around. A ramp takes the whole face.
        let (sin, cos) = f32::from(element.slope()).to_radians().sin_cos();
        let (length, height) = if element.kind == ElementKind::Ramp {
            (1.0, sin / cos)
        } else {
            (cos, sin)
        };
        let edge = IVec3::from_array(element.edge(face).normal()).as_vec3();
        let across = normal(face).cross(edge).abs() * 0.5;
        let hinge = crate::center(face) - edge * 0.5;
        let [a, b] = [
            hinge - across,
            hinge + across + edge * length - normal(face) * height,
        ];
        return [a.min(b), a.max(b)];
    }
    if element.kind == ElementKind::Platform {
        // The place where it starts.
        let base = corner(face.cell);
        return [base + Vec3::Z * 0.68, base + Vec3::new(1.0, 1.0, 1.04)];
    }
    if element.kind == ElementKind::Lift {
        // Up, like everything that moves.
        let top = corner(face.cell) + Vec3::Z * f32::from(element.height);
        return [top - Vec3::Z * 0.08, top + Vec3::new(1.0, 1.0, 0.02)];
    }
    if element.kind == ElementKind::Incinerator {
        let ahead = face.cell.neighbor(element.facing.side());
        let last = ahead.neighbor(element.facing.turned_left().side());
        let [near, far] = [face.cell, last].map(corner);
        return [near.min(far), near.max(far) + Vec3::new(1.0, 1.0, 0.85)];
    }
    if element.kind == ElementKind::Goo {
        // Whoever swims there. The goo itself does not get in the way of the mouse.
        let middle = corner(face.cell).with_z(goo_surface(face.cell)) + Vec3::new(0.5, 0.5, 0.0);
        return [
            middle - Vec3::new(0.15, 0.15, 0.1),
            middle + Vec3::new(0.15, 0.15, 0.27),
        ];
    }
    if let ElementKind::Panel | ElementKind::Pillar = element.kind {
        let out = f32::from(element.height);
        let back = if element.kind == ElementKind::Pillar {
            0.0
        } else {
            out - 0.0625
        };
        let [a, b] = [back, out].map(|distance| crate::center(face) - normal(face) * distance);
        let half = (Vec3::ONE - normal(face).abs()) * 0.5;
        return [a.min(b) - half, a.max(b) + half];
    }
    if element.kind == ElementKind::FlipPanel {
        let away = normal(face).abs();
        let half = (Vec3::ONE - away) * 0.46 + away * 0.03;
        let middle = crate::center(face);
        return [middle - half, middle + half];
    }
    if element.kind.is_diagonal() {
        let base = corner(face.cell);
        let height = f32::from(element.height);
        return [base, base + Vec3::new(1.0, 1.0, height)];
    }
    if element.kind.is_portal() {
        let (middle, right, up) = portal_shape(face, element);
        let half = right.abs() + up.abs() + normal(face).abs() * 0.02;
        return [middle - half, middle + half];
    }
    // Width, depth and height in blocks.
    let size = match element.kind {
        ElementKind::Start => Vec3::new(0.25, 0.25, 0.5625),
        ElementKind::Entrance | ElementKind::Exit => Vec3::new(1.0, 0.1, 0.85),
        ElementKind::Door => Vec3::new(1.0, 0.27, 0.85),
        ElementKind::FloorButton => Vec3::new(0.94, 0.94, 0.12),
        ElementKind::PedestalButton => Vec3::new(0.25, 0.25, 0.375),
        ElementKind::Cube => Vec3::splat(0.32),
        ElementKind::Turret => Vec3::new(0.25, 0.25, 0.5),
        ElementKind::RocketTurret => Vec3::new(0.4, 0.4, 0.45),
        ElementKind::CubeDropper => Vec3::new(0.85, 0.85, 0.72),
        ElementKind::BlueGunPedestal | ElementKind::FullGunPedestal => Vec3::new(0.3, 0.3, 0.45),
        ElementKind::EmancipationGrid
        | ElementKind::BallLauncher
        | ElementKind::BallCatcher
        | ElementKind::Stairs
        | ElementKind::BluePortal
        | ElementKind::OrangePortal
        | ElementKind::Platform
        | ElementKind::Lift
        | ElementKind::Panel
        | ElementKind::Pillar
        | ElementKind::Goo
        | ElementKind::Incinerator
        | ElementKind::SecurityCamera
        | ElementKind::Glass
        | ElementKind::Grate
        | ElementKind::AngledPanel
        | ElementKind::Ramp
        | ElementKind::Countdown
        | ElementKind::ObservationRoom
        | ElementKind::WhiteLight
        | ElementKind::OrangeLight
        | ElementKind::HoledConcrete
        | ElementKind::HoledMetal
        | ElementKind::FlipPanel
        | ElementKind::DiagonalConcrete
        | ElementKind::DiagonalMetal => Vec3::ZERO,
    };
    let across = match face.side {
        Side::East | Side::West => true,
        Side::North | Side::South => false,
        Side::Up | Side::Down => matches!(element.facing, Facing::East | Facing::West),
    };
    let half = if across {
        Vec3::new(size.y, size.x, 0.0)
    } else {
        Vec3::new(size.x, size.y, 0.0)
    } / 2.0;
    let floor = corner(face.cell) + Vec3::new(0.5, 0.5, 0.0);
    let base = match face.side {
        Side::Down => floor,
        Side::Up => floor + Vec3::Z * (1.0 - size.z),
        _ => floor + normal(face) * (0.5 - size.y / 2.0),
    };
    [base - half, base + half + Vec3::Z * size.z]
}

/// Middle of a portal without its shift, and how far it goes to the right and up from there.
fn portal_shape(face: Face, element: Element) -> (Vec3, Vec3, Vec3) {
    let away = -normal(face);
    let up = IVec3::from_array(element.top(face).normal()).as_vec3();
    // Upright, it is close to the floor, so that one can walk through it.
    let lower = 8.0 * up.z;
    let middle = crate::center(face) - up * lower / BLOCK_SIZE as f32;
    let [width, height] = [32.0, 54.0].map(|half| half / BLOCK_SIZE as f32);
    (middle, up.cross(away) * width, up * height)
}

/// Draws a portal: a bright edge around a translucent middle. It can be seen from
/// behind too, because ceilings and near walls are not drawn.
#[must_use]
pub fn portal(face: Face, element: Element, [r, g, b]: [f32; 3]) -> Vec<ColorVertex> {
    const PARTS: usize = 32;
    let (middle, right, up) = portal_shape(face, element);
    let middle = middle + shift(face, element) - normal(face) * 0.01;
    let point = |index: usize, size: f32, opacity: f32| {
        let (sin, cos) = (std::f32::consts::TAU * index as f32 / PARTS as f32).sin_cos();
        ColorVertex {
            position: middle + (right * cos + up * sin) * size,
            color: [r, g, b, opacity],
        }
    };
    let mut vertices = Vec::new();
    for index in 0..PARTS {
        let edge = [
            point(index, 0.85, 1.0),
            point(index, 1.0, 1.0),
            point(index + 1, 1.0, 1.0),
            point(index + 1, 0.85, 1.0),
        ];
        vertices.extend(TRIANGLES.map(|corner| edge[corner]));
        vertices.extend([0, index, index + 1].map(|index| point(index, 0.85, 0.4)));
    }
    let behind: Vec<_> = vertices.iter().rev().copied().collect();
    vertices.extend(behind);
    vertices
}

/// Draws a box.
#[must_use]
pub fn solid_box([min, max]: [Vec3; 2], [r, g, b, opacity]: [f32; 4]) -> Vec<ColorVertex> {
    let mut vertices = Vec::new();
    for side in Side::ALL {
        // A unit cube seen from outside is a cell seen from inside, turned
        // over. Reversing the order of the corners turns it back.
        let face = Face {
            cell: lti_level::Cell::new(0, 0, 0),
            side,
        };
        let corners = corners(face).map(|corner| min + corner * (max - min));
        // Seen from outside, the top is the lit side.
        let light = light(side.opposite());
        vertices.extend(TRIANGLES.iter().rev().map(|i| ColorVertex {
            position: corners[*i],
            color: [r * light, g * light, b * light, opacity],
        }));
    }
    vertices
}

/// Draws an arrow on the floor that shows which way an element looks.
#[must_use]
pub fn direction(face: Face, element: Element, color: [f32; 4]) -> [ColorVertex; 3] {
    let [x, y, _] = element.facing.side().normal();
    let forward = Vec3::new(x as f32, y as f32, 0.0);
    let left = Vec3::new(-forward.y, forward.x, 0.0);
    let center = corner(face.cell) + Vec3::new(0.5, 0.5, 0.01) + shift(face, element);
    [
        forward * 0.45,
        forward * 0.2 + left * 0.18,
        forward * 0.2 - left * 0.18,
    ]
    .map(|offset| ColorVertex {
        position: center + offset,
        color,
    })
}

/// Places a mesh of a model in the level.
///
/// `origin` and `angles` (pitch, yaw and roll in degrees) use the units of the
/// engine. `material` is the position in the list given to the renderer.
pub fn model(
    mesh: &[ModelVertex],
    material: u32,
    origin: [i32; 3],
    angles: [i32; 3],
) -> impl Iterator<Item = SurfaceVertex> {
    let [pitch, yaw, roll] = angles.map(|angle| (angle as f32).to_radians());
    let rotation =
        Mat3::from_rotation_z(yaw) * Mat3::from_rotation_y(pitch) * Mat3::from_rotation_x(roll);
    let origin = IVec3::from_array(origin).as_vec3();
    // The engine lists the corners the other way around.
    mesh.as_chunks::<3>().0.iter().flat_map(move |triangle| {
        [2, 1, 0].map(|i| {
            let vertex = triangle[i];
            let normal = rotation * Vec3::from_array(vertex.normal);
            SurfaceVertex {
                position: (origin + rotation * Vec3::from_array(vertex.position))
                    / BLOCK_SIZE as f32,
                uv: Vec2::from_array(vertex.uv),
                material,
                // Close to the light of the faces of the level.
                light: 0.7 + 0.25 * normal.z + 0.1 * normal.x.abs(),
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Direction from which a triangle is visible.
    fn front([a, b, c]: [Vec3; 3]) -> Vec3 {
        (b - a).cross(c - a).normalize()
    }

    #[test]
    fn faces_are_visible_only_from_the_open_side() {
        let level = Level::room("test", [2, 2, 2]);
        let faces: Vec<_> = level.faces().collect();
        let vertices = surfaces(&level, &faces);
        assert_eq!(vertices.len(), faces.len() * 6);
        for (face, square) in faces.iter().zip(vertices.chunks(6)) {
            for triangle in square.chunks(3) {
                let points = [0, 1, 2].map(|i| triangle[i].position);
                assert_eq!(front(points), -normal(*face), "{face:?}");
            }
        }
    }

    #[test]
    fn an_outline_has_no_inner_edges() {
        let level = Level::room("test", [3, 2, 1]);
        let floor: Vec<_> = level.faces().filter(|f| f.side == Side::Down).collect();
        let outline = outline(&floor);
        assert_eq!(outline.len(), 10);
        for [a, b] in outline {
            let middle = (a + b) / 2.0;
            assert!([0.0, 3.0].contains(&middle.x) || [0.0, 2.0].contains(&middle.y));
        }
        let edges = box_edges([Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0)]);
        let total: f32 = edges.iter().map(|[a, b]| a.distance(*b)).sum();
        assert!((total - 24.0).abs() < 1e-4);
    }

    #[test]
    fn boxes_are_visible_from_outside() {
        let bounds = [Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, 2.5, 5.0)];
        let center = (bounds[0] + bounds[1]) / 2.0;
        let vertices = solid_box(bounds, [1.0; 4]);
        assert_eq!(vertices.len(), 36);
        for triangle in vertices.chunks(3) {
            let points = [0, 1, 2].map(|i| triangle[i].position);
            assert!(front(points).dot(points[0] - center) > 0.0);
        }
    }

    #[test]
    fn panels_are_visible_from_the_side_they_face() {
        let corners = [[0, 0, 0], [0, 128, 0], [0, 128, 128], [0, 0, 128]];
        for side in [Side::East, Side::West] {
            let vertices = panel(&corners, side, 0);
            assert_eq!(vertices.len(), 6);
            for triangle in vertices.chunks(3) {
                let facing = front([0, 1, 2].map(|i| triangle[i].position));
                assert_eq!(facing.x.signum(), side.normal()[0] as f32);
            }
        }
    }

    #[test]
    fn the_arrow_points_forward() {
        let face = Face {
            cell: Cell::new(0, 0, 0),
            side: Side::Down,
        };
        let element = Element::new(ElementKind::Start, Facing::North);
        let arrow = direction(face, element, [1.0; 4]).map(|vertex| vertex.position);
        assert_eq!(front(arrow), Vec3::Z);
        assert!(arrow[0].y > arrow[1].y);
    }

    #[test]
    fn models_turn_like_in_the_engine() {
        let vertex = ModelVertex {
            position: [128.0, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [0.0; 2],
        };
        for (angles, expected) in [
            ([0, 90, 0], Vec3::Y),
            // Positive pitch looks down.
            ([90, 0, 0], -Vec3::Z),
        ] {
            let placed: Vec<_> = model(&[vertex; 3], 0, [128, 0, 0], angles).collect();
            assert!((placed[0].position - Vec3::X).distance(expected) < 1e-5);
        }
    }
}
