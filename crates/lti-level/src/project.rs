//! Project file: a readable, versioned JSON document.

use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::element::{
    CubeType, Element, ElementKind, Hazard, StartingGun, Trace, always, one, usual_tilt,
};
use crate::grid::{Cell, Facing, Side};
use crate::level::{Face, Level, Surface};
use crate::link::Connection;
use crate::music::Song;

/// Value of the `format` field, used to recognize our own files.
pub const FORMAT_NAME: &str = "legacy-testing-initiative";

/// Value of the `format` field before the program was renamed. Still read, never written.
const OLD_FORMAT_NAME: &str = "super-glados-maker";

/// Newest version of the project format this build can read and write.
///
/// Version 1 had a `player_start` instead of elements, and version 2 had no
/// connections: every button opened every door. Version 4 added elements that
/// older builds do not know. Up to that one, glass and grates were always at an edge, and
/// emancipation grids always went up to the ceiling. Up to version 5, the companion cube
/// was another element, panels on the floor were pillars and lifts could be of concrete. Up
/// to version 6, portals on walls were always upright, whatever `facing` said. Up to version
/// 7, toxic goo was in a hole of its own under each floor that had it. Version 9 added the
/// walls with a hole, and version 10 the other fields of emancipation grids.
/// Version 11 added flip panels and diagonal walls, and version 12 the
/// music.
pub const FORMAT_VERSION: u32 = 12;

/// Reasons why a project cannot be read or written.
#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    /// The file system refused the operation.
    #[error("could not access the project file: {0}")]
    Io(#[from] std::io::Error),
    /// The document is not valid JSON or has unexpected fields.
    #[error("the project file is malformed: {0}")]
    Malformed(#[from] serde_json::Error),
    /// The document is JSON, but not one of our projects.
    #[error("this is not a Legacy Testing Initiative project")]
    WrongFormat,
    /// The project was saved by a version we do not know.
    #[error("project version {0} is not supported (newest known: {FORMAT_VERSION})")]
    UnsupportedVersion(u32),
}

/// The part of the document that is stable across every version.
#[derive(Deserialize)]
struct Header {
    format: String,
    version: u32,
}

/// The document, exactly as stored on disk.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    format: String,
    version: u32,
    name: String,
    /// Only in version 1.
    #[serde(default, skip_serializing)]
    player_start: Option<PlayerStart>,
    #[serde(default)]
    starting_gun: StartingGun,
    #[serde(default)]
    music: Option<Song>,
    open_cells: Vec<Cell>,
    surfaces: Vec<PaintedFace>,
    #[serde(default)]
    elements: Vec<PlacedElement>,
    #[serde(default)]
    connections: Vec<Connection>,
}

/// A face whose surface differs from the default.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PaintedFace {
    cell: Cell,
    side: Side,
    surface: Surface,
}

/// Where the player appeared in version 1.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayerStart {
    cell: Cell,
    facing: Facing,
}

/// An element and the face it is attached to.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlacedElement {
    kind: ElementKind,
    cell: Cell,
    side: Side,
    facing: Facing,
    #[serde(default, skip_serializing_if = "is_zero")]
    seconds: u8,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    height: u8,
    #[serde(default, skip_serializing_if = "is_usual_cube")]
    cube: CubeType,
    #[serde(default = "always", skip_serializing_if = "Clone::clone")]
    respawn: bool,
    #[serde(default, skip_serializing_if = "no_angle")]
    angle: u16,
    #[serde(default, skip_serializing_if = "is_zero")]
    number: u8,
    #[serde(default = "usual_tilt", skip_serializing_if = "is_usual_tilt")]
    tilt: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    low: u8,
    #[serde(default, skip_serializing_if = "are_zero")]
    sides: [u8; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    active: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    aside: Option<Facing>,
    #[serde(default, skip_serializing_if = "is_usual_trace")]
    trace: Trace,
    #[serde(default, skip_serializing_if = "is_usual_hazard")]
    hazard: Hazard,
    /// Whether a lift accepted portals, up to version 5.
    #[serde(default, skip_serializing)]
    concrete: bool,
    /// The first files of version 3 could ask for only one of the buttons of a
    /// door. Now it always waits for all of them.
    #[serde(default, skip_serializing)]
    #[expect(dead_code, reason = "only accepted so that those files still open")]
    logic: Option<serde::de::IgnoredAny>,
}

