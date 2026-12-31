//! Textures and models of the game, ready for the renderer.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use lti_assets::{AssetError, GameFiles, Image, ModelVertex};
use lti_compile::PortalInstall;
use lti_level::{
    Cell, CubeType, Element, ElementKind, Face, Facing, Level, Light, MAX_SECONDS, Plate, Side,
};
use lti_render::SurfaceVertex;
use lti_vmf::{Model, Sign};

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

/// What the faces and the flat pieces of the elements have, in the order of the images.
fn surface_materials() -> impl Iterator<Item = &'static str> {
    let surfaces = lti_vmf::SURFACE_MATERIALS.into_iter();
    let surfaces = surfaces.map(|(_, material)| material);
    surfaces.chain(lti_vmf::EXTRA_MATERIALS)
}

impl Library {
    /// Reads what the faces and the elements need.
    pub fn read(install: &PortalInstall) -> Result<Self, AssetError> {
        let files = GameFiles::open(install.root())?;
        let mut images = Vec::new();
        for material in surface_materials() {
            images.push(files.texture(material)?);
        }
        // Any face will do, because only the names of what is on it matter here.
        let face = Face {
            cell: Cell::new(0, 0, 0),
            side: Side::Down,
        };
        let mut signs = HashMap::new();
        let still = [lti_vmf::SIGN, lti_vmf::BOLTED_FRAME].into_iter();
        let still = still.chain(lti_vmf::ICONS.map(|(_, material, _)| material));
        let still = still.chain(lti_vmf::PLATES);
        let still = still.map(|material| (material, 0));
        let clock = Element::new(ElementKind::Countdown, Facing::East);
        let clocks = (1..=MAX_SECONDS).map(|seconds| Element { seconds, ..clock });
        let exit = Element::new(ElementKind::Exit, Facing::East);
        let others = clocks.chain([exit]);
        let others = others.flat_map(|element| lti_vmf::signs(face, element));
        let others = others.map(|sign| (sign.material, sign.frame));
        for (material, frame) in still.chain(others) {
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
        let cube = Element::new(ElementKind::Cube, Facing::East);
        let cubes = CubeType::ALL.map(|cube_type| Element {
            cube: cube_type,
            ..cube
        });
        let elements = ElementKind::ALL.map(|kind| Element::new(kind, Facing::East));
        let elements = elements.into_iter().chain(cubes);
        let mut models: Vec<_> = elements
            .flat_map(|element| lti_vmf::look(&level, face, element).models)
            .collect();
        models.push(lti_vmf::sign_frame(&place));
        models.extend(lti_vmf::CHAMBER_SIGNS.map(|path| Model {
            path,
            skin: lti_vmf::CHAMBER_SIGN_SKIN,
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
        let look = lti_vmf::look(level, face, element);
        for panel in look.panels {
            let index = surface_materials()
                .zip(0..)
                .find(|(name, _)| *name == panel.material);
            let index = index.map_or(0, |(_, index)| index);
            vertices.extend(lti_render::panel(&panel.corners, panel.side, index));
        }
        for model in look.models {
            vertices.extend(self.model(&model));
        }
        for sign in look.signs.into_iter().chain(lti_vmf::signs(face, element)) {
            vertices.extend(self.square(&sign));
        }
        vertices
    }

    /// Triangles of a sign beside a door, with its frame.
    pub fn sign(&self, place: &Light) -> Vec<SurfaceVertex> {
        let mut vertices = self.model(&lti_vmf::sign_frame(place));
        vertices.extend(self.square(&Sign {
            place: *place,
            depth: lti_vmf::SIGN_DEPTH,
            material: lti_vmf::SIGN,
            frame: 0,
        }));
        vertices
    }

    /// Triangles of a plate with dots.
    pub fn plate(&self, plate: &Plate) -> [SurfaceVertex; 6] {
        let index = self.signs.get(&(lti_vmf::plate_material(plate), 0));
        lti_render::sign(&plate.place, plate.up, 0, index.copied().unwrap_or(0))
    }

    /// Triangles of what a sign shows.
    fn square(&self, sign: &Sign) -> [SurfaceVertex; 6] {
        let index = self.signs.get(&(sign.material, sign.frame));
        lti_render::sign(
            &sign.place,
            Side::Up,
            sign.depth,
            index.copied().unwrap_or(0),
        )
    }

    /// Triangles of a model.
    fn model(&self, model: &Model) -> Vec<SurfaceVertex> {
        let meshes = self.models.get(&(model.path, model.skin));
        let triangles = meshes.into_iter().flatten().flat_map(|(material, mesh)| {
            lti_render::model(mesh, *material, model.origin, model.angles)
        });
        triangles.collect()
    }
}
