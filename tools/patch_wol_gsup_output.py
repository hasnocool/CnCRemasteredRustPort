#!/usr/bin/env python3
"""Apply the closure-specific fixes the `wol_gsup` translation needs.

`REDALERT/WOL_GSUP.CPP` is 3,499 lines and 3,465 of them are inside
`#ifdef WOLAPI_INTEGRATION`, which the shipped project never defines. Measured,
the live code is the sixteen-line tail:

* `bSpecialAftermathScenario` -- seven literal comparisons with `strcmp`, true on
  a match, false otherwise;
* `ScenarioIndex_From_Filename` -- its body `#if (0)`'d out, so it answers `-1`
  for every filename.

The translation needs one thing, and it is an assertion: cpp2rust emits the
seven literals as C string literals (`c"..."`) and routes `strcmp` onto
`cnc_support::libcshim`'s `cnc_strcmp`. Both are right, so the patch keeps them
and refuses a translation that lost either -- because the literals *are* the
function, and `cnc_strcmp` is what keeps the comparison C-string semantics rather
than a length-first one.

Usage: patch_wol_gsup_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The seven descriptions, exactly as the shipped source spells them. These are
# the function: a wrong or missing one silently excludes a real Aftermath map
# from the special-units rule.
DESCRIPTIONS = (
    "Booby Traps (Mega 8 players)",
    "Central Conflict Extreme (Mega 8 players)",
    "Circles of Death (Mega 8 players)",
    "Holy Grounds (Mega 8 players)",
    "Island Wars Extreme (Mega 8 players)",
    "King of the Hills Extreme (Mega 8 players)",
    "The Hills Have Eyes (Mega 8 players)",
)

FUNCTIONS = ("bSpecialAftermathScenario", "ScenarioIndex_From_Filename")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Both functions, by name rather than by suffix: the suffix moves whenever
    # the closure grows.
    for name in FUNCTIONS:
        if not re.search(r"fn %s_\d+\(" % name, text):
            raise SystemExit(
                "patch_wol_gsup_output: `%s` is missing; the shipped file "
                "defines exactly two live functions" % name)

    # The seven descriptions, each present exactly once and compared with
    # `cnc_strcmp` against zero.
    for description in DESCRIPTIONS:
        literal = 'c"%s"' % description
        if text.count(literal) != 1:
            raise SystemExit(
                "patch_wol_gsup_output: the description %r is not present "
                "exactly once" % description)
    comparisons = text.count("cnc_strcmp(")
    if comparisons != len(DESCRIPTIONS):
        raise SystemExit(
            "patch_wol_gsup_output: %d `cnc_strcmp` calls, but the shipped "
            "function makes %d comparisons"
            % (comparisons, len(DESCRIPTIONS)))
    if text.count("== (0)") != len(DESCRIPTIONS):
        raise SystemExit(
            "patch_wol_gsup_output: a comparison no longer tests for equality")

    # The filename lookup's shipped answer.
    match = re.search(r"fn ScenarioIndex_From_Filename_\d+\([^)]*\)[^{]*"
                      r"\{[^}]*return\s+\(?(-?\d+)\)?", text, re.S)
    if match is None:
        raise SystemExit(
            "patch_wol_gsup_output: the filename lookup's body is missing")
    if int(match.group(1)) != -1:
        raise SystemExit(
            "patch_wol_gsup_output: the filename lookup answers %s, but its "
            "body is `#if (0)`'d out and the shipped answer is -1"
            % match.group(1))

    # `strcmp` must be the shim's, not a bare C name the crate cannot resolve.
    if re.search(r"(?<![\w:])strcmp\s*\(", text):
        raise SystemExit(
            "patch_wol_gsup_output: a bare `strcmp` survived; it has to route "
            "onto `cnc_strcmp`")

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_wol_gsup_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_wol_gsup_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_wol_gsup_output: %d bytes written to %s (both functions, seven "
          "descriptions, the -1 answer)" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
