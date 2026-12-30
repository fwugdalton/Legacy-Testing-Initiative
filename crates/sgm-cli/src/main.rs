//! `sgm`: command line front end of Super GLaDOS Maker.
//!
//! This is the proof of concept for the whole path from project file to game.
//! It is meant for developers and automated tests; the desktop application will
//! use the same crates and show translated messages instead.

use std::error::Error;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::str::FromStr;

use clap::{Args, Parser, Subcommand, ValueEnum};
use sgm_compile::{
    Cancel, CompileError, Compiler, Diagnostic, Event, MapName, PortalInstall, Profile, Runner,
    launch,
};
use sgm_level::{Level, Side, Surface};

/// Any error that ends the program with a message.
type Failure = Box<dyn Error>;

/// Creates, compiles and plays Portal levels.
///
/// Super GLaDOS Maker is not affiliated with Valve. It needs an installed copy
/// of Portal (2007).
#[derive(Parser)]
#[command(name = "sgm", version)]
struct Cli {
    #[command(subcommand)]
    command: Action,
}

/// What the user asked for.
#[derive(Subcommand)]
enum Action {
    /// Create a project with one closed room.
    NewRoom {
        /// Project file to create. An existing file is not replaced.
        project: PathBuf,
        /// Width x depth x height, in blocks of 128 units.
        #[arg(long, default_value = "4x4x2")]
        size: Size,
        /// Wall that rejects portals. Can be repeated.
        #[arg(long, value_enum)]
        metal: Vec<Wall>,
    },
    /// Convert a project to VMF without compiling it.
    Export {
        /// Project file to read.
        project: PathBuf,
        /// VMF file to write.
        vmf: PathBuf,
    },
    /// Compile a project and copy the map to Portal.
    Build(Build),
    /// Open Portal on a map that was already built.
    Play {
        /// Map name printed by `build`.
        map: String,
        /// Portal folder, when it cannot be found automatically.
        #[arg(long)]
        portal: Option<PathBuf>,
    },
}

/// Options of the `build` command.
#[derive(Args)]
struct Build {
    /// Project file to read.
    project: PathBuf,
    /// Compile with full quality instead of the fast profile.
    #[arg(long = "final")]
    full_quality: bool,
    /// Open the game on the map when the compilation ends.
    #[arg(long, conflicts_with = "output")]
    play: bool,
    /// Write the map to this file instead of copying it to Portal.
    #[arg(long)]
    output: Option<PathBuf>,
    /// Portal folder, when it cannot be found automatically.
    #[arg(long)]
    portal: Option<PathBuf>,
    /// Use the Wine of the system instead of the Proton of the game.
    #[arg(long)]
    system_wine: bool,
    /// Folder for the Wine prefix used by the tools.
    #[arg(long)]
    data_dir: Option<PathBuf>,
    /// Show everything the tools print.
    #[arg(long, short)]
    verbose: bool,
}

/// Size of a room, written as `4x4x2`.
#[derive(Clone, Copy)]
struct Size([u8; 3]);

impl FromStr for Size {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        /// Larger rooms would leave the area supported by the engine.
        const LIMIT: u8 = 64;
        let values: Result<Vec<u8>, _> = text.split('x').map(str::parse).collect();
        match values.as_deref() {
            Ok(&[x, y, z]) if [x, y, z].iter().all(|n| (1..=LIMIT).contains(n)) => {
                Ok(Self([x, y, z]))
            }
            _ => Err(format!(
                "expected three numbers from 1 to {LIMIT}, as in 4x4x2"
            )),
        }
    }
}

/// Walls of the initial room.
#[derive(Clone, Copy, ValueEnum)]
enum Wall {
    /// Wall in front of the player.
    East,
    /// Wall behind the player.
    West,
    /// Wall to the left of the player.
    North,
    /// Wall to the right of the player.
    South,
}

impl From<Wall> for Side {
    fn from(wall: Wall) -> Self {
        match wall {
            Wall::East => Self::East,
            Wall::West => Self::West,
            Wall::North => Self::North,
            Wall::South => Self::South,
        }
    }
}

/// Runs the command and turns errors into messages and exit codes.
fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Action::NewRoom {
            project,
            size,
            metal,
        } => new_room(&project, size, &metal),
        Action::Export { project, vmf } => export(&project, &vmf),
        Action::Build(options) => build(&options),
        Action::Play { map, portal } => find_portal(portal.as_deref())
            .and_then(|install| launch::play(&install, &map).map_err(Into::into)),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Creates a project with a single room.
fn new_room(path: &Path, size: Size, metal: &[Wall]) -> Result<(), Failure> {
    if path.exists() {
        return Err(format!("{} already exists", path.display()).into());
    }
    let mut level = Level::room(project_name(path), size.0);
    let painted: Vec<_> = level
        .faces()
        .filter(|face| metal.iter().any(|wall| Side::from(*wall) == face.side))
        .collect();
    for face in painted {
        level.set_surface(face, Surface::NoPortal);
    }
    level.save(path)?;
    println!("created {}", path.display());
    Ok(())
}

/// Name of a project: its file name up to the first dot.
fn project_name(path: &Path) -> String {
    let file = path.file_name().unwrap_or_default().to_string_lossy();
    file.split('.').next().unwrap_or_default().to_owned()
}

