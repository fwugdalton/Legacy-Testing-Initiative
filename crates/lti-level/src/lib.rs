//! Level model for Legacy Testing Initiative.
//!
//! This crate knows nothing about rendering, user interface or the Source
//! engine file formats. A level is a grid of cubic blocks: every block is solid
//! unless it was explicitly opened, so a level is always surrounded by matter.

mod clip;
mod document;
mod element;
mod goo;
mod grid;
mod level;
mod lights;
mod link;
mod music;
mod project;
mod sculpt;
mod validate;

pub use document::Document;
pub use element::{
    CubeType, Element, ElementKind, Hazard, MAX_LIFT, MAX_NUMBER, MAX_PANE, MAX_SECONDS,
    MAX_WINDOW, MIN_TILT, StartingGun, Trace,
};
pub use goo::GOO_DEPTH;
pub use grid::{BLOCK_SIZE, Cell, Facing, MAX_COORDINATE, ParseCellError, Side, starts_section};
pub use level::{Face, Level, Squares, Surface};
pub use lights::{Light, Line, MAX_DOTS, Plate};
pub use link::{Connection, MAX_BUTTONS};
pub use music::Song;
pub use project::{FORMAT_NAME, FORMAT_VERSION, ProjectError};
pub use validate::Problem;
