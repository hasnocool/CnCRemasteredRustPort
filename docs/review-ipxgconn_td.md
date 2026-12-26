# Module Review — ipxgconn_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ipxgconn_td/` vs `rust/cnc_ipxgconn_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/IPXGCONN.CPP — IPXGlobalConnClass (TD variant)` (2051 lines, 6 files)
- rust: `src/lib.rs` (1303 lines, 57 pub fns, 64 extern "C", 10 `# Safety` docs) + `src/generated.rs` (1734 lines, 67 pub fns, 207 unsafe occurrences)
- tests: `tests/parity.rs` (22 tests, 441 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 10 `# Safety` docs on extern fns (sparse) | `lib.rs` |
| info | 22 tests in tests/parity.rs (441 lines) pin constructor, send, null destination, send total, receive, ack, get_packet | `tests/parity.rs` |

## Verified good

- 22 tests pin constructor/send/null/send total/receive/ack/get_packet
- lib.rs:181-1303 extern fns mirror ipxgconn.h

## Not run

- `cargo test -p cnc_ipxgconn_td` — not executed (read-only review).
- Harness differential (`cpp/harness/ipxgconn_td_diff.cpp`) — not executed.
