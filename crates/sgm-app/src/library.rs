//! Textures and models of the game, ready for the renderer.

use std::collections::HashMap;

use sgm_assets::{AssetError, GameFiles, Image, ModelVertex};
use sgm_compile::PortalInstall;
use sgm_level::{Cell, Element, ElementKind, Face, Facing, Level, Side};
use sgm_render::SurfaceVertex;

/// A model, as meshes with the position of their material in the list of images.
type Meshes = Vec<(u32, Vec<ModelVertex>)>;

/// Everything read from the game.
pub struct Library {
    /// Materials of the faces, followed by the ones of the models.
    pub images: Vec<Image>,
    /// Models by path and skin.
    models: HashMap<(&'static str, usize), Meshes>,
}

impl Library {
    /// Reads what the faces and the elements need.
    pub fn read(install: &PortalInstall) -> Result<Self, AssetError> {
        let files = GameFiles::open(install.root())?;
        let mut images = Vec::new();
        for (surface, side) in sgm_vmf::SURFACE_MATERIALS {
            images.push(files.texture(sgm_vmf::material_name(surface, side))?);
        }
        let mut library = Self {
            images,
            models: HashMap::new(),
        };
        let mut known = HashMap::new();
        // Any face will do, because only the names of the models matter here.
        let level = Level::room("", [1, 1, 1]);
        let face = Face {
            cell: Cell::new(0, 0, 0),
            side: Side::Down,
        };
        for kind in ElementKind::ALL {
            let facing = Facing::East;
            for model in sgm_vmf::look(&level, face, Element::new(kind, facing)).models {
                if library.models.contains_key(&(model.path, model.skin)) {
                    continue;
                }
                let mut meshes = Vec::new();
                for mesh in files.model(model.path, model.skin)? {
                    let index = match known.get(&mesh.material) {
                        Some(index) => *index,
                        None => {
                            let index = u32::try_from(library.images.len()).unwrap_or(0);
                            library.images.push(files.texture(&mesh.material)?);
                            known.insert(mesh.material, index);
                            index
                        }
                    };
                    meshes.push((index, mesh.vertices));
                }
                library.models.insert((model.path, model.skin), meshes);
            }
        }
        Ok(library)
    }

    /// Triangles of an element.
    pub fn element(&self, level: &Level, face: Face, element: Element) -> Vec<SurfaceVertex> {
        let mut vertices = Vec::new();
        let look = sgm_vmf::look(level, face, element);
        for panel in look.panels {
            vertices.extend(sgm_render::panel(&panel.corners, panel.side, panel.surface));
        }
        for model in look.models {
            for (material, mesh) in self
                .models
                .get(&(model.path, model.skin))
                .into_iter()
                .flatten()
            {
                vertices.extend(sgm_render::model(
                    mesh,
                    *material,
                    model.origin,
                    model.angles,
                ));
            }
        }
        vertices
    }
}
