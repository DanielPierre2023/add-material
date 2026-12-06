# Upstream sync

`UPSTREAM_COMMIT` is the commit of storytold/materialcraft that ADD Material was last taken from
(MaterialCraft 0.4.1). The weekly sync reads it, renames the newer upstream changes the same way
and merges them, then moves it forward.

## Renames

| Upstream | ADD Material |
|---|---|
| MaterialCraft, Materialcraft, MATERIALCRAFT (display name, any casing) | ADD Material |
| `materialcraft` (binaries, packages, folders, kebab ids, MCP server name) | `add-material` |
| `materialcraft_` / `_materialcraft` / `materialcraft::` (Rust crate names, snake ids) | `add_material_` / `_add_material` / `add_material::` |
| `material_craft_app…` (the UI crate's app module and its files) | `add_material_app…` |
| `MaterialCraft<Name>`, `Materialcraft<Name>` (identifiers, WiX ids: `MaterialCraftApp`, `MaterialCraftMcp`) | `AddMaterial<Name>` |
| `MATERIALCRAFT_` (environment variables, e.g. `MATERIALCRAFT_BUILD_CHANNEL`, `MATERIALCRAFT_DATA_DIR`, `MATERIALCRAFT_CONTROL_TOKEN`) | `ADD_MATERIAL_` |
| Windows registry class `MaterialCraft.Package`; `MaterialCraft.AppDir`, `MaterialCraft.icns` | `AddMaterial.Package`; `AddMaterial.AppDir`, `AddMaterial.icns` (these names take no space) |
| `ai.storyteller.materialcraft` (bundle, app and desktop id, the `.nightly-v1` profile) | `com.addindividualsolutions.add-material` |
| storytold/materialcraft (any case), getartcraft.com/apps/materialcraft | DanielPierre2023/add-material |
| storytold/craft-libs (Cargo.toml, Cargo.lock) | DanielPierre2023/craft-libs, same revision |
| `CARGO_BIN_EXE_materialcraft…` | `CARGO_BIN_EXE_add-material…` (Cargo keeps the dash) |
| "ArtCraft Launcher" | "ADD Launcher" |
| Manufacturer / vendor / developer / package maintainer | ADD Individual Solutions Ltd |
| TextureCraft, `texturecraft_…` identifiers (the companion app, see below) | ADD Texture, `add_texture_…` |

"a ADD" in English text becomes "an ADD". The WiX UpgradeCode is ADD Material's own and must never
take upstream's value, so ADD Material installs beside MaterialCraft.

### The name has a space

Upstream's display name and binary name fold to the same word (`MaterialCraft` → `materialcraft`).
"ADD Material" and `add-material` do not, so every place that derived one from the other by
changing case needs care after a sync:

- quote "ADD Material" in shell scripts;
- an environment-variable prefix takes the underscore (`ADD_MATERIAL_…`);
- the data folder is `Documents/ADD Material` (`crates/ui-egui/src/user_directory.rs`,
  `apps/add-material/src/profile_root.rs`);
- `packaging/linux/nightly-launch.sh` is pinned by hash (`TAR_SHA256` in
  `packaging/nightly-launcher-tests.py`): the pinned bytes are upstream's with the binary name,
  the profile id and "ADD Launcher" in one comment. When upstream changes the launcher, rename it
  the same way and pin the new hash (`python3 packaging/nightly-tests.py` runs the test).

## The companion app: ADD Texture

MaterialCraft's **File ▸ Send to TextureCraft** publishes the current graph as a `.mcmat` into
TextureCraft's library folder, `Documents/TextureCraft/library`. ADD Texture reads
`Documents/ADD Texture/library`, so here the command is **Send to ADD Texture**
(`file.sendToAddTexture`, upstream `file.sendToTextureCraft`) and writes there
(`add_texture_library` in `crates/engine/src/material_cmds.rs`). An upstream TextureCraft does not
see a material sent from ADD Material; `add-material-cli publish` writes a `.mcmat` anywhere.

The command id is part of the automation surface (CLI, control channel, MCP): a script written
for MaterialCraft that calls `file.sendToTextureCraft` needs the new id.

The other direction needs nothing here: ADD Texture looks for `add-material` /
`add-material-cli` first (its `tools/add-sync/README.md`), which are this fork's program names.

## Kept as upstream wrote them

- the file formats: the extensions `.sbs`, `.mcraft` and `.mcmat`, the MIME type
  `application/x-materialcraft` (desktop file, MIME XML, AppStream, Info.plist, WiX), and everything
  MaterialCraft writes inside an `.sbs` file — the `materialcraftInterface`,
  `materialcraftDisabled` and `materialcraftValue` elements, the `materialcraft.previewImage.` and
  `materialcraft.previewLinear.` keys, and the `materialcraft-package` and `materialcraft://`
  markers — so packages and file associations move between both apps;
- the bundled library and samples: `assets/sbs/` and `examples/` are byte for byte upstream's;
- everything in craft-libs (`craft-mcmat`, `craft-update`, the UI crates);
- the test and tooling switches `MC_SNAPSHOT_DIR`, `MC_FUNCTIONS_SBS`, `MC_SBS_PACKAGES` and the
  other `MC_…` variables;
- the ADD Launcher's on-disk layout: `xdg-data/ArtCraft/versions` in the Flatpak manifests and
  the `ArtCraftLauncher` folders in the nightly-profile tests
  (`apps/add-material/src/profile_root.test.rs`), which are the launcher's folder names, not this
  app's;
- other storytold repositories: storytold/egui, storytold/winit and storytold/vectorcraft (URLs
  unchanged at upstream's revisions), storytold/craft-fonts in upstream's docs, craft-contrib,
  storytold/texturecraft, and links to numbered upstream issues, pull requests and commits;
- authorship: "MaterialCraft contributors" in ATTRIBUTION.md, the licences and NOTICE; upstream's
  screenshots in `docs/images/` (taken of MaterialCraft before the rename; their file names,
  `materialcraft-*.png`, are unchanged, and so are the references to them);
- the teal accent colour of the interface (`crates/ui-egui/src/theme.rs`): it is the app's theme,
  not the ArtCraft brand.

## Not taken from upstream

- The ArtCraft brand: `docs/brand/`; the Help menu's Tutorials, Technical requirements, Community
  (Discord), Give feedback, Troubleshooting and All Craft apps items with their links
  (`crates/ui-egui/src/help_links.rs`, `menus.rs`, `home_screen.rs`) and their Arabic rows; the
  Discord link in About; and the Discord, getartcraft.com, SonarCloud, CodeRabbit, star-history
  and "Crafting Apps" parts of the README.
- The engraved-rhino icon: `assets/app-icon/` is the ADD mark with the MATERIAL label
  (`add-material.svg`, `add-material-small.svg`), rendered by `packaging/icons.sh` (resvg; the
  Nightly variants are the same artwork on a deeper tile); upstream's `nightly-provenance.json`
  is gone.
- Upstream's workflows (`.github/workflows/*`), `.github/actionlint.yaml`, the nightly-signing
  policy and Linux public key, their contract test (`packaging/nightly-release-tests.py`, and its
  line in `packaging/nightly-tests.py`), `docs/nightly-release-preparation.md` and
  `sonar-project.properties`. CI is `.github/workflows/build.yml`.
- LICENSE-MIT, NOTICE (its head; the third-party part is upstream's), README.md, AGENTS.md's "This
  repository" section, ATTRIBUTION.md's icon rows, `assets/app-icon/README.md` and `LICENSE.txt`
  and the head of `docs/releasing.md` carry ADD's own text: merge upstream changes into them by
  hand.

## ADD's own additions

- Self-update from this repository's releases, with the ADD icon, navy accent, developer and
  bundle id (`UPDATE_APP` in `crates/ui-egui/src/lib.rs`); the Windows version resource's
  CompanyName and LegalCopyright (`apps/add-material/build.rs`).
- Help, Home and About link only to this repository and its issue tracker; the Help menu's
  "Website..." item replaces "ArtCraft website..."; About reads "ADD Individual Solutions Ltd's
  version of MaterialCraft by the ArtCraft team." (`crates/ui-egui/src/windows.rs`).
- Romanian as an interface language: `crates/ui-egui/src/i18n/ro.rs` and its row in `LANGUAGES`
  (`crates/ui-egui/src/i18n.rs`). It has a row for every key of the Arabic table and for every
  other string the interface passes to `tr`/`trf`/`n_`. When upstream adds English strings, add
  their Romanian rows; a missing row shows in English.
- The Windows MSI has its own upgrade code, manufacturer and help link
  (`packaging/windows/add-material.wxs`); the Linux metainfo and packages name ADD Individual
  Solutions Ltd as developer and vendor.
- CI checks out DanielPierre2023/craft-fonts at upstream's pinned commit and sets
  `CRAFT_FONTS_DIR` and `CRAFT_FONTS_REQUIRED=1` (`.github/workflows/build.yml`).
