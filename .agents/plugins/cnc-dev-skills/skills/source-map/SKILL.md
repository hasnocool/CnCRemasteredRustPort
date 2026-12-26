---
name: source-map
description: 'Map of all source files and their dependencies: each Rust crate maps to a C++ module via the tools/ pipeline triplet; dependency edges from per-crate Cargo.toml [dependencies].'
metadata:
    namespace: cnc
---

# Source files and dependencies

## Source-to-module mapping (1:1 rule)

Each Rust crate `cnc_<module>` corresponds to one C++ module `cpp/extracted/<module>/`. Variants base / `_td` / `_w32` are separate modules — never merged.

Pipeline triplet per module (fixed order, never skip patch):
1. `tools/prepare_<module>.py` — extract C++ → Rust
2. `tools/patch_<module>_output.py` — patch generated output
3. `tools/regen_<module>.sh` — regen; output produced only via pipeline, never hand-edited

## Per-crate source layout

`rust/cnc_<module>/`:
- `Cargo.toml` — manifest with `[dependencies]` (path deps to sibling crates + external)
- `src/lib.rs` — crate root
- `src/generated.rs` — generated (never hand-edit)
- `tests/parity.rs` — differential parity test (most crates)
- `generated/*.raw.rs` — generated raw data (never hand-edit)

`cnc_launcher/src/{app,lib,main,render,templates}.rs` — egui launcher (hand-written, not generated).

## Dependency edges (from Cargo.toml [dependencies])

Each crate depends on:
- Sibling `cnc_*` crates via `{ path = "../cnc_<dep>" }` (e.g. `cnc_mixfile` → `cnc_support`, `cnc_crc`)
- External crates (e.g. `cnc_launcher` → `eframe 0.29`)
- Sibling workspace `cnc-asset-tools` crates (e.g. `cnc-map`, `cnc-tileset`, `cnc-shp`) via `../../../cnc-asset-tools/crates/<name>`

Collision trap: any dep chain reaching `cnc-asset-tools/crates/vendor/` breaks the whole workspace. Remove dead declared deps; never bump versions.

## C++ source per module

`cpp/extracted/<module>/`:
- `<module>.cpp`, `<module>.h` — implementation
- `<module>stub.cpp`, `<module>stub.h` — stubs
- `compile_commands.json` — build DB

`cpp/win32shim/` — shared shim. `cpp/measure_stubs/` — shared stubs.

## Harness parity

`cpp/harness/run.sh` — differential parity per module. Rust output must match C++ reference; do not weaken comparison.

## Search keys

`source-map`, `1:1 rule`, `prepare_`, `patch_`, `regen_`, `src/lib.rs`, `src/generated.rs`, `tests/parity.rs`, `compile_commands.json`, `cpp/harness/run.sh`, `vendored-crate collision`
