//! Compiles the level in another thread and shows how it is going.

use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread::JoinHandle;

use eframe::egui;
use lti_compile::bonus::{self, Listing};
use lti_compile::{
    Cancel, CompileError, Compiler, Diagnostic, Event, MapName, PortalInstall, Profile, Runner,
    RunnerError, Tool, launch,
};

use crate::messages;
use crate::texts::Texts;

/// Reasons why the level could not be played.
#[derive(Debug)]
pub enum Failure {
    /// The compile tools cannot be started on this system.
    Runner(RunnerError),
    /// The compilation failed or was cancelled.
    Compile(CompileError),
    /// The map could not be copied to the game.
    InstallMap(io::Error),
    /// The file to share could not be written.
    Export(io::Error),
    /// Steam could not be started.
    Launch(io::Error),
}

/// What the background thread reports.
enum Message {
    Compiling(Event),
    Finished(Result<Vec<Diagnostic>, Failure>),
}

/// Everything the background thread needs.
pub struct Request {
    /// How the level appears in the list of bonus maps.
    pub listing: Listing,
    /// Text of the map.
    pub vmf: String,
    /// Name of the map in the game.
    pub map: MapName,
    /// Where Portal is.
    pub install: PortalInstall,
    /// Folder of the program, with the Wine prefix.
    pub data: PathBuf,
    /// Speed or quality.
    pub profile: Profile,
    /// Open the game at the end. Tests turn this off.
    pub launch: bool,
    /// File to share, if the level is being exported.
    pub export: Option<PathBuf>,
}

impl Request {
    /// Does the whole work. Runs in the background thread.
    fn run(self, cancel: &Cancel, on_event: impl FnMut(Event)) -> Result<Vec<Diagnostic>, Failure> {
        let runner = Runner::detect(&self.install, &self.data).map_err(Failure::Runner)?;
        let build = Compiler {
            install: &self.install,
            runner: &runner,
            profile: self.profile,
            data: &self.data,
        }
        .compile_text(&self.vmf, &self.map, cancel, on_event)
        .map_err(Failure::Compile)?;
        let bsp = &build.compiled.bsp;
        if let Some(file) = &self.export {
            bonus::write_package(bsp, &self.listing, &self.map, file).map_err(Failure::Export)?;
            self.install
                .install_bonus_map(bsp, &self.listing, &self.map)
        } else {
            self.install.install_map(bsp, &self.map)
        }
        .map_err(Failure::InstallMap)?;
        if self.launch {
            launch::play(&self.install, self.map.as_str()).map_err(Failure::Launch)?;
        }
        Ok(build.compiled.warnings)
    }
}

/// A compilation in progress or finished, shown in a dialog.
pub struct Job {
    map: MapName,
    /// File to share, if the level is being exported.
    export: Option<PathBuf>,
    cancel: Cancel,
    messages: Receiver<Message>,
    /// The background thread, until it is waited for.
    thread: Option<JoinHandle<()>>,
    /// Tool that is running and tenths of its current task.
    current: Option<(Tool, u8)>,
    /// Everything the tools printed.
    log: String,
    result: Option<Result<Vec<Diagnostic>, Failure>>,
}

impl Job {
    /// Starts the background thread.
    pub fn start(request: Request, ctx: &egui::Context) -> Self {
        let (sender, messages) = mpsc::channel();
        let cancel = Cancel::default();
        let (map, export) = (request.map.clone(), request.export.clone());
        let (thread_cancel, ctx) = (cancel.clone(), ctx.clone());
        let thread = std::thread::spawn(move || {
            // Sending only fails after the dialog is gone, when nobody is
            // interested anymore.
            let send = |message| {
                let _ = sender.send(message);
                ctx.request_repaint();
            };
            let result = request.run(&thread_cancel, |event| send(Message::Compiling(event)));
            send(Message::Finished(result));
        });
        Self {
            map,
            export,
            cancel,
            messages,
            thread: Some(thread),
            current: None,
            log: String::new(),
            result: None,
        }
    }

