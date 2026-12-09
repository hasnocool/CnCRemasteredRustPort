#!/usr/bin/env bash
# Re-translate every module and assert the result reproduces the checked-in
# `generated.rs` byte for byte.
#
# This is the contract that keeps the two halves of this repository honest: the
# normaliser and the per-module patch scripts are what a re-translation depends
# on, and cpp2rust's physical layout varies from run to run, so a patch whose
# patterns no longer match shows up here rather than as a surprise in a
# reviewer's diff. Each script's post-steps assert themselves, so a failure here
# names the step that lost.
#
# The checked-in file is restored after each module, so this is a *check*, not a
# regeneration: running it leaves the tree as it found it.
#
# The snapshot is every `rust/cnc_*/src/generated.rs`, not one file per script.
# That is deliberate: `tools/regen_lzo1x.sh` writes **two** of them -- the LZO1X-1
# compressor and the decompressor are one script -- and the earlier spelling,
# which derived one path from the script's name, silently skipped a script whose
# module name was not a crate name and left those two modules outside the
# contract entirely. A contract that covers fewer modules than exist is not a
# contract.
set -uo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
rm -f "$root"/coord.o "$root"/door.o "$root"/fly.o
export PATH="$HOME/.cargo/bin:$PATH"

ok=0
differs=0
failed=0
runs=0
: > /tmp/repro_verified.txt
for script in tools/regen_*.sh; do
    module=$(basename "$script" .sh)
    module=${module#regen_}
    log="/tmp/repro_$module.log"

    # Every checked-in translation this run could touch, snapshotted first.
    mapfile -t inputs < <(find rust/cnc_* -path '*/src/generated.rs' | sort)
    declare -a saved=()
    for f in "${inputs[@]}"; do
        cp "$f" "/tmp/repro_check_$(echo "$f" | tr '/' '_')"
        saved+=("/tmp/repro_check_$(echo "$f" | tr '/' '_')")
    done

    if "./$script" > "$log" 2>&1; then
        # Compare what the script wrote against what was checked in, and mark
        # each file it covered.
        runs=$((runs + 1))
        for i in "${!inputs[@]}"; do
            f="${inputs[$i]}"
            if diff -q "${saved[$i]}" "$f" > /dev/null; then
                echo "$f" >> /tmp/repro_verified.txt
                ok=$((ok + 1))
            else
                differs=$((differs + 1))
                echo "$module: DIFFERS ($(diff "${saved[$i]}" "$f" | grep -c '^[<>]') lines)"
                echo "  $f"
            fi
        done
    else
        failed=$((failed + 1))
        echo "$module: FAILED -- $(grep -E 'Error|error|assert|Traceback|SystemExit' "$log" | tail -1 | cut -c1-100)"
    fi

    # Leave the tree exactly as it was found.
    for i in "${!inputs[@]}"; do
        cp "${saved[$i]}" "${inputs[$i]}"
    done
done

# The coverage check: every checked-in translation must have been laid hands on
# by at least one script. A script skipped because its module name was not a
# crate name is exactly the hole the snapshot-based loop closed.
total=$(find rust/cnc_* -path '*/src/generated.rs' | wc -l)
covered=$(sort -u /tmp/repro_verified.txt | wc -l)
uncovered=$(comm -23 <(find rust/cnc_* -path '*/src/generated.rs' | sort)                       <(sort -u /tmp/repro_verified.txt))
echo "reproduced: $runs scripts, $ok file comparisons in agreement, differs: $differs, failed: $failed"
echo "checked-in translations: $total, covered: $covered"
if [[ $differs -gt 0 || $failed -gt 0 ]]; then
    echo "  see /tmp/repro_<module>.log for the failing module's output" >&2
    exit 1
fi
if [[ -n "$uncovered" ]]; then
    echo "  $covered of $total translations covered -- outside the contract:" >&2
    echo "$uncovered" | sed 's/^/    /' >&2
    exit 1
fi
rm -f "$root"/coord.o "$root"/door.o "$root"/fly.o
echo "all regen scripts reproduce every checked-in generated.rs byte for byte"