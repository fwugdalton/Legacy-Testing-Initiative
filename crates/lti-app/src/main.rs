//! Legacy Testing Initiative: a level editor for Portal (2007).
//!
//! This crate is the only one that knows about windows and texts. `app` holds
//! the open level and the panels, `viewport` turns mouse movements into edits,
//! `play` compiles in the background, `autosave` protects against crashes and
//! `texts` provides the translations.
//!
//! The project is not affiliated with Valve.

// A desktop program should not open a console window on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autosave;
mod library;
mod messages;
mod play;
mod settings;
mod texts;
mod viewport;

use std::process::ExitCode;

use eframe::egui;

/// Opens the window. A level given in the command line is opened at once.
fn main() -> ExitCode {
    let file = std::env::args_os().nth(1).map(Into::into);
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/icon.png"));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon.unwrap_or_default())
            .with_app_id("legacy-testing-initiative")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([800.0, 500.0]),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Legacy Testing Initiative",
        options,
        Box::new(move |cc| {
            let mut app = app::App::new(cc, lti_compile::data_dir());
            if let Some(file) = file {
                app.open(file);
            }
            Ok(Box::new(app))
        }),
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // There is no window to show it in.
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
