//! Uses the program as a person would, with a simulated mouse and keyboard.
//!
//! Most tests run without a graphics card. The ignored ones need Portal, and
//! run with `cargo test -p lti-app -- --ignored`.

#[cfg(unix)]
use std::time::{Duration, Instant};

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use lti_level::Face;
use lti_render::glam::Vec3;

use super::*;

/// The program running in a test, with its own data folder.
struct Session {
    harness: Harness<'static, App>,
    folder: tempfile::TempDir,
}

/// Starts the program with an empty data folder.
fn start(language: Language) -> Session {
    start_in(tempfile::tempdir().unwrap(), language, false)
}

/// Starts the program with the given data folder.
fn start_in(folder: tempfile::TempDir, language: Language, graphics: bool) -> Session {
    let settings = Settings {
        language: Some(language),
        ..Settings::default()
    };
    settings.save(folder.path()).unwrap();
    let data = folder.path().to_path_buf();
    let mut builder = Harness::builder()
        .with_size([1280.0, 800.0])
        // Short enough for two clicks to count as a double click.
        .with_step_dt(0.02);
    if graphics {
        builder = builder.wgpu();
    }
    let harness = builder.build_eframe(move |cc| {
        let mut app = App::new(cc, Some(data));
        app.launch_game = false;
        app
    });
    let mut session = Session { harness, folder };
    session.frames(3);
    session
}

/// Shorthand for a face.
fn face(x: i32, y: i32, z: i32, side: Side) -> Face {
    Face {
        cell: Cell::new(x, y, z),
        side,
    }
}

impl Session {
    /// Lets the program draw a few times.
    fn frames(&mut self, count: usize) {
        self.harness.run_steps(count);
    }

    /// The program being tested.
    fn app(&self) -> &App {
        self.harness.state()
    }

    /// The open level.
    fn level(&self) -> &Level {
        self.app().document.level()
    }

    /// Place of a point of the level in the window.
    fn at(&self, point: Vec3) -> egui::Pos2 {
        self.app().viewport.locate(point).unwrap()
    }

    /// Place of the middle of a face in the window.
    fn on(&self, face: Face) -> egui::Pos2 {
        self.at(lti_render::center(face))
    }

    /// Presses or releases a mouse button.
    fn press(&mut self, pos: egui::Pos2, pressed: bool, modifiers: Modifiers) {
        self.harness.event_modifiers(
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers,
            },
            modifiers,
        );
        self.frames(1);
    }

    /// Clicks a point of the window.
    fn click(&mut self, pos: egui::Pos2, modifiers: Modifiers) {
        self.harness.hover_at(pos);
        self.frames(1);
        self.press(pos, true, modifiers);
        self.press(pos, false, modifiers);
    }

    /// Drags from one point of the window to another, in small movements.
    fn drag(&mut self, from: egui::Pos2, to: egui::Pos2) {
        self.drag_with(from, to, Modifiers::NONE);
    }

    /// The same, with keys down.
    fn drag_with(&mut self, from: egui::Pos2, to: egui::Pos2, modifiers: Modifiers) {
        self.harness.hover_at(from);
        self.frames(1);
        self.press(from, true, modifiers);
        for step in 1..=10u8 {
            self.harness.hover_at(from.lerp(to, f32::from(step) / 10.0));
            self.frames(1);
        }
        self.press(to, false, modifiers);
        self.frames(1);
    }

    /// Presses a key.
    fn key(&mut self, modifiers: Modifiers, key: Key) {
        self.harness.key_press_modifiers(modifiers, key);
        self.frames(2);
    }

    /// Clicks a button or menu item.
    fn button(&mut self, label: &str) {
        // The palette is longer than the window.
        self.harness.get_by_label(label).scroll_to_me();
        self.frames(3);
        self.harness.get_by_label(label).click();
        self.frames(3);
    }

    /// Clicks an option of an open menu, not what has the same name in the panels.
    fn option(&mut self, label: &str) {
        let between = |x: f32| (200.0..1010.0).contains(&x);
        let found: Vec<_> = self.harness.query_all_by_label(label).collect();
        let mut options = found.iter();
        let option = options.find(|node| between(node.rect().center().x));
        option.unwrap().click();
        self.frames(3);
    }

    /// Clicks an element with the other mouse button.
    fn open_menu(&mut self, place: Face) {
        let pos = self.on(place);
        self.harness.hover_at(pos);
        for pressed in [true, false] {
            self.harness.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            self.frames(1);
        }
        self.frames(2);
    }

    /// Drags an element from the palette to a face.
    fn bring(&mut self, label: &str, to: Face) {
        let from = self.harness.get_by_label(label).rect().center();
        self.drag(from, self.on(to));
        self.frames(1);
    }

    /// Puts a cube on the floor, by taking away the dropper over it.
    fn bring_cube(&mut self, to: Face) {
        self.bring("Cube dropper", to);
        self.open_menu(to);
        self.option("Dropper enabled");
        assert_eq!(self.kind(to), Some(ElementKind::Cube));
        self.key(Modifiers::NONE, Key::Escape);
    }

    /// Connects two elements with the mouse.
    fn connect(&mut self, from: Face, to: Face) {
        self.click(self.on(from), Modifiers::NONE);
        self.key(Modifiers::NONE, Key::K);
        self.click(self.on(to), Modifiers::NONE);
    }

    /// Adds a cube, a dropper, a button that opens the exit, and a pedestal to
    /// the initial room.
    fn build_chamber(&mut self) {
        self.bring_cube(face(1, 4, 0, Side::Down));
        self.bring("Floor button", face(4, 4, 0, Side::Down));
        self.bring("Pedestal: blue portal", face(4, 1, 0, Side::Down));
        self.connect(face(4, 4, 0, Side::Down), face(3, 5, 0, Side::North));
        // Rises to the ceiling, which cannot be seen from above. The last one,
        // because it hides the exit.
        self.bring("Cube dropper", face(2, 3, 0, Side::Down));
    }

    /// Kind of the element of a face.
    fn kind(&self, face: Face) -> Option<ElementKind> {
        self.level().element(face).map(|element| element.kind)
    }

    /// Turns the initial room into an L, using nothing but the mouse.
    fn build_l_shape(&mut self) {
        let corner = face(5, 0, 0, Side::East);
        let opposite = face(5, 2, 2, Side::East);
        self.drag(self.on(corner), self.on(opposite));
        assert_eq!(self.app().viewport.selection().len(), 9);

        // Grabs the border of the selection and takes it four blocks further.
        let grabbed = Vec3::new(6.0, 3.0, 1.5);
        self.drag(self.at(grabbed), self.at(grabbed + Vec3::X * 4.0));
    }
}

