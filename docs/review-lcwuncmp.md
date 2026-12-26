# Module Review — lcwuncmp

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/lcwuncmp/` vs `rust/cnc_lcwuncmp/`

## Verdict: sound

## Scope

- cpp: `REDALERT/LCWUNCMP.CPP — LCW_UNCOMPRESS (decompress)` (164 lines, 1 files)
- rust: `src/lib.rs` (72 lines, 1 pub fns, 1 extern "C", 1 `# Safety` docs) + `src/generated.rs` (103 lines, 2 pub fns, 2 unsafe occurrences)
- tests: `tests/parity.rs` (3 tests, 48 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 1 `# Safety` doc on extern fn (sparse) | `lib.rs` |
| info | 3 tests in tests/parity.rs (48 lines) pin every opcode, end marker, run alignment | `tests/parity.rs` |

## Verified good

- 3 tests pin opcode/end marker/run alignment
- lib.rs:50-66 extern fn mirrors lcwuncmp.cpp

## Not run

- `cargo test -p cnc_lcwuncmp` — not executed (read-only review).
- Harness differential (`cpp/harness/lcwuncmp_diff.cpp`) — not executed.
