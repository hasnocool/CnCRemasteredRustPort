# Module Review — iff_w32

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/iff_w32/` vs `rust/cnc_iff_w32/`

## Verdict: sound

## Scope

- cpp: `REDALERT/WIN32LIB/IFF.CPP — IFF chunk functions (Open_Iff_File, Get_Iff_Chunk_Size, Read_Iff_Chunk, Write_Iff_Chunk)` (463 lines, 3 files)
- rust: `src/lib.rs` (153 lines, 11 pub fns, 10 extern "C", 0 `# Safety` docs) + `src/generated.rs` (407 lines, 19 pub fns, 66 unsafe occurrences)
- tests: `tests/parity.rs` (7 tests, 242 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 10 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 7 tests in tests/parity.rs (242 lines) | `tests/parity.rs` |

## Verified good

- lib.rs wrappers mirror IFF.H chunk function declarations
- Make_Id/Open_Iff_File/Read_Iff_Chunk semantics match IFF.CPP

## Not run

- `cargo test -p cnc_iff_w32` — not executed (read-only review).
- Harness differential (`cpp/harness/iff_w32_diff.cpp`) — not executed.
