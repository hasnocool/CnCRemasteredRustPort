# Module Review — ini_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ini_td/` vs `rust/cnc_ini_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/INI.CPP — INIClass (TD variant, cell helpers, fixed, CRC, scenario name, clip, sort, furthest, assign_houses, remove_ai, create_units, WW profile)` (3820 lines, 4 files)
- rust: `src/lib.rs` (1888 lines, 155 pub fns, 175 extern "C", 27 `# Safety` docs) + `src/generated.rs` (4850 lines, 135 pub fns, 574 unsafe occurrences)
- tests: `tests/parity.rs` (13 tests, 311 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 27 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 13 tests in tests/parity.rs (311 lines) pin cell helpers, fixed, CRC, scenario name, clip, sort, furthest, assign_houses, remove_ai, create_units, WW profile, read_missing | `tests/parity.rs` |

## Verified good

- 27 `# Safety` docs on extern fns (good)
- Tests pin 13 scenarios across cell/fixed/CRC/scenario/clip/sort/assign/remove/create/WW/read

## Not run

- `cargo test -p cnc_ini_td` — not executed (read-only review).
- Harness differential (`cpp/harness/ini_td_diff.cpp`) — not executed.
