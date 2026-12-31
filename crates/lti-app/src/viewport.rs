//! The 3D view: shows the level and turns mouse movements into edits.

use std::collections::{BTreeMap, BTreeSet};

use eframe::egui::{self, PointerButton, Pos2, Sense, Stroke};
use eframe::egui_wgpu;
use lti_level::{
    Cell, Connection, Document, Element, ElementKind, Face, Facing, Level, Line, MAX_COORDINATE,
    Side,
};
use lti_render::glam::{IVec3, Vec2, Vec3};
use lti_render::{Camera, ColorVertex, Ray, Renderer};

use crate::library::Library;

/// Color of the face under the mouse: blue, as the first portal.
const HOVER_COLOR: [f32; 4] = [0.1, 0.45, 1.0, 0.25];

/// Color of the selected faces: orange, as the second portal.
const SELECTION_COLOR: [f32; 4] = [1.0, 0.35, 0.02, 0.4];

/// Color of the place where a dragged element would go, or of the face under the
/// mouse if it does not fit there.
const FIT_COLORS: [[f32; 4]; 2] = [[0.1, 1.0, 0.25, 0.45], [1.0, 0.05, 0.05, 0.45]];

/// Color of the player: orange, like the jumpsuit of the test subject.
const PLAYER_COLOR: [f32; 4] = [0.95, 0.42, 0.08, 1.0];

/// Colors of the blue and the orange portals.
const PORTAL_COLORS: [[f32; 3]; 2] = [[0.2, 0.55, 1.0], [1.0, 0.5, 0.05]];

/// Color of the toxic goo.
const GOO_COLOR: [f32; 4] = [0.12, 0.11, 0.02, 1.0];

/// Color of the elements while the models of the game are not available.
const ELEMENT_COLOR: [f32; 4] = [0.35, 0.4, 0.45, 1.0];

/// Color of an emancipation grid.
const GRID_COLOR: [f32; 4] = [0.45, 0.8, 1.0, 0.3];

/// Glass of a platform, without the part that is inside the frame. `top` is the
/// highest corner of the platform.
fn inside_frame(top: Vec3) -> [Vec3; 2] {
    let edge = Vec3::new(0.06, 0.06, 0.0);
    [top - Vec3::new(1.0, 1.0, 0.03) + edge, top - edge]
}

/// Colors of the frames around glass and grates, and of what is in them.
const FRAME_COLOR: [f32; 4] = [0.6, 0.62, 0.64, 1.0];
const GLASS_COLOR: [f32; 4] = [0.55, 0.75, 0.8, 0.3];

/// Color of the lamps in holes: white and orange.
const LAMP_COLORS: [[f32; 4]; 2] = [[1.0, 0.98, 0.9, 1.0], [1.0, 0.5, 0.15, 1.0]];
const GRATE_COLOR: [f32; 4] = [0.12, 0.13, 0.14, 0.65];

/// Color of the pillars of the lifts and the panels, and of the handrails.
const PILLAR_COLOR: [f32; 4] = [0.33, 0.35, 0.38, 1.0];

/// Colors of the lines of lights: blue, as in the game before the button is
/// pressed, and orange for the ones of the selected element.
const LIGHT_COLORS: [[f32; 4]; 2] = [[0.05, 0.6, 0.9, 1.0], [1.0, 0.5, 0.05, 1.0]];

/// Color of the arrow that moves the selection.
const ARROW_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 170, 60);

/// Length of the arrow, in blocks.
const ARROW_LENGTH: f32 = 0.8;

/// How close to the arrow the mouse must be to grab it, in points.
const ARROW_REACH: f32 = 9.0;

/// Radius of the ring that turns an element, in blocks.
const RING_RADIUS: f32 = 0.42;

/// Where the arrows that turn an element begin and end, in blocks from the middle of
/// its face.
const TURN_ARROWS: [f32; 2] = [0.2, 0.62];

/// Number of straight pieces of the ring.
const RING_PIECES: u8 = 48;

