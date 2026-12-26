# Module Review — ipx

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ipx/` vs `rust/cnc_ipx/`

## Verdict: sound

## Scope

- cpp: `REDALERT/IPX.CPP — IPX glue (spx_installed)` (1486 lines, 4 files)
- rust: `src/lib.rs` (72 lines, 1 pub fns, 1 extern "C", 1 `# Safety` docs) + `src/generated.rs` (69 lines, 2 pub fns, 3 unsafe occurrences)
- tests: `tests/parity.rs` (2 tests, 18 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 1 `# Safety` doc on extern fn (sparse) | `lib.rs` |
| info | 2 tests in tests/parity.rs (18 lines) pin spx_not_installed and header layout | `tests/parity.rs` |

## Verified good

- 2 tests pin spx_not_installed and header vocabulary layout
- lib.rs:57-70 single extern fn mirrors ipx.h

## Not run

- `cargo test -p cnc_ipx` — not executed (read-only review).
- Harness differential (`cpp/harness/ipx_diff.cpp`) — not executed.
