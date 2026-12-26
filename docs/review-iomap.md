# Module Review — iomap

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/iomap/` vs `rust/cnc_iomap/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/IOMAP.CPP — map I/O (cell should_save, code/decode, mouse save/load, display cursor)` (871 lines, 4 files)
- rust: `src/lib.rs` (640 lines, 20 pub fns, 40 extern "C", 0 `# Safety` docs) + `src/generated.rs` (704 lines, 25 pub fns, 93 unsafe occurrences)
- tests: `tests/parity.rs` (6 tests, 208 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 40 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 6 tests in tests/parity.rs (208 lines) pin sizes, cell should_save, code/decode, mouse save/load, display cursor | `tests/parity.rs` |

## Verified good

- 6 tests pin layout, cell roundtrip, code/decode, mouse save/load, display cursor
- lib.rs:267-640 extern fns mirror iomapstub.h

## Not run

- `cargo test -p cnc_iomap` — not executed (read-only review).
- Harness differential (`cpp/harness/iomap_diff.cpp`) — not executed.
