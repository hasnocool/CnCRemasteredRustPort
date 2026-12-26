# Module Review — ipxconn

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ipxconn/` vs `rust/cnc_ipxconn/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/IPXCONN.CPP — IPXConnClass (constructor, bridge, broadcast, send, winsock, start_listening)` (1320 lines, 4 files)
- rust: `src/lib.rs` (1201 lines, 50 pub fns, 60 extern "C", 18 `# Safety` docs) + `src/generated.rs` (984 lines, 50 pub fns, 173 unsafe occurrences)
- tests: `tests/parity.rs` (17 tests, 446 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 18 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 17 tests in tests/parity.rs (446 lines) pin constructor, null address, configured connection, bridge, broadcast, send, winsock, start_listening | `tests/parity.rs` |

## Verified good

- 18 `# Safety` docs on extern fns (good)
- Tests pin constructor/null/configured/bridge/broadcast/send/winsock/start_listening

## Not run

- `cargo test -p cnc_ipxconn` — not executed (read-only review).
- Harness differential (`cpp/harness/ipxconn_diff.cpp`) — not executed.
