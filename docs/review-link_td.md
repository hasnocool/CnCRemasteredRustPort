# Module Review — link_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/link_td/` vs `rust/cnc_link_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/LINK.CPP — LinkClass (TD variant)` (511 lines, 3 files)
- rust: `src/lib.rs` (360 lines, 16 pub fns, 13 extern "C", 12 `# Safety` docs) + `src/generated.rs` (132 lines, 16 pub fns, 31 unsafe occurrences)
- tests: `tests/parity.rs` (9 tests, 272 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 12 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 9 tests in tests/parity.rs (272 lines) pin fresh/add/add_tail/add_head/remove/assign/copy/zap/destructor/const scans | `tests/parity.rs` |

## Verified good

- 12 `# Safety` docs on extern fns (good)
- Tests pin fresh/add/add_tail/add_head/remove/assign/copy/zap/destructor/const scans

## Not run

- `cargo test -p cnc_link_td` — not executed (read-only review).
- Harness differential (`cpp/harness/link_td_diff.cpp`) — not executed.
