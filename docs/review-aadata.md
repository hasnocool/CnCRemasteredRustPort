# Module Review — aadata

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/aadata/` vs `rust/cnc_aadata/`

## Verdict: mostly sound, minor findings

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | Safe `pub extern "C" fn` without `# Safety` docs | `lib.rs:236,241,246,251` (`cnc_adata_init_heap`, `one_time`, `init_theater`, `heap_count`) — no `# Safety` contract; the unsafe ones (`:213,220,258`) also lack `# Safety` |
| low | `pub unsafe fn as_reference` returns raw pointer with no bounds check on `type_` | `lib.rs:74` — caller must guarantee valid index; documented in doc comment but not enforced |
| low | `snapshot` returns `[i64; 71]` — fixed-size array, no bounds check on `obj` | `lib.rs:109` |
| low | 188 `unsafe` occurrences in generated.rs — expected for generated transliteration; not hand-audited | `generated.rs` |
| info | Tests present and meaningful | `tests/parity.rs` (191 lines): 7-record init, heap copy, enum constants, serial mutex locking |

## Verified good

- `src/lib.rs` has proper `# Safety` doc on `as_reference` (line 71-73).
- 7 static aircraft records match `AADATA.CPP:7-23`.
- `init_heap` copies records in enumerator order.
- Tests exercise heap count and constants.

## Duplicate test note

`tests/parity.rs`: `seven_aircraft_types_initialized` and `init_heap_copies_seven_records` are functionally identical (both reset_heap → init_heap → assert count==7). No additional coverage; AGENTS.md §6 flags this pattern.

## Not run

- `cargo test -p cnc_aadata` — ran: 4 passed (3 suites).
- Harness differential (`cpp/harness/aadata_diff.cpp`) — not executed.
