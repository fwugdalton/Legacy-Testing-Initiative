//! Compiles maps with the official Valve tools.
//!
//! The tools are never bundled: [`install`] finds them in the user's own Portal
//! folder. [`runner`] knows how to start them on each operating system,
//! [`pipeline`] runs them in order, and [`log`] turns their output into
//! diagnostics. [`cubemaps`] adds the reflections, [`launch`] opens the game on the finished
//! map, and [`bonus`] puts it in the list of bonus maps and in a file to share.

pub mod bonus;
pub mod cubemaps;
pub mod install;
pub mod launch;
pub mod log;
pub mod pipeline;
pub mod runner;

pub use install::{InstallError, MapName, PortalInstall};
pub use log::Diagnostic;
pub use pipeline::{Cancel, CompileError, Compiler, Event, Profile, TemporaryBuild, Tool};
pub use runner::{Runner, RunnerError};

/// Folder where the program keeps its own data, such as the Wine prefix.
///
/// Returns `None` if the system does not tell where the user data lives.
#[must_use]
pub fn data_dir() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| Some(std::env::home_dir()?.join(".local/share")))
    };
    base.map(|folder| folder.join("legacy-testing-initiative"))
}
