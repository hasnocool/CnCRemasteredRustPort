# Module Review — ipx_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ipx_td/` vs `rust/cnc_ipx_td/`

## Verdict: sound

## Scope

- cpp: `TIBERIANDAWN/IPX.CPP — IPX glue (spx_installed, initialise)` (1418 lines, 5 files)
- rust: `src/lib.rs` (115 lines, 4 pub fns, 4 extern "C", 4 `# Safety` docs) + `src/generated.rs` (156 lines, 10 pub fns, 24 unsafe occurrences)
- tests: `tests/parity.rs` (2 tests, 25 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 4 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 2 tests in tests/parity.rs (25 lines) pin spx_forwards_initialise_result and header layout | `tests/parity.rs` |

## Verified good

- 4 `# Safety` docs on extern fns (good)
- Tests pin spx_forwards_initialise_result and header vocabulary layout

## Not run

- `cargo test -p cnc_ipx_td` — not executed (read-only review).
- Harness differential (`cpp/harness/ipx_td_diff.cpp`) — not executed.
