# Module Review — jshell_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/jshell_td/` vs `rust/cnc_jshell_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/JSHELL.CPP — shell (TD variant)` (853 lines, 4 files)
- rust: `src/lib.rs` (495 lines, 14 pub fns, 13 extern "C", 0 `# Safety` docs) + `src/generated.rs` (586 lines, 21 pub fns, 62 unsafe occurrences)
- tests: `tests/parity.rs` (6 tests, 96 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 13 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 6 tests in tests/parity.rs (96 lines) pin icon offsets, set_window, translucent table, running_as_dll, load_alloc_data, allocation path | `tests/parity.rs` |

## Verified good

- 6 tests pin icon offsets/set_window/translucent/running_as_dll/load_alloc_data/allocation path
- lib.rs:113-495 extern fns mirror jshell.h

## Not run

- `cargo test -p cnc_jshell_td` — not executed (read-only review).
- Harness differential (`cpp/harness/jshell_td_diff.cpp`) — not executed.
