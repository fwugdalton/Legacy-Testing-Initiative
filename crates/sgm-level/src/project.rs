//! Project file: a readable, versioned JSON document.

use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::grid::{Cell, Side};
use crate::level::{Face, Level, PlayerStart, Surface};

/// Value of the `format` field, used to recognize our own files.
pub const FORMAT_NAME: &str = "super-glados-maker";

/// Newest version of the project format this build can read and write.
pub const FORMAT_VERSION: u32 = 1;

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
    #[error("this is not a Super GLaDOS Maker project")]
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

/// Version 1 of the document, exactly as stored on disk.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectV1 {
    format: String,
    version: u32,
    name: String,
    player_start: Option<PlayerStart>,
    open_cells: Vec<Cell>,
    surfaces: Vec<PaintedFace>,
}

/// A face whose surface differs from the default.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PaintedFace {
    cell: Cell,
    side: Side,
    surface: Surface,
}

impl Level {
    /// Serializes the level as a project document.
    ///
    /// # Errors
    ///
    /// Fails only if the JSON encoder fails.
    pub fn to_json(&self) -> Result<String, ProjectError> {
        let project = ProjectV1 {
            format: FORMAT_NAME.to_owned(),
            version: FORMAT_VERSION,
            name: self.name.clone(),
            player_start: self.player_start,
            open_cells: self.open_cells().collect(),
            surfaces: self
                .painted_faces()
                .map(|(Face { cell, side }, surface)| PaintedFace {
                    cell,
                    side,
                    surface,
                })
                .collect(),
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
        let value: serde_json::Value = serde_json::from_str(json)?;
        let header = Header::deserialize(&value).map_err(|_| ProjectError::WrongFormat)?;
        if header.format != FORMAT_NAME {
            return Err(ProjectError::WrongFormat);
        }
        // Future versions add a migration step for each older version here.
        if header.version != FORMAT_VERSION {
            return Err(ProjectError::UnsupportedVersion(header.version));
        }

        let project = ProjectV1::deserialize(value)?;
        let mut level = Self::new(project.name);
        level.player_start = project.player_start;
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
        Ok(level)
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
        builder.prefix(".sgm-");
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
        level
    }

    #[test]
    fn json_round_trip_keeps_everything() {
        let level = sample();
        let json = level.to_json().unwrap();
        assert_eq!(Level::from_json(&json).unwrap(), level);
    }

    #[test]
    fn save_replaces_an_existing_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("level.sgm.json");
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
            check(r#"{"format":"super-glados-maker","version":99,"new_field":true}"#),
            ProjectError::UnsupportedVersion(99)
        ));
    }
}
