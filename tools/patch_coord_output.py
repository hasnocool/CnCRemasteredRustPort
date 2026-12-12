#!/usr/bin/env python3
"""Apply the closure-specific fixes the coordinate translation needs.

`REDALERT/COORD.CPP` is the coordinate system. `tools/prepare_coord.py` gets it
as far as compiling C++ by routing the umbrella at `coordstub.h` -- which spells
the composite unions and inline accessors the unit actually reaches -- **and
re-spelling the two functions that were recorded as un-portable MSVC inline
assembly**: `calcx` and `calcy` are the shipped instruction sequence, every
step a 16-bit integer operation, and the extraction carries the original
instructions above the integer expression they became.

What the translation still needs is small:

1. **The stub's own spellings, published.** The wrapper reaches the composite
   unions' fields, `TargetClass`'s conversion, `TRect`'s four edges and the
   facing constants, so they have to be `pub`.
2. **`c_char` spelled.** The one `libc` spelling the translation carries is the
   function-local `char const *` tables cpp2rust mistook for something else;
   it routes onto `cnc_support::libcshim`, the way the other crates do.
3. **Nothing to flatten and nothing to restore.** Unlike `cnc_door`, this
   closure has no base classes and no dropped constructors: the composites are
   plain unions, `TRect`'s members are public, and every function is a free
   function rather than a member.

Usage: patch_coord_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The unions' fields and the stub's own spellings, published so the wrapper can
# reach them. The names are the shipped ones, from `DEFINES.H`, `INLINE.H`,
# `ABSTRACT.H`, `RECT.H`, `DISPLAY.H` and `CONST.CPP`.
PUBLISHED = (
    # LEPTON_COMPOSITE
    "Raw", "Lepton", "Cell",
    # COORD_COMPOSITE
    "Coord",
    # CELL_COMPOSITE
    # (X and Y are above)
    # TargetClass
    "Value",
    # TRect
    "X", "Y", "Width", "Height",
)

STRUCTS = (
    "LEPTON_COMPOSITE", "COORD_COMPOSITE", "CELL_COMPOSITE",
    "TargetClass", "TRect_unsigned_short_",
)


def publish_state(text: str) -> None:
    """Assert the unions' fields and the stub's own spellings are reachable.

    Unlike `cnc_door`'s closure, cpp2rust emits these as `pub` already -- the
    composites are plain `union`s with public fields and `TRect`'s members are
    public. The one exception is `TargetClass`'s single member, which is private
    in the shipped header (`private: COORDINATE Value;`) and stays private: the
    closure reaches it through `As_Coord`, the shipped conversion, which is a
    method rather than a field read.
    """
    for marker in ("pub union LEPTON_COMPOSITE", "pub union COORD_COMPOSITE",
                   "pub union CELL_COMPOSITE", "pub struct TargetClass",
                   "pub struct TRect_unsigned_short_"):
        if marker not in text:
            raise SystemExit("patch_coord_output: %s is missing" % marker)
    for field in PUBLISHED:
        if field == "Value":
            continue          # see the note above
        private = re.search(r"\n\s*%s\s*:" % re.escape(field), text)
        if private and ("pub %s" % field) not in text:
            raise SystemExit("patch_coord_output: %s is still private" % field)
    return text


HELPERS = '''
// cpp2rust flattens `COORDINATE` to `u32` and `CELL` to `i16`, but the shipped
// code spells both as *unions* -- `COORD_COMPOSITE` and `CELL_COMPOSITE` -- and
// reads their `Sub` fields directly. These two are the interpretive step the
// flattening dropped: they rebuild the union the shipped parameter already was,
// so every read below is the shipped read.
#[inline]
unsafe fn coord_bits(coord: u32) -> COORD_COMPOSITE {
    let mut u: COORD_COMPOSITE = <COORD_COMPOSITE>::default();
    u.Coord = coord;
    u
}

#[inline]
unsafe fn cell_bits(cell: i16) -> CELL_COMPOSITE {
    let mut u: CELL_COMPOSITE = <CELL_COMPOSITE>::default();
    u.Cell = cell;
    u
}
'''


def flatten_composites(text: str) -> None:
    """Re-bind the composite unions the flattening dropped.

    The shipped `COORDINATE` and `CELL` are `typedef`s of unions, and the module
    reads their `Sub` fields through them. cpp2rust spells the typedefs as plain
    integers, which leaves every such read reading a field of a `u32` or an
    `i16`. The sites are few -- eight coordinate reads and four cell reads -- so
    they are rewritten through the two helpers above, and the helper is the only
    thing the translation loses.
    """
    if "unsafe fn coord_bits(" in text:
        return text          # already flattened: the pre-pass is idempotent
    anchor = "pub unsafe fn Coord_X_"
    if anchor not in text:
        raise SystemExit("patch_coord_output: Coord_X is missing")
    text = text[:text.index(anchor)] + HELPERS.strip() + "\n\n" + text[text.index(anchor):]
    before = text
    text = text.replace("(coord).Sub.", "coord_bits(coord).Sub.")
    text = text.replace("(cell1).Sub.", "cell_bits(cell1).Sub.")
    text = text.replace("(cell2).Sub.", "cell_bits(cell2).Sub.")
    if text == before:
        raise SystemExit("patch_coord_output: no composite read was rewritten")
    # `coord_bits(coord).Sub.` *contains* `(coord).Sub.` as a substring, so the
    # check is that every occurrence is a rewritten one rather than that none
    # survives.
    for name, helper in (("coord", "coord_bits(coord)"),
                         ("cell1", "cell_bits(cell1)"),
                         ("cell2", "cell_bits(cell2)")):
        if text.count("(" + name + ").Sub.") != text.count(helper + ".Sub."):
            raise SystemExit(
                "patch_coord_output: an unrewritten `.Sub.` read on `%s` survived"
                % name)
    return text







def fix_layout(text: str) -> None:
    """Assert the packed coordinate and cell are the shipped widths.

    The shipped `COORDINATE` is an `unsigned long` -- four bytes on the game's
    DOS and Windows targets -- holding two 16-bit leptons, and `CELL` is a
    `signed short` holding two 7-bit bitfield offsets. The `cnc_long.py` pin
    step in `regen_coord.sh` now spells `unsigned long` as `u32` before
    cpp2rust runs, so the raw translation already carries the shipped width;
    this pass asserts that shape so a pin regression fails here rather than
    as a wrong coordinate in the game.

    The cell bitfields themselves are no longer packed here: they are lowered
    by `normalize_cpp2rust.py --bitfields` from the manifest
    `prepare_coord.py` scans out of the stub headers (`CELL_COMPOSITE::Sub`
    -> one `u16` word, X in bits 0..6, Y in bits 7..13, with
    `get_X`/`set_X`/`get_Y`/`set_Y` accessors). This pass asserts that shape
    so a manifest or pass regression fails here rather than as a wrong
    coordinate in the game.
    """
    if "pub Coord: u32," not in text:
        raise SystemExit("patch_coord_output: 'pub Coord: u32,' is missing")
    if "pub Bits: u16," not in text:
        raise SystemExit(
            "patch_coord_output: anon_2 packed Bits: u16 word is missing "
            "(normalize --bitfields did not run?)")
    for acc in ("get_X", "set_X", "get_Y", "set_Y"):
        if "fn %s(" % acc not in text:
            raise SystemExit(
                "patch_coord_output: bitfield accessor %s is missing" % acc)
    # `c.Sub.X.Raw` and `c.Sub.Y.Raw` are the lepton composite's own fields and
    # are not bitfields, so the check is for the *cell* bitfield writes and reads
    # only.
    if re.search(r"\.Sub\.(?:X|Y)\b(?!\.)", text):
        raise SystemExit(
            "patch_coord_output: a byte-view bitfield read survived")
    if re.search(r"\bu64\b", text):
        raise SystemExit("patch_coord_output: a `u64` survived the pin step")
    for name, want in (("COORD_COMPOSITE", 4), ("CELL_COMPOSITE", 2),
                       ("LEPTON_COMPOSITE", 2), ("anon_1", 4), ("anon_2", 2)):
        if not re.search(r"pub (?:struct|union) %s \{" % name, text):
            raise SystemExit("patch_coord_output: %s is missing" % name)
    # Assert the widths in the translation itself, so a change shows up here
    # rather than as a wrong coordinate in the game.
    assertion = (
        "\n\n/// The packed widths, asserted: a coordinate is four bytes (a pair\n"
        "/// of 16-bit leptons) and a cell is two (a pair of 7-bit offsets),\n"
        "/// which is what the shipped DOS and Windows targets spell.\n"
        "const _: () = {\n"
        "    assert!(std::mem::size_of::<COORD_COMPOSITE>() == 4);\n"
        "    assert!(std::mem::size_of::<CELL_COMPOSITE>() == 2);\n"
        "    assert!(std::mem::size_of::<LEPTON_COMPOSITE>() == 2);\n"
        "    assert!(std::mem::size_of::<anon_1>() == 4);\n"
        "    assert!(std::mem::size_of::<anon_2>() == 2);\n"
        "};\n")
    if "size_of::<COORD_COMPOSITE>" not in text:
        text = text + assertion
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # The module's own functions, every one of which must survive. Matched by
    # name rather than by cpp2rust's numeric suffix, which shifts whenever the
    # stub grows.
    for fn in ("Coord_Cell", "Distance", "Coord_Spillage_List",
               "Coord_Move", "Coord_Scatter", "calcx", "calcy",
               "Move_Point", "Normal_Move_Point"):
        if not re.search(r"fn %s_\d+\(" % fn, text):
            raise SystemExit("patch_coord_output: the function `%s` is missing" % fn)
    # The two `Distance` overloads are distinct spellings.
    if len(re.findall(r"fn Distance_\d+\(", text)) != 2:
        raise SystemExit(
            "patch_coord_output: `Distance` should carry two overloads")
    if len(re.findall(r"fn Coord_Spillage_List_\d+\(", text)) != 2:
        raise SystemExit(
            "patch_coord_output: `Coord_Spillage_List` should carry two overloads")

    # The re-spelled asm has to carry both the multiply and the zero-extension.
    for fn in ("calcx", "calcy"):
        m = re.search(r"fn %s_\d+\(" % fn, text)
        if not m:
            raise SystemExit("patch_coord_output: `%s` is missing" % fn)
        i = m.start()
        body = text[i:text.index("\n}\n", i)]
        if "wrapping_mul" not in body:
            raise SystemExit("patch_coord_output: %s lost the 16-bit multiply" % fn)
        if "& (65535" not in body or "return (result)" not in body:
            raise SystemExit(
                "patch_coord_output: %s lost a truncation or its return" % fn)

    # The eight facing values and the ten `DIR_*` spellings the unit's
    # neighbours compare with `==`.
    for want in ("DIR_MIN", "DIR_N", "DIR_NE", "DIR_E", "DIR_SE", "DIR_S",
                 "DIR_SW", "DIR_W", "DIR_NW", "DIR_MAX", "FACING_COUNT"):
        if not re.search(r"anon_\d+_%s\b" % want, text):
            raise SystemExit("patch_coord_output: %s is missing" % want)
    for want, value in (("DIR_N", 0), ("DIR_NE", 32), ("DIR_E", 64),
                        ("DIR_SE", 96), ("DIR_S", 128), ("DIR_SW", 160),
                        ("DIR_W", 192), ("DIR_NW", 224), ("DIR_MAX", 255),
                        ("FACING_COUNT", 8)):
        if not re.search(r"anon_\d+_%s\s*:\s*anon_\d+\s*=\s*%d\s*;" % (want, value),
                         text):
            raise SystemExit(
                "patch_coord_output: %s is not the shipped value %d" % (want, value))

    text = publish_state(text)
    text = flatten_composites(text)
    text = fix_layout(text)

    # The one libc spelling routes onto the shim.
    if re.search(r"\blibc::", text):
        text = re.sub(r"\blibc::", "libcshim::", text)
        if re.search(r"\blibc::", text):
            raise SystemExit("patch_coord_output: a libc spelling survived")
        if "use crate::libcshim" not in text:
            text = text.replace("include!(\"generated.rs\")",
                                "include!(\"generated.rs\")", 1)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_coord_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_coord_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())