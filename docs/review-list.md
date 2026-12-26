# Module Review — list

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/list/` vs `rust/cnc_list/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/LIST.CPP — ListClass (constructor, add, selection, draw)` (2106 lines, 4 files)
- rust: `src/lib.rs` (645 lines, 10 pub fns, 85 extern "C", 0 `# Safety` docs) + `src/generated.rs` (2194 lines, 141 pub fns, 419 unsafe occurrences)
- tests: `tests/parity.rs` (4 tests, 136 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 85 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| medium | only 4 tests in tests/parity.rs (136 lines) — thin coverage | `tests/parity.rs` |

## Verified good

- 4 tests pin constructor geometry/add/selection/draw flags
- lib.rs:106-645 extern fns mirror list.h

## Not run

- `cargo test -p cnc_list` — not executed (read-only review).
- Harness differential (`cpp/harness/list_diff.cpp`) — not executed.
