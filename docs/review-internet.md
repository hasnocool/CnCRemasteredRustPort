# Module Review — internet

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/internet/` vs `rust/cnc_internet/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/INTERNET.CPP — internet glue (check_from_wchat, read_game_options, just_path, spawn, do_the_internet_menu_thang)` (1717 lines, 4 files)
- rust: `src/lib.rs` (903 lines, 58 pub fns, 59 extern "C", 2 `# Safety` docs) + `src/generated.rs` (2335 lines, 97 pub fns, 323 unsafe occurrences)
- tests: `tests/parity.rs` (1 tests, 135 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 2 `# Safety` docs on extern fns (sparse) | `lib.rs` |
| medium | single test function `sequential_scenario` (135 lines) — one sequential test, not granular | `tests/parity.rs:29-30` |
| info | 323 unsafe occurrences in generated.rs (expected) | `generated.rs` |

## Verified good

- Tests pin shipped initialisers, Just_Path truncation, return-false stubs
- Recorder API mirrors internetstub.h

## Not run

- `cargo test -p cnc_internet` — not executed (read-only review).
- Harness differential (`cpp/harness/internet_diff.cpp`) — not executed.
