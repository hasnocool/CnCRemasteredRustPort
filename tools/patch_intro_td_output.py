#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `Choose_Side` translation needs.

`TIBERIANDAWN/INTRO.CPP` is the fifth `function.h`-blocked unit this repository
migrates, and the first Tiberian Dawn one. Measured: after
`clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file, the unit is 6 live lines
whose only external names are `Whom`, `HOUSE_GOOD`, `ScenPlayer`,
`SCEN_PLAYER_GDI` and the two type spellings. `tools/prepare_intro_td.py` supplies
them and the translation that comes out is the whole module: two assignments.

**This is not the Red Alert unit, and the constants differ.** The Red Alert
`cnc_intro` assigns one global and `HOUSE_GOOD` is 8 there; the Tiberian Dawn one
assigns two and its `HOUSE_GOOD` is 0, because its `HousesType` is a shorter enum
in which `HOUSE_NONE` is the only negative value and `HOUSE_GOOD` immediately
follows it. The patch refuses any translation whose constants disagree, because a
value off by one here would assign a different house and nothing else would
notice -- and one imported from the Red Alert crate would be wrong.

What the translation still needs is small:

1. **Both globals reachable.** They live in `introstub.cpp`, and the
   normaliser's `fix_static_lazy_cells` turns them into `OnceLock`-held statics
   with `_get`/`_get_mut` accessors once that translation unit actually compiles --
   which is the second half of why it exists. (They emitted nothing at all while
   `introstub.cpp` was a single broken line with a literal ``\n`` in it, which
   the first regen caught and the idempotence check then proved fixed.) Both are
   one-byte values, so there is no half-megabyte temporary to worry about, which
   is what separates this from `cnc_bmp8`'s recorder.
2. **Both constants asserted.** `HOUSE_GOOD == 0` and `SCEN_PLAYER_GDI == 0`,
   measured by walking `Defines.H`'s Tiberian Dawn enums. The whole module is
   these two assignments, so the constants *are* the behaviour.

Usage: patch_intro_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The Tiberian Dawn values, measured by walking `Defines.H`'s enums:
# `HOUSE_NONE` is -1 and `HOUSE_GOOD` immediately follows it, so `HOUSE_GOOD` is
# 0 -- *not* the Red Alert 8. `SCEN_PLAYER_NONE` is -1 and `SCEN_PLAYER_GDI`
# immediately follows it, so it is 0 too.
HOUSE_GOOD = 0
SCEN_PLAYER_GDI = 0

def assert_tiberian_dawn_constants(text: str) -> None:
    """Both constants are the Tiberian Dawn values, not the Red Alert ones."""
    good = re.search(r"pub const HousesType_HOUSE_GOOD: HousesType = (-?\d+);", text)
    if good is None:
        raise SystemExit(
            "patch_intro_td_output: `HOUSE_GOOD`'s value is missing")
    if int(good.group(1)) != HOUSE_GOOD:
        raise SystemExit(
            "patch_intro_td_output: `HOUSE_GOOD` is %s, but the Tiberian Dawn "
            "`Defines.H` gives %d -- `HOUSE_NONE` is -1 and `HOUSE_GOOD` "
            "immediately follows it. The Red Alert value of 8 does not belong "
            "here, and the whole module is this one assignment."
            % (good.group(1), HOUSE_GOOD))
    gdi = re.search(
        r"pub const ScenarioPlayerEnum_SCEN_PLAYER_GDI: ScenarioPlayerEnum = (-?\d+);",
        text)
    if gdi is None:
        raise SystemExit(
            "patch_intro_td_output: `SCEN_PLAYER_GDI`'s value is missing")
    if int(gdi.group(1)) != SCEN_PLAYER_GDI:
        raise SystemExit(
            "patch_intro_td_output: `SCEN_PLAYER_GDI` is %s, but the Tiberian Dawn "
            "`Defines.H` gives %d -- `SCEN_PLAYER_NONE` is -1 and "
            "`SCEN_PLAYER_GDI` immediately follows it."
            % (gdi.group(1), SCEN_PLAYER_GDI))


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub type HousesType" not in text:
        raise SystemExit("patch_intro_td_output: the `HousesType` alias is missing")
    if "pub type ScenarioPlayerEnum" not in text:
        raise SystemExit(
            "patch_intro_td_output: the `ScenarioPlayerEnum` alias is missing")
    if "pub unsafe fn Choose_Side" not in text:
        raise SystemExit("patch_intro_td_output: `Choose_Side` is missing")
    # The two globals, on the accessors the normaliser hands them: the module is
    # two assignments to them, so if they are not reachable the translation is
    # not the module.
    for accessor in ("Whom_0_get", "Whom_0_get_mut",
                     "ScenPlayer_1_get", "ScenPlayer_1_get_mut"):
        if not re.search(r"pub unsafe fn %s\(" % accessor, text):
            raise SystemExit(
                "patch_intro_td_output: `%s` is not available, so the module's "
                "two assignments have nowhere to land" % accessor)

    assert_tiberian_dawn_constants(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_intro_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_intro_td_output: %d bytes written to %s (HOUSE_GOOD == %d, "
          "SCEN_PLAYER_GDI == %d)" % (len(text), dest, HOUSE_GOOD,
                                      SCEN_PLAYER_GDI))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())