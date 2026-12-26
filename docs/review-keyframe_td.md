# Module Review — keyframe_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/keyframe_td/` vs `rust/cnc_keyframe_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/KEYFRAME.CPP — keyframe (build_frame, frame readers, buffer constants)` (703 lines, 3 files)
- rust: `src/lib.rs` (256 lines, 17 pub fns, 15 extern "C", 0 `# Safety` docs) + `src/generated.rs` (1210 lines, 50 pub fns, 188 unsafe occurrences)
- tests: `tests/parity.rs` (7 tests, 136 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 15 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 7 tests in tests/parity.rs (136 lines) pin buffer constants, frame count/geometry/palette, build_frame rejects, disable/enable | `tests/parity.rs` |

## Verified good

- 7 tests pin buffer constants/frame readers/build_frame rejects/disable/enable
- lib.rs:72-256 extern fns mirror keyframe.h

## Not run

- `cargo test -p cnc_keyframe_td` — not executed (read-only review).
- Harness differential (`cpp/harness/keyframe_td_diff.cpp`) — not executed.
