# Module Review — ioobj_td

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/ioobj_td/` vs `rust/cnc_ioobj_td/`

## Verdict: mostly sound

## Scope

- cpp: `TIBERIANDAWN/IOOBJ.CPP — object I/O (TD variant, trigger, file)` (3592 lines, 3 files)
- rust: `src/lib.rs` (880 lines, 0 pub fns, 27 extern "C", 0 `# Safety` docs) + `src/generated.rs` (3561 lines, 217 pub fns, 619 unsafe occurrences)
- tests: `tests/parity.rs` (12 tests, 337 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 27 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 12 tests in tests/parity.rs (337 lines) pin object next/trigger, techno, foot, team_member, leaf, building, teamtype, trigger_team, layer, file | `tests/parity.rs` |

## Verified good

- 12 tests pin object kinds and code/decode roundtrip
- lib.rs:157-880 extern fns mirror ioobjstub.h

## Not run

- `cargo test -p cnc_ioobj_td` — not executed (read-only review).
- Harness differential (`cpp/harness/ioobj_td_diff.cpp`) — not executed.
