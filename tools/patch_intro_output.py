#!/usr/bin/env python3
"""Apply the closure-specific fixes the `Choose_Side` translation needs.

`REDALERT/INTRO.CPP` is the fourth `function.h`-blocked unit this repository
migrates, and the one with the smallest closure the recipe has found. Measured:
after `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file the unit is 4 live
lines whose only external names are `Whom`, `HOUSE_GOOD` and the `HousesType`
spelling. `tools/prepare_intro.py` supplies the two symbols -- `HousesType` from
`DEFINES.H` verbatim, `Whom` from `EXTERNS.H`'s `extern` -- and the translation
that comes out is the whole module: the enum, the global, and the one assignment.

What the translation still needs is small, and most of it is a single assertion.

1. **`HOUSE_GOOD` is 8, and the patch refuses anything else.** It is measured by
   walking the enum -- `HOUSE_NONE` is `-1` and the eight enumerators before
   `HOUSE_GOOD` are therefore `0` through `7` -- and the entire module is that one
   assignment, so a wrong value makes it assign the wrong house. The whole of
   `Choose_Side` is `Whom = HOUSE_GOOD`; there is nothing else to get wrong, which
   makes this the one module where the constant *is* the behaviour.
2. **`Whom` is published to the wrapper.** The normaliser emits the static and
   its two accessors as `pub` already, but the check is run anyway, because the
   wrapper reads the global and the harness compares it.
3. **Nothing else to route.** There is no `libc` spelling in this closure and no
   buffer to free -- the module assigns to a global and returns.

Usage: patch_intro_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `HOUSE_GOOD`'s measured value: `HOUSE_NONE` is -1, and the eight enumerators
# before it are 0..7.
HOUSE_GOOD = 8


def assert_house_good(text: str) -> None:
    """`HOUSE_GOOD` is 8 -- measured by walking `Defines.H`'s `HousesType`."""
    match = re.search(r"pub const HousesType_HOUSE_GOOD: HousesType = (-?\d+);",
                      text)
    if match is None:
        raise SystemExit(
            "patch_intro_output: `HOUSE_GOOD`'s value is missing from the "
            "translation, so the module's one assignment cannot be checked")
    value = int(match.group(1))
    if value != HOUSE_GOOD:
        raise SystemExit(
            "patch_intro_output: `HOUSE_GOOD` is %d, but walking `Defines.H`'s "
            "`HousesType` gives %d -- `HOUSE_NONE` is -1 and the eight enumerators "
            "before it are 0 through 7. The whole module is this one assignment, "
            "so a wrong value assigns the wrong house." % (value, HOUSE_GOOD))


def assert_whom_is_reachable(text: str) -> None:
    """`Whom` and both its accessors are visible to the wrapper."""
    for name in ("Whom_0_get", "Whom_0_get_mut"):
        if not re.search(r"pub unsafe fn %s\(" % name, text):
            raise SystemExit(
                "patch_intro_output: `%s` is not public, so the wrapper cannot "
                "read the game's \"which side am I\" global" % name)
    if "Choose_Side" not in text:
        raise SystemExit(
            "patch_intro_output: `Choose_Side` is missing from the translation")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub type HousesType" not in text:
        raise SystemExit("patch_intro_output: the `HousesType` alias is missing")
    if "pub unsafe fn Choose_Side" not in text:
        raise SystemExit("patch_intro_output: `Choose_Side` is missing")

    assert_house_good(text)
    assert_whom_is_reachable(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_intro_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_intro_output: %d bytes written to %s (HOUSE_GOOD == %d)"
          % (len(text), dest, HOUSE_GOOD))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())