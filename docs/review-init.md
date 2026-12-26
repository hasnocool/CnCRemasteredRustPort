# Module Review — init

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/init/` vs `rust/cnc_init/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/INIT.CPP — obfuscate, CRC, parse_command_line, DVD helpers` (5244 lines, 3 files)
- rust: `src/lib.rs` (325 lines, 19 pub fns, 0 extern "C", 8 `# Safety` docs) + `src/generated.rs` (12496 lines, 592 pub fns, 2221 unsafe occurrences)
- tests: `tests/parity.rs` (1 tests, 30 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 8 `# Safety` docs on extern fns (good) | `lib.rs` |
| medium | single test function `init_parity` (30 lines) — one sequential test, not granular | `tests/parity.rs:7-8` |
| info | 2221 unsafe occurrences in generated.rs (expected) | `generated.rs` |

## Verified good

- 8 `# Safety` docs on extern fns (good)
- Tests pin obfuscate/CRC/parse_command_line/DVD helpers

## Not run

- `cargo test -p cnc_init` — not executed (read-only review).
- Harness differential (`cpp/harness/init_diff.cpp`) — not executed.
