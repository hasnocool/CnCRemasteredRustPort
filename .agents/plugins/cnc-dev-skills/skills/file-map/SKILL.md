---
name: file-map
description: 'Map of every file category in CnCRemasteredRustMigration: Rust sources, C++ sources, Python pipeline, shell regen scripts, docs, config. Counts and representative paths for search without re-enumeration.'
metadata:
    namespace: cnc
---

# Full file map

## Counts (tracked, excluding .git and vendored CnC_Remastered_Collection)

- Rust `.rs` source: ~500+ files across ~250 crates under `rust/cnc_*/`
- C++ `.cpp`/`.h`: ~100+ under `cpp/extracted/*/` plus `cpp/win32shim/` and `cpp/measure_stubs/`
- Python pipeline: ~200 under `tools/` (`prepare_*.py`, `patch_*.py`, helpers)
- Shell regen: ~150 under `tools/` (`regen_*.sh`, `run_cpp2rust.sh`)
- Markdown docs: ~80 under `docs/` (`review-*.md`, `MODULE_*.md`, `hybrid-migration.md`)
- Config/manifest: `rust/Cargo.toml` + per-crate `Cargo.toml`, `.gitignore`, 2 `plugin.json`, ~12 `compile_commands.json`

## Rust source layout (per crate)

`rust/cnc_<module>/` contains: `Cargo.toml`, `src/lib.rs`, `src/generated.rs`, `tests/parity.rs` (most crates), `generated/*.raw.rs` (generated, never hand-edit).

`cnc_launcher/src/{app,lib,main,render,templates}.rs` — egui launcher, not generated.

Full member list: `rust/Cargo.toml` `[workspace] members`.

## C++ source layout

`cpp/extracted/<module>/` — one dir per module; variants (base, `_td`, `_w32`) are distinct modules, never interchangeable. Each has `<module>.cpp`, `<module>.h`, `<module>stub.cpp`, `<module>stub.h`, plus `compile_commands.json`.

`cpp/win32shim/` — shim headers (`windows.h`, `winsock.h`, `io.h`, `mem.h`, `new.h`, `direct.h`, `dos.h`, `i86.h`, `share.h`, `types.h`) + `win32shim.cpp`.

`cpp/measure_stubs/` — stub headers (`conio.h`, `endian.h`, `mgenord.h`, `mplib.h`, `mplpc.h`, `nspapi.h`, `objbase.h`, `process.h`, `rtq.h`, `services.h`, `svcguid.h`, `windowsx.h`, `wsipx.h`, `sys/timeb.h`, `wwflat32/include/keyboard.h`).

## Python pipeline (tools/)

Triplet per module: `prepare_<module>.py` → `patch_<module>_output.py` → `regen_<module>.sh`.

Shared helpers: `prepare_source.py`, `scan_bitfields.py`, `check_constructs.py`, `class_hierarchy.py`, `cnc_long.py`, `inline_virtuals.py`, `bf_patch_helpers.py`, `normalize_cpp2rust.py`, `patch_unit_output.py`, `patch_object_td_output.py`, `patch_techno_output.py`, `patch_cell_output.py`, `patch_dllinterface_output.py`, `patch_dllinterface_td_output.py`, `patch_loaddlg_output.py`, `patch_vessel_output.py`.

## Shell regen (tools/)

`regen_<module>.sh` per migrated module, plus `run_cpp2rust.sh`.

## Docs (docs/)

`review-*.md` (per-module review notes), `MODULE_CENSUS.md`, `MODULE_PAIR_AUDIT.md`, `MODULE_SHAPE_AUDIT.md`, `hybrid-migration.md`, `review.md`, `translation-feasibility.md`, `testing/TEST_WAIVERS.md`, `development/CI_WORKFLOW.md`, `development/LOCAL_CI.md`, `repro-class-model/README.md`, `repro-lzw-inheritance/README.md`, `repro-virtual-dispatch/README.md`.

## Scripts (scripts/)

`ci-local.sh`, `screenshot_window.sh`, `render_shot.sh`

## Search keys

`file-map`, `rust source`, `cpp source`, `python pipeline`, `regen`, `prepare`, `patch`, `MODULE_CENSUS`, `MODULE_PAIR_AUDIT`, `MODULE_SHAPE_AUDIT`, `hybrid-migration`, `ci-local`
