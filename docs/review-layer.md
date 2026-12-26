# Module Review — layer

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/layer/` vs `rust/cnc_layer/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/LAYER.CPP — LayerClass (submit, sort, sorted_add, growth)` (463 lines, 4 files)
- rust: `src/lib.rs` (319 lines, 14 pub fns, 14 extern "C", 12 `# Safety` docs) + `src/generated.rs` (369 lines, 28 pub fns, 62 unsafe occurrences)
- tests: `tests/parity.rs` (14 tests, 227 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 12 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 14 tests in tests/parity.rs (227 lines) pin default/sized/submit/sort/sorted_add/growth/zero growth/full layer | `tests/parity.rs` |

## Verified good

- 12 `# Safety` docs on extern fns (good)
- Tests pin default/sized/submit/sort/sorted_add/growth/zero growth/full layer

## Not run

- `cargo test -p cnc_layer` — not executed (read-only review).
- Harness differential (`cpp/harness/layer_diff.cpp`) — not executed.
