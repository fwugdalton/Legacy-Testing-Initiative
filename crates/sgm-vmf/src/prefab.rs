//! Builds each element out of the pieces the original maps use.
//!
//! Portal has no single entity for a button or an elevator. The entities, sizes
//! and delays below were read from the original maps: `testchmb_a_02` for the
//! button, the door, the elevator and the dropper, `testchmb_a_08_advanced` for
//! the end of the level, `testchmb_a_07` for the pedestal, and `testchmb_a_10`
//! and `testchmb_a_13` for the pedestal button, and `testchmb_a_10` for the
//! emancipation grid.
//!
//! Positions are relative to the middle of the face, with X pointing where the
//! element looks. For elements on walls, X goes into the wall and zero is the
//! height of the floor.

use std::collections::BTreeMap;

use sgm_level::{
    BLOCK_SIZE, Cell, Element, ElementKind, Face, Facing, Level, MAX_BUTTONS, Side, StartingGun,
    Surface,
};

use crate::brush::Brush;
use crate::export::{Ids, entity, prism, solid};
use crate::keyvalues::Node;
use crate::material;

/// Start of the name of every cube, so that one filter recognizes them all.
const CUBE: &str = "box";

/// Name of the filter that only lets cubes through.
const CUBE_FILTER: &str = "filter_boxes";

/// End of the name of the lights that go from a button to what it opens.
pub const LIGHTS: &str = "lights";

/// The two halves of every door.
const LEAVES: [&str; 2] = ["left", "right"];

/// Where a door keeps the buttons it waits for. Their number is the largest one
/// that [`Level::toggle_connection`] accepts.
const BRANCHES: [&str; MAX_BUTTONS] = [
    "Branch01", "Branch02", "Branch03", "Branch04", "Branch05", "Branch06", "Branch07", "Branch08",
    "Branch09", "Branch10", "Branch11", "Branch12", "Branch13", "Branch14", "Branch15", "Branch16",
];

/// Color and brightness of the lamps in elevators, from the original maps.
const LAMP: [(&str, &str); 4] = [
    ("_light", "183 204 218 60"),
    ("_lightHDR", "183 204 218 40"),
    ("_lightscaleHDR", "1"),
    ("_quadratic_attn", "1"),
];

/// Distance the exit elevator goes up. The shaft ends right above it.
const RIDE: i32 = 184;

/// Half of the wall around a door, by the corners of its pieces: distance to the
/// middle and height. The round frame of the door covers the inner edge.
const ARCH: [&[[i32; 2]]; 3] = [
    &[[44, 0], [64, 0], [64, 44]],
    &[[64, 44], [64, 92], [42, 92]],
    &[[42, 92], [64, 92], [64, 128], [0, 128], [0, 108]],
];

/// A flat piece of wall that is part of an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    /// Corners in Source units. The outline is convex.
    pub corners: Vec<[i32; 3]>,
    /// Direction it faces.
    pub side: Side,
    /// What covers it.
    pub surface: Surface,
}

/// What an element looks like, for showing it outside the game.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Look {
    /// Models of the game.
    pub models: Vec<Model>,
    /// Pieces of wall.
    pub panels: Vec<Panel>,
}

/// A model that is part of an element, placed in the world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    /// Path inside the game.
    pub path: &'static str,
    /// Which set of textures to use.
    pub skin: usize,
    /// Position in Source units.
    pub origin: [i32; 3],
    /// Pitch, yaw and roll, in degrees.
    pub angles: [i32; 3],
}

/// Everything the elements of a level add to the map.
#[derive(Default)]
pub struct Parts {
    /// Boxes to dig out of the solid blocks, by their two corners.
    pub holes: Vec<[[i32; 3]; 2]>,
    /// Entities.
    pub entities: Vec<Node>,
    /// What can be seen of those entities.
    look: Look,
}

/// Start of the names of the entities of each element.
pub fn names(level: &Level) -> BTreeMap<Face, String> {
    let faces = level.elements().enumerate();
    faces
        .map(|(index, (face, _))| (face, format!("e{index}")))
        .collect()
}

