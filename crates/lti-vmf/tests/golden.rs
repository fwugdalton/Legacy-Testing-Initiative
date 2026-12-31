//! Compares generated maps with reviewed copies stored in `tests/golden`.
//!
//! After an intended change, run the tests with `UPDATE_GOLDEN=1` and review
//! the difference before committing it.

// `allow-unwrap-in-tests` does not reach helper functions of integration tests.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use lti_level::{Cell, ElementKind, Face, Level, Side, Surface};

/// Fails if the map generated for `level` differs from the stored copy.
fn check(name: &str, level: &Level) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    let actual = lti_vmf::export(level).unwrap();
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, &actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap();
    assert!(
        actual == expected,
        "{name} changed; run with UPDATE_GOLDEN=1 and review the diff"
    );
}

#[test]
fn closed_room() {
    check("closed_room.vmf", &Level::room("Closed room", [2, 2, 1]));
}

#[test]
fn l_shaped_room_with_metal() {
    let mut level = Level::room("L-shaped room", [3, 2, 2]);
    level.open_cell(Cell::new(0, 2, 0));
    level.set_surface(
        Face {
            cell: Cell::new(2, 0, 0),
            side: Side::East,
        },
        Surface::NoPortal,
    );
    check("l_shaped_room.vmf", &level);
}

#[test]
fn chamber_with_every_element() {
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/elements.lti.json");
    let level = Level::load(&project).unwrap();
    for kind in ElementKind::ALL {
        // The entrance is already the start.
        let used = level.elements().any(|(_, element)| element.kind == kind);
        assert!(used || kind == ElementKind::Start, "{kind:?}");
    }
    assert_eq!(level.validate(), []);
    check("every_element.vmf", &level);
}

#[test]
fn chamber_with_connections() {
    // Several buttons for each door, and a line that climbs a step.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let level = Level::load(&folder.join("connections.lti.json")).unwrap();
    assert_eq!(level.validate(), []);
    check("connections.vmf", &level);
}

#[test]
fn goo_fills_its_pit() {
    let mut level = Level::room("Pool", [4, 2, 2]);
    // The last one has a deeper place in it.
    for (x, y, z) in [
        (1, 0, -1),
        (2, 0, -1),
        (1, 1, -1),
        (2, 1, -1),
        (3, 1, -1),
        (3, 1, -2),
    ] {
        level.open_cell(Cell::new(x, y, z));
    }
    let face = Face {
        cell: Cell::new(1, 0, -1),
        side: Side::Down,
    };
    assert!(level.place(face, level.suited(face, ElementKind::Goo)));
    let map = lti_vmf::export(&level).unwrap();
    let count = |text: &str| map.matches(text).count();
    // Two rows, and the deeper place.
    assert_eq!(count("NATURE/HAZARD_LIQUID"), 3);
    assert_eq!(count("trigger_hurt"), 1);
    assert_eq!(count("water_mist_256"), 1);
    // The surface is a little below the floor, and the deepest part goes to the bottom.
    assert!(map.contains(" -24)") && map.contains(" -256)"));
}
