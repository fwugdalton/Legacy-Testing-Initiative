//! Automatic copies of unsaved work.
//!
//! Each running program owns a session: a lock file that names the open project
//! and a copy of the level next to it. The operating system releases the lock
//! when the program ends for any reason, so a session with a copy and without a
//! lock belongs to a program that crashed.

use std::fs::{File, TryLockError};
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use lti_level::{Level, ProjectError};

/// Time between automatic copies.
pub const INTERVAL: Duration = Duration::from_secs(20);

/// Extension of the lock files.
const LOCK_EXTENSION: &str = "lock";

/// Extension of the copies.
const COPY_EXTENSION: &str = "lti.json";

/// The automatic copies of this program.
pub struct Autosave {
    /// Path of the lock file.
    path: PathBuf,
    /// Keeps the lock while the program runs.
    lock: File,
    /// Revision of the level in the last copy.
    saved_revision: u64,
    last_copy: Instant,
}

/// Work left behind by a program that crashed.
pub struct Recovered {
    /// The level as it was in the last copy.
    pub level: Level,
    /// Project file it belonged to, if it had one.
    pub project: Option<PathBuf>,
    session: PathBuf,
}

impl Autosave {
    /// Starts a session in the given folder.
    pub fn start(folder: &Path) -> io::Result<Self> {
        std::fs::create_dir_all(folder)?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let name = format!("{}-{}", now.as_millis(), std::process::id());
        let path = folder.join(name).with_extension(LOCK_EXTENSION);
        let lock = File::create_new(&path)?;
        lock.lock()?;
        Ok(Self {
            path,
            lock,
            saved_revision: 0,
            last_copy: Instant::now(),
        })
    }

    /// Records which project is open, for the case of a crash.
    pub fn set_project(&mut self, project: Option<&Path>) -> io::Result<()> {
        self.lock.set_len(0)?;
        self.lock.rewind()?;
        if let Some(project) = project {
            self.lock.write_all(project.to_string_lossy().as_bytes())?;
        }
        self.lock.flush()
    }

    /// Copies the level if it changed and enough time has passed.
    pub fn update(&mut self, level: &Level, revision: u64) -> Result<(), ProjectError> {
        if revision == self.saved_revision || self.last_copy.elapsed() < INTERVAL {
            return Ok(());
        }
        self.copy(level, revision)
    }

    /// Copies the level right now.
    pub fn copy(&mut self, level: &Level, revision: u64) -> Result<(), ProjectError> {
        // Counted even on failure, so an error is not repeated on every frame.
        self.last_copy = Instant::now();
        level.save(&self.path.with_extension(COPY_EXTENSION))?;
        self.saved_revision = revision;
        Ok(())
    }

    /// Removes the copy, because the work is safe elsewhere.
    pub fn clear(&mut self, revision: u64) {
        self.saved_revision = revision;
        // There may be no copy yet.
        let _ = std::fs::remove_file(self.path.with_extension(COPY_EXTENSION));
    }

    /// Finds the work of programs that crashed, newest first.
    pub fn recoverable(folder: &Path) -> Vec<Recovered> {
        let Ok(files) = std::fs::read_dir(folder) else {
            return Vec::new();
        };
        let mut sessions: Vec<PathBuf> = files
            .filter_map(|file| Some(file.ok()?.path()))
            .filter(|path| path.extension().is_some_and(|e| e == LOCK_EXTENSION))
            .collect();
        sessions.sort_unstable_by(|a, b| b.cmp(a));
        sessions.into_iter().filter_map(recover).collect()
    }
}

impl Drop for Autosave {
    /// A normal exit leaves nothing behind.
    fn drop(&mut self) {
        self.clear(self.saved_revision);
        // Windows refuses to delete a file that is locked.
        let _ = self.lock.unlock();
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Reads an abandoned session. Sessions without a copy are cleaned up.
fn recover(session: PathBuf) -> Option<Recovered> {
    let mut lock = File::options().read(true).write(true).open(&session).ok()?;
    match lock.try_lock() {
        Ok(()) => {}
        // Another window of the program is using it.
        Err(TryLockError::WouldBlock | TryLockError::Error(_)) => return None,
    }
    let copy = session.with_extension(COPY_EXTENSION);
    if !copy.exists() {
        drop(lock);
        let _ = std::fs::remove_file(&session);
        return None;
    }
    // A copy that cannot be read stays on disk, in case it can be repaired.
    let level = Level::load(&copy).ok()?;
    let mut project = String::new();
    lock.read_to_string(&mut project).ok()?;
    Some(Recovered {
        level,
        project: (!project.is_empty()).then(|| project.into()),
        session,
    })
}

impl Recovered {
    /// Deletes the copy from the disk.
    pub fn discard(&self) {
        let _ = std::fs::remove_file(self.session.with_extension(COPY_EXTENSION));
        let _ = std::fs::remove_file(&self.session);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crash_leaves_a_copy_and_a_normal_exit_does_not() {
        let folder = tempfile::tempdir().unwrap();
        let level = Level::room("work", [2, 2, 1]);
        let project = Path::new("/levels/work.lti.json");

        let mut session = Autosave::start(folder.path()).unwrap();
        session
            .set_project(Some(Path::new("/a/longer/path/before")))
            .unwrap();
        session.set_project(Some(project)).unwrap();
        session.copy(&level, 1).unwrap();
        // While the program runs, its copy is not offered to another window.
        assert!(Autosave::recoverable(folder.path()).is_empty());

        // A crash releases the lock without running the cleanup.
        session.lock.unlock().unwrap();
        let found = Autosave::recoverable(folder.path());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].level, level);
        assert_eq!(found[0].project.as_deref(), Some(project));

        drop(found);
        drop(session);
        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    #[test]
    fn discarding_removes_every_file() {
        let folder = tempfile::tempdir().unwrap();
        let mut session = Autosave::start(folder.path()).unwrap();
        session.copy(&Level::default(), 1).unwrap();
        session.lock.unlock().unwrap();
        Autosave::recoverable(folder.path())[0].discard();
        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    #[test]
    fn copies_wait_for_the_interval() {
        let folder = tempfile::tempdir().unwrap();
        let mut session = Autosave::start(folder.path()).unwrap();
        let copy = session.path.with_extension(COPY_EXTENSION);
        session.update(&Level::default(), 1).unwrap();
        assert!(!copy.exists());
        session.last_copy = Instant::now().checked_sub(INTERVAL).unwrap();
        session.update(&Level::default(), 1).unwrap();
        assert!(copy.exists());
    }
}
