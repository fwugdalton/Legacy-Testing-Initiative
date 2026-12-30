//! The 3D view: shows the level and turns mouse movements into edits.

use std::collections::BTreeSet;

use eframe::egui::{self, PointerButton, Pos2, Sense, Stroke};
use eframe::egui_wgpu;
use sgm_assets::Image;
use sgm_level::{Cell, Document, Face, Level, MAX_COORDINATE};
use sgm_render::glam::{Vec2, Vec3};
use sgm_render::{Camera, MATERIAL_COUNT, Ray, Renderer};

/// Color of the face under the mouse: blue, as the first portal.
const HOVER_COLOR: [f32; 4] = [0.1, 0.45, 1.0, 0.25];

/// Color of the selected faces: orange, as the second portal.
const SELECTION_COLOR: [f32; 4] = [1.0, 0.35, 0.02, 0.4];

/// Color of the arrow that moves the selection.
const ARROW_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 170, 60);

/// Length of the arrow, in blocks.
const ARROW_LENGTH: f32 = 0.8;

/// How close to the arrow the mouse must be to grab it, in points.
const ARROW_REACH: f32 = 9.0;

/// If a block looks shorter than this along the movement, in points, dragging
/// follows the vertical movement of the mouse instead of the arrow.
const MIN_AXIS_LENGTH: f32 = 14.0;

/// Mouse movement worth one block in that case, in points.
const POINTS_PER_BLOCK: f32 = 45.0;

/// How fast the wheel changes the distance.
const ZOOM_SPEED: f32 = 0.0025;

/// What is being dragged with the main mouse button.
enum Gesture {
    /// Selecting a rectangle that starts at `anchor`.
    Select {
        anchor: Face,
        /// Faces that were already selected and must be kept.
        kept: BTreeSet<Face>,
    },
    /// Pushing or pulling the selection.
    Move(Movement),
    /// Turning the camera, when the drag starts outside the level.
    Orbit,
}

/// A selection being pushed or pulled. The document only changes at the end.
struct Movement {
    /// Point and direction of the arrow.
    origin: Vec3,
    axis: Vec3,
    /// Where the drag started, on the screen and along the axis.
    press: Pos2,
    start: Option<f32>,
    /// Selection before the drag.
    faces: BTreeSet<Face>,
    /// Blocks moved so far, as asked by the mouse.
    steps: i32,
    /// The level and the selection as they would be if the drag ended now.
    preview: Option<(Level, BTreeSet<Face>)>,
}

/// The part of the view that needs a graphics card.
struct Screen {
    state: egui_wgpu::RenderState,
    renderer: Renderer,
    /// Image of the scene, once it has a size.
    texture: Option<egui::TextureId>,
}

/// The 3D view.
pub struct Viewport {
    /// Point of view.
    pub camera: Camera,
    selection: BTreeSet<Face>,
    hovered: Option<Face>,
    gesture: Option<Gesture>,
    /// Visible faces of the level on screen.
    faces: Vec<Face>,
    /// Where the view was in the window the last time it was shown.
    #[cfg(test)]
    rect: egui::Rect,
    /// `None` in tests that run without a graphics card.
    screen: Option<Screen>,
}

impl Viewport {
    /// Prepares the view.
    pub fn new(state: Option<egui_wgpu::RenderState>) -> Self {
        Self {
            camera: Camera::default(),
            selection: BTreeSet::new(),
            hovered: None,
            gesture: None,
            faces: Vec::new(),
            #[cfg(test)]
            rect: egui::Rect::NOTHING,
            screen: state.map(|state| Screen {
                renderer: Renderer::new(&state.device, &state.queue),
                state,
                texture: None,
            }),
        }
    }

    /// Uses the textures of the game.
    pub fn set_materials(&mut self, materials: &[Image; MATERIAL_COUNT]) {
        if let Some(screen) = &mut self.screen {
            screen.renderer.set_materials(materials);
        }
    }

    /// Selected faces.
    pub const fn selection(&self) -> &BTreeSet<Face> {
        &self.selection
    }

    /// Replaces the selection.
    pub fn select(&mut self, faces: BTreeSet<Face>) {
        self.selection = faces;
    }

