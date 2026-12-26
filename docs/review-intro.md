# Module Review — intro

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/intro/` vs `rust/cnc_intro/`

## Verdict: sound

## Scope

- cpp: `REDALERT/INTRO.CPP — Choose_Side (Whom global, HOUSE_GOOD=8)` (401 lines, 4 files)
- rust: `src/lib.rs` (162 lines, 3 pub fns, 5 extern "C", 5 `# Safety` docs) + `src/generated.rs` (64 lines, 4 pub fns, 10 unsafe occurrences)
- tests: `tests/parity.rs` (7 tests, 149 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 5 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 7 tests in tests/parity.rs (149 lines) pin HOUSE_GOOD=8, enum, whom, choose_side | `tests/parity.rs` |

## Verified good

- 5 `# Safety` docs on extern fns (good)
- Tests pin HOUSE_GOOD=8 (RA), enum values, whom, choose_side idempotency

## Not run

- `cargo test -p cnc_intro` — not executed (read-only review).
- Harness differential (`cpp/harness/intro_diff.cpp`) — not executed.
