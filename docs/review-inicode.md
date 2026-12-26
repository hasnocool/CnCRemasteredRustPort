# Module Review — inicode

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/inicode/` vs `rust/cnc_inicode/`

## Verdict: sound

## Scope

- cpp: `REDALERT/INICODE.CPP — scenario digest/conversion (get_scenario_digest, read_scenario_ini_write_inb)` (1022 lines, 3 files)
- rust: `src/lib.rs` (376 lines, 15 pub fns, 15 extern "C", 0 `# Safety` docs) + `src/generated.rs` (2146 lines, 87 pub fns, 276 unsafe occurrences)
- tests: `tests/parity.rs` (6 tests, 231 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 15 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 6 tests in tests/parity.rs (231 lines) pin digest, full conversion, fresh binary, bin length failure | `tests/parity.rs` |

## Verified good

- 6 tests pin digest/conversion/binary paths (good coverage of live logic)
- lib.rs:133-185 record/setter API mirrors inicodestub.h

## Not run

- `cargo test -p cnc_inicode` — not executed (read-only review).
- Harness differential (`cpp/harness/inicode_diff.cpp`) — not executed.
