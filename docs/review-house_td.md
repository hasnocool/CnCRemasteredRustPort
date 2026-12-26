# Module Review — house_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/house_td/` vs `rust/cnc_house_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/HOUSE.CPP — HouseClass (TD variant, HOUSE_GOOD=0, 10-house enum)` (12827 lines, 5 files)
- rust: `src/lib.rs` (1266 lines, 176 pub fns, 66 extern "C", 0 `# Safety` docs) + `src/generated.rs` (19114 lines, 1400 pub fns, 1366 unsafe occurrences)
- tests: `tests/parity.rs` (1 tests, 304 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 66 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| medium | single test function `parity_all` (304 lines) — one sequential test, not granular; 1 test vs house RA 12 | `tests/parity.rs:290-291` |
| info | 1366 unsafe occurrences in generated.rs (expected) | `generated.rs` |

## Verified good

- Tests pin constructor, money/harvest, capacity, allies, handicap, production, tracking, can_build
- TD HousesType HOUSE_GOOD=0 vs RA HOUSE_GOOD=8 (confirmed in tests)

## Not run

- `cargo test -p cnc_house_td` — not executed (read-only review).
- Harness differential (`cpp/harness/house_td_diff.cpp`) — not executed.
