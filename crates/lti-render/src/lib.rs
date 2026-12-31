//! Draws a level and answers which face is under the mouse.
//!
//! One unit of the 3D space is one block, with Z pointing up as in the engine.
//! Only [`Renderer`] talks to the graphics card. The camera, the picking and
//! the meshes are plain calculations that can be tested without one.

mod camera;
mod mesh;
mod pick;
mod renderer;

pub use camera::Camera;
pub use mesh::{
    ColorVertex, SurfaceVertex, box_edges, direction, element_box, goo, highlight, light_strip,
    model, outline, panel, portal, sign, solid_box, surfaces, swimmer,
};
pub use pick::{Ray, center, normal, pick, pick_hidden};
pub use renderer::{MATERIAL_COUNT, Renderer};

/// Re-exported so that every crate uses the same version of the math types.
pub use glam;
