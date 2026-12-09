#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `FlyClass` translation needs.

``TIBERIANDAWN/FLY.CPP`` is ``FlyClass``: the vector physics a flying object does
every frame. `tools/prepare_fly_td.py` gets it as far as compiling C++ by routing
the umbrella at ``flystub.h``/``flystub.cpp``, which spell the closure the unit's
live code reaches. This post-pass runs on the normalised cpp2rust output and:

1. **asserts the shape and every shipped constant VALUE before rewriting
   anything.** The twin's hazard is that the Red Alert crate's constants and
   behaviour are different, so the assertions name the Tiberian Dawn value and
   fail on a disagreement, with the offending constant's name in the message:

   * every ``MPH_*`` value (``MPH_IMMOBILE=0`` through ``MPH_LIGHT_SPEED=255``),
   * every ``IMPACT_*`` value (0, 1, 2),
   * the shipped edge mask, the literal ``0xC000C000L`` (3221274624) -- the
     Red Alert spelling is ``HIGH_COORD_MASK``, and its shipped value is
     ``0x80008000`` (2147516416); neither is this unit's,
   * ``PIXEL_LEPTON_W``, which is ``ICON_LEPTON_W / ICON_PIXEL_W`` = 256 / 24,
     an integer division that **truncates to 10**, not 256,
   * ``Fixed_To_Cardinal``'s shipped assembly semantics: ``mul``, ``add 0x80``,
     ``test 0xFF000000`` -> ``0xFFFF``, ``shr 8``. This is the Tiberian Dawn
     throttle; the Red Alert copy's ``fixed(speed, 256)`` must not appear;

2. **publishes the state** the wrapper reads: the accumulator and the per-frame
   add;
3. **spells ``div``**, which the translator emitted as a call and not a body
   because the declaration is the standard library's;
4. **routes ``Coord_Move`` onto ``cnc_coord``**, which already migrates
   ``COORD.CPP``'s arithmetic and the shipped ``calcx``/``calcy``. The call is
   the same code, once -- the first cross-crate twin;
5. **narrows the coordinate** to the four bytes the shipped Win32 build carries,
   the same width ``cnc_coord`` asserts.

Usage: patch_fly_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The published state: the accumulator, the per-frame add.
PUBLISHED = ("SpeedAccum", "SpeedAdd")

# The module's own members, every one of which must survive.
FUNCTIONS = ("Physics", "Fly_Speed", "Get_Speed", "Fixed_To_Cardinal_2",
             "Coord_Move_1")

# The shipped Tiberian Dawn constants, name -> value. The Red Alert crate's
# values are identical for the MPH/IMPACT scale (the enums are the same in both
# games) -- the twin's differences are the mask, the throttle and the pixel
# width, which are asserted separately below.
MPH_VALUES = {
    "MPH_IMMOBILE": 0,
    "MPH_VERY_SLOW": 5,
    "MPH_KINDA_SLOW": 6,
    "MPH_SLOW": 8,
    "MPH_SLOW_ISH": 10,
    "MPH_MEDIUM_SLOW": 12,
    "MPH_MEDIUM": 18,
    "MPH_MEDIUM_FAST": 30,
    "MPH_MEDIUM_FASTER": 35,
    "MPH_FAST": 40,
    "MPH_ROCKET": 60,
    "MPH_VERY_FAST": 100,
    "MPH_LIGHT_SPEED": 255,
}
IMPACT_VALUES = {"IMPACT_NONE": 0, "IMPACT_NORMAL": 1, "IMPACT_EDGE": 2}

# `newcoord & 0xC000C000L`. TD's literal; RA's macro is a different bit set.
TD_COORD_MASK = 3221274624            # 0xC000C000
RA_MACRO_MASK = 2147516416            # RA DEFINES.H's 0x80008000
# `PIXEL_LEPTON_W` is `(ICON_LEPTON_W / ICON_PIXEL_W)` = 256 / 24, truncated.
TD_PIXEL_LEPTON_W = 256 // 24

