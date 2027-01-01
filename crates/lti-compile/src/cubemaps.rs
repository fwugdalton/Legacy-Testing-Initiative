//! Lets the game photograph the rooms of a finished map, for its reflections.
//!
//! Only the engine can do it, with `-buildcubemaps`: it opens the map, stores what one sees
//! from each `env_cubemap` in the file, and closes by itself. It runs on a folder of ours
//! that borrows the content of the game, so the settings and the files of the player stay
//! as they are.

use std::io;
use std::path::Path;
use std::time::Duration;

use crate::pipeline::{Cancel, Compiler, Profile, Tool, supervise};
use crate::runner::Runner;

/// Time after which the game is considered stuck, for example in an error message.
const LIMIT: Duration = Duration::from_secs(180);

/// Tells the engine where everything is. What comes first is where it writes.
const GAME_INFO: &str = r#""GameInfo"
{
	game "Portal"
	type singleplayer_only
	hasportals 1
	FileSystem
	{
		SteamAppId 400
		SearchPaths
		{
			game+mod+mod_write+game_write+default_write_path |gameinfo_path|.
			platform |gameinfo_path|platform
			config |gameinfo_path|platform/config
			game+mod |all_source_engine_paths|portal/portal_pak.vpk
			game |all_source_engine_paths|hl2/hl2_textures.vpk
			game |all_source_engine_paths|hl2/hl2_misc.vpk
			platform |all_source_engine_paths|platform/platform_misc.vpk
			game |all_source_engine_paths|portal
			gamebin |all_source_engine_paths|portal/bin
			game |all_source_engine_paths|hl2
			platform |all_source_engine_paths|platform
		}
	}
}
"#;

impl Compiler<'_> {
    /// Adds the reflections to a map. Returns `false` if the game could not make them, and
    /// then the map stays as it was, or `None` if the user cancelled.
    pub(crate) fn reflect(&self, bsp: &Path, cancel: &Cancel) -> io::Result<Option<bool>> {
        // Always the same folder, because the engine keeps settings by the name of it.
        let folder = self.data.join("cubemaps");
        clear(&folder)?;
        for name in ["maps", "platform/config"] {
            std::fs::create_dir_all(folder.join(name))?;
        }
        std::fs::write(folder.join("gameinfo.txt"), GAME_INFO)?;
        let map = Path::new(bsp.file_stem().unwrap_or_default());
        let copy = folder.join("maps").join(map).with_extension("bsp");
        std::fs::copy(bsp, &copy)?;

        // shortcut: a quick build has no reflections for who plays without HDR. Read the
        // settings of the game if somebody needs them.
        let levels: &[&str] = match self.profile {
            Profile::Fast => &["2"],
            Profile::Final => &["0", "2"],
        };
        let mut is_done = true;
        let mut before = std::fs::read(bsp)?;
        for level in levels {
            let program = self.install.root().join(Tool::Cubemaps.file_name());
            let mut command = self.runner.command(&program);
            command
                .current_dir(&folder)
                .env("DXVK_LOG_PATH", "none")
                .env("DXVK_STATE_CACHE", "0")
                .arg("-game")
                .arg(self.runner.windows_path(&folder))
                .args(Tool::Cubemaps.options(self.profile))
                .args(["+mat_hdr_level", level, "+map"])
                .arg(map);
            if let Runner::Wine { .. } = self.runner {
                // The game brings what it needs for this one. The other one would need
                // files that only the script of Proton puts in place.
                command.arg("-vulkan");
            }
            let Some(code) = supervise(command, cancel, Some(LIMIT), |_| ())? else {
                clear(&folder)?;
                return Ok(None);
            };
            // The game may end well without having opened the map. It may also fail after the
            // work, while it closes: some names of maps always end with code 5.
            let after = std::fs::read(&copy)?;
            is_done &= code.is_some() && after != before;
            before = after;
        }
        if is_done {
            std::fs::copy(&copy, bsp)?;
        }
        clear(&folder)?;
        Ok(Some(is_done))
    }
}

/// Removes our folder, if it is there.
fn clear(folder: &Path) -> io::Result<()> {
    match std::fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
