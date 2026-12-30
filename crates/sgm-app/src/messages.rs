//! Turns the errors of the other crates into translated texts.

use sgm_compile::{CompileError, Diagnostic, InstallError, RunnerError, Tool};
use sgm_level::{ElementKind, Picture, Problem, ProjectError};

use crate::play::Failure;
use crate::texts::Texts;

/// Explains a problem in the level.
pub fn problem(texts: &Texts, problem: Problem) -> String {
    texts.get(match problem {
        Problem::Empty => "problem-empty",
        Problem::OutOfBounds(_) => "problem-out-of-bounds",
        Problem::MissingStart => "problem-missing-start",
        Problem::MissingExit => "problem-missing-exit",
        Problem::Misplaced(_, kind) => fit(kind),
        Problem::Unconnected(_, ElementKind::BallCatcher) => "problem-unconnected-catcher",
        Problem::Unconnected(..) => "problem-unconnected",
        Problem::TooFewLaunchers => "problem-too-few-launchers",
        Problem::TooManyOpenPortals => "problem-too-many-open-portals",
        Problem::UnpairedPortal(..) => "problem-unpaired-portal",
        Problem::TooManyLights => "problem-too-many-lights",
        Problem::Unreachable(_) => "problem-unreachable",
    })
}

/// Message with the name of an element.
pub const fn element(kind: ElementKind) -> &'static str {
    match kind {
        ElementKind::Start => "element-start",
        ElementKind::Entrance => "element-entrance",
        ElementKind::Exit => "element-exit",
        ElementKind::Door => "element-door",
        ElementKind::FloorButton => "element-floor-button",
        ElementKind::PedestalButton => "element-pedestal-button",
        ElementKind::Cube => "element-cube",
        ElementKind::CompanionCube => "element-companion-cube",
        ElementKind::CubeDropper => "element-cube-dropper",
        ElementKind::BlueGunPedestal => "element-blue-gun-pedestal",
        ElementKind::FullGunPedestal => "element-full-gun-pedestal",
        ElementKind::EmancipationGrid => "element-emancipation-grid",
        ElementKind::BallLauncher => "element-ball-launcher",
        ElementKind::BallCatcher => "element-ball-catcher",
        ElementKind::Stairs => "element-stairs",
        ElementKind::BluePortal => "element-blue-portal",
        ElementKind::OrangePortal => "element-orange-portal",
        ElementKind::Platform => "element-platform",
        ElementKind::Lift => "element-lift",
        ElementKind::Panel => "element-panel",
        ElementKind::Goo => "element-goo",
        ElementKind::Incinerator => "element-incinerator",
        ElementKind::Turret => "element-turret",
        ElementKind::RocketTurret => "element-rocket-turret",
        ElementKind::SecurityCamera => "element-security-camera",
        ElementKind::Glass => "element-glass",
        ElementKind::Grate => "element-grate",
        ElementKind::Catwalk => "element-catwalk",
        ElementKind::Ramp => "element-ramp",
        ElementKind::ChamberSign => "element-chamber-sign",
        ElementKind::ExitSign => "element-exit-sign",
        ElementKind::Picture => "element-picture",
        ElementKind::Countdown => "element-countdown",
    }
}

/// Message with the name of a picture.
pub const fn picture(picture: Picture) -> &'static str {
    match picture {
        Picture::Arrow => "picture-arrow",
        Picture::BoxDispenser => "picture-box-dispenser",
        Picture::BoxHurt => "picture-box-hurt",
        Picture::Cake => "picture-cake",
        Picture::Catcher => "picture-catcher",
        Picture::EnergyBall => "picture-energy-ball",
        Picture::CompanionCube => "picture-companion-cube",
        Picture::BrokenHeart => "picture-broken-heart",
        Picture::Incinerator => "picture-incinerator",
        Picture::Toxic => "picture-toxic",
        Picture::Turret => "picture-turret",
        Picture::Fling1 => "picture-fling-1",
        Picture::Fling2 => "picture-fling-2",
        Picture::Midair1 => "picture-midair-1",
        Picture::Midair2 => "picture-midair-2",
        Picture::Fountain => "picture-fountain",
        Picture::Dots1 => "picture-dots-1",
        Picture::Dots2 => "picture-dots-2",
        Picture::Dots3 => "picture-dots-3",
        Picture::Dots4 => "picture-dots-4",
    }
}

