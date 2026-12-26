# Module Review — ipx95_ra

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ipx95_ra/` vs `rust/cnc_ipx95_ra/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/IPX95.CPP (RA variant) — IPX95 stubs (initialise, socket, connection, broadcast, DLL, windowsnt)` (371 lines, 3 files)
- rust: `src/lib.rs` (323 lines, 18 pub fns, 20 extern "C", 21 `# Safety` docs) + `src/generated.rs` (101 lines, 20 pub fns, 26 unsafe occurrences)
- tests: `tests/parity.rs` (10 tests, 165 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 21 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 10 tests in tests/parity.rs (165 lines) pin initialise, api stubs, socket, connection, dll, windowsnt, sentinels | `tests/parity.rs` |

## Verified good

- 21 `# Safety` docs on extern fns (good)
- Tests pin initialise/api stubs/socket/connection/dll/windowsnt/sentinels

## Not run

- `cargo test -p cnc_ipx95_ra` — not executed (read-only review).
- Harness differential (`cpp/harness/ipx95_ra_diff.cpp`) — not executed.
