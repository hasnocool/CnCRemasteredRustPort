# Module Review — ini

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ini/` vs `rust/cnc_ini/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/INI.CPP — INIClass (sections, entries, value types, round-trip, clear, read_line)` (9996 lines, 41 files)
- rust: `src/lib.rs` (937 lines, 35 pub fns, 18 extern "C", 24 `# Safety` docs) + `src/generated.rs` (3440 lines, 192 pub fns, 564 unsafe occurrences)
- tests: `tests/parity.rs` (12 tests, 196 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 24 `# Safety` docs on extern fns (good) | `lib.rs:145-505` |
| info | 12 tests in tests/parity.rs (196 lines) pin sections, entries, value types, round-trip | `tests/parity.rs` |

## Verified good

- 24 `# Safety` docs on extern fns (good)
- Tests pin sections/entries, value types, presence, round-trip, clear, comments, sink end-of-stream, vertical tab, bytes not UTF8

## Not run

- `cargo test -p cnc_ini` — not executed (read-only review).
- Harness differential (`cpp/harness/ini_diff.cpp`) — not executed.