    /// Must be called whenever the level changes.
    pub fn refresh(&mut self, level: &Level) {
        self.selection.retain(|face| level.has_face(*face));
        self.hovered = self.hovered.filter(|face| level.has_face(*face));
        self.upload(level);
    }

    /// Rebuilds the faces on screen.
    fn upload(&mut self, level: &Level) {
        self.faces = level.faces().collect();
        if let Some(screen) = &mut self.screen {
            let vertices = sgm_render::surfaces(level, &self.faces);
            screen.renderer.set_surfaces(&vertices);
        }
    }

    /// Moves the camera back until the whole level is visible.
    pub fn frame(&mut self, level: &Level) {
        let corner = |cell: Cell| Vec3::new(cell.x as f32, cell.y as f32, cell.z as f32);
        let limits = level.open_cells().map(corner).fold(None, |limits, point| {
            let (min, max) = limits.unwrap_or((point, point));
            Some((min.min(point), max.max(point)))
        });
        if let Some((min, max)) = limits {
            self.camera.frame(min, max + Vec3::ONE);
        }
    }

    /// Points the camera at a cell.
    pub fn look_at(&mut self, cell: Cell) {
        self.camera.target =
            Vec3::new(cell.x as f32, cell.y as f32, cell.z as f32) + Vec3::splat(0.5);
    }

    /// Cancels the drag in progress, or clears the selection if there is none.
    pub fn escape(&mut self, level: &Level) {
        match self.gesture.take() {
            Some(Gesture::Move(movement)) => {
                self.selection = movement.faces;
                self.upload(level);
            }
            Some(_) => {}
            None => self.selection.clear(),
        }
    }

    /// Shows the view. Returns whether the document was changed.
    pub fn show(&mut self, ui: &mut egui::Ui, document: &mut Document) -> bool {
        let response = ui.allocate_rect(ui.available_rect_before_wrap(), Sense::click_and_drag());
        let rect = response.rect;
        #[cfg(test)]
        {
            self.rect = rect;
        }
        let ctx = ui.ctx().clone();
        self.move_camera(&ctx, &response);
        let changed = self.edit(&ctx, &response, document);
        if changed {
            self.refresh(document.level());
        }

        self.hovered = match (response.hover_pos(), &self.gesture) {
            (Some(pos), None) => self.pick(rect, pos),
            _ => None,
        };
        self.paint(ui, rect, document);
        changed
    }

    /// Turns, slides and zooms.
    fn move_camera(&mut self, ctx: &egui::Context, response: &egui::Response) {
        let delta = to_vec2(response.drag_delta());
        let shift = ctx.input(|input| input.modifiers.shift);
        let secondary = response.dragged_by(PointerButton::Secondary);
        if response.dragged_by(PointerButton::Middle) || (secondary && shift) {
            self.camera.pan(delta, response.rect.height());
        } else if secondary
            || (response.dragged_by(PointerButton::Primary)
                && matches!(self.gesture, Some(Gesture::Orbit)))
        {
            self.camera.orbit(delta);
        }
        if response.hovered() {
            let (scroll, pinch) =
                ctx.input(|input| (input.smooth_scroll_delta().y, input.zoom_delta()));
            if scroll != 0.0 || pinch != 1.0 {
                self.camera.zoom((-scroll * ZOOM_SPEED).exp() / pinch);
            }
        }
    }

    /// Handles the main mouse button. Returns whether the document changed.
    fn edit(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        document: &mut Document,
    ) -> bool {
        let rect = response.rect;
        let (press, extend) = ctx.input(|input| {
            let modifiers = input.modifiers;
            (
                input.pointer.press_origin(),
                modifiers.command || modifiers.shift,
            )
        });
        if response.drag_started_by(PointerButton::Primary)
            && let Some(press) = press
        {
            self.gesture = Some(self.begin(rect, press, extend));
        }
        if let Some(pos) = response.interact_pointer_pos()
            && response.dragged_by(PointerButton::Primary)
        {
            self.drag(rect, pos, document.level());
        }
        if response.drag_stopped_by(PointerButton::Primary)
            && let Some(Gesture::Move(movement)) = self.gesture.take()
            && let Some((level, faces)) = movement.preview
        {
            self.selection = faces;
            return document.edit(|current| *current = level);
        }
        // Also covers a release that happened while another window had focus.
        if !ctx.input(|input| input.pointer.primary_down()) {
            self.gesture = None;
        }

        if let Some(pos) = response.interact_pointer_pos()
            && response.clicked()
        {
            let face = self.pick(rect, pos);
            match face {
                Some(face) if response.double_clicked() => {
                    self.selection = document.level().wall(face);
                }
                Some(face) if extend => {
                    if !self.selection.remove(&face) {
                        self.selection.insert(face);
                    }
                }
                _ => self.selection = face.into_iter().collect(),
            }
        }
        false
    }

