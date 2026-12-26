# Module Review — list_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/list_td/` vs `rust/cnc_list_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/LIST.CPP — ListClass (TD variant, fancy_text_print)` (2069 lines, 4 files)
- rust: `src/lib.rs` (673 lines, 9 pub fns, 81 extern "C", 0 `# Safety` docs) + `src/generated.rs` (2175 lines, 140 pub fns, 399 unsafe occurrences)
- tests: `tests/parity.rs` (4 tests, 186 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 81 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| medium | only 4 tests in tests/parity.rs (186 lines) — thin coverage | `tests/parity.rs` |

## Verified good

- 4 tests pin constructor geometry/add/selection/draw gradient
- lib.rs:160-673 extern fns mirror list.h

## Not run

- `cargo test -p cnc_list_td` — not executed (read-only review).
- Harness differential (`cpp/harness/list_td_diff.cpp`) — not executed.
