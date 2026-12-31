//! Checks the pipeline against the real Valve tools.
//!
//! These tests need an installed copy of Portal, so they are ignored by default
//! and in CI. Run them with `cargo test -p lti-compile -- --ignored`. They only
//! read the game folder.

// `allow-unwrap-in-tests` does not reach helper functions of integration tests.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use lti_compile::pipeline::Compiled;
use lti_compile::{
    Cancel, CompileError, Compiler, Diagnostic, Event, PortalInstall, Profile, Runner, Tool,
};
use lti_level::Level;

/// Compiles the given VMF text in a temporary folder.
fn compile(vmf_text: &str) -> Result<Compiled, CompileError> {
    // Spaces, accents and dots must not confuse the tools.
    let folder = tempfile::Builder::new()
        .prefix("lti. câmara ")
        .tempdir()
        .unwrap();
    let vmf = folder.path().join("lti_test.vmf");
    std::fs::write(&vmf, vmf_text).unwrap();
    let install = PortalInstall::detect().unwrap();
    // The prefix is kept between runs because creating it takes a while.
    let data = Path::new(env!("CARGO_TARGET_TMPDIR")).join("runner");
    let runner = Runner::detect(&install, &data).unwrap();
    let mut started = Vec::new();
    let result = Compiler {
        install: &install,
        runner: &runner,
        profile: Profile::Fast,
        data: &data,
    }
    .compile(&vmf, &Cancel::default(), |event| {
        if let Event::Started(tool) = event {
            started.push(tool);
        }
    });
    if result.is_ok() {
        assert_eq!(started, Tool::ALL);
    }
    result
}

#[test]
#[ignore = "needs Portal"]
fn sealed_room_compiles_without_warnings() {
    let vmf = lti_vmf::export(&Level::room("test", [3, 3, 2])).unwrap();
    assert_eq!(compile(&vmf).unwrap().warnings, []);
}

#[test]
#[ignore = "needs Portal"]
fn leak_is_detected_despite_the_exit_code() {
    let vmf = lti_vmf::export(&Level::room("test", [3, 3, 2])).unwrap();
    // Removes the first brush, which opens the room to the outside.
    let start = vmf.find("\tsolid\n").unwrap();
    let end = start + vmf[start..].find("\n\t}\n").unwrap() + "\n\t}\n".len();
    let leaky = format!("{}{}", &vmf[..start], &vmf[end..]);

    match compile(&leaky) {
        Err(CompileError::Failed {
            tool: Tool::Vbsp,
            code: Some(0),
            diagnostics,
        }) => assert!(matches!(
            diagnostics[..],
            [Diagnostic::Leak { entity: Some(_) }]
        )),
        other => panic!("expected a leak, got {other:?}"),
    }
}
