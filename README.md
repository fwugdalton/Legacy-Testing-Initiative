# Legacy Testing Initiative

A simple and intuitive level maker for Portal 1 that resembles the Perpetual
Testing Initiative editor from the second game.

> Legacy Testing Initiative is a fan project. It is not affiliated with, endorsed by or
> sponsored by Valve. Portal and Source are trademarks of Valve Corporation.
> This repository contains no Valve files: the program reads everything it needs
> from your own copy of the game.

![The editor, with a chamber that has buttons, cubes, ramps, toxic goo and an exit](docs/images/editor.png)

## Test elements

Every picture was taken inside Portal, in levels compiled by this program. A level can also begin
without an elevator: the element "Start" is only the place where the player appears.

### Start and end

<table>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/entrance-elevator.jpg" alt="Entrance elevator in the game"><br><b>Entrance elevator</b><br>Brings the player in, through a corridor with the sign of the chamber.</td>
<td width="33%" valign="top"><img src="docs/images/elements/exit.jpg" alt="Exit in the game"><br><b>Exit</b><br>A door and the elevator that ends the level. It can wait for buttons.</td>
<td width="33%" valign="top"><img src="docs/images/elements/door.jpg" alt="Door in the game"><br><b>Door</b><br>Closes a corridor. It opens while all of its buttons are active.</td>
</tr>
</table>

### Portals

<table>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/blue-portal-pedestal.jpg" alt="Pedestal: blue portal in the game"><br><b>Pedestal: blue portal</b><br>Gives a portal gun that only fires blue portals.</td>
<td width="33%" valign="top"><img src="docs/images/elements/dual-portal-pedestal.jpg" alt="Pedestal: both portals in the game"><br><b>Pedestal: both portals</b><br>Gives a portal gun that fires both portals.</td>
<td width="33%" valign="top"><img src="docs/images/elements/fixed-portal-blue.jpg" alt="Fixed portal: blue in the game"><br><b>Fixed portal: blue</b><br>A portal that is already there, or that buttons open.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/fixed-portal-orange.jpg" alt="Fixed portal: orange in the game"><br><b>Fixed portal: orange</b><br>The other end. Both can stand or lie on a wall.</td>
<td width="33%"></td>
<td width="33%"></td>
</tr>
</table>

### Buttons, cubes and pellets

<table>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/floor-button.jpg" alt="Floor button in the game"><br><b>Floor button</b><br>Stays down while a cube or the player is on it.</td>
<td width="33%" valign="top"><img src="docs/images/elements/pedestal-button.jpg" alt="Pedestal button in the game"><br><b>Pedestal button</b><br>Pressed by hand. It stays down for the time you choose, or forever.</td>
<td width="33%" valign="top"><img src="docs/images/elements/cube-dropper.jpg" alt="Cube dropper in the game"><br><b>Cube dropper</b><br>Drops a cube of any type, and can replace it when it is destroyed.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/storage-cube.jpg" alt="Weighted storage cube in the game"><br><b>Weighted storage cube</b><br>Holds down buttons. It can also start on the floor, without a dropper.</td>
<td width="33%" valign="top"><img src="docs/images/elements/companion-cube.jpg" alt="Weighted companion cube in the game"><br><b>Weighted companion cube</b><br>The same, with a heart.</td>
<td width="33%" valign="top"><img src="docs/images/elements/sphere.jpg" alt="Sphere in the game"><br><b>Sphere</b><br>The same, but it rolls.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/pellet-launcher.jpg" alt="High energy pellet launcher in the game"><br><b>High energy pellet launcher</b><br>Fires pellets that bounce off the walls.</td>
<td width="33%" valign="top"><img src="docs/images/elements/pellet-catcher.jpg" alt="High energy pellet catcher in the game"><br><b>High energy pellet catcher</b><br>Takes a pellet, and activates what it is connected to.</td>
<td width="33%" valign="top"><img src="docs/images/elements/countdown.jpg" alt="Countdown in the game"><br><b>Countdown</b><br>A clock that activates what it is connected to when it gets to zero.</td>
</tr>
</table>

### Moving parts

