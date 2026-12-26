# Module Review — iconset_w32_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/iconset_w32_td/` vs `rust/cnc_iconset_w32_td/`

## Verdict: sound

## Scope

- cpp: `TIBERIANDAWN/WIN32LIB/ICONSET.CPP — icon set loader (TD variant)` (607 lines, 3 files)
- rust: `src/lib.rs` (144 lines, 12 pub fns, 12 extern "C", 0 `# Safety` docs) + `src/generated.rs` (679 lines, 34 pub fns, 92 unsafe occurrences)
- tests: `tests/parity.rs` (6 tests, 179 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 12 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 6 tests in tests/parity.rs (179 lines) | `tests/parity.rs` |

## Verified good

- TD variant matches RA variant structure (iconset.cpp identical logic)
- lib.rs:45-89 wrapper fns mirror cpp declarations

## Not run

- `cargo test -p cnc_iconset_w32_td` — not executed (read-only review).
- Harness differential (`cpp/harness/iconset_w32_td_diff.cpp`) — not executed.
