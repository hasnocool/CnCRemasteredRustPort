# Module Review — iomap_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/iomap_td/` vs `rust/cnc_iomap_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/IOMAP.CPP — map I/O (TD variant)` (1602 lines, 4 files)
- rust: `src/lib.rs` (767 lines, 26 pub fns, 44 extern "C", 0 `# Safety` docs) + `src/generated.rs` (1002 lines, 48 pub fns, 159 unsafe occurrences)
- tests: `tests/parity.rs` (6 tests, 211 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 44 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 6 tests in tests/parity.rs (211 lines) pin sizes, cell should_save, code/decode, mouse save/load, display cursor | `tests/parity.rs` |

## Verified good

- 6 tests pin layout, cell roundtrip, code/decode, mouse save/load, display cursor
- lib.rs:125-767 extern fns mirror iomapstub.h

## Not run

- `cargo test -p cnc_iomap_td` — not executed (read-only review).
- Harness differential (`cpp/harness/iomap_td_diff.cpp`) — not executed.
