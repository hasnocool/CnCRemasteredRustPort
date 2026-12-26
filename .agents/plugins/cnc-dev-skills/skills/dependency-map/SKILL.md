---
name: dependency-map
description: 'Map of all dependencies: Rust workspace crates, external crates (eframe/wgpu), sibling cnc-asset-tools deps, C++ extracted module self-contained deps, Python pipeline imports.'
metadata:
    namespace: cnc
---

# Dependency map

## Rust workspace (`rust/Cargo.toml`)

Resolver 2, edition 2021. ~250 member crates (`cnc_*`). Root `[dependencies]` empty — each crate declares its own.

### Per-crate dependency pattern (sample)

`cnc_mixfile`:
- `cnc_support = { path = "../cnc_support" }`
- `cnc_crc = { path = "../cnc_crc" }` (Offset hashes filenames with CRCEngine; wrapper reuses verified crate)

`cnc_launcher`:
- `eframe = { version = "0.29", default-features = false, features = ["accesskit","default_fonts","web_screen_reader","wgpu","wayland","x11"] }`
- `cnc_dllinterface = { path = "../cnc_dllinterface" }`
- `cnc_dllinterface_td = { path = "../cnc_dllinterface_td" }`
- `cnc-map = { path = "../../../cnc-asset-tools/crates/map" }` (vendor-free chain map→lcw)
- `cnc-tileset = { path = "../../../cnc-asset-tools/crates/tileset" }` (tileset→imaging(png))
- `cnc_mixfile_td = { path = "../cnc_mixfile_td" }`
- `cnc-shp = { path = "../../../cnc-asset-tools/crates/shp" }` (lcw + imaging)

### External crates

- `eframe 0.29` (wgpu renderer; glow stack dropped per plan decision 2026-12-19)
- Sibling workspace `cnc-asset-tools` crates: `map`, `tileset`, `shp` (all vendor-free)

### Vendored-crate collision trap (load-bearing)

`cnc-asset-tools/crates/mix` depends on `crates/vendor/cnc_{blwstraw,crc,pkstraw}` (added 2026-12-14). The workspace owns same-name same-version crates, so ANY dependency chain reaching `vendor/` makes the whole workspace unresolvable (`cargo check` fails on any untouched crate with lockfile collision error).

Rules:
- Verify a sibling crate's `[dependencies]` chain is vendor-free before adding it.
- Safe today: `map`→`lcw`, `tileset`→`imaging(png)`, `meg`→`miniz_oxide`.
- Fix = remove the dead dep that pulls vendor; never bump versions; never edit the sibling repo.
- A DEAD DECLARED DEP is enough: `cnc_launcher` declared `cnc-map`/`cnc-mix` with zero `use` sites and still triggered the collision. Any `[dependencies]` entry with no imports is a removal candidate.
- A committed lib may never have compiled (`pub mod host;` pointing at nonexistent file). Scoped-check a crate before building on it.

## C++ extracted modules (`cpp/extracted/`)

Each module self-contained with its own `compile_commands.json`. Variants (base, `_td`, `_w32`) are distinct modules — never interchangeable.

Modules with source: `mixfile`, `cell`, `cell_td`, `infantry`, `infantry_td`, `aircraft`, `aircraft_td`, `building`, `building_td`, `foot`, `foot_td`, `writepcx_w32_td`, `wsa_w32_td`, `wspipx`, `timer_w32_td`, `timerdwn_w32`, `timerdwn_w32_td`, `timerini_w32`, `timerini_w32_td`, `vortex`, `windows_w32`, `dllinterface`, `dllinterface_td`, `drawmisc_w32`, `drawmisc_w32_td`, `loadfont_w32`, `loadfont_w32_td`, `winhide_w32`, `winhide_w32_td`, `msgbox`, `msgbox_td`, `msglist`, `msglist_td`, `netdlg_td`, `mapeddlg_td`, `mapedtm_td`, `menus`.

`cpp/win32shim/` — shim headers + `win32shim.cpp`. `cpp/measure_stubs/` — stub headers.

## C++ harness (`cpp/harness/`)

`cpp/harness/run.sh` runs differential parity. Do not edit harness to make Rust pass — fix Rust side or report mismatch.

## Python pipeline imports (`tools/`)

Shared helpers imported across prepare/patch scripts: `prepare_source.py`, `scan_bitfields.py`, `check_constructs.py`, `class_hierarchy.py`, `cnc_long.py`, `inline_virtuals.py`, `bf_patch_helpers.py`, `normalize_cpp2rust.py`.

Pipeline order (fixed): `prepare_<module>.py` → `patch_<module>_output.py` → `regen_<module>.sh`. Never skip patch or reorder.

## Build/test scoping

- `CARGO_TARGET_DIR=<worktree>/rust/target cargo check -p <crate>` — scoped checks only.
- CI gate: `scripts/ci-local.sh` (must exit 0).
- Harness parity: `cpp/harness/run.sh`.
- Count authority: `python3 tools/gen_todo.py` must exit 0 after doc regeneration.

## Search keys

`dependency-map`, `eframe`, `wgpu`, `cnc-asset-tools`, `cnc-map`, `cnc-tileset`, `cnc-shp`, `vendored-crate collision`, `cnc_support`, `cnc_crc`, `cpp/harness`, `run.sh`, `prepare_`, `patch_`, `regen_`, `ci-local.sh`, `gen_todo.py`
