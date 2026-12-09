#!/usr/bin/env python3
"""Assert the shape and every shipped constant of the ``coord_td`` translation.

``TIBERIANDAWN/COORD.CPP`` is the coordinate system: the spillage list for an
object size, moving a point by a facing and a distance, moving a coordinate the
same way, and scattering one at random. The translated file is small and the
closure is plain data, so there is nothing to flatten, re-bind or widen here --
the Red Alert twin needed all three, and inheriting any of them would be wrong
for this unit. What this post-pass *does* is the thing the plan demands of this
twin in particular: **it asserts the Tiberian Dawn constants.**

The hazard is real and it is why ``cnc_intro_td`` exists as its own crate: a
constant carried over from Red Alert assigns a different house, a different
scenario slot, or -- here -- a different map width. The Tiberian Dawn map is
**64x64** cells and Red Alert's is 128x128, so a spillage list built against the
Red Alert width returns ``-128`` where the shipped one returns ``-64``, and a
first reading of either crate's source gets it wrong. The values asserted:

* ``MAP_CELL_W`` / ``MAP_CELL_H`` = 64, which the translator inlined into the
  spillage tables as ``(1) << (6)`` and its multiples;
* ``DIR_MAX`` = 254 (Red Alert's is 255);
* ``REFRESH_EOL`` = 32767, ``ICON_PIXEL_W``/``H`` = 24, ``FACING_COUNT`` = 8;
* the whole ``DirType`` enum, including the harvester specials
  ``DIR_SW_X1``/``DIR_SW_X2``;
* ``Fixed_To_Cardinal``'s overflow test and ``calcx``/``calcy``'s 16-bit
  truncation, which is where the zero-extended answer comes from;
* the ``Pixel2Lepton[24]`` table's first and last entries.

Any disagreement exits non-zero and *names the constant*, so the failure probe
(inject a wrong value into the stub, re-run the regen) proves the assertion
rather than merely proving the build.

Usage: patch_coord_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The one overload of `Coord_Spillage_List` and the other four functions, with
# the exact signatures the extraction produces. The numeric suffix is
# cpp2rust's; it shifts only if the closure stub grows, and this is the
# assertion that catches that.
SIGNATURES = (
    ("XY_Coord", r"pub unsafe fn XY_Coord_(\d+)\(mut x: i32, mut y: i32\) -> u32"),
    ("Coord_X", r"pub unsafe fn Coord_X_(\d+)\(mut coord: u32\) -> i32"),
    ("Coord_Y", r"pub unsafe fn Coord_Y_(\d+)\(mut coord: u32\) -> i32"),
    ("Coord_XLepton", r"pub unsafe fn Coord_XLepton_(\d+)\(mut coord: u32\) -> i16"),
    ("Coord_YLepton", r"pub unsafe fn Coord_YLepton_(\d+)\(mut coord: u32\) -> i16"),
    ("Coord_Snap", r"pub unsafe fn Coord_Snap_(\d+)\(mut coord: u32\) -> u32"),
    ("Fixed_To_Cardinal",
     r"pub unsafe fn Fixed_To_Cardinal_(\d+)\(mut base: u32, mut fixed: u32\) -> u32"),
    ("Coord_Spillage_List",
     r"pub unsafe fn Coord_Spillage_List_(\d+)\(mut coord: u32, mut maxsize: i32\)"
     r" -> \*const i16"),
    ("Coord_Move",
     r"pub unsafe fn Coord_Move_(\d+)\(mut start: u32, mut dir: DirType,"
     r" mut distance: u16\) -> u32"),
    ("Coord_Scatter",
     r"pub unsafe fn Coord_Scatter_(\d+)\(mut coord: u32, mut distance: u32,"
     r" mut lock: bool\) -> u32"),
    ("calcx", r"pub unsafe fn calcx_(\d+)\(mut param1: i16, mut distance: i16\) -> i32"),
    ("calcy", r"pub unsafe fn calcy_(\d+)\(mut param1: i16, mut distance: i16\) -> i32"),
    ("Move_Point",
     r"pub unsafe fn Move_Point_(\d+)\(mut x: \*mut i16, mut y: \*mut i16,"
     r" mut dir: DirType, mut distance: u16\)"),
)

# The Red Alert twin's members and closure. None of them may appear here: a
# translation that picked up `Normal_Move_Point`, `Coord_Cell`, `Distance` or
# the composites is the wrong unit, and it would still compile.
NOT_THIS_UNIT = ("Normal_Move_Point", "Coord_Cell", "fn Distance_",
                 "COORD_COMPOSITE", "CELL_COMPOSITE", "LEPTON_COMPOSITE",
                 "TargetClass", "TRect", "As_Coord")

# Every `DirType` enumerator, with the shipped Tiberian Dawn value. Spelled as
# the translator emits it, `DirType_DIR_MAX: DirType = 254;`.
DIR_VALUES = (
    ("DIR_MIN", 0), ("DIR_N", 0), ("DIR_NE", 32), ("DIR_E", 64),
    ("DIR_SE", 96), ("DIR_S", 128), ("DIR_SW", 160),
    ("DIR_SW_X1", 152), ("DIR_SW_X2", 144), ("DIR_W", 192),
    ("DIR_NW", 224), ("DIR_MAX", 254),
)


def require(text: str, needle: str, message: str) -> None:
    if needle not in text:
        raise SystemExit("patch_coord_td_output: " + message)


def require_constant(text: str, name: str, value: int, kind: str = "DirType") -> None:
    pattern = (r"%s_%s\s*:\s*%s\s*=\s*%d\s*;"
               % (kind, re.escape(name), kind, value))
    if not re.search(pattern, text):
        raise SystemExit(
            "patch_coord_td_output: %s is not the shipped Tiberian Dawn value %d "
            "(the Red Alert twin's value is wrong here)" % (name, value))


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # --- shape: every function, exactly one spillage overload -------------
    for name, pattern in SIGNATURES:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_coord_td_output: the function `%s` is missing or its "
                "shipped signature changed" % name)
    if len(re.findall(r"fn Coord_Spillage_List_\d+\(", text)) != 1:
        raise SystemExit(
            "patch_coord_td_output: the Tiberian Dawn file has one "
            "Coord_Spillage_List overload, not two")
    for name in NOT_THIS_UNIT:
        if name in text:
            raise SystemExit(
                "patch_coord_td_output: `%s` belongs to the Red Alert twin, not "
                "this unit" % name)

    # The local tables the spillage list returns: FACING_COUNT+1 rows of five,
    # the ten-entry manual list, and the 26-entry gigundo list.
    require(text, "[[i16; 5]; 9]", "the _MoveSpillage table is not 9 rows of 5")
    require(text, "[i16; 10]", "the _manual spillage buffer is not 10 entries")
    require(text, "[i16; 26]", "the _gigundo table is not 26 entries")
    require(text, "[c_char; 16]", "the _SpillTable is not the shipped 16-entry table")

    # --- the constants ----------------------------------------------------
    for name, value in DIR_VALUES:
        require_constant(text, name, value)
    require_constant(text, "FACING_COUNT", 8, kind="FacingType")

    # MAP_CELL_W/H = 64 reach the tables only as the inlined `(1) << (6)`. A
    # Red Alert width would be `(1) << (7)`, so both directions are asserted.
    require(text, "(-((1) << (6)) as i16)",
            "MAP_CELL_W is not the shipped Tiberian Dawn value 64: the north "
            "spillage entry is not -(1 << 6)")
    require(text, "(-(((1) << (6)) - (1)) as i16)",
            "MAP_CELL_W is not the shipped Tiberian Dawn value 64: the NE "
            "spillage entry is not -((1 << 6) - 1)")
    require(text, "(-(((2) * ((1) << (6))) - (2)) as i16)",
            "MAP_CELL_H/MAP_CELL_W are not the shipped Tiberian Dawn value 64: "
            "the gigundo table's first entry is not -((2 * (1 << 6)) - 2)")
    if "(1) << (7)" in text:
        raise SystemExit(
            "patch_coord_td_output: MAP_CELL_W/MAP_CELL_H use the Red Alert "
            "width (1 << 7); the Tiberian Dawn map is 64x64")

    require(text, "32767_i16",
            "REFRESH_EOL is not the shipped value 32767")
    require(text, "((24) * (2))",
            "ICON_PIXEL_W is not the shipped value 24: the gigundo threshold is "
            "not 24*2")
    require(text, "if ((maxsize) > (24))",
            "ICON_PIXEL_W is not the shipped value 24: the manual-branch "
            "threshold is not maxsize > 24")
    require(text, "(((24) - (maxsize)) / (2))",
            "ICON_PIXEL_W is not the shipped value 24: the leeway index is not "
            "(24 - maxsize) / 2")

    # The Pixel2Lepton table, read off CONST.CPP; first and last entries pin it.
    require(text, "0_u8, 11_u8, 21_u8, 32_u8",
            "Pixel2Lepton's first entries do not match CONST.CPP")
    if not re.search(r"235_u8,\s*245_u8", text):
        raise SystemExit(
            "patch_coord_td_output: Pixel2Lepton's last entries do not match "
            "CONST.CPP")

    # Fixed_To_Cardinal is COORDA.ASM's: low 32-bit product, + 0x80, overflow
    # when 0xFF000000 is set, else >> 8.
    require(text, "4278190080_u32",
            "Fixed_To_Cardinal lost the shipped 0xFF000000 overflow test")
    require(text, "return (65535_u32);",
            "Fixed_To_Cardinal lost the shipped 0xFFFF overflow answer")

    # calcx/calcy: the 16-bit truncation that zero-extends the answer.
    for name in ("calcx", "calcy"):
        m = re.search(r"pub unsafe fn %s_\d+\(" % name, text)
        body = text[m.start():text.index("\n}\n", m.start())]
        if "wrapping_mul" not in body:
            raise SystemExit(
                "patch_coord_td_output: %s lost the 16-bit multiply" % name)
        if "& (65535_u32)" not in body:
            raise SystemExit(
                "patch_coord_td_output: %s lost the 16-bit truncation" % name)
    calcy = re.search(r"pub unsafe fn calcy_\d+\(", text)
    calcy_body = text[calcy.start():text.index("\n}\n", calcy.start())]
    if "result = -result;" not in calcy_body:
        raise SystemExit(
            "patch_coord_td_output: calcy lost the shipped `neg eax`")

    # --- no rewrite is needed; publish -------------------------------
    dest.write_text(text)
    print("patch_coord_td_output: shape and every shipped Tiberian Dawn "
          "constant verified (MAP_CELL_W=64, DIR_MAX=254, REFRESH_EOL=32767); "
          "%d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