    /// Decides what a drag that starts at `press` does.
    fn begin(&self, rect: egui::Rect, press: Pos2, extend: bool) -> Gesture {
        let on_arrow = self
            .arrow(rect)
            .filter(|(_, _, [from, to])| distance_to_segment(press, *from, *to) < ARROW_REACH);
        let face = self.pick(rect, press);
        let grabbed = face.filter(|face| !extend && self.selection.contains(face));
        let axis = match (on_arrow, grabbed) {
            (Some((origin, axis, _)), _) => Some((origin, axis)),
            (None, Some(face)) => Some((sgm_render::center(face), sgm_render::normal(face))),
            (None, None) => None,
        };
        if let Some((origin, axis)) = axis {
            // An axis that points at the camera cannot be followed.
            let visible = self
                .project(rect, origin)
                .zip(self.project(rect, origin + axis))
                .is_some_and(|(a, b)| a.distance(b) > MIN_AXIS_LENGTH);
            let start = visible
                .then(|| self.ray(rect, press).position_on_axis(origin, axis))
                .flatten();
            return Gesture::Move(Movement {
                origin,
                axis,
                press,
                start,
                faces: self.selection.clone(),
                steps: 0,
                preview: None,
            });
        }
        match face {
            Some(anchor) => Gesture::Select {
                anchor,
                kept: if extend {
                    self.selection.clone()
                } else {
                    BTreeSet::new()
                },
            },
            None => Gesture::Orbit,
        }
    }

    /// Follows the mouse during a drag.
    fn drag(&mut self, rect: egui::Rect, pos: Pos2, level: &Level) {
        let ray = self.ray(rect, pos);
        match &mut self.gesture {
            Some(Gesture::Select { anchor, kept }) => {
                if let Some(cell) = ray.cell_on_plane(*anchor) {
                    self.selection = level.rectangle(*anchor, cell);
                    self.selection.extend(kept.iter().copied());
                }
            }
            Some(Gesture::Move(movement)) => {
                if movement.follow(&ray, pos, level)
                    && let Some((level, faces)) = &movement.preview
                {
                    self.selection.clone_from(faces);
                    let level = level.clone();
                    self.upload(&level);
                }
            }
            Some(Gesture::Orbit) | None => {}
        }
    }

    /// Ray that goes through a point of the window.
    fn ray(&self, rect: egui::Rect, pos: Pos2) -> Ray {
        self.camera
            .ray(to_vec2(pos - rect.min), to_vec2(rect.size()))
    }

    /// Face under a point of the window.
    fn pick(&self, rect: egui::Rect, pos: Pos2) -> Option<Face> {
        sgm_render::pick(&self.faces, &self.ray(rect, pos))
    }

    /// Place in the window of a point of the level, for tests that use the mouse.
    #[cfg(test)]
    pub fn locate(&self, point: Vec3) -> Option<Pos2> {
        self.project(self.rect, point)
    }

    /// Place of a point of the level in the window.
    fn project(&self, rect: egui::Rect, point: Vec3) -> Option<Pos2> {
        self.camera
            .project(point, to_vec2(rect.size()))
            .map(|p| rect.min + egui::vec2(p.x, p.y))
    }

    /// The arrow that moves the selection: where it starts, which way the faces
    /// point, and its two ends in the window.
    ///
    /// There is no arrow if the selected faces point to different directions.
    fn arrow(&self, rect: egui::Rect) -> Option<(Vec3, Vec3, [Pos2; 2])> {
        let first = self.selection.first()?;
        if self.selection.iter().any(|face| face.side != first.side) {
            return None;
        }
        let sum: Vec3 = self.selection.iter().copied().map(sgm_render::center).sum();
        let origin = sum / self.selection.len() as f32;
        let axis = sgm_render::normal(*first);
        let from = self.project(rect, origin)?;
        // Drawn towards the open side, where it is visible.
        let to = self.project(rect, origin - axis * ARROW_LENGTH)?;
        Some((origin, axis, [from, to]))
    }

