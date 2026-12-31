//! Valve Pak: a directory file plus numbered archives with the contents.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::bytes::Reader;

/// First four bytes of every directory file.
const SIGNATURE: u32 = 0x55AA_1234;

/// Archive number that means "inside the directory file itself".
const IN_DIRECTORY: u16 = 0x7FFF;

/// Marks the end of each directory entry.
const TERMINATOR: u16 = 0xFFFF;

/// Where the content of a file is.
#[derive(Debug, Clone)]
struct Entry {
    /// First bytes of the content, stored in the directory for speed.
    preload: Vec<u8>,
    archive: u16,
    offset: u64,
    length: usize,
}

/// An open package. Only the directory stays in memory.
#[derive(Debug)]
pub struct Vpk {
    /// Path of the directory file, which ends in `_dir.vpk`.
    directory: PathBuf,
    /// Start of the contents stored in the directory file.
    data_start: u64,
    entries: HashMap<String, Entry>,
}

impl Vpk {
    /// Reads the directory of a package.
    pub fn open(directory: PathBuf) -> io::Result<Self> {
        let bytes = std::fs::read(&directory)?;
        let (entries, data_start) = parse(&bytes)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "damaged VPK directory"))?;
        Ok(Self {
            directory,
            data_start,
            entries,
        })
    }

    /// Reads a file, or returns `None` if the package does not have it.
    ///
    /// `path` must be in lower case and use `/`.
    pub fn read(&self, path: &str) -> Option<io::Result<Vec<u8>>> {
        self.entries.get(path).map(|entry| self.load(entry))
    }

    /// Reads the content described by an entry.
    fn load(&self, entry: &Entry) -> io::Result<Vec<u8>> {
        let mut content = entry.preload.clone();
        if entry.length > 0 {
            let (path, start) = if entry.archive == IN_DIRECTORY {
                (self.directory.clone(), self.data_start)
            } else {
                (archive_path(&self.directory, entry.archive), 0)
            };
            let mut file = File::open(path)?;
            file.seek(SeekFrom::Start(start + entry.offset))?;
            // `take` instead of a buffer of the announced size, because the
            // size cannot be trusted in a damaged file.
            let read = file.take(entry.length as u64).read_to_end(&mut content)?;
            if read != entry.length {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
        }
        Ok(content)
    }
}

/// Path of a numbered archive: `pak_dir.vpk` becomes `pak_003.vpk`.
fn archive_path(directory: &Path, archive: u16) -> PathBuf {
    let name = directory.file_name().unwrap_or_default().to_string_lossy();
    let base = name.strip_suffix("_dir.vpk").unwrap_or(&name);
    directory.with_file_name(format!("{base}_{archive:03}.vpk"))
}

/// Reads the entries and the position where the directory ends.
fn parse(bytes: &[u8]) -> Option<(HashMap<String, Entry>, u64)> {
    let mut reader = Reader::at(bytes, 0);
    if reader.u32()? != SIGNATURE {
        return None;
    }
    let version = reader.u32()?;
    let tree_size = reader.size()?;
    let header_size = match version {
        1 => 12,
        2 => 28,
        _ => return None,
    };
    reader = Reader::at(bytes, header_size);

    // The tree has three levels: extension, folder and name. An empty text
    // closes each level, and a single space stands for "none".
    let mut entries = HashMap::new();
    loop {
        let extension = reader.text()?;
        if extension.is_empty() {
            break;
        }
        loop {
            let folder = reader.text()?;
            if folder.is_empty() {
                break;
            }
            loop {
                let name = reader.text()?;
                if name.is_empty() {
                    break;
                }
                let _checksum = reader.u32()?;
                let preload_size = usize::from(reader.u16()?);
                let archive = reader.u16()?;
                let offset = u64::from(reader.u32()?);
                let length = reader.size()?;
                if reader.u16()? != TERMINATOR {
                    return None;
                }
                let preload = reader.take(preload_size)?.to_vec();
                let folder = if folder == " " {
                    String::new()
                } else {
                    format!("{folder}/")
                };
                let path = format!("{folder}{name}.{extension}").to_lowercase();
                entries.insert(
                    path,
                    Entry {
                        preload,
                        archive,
                        offset,
                        length,
                    },
                );
            }
        }
    }
    let data_start = u64::try_from(header_size.checked_add(tree_size)?).ok()?;
    Some((entries, data_start))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Builds a package with one file split between the preload area and an
    /// archive, and one stored in the directory itself.
    pub fn sample(folder: &Path) -> PathBuf {
        let mut tree = Vec::new();
        let mut entry = |texts: &[&str], preload: &[u8], archive: u16, offset: u32, length: u32| {
            for text in texts {
                tree.extend(text.as_bytes());
                tree.push(0);
            }
            tree.extend(0u32.to_le_bytes());
            tree.extend(u16::try_from(preload.len()).unwrap().to_le_bytes());
            tree.extend(archive.to_le_bytes());
            tree.extend(offset.to_le_bytes());
            tree.extend(length.to_le_bytes());
            tree.extend(TERMINATOR.to_le_bytes());
            tree.extend(preload);
        };
        entry(&["vmt", "materials/Metal", "wall"], b"ab", 3, 1, 2);
        entry(&["readme"], b"", IN_DIRECTORY, 0, 5);
        // Closes the names, the folders and the extensions.
        tree.extend([0, 0, 0]);

        let mut directory = Vec::new();
        directory.extend(SIGNATURE.to_le_bytes());
        directory.extend(1u32.to_le_bytes());
        directory.extend(u32::try_from(tree.len()).unwrap().to_le_bytes());
        directory.extend(tree);
        directory.extend(b"hello");
        let path = folder.join("test_dir.vpk");
        std::fs::write(&path, directory).unwrap();
        std::fs::write(folder.join("test_003.vpk"), "?cd?").unwrap();
        path
    }

    #[test]
    fn contents_come_from_every_place() {
        let folder = tempfile::tempdir().unwrap();
        let vpk = Vpk::open(sample(folder.path())).unwrap();
        let read = |path: &str| vpk.read(path).map(Result::unwrap);
        assert_eq!(read("materials/metal/wall.vmt").unwrap(), b"abcd");
        assert_eq!(read("materials/metal/readme.vmt").unwrap(), b"hello");
        assert!(read("materials/other.vmt").is_none());
    }

    #[test]
    fn damaged_directories_are_errors() {
        let folder = tempfile::tempdir().unwrap();
        let bytes = std::fs::read(sample(folder.path())).unwrap();
        let path = folder.path().join("cut_dir.vpk");
        for length in [0, 4, 11, 20, 40, 60] {
            std::fs::write(&path, &bytes[..length]).unwrap();
            assert!(Vpk::open(path.clone()).is_err(), "{length}");
        }
    }
}
