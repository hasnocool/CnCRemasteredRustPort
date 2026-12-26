# Module Review — key

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/key/` vs `rust/cnc_key/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/KEY.CPP — WWKeyboardClass (ring buffer, put/fetch/check/get, key_message, mouse_message, to_ascii)` (1662 lines, 3 files)
- rust: `src/lib.rs` (283 lines, 14 pub fns, 18 extern "C", 0 `# Safety` docs) + `src/generated.rs` (775 lines, 19 pub fns, 79 unsafe occurrences)
- tests: `tests/parity.rs` (15 tests, 387 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 18 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 15 tests in tests/parity.rs (387 lines) pin ring, room, fifo, clear, key_message, mouse_message, to_ascii, check, get, message_handler | `tests/parity.rs` |

## Verified good

- 15 tests pin ring/room/fifo/clear/key_message/mouse_message/to_ascii/check/get/message_handler
- lib.rs:85-283 extern fns mirror key.h

## Not run

- `cargo test -p cnc_key` — not executed (read-only review).
- Harness differential (`cpp/harness/key_diff.cpp`) — not executed.
