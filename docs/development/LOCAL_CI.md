# Local CI

`scripts/ci-local.sh` is the central local validation gate for this
repository (AGENTS.md §4, §5.2, §14.3, §14.6). Remote CI runs the same
script (`.github/workflows/ci.yml`), so local and remote validation
cannot diverge. See `docs/development/CI_WORKFLOW.md`.

The script resolves the repository root from its own location, so it
works from any current directory. It always uses the workspace manifest
at `rust/Cargo.toml` (the stray root-level `Cargo.toml` is gitignored
scratch and is never used). It never modifies source files: formatting
is check-only, and the external stages run only under `--full`.

## Usage

```bash
bash scripts/ci-local.sh [--help] [--verbose] [--full] [--append-log]
```

Options may be combined in any order. An unknown argument prints usage
to stderr and exits nonzero.

| Option | Effect |
|---|---|
| `--help`, `-h` | Print usage and exit 0. |
| `--verbose`, `-v` | Enable shell tracing (`set -x`) for the whole run. |
| `--full` | Also run the release tests, `tools/reproduce_all.sh`, and `cpp/harness/run.sh`. Missing `--full` prerequisites (`cpp2rust`, `clang++`) are a hard failure (exit 1), not a skip. |
| `--append-log` | Append to `logs/ci-local.log` instead of overwriting it. |

## Stages

Mandatory stages stop the pipeline on the first failure. Every stage
prints a banner with its exact command and its elapsed time.

| # | Stage | Command |
|---|---|---|
| 1 | whitespace check | `git diff --check` and `git diff --cached --check` |
| 2 | formatting | `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` |
| 3 | compilation | `cargo check --manifest-path rust/Cargo.toml --workspace --all-targets` |
| 4 | tests | `cargo test --manifest-path rust/Cargo.toml --workspace --tests` |
| 5 | release build | `cargo build --manifest-path rust/Cargo.toml --release` |
| 6 | lint (warn-only) | `cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets` |

With `--full`, three more mandatory stages run after stage 6, in order:

| # | Stage | Command | Requires |
|---|---|---|---|
| 7 | release tests | `cargo test --manifest-path rust/Cargo.toml --release --workspace --tests` | — |
| 8 | reproduce check | `bash tools/reproduce_all.sh` | `cpp2rust` in `PATH`; script present and executable |
| 9 | C++ harness | `bash cpp/harness/run.sh` | `clang++` in `PATH`; script present and executable |

## Explicitly skipped checks

Skips are always printed (never silent, AGENTS.md §4.1) and listed in
the final summary:

- **Dependency audit** — skipped because the workspace uses path
  dependencies only and no lockfile is committed, so `cargo audit` has
  nothing to audit.
- **Documentation validation** — skipped because no documentation
  validation tooling is configured.

## Prerequisites

- `git`, `cargo`, `rustc` in `PATH`. Preflight prints their versions
  and fails explicitly (exit 1) if any is missing, if the repository
  root is not inside a git work tree, or if `rust/Cargo.toml` is
  missing.
- `--full` additionally requires `cpp2rust` and `clang++` in `PATH`
  (see stages 8–9 above).

## Logging

All output is tee'd to `logs/ci-local.log` at the repository root. Per
AGENTS.md §5.2 the log is overwritten at the start of every run; pass
`--append-log` to preserve previous runs. The final summary prints
passed, warned, and skipped stages, total duration, and the log path.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | All mandatory stages passed. |
| 1 | Preflight failure, mandatory stage failure, or missing `--full` prerequisite. |
| 2 | Usage error (unknown argument). |

## Clippy: warn-only in v1, and the tightening path

Stage 6 runs clippy but never fails the gate: a nonzero clippy exit
prints a `[WARN]` line, is recorded under warned stages in the summary,
and the run continues. Rationale: the translated code is not yet
lint-clean (many crates carry `#[allow(clippy::all)]`), so a fatal
clippy stage would fail every run without adding signal.

Tightening path: once clippy passes cleanly on the workspace, make
stage 6 mandatory by adding `-- -D warnings` to the clippy command in
`scripts/ci-local.sh` and moving it into the mandatory stage list
above. The same edit-only-the-script rule applies (see
`CI_WORKFLOW.md`). Likewise, when registry dependencies and a
committed lockfile are introduced, add `cargo audit` as a mandatory
stage and remove the dependency-audit skip line.

## Current baseline

At introduction, `cargo fmt -- --check` already fails across the
workspace: the translated code is not rustfmt-clean (tens of thousands
of diff lines). The gate therefore stops at stage 2 on the current
tree. This is deliberate — fmt is mandatory per AGENTS.md §4 — and the
tree needs a separate formatting pass before the full gate can go
green. Do not weaken stage 2 to make the gate pass; fix the tree.
