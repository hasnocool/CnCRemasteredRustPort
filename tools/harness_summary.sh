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
# It counts every spelling of the per-suite trailer that the 260 suites
# print: the verdict form (`all ok: N checks, 0 failures` / `FAILURES: N
# checks, M failures`), the name form (`<name>_diff: N checks, M failures`;
# also `PASS: ...` and `techno: ...`), the bare form (`N checks, M
# failures`), and `checks=N failures=M`. Counting only the verdict and bare
# spellings is the drift this exists to prevent -- it reports 223 of 260
# suites. No harness is modified by this tool.
set -euo pipefail

suites=0
trailers=0
checks=0
failures=0
prefixed=0
bare=0
partial=0

# The shapes, in one pass. A line is a suite marker, a colon-prefixed
# trailer, a bare trailer, a `checks=` trailer, or none of them (the
# suites' own progress lines, e.g. "  85 conversion cases  ok" and "  123
# chained-pipe checks  ok", are none of them, and are what makes the shape
# check necessary: they say "checks" without a comma or an `=`).

while IFS= read -r line || [ -n "$line" ]; do
  case "$line" in
    *'==> running'*)
      suites=$((suites + 1))
      continue
      ;;
  esac

  # The colon-prefixed form: `PREFIX: N checks, M failures`, where PREFIX is
  # a verdict (`all ok` / `FAILURES` / `FAILED` / `PASS` / `FAIL`), a suite
  # name (`anim_diff`, `techno`), or either printed through `%s:`. The shape
  # keys on the colon plus the anchored `N checks, M failures` tail -- the
  # suites' progress lines print their own names and counts but never that
  # tail, so they cannot match. Failures are added unconditionally: a
  # verdict word is not evidence, the count is.
  if [[ $line =~ ^[[:space:]]*[^:]+:[[:space:]]*([0-9]+)[[:space:]]+checks,[[:space:]]*([0-9]+)[[:space:]]+failures[[:space:]]*$ ]]; then
    checks=$((checks + BASH_REMATCH[1]))
    failures=$((failures + BASH_REMATCH[2]))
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

  # The `checks=` form: `checks=N failures=M` (team), optionally prefixed.
  # Same counting as the bare form; the `=` is what separates it from the
  # progress lines that say "checks" in prose.
  if [[ $line =~ checks[[:space:]]*=[[:space:]]*([0-9]+)[[:space:]]+failures[[:space:]]*=[[:space:]]*([0-9]+)[[:space:]]*$ ]]; then
    checks=$((checks + BASH_REMATCH[1]))
    failures=$((failures + BASH_REMATCH[2]))
    trailers=$((trailers + 1))
    continue
  fi

  # A trailer-shaped line the forms above did not claim is a spelling this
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