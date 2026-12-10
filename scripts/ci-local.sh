#!/usr/bin/env bash
# ci-local.sh -- central local CI gate (AGENTS.md section 4, 5.2, 14.3, 14.6).
#
# Remote CI (.github/workflows/ci.yml) runs this same script, so local and
# remote validation cannot diverge: change the checks here, not in the
# workflow. See docs/development/LOCAL_CI.md and
# docs/development/CI_WORKFLOW.md.
#
# The script never modifies source files: formatting is check-only, and the
# external stages (reproduce, C++ harness) run only under --full.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
MANIFEST="${REPO_ROOT}/rust/Cargo.toml"
LOG_DIR="${REPO_ROOT}/logs"
LOG_FILE="${LOG_DIR}/ci-local.log"

VERBOSE=0
FULL=0
APPEND_LOG=0

START_ALL=""
FAILED_STAGE=""
PASSED=()
WARNED=()
SKIPPED=()

print_usage() {
    printf '%s\n' \
        "Usage: bash scripts/ci-local.sh [OPTIONS]" \
        "" \
        "Central local CI gate (AGENTS.md section 4). Remote CI runs this same" \
        "script; see docs/development/LOCAL_CI.md and docs/development/CI_WORKFLOW.md." \
        "The script works from any current directory and always uses the rust/" \
        "workspace manifest. It never modifies source files." \
        "" \
        "Options:" \
        "  --help, -h       Show this help and exit 0." \
        "  --verbose, -v    Enable shell tracing (set -x)." \
        "  --full           Also run release tests, tools/reproduce_all.sh, and" \
        "                   cpp/harness/run.sh. Missing prerequisites (cpp2rust," \
        "                   clang++) are a hard failure in --full mode, not a skip." \
        "  --append-log     Append to logs/ci-local.log instead of overwriting it." \
        "" \
        "Stages (mandatory stages stop the pipeline on first failure):" \
        "  1. git diff --check and git diff --cached --check" \
        "  2. cargo fmt --manifest-path rust/Cargo.toml --all -- --check" \
        "  3. cargo check --manifest-path rust/Cargo.toml --workspace --all-targets" \
        "  4. cargo test --manifest-path rust/Cargo.toml --workspace --tests" \
        "  5. cargo build --manifest-path rust/Cargo.toml --release" \
        "  6. cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets" \
        "     (warn-only in v1: failures print a warning and the run continues)" \
        "  --full adds, in order:" \
        "  7. cargo test --manifest-path rust/Cargo.toml --release --workspace --tests" \
        "  8. bash tools/reproduce_all.sh        (requires cpp2rust in PATH)" \
        "  9. bash cpp/harness/run.sh            (requires clang++ in PATH)" \
        "" \
        "Explicitly skipped (printed, never silent):" \
        "  - Dependency audit: path dependencies only, no committed lockfile." \
        "  - Documentation validation: no doc validation tooling configured." \
        "" \
        "Logging: output is tee'd to logs/ci-local.log, overwritten each run" \
        "unless --append-log is given (AGENTS.md section 5.2)." \
        "" \
        "Exit codes: 0 = all mandatory stages passed; 1 = preflight or mandatory" \
        "stage failure (including missing --full prerequisites); 2 = usage error."
}

parse_args() {
    while (( $# > 0 )); do
        case "$1" in
            --help|-h)
                print_usage
                exit 0
                ;;
            --verbose|-v)
                VERBOSE=1
                ;;
            --full)
                FULL=1
                ;;
            --append-log)
                APPEND_LOG=1
                ;;
            *)
                echo "[ERROR] Unknown argument: $1" >&2
                print_usage >&2
                exit 2
                ;;
        esac
        shift
    done
}

