# Module Review — ipxconn_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ipxconn_td/` vs `rust/cnc_ipxconn_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/IPXCONN.CPP — IPXConnClass (TD variant)` (1118 lines, 4 files)
- rust: `src/lib.rs` (1149 lines, 48 pub fns, 57 extern "C", 17 `# Safety` docs) + `src/generated.rs` (957 lines, 49 pub fns, 170 unsafe occurrences)
- tests: `tests/parity.rs` (18 tests, 471 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 17 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 18 tests in tests/parity.rs (471 lines) pin constructor, null address, configured connection, bridge, broadcast, send, winsock, start_listening | `tests/parity.rs` |

## Verified good

- 17 `# Safety` docs on extern fns (good)
- Tests pin constructor/null/configured/bridge/broadcast/send/winsock/start_listening

## Not run

- `cargo test -p cnc_ipxconn_td` — not executed (read-only review).
- Harness differential (`cpp/harness/ipxconn_td_diff.cpp`) — not executed.
