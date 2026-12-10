# Remote CI Workflow

Remote CI is defined in `.github/workflows/gate.yml`. It runs the exact
same gate as local development: `bash scripts/ci-local.sh`
(AGENTS.md §4.2, §4.3). Local usage, stages, options, logging, and exit
codes are documented in `docs/development/LOCAL_CI.md`.

## Parity rule

Remote CI must not be the first place ordinary development errors are
discovered. Parity is by construction: the workflow has a single
validation step that invokes `scripts/ci-local.sh`, and contains no
check commands of its own.

**Changing CI requirements means editing `scripts/ci-local.sh` only.**
Do not add, remove, or alter validation steps in the workflow; the
workflow file changes only for triggers, runner/toolchain setup, or
caching.

## Triggers

The workflow runs on:

- `push` to `master` or `main`
- `pull_request` targeting `master` or `main`

## Runner setup

- `ubuntu-latest`, repository checked out with `actions/checkout@v4`.
- Stable Rust installed with `dtolnay/rust-toolchain@stable`,
  including the `rustfmt` and `clippy` components the gate's fmt and
  clippy stages require.
- `actions/cache@v4` caches `~/.cargo/registry`, `~/.cargo/git`, and
  `rust/target`, keyed on the hash of `rust/Cargo.toml` with a
  prefix-only restore fallback.
- One validation step: `bash scripts/ci-local.sh` (default mode, no
  `--full`).

## What remote CI does not run

`--full` stages (release tests, `tools/reproduce_all.sh`,
`cpp/harness/run.sh`) are not run remotely: they need external
prerequisites (`cpp2rust`, `clang++`) that are not part of the standard
runner image. They remain available locally via
`bash scripts/ci-local.sh --full`, where missing prerequisites are a
hard failure rather than a skip.

The gate writes `logs/ci-local.log` inside the runner; the step output
in the GitHub Actions log is the retained record. No secrets are used
or required (`permissions: contents: read`).
