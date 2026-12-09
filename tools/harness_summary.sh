#!/usr/bin/env bash
# Count the differential-harness run its caller streams through it, and print
# the line the contracts quote: `==> N of N suites at 0, M checks`.
#
# Why it is a tool of its own: `cpp/harness/run.sh` ends by plumbing its own
# stream through a fifo, and the failure scenario for that script's tail is a
# run that aborted before the tail could execute. Both callers -- the live
# tail and the isolated probe on a captured log -- need the same counting
# rules, so the rules live here, once, and read stdin.
#
# It counts both spellings of the per-suite trailer that the 54 suites print:
# the prefixed form (`all ok: N checks, 0 failures` / `FAILURES: N checks, M
# failures`, used by 32 of them) and the bare form (`N checks, M failures`,
# used by the other 22). Counting only one spelling is the drift this exists
# to prevent -- it reports 32 of 54 and 59,263 checks where the row says 54 of
# 54 and 7,508,353. No harness is modified by this tool.
set -euo pipefail

suites=0
trailers=0
checks=0
failures=0
prefixed=0
bare=0
partial=0

# The two shapes, in one pass. A line is a suite marker, a prefixed trailer, a
# bare trailer, or none of them (the suites' own progress lines, e.g. "  85
# conversion cases  ok", are none of them, and are what makes the shape check
# necessary: they say "checks" without a comma).

while IFS= read -r line || [ -n "$line" ]; do
  case "$line" in
    *'==> running'*)
      suites=$((suites + 1))
      continue
      ;;
  esac

  # The prefixed form: `VERDICT: N checks, M failures`, where VERDICT is
  # `all ok` on a green suite and `FAILURES` on a red one -- the suites'
  # progress lines print their own names, so the verdict is what the shape
  # keys on and the count is what follows it.
  if [[ $line =~ (FAILURES|all ok):[[:space:]]*([0-9]+)[[:space:]]+checks,[[:space:]]*([0-9]+)[[:space:]]+failures[[:space:]]*$ ]]; then
    if [ "${BASH_REMATCH[1]}" = "FAILURES" ]; then
      failures=$((failures + BASH_REMATCH[3]))
    fi
    checks=$((checks + BASH_REMATCH[2]))
    prefixed=$((prefixed + 1))
    continue
  fi

  # The bare form: `N checks, M failures`, with nothing before the count. The
  # suites' progress lines say "N checks" without a comma and are excluded by
  # requiring the comma.
  if [[ $line =~ ^[[:space:]]*([0-9]+)[[:space:]]+checks,[[:space:]]*([0-9]+)[[:space:]]+failures ]]; then
    checks=$((checks + BASH_REMATCH[1]))
    failures=$((failures + BASH_REMATCH[2]))
    bare=$((bare + 1))
    trailers=$((trailers + 1))
    continue
  fi

  # A trailer-shaped line the two forms above did not claim is a spelling this
  # tool does not know: it is counted as partial, and the run fails, rather
  # than being silently dropped from the total.
  if [[ $line =~ checks, ]]; then
    partial=$((partial + 1))
  fi
done

trailers=$((trailers + prefixed))

# The line the contracts quote. It is printed unconditionally: an unreadable
# run has to report what it saw, not a summary that flatters it.
printf '==> %d of %d suites at 0, %d checks\n' \
  "$trailers" "$suites" "$checks"

# One: every suite that ran left its trailer. A dropped trailer is a silent
# under-count -- the 59,263 this exists to avoid -- and a suite whose trailer
# no harness prints any more fails the run instead of vanishing.
if [ "$trailers" -ne "$suites" ]; then
  echo "harness_summary.sh: $trailers trailers but $suites suites ran --" \
       "the total would under-count" >&2
  exit 1
fi
if [ "$partial" -ne 0 ]; then
  echo "harness_summary.sh: $partial trailer-shaped line(s) in a spelling" \
       "this tool does not count" >&2
  exit 1
fi

# Two: `at 0` is the summary of a run with no failures anywhere. The real
# script cannot reach this tool with a failure in its stream -- `set -euo
# pipefail` aborted it at the failing suite -- but a captured or filtered log
# carries no such guarantee, so a nonzero failure count fails here: no path
# prints `at 0` alongside a `FAILURES:` line.
if [ "$failures" -ne 0 ]; then
  echo "harness_summary.sh: $failures failures -- the summary is not a" \
       "green one" >&2
  exit 1
fi

# Not usable as a standalone count without the input, and the input is the
# stream, so silence is the success message other than the line above.