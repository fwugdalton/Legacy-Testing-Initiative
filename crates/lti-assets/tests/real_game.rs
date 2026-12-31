//! Checks the readers against the files of an installed copy of Portal.
//!
//! Ignored by default and in CI. Run with
//! `cargo test -p lti-assets -- --ignored`.

use lti_assets::GameFiles;
use lti_compile::PortalInstall;
use lti_level::{Element, ElementKind, Facing, Level};
use lti_vmf::{SURFACE_MATERIALS, material_name};

#[test]
#[ignore = "needs Portal"]
fn every_surface_has_a_texture_and_the_right_portal_rule() {
    let install = PortalInstall::detect().unwrap();
    let files = GameFiles::open(install.root()).unwrap();
    for (surface, side) in SURFACE_MATERIALS {
        let name = material_name(surface, side);
        // The generator assumes that one texture covers exactly one block.
        let image = files.texture(name).unwrap();
        assert_eq!((image.width, image.height), (512, 512), "{name}");
        // A decoding mistake would give a flat or random picture.
        let average: usize =
            image.rgba.iter().map(|b| usize::from(*b)).sum::<usize>() / image.rgba.len();
        assert!((20..235).contains(&average), "{name}: {average}");
        assert_eq!(
            files.rejects_portals(name).unwrap(),
            surface == lti_level::Surface::NoPortal,
            "{name}"
        );
    }
}

#[test]
#[ignore = "needs Portal"]
fn every_element_has_readable_models() {
    let install = PortalInstall::detect().unwrap();
    let files = GameFiles::open(install.root()).unwrap();
    let mut level = Level::room("test", [6, 6, 3]);
    let faces: Vec<_> = level.faces().collect();
    for kind in ElementKind::ALL {
        let facing = Facing::East;
        let element = Element::new(kind, facing);
        let place = faces
            .iter()
            .find(|face| level.can_place(**face, kind, None));
        // Doors need a corridor, but their models do not.
        let face = place.copied().unwrap_or(faces[0]);
        level.set_element(face, None);
        for model in lti_vmf::look(&level, face, element).models {
            let meshes = files.model(model.path, model.skin).unwrap();
            let vertices = meshes.iter().flat_map(|mesh| &mesh.vertices);
            // The largest one is the elevator shaft.
            let limit = vertices
                .flat_map(|vertex| vertex.position)
                .fold(0.0f32, |limit, number| limit.max(number.abs()));
            assert!((10.0..400.0).contains(&limit), "{}: {limit}", model.path);
            if model.path.contains("door_reference") {
                // The leaves are thin along the way through the door.
                let vertices = meshes.iter().flat_map(|mesh| &mesh.vertices);
                let depth = vertices.map(|vertex| vertex.position[0].abs());
                assert!(depth.fold(0.0f32, f32::max) < 20.0, "{}", model.path);
            }
            for mesh in &meshes {
                assert_eq!(mesh.vertices.len() % 3, 0);
                files.texture(&mesh.material).unwrap();
            }
        }
    }
}
