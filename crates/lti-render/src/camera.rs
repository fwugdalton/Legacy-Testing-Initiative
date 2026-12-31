//! Camera that turns around a point of the level.

use glam::camera::rh::{proj, view};
use glam::{Mat4, Vec2, Vec3};

use crate::pick::Ray;

/// Vertical field of view, in radians. The editor of Portal 2 has about 20 degrees,
/// which keeps the walls almost parallel.
const FIELD_OF_VIEW: f32 = 0.35;

/// Steepest angle above or below the horizon. Exactly vertical would leave the
/// camera without a defined "up".
const MAX_ELEVATION: f32 = 1.54;

/// Closest and farthest distance from the target, in blocks.
const DISTANCE_RANGE: (f32, f32) = (1.0, 1200.0);

/// How much the view turns for each pixel the mouse moves sideways and up or down, in
/// radians. Measured in a video of the editor of Portal 2.
const ORBIT_SPEED: Vec2 = Vec2::new(0.0029, 0.0018);

/// Orbital camera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// Point the camera looks at and turns around.
    pub target: Vec3,
    /// Horizontal angle of the camera around the target, in radians.
    pub azimuth: f32,
    /// Angle of the camera above the horizon, in radians.
    pub elevation: f32,
    /// Distance from the target, in blocks.
    pub distance: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            azimuth: -2.2,
            elevation: 0.65,
            distance: 24.0,
        }
    }
}

impl Camera {
    /// Unit vector from the target to the camera.
    fn outward(&self) -> Vec3 {
        let (sin_a, cos_a) = self.azimuth.sin_cos();
        let (sin_e, cos_e) = self.elevation.sin_cos();
        Vec3::new(cos_e * cos_a, cos_e * sin_a, sin_e)
    }

    /// Position of the camera.
    #[must_use]
    pub fn eye(&self) -> Vec3 {
        self.target + self.outward() * self.distance
    }

    /// Turns around the target, following a mouse movement in pixels.
    pub fn orbit(&mut self, pixels: Vec2) {
        self.azimuth -= pixels.x * ORBIT_SPEED.x;
        self.elevation =
            (self.elevation + pixels.y * ORBIT_SPEED.y).clamp(-MAX_ELEVATION, MAX_ELEVATION);
    }

    /// Slides sideways, so that the target follows a mouse movement in pixels.
    pub fn pan(&mut self, pixels: Vec2, viewport_height: f32) {
        // Size of one pixel at the distance of the target.
        let scale = 2.0 * self.distance * (FIELD_OF_VIEW / 2.0).tan() / viewport_height.max(1.0);
        let right = Vec3::Z.cross(self.outward()).normalize_or_zero();
        let up = self.outward().cross(right);
        self.target += (up * pixels.y - right * pixels.x) * scale;
    }

    /// Goes part of the way to another point of view. A `share` of 1 is all of it.
    pub fn approach(&mut self, goal: &Self, share: f32) {
        self.target = self.target.lerp(goal.target, share);
        self.azimuth += (goal.azimuth - self.azimuth) * share;
        self.elevation += (goal.elevation - self.elevation) * share;
        self.distance += (goal.distance - self.distance) * share;
    }

    /// Tells whether nobody would see the difference to another point of view.
    #[must_use]
    pub fn is_close_to(&self, other: &Self) -> bool {
        let angles =
            (self.azimuth - other.azimuth).abs() + (self.elevation - other.elevation).abs();
        let moved = self.target.distance(other.target) + (self.distance - other.distance).abs();
        angles < 1e-4 && moved < 1e-4 * self.distance
    }

    /// Multiplies the distance. Values below 1 bring the camera closer.
    pub fn zoom(&mut self, factor: f32) {
        self.distance = (self.distance * factor).clamp(DISTANCE_RANGE.0, DISTANCE_RANGE.1);
    }

    /// Moves back until a box fits in the view, keeping the angles.
    pub fn frame(&mut self, min: Vec3, max: Vec3) {
        self.target = (min + max) / 2.0;
        let radius = (max - min).length() / 2.0;
        self.distance = radius / (FIELD_OF_VIEW / 2.0).sin();
        self.zoom(1.0);
    }

    /// Matrix that takes a point of the level to the screen.
    #[must_use]
    pub fn matrix(&self, aspect: f32) -> Mat4 {
        // Depth goes from 1 (near) to 0 (infinity), which keeps precision far
        // away and needs no far limit.
        let near = (self.distance * 0.01).max(0.01);
        let projection =
            proj::directx::perspective_infinite_reverse(FIELD_OF_VIEW, aspect.max(0.01), near);
        projection * view::look_at_mat4(self.eye(), self.target, Vec3::Z)
    }

    /// Ray that leaves the camera through a point of the view.
    ///
    /// `point` goes from (0, 0) at the top left to `size` at the bottom right.
    #[must_use]
    pub fn ray(&self, point: Vec2, size: Vec2) -> Ray {
        let ndc = Vec2::new(
            point.x / size.x.max(1.0) * 2.0 - 1.0,
            1.0 - point.y / size.y.max(1.0) * 2.0,
        );
        let half_height = (FIELD_OF_VIEW / 2.0).tan();
        let right = Vec3::Z.cross(self.outward()).normalize_or_zero();
        let up = self.outward().cross(right);
        let aspect = size.x / size.y.max(1.0);
        let direction =
            right * (ndc.x * half_height * aspect) + up * (ndc.y * half_height) - self.outward();
        Ray {
            origin: self.eye(),
            direction: direction.normalize(),
        }
    }

    /// Where a point of the level appears in a view of the given size, or
    /// `None` if it is behind the camera.
    #[must_use]
    pub fn project(&self, point: Vec3, size: Vec2) -> Option<Vec2> {
        let clip = self.matrix(size.x / size.y.max(1.0)) * point.extend(1.0);
        (clip.w > 0.0).then(|| Vec2::new(clip.x / clip.w + 1.0, 1.0 - clip.y / clip.w) * size / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Vec2 = Vec2::new(800.0, 600.0);

    #[test]
    fn ray_and_projection_agree() {
        let mut camera = Camera::default();
        camera.frame(Vec3::ZERO, Vec3::new(4.0, 4.0, 2.0));
        for corner in [
            Vec3::ZERO,
            Vec3::new(4.0, 0.0, 2.0),
            Vec3::new(1.0, 3.0, 0.5),
        ] {
            let point = camera.project(corner, SIZE).unwrap();
            assert!(point.cmpge(Vec2::ZERO).all() && point.cmple(SIZE).all());
            let ray = camera.ray(point, SIZE);
            let along = (corner - ray.origin).dot(ray.direction);
            let miss = (ray.origin + ray.direction * along - corner).length();
            assert!(miss < 0.001, "{corner} missed by {miss}");
        }
    }

    #[test]
    fn panning_keeps_the_target_under_the_mouse() {
        let mut camera = Camera::default();
        let grabbed = camera.target;
        camera.pan(Vec2::new(30.0, -20.0), SIZE.y);
        let moved = camera.project(grabbed, SIZE).unwrap() - SIZE / 2.0;
        assert!((moved - Vec2::new(30.0, -20.0)).length() < 1.0, "{moved}");
    }

    #[test]
    fn extreme_movements_stay_valid() {
        let mut camera = Camera::default();
        camera.orbit(Vec2::new(1e5, 1e5));
        camera.zoom(0.0);
        assert!(camera.matrix(1.0).is_finite());
        camera.zoom(1e9);
        assert!(camera.matrix(0.0).is_finite());
        assert!(camera.ray(Vec2::ZERO, Vec2::ZERO).direction.is_finite());
    }
}