#[test]
fn an_l_shaped_room_can_be_built_with_the_mouse() {
    let mut session = start(Language::English);
    session.build_l_shape();
    let level = session.level();
    assert_eq!(level.open_cells().len(), 6 * 6 * 3 + 4 * 3 * 3);
    assert!(level.is_open(Cell::new(9, 0, 0)));
    assert!(!level.is_open(Cell::new(6, 3, 0)));
    assert_eq!(level.validate(), []);
    assert!(lti_vmf::export(level).is_ok());

    // One undo reverts the whole drag, and not only its last block.
    session.key(Modifiers::COMMAND, Key::Z);
    assert_eq!(session.level().open_cells().len(), 6 * 6 * 3);
    assert!(!session.app().document.can_undo());
}

#[test]
fn clicks_select_and_keys_edit() {
    let mut session = start(Language::English);
    let first = face(5, 2, 1, Side::East);
    let second = face(5, 4, 1, Side::East);
    session.click(session.on(first), Modifiers::NONE);
    session.click(session.on(second), Modifiers::COMMAND);
    assert_eq!(*session.app().viewport.selection(), [first, second].into());

    session.key(Modifiers::NONE, Key::P);
    assert_eq!(session.level().surface(first), Surface::NoPortal);
    assert_eq!(session.level().surface(second), Surface::NoPortal);
    session.button("Accepts portals");
    assert_eq!(session.level().painted_faces().count(), 0);

    session.key(Modifiers::NONE, Key::Minus);
    assert!(session.level().is_open(Cell::new(6, 2, 1)));
    session.key(Modifiers::NONE, Key::Plus);
    assert_eq!(session.level().open_cells().len(), 6 * 6 * 3);

    // Each face on its own.
    session.click(session.on(second), Modifiers::NONE);
    session.key(Modifiers::NONE, Key::P);
    session.click(session.on(first), Modifiers::COMMAND);
    session.key(Modifiers::NONE, Key::O);
    assert_eq!(session.level().surface(first), Surface::NoPortal);
    assert_eq!(session.level().surface(second), Surface::Portal);

    session.click(session.on(second), Modifiers::COMMAND);
    assert_eq!(*session.app().viewport.selection(), [first].into());
    session.key(Modifiers::NONE, Key::Escape);
    assert!(session.app().viewport.selection().is_empty());
}

