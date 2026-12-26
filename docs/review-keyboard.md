# Module Review — keyboard

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/keyboard/` vs `rust/cnc_keyboard/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/KEYBOARD.CPP — WWKeyboardClass (clear, message_handler)` (1360 lines, 3 files)
- rust: `src/lib.rs` (299 lines, 2 pub fns, 17 extern "C", 0 `# Safety` docs) + `src/generated.rs` (931 lines, 19 pub fns, 117 unsafe occurrences)
- tests: `tests/parity.rs` (8 tests, 167 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 17 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 8 tests in tests/parity.rs (167 lines) pin class identity, clear, message_handler, mouse, unknown message, dead twin | `tests/parity.rs` |

## Verified good

- 8 tests pin class identity/clear/message_handler/mouse/unknown/dead twin
- lib.rs:81-299 extern fns mirror keyboard.h

## Not run

- `cargo test -p cnc_keyboard` — not executed (read-only review).
- Harness differential (`cpp/harness/keyboard_diff.cpp`) — not executed.
