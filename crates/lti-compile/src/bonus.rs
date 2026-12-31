//! Puts finished maps in the "Bonus maps" list of the game.
//!
//! The game lists the `.bns` files of its `maps` folder. To share a map there is the `.bmz`
//! file, a zip that the button "Import Bonus Maps..." unpacks into a folder of its own.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::install::{MapName, PortalInstall};

/// Extension of the files that the game imports.
pub const PACKAGE_EXTENSION: &str = "bmz";

/// Text of the file that describes a map, or a folder of maps, for the list.
fn description(title: &str, map: Option<&MapName>) -> String {
    // The format has no way to write these inside a text.
    let title = title.replace(|c: char| c == '"' || c.is_control(), " ");
    let map = map.map_or_else(String::new, |map| format!("\t\"map\"\t\"{map}\"\n"));
    format!("\"{title}\"\n{{\n{map}\t\"image\"\t\"\"\n\t\"comment\"\t\"\"\n\t\"lock\"\t\"0\"\n}}\n")
}

/// Where a package chosen by the user is written.
///
/// The game unpacks it into a folder with the same name and then uses that in a console
/// command, so only what is safe there is kept.
#[must_use]
pub fn package_path(chosen: &Path) -> PathBuf {
    let name = chosen.file_name().unwrap_or_default().to_string_lossy();
    let name = name.strip_suffix(".bmz").unwrap_or(&name);
    let safe = |c: char| c.is_ascii_alphanumeric() || c == '-';
    let name = name.replace(|c| !safe(c), "_");
    chosen.with_file_name(format!("{name}.{PACKAGE_EXTENSION}"))
}

/// Writes the file with which other people install the map.
///
/// # Errors
///
/// Fails if the map cannot be read or the file cannot be written.
pub fn write_package(bsp: &Path, title: &str, map: &MapName, to: &Path) -> io::Result<()> {
    let zip = zip(&[
        // Without this one, the game does not show the folder it creates.
        (
            "folderinfo.bns".to_owned(),
            description(title, None).into_bytes(),
        ),
        (
            format!("{map}.bns"),
            description(title, Some(map)).into_bytes(),
        ),
        (format!("{map}.bsp"), std::fs::read(bsp)?),
    ])?;
    std::fs::write(to, zip)
}

impl PortalInstall {
    /// Copies a compiled map to the game, and shows it in the list of bonus maps.
    ///
    /// # Errors
    ///
    /// Fails if the maps folder is not writable.
    pub fn install_bonus_map(&self, bsp: &Path, title: &str, map: &MapName) -> io::Result<()> {
        self.install_map(bsp, map)?;
        let file = self.game_dir().join("maps").join(format!("{map}.bns"));
        std::fs::write(file, description(title, Some(map)))
    }
}

/// Packs files in a zip, without compression, which the game cannot undo.
fn zip(files: &[(String, Vec<u8>)]) -> io::Result<Vec<u8>> {
    let size = |length: usize| u32::try_from(length).map_err(io::Error::other);
    let (mut out, mut directory) = (Vec::new(), Vec::new());
    for (name, content) in files {
        let start = size(out.len())?;
        // Version, flags, method, time and date (1980-01-01), and then what is in the file.
        let mut header = Vec::new();
        for value in [20_u16, 0, 0, 0, 0x21] {
            header.extend(value.to_le_bytes());
        }
        let length = size(content.len())?;
        for value in [crc32(content), length, length, size(name.len())?] {
            // The last one is a name of two bytes and an extra field of two, always empty.
            header.extend(value.to_le_bytes());
        }
        out.write_all(b"PK\x03\x04")?;
        out.write_all(&header)?;
        out.write_all(name.as_bytes())?;
        out.write_all(content)?;

        directory.write_all(b"PK\x01\x02\x14\0")?;
        directory.write_all(&header)?;
        // No comment, first disk and no attributes.
        directory.write_all(&[0; 10])?;
        directory.write_all(&start.to_le_bytes())?;
        directory.write_all(name.as_bytes())?;
    }
    let start = size(out.len())?;
    out.write_all(&directory)?;
    out.write_all(b"PK\x05\x06\0\0\0\0")?;
    let count = u16::try_from(files.len()).map_err(io::Error::other)?;
    out.write_all(&count.to_le_bytes())?;
    out.write_all(&count.to_le_bytes())?;
    out.write_all(&size(directory.len())?.to_le_bytes())?;
    out.write_all(&start.to_le_bytes())?;
    out.write_all(&[0; 2])?;
    Ok(out)
}

/// Checksum used by zip files.
fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
            (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packages_have_the_map_and_its_descriptions() {
        let folder = tempfile::tempdir().unwrap();
        let bsp = folder.path().join("map.bsp");
        std::fs::write(&bsp, "123456789").unwrap();
        let title = "My \"best\" level";
        let map = MapName::from_level(title);
        let package = folder.path().join("map.bmz");
        write_package(&bsp, title, &map, &package).unwrap();

        let zip = std::fs::read(package).unwrap();
        let number = |at: usize| u32::from_le_bytes(zip[at..at + 4].try_into().unwrap()) as usize;
        // Follows the list at the end, as every program that opens it does.
        let mut entry = number(zip.len() - 6);
        let mut names = Vec::new();
        while zip[entry..].starts_with(b"PK\x01\x02") {
            let name = &zip[entry + 46..][..number(entry + 28)];
            let start = number(entry + 42);
            assert!(zip[start..].starts_with(b"PK\x03\x04"));
            let content = &zip[start + 30 + name.len()..][..number(entry + 20)];
            names.push(std::str::from_utf8(name).unwrap());
            if names.len() == 3 {
                assert_eq!(
                    (content, number(entry + 16)),
                    (&b"123456789"[..], 0xCBF4_3926)
                );
            } else {
                assert!(content.starts_with(b"\"My  best  level\"\n{"));
            }
            entry += 46 + name.len();
        }
        assert_eq!(entry, zip.len() - 22);
        assert_eq!(
            names,
            [
                "folderinfo.bns",
                "lti_my_best_level.bns",
                "lti_my_best_level.bsp"
            ]
        );
    }

    #[test]
    fn package_names_are_safe_for_the_console() {
        let name = |chosen: &str| package_path(&Path::new("a b").join(chosen));
        assert_eq!(name("lti_x.bmz"), Path::new("a b/lti_x.bmz"));
        assert_eq!(
            name("Minha sala; 1.0"),
            Path::new("a b/Minha_sala__1_0.bmz")
        );
    }
}
