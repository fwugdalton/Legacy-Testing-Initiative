//! Finds files in the packages of the game.

use std::io;
use std::path::{Path, PathBuf};

use crate::mdl::{self, ModelMesh};
use crate::vmt;
use crate::vpk::Vpk;
use crate::vtf::{self, Image};

/// Packages with textures, in the order the game searches them.
///
/// Taken from `gameinfo.txt`. The other packages only hold sounds.
const PACKAGES: [&str; 3] = [
    "portal/portal_pak_dir.vpk",
    "hl2/hl2_textures_dir.vpk",
    "hl2/hl2_misc_dir.vpk",
];

/// How many materials may include one another before we suspect a cycle.
const MAX_INCLUDES: usize = 8;

/// Reasons why a game file cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    /// A package could not be read.
    #[error("could not read {}: {error}", path.display())]
    Package {
        /// Path of the package.
        path: PathBuf,
        /// Error reported by the system.
        error: io::Error,
    },
    /// No package has the file.
    #[error("{0} was not found in the game")]
    NotFound(String),
    /// The file exists but could not be read.
    #[error("could not read {0}: {1}")]
    Unreadable(String, io::Error),
    /// The file exists but its content is not supported.
    #[error("{0} has an unsupported format")]
    Unsupported(String),
}

/// Read-only view of the files of an installed game.
#[derive(Debug)]
pub struct GameFiles {
    packages: Vec<Vpk>,
}

impl GameFiles {
    /// Opens the packages inside the main folder of Portal.
    ///
    /// # Errors
    ///
    /// Fails if a package is missing or damaged.
    pub fn open(root: &Path) -> Result<Self, AssetError> {
        let packages = PACKAGES
            .iter()
            .map(|package| {
                let path = root.join(package);
                Vpk::open(path.clone()).map_err(|error| AssetError::Package { path, error })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { packages })
    }

    /// Reads a file, given its path inside the game, such as
    /// `materials/metal/metalwall048b.vmt`.
    ///
    /// # Errors
    ///
    /// Fails if no package has the file or it cannot be read.
    pub fn read(&self, path: &str) -> Result<Vec<u8>, AssetError> {
        let path = vmt::normalize(path);
        match self.packages.iter().find_map(|vpk| vpk.read(&path)) {
            Some(result) => result.map_err(|error| AssetError::Unreadable(path, error)),
            None => Err(AssetError::NotFound(path)),
        }
    }

    /// Reads a material, following the ones it is based on.
    fn material(&self, name: &str) -> Result<vmt::Material, AssetError> {
        let mut path = format!("materials/{name}.vmt");
        let mut found = vmt::Material::default();
        for _ in 0..MAX_INCLUDES {
            let text = self.read(&path)?;
            let next = vmt::parse(&String::from_utf8_lossy(&text));
            found.base_texture = found.base_texture.or(next.base_texture);
            found.no_portal |= next.no_portal;
            found.see_through |= next.see_through;
            match next.include {
                Some(include) => path = include,
                None => return Ok(found),
            }
        }
        Err(AssetError::Unsupported(path))
    }

    /// Decodes the main texture of a material, such as `METAL/METALWALL048B`. The
    /// alpha is what can be seen through.
    ///
    /// # Errors
    ///
    /// Fails if the material or its texture is missing or not supported.
    pub fn texture(&self, material: &str) -> Result<Image, AssetError> {
        self.texture_frame(material, 0)
    }

    /// Like [`GameFiles::texture`], for one frame of an animated texture.
    ///
    /// # Errors
    ///
    /// Also fails if the texture does not have that frame.
    pub fn texture_frame(&self, material: &str, frame: usize) -> Result<Image, AssetError> {
        let found = self.material(material)?;
        let name = found
            .base_texture
            .ok_or_else(|| AssetError::Unsupported(material.to_owned()))?;
        let path = format!("materials/{name}.vtf");
        let image = vtf::decode(&self.read(&path)?, frame);
        let mut image = image.ok_or(AssetError::Unsupported(path))?;
        if !found.see_through {
            image.rgba.chunks_mut(4).for_each(|pixel| pixel[3] = 255);
        }
        Ok(image)
    }

    /// Reads the shape of a model, such as `models/props/metal_box.mdl`.
    ///
    /// The materials of the meshes come with their folder, ready to be given to
    /// [`GameFiles::texture`].
    ///
    /// # Errors
    ///
    /// Fails if one of the files of the model is missing or not supported.
    pub fn model(&self, path: &str, skin: usize) -> Result<Vec<ModelMesh>, AssetError> {
        let base = path.strip_suffix(".mdl").unwrap_or(path);
        let mdl = self.read(path)?;
        let vvd = self.read(&format!("{base}.vvd"))?;
        let vtx = self.read(&format!("{base}.dx90.vtx"))?;
        let unsupported = || AssetError::Unsupported(path.to_owned());
        let mut meshes = mdl::decode(&mdl, &vvd, &vtx, skin).ok_or_else(unsupported)?;
        let folders = mdl::material_folders(&mdl).ok_or_else(unsupported)?;
        for mesh in &mut meshes {
            let found = folders
                .iter()
                .map(|folder| format!("{folder}{}", mesh.material))
                .find(|name| self.material(name).is_ok());
            mesh.material = found.ok_or_else(|| AssetError::NotFound(mesh.material.clone()))?;
        }
        Ok(meshes)
    }

    /// Tells whether the engine rejects portals on a material.
    ///
    /// # Errors
    ///
    /// Fails if the material is missing.
    pub fn rejects_portals(&self, material: &str) -> Result<bool, AssetError> {
        Ok(self.material(material)?.no_portal)
    }
}
