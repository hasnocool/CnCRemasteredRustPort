# Module Review — irandom_w32

Date: 2026-12-20 · Reviewer: CnC Code Reviewer (bot) · Read-only
Scope: `cpp/extracted/irandom_w32/` vs `rust/cnc_irandom_w32/`

## Verdict: sound

## Scope

- cpp: `REDALERT/IRANDOM.CPP — random (irandom, random_byte, get_random_mask, randnumb, srand)` (225 lines, 2 files)
- rust: `src/lib.rs` (103 lines, 7 pub fns, 8 extern "C", 0 `# Safety` docs) + `src/generated.rs` (107 lines, 7 pub fns, 19 unsafe occurrences)
- tests: `tests/parity.rs` (3 tests, 68 lines)

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | 8 `pub extern "C"` fns without `# Safety` docs | `lib.rs` |
| info | 3 tests in tests/parity.rs (68 lines) pin get_random_mask, random sequence, irandom glibc | `tests/parity.rs` |

## Verified good

- 3 tests pin get_random_mask/random sequence/irandom glibc
- lib.rs:46-101 extern fns mirror irandom.h

## Not run

- `cargo test -p cnc_irandom_w32` — not executed (read-only review).
- Harness differential (`cpp/harness/irandom_w32_diff.cpp`) — not executed.