#[test]
fn double_click_selects_the_wall() {
    let mut session = start(Language::English);
    let pos = session.on(face(3, 5, 1, Side::North));
    session.harness.hover_at(pos);
    // Quick enough to count as a double click.
    for pressed in [true, false, true, false] {
        session.harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    session.frames(1);
    assert_eq!(session.app().viewport.selection().len(), 6 * 3);
}

#[test]
fn escape_cancels_a_drag() {
    let mut session = start(Language::English);
    let grabbed = face(5, 1, 1, Side::East);
    session.click(session.on(grabbed), Modifiers::NONE);
    let border = Vec3::new(6.0, 2.0, 1.5);
    let from = session.at(border);
    let to = session.at(border + Vec3::X * 2.0);
    session.press(from, true, Modifiers::NONE);
    session.harness.hover_at(to);
    session.frames(2);
    session.key(Modifiers::NONE, Key::Escape);
    session.press(to, false, Modifiers::NONE);
    assert_eq!(session.level().open_cells().len(), 6 * 6 * 3);
    assert_eq!(*session.app().viewport.selection(), [grabbed].into());
    assert!(!session.app().document.is_modified());
}

#[test]
fn a_drag_over_two_walls_selects_a_volume() {
    let mut session = start(Language::English);
    let [wall, floor] = [face(5, 4, 1, Side::East), face(3, 3, 0, Side::Down)];
    session.drag(session.on(wall), session.on(floor));
    let volume = |session: &Session| session.app().viewport.volume();
    assert_eq!(volume(&session), Some([wall.cell, floor.cell]));
    assert!(session.app().viewport.selection().contains(&wall));
    session.key(Modifiers::NONE, Key::Plus);
    assert_eq!(session.level().open_cells().len(), 6 * 6 * 3 - 3 * 2 * 2);
    session.key(Modifiers::NONE, Key::Minus);
    assert_eq!(session.level().open_cells().len(), 6 * 6 * 3);

    // The corner on the floor follows the mouse, and the other one stays.
    let corner = session.at(Vec3::new(3.0, 3.0, 0.0));
    session.drag(corner, session.on(face(2, 1, 0, Side::Down)));
    assert_eq!(volume(&session), Some([wall.cell, Cell::new(2, 1, 0)]));
    session.key(Modifiers::NONE, Key::Escape);
    assert_eq!(volume(&session), None);
}

#[test]
fn the_space_bar_moves_the_selection_from_anywhere() {
    let mut session = start(Language::English);
    let wall = face(5, 1, 1, Side::East);
    session.click(session.on(wall), Modifiers::NONE);
    let from = session.on(wall);
    let to = session.at(lti_render::center(wall) + Vec3::X * 2.0);
    let space = |pressed| egui::Event::Key {
        key: Key::Space,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    session.harness.event(space(true));
    session.drag(from, to);
    session.harness.event(space(false));
    assert_eq!(session.level().open_cells().len(), 6 * 6 * 3 + 2);
}

#[test]
fn elements_with_a_problem_are_red() {
    let mut session = start(Language::English);
    let button = face(4, 4, 0, Side::Down);
    session.bring("Floor button", button);
    assert_eq!(
        session.app().viewport.faulty(session.level()),
        [button].into()
    );
    session.connect(button, face(3, 5, 0, Side::North));
    assert!(session.app().viewport.faulty(session.level()).is_empty());
    session.key(Modifiers::NONE, Key::Escape);
    let cube = face(1, 4, 0, Side::Down);
    session.bring_cube(cube);

    // It turns red over the cube, where it does not fit, until it is let go.
    let [from, to] = [button, cube].map(|place| session.on(place));
    session.harness.hover_at(from);
    session.frames(1);
    session.press(from, true, Modifiers::NONE);
    for share in [0.5, 1.0] {
        session.harness.hover_at(from.lerp(to, share));
        session.frames(1);
    }
    assert_eq!(
        session.app().viewport.faulty(session.level()),
        [button].into()
    );
    session.press(to, false, Modifiers::NONE);
    session.frames(1);
    assert!(session.app().viewport.faulty(session.level()).is_empty());
}

#[test]
fn toxic_goo_shows_what_it_fills_while_it_is_dragged() {
    let mut session = start(Language::English);
    let button = face(4, 4, 0, Side::Down);
    session.bring("Floor button", button);
    let from = session.harness.get_by_label("Toxic goo").rect().center();
    let to = session.on(face(1, 5, 0, Side::North));
    session.harness.hover_at(from);
    session.frames(1);
    session.press(from, true, Modifiers::NONE);
    for share in [0.5, 1.0] {
        session.harness.hover_at(from.lerp(to, share));
        session.frames(1);
    }
    let poured = session.app().viewport.pouring.as_ref().unwrap();
    assert_eq!(poured.goo().len(), 6 * 6);
    assert!(session.app().viewport.faulty(poured).contains(&button));
    assert!(session.level().goo().is_empty());

    session.press(to, false, Modifiers::NONE);
    session.frames(1);
    assert!(session.app().viewport.pouring.is_none());
    assert_eq!(session.level().goo().len(), 6 * 6);
}

#[test]
fn camera_keys_turn_and_slide_the_view() {
    let mut session = start(Language::English);
    let corner = Vec3::new(6.0, 6.0, 0.0);
    for key in [Key::Q, Key::R, Key::W, Key::A] {
        let before = session.at(corner);
        session.harness.key_down(key);
        session.frames(5);
        session.harness.key_up(key);
        session.frames(40);
        assert!(session.at(corner).distance(before) > 5.0, "{key:?}");
        // Stands still after the glide.
        let after = session.at(corner);
        session.frames(1);
        assert_eq!(session.at(corner), after);
    }
    // The middle button slides the view too: every point follows the mouse alike.
    let points = [corner, Vec3::ZERO];
    let before = points.map(|point| session.at(point));
    let start = session.on(face(3, 3, 0, Side::Down));
    let end = start + egui::vec2(60.0, 0.0);
    for (pos, pressed) in [(start, true), (end, false)] {
        session.harness.hover_at(pos);
        session.frames(1);
        session.harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Middle,
            pressed,
            modifiers: Modifiers::NONE,
        });
        session.frames(40);
    }
    for (point, before) in points.into_iter().zip(before) {
        let moved = session.at(point) - before;
        assert!(moved.x > 40.0 && moved.y.abs() < 5.0, "{moved:?}");
    }
    let moved = session.at(corner);
    session.key(Modifiers::NONE, Key::Home);
    assert!(session.at(corner).distance(moved) > 5.0);
}

#[test]
fn elements_are_dragged_from_the_palette_and_moved() {
    let mut session = start(Language::English);
    session.build_chamber();
    let [cube, button] = [face(1, 4, 0, Side::Down), face(4, 4, 0, Side::Down)];
    assert_eq!(session.kind(cube), Some(ElementKind::Cube));
    assert_eq!(session.kind(button), Some(ElementKind::FloorButton));
    let ceiling = face(2, 3, 2, Side::Up);
    assert_eq!(session.kind(ceiling), Some(ElementKind::CubeDropper));
    assert_eq!(session.level().validate(), []);

    // Moving to a free face works, and to a busy one does not.
    let free = face(3, 1, 0, Side::Down);
    session.drag(session.on(cube), session.on(free));
    assert_eq!(session.kind(cube), None);
    assert_eq!(session.kind(free), Some(ElementKind::Cube));
    session.drag(session.on(free), session.on(button));
    assert_eq!(session.kind(free), Some(ElementKind::Cube));
    assert_eq!(session.kind(button), Some(ElementKind::FloorButton));

    session.key(Modifiers::COMMAND, Key::Z);
    assert_eq!(session.kind(cube), Some(ElementKind::Cube));

    // Ctrl leaves the first one where it was.
    session.drag_with(session.on(cube), session.on(free), Modifiers::COMMAND);
    assert_eq!(
        [cube, free].map(|f| session.kind(f)),
        [Some(ElementKind::Cube); 2]
    );
}

