# Module Review — infantry_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/infantry_td/` vs `rust/cnc_infantry_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/INFANTRY.CPP — InfantryClass (TD variant, fear/is_technician/is_prone/is_boxing)` (7647 lines, 5 files)
- rust: `src/lib.rs` (1758 lines, 348 pub fns, 54 extern "C", 0 `# Safety` docs) + `src/generated.rs` (13798 lines, 1346 pub fns, 972 unsafe occurrences)
- tests: `tests/parity.rs` (1 tests, 138 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 54 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| medium | single test function `infantry_parity_suite` (138 lines) — one sequential test, not granular | `tests/parity.rs:12-22` |
| info | 972 unsafe occurrences in generated.rs (expected) | `generated.rs` |

## Verified good

- Tests pin constructor, strength, ammo, is_second_shot, to_type, what_am_i, is_infantry
- 348 `pub unsafe fn` in generated module (expected)

## Not run

- `cargo test -p cnc_infantry_td` — not executed (read-only review).
- Harness differential (`cpp/harness/infantry_td_diff.cpp`) — not executed.
