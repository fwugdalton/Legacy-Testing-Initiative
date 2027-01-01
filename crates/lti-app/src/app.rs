//! The window: open level, menus, tools and panels.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui::containers::menu::MenuConfig;
use eframe::egui::{self, Key, KeyboardShortcut, Modifiers, UiKind, UiStackInfo, ViewportCommand};
use lti_compile::bonus::{self, Listing};
use lti_compile::{InstallError, MapName, PortalInstall, Profile};
use lti_level::{
    Cell, CubeType, Document, Element, ElementKind, Face, Facing, Hazard, Level, MAX_LIFT,
    MAX_NUMBER, MAX_PANE, MAX_SECONDS, MAX_WINDOW, MIN_TILT, Problem, Side, Song, StartingGun,
    Surface, Trace,
};

use crate::autosave::{Autosave, INTERVAL, Recovered};
use crate::library::Library;
use crate::messages;
use crate::play::{Job, Request};
use crate::settings::Settings;
use crate::texts::{Language, Texts};
use crate::viewport::Viewport;

/// Extension of the project files.
const EXTENSION: &str = "lti.json";

/// Extension of the project files before the program was renamed. They can still be opened.
const OLD_EXTENSION: &str = "sgm.json";

/// Size of the room a new level starts with, in blocks.
const NEW_ROOM: [u8; 3] = [6, 6, 3];

/// Usual choices for how long a pedestal button stays down, for the side panel. Zero
/// means forever.
const SECONDS: [u8; 9] = [0, 3, 5, 10, 15, 20, 30, 45, 60];

/// Everything the user can ask for, from a menu, a button or the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    New,
    Open,
    Save,
    SaveAs,
    Quit,
    Undo,
    Redo,
    Escape,
    Frame,
    Push,
    Pull,
    Paint(Surface),
    /// Switches between the two surfaces, all together or each face on its own.
    TogglePaint,
    InvertPaint,
    /// Puts an element on the selected face.
    Place(ElementKind),
    /// Turns the selected elements.
    Turn,
    /// Sets how long the selected buttons stay down.
    Seconds(u8),
    /// Changes the number of the chamber.
    Number(u8),
    /// Sets whether the selected elements are active when the level starts.
    Active(bool),
    /// Sets how the connections of the selected elements are shown.
    Trace(Trace),
    /// Sets how many blocks the selected lifts go up and the panels come out, or how wide
    /// the windows are.
    Height(u8),
    /// Sets what the selected cubes and droppers have.
    Cube(CubeType),
    /// Sets what the selected emancipation grids do.
    Hazard(Hazard),
    /// Puts a dropper over the selected cube, or takes it away.
    ToggleDropper,
    /// Sets whether the selected droppers replace a cube that something destroys.
    Respawn(bool),
    /// Sets how steep the selected angled panels and ramps are, in degrees.
    Tilt(u8),
    /// Turns the selected elements into another kind that goes in the same place, such as
    /// angled panels into ramps.
    Kind(ElementKind),
    /// Removes the selected elements.
    Delete,
    /// Waits for a click on what to connect to the selected element.
    Connect,
    Copy,
    Paste,
    StartingGun(StartingGun),
    /// Chooses what plays when the player enters the chamber.
    Music(Option<Song>),
    Play,
    /// Asks for a file, compiles with full quality and writes the map there and in the list
    /// of bonus maps.
    Export,
    ChooseFolder,
    Language(Language),
    Light(bool),
    FullQuality(bool),
}

/// Shortcut that uses Ctrl, or Command on other systems.
const fn command(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, key)
}

/// Shortcut with a single key.
const fn plain(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::NONE, key)
}

/// Shortcuts that work anywhere. The ones with more modifiers come first,
/// because they would also match the simpler ones.
const GLOBAL_SHORTCUTS: [(KeyboardShortcut, Action); 6] = [
    (
        KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S),
        Action::SaveAs,
    ),
    (command(Key::S), Action::Save),
    (command(Key::N), Action::New),
    (command(Key::O), Action::Open),
    (command(Key::Q), Action::Quit),
    (plain(Key::F9), Action::Play),
];

/// Shortcuts that would get in the way of typing.
const EDIT_SHORTCUTS: [(KeyboardShortcut, Action); 13] = [
    (
        KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z),
        Action::Redo,
    ),
    (command(Key::Z), Action::Undo),
    (command(Key::Y), Action::Redo),
    (plain(Key::Escape), Action::Escape),
    (plain(Key::Home), Action::Frame),
    // These add and remove blocks, as in the editor of Portal 2.
    (plain(Key::Plus), Action::Pull),
    (plain(Key::Equals), Action::Pull),
    (plain(Key::Minus), Action::Push),
    (plain(Key::P), Action::TogglePaint),
    (plain(Key::O), Action::InvertPaint),
    (command(Key::R), Action::Turn),
    (plain(Key::Delete), Action::Delete),
    (plain(Key::K), Action::Connect),
];

/// Steepest slope of an angled panel or a ramp, in degrees.
fn steepest(element: Element) -> u8 {
    Element {
        tilt: 90,
        ..element
    }
    .slope()
}

/// Something that would lose unsaved changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Departure {
    New,
    Open,
    Quit,
}

/// Answer of a file dialog.
enum Picked {
    Open(PathBuf),
    Save(PathBuf),
    Export(PathBuf),
    PortalFolder(PathBuf),
}

/// The whole program.
pub struct App {
    ctx: egui::Context,
    texts: Texts,
    settings: Settings,
    /// Folder for settings, automatic copies and the Wine prefix.
    data: Option<PathBuf>,
    install: Result<PortalInstall, InstallError>,

    document: Document,
    /// File of the open level, once it has one.
    project: Option<PathBuf>,
    /// Text of the name field, which only changes the level when it is ready.
    name: String,
    /// Grows with every change of the level.
    revision: u64,
    problems: Vec<Problem>,
    viewport: Viewport,

    autosave: Option<Autosave>,
    recovered: Vec<Recovered>,
    /// File dialog in progress. It runs in another thread.
    dialog: Option<Receiver<Picked>>,
    /// Waiting for the user to decide about unsaved changes.
    confirming: Option<Departure>,
    /// What to do after the level is saved.
    after_saving: Option<Departure>,
    /// The window may close without more questions.
    quitting: bool,
    job: Option<Job>,
    /// Error shown at the top of the window.
    notice: Option<String>,
    title: String,
    /// Element whose name is under the pictures of the palette: the last one the mouse was
    /// over.
    named: Option<ElementKind>,
    /// Open the game after compiling. Tests turn this off.
    launch_game: bool,
}

