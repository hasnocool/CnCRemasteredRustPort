# Module Review — init_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/init_td/` vs `rust/cnc_init_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/INIT.CPP — obfuscate, CRC, parse_command_line, DVD helpers (TD variant)` (4820 lines, 3 files)
- rust: `src/lib.rs` (364 lines, 17 pub fns, 1 extern "C", 7 `# Safety` docs) + `src/generated.rs` (13404 lines, 681 pub fns, 2488 unsafe occurrences)
- tests: `tests/parity.rs` (1 tests, 30 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 7 `# Safety` docs on extern fns (good) | `lib.rs` |
| medium | single test function `init_parity` (30 lines) — one sequential test, not granular | `tests/parity.rs:7-8` |
| info | 2488 unsafe occurrences in generated.rs (expected) | `generated.rs` |

## Verified good

- 7 `# Safety` docs on extern fns (good)
- Tests pin obfuscate/CRC/parse_command_line/DVD helpers

## Not run

- `cargo test -p cnc_init_td` — not executed (read-only review).
- Harness differential (`cpp/harness/init_td_diff.cpp`) — not executed.
