# Module Review — infantry

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/infantry/` vs `rust/cnc_infantry/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/INFANTRY.CPP — InfantryClass (constructor, shape_number, full_name, mission_attack, do_action, limbo, can_fire, fire_coord)` (9804 lines, 5 files)
- rust: `src/lib.rs` (1332 lines, 237 pub fns, 37 extern "C", 0 `# Safety` docs) + `src/generated.rs` (19948 lines, 1666 pub fns, 1774 unsafe occurrences)
- tests: `tests/parity.rs` (1 tests, 138 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 37 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| medium | single test function `parity` (138 lines) — one sequential test, not granular | `tests/parity.rs:135-136` |
| info | 1774 unsafe occurrences in generated.rs (expected) | `generated.rs` |

## Verified good

- Tests pin constructor, shape_number, full_name, mission_attack, do_action, limbo, can_fire
- 237 `pub unsafe fn` in generated module (expected)

## Not run

- `cargo test -p cnc_infantry` — not executed (read-only review).
- Harness differential (`cpp/harness/infantry_diff.cpp`) — not executed.