#[test]
fn buttons_are_connected_with_the_mouse() {
    let mut session = start(Language::English);
    let [first, second] = [face(4, 4, 0, Side::Down), face(1, 1, 0, Side::Down)];
    let exit = face(3, 5, 0, Side::North);
    session.bring("Floor button", first);
    session.bring("Floor button", second);
    session.connect(first, exit);
    let unconnected = Problem::Unconnected(second, ElementKind::FloorButton);
    assert_eq!(session.app().problems, [unconnected]);

    // From the door to the button works as well, and Esc gives up.
    session.click(session.on(exit), Modifiers::NONE);
    session.key(Modifiers::NONE, Key::K);
    session.key(Modifiers::NONE, Key::Escape);
    session.click(session.on(second), Modifiers::NONE);
    assert_eq!(session.level().connected(exit).count(), 1);
    session.connect(exit, second);
    assert_eq!(session.app().problems, []);
    assert_eq!(session.level().connected(exit).count(), 2);

    // The same again disconnects, and can be undone.
    session.connect(first, exit);
    assert_eq!(
        session.level().connected(exit).collect::<Vec<_>>(),
        [second]
    );
    session.key(Modifiers::COMMAND, Key::Z);
    assert_eq!(session.level().connected(exit).count(), 2);
}

#[test]
fn the_time_of_a_pedestal_button_is_chosen_in_the_panel() {
    let mut session = start(Language::English);
    let place = face(4, 4, 0, Side::Down);
    session.bring("Pedestal button", place);
    session.click(session.on(place), Modifiers::NONE);
    session.button("Time it stays down");
    session.button("10 seconds");
    assert_eq!(session.level().element(place).unwrap().seconds, 10);
    session.key(Modifiers::COMMAND, Key::Z);
    assert_eq!(session.level().element(place).unwrap().seconds, 0);
}

#[test]
fn a_pillar_becomes_a_panel_on_any_surface() {
    let mut session = start(Language::English);
    for place in [face(4, 4, 0, Side::Down), face(1, 5, 1, Side::North)] {
        session.click(session.on(place), Modifiers::NONE);
        session.button("Moving panel or pillar");
        assert_eq!(session.kind(place), Some(ElementKind::Pillar));
        session.click(session.on(face(1, 1, 0, Side::Down)), Modifiers::NONE);
        session.open_menu(place);
        session.option("Panel");
        assert_eq!(session.kind(place), Some(ElementKind::Panel));
        session.key(Modifiers::NONE, Key::Escape);
    }
    let level = session.level();
    assert!(level.can_place(face(2, 1, 2, Side::Up), ElementKind::Pillar, None));
}

#[test]
fn a_dropper_has_the_options_of_its_cube() {
    let mut session = start(Language::English);
    let [button, floor] = [face(4, 2, 0, Side::Down), face(1, 3, 0, Side::Down)];
    let ceiling = face(1, 3, 2, Side::Up);
    session.bring("Floor button", button);
    session.bring("Cube dropper", floor);
    session.connect(button, floor);
    assert!(session.level().buttons(ceiling).eq([button]));
    // The cube on the floor stands for it.
    session.open_menu(floor);
    session.option("Cube type");
    session.option("Sphere");
    session.option("Drop the first cube when the player enters");
    session.option("Replace the cube automatically");
    let dropper = session.level().element(ceiling).unwrap();
    assert_eq!(dropper.cube, CubeType::Sphere);
    assert!(!session.level().starts_active(ceiling) && !dropper.respawn);
    session.option("Dropper enabled");
    let cube = session.level().element(floor).unwrap();
    assert_eq!((cube.kind, cube.cube), (ElementKind::Cube, dropper.cube));
    assert_eq!(session.level().element(ceiling), None);
    assert_eq!(session.level().connections().count(), 0);
    // It is still selected, and gets the same dropper back.
    session.option("Dropper enabled");
    assert_eq!(session.level().element(ceiling), Some(dropper));
}

#[test]
fn light_mode_is_remembered() {
    let mut session = start(Language::English);
    assert!(session.app().ctx.global_style().visuals.dark_mode);
    session.button("Settings");
    session.button("Light mode");
    assert!(!session.app().ctx.global_style().visuals.dark_mode);
    assert!(Settings::load(session.folder.path()).light);
}

#[test]
fn the_color_of_a_lamp_is_chosen_with_the_other_mouse_button() {
    let mut session = start(Language::English);
    let place = face(1, 5, 1, Side::North);
    session.click(session.on(place), Modifiers::NONE);
    session.button("Light hole");
    let kind = |session: &Session| session.level().element(place).unwrap().kind;
    assert_eq!(kind(&session), ElementKind::WhiteLight);
    session.open_menu(place);
    session.button("Orange light");
    assert_eq!(kind(&session), ElementKind::OrangeLight);
}

#[test]
fn windows_have_three_sizes() {
    let mut session = start(Language::English);
    let place = face(1, 5, 1, Side::North);
    session.click(session.on(place), Modifiers::NONE);
    session.button("Observation room");
    let size = |session: &Session| session.level().element(place).unwrap().height;
    assert_eq!(size(&session), 1);
    for (label, blocks) in [("Two blocks", 2), ("Less than one block", 0)] {
        session.click(session.on(face(1, 1, 0, Side::Down)), Modifiers::NONE);
        session.open_menu(place);
        session.button(label);
        assert_eq!(size(&session), blocks);
        assert_eq!(session.app().problems, []);
    }
}

