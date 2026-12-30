//! Compiles maps with the official Valve tools.
//!
//! The tools are never bundled: [`install`] finds them in the user's own Portal
//! folder. [`runner`] knows how to start them on each operating system,
//! [`pipeline`] runs them in order, and [`log`] turns their output into
//! diagnostics. [`launch`] opens the game on the finished map.

pub mod install;
pub mod launch;
pub mod log;
pub mod pipeline;
pub mod runner;

pub use install::{InstallError, MapName, PortalInstall};
pub use log::Diagnostic;
pub use pipeline::{Cancel, CompileError, Compiler, Event, Profile, Tool};
pub use runner::{Runner, RunnerError};