impl App {
    /// Prepares the program. `data` is the folder for its own files.
    pub fn new(cc: &eframe::CreationContext<'_>, data: Option<PathBuf>) -> Self {
        let settings = data.as_deref().map(Settings::load).unwrap_or_default();
        let texts = Texts::new(settings.language.unwrap_or_else(Language::of_system));
        let copies = data.as_ref().map(|folder| folder.join("autosave"));
        // Looked up before starting our own session.
        let recovered = copies
            .as_deref()
            .map(Autosave::recoverable)
            .unwrap_or_default();
        let mut notice = None;
        let autosave = copies.and_then(|folder| {
            Autosave::start(&folder)
                .map_err(|error| {
                    notice = Some(texts.with("error-autosave", "reason", error.to_string()));
                })
                .ok()
        });
        let mut app = Self {
            ctx: cc.egui_ctx.clone(),
            install: find_portal(&settings),
            document: Document::new(new_level(&texts)),
            texts,
            settings,
            data,
            project: None,
            name: String::new(),
            revision: 0,
            problems: Vec::new(),
            viewport: Viewport::new(cc.wgpu_render_state.clone()),
            autosave,
            recovered,
            dialog: None,
            confirming: None,
            after_saving: None,
            quitting: false,
            job: None,
            notice,
            title: String::new(),
            named: None,
            launch_game: true,
        };
        app.apply_theme();
        app.load_library();
        app.replace(app.document.clone(), None);
        app
    }

    /// Makes the window as light or dark as the settings say.
    fn apply_theme(&mut self) {
        let light = self.settings.light;
        self.ctx.set_theme(if light {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        });
        self.viewport.set_light(light);
    }

    /// Shows an error at the top of the window.
    fn complain(&mut self, id: &str, reason: String) {
        self.notice = Some(self.texts.with(id, "reason", reason));
    }

    /// Reads the textures and the models of the game, if it was found.
    fn load_library(&mut self) {
        match &self.install {
            Ok(install) => match Library::read(install) {
                Ok(library) => {
                    self.viewport.set_library(library);
                    self.viewport.refresh(self.document.level());
                }
                Err(error) => self.complain("error-textures", error.to_string()),
            },
            Err(error) => self.notice = Some(messages::install(&self.texts, error)),
        }
    }

    // ----- Open level -----

    /// Starts working on another document.
    fn replace(&mut self, document: Document, project: Option<PathBuf>) {
        self.document = document;
        self.project = project;
        self.viewport.select([].into());
        self.changed();
        self.viewport.frame(self.document.level());
        if let Some(autosave) = &mut self.autosave {
            autosave.clear(self.revision);
        }
        self.remember_project();
    }

    /// Tells the automatic copy which file is open.
    fn remember_project(&mut self) {
        if let Some(autosave) = &mut self.autosave
            && let Err(error) = autosave.set_project(self.project.as_deref())
        {
            self.complain("error-autosave", error.to_string());
        }
    }

    /// Updates everything that depends on the content of the level.
    fn changed(&mut self) {
        self.revision += 1;
        self.problems = self.document.level().validate();
        self.viewport.problems = self.document.level().affected(&self.problems);
        self.name.clone_from(&self.document.level().name);
        self.viewport.refresh(self.document.level());
    }

    /// Changes the level, recording the change for undo.
    fn edit(&mut self, change: impl FnOnce(&mut Level)) {
        if self.document.edit(change) {
            self.changed();
        }
    }

    /// Opens a project file.
    pub fn open(&mut self, path: PathBuf) {
        match Level::load(&path) {
            Ok(level) => self.replace(Document::new(level), Some(path)),
            Err(error) => {
                let reason = messages::project(&self.texts, &error);
                self.complain("error-open", reason);
            }
        }
    }

    /// Saves to the given file and continues with what was waiting for it.
    fn save_to(&mut self, path: PathBuf) {
        let path = with_extension(path);
        if let Err(error) = self.document.level().save(&path) {
            let reason = messages::project(&self.texts, &error);
            self.complain("error-save", reason);
            self.after_saving = None;
            return;
        }
        self.document.mark_saved();
        self.project = Some(path);
        if let Some(autosave) = &mut self.autosave {
            autosave.clear(self.revision);
        }
        self.remember_project();
        if let Some(departure) = self.after_saving.take() {
            self.depart(departure);
        }
    }

    /// Saves to the current file, or asks for one.
    fn save(&mut self) {
        match self.project.clone() {
            Some(path) => self.save_to(path),
            None => self.ask_where_to_save(),
        }
    }

    /// Leaves the current level, asking first if there are unsaved changes.
    fn leave(&mut self, departure: Departure) {
        if self.document.is_modified() {
            self.confirming = Some(departure);
        } else {
            self.depart(departure);
        }
    }

    /// Leaves the current level without asking.
    fn depart(&mut self, departure: Departure) {
        match departure {
            Departure::New => {
                self.replace(Document::new(new_level(&self.texts)), None);
            }
            Departure::Open => self.ask(&[EXTENSION, OLD_EXTENSION], |dialog| {
                dialog.pick_file().map(Picked::Open)
            }),
            Departure::Quit => {
                self.quitting = true;
                self.ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    // ----- File dialogs -----

    /// Opens a file dialog in another thread, so the window keeps responding.
    fn ask(
        &mut self,
        extensions: &[&str],
        pick: impl FnOnce(rfd::FileDialog) -> Option<Picked> + Send + 'static,
    ) {
        if self.dialog.is_some() {
            return;
        }
        let mut dialog = rfd::FileDialog::new().add_filter("Legacy Testing Initiative", extensions);
        if let Some(folder) = self.project.as_deref().and_then(Path::parent) {
            dialog = dialog.set_directory(folder);
        }
        let (sender, receiver) = mpsc::channel();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            if let Some(picked) = pick(dialog) {
                // Fails only if the program is closing.
                let _ = sender.send(picked);
            }
            // The end of the channel tells that nothing was chosen.
            drop(sender);
            ctx.request_repaint();
        });
        self.dialog = Some(receiver);
    }

    /// Asks for the file of a level that has none.
    fn ask_where_to_save(&mut self) {
        let name = file_name(&self.document.level().name);
        self.ask(&[EXTENSION], move |dialog| {
            dialog.set_file_name(name).save_file().map(Picked::Save)
        });
    }

    /// Asks for the file with which other people install the map.
    fn ask_where_to_export(&mut self) {
        let map = MapName::from_level(&self.document.level().name);
        let name = format!("{map}.{}", bonus::PACKAGE_EXTENSION);
        self.ask(&[bonus::PACKAGE_EXTENSION], move |dialog| {
            dialog.set_file_name(name).save_file().map(Picked::Export)
        });
    }

    /// Takes the answer of the file dialog, if there is one.
    fn poll_dialog(&mut self) {
        let Some(dialog) = &self.dialog else { return };
        let picked = match dialog.try_recv() {
            Ok(picked) => picked,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.dialog = None;
                self.after_saving = None;
                return;
            }
        };
        self.dialog = None;
        match picked {
            Picked::Open(path) => self.open(path),
            Picked::Save(path) => self.save_to(path),
            Picked::Export(path) => self.build(Some(bonus::package_path(&path))),
            Picked::PortalFolder(path) => {
                self.settings.portal_folder = Some(path);
                self.save_settings();
                self.notice = None;
                self.install = find_portal(&self.settings);
                self.load_library();
            }
        }
    }

    /// Writes the settings to disk.
    fn save_settings(&mut self) {
        if let Some(folder) = &self.data
            && let Err(error) = self.settings.save(folder)
        {
            self.complain("error-settings", error.to_string());
        }
    }

    // ----- Actions -----

