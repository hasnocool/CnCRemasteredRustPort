# Module Review — ioobj

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ioobj/` vs `rust/cnc_ioobj/`

## Verdict: mostly sound

## Scope

- cpp: `REDALERT/IOOBJ.CPP — object I/O (kind dispatch, code/decode, layer, straw/pipe)` (1251 lines, 3 files)
- rust: `src/lib.rs` (566 lines, 0 pub fns, 33 extern "C", 0 `# Safety` docs) + `src/generated.rs` (961 lines, 63 pub fns, 159 unsafe occurrences)
- tests: `tests/parity.rs` (7 tests, 200 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 33 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 7 tests in tests/parity.rs (200 lines) pin object next/codes, foot, techno, bullet, team, triggertype, layer | `tests/parity.rs` |

## Verified good

- 7 tests pin object kinds and code/decode roundtrip
- lib.rs:102-566 extern fns mirror ioobjstub.h

## Not run

- `cargo test -p cnc_ioobj` — not executed (read-only review).
- Harness differential (`cpp/harness/ioobj_diff.cpp`) — not executed.