/// Directions an element snaps to while Shift is down, in degrees, as in the editor
/// of Portal 2.
const SNAP: f32 = 45.0;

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
    /// Taking the element of a face to another place.
    Carry(Face),
    /// Turning the element of a face with its ring.
    Turn {
        face: Face,
        /// How far the element looks from where the mouse is, in degrees.
        offset: f32,
        /// The level as it would be if the drag ended now.
        preview: Option<Level>,
    },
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
    /// Models of the game, if it was found.
    library: Option<Library>,
    /// Where the element being dragged would land, and whether it fits there.
    landing: Option<(Face, bool)>,
    /// Lines of lights of the level on screen, one for each connection.
    lights: BTreeMap<Connection, Line>,
    /// Element waiting for a click on another one to connect to.
    connecting: Option<Face>,
    /// Element whose ring or arrows are on screen, after a double click on it.
    turning: Option<Face>,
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
            library: None,
            landing: None,
            lights: BTreeMap::new(),
            connecting: None,
            turning: None,
        }
    }

    /// Uses the textures and the models of the game.
    pub fn set_library(&mut self, mut library: Library) {
        if let Some(screen) = &mut self.screen {
            screen.renderer.set_materials(&library.images);
        }
        // The graphics card has its own copy now.
        library.images = Vec::new();
        self.library = Some(library);
    }

    /// Selected faces.
    pub const fn selection(&self) -> &BTreeSet<Face> {
        &self.selection
    }

    /// Replaces the selection.
    pub fn select(&mut self, faces: BTreeSet<Face>) {
        self.selection = faces;
    }

    /// Element whose ring or arrows are on screen.
    #[cfg(test)]
    pub const fn turning(&self) -> Option<Face> {
        self.turning
    }

    /// Element waiting to be connected.
    pub const fn connecting(&self) -> Option<Face> {
        self.connecting
    }

    /// Waits for a click on another element to connect to this one.
    pub const fn connect(&mut self, from: Face) {
        self.connecting = Some(from);
    }

    /// Must be called whenever the level changes.
    pub fn refresh(&mut self, level: &Level) {
        self.selection.retain(|face| level.has_face(*face));
        self.hovered = self.hovered.filter(|face| level.has_face(*face));
        self.connecting = self
            .connecting
            .filter(|face| level.element(*face).is_some());
        self.turning = self
            .turning
            .filter(|face| level.element(*face).is_some_and(|e| turns(*face, e)));
        self.upload(level);
    }

    /// Rebuilds everything on screen.
    fn upload(&mut self, level: &Level) {
        self.faces = level.faces().collect();
        self.lights = level.lights();
        self.upload_surfaces(level);
    }

    /// Rebuilds the faces and the models on screen.
    fn upload_surfaces(&mut self, level: &Level) {
        if let Some(screen) = &mut self.screen {
            // These open a hole in their faces.
            let has_hole = |element: &Element| {
                matches!(
                    element.kind,
                    ElementKind::Entrance
                        | ElementKind::Exit
                        | ElementKind::CubeDropper
                        | ElementKind::BallCatcher
                        | ElementKind::ObservationRoom
                        | ElementKind::WhiteLight
                        | ElementKind::OrangeLight
                )
            };
            let holes: BTreeSet<Face> = level
                .elements()
                .filter(|(_, element)| has_hole(element))
                .flat_map(|(face, element)| element.floors(face))
                .collect();
            let whole = self.faces.iter().copied();
            let whole: Vec<Face> = whole.filter(|face| !holes.contains(face)).collect();
            let mut vertices = lti_render::surfaces(level, &whole);
            if let Some(library) = &self.library {
                for (face, element) in level.elements() {
                    vertices.extend(library.element(level, face, element));
                }
                for sign in self.lights.values().filter_map(|line| line.sign.as_ref()) {
                    vertices.extend(library.sign(sign));
                }
            }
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

    /// Cancels the connection or the drag in progress, or clears the selection
    /// if there is none.
    pub fn escape(&mut self, level: &Level) {
        if self.connecting.take().is_some() {
            return;
        }
        match self.gesture.take() {
            Some(Gesture::Move(movement)) => {
                self.selection = movement.faces;
                self.upload(level);
            }
            Some(Gesture::Turn { .. }) => self.upload(level),
            Some(_) => {}
            None => {
                self.selection.clear();
                self.turning = None;
            }
        }
    }

    /// Shows the view. Returns whether the document was changed, and what the mouse
    /// did.
    pub fn show(&mut self, ui: &mut egui::Ui, document: &mut Document) -> (bool, egui::Response) {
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

        let changed = self.drop_element(&response, document) || changed;

        self.hovered = match (response.hover_pos(), &self.gesture, self.landing) {
            (Some(pos), None, None) => self.pick(rect, pos, document.level()),
            _ => None,
        };
        self.paint(ui, rect, document);
        (changed, response)
    }

    /// Handles an element dragged from the palette. Returns whether the document
    /// changed.
    fn drop_element(&mut self, response: &egui::Response, document: &mut Document) -> bool {
        let level = document.level();
        let landing = |view: &Self, kind| {
            let pos = response.ctx.pointer_latest_pos()?;
            let (_, face) = lti_render::pick(&view.faces, &view.ray(response.rect, pos))?;
            let face = level.landing(face, kind);
            Some((face, level.can_place(face, kind, None)))
        };
        if let Some(kind) = response.dnd_hover_payload::<ElementKind>() {
            self.landing = landing(self, *kind);
        } else if !matches!(self.gesture, Some(Gesture::Carry(_))) {
            self.landing = None;
        }
        if let Some(kind) = response.dnd_release_payload::<ElementKind>()
            && let Some((face, true)) = landing(self, *kind)
        {
            self.landing = None;
            self.selection = [face].into();
            let changed = document.edit(|level| {
                level.place(face, level.suited(face, *kind));
            });
            if changed {
                self.refresh(document.level());
            }
            return changed;
        }
        false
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
            self.gesture = Some(self.begin(rect, press, extend, document.level()));
        }
        if let Some(pos) = response.interact_pointer_pos()
            && response.dragged_by(PointerButton::Primary)
        {
            let snap = ctx.input(|input| input.modifiers.shift);
            self.drag(rect, pos, snap, document.level());
        }
        if response.drag_stopped_by(PointerButton::Primary) {
            match self.gesture.take() {
                Some(Gesture::Move(movement)) => {
                    if let Some((level, faces)) = movement.preview {
                        self.selection = faces;
                        return document.edit(|current| *current = level);
                    }
                }
                Some(Gesture::Turn {
                    preview: Some(level),
                    ..
                }) => return document.edit(|current| *current = level),
                Some(Gesture::Carry(from)) => {
                    if let Some((to, true)) = self.landing.take() {
                        self.selection = [to].into();
                        return document.edit(|level| {
                            level.move_element(from, to);
                        });
                    }
                }
                _ => {}
            }
        }
        // Also covers a release that happened while another window had focus.
        if !ctx.input(|input| input.pointer.primary_down()) {
            self.gesture = None;
        }

        // The menu that opens is about what is under the mouse.
        if let Some(pos) = response.interact_pointer_pos()
            && response.secondary_clicked()
        {
            let face = self.pick(rect, pos, document.level());
            self.selection = face.into_iter().collect();
        }
        if let Some(pos) = response.interact_pointer_pos()
            && response.clicked()
        {
            if let Some((face, element)) = self.turned_by(rect, pos, document.level()) {
                return document.edit(|level| level.set_element(face, Some(element)));
            }
            let face = self.pick(rect, pos, document.level());
            // A click on anything else gives up connecting.
            if let Some((from, to)) = self.connecting.take().zip(face)
                && document.level().connection(from, to).is_some()
            {
                return document.edit(|level| {
                    level.toggle_connection(from, to);
                });
            }
            // A click somewhere else just before makes it count as three.
            let double = response.double_clicked() || response.triple_clicked();
            let level = document.level();
            self.turning =
                face.filter(|face| double && level.element(*face).is_some_and(|e| turns(*face, e)));
            match face {
                Some(face) if double && self.turning.is_none() => {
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
    fn begin(&self, rect: egui::Rect, press: Pos2, extend: bool, level: &Level) -> Gesture {
        if let Some((face, element, ring)) = self.ring(rect, level)
            && distance_to_ring(press, &ring) < ARROW_REACH
            && let Some(angle) = angle_around(face, &self.ray(rect, press))
        {
            return Gesture::Turn {
                face,
                offset: element.yaw() as f32 - angle,
                preview: None,
            };
        }
        let on_arrow = self
            .arrow(rect, level)
            .filter(|(_, _, [from, to])| distance_to_segment(press, *from, *to) < ARROW_REACH);
        let face = self.pick(rect, press, level);
        if let Some(face) = face
            && on_arrow.is_none()
            && !extend
            && level.element(face).is_some()
        {
            return Gesture::Carry(face);
        }
        let grabbed = face.filter(|face| !extend && self.selection.contains(face));
        let axis = match (on_arrow, grabbed) {
            (Some((origin, axis, _)), _) => Some((origin, axis)),
            (None, Some(face)) => Some((lti_render::center(face), lti_render::normal(face))),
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
    fn drag(&mut self, rect: egui::Rect, pos: Pos2, snap: bool, level: &Level) {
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
            Some(Gesture::Carry(from)) => {
                let from = *from;
                self.selection = [from].into();
                self.landing = level.element(from).and_then(|element| {
                    let (_, face) = lti_render::pick(&self.faces, &ray)?;
                    let face = level.landing(face, element.kind);
                    Some((face, level.can_place(face, element.kind, Some(from))))
                });
            }
            Some(Gesture::Turn {
                face,
                offset,
                preview,
            }) => {
                let shown = preview.as_ref().unwrap_or(level);
                if let Some(angle) = angle_around(*face, &ray)
                    && let Some(element) = shown.element(*face)
                {
                    let step = if snap { SNAP } else { 1.0 };
                    let yaw = ((angle + *offset) / step).round() * step;
                    let turned = element.with_yaw(yaw as i32);
                    if turned != element {
                        let mut level = level.clone();
                        level.set_element(*face, Some(turned));
                        *preview = Some(level.clone());
                        // Nothing else changes, and looking for the lines is slow.
                        self.upload_surfaces(&level);
                    }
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

    /// Face under a point of the window. An element counts as the face it is
    /// attached to.
    fn pick(&self, rect: egui::Rect, pos: Pos2, level: &Level) -> Option<Face> {
        let ray = self.ray(rect, pos);
        level
            .elements()
            .filter_map(|(face, element)| {
                let corners = lti_render::element_box(face, turned(level, face, element));
                Some((ray.distance_to_box(corners)?, face))
            })
            .chain(lti_render::pick(&self.faces, &ray))
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, face)| face)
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
    /// There is no arrow if the selected faces point to different directions, or
    /// over a lone element, where it would get in the way of dragging it.
    fn arrow(&self, rect: egui::Rect, level: &Level) -> Option<(Vec3, Vec3, [Pos2; 2])> {
        let first = self.selection.first()?;
        if self.selection.len() == 1 && level.element(*first).is_some() {
            return None;
        }
        if self.selection.iter().any(|face| face.side != first.side) {
            return None;
        }
        let sum: Vec3 = self.selection.iter().copied().map(lti_render::center).sum();
        let origin = sum / self.selection.len() as f32;
        let axis = lti_render::normal(*first);
        let from = self.project(rect, origin)?;
        // Drawn towards the open side, where it is visible.
        let to = self.project(rect, origin - axis * ARROW_LENGTH)?;
        Some((origin, axis, [from, to]))
    }

    /// The ring that turns the selected element, if a double click asked for it: its
    /// face, the element and points of the ring in the window. The first one is where
    /// the element looks.
    fn ring(&self, rect: egui::Rect, level: &Level) -> Option<(Face, Element, Vec<Pos2>)> {
        let face = *self.selection.first()?;
        let element = level.element(face)?;
        if self.selection.len() > 1 || self.turning != Some(face) || !element.kind.turns_freely() {
            return None;
        }
        let points = (0..=RING_PIECES).map(|index| {
            let turn = f32::from(index) / f32::from(RING_PIECES) * std::f32::consts::TAU;
            let (sin, cos) = (turn + (element.yaw() as f32).to_radians()).sin_cos();
            let point = lti_render::center(face) + Vec3::new(cos, sin, 0.0) * RING_RADIUS;
            self.project(rect, point)
        });
        Some((face, element, points.collect::<Option<_>>()?))
    }

    /// The arrows that turn the selected element, if a double click asked for them: its
    /// face, and what it would be after a click on each one with the ends of the arrow
    /// in the window.
    fn turn_arrows(&self, rect: egui::Rect, level: &Level) -> Option<(Face, [TurnArrow; 4])> {
        let face = *self.selection.first()?;
        let element = level.element(face)?;
        if self.selection.len() > 1 || self.turning != Some(face) || element.kind.turns_freely() {
            return None;
        }
        let arrow = |facing| {
            let turned = Element { facing, ..element };
            let edge = IVec3::from_array(turned.edge(face).normal()).as_vec3();
            let end = |away: f32| self.project(rect, lti_render::center(face) + edge * away);
            let [from, to] = TURN_ARROWS;
            Some((turned, [end(from)?, end(to)?]))
        };
        let arrows = [
            arrow(Facing::East)?,
            arrow(Facing::North)?,
            arrow(Facing::West)?,
            arrow(Facing::South)?,
        ];
        Some((face, arrows))
    }

    /// The element whose arrow is under the mouse, already turned, and its face.
    fn turned_by(&self, rect: egui::Rect, pos: Pos2, level: &Level) -> Option<(Face, Element)> {
        let (face, arrows) = self.turn_arrows(rect, level)?;
        let distances =
            arrows.map(|(turned, [from, to])| (distance_to_segment(pos, from, to), turned));
        let (distance, turned) = distances
            .into_iter()
            .min_by(|(a, _), (b, _)| a.total_cmp(b))?;
        (distance < ARROW_REACH).then_some((face, turned))
    }

    /// Lines of lights, with the ones of the selected elements in another color.
    fn lines(&self) -> Vec<ColorVertex> {
        let mut vertices = Vec::new();
        for (Connection { from, to }, line) in &self.lights {
            let selected = self.selection.contains(from) || self.selection.contains(to);
            let color = LIGHT_COLORS[usize::from(selected)];
            // Without the game, the signs are plain squares.
            let signs = line.sign.iter().filter(|_| self.library.is_none());
            for light in line.lights.iter().chain(signs) {
                vertices.extend(lti_render::light_strip(light, color));
            }
        }
        vertices
    }

    /// Draws the scene and the arrow.
    fn paint(&mut self, ui: &egui::Ui, rect: egui::Rect, document: &Document) {
        let painter = ui.painter_at(rect);
        let level = match &self.gesture {
            Some(Gesture::Move(Movement {
                preview: Some((level, _)),
                ..
            }))
            | Some(Gesture::Turn {
                preview: Some(level),
                ..
            }) => level,
            _ => document.level(),
        };
        let lines = self.lines();
        let ring = self.ring(rect, level);
        if let Some(screen) = &mut self.screen {
            let mut overlay = markers(level, self.library.is_some());
            overlay.extend(lines);
            overlay.extend(lti_render::highlight(&self.selection, SELECTION_COLOR));
            overlay.extend(lti_render::highlight(&self.hovered, HOVER_COLOR));
            // An element is covered as well, because it hides its own face.
            for (faces, color) in [
                (&self.selection, SELECTION_COLOR),
                (&self.hovered.into_iter().collect(), HOVER_COLOR),
            ] {
                for face in faces {
                    if let Some(element) = level.element(*face) {
                        let corners = lti_render::element_box(*face, turned(level, *face, element));
                        overlay.extend(lti_render::solid_box(corners, color));
                    }
                }
            }
            // What can be connected to the chosen element.
            for (face, element) in level.elements() {
                if (self.connecting).is_some_and(|from| level.connection(from, face).is_some()) {
                    let corners = lti_render::element_box(face, turned(level, face, element));
                    overlay.extend(lti_render::solid_box(corners, FIT_COLORS[0]));
                }
            }
            if let Some((face, fits)) = &self.landing {
                let color = FIT_COLORS[usize::from(!fits)];
                overlay.extend(lti_render::highlight([face], color));
            }
            screen.draw(&painter, rect, &self.camera, &overlay);
        }
        // Elements in rooms with nothing but portals between them have no line of
        // lights, not even in the game.
        for Connection { from, to } in level.connections() {
            if !self.lights.contains_key(&Connection { from, to })
                && let Some(start) = self.project(rect, lti_render::center(from))
                && let Some(end) = self.project(rect, lti_render::center(to))
            {
                let selected = self.selection.contains(&from) || self.selection.contains(&to);
                let [r, g, b, _] = LIGHT_COLORS[usize::from(selected)];
                let stroke = Stroke::new(2.0, egui::Rgba::from_rgb(r, g, b));
                painter.extend(egui::Shape::dashed_line(&[start, end], stroke, 8.0, 6.0));
            }
        }
        if let Some(from) = self.connecting
            && let Some(from) = self.project(rect, lti_render::center(from))
            && let Some(to) = ui.input(|input| input.pointer.hover_pos())
        {
            painter.line_segment([from, to], Stroke::new(3.0, ARROW_COLOR));
        }
        if let Some((_, _, ring)) = ring {
            let grabbed = matches!(self.gesture, Some(Gesture::Turn { .. }));
            let hovered = ui
                .input(|input| input.pointer.hover_pos())
                .is_some_and(|pos| distance_to_ring(pos, &ring) < ARROW_REACH);
            if grabbed || hovered {
                ui.set_cursor_icon(egui::CursorIcon::Grab);
            }
            let width = if grabbed || hovered { 5.0 } else { 3.0 };
            painter.circle_filled(ring[0], width + 4.0, ARROW_COLOR);
            painter.add(egui::Shape::line(ring, Stroke::new(width, ARROW_COLOR)));
        }
        if let Some((face, arrows)) = self.turn_arrows(rect, document.level()) {
            let hovered = ui
                .input(|input| input.pointer.hover_pos())
                .and_then(|pos| self.turned_by(rect, pos, document.level()));
            if hovered.is_some() {
                ui.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            for (turned, [from, to]) in arrows {
                let is_current = document.level().element(face) == Some(turned);
                let strong = is_current || hovered == Some((face, turned));
                let (width, color) = if strong {
                    (5.0, ARROW_COLOR)
                } else {
                    (3.0, egui::Color32::WHITE)
                };
                painter.arrow(from, to - from, Stroke::new(width, color));
            }
        }
        if let Some((_, _, [from, to])) = self.arrow(rect, document.level()) {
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
        overlay: &[lti_render::ColorVertex],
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

/// What an element would be after a click on an arrow, and the ends of the arrow in the
/// window.
type TurnArrow = (Element, [Pos2; 2]);

/// Tells whether a double click shows how to turn an element.
const fn turns(face: Face, element: Element) -> bool {
    element.kind.turns_freely() || element.kind.turns_on(face.side)
}

/// The element, looking the way it does in the game. A door always closes its
/// corridor.
fn turned(level: &Level, face: Face, element: Element) -> Element {
    match element.kind {
        ElementKind::Door => Element {
            facing: level.door_facing(face.cell, element.facing),
            ..element
        },
        _ => element,
    }
}

/// Draws what has no model: the player, the portals, the field of the emancipation
/// grids, the beams and the glass of the platforms, the windows, the lamps, and every other element if the models of the game are not available.
fn markers(level: &Level, has_models: bool) -> Vec<ColorVertex> {
    let blocks = |area: [[i32; 3]; 2]| {
        area.map(|corner| IVec3::from_array(corner).as_vec3() / lti_level::BLOCK_SIZE as f32)
    };
    let mut vertices = Vec::new();
    for (face, element) in level.elements() {
        if element.kind == ElementKind::EmancipationGrid {
            for cell in level.grid(face, element.facing).unwrap_or_default() {
                let corners = lti_render::element_box(Face { cell, ..face }, element);
                vertices.extend(lti_render::solid_box(corners, GRID_COLOR));
            }
            continue;
        }
        if element.kind.is_pane() {
            continue;
        }
        if element.kind.is_portal() {
            let color = PORTAL_COLORS[usize::from(element.kind == ElementKind::OrangePortal)];
            vertices.extend(lti_render::portal(face, element.facing, color));
            continue;
        }
        if element.kind == ElementKind::Platform {
            // The beam it follows, and the glass inside the frame.
            let ends = [face, level.across_from(face)].map(lti_render::center);
            let [a, b] = ends.map(|end| end + Vec3::Z * 0.3);
            let half = Vec3::splat(0.015);
            let beam = [a.min(b) - half, a.max(b) + half];
            let [_, top] = lti_render::element_box(face, element);
            let glass = inside_frame(top);
            for corners in [beam, glass] {
                vertices.extend(lti_render::solid_box(corners, GRID_COLOR));
            }
        }
        if element.kind == ElementKind::Lift && !element.concrete {
            let [_, top] = lti_render::element_box(face, element);
            let glass = inside_frame(top);
            vertices.extend(lti_render::solid_box(glass, GRID_COLOR));
        }
        let is_piston = element.kind == ElementKind::Lift
            || (element.kind == ElementKind::Panel && face.side != Side::Down);
        if is_piston {
            let out = -IVec3::from_array(face.side.normal()).as_vec3();
            let foot = lti_render::center(face);
            let end = foot + out * (f32::from(element.height) - 0.06);
            let half = (Vec3::ONE - out.abs()) * 0.125;
            let pillar = [foot.min(end) - half, foot.max(end) + half];
            vertices.extend(lti_render::solid_box(pillar, PILLAR_COLOR));
        }
        if element.kind == ElementKind::Goo {
            let corners = lti_render::element_box(face, element);
            vertices.extend(lti_render::solid_box(corners, GOO_COLOR));
            continue;
        }
        if matches!(
            element.kind,
            ElementKind::ObservationRoom
                | ElementKind::Entrance
                | ElementKind::Exit
                | ElementKind::WhiteLight
                | ElementKind::OrangeLight
        ) {
            let look = lti_vmf::look(level, face, element);
            let bars = look.bars.into_iter().map(|bar| (bar, FRAME_COLOR));
            let color = match element.kind {
                ElementKind::Entrance | ElementKind::Exit => GRID_COLOR,
                ElementKind::WhiteLight => LAMP_COLORS[0],
                ElementKind::OrangeLight => LAMP_COLORS[1],
                _ => GLASS_COLOR,
            };
            let glass = look.glass.map(|glass| (glass, color));
            for (area, color) in bars.chain(glass) {
                vertices.extend(lti_render::solid_box(blocks(area), color));
            }
        }
        let is_player = element.kind == ElementKind::Start;
        if has_models && !is_player {
            continue;
        }
        let color = if is_player {
            PLAYER_COLOR
        } else {
            ELEMENT_COLOR
        };
        let corners = lti_render::element_box(face, turned(level, face, element));
        vertices.extend(lti_render::solid_box(corners, color));
        if is_player {
            vertices.extend(lti_render::direction(face, element.facing, color));
        }
    }
    for pane in lti_vmf::panes(level).into_iter().flatten() {
        for bar in pane.frame {
            vertices.extend(lti_render::solid_box(blocks(bar), FRAME_COLOR));
        }
        let color = match pane.kind {
            ElementKind::Glass => GLASS_COLOR,
            _ => GRATE_COLOR,
        };
        vertices.extend(lti_render::solid_box(blocks(pane.middle), color));
    }
    vertices
}

/// Converts between the vector types of the two libraries.
const fn to_vec2(vector: egui::Vec2) -> Vec2 {
    Vec2::new(vector.x, vector.y)
}

/// Direction from the middle of a face to where a ray meets its plane, in degrees
/// counted from the X axis.
fn angle_around(face: Face, ray: &Ray) -> Option<f32> {
    let away = ray.point_on_plane(face)? - lti_render::center(face);
    Some(away.y.atan2(away.x).to_degrees())
}

/// Distance from a point to a ring made of straight pieces.
fn distance_to_ring(point: Pos2, ring: &[Pos2]) -> f32 {
    ring.windows(2)
        .map(|ends| distance_to_segment(point, ends[0], ends[1]))
        .fold(f32::INFINITY, f32::min)
}

/// Distance from a point to a line segment.
fn distance_to_segment(point: Pos2, from: Pos2, to: Pos2) -> f32 {
    let along = to - from;
    let position = (point - from).dot(along) / along.length_sq().max(1e-6);
    point.distance(from + along * position.clamp(0.0, 1.0))
}
