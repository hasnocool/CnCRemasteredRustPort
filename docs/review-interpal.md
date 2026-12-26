# Module Review — interpal

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/interpal/` vs `rust/cnc_interpal/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/INTERPAL.CPP — interpolation palette (read/write/create_table/increase_luminance)` (658 lines, 3 files)
- rust: `src/lib.rs` (251 lines, 10 pub fns, 12 extern "C", 12 `# Safety` docs) + `src/generated.rs` (475 lines, 36 pub fns, 81 unsafe occurrences)
- tests: `tests/parity.rs` (7 tests, 201 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 12 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 7 tests in tests/parity.rs (201 lines) pin constants, initial state, read/write, table, luminance, interpolate | `tests/parity.rs` |

## Verified good

- 12 `# Safety` docs on extern fns (good)
- Tests pin constants, initial state, read/write, create_table, increase_luminance, interpolate_2x_scale

## Not run

- `cargo test -p cnc_interpal` — not executed (read-only review).
- Harness differential (`cpp/harness/interpal_diff.cpp`) — not executed.
