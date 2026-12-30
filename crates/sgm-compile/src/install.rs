//! Locates the Portal installation and the compile tools inside it.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// Steam application id of Portal.
pub const PORTAL_APP_ID: u32 = 400;

/// Prefix of every map we install. No original map starts with it, so an
/// original file can never be overwritten.
pub const MAP_PREFIX: &str = "sgm_";

/// Reasons why a Portal installation cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    /// Steam was not found.
    #[error("could not find Steam: {0}")]
    SteamNotFound(String),
    /// Steam exists, but Portal is not installed.
    #[error("Portal is not installed in any Steam library")]
    PortalNotFound,
    /// The folder does not look like Portal.
    #[error("{0} is not a Portal folder (portal/gameinfo.txt is missing)")]
    NotPortal(PathBuf),
    /// The game is there, but the tools are not.
    ///
    /// Expected with the native Linux build, which has no Windows programs.
    #[error("the compile tool {0} is missing; on Linux, set Portal to run with Proton in Steam")]
    ToolsMissing(PathBuf),
}

/// A Portal folder that contains the game and its compile tools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortalInstall {
    /// Folder that holds `hl2.exe`, `bin` and `portal`.
    root: PathBuf,
    /// Folder of the Steam client, when Portal was found through it.
    steam: Option<PathBuf>,
}

impl PortalInstall {
    /// Finds Portal in the Steam libraries of the current user.
    ///
    /// # Errors
    ///
    /// Fails if Steam, Portal or the compile tools are missing.
    pub fn detect() -> Result<Self, InstallError> {
        let not_found = |error: steamlocate::Error| InstallError::SteamNotFound(error.to_string());
        let steam = steamlocate::SteamDir::locate().map_err(not_found)?;
        let (app, library) = steam
            .find_app(PORTAL_APP_ID)
            .map_err(not_found)?
            .ok_or(InstallError::PortalNotFound)?;
        let mut install = Self::at(library.resolve_app_dir(&app))?;
        install.steam = Some(steam.path().to_path_buf());
        Ok(install)
    }

    /// Uses a folder informed by the user.
    ///
    /// # Errors
    ///
    /// Fails if the folder is not Portal or has no compile tools.
    pub fn at(root: impl Into<PathBuf>) -> Result<Self, InstallError> {
        let install = Self {
            root: root.into(),
            steam: None,
        };
        if !install.game_dir().join("gameinfo.txt").is_file() {
            return Err(InstallError::NotPortal(install.root));
        }
        for tool in ["vbsp.exe", "vvis.exe", "vrad.exe"] {
            let path = install.tool(tool);
            if !path.is_file() {
                return Err(InstallError::ToolsMissing(path));
            }
        }
        Ok(install)
    }

    /// Main folder of the game.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Folder of the Steam client, if known.
    #[must_use]
    pub fn steam(&self) -> Option<&Path> {
        self.steam.as_deref()
    }

    /// Folder with `gameinfo.txt`, which the tools receive as `-game`.
    #[must_use]
    pub fn game_dir(&self) -> PathBuf {
        self.root.join("portal")
    }

    /// Full path of a program in the `bin` folder.
    #[must_use]
    pub fn tool(&self, file_name: &str) -> PathBuf {
        self.root.join("bin").join(file_name)
    }

    /// Copies a compiled map to the game under the name `map`.
    ///
    /// The type of `map` guarantees our prefix.
    ///
    /// # Errors
    ///
    /// Fails if the maps folder is not writable.
    pub fn install_map(&self, bsp: &Path, map: &MapName) -> io::Result<()> {
        let folder = self.game_dir().join("maps");
        // Copied under a temporary name first, so the game never sees half a map.
        let partial = tempfile::Builder::new()
            .prefix(".sgm-")
            .tempfile_in(&folder)?;
        std::fs::copy(bsp, partial.path())?;
        partial
            .persist(folder.join(format!("{map}.bsp")))
            .map_err(|error| error.error)?;
        Ok(())
    }
}

/// Name of a map inside the game, always starting with [`MAP_PREFIX`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapName(String);

impl MapName {
    /// Derives a safe map name from the name of a level.
    ///
    /// The console splits commands at spaces and symbols, so only lowercase
    /// ASCII letters, digits and underscores are kept.
    #[must_use]
    pub fn from_level(level_name: &str) -> Self {
        let mut name = String::from(MAP_PREFIX);
        for c in level_name.chars() {
            if c.is_ascii_alphanumeric() {
                name.push(c.to_ascii_lowercase());
            } else if !name.ends_with('_') {
                name.push('_');
            }
            // Far below the engine limit for map paths.
            if name.len() >= 48 {
                break;
            }
        }
        let trimmed = name.trim_end_matches('_');
        if trimmed.len() < MAP_PREFIX.len() {
            // Names without any usable character, such as Cyrillic ones.
            return Self(format!("{MAP_PREFIX}level"));
        }
        Self(trimmed.to_owned())
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for MapName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Creates a folder that looks like Portal, with empty files.
    fn fake_portal(tools: &[&str]) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        for folder in ["bin", "portal/maps"] {
            std::fs::create_dir_all(root.path().join(folder)).unwrap();
        }
        std::fs::write(root.path().join("portal/gameinfo.txt"), "").unwrap();
        for tool in tools {
            std::fs::write(root.path().join("bin").join(tool), "").unwrap();
        }
        root
    }

    #[test]
    fn map_names_are_safe_for_the_console() {
        let map_name = |name| MapName::from_level(name).0;
        assert_eq!(map_name("Test Chamber 01"), "sgm_test_chamber_01");
        assert_eq!(map_name("a; quit"), "sgm_a_quit");
        assert_eq!(map_name("../../etc"), "sgm_etc");
        assert_eq!(map_name("Камера"), "sgm_level");
        assert_eq!(map_name(""), "sgm_level");
        assert!(map_name(&"x".repeat(500)).len() <= 48);
    }

    #[test]
    fn incomplete_folders_are_explained() {
        let empty = tempfile::tempdir().unwrap();
        assert!(matches!(
            PortalInstall::at(empty.path()),
            Err(InstallError::NotPortal(_))
        ));
        let native_linux = fake_portal(&[]);
        assert!(matches!(
            PortalInstall::at(native_linux.path()),
            Err(InstallError::ToolsMissing(_))
        ));
    }

    #[test]
    fn installing_a_map_replaces_only_our_own_file() {
        let root = fake_portal(&["vbsp.exe", "vvis.exe", "vrad.exe"]);
        let maps = root.path().join("portal/maps");
        std::fs::write(maps.join("testchmb_a_00.bsp"), "original").unwrap();
        let bsp = root.path().join("new.bsp");
        let install = PortalInstall::at(root.path()).unwrap();
        for content in ["first", "second"] {
            std::fs::write(&bsp, content).unwrap();
            let name = MapName::from_level("testchmb_a_00");
            install.install_map(&bsp, &name).unwrap();
        }
        let read = |name: &str| std::fs::read_to_string(maps.join(name)).unwrap();
        assert_eq!(read("sgm_testchmb_a_00.bsp"), "second");
        assert_eq!(read("testchmb_a_00.bsp"), "original");
        assert_eq!(std::fs::read_dir(&maps).unwrap().count(), 2);
    }
}