/// Message that tells where an element can be placed.
pub const fn fit(kind: ElementKind) -> &'static str {
    match kind {
        ElementKind::Entrance => "fit-entrance",
        ElementKind::Exit => "fit-exit",
        ElementKind::Door => "fit-door",
        ElementKind::CubeDropper => "fit-cube-dropper",
        ElementKind::EmancipationGrid => "fit-emancipation-grid",
        ElementKind::BallLauncher => "fit-ball-launcher",
        ElementKind::BallCatcher => "fit-ball-catcher",
        ElementKind::Stairs => "fit-stairs",
        ElementKind::BluePortal | ElementKind::OrangePortal => "fit-portal",
        ElementKind::Platform => "fit-platform",
        ElementKind::Lift => "fit-lift",
        ElementKind::Panel => "fit-panel",
        ElementKind::Goo => "fit-goo",
        ElementKind::Incinerator => "fit-incinerator",
        ElementKind::SecurityCamera | ElementKind::ExitSign | ElementKind::Countdown => "fit-wall",
        ElementKind::ChamberSign => "fit-chamber-sign",
        ElementKind::Picture => "fit-face",
        ElementKind::Glass | ElementKind::Grate => "fit-pane",
        ElementKind::Catwalk => "fit-catwalk",
        _ => "fit-floor",
    }
}

/// Explains why a project file cannot be used.
pub fn project(texts: &Texts, error: &ProjectError) -> String {
    match error {
        ProjectError::Io(error) => error.to_string(),
        ProjectError::Malformed(_) => texts.get("error-malformed"),
        ProjectError::WrongFormat => texts.get("error-wrong-format"),
        ProjectError::UnsupportedVersion(_) => texts.get("error-newer-version"),
    }
}

/// Explains why Portal cannot be used.
pub fn install(texts: &Texts, error: &InstallError) -> String {
    match error {
        InstallError::SteamNotFound(_) => texts.get("error-steam-not-found"),
        InstallError::PortalNotFound => texts.get("error-portal-not-found"),
        InstallError::NotPortal(path) => {
            texts.with("error-not-portal", "path", path.to_string_lossy())
        }
        InstallError::ToolsMissing(_) => texts.get("error-tools-missing"),
    }
}

/// Explains what one of the tools complained about.
fn diagnostic(texts: &Texts, diagnostic: &Diagnostic) -> String {
    match diagnostic {
        Diagnostic::Leak { .. } => texts.get("diagnostic-leak"),
        Diagnostic::MissingMaterial(name) => {
            texts.with("diagnostic-material", "name", name.as_str())
        }
        Diagnostic::BadBrush { id, .. } => texts.with("diagnostic-brush", "id", id.to_string()),
        Diagnostic::LimitExceeded(_) => texts.get("diagnostic-limit"),
        Diagnostic::Other(message) => message.clone(),
    }
}

/// Explains why the level could not be played, one reason per line.
pub fn failure(texts: &Texts, failure: &Failure) -> Vec<String> {
    let system = |error: &std::io::Error| texts.with("error-system", "reason", error.to_string());
    let tool_name = |tool: &Tool| tool.file_name().trim_end_matches(".exe");
    let error = match failure {
        Failure::Runner(RunnerError::NotFound) => return vec![texts.get("error-no-runner")],
        Failure::Runner(RunnerError::Prefix(error)) => return vec![system(error)],
        Failure::InstallMap(error) => {
            return vec![texts.with("error-install-map", "reason", error.to_string())];
        }
        Failure::Launch(error) => {
            return vec![texts.with("error-launch", "reason", error.to_string())];
        }
        Failure::Compile(error) => error,
    };
    match error {
        CompileError::Cancelled => vec![texts.get("build-cancelled")],
        CompileError::Workspace(error) | CompileError::Io { error, .. } => vec![system(error)],
        CompileError::Silent(tool) => {
            vec![texts.with("error-tool-silent", "tool", tool_name(tool))]
        }
        CompileError::Failed {
            tool, diagnostics, ..
        } => {
            let mut lines: Vec<_> = diagnostics.iter().map(|d| diagnostic(texts, d)).collect();
            if lines.is_empty() {
                lines.push(texts.with("error-tool-failed", "tool", tool_name(tool)));
            }
            lines
        }
    }
}

/// Explains problems that did not prevent the map from being used.
pub fn warnings(texts: &Texts, warnings: &[Diagnostic]) -> Vec<String> {
    warnings.iter().map(|d| diagnostic(texts, d)).collect()
}