/// Writes the VMF of a project.
fn export(project: &Path, vmf: &Path) -> Result<(), Failure> {
    std::fs::write(vmf, generate(&Level::load(project)?)?)?;
    println!("wrote {}", vmf.display());
    Ok(())
}

/// Generates the VMF text, listing the problems if the level is not valid.
fn generate(level: &Level) -> Result<String, Failure> {
    sgm_vmf::export(level).map_err(|error| {
        for problem in &error.0 {
            eprintln!("problem: {problem:?}");
        }
        error.into()
    })
}

/// Finds Portal automatically or in the informed folder.
fn find_portal(folder: Option<&Path>) -> Result<PortalInstall, Failure> {
    Ok(match folder {
        // The tools need a complete path, whatever the current folder is.
        Some(folder) => PortalInstall::at(std::path::absolute(folder)?)?,
        None => PortalInstall::detect()?,
    })
}

/// Compiles a project and delivers the map.
fn build(options: &Build) -> Result<(), Failure> {
    let level = Level::load(&options.project)?;
    let vmf_text = generate(&level)?;

    let install = find_portal(options.portal.as_deref())?;
    let data = match &options.data_dir {
        Some(folder) => std::path::absolute(folder)?,
        None => default_data_dir()?,
    };
    let runner = if options.system_wine {
        Runner::system_wine(&data)?
    } else {
        Runner::detect(&install, &data)?
    };
    println!("Portal: {}", install.root().display());
    println!("Runner: {}", describe(&runner));

    // Everything the tools write stays here and disappears at the end.
    let workspace = tempfile::Builder::new().prefix("sgm-build-").tempdir()?;
    // vbsp stores this name inside the map, in the materials it creates.
    let map = MapName::from_level(&level.name);
    let vmf = workspace.path().join(format!("{map}.vmf"));
    std::fs::write(&vmf, vmf_text)?;

    let cancel = Cancel::default();
    let on_interrupt = cancel.clone();
    ctrlc::set_handler(move || on_interrupt.cancel())?;

    let compiler = Compiler {
        install: &install,
        runner: &runner,
        profile: if options.full_quality {
            Profile::Final
        } else {
            Profile::Fast
        },
    };
    let compiled = compiler
        .compile(&vmf, &cancel, |event| show(&event, options.verbose))
        .inspect_err(|error| {
            if let CompileError::Failed { diagnostics, .. } = error {
                report(diagnostics);
            }
        })?;
    report(&compiled.warnings);

    if let Some(output) = &options.output {
        std::fs::copy(&compiled.bsp, output)?;
        println!("wrote {}", output.display());
        return Ok(());
    }
    install.install_map(&compiled.bsp, &map)?;
    println!("installed map {map}");
    if options.play {
        launch::play(&install, map.as_str())?;
        println!("opening Portal");
    } else {
        println!("play it with: sgm play {map}");
    }
    Ok(())
}

/// Folder where the Wine prefix is kept between runs.
fn default_data_dir() -> Result<PathBuf, Failure> {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| Some(std::env::home_dir()?.join(".local/share")))
    };
    base.map(|folder| folder.join("super-glados-maker"))
        .ok_or_else(|| "could not find the user data folder; use --data-dir".into())
}

/// Short description of the runner, for the console.
fn describe(runner: &Runner) -> String {
    match runner {
        Runner::Native => "Windows".to_owned(),
        Runner::Wine { program, .. } => format!("Wine ({})", program.display()),
    }
}

/// Prints the progress of the compilation.
fn show(event: &Event, verbose: bool) {
    match event {
        Event::Started(tool) => println!("running {}", tool.file_name()),
        Event::Line(_, line) if verbose => println!("  {line}"),
        // Rewriting the same line only makes sense in a terminal.
        Event::Progress(_, step) if !verbose && std::io::stdout().is_terminal() => {
            print!("  {}%\r", step * 10);
            // Losing a progress update is harmless.
            let _ = std::io::stdout().flush();
        }
        Event::Line(..) | Event::Progress(..) => {}
    }
}

/// Explains what the tools complained about.
fn report(diagnostics: &[Diagnostic]) {
    for diagnostic in diagnostics {
        match diagnostic {
            Diagnostic::Leak { entity } => eprintln!(
                "leak: the map is not sealed (seen from {})",
                entity.as_deref().unwrap_or("an unknown entity")
            ),
            Diagnostic::MissingMaterial(name) => eprintln!("missing material: {name}"),
            Diagnostic::BadBrush { id, reason } => eprintln!("invalid brush {id}: {reason}"),
            Diagnostic::LimitExceeded(message) => eprintln!("engine limit exceeded: {message}"),
            Diagnostic::Other(message) => eprintln!("tool message: {message}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line_is_consistent() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn sizes_are_checked() {
        assert_eq!("4x5x2".parse::<Size>().unwrap().0, [4, 5, 2]);
        for wrong in ["", "4x4", "0x4x4", "4x4x65", "4x4x2x1", "axbxc"] {
            assert!(wrong.parse::<Size>().is_err(), "{wrong}");
        }
    }

    #[test]
    fn project_name_ignores_every_extension() {
        assert_eq!(project_name(Path::new("a/room 01.sgm.json")), "room 01");
    }
}
