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
fn pools_side_by_side_are_one() {
    // The player appears at the first row.
    let mut level = Level::room("Pool", [4, 2, 2]);
    for (x, y) in [(1, 0), (2, 0), (1, 1), (2, 1), (3, 1)] {
        let face = Face {
            cell: Cell::new(x, y, 0),
            side: Side::Down,
        };
        assert!(level.can_place(face, ElementKind::Goo, None));
        level.place(face, level.suited(face, ElementKind::Goo));
    }
    let map = lti_vmf::export(&level).unwrap();
    let count = |text: &str| map.matches(text).count();
    assert_eq!(count("NATURE/HAZARD_LIQUID"), 5);
    assert_eq!(count("trigger_hurt"), 1);
    assert_eq!(count("water_mist_256"), 1);
    // The thin walls are only around the whole pool.
    assert!(map.contains("(130 ") && map.contains("(256 "));
    assert!(!map.contains("(254 ") && !map.contains("(258 "));
}
