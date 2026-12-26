# Module Review — idata

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/idata/` vs `rust/cnc_idata/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/IDATA.CPP — InfantryTypeClass table (24 records, init_heap, from_name, one_time, dimensions, occupy_list, create_one_of, create_and_place, read_ini)` (2617 lines, 4 files)
- rust: `src/lib.rs` (711 lines, 29 pub fns, 28 extern "C", 28 `# Safety` docs) + `src/generated.rs` (6295 lines, 176 pub fns, 623 unsafe occurrences)
- tests: `tests/parity.rs` (11 tests, 2064 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 28 `# Safety` docs present on extern fns (good) | `lib.rs:85-122` |
| info | 11 tests in tests/parity.rs (2064 lines) — largest test file in slice; 24 records pinned | `tests/parity.rs:1854-2015` |

## Verified good

- 28 `# Safety` docs on extern fns (good)
- Tests pin enumerators, init_heap, from_name, one_time, dimensions, occupy_list, create_one_of, create_and_place, read_ini

## Not run

- `cargo test -p cnc_idata` — not executed (read-only review).
- Harness differential (`cpp/harness/idata_diff.cpp`) — not executed.