<table>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/moving-platform.jpg" alt="Moving platform in the game"><br><b>Moving platform</b><br>Goes back and forth between two walls.</td>
<td width="33%" valign="top"><img src="docs/images/elements/lift.jpg" alt="Lift in the game"><br><b>Lift</b><br>A glass platform that takes the player to a higher floor.</td>
<td width="33%" valign="top"><img src="docs/images/elements/pillar.jpg" alt="Moving pillar in the game"><br><b>Moving pillar</b><br>A solid block that comes out of a floor, a wall or a ceiling.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/panel.jpg" alt="Moving panel in the game"><br><b>Moving panel</b><br>A piece of any surface, pushed out by a piston.</td>
<td width="33%" valign="top"><img src="docs/images/elements/flip-panel.jpg" alt="Flip panel in the game"><br><b>Flip panel</b><br>Turns around to show a surface that accepts portals, or one that rejects them.</td>
<td width="33%" valign="top"><img src="docs/images/elements/angled-panel.jpg" alt="Angled panel in the game"><br><b>Angled panel</b><br>Rises around one of its edges, with the slope you choose.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/rising-stairs.jpg" alt="Rising stairs in the game"><br><b>Rising stairs</b><br>Steps that come out of the floor.</td>
<td width="33%"></td>
<td width="33%"></td>
</tr>
</table>

### Fields

<table>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/emancipation-grid.jpg" alt="Emancipation grid in the game"><br><b>Emancipation grid</b><br>Destroys cubes and closes portals, but lets the player through.</td>
<td width="33%" valign="top"><img src="docs/images/elements/laser-field.jpg" alt="Laser field in the game"><br><b>Laser field</b><br>Kills the player, but lets cubes and portal shots through.</td>
<td width="33%" valign="top"><img src="docs/images/elements/force-field.jpg" alt="Force field in the game"><br><b>Force field</b><br>Stops the player and objects, but not portal shots.</td>
</tr>
</table>

### Hazards

<table>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/toxic-goo.jpg" alt="Toxic goo in the game"><br><b>Toxic goo</b><br>Fills everything around it, at its height and below.</td>
<td width="33%" valign="top"><img src="docs/images/elements/incinerator.jpg" alt="Incinerator in the game"><br><b>Incinerator</b><br>Burns what falls in. The first cube activates what it is connected to.</td>
<td width="33%" valign="top"><img src="docs/images/elements/turret.jpg" alt="Turret in the game"><br><b>Turret</b><br>Shoots at whoever it sees in front of it.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/rocket-turret.jpg" alt="Rocket turret in the game"><br><b>Rocket turret</b><br>Follows the player with a laser and fires rockets, which also break glass.</td>
<td width="33%" valign="top"><img src="docs/images/elements/security-camera.jpg" alt="Security camera in the game"><br><b>Security camera</b><br>Follows the player, and falls when a portal opens behind it.</td>
<td width="33%"></td>
</tr>
</table>

### Structure

<table>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/glass.jpg" alt="Glass in the game"><br><b>Glass</b><br>Stops everything, until a rocket breaks it.</td>
<td width="33%" valign="top"><img src="docs/images/elements/grate.jpg" alt="Grate in the game"><br><b>Grate</b><br>Stops the player, but not portal shots.</td>
<td width="33%" valign="top"><img src="docs/images/elements/ramp.jpg" alt="Ramp in the game"><br><b>Ramp</b><br>A solid slope, on a floor or a wall.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/wall-with-hole.jpg" alt="Wall with a hole in the game"><br><b>Wall with a hole</b><br>A thin wall with an opening to fire portals through, of metal or concrete.</td>
<td width="33%" valign="top"><img src="docs/images/elements/diagonal-wall.jpg" alt="Diagonal wall in the game"><br><b>Diagonal wall</b><br>Cuts a block from corner to corner. It is of metal or concrete.</td>
<td width="33%"></td>
</tr>
</table>

### Light and signs

<table>
<tr>
<td width="33%" valign="top"><img src="docs/images/elements/observation-room.jpg" alt="Observation room in the game"><br><b>Observation room</b><br>The main light of a chamber, with three sizes of window.</td>
<td width="33%" valign="top"><img src="docs/images/elements/light-hole.jpg" alt="Light hole in the game"><br><b>Light hole</b><br>A lamp inside a wall or a ceiling, white or orange.</td>
<td width="33%" valign="top"><img src="docs/images/elements/signage.jpg" alt="Lines and signs in the game"><br><b>Lines and signs</b><br>Made for you: they show what each button is connected to.</td>
</tr>
</table>

## Status

