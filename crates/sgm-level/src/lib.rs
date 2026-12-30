//! Level model for Super GLaDOS Maker.
//!
//! This crate knows nothing about rendering, user interface or the Source
//! engine file formats. A level is a grid of cubic blocks: every block is solid
//! unless it was explicitly opened, so a level is always surrounded by matter.

mod document;
mod grid;
mod level;
mod project;
mod sculpt;
mod validate;

pub use document::Document;
pub use grid::{BLOCK_SIZE, Cell, Facing, MAX_COORDINATE, ParseCellError, Side};
pub use level::{Face, Level, PlayerStart, Surface};
pub use project::{FORMAT_NAME, FORMAT_VERSION, ProjectError};
pub use validate::Problem;
