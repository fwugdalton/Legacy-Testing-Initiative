//! Turns the errors of the other crates into translated texts.

use lti_compile::{CompileError, Diagnostic, InstallError, RunnerError, Tool};
use lti_level::{CubeType, ElementKind, Hazard, Problem, ProjectError};

use crate::play::Failure;
use crate::texts::Texts;

/// Explains a problem in the level.
pub fn problem(texts: &Texts, problem: Problem) -> String {
    texts.get(match problem {
        Problem::Empty => "problem-empty",
        Problem::OutOfBounds(_) => "problem-out-of-bounds",
        Problem::MissingStart => "problem-missing-start",
        Problem::MissingExit => "problem-missing-exit",
        Problem::Dark => "problem-dark",
        Problem::Misplaced(_, kind) => fit(kind),
        Problem::Submerged(..) => "problem-submerged",
        Problem::Unconnected(_, ElementKind::BallCatcher) => "problem-unconnected-catcher",
        Problem::Unconnected(..) => "problem-unconnected",
        Problem::Idle(..) => "problem-idle",
        Problem::TooFewLaunchers => "problem-too-few-launchers",
        Problem::TooManyOpenPortals(_) => "problem-too-many-open-portals",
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
        ElementKind::Panel | ElementKind::Pillar => "element-panel",
        ElementKind::Goo => "element-goo",
        ElementKind::Incinerator => "element-incinerator",
        ElementKind::Turret => "element-turret",
        ElementKind::RocketTurret => "element-rocket-turret",
        ElementKind::SecurityCamera => "element-security-camera",
        ElementKind::Glass => "element-glass",
        ElementKind::Grate => "element-grate",
        ElementKind::AngledPanel => "element-angled-panel",
        ElementKind::Ramp => "element-ramp",
        ElementKind::Countdown => "element-countdown",
        ElementKind::ObservationRoom => "element-observation-room",
        ElementKind::WhiteLight | ElementKind::OrangeLight => "element-light-hole",
        ElementKind::HoledConcrete | ElementKind::HoledMetal => "element-holed-wall",
        ElementKind::FlipPanel => "element-flip-panel",
        ElementKind::DiagonalConcrete | ElementKind::DiagonalMetal => "element-diagonal-wall",
    }
}

/// Message that asks whether an element is active when the level starts.
pub const fn start(kind: ElementKind) -> &'static str {
    match kind {
        ElementKind::Door
        | ElementKind::Exit
        | ElementKind::Incinerator
        | ElementKind::BluePortal
        | ElementKind::OrangePortal => "start-open",
        ElementKind::Stairs
        | ElementKind::Lift
        | ElementKind::Panel
        | ElementKind::Pillar
        | ElementKind::AngledPanel => "start-out",
        ElementKind::CubeDropper => "dropper-drops",
        _ => "start-on",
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
        ElementKind::Panel | ElementKind::Pillar => "fit-panel",
        ElementKind::AngledPanel | ElementKind::Ramp => "fit-angled-panel",
        ElementKind::Goo => "fit-goo",
        ElementKind::Incinerator => "fit-incinerator",
        ElementKind::SecurityCamera | ElementKind::Countdown => "fit-wall",
        ElementKind::Glass | ElementKind::Grate => "fit-pane",
        ElementKind::ObservationRoom => "fit-observation-room",
        ElementKind::WhiteLight | ElementKind::OrangeLight => "fit-light-hole",
        ElementKind::HoledConcrete | ElementKind::HoledMetal => "fit-holed-wall",
        ElementKind::FlipPanel => "fit-flip-panel",
        ElementKind::DiagonalConcrete | ElementKind::DiagonalMetal => "fit-diagonal-wall",
        _ => "fit-floor",
    }
}

/// Message with the name of a type of cube.
pub const fn cube(cube: CubeType) -> &'static str {
    match cube {
        CubeType::Storage => "cube-storage",
        CubeType::Companion => "cube-companion",
        CubeType::Sphere => "cube-sphere",
    }
}

/// Message with the name of what an emancipation grid does.
pub const fn hazard(hazard: Hazard) -> &'static str {
    match hazard {
        Hazard::Emancipation => element(ElementKind::EmancipationGrid),
        Hazard::Laser => "hazard-laser",
        Hazard::Force => "hazard-force",
    }
}

/// Message with the size of the window of an observation room.
pub const fn window(blocks: u8) -> &'static str {
    match blocks {
        0 => "window-small",
        1 => "window-one",
        _ => "window-two",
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
        Diagnostic::NoReflections => texts.get("diagnostic-reflections"),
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
        Failure::Export(error) => {
            return vec![texts.with("error-export", "reason", error.to_string())];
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