You can shape a room, choose which
faces accept portals, add the puzzle elements of Portal 1, choose which button
opens which door, and play the result in Portal. A line of lights goes from each
button to a sign beside the door it opens. While the button is down, the line
changes color and the sign changes from a cross to a check mark. At anything
else, the line ends at a plate with one to four dots. The other mouse button can
also leave out the line, so that only plates with as many dots at both ends tell
what belongs together.

A finished level can have a song of the soundtrack, and goes to the bonus maps of the game,
yours and of whoever you send it to.

## Requirements

- Portal (2007), installed through Steam. The compile tools come with the
  Windows version of the game.
- On Linux, Portal must be set to run with Proton, because the native version
  does not seem to include the compile tools. The tools run with the Wine that
  comes inside that Proton, or with the Wine of the system.
- A graphics card with Vulkan, DirectX 12 or OpenGL support.

## Installation

On Windows, run `legacy-testing-initiative-<version>-setup.exe`. It needs no administrator.
The file has no digital signature, so Windows may warn about an unknown publisher.

On Linux, the AppImage needs nothing installed. Allow it to run, and open it:

```sh
chmod +x legacy-testing-initiative-*.AppImage
./legacy-testing-initiative-*.AppImage
```

The `.tar.gz` has the same program for who prefers no AppImage: unpack it anywhere and open
`legacy-testing-initiative` in its folder.

Both need glibc 2.35 or newer, as in Ubuntu 22.04. To build from source instead, with Rust 1.95
or newer:

```sh
cargo run --release -p lti-app
```

The program finds Portal through Steam. If it cannot, choose the folder of the game under
Settings. Levels stay where you save them. Its own files are in
`~/.local/share/legacy-testing-initiative` on Linux and in
`%LOCALAPPDATA%\legacy-testing-initiative` on Windows, and stay there if it is removed.

## The first chamber

1. The window opens with an empty room. Drag from one wall to another to select a volume, and
   press `+` or `-` to add or remove blocks.
2. Drag an entrance elevator to a wall, and an exit to another one.
3. Drag a floor button and a cube dropper to the floor. Select the button, press `K` and click
   the exit.
4. Add an observation room or a light hole, because a chamber needs light.
5. The panel on the right lists what is still missing. When nothing is, press `F9` to play.
6. When it is good, choose "Finish and export…" in the File menu.

## The editor

| Mouse or key | Effect |
| --- | --- |
| Click or drag | Select faces |
| Ctrl + click | Add or remove a face |
| Double click | Select the whole wall |
| Drag from one wall to another | Select a volume. Drag its round corners to adjust it |
| Drag the border of the selection, Space + drag | Push or pull |
| `+`, `-` | Add or remove blocks |
| `P`, `O` | Switch between accepting and rejecting portals, together or each face on its own |
| Drag from the list of elements | Add an element where it is dropped |
| Click in the list of elements | Add an element to the selected face |
| Drag an element | Move it. Ctrl duplicates it, Alt puts it on the hidden walls |
| Click an element, then drag its wheel | Choose where it looks. Turrets have a slider ahead of them instead, in steps of 10°, or 45° with Shift |
| Ctrl + `R`, `Delete` | Turn or remove the selected elements |
| `K`, then click | Connect or disconnect the selected button and a door, in any order |
| Ctrl + C, Ctrl + V | Copy surfaces and elements, paste them on the selected face |
| Drag the ends of the selected element | Change how far a lift or a pillar goes, how large glass, a grate, a wall with a hole or a diagonal wall is, or the height of an emancipation grid. The ball is where a lift or a pillar starts |
| Drag the gray diamond of the selected element | Choose its place in the block |
| Right click | Options of the element and its surface: how it starts, angle, time, style, type of cube or of field, visibility of its connections |
| Drag the background, right button, `Q` `E` `R` `F` | Turn the camera |
| Middle button, Shift + right button, `W` `A` `S` `D` | Move the camera |
| Wheel, `Home` | Zoom, reset the camera |
| Ctrl + Z, Ctrl + Y | Undo, redo (unlimited) |
| `F9` | Compile and play |

Walls between the camera and the room are hidden. Elements with a problem are red. The interface is available in
Portuguese (Portugal), English, Russian and Spanish, under Settings, which also has a
light mode. Unsaved work
is copied every 20 seconds and offered again after a crash.

