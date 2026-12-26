# Module Review — jshell

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/jshell/` vs `rust/cnc_jshell/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/JSHELL.CPP — shell (small_icon, set_window, translucent table, fading tables, load_uncompress, load_picture, load_alloc_data)` (1154 lines, 4 files)
- rust: `src/lib.rs` (442 lines, 19 pub fns, 22 extern "C", 0 `# Safety` docs) + `src/generated.rs` (795 lines, 35 pub fns, 85 unsafe occurrences)
- tests: `tests/parity.rs` (10 tests, 218 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 22 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 10 tests in tests/parity.rs (218 lines) pin icon offsets, set_window, translucent table, fading tables, load_uncompress, load_picture, load_alloc_data, layouts, running_as_dll | `tests/parity.rs` |

## Verified good

- 10 tests pin icon offsets/set_window/translucent/fading/load_uncompress/load_picture/load_alloc_data/layouts/running_as_dll
- lib.rs:110-442 extern fns mirror jshell.h

## Not run

- `cargo test -p cnc_jshell` — not executed (read-only review).
- Harness differential (`cpp/harness/jshell_diff.cpp`) — not executed.
