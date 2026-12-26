# Module Review — interpal_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/interpal_td/` vs `rust/cnc_interpal_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/INTERPAL.CPP — interpolation palette (TD variant, interpolate_2x_scale)` (654 lines, 3 files)
- rust: `src/lib.rs` (260 lines, 10 pub fns, 13 extern "C", 12 `# Safety` docs) + `src/generated.rs` (413 lines, 38 pub fns, 83 unsafe occurrences)
- tests: `tests/parity.rs` (7 tests, 198 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 12 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 7 tests in tests/parity.rs (198 lines) pin constants, initial state, read/write, create_table, luminance, interpolate | `tests/parity.rs` |

## Verified good

- 12 `# Safety` docs on extern fns (good)
- Tests pin constants, initial state, read/write, create_table, increase_luminance, interpolate_2x_scale

## Not run

- `cargo test -p cnc_interpal_td` — not executed (read-only review).
- Harness differential (`cpp/harness/interpal_td_diff.cpp`) — not executed.
