# Module Review — lcwstraw

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/lcwstraw/` vs `rust/cnc_lcwstraw/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/LCWSTRAW.CPP — LCWStraw (compress/decompress, blocks, chain)` (717 lines, 6 files)
- rust: `src/lib.rs` (287 lines, 7 pub fns, 7 extern "C", 8 `# Safety` docs) + `src/generated.rs` (386 lines, 9 pub fns, 25 unsafe occurrences)
- tests: `tests/parity.rs` (6 tests, 118 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 8 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 6 tests in tests/parity.rs (118 lines) pin unlinked/zero length/compress/decompress/detach/exhausted source | `tests/parity.rs` |

## Verified good

- 8 `# Safety` docs on extern fns (good)
- Tests pin unlinked/zero length/compress/decompress/detach/exhausted source

## Not run

- `cargo test -p cnc_lcwstraw` — not executed (read-only review).
- Harness differential (`cpp/harness/lcwstraw_diff.cpp`) — not executed.
