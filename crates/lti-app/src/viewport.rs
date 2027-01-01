//! The 3D view: shows the level and turns mouse movements into edits.

use std::collections::{BTreeMap, BTreeSet};

use eframe::egui::{self, Key, PointerButton, Pos2, Sense, Stroke};
use eframe::egui_wgpu;
use lti_level::{
    Cell, Connection, Document, Element, ElementKind, Face, Facing, Hazard, Level, Line,
    MAX_COORDINATE, Side,
};
use lti_render::glam::{IVec3, UVec2, Vec2, Vec3};
use lti_render::{Camera, ColorVertex, Ray, Renderer, SurfaceVertex};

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

/// Color of the toxic goo, which lets one see a little of what is below.
const GOO_COLOR: [f32; 4] = [0.12, 0.11, 0.02, 0.75];

/// Color of who swims in the toxic goo, and when it is chosen or under the mouse.
const SWIMMER_COLORS: [[f32; 3]; 2] = [[0.005; 3], [1.0, 0.75, 0.05]];

/// Color of the elements while the models of the game are not available.
const ELEMENT_COLOR: [f32; 4] = [0.35, 0.4, 0.45, 1.0];

/// Color of an emancipation grid.
const GRID_COLOR: [f32; 4] = [0.45, 0.8, 1.0, 0.3];

/// Colors of the laser field and of the force field.
const LASER_COLOR: [f32; 4] = [1.0, 0.12, 0.08, 0.4];
const FORCE_COLOR: [f32; 4] = [0.1, 0.85, 0.6, 0.35];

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

/// Color of the elements with a problem.
const PROBLEM_COLOR: [f32; 4] = [0.85, 0.03, 0.02, 0.5];

/// Color of the lines and arrows drawn over the level.
const ARROW_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 170, 60);

/// How close to a line the mouse must be to grab it, in points.
const ARROW_REACH: f32 = 9.0;

/// How close to a point of an element the mouse must be to grab it, in points.
const END_REACH: f32 = 12.0;

/// Color of the ends of an element that can be dragged: light blue, as in the editor of
/// Portal 2.
const END_COLOR: egui::Color32 = egui::Color32::from_rgb(110, 200, 255);

/// Radius of the handles in the corners of a volume, in points.
const HANDLE_RADIUS: f32 = 6.0;

/// Inner and outer radius of the wheel that turns an element, in blocks. This and the
/// next ones have the proportions of the editor of Portal 2.
const WHEEL: [f32; 2] = [0.36, 0.43];

/// The same for the thicker part of the wheel, where the element looks.
const GRIP: [f32; 2] = [0.325, 0.475];

/// The same for the slider of an element that turns freely, which goes around it.
const SLIDER: [f32; 2] = [0.55, 0.8];

/// Half of the angle that the slider and each part of the wheel take, in degrees.
const ARC: f32 = 28.0;

/// Number of straight pieces of each part of the wheel.
const ARC_PIECES: u8 = 12;

/// Color of the parts of the wheel where the element does not look.
const WHEEL_COLOR: egui::Color32 = egui::Color32::from_rgba_premultiplied(125, 122, 50, 170);

/// Color of the slider and of the part of the wheel where the element looks.
const GRIP_COLOR: egui::Color32 = egui::Color32::from_rgba_premultiplied(212, 212, 212, 230);

/// Steps of an element that turns freely, in degrees, without Shift and with it, as in
/// the editor of Portal 2.
const TURN_STEPS: [f32; 2] = [10.0, 45.0];

/// If a block looks shorter than this along the movement, in points, dragging
/// follows the vertical movement of the mouse instead.
const MIN_AXIS_LENGTH: f32 = 14.0;

/// Mouse movement worth one block in that case, in points.
const POINTS_PER_BLOCK: f32 = 45.0;

/// How fast the wheel changes the distance.
const ZOOM_SPEED: f32 = 0.0025;

/// Size of the pictures of the palette, in pixels.
const PICTURE_SIZE: [u32; 2] = [160; 2];

/// Mouse movement that a second with a camera key down is worth, in points.
const KEY_SPEED: f32 = 600.0;

/// Time the view takes to go most of the way to where the camera is, in seconds. It
/// glides like in the editor of Portal 2.
const GLIDE: f32 = 0.1;

/// Keys that turn the camera and that slide it, with the mouse movement they stand for.
const TURN_KEYS: [(Key, Vec2); 4] = [
    (Key::Q, Vec2::X),
    (Key::E, Vec2::NEG_X),
    (Key::R, Vec2::Y),
    (Key::F, Vec2::NEG_Y),
];
const SLIDE_KEYS: [(Key, Vec2); 4] = [
    (Key::W, Vec2::Y),
    (Key::S, Vec2::NEG_Y),
    (Key::A, Vec2::X),
    (Key::D, Vec2::NEG_X),
];

/// What is being dragged with the main mouse button.
enum Gesture {
    /// Selecting a rectangle that starts at `anchor`, or a volume if the mouse goes to
    /// another plane.
    Select {
        anchor: Face,
        /// Faces that were already selected and must be kept.
        kept: BTreeSet<Face>,
    },
    /// Pushing or pulling the selection.
    Move(Movement),
    /// Taking a corner of the volume to another place, away from this one.
    Resize(Cell),
    /// Taking the element of a face to another place, or a copy of it.
    Carry {
        from: Face,
        /// Whether it was grabbed by its [`Viewport::spot`], which also chooses the place in
        /// the block.
        by_spot: bool,
        /// Where the mouse is, what the element becomes there and whether it takes a copy.
        target: Option<(Face, Element, bool)>,
        /// The level as it would be if the drag ended now, if the element fits.
        preview: Option<Level>,
    },
    /// Taking one of the [`Level::ends`] of the element of a face to another place.
    Stretch {
        face: Face,
        end: usize,
        /// Where the end was, in blocks.
        from: i32,
        pull: Pull,
        /// The level as it would be if the drag ended now.
        preview: Option<Level>,
    },
    /// Turning an element with its wheel or slider.
    Turn {
        wheel: Wheel,
        /// How far the element looks from where the mouse is, in degrees.
        offset: f32,
        /// The level as it would be if the drag ended now.
        preview: Option<Level>,
    },
    /// Turning the camera, when the drag starts outside the level.
    Orbit,
}

/// Face of an element, and for each of its ends the point of the level, the direction it
/// moves along and where it is in blocks.
type Ends = (Face, Vec<(Vec3, Vec3, i32)>);

/// What turns an element: a wheel with its four directions, or a slider ahead of one that
/// looks anywhere.
struct Wheel {
    face: Face,
    element: Element,
    /// Point of the level that it goes around.
    middle: Vec3,
    /// What the element becomes in each direction. A slider only has the current one.
    directions: Vec<(Element, Vec3)>,
}

/// A drag along a line of the level.
struct Pull {
    /// The point that was grabbed, and the direction it moves along.
    origin: Vec3,
    axis: Vec3,
    /// Where the drag started, on the screen and along the axis.
    press: Pos2,
    start: Option<f32>,
}

