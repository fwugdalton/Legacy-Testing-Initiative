//! Puts finished maps in the "Bonus maps" list of the game.
//!
//! The game lists the `.bns` files of its `maps` folder. To share a map there is the `.bmz`
//! file, a zip that the button "Import Bonus Maps..." unpacks into a folder of its own.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::install::{MapName, PortalInstall};

/// Extension of the files that the game imports.
pub const PACKAGE_EXTENSION: &str = "bmz";

/// Size of the pictures of the list, in pixels. The game does not resize them.
pub const PICTURE_SIZE: [u32; 2] = [180, 100];

/// How a map appears in the list.
#[derive(Debug, Clone)]
pub struct Listing {
    /// Name that people see.
    pub title: String,
    /// Pixels of its picture of [`PICTURE_SIZE`] as RGBA, from the top left. Without it, the
    /// game shows an icon of its own.
    pub picture: Option<Vec<u8>>,
}

/// Puts a picture in the format TGA, which has to be of 32 bits for the game.
fn tga(pixels: &[u8]) -> Vec<u8> {
    let [width, height] = PICTURE_SIZE.map(|size| (size as u16).to_le_bytes());
    // Without palette or compression.
    let mut file = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    file.extend(width);
    file.extend(height);
    // Bits per pixel, and then eight of transparency and the first row at the top.
    file.extend([32, 0x28]);
    let (pixels, _) = pixels.as_chunks();
    file.extend(pixels.iter().flat_map(|[r, g, b, a]| [b, g, r, a]));
    file
}

/// Text of the file that describes a map, or a folder of maps, for the list.
fn description(title: &str, map: Option<&MapName>, image: &str) -> String {
    // The format has no way to write these inside a text.
    let title = title.replace(|c: char| c == '"' || c.is_control(), " ");
    let map = map.map_or_else(String::new, |map| format!("\t\"map\"\t\"{map}\"\n"));
    format!(
        "\"{title}\"\n{{\n{map}\t\"image\"\t\"{image}\"\n\t\"comment\"\t\"\"\n\t\"lock\"\t\"0\"\n}}\n"
    )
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
pub fn write_package(bsp: &Path, list: &Listing, map: &MapName, to: &Path) -> io::Result<()> {
    // Beside the description, in the folder that the game chooses.
    let image = format!("./{map}.tga");
    let mut files = vec![
        // Without this one, the game does not show the folder it creates.
        (
            "folderinfo.bns".to_owned(),
            description(&list.title, None, "").into_bytes(),
        ),
        (
            format!("{map}.bns"),
            description(&list.title, Some(map), &image).into_bytes(),
        ),
        (format!("{map}.bsp"), std::fs::read(bsp)?),
    ];
    if let Some(picture) = &list.picture {
        files.push((format!("{map}.tga"), tga(picture)));
        // The game looks for this name by itself.
        files.push(("foldericon.tga".to_owned(), tga(picture)));
    }
    std::fs::write(to, zip(&files)?)
}

impl PortalInstall {
    /// Copies a compiled map to the game, and shows it in the list of bonus maps.
    ///
    /// # Errors
    ///
    /// Fails if the maps folder is not writable.
    pub fn install_bonus_map(&self, bsp: &Path, list: &Listing, map: &MapName) -> io::Result<()> {
        self.install_map(bsp, map)?;
        let file = self.game_dir().join("maps").join(map.as_str());
        if let Some(picture) = &list.picture {
            std::fs::write(file.with_extension("tga"), tga(picture))?;
        }
        let image = format!("maps/{map}.tga");
        let text = description(&list.title, Some(map), &image);
        std::fs::write(file.with_extension("bns"), text)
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
        let picture = vec![0; (4 * PICTURE_SIZE[0] * PICTURE_SIZE[1]) as usize];
        let list = Listing {
            title: title.to_owned(),
            picture: Some(picture),
        };
        write_package(&bsp, &list, &map, &package).unwrap();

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
            } else if names.len() > 3 {
                // Its header, and 32 bits per pixel.
                assert_eq!(content.len(), 18 + 180 * 100 * 4);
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
                "lti_my_best_level.bsp",
                "lti_my_best_level.tga",
                "foldericon.tga",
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