# `div`'s body, transcribed from the shipped semantics. C's `div` is the
# truncated division: the quotient is the integer part and the remainder carries
# the sign of the numerator.
DIV_BODY = '''/// `div`, the shipped division.
///
/// The unit divides the accumulated leptons by the number of pixels in a
/// cell, and the shipped code reaches `div` from `<cstdlib>`. The translator
/// emitted the call and not the body, because the declaration is the standard
/// library's. This is the shipped semantics spelled out: the quotient is the
/// integer part and the remainder carries the numerator's sign, which is what
/// C's `div` is defined to do -- and what a Rust `/` and `%` already do for
/// these operands.
#[derive(Copy, Clone, Default)]
pub struct div_t {
    /// The integer part.
    pub quot: i32,
    /// The remainder, with the numerator's sign.
    pub rem: i32,
}

#[inline]
pub unsafe fn div_0(numer: i32, denom: i32) -> div_t {
    let mut out: div_t = div_t { quot: 0, rem: 0 };
    out.quot = numer.wrapping_div(denom);
    out.rem = numer.wrapping_rem(denom);
    out
}
'''


def assert_value(text: str, kind: str, name: str, value: int) -> None:
    pattern = r"%s_%s\s*:\s*%s\s*=\s*%d\s*;" % (
        kind, re.escape(name), kind, value)
    if not re.search(pattern, text):
        raise SystemExit(
            "patch_fly_td_output: %s is not the shipped Tiberian Dawn value %d"
            % (name, value))


def assert_shape(text: str) -> None:
    if "pub struct FlyClass {" not in text:
        raise SystemExit("patch_fly_td_output: FlyClass is missing")
    for fn in FUNCTIONS:
        if not re.search(r"fn %s\(" % re.escape(fn), text):
            raise SystemExit("patch_fly_td_output: the function `%s` is missing"
                             % fn)

    # Every shipped constant value, before any rewrite touches the file.
    for name, value in MPH_VALUES.items():
        assert_value(text, "MPHType", name, value)
    for name, value in IMPACT_VALUES.items():
        assert_value(text, "ImpactType", name, value)

    # The TD edge mask: the literal, not the RA macro.
    if "(3221274624_i64)" not in text:
        if re.search(r"\b%d\b" % TD_COORD_MASK, text):
            raise SystemExit(
                "patch_fly_td_output: the edge mask is present but not spelled "
                "as the shipped literal 0xC000C000L (%d)" % TD_COORD_MASK)
        raise SystemExit(
            "patch_fly_td_output: the shipped edge mask 0xC000C000L (%d) is "
            "missing -- the Red Alert twin uses HIGH_COORD_MASK, which is not "
            "this unit's constant" % TD_COORD_MASK)
    if "HIGH_COORD_MASK" in text:
        raise SystemExit(
            "patch_fly_td_output: HIGH_COORD_MASK is the Red Alert spelling; "
            "the Tiberian Dawn source masks with 0xC000C000L")
    if str(RA_MACRO_MASK) in text:
        raise SystemExit(
            "patch_fly_td_output: the Red Alert mask %d (0x80008000) is not "
            "the shipped Tiberian Dawn mask %d (0xC000C000)"
            % (RA_MACRO_MASK, TD_COORD_MASK))

    # PIXEL_LEPTON_W truncated: the call must divide by 256/24, i.e. 10.
    if "div_0(actual, ((256) / (24)))" not in text:
        raise SystemExit(
            "patch_fly_td_output: PIXEL_LEPTON_W is not the shipped "
            "ICON_LEPTON_W/ICON_PIXEL_W (256/24 = %d)"
            % TD_PIXEL_LEPTON_W)

    # The TD throttle, statement for statement from MiscAsm.cpp's assembly.
    throttle = (
        ("let mut product: u32 = (base).wrapping_mul(fixed);",
         "the shipped `mul [fixed]`"),
        ("product = (product).wrapping_add((128_u32 as u32));",
         "the shipped `add eax,080h`"),
        ("if (((product) & (4278190080_u32)) != 0) {",
         "the shipped `test eax,0FF000000h`"),
        ("return 65535_u32;", "the shipped `mov eax,0FFFFh`"),
        ("return ((product) >> (8));", "the shipped `shr eax,8`"),
    )
    for needle, what in throttle:
        if needle not in text:
            raise SystemExit(
                "patch_fly_td_output: Fixed_To_Cardinal is missing %s" % what)
    # And the RA throttle must not have been carried over.
    for bad in ("fixed::construct", "PRECISION", "fn fixed"):
        if bad in text:
            raise SystemExit(
                "patch_fly_td_output: the Red Alert `fixed(speed, 256)` "
                "throttle survived (%s); Tiberian Dawn uses Fixed_To_Cardinal"
                % bad)