#[test]
fn an_angled_panel_becomes_a_ramp() {
    let mut session = start(Language::English);
    let [button, place] = [1, 4].map(|x| face(x, 4, 0, Side::Down));
    session.bring("Floor button", button);
    session.bring("Angled panel", place);
    session.connect(button, place);
    assert_eq!(session.level().connections().count(), 1);
    session.click(session.on(face(1, 1, 0, Side::Down)), Modifiers::NONE);
    session.open_menu(place);
    session.button("Ramp");
    let kind = |session: &Session| session.level().element(place).unwrap().kind;
    assert_eq!(kind(&session), ElementKind::Ramp);
    // Nothing moves it any more.
    assert_eq!(session.level().connections().count(), 0);
    session.key(Modifiers::COMMAND, Key::Z);
    assert_eq!(kind(&session), ElementKind::AngledPanel);
    assert_eq!(session.level().connections().count(), 1);
}

#[test]
fn elements_are_placed_turned_copied_and_deleted() {
    let mut session = start(Language::English);
    let [first, second] = [face(4, 4, 0, Side::Down), face(4, 1, 0, Side::Down)];
    session.bring_cube(first);
    session.click(session.on(first), Modifiers::NONE);
    session.key(Modifiers::COMMAND, Key::R);
    let element = session.level().element(first).unwrap();
    assert_eq!(element.kind, ElementKind::Cube);
    assert_eq!(element.facing, Facing::North);

    session.harness.event(egui::Event::Copy);
    session.frames(1);
    let copied = session.harness.output().platform_output.commands.iter();
    let copied = copied.clone().find_map(|command| match command {
        egui::OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    });
    session.click(session.on(second), Modifiers::NONE);
    session.harness.event(egui::Event::Paste(copied.unwrap()));
    session.frames(1);
    assert_eq!(session.level().element(second), Some(element));

    session.key(Modifiers::NONE, Key::Delete);
    assert_eq!(session.kind(second), None);
    assert_eq!(session.kind(first), Some(ElementKind::Cube));

    // A door needs a corridor, which must be explained.
    session.click(session.on(face(5, 0, 0, Side::East)), Modifiers::NONE);
    let before = session.level().clone();
    session.button("Door");
    assert_eq!(*session.level(), before);
    assert!(session.app().notice.is_some());

    session.button("Blue portal only");
    assert_eq!(session.level().starting_gun, StartingGun::Blue);

    let list = egui::accesskit::Role::ComboBox;
    let node = session.harness.get_by_role_and_label(list, "Music");
    node.scroll_to_me();
    session.frames(3);
    let node = session.harness.get_by_role_and_label(list, "Music");
    node.click();
    session.frames(3);
    session.button("Still Alive");
    assert_eq!(session.level().music, Some(Song::StillAlive));
}

#[test]
fn unsaved_changes_are_never_lost_silently() {
    let mut session = start(Language::English);
    session.click(session.on(face(5, 1, 1, Side::East)), Modifiers::NONE);
    session.key(Modifiers::NONE, Key::Plus);
    let cells = session.level().open_cells().len();

    session.key(Modifiers::COMMAND, Key::N);
    session.button("Cancel");
    assert_eq!(session.level().open_cells().len(), cells);

    // Saved without the extension, which must be added.
    let path = session.folder.path().join("my level");
    session.harness.state_mut().save_to(path);
    let saved = session.folder.path().join("my level.lti.json");
    assert_eq!(Level::load(&saved).unwrap(), *session.level());

    // Nothing to lose anymore, so there is no question.
    session.key(Modifiers::COMMAND, Key::N);
    assert_eq!(session.level().open_cells().len(), 6 * 6 * 3);

    session.harness.state_mut().open(saved);
    session.frames(1);
    assert_eq!(session.level().open_cells().len(), cells);
}

#[test]
fn work_is_recovered_after_a_crash() {
    let folder = tempfile::tempdir().unwrap();
    let copies = folder.path().join("autosave");
    std::fs::create_dir_all(&copies).unwrap();
    // What a crash leaves: a copy, and a lock file nobody holds.
    let lost = Level::room("Lost work", [2, 2, 2]);
    lost.save(&copies.join("1-1.lti.json")).unwrap();
    std::fs::write(copies.join("1-1.lock"), "/levels/lost.lti.json").unwrap();

    let mut session = start_in(folder, Language::English, false);
    session.button("Recover");
    assert_eq!(*session.level(), lost);
    assert!(session.app().document.is_modified());
    let project = Path::new("/levels/lost.lti.json");
    assert_eq!(session.app().project.as_deref(), Some(project));
    assert!(!copies.join("1-1.lock").exists());
}

#[test]
fn every_language_can_be_displayed() {
    for language in Language::ALL {
        let mut session = start(language);
        // The test fails if a letter is missing in the fonts.
        let title = session.app().texts.get("panel-problems");
        session.harness.get_by_label(&title);
        session.harness.state_mut().run(Action::Language(language));
        session.frames(1);
        assert_eq!(
            Settings::load(session.folder.path()).language,
            Some(language)
        );
    }
}

#[test]
fn file_names_are_safe() {
    assert_eq!(file_name("Câmara 01"), "Câmara 01.lti.json");
    assert_eq!(file_name("a/b:c"), "a_b_c.lti.json");
    let added = |name: &str| with_extension(name.into());
    assert_eq!(added("a/b.lti.json"), Path::new("a/b.lti.json"));
    assert_eq!(added("a/b.json"), Path::new("a/b.lti.json"));
    assert_eq!(added("a/b 1.5"), Path::new("a/b 1.5.lti.json"));
}