    /// Tells whether an action makes sense now.
    fn is_available(&self, action: Action) -> bool {
        let selection = self.viewport.selection();
        match action {
            Action::Undo => self.document.can_undo(),
            Action::Redo => self.document.can_redo(),
            // A full volume has no faces, but can be emptied.
            Action::Push | Action::Pull if self.viewport.volume().is_some() => true,
            Action::Push
            | Action::Pull
            | Action::Paint(_)
            | Action::TogglePaint
            | Action::InvertPaint
            | Action::Copy => !selection.is_empty(),
            Action::Paste => selection.len() == 1,
            Action::Turn | Action::Delete => {
                let level = self.document.level();
                selection.iter().any(|face| level.element(*face).is_some())
            }
            Action::Connect => {
                let selected = self.selected_face();
                let element = selected.and_then(|face| self.document.level().element(face));
                element.is_some_and(|Element { kind, .. }| kind.is_activator() || kind.is_target())
            }
            Action::Play | Action::Export => {
                self.job.is_none() && !self.problems.iter().any(|problem| problem.is_blocking())
            }
            _ => true,
        }
    }

    /// The selected face, if it is the only one.
    fn selected_face(&self) -> Option<Face> {
        let selection = self.viewport.selection();
        selection.first().filter(|_| selection.len() == 1).copied()
    }

    /// Places an element on each of the selected faces with room for it. Explains it
    /// if none has.
    fn place(&mut self, kind: ElementKind) {
        let selected = self.viewport.selection().clone();
        if selected.is_empty() {
            self.notice = Some(self.texts.get("elements-hint"));
            return;
        }
        let mut placed = BTreeSet::new();
        self.edit(|level| {
            for face in selected {
                let face = level.landing(face, kind);
                // Looks at the ones it has just placed as well.
                if level.can_place(face, kind, None) {
                    level.place(face, level.suited(face, kind));
                    placed.insert(face);
                }
            }
        });
        if placed.is_empty() {
            self.notice = Some(self.texts.get(messages::fit(kind)));
        } else {
            self.viewport.select(placed);
        }
    }

    /// Changes or removes the elements of the selected faces.
    fn change_elements(&mut self, change: impl Fn(Element) -> Option<Element>) {
        let faces = self.viewport.selection().clone();
        self.edit(|level| {
            for face in faces {
                let element = level.element(face).and_then(&change);
                level.set_element(face, element);
            }
        });
    }

    /// Puts a dropper over the selected cube or takes it away, and keeps it selected.
    /// Explains it if there is no room.
    fn toggle_dropper(&mut self) {
        let Some(face) = self.selected_face() else {
            return;
        };
        let mut place = None;
        self.edit(|level| place = level.toggle_dropper(face));
        if let Some(place) = place {
            self.viewport.select([place].into());
        } else {
            let other = match face.side {
                Side::Up => ElementKind::Cube,
                _ => ElementKind::CubeDropper,
            };
            self.notice = Some(self.texts.get(messages::fit(other)));
        }
    }

    /// Pastes copied faces on the selected one.
    fn paste(&mut self, text: &str) {
        let Some(face) = self.selected_face() else {
            return;
        };
        let mut pasted = [].into();
        self.edit(|level| pasted = level.paste(text, face));
        if !pasted.is_empty() {
            self.viewport.select(pasted);
        }
    }

    /// Does what the user asked for.
    fn run(&mut self, action: Action) {
        self.commit_name();
        if !self.is_available(action) {
            return;
        }
        match action {
            Action::New => self.leave(Departure::New),
            Action::Open => self.leave(Departure::Open),
            Action::Quit => self.leave(Departure::Quit),
            Action::Save => self.save(),
            Action::SaveAs => self.ask_where_to_save(),
            Action::Undo => {
                self.document.undo();
                self.changed();
            }
            Action::Redo => {
                self.document.redo();
                self.changed();
            }
            Action::Escape => self.viewport.escape(self.document.level()),
            Action::Frame => self.viewport.frame(self.document.level()),
            Action::Push => self.move_selection(1),
            Action::Pull => self.move_selection(-1),
            Action::Paint(surface) => self.paint(surface),
            Action::TogglePaint => {
                let level = self.document.level();
                let any_portal = self
                    .viewport
                    .selection()
                    .iter()
                    .any(|face| level.surface(*face) == Surface::Portal);
                self.paint(if any_portal {
                    Surface::NoPortal
                } else {
                    Surface::Portal
                });
            }
            Action::InvertPaint => {
                let faces = self.viewport.selection().clone();
                self.edit(|level| {
                    for face in faces {
                        level.set_surface(face, level.surface(face).opposite());
                    }
                });
            }
            Action::Place(kind) => self.place(kind),
            Action::Turn => self.change_elements(|element| {
                Some(Element {
                    facing: element.facing.turned_left(),
                    ..element
                })
            }),
            Action::Seconds(seconds) => {
                self.change_elements(|element| Some(Element { seconds, ..element }));
            }
            Action::Active(active) => {
                let active = Some(active);
                self.change_elements(|element| Some(Element { active, ..element }));
            }
            Action::Trace(trace) => {
                self.change_elements(|element| Some(Element { trace, ..element }));
            }
            Action::Number(number) => {
                self.change_elements(|element| Some(Element { number, ..element }));
            }
            Action::Height(height) => {
                let faces = self.viewport.selection().clone();
                self.edit(|level| {
                    for face in faces {
                        let element = level.element(face);
                        let element = element.map(|element| level.resized(face, element, height));
                        level.set_element(face, element);
                    }
                });
            }
            Action::Tilt(tilt) => {
                self.change_elements(|element| Some(Element { tilt, ..element }));
            }
            Action::Kind(kind) => {
                self.change_elements(|element| Some(Element { kind, ..element }));
            }
            Action::Cube(cube) => {
                self.change_elements(|element| Some(Element { cube, ..element }));
            }
            Action::Hazard(hazard) => {
                self.change_elements(|element| Some(Element { hazard, ..element }));
            }
            Action::Respawn(respawn) => {
                self.change_elements(|element| Some(Element { respawn, ..element }));
            }
            Action::ToggleDropper => self.toggle_dropper(),
            Action::Delete => self.change_elements(|_| None),
            Action::Connect => {
                if let Some(face) = self.selected_face() {
                    self.viewport.connect(face);
                }
            }
            Action::Copy => {
                let selection = self.viewport.selection();
                if let Some(text) = self.document.level().copy(selection) {
                    self.ctx.copy_text(text);
                }
            }
            // The answer arrives as an event, see `clipboard`.
            Action::Paste => self.ctx.send_viewport_cmd(ViewportCommand::RequestPaste),
            Action::StartingGun(gun) => self.edit(|level| level.starting_gun = gun),
            Action::Music(music) => self.edit(|level| level.music = music),
            Action::Play => self.build(None),
            Action::Export => self.ask_where_to_export(),
            Action::ChooseFolder => {
                self.ask(&[], |dialog| dialog.pick_folder().map(Picked::PortalFolder));
            }
            Action::Language(language) => {
                self.texts = Texts::new(language);
                self.settings.language = Some(language);
                self.save_settings();
            }
            Action::Light(light) => {
                self.settings.light = light;
                self.apply_theme();
                self.save_settings();
            }
            Action::FullQuality(full) => {
                self.settings.full_quality = full;
                self.save_settings();
            }
        }
    }

