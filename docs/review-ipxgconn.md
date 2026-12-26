# Module Review — ipxgconn

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ipxgconn/` vs `rust/cnc_ipxgconn/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/IPXGCONN.CPP — IPXGlobalConnClass (constructor, send, receive, ack, get_packet)` (2406 lines, 6 files)
- rust: `src/lib.rs` (1379 lines, 59 pub fns, 66 extern "C", 10 `# Safety` docs) + `src/generated.rs` (2040 lines, 69 pub fns, 213 unsafe occurrences)
- tests: `tests/parity.rs` (22 tests, 424 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 10 `# Safety` docs on extern fns (sparse) | `lib.rs` |
| info | 22 tests in tests/parity.rs (424 lines) pin constructor, send, null destination, send total, receive, ack, get_packet | `tests/parity.rs` |

## Verified good

- 22 tests pin constructor/send/null/send total/receive/ack/get_packet
- lib.rs:189-1379 extern fns mirror ipxgconn.h

## Not run

- `cargo test -p cnc_ipxgconn` — not executed (read-only review).
- Harness differential (`cpp/harness/ipxgconn_diff.cpp`) — not executed.