/// Folder for the pictures of the ignored tests.
fn pictures() -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/pictures");
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
#[ignore = "needs a graphics card"]
fn pictures_of_the_window() {
    for language in Language::ALL {
        let mut session = start_in(tempfile::tempdir().unwrap(), language, true);
        // Metal on part of a wall and of the floor, to see both materials.
        for (from, to, side) in [
            ((0, 5, 0), (3, 5, 2), Side::North),
            ((0, 4, 0), (3, 5, 0), Side::Down),
        ] {
            let [from, to] = [from, to].map(|(x, y, z)| session.on(face(x, y, z, side)));
            session.drag(from, to);
            session.key(Modifiers::NONE, Key::P);
        }
        session.build_l_shape();
        // The names in the palette change with the language.
        for (kind, face) in [
            (ElementKind::Turret, face(1, 1, 0, Side::Down)),
            (ElementKind::FloorButton, face(4, 4, 0, Side::Down)),
            (ElementKind::FloorButton, face(1, 2, 0, Side::Down)),
            (ElementKind::CubeDropper, face(3, 3, 0, Side::Down)),
            (ElementKind::FullGunPedestal, face(7, 1, 0, Side::Down)),
        ] {
            let label = session.app().texts.get(messages::element(kind));
            session.bring(&label, face);
        }
        session.key(Modifiers::NONE, Key::Escape);
        let exit = face(3, 5, 0, Side::North);
        for button in [face(4, 4, 0, Side::Down), face(1, 2, 0, Side::Down)] {
            session.connect(button, exit);
        }
        session.frames(2);
        let image = session.harness.render().unwrap();
        image
            .save(pictures().join(format!("window-{}.png", language.code())))
            .unwrap();
    }
}

#[test]
#[ignore = "needs a graphics card"]
fn pictures_for_the_bonus_maps() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut session = start_in(tempfile::tempdir().unwrap(), Language::English, true);
    for name in ["elements", "connections", "toxic-goo"] {
        let file = examples.join(name).with_extension("lti.json");
        session.harness.state_mut().open(file);
        session.frames(1);
        let app = session.app();
        let [width, height] = bonus::PICTURE_SIZE;
        let pixels = app.viewport.photo(app.document.level(), [width, height]);
        let picture = image::RgbaImage::from_raw(width, height, pixels.unwrap()).unwrap();
        // The corners show what is behind the level, and the middle something else.
        assert_ne!(
            picture.get_pixel(0, 0),
            picture.get_pixel(width / 2, height / 2)
        );
        let file = pictures().join(format!("bonus-{name}.png"));
        picture.save(file).unwrap();
    }
}

/// Copy of the Portal folder made of links to the real files, except for the
/// maps folder, so the test does not touch the game.
#[cfg(unix)]
fn linked_portal(root: &Path) {
    use std::os::unix::fs::symlink;
    let real = PortalInstall::detect().unwrap();
    std::fs::create_dir_all(root.join("portal/maps")).unwrap();
    for (from, to) in [
        (real.root().to_path_buf(), root.to_path_buf()),
        (real.game_dir(), root.join("portal")),
    ] {
        for entry in std::fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let link = to.join(entry.file_name());
            if !link.exists() {
                symlink(entry.path(), link).unwrap();
            }
        }
    }
}

#[test]
#[cfg(unix)]
#[ignore = "needs Portal"]
fn chambers_are_played_and_exported() {
    /// Waits for the end of a compilation without warnings.
    fn finish(session: &mut Session) {
        let started = Instant::now();
        loop {
            session.frames(1);
            let job = session.app().job.as_ref().unwrap();
            if let Some(result) = job.result() {
                // Any leak would be an error, and a missing texture a warning.
                assert_eq!(result.as_ref().unwrap(), &[]);
                break;
            }
            assert!(started.elapsed() < Duration::from_secs(180));
            std::thread::sleep(Duration::from_millis(50));
        }
        // The dialog takes a moment to settle at its new size.
        session.frames(10);
    }
    let portal = tempfile::tempdir().unwrap();
    linked_portal(portal.path());
    let folder = tempfile::tempdir().unwrap();
    let mut session = start_in(folder, Language::English, true);
    session.build_l_shape();
    session.build_chamber();
    session.harness.state_mut().install = PortalInstall::at(portal.path());
    session.button("Play");
    // Before the window of the game, whose images flash.
    session.frames(5);
    session.harness.get_by_label("Epilepsy warning");
    let picture = session.harness.render().unwrap();
    picture.save(pictures().join("compiling.png")).unwrap();
    finish(&mut session);
    assert!(session.harness.query_by_label("Epilepsy warning").is_none());
    let maps = portal.path().join("portal/maps");
    assert!(maps.join("lti_untitled.bsp").is_file());
    session.harness.get_by_label("map lti_untitled");
    session.button("Close");
    assert!(session.app().job.is_none());

    assert!(!maps.join("lti_untitled.bns").exists());
    let package = pictures().join("chamber.bmz");
    session.harness.state_mut().build(Some(package.clone()));
    finish(&mut session);
    assert!(maps.join("lti_untitled.bns").is_file());
    assert!(maps.join("lti_untitled.tga").is_file());
    assert!(package.is_file());
    session.harness.get_by_label(package.to_str().unwrap());
    let picture = session.harness.render().unwrap();
    picture.save(pictures().join("export.png")).unwrap();
}

