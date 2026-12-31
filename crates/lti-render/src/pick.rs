//! Finds what the mouse points at.

use glam::{IVec3, Vec3};
use lti_level::{Cell, Face};

/// Line that starts at a point and goes on forever.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    /// Starting point.
    pub origin: Vec3,
    /// Direction, with length 1.
    pub direction: Vec3,
}

/// Unit vector that points from the open side of a face to the solid side.
pub fn normal(face: Face) -> Vec3 {
    IVec3::from_array(face.side.normal()).as_vec3()
}

/// Corner of a cell with the lowest coordinates.
pub const fn corner(cell: Cell) -> Vec3 {
    Vec3::new(cell.x as f32, cell.y as f32, cell.z as f32)
}

/// Center of the square of a face.
pub fn center(face: Face) -> Vec3 {
    corner(face.cell) + Vec3::splat(0.5) + normal(face) * 0.5
}

impl Ray {
    /// Distance to the plane of a face, or `None` if the ray never meets it or
    /// comes from the solid side.
    fn distance_to(&self, face: Face) -> Option<f32> {
        let normal = normal(face);
        let approach = self.direction.dot(normal);
        // Faces seen from behind are invisible, so they cannot be picked.
        if approach <= 1e-6 {
            return None;
        }
        let distance = (center(face) - self.origin).dot(normal) / approach;
        (distance > 0.0).then_some(distance)
    }

    /// Point of the plane of `face` that the ray passes through.
    #[must_use]
    pub fn point_on_plane(&self, face: Face) -> Option<Vec3> {
        Some(self.origin + self.direction * self.distance_to(face)?)
    }

    /// Cell of the plane of `face` that the ray passes through.
    ///
    /// It may be a cell without a face, which allows dragging a selection over
    /// a hole or past the border of a wall.
    #[must_use]
    pub fn cell_on_plane(&self, face: Face) -> Option<Cell> {
        let point = self.point_on_plane(face)?;
        // Half a block back, to the middle of the open cell.
        let inside = (point - normal(face) * 0.5).floor().as_ivec3();
        Some(Cell::new(inside.x, inside.y, inside.z))
    }

    /// Distance to a box given by its two corners, or `None` if the ray misses.
    #[must_use]
    pub fn distance_to_box(&self, [min, max]: [Vec3; 2]) -> Option<f32> {
        // Division by zero gives infinity, which is what the comparison needs.
        let a = (min - self.origin) / self.direction;
        let b = (max - self.origin) / self.direction;
        let enter = a.min(b).max_element();
        let leave = a.max(b).min_element();
        (enter <= leave && enter > 0.0).then_some(enter)
    }

    /// Position along an axis that is closest to the ray, in blocks from
    /// `origin`. `None` if the axis points at the camera, where any small
    /// movement of the mouse would mean a huge distance.
    #[must_use]
    pub fn position_on_axis(&self, origin: Vec3, axis: Vec3) -> Option<f32> {
        let cosine = self.direction.dot(axis);
        let spread = 1.0 - cosine * cosine;
        if spread < 0.002 {
            return None;
        }
        let offset = origin - self.origin;
        Some((cosine * offset.dot(self.direction) - offset.dot(axis)) / spread)
    }
}

/// Returns the closest face hit by the ray among the ones seen from behind, which the
/// view hides.
#[must_use]
pub fn pick_hidden(faces: &[Face], ray: &Ray) -> Option<Face> {
    // Seen from the other end of the ray, they are the visible ones, and the closest one
    // is the farthest.
    let far = 1e4;
    let back = Ray {
        origin: ray.origin + ray.direction * far,
        direction: -ray.direction,
    };
    let hits = faces.iter().filter_map(|face| {
        let distance = back.distance_to(*face).filter(|distance| *distance < far)?;
        (back.cell_on_plane(*face)? == face.cell).then_some((distance, *face))
    });
    hits.max_by(|(a, _), (b, _)| a.total_cmp(b))
        .map(|(_, face)| face)
}

/// Returns the closest visible face hit by the ray, and how far it is.
#[must_use]
pub fn pick(faces: &[Face], ray: &Ray) -> Option<(f32, Face)> {
    faces
        .iter()
        .filter_map(|face| {
            let distance = ray.distance_to(*face)?;
            (ray.cell_on_plane(*face)? == face.cell).then_some((distance, *face))
        })
        .min_by(|(a, _), (b, _)| a.total_cmp(b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lti_level::{Level, Side};

    #[test]
    fn walls_seen_from_behind_are_ignored() {
        let faces: Vec<_> = Level::room("test", [4, 4, 2]).faces().collect();
        // From outside, west of the room, looking east at the second row.
        let ray = Ray {
            origin: Vec3::new(-5.0, 1.5, 0.5),
            direction: Vec3::X,
        };
        let expected = Face {
            cell: Cell::new(3, 1, 0),
            side: Side::East,
        };
        assert_eq!(pick(&faces, &ray), Some((9.0, expected)));
        let corners = [Vec3::new(1.0, 1.0, 0.0), Vec3::new(2.0, 2.0, 1.0)];
        assert_eq!(ray.distance_to_box(corners), Some(6.0));
        let away = Ray {
            direction: -Vec3::X,
            ..ray
        };
        assert_eq!(pick(&faces, &away), None);
        assert_eq!(away.distance_to_box(corners), None);
    }

    #[test]
    fn position_on_axis_follows_the_ray() {
        let axis_origin = Vec3::new(1.0, 2.0, 3.0);
        for height in [-2.0, 0.0, 4.5] {
            let ray = Ray {
                origin: Vec3::new(10.0, 2.0, 3.0 + height),
                direction: -Vec3::X,
            };
            let found = ray.position_on_axis(axis_origin, Vec3::Z).unwrap();
            assert!((found - height).abs() < 1e-4);
            assert_eq!(ray.position_on_axis(axis_origin, Vec3::X), None);
        }
    }
}