    /// Pushes or pulls the selected faces by one block, or empties or fills the selected
    /// volume.
    fn move_selection(&mut self, steps: i32) {
        if let Some([a, b]) = self.viewport.volume() {
            self.edit(|level| {
                if steps > 0 {
                    level.carve(a, b);
                } else {
                    level.fill(a, b);
                }
            });
            return;
        }
        let faces = self.viewport.selection().clone();
        let mut moved = faces.clone();
        self.edit(|level| (moved, _) = level.move_faces(&faces, steps));
        self.viewport.select(moved);
    }

    /// Changes the surface of the selected faces.
    fn paint(&mut self, surface: Surface) {
        let faces = self.viewport.selection().clone();
        self.edit(|level| {
            for face in faces {
                level.set_surface(face, surface);
            }
        });
    }

    /// Applies the name field to the level.
    fn commit_name(&mut self) {
        let name = self.name.trim().to_owned();
        if name.is_empty() {
            self.name.clone_from(&self.document.level().name);
        } else {
            self.edit(|level| level.name = name);
        }
    }

    /// Compiles the level and opens the game, or writes the finished map to `export`.
    fn build(&mut self, export: Option<PathBuf>) {
        let install = match &self.install {
            Ok(install) => install.clone(),
            Err(error) => {
                self.notice = Some(messages::install(&self.texts, error));
                return;
            }
        };
        // The button is disabled while there are problems, so this only fails
        // if the two checks ever disagree. Then the list shows why.
        let vmf = match lti_vmf::export(self.document.level()) {
            Ok(vmf) => vmf,
            Err(error) => {
                self.problems = error.0;
                return;
            }
        };
        let level = self.document.level();
        let title = level.name.clone();
        let picture =
            (export.as_ref()).and_then(|_| self.viewport.photo(level, bonus::PICTURE_SIZE));
        let request = Request {
            map: MapName::from_level(&title),
            listing: Listing { title, picture },
            vmf,
            install,
            data: self.data.clone().unwrap_or_else(std::env::temp_dir),
            profile: if self.settings.full_quality || export.is_some() {
                Profile::Final
            } else {
                Profile::Fast
            },
            launch: self.launch_game && export.is_none(),
            export,
        };
        self.job = Some(Job::start(request, &self.ctx));
    }

    // ----- Window -----

    /// Tells whether a dialog is covering the window.
    fn is_blocked(&self) -> bool {
        self.job.is_some() || self.confirming.is_some() || !self.recovered.is_empty()
    }

    /// Finds the action of the keys that were pressed.
    fn shortcut(&self, ctx: &egui::Context) -> Option<Action> {
        if self.is_blocked() {
            return None;
        }
        let typing = ctx.text_edit_focused();
        let edit: &[_] = if typing { &[] } else { &EDIT_SHORTCUTS };
        ctx.input_mut(|input| {
            GLOBAL_SHORTCUTS
                .iter()
                .chain(edit)
                .find(|(shortcut, _)| input.consume_shortcut(shortcut))
                .map(|(_, action)| *action)
        })
    }

    /// Handles the clipboard, which the system reports as events and not keys.
    fn clipboard(&mut self, ctx: &egui::Context) {
        if self.is_blocked() || ctx.text_edit_focused() {
            return;
        }
        for event in ctx.input(|input| input.events.clone()) {
            match event {
                egui::Event::Copy => self.run(Action::Copy),
                egui::Event::Paste(text) => self.paste(&text),
                _ => {}
            }
        }
    }

    /// Menu item or button for an action, with its shortcut.
    fn button(&self, ui: &mut egui::Ui, text: &str, action: Action) -> Option<Action> {
        let mut button = egui::Button::new(self.texts.get(text));
        let shortcut = GLOBAL_SHORTCUTS
            .iter()
            .chain(&EDIT_SHORTCUTS)
            .find(|(_, other)| *other == action)
            .map(|(shortcut, _)| ui.format_shortcut(shortcut));
        let in_menu = egui::containers::menu::is_in_menu(ui);
        if let Some(shortcut) = shortcut.as_ref().filter(|_| in_menu) {
            button = button.shortcut_text(shortcut);
        }
        let mut response = ui.add_enabled(self.is_available(action), button);
        if !in_menu {
            let hint = match action {
                Action::Push => Some("hint-push"),
                Action::Pull => Some("hint-pull"),
                Action::Paint(Surface::Portal) => Some("hint-portal-surface"),
                Action::Paint(Surface::NoPortal) => Some("hint-no-portal-surface"),
                Action::Connect => Some("hint-connect"),
                Action::Play => Some("hint-play"),
                _ => None,
            };
            let hint: Vec<_> = hint.map(|id| self.texts.get(id)).into_iter().collect();
            let lines = [hint, shortcut.into_iter().collect()].concat();
            if !lines.is_empty() {
                let lines = lines.join("\n");
                response = response
                    .on_hover_text(&lines)
                    .on_disabled_hover_text(&lines);
            }
        }
        response.clicked().then_some(action)
    }

    /// Menus at the top of the window.
    fn menus(&self, ui: &mut egui::Ui) -> Option<Action> {
        let mut chosen = None;
        let mut section = |ui: &mut egui::Ui, title: &str, items: &[(&str, Action)]| {
            ui.menu_button(self.texts.get(title), |ui| {
                for (text, action) in items {
                    chosen = chosen.or(self.button(ui, text, *action));
                }
            });
        };
        section(
            ui,
            "menu-file",
            &[
                ("action-new", Action::New),
                ("action-open", Action::Open),
                ("action-save", Action::Save),
                ("action-save-as", Action::SaveAs),
                ("action-export", Action::Export),
                ("action-quit", Action::Quit),
            ],
        );
        section(
            ui,
            "menu-edit",
            &[
                ("action-undo", Action::Undo),
                ("action-redo", Action::Redo),
                ("action-clear-selection", Action::Escape),
                ("action-copy", Action::Copy),
                ("action-paste", Action::Paste),
                ("action-turn", Action::Turn),
                ("action-connect", Action::Connect),
                ("action-delete", Action::Delete),
            ],
        );
        section(ui, "menu-view", &[("action-frame", Action::Frame)]);
        ui.menu_button(self.texts.get("menu-settings"), |ui| {
            ui.menu_button(self.texts.get("language"), |ui| {
                for language in Language::ALL {
                    let current = language == self.texts.language();
                    if ui.radio(current, language.name()).clicked() {
                        chosen = Some(Action::Language(language));
                    }
                }
            });
            let mut light = self.settings.light;
            if ui
                .checkbox(&mut light, self.texts.get("light-mode"))
                .clicked()
            {
                chosen = Some(Action::Light(light));
            }
            ui.menu_button(self.texts.get("quality"), |ui| {
                for (text, full) in [("quality-fast", false), ("quality-final", true)] {
                    let current = self.settings.full_quality == full;
                    if ui.radio(current, self.texts.get(text)).clicked() {
                        chosen = Some(Action::FullQuality(full));
                    }
                }
            });
            chosen = chosen.or(self.button(ui, "action-portal-folder", Action::ChooseFolder));
        });
        chosen
    }