/// Builds every element of a level.
pub fn build(level: &Level, ids: &mut Ids) -> Parts {
    let mut parts = Parts::default();
    let names = names(level);
    for (face, element) in level.elements() {
        let others = level.connected(face);
        let buttons: Vec<_> = others
            .map(|other| format!("{}_pressed", names[&other]))
            .collect();
        Builder {
            ids: &mut *ids,
            parts: &mut parts,
            origin: origin(face),
            yaw: yaw(level, face, element),
            wall: level.surface(face),
            tiles: tiles(level, face, element),
            prefix: names[&face].clone(),
        }
        .element(element, level.starting_gun, &buttons);
    }
    if level.elements().any(|(_, e)| needs_filter(e.kind)) {
        parts.entities.push(
            entity("filter_activator_name", [0; 3], ids)
                .with("targetname", CUBE_FILTER)
                .with("filtername", format_args!("{CUBE}*"))
                .with("Negated", "Allow entities that match criteria"),
        );
    }
    parts
}

/// Returns what one element looks like.
#[must_use]
pub fn look(level: &Level, face: Face, element: Element) -> Look {
    let mut parts = Parts::default();
    Builder {
        ids: &mut Ids::default(),
        parts: &mut parts,
        origin: origin(face),
        yaw: yaw(level, face, element),
        wall: level.surface(face),
        tiles: tiles(level, face, element),
        prefix: String::new(),
    }
    .element(element, StartingGun::None, &[]);
    parts.look
}

/// Blocks filled by an emancipation grid: how far each one is to the left and up,
/// in Source units.
fn tiles(level: &Level, face: Face, element: Element) -> Vec<[i32; 2]> {
    if element.kind != ElementKind::EmancipationGrid {
        return Vec::new();
    }
    let [dx, dy, _] = element.facing.turned_left().side().normal();
    let cells = level.grid(face, element.facing).unwrap_or_default();
    let distance = |Cell { x, y, z }: Cell| {
        let left = (x - face.cell.x) * dx + (y - face.cell.y) * dy;
        [left, z - face.cell.z].map(|blocks| blocks * BLOCK_SIZE)
    };
    cells.into_iter().map(distance).collect()
}

/// Tells whether the element reacts to cubes only.
const fn needs_filter(kind: ElementKind) -> bool {
    matches!(kind, ElementKind::FloorButton | ElementKind::CubeDropper)
}

/// Middle of a face in Source units. For walls, at the height of the floor.
fn origin(face: Face) -> [i32; 3] {
    let [dx, dy, dz] = face.side.normal();
    let Cell { x, y, z } = face.cell;
    let half = BLOCK_SIZE / 2;
    [
        x * BLOCK_SIZE + half + dx * half,
        y * BLOCK_SIZE + half + dy * half,
        z * BLOCK_SIZE + dz.max(0) * BLOCK_SIZE,
    ]
}

/// Direction of the X axis of an element, in degrees.
fn yaw(level: &Level, face: Face, element: Element) -> i32 {
    match (face.side, element.kind) {
        (Side::East, _) => 0,
        (Side::North, _) => 90,
        (Side::West, _) => 180,
        (Side::South, _) => 270,
        (_, ElementKind::Door) => level.door_facing(face.cell, element.facing).yaw(),
        // The other elements look the same from every side, except for these.
        (_, ElementKind::Start | ElementKind::Cube | ElementKind::CompanionCube)
        | (_, ElementKind::PedestalButton)
        | (_, ElementKind::BlueGunPedestal | ElementKind::FullGunPedestal)
        | (_, ElementKind::EmancipationGrid) => element.facing.yaw(),
        _ => Facing::East.yaw(),
    }
}

/// One line of the connections of an entity: when `event` happens, `target`
/// receives `input` after `delay` seconds.
///
/// `input` may include a parameter, separated by a comma.
fn output(event: &'static str, target: &str, input: &str, delay: i32) -> (&'static str, String) {
    let comma = if input.contains(',') { "" } else { "," };
    (event, format!("{target},{input}{comma},{delay},-1"))
}

/// Adds connections to an entity.
fn connect(node: Node, outputs: impl IntoIterator<Item = (&'static str, String)>) -> Node {
    let connections = outputs
        .into_iter()
        .fold(Node::new("connections"), |node, (event, action)| {
            node.with(event, action)
        });
    node.with_children([connections])
}

/// Creates the pieces of one element.
struct Builder<'a> {
    ids: &'a mut Ids,
    parts: &'a mut Parts,
    origin: [i32; 3],
    yaw: i32,
    /// Surface of the face the element is on.
    wall: Surface,
    /// Blocks it fills, from [`tiles`].
    tiles: Vec<[i32; 2]>,
    /// Start of the names of the entities, unique for each element.
    prefix: String,
}

