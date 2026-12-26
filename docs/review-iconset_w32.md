# Module Review — iconset_w32

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/iconset_w32/` vs `rust/cnc_iconset_w32/`

## Verdict: sound

## Scope

- cpp: `REDALERT/WIN32LIB/ICONSET.CPP — icon set loader (IFF chunks, Alloc/Free)` (609 lines, 3 files)
- rust: `src/lib.rs` (144 lines, 12 pub fns, 12 extern "C", 0 `# Safety` docs) + `src/generated.rs` (681 lines, 34 pub fns, 92 unsafe occurrences)
- tests: `tests/parity.rs` (6 tests, 175 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 12 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 6 tests in tests/parity.rs (175 lines) | `tests/parity.rs` |

## Verified good

- Load_Icon_Set matches ICONSET.CPP structure (IFF chunks, Alloc/Free)
- lib.rs:45-89 wrapper fns mirror cpp declarations

## Not run

- `cargo test -p cnc_iconset_w32` — not executed (read-only review).
- Harness differential (`cpp/harness/iconset_w32_diff.cpp`) — not executed.
