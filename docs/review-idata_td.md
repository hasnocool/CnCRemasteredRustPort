# Module Review — idata_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/idata_td/` vs `rust/cnc_idata_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/IDATA.CPP — InfantryTypeClass table (20 records, init_theater, from_name, one_time, occupy_list, create_one_of, create_and_place)` (3143 lines, 4 files)
- rust: `src/lib.rs` (488 lines, 20 pub fns, 18 extern "C", 23 `# Safety` docs) + `src/generated.rs` (4877 lines, 146 pub fns, 524 unsafe occurrences)
- tests: `tests/parity.rs` (7 tests, 371 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 23 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 7 tests in tests/parity.rs (371 lines); 20 records pinned | `tests/parity.rs:246-348` |

## Verified good

- 23 `# Safety` docs on extern fns (good)
- Tests pin enumerators, table, one_time, from_name, occupy_list, full_name, creation routines

## Not run

- `cargo test -p cnc_idata_td` — not executed (read-only review).
- Harness differential (`cpp/harness/idata_td_diff.cpp`) — not executed.