/// Tells whether a time or a number does not need to be written.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde asks for a reference"
)]
const fn is_zero(value: &u8) -> bool {
    *value == 0
}

/// Tells whether how wide a pane is does not need to be written.
const fn are_zero(sides: &[u8; 2]) -> bool {
    matches!(sides, [0, 0])
}

/// Tells whether a slope does not need to be written.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde asks for a reference"
)]
const fn is_usual_tilt(tilt: &u8) -> bool {
    *tilt == usual_tilt()
}

/// Tells whether how the connections are shown does not need to be written.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde asks for a reference"
)]
fn is_usual_trace(trace: &Trace) -> bool {
    *trace == Trace::default()
}

/// Tells whether what an emancipation grid does does not need to be written.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde asks for a reference"
)]
fn is_usual_hazard(hazard: &Hazard) -> bool {
    *hazard == Hazard::default()
}

/// Tells whether what a cube is does not need to be written.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde asks for a reference"
)]
fn is_usual_cube(cube: &CubeType) -> bool {
    *cube == CubeType::default()
}

/// Tells whether an angle does not need to be written.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde asks for a reference"
)]
const fn no_angle(angle: &u16) -> bool {
    *angle == 0
}

/// Tells whether a height does not need to be written.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde asks for a reference"
)]
const fn is_one(height: &u8) -> bool {
    *height == one()
}

/// Takes out the elements that no longer exist, so that files with them still open, and
/// makes the companion cube of older versions a type of cube.
fn retire(project: &mut serde_json::Value) {
    if let Some(elements) = project
        .get_mut("elements")
        .and_then(serde_json::Value::as_array_mut)
    {
        for element in elements.iter_mut() {
            if element.get("kind").and_then(serde_json::Value::as_str) == Some("companion_cube") {
                element["kind"] = "cube".into();
                element["cube"] = "companion".into();
            }
        }
        elements.retain(|element| {
            let kind = element.get("kind").and_then(serde_json::Value::as_str);
            !matches!(
                kind,
                Some("catwalk" | "chamber_sign" | "exit_sign" | "picture")
            )
        });
    }
}

impl Level {
    /// Serializes the level as a project document.
    ///
    /// # Errors
    ///
    /// Fails only if the JSON encoder fails.
    pub fn to_json(&self) -> Result<String, ProjectError> {
        let project = Project {
            format: FORMAT_NAME.to_owned(),
            version: FORMAT_VERSION,
            name: self.name.clone(),
            player_start: None,
            starting_gun: self.starting_gun,
            music: self.music,
            open_cells: self.open_cells().collect(),
            surfaces: self
                .painted_faces()
                .map(|(Face { cell, side }, surface)| PaintedFace {
                    cell,
                    side,
                    surface,
                })
                .collect(),
            elements: self
                .elements()
                .map(|(Face { cell, side }, element)| PlacedElement {
                    kind: element.kind,
                    cell,
                    side,
                    facing: element.facing,
                    seconds: element.seconds,
                    height: element.height,
                    cube: element.cube,
                    respawn: element.respawn,
                    angle: element.angle,
                    number: element.number,
                    tilt: element.tilt,
                    low: element.low,
                    sides: element.sides,
                    active: element.active,
                    aside: element.aside,
                    trace: element.trace,
                    hazard: element.hazard,
                    concrete: false,
                    logic: None,
                })
                .collect(),
            connections: self.connections().collect(),
        };
        let mut json = serde_json::to_string_pretty(&project)?;
        json.push('\n');
        Ok(json)
    }

