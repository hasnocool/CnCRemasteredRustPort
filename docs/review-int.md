# Module Review — int

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/int/` vs `rust/cnc_int/`

## Verdict: sound

## Scope

- cpp: `REDALERT/INT.CPP — Int class (bignum, error, carry/borrow, remainder digits)` (521 lines, 3 files)
- rust: `src/lib.rs` (194 lines, 10 pub fns, 11 extern "C", 0 `# Safety` docs) + `src/generated.rs` (164 lines, 9 pub fns, 34 unsafe occurrences)
- tests: `tests/parity.rs` (6 tests, 115 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 11 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 6 tests in tests/parity.rs (115 lines) pin bignum, error, carry/borrow, remainder digits | `tests/parity.rs` |

## Verified good

- 6 tests pin bignum/error/carry/borrow/remainder (good coverage)
- lib.rs:66-192 extern fns mirror Int class API

## Not run

- `cargo test -p cnc_int` — not executed (read-only review).
- Harness differential (`cpp/harness/int_diff.cpp`) — not executed.
