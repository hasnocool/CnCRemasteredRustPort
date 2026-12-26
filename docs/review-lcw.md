# Module Review — lcw

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/lcw/` vs `rust/cnc_lcw/`

## Verdict: sound

## Scope

- cpp: `REDALERT/LCW.CPP — LCW decompress (LCW_Uncomp)` (164 lines, 1 files)
- rust: `src/lib.rs` (81 lines, 1 pub fns, 1 extern "C", 1 `# Safety` docs) + `src/generated.rs` (109 lines, 2 pub fns, 2 unsafe occurrences)
- tests: `tests/parity.rs` (6 tests, 130 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 1 `# Safety` doc on extern fn (sparse) | `lib.rs` |
| info | 6 tests in tests/parity.rs (130 lines) pin every opcode, end marker, run alignment, odd run, short copy, forward overlapping | `tests/parity.rs` |

## Verified good

- 6 tests pin opcode/end marker/run alignment/odd run/short copy/forward overlapping
- lib.rs:58-75 extern fn mirrors lcw.cpp

## Not run

- `cargo test -p cnc_lcw` — not executed (read-only review).
- Harness differential (`cpp/harness/lcw_diff.cpp`) — not executed.
