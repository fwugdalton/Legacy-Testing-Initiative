//! Runs the three compile tools in order, and then the game for the reflections.

use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::install::{MapName, PortalInstall};
use crate::log::{Diagnostic, Parser, progress_steps};
use crate::runner::Runner;

/// How often a running tool is checked for cancellation.
const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Trade-off between speed and quality.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Profile {
    /// Rough lighting and visibility, for testing.
    #[default]
    Fast,
    /// Full quality, for publishing.
    Final,
}

/// One of the programs of Valve that build a map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// Builds the geometry.
    Vbsp,
    /// Computes what is visible from where.
    Vvis,
    /// Computes the lighting.
    Vrad,
    /// The game itself, which makes the reflections.
    Cubemaps,
}

impl Tool {
    /// Every tool, in the order they must run.
    pub const ALL: [Self; 4] = [Self::Vbsp, Self::Vvis, Self::Vrad, Self::Cubemaps];

    /// Name of the program, in the `bin` folder of the game or, for the game itself, in the
    /// main one.
    #[must_use]
    pub const fn file_name(self) -> &'static str {
        match self {
            Self::Vbsp => "vbsp.exe",
            Self::Vvis => "vvis.exe",
            Self::Vrad => "vrad.exe",
            Self::Cubemaps => "hl2.exe",
        }
    }

    /// Extension of the file the tool reads.
    const fn input_extension(self) -> &'static str {
        match self {
            Self::Vbsp => "vmf",
            Self::Vvis | Self::Vrad | Self::Cubemaps => "bsp",
        }
    }

    /// Options that depend on the profile.
    pub(crate) const fn options(self, profile: Profile) -> &'static [&'static str] {
        match (self, profile) {
            (Self::Vbsp, _) | (Self::Vvis, Profile::Final) => &[],
            (Self::Vvis, Profile::Fast) => &["-fast"],
            // Not `-fast`, which gives lights that turn on and off the brightness
            // of the other ones.
            (Self::Vrad, Profile::Fast) => &["-both", "-noextra"],
            // `-noextra` here too: without it, the tool divides by zero at the edge of some
            // faces, and the dark spot spreads to nearly the whole map.
            (Self::Vrad, Profile::Final) => &[
                "-both",
                "-noextra",
                "-final",
                "-StaticPropLighting",
                "-StaticPropPolys",
            ],
            // A small window that leaves the mouse alone and closes at the end.
            (Self::Cubemaps, _) => &[
                "-buildcubemaps",
                "-novid",
                "-nosound",
                "-nomouse",
                "-nojoy",
                "-windowed",
                "-w",
                "640",
                "-h",
                "480",
            ],
        }
    }
}

/// Asks a running compilation to stop. Clones share the same request.
#[derive(Debug, Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    /// Requests the cancellation.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    /// Tells whether the cancellation was requested.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Something that happened during the compilation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A tool started.
    Started(Tool),
    /// The tool finished this many tenths of its current task.
    Progress(Tool, u8),
    /// The tool printed a line.
    Line(Tool, String),
}

/// Reasons why no usable map was produced.
#[derive(Debug, thiserror::Error)]
pub enum CompileError {
    /// The user cancelled.
    #[error("the compilation was cancelled")]
    Cancelled,
    /// The temporary folder could not be prepared.
    #[error("could not prepare the temporary folder: {0}")]
    Workspace(io::Error),
    /// A tool could not be started or read.
    #[error("could not run {}: {error}", tool.file_name())]
    Io {
        /// Tool that was being started.
        tool: Tool,
        /// Error reported by the system.
        error: io::Error,
    },
    /// A tool printed nothing, so its result cannot be trusted.
    #[error("{} printed nothing; its result cannot be checked", .0.file_name())]
    Silent(Tool),
    /// A tool failed or reported a fatal problem.
    #[error("{} failed", tool.file_name())]
    Failed {
        /// Tool that failed.
        tool: Tool,
        /// Exit code, or `None` if it was killed.
        code: Option<i32>,
        /// What the tool complained about. May be empty.
        diagnostics: Vec<Diagnostic>,
    },
}

/// Everything needed to compile a map.
#[derive(Debug, Clone)]
pub struct Compiler<'a> {
    /// Portal installation that provides tools and materials.
    pub install: &'a PortalInstall,
    /// How the tools are started.
    pub runner: &'a Runner,
    /// Speed or quality.
    pub profile: Profile,
    /// Folder of the program, for what the game writes while it makes the reflections.
    pub data: &'a Path,
}

/// A map that was compiled successfully.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compiled {
    /// The finished map, next to the VMF.
    pub bsp: PathBuf,
    /// Problems that did not prevent the map from being used.
    pub warnings: Vec<Diagnostic>,
}

