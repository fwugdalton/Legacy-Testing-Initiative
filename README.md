# Super GLaDOS Maker

A simple and intuitive level maker for Portal 1 that resembles the Perpetual
Testing Initiative editor from the second game.

> Super GLaDOS Maker is a fan project. It is not affiliated with, endorsed by or
> sponsored by Valve. Portal and Source are trademarks of Valve Corporation.
> This repository contains no Valve files: the program reads everything it needs
> from your own copy of the game.

## Status

Stage 3 of 7: geometry editor. You can shape a room, choose which faces accept
portals, place the start and play the result in Portal. Doors, buttons, cubes
and the other elements come in the next stages.

## Requirements

- Portal (2007), installed through Steam. The compile tools come with the
  Windows version of the game.
- On Linux, Portal must be set to run with Proton, because the native version
  does not seem to include the compile tools. The tools run with the Wine that
  comes inside that Proton, or with the Wine of the system.
- A graphics card with Vulkan, DirectX 12 or OpenGL support.
- Rust 1.95 or newer, to build from source.

## The editor

```sh
cargo run --release -p sgm-app
```

| Mouse or key | Effect |
| --- | --- |
| Click or drag | Select faces |
| Ctrl + click | Add or remove a face |
| Double click | Select the whole wall |
| Drag the selection or its arrow, `+`, `-` | Push or pull |
| `P` | Switch between accepting and rejecting portals |
| `I`, `R` | Place the start on the selected floor, turn it |
| Right button | Turn the camera |
| Middle button, Shift + right button | Move the camera |
| Wheel, `F` | Zoom, show the whole level |
| Ctrl + Z, Ctrl + Y | Undo, redo (unlimited) |
| `F9` | Compile and play |

Walls between the camera and the room are hidden. The interface is available in
Portuguese (Portugal), English, Russian and Spanish, under Settings. Unsaved work
is copied every 20 seconds and offered again after a crash.

Installed maps always start with `sgm_`, so original maps are never replaced.

## The command line

```sh
cargo run -p sgm-cli -- new-room my-room.sgm.json --size 4x4x2 --metal east
cargo run -p sgm-cli -- build my-room.sgm.json
cargo run -p sgm-cli -- play sgm_my_room
```

`build` accepts `--final` for full quality lighting, `--portal <folder>` when the
game is not found, `--system-wine` to skip Proton and `--output <file>` to leave
the game folder untouched.

## Workspace

| Crate | Purpose |
| --- | --- |
| `sgm-level` | Block grid, surfaces, sculpting, undo, validation and project file |
| `sgm-vmf` | Converts a level into a VMF |
| `sgm-assets` | Reads textures from the game: VPK, VMT and VTF |
| `sgm-compile` | Finds and runs `vbsp`, `vvis` and `vrad`, reads their logs, opens the game |
| `sgm-render` | Camera, picking, meshes and WGSL shaders |
| `sgm-app` | The desktop editor. Texts are in `crates/sgm-app/locales` |
| `sgm-cli` | The `sgm` command |

## Development

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# Needs Portal installed and a graphics card. Reads the game folder without
# changing it, and saves pictures of the editor in target/pictures.
cargo test --workspace -- --ignored
# After an intended change in the generated VMF. Review the diff.
UPDATE_GOLDEN=1 cargo test -p sgm-vmf
```

## License

[MIT](LICENSE). The license covers this program only, not Portal or any of its
files.