    /// Takes in what the thread reported since the last call.
    fn poll(&mut self) {
        loop {
            match self.messages.try_recv() {
                Ok(Message::Compiling(Event::Started(tool))) => self.current = Some((tool, 0)),
                Ok(Message::Compiling(Event::Progress(tool, step))) => {
                    self.current = Some((tool, step));
                }
                Ok(Message::Compiling(Event::Line(_, line))) => {
                    self.log.push_str(&line);
                    self.log.push('\n');
                }
                Ok(Message::Finished(result)) => self.result = Some(result),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    // The thread always reports a result before ending, unless
                    // it crashed. The dialog must not wait forever then.
                    self.result.get_or_insert_with(|| {
                        Err(Failure::Compile(CompileError::Workspace(
                            io::ErrorKind::Interrupted.into(),
                        )))
                    });
                    break;
                }
            }
        }
    }

    /// Fraction of the work already done. Each tool counts the same.
    fn progress(&self) -> f32 {
        let Some((tool, step)) = self.current else {
            return 0.0;
        };
        let finished = Tool::ALL.iter().take_while(|t| **t != tool).count();
        (finished as f32 + f32::from(step) / 10.0) / Tool::ALL.len() as f32
    }

    /// Result, once the work ended.
    #[cfg(all(test, unix))]
    pub const fn result(&self) -> Option<&Result<Vec<Diagnostic>, Failure>> {
        self.result.as_ref()
    }

    /// Shows the dialog. Returns `false` when it should be closed.
    pub fn show(&mut self, ctx: &egui::Context, texts: &Texts) -> bool {
        self.poll();
        let mut open = true;
        egui::Modal::new(egui::Id::unique("play")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.heading(texts.get(match self.export {
                Some(_) => "export-title",
                None => "build-title",
            }));
            ui.add_space(6.0);
            match &self.result {
                None => {
                    let status = match self.current {
                        _ if self.cancel.is_cancelled() => "build-cancelling",
                        None => "build-preparing",
                        Some((Tool::Vbsp, _)) => "build-vbsp",
                        Some((Tool::Vvis, _)) => "build-vvis",
                        Some((Tool::Vrad, _)) => "build-vrad",
                        Some((Tool::Cubemaps, _)) => "build-cubemaps",
                    };
                    ui.label(texts.get(status));
                    ui.add(egui::ProgressBar::new(self.progress()).animate(true));
                    ui.add_space(6.0);
                    let cancel = egui::Button::new(texts.get("cancel"));
                    if ui
                        .add_enabled(!self.cancel.is_cancelled(), cancel)
                        .clicked()
                    {
                        self.cancel.cancel();
                    }
                }
                Some(result) => {
                    match result {
                        Ok(warnings) => {
                            ui.label(texts.get(match self.export {
                                Some(_) => "export-done",
                                None => "build-done",
                            }));
                            if let Some(file) = &self.export {
                                ui.code(file.display().to_string());
                                ui.label(texts.get("export-hint"));
                            }
                            for line in messages::warnings(texts, warnings) {
                                ui.colored_label(ui.visuals().warn_fg_color, line);
                            }
                            if self.export.is_none() {
                                ui.add_space(6.0);
                                ui.weak(texts.get("build-hint"));
                                ui.code(format!("map {}", self.map));
                            }
                        }
                        Err(Failure::Compile(CompileError::Cancelled)) => {
                            ui.label(texts.get("build-cancelled"));
                        }
                        Err(failure) => {
                            if matches!(failure, Failure::Compile(_)) {
                                ui.label(texts.get("build-failed"));
                            }
                            for line in messages::failure(texts, failure) {
                                ui.colored_label(ui.visuals().error_fg_color, line);
                            }
                        }
                    }
                    ui.add_space(6.0);
                    if !self.log.is_empty() {
                        ui.collapsing(texts.get("build-details"), |ui| {
                            egui::ScrollArea::vertical()
                                .max_height(220.0)
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&self.log).monospace(),
                                        )
                                        .selectable(true),
                                    );
                                });
                        });
                        ui.add_space(6.0);
                    }
                    open = !ui.button(texts.get("close")).clicked();
                }
            }
        });
        if self.result.is_none() {
            // From the beginning, because the images flash as soon as the window of the game
            // opens. Over the dialog, which darkens the rest.
            egui::Area::new(egui::Id::unique("flashes"))
                .order(egui::Order::Tooltip)
                .anchor(egui::Align2::RIGHT_TOP, [-16.0, 16.0])
                .interactable(false)
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_max_width(300.0);
                        let color = ui.visuals().warn_fg_color;
                        let title = egui::RichText::new(texts.get("flashes-title")).color(color);
                        ui.label(title.heading().strong());
                        ui.label(texts.get("flashes-text"));
                    });
                });
        }
        open
    }
}

impl Drop for Job {
    /// Closing the program must not leave a tool running, so this waits for the
    /// thread to stop it. The thread notices the request almost at once.
    fn drop(&mut self) {
        self.cancel.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
