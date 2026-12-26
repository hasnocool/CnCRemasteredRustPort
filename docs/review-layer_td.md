# Module Review — layer_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/layer_td/` vs `rust/cnc_layer_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/LAYER.CPP — LayerClass (TD variant)` (464 lines, 4 files)
- rust: `src/lib.rs` (348 lines, 15 pub fns, 16 extern "C", 19 `# Safety` docs) + `src/generated.rs` (304 lines, 18 pub fns, 51 unsafe occurrences)
- tests: `tests/parity.rs` (9 tests, 210 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 19 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 9 tests in tests/parity.rs (210 lines) pin fresh/submit/sorted/equal keys/sort/sort key/growth/init | `tests/parity.rs` |

## Verified good

- 19 `# Safety` docs on extern fns (good)
- Tests pin fresh/submit/sorted/equal keys/sort/sort key/growth/init

## Not run

- `cargo test -p cnc_layer_td` — not executed (read-only review).
- Harness differential (`cpp/harness/layer_td_diff.cpp`) — not executed.
