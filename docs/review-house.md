# Module Review — house

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/house/` vs `rust/cnc_house/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/HOUSE.CPP — HouseClass (constructor, money, capacity, allies, production, tracking, read_ini)` (13177 lines, 5 files)
- rust: `src/lib.rs` (1724 lines, 260 pub fns, 77 extern "C", 0 `# Safety` docs) + `src/generated.rs` (25202 lines, 1628 pub fns, 2024 unsafe occurrences)
- tests: `tests/parity.rs` (12 tests, 464 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 77 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| low | 259 `pub unsafe fn` in generated module (expected for transliteration) | `generated.rs` |
| info | 12 tests in tests/parity.rs (464 lines); house_td twin has only 1 test (304 lines) | `tests/parity.rs` |

## Verified good

- House wrapper holds slot pointer, not a copy; destructor matches HOUSE.CPP:702-707
- Tests pin constructor, money/harvest, capacity fractions, allies, handicap, production gates

## Not run

- `cargo test -p cnc_house` — not executed (read-only review).
- Harness differential (`cpp/harness/house_diff.cpp`) — not executed.
