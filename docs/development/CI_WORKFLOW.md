# CI Workflow

Validation has one definition: `scripts/ci-local.sh`. It is a
local-only gate; no hosted CI runs it. Local usage, stages, options,
logging, and exit codes are documented in
`docs/development/LOCAL_CI.md`.

Hosted GitHub Actions removed: account billing lock prevents job start.

## Local gate

Run the sole gate locally before push, and push only on exit 0:

1. Run `bash scripts/ci-local.sh` locally.
2. Push only on exit 0.

**Changing CI requirements means editing `scripts/ci-local.sh` only.**

## Full mode

`--full` stages (release tests, `tools/reproduce_all.sh`,
`cpp/harness/run.sh`) run locally via `bash scripts/ci-local.sh --full`,
where missing prerequisites (`cpp2rust`, `clang++`) are a hard failure
rather than a skip. The gate writes `logs/ci-local.log` at the
repository root.