def publish_state(text: str) -> str:
    for field in PUBLISHED:
        name = "pub struct FlyClass {"
        i = text.index(name)
        j = text.index("\n}\n", i)
        body = text[i:j]
        body = re.sub(r"\n(\s*)(pub\s+)?%s\s*:" % re.escape(field),
                      lambda m: "\n%spub %s:" % (m.group(1), field), body)
        text = text[:i] + body + text[j:]
    for field in PUBLISHED:
        if not re.search(r"\bpub %s\s*:" % re.escape(field), text):
            raise SystemExit("patch_fly_td_output: %s is still private" % field)
    return text


def spell_div(text: str) -> str:
    if "pub unsafe fn div_0(" in text:
        raise SystemExit("patch_fly_td_output: `div` is already spelled")
    anchor = "impl FlyClass {"
    if anchor not in text:
        raise SystemExit("patch_fly_td_output: the FlyClass impl is missing")
    text = text[:text.index(anchor)] + DIV_BODY.strip() + "\n\n" \
        + text[text.index(anchor):]
    if "out.quot = numer.wrapping_div(denom);" not in text:
        raise SystemExit("patch_fly_td_output: `div` did not carry a quotient")
    return text


def route_coord_move(text: str) -> str:
    """Route ``Coord_Move`` onto ``cnc_coord``: the same arithmetic, once."""
    if "cnc_coord_coord_move_3" not in text:
        raise SystemExit("patch_fly_td_output: the Coord_Move call is missing")
    text = text.replace(
        "cnc_coord_coord_move_3((start as i64), (facing as i32), distance)",
        "cnc_coord::coord_move(start, facing as cnc_coord::DirType, distance)")
    if "cnc_coord_coord_move_3" in text:
        raise SystemExit("patch_fly_td_output: the Coord_Move call survived")
    if "cnc_coord::coord_move" not in text:
        raise SystemExit(
            "patch_fly_td_output: Coord_Move was not routed onto cnc_coord")
    return text


# The shipped `COORDINATE` is an `unsigned long` -- four bytes on the game's
# Windows build and eight on this host -- and the stub pins it to `unsigned int`
# so the translation is already four bytes. The mask's 64-bit intermediate is the
# one place the translator widened; narrow it to the shipped width.
COORDINATE_FIXES = (
    ("((newcoord as i64) & (3221274624_i64))",
     "((newcoord) & (3221274624_u32))"),
)


def narrow_coordinate(text: str) -> str:
    for old, new in COORDINATE_FIXES:
        if old not in text:
            raise SystemExit("patch_fly_td_output: %r is missing" % old[:48])
        text = text.replace(old, new)
    if "3221274624_u32" not in text:
        raise SystemExit(
            "patch_fly_td_output: the edge mask did not narrow to the shipped "
            "four-byte coordinate")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = publish_state(text)
    text = spell_div(text)
    text = route_coord_move(text)
    text = narrow_coordinate(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_fly_td_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_fly_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_fly_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
