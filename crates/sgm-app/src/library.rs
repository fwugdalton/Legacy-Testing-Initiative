//! Textures and models of the game, ready for the renderer.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use sgm_assets::{AssetError, GameFiles, Image, ModelVertex};
use sgm_compile::PortalInstall;
use sgm_level::{Cell, Element, ElementKind, Face, Facing, Level, Light, Side};
use sgm_render::SurfaceVertex;
use sgm_vmf::{Model, Sign};

use crate::app::SECONDS;

/// A model, as meshes with the position of their material in the list of images.
type Meshes = Vec<(u32, Vec<ModelVertex>)>;

/// Everything read from the game.
pub struct Library {
    /// Materials of the faces, followed by the ones of the models.
    pub images: Vec<Image>,
    /// Models by path and skin.
    models: HashMap<(&'static str, usize), Meshes>,
    /// Position of the materials of the signs in the list of images, with the image
    /// each one shows.
    signs: HashMap<(&'static str, usize), u32>,
}

impl Library {
    /// Reads what the faces and the elements need.
    pub fn read(install: &PortalInstall) -> Result<Self, AssetError> {
        let files = GameFiles::open(install.root())?;
        let mut images = Vec::new();
        for (surface, side) in sgm_vmf::SURFACE_MATERIALS {
            images.push(files.texture(sgm_vmf::material_name(surface, side))?);
        }
        // Any face will do, because only the names of what is on it matter here.
        let face = Face {
            cell: Cell::new(0, 0, 0),
            side: Side::Down,
        };
        let mut signs = HashMap::new();
        let still = [sgm_vmf::SIGN].into_iter().chain(sgm_vmf::EXIT_SIGN);
        let still = still.chain(sgm_vmf::ICONS.map(|(_, material, _)| material));
        let still = still.map(|material| (material, 0));
        let clocks = SECONDS.into_iter().flat_map(|seconds| {
            let clock = Element::new(ElementKind::Countdown, Facing::East);
            let signs = sgm_vmf::signs(face, Element { seconds, ..clock });
            signs.into_iter().map(|sign| (sign.material, sign.frame))
        });
        for (material, frame) in still.chain(clocks) {
            if let Entry::Vacant(entry) = signs.entry((material, frame)) {
                entry.insert(u32::try_from(images.len()).unwrap_or(0));
                images.push(files.texture_frame(material, frame)?);
            }
        }
        let mut library = Self {
            images,
            models: HashMap::new(),
            signs,
        };
        let mut known = HashMap::new();
        let level = Level::room("", [1, 1, 1]);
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
        for sign in look.signs.into_iter().chain(sgm_vmf::signs(face, element)) {
            vertices.extend(self.square(&sign));
        }
        vertices
    }

    /// Triangles of a sign beside a door, with its frame.
    pub fn sign(&self, place: &Light) -> Vec<SurfaceVertex> {
        let mut vertices = self.model(&sgm_vmf::sign_frame(place));
        vertices.extend(self.square(&Sign {
            place: *place,
            up: Side::Up,
            depth: sgm_vmf::SIGN_DEPTH,
            material: sgm_vmf::SIGN,
            frame: 0,
        }));
        vertices
    }

    /// Triangles of what a sign shows.
    fn square(&self, sign: &Sign) -> [SurfaceVertex; 6] {
        let index = self.signs.get(&(sign.material, sign.frame));
        sgm_render::sign(
            &sign.place,
            sign.up,
            sign.depth,
            index.copied().unwrap_or(0),
        )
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
