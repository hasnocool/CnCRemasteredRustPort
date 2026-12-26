# Module Review — ipxmgr_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ipxmgr_td/` vs `rust/cnc_ipxmgr_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/IPXMANAGER.CPP — IPXManagerClass (TD variant)` (2925 lines, 4 files)
- rust: `src/lib.rs` (1359 lines, 18 pub fns, 80 extern "C", 0 `# Safety` docs) + `src/generated.rs` (2069 lines, 84 pub fns, 234 unsafe occurrences)
- tests: `tests/parity.rs` (7 tests, 187 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 80 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 7 tests in tests/parity.rs (187 lines) pin not_installed, installed_init, shipped_constants, internet_session, socket_byte_swap, oldest_send, service_routes | `tests/parity.rs` |

## Verified good

- 7 tests pin not_installed/installed/shipped_constants/internet_session/socket_byte_swap/oldest_send/service_routes
- lib.rs:189-1359 extern fns mirror ipxmgr.h

## Not run

- `cargo test -p cnc_ipxmgr_td` — not executed (read-only review).
- Harness differential (`cpp/harness/ipxmgr_td_diff.cpp`) — not executed.
