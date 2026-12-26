# Module Review — hsv

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/hsv/` vs `rust/cnc_hsv/`

## Verdict: sound

## Scope

- cpp: `REDALERT/HSV.CPP + RGB.CPP — HSVClass/RGBClass conversion` (843 lines, 6 files)
- rust: `src/lib.rs` (185 lines, 15 pub fns, 3 extern "C", 3 `# Safety` docs) + `src/generated.rs` (385 lines, 29 pub fns, 62 unsafe occurrences)
- tests: `tests/parity.rs` (6 tests, 130 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| info | Adjust/Difference exist in generated.rs but are not exposed in lib.rs public API (only to_rgb/set/components) | `generated.rs:26,41` |
| info | 6 tests in tests/parity.rs (130 lines) pin RGB conversion table, grey, primaries | `tests/parity.rs` |

## Verified good

- HSVClass::Set routes through cnc_palette::set_index (documented in lib.rs)
- 3 `# Safety` docs present on extern fns

## Not run

- `cargo test -p cnc_hsv` — not executed (read-only review).
- Harness differential (`cpp/harness/hsv_diff.cpp`) — not executed.
