//! Checks the readers against the files of an installed copy of Portal.
//!
//! Ignored by default and in CI. Run with
//! `cargo test -p sgm-assets -- --ignored`.

use sgm_assets::GameFiles;
use sgm_compile::PortalInstall;
use sgm_vmf::{SURFACE_MATERIALS, material_name};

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
            surface == sgm_level::Surface::NoPortal,
            "{name}"
        );
    }
}
