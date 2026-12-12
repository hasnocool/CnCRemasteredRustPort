#!/usr/bin/env bash
# run_cpp2rust.sh - argv-transparent wrapper around the real cpp2rust binary.
#
# Regen scripts default CPP2RUST to this wrapper:
#   cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
# so a plain regen run goes through here. The wrapper deletes any stale
# output, runs the real binary with arguments unchanged, verifies fresh
# non-empty output, and proves the output parses/formats under rustfmt
# (on a /tmp copy; the real output file is never formatted in place).
#
# Bypass: set CPP2RUST=/path/to/real/cpp2rust (user path) in the
# environment. Regen scripts use ${CPP2RUST:-default}, so an explicit
# CPP2RUST replaces this wrapper entirely and no wrapper checks run.
#
# Override real binary location with CPP2RUST_REAL=/path/to/cpp2rust.
# When CPP2RUST_REAL unset, probe candidates in order; first executable wins.
set -uo pipefail

if [[ -n "${CPP2RUST_REAL:-}" ]]; then
    real="$CPP2RUST_REAL"
    if [[ ! -x "$real" ]]; then
        echo "run_cpp2rust.sh: cpp2rust not found/executable at $real (set CPP2RUST_REAL=...)" >&2
        exit 1
    fi
else
    candidates=(
        "/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust"
        "/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust"
        "$HOME/Projects/Project/cpp2rust/build/cpp2rust/cpp2rust"
    )
    real=""
    for cand in "${candidates[@]}"; do
        if [[ -x "$cand" ]]; then
            real="$cand"
            break
        fi
    done
    if [[ -z "$real" ]]; then
        echo "run_cpp2rust.sh: cpp2rust not found/executable at any candidate:" >&2
        for cand in "${candidates[@]}"; do
            echo "  $cand" >&2
        done
        echo "run_cpp2rust.sh: set CPP2RUST_REAL=... to override" >&2
        exit 1
    fi
fi

# Parse -o OUT (also accepts -oOUT). No -o: pure passthrough.
out=""
prev=""
for arg in "$@"; do
    if [[ "$prev" == "-o" ]]; then
        out="$arg"
    elif [[ "$arg" == -o?* ]]; then
        out="${arg#-o}"
    fi
    prev="$arg"
done

if [[ -z "$out" ]]; then
    "$real" "$@"
    exit $?
fi

rm -f -- "$out"
marker="$(mktemp /tmp/cpp2rust_marker.XXXXXX)" || exit 1
touch -- "$marker"

"$real" "$@"
status=$?
if [[ $status -ne 0 ]]; then
    echo "run_cpp2rust.sh: cpp2rust exited $status" >&2
    rm -f -- "$marker"
    exit $status
fi

if [[ ! -s "$out" ]]; then
    echo "run_cpp2rust.sh: output $out missing or empty after cpp2rust run" >&2
    rm -f -- "$marker"
    exit 1
fi
if [[ "$out" -ot "$marker" ]]; then
    echo "run_cpp2rust.sh: output $out older than run marker (stale?)" >&2
    rm -f -- "$marker"
    exit 1
fi

copy="$(mktemp /tmp/cpp2rust_out.XXXXXX.rs)" || { rm -f -- "$marker"; exit 1; }
cp -- "$out" "$copy"
if ! rustfmt --edition 2021 "$copy"; then
    echo "run_cpp2rust.sh: rustfmt --edition 2021 failed on copy of $out ($copy)" >&2
    rm -f -- "$marker" "$copy"
    exit 1
fi
rm -f -- "$marker" "$copy"
exit 0