    /// Draws the scene and the arrow.
    fn paint(&mut self, ui: &egui::Ui, rect: egui::Rect, document: &Document) {
        let painter = ui.painter_at(rect);
        let level = match &self.gesture {
            Some(Gesture::Move(Movement {
                preview: Some((level, _)),
                ..
            })) => level,
            _ => document.level(),
        };
        if let Some(screen) = &mut self.screen {
            let mut overlay = level.player_start.map_or_else(Vec::new, sgm_render::player);
            overlay.extend(sgm_render::highlight(&self.selection, SELECTION_COLOR));
            overlay.extend(sgm_render::highlight(&self.hovered, HOVER_COLOR));
            screen.draw(&painter, rect, &self.camera, &overlay);
        }
        if let Some((_, _, [from, to])) = self.arrow(rect) {
            let grabbed = matches!(self.gesture, Some(Gesture::Move(_)));
            let hovered = ui
                .input(|input| input.pointer.hover_pos())
                .is_some_and(|pos| distance_to_segment(pos, from, to) < ARROW_REACH);
            if grabbed || hovered {
                ui.set_cursor_icon(egui::CursorIcon::Grab);
            }
            let width = if grabbed || hovered { 5.0 } else { 3.0 };
            painter.circle_filled(from, width + 1.0, ARROW_COLOR);
            painter.arrow(from, to - from, Stroke::new(width, ARROW_COLOR));
        }
    }
}

impl Movement {
    /// Updates the preview. Returns whether it changed.
    fn follow(&mut self, ray: &Ray, pos: Pos2, level: &Level) -> bool {
        let blocks = match self.start {
            Some(start) => match ray.position_on_axis(self.origin, self.axis) {
                Some(now) => now - start,
                // Keeps the last position while the mouse is at a useless angle.
                None => return false,
            },
            // Moving the mouse down pulls the face towards the viewer.
            None => (self.press.y - pos.y) / POINTS_PER_BLOCK,
        };
        let limit = 2 * MAX_COORDINATE;
        let steps = (blocks.round() as i32).clamp(-limit, limit);
        if steps == self.steps {
            return false;
        }
        self.steps = steps;
        // Always starting from the original level makes the drag reversible.
        let mut level = level.clone();
        let (faces, _) = level.move_faces(&self.faces, steps);
        self.preview = Some((level, faces));
        true
    }
}

impl Screen {
    /// Draws the scene and shows it in the window.
    fn draw(
        &mut self,
        painter: &egui::Painter,
        rect: egui::Rect,
        camera: &Camera,
        overlay: &[sgm_render::ColorVertex],
    ) {
        let scale = painter.ctx().pixels_per_point();
        // The conversion saturates, and the renderer limits the size.
        let size = (rect.size() * scale).round();
        if let Some(view) = self.renderer.resize([size.x as u32, size.y as u32]) {
            let filter = eframe::wgpu::FilterMode::Linear;
            let device = &self.state.device;
            let mut renderer = self.state.renderer.write();
            match self.texture {
                Some(id) => {
                    renderer.update_egui_texture_from_wgpu_texture(device, &view, filter, id);
                }
                None => {
                    self.texture = Some(renderer.register_native_texture(device, &view, filter));
                }
            }
        }
        self.renderer.draw(camera, overlay);
        if let Some(id) = self.texture {
            let whole = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            painter.image(id, rect, whole, egui::Color32::WHITE);
        }
    }
}

/// Converts between the vector types of the two libraries.
const fn to_vec2(vector: egui::Vec2) -> Vec2 {
    Vec2::new(vector.x, vector.y)
}

/// Distance from a point to a line segment.
fn distance_to_segment(point: Pos2, from: Pos2, to: Pos2) -> f32 {
    let along = to - from;
    let position = (point - from).dot(along) / along.length_sq().max(1e-6);
    point.distance(from + along * position.clamp(0.0, 1.0))
}
