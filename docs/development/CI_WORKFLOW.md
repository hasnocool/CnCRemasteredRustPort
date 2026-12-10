# Local CI Workflow

Validation is local-only. There is no hosted CI runner and no second
definition of the gate. `scripts/ci-local.sh` is the sole, authoritative
gate (AGENTS.md §4.2, §4.3); local usage, stages, options, logging, and
exit codes are documented in `docs/development/LOCAL_CI.md`.

Hosted CI was dropped after its runs failed with `startup_failure`
(blocked billing).

## Workflow before push

1. Run `bash scripts/ci-local.sh` locally.
2. Push only on exit 0.

## Parity rule (single definition)

Parity is by construction: there is exactly one gate definition,
`scripts/ci-local.sh`, and no duplicate hosted definition to diverge
from it. The script contains every validation command.

**Changing CI requirements means editing `scripts/ci-local.sh` only.**
Do not recreate a hosted workflow definition for the same checks.

## Full mode

`--full` stages (release tests, `tools/reproduce_all.sh`,
`cpp/harness/run.sh`) run locally via `bash scripts/ci-local.sh --full`,
where missing prerequisites (`cpp2rust`, `clang++`) are a hard failure
rather than a skip. The gate writes `logs/ci-local.log` at the
repository root.
