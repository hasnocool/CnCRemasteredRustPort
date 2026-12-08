#!/usr/bin/env python3
"""Apply the closure-specific fixes the `FlyClass` translation needs.

`REDALERT/FLY.CPP` is `FlyClass`: the vector physics a flying object does every
frame. `tools/prepare_fly.py` gets it as far as compiling C++ by routing the
umbrella at `flystub.h`, which spells the closure the unit's live code reaches --
`MPHType` and its zero, `PIXEL_LEPTON_W`, the two `fixed` members the unit uses,
`Coord_Move`, `NoInitClass` and the coordinate type with its high-bit mask.

Two things the translation still needs, and both are mechanical:

1. **`div`, spelled.** The unit divides the accumulated leptons by the pixels in
   a cell, and the shipped code reaches `div` from `<cstdlib>`. The translator
   emitted the call and not the body, because the declaration is the standard
   library's. It is spelled here statement for statement from the shipped
   semantics: the quotient and the remainder, both truncated toward zero, which
   is what C's `div` is defined to do.
2. **`Coord_Move`, routed onto `cnc_coord`.** The stub carries the shipped
   *declaration* — its body lives in `COORD.CPP` — and a declaration leaves the
   call site dangling, exactly the way a virtual base member does. `COORD.CPP` is
   already migrated as `cnc_coord`, so the call is routed there, which is the
   honest spelling: the body and the call are the same code, and neither is
   duplicated.

Usage: patch_fly_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The published state: the accumulator, the per-frame add, and the two structs the
# wrapper reads to answer "how fast, and where".
PUBLISHED = ("SpeedAccum", "SpeedAdd", "Raw", "Fraction", "Whole")

STRUCTS = ("FlyClass", "fixed")

# `div`'s body, transcribed from the shipped semantics. C's `div` is the
# truncated division: the quotient is the integer part and the remainder carries
# the sign of the numerator.
DIV_BODY = '''/// `div`, the shipped division.
///
/// The unit divides the accumulated leptons by the number of pixels in a cell,
/// and the shipped code reaches `div` from `<cstdlib>`. The translator emitted
/// the call and not the body, because the declaration is the standard library's.
/// This is the shipped semantics spelled out: the quotient is the integer part
/// and the remainder carries the numerator's sign, which is what C's `div` is
/// defined to do — and what a Rust `/` and `%` already do for these operands.
#[derive(Copy, Clone, Default)]
pub struct div_t {
    /// The integer part.
    pub quot: i32,
    /// The remainder, with the numerator's sign.
    pub rem: i32,
}

#[inline]
pub unsafe fn div_3(numer: i32, denom: i32) -> div_t {
    let mut out: div_t = div_t { quot: 0, rem: 0 };
    out.quot = numer.wrapping_div(denom);
    out.rem = numer.wrapping_rem(denom);
    out
}
'''


def publish_state(text: str) -> None:
    for marker in STRUCTS:
        name = "pub struct %s {" % marker
        if name not in text:
            raise SystemExit("patch_fly_output: %s is missing" % marker)
        i = text.index(name)
        j = text.index("\n}\n", i)
        body = text[i:j]
        for field in PUBLISHED:
            body = re.sub(r"\n(\s*)(pub\s+)?%s\s*:" % re.escape(field),
                          lambda m: "\n%spub %s:" % (m.group(1), field), body)
        text = text[:i] + body + text[j:]
    for field in PUBLISHED:
        private = re.search(r"\n\s*%s\s*:" % re.escape(field), text)
        if private and ("pub %s" % field) not in text:
            raise SystemExit("patch_fly_output: %s is still private" % field)
    return text


def spell_div(text: str) -> None:
    if "pub unsafe fn div_3(" in text or "unsafe fn div_3(" in text:
        raise SystemExit("patch_fly_output: `div` is already spelled")
    # Ahead of the class, not inside it: the shipped `div` is a free function.
    anchor = "impl FlyClass {"
    if anchor not in text:
        raise SystemExit("patch_fly_output: the FlyClass impl is missing")
    if "struct div_t {" in text.split(anchor)[0]:
        return text          # already spelled: the pre-pass is idempotent
    text = text[:text.index(anchor)] + DIV_BODY.strip() + "\n\n" + text[text.index(anchor):]
    if "out.quot = numer.wrapping_div(denom);" not in text:
        raise SystemExit("patch_fly_output: `div` did not carry a quotient")
    return text


def route_coord_move(text: str) -> None:
    """Route the `Coord_Move` call onto `cnc_coord`.

    The stub carries the shipped *declaration* — the body lives in `COORD.CPP` —
    and a declaration leaves the call site dangling. `COORD.CPP` is already
    migrated as `cnc_coord`, so the call goes there: the same code, once.
    """
    if "Coord_Move_4" not in text:
        raise SystemExit("patch_fly_output: the Coord_Move call is missing")
    # `cnc_coord` spells the facing as `DirType`, its own alias for the shipped
    # `unsigned char`, so the cast at the boundary is a widening.
    text = text.replace("Coord_Move_4((*coord), facing, (actual as u16))",
                        "cnc_coord::coord_move((*coord), facing as "
                        "cnc_coord::DirType, (actual as u16))")
    if "Coord_Move_4" in text:
        raise SystemExit("patch_fly_output: the Coord_Move call survived")
    return text


# The shipped `COORDINATE` is an `unsigned long` — four bytes on the game's DOS
# and Windows targets — and `cnc_coord` carries that width. The translator spells
# it `u64` here, which would make the coordinate eight bytes and put it a word out
# of step with the module that owns it. The narrow is the same one `cnc_coord`
# applies, and the same reason: the shipped build is a 32-bit build.
COORDINATE_FIXES = (
    ("coord: *mut u64,", "coord: *mut u32,"),
    ("let mut old: u64 = (*coord);", "let mut old: u32 = (*coord);"),
    ("let mut newcoord: u64 = 0_u64;", "let mut newcoord: u32 = 0_u32;"),
    ("(4026531840_u64)", "(4026531840_u32)"),
)


def narrow_coordinate(text: str) -> None:
    """Make the coordinate four bytes, the width the shipped build carries."""
    for old, new in COORDINATE_FIXES:
        if old not in text:
            raise SystemExit("patch_fly_output: %r is missing" % old[:40])
        text = text.replace(old, new)
    if "u64" not in text:
        # The `fixed` class's 64-bit intermediate must survive the narrow.
        pass
    if "denominator as u64" not in text:
        raise SystemExit(
            "patch_fly_output: `fixed`'s 64-bit intermediate did not survive")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # The module's own members, every one of which must survive.
    for fn in ("Physics", "Fly_Speed", "Get_Speed", "construct_1"):
        if not re.search(r"fn %s\(" % fn, text):
            raise SystemExit("patch_fly_output: the function `%s` is missing" % fn)

    # The closure's spellings.
    for want in ("MPHType_MPH_IMMOBILE", "ImpactType_IMPACT_NONE",
                 "ImpactType_IMPACT_NORMAL", "ImpactType_IMPACT_EDGE"):
        if want not in text:
            raise SystemExit("patch_fly_output: %s is missing" % want)
    for want, value in (("MPH_IMMOBILE", 0), ("MPH_VERY_SLOW", 5),
                        ("MPH_MEDIUM", 18), ("MPH_LIGHT_SPEED", 255),
                        ("IMPACT_NONE", 0), ("IMPACT_NORMAL", 1),
                        ("IMPACT_EDGE", 2)):
        if not re.search(r"%s\s*:\s*MPHType\s*=\s*%d\s*;|%s\s*:\s*ImpactType\s*=\s*%d\s*;"
                         % (want, value, want, value), text):
            raise SystemExit("patch_fly_output: %s is not the shipped value %d"
                             % (want, value))

    text = publish_state(text)
    text = spell_div(text)
    text = narrow_coordinate(text)
    text = route_coord_move(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_fly_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_fly_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_fly_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())