//! Opens Portal on a given map.

use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::install::{PORTAL_APP_ID, PortalInstall};

/// Asks Steam to start Portal and load the map.
///
/// Going through Steam keeps the options and the Proton version chosen by the
/// user. The function returns before the game opens.
///
/// # Errors
///
/// Fails if the Steam client cannot be started.
pub fn play(install: &PortalInstall, map: &str) -> io::Result<()> {
    let steam = if cfg!(windows) {
        install
            .steam()
            .map_or_else(|| PathBuf::from("steam.exe"), |dir| dir.join("steam.exe"))
    } else {
        PathBuf::from("steam")
    };
    Command::new(steam)
        .args(arguments(map))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

/// Command line given to the Steam client.
fn arguments(map: &str) -> [String; 5] {
    [
        "-applaunch".to_owned(),
        PORTAL_APP_ID.to_string(),
        "-novid".to_owned(),
        "+map".to_owned(),
        map.to_owned(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_receives_the_map() {
        assert_eq!(
            arguments("lti_test").join(" "),
            "-applaunch 400 -novid +map lti_test"
        );
    }
}