    /// Row of tools below the menus.
    fn tools(&self, ui: &mut egui::Ui) -> Option<Action> {
        let mut chosen = None;
        let groups: [&[(&str, Action)]; 4] = [
            &[("action-undo", Action::Undo), ("action-redo", Action::Redo)],
            &[("action-push", Action::Push), ("action-pull", Action::Pull)],
            &[
                ("action-portal-surface", Action::Paint(Surface::Portal)),
                ("action-no-portal-surface", Action::Paint(Surface::NoPortal)),
            ],
            &[
                ("action-turn", Action::Turn),
                ("action-connect", Action::Connect),
                ("action-delete", Action::Delete),
            ],
        ];
        for group in groups {
            for (text, action) in group {
                chosen = chosen.or(self.button(ui, text, *action));
            }
            ui.separator();
        }
        chosen.or(self.button(ui, "action-play", Action::Play))
    }

    /// Panel with the elements, to drag into the view or to click. They are pictures if
    /// there are models to draw, with the name of one of them at the bottom.
    fn palette(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        const COLUMNS: usize = 4;
        let texts = &self.texts;
        let mut chosen = None;
        ui.add_space(6.0);
        ui.heading(texts.get("panel-elements"));
        // These come from the menus of others.
        let hidden = [
            ElementKind::Ramp,
            ElementKind::OrangeLight,
            ElementKind::HoledMetal,
            ElementKind::DiagonalMetal,
            ElementKind::Panel,
            ElementKind::Cube,
        ];
        let kinds = ElementKind::ALL.into_iter();
        let kinds: Vec<_> = kinds.filter(|kind| !hidden.contains(kind)).collect();
        let spacing = 4.0;
        let width = (ui.available_width() - spacing * (COLUMNS - 1) as f32) / COLUMNS as f32;
        let mut named = self.named;
        let mut show = |ui: &mut egui::Ui, kind: ElementKind| {
            let name = texts.get(messages::element(kind));
            let button = match self.viewport.picture(kind) {
                Some(id) => {
                    let size = egui::Vec2::splat(width - 6.0);
                    egui::Button::image(egui::load::SizedTexture::new(id, size))
                        .min_size(egui::Vec2::splat(width))
                }
                None => egui::Button::new(&name).min_size(egui::vec2(ui.available_width(), 26.0)),
            };
            let response = ui.add(button.sense(egui::Sense::click_and_drag()));
            // Pictures say nothing to who cannot see them.
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &name)
            });
            let response = response.on_hover_text(texts.get(messages::fit(kind)));
            if response.hovered() {
                named = Some(kind);
            }
            response.dnd_set_drag_payload(kind);
            if response.clicked() {
                chosen = Some(Action::Place(kind));
            }
        };
        if self.viewport.picture(ElementKind::Door).is_some() {
            ui.spacing_mut().button_padding = egui::Vec2::splat(3.0);
            egui::Grid::new("pictures")
                .spacing(egui::Vec2::splat(spacing))
                .min_col_width(width)
                .show(ui, |ui| {
                    for row in kinds.chunks(COLUMNS) {
                        for kind in row {
                            show(ui, *kind);
                        }
                        ui.end_row();
                    }
                });
        } else {
            for kind in kinds {
                show(ui, kind);
            }
        }
        if named != self.named {
            // The name is drawn before the pictures.
            self.named = named;
            ui.ctx().request_repaint();
        }
        ui.weak(texts.get("elements-hint"));
        ui.add_space(10.0);
        ui.heading(texts.get("starting-gun"));
        let current = self.document.level().starting_gun;
        for (text, gun) in [
            ("gun-none", StartingGun::None),
            ("gun-blue", StartingGun::Blue),
            ("gun-full", StartingGun::Full),
        ] {
            if ui.radio(current == gun, texts.get(text)).clicked() {
                chosen = Some(Action::StartingGun(gun));
            }
        }
        ui.add_space(10.0);
        let songs = std::iter::once(None).chain(Song::ALL.map(Some));
        let name = |song: Option<Song>| {
            song.map_or_else(|| texts.get("music-none"), |song| song.title().to_owned())
        };
        let music = self.choose(ui, "level-music", self.document.level().music, songs, name);
        chosen = chosen.or(music.map(Action::Music));
        chosen
    }

    /// Choice of a length in blocks.
    fn blocks(&self, ui: &mut egui::Ui, text: &str, current: u8, max: u8) -> Option<Action> {
        let name = |blocks| self.texts.with("lift-blocks", "blocks", blocks);
        self.choose(ui, text, current, 1..=max, name)
            .map(Action::Height)
    }

    /// List to choose from, with a label. Returns what was chosen, if it is new.
    fn choose<T: Copy + PartialEq>(
        &self,
        ui: &mut egui::Ui,
        text: &str,
        current: T,
        options: impl IntoIterator<Item = T>,
        name: impl Fn(T) -> String,
    ) -> Option<T> {
        let mut chosen = None;
        let label = ui.label(self.texts.get(text));
        egui::ComboBox::from_id_salt(text)
            .selected_text(name(current))
            .show_ui(ui, |ui| {
                for option in options {
                    let is_current = option == current;
                    if ui.selectable_label(is_current, name(option)).clicked() && !is_current {
                        chosen = Some(option);
                    }
                }
            })
            .response
            .labelled_by(label.id);
        chosen
    }

    /// Settings and connections of the selected element.
    fn selected_element(&self, ui: &mut egui::Ui) -> Option<Action> {
        let texts = &self.texts;
        let level = self.document.level();
        let face = self.selected_face()?;
        let element = level.element(face)?;
        let Element {
            kind,
            seconds,
            height,
            number,
            ..
        } = element;
        let mut tilt = || {
            let options = (MIN_TILT..=steepest(element)).step_by(5);
            let name = |tilt| format!("{tilt}°");
            self.choose(ui, "panel-tilt", element.slope(), options, name)
                .map(Action::Tilt)
        };
        if kind == ElementKind::Ramp {
            return tilt();
        }
        if kind == ElementKind::Entrance {
            let options = 0..=MAX_NUMBER;
            let name = |number| format!("{number:02}");
            return self
                .choose(ui, "sign-number", number, options, name)
                .map(Action::Number);
        }
        if kind == ElementKind::ObservationRoom {
            let name = |blocks| texts.get(messages::window(blocks));
            return self
                .choose(ui, "window-size", height, 0..=MAX_WINDOW, name)
                .map(Action::Height);
        }
        if kind.is_diagonal() {
            return self.blocks(ui, "wall-height", height, MAX_PANE);
        }
        if !kind.is_target() && !kind.is_activator() {
            return None;
        }
        let mut chosen = None;
        if kind == ElementKind::AngledPanel {
            chosen = tilt();
        }
        if kind == ElementKind::PedestalButton {
            let name = |seconds| match seconds {
                0 => texts.get("button-forever"),
                _ => texts.with("button-seconds", "seconds", seconds),
            };
            chosen = self
                .choose(ui, "button-time", seconds, SECONDS, name)
                .map(Action::Seconds);
        }
        if kind == ElementKind::Countdown {
            let name = |seconds| texts.with("button-seconds", "seconds", seconds);
            let options = SECONDS.into_iter().filter(|seconds| *seconds > 0);
            chosen = self
                .choose(ui, "countdown-time", seconds, options, name)
                .map(Action::Seconds);
        }
        if let ElementKind::Lift | ElementKind::Panel | ElementKind::Pillar = kind {
            let text = match kind {
                ElementKind::Lift => "lift-height",
                _ => "panel-reach",
            };
            chosen = self.blocks(ui, text, height, MAX_LIFT);
        }
        let count = level.connected(face).count();
        ui.label(texts.with("connection-count", "count", count));
        let has_buttons = level.buttons(face).next().is_some();
        if level.is_idle(face) {
            ui.colored_label(ui.visuals().warn_fg_color, texts.get("menu-idle"));
        } else if kind == ElementKind::CubeDropper {
            ui.label(texts.get("dropper-all"));
        } else if has_buttons && level.starts_active(face) {
            ui.label(texts.get("starts-active"));
        } else if kind == ElementKind::Lift && level.starts_active(face) {
            ui.label(texts.get("lift-step-down"));
        } else if kind.is_target() {
            ui.label(texts.get(match (kind, level.buttons(face).count()) {
                (ElementKind::Stairs, 0) => "stairs-up",
                (ElementKind::Stairs, _) => "stairs-all",
                (ElementKind::BluePortal | ElementKind::OrangePortal, 0) => "portal-open",
                (ElementKind::BluePortal | ElementKind::OrangePortal, _) => "portal-all",
                (ElementKind::Platform, 0) => "platform-always",
                (ElementKind::Platform, _) => "platform-all",
                (ElementKind::Lift, 0) => "lift-step",
                (ElementKind::Lift, _) => "lift-all",
                (ElementKind::Panel | ElementKind::Pillar, 0) => "panel-out",
                (ElementKind::Panel | ElementKind::Pillar, _) => "panel-all",
                (ElementKind::AngledPanel, 0) => "angled-panel-up",
                (ElementKind::AngledPanel, _) => "angled-panel-all",
                (ElementKind::FlipPanel, _) => "flip-panel-all",
                (ElementKind::Incinerator, 0) => "incinerator-open",
                (ElementKind::Incinerator, _) => "incinerator-all",
                (ElementKind::RocketTurret, 0) => "rocket-turret-on",
                (ElementKind::RocketTurret, _) => "rocket-turret-all",
                (ElementKind::EmancipationGrid, 0) => "grid-on",
                (ElementKind::EmancipationGrid, _) => "grid-all",
                (ElementKind::Countdown, 0) => "countdown-always",
                (ElementKind::Countdown, _) => "countdown-all",
                (_, 0) => "door-open",
                _ => "door-all",
            }));
        }
        if kind == ElementKind::Incinerator {
            ui.label(texts.get("incinerator-burns"));
        }
        if kind == ElementKind::Countdown {
            ui.label(texts.get("countdown-ends"));
        }
        if self.viewport.connecting().is_some() {
            ui.colored_label(ui.visuals().warn_fg_color, texts.get("connect-hint"));
        }
        chosen
    }

    /// Menu of what was clicked with the other mouse button: the options of the element,
    /// if there is one, and what can be done to the selected faces.
    fn context_menu(&self, response: &egui::Response) -> Option<Action> {
        let texts = &self.texts;
        let level = self.document.level();
        let selection = self.viewport.selection();
        if selection.is_empty() {
            return None;
        }
        let mut chosen = None;
        let behavior = egui::PopupCloseBehavior::CloseOnClickOutside;
        egui::Popup::context_menu(response)
            // Most of the options can be tried one after the other.
            .close_behavior(behavior)
            // This is where the submenus look for it.
            .info(UiStackInfo::new(UiKind::Menu).with_tag_value(
                MenuConfig::MENU_CONFIG_TAG,
                MenuConfig::new().close_behavior(behavior),
            ))
            .show(|ui| {
                let item = self.selected_face();
                if let Some((face, element)) =
                    item.and_then(|face| Some((face, level.element(face)?)))
                {
                    ui.weak(texts.get("menu-item"));
                    chosen = self.item_menu(ui, face, element);
                    ui.separator();
                }
                ui.weak(texts.get("menu-surface"));
                let mut accepts = selection
                    .iter()
                    .all(|face| level.surface(*face) == Surface::Portal);
                if ui
                    .checkbox(&mut accepts, texts.get("menu-portals"))
                    .clicked()
                {
                    chosen = Some(Action::Paint(if accepts {
                        Surface::Portal
                    } else {
                        Surface::NoPortal
                    }));
                }
                for (text, action) in [("action-pull", Action::Pull), ("action-push", Action::Push)]
                {
                    chosen = chosen.or(self.button(ui, text, action));
                }
                if let Some(Action::Connect | Action::Delete) = chosen {
                    ui.close();
                }
            });
        chosen
    }

    /// Part of the menu that is about an element.
    fn item_menu(&self, ui: &mut egui::Ui, face: Face, element: Element) -> Option<Action> {
        let texts = &self.texts;
        let level = self.document.level();
        let kind = element.kind;
        let has_connections = level.connected(face).next().is_some();
        let obeys = kind.is_target();
        let mut chosen = None;
        if level.is_idle(face) || (kind.is_activator() && !obeys && !has_connections) {
            ui.colored_label(ui.visuals().warn_fg_color, texts.get("menu-idle"));
        }
        let mut options = |ui: &mut egui::Ui, options: Vec<(String, Action, bool)>| {
            for (text, action, current) in options {
                if ui.radio(current, text).clicked() && !current {
                    chosen = Some(action);
                }
            }
        };
        if obeys || kind.is_activator() {
            ui.menu_button(texts.get("menu-trace"), |ui| {
                let traces = [
                    ("trace-lights", Trace::Lights),
                    ("trace-sign", Trace::Sign),
                    ("trace-hidden", Trace::Hidden),
                ];
                let option = |(text, trace)| {
                    (
                        texts.get(text),
                        Action::Trace(trace),
                        element.trace == trace,
                    )
                };
                options(ui, traces.map(option).into());
            });
        }
        if let ElementKind::AngledPanel | ElementKind::Ramp = kind {
            ui.menu_button(texts.get("panel-tilt"), |ui| {
                let tilts = [90, 60, 45, 30].into_iter();
                let tilts = tilts.filter(|tilt| *tilt <= steepest(element));
                let option = |tilt| {
                    let current = element.slope() == tilt;
                    (format!("{tilt}°"), Action::Tilt(tilt), current)
                };
                options(ui, tilts.map(option).collect());
            });
        }
        if kind == ElementKind::EmancipationGrid {
            ui.menu_button(texts.get("hazard-type"), |ui| {
                let option = |hazard| {
                    let current = element.hazard == hazard;
                    let text = texts.get(messages::hazard(hazard));
                    (text, Action::Hazard(hazard), current)
                };
                options(ui, Hazard::ALL.map(option).into());
            });
        }
        let has_cube = matches!(kind, ElementKind::Cube | ElementKind::CubeDropper);
        if has_cube {
            ui.menu_button(texts.get("cube-type"), |ui| {
                let option = |cube| {
                    let current = element.cube == cube;
                    (texts.get(messages::cube(cube)), Action::Cube(cube), current)
                };
                options(ui, CubeType::ALL.map(option).into());
            });
        }
        let styles = Self::choices(element).into_iter();
        let styles = styles.map(|(text, action, current)| (texts.get(text), action, current));
        options(ui, styles.collect());
        if let ElementKind::PedestalButton | ElementKind::Countdown = kind {
            chosen = chosen.or(self.timer(ui, element));
        }
        if has_cube {
            let mut enabled = obeys;
            if ui
                .checkbox(&mut enabled, texts.get("dropper-enabled"))
                .clicked()
            {
                chosen = Some(Action::ToggleDropper);
            }
            // Without the dropper, these wait until it is back.
            if !obeys {
                for (mut current, text) in [
                    (element.active != Some(false), "dropper-drops"),
                    (element.respawn, "dropper-respawns"),
                ] {
                    let checkbox = egui::Checkbox::new(&mut current, texts.get(text));
                    ui.add_enabled(false, checkbox);
                }
            }
        }
        // A countdown always waits, and a flip panel starts with the surface of its face.
        if obeys && !matches!(kind, ElementKind::Countdown | ElementKind::FlipPanel) {
            let mut active = level.starts_active(face);
            if ui
                .checkbox(&mut active, texts.get(messages::start(kind)))
                .clicked()
            {
                chosen = Some(Action::Active(active));
            }
        }
        if kind == ElementKind::CubeDropper {
            let mut respawn = element.respawn;
            if ui
                .checkbox(&mut respawn, texts.get("dropper-respawns"))
                .clicked()
            {
                chosen = Some(Action::Respawn(respawn));
            }
        }
        if obeys || kind.is_activator() {
            chosen = chosen.or(self.button(ui, "action-connect", Action::Connect));
        }
        if kind.turns_freely() || kind.turns_on(face.side) {
            chosen = chosen.or(self.button(ui, "action-turn", Action::Turn));
        }
        chosen.or(self.button(ui, "action-delete", Action::Delete))
    }

    /// Time of a button or a countdown, with arrows that change it.
    fn timer(&self, ui: &mut egui::Ui, element: Element) -> Option<Action> {
        let is_button = element.kind == ElementKind::PedestalButton;
        // A countdown always ends. For a button, zero is forever, next to both ends.
        let first = i16::from(!is_button);
        let step = |by: i16| {
            let place = i16::from(element.seconds) - first + by;
            (place.rem_euclid(i16::from(MAX_SECONDS) + 1 - first) + first) as u8
        };
        let mut chosen = None;
        ui.horizontal(|ui| {
            ui.label(self.texts.get(if is_button {
                "button-time"
            } else {
                "countdown-time"
            }));
            for (arrow, by) in [("−", -1), ("+", 1)] {
                if ui.button(arrow).clicked() {
                    chosen = Some(Action::Seconds(step(by)));
                }
            }
            ui.strong(match element.seconds {
                0 => self.texts.get("button-forever"),
                seconds => self.texts.with("button-seconds", "seconds", seconds),
            });
        });
        chosen
    }

    /// Styles of an element, with what chooses each one and whether it is the current one.
    fn choices(element: Element) -> Vec<(&'static str, Action, bool)> {
        const STYLES: [[ElementKind; 2]; 8] = [
            [ElementKind::AngledPanel, ElementKind::Ramp],
            [ElementKind::WhiteLight, ElementKind::OrangeLight],
            [ElementKind::Pillar, ElementKind::Panel],
            [ElementKind::BlueGunPedestal, ElementKind::FullGunPedestal],
            [ElementKind::BluePortal, ElementKind::OrangePortal],
            [ElementKind::Glass, ElementKind::Grate],
            [ElementKind::HoledConcrete, ElementKind::HoledMetal],
            [ElementKind::DiagonalConcrete, ElementKind::DiagonalMetal],
        ];
        match element.kind {
            ElementKind::ObservationRoom => {
                let option = |blocks| {
                    let current = element.height == blocks;
                    (messages::window(blocks), Action::Height(blocks), current)
                };
                (0..=MAX_WINDOW).map(option).collect()
            }
            kind => {
                let styles = STYLES.into_iter().find(|styles| styles.contains(&kind));
                let option = |other| {
                    let text = match other {
                        ElementKind::WhiteLight => "light-white",
                        ElementKind::OrangeLight => "light-orange",
                        ElementKind::HoledConcrete | ElementKind::DiagonalConcrete => {
                            "wall-concrete"
                        }
                        ElementKind::HoledMetal | ElementKind::DiagonalMetal => "wall-metal",
                        ElementKind::Pillar => "piston-pillar",
                        ElementKind::Panel => "piston-panel",
                        _ => messages::element(other),
                    };
                    (text, Action::Kind(other), kind == other)
                };
                styles.into_iter().flatten().map(option).collect()
            }
        }
    }

    /// Panel with information about the level.
    fn side_panel(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let texts = &self.texts;
        ui.add_space(6.0);
        ui.heading(texts.get("panel-level"));
        let label = ui.label(texts.get("level-name"));
        let field = ui
            .text_edit_singleline(&mut self.name)
            .labelled_by(label.id);
        let cells = self.document.level().open_cells().len();
        ui.weak(texts.with("level-size", "cells", cells));

        ui.add_space(10.0);
        ui.heading(texts.get("panel-selection"));
        ui.label(match self.viewport.selection().len() {
            0 => texts.get("selection-none"),
            faces => texts.with("selection-count", "faces", faces),
        });
        let chosen = self.selected_element(ui);

        ui.add_space(10.0);
        ui.heading(texts.get("panel-problems"));
        if self.problems.is_empty() {
            ui.label(texts.get("problems-none"));
        }
        for problem in &self.problems {
            let mut text = egui::RichText::new(messages::problem(texts, *problem));
            if problem.is_blocking() {
                text = text.color(ui.visuals().warn_fg_color);
            }
            match problem {
                // Clicking shows where the problem is.
                Problem::OutOfBounds(cell)
                | Problem::Misplaced(Face { cell, .. }, _)
                | Problem::Submerged(Face { cell, .. }, _)
                | Problem::Unconnected(Face { cell, .. }, _)
                | Problem::Idle(Face { cell, .. }, _)
                | Problem::UnpairedPortal(Face { cell, .. }, _)
                | Problem::Unreachable(cell) => {
                    if ui.link(text).clicked() {
                        self.viewport.look_at(*cell);
                    }
                }
                Problem::Empty
                | Problem::MissingStart
                | Problem::MissingExit
                | Problem::Dark
                | Problem::TooFewLaunchers
                | Problem::TooManyOpenPortals(_)
                | Problem::TooManyLights => {
                    ui.label(text);
                }
            }
        }

        ui.add_space(10.0);
        ui.heading(texts.get("panel-controls"));
        for id in [
            "control-select",
            "control-add",
            "control-wall",
            "control-volume",
            "control-move",
            "control-amount",
            "control-paint",
            "control-carry",
            "control-turn",
            "control-arrows",
            "control-ends",
            "control-spot",
            "control-connect",
            "control-keys",
            "control-copy",
            "control-style",
            "control-orbit",
            "control-pan",
            "control-zoom",
        ] {
            ui.label(texts.get(id));
        }
        ui.add_space(10.0);
        ui.weak(texts.get("disclaimer"));
        if field.lost_focus() {
            self.commit_name();
        }
        chosen
    }

    /// Question about unsaved changes.
    fn show_confirmation(&mut self, ctx: &egui::Context) {
        let Some(departure) = self.confirming else {
            return;
        };
        let texts = &self.texts;
        let name = self.document.level().name.as_str();
        let mut save = false;
        let mut discard = false;
        let mut cancel = false;
        let response = egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading(texts.get("confirm-title"));
            ui.label(texts.with("confirm-text", "name", name));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                save = ui.button(texts.get("confirm-save")).clicked();
                discard = ui.button(texts.get("confirm-discard")).clicked();
                cancel = ui.button(texts.get("cancel")).clicked();
            });
        });
        if save {
            self.confirming = None;
            self.after_saving = Some(departure);
            self.save();
        } else if discard {
            self.confirming = None;
            self.depart(departure);
        } else if cancel || response.should_close() {
            self.confirming = None;
        }
    }

    /// Offer to bring back work lost in a crash.
    fn show_recovery(&mut self, ctx: &egui::Context) {
        let Some(found) = self.recovered.first() else {
            return;
        };
        let texts = &self.texts;
        let mut accept = false;
        let mut discard = false;
        egui::Modal::new(egui::Id::unique("recover")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading(texts.get("recover-title"));
            ui.label(texts.with("recover-text", "name", found.level.name.as_str()));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                accept = ui.button(texts.get("recover-accept")).clicked();
                discard = ui.button(texts.get("recover-discard")).clicked();
            });
        });
        if discard {
            self.recovered.remove(0).discard();
        } else if accept {
            let found = self.recovered.remove(0);
            let document = Document::unsaved(found.level.clone());
            self.replace(document, found.project.clone());
            // The old copy goes away only after a new one exists.
            if let Some(autosave) = &mut self.autosave {
                match autosave.copy(self.document.level(), self.revision) {
                    Ok(()) => found.discard(),
                    Err(error) => {
                        let reason = messages::project(&self.texts, &error);
                        self.complain("error-autosave", reason);
                    }
                }
            }
            // Other sessions stay on disk and are offered the next time.
            self.recovered.clear();
        }
    }

    /// Keeps the title of the window up to date.
    fn update_title(&mut self, ctx: &egui::Context) {
        let title = format!(
            "{}{} - {}",
            self.document.level().name,
            if self.document.is_modified() { "*" } else { "" },
            self.texts.get("app-title"),
        );
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    /// Makes the automatic copy when it is time.
    fn update_autosave(&mut self, ctx: &egui::Context) {
        if !self.document.is_modified() {
            return;
        }
        if let Some(autosave) = &mut self.autosave
            && let Err(error) = autosave.update(self.document.level(), self.revision)
        {
            let reason = messages::project(&self.texts, &error);
            self.complain("error-autosave", reason);
        }
        // The window only redraws when something happens, so it must be woken
        // up for the next copy.
        ctx.request_repaint_after(INTERVAL);
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_dialog();
        if ctx.input(|input| input.viewport().close_requested())
            && !self.quitting
            && self.document.is_modified()
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.confirming = Some(Departure::Quit);
        }
        self.update_autosave(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut action = self.shortcut(&ctx);
        egui::Panel::top("tools").show(ui, |ui| {
            let chosen = egui::MenuBar::new().ui(ui, |ui| self.menus(ui)).inner;
            action = action.or(chosen);
            let chosen = ui.horizontal_wrapped(|ui| self.tools(ui)).inner;
            action = action.or(chosen);
            ui.add_space(4.0);
            if let Some(notice) = self.notice.clone() {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(ui.visuals().error_fg_color, notice);
                    if ui.small_button(self.texts.get("close")).clicked() {
                        self.notice = None;
                    }
                });
            }
        });
        egui::Panel::right("information")
            .default_size(270.0)
            .show(ui, |ui| {
                let chosen = egui::ScrollArea::vertical().show(ui, |ui| self.side_panel(ui));
                action = action.or(chosen.inner);
            });
        egui::Panel::left("elements")
            .default_size(270.0)
            .show(ui, |ui| {
                if self.viewport.picture(ElementKind::Door).is_some() {
                    egui::Panel::bottom("named").show(ui, |ui| {
                        let name = self
                            .named
                            .map(|kind| self.texts.get(messages::element(kind)));
                        let name = name.unwrap_or_default().to_uppercase();
                        ui.vertical_centered(|ui| ui.strong(name));
                    });
                }
                let chosen = egui::ScrollArea::vertical().show(ui, |ui| self.palette(ui));
                action = action.or(chosen.inner);
            });
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let (changed, response) = self.viewport.show(ui, &mut self.document);
            if changed {
                self.changed();
            }
            action = action.or(self.context_menu(&response));
        });
        if let Some(action) = action {
            self.run(action);
        }
        self.clipboard(&ctx);

        self.show_recovery(&ctx);
        self.show_confirmation(&ctx);
        if let Some(job) = &mut self.job
            && !job.show(&ctx, &self.texts)
        {
            self.job = None;
        }
        self.update_title(&ctx);
    }
}

