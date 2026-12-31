//! Understands the output of the compile tools.
//!
//! The exit code is not enough: `vbsp` ends with success even when the map
//! leaks or a material is missing. The messages below were captured from the
//! tools that ship with Portal.

/// A problem reported by one of the tools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diagnostic {
    /// The map is not sealed. Holds the entity that can see the outside.
    Leak {
        /// Class name of the entity, when the tool informed it.
        entity: Option<String>,
    },
    /// A material does not exist in the game.
    MissingMaterial(String),
    /// A brush has an impossible shape.
    BadBrush {
        /// Identifier of the `solid` block in the VMF.
        id: u32,
        /// Reason given by the tool.
        reason: String,
    },
    /// The map exceeds a limit of the engine.
    LimitExceeded(String),
    /// The game could not make the reflections of the map.
    NoReflections,
    /// Any other message that looks like an error.
    Other(String),
}

impl Diagnostic {
    /// Tells whether the resulting map must not be used.
    #[must_use]
    pub const fn is_fatal(&self) -> bool {
        !matches!(
            self,
            Self::MissingMaterial(_) | Self::NoReflections | Self::Other(_)
        )
    }
}

/// Collects diagnostics line by line.
#[derive(Debug, Default)]
pub struct Parser {
    diagnostics: Vec<Diagnostic>,
}

impl Parser {
    /// Examines one line of output.
    pub fn feed(&mut self, line: &str) {
        let line = line.trim();
        if line == "**** leaked ****" {
            self.add(Diagnostic::Leak { entity: None });
        } else if let Some(entity) = parse_leaked_entity(line) {
            // Completes the leak announced by the previous line.
            self.diagnostics
                .retain(|d| !matches!(d, Diagnostic::Leak { entity: None }));
            self.add(Diagnostic::Leak {
                entity: Some(entity.to_owned()),
            });
        } else if let Some(name) = line.strip_prefix("Material not found!:") {
            self.add(Diagnostic::MissingMaterial(name.trim().to_owned()));
        } else if let Some((id, reason)) = parse_bad_brush(line) {
            self.add(Diagnostic::BadBrush {
                id,
                reason: reason.to_owned(),
            });
        } else if line.contains("MAX_MAP_") || line.contains("MAX_MAP ") {
            self.add(Diagnostic::LimitExceeded(line.to_owned()));
        } else if line.starts_with("Error") || line.starts_with("ERROR") {
            self.add(Diagnostic::Other(line.to_owned()));
        }
    }

    /// Returns everything found so far.
    #[must_use]
    pub fn finish(self) -> Vec<Diagnostic> {
        self.diagnostics
    }

    /// Stores a diagnostic, ignoring repetitions.
    fn add(&mut self, diagnostic: Diagnostic) {
        if !self.diagnostics.contains(&diagnostic) {
            self.diagnostics.push(diagnostic);
        }
    }
}

/// Reads `Entity <class> (<x> <y> <z>) leaked!`.
fn parse_leaked_entity(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("Entity ")?.strip_suffix("leaked!")?;
    rest.split_whitespace().next()
}

/// Reads `Brush <id>: <reason>`.
fn parse_bad_brush(line: &str) -> Option<(u32, &str)> {
    let (id, reason) = line.strip_prefix("Brush ")?.split_once(':')?;
    Some((id.trim().parse().ok()?, reason.trim()))
}

/// Counts how far a `0...1...2...` progress line went, from 0 to 10.
#[must_use]
pub fn progress_steps(line: &str) -> Option<u8> {
    // Whatever comes after the last marker is still being printed.
    let (done, _) = line.rsplit_once("...")?;
    let last = done.rsplit("...").next()?;
    let digits = last.trim_start_matches(|c: char| !c.is_ascii_digit());
    digits.parse().ok().filter(|step| *step <= 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the parser over a captured log.
    fn parse(log: &str) -> Vec<Diagnostic> {
        let mut parser = Parser::default();
        log.lines().for_each(|line| parser.feed(line));
        parser.finish()
    }

    #[test]
    fn leak_names_the_entity() {
        let log = "ProcessBlock_Thread: 0...1...2\n**** leaked ****\r\n\
                   Entity info_player_start (0.00 0.00 1.00) leaked!\n";
        assert_eq!(
            parse(log),
            [Diagnostic::Leak {
                entity: Some("info_player_start".into())
            }]
        );
    }

    #[test]
    fn missing_material_is_reported_once_and_is_not_fatal() {
        let line = "Material not found!: METAL/NOPE_MISSING\n";
        let found = parse(&line.repeat(3));
        assert_eq!(
            found,
            [Diagnostic::MissingMaterial("METAL/NOPE_MISSING".into())]
        );
        assert!(!found[0].is_fatal());
    }

    #[test]
    fn bad_brush_keeps_its_identifier() {
        assert_eq!(
            parse("Brush 2: FloatPlane: bad normal\nSide 0\n"),
            [Diagnostic::BadBrush {
                id: 2,
                reason: "FloatPlane: bad normal".into()
            }]
        );
    }

    #[test]
    fn ordinary_lines_are_ignored() {
        let log = "Valve Software - vbsp.exe (Nov 25 2024)\n16 threads\n\
                   Could not locate 'GameData' key in gameinfo.txt\ndone (0)\n";
        assert_eq!(parse(log), []);
    }

    #[test]
    fn progress_is_read_from_partial_lines() {
        assert_eq!(progress_steps("BuildFacelights:     0...1...2..."), Some(2));
        assert_eq!(
            progress_steps("0...1...2...3...4...5...6...7...8...9...10 (0)"),
            Some(9)
        );
        assert_eq!(progress_steps("WriteBSP..."), None);
        assert_eq!(progress_steps("done (0)"), None);
    }
}