#[test]
fn an_element_goes_on_every_selected_face() {
    let mut session = start(Language::English);
    let floor = [face(4, 4, 0, Side::Down), face(4, 1, 0, Side::Down)];
    session.click(session.on(floor[0]), Modifiers::NONE);
    session.click(session.on(floor[1]), Modifiers::COMMAND);
    session.button("Toxic goo");
    assert_eq!(
        floor.map(|face| session.kind(face)),
        [Some(ElementKind::Goo); 2]
    );

    session.key(Modifiers::COMMAND, Key::Z);
    assert_eq!(floor.map(|face| session.kind(face)), [None; 2]);
}

#[test]
fn the_slider_turns_a_turret() {
    let mut session = start(Language::English);
    let floor = face(3, 2, 0, Side::Down);
    session.click(session.on(floor), Modifiers::NONE);
    session.button("Turret");
    let yaw = |session: &Session| session.level().element(floor).unwrap().yaw();
    assert_eq!(yaw(&session), 0);
    let around = |session: &Session, degrees: f32| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        session.at(lti_render::center(floor) + Vec3::new(cos, sin, 0.0) * 0.675)
    };
    // One click on the turret is enough to show it, ahead of the turret.
    session.click(session.on(face(5, 4, 0, Side::Down)), Modifiers::NONE);
    session.click(session.on(floor), Modifiers::NONE);
    let [ahead, there] = [0.0, 118.0].map(|degrees| around(&session, degrees));
    session.drag(ahead, there);
    // In steps of 10 degrees, or 45 with Shift.
    assert_eq!(yaw(&session), 120);
    let [ahead, there] = [120.0, 150.0].map(|degrees| around(&session, degrees));
    session.drag_with(ahead, there, Modifiers::SHIFT);
    assert_eq!(yaw(&session), 135);
    // A click on it changes nothing, although it is over the next block.
    session.click(around(&session, 135.0), Modifiers::NONE);
    assert_eq!(*session.app().viewport.selection(), [floor].into());
    assert_eq!(yaw(&session), 135);
    // Ctrl + R still turns it, and all of a drag is one step back.
    session.key(Modifiers::COMMAND, Key::R);
    assert_eq!(yaw(&session), 225);
    for before in [135, 120, 0] {
        session.key(Modifiers::COMMAND, Key::Z);
        assert_eq!(yaw(&session), before);
    }
}

#[test]
fn a_wheel_turns_the_other_elements() {
    let mut session = start(Language::English);
    // On the floor and on a wall, where the edges are up, down and to the sides. What goes
    // up is held by its lower end.
    for (label, place, held) in [
        ("Floor button", face(3, 2, 0, Side::Down), 1.0),
        ("Angled panel", face(1, 5, 1, Side::North), -1.0),
    ] {
        session.click(session.on(place), Modifiers::NONE);
        session.button(label);
        let edge = |session: &Session| session.level().element(place).unwrap().edge(place);
        let part = |session: &Session, side: Side| {
            let edge = Vec3::from_array(side.normal().map(|part| part as f32));
            session.at(lti_render::center(place) + edge * held * 0.4)
        };
        // With a click on another part.
        let first = edge(&session);
        session.click(part(&session, first.opposite()), Modifiers::NONE);
        assert_eq!(edge(&session), first.opposite(), "{label}");
        assert_eq!(*session.app().viewport.selection(), [place].into());
        // With a drag, which is one step back.
        let next = Element::new(ElementKind::Glass, Facing::North).edge(place);
        let [from, to] = [first.opposite(), next].map(|side| part(&session, side));
        session.drag(from, to);
        assert_eq!(edge(&session), next, "{label}");
        session.key(Modifiers::COMMAND, Key::Z);
        assert_eq!(edge(&session), first.opposite(), "{label}");
    }
}

#[test]
fn glass_grows_with_the_arrows_of_its_edges() {
    let mut session = start(Language::English);
    let floor = face(3, 2, 0, Side::Down);
    session.click(session.on(floor), Modifiers::NONE);
    session.button("Glass");
    let glass = |session: &Session| session.level().element(floor).unwrap();
    assert_eq!((glass(&session).height, glass(&session).sides), (1, [0; 2]));
    // At the east edge of its block, so it gets longer to the north and to the south.
    let top = Vec3::new(3.98, 2.5, 1.0);
    session.drag(session.at(top), session.at(top + Vec3::Z));
    assert_eq!(glass(&session).height, 2);
    for (from, to) in [((3.0, 1.0), 5.0), ((2.0, 1.0), 1.0)] {
        let (y, z) = from;
        // The middle of its edge.
        let edge = |y: f32| Vec3::new(3.98, y, z);
        session.drag(session.at(edge(y)), session.at(edge(to)));
    }
    assert_eq!(glass(&session).sides, [2, 1]);
    session.key(Modifiers::COMMAND, Key::Z);
    assert_eq!(glass(&session).sides, [2, 0]);
}

#[test]
fn the_diamond_lays_a_portal_on_a_wall() {
    let mut session = start(Language::English);
    let wall = face(3, 5, 1, Side::North);
    session.bring("Fixed portal: blue", wall);
    session.click(session.on(wall), Modifiers::NONE);
    let portal = |session: &Session| session.level().element(wall).unwrap();
    assert_eq!(portal(&session).top(wall), Side::Up);
    let point = |session: &Session, spot: [i32; 3]| {
        let away = Vec3::from_array(spot.map(|part| part as f32)) / 128.0;
        session.at(lti_render::center(wall) + away)
    };
    let from = point(&session, portal(&session).spot(wall));
    session.drag(from, point(&session, [0, 0, -48]));
    assert_eq!(portal(&session).shift(wall), [0, 0, -24]);
    assert!(![Side::Up, Side::Down].contains(&portal(&session).top(wall)));
}