    /// Reads a level from a project document.
    ///
    /// # Errors
    ///
    /// Fails if the text is not a project or comes from an unknown version.
    pub fn from_json(json: &str) -> Result<Self, ProjectError> {
        // The header is read first, so a newer file gives a version error
        // instead of a confusing complaint about unknown fields.
        let mut value: serde_json::Value = serde_json::from_str(json)?;
        let header = Header::deserialize(&value).map_err(|_| ProjectError::WrongFormat)?;
        if ![FORMAT_NAME, OLD_FORMAT_NAME].contains(&header.format.as_str()) {
            return Err(ProjectError::WrongFormat);
        }
        if !(1..=FORMAT_VERSION).contains(&header.version) {
            return Err(ProjectError::UnsupportedVersion(header.version));
        }

        retire(&mut value);
        let project = Project::deserialize(value)?;
        let mut level = Self::new(project.name);
        level.starting_gun = project.starting_gun;
        level.music = project.music;
        if let Some(PlayerStart { cell, facing }) = project.player_start {
            let kind = ElementKind::Start;
            let side = Side::Down;
            level.set_element(Face { cell, side }, Some(Element::new(kind, facing)));
        }
        for cell in project.open_cells {
            level.open_cell(cell);
        }
        for PaintedFace {
            cell,
            side,
            surface,
        } in project.surfaces
        {
            level.set_surface(Face { cell, side }, surface);
        }
        for PlacedElement {
            kind,
            cell,
            side,
            facing,
            seconds,
            height,
            cube,
            respawn,
            angle,
            number,
            tilt,
            low,
            sides,
            active,
            aside,
            trace,
            hazard,
            concrete,
            ..
        } in project.elements
        {
            let mut element = Element {
                kind,
                facing,
                seconds,
                height,
                cube,
                respawn,
                angle,
                number,
                tilt,
                low,
                sides,
                active,
                aside,
                trace,
                hazard,
            };
            if header.version < 5 && kind.is_thin() {
                // What these were before there was a choice.
                let Element { height, aside, .. } = Element::new(kind, facing);
                element.aside = aside;
                if !kind.is_pane() {
                    element.height = height;
                }
            }
            let face = Face { cell, side };
            if header.version < 7 && kind.is_portal() && !matches!(side, Side::Up | Side::Down) {
                element.facing = Facing::East;
            }
            if header.version < 6 && kind == ElementKind::Panel && side == Side::Down {
                element.kind = ElementKind::Pillar;
            }
            // One that moves when somebody steps on it can only be of glass now.
            if concrete && project.connections.iter().any(|link| link.to == face) {
                element.kind = ElementKind::Panel;
                level.set_surface(face, Surface::Portal);
            }
            level.set_element(face, Some(element));
        }
        if header.version < 8 {
            level.dig_goo();
        }
        for connection in project.connections {
            level.set_connection(connection, true);
        }
        if header.version == 2 {
            let faces: Vec<Face> = level.elements().map(|(face, _)| face).collect();
            for (index, a) in faces.iter().enumerate() {
                for b in &faces[index + 1..] {
                    level.toggle_connection(*a, *b);
                }
            }
        }
        // A damaged file must not bring connections between other things.
        level.prune();
        Ok(level)
    }

    /// Digs the holes that toxic goo made by itself in older files, and leaves one element in
    /// each pool.
    fn dig_goo(&mut self) {
        let goo = self.elements().filter(|(_, e)| e.kind == ElementKind::Goo);
        let goo: Vec<_> = goo.collect();
        for (face, _) in &goo {
            self.set_element(*face, None);
            self.open_cell(face.cell.neighbor(Side::Down));
        }
        for (face, element) in goo {
            let cell = face.cell.neighbor(Side::Down);
            if !self.goo().contains_key(&cell) {
                self.set_element(Face { cell, ..face }, Some(element));
            }
        }
    }

    /// Loads a project from disk.
    ///
    /// # Errors
    ///
    /// Fails if the file cannot be read or is not a valid project.
    pub fn load(path: &Path) -> Result<Self, ProjectError> {
        Self::from_json(&std::fs::read_to_string(path)?)
    }

