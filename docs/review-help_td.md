# Module Review — help_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/help_td/` vs `rust/cnc_help_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/HELP.CPP — HelpClass pop-up tooltip (TD variant, X_OFFSET=10, cost param)` (1192 lines, 4 files)
- rust: `src/lib.rs` (892 lines, 32 pub fns, 33 extern "C", 0 `# Safety` docs) + `src/generated.rs` (457 lines, 19 pub fns, 81 unsafe occurrences)
- tests: `tests/parity.rs` (9 tests, 358 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 33 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | generated.rs has 81 unsafe occurrences (expected) | `generated.rs` |

## Verified good

- 9 tests in tests/parity.rs (358 lines) pin constructor, Set_Text no-op, right-justify, cost line, TPF flags
- TD X_OFFSET=10 (RA=12) confirmed in lib.rs:86

## Not run

- `cargo test -p cnc_help_td` — not executed (read-only review).
- Harness differential (`cpp/harness/help_td_diff.cpp`) — not executed.