#[test]
fn the_menu_of_an_element_stays_open_for_its_options() {
    let mut session = start(Language::English);
    let [button, door] = [face(1, 2, 0, Side::Down), face(4, 2, 0, Side::Down)];
    session.bring("Pedestal button", button);
    session.bring("Angled panel", door);
    let element = |session: &Session, face| session.level().element(face).unwrap();
    session.click(session.on(face(1, 5, 1, Side::North)), Modifiers::NONE);
    session.open_menu(door);
    session.option("Start extended");
    assert_eq!(element(&session, door).active, Some(false));
    // Nothing raises it now.
    assert!(session.level().is_idle(door));
    let warning = "Connection missing: nothing activates it.";
    assert_eq!(session.harness.query_all_by_label(warning).count(), 2);
    session.option("Slope");
    session.option("60°");
    assert_eq!(element(&session, door).tilt, 60);
    session.option("Portals allowed");
    assert_eq!(session.level().surface(door), Surface::NoPortal);
    session.option("Start extended");
    assert_eq!(element(&session, door).active, Some(true));

    session.key(Modifiers::NONE, Key::Escape);
    session.connect(button, door);
    session.click(session.on(face(1, 5, 1, Side::North)), Modifiers::NONE);
    session.open_menu(button);
    // One second at a time, with forever before the first one and after the last one.
    assert_eq!(element(&session, button).seconds, 0);
    for (arrow, seconds) in [("+", 1), ("+", 2), ("−", 1), ("−", 0), ("−", 60), ("+", 0)] {
        session.option(arrow);
        assert_eq!(element(&session, button).seconds, seconds);
    }
    session.option("Connection visibility");
    session.option("None");
    assert_eq!(element(&session, button).trace, Trace::Hidden);
    session.option("Delete element");
    assert_eq!(session.level().element(button), None);
}

#[test]
fn the_ends_of_a_lift_are_dragged() {
    let mut session = start(Language::English);
    let floor = face(3, 2, 0, Side::Down);
    session.bring("Lift", floor);
    session.click(session.on(floor), Modifiers::NONE);
    let ends = |session: &Session| {
        let element = session.level().element(floor).unwrap();
        (element.low, element.height)
    };
    let (low, high) = ends(&session);
    assert_eq!(low, 0);
    let at = |session: &Session, blocks: u8| {
        session.at(lti_render::center(floor) + Vec3::Z * f32::from(blocks))
    };
    let to = if high == 1 { 2 } else { 1 };
    session.drag(at(&session, high), at(&session, to));
    assert_eq!(ends(&session), (0, to));
    // The ball at the start goes past the arrow, so it starts at the top.
    session.drag(at(&session, to), at(&session, 1));
    session.drag(at(&session, 0), at(&session, 2));
    assert_eq!(ends(&session), (1, 2));
    assert!(session.level().starts_active(floor));
    session.key(Modifiers::COMMAND, Key::Z);
    assert_eq!(ends(&session), (0, 1));
}

#[test]
fn a_grid_grows_with_its_arrows() {
    let mut session = start(Language::English);
    let wall = face(5, 3, 1, Side::East);
    session.click(session.on(wall), Modifiers::NONE);
    session.button("Emancipation grid");
    let grid = |session: &Session| {
        let element = session.level().element(wall).unwrap();
        session.level().grid(wall, element).unwrap().len()
    };
    let row = grid(&session);
    let ends = session.level().ends(wall).unwrap();
    assert!(ends.iter().all(|(side, _)| *side == Side::Up));
    let ends: Vec<i32> = ends.into_iter().map(|(_, end)| end).collect();
    // The middle of the row, which goes from one wall to the other.
    let middle = Vec3::new(row as f32 / 2.0, 3.5, 1.0);
    let at = |session: &Session, blocks: i32| session.at(middle + Vec3::Z * blocks as f32);
    session.drag(at(&session, ends[0]), at(&session, ends[0] + 1));
    assert_eq!(grid(&session), 2 * row);
    session.drag(at(&session, ends[1]), at(&session, ends[1] - 1));
    assert_eq!(grid(&session), 3 * row);
    // A click on any of its posts selects it.
    session.key(Modifiers::NONE, Key::Escape);
    for post in [Vec3::new(5.9, 3.5, 0.5), Vec3::new(5.9, 3.5, 2.5)] {
        session.click(session.on(face(1, 1, 0, Side::Down)), Modifiers::NONE);
        session.click(session.at(post), Modifiers::NONE);
        assert_eq!(*session.app().viewport.selection(), [wall].into());
    }
}

#[test]
fn the_diamond_takes_an_element_to_the_edges_of_its_block() {
    let mut session = start(Language::English);
    let [first, second] = [face(3, 2, 0, Side::Down), face(4, 2, 0, Side::Down)];
    session.bring_cube(first);
    session.click(session.on(first), Modifiers::NONE);
    let edge = Vec3::X * 0.31;
    let center = lti_render::center;
    session.drag(session.on(first), session.at(center(first) + edge));
    assert_eq!(
        session.level().element(first).unwrap().shift(first),
        [40, 0, 0]
    );
    // It is still there, now in another block and in the middle.
    session.drag(session.at(center(first) + edge), session.on(second));
    assert_eq!(session.level().element(first), None);
    assert_eq!(
        session.level().element(second).unwrap().shift(second),
        [0; 3]
    );
}

#[test]
fn grids_have_types_of_hazard() {
    let mut session = start(Language::English);
    let floor = face(2, 2, 0, Side::Down);
    session.bring("Emancipation grid", floor);
    session.open_menu(floor);
    session.option("Hazard type");
    session.option("Force field");
    let grid = session.level().element(floor).unwrap();
    assert_eq!(grid.hazard, lti_level::Hazard::Force);
}
