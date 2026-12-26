# Module Review — intro_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/intro_td/` vs `rust/cnc_intro_td/`

## Verdict: sound

## Scope

- cpp: `TIBERIANDAWN/INTRO.CPP — Choose_Side (Whom + scen_player, HOUSE_GOOD=0)` (428 lines, 4 files)
- rust: `src/lib.rs` (183 lines, 5 pub fns, 8 extern "C", 8 `# Safety` docs) + `src/generated.rs` (100 lines, 6 pub fns, 18 unsafe occurrences)
- tests: `tests/parity.rs` (9 tests, 172 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 8 `# Safety` docs on extern fns (good) | `lib.rs` |
| info | 9 tests in tests/parity.rs (172 lines) pin HOUSE_GOOD=0 (TD), enum, scen_player, choose_side | `tests/parity.rs` |

## Verified good

- 8 `# Safety` docs on extern fns (good)
- Tests pin HOUSE_GOOD=0 (TD), enum values, scen_player_gdi, choose_side idempotency

## Not run

- `cargo test -p cnc_intro_td` — not executed (read-only review).
- Harness differential (`cpp/harness/intro_td_diff.cpp`) — not executed.
