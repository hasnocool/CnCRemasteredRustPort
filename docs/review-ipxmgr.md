# Module Review — ipxmgr

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ipxmgr/` vs `rust/cnc_ipxmgr/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/IPXMANAGER.CPP — IPXManagerClass (installed, init, connections, internet session, socket byte swap, oldest_send, service)` (3022 lines, 4 files)
- rust: `src/lib.rs` (1329 lines, 16 pub fns, 78 extern "C", 0 `# Safety` docs) + `src/generated.rs` (2040 lines, 84 pub fns, 230 unsafe occurrences)
- tests: `tests/parity.rs` (6 tests, 175 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 78 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 6 tests in tests/parity.rs (175 lines) pin not_installed, installed_init, internet_session, socket_byte_swap, oldest_send, service_routes | `tests/parity.rs` |

## Verified good

- 6 tests pin not_installed/installed/internet_session/socket_byte_swap/oldest_send/service_routes
- lib.rs:187-1329 extern fns mirror ipxmgr.h

## Not run

- `cargo test -p cnc_ipxmgr` — not executed (read-only review).
- Harness differential (`cpp/harness/ipxmgr_diff.cpp`) — not executed.
