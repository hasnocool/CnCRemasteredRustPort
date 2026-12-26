# Module Review — keyboard_w32_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/keyboard_w32_td/` vs `rust/cnc_keyboard_w32_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/KEYBOARD.CPP — WWKeyboardClass (TD variant, remap, key_num, message_loop)` (753 lines, 3 files)
- rust: `src/lib.rs` (342 lines, 28 pub fns, 28 extern "C", 0 `# Safety` docs) + `src/generated.rs` (623 lines, 46 pub fns, 103 unsafe occurrences)
- tests: `tests/parity.rs` (7 tests, 135 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 28 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 7 tests in tests/parity.rs (135 lines) pin ctor, put/check/get, key_message, mouse_key, down/split/to_ascii, key_num, message_loop | `tests/parity.rs` |

## Verified good

- 7 tests pin ctor/put/check/get/key_message/mouse_key/down/split/to_ascii/key_num/message_loop
- lib.rs:49-342 extern fns mirror keyboard_w32_td.h

## Not run

- `cargo test -p cnc_keyboard_w32_td` — not executed (read-only review).
- Harness differential (`cpp/harness/keyboard_w32_td_diff.cpp`) — not executed.
