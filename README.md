# Super GLaDOS Maker

A simple and intuitive level maker for Portal 1 that resembles the Perpetual
Testing Initiative editor from the second game.

> Super GLaDOS Maker is a fan project. It is not affiliated with, endorsed by or
> sponsored by Valve. Portal and Source are trademarks of Valve Corporation.
> This repository contains no Valve files: the program reads everything it needs
> from your own copy of the game.

## Status

Stage 2 of 7: proof of concept. There is no graphical editor yet. The `sgm`
command creates a closed room, compiles it with the official Valve tools and
copies the map to Portal.

## Requirements

- Portal (2007), installed through Steam. The compile tools come with the
  Windows version of the game.
- On Linux, Portal must be set to run with Proton, because the native version
  does not seem to include the compile tools. The tools run with the Wine that
  comes inside that Proton, or with the Wine of the system.
- Rust 1.95 or newer, to build from source.

## Usage

```sh
cargo run -- new-room my-room.sgm.json --size 4x4x2 --metal east
cargo run -- build my-room.sgm.json
cargo run -- play sgm_my_room
```

`build` accepts `--final` for full quality lighting, `--portal <folder>` when the
game is not found, `--system-wine` to skip Proton and `--output <file>` to leave
the game folder untouched. Installed maps always start with `sgm_`, so original
maps are never replaced.

## Workspace

| Crate | Purpose |
| --- | --- |
| `sgm-level` | Block grid, surfaces, validation and project file |
| `sgm-vmf` | Converts a level into a VMF |
| `sgm-compile` | Finds and runs `vbsp`, `vvis` and `vrad`, reads their logs, opens the game |
| `sgm-cli` | The `sgm` command |

## Development

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# Needs Portal installed; reads the game folder without changing it.
cargo test -p sgm-compile -- --ignored
# After an intended change in the generated VMF. Review the diff.
UPDATE_GOLDEN=1 cargo test -p sgm-vmf
```

## License

[MIT](LICENSE). The license covers this program only, not Portal or any of its
files.
