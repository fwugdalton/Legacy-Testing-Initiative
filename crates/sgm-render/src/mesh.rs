//! Converts levels into triangles.

use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use sgm_level::{Face, Facing, Level, PlayerStart, Side, Surface};

use crate::pick::{corner, normal};

/// Size of the player in blocks: 32 x 32 x 72 units.
const PLAYER_SIZE: Vec3 = Vec3::new(0.25, 0.25, 0.5625);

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
    /// Brightness, from 0 to 1.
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
const fn material_index(surface: Surface, side: Side) -> u32 {
    match (surface, side) {
        (Surface::Portal, Side::Down) => 0,
        (Surface::Portal, Side::Up) => 1,
        (Surface::Portal, _) => 2,
        (Surface::NoPortal, Side::Down) => 3,
        (Surface::NoPortal, _) => 4,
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

/// Order of the corners in the two triangles of a square.
const TRIANGLES: [usize; 6] = [0, 1, 2, 0, 2, 3];

/// Builds the visible faces of a level.
#[must_use]
pub fn surfaces(level: &Level, faces: &[Face]) -> Vec<SurfaceVertex> {
    let mut vertices = Vec::with_capacity(faces.len() * TRIANGLES.len());
    for face in faces {
        let corners = corners(*face);
        let material = material_index(level.surface(*face), face.side);
        vertices.extend(TRIANGLES.map(|i| {
            let p = corners[i];
            SurfaceVertex {
                position: p,
                // The same directions the map generator writes in the VMF.
                uv: match face.side {
                    Side::Up | Side::Down => Vec2::new(p.x, -p.y),
                    Side::East | Side::West => Vec2::new(p.y, -p.z),
                    Side::North | Side::South => Vec2::new(p.x, -p.z),
                },
                material,
                light: light(face.side),
            }
        }));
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

/// Draws the player as a box with an arrow on the floor.
#[must_use]
pub fn player(start: PlayerStart) -> Vec<ColorVertex> {
    /// Orange, like the jumpsuit of the test subject.
    const COLOR: [f32; 3] = [0.95, 0.42, 0.08];
    let paint = |light: f32| {
        let [r, g, b] = COLOR.map(|channel| channel * light);
        [r, g, b, 1.0]
    };
    let feet = corner(start.cell) + Vec3::new(0.5, 0.5, 0.01);
    let mut vertices = Vec::new();
    for side in Side::ALL {
        // A unit cube seen from outside is a cell seen from inside, turned
        // over. Reversing the order of the corners turns it back.
        let face = Face {
            cell: sgm_level::Cell::new(0, 0, 0),
            side,
        };
        let corners =
            corners(face).map(|corner| feet + (corner - Vec3::new(0.5, 0.5, 0.0)) * PLAYER_SIZE);
        // Seen from outside, the top is the lit side.
        let color = paint(light(side.opposite()));
        vertices.extend(TRIANGLES.iter().rev().map(|i| ColorVertex {
            position: corners[*i],
            color,
        }));
    }
    let (forward, left) = match start.facing {
        Facing::East => (Vec3::X, Vec3::Y),
        Facing::North => (Vec3::Y, -Vec3::X),
        Facing::West => (-Vec3::X, -Vec3::Y),
        Facing::South => (-Vec3::Y, Vec3::X),
    };
    vertices.extend(
        [
            forward * 0.45,
            forward * 0.2 + left * 0.18,
            forward * 0.2 - left * 0.18,
        ]
        .map(|offset| ColorVertex {
            position: feet + offset,
            color: paint(1.0),
        }),
    );
    vertices
}

#[cfg(test)]
mod tests {
    use super::*;
    use sgm_level::Cell;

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
    fn player_is_visible_from_outside() {
        let start = PlayerStart {
            cell: Cell::new(0, 0, 0),
            facing: Facing::North,
        };
        let vertices = player(start);
        let center = Vec3::new(0.5, 0.5, PLAYER_SIZE.z / 2.0);
        for triangle in vertices[..36].chunks(3) {
            let points = [0, 1, 2].map(|i| triangle[i].position);
            assert!(front(points).dot(points[0] - center) > 0.0);
        }
        // The arrow is visible from above and points north.
        let arrow = [36, 37, 38].map(|i| vertices[i].position);
        assert_eq!(front(arrow), Vec3::Z);
        assert!(arrow[0].y > arrow[1].y);
    }
}
