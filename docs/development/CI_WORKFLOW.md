# CI Workflow

Validation has one definition: `scripts/ci-local.sh`. The same script
runs locally and remotely. Local usage, stages, options, logging, and
exit codes are documented in `docs/development/LOCAL_CI.md`.

## Remote: free-tier GitHub Actions

`.github/workflows/gate.yml` runs `bash scripts/ci-local.sh` on
GitHub Actions free tier, under hard free constraints:

- `runs-on: ubuntu-latest` only (standard GitHub-hosted runner,
  included minutes). No windows/macos runners (multiplier cost), no
  larger or paid runners, no self-hosted runners.
- Concurrency group per ref with `cancel-in-progress: true`, so
  superseded pushes do not burn included minutes.
- `timeout-minutes: 20` at job level.
- No paid features: no artifact uploads, no GHES, no CodeQL advanced.
- `permissions: contents: read`.

Triggers: push and pull_request to `master`/`main`, plus manual
`workflow_dispatch`.

## Local gate is authoritative

The local gate is authoritative and required before push regardless
of remote status:

1. Run `bash scripts/ci-local.sh` locally.
2. Push only on exit 0.

Remote runs are a convenience mirror of the same script, never a
substitute for the local run. A green remote run does not waive the
local gate, and a missing or blocked remote run does not waive it
either.

History: a previous hosted workflow was removed after every run
failed with `startup_failure` (zero jobs started, even for a minimal
workflow and manual dispatch), suspected account billing/spending-limit
block on the private repo. If free quota is exhausted or a spending
limit blocks startup again, remote runs may fail to start; the local
gate still gates.

## Parity rule (single definition)

Parity is by construction: there is exactly one gate definition,
`scripts/ci-local.sh`. The hosted workflow contains no check of its
own; it only installs the toolchain, restores the Cargo cache, and
runs the script. The script contains every validation command.

**Changing CI requirements means editing `scripts/ci-local.sh` only.**
Do not add check steps to `.github/workflows/gate.yml`.

## Full mode

`--full` stages (release tests, `tools/reproduce_all.sh`,
`cpp/harness/run.sh`) run locally via `bash scripts/ci-local.sh --full`,
where missing prerequisites (`cpp2rust`, `clang++`) are a hard failure
rather than a skip. The hosted workflow runs the default gate only.
The gate writes `logs/ci-local.log` at the repository root.
