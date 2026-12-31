//! Builds what users download: the installer on Windows, the AppImage and a `.tar.gz` on Linux.
//!
//! `cargo run -p lti-package` compiles the editor and leaves the result in `target/package`.
//! The last step belongs to a program that must be installed: the compiler of Inno Setup
//! (`ISCC.exe`) on Windows and `appimagetool` on Linux. The variables `ISCC` and
//! `APPIMAGETOOL` tell where they are. With `APPIMAGE_RUNTIME`, `appimagetool` uses that file
//! as the start of the AppImage instead of downloading one.

use std::error::Error;
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::{Command, ExitCode};

/// Name of the program, of its icon and of its files.
const NAME: &str = "legacy-testing-initiative";

/// Version of the packages, the same of every crate.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Picture of the program. Drawn for this project, see `assets/icon.svg`.
const ICON: &[u8] = include_bytes!("../../../assets/icon.png");

/// Builds the package for the system where it runs.
fn main() -> ExitCode {
    match package() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Compiles the editor and puts it in a package.
fn package() -> Result<(), Box<dyn Error>> {
    // This crate is in the folder `crates` of the project.
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent();
    let root = crates.and_then(Path::parent).ok_or("no project")?;
    let output = root.join("target/package");
    std::fs::create_dir_all(&output)?;

    let mut cargo = Command::new(env!("CARGO"));
    // The folder is given because the user may have another one in the settings of cargo.
    cargo.current_dir(root).args(["build", "--release"]);
    cargo.args(["--locked", "-p", "lti-app", "--target-dir", "target"]);
    run(&mut cargo)?;
    let file = format!("{NAME}{}", std::env::consts::EXE_SUFFIX);
    let program = root.join("target/release").join(file);

    if cfg!(windows) {
        installer(root, &program, &output)?;
    } else {
        archive(root, &program, &output)?;
        app_image(root, &program, &output)?;
    }
    println!("the package is in {}", output.display());
    Ok(())
}

/// Runs a program and fails if it does.
fn run(command: &mut Command) -> io::Result<()> {
    let status = command
        .status()
        .map_err(|error| io::Error::new(error.kind(), format!("{command:?}: {error}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("{command:?} ended with {status}")))
    }
}

/// Program given by a variable, or found by its usual name.
fn tool(variable: &str, usual: &str) -> OsString {
    std::env::var_os(variable).unwrap_or_else(|| usual.into())
}

/// Builds the installer for Windows.
fn installer(root: &Path, program: &Path, output: &Path) -> io::Result<()> {
    std::fs::write(output.join("icon.ico"), icon_file(ICON)?)?;
    let define = |name: &str, value: &Path| format!("/D{name}={}", value.display());
    run(Command::new(tool("ISCC", "ISCC.exe"))
        .arg(define("Root", root))
        .arg(define("Program", program))
        .arg(define("Output", output))
        .arg(format!("/DVersion={VERSION}"))
        .arg(root.join("crates/lti-package/src/installer.iss")))
}

/// Puts a PNG of 256 x 256 in the format of the icons of Windows.
fn icon_file(png: &[u8]) -> io::Result<Vec<u8>> {
    let size = u32::try_from(png.len()).map_err(io::Error::other)?;
    // One picture. Its width and height of zero mean 256, and it has 32 bits per pixel.
    let mut file = vec![0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 32, 0];
    file.extend(size.to_le_bytes());
    let start = 22_u32;
    file.extend(start.to_le_bytes());
    file.extend(png);
    Ok(file)
}

/// Puts the program in a folder as `name`, with its icon, its license and the file that
/// describes it to the desktop.
fn fill(folder: &Path, root: &Path, program: &Path, name: &str) -> io::Result<()> {
    // Everything is written again each time, so files of an earlier run do no harm.
    std::fs::create_dir_all(folder)?;
    std::fs::copy(program, folder.join(name))?;
    std::fs::copy(root.join("LICENSE"), folder.join("LICENSE"))?;
    std::fs::write(folder.join(format!("{NAME}.png")), ICON)?;
    std::fs::write(
        folder.join(format!("{NAME}.desktop")),
        include_str!("legacy-testing-initiative.desktop"),
    )
}

/// Builds the `.tar.gz` for Linux, with a single folder inside.
fn archive(root: &Path, program: &Path, output: &Path) -> io::Result<()> {
    let name = format!("{NAME}-{VERSION}-{}", std::env::consts::ARCH);
    fill(&output.join(&name), root, program, NAME)?;
    run(Command::new("tar")
        .current_dir(output)
        // Without the name of who built it.
        .args(["--owner=0", "--group=0", "-czf"])
        .arg(format!("{name}.tar.gz"))
        .arg(name))
}

/// Builds the AppImage for Linux.
fn app_image(root: &Path, program: &Path, output: &Path) -> io::Result<()> {
    let folder = output.join("AppDir");
    // The program needs nothing prepared around it, so it is what the AppImage starts.
    fill(&folder, root, program, "AppRun")?;
    let mut command = Command::new(tool("APPIMAGETOOL", "appimagetool"));
    if let Some(runtime) = std::env::var_os("APPIMAGE_RUNTIME") {
        command.arg("--runtime-file").arg(runtime);
    }
    command
        .env("ARCH", std::env::consts::ARCH)
        .arg(folder)
        .arg(output.join(format!(
            "{NAME}-{VERSION}-{}.AppImage",
            std::env::consts::ARCH
        )));
    run(&mut command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_of_windows_holds_the_picture() {
        let file = icon_file(ICON).unwrap();
        // Where the header says that the picture is.
        assert_eq!(&file[18..22], 22_u32.to_le_bytes());
        assert_eq!(&file[22..], ICON);
        // Width and height of the PNG, which the header takes for granted.
        assert_eq!(ICON[16..24], [0, 0, 1, 0, 0, 0, 1, 0]);
    }
}