A door with several buttons opens only while all of them are down. A door without
buttons is open from the start. Select a pedestal button to choose how long it
stays down.

Doors, lifts, panels, emancipation grids and others can start active, and then their
buttons turn them off. An emancipation grid goes from wall to wall, and each of its rows
has its own walls. Its menu can turn it into a laser field, which only kills the player,
or into a force field, which stops the player and objects but not the shots of the portal
gun.

A cube comes from a dropper, which can drop the first one on its own, replace a cube that
is destroyed, and drop another one when its buttons are pressed. Without the dropper, only
the cube is there. A pillar or a panel comes out of any surface, and no portal opens on it
while it moves. A flip panel starts with the surface of its face and turns around to show the
other one while its buttons are pressed. A diagonal wall cuts its blocks from corner to
corner, and is of concrete or of metal.

A chamber gets its light from observation rooms and light holes, so it needs at least
one of them. The rooms light more. The other mouse button chooses between three sizes
of window, and between white and orange light.

A song of the soundtrack of the game can play from the moment the player goes through the
entrance door. It is chosen below the palette, after the portal gun of the start.

At the end of a compilation, Portal opens for some seconds in a small window. It takes the
pictures that metal and glass reflect, and closes on its own.

"Finish and export…", in the File menu, compiles with full quality, puts the map under "Bonus
maps" in your Portal and writes a `.bmz` file wherever you choose. Other people only need
that file: in Portal, they choose "Bonus maps", then "Import Bonus Maps...", and open it. It
is a zip, so who prefers can also unpack it into a folder of its own in `portal/maps`. The
picture of the chamber in the list is taken from the side that the editor shows.

`examples/elements.lti.json` is a chamber with one of each element,
`examples/element-menu.lti.json` tries out the options of the right click,
`examples/pillars-and-droppers.lti.json` has pillars, panels and droppers,
`examples/glass-and-lying-portals.lti.json` has large panes and portals that lie on a wall,
`examples/flip-panels.lti.json` has flip panels and diagonal walls,
`examples/signage.lti.json` has connections with lines and with plates only, and
`examples/connections.lti.json` has a door that needs four buttons and an exit
that needs two. The other files there try out one element each, such as
`pedestal-button.lti.json`.

Installed maps always start with `lti_`, so original maps are never replaced.

## The command line

```sh
cargo run -p lti-cli -- new-room my-room.lti.json --size 4x4x2 --metal east
cargo run -p lti-cli -- build my-room.lti.json
cargo run -p lti-cli -- play lti_my_room
```

`build` accepts `--final` for full quality lighting, `--portal <folder>` when the
game is not found, `--system-wine` to skip Proton and `--output <file>` to leave
the game folder untouched. With an output that ends in `.bmz`, it writes the file for the
bonus maps.

## Workspace

| Crate | Purpose |
| --- | --- |
| `lti-level` | Block grid, surfaces, elements, sculpting, undo, validation and project file |
| `lti-vmf` | Converts a level into a VMF, with the entities of each element |
| `lti-assets` | Reads textures and models from the game: VPK, VMT, VTF and MDL |
| `lti-compile` | Finds and runs `vbsp`, `vvis` and `vrad`, reads their logs, lets the game make the cubemaps, opens it |
| `lti-render` | Camera, picking, meshes and WGSL shaders |
| `lti-app` | The desktop editor. Texts are in `crates/lti-app/locales` |
| `lti-cli` | The `lti` command |
| `lti-package` | Builds the installer for Windows, the AppImage and the `.tar.gz` |

## Development

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# Needs Portal installed and a graphics card. Reads the game folder without
# changing it, and saves pictures of the editor in target/pictures.
cargo test --workspace -- --ignored
# After an intended change in the generated VMF. Review the diff.
UPDATE_GOLDEN=1 cargo test -p lti-vmf
# Builds the package for this system in target/package. Needs Inno Setup 6 on Windows and
# appimagetool on Linux.
cargo run -p lti-package
```

The "Package" workflow does the same on GitHub for both systems. A tag such as `v1.0.0` also
puts the files in a draft of a release, which somebody has to publish.

An AppImage starts with the [runtime of the AppImage project](https://github.com/AppImage/type2-runtime),
a small program in C that opens the rest. Everything else of this project is Rust.

## License

[MIT](LICENSE). The license covers this program only, not Portal or any of its
files.