    /// Saves the project to disk.
    ///
    /// The document goes to a temporary file that then replaces the old one, so
    /// a crash halfway never destroys the previous version.
    ///
    /// # Errors
    ///
    /// Fails if the folder is not writable.
    pub fn save(&self, path: &Path) -> Result<(), ProjectError> {
        let json = self.to_json()?;
        let folder = match path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        };
        let mut builder = tempfile::Builder::new();
        builder.prefix(".lti-");
        // Temporary files are private by default. A project is an ordinary
        // document, so it gets the permissions the user normally applies.
        #[cfg(unix)]
        builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o666));
        let mut file = builder.tempfile_in(folder)?;
        file.write_all(json.as_bytes())?;
        file.as_file().sync_all()?;
        file.persist(path).map_err(|error| error.error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A room with one painted face, to exercise every field.
    fn sample() -> Level {
        let mut level = Level::room("Câmara 00", [2, 1, 1]);
        level.set_surface(
            Face {
                cell: Cell::new(0, 0, 0),
                side: Side::North,
            },
            Surface::NoPortal,
        );
        level.starting_gun = StartingGun::Blue;
        level.music = Some(Song::DegreesKelvin);
        let [button, door] = [0, 1].map(|x| Face {
            cell: Cell::new(x, 0, 0),
            side: Side::Down,
        });
        let element = Element {
            seconds: 10,
            height: 3,
            cube: CubeType::Sphere,
            respawn: false,
            angle: 45,
            number: 7,
            tilt: 30,
            low: 2,
            active: Some(false),
            aside: Some(Facing::North),
            trace: Trace::Sign,
            hazard: Hazard::Force,
            ..Element::new(ElementKind::PedestalButton, Facing::East)
        };
        level.set_element(button, Some(element));
        let element = Element::new(ElementKind::Door, Facing::East);
        level.set_element(door, Some(element));
        assert!(level.toggle_connection(button, door));
        level
    }

    #[test]
    fn json_round_trip_keeps_everything() {
        let level = sample();
        let json = level.to_json().unwrap();
        assert_eq!(Level::from_json(&json).unwrap(), level);
    }

    #[test]
    fn retired_elements_are_left_out() {
        let old = r#"{
            "format": "legacy-testing-initiative", "version": 4, "name": "test",
            "open_cells": ["0 0 0"], "surfaces": [], "elements": [
                { "kind": "catwalk", "cell": "0 0 0", "side": "west", "facing": "east" },
                { "kind": "picture", "cell": "0 0 0", "side": "up", "facing": "east", "picture": "cake" },
                { "kind": "chamber_sign", "cell": "0 0 0", "side": "west", "facing": "east", "number": 7 },
                { "kind": "cube", "cell": "0 0 0", "side": "down", "facing": "east" }
            ]
        }"#;
        let level = Level::from_json(old).unwrap();
        let kinds: Vec<_> = level.elements().map(|(_, element)| element.kind).collect();
        assert_eq!(kinds, [ElementKind::Cube]);
    }

    #[test]
    fn thin_elements_of_version_4_stay_as_they_were() {
        let text = |version: u32| {
            format!(
                r#"{{
                    "format": "legacy-testing-initiative", "version": {version}, "name": "test",
                    "open_cells": ["0 0 0", "1 0 0"], "surfaces": [], "elements": [
                        {{ "kind": "glass", "cell": "0 0 0", "side": "down", "facing": "north", "height": 2 }},
                        {{ "kind": "emancipation_grid", "cell": "1 0 0", "side": "down", "facing": "east" }}
                    ]
                }}"#
            )
        };
        let look = |version| {
            let level = Level::from_json(&text(version)).unwrap();
            let elements = level.elements().map(|(_, e)| (e.height, e.aside.is_some()));
            elements.collect::<Vec<_>>()
        };
        assert_eq!(look(4), [(2, true), (0, false)]);
        assert_eq!(look(5), [(2, false), (1, false)]);
    }

    #[test]
    fn pistons_and_cubes_of_version_5_become_what_they_were() {
        let old = r#"{
            "format": "legacy-testing-initiative", "version": 5, "name": "test",
            "open_cells": ["0 0 0", "1 0 0", "2 0 0", "3 0 0", "4 0 0"],
            "surfaces": [{ "cell": "1 0 0", "side": "down", "surface": "no_portal" }],
            "elements": [
                { "kind": "panel", "cell": "0 0 0", "side": "down", "facing": "east" },
                { "kind": "lift", "cell": "1 0 0", "side": "down", "facing": "east", "concrete": true },
                { "kind": "lift", "cell": "2 0 0", "side": "down", "facing": "east", "concrete": true },
                { "kind": "companion_cube", "cell": "3 0 0", "side": "down", "facing": "east" },
                { "kind": "floor_button", "cell": "4 0 0", "side": "down", "facing": "east" },
                { "kind": "panel", "cell": "0 0 0", "side": "west", "facing": "east" },
                { "kind": "blue_portal", "cell": "3 0 0", "side": "north", "facing": "north" }
            ],
            "connections": [
                { "from": { "cell": "4 0 0", "side": "down" }, "to": { "cell": "1 0 0", "side": "down" } }
            ]
        }"#;
        let level = Level::from_json(old).unwrap();
        let at = |x, side| Face {
            cell: Cell::new(x, 0, 0),
            side,
        };
        let element = |x| level.element(at(x, Side::Down)).unwrap();
        assert_eq!(element(0).kind, ElementKind::Pillar);
        assert_eq!(element(1).kind, ElementKind::Panel);
        assert_eq!(level.surface(at(1, Side::Down)), Surface::Portal);
        assert!(!level.starts_active(at(1, Side::Down)));
        assert_eq!(element(2).kind, ElementKind::Lift);
        assert_eq!(element(3).kind, ElementKind::Cube);
        assert_eq!(element(3).cube, CubeType::Companion);
        let wall = level.element(at(0, Side::West)).unwrap();
        assert_eq!(wall.kind, ElementKind::Panel);
        // Portals on walls were always upright.
        let wall = at(3, Side::North);
        assert_eq!(level.element(wall).unwrap().top(wall), Side::Up);
        assert_eq!(Level::from_json(&level.to_json().unwrap()).unwrap(), level);
    }

    #[test]
    fn goo_of_version_7_becomes_a_pit() {
        let old = r#"{
            "format": "legacy-testing-initiative", "version": 7, "name": "test",
            "open_cells": ["0 0 0", "1 0 0", "2 0 0", "3 0 0"], "surfaces": [], "elements": [
                { "kind": "goo", "cell": "0 0 0", "side": "down", "facing": "east" },
                { "kind": "goo", "cell": "1 0 0", "side": "down", "facing": "east" },
                { "kind": "goo", "cell": "3 0 0", "side": "down", "facing": "east" }
            ]
        }"#;
        let level = Level::from_json(old).unwrap();
        let pit = [0, 1, 3].map(|x| (Cell::new(x, 0, -1), true));
        assert_eq!(level.goo(), pit.into());
        // One for each pool.
        assert_eq!(level.elements().count(), 2);
        assert_eq!(Level::from_json(&level.to_json().unwrap()).unwrap(), level);
    }

    #[test]
    fn version_1_is_still_readable() {
        let old = r#"{
            "format": "super-glados-maker", "version": 1, "name": "test",
            "player_start": { "cell": "0 0 0", "facing": "east" },
            "open_cells": ["0 0 0"], "surfaces": []
        }"#;
        let level = Level::from_json(old).unwrap();
        assert_eq!(level, Level::room("test", [1, 1, 1]));
    }

    #[test]
    fn the_old_choice_of_logic_is_ignored() {
        let json = sample().to_json().unwrap();
        let old = json.replace(
            "\"kind\": \"door\",",
            "\"kind\": \"door\", \"logic\": \"any\",",
        );
        assert_ne!(old, json);
        assert_eq!(Level::from_json(&old).unwrap(), sample());
    }

    #[test]
    fn in_version_2_every_button_opened_every_door() {
        let newer = sample().to_json().unwrap();
        let mut old: serde_json::Value = serde_json::from_str(&newer).unwrap();
        old["version"] = 2.into();
        old.as_object_mut().unwrap().remove("connections");
        assert_eq!(Level::from_json(&old.to_string()).unwrap(), sample());
    }

    #[test]
    fn save_replaces_an_existing_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("level.lti.json");
        Level::room("old", [1, 1, 1]).save(&path).unwrap();
        sample().save(&path).unwrap();
        assert_eq!(Level::load(&path).unwrap(), sample());
        // No temporary file may be left behind.
        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
    }

    #[test]
    fn foreign_and_newer_files_are_rejected() {
        let check = |json: &str| Level::from_json(json).unwrap_err();
        assert!(matches!(check("{"), ProjectError::Malformed(_)));
        assert!(matches!(check("{}"), ProjectError::WrongFormat));
        assert!(matches!(
            check(r#"{"format":"other","version":1}"#),
            ProjectError::WrongFormat
        ));
        assert!(matches!(
            check(r#"{"format":"legacy-testing-initiative","version":99,"new_field":true}"#),
            ProjectError::UnsupportedVersion(99)
        ));
    }
}