/// A selection being pushed or pulled. The document only changes at the end.
struct Movement {
    pull: Pull,
    /// Selection before the drag.
    faces: BTreeSet<Face>,
    /// Border of the selection before the drag.
    outline: Vec<[Vec3; 2]>,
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
    /// Where the camera is going.
    camera: Camera,
    /// Point of view on screen, on its way there.
    shown: Camera,
    selection: BTreeSet<Face>,
    /// Two opposite corners of the selected volume, with the cell where the selection
    /// started first. The selection has all of its faces.
    volume: Option<[Cell; 2]>,
    /// Faces of the elements with a problem.
    pub problems: BTreeSet<Face>,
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
    /// Picture of each element for the palette, if there are models to draw.
    pictures: BTreeMap<ElementKind, egui::TextureId>,
    /// Where the element being dragged would land, and whether it fits there.
    landing: Option<(Face, bool)>,
    /// The level with the toxic goo that is being dragged from the palette, if it fits.
    pub pouring: Option<Level>,
    /// Lines of lights of the level on screen, one for each connection.
    lights: BTreeMap<Connection, Line>,
    /// Element waiting for a click on another one to connect to.
    connecting: Option<Face>,
}

impl Viewport {
    /// Prepares the view.
    pub fn new(state: Option<egui_wgpu::RenderState>) -> Self {
        Self {
            camera: Camera::default(),
            shown: Camera::default(),
            selection: BTreeSet::new(),
            volume: None,
            problems: BTreeSet::new(),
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
            pictures: BTreeMap::new(),
            landing: None,
            pouring: None,
            lights: BTreeMap::new(),
            connecting: None,
        }
    }

    /// Uses the textures and the models of the game.
    pub fn set_library(&mut self, mut library: Library) {
        if let Some(screen) = &mut self.screen {
            screen.renderer.set_materials(&library.images);
        }
        // The graphics card has its own copy now.
        library.images = Vec::new();
        if let Some(screen) = &self.screen {
            let mut renderer = screen.state.renderer.write();
            for (_, old) in std::mem::take(&mut self.pictures) {
                renderer.free_texture(&old);
            }
            let filter = eframe::wgpu::FilterMode::Linear;
            for kind in ElementKind::ALL {
                let view = draw_picture(&screen.renderer, &library, kind);
                let id = renderer.register_native_texture(&screen.state.device, &view, filter);
                self.pictures.insert(kind, id);
            }
        }
        self.library = Some(library);
    }

    /// Picture of an element for the palette.
    pub fn picture(&self, kind: ElementKind) -> Option<egui::TextureId> {
        self.pictures.get(&kind).copied()
    }

    /// Chooses whether what is behind the level is light.
    pub const fn set_light(&mut self, light: bool) {
        if let Some(screen) = &mut self.screen {
            screen.renderer.light = light;
        }
    }

    /// Selected faces.
    pub const fn selection(&self) -> &BTreeSet<Face> {
        &self.selection
    }

    /// Replaces the selection.
    pub fn select(&mut self, faces: BTreeSet<Face>) {
        self.selection = faces;
        self.volume = None;
    }

    /// Two opposite corners of the selected volume.
    pub const fn volume(&self) -> Option<[Cell; 2]> {
        self.volume
    }

    /// Selects a volume.
    fn select_volume(&mut self, level: &Level, [a, b]: [Cell; 2]) {
        self.selection = level.volume(a, b);
        self.volume = Some([a, b]);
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
        match self.volume {
            Some(volume) => self.select_volume(level, volume),
            None => self.selection.retain(|face| level.has_face(*face)),
        }
        self.hovered = self.hovered.filter(|face| level.has_face(*face));
        self.connecting = self
            .connecting
            .filter(|face| level.element(*face).is_some());
        self.upload(level);
    }

    /// Rebuilds everything on screen.
    fn upload(&mut self, level: &Level) {
        self.faces = level.faces().collect();
        self.lights = level.lights();
        self.upload_surfaces(level);
    }

    /// Faces of the elements to paint red. One that is being dragged keeps its color, or
    /// turns red where it does not fit. The ones that toxic goo would cover are red too.
    pub fn faulty(&self, level: &Level) -> BTreeSet<Face> {
        let mut faces = self.problems.clone();
        if let Some(Gesture::Carry {
            from,
            target: Some((to, _, copy)),
            preview,
            ..
        }) = &self.gesture
        {
            if preview.is_none() {
                faces.insert(*from);
            } else if !copy && faces.remove(from) {
                faces.insert(*to);
            }
        }
        faces.extend(level.submerged());
        faces
    }

    /// Rebuilds the faces and the models on screen.
    fn upload_surfaces(&mut self, level: &Level) {
        if self.screen.is_some() {
            let vertices = self.surfaces(level, &self.faulty(level));
            if let Some(screen) = &mut self.screen {
                screen.renderer.set_surfaces(&vertices);
            }
        }
    }

