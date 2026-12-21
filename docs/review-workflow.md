# Module Review Workflow

How CnC Code Reviewer reviews a module's cpp/cs source against its Rust port.

## Layout

- Original extracted C++: `cpp/extracted/<module>/` (one dir per module; `_td` = Tiberian Dawn, `_w32` = Win32 variant; never merge).
- Rust crate: `rust/cnc_<module>/` with `src/lib.rs`, `src/generated.rs`, `tests/`.
- Harness: `cpp/harness/<mod>_diff.cpp` (differential check).
- Pipeline scripts where present: `tools/prepare_<module>.py`, `tools/patch_<module>_output.py`, `tools/regen_<module>.sh`.

## Procedure

1. Pick module `<m>`. Confirm it exists: `ls cpp/extracted/<m>` and `ls rust/cnc_<m>`.
2. Read `cpp/extracted/<m>/*.h` and `*.cpp` (original semantics).
3. Read `rust/cnc_<m>/src/lib.rs` and `src/generated.rs` (port). generated.rs can be 40k+ lines — grep/read with line ranges first, don't load whole file.
4. Compare: function signatures, struct layouts, enums, control flow, unsafe/FFI surface, error handling.
5. Check tests: `rust/cnc_<m>/tests/*.rs` present and meaningful.
6. Report findings: severity (high/medium/low), evidence (file:line), and whether the port matches the original.

## Output

Findings go to `docs/review-<module>.md` (or appended to an existing review doc). Read-only: never edit source to fix findings unless asked.

## Notes

- Do not edit `CnC_Remastered_Collection/` (vendored read-only).
- Do not hand-edit `src/generated.rs`; regenerate via `tools/regen_<module>.sh`.
- `docs/review.md` is a prior full-workspace review; this workflow is per-module.
