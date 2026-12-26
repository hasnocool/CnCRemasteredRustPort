# Module Review — lcwpipe

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/lcwpipe/` vs `rust/cnc_lcwpipe/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/LCWPIPE.CPP — LCWPipe (compress/decompress, blocks, chain)` (877 lines, 6 files)
- rust: `src/lib.rs` (339 lines, 9 pub fns, 10 extern "C", 12 `# Safety` docs) + `src/generated.rs` (504 lines, 11 pub fns, 44 unsafe occurrences)
- tests: `tests/parity.rs` (9 tests, 210 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 12 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 9 tests in tests/parity.rs (210 lines) pin unlinked/zero length/whole blocks/decompress/partial trailing/chunked/chain/detach/compress vs decompress | `tests/parity.rs` |

## Verified good

- 12 `# Safety` docs on extern fns (good)
- Tests pin unlinked/zero length/whole blocks/decompress/partial trailing/chunked/chain/detach/compress vs decompress

## Not run

- `cargo test -p cnc_lcwpipe` — not executed (read-only review).
- Harness differential (`cpp/harness/lcwpipe_diff.cpp`) — not executed.
