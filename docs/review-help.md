# Module Review — help

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/help/` vs `rust/cnc_help/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/HELP.CPP — HelpClass pop-up tooltip (constructor, Draw_It, Help_Text, Set_Text, Overlap_List, Scroll_Map, Set_Cost, Set_Tactical_Position)` (1185 lines, 4 files)
- rust: `src/lib.rs` (849 lines, 33 pub fns, 34 extern "C", 0 `# Safety` docs) + `src/generated.rs` (456 lines, 20 pub fns, 75 unsafe occurrences)
- tests: `tests/parity.rs` (8 tests, 213 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 34 `pub extern "C"` fns without `# Safety` docs | `lib.rs:458-849` |
| info | generated.rs has 75 unsafe occurrences (expected for transliteration) | `generated.rs` |

## Verified good

- 8 tests in tests/parity.rs (213 lines) pin constructor, Help_Text color override, Draw_It forced=false, X_OFFSET=12
- HelpRecord layout matches helpstub.cpp

## Not run

- `cargo test -p cnc_help` — not executed (read-only review).
- Harness differential (`cpp/harness/help_diff.cpp`) — not executed.
