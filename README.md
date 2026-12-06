<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/com.addindividualsolutions.add-material.png" width="128" height="128" alt="ADD Material icon: the ADD mark with the MATERIAL label">
</p>

<h1 align="center">ADD Material</h1>

<p align="center">
  <b>Procedural materials; an open-source, node-based material designer, built in pure Rust.</b>
</p>

<p align="center">
  Build procedural materials from primitives and functions in a node graph, watch them
  update live in 2D and on a 3D model, and export the maps for any engine. It runs natively on
  macOS, Windows, Linux and FreeBSD, and in the browser via WebAssembly.<br>
  <i>ADD Individual Solutions Ltd's version of MaterialCraft by the ArtCraft team.</i>
</p>

<p align="center">
  <img alt="Status: in active development" src="https://img.shields.io/badge/status-in%20active%20development-178a9c?style=flat-square">
  <img alt="Written in pure Rust" src="https://img.shields.io/badge/pure-Rust-b83a24?style=flat-square&logo=rust&logoColor=white">
  <img alt="Runs on macOS, Windows, Linux, FreeBSD and the web" src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD%20%C2%B7%20Web-555555?style=flat-square">
  <img alt="MCP server for agents" src="https://img.shields.io/badge/agents-MCP%20server-555555?style=flat-square">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-555555?style=flat-square">
  <br>
  <a href="https://github.com/DanielPierre2023/add-material/actions/workflows/build.yml"><img alt="Build" src="https://github.com/DanielPierre2023/add-material/actions/workflows/build.yml/badge.svg"></a>
</p>

<p align="center">
  <a href="https://github.com/DanielPierre2023/add-material/releases/latest"><b>Download</b></a> ·
  <a href="https://github.com/DanielPierre2023/add-material/issues">Report a problem</a> ·
  <a href="https://github.com/DanielPierre2023/add-material">Source</a>
</p>

