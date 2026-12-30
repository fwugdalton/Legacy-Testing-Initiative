//! Starts Windows programs, directly or through Wine.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::install::{PORTAL_APP_ID, PortalInstall};

/// Reasons why the tools cannot be started on this system.
#[derive(Debug, thiserror::Error)]
pub enum RunnerError {
    /// Neither Proton nor Wine is available.
    #[error("neither Proton nor Wine was found; run Portal once with Proton or install Wine")]
    NotFound,
    /// The folder of the Wine prefix could not be created.
    #[error("could not create the Wine prefix folder: {0}")]
    Prefix(#[from] std::io::Error),
}

/// How Windows programs are executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Runner {
    /// Windows itself.
    Native,
    /// Wine, either from the system or from inside Proton.
    ///
    /// The `proton` script itself is not used: it discards the output of the
    /// program, which is where the tools report leaks, and it leaves the
    /// program running when the script is killed.
    Wine {
        /// Path of the `wine` program.
        program: PathBuf,
        /// Prefix reserved for the tools, separate from the one of the game.
        prefix: PathBuf,
    },
}

impl Runner {
    /// Chooses the best option for this system.
    ///
    /// On Linux, the Proton that already runs the game comes first and the Wine
    /// of the system second. The prefixes are created inside `data`.
    ///
    /// # Errors
    ///
    /// Fails if there is nothing able to run the tools.
    pub fn detect(install: &PortalInstall, data: &Path) -> Result<Self, RunnerError> {
        if cfg!(windows) {
            return Ok(Self::Native);
        }
        match find_proton_wine(install) {
            Some(program) => Self::wine(program, data.join("proton")),
            None => Self::system_wine(data),
        }
    }

    /// Uses the Wine installed in the system.
    ///
    /// # Errors
    ///
    /// Fails if there is no `wine` in the `PATH`.
    pub fn system_wine(data: &Path) -> Result<Self, RunnerError> {
        let program = std::env::var_os("PATH")
            .iter()
            .flat_map(std::env::split_paths)
            .map(|folder| folder.join("wine"))
            .find(|path| path.is_file())
            .ok_or(RunnerError::NotFound)?;
        Self::wine(program, data.join("wine"))
    }

    /// Creates the prefix folder and returns the runner that uses it.
    fn wine(program: PathBuf, prefix: PathBuf) -> Result<Self, RunnerError> {
        std::fs::create_dir_all(&prefix)?;
        Ok(Self::Wine { program, prefix })
    }

    /// Prepares a command that runs a Windows program.
    #[must_use]
    pub fn command(&self, program: &Path) -> Command {
        match self {
            Self::Native => Command::new(program),
            Self::Wine {
                program: wine,
                prefix,
            } => {
                let mut command = Command::new(wine);
                command
                    .arg(program)
                    .env("WINEPREFIX", prefix)
                    .env("WINEDEBUG", "-all")
                    // Avoids the offer to install Mono and Gecko in a new prefix.
                    .env("WINEDLLOVERRIDES", "mscoree,mshtml=");
                command
            }
        }
    }

    /// Converts a path of this system into one the Windows program accepts.
    #[must_use]
    pub fn windows_path(&self, path: &Path) -> OsString {
        match self {
            Self::Native => path.as_os_str().to_owned(),
            // Wine always maps the root folder to drive Z.
            Self::Wine { .. } => format!("Z:{}", path.to_string_lossy().replace('/', "\\")).into(),
        }
    }
}

/// Finds the Wine inside the Proton that Steam last used to run Portal.
///
/// Steam keeps a `config_info` file next to the prefix of each game. Some of
/// its lines are folders inside the Proton in use, which reveal its location.
fn find_proton_wine(install: &PortalInstall) -> Option<PathBuf> {
    // <library>/steamapps/common/Portal -> <library>/steamapps
    let steamapps = install.root().parent()?.parent()?;
    let info = steamapps
        .join("compatdata")
        .join(PORTAL_APP_ID.to_string())
        .join("config_info");
    let text = std::fs::read_to_string(info).ok()?;
    text.lines()
        .filter(|line| line.starts_with('/'))
        .flat_map(|line| Path::new(line).ancestors())
        .filter(|folder| folder.join("proton").is_file())
        // Old versions of Proton used `dist` instead of `files`.
        .flat_map(|folder| ["files", "dist"].map(|name| folder.join(name).join("bin/wine")))
        .find(|program| program.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_paths_become_drive_z() {
        let wine = Runner::Wine {
            program: "wine".into(),
            prefix: "/tmp/prefix".into(),
        };
        assert_eq!(
            wine.windows_path(Path::new("/home/user/My Maps/a.vmf")),
            "Z:\\home\\user\\My Maps\\a.vmf"
        );
        let path = Path::new("C:\\maps\\a.vmf");
        assert_eq!(Runner::Native.windows_path(path), path.as_os_str());
    }

    #[test]
    #[cfg(unix)]
    fn proton_is_found_through_the_game_prefix() {
        let library = tempfile::tempdir().unwrap();
        let root = library.path().join("steamapps/common/Portal");
        let proton = library.path().join("tools/Proton Test");
        let info = library.path().join("steamapps/compatdata/400");
        for folder in [
            &root.join("bin"),
            &root.join("portal"),
            &proton.join("files/bin"),
            &info,
        ] {
            std::fs::create_dir_all(folder).unwrap();
        }
        for file in [
            "portal/gameinfo.txt",
            "bin/vbsp.exe",
            "bin/vvis.exe",
            "bin/vrad.exe",
        ] {
            std::fs::write(root.join(file), "").unwrap();
        }
        let wine = proton.join("files/bin/wine");
        std::fs::write(proton.join("proton"), "").unwrap();
        std::fs::write(&wine, "").unwrap();
        std::fs::write(
            info.join("config_info"),
            format!("10.0-1\n{}/files/share/fonts/\n", proton.display()),
        )
        .unwrap();

        let install = PortalInstall::at(root).unwrap();
        assert_eq!(find_proton_wine(&install), Some(wine));
    }
}
