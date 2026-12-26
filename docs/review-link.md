# Module Review — link

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/link/` vs `rust/cnc_link/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/LINK.CPP — LinkClass (add, add_head, add_tail, remove, assign, copy, zap)` (504 lines, 3 files)
- rust: `src/lib.rs` (326 lines, 14 pub fns, 13 extern "C", 12 `# Safety` docs) + `src/generated.rs` (138 lines, 16 pub fns, 27 unsafe occurrences)
- tests: `tests/parity.rs` (9 tests, 251 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 12 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 9 tests in tests/parity.rs (251 lines) pin fresh/add/add_tail/add_head/remove/assign/copy/zap/destructor/debug probe | `tests/parity.rs` |

## Verified good

- 12 `# Safety` docs on extern fns (good)
- Tests pin fresh/add/add_tail/add_head/remove/assign/copy/zap/destructor/debug probe

## Not run

- `cargo test -p cnc_link` — not executed (read-only review).
- Harness differential (`cpp/harness/link_diff.cpp`) — not executed.
