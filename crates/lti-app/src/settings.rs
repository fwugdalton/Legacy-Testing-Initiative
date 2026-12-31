//! Choices of the user that last between sessions.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::texts::Language;

/// Name of the file inside the data folder of the program.
const FILE_NAME: &str = "settings.json";

/// The stored choices. Fields missing in the file get their default value.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Chosen language, or `None` to follow the system.
    pub language: Option<Language>,
    /// Folder of Portal, or `None` to find it through Steam.
    pub portal_folder: Option<PathBuf>,
    /// Compile with full quality.
    pub full_quality: bool,
    /// Whether the window is light, like the editor of Portal 2.
    pub light: bool,
}

impl Settings {
    /// Reads the settings. A missing or damaged file gives the defaults,
    /// because losing a preference must never prevent the program from opening.
    pub fn load(folder: &Path) -> Self {
        std::fs::read_to_string(folder.join(FILE_NAME))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Writes the settings.
    pub fn save(&self, folder: &Path) -> io::Result<()> {
        std::fs::create_dir_all(folder)?;
        let text = serde_json::to_string_pretty(self)?;
        std::fs::write(folder.join(FILE_NAME), text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_round_trip_and_damage() {
        let folder = tempfile::tempdir().unwrap();
        let settings = Settings {
            language: Some(Language::Russian),
            portal_folder: Some("/games/Portal".into()),
            full_quality: true,
            light: true,
        };
        settings.save(folder.path()).unwrap();
        assert_eq!(Settings::load(folder.path()), settings);
        std::fs::write(folder.path().join(FILE_NAME), "{oops").unwrap();
        assert_eq!(Settings::load(folder.path()), Settings::default());
    }
}
