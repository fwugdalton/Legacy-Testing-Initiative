//! Textures and models of the game, ready for the renderer.

use std::collections::HashMap;

use sgm_assets::{AssetError, GameFiles, Image, ModelVertex};
use sgm_compile::PortalInstall;
use sgm_level::{Cell, Element, ElementKind, Face, Facing, Level, Light, Picture, Side};
use sgm_render::SurfaceVertex;
use sgm_vmf::Model;

/// A model, as meshes with the position of their material in the list of images.
type Meshes = Vec<(u32, Vec<ModelVertex>)>;

/// Everything read from the game.
pub struct Library {
    /// Materials of the faces, followed by the ones of the models.
    pub images: Vec<Image>,
    /// Models by path and skin.
    models: HashMap<(&'static str, usize), Meshes>,
    /// Position of the materials of the signs in the list of images.
    signs: HashMap<&'static str, u32>,
}

impl Library {
    /// Reads what the faces and the elements need.
    pub fn read(install: &PortalInstall) -> Result<Self, AssetError> {
        let files = GameFiles::open(install.root())?;
        let mut images = Vec::new();
        for (surface, side) in sgm_vmf::SURFACE_MATERIALS {
            images.push(files.texture(sgm_vmf::material_name(surface, side))?);
        }
        let mut signs = HashMap::new();
        let pictures = Picture::ALL.map(sgm_vmf::picture_material);
        for material in [sgm_vmf::SIGN]
            .into_iter()
            .chain(sgm_vmf::EXIT_SIGN)
            .chain(pictures)
        {
            signs.insert(material, u32::try_from(images.len()).unwrap_or(0));
            images.push(files.texture(material)?);
        }
        let mut library = Self {
            images,
            models: HashMap::new(),
            signs,
        };
        let mut known = HashMap::new();
        // Any face will do, because only the names of the models matter here.
        let level = Level::room("", [1, 1, 1]);
        let face = Face {
            cell: Cell::new(0, 0, 0),
            side: Side::Down,
        };
        let place = Light {
            side: Side::East,
            min: [0; 3],
            max: [0; 3],
            axis: None,
        };
        let elements = ElementKind::ALL
            .map(|kind| sgm_vmf::look(&level, face, Element::new(kind, Facing::East)).models);
        let mut models = elements.concat();
        models.extend([sgm_vmf::sign_frame(&place), sgm_vmf::exit_frame(face)]);
        models.extend(sgm_vmf::CHAMBER_SIGNS.map(|path| Model {
            path,
            skin: sgm_vmf::CHAMBER_SIGN_SKIN,
            origin: [0; 3],
            angles: [0; 3],
        }));
        for model in models {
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
            vertices.extend(self.model(&model));
        }
        if element.kind == ElementKind::ExitSign {
            vertices.extend(self.model(&sgm_vmf::exit_frame(face)));
        }
        for sign in sgm_vmf::signs(face, element) {
            vertices.extend(self.square(&sign.place, sign.up, sign.depth, sign.material));
        }
        vertices
    }

    /// Triangles of a sign beside a door, with its frame.
    pub fn sign(&self, place: &Light) -> Vec<SurfaceVertex> {
        let mut vertices = self.model(&sgm_vmf::sign_frame(place));
        vertices.extend(self.square(place, Side::Up, sgm_vmf::SIGN_DEPTH, sgm_vmf::SIGN));
        vertices
    }

    /// Triangles of what a sign shows.
    fn square(&self, place: &Light, up: Side, depth: i32, material: &str) -> [SurfaceVertex; 6] {
        let index = self.signs.get(material).copied().unwrap_or(0);
        sgm_render::sign(place, up, depth, index)
    }

    /// Triangles of a model.
    fn model(&self, model: &Model) -> Vec<SurfaceVertex> {
        let meshes = self.models.get(&(model.path, model.skin));
        let triangles = meshes.into_iter().flatten().flat_map(|(material, mesh)| {
            sgm_render::model(mesh, *material, model.origin, model.angles)
        });
        triangles.collect()
    }
}