> **ADD Material is ADD Individual Solutions Ltd's modified version of
> [MaterialCraft](https://github.com/storytold/materialcraft)** by the ArtCraft Team, under the same
> MIT OR Apache-2.0 licence. It renames the product to ADD Material, uses the ADD brand mark as its
> icon, removes the ArtCraft brand and community links, adds Romanian as an interface language,
> sends materials to ADD Texture, and builds its Windows release with its own workflow. Files are
> unchanged: `.sbs`, `.mcraft` and `.mcmat` move between both apps. ADD Material is not made or
> endorsed by the ArtCraft Team. Details are in [NOTICE](NOTICE) and
> [`tools/add-sync/README.md`](tools/add-sync/README.md).

<br>

<p align="center">
  <img src="docs/images/materialcraft-workspace.png" alt="The ADD Material workspace: the explorer and node library on the left; a brick wall material as a node graph with live thumbnails in the middle, over a 3D view of a rounded cube in red brick and a 2D view of the base color; the brick generator's parameters on the right" width="100%">
  <br><sub><b>The workspace</b>: explorer, library, node graph, 3D view, 2D view and properties</sub>
</p>

<p align="center">
  <a href="#a-look-around">A look around</a> ·
  <a href="#made-in-add-material">Made in ADD Material</a> ·
  <a href="#why-add-material">Why ADD Material</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#status">Status</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#license-and-credits">License</a>
</p>

## A look around

These screenshots are MaterialCraft's, taken before the rename, and show its earlier procedural
library. The current build uses the primitive catalog described in
[the primitive workflow](docs/atomic-workflow.md).

<table>
<tr>
<td width="50%" valign="top">
  <img src="docs/images/materialcraft-wood.png" alt="A wood planks graph: anisotropic noise warped by Perlin noise and multiplied over a plank pattern, shown on the rounded cube and in the 2D view" width="100%">
  <p align="center"><sub><b>Wood planks</b>: anisotropic grain, warped and laid over planks</sub></p>
</td>
<td width="50%" valign="top">
  <img src="docs/images/materialcraft-lava.png" alt="A lava rock graph: Voronoi plates with cracks and glowing seams, as dark rock with orange emissive cracks on the rounded cube" width="100%">
  <p align="center"><sub><b>Lava rock</b>: cracked plates over glowing emissive seams</sub></p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
  <img src="docs/images/materialcraft-new-graph.png" alt="The New graph dialog: template spheres for empty, PBR, brick wall, stone tiles, wood planks, painted metal plates, rusty metal, lava rock, polished marble, wicker weave, woven fabric and mossy ground, with the graph name and size" width="100%">
  <p align="center"><sub><b>New graph</b>: start from a PBR template or a sample material</sub></p>
</td>
<td width="50%" valign="top">
  <img src="docs/images/materialcraft-ground.png" alt="A mossy ground graph: stones height-blended with dirt and moss grown in the crevices, on the rounded cube and in the 2D view" width="100%">
  <p align="center"><sub><b>Mossy ground</b>: stones and dirt height-blended, with moss in the gaps</sub></p>
</td>
</tr>
</table>

## Made in ADD Material

These historical renders used the former Rust library and are no longer bundled as templates.
They were built from
its own procedural nodes (no photos, scans or textures from anywhere else) and rendered by
`add-material-cli render --scene sphere --full --hq` (the height output displaces the mesh, with
ray-traced ambient occlusion and a shadowed key light).

<p align="center">
  <img src="docs/images/materialcraft-materials.png" alt="Eight material spheres: red brick, lava rock with glowing cracks, blue painted metal plates with rivets, wood planks, wicker weave, mossy ground, cracked stone tiles and polished white marble" width="100%">
</p>
<p align="center"><sub>Brick wall · Lava rock · Painted metal plates · Wood planks<br>Wicker weave · Mossy ground · Stone tiles · Polished marble</sub></p>

## Why ADD Material

- **Familiar.** The layout, panels, menus and gestures material artists already know: a package
  explorer, a library of nodes with previews, the node graph with live thumbnails, a 3D view, a 2D
  view and a properties panel with base and specific parameters (Levels is edited over a
  histogram of its input, see [docs/levels-editor.md](docs/levels-editor.md)). Space opens the
  node search.
- **Fast.** Every node cooks on every CPU core, and a content-addressed cache means an edit
  re-cooks only what lies downstream.
  Cooking runs on a worker thread, so the UI never waits.
- **Tileable by design.** Noises and patterns live on whole-number lattices, so everything tiles
  seamlessly at any resolution, from 16 px to 8K.
- **Robust.** No panics in shipped code, every command tested with hostile input, every node cooked
  with odd inputs in tests, undo from snapshots, and native SBS project files. Save `.sbs` with an
  adjacent `resources/` folder, or a self-contained `.mcraft` ZIP with `package.sbs` and `resources/`.
- **Open.** Export base color, normal, roughness, metallic, height and ambient occlusion as PNG,
  JPEG, TGA, BMP, WEBP, EXR or HDR at 8, 16 or 32 bits, with your own file name pattern.
- **Works with ADD Texture.** **File ▸ Send to ADD Texture** puts a material on ADD Texture's
  shelf as a portable `.mcmat`; painted onto a mesh there, its graph inputs stay live sliders and
  colors, re-cooked by ADD Material at the texture set's resolution with the mesh's baked maps
  feeding the graph's input nodes.
- **Agent-native.** Every menu item and edit is a command you can drive from the CLI, a JSON
  control channel (including synthetic mouse and keyboard input) or an **MCP server**, so Claude
  and other agents can build materials the way a person does.
- **Everywhere.** One codebase for the desktop apps and the same UI in the browser.

## Quick start

```sh
git clone https://github.com/DanielPierre2023/add-material
cd add-material

cargo run --release -p add-material                          # desktop app
cargo run --release -p add-material -- package.sbs           # open an SBS package
cargo run --release -p add-material -- --control 7878        # + JSON control channel
cargo run --release -p add-material-cli -- mcp               # MCP server (stdio)
cargo run --release -p add-material-cli -- new pbr surface.sbs --name Surface
cargo run --release -p add-material-cli -- render surface.sbs surface.png --scene sphere --full --hq
cargo run --release -p add-material-cli -- export surface.sbs textures --format png --depth 16
cargo run --release -p add-material-cli -- export my.sbs out --set wear=0.7    # with a graph input "wear" set first
cargo run --release -p add-material-cli -- publish surface.sbs surface.mcmat --graph Surface
cargo run --release -p add-material-cli -- export surface.mcmat build/surface --profile materialx --size 512
cd apps/add-material-web && trunk serve                      # web build
cargo xtask ci                                                # fmt, clippy, tests, layering, wasm
```

You need Rust 1.95 or newer. The app opens with an empty graph in a new package; **File ▸ New ▸ Graph...**
starts from a PBR template or one of the sample materials.

### Use it from Claude Code and other agents

Register the MCP server with Claude Code, giving it the folders it may read and write:

```sh
claude mcp add add-material -- /path/to/add-material-cli mcp --read-root /work/materials --write-root /work/materials
```

To drive the running app instead, start it with `--control 7878` and bridge to it:

```sh
claude mcp add add-material-app -- /path/to/add-material-cli mcp --bridge 7878
```

The details are in [`docs/control-protocol.md`](docs/control-protocol.md).

## Status

ADD Material is under active development. [**ROADMAP.md**](ROADMAP.md) has the parity estimate by
area, the remaining work and what's next.

**Current focus (2026-11-16):** node behavior, regression coverage and SBS save/load. The old Rust
procedural library has been removed. The replacement includes 29 main-graph entries, 85 function
operations and four pattern node kinds. Start with **File → New → Atomic sample**.

See [the primitive workflow](docs/atomic-workflow.md) for usage, validation scope and limitations.
The [catalog status](docs/node-catalog-parity.md) records implemented behavior and remaining work.
Full numerical compatibility and arbitrary SBS interoperability remain unestablished.

**Workspace:** `crates/{core, geom, nodes, eval, formats, engine, render, automation, ui-egui}`
and `apps/{add-material, add-material-cli, add-material-web}`. The egui frontend is its own
crate, so the UI can be swapped without touching the engine; [`docs/architecture.md`](docs/architecture.md)
explains how it fits together.

Agent and contributor rules (clean room, the asset policy, no panics in shipped code, quality gates)
are in [`AGENTS.md`](AGENTS.md). Every bundled asset is listed with its licence in
[`ATTRIBUTION.md`](ATTRIBUTION.md).

## Downloads

Each new version merged to `main` is published as a [GitHub release](https://github.com/DanielPierre2023/add-material/releases/latest) for Windows ([all releases](https://github.com/DanielPierre2023/add-material/releases)):

| Windows | Installer | Portable |
|---|---|---|
| x64 (64-bit Intel/AMD) | `add-material-<ver>-windows-x64.msi` | `add-material-<ver>-windows-x64-portable.zip` |

Each release lists `SHA256SUMS.txt`, the SHA-256 checksums of both files. The files are not
code-signed yet, so Windows SmartScreen warns on first launch: choose **More info**, then **Run
anyway**. ADD Launcher and the in-app updater check every download against `SHA256SUMS.txt`.

The installer puts ADD Material in `Program Files\ADD Material` for everyone on the computer, adds
it to the Start menu and opens `.mcraft` packages with it. The portable zip runs from any folder.

ADD Material's releases are built for Windows x64 only. The source still builds for macOS, Linux,
FreeBSD and the web, and the packaging scripts for those platforms work locally: see
[`docs/releasing.md`](docs/releasing.md).

## License and credits

ADD Material is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Copyright (c) 2026 ArtCraft Team and the MaterialCraft contributors; modifications copyright (c) 2026
ADD Individual Solutions Ltd. Required notices are in [NOTICE](NOTICE).

Bundled icons, images and other assets keep their own open licenses; each one is listed with its
author, source and license in [ATTRIBUTION.md](ATTRIBUTION.md). Release builds also embed the fonts
of [craft-fonts](https://github.com/storytold/craft-fonts/blob/main/ATTRIBUTION.md) (SIL Open Font
License 1.1).

Every material, noise, pattern, environment, library preview and mesh shown is generated
procedurally by the app itself; no third-party textures, scans or models appear in the
screenshots. ADD Material is an independent, clean-room implementation of a node-based procedural
material workflow and is not affiliated with any other software vendor.

The app icon is the ADD brand mark with the MATERIAL label; its files are in
[`assets/app-icon/`](assets/app-icon/).

ADD Material is ADD Individual Solutions Ltd's modified version of
[MaterialCraft](https://github.com/storytold/materialcraft) by the ArtCraft Team and is not made or
endorsed by them. The ArtCraft name, wordmark and logos are trademarks of the ArtCraft Team; this
fork does not use them. The ADD name and mark are ADD Individual Solutions Ltd's.