print_summary() {
    local result="$1"
    local end dur
    end="$(date +%s)"
    dur=$(( end - ${START_ALL:-$end} ))
    echo "======================================================================"
    echo "[INFO] CI SUMMARY: ${result}"
    if [[ -n "${FAILED_STAGE}" ]]; then
        echo "[ERROR] Failed stage: ${FAILED_STAGE}"
    fi
    echo "[INFO] Passed stages (${#PASSED[@]}):"
    if (( ${#PASSED[@]} == 0 )); then
        echo "  - none"
    else
        printf '  - %s\n' "${PASSED[@]}"
    fi
    echo "[INFO] Warned stages (${#WARNED[@]}):"
    if (( ${#WARNED[@]} == 0 )); then
        echo "  - none"
    else
        printf '  - %s\n' "${WARNED[@]}"
    fi
    echo "[INFO] Skipped checks (${#SKIPPED[@]}):"
    if (( ${#SKIPPED[@]} == 0 )); then
        echo "  - none"
    else
        printf '  - %s\n' "${SKIPPED[@]}"
    fi
    echo "[INFO] Total duration: ${dur}s"
    echo "[INFO] Log file: ${LOG_FILE}"
    echo "======================================================================"
}

fail_now() {
    local stage="$1"
    local message="$2"
    FAILED_STAGE="${stage}"
    echo "[ERROR] ${message}"
    print_summary "FAILURE"
    exit 1
}

run_mandatory() {
    local name="$1"
    shift
    local start end
    start="$(date +%s)"
    echo "======================================================================"
    echo "[INFO] STAGE: ${name}"
    echo "[INFO] CMD: $*"
    echo "======================================================================"
    if "$@"; then
        end="$(date +%s)"
        PASSED+=("${name} ($(( end - start ))s)")
        echo "[INFO] PASSED: ${name} ($(( end - start ))s)"
    else
        end="$(date +%s)"
        fail_now "${name}" "Stage failed: ${name} ($(( end - start ))s). Stopping pipeline (mandatory stage)."
    fi
}

stage_git_diff_check() {
    echo "[INFO] CMD: git diff --check"
    git diff --check || return 1
    echo "[INFO] CMD: git diff --cached --check"
    git diff --cached --check || return 1
}

run_clippy_warn_only() {
    local name="clippy (warn-only)"
    local start end
    start="$(date +%s)"
    echo "======================================================================"
    echo "[INFO] STAGE: ${name}"
    echo "[INFO] CMD: cargo clippy --manifest-path ${MANIFEST} --workspace --all-targets"
    echo "======================================================================"
    if cargo clippy --manifest-path "${MANIFEST}" --workspace --all-targets; then
        end="$(date +%s)"
        PASSED+=("${name} ($(( end - start ))s)")
        echo "[INFO] PASSED: ${name} ($(( end - start ))s)"
    else
        end="$(date +%s)"
        WARNED+=("${name} ($(( end - start ))s) exited nonzero; warn-only in v1")
        echo "[WARN] clippy exited nonzero (${name}, $(( end - start ))s). Warn-only in v1: translated code is not lint-clean yet. Continuing; see docs/development/LOCAL_CI.md for the tightening path."
    fi
}

preflight() {
    local missing=0
    local tool
    for tool in git cargo rustc; do
        if ! command -v "${tool}" >/dev/null 2>&1; then
            echo "[ERROR] Required tool missing from PATH: ${tool}"
            missing=1
        fi
    done
    if (( missing )); then
        fail_now "preflight" "Preflight failed: missing required tool(s) listed above (git, cargo, rustc are required)."
    fi
    echo "[INFO] git:    $(git --version)"
    echo "[INFO] cargo:  $(cargo --version)"
    echo "[INFO] rustc:  $(rustc --version)"
    if ! git -C "${REPO_ROOT}" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
        fail_now "preflight" "Preflight failed: ${REPO_ROOT} is not inside a git work tree; the git diff --check stage requires a repository."
    fi
    if [[ ! -f "${MANIFEST}" ]]; then
        fail_now "preflight" "Preflight failed: workspace manifest not found: ${MANIFEST}"
    fi
}

print_explicit_skips() {
    echo "[SKIP] Dependency audit: workspace uses path dependencies only and no lockfile is committed, so cargo audit is not run."
    echo "[SKIP] Documentation validation: no documentation validation tooling is configured, so doc validation is not run."
    SKIPPED+=("dependency audit (path deps only, no committed lockfile)")
    SKIPPED+=("documentation validation (no tooling configured)")
}

run_full_stages() {
    run_mandatory "cargo test --release (full)" \
        cargo test --manifest-path "${MANIFEST}" --release --workspace --tests

    if [[ ! -x "${REPO_ROOT}/tools/reproduce_all.sh" ]]; then
        fail_now "reproduce_all (full)" "--full prerequisite missing: ${REPO_ROOT}/tools/reproduce_all.sh not found or not executable."
    fi
    if ! command -v cpp2rust >/dev/null 2>&1; then
        fail_now "reproduce_all (full)" "--full prerequisite missing: cpp2rust not found in PATH (required by tools/reproduce_all.sh)."
    fi
    run_mandatory "reproduce_all (full)" bash "${REPO_ROOT}/tools/reproduce_all.sh"

    if [[ ! -x "${REPO_ROOT}/cpp/harness/run.sh" ]]; then
        fail_now "cpp harness (full)" "--full prerequisite missing: ${REPO_ROOT}/cpp/harness/run.sh not found or not executable."
    fi
    if ! command -v clang++ >/dev/null 2>&1; then
        fail_now "cpp harness (full)" "--full prerequisite missing: clang++ not found in PATH (required by cpp/harness/run.sh)."
    fi
    run_mandatory "cpp harness (full)" bash "${REPO_ROOT}/cpp/harness/run.sh"
}

main() {
    if (( VERBOSE )); then
        set -x
    fi
    cd "${REPO_ROOT}"
    START_ALL="$(date +%s)"
    echo "======================================================================"
    echo "[INFO] ci-local.sh starting"
    echo "[INFO] Repository root: ${REPO_ROOT}"
    echo "[INFO] Workspace manifest: ${MANIFEST}"
    echo "[INFO] Mode: full=${FULL} verbose=${VERBOSE} append_log=${APPEND_LOG}"
    echo "[INFO] Log file: ${LOG_FILE}"
    echo "======================================================================"

    preflight
    print_explicit_skips

    run_mandatory "git diff --check" stage_git_diff_check
    run_mandatory "fmt --check" cargo fmt --manifest-path "${MANIFEST}" --all -- --check
    run_mandatory "cargo check" cargo check --manifest-path "${MANIFEST}" --workspace --all-targets
    run_mandatory "cargo test" cargo test --manifest-path "${MANIFEST}" --workspace --tests
    run_mandatory "cargo build --release" cargo build --manifest-path "${MANIFEST}" --release
    run_clippy_warn_only

    if (( FULL )); then
        run_full_stages
    fi

    print_summary "SUCCESS"
    return 0
}

parse_args "$@"

mkdir -p "${LOG_DIR}"

set +e
if (( APPEND_LOG )); then
    main | tee -a "${LOG_FILE}"
    status=${PIPESTATUS[0]}
else
    main | tee "${LOG_FILE}"
    status=${PIPESTATUS[0]}
fi
set -e

exit "${status}"