/// A compiled map together with the temporary folder that holds it.
///
/// The files disappear when this value is dropped.
#[derive(Debug)]
pub struct TemporaryBuild {
    /// Result of the compilation.
    pub compiled: Compiled,
    /// Kept only to delay the removal of the folder.
    _folder: tempfile::TempDir,
}

impl Compiler<'_> {
    /// Compiles the text of a VMF in a temporary folder.
    ///
    /// # Errors
    ///
    /// Fails for the same reasons as [`Compiler::compile`], or if the folder
    /// cannot be created.
    pub fn compile_text(
        &self,
        vmf_text: &str,
        map: &MapName,
        cancel: &Cancel,
        on_event: impl FnMut(Event),
    ) -> Result<TemporaryBuild, CompileError> {
        let prepare = || {
            let folder = tempfile::Builder::new().prefix("lti-build-").tempdir()?;
            // vbsp stores this name inside the map, in the materials it creates.
            let vmf = folder.path().join(format!("{map}.vmf"));
            std::fs::write(&vmf, vmf_text)?;
            Ok((folder, vmf))
        };
        let (folder, vmf) = prepare().map_err(CompileError::Workspace)?;
        Ok(TemporaryBuild {
            compiled: self.compile(&vmf, cancel, on_event)?,
            _folder: folder,
        })
    }

    /// Compiles a VMF. The output is written next to it.
    ///
    /// # Errors
    ///
    /// Fails if a tool cannot run, reports a fatal problem or is cancelled.
    pub fn compile(
        &self,
        vmf: &Path,
        cancel: &Cancel,
        mut on_event: impl FnMut(Event),
    ) -> Result<Compiled, CompileError> {
        let bsp = vmf.with_extension("bsp");
        // A map left by an earlier run would hide a failure.
        if let Err(error) = std::fs::remove_file(&bsp)
            && error.kind() != io::ErrorKind::NotFound
        {
            let tool = Tool::Vbsp;
            return Err(CompileError::Io { tool, error });
        }

        let mut warnings = Vec::new();
        for tool in Tool::ALL {
            on_event(Event::Started(tool));
            if tool == Tool::Cubemaps {
                // The map is good without them, too.
                match self.reflect(&bsp, cancel) {
                    Ok(None) => return Err(CompileError::Cancelled),
                    Ok(Some(true)) => {}
                    Ok(Some(false)) | Err(_) => warnings.push(Diagnostic::NoReflections),
                }
                continue;
            }
            let (code, diagnostics) = self.run(tool, vmf, cancel, &mut on_event)?;
            let fatal = diagnostics.iter().any(Diagnostic::is_fatal);
            if code != Some(0) || fatal || !bsp.is_file() {
                return Err(CompileError::Failed {
                    tool,
                    code,
                    diagnostics,
                });
            }
            warnings.extend(diagnostics);
        }
        Ok(Compiled { bsp, warnings })
    }

    /// Runs one tool and returns its exit code and what it reported.
    fn run(
        &self,
        tool: Tool,
        vmf: &Path,
        cancel: &Cancel,
        on_event: &mut impl FnMut(Event),
    ) -> Result<(Option<i32>, Vec<Diagnostic>), CompileError> {
        let mut command = self.runner.command(&self.install.tool(tool.file_name()));
        command
            .args(tool.options(self.profile))
            .arg("-game")
            .arg(self.runner.windows_path(&self.install.game_dir()))
            // The extension is optional for the tools, but without it a dot in the
            // name of a folder is mistaken for one.
            .arg(
                self.runner
                    .windows_path(&vmf.with_extension(tool.input_extension())),
            );
        let mut parser = Parser::default();
        let mut silent = true;
        let code = supervise(command, cancel, None, |output| match output {
            Output::Line(line) => {
                silent = false;
                parser.feed(&line);
                on_event(Event::Line(tool, line));
            }
            Output::Partial(text) => {
                if let Some(step) = progress_steps(text) {
                    on_event(Event::Progress(tool, step));
                }
            }
        })
        .map_err(|error| CompileError::Io { tool, error })?
        .ok_or(CompileError::Cancelled)?;
        // Without the log, a leak would pass unnoticed.
        if silent && code == Some(0) {
            return Err(CompileError::Silent(tool));
        }
        Ok((code, parser.finish()))
    }
}

/// Text received from a running program.
pub(crate) enum Output<'a> {
    /// A complete line, without the line break.
    Line(String),
    /// The line being printed, repeated from its start each time it grows.
    Partial(&'a str),
}

