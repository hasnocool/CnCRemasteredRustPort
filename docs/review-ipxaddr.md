# Module Review — ipxaddr

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ipxaddr/` vs `rust/cnc_ipxaddr/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/IPXADDR.CPP — IPXAddressClass (broadcast, header, equality, relational)` (650 lines, 3 files)
- rust: `src/lib.rs` (285 lines, 8 pub fns, 15 extern "C", 0 `# Safety` docs) + `src/generated.rs` (419 lines, 15 pub fns, 16 unsafe occurrences)
- tests: `tests/parity.rs` (11 tests, 212 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 15 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 11 tests in tests/parity.rs (212 lines) pin broadcast, real address, header ctor, set/get, equality, relational | `tests/parity.rs` |

## Verified good

- 11 tests pin broadcast/real/header/set/get/equality/relational
- lib.rs:94-285 extern fns mirror ipxaddr.h

## Not run

- `cargo test -p cnc_ipxaddr` — not executed (read-only review).
- Harness differential (`cpp/harness/ipxaddr_diff.cpp`) — not executed.