    /// The faces and the models of a level, with the `faulty` elements in red.
    fn surfaces(&self, level: &Level, faulty: &BTreeSet<Face>) -> Vec<SurfaceVertex> {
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
                let first = vertices.len();
                vertices.extend(library.element(level, face, element));
                if faulty.contains(&face) {
                    for vertex in &mut vertices[first..] {
                        vertex.light = -vertex.light;
                    }
                }
            }
            for sign in self.lights.values().filter_map(|line| line.sign.as_ref()) {
                vertices.extend(library.sign(sign));
            }
            for plate in self.lights.values().flat_map(|line| &line.plates) {
                vertices.extend(library.plate(plate));
            }
        }
        vertices
    }

    /// Takes a picture of the whole level, from the side that is on screen and with nothing
    /// selected. Returns its pixels as RGBA, or `None` without a graphics card.
    pub fn photo(&self, level: &Level, size: [u32; 2]) -> Option<Vec<u8>> {
        let screen = self.screen.as_ref()?;
        let nothing = BTreeSet::new();
        let surfaces = self.surfaces(level, &nothing);
        let mut overlay = markers(level, self.library.is_some(), &nothing);
        overlay.extend(self.lines(&nothing));
        // As close as possible with the whole chamber in sight. What is outside of it, such as
        // the elevators, may be cut.
        let walls = lti_render::surfaces(level, &level.faces().collect::<Vec<_>>());
        let points = || walls.iter().map(|vertex| vertex.position);
        let (min, max) = limits(points())?;
        let mut camera = self.camera;
        camera.frame(min, max);
        let area = UVec2::from(size).as_vec2();
        let fits = |camera: &Camera| {
            let inside = |point: Vec2| point.cmpge(Vec2::ZERO).all() && point.cmple(area).all();
            points().all(|point| camera.project(point, area).is_some_and(inside))
        };
        for _ in 0..30 {
            let mut closer = camera;
            closer.zoom(0.95);
            if !fits(&closer) {
                break;
            }
            camera = closer;
        }
        screen.renderer.photo(size, &camera, &surfaces, &overlay)
    }

    /// Resets the camera, far enough for the whole level to be visible.
    pub fn frame(&mut self, level: &Level) {
        let corner = |cell: Cell| Vec3::new(cell.x as f32, cell.y as f32, cell.z as f32);
        let limits = limits(level.open_cells().map(corner));
        self.camera = Camera::default();
        if let Some((min, max)) = limits {
            self.camera.frame(min, max + Vec3::ONE);
        }
        self.shown = self.camera;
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
            Some(Gesture::Carry { from, .. }) => {
                self.select([from].into());
                self.upload(level);
            }
            Some(Gesture::Turn { .. } | Gesture::Stretch { .. }) => self.upload(level),
            Some(_) => {}
            None => self.select([].into()),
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
        if changed {
            // The problems are only known after this.
            ctx.request_repaint();
        }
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
        let dragged = response.dnd_hover_payload::<ElementKind>();
        let before = self.landing;
        if let Some(kind) = &dragged {
            self.landing = landing(self, **kind);
        } else if !matches!(self.gesture, Some(Gesture::Carry { .. })) {
            self.landing = None;
        }
        // Toxic goo shows what it would fill, as in the editor of Portal 2.
        let is_goo = dragged.is_some_and(|kind| *kind == ElementKind::Goo);
        if (is_goo && self.landing != before) || (!is_goo && self.pouring.is_some()) {
            self.pouring = self
                .landing
                .filter(|(_, fits)| is_goo && *fits)
                .map(|(face, _)| {
                    let mut poured = level.clone();
                    poured.place(face, level.suited(face, ElementKind::Goo));
                    poured
                });
            let shown = self.pouring.as_ref().unwrap_or(level).clone();
            self.upload_surfaces(&shown);
        }
        if let Some(kind) = response.dnd_release_payload::<ElementKind>()
            && let Some((face, true)) = landing(self, *kind)
        {
            self.landing = None;
            self.select([face].into());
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
        let (shift, typing) = (
            ctx.input(|input| input.modifiers.shift),
            ctx.text_edit_focused() || ctx.memory(|memory| memory.top_modal_layer().is_some()),
        );
        let secondary = response.dragged_by(PointerButton::Secondary);
        if response.dragged_by(PointerButton::Middle) || (secondary && shift) {
            self.camera.pan(delta, response.rect.height());
        } else if secondary
            || (response.dragged_by(PointerButton::Primary)
                && matches!(self.gesture, Some(Gesture::Orbit)))
        {
            self.camera.orbit(delta);
        }
        let seconds = ctx.input(|input| input.stable_dt).min(0.1);
        let held = |keys: [(Key, Vec2); 4]| -> Vec2 {
            let pixels = ctx.input(|input| {
                let modifiers = input.modifiers;
                let free = !typing && !modifiers.command && !modifiers.ctrl && !modifiers.alt;
                let down = keys.iter().filter(|(key, _)| free && input.key_down(*key));
                down.map(|(_, direction)| *direction).sum::<Vec2>()
            });
            pixels * KEY_SPEED * seconds
        };
        self.camera.orbit(held(TURN_KEYS));
        self.camera.pan(held(SLIDE_KEYS), response.rect.height());
        if response.hovered() {
            let (scroll, pinch) =
                ctx.input(|input| (input.smooth_scroll_delta().y, input.zoom_delta()));
            if scroll != 0.0 || pinch != 1.0 {
                self.camera.zoom((-scroll * ZOOM_SPEED).exp() / pinch);
            }
        }
        if self.shown != self.camera {
            self.shown
                .approach(&self.camera, 1.0 - (-seconds / GLIDE).exp());
            if self.shown.is_close_to(&self.camera) {
                self.shown = self.camera;
            }
            ctx.request_repaint();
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
        let (press, keys, space) = ctx.input(|input| {
            (
                input.pointer.press_origin(),
                input.modifiers,
                input.key_down(Key::Space),
            )
        });
        let extend = keys.command || keys.shift;
        if response.drag_started_by(PointerButton::Primary)
            && let Some(press) = press
        {
            self.gesture = Some(self.begin(rect, press, keys, space, document.level()));
        }
        if let Some(pos) = response.interact_pointer_pos()
            && response.dragged_by(PointerButton::Primary)
        {
            self.drag(rect, pos, keys, document.level());
        }
        if response.drag_stopped_by(PointerButton::Primary) {
            match self.gesture.take() {
                Some(Gesture::Move(movement)) => {
                    if let Some((level, faces)) = movement.preview {
                        self.selection = faces;
                        return document.edit(|current| *current = level);
                    }
                }
                Some(
                    Gesture::Turn {
                        preview: Some(level),
                        ..
                    }
                    | Gesture::Stretch {
                        preview: Some(level),
                        ..
                    },
                ) => return document.edit(|current| *current = level),
                Some(Gesture::Carry {
                    target: Some((to, ..)),
                    preview: Some(level),
                    ..
                }) => {
                    self.select([to].into());
                    return document.edit(|current| *current = level);
                }
                _ => {}
            }
        }
        // Also covers a release that happened while another window had focus.
        if !ctx.input(|input| input.pointer.primary_down()) && self.gesture.take().is_some() {
            self.upload(document.level());
        }

        // The menu that opens is about what is under the mouse.
        if let Some(pos) = response.interact_pointer_pos()
            && response.secondary_clicked()
        {
            let face = self.pick(rect, pos, document.level());
            if face.is_none_or(|face| !self.selection.contains(&face)) {
                self.select(face.into_iter().collect());
            }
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
            match face {
                Some(face) if double && level.element(face).is_none() => {
                    self.select(level.wall(face));
                }
                Some(face) if extend => {
                    self.volume = None;
                    if !self.selection.remove(&face) {
                        self.selection.insert(face);
                    }
                }
                _ => self.select(face.into_iter().collect()),
            }
        }
        false
    }

    /// Decides what a drag that starts at `press` does.
    fn begin(
        &self,
        rect: egui::Rect,
        press: Pos2,
        keys: egui::Modifiers,
        space: bool,
        level: &Level,
    ) -> Gesture {
        if let Some(fixed) = self.handle(rect, press) {
            return Gesture::Resize(fixed);
        }
        if let Some((face, ends)) = self.ends(level) {
            let is_near = |point: Vec3| {
                let point = self.project(rect, point);
                point.is_some_and(|point| point.distance(press) < END_REACH)
            };
            if let Some(end) = ends.iter().position(|(point, ..)| is_near(*point)) {
                let (origin, axis, from) = ends[end];
                return Gesture::Stretch {
                    face,
                    end,
                    from,
                    pull: self.pull(rect, press, origin, axis),
                    preview: None,
                };
            }
        }
        if let Some((from, spot)) = self.spot(rect, level)
            && spot.distance(press) < END_REACH
        {
            return Gesture::Carry {
                from,
                by_spot: true,
                target: None,
                preview: None,
            };
        }
        if self.turned_by(rect, press, level).is_some()
            && let Some(wheel) = self.wheel(level)
            && let Some(away) = wheel.away(&self.ray(rect, press))
        {
            return Gesture::Turn {
                offset: wheel.element.yaw() as f32 - angle_of(away),
                wheel,
                preview: None,
            };
        }
        // With the space bar down, any place will do.
        let grabbed = if space {
            self.axis().map(|axis| {
                let sum: Vec3 = self.selection.iter().copied().map(lti_render::center).sum();
                (sum / self.selection.len() as f32, axis)
            })
        } else {
            self.border(rect, press, level)
        };
        if let Some((origin, axis)) = grabbed {
            return Gesture::Move(Movement {
                pull: self.pull(rect, press, origin, axis),
                faces: self.selection.clone(),
                outline: lti_render::outline(&self.selection),
                steps: 0,
                preview: None,
            });
        }
        match self.pick(rect, press, level) {
            Some(from) if !keys.shift && level.element(from).is_some() => Gesture::Carry {
                from,
                by_spot: false,
                target: None,
                preview: None,
            },
            Some(anchor) => Gesture::Select {
                anchor,
                kept: if keys.command || keys.shift {
                    self.selection.clone()
                } else {
                    BTreeSet::new()
                },
            },
            None => Gesture::Orbit,
        }
    }

    /// Starts a drag along a line.
    fn pull(&self, rect: egui::Rect, press: Pos2, origin: Vec3, axis: Vec3) -> Pull {
        // An axis that points at the camera cannot be followed.
        let start = self
            .direction(rect, origin, axis)
            .filter(|direction| direction.length() > MIN_AXIS_LENGTH)
            .and_then(|_| self.ray(rect, press).position_on_axis(origin, axis));
        Pull {
            origin,
            axis,
            press,
            start,
        }
    }

    /// Follows the mouse during a drag.
    fn drag(&mut self, rect: egui::Rect, pos: Pos2, keys: egui::Modifiers, level: &Level) {
        let ray = self.ray(rect, pos);
        let under = lti_render::pick(&self.faces, &ray).map(|(_, face)| face);
        match &mut self.gesture {
            Some(Gesture::Select { anchor, kept }) => {
                let anchor = *anchor;
                match under {
                    Some(face) if !on_same_plane(anchor, face) => {
                        self.select_volume(level, [anchor.cell, face.cell]);
                    }
                    // Outside the room, a volume stays as it was.
                    None if self.volume.is_some() => {}
                    _ => {
                        if let Some(cell) = ray.cell_on_plane(anchor) {
                            let mut faces = level.rectangle(anchor, cell);
                            faces.extend(kept.iter().copied());
                            self.select(faces);
                        }
                    }
                }
            }
            Some(Gesture::Resize(fixed)) => {
                let fixed = *fixed;
                if let Some(face) = under {
                    self.select_volume(level, [fixed, face.cell]);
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
            Some(Gesture::Stretch {
                face,
                end,
                from,
                pull,
                preview,
            }) => {
                let to = pull.blocks(&ray, pos).map(|blocks| *from + blocks);
                let element = to.and_then(|to| level.stretched(*face, *end, to));
                let shown = preview.as_ref().unwrap_or(level);
                if element.is_some() && element != shown.element(*face) {
                    let mut level = level.clone();
                    level.set_element(*face, element);
                    *preview = Some(level.clone());
                    // The lines of lights can wait for the end of the drag.
                    self.upload_surfaces(&level);
                }
            }
            Some(Gesture::Carry {
                from,
                by_spot,
                target,
                preview,
            }) => {
                let from = *from;
                // The walls that hide the room are also places for an element.
                let under = if keys.alt {
                    lti_render::pick_hidden(&self.faces, &ray)
                } else {
                    under
                };
                let Some(element) = level.element(from) else {
                    return;
                };
                let next = under.map(|face| {
                    let copy = keys.command && !element.kind.is_unique();
                    let to = level.landing(face, element.kind);
                    let point = ray.point_on_plane(to).filter(|_| *by_spot);
                    let there = point.and_then(|point| {
                        let distance = |place: &Element| spot_of(to, *place).distance(point);
                        let places = level.places(to, element).into_iter();
                        places.min_by(|a, b| distance(a).total_cmp(&distance(b)))
                    });
                    (to, there.unwrap_or(element), copy)
                });
                if *target == next {
                    return;
                }
                *target = next;
                *preview = next.and_then(|(to, element, copy)| {
                    let mut level = level.clone();
                    let fits = if copy {
                        level.place(to, element)
                    } else {
                        level.set_element(from, Some(element));
                        level.move_element(from, to)
                    };
                    fits.then_some(level)
                });
                let fits = preview.is_some();
                let shown = preview.as_ref().unwrap_or(level).clone();
                self.landing = next.filter(|_| !fits).map(|(face, ..)| (face, false));
                let selected = next.filter(|_| fits).map_or(from, |(face, ..)| face);
                self.select([selected].into());
                // Nothing else changes, and looking for the lines is slow.
                self.upload_surfaces(&shown);
            }
            Some(Gesture::Turn {
                wheel,
                offset,
                preview,
            }) => {
                let face = wheel.face;
                let shown = preview.as_ref().unwrap_or(level);
                let step = TURN_STEPS[usize::from(keys.shift)];
                if let Some(away) = wheel.away(&ray)
                    && let Some(turned) = wheel.turned(away, *offset, step)
                    && shown.element(face) != Some(turned)
                {
                    let mut level = level.clone();
                    level.set_element(face, Some(turned));
                    *preview = Some(level.clone());
                    // Nothing else changes, and looking for the lines is slow.
                    self.upload_surfaces(&level);
                }
            }
            Some(Gesture::Orbit) | None => {}
        }
    }

    /// Ray that goes through a point of the window.
    fn ray(&self, rect: egui::Rect, pos: Pos2) -> Ray {
        self.shown
            .ray(to_vec2(pos - rect.min), to_vec2(rect.size()))
    }

    /// Face under a point of the window. An element counts as the face it is
    /// attached to.
    fn pick(&self, rect: egui::Rect, pos: Pos2, level: &Level) -> Option<Face> {
        let ray = self.ray(rect, pos);
        level
            .elements()
            .flat_map(|(face, element)| {
                let boxes = boxes(level, face, element).into_iter();
                boxes.filter_map(move |corners| Some((ray.distance_to_box(corners)?, face)))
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
        self.shown
            .project(point, to_vec2(rect.size()))
            .map(|p| rect.min + egui::vec2(p.x, p.y))
    }

    /// Direction the selection moves along, if all of its faces point the same way.
    fn axis(&self) -> Option<Vec3> {
        let first = self.selection.first()?;
        let same = self.selection.iter().all(|face| face.side == first.side);
        (same && self.volume.is_none()).then(|| lti_render::normal(*first))
    }

    /// Border of the selection, which moves it. There is none around a lone element, where
    /// it would get in the way of dragging it.
    fn outline(&self, level: &Level) -> Vec<[Vec3; 2]> {
        let first = self.selection.first();
        let is_element = first.is_some_and(|face| level.element(*face).is_some());
        if self.axis().is_none() || (is_element && self.selection.len() == 1) {
            return Vec::new();
        }
        lti_render::outline(&self.selection)
    }

    /// Point of the border of the selection that is under the mouse, and the direction it
    /// moves along.
    fn border(&self, rect: egui::Rect, pos: Pos2, level: &Level) -> Option<(Vec3, Vec3)> {
        let axis = self.axis()?;
        let near = self.outline(level).into_iter().filter_map(|[from, to]| {
            let [start, end] = [self.project(rect, from)?, self.project(rect, to)?];
            let share = share_of_segment(pos, start, end);
            let distance = pos.distance(start.lerp(end, share));
            (distance < ARROW_REACH).then(|| (distance, from.lerp(to, share)))
        });
        let (_, point) = near.min_by(|(a, _), (b, _)| a.total_cmp(b))?;
        Some((point, axis))
    }

    /// How a block along an axis looks in the window.
    fn direction(&self, rect: egui::Rect, origin: Vec3, axis: Vec3) -> Option<egui::Vec2> {
        Some(self.project(rect, origin + axis)? - self.project(rect, origin)?)
    }

    /// The two corners of the volume that can be dragged, in the window, each with the cell
    /// of the other one.
    fn handles(&self, rect: egui::Rect) -> Vec<(Pos2, Cell)> {
        let Some([a, b]) = self.volume else {
            return Vec::new();
        };
        // The outer corner of a cell, seen from the other one. On an axis where they are the
        // same, one takes each side.
        let outer = |cell: i32, other: i32, last: bool| {
            let is_far = cell > other || (cell == other && last);
            (cell + i32::from(is_far)) as f32
        };
        let corners = [(a, b, false), (b, a, true)].map(|(cell, other, last)| {
            let point = Vec3::new(
                outer(cell.x, other.x, last),
                outer(cell.y, other.y, last),
                outer(cell.z, other.z, last),
            );
            Some((self.project(rect, point)?, other))
        });
        corners.into_iter().flatten().collect()
    }

    /// The corner of the volume that stays in place if the one under the mouse is dragged.
    fn handle(&self, rect: egui::Rect, pos: Pos2) -> Option<Cell> {
        let handles = self.handles(rect).into_iter();
        let mut near = handles.filter(|(corner, _)| corner.distance(pos) < ARROW_REACH);
        near.next().map(|(_, fixed)| fixed)
    }

    /// The selected element, if there is nothing else in the selection.
    fn lone_element(&self, level: &Level) -> Option<(Face, Element)> {
        let face = *self.selection.first()?;
        let element = level.element(face).filter(|_| self.selection.len() == 1)?;
        Some((face, level.settled(face, element)))
    }

    /// The ends of the selected element that can be dragged.
    fn ends(&self, level: &Level) -> Option<Ends> {
        let (face, element) = self.lone_element(level)?;
        let ends = level.ends(face)?.into_iter();
        let mut ends = ends.map(|(side, end)| (IVec3::from_array(side.normal()), end));
        if element.kind.is_pane() {
            // The middle of each edge.
            let [min, max] = lti_render::element_box(face, element);
            let ends = ends.map(|(along, end)| {
                let axis = along.as_vec3();
                ((min + max) / 2.0 + axis * (max - min) / 2.0, axis, end)
            });
            return Some((face, ends.collect()));
        }
        let (along, first) = ends.next()?;
        let origin = if element.kind == ElementKind::EmancipationGrid {
            // The middle of its first row, half a block before the first end.
            let place = |cell: Cell| IVec3::new(cell.x, cell.y, cell.z);
            let cells = level.grid(face, element)?.into_iter().map(place);
            let row = cells.filter(|cell| (*cell - place(face.cell)).dot(along) == 0);
            let (sum, count) = row.fold((IVec3::ZERO, 0), |(sum, n), cell| (sum + cell, n + 1));
            let shift = IVec3::from_array(element.shift(face)).as_vec3();
            sum.as_vec3() / count as f32 + Vec3::splat(0.5) + shift / lti_level::BLOCK_SIZE as f32
                - along.as_vec3() / 2.0
        } else {
            lti_render::center(face)
        };
        let axis = along.as_vec3();
        // The others move along the same line.
        let ends = std::iter::once(first).chain(ends.map(|(_, end)| end));
        let ends = ends.map(|end| (origin + axis * end as f32, axis, end));
        Some((face, ends.collect()))
    }

    /// The face of the selected element and the point in the window that takes it to other
    /// places in its block, if there are any.
    fn spot(&self, rect: egui::Rect, level: &Level) -> Option<(Face, Pos2)> {
        let (face, element) = self.lone_element(level)?;
        let has_places = !level.places(face, element).is_empty();
        let point = self.project(rect, spot_of(face, element))?;
        has_places.then_some((face, point))
    }

    /// What turns the selected element, if it can look at other directions.
    fn wheel(&self, level: &Level) -> Option<Wheel> {
        // Another element is about to be chosen.
        if self.connecting.is_some() {
            return None;
        }
        let (face, element) = self.lone_element(level)?;
        let kind = element.kind;
        let directions = if kind.turns_freely() {
            let (sin, cos) = (element.yaw() as f32).to_radians().sin_cos();
            vec![(element, Vec3::new(cos, sin, 0.0))]
        } else if kind.turns_on(face.side) {
            let facings = [Facing::East, Facing::North, Facing::West, Facing::South];
            let directions = facings.map(|facing| {
                let turned = Element { facing, ..element };
                let edge = IVec3::from_array(turned.edge(face).normal()).as_vec3();
                // What goes up is held by its lower end, as in the editor of Portal 2.
                let is_slope = matches!(
                    kind,
                    ElementKind::Stairs | ElementKind::AngledPanel | ElementKind::Ramp
                );
                if kind.is_diagonal() {
                    // The way its slope looks.
                    let [a, b] = turned
                        .corner(face)
                        .map(|side| IVec3::from_array(side.normal()));
                    return (turned, -(a + b).as_vec3().normalize());
                }
                (turned, if is_slope { -edge } else { edge })
            });
            directions.into()
        } else {
            return None;
        };
        // What is thin goes to another edge when it turns, so its wheel stays in the middle.
        let shift = if kind.is_thin() {
            [0; 3]
        } else {
            element.shift(face)
        };
        let shift = IVec3::from_array(shift).as_vec3() / lti_level::BLOCK_SIZE as f32;
        Some(Wheel {
            face,
            element,
            middle: lti_render::center(face) + shift,
            directions,
        })
    }

    /// The element whose wheel or slider is under the mouse, turned to that part of it, and
    /// its face.
    fn turned_by(&self, rect: egui::Rect, pos: Pos2, level: &Level) -> Option<(Face, Element)> {
        let wheel = self.wheel(level)?;
        let away = wheel.away(&self.ray(rect, pos))?;
        let [from, to] = wheel.grip();
        let is_near = (from..=to).contains(&away.length());
        let mut directions = wheel.directions.iter().filter(|_| is_near);
        let (turned, _) =
            directions.find(|(_, direction)| away.angle_between(*direction) <= ARC.to_radians())?;
        Some((wheel.face, *turned))
    }

    /// Lines of lights, with the ones of the selected elements in another color.
    fn lines(&self, selection: &BTreeSet<Face>) -> Vec<ColorVertex> {
        let mut vertices = Vec::new();
        for (Connection { from, to }, line) in &self.lights {
            let selected = selection.contains(from) || selection.contains(to);
            let color = LIGHT_COLORS[usize::from(selected)];
            // Without the game, the signs are plain squares.
            let signs = line.sign.iter();
            let signs = signs.chain(line.plates.iter().map(|plate| &plate.place));
            let signs = signs.filter(|_| self.library.is_none());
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
            | Some(
                Gesture::Turn {
                    preview: Some(level),
                    ..
                }
                | Gesture::Stretch {
                    preview: Some(level),
                    ..
                }
                | Gesture::Carry {
                    preview: Some(level),
                    ..
                },
            ) => level,
            _ => self.pouring.as_ref().unwrap_or_else(|| document.level()),
        };
        let lines = self.lines(&self.selection);
        let faulty = self.faulty(level);
        if let Some(screen) = &mut self.screen {
            let mut overlay = markers(level, self.library.is_some(), &faulty);
            overlay.extend(lines);
            overlay.extend(lti_render::highlight(&self.selection, SELECTION_COLOR));
            overlay.extend(lti_render::highlight(&self.hovered, HOVER_COLOR));
            // An element is covered as well, because it hides its own face.
            for (faces, color) in [
                (&self.selection, SELECTION_COLOR),
                (&self.hovered.into_iter().collect(), HOVER_COLOR),
            ] {
                for face in faces {
                    let Some(element) = level.element(*face) else {
                        continue;
                    };
                    if element.kind == ElementKind::Goo {
                        overlay.extend(lti_render::swimmer(face.cell, SWIMMER_COLORS[1]));
                    } else {
                        for corners in boxes(level, *face, element) {
                            overlay.extend(lti_render::solid_box(corners, color));
                        }
                    }
                }
            }
            // What can be connected to the chosen element.
            for (face, element) in level.elements() {
                if (self.connecting).is_some_and(|from| level.connection(from, face).is_some()) {
                    for corners in boxes(level, face, element) {
                        overlay.extend(lti_render::solid_box(corners, FIT_COLORS[0]));
                    }
                }
            }
            if let Some((face, fits)) = &self.landing {
                let color = FIT_COLORS[usize::from(!fits)];
                overlay.extend(lti_render::highlight([face], color));
            }
            screen.draw(&painter, rect, &self.shown, &overlay);
        }
        // Elements in rooms with nothing but portals between them have no line of
        // lights, not even in the game, and others hide it.
        for Connection { from, to } in level.connections() {
            let line = self.lights.get(&Connection { from, to });
            if line.is_none_or(|line| line.lights.is_empty())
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
        self.paint_wheel(ui, &painter, rect, level);
        self.paint_ends(ui, &painter, rect, level);
        self.paint_spots(ui, &painter, rect, level);
        self.paint_borders(ui, &painter, rect, document.level());
    }

    /// Draws the wheel or the slider that turns the selected element.
    fn paint_wheel(&self, ui: &egui::Ui, painter: &egui::Painter, rect: egui::Rect, level: &Level) {
        let grabbed = matches!(self.gesture, Some(Gesture::Turn { .. }));
        if self.gesture.is_some() && !grabbed {
            return;
        }
        let Some(wheel) = self.wheel(level) else {
            return;
        };
        let mouse = ui.input(|input| input.pointer.hover_pos());
        let hovered = mouse.and_then(|pos| self.turned_by(rect, pos, level));
        if grabbed {
            ui.set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if hovered.is_some() {
            ui.set_cursor_icon(egui::CursorIcon::Grab);
        }
        for (turned, direction) in &wheel.directions {
            let is_current = *turned == wheel.element;
            let radii = if is_current { wheel.grip() } else { WHEEL };
            let points = wheel.arc(*direction, radii).into_iter();
            let points = points.map(|point| self.project(rect, point));
            let Some(points) = points.collect::<Option<Vec<Pos2>>>() else {
                continue;
            };
            let is_hovered = !grabbed && hovered == Some((wheel.face, *turned));
            let color = if is_current || is_hovered {
                GRIP_COLOR
            } else {
                WHEEL_COLOR
            };
            // An arc is not convex, so it is filled in pieces. The points go along the
            // inside and come back along the outside.
            let mut mesh = egui::Mesh::default();
            for point in &points {
                mesh.colored_vertex(*point, color);
            }
            let last = points.len() as u32 - 1;
            for inner in 0..u32::from(ARC_PIECES) {
                let outer = last - inner;
                mesh.add_triangle(inner, inner + 1, outer);
                mesh.add_triangle(inner + 1, outer - 1, outer);
            }
            painter.add(mesh);
            if is_current {
                let edge = Stroke::new(1.5, egui::Color32::from_gray(50));
                painter.add(egui::Shape::closed_line(points, edge));
            }
        }
    }

    /// Draws the ends of the selected element that can be dragged. What moves has a ball
    /// where it starts and an arrow where it goes. A grid and a wall only have arrows.
    fn paint_ends(&self, ui: &egui::Ui, painter: &egui::Painter, rect: egui::Rect, level: &Level) {
        let Some((face, ends)) = self.ends(level) else {
            return;
        };
        let Some(element) = level.element(face) else {
            return;
        };
        let (is_grid, is_wall) = (
            element.kind == ElementKind::EmancipationGrid,
            element.kind.is_pane() || element.kind.is_diagonal(),
        );
        let points = ends.iter().map(|(point, ..)| self.project(rect, *point));
        let Some(points) = points.collect::<Option<Vec<Pos2>>>() else {
            return;
        };
        let white = Stroke::new(3.0, egui::Color32::WHITE);
        if is_grid {
            // Down to its floor if there is nothing to drag there.
            let (first, axis, end) = ends[0];
            let last = first - axis * end as f32;
            let last = points.get(1).copied().or_else(|| self.project(rect, last));
            painter.extend(last.map(|last| egui::Shape::line_segment([points[0], last], white)));
        } else if !is_wall {
            painter.line_segment([points[0], points[1]], white);
            // The other end of the way of what is drawn.
            let low = Element {
                height: element.low,
                ..element
            };
            let edges = lti_render::box_edges(lti_render::element_box(face, low));
            for [a, b] in edges {
                if let Some(line) = self.project(rect, a).zip(self.project(rect, b)) {
                    let stroke = Stroke::new(1.5, END_COLOR);
                    painter.extend(egui::Shape::dashed_line(
                        &[line.0, line.1],
                        stroke,
                        6.0,
                        5.0,
                    ));
                }
            }
        }
        let mouse = ui.input(|input| input.pointer.hover_pos());
        for (index, ((origin, axis, at), point)) in ends.iter().zip(&points).enumerate() {
            let grabbed = match &self.gesture {
                Some(Gesture::Stretch { end, .. }) => *end == index,
                Some(_) => false,
                None => mouse.is_some_and(|pos| pos.distance(*point) < END_REACH),
            };
            // Out of the element.
            let is_ahead = if is_grid {
                index == 0
            } else {
                is_wall || *at > ends[1 - index].2
            };
            let out = if is_ahead { *axis } else { -*axis };
            let direction = self.direction(rect, *origin, out).unwrap_or_default();
            if grabbed {
                ui.set_cursor_icon(resize_cursor(direction));
            }
            let size = if grabbed { 12.0 } else { 9.0 };
            let edge = Stroke::new(1.5, egui::Color32::BLACK);
            if !is_grid && !is_wall && index == 0 {
                painter.circle(*point, size * 0.8, END_COLOR, edge);
                continue;
            }
            // An axis that points at the camera has no direction on the screen.
            let ahead = if direction.length() > 1.0 {
                direction.normalized() * size
            } else {
                egui::vec2(0.0, -size)
            };
            let corners = [
                ahead,
                ahead.rot90() - ahead * 0.5,
                -ahead.rot90() - ahead * 0.5,
            ];
            let corners = corners.map(|corner| *point + corner).to_vec();
            painter.add(egui::Shape::convex_polygon(corners, END_COLOR, edge));
        }
    }

    /// Draws the point that takes the selected element to other places in its block, and
    /// the points of those places while it is being dragged.
    fn paint_spots(&self, ui: &egui::Ui, painter: &egui::Painter, rect: egui::Rect, level: &Level) {
        let diamond = |at: Pos2, size: f32, color: egui::Color32| {
            let corners = [(0.0, -size), (size, 0.0), (0.0, size), (-size, 0.0)];
            let corners = corners.map(|(x, y)| at + egui::vec2(x, y)).to_vec();
            let edge = Stroke::new(1.5, egui::Color32::BLACK);
            painter.add(egui::Shape::convex_polygon(corners, color, edge));
        };
        let grabbed = matches!(self.gesture, Some(Gesture::Carry { by_spot: true, .. }));
        if self.gesture.is_some() && !grabbed {
            return;
        }
        if grabbed && let Some((face, element)) = self.lone_element(level) {
            for place in level.places(face, element) {
                if let Some(at) = self.project(rect, spot_of(face, place)) {
                    diamond(at, 5.0, egui::Color32::WHITE);
                }
            }
        }
        if let Some((_, at)) = self.spot(rect, level) {
            let mouse = ui.input(|input| input.pointer.hover_pos());
            let hovered = mouse.is_some_and(|pos| pos.distance(at) < END_REACH);
            if grabbed || hovered {
                ui.set_cursor_icon(egui::CursorIcon::Move);
            }
            let size = if grabbed || hovered { 10.0 } else { 8.0 };
            diamond(at, size, egui::Color32::from_gray(170));
        }
    }

    /// Draws the lines one can drag: the border of the selection, and the box of a volume
    /// with its handles.
    fn paint_borders(
        &self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        rect: egui::Rect,
        level: &Level,
    ) {
        let mouse = ui.input(|input| input.pointer.hover_pos());
        let ends = |[a, b]: [Vec3; 2]| Some([self.project(rect, a)?, self.project(rect, b)?]);
        if let Some([a, b]) = self.volume {
            let [a, b] = [a, b].map(|c| IVec3::new(c.x, c.y, c.z).as_vec3());
            let corners = [a.min(b), a.max(b) + Vec3::ONE];
            for line in lti_render::box_edges(corners).into_iter().filter_map(ends) {
                painter.line_segment(line, Stroke::new(2.0, ARROW_COLOR));
            }
            let resizing = matches!(self.gesture, Some(Gesture::Resize(_)));
            for (corner, _) in self.handles(rect) {
                let hovered = mouse.is_some_and(|pos| corner.distance(pos) < ARROW_REACH);
                let radius = HANDLE_RADIUS + if hovered { 2.0 } else { 0.0 };
                painter.circle_filled(corner, radius, ARROW_COLOR);
                if hovered || resizing {
                    ui.set_cursor_icon(egui::CursorIcon::Move);
                }
            }
            return;
        }
        // Where the selection was before the drag.
        if let Some(Gesture::Move(movement)) = &self.gesture {
            for line in movement.outline.iter().copied().filter_map(ends) {
                let stroke = Stroke::new(1.5, ARROW_COLOR);
                painter.extend(egui::Shape::dashed_line(&line, stroke, 6.0, 5.0));
            }
        }
        let grabbed = match &self.gesture {
            Some(Gesture::Move(movement)) => Some((movement.pull.origin, movement.pull.axis)),
            Some(_) => None,
            None => mouse
                .filter(|pos| rect.contains(*pos))
                .and_then(|pos| self.border(rect, pos, level)),
        };
        if let Some(direction) =
            grabbed.and_then(|(origin, axis)| self.direction(rect, origin, axis))
        {
            ui.set_cursor_icon(resize_cursor(direction));
        }
        let width = if grabbed.is_some() { 4.0 } else { 2.0 };
        for line in self.outline(level).into_iter().filter_map(ends) {
            painter.line_segment(line, Stroke::new(width, ARROW_COLOR));
        }
    }
}

impl Pull {
    /// Whole blocks from where the drag started, or `None` while the mouse is at a useless
    /// angle.
    fn blocks(&self, ray: &Ray, pos: Pos2) -> Option<i32> {
        let blocks = match self.start {
            Some(start) => ray.position_on_axis(self.origin, self.axis)? - start,
            // Moving the mouse down pulls the face towards the viewer.
            None => (self.press.y - pos.y) / POINTS_PER_BLOCK,
        };
        let limit = 2 * MAX_COORDINATE;
        Some((blocks.round() as i32).clamp(-limit, limit))
    }
}

impl Movement {
    /// Updates the preview. Returns whether it changed.
    fn follow(&mut self, ray: &Ray, pos: Pos2, level: &Level) -> bool {
        // Keeps the last position at a useless angle.
        let Some(steps) = self.pull.blocks(ray, pos) else {
            return false;
        };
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

impl Wheel {
    /// Inner and outer radius of the part one drags, in blocks.
    const fn grip(&self) -> [f32; 2] {
        if self.element.kind.turns_freely() {
            SLIDER
        } else {
            GRIP
        }
    }

    /// Way from the middle of the wheel to where a ray meets its face, on either side of it.
    fn away(&self, ray: &Ray) -> Option<Vec3> {
        let normal = lti_render::normal(self.face);
        let distance = (self.middle - ray.origin).dot(normal) / ray.direction.dot(normal);
        let point = ray.origin + ray.direction * distance;
        (distance.is_finite() && distance > 0.0).then(|| point - self.middle)
    }

    /// The element after its grip goes to a place around the wheel. One that turns freely
    /// keeps its `offset` from the mouse, and goes in steps, both in degrees.
    fn turned(&self, away: Vec3, offset: f32, step: f32) -> Option<Element> {
        if self.element.kind.turns_freely() {
            let yaw = ((angle_of(away) + offset) / step).round() * step;
            return Some(self.element.with_yaw(yaw as i32));
        }
        let along = |(_, direction): &&(Element, Vec3)| away.dot(*direction);
        let directions = self.directions.iter();
        let nearest = directions.max_by(|a, b| along(a).total_cmp(&along(b)))?;
        Some(nearest.0)
    }

    /// Border of the part of the wheel in a direction: along its inside, and back along its
    /// outside.
    fn arc(&self, direction: Vec3, [inner, outer]: [f32; 2]) -> Vec<Vec3> {
        let across = lti_render::normal(self.face).cross(direction);
        let point = |index: u8, radius: f32| {
            let turn = f32::from(index) / f32::from(ARC_PIECES) * 2.0 - 1.0;
            let (sin, cos) = (turn * ARC).to_radians().sin_cos();
            self.middle + (direction * cos + across * sin) * radius
        };
        let inside = (0..=ARC_PIECES).map(|index| point(index, inner));
        let outside = (0..=ARC_PIECES).rev().map(|index| point(index, outer));
        inside.chain(outside).collect()
    }
}

/// Smallest box with all of the points, if there are any.
fn limits(points: impl Iterator<Item = Vec3>) -> Option<(Vec3, Vec3)> {
    points.fold(None, |limits, point| {
        let (min, max) = limits.unwrap_or((point, point));
        Some((min.min(point), max.max(point)))
    })
}

/// Draws an element on its own, seen from inside the room it would be in.
fn draw_picture(
    renderer: &Renderer,
    library: &Library,
    kind: ElementKind,
) -> eframe::wgpu::TextureView {
    // The dropper is over its cube.
    let height = if kind == ElementKind::CubeDropper {
        2
    } else {
        1
    };
    let mut level = Level::room("", [1, 1, height]);
    level.set_element(
        Face {
            cell: Cell::new(0, 0, 0),
            side: Side::Down,
        },
        None,
    );
    let mut sides = [Side::Down, Side::North, Side::Up].into_iter();
    let face = Face {
        cell: Cell::new(0, 0, 0),
        side: sides.find(|side| kind.goes_on(*side)).unwrap_or(Side::Down),
    };
    let face = level.landing(face, kind);
    let element = Element::new(kind, Facing::East);
    level.set_element(face, Some(element));
    let surfaces = library.element(&level, face, element);
    let overlay = markers(&level, true, &BTreeSet::new());
    let points = surfaces.iter().map(|vertex| vertex.position);
    let points = points.chain(overlay.iter().map(|vertex| vertex.position));
    let (min, max) = points.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(min, max), point| {
        (min.min(point), max.max(point))
    });
    let mut camera = Camera::default();
    if face.side == Side::North {
        // Closer to the front.
        (camera.azimuth, camera.elevation) = (-1.95, 0.35);
    }
    camera.frame(min, max);
    // The corners of the box are usually empty.
    camera.zoom(0.85);
    renderer.picture(PICTURE_SIZE, &camera, &surfaces, &overlay)
}

/// Boxes around everything that belongs to an element, where a click finds it.
fn boxes(level: &Level, face: Face, element: Element) -> Vec<[Vec3; 2]> {
    let mut faces = vec![(face, level.settled(face, element))];
    match element.kind {
        ElementKind::EmancipationGrid => {
            let cells = level.grid(face, element).unwrap_or_default().into_iter();
            let others = cells.filter(|cell| *cell != face.cell);
            faces.extend(others.map(|cell| (Face { cell, ..face }, element)));
        }
        // The cube is where it falls.
        ElementKind::CubeDropper => {
            let kind = ElementKind::Cube;
            faces.push((level.landing(face, kind), Element { kind, ..element }));
        }
        _ => {}
    }
    let boxes = faces.into_iter();
    boxes
        .map(|(face, element)| lti_render::element_box(face, element))
        .collect()
}

/// Point of the level that stands for the place of an element in its block.
fn spot_of(face: Face, element: Element) -> Vec3 {
    let [x, y, z] = element.spot(face).map(|part| part as f32);
    lti_render::center(face) + Vec3::new(x, y, z) / lti_level::BLOCK_SIZE as f32
}

/// Draws what has no model: the player, the portals, the field of the emancipation
/// grids, the beams and the glass of the platforms, the windows, the lamps, and every
/// other element if the models of the game are not available. The elements on the faces of
/// `faulty` are red.
fn markers(level: &Level, has_models: bool, faulty: &BTreeSet<Face>) -> Vec<ColorVertex> {
    // What is over the goo has to come after it.
    let mut vertices = lti_render::goo(&level.goo(), GOO_COLOR);
    for (face, element) in level.elements() {
        let mut parts = marker(level, face, element, has_models);
        if faulty.contains(&face) {
            let [r, g, b, _] = PROBLEM_COLOR;
            for vertex in &mut parts {
                vertex.color = [r, g, b, vertex.color[3]];
            }
            // Panes are drawn in groups, so this one gets a cover.
            if element.kind.is_pane() {
                let corners = lti_render::element_box(face, element);
                parts.extend(lti_render::solid_box(corners, PROBLEM_COLOR));
            }
        }
        vertices.extend(parts);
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

/// Draws the parts of an element that have no model, except for glass and grates.
fn marker(level: &Level, face: Face, element: Element, has_models: bool) -> Vec<ColorVertex> {
    let mut vertices = Vec::new();
    if element.kind == ElementKind::EmancipationGrid {
        let [r, g, b, opacity] = match element.hazard {
            Hazard::Emancipation => GRID_COLOR,
            Hazard::Laser => LASER_COLOR,
            Hazard::Force => FORCE_COLOR,
        };
        // Weaker if it is off when the level starts.
        let share = if level.starts_active(face) { 1.0 } else { 0.3 };
        for cell in level.grid(face, element).unwrap_or_default() {
            let corners = lti_render::element_box(Face { cell, ..face }, element);
            vertices.extend(lti_render::solid_box(corners, [r, g, b, opacity * share]));
        }
        return vertices;
    }
    if element.kind.is_pane() && !element.kind.is_holed() {
        return vertices;
    }
    if element.kind.is_portal() {
        let color = PORTAL_COLORS[usize::from(element.kind == ElementKind::OrangePortal)];
        vertices.extend(lti_render::portal(face, element, color));
        return vertices;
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
    if element.kind == ElementKind::Lift {
        let [_, top] = lti_render::element_box(face, element);
        let glass = inside_frame(top);
        vertices.extend(lti_render::solid_box(glass, GRID_COLOR));
    }
    if let ElementKind::Lift | ElementKind::Panel = element.kind {
        let out = -IVec3::from_array(face.side.normal()).as_vec3();
        let foot = lti_render::center(face);
        let end = foot + out * (f32::from(element.height) - 0.06);
        // Its three sections, from the widest one.
        for (part, radius) in [0.156, 0.125, 0.094].into_iter().enumerate() {
            let [a, b] = [part, part + 1].map(|part| foot.lerp(end, part as f32 / 3.0));
            let half = (Vec3::ONE - out.abs()) * radius;
            let section = [a.min(b) - half, a.max(b) + half];
            vertices.extend(lti_render::solid_box(section, PILLAR_COLOR));
        }
    }
    if element.kind == ElementKind::Goo {
        return lti_render::swimmer(face.cell, SWIMMER_COLORS[0]);
    }
    if matches!(
        element.kind,
        ElementKind::ObservationRoom
            | ElementKind::Entrance
            | ElementKind::Exit
            | ElementKind::WhiteLight
            | ElementKind::OrangeLight
            | ElementKind::HoledConcrete
            | ElementKind::HoledMetal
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
        return vertices;
    }
    let color = if is_player {
        PLAYER_COLOR
    } else {
        ELEMENT_COLOR
    };
    for corners in boxes(level, face, element) {
        vertices.extend(lti_render::solid_box(corners, color));
    }
    if is_player {
        vertices.extend(lti_render::direction(face, element, color));
    }
    vertices
}

/// Takes a box from the units of the engine to blocks.
fn blocks(area: [[i32; 3]; 2]) -> [Vec3; 2] {
    area.map(|corner| IVec3::from_array(corner).as_vec3() / lti_level::BLOCK_SIZE as f32)
}

/// Converts between the vector types of the two libraries.
const fn to_vec2(vector: egui::Vec2) -> Vec2 {
    Vec2::new(vector.x, vector.y)
}

/// Direction of a vector on the floor, in degrees counted from the X axis.
fn angle_of(away: Vec3) -> f32 {
    away.y.atan2(away.x).to_degrees()
}

/// Tells whether two faces are parts of the same flat wall, even with something in
/// between.
fn on_same_plane(a: Face, b: Face) -> bool {
    let along = |cell: Cell| {
        let [x, y, z] = a.side.normal();
        cell.x * x + cell.y * y + cell.z * z
    };
    a.side == b.side && along(a.cell) == along(b.cell)
}

/// Mouse cursor with two arrows along a direction of the window.
fn resize_cursor(direction: egui::Vec2) -> egui::CursorIcon {
    let icons = [
        egui::CursorIcon::ResizeHorizontal,
        egui::CursorIcon::ResizeNwSe,
        egui::CursorIcon::ResizeVertical,
        egui::CursorIcon::ResizeNeSw,
    ];
    // Eighths of a turn, and opposite ones look the same.
    let eighth = (direction.angle() / std::f32::consts::FRAC_PI_4).round() as i32;
    icons[eighth.rem_euclid(4) as usize]
}

/// Point of a segment closest to another point, from 0 at the start to 1 at the end.
fn share_of_segment(point: Pos2, from: Pos2, to: Pos2) -> f32 {
    let along = to - from;
    ((point - from).dot(along) / along.length_sq().max(1e-6)).clamp(0.0, 1.0)
}
