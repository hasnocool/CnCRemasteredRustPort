# Module Review — internet_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/internet_td/` vs `rust/cnc_internet_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/INTERNET.CPP — internet glue (TD variant, do_the_internet_menu_thang live)` (1881 lines, 4 files)
- rust: `src/lib.rs` (985 lines, 63 pub fns, 64 extern "C", 2 `# Safety` docs) + `src/generated.rs` (0 lines, 0 pub fns, 0 unsafe occurrences)
- tests: `tests/parity.rs` (1 tests, 143 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 2 `# Safety` docs on extern fns (sparse) | `lib.rs` |
| medium | single test function `sequential_scenario` (143 lines) — one sequential test, not granular | `tests/parity.rs:29-30` |
| medium | generated.rs is EMPTY (0 lines) — lib.rs has no generated module body; all logic in lib.rs | `src/generated.rs` |

## Verified good

- Tests pin shipped initialisers, Just_Path truncation, return-false stubs
- Recorder API mirrors internetstub.h

## Not run

- `cargo test -p cnc_internet_td` — not executed (read-only review).
- Harness differential (`cpp/harness/internet_td_diff.cpp`) — not executed.
