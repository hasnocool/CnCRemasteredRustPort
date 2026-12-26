# Module Review — iff_w32_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/iff_w32_td/` vs `rust/cnc_iff_w32_td/`

## Verdict: sound

## Scope

- cpp: `TIBERIANDAWN/WIN32LIB/IFF.CPP — IFF chunk functions (TD variant)` (463 lines, 3 files)
- rust: `src/lib.rs` (153 lines, 11 pub fns, 10 extern "C", 0 `# Safety` docs) + `src/generated.rs` (407 lines, 19 pub fns, 66 unsafe occurrences)
- tests: `tests/parity.rs` (7 tests, 242 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 10 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 7 tests in tests/parity.rs (242 lines) | `tests/parity.rs` |

## Verified good

- TD variant matches RA variant (identical 463-line cpp)
- lib.rs wrappers mirror IFF.H chunk function declarations

## Not run

- `cargo test -p cnc_iff_w32_td` — not executed (read-only review).
- Harness differential (`cpp/harness/iff_w32_td_diff.cpp`) — not executed.