/// Runs a program until it ends, is cancelled or takes longer than `limit`.
///
/// Returns `None` when cancelled, or the exit code wrapped in `Some`.
pub(crate) fn supervise(
    mut command: Command,
    cancel: &Cancel,
    limit: Option<Duration>,
    mut on_output: impl FnMut(Output),
) -> io::Result<Option<Option<i32>>> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        // The tools print everything to stdout. Wine and the graphics drivers
        // use stderr for messages that would only confuse the log.
        .stderr(Stdio::null());
    isolate(&mut command);
    let mut child = command.spawn()?;
    let start = Instant::now();

    // The pipe is read in another thread because reads cannot time out.
    let (sender, receiver) = mpsc::channel();
    if let Some(mut stdout) = child.stdout.take() {
        std::thread::spawn(move || {
            let mut buffer = [0; 4096];
            while let Ok(count @ 1..) = stdout.read(&mut buffer) {
                if sender.send(buffer[..count].to_vec()).is_err() {
                    break;
                }
            }
        });
    }

    let mut pending = Vec::new();
    let status = loop {
        if cancel.is_cancelled() {
            stop(&mut child);
            child.wait()?;
            return Ok(None);
        }
        if limit.is_some_and(|limit| start.elapsed() > limit) {
            stop(&mut child);
            child.wait()?;
            return Ok(Some(None));
        }
        match receiver.recv_timeout(POLL_INTERVAL) {
            Ok(bytes) => {
                pending.extend(bytes);
                emit(&mut pending, &mut on_output);
            }
            Err(RecvTimeoutError::Timeout) => {
                // Background helpers of Wine can hold the pipe open after the
                // tool ends, so the end of the process is what counts.
                if let Some(status) = child.try_wait()? {
                    break status;
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                if let Some(status) = child.try_wait()? {
                    break status;
                }
                std::thread::sleep(POLL_INTERVAL);
            }
        }
    };
    // Collect what was printed right before the end.
    while let Ok(bytes) = receiver.recv_timeout(POLL_INTERVAL) {
        pending.extend(bytes);
        emit(&mut pending, &mut on_output);
    }
    if !pending.is_empty() {
        on_output(Output::Line(decode(&pending)));
    }
    Ok(Some(status.code()))
}

/// Reports the complete lines in `pending` and what remains after them.
fn emit(pending: &mut Vec<u8>, on_output: &mut impl FnMut(Output)) {
    while let Some(end) = pending.iter().position(|byte| *byte == b'\n') {
        let line: Vec<u8> = pending.drain(..=end).collect();
        on_output(Output::Line(decode(&line)));
    }
    if !pending.is_empty() {
        on_output(Output::Partial(&String::from_utf8_lossy(pending)));
    }
}

/// Converts raw output to text, dropping the line break.
fn decode(line: &[u8]) -> String {
    String::from_utf8_lossy(line).trim_end().to_owned()
}

/// Puts the program in its own process group.
///
/// Wine can start the real program in another process, so cancelling must reach
/// the whole group and not only the first process.
#[cfg(unix)]
fn isolate(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

/// On Windows the tool is started directly, so nothing is needed.
#[cfg(not(unix))]
fn isolate(_command: &mut Command) {}

/// Ends the program and everything it started in its group.
fn stop(child: &mut Child) {
    #[cfg(unix)]
    if let Some(group) = i32::try_from(child.id())
        .ok()
        .and_then(rustix::process::Pid::from_raw)
    {
        // An error here means the group already ended.
        let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
    }
    let _ = child.kill();
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// Prepares a shell script to stand in for a compile tool.
    fn shell(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    #[test]
    fn output_is_split_into_lines() {
        let mut lines = Vec::new();
        let code = supervise(
            shell("printf 'one\\r\\ntwo\\nlast'; exit 3"),
            &Cancel::default(),
            None,
            |output| {
                if let Output::Line(line) = output {
                    lines.push(line);
                }
            },
        )
        .unwrap();
        assert_eq!(code, Some(Some(3)));
        assert_eq!(lines, ["one", "two", "last"]);
    }

    #[test]
    fn stuck_programs_are_stopped() {
        let limit = Some(Duration::from_millis(100));
        let code = supervise(shell("sleep 30"), &Cancel::default(), limit, |_| ());
        assert_eq!(code.unwrap(), Some(None));
    }

    #[test]
    fn cancelling_stops_the_children_too() {
        let cancel = Cancel::default();
        let started = Instant::now();
        let mut child_id = None;
        // The first shell waits for a second process, as a wrapper script would.
        let result = supervise(shell("sleep 30 & echo $!; wait"), &cancel, None, |output| {
            if let Output::Line(line) = output {
                child_id = Some(line);
                cancel.cancel();
            }
        });
        assert_eq!(result.unwrap(), None);
        assert!(started.elapsed() < Duration::from_secs(5));

        // The grandchild may take a moment to disappear from the system.
        let process = format!("/proc/{}/stat", child_id.unwrap());
        let gone = || std::fs::read_to_string(&process).map_or(true, |stat| stat.contains(") Z "));
        for _ in 0..50 {
            if gone() {
                return;
            }
            std::thread::sleep(POLL_INTERVAL);
        }
        panic!("the child process survived the cancellation");
    }
}
