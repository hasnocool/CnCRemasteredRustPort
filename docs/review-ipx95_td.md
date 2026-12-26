# Module Review — ipx95_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ipx95_td/` vs `rust/cnc_ipx95_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/IPX95.CPP — IPX95 stubs (TD variant)` (376 lines, 4 files)
- rust: `src/lib.rs` (289 lines, 15 pub fns, 17 extern "C", 18 `# Safety` docs) + `src/generated.rs` (58 lines, 16 pub fns, 16 unsafe occurrences)
- tests: `tests/parity.rs` (5 tests, 69 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 18 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 5 tests in tests/parity.rs (69 lines) pin initialise, socket open/close, connection number, sentinels | `tests/parity.rs` |

## Verified good

- 18 `# Safety` docs on extern fns (good)
- Tests pin initialise/socket/connection/sentinel values

## Not run

- `cargo test -p cnc_ipx95_td` — not executed (read-only review).
- Harness differential (`cpp/harness/ipx95_td_diff.cpp`) — not executed.