/// Finds Portal where the settings say, or through Steam.
fn find_portal(settings: &Settings) -> Result<PortalInstall, InstallError> {
    match &settings.portal_folder {
        Some(folder) => PortalInstall::at(folder),
        None => PortalInstall::detect(),
    }
}

/// The level a new project starts with: a room with a way in, a way out and light.
fn new_level(texts: &Texts) -> Level {
    let mut level = Level::room(texts.get("untitled"), NEW_ROOM);
    level.starting_gun = StartingGun::Full;
    for (kind, cell, side) in [
        (ElementKind::Entrance, Cell::new(0, 2, 0), Side::West),
        (ElementKind::Exit, Cell::new(3, 5, 0), Side::North),
        // Its light.
        (ElementKind::ObservationRoom, Cell::new(5, 2, 1), Side::East),
    ] {
        let facing = Facing::East;
        level.place(Face { cell, side }, Element::new(kind, facing));
    }
    level
}

/// Adds the extension of our projects if the user did not type it.
fn with_extension(path: PathBuf) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if name.to_lowercase().ends_with(&format!(".{EXTENSION}")) {
        return path;
    }
    // Avoids "level.json.lti.json" when the dialog adds half of it.
    let base = name.strip_suffix(".json").unwrap_or(&name);
    let base = base.strip_suffix(".lti").unwrap_or(base);
    path.with_file_name(format!("{base}.{EXTENSION}"))
}

/// Suggests a file name for a level, without characters systems refuse.
fn file_name(level: &str) -> String {
    let name: String = level
        .chars()
        .map(|c| {
            if c.is_control() || r#"\/:*?"<>|"#.contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let path = Path::new(&name);
    let base = path.file_name().unwrap_or(OsStr::new("level"));
    format!("{}.{EXTENSION}", base.to_string_lossy())
}

#[cfg(test)]
mod tests;