impl Builder<'_> {
    /// Creates everything an element needs. `buttons` are the states of the
    /// buttons connected to it.
    fn element(&mut self, element: Element, gun: StartingGun, buttons: &[String]) {
        if element.kind.is_target() {
            self.obey(buttons);
        }
        match element.kind {
            ElementKind::Start => self.player([0, 0, 1], 0, gun),
            ElementKind::Entrance => self.entrance(gun),
            ElementKind::Exit => self.exit(),
            ElementKind::Door => {
                self.door(0, [Surface::Portal; 2]);
            }
            ElementKind::FloorButton => self.button(),
            ElementKind::PedestalButton => self.pedestal_button(element.seconds),
            ElementKind::Cube => self.cube([0, 0, 21], 0),
            ElementKind::CompanionCube => self.cube([0, 0, 21], 1),
            ElementKind::CubeDropper => self.dropper(),
            ElementKind::BlueGunPedestal => self.pedestal(false),
            ElementKind::FullGunPedestal => self.pedestal(true),
            ElementKind::EmancipationGrid => self.grid(),
        }
    }

    // ----- Pieces -----

    /// Name of an entity of this element.
    fn name(&self, name: &str) -> String {
        format!("{}_{name}", self.prefix)
    }

    /// Takes a position to the world.
    fn at(&self, [x, y, z]: [i32; 3]) -> [i32; 3] {
        let (x, y) = match self.yaw {
            90 => (-y, x),
            180 => (-x, -y),
            270 => (y, -x),
            _ => (x, y),
        };
        [self.origin[0] + x, self.origin[1] + y, self.origin[2] + z]
    }

    /// Takes a box to the world.
    fn area(&self, a: [i32; 3], b: [i32; 3]) -> [[i32; 3]; 2] {
        let (a, b) = (self.at(a), self.at(b));
        [
            [0, 1, 2].map(|axis| a[axis].min(b[axis])),
            [0, 1, 2].map(|axis| a[axis].max(b[axis])),
        ]
    }

    /// Digs a box out of the solid blocks.
    fn dig(&mut self, a: [i32; 3], b: [i32; 3]) {
        let hole = self.area(a, b);
        self.parts.holes.push(hole);
    }

    /// Text of a direction, relative to the element.
    fn angles(&self, [pitch, yaw, roll]: [i32; 3]) -> String {
        format!("{pitch} {} {roll}", (yaw + self.yaw) % 360)
    }

    /// Creates a point entity.
    fn point(&mut self, class: &'static str, at: [i32; 3]) -> Node {
        entity(class, self.at(at), self.ids)
    }

    /// Creates an entity made of one box.
    fn volume(
        &mut self,
        class: &'static str,
        material: &'static str,
        [a, b]: [[i32; 3]; 2],
    ) -> Node {
        let [min, max] = self.area(a, b);
        let middle = [0, 1, 2].map(|axis| i32::midpoint(min[axis], max[axis]));
        let node = entity(class, middle, self.ids);
        node.with_children([solid(&Brush::plain(min, max, material), self.ids)])
    }

    /// Creates an entity with a model.
    fn model(
        &mut self,
        class: &'static str,
        path: &'static str,
        skin: usize,
        at: [i32; 3],
        angles: [i32; 3],
    ) -> Node {
        self.parts.look.models.push(Model {
            path,
            skin,
            origin: self.at(at),
            angles: [angles[0], (angles[1] + self.yaw) % 360, angles[2]],
        });
        let angles = self.angles(angles);
        self.point(class, at)
            .with("angles", angles)
            .with("model", path)
            .with("skin", skin)
            // Collides with the exact shape of the model.
            .with("solid", 6)
    }

    /// Adds an entity to the map.
    fn add(&mut self, node: Node) {
        self.parts.entities.push(node);
    }

    /// Adds a model that never moves.
    fn scenery(&mut self, path: &'static str, at: [i32; 3], yaw: i32) {
        let node = self.model("prop_static", path, 0, at, [0, yaw, 0]);
        self.add(node);
    }

    /// Adds a sound that other entities can play.
    fn sound(&mut self, name: &str, message: &str, at: [i32; 3]) {
        let node = self
            .point("ambient_generic", at)
            .with("targetname", self.name(name))
            .with("message", message)
            .with("health", 10)
            .with("pitch", 100)
            .with("pitchstart", 100)
            .with("radius", 1250)
            // Starts silent and plays only once.
            .with("spawnflags", 48);
        self.add(node);
    }

    /// Adds a lamp.
    fn lamp(&mut self, at: [i32; 3]) {
        let node = self.point("light", at);
        self.add(
            LAMP.iter()
                .fold(node, |node, (key, value)| node.with(key, value)),
        );
    }

    /// Adds a volume that reacts to what enters it.
    fn trigger(
        &mut self,
        class: &'static str,
        area: [[i32; 3]; 2],
        flags: i32,
        settings: impl FnOnce(Node) -> Node,
        outputs: Vec<(&'static str, String)>,
    ) {
        let node = self
            .volume(class, material::TRIGGER, area)
            .with("spawnflags", flags);
        self.add(connect(settings(node), outputs));
    }

    // ----- Elements -----

    /// The place where the player appears, with the portal gun at hand.
    fn player(&mut self, at: [i32; 3], yaw: i32, gun: StartingGun) {
        let angles = self.angles([0, yaw, 0]);
        let node = self.point("info_player_start", at).with("angles", angles);
        self.add(node);
        if gun != StartingGun::None {
            // Falls on the player, who takes it at once.
            let node = self
                .point("weapon_portalgun", [at[0], at[1], at[2] + 56])
                .with("CanFirePortal1", 1)
                .with("CanFirePortal2", i32::from(gun == StartingGun::Full));
            self.add(node);
        }
    }

    /// Shaft with an elevator, whose opening is at `x`.
    fn elevator(&mut self, x: i32) {
        self.dig([x + 64, -128, 0], [x + 320, 128, 192]);
        let shaft = "models/props/elevatorshaft_wall/elevatorshaft_wall.mdl";
        self.scenery(shaft, [x, 0, 96], 180);
        let caps = "models/props/elevator_caps/elevator_caps.mdl";
        self.scenery(caps, [x + 43, 0, 96], 180);
        for (name, path) in [
            ("cabin", "models/props/round_elevator_body.mdl"),
            ("cabin_door", "models/props/round_elevator_doors.mdl"),
        ] {
            let name = self.name(name);
            let node = self
                .model("prop_dynamic", path, 0, [x + 192, 0, 17], [0, 45, 0])
                .with("targetname", name);
            self.add(node);
        }
        self.sound("chime", "Portal.elevator_chime", [x + 152, 0, 70]);
        self.lamp([x + 192, 0, 152]);
    }

    /// What opens the door of the elevator, `delay` seconds after `event`.
    fn open_cabin(&self, event: &'static str, delay: i32) -> Vec<(&'static str, String)> {
        let door = self.name("cabin_door");
        vec![
            output(event, &door, "SetAnimation,open", delay),
            output(event, &door, "SetDefaultAnimation,", delay),
            output(event, &door, "DisableCollision", delay),
            output(event, &self.name("chime"), "PlaySound", delay),
        ]
    }

    /// Elevator that brings the player.
    fn entrance(&mut self, gun: StartingGun) {
        self.dig([0, -64, 0], [64, 64, 128]);
        self.elevator(0);
        self.player([192, 0, 24], 180, gun);
        let node = self.point("logic_auto", [152, 0, 24]).with("spawnflags", 1);
        self.add(connect(node, self.open_cabin("OnMapSpawn", 2)));
    }

    /// Door, short corridor and elevator that ends the level.
    fn exit(&mut self) {
        self.dig([0, -64, 0], [192, 64, 128]);
        self.dig([224, -96, 192], [416, 96, 368]);
        self.door(16, [self.wall, Surface::NoPortal]);
        self.elevator(128);
        self.lamp([104, 0, 112]);

        let opening = self.open_cabin("OnStartTouch", 0);
        let corridor = [[48, -64, 0], [112, 64, 104]];
        self.trigger("trigger_once", corridor, 1, |node| node, opening);

        let train = self.name("train");
        let door = self.name("cabin_door");
        let leaving = vec![
            output("OnStartTouch", &door, "SetAnimation,close", 0),
            output("OnStartTouch", &door, "SetDefaultAnimation,idle_closed", 0),
            output("OnStartTouch", &door, "EnableCollision", 0),
            output("OnStartTouch", &self.name("barrier"), "Enable", 0),
            output("OnStartTouch", &train, "StartForward", 3),
            output("OnStartTouch", &self.name("departure"), "PlaySound", 3),
            output("OnStartTouch", &self.name("shake"), "StartShake", 3),
        ];
        let cabin = [[320, -64, 16], [376, 64, 101]];
        self.trigger("trigger_once", cabin, 1, |node| node, leaving);

        // Keeps the player inside while the door closes.
        let barrier = [[256, -48, 16], [272, 48, 144]];
        let node = self
            .volume("func_brush", material::INVISIBLE, barrier)
            .with("targetname", self.name("barrier"))
            .with("StartDisabled", 1)
            .with("spawnflags", 2);
        self.add(node);

        // The elevator hangs from an invisible train on a vertical track.
        let start = [320, 0, 88];
        let floor = [[224, -96, 12], [416, 96, 16]];
        let [x, y, z] = self.at(start);
        let node = self
            .volume("func_tracktrain", material::INVISIBLE, floor)
            .replace("origin", format_args!("{x} {y} {z}"))
            .with("targetname", self.name("train"))
            .with("target", self.name("track_1"))
            .with("startspeed", 65)
            .with("speed", 0)
            .with("wheels", 50)
            .with("height", 0)
            .with("bank", 0)
            .with("dmg", 1)
            .with("volume", "0.85")
            .with("StopSound", "eli_lab.elevator_stop")
            .with("orientationtype", 0)
            .with("velocitytype", 0)
            .with("spawnflags", 651);
        self.add(node);
        for name in ["cabin", "cabin_door"] {
            self.attach(name, "train");
        }
        let node = self
            .point("path_track", start)
            .with("targetname", self.name("track_1"))
            .with("target", self.name("track_2"))
            .with("orientationtype", 1)
            .with("angles", "-90 0 0");
        self.add(node);
        let arrived = [
            output("OnPass", &train, "Stop", 0),
            output("OnPass", &self.name("arrival"), "PlaySound", 0),
            output("OnPass", &self.name("fade"), "Fade", 0),
            output("OnPass", &self.name("console"), "Command,disconnect", 3),
        ];
        let node = self
            .point("path_track", [start[0], 0, start[2] + RIDE])
            .with("targetname", self.name("track_2"))
            .with("orientationtype", 1)
            .with("angles", "-90 0 0");
        self.add(connect(node, arrived));

        self.sound("departure", "Portal.elevator_start", [280, 0, 70]);
        self.sound("arrival", "Doors.FullClose11", [280, 0, 70]);
        let node = self
            .point("env_shake", [300, 0, 40])
            .with("targetname", self.name("shake"))
            .with("amplitude", 4)
            .with("duration", 2)
            .with("frequency", "2.5")
            .with("radius", 500);
        self.add(node);
        let node = self
            .point("env_fade", [300, 0, 60])
            .with("targetname", self.name("fade"))
            .with("duration", 2)
            .with("holdtime", 2)
            .with("rendercolor", "0 0 0")
            .with("renderamt", 255);
        self.add(node);
        let node = self
            .point("point_clientcommand", [300, 0, 80])
            .with("targetname", self.name("console"));
        self.add(node);
    }

    /// Makes an entity of this element move along with another one.
    fn attach(&mut self, name: &str, parent: &str) {
        let (name, parent) = (self.name(name), self.name(parent));
        for node in &mut self.parts.entities {
            if node.has("targetname", &name) {
                *node = node.clone().with("parentname", &parent);
            }
        }
    }

    /// Wall that fills the space between the frame of a door, at `x`, and the
    /// opening it is in. It has one surface for each side.
    fn arch(&mut self, x: i32, surfaces: [Surface; 2]) {
        let forward = match self.yaw {
            90 => Side::North,
            180 => Side::West,
            270 => Side::South,
            _ => Side::East,
        };
        let materials = surfaces.map(|surface| material::for_surface(surface, forward));
        let mut solids = Vec::new();
        for (outline, mirror) in ARCH.iter().flat_map(|piece| [(piece, 1), (piece, -1)]) {
            let ends = [x - 16, x + 16].map(|x| -> Vec<[i32; 3]> {
                let corners = outline.iter();
                corners.map(|[y, z]| self.at([x, y * mirror, *z])).collect()
            });
            solids.push(prism([&ends[0], &ends[1]], materials, self.ids));
            let sides = [forward.opposite(), forward];
            for ((corners, side), surface) in ends.into_iter().zip(sides).zip(surfaces) {
                self.parts.look.panels.push(Panel {
                    corners,
                    side,
                    surface,
                });
            }
        }
        // Without an origin, because it becomes part of the world.
        let node = Node::new("entity")
            .with("id", self.ids.next())
            .with("classname", "func_detail")
            .with_children(solids);
        self.add(node);
    }

    /// Sliding door in its frame, at `x`, with a surface for each side of the
    /// wall around it.
    fn door(&mut self, x: i32, surfaces: [Surface; 2]) {
        self.arch(x, surfaces);
        self.scenery(
            "models/props/door_01_frame_wide_reference.mdl",
            [x, 0, 0],
            0,
        );
        // Invisible doors do the movement and carry the visible leaves.
        for (name, path, side, direction) in [
            (
                LEAVES[0],
                "models/props/door_01_lftdoor_reference.mdl",
                1,
                90,
            ),
            (
                LEAVES[1],
                "models/props/door_01_rtdoor_reference.mdl",
                -1,
                270,
            ),
        ] {
            let area = [[x - 4, 0, 1], [x + 4, side * 56, 104]];
            let movement = self.angles([0, direction, 0]);
            let node = self
                .volume("func_door", material::NODRAW, area)
                .with("targetname", self.name(name))
                .with("movedir", movement)
                .with("speed", 250)
                .with("lip", 12)
                .with("wait", -1)
                .with("dmg", 0)
                .with("noise2", "Doors.FullClose8")
                .with("spawnflags", 0);
            self.add(node);
            let parent = self.name(name);
            let node = self
                .model("prop_dynamic", path, 0, [x, 0, 0], [0; 3])
                .with("parentname", parent);
            self.add(node);
        }
    }

    /// Opens a door while all of its buttons are down.
    fn obey(&mut self, buttons: &[String]) {
        let doors = LEAVES.map(|leaf| self.name(leaf));
        let send = |event, input| doors.each_ref().map(|door| output(event, door, input, 0));
        let node = if buttons.is_empty() {
            // Nothing else would ever open it.
            let node = self.point("logic_auto", [0, 0, 8]).with("spawnflags", 1);
            connect(node, send("OnMapSpawn", "Open"))
        } else {
            let outputs = [
                send("OnAllTrue", "Open"),
                send("OnMixed", "Close"),
                send("OnAllFalse", "Close"),
            ];
            let node = self.point("logic_branch_listener", [0, 0, 8]);
            let node = node.with("targetname", self.name("listener"));
            let node = (BRANCHES.iter().zip(buttons))
                .fold(node, |node, (key, button)| node.with(key, button));
            connect(node, outputs.into_iter().flatten())
        };
        self.add(node);
    }

    /// What every button has: it remembers its own state for the doors, turns its
    /// lights on and off, and makes sounds. Returns what its moving part has to
    /// do.
    fn state(&mut self) -> Vec<(&'static str, String)> {
        self.sound("down", "Portal.button_down", [0, 0, 8]);
        self.sound("up", "Portal.button_up", [0, 0, 8]);
        let (pressed, toggle) = (self.name("pressed"), self.name("toggle"));
        let node = self
            .point("logic_branch", [0, 0, 24])
            .with("targetname", &pressed)
            .with("InitialValue", 0);
        self.add(node);
        let lights = self.name(LIGHTS);
        let node = self
            .point("env_texturetoggle", [0, 0, 32])
            .with("targetname", &toggle)
            .with("target", lights);
        self.add(node);
        vec![
            output("OnOpen", &self.name("down"), "PlaySound", 0),
            output("OnClose", &self.name("up"), "PlaySound", 0),
            output("OnOpen", &pressed, "SetValue,1", 0),
            output("OnClose", &pressed, "SetValue,0", 0),
            output("OnOpen", &toggle, "SetTextureIndex,1", 0),
            output("OnClose", &toggle, "SetTextureIndex,0", 0),
        ]
    }

    /// Large button that something has to hold down.
    fn button(&mut self) {
        self.scenery("models/props/button_base_reference.mdl", [0; 3], 90);
        let plate = self.name("plate");
        let outputs = self.state();
        let node = self
            .volume("func_door", material::NODRAW, [[-30, -29, 1], [30, 29, 10]])
            .with("targetname", &plate)
            .with("movedir", "90 0 0")
            .with("speed", 25)
            .with("lip", 0)
            .with("wait", -1)
            .with("dmg", 0)
            .with("spawnflags", 0);
        self.add(connect(node, outputs));
        let top = "models/props/button_top_reference.mdl";
        let node = self
            .model("prop_dynamic", top, 0, [0, 0, 2], [0; 3])
            .with("parentname", &plate);
        self.add(node);

        // One volume for cubes and one for people. While one is busy the other
        // is off, so the button does not go up when only one of them leaves.
        let cubes = [[-4, -4, 15], [4, 4, 17]];
        let people = [[-24, -24, 14], [24, 24, 16]];
        for (name, other, area, flags) in [
            ("cubes", "people", cubes, 76),
            ("people", "cubes", people, 1),
        ] {
            let (name, other) = (self.name(name), self.name(other));
            let outputs = vec![
                output("OnStartTouch", &other, "Disable", 0),
                output("OnStartTouch", &plate, "Open", 0),
                output("OnEndTouchAll", &other, "Enable", 0),
                output("OnEndTouchAll", &plate, "Close", 0),
            ];
            let settings = |node: Node| {
                let node = node.with("targetname", name).with("wait", 1);
                if flags == 1 {
                    node
                } else {
                    node.with("filtername", CUBE_FILTER)
                }
            };
            self.trigger("trigger_multiple", area, flags, settings, outputs);
        }
    }

    /// Button that somebody presses by hand. It stays down for some seconds, or
    /// forever if they are zero.
    fn pedestal_button(&mut self, seconds: u8) {
        let switch = self.name("switch");
        let node = self
            .model(
                "prop_dynamic",
                "models/props/switch001.mdl",
                0,
                [0; 3],
                [0; 3],
            )
            .with("targetname", &switch);
        self.add(node);
        let mut outputs = self.state();
        outputs.extend([
            output("OnOpen", &switch, "SetAnimation,down", 0),
            output("OnClose", &switch, "SetAnimation,up", 0),
        ]);
        if seconds > 0 {
            let (timer, tick) = (self.name("timer"), self.name("tick"));
            self.sound("tick", "Portal.room1_TickTock", [0, 0, 40]);
            let node = self
                .point("logic_timer", [0, 0, 56])
                .with("targetname", &timer)
                .with("StartDisabled", 1)
                .with("UseRandomTime", 0)
                .with("RefireTime", 1);
            self.add(connect(node, [output("OnTimer", &tick, "PlaySound", 0)]));
            outputs.extend([
                output("OnOpen", &timer, "Enable", 0),
                output("OnClose", &timer, "Disable", 0),
            ]);
        }
        // An invisible door that does not move is what reacts to the use key and
        // counts the time.
        let wait = if seconds > 0 { i32::from(seconds) } else { -1 };
        let node = self
            .volume(
                "func_door_rotating",
                material::NODRAW,
                [[-12, -16, 32], [12, 16, 64]],
            )
            .with("targetname", self.name("button"))
            .with("angles", "0 0 0")
            .with("distance", 0)
            .with("speed", 500)
            .with("wait", wait)
            .with("lip", 0)
            .with("dmg", 0)
            // Silent, only moves with the use key.
            .with("spawnflags", 4432);
        self.add(connect(node, outputs));
    }

    /// Name of the cube of this element.
    fn cube_name(&self) -> String {
        format!("{CUBE}_{}", self.prefix)
    }

    /// A cube that can be carried. Skin 1 is the companion cube.
    fn cube(&mut self, at: [i32; 3], skin: usize) {
        let path = "models/props/metal_box.mdl";
        let name = self.cube_name();
        let node = self
            .model("prop_physics", path, skin, at, [0; 3])
            .with("targetname", name)
            .with("spawnflags", 256)
            .with("physdamagescale", "0.1")
            .with("inertiaScale", "1.0");
        self.add(node);
    }

    /// Tube that drops a cube when the level starts, and prepares the next one.
    fn dropper(&mut self) {
        self.dig([-56, -56, 0], [56, 56, 248]);
        let (cover, plug) = (self.name("cover"), self.name("plug"));
        let (exit, maker) = (self.name("mouth"), self.name("maker"));
        let relay = self.name("drop");
        for (name, path) in [
            ("tube", "models/props/box_dropper.mdl"),
            ("cover", "models/props/box_dropper_cover.mdl"),
        ] {
            let name = self.name(name);
            let node = self
                .model("prop_dynamic", path, 0, [0, 0, -92], [0; 3])
                .with("targetname", name);
            self.add(node);
        }
        // Holds the next cube while the cover closes.
        let node = self
            .volume(
                "func_brush",
                material::NODRAW,
                [[-48, -48, -100], [48, 48, -96]],
            )
            .with("targetname", &plug)
            .with("StartDisabled", 1);
        self.add(node);

        let node = self
            .point("logic_relay", [0, 0, -80])
            .with("targetname", &relay);
        let outputs = [
            output("OnTrigger", &cover, "SetAnimation,open", 0),
            output("OnTrigger", &exit, "Enable", 0),
            output("OnTrigger", &plug, "Disable", 0),
        ];
        self.add(connect(node, outputs));
        let outputs = vec![
            output("OnEndTouch", &maker, "ForceSpawn", 0),
            output("OnEndTouch", &cover, "SetAnimation,close", 0),
            output("OnEndTouch", &plug, "Enable", 0),
            output("OnEndTouch", &plug, "Disable", 2),
            output("OnEndTouch", "!self", "Disable", 0),
            output("OnTrigger", "!activator", "Wake", 0),
        ];
        let area = [[-56, -56, -104], [56, 56, 32]];
        let settings = |node: Node| {
            node.with("targetname", &exit)
                .with("filtername", CUBE_FILTER)
                .with("StartDisabled", 1)
                .with("wait", 1)
        };
        self.trigger("trigger_multiple", area, 8, settings, outputs);

        let template = self.name("template");
        self.cube([0, 0, 200], 0);
        // Hidden above the ceiling, so the editor has nothing to show.
        self.parts.look.models.pop();
        let node = self
            .point("point_template", [0, 0, 200])
            .with("targetname", &template)
            .with("Template01", self.cube_name())
            // Keeps the name of the copies, which the filters look for.
            .with("spawnflags", 2);
        self.add(node);
        let node = self
            .point("env_entity_maker", [0, 0, 200])
            .with("targetname", &maker)
            .with("EntityTemplate", &template)
            .with("angles", "0 0 0")
            .with("spawnflags", 0);
        self.add(node);
        let node = self.point("logic_auto", [0, 0, -72]).with("spawnflags", 1);
        let outputs = [
            output("OnMapSpawn", &maker, "ForceSpawn", 0),
            output("OnMapSpawn", &relay, "Trigger", 3),
        ];
        self.add(connect(node, outputs));
    }

    /// Pedestal that offers a portal gun.
    fn pedestal(&mut self, full: bool) {
        let lamp = self.name("light");
        let stand = self.name("stand");
        for (name, path, solid) in [
            ("base", "models/props/pedestal_base_reference.mdl", true),
            ("stand", "models/props/pedestal_center_reference.mdl", false),
        ] {
            let name = self.name(name);
            let node = self
                .model("prop_dynamic", path, 0, [0, 0, -4], [0; 3])
                .replace("solid", if solid { 6 } else { 0 })
                .with("targetname", name)
                // The origin is under the floor, where there is no light.
                .with("lightingorigin", &lamp);
            self.add(node);
        }
        let node = self
            .point("info_lighting_relative", [24, 0, 24])
            .with("targetname", &lamp);
        self.add(node);
        let node = self
            .model(
                "weapon_portalgun",
                "models/weapons/w_portalgun.mdl",
                0,
                [-14, 0, 43],
                [0, 180, -90],
            )
            .with("CanFirePortal1", 1)
            .with("CanFirePortal2", i32::from(full))
            // Stays in the air until somebody takes it.
            .with("spawnflags", 1);
        self.add(node);
        self.sound("opening", "Buttons.snd22", [0, 0, 8]);
        let outputs = vec![
            output("OnStartTouch", &stand, "SetAnimation,open", 0),
            output("OnStartTouch", &self.name("opening"), "PlaySound", 0),
        ];
        let area = [[-96, -96, 0], [96, 96, 52]];
        self.trigger("trigger_once", area, 1, |node| node, outputs);
    }
    /// Field that destroys cubes and portals, with a post at each end.
    fn grid(&mut self) {
        let tiles = std::mem::take(&mut self.tiles);
        let mut solids = Vec::new();
        for [y, z] in &tiles {
            let [min, max] = self.area([-1, y - 64, *z], [1, y + 64, z + 128]);
            solids.push(solid(&Brush::plain(min, max, material::TRIGGER), self.ids));
            let node = self
                .point("info_particle_system", [0, *y, z + 64])
                .with("angles", self.angles([0, 270, 0]))
                .with("effect_name", "portal_cleanser")
                .with("start_active", 1);
            self.add(node);
            for (side, yaw) in [(-1, 0), (1, 180)] {
                if !tiles.contains(&[y + side * BLOCK_SIZE, *z]) {
                    let post = "models/props/portal_cleanser_1.mdl";
                    self.scenery(post, [0, y + side * 54, z + 64], yaw);
                }
            }
        }
        let node = self
            .point("trigger_portal_cleanser", [0, 0, 64])
            // Players and everything else, except debris.
            .with("spawnflags", 65)
            .with("StartDisabled", 0)
            .with_children(solids);
        self.add(node);
    }
}
