# Module Review — itable

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/itable/` vs `rust/cnc_itable/`

## Verdict: sound

## Scope

- cpp: `REDALERT/ITABLE.CPP — index table (unsigned short entries)` (1444 lines, 1 files)
- rust: `src/lib.rs` (72 lines, 1 pub fns, 2 extern "C", 1 `# Safety` docs) + `src/generated.rs` (202 lines, 3 pub fns, 9 unsafe occurrences)
- tests: `tests/parity.rs` (3 tests, 24 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 1 `# Safety` doc on extern fn (sparse) | `lib.rs` |
| info | 3 tests in tests/parity.rs (24 lines) pin table length, 16-bit entries, out-of-range | `tests/parity.rs` |

## Verified good

- 3 tests pin table length/entries/out-of-range
- lib.rs:52-70 extern fns mirror itable.cpp (no header)

## Not run

- `cargo test -p cnc_itable` — not executed (read-only review).
- Harness differential (`cpp/harness/itable_diff.cpp`) — not executed.
