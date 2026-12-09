#!/usr/bin/env python3
"""Check the ``CONST`` translation against the shipped tables.

``REDALERT/CONST.CPP`` is data only: 38 initialised globals, no functions and no
classes. Measured: 586 own live lines, class set ``[]``. So this post-pass has
no control flow to repair. What it asserts is the data, before anything is
written:

1. **Every table's total size.** Each lowered initializer's declared element
   count is compared with the shipped one -- 124 VQ names, 256 entries in every
   facing and remap table, 18 crates, 23 missions, and so on. A table that lost
   a row changes a later index, and an index is all the game reads.
2. **Boundary sentinels of every table.** First and last values (and the
   remap tables' interior holes) are checked as literals. The harness sweeps
   every entry against the C++ side; this catches a wrong extraction before the
   harness is built.
3. **The shipped Win32 widths.** ``PlayCodes``, ``CheatCodes``, ``EditorCodes``,
   ``COORDINATE`` and ``CELL`` are 32-, 32-, 32-, 32- and 16-bit in the shipped
   MSVC build. The stub spells them ``uint32_t``/``int16_t``; a translation that
   widened them to the host's 64-bit ``unsigned long`` is rejected.
4. **The struct layouts and the string tables.** ``TheaterDataType`` is three
   fixed char arrays; ``Keys`` is 73 bytes for the shipped build (``CHEAT_KEYS``
   is not defined); every name table keeps its shipped first and last string.

Usage: patch_const_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# name -> shipped element count.
SIZES = {
    "PlayCodes": 5, "CheatCodes": 11, "EditorCodes": 6,
    "Missions": 23, "SpecialWeaponHelp": 8, "SpecialWeaponFile": 8,
    "QuarryName": 12, "FormationName": 9, "SourceName": 5, "ArmorName": 5,
    "VQName": 124, "StoppingCoordAbs": 5, "Pixel2Lepton": 24,
    "AdjacentCell": 8, "AdjacentCoord": 8,
    "CrateShares": 18, "CrateAnims": 18, "CrateData": 18, "CrateNames": 18,
    "Facing8": 256, "Facing16": 256, "Rotation16": 256, "Facing32": 256,
    "GroundColor": 9, "SnowColor": 9, "Ground": 9, "Theaters": 3,
    "RemapCiv2": 256, "RemapCiv4": 256, "RemapCiv5": 256, "RemapCiv6": 256,
    "RemapCiv7": 256, "RemapCiv8": 256, "RemapCiv9": 256, "RemapCiv10": 256,
    "RemapEmber": 256, "Keys": 73,
}

# name -> (first sentinel, last sentinel) for numeric tables.
NUMERIC = {
    "PlayCodes": (0xE0792D6D, 0),
    "CheatCodes": (0xA0E2AB53, 0),
    "EditorCodes": (0xA2C09326, 0),
    "SpecialWeaponHelp": (465, 467),
    "StoppingCoordAbs": (0x00800080, 0x00C000C0),
    "Pixel2Lepton": (0, 245),
    "AdjacentCell": (-128, -129),
    "AdjacentCoord": (0xFF000000, 0xFF00FF00),
    "CrateShares": (50, 5),
    "CrateAnims": (-1, -1),
    "CrateData": (0, 0),
    "Facing8": (0, 0),
    "Facing16": (0, 0),
    "Rotation16": (0, -1),
    "Facing32": (0, 0),
    "GroundColor": (141, 174),
    "SnowColor": (141, 174),
    "RemapCiv2": (0, 255),
    "RemapCiv4": (0, 255),
    "RemapCiv5": (0, 255),
    "RemapCiv6": (0, 255),
    "RemapCiv7": (0, 255),
    "RemapCiv8": (0, 255),
    "RemapCiv9": (0, 255),
    "RemapCiv10": (0, 255),
    "RemapEmber": (0, 103),
}

# name -> (first string, last string) for name tables.
STRINGS = {
    "Missions": ("Sleep", "Harmless"),
    "SpecialWeaponFile": ("SONR", "GPSS"),
    "QuarryName": ("N/A", "Fake Buildings"),
    "FormationName": ("None", "Line E/W"),
    "SourceName": ("North", "Air"),
    "ArmorName": ("none", "concrete"),
    "VQName": ("AAGUN", "RETALIATION_ANTS"),
    "CrateNames": ("Money", "ChronalVortex"),
}


def init_body(text: str, name: str) -> str:
    start = text.find("unsafe fn __static_init_%s_" % name)
    if start == -1:
        raise SystemExit("patch_const_output: `%s` was not lowered" % name)
    body = text.find("SyncCell(unsafe", start)
    if body == -1:
        raise SystemExit("patch_const_output: `%s` has no initializer body" % name)
    end = text.find("\n}", body)
    if end == -1:
        raise SystemExit("patch_const_output: `%s` has no end" % name)
    return text[body:end]


def numeric_values(text: str, name: str) -> list:
    """Evaluate the lowered array's elements.

    cpp2rust keeps the shipped expressions for an array of `int`/`CELL`
    (``(-(128) as i16)``), so the values are evaluated rather than matched as
    literals. The expressions are integer arithmetic only.
    """
    body = init_body(text, name)
    start = body.find("[")
    end = body.rfind("]")
    if start == -1 or end == -1:
        raise SystemExit("patch_const_output: `%s` has no array literal" % name)
    segment = body[start + 1:end].strip()
    values = []
    for expr in segment.split(","):
        expr = expr.strip()
        if not expr:
            continue
        expr = re.sub(r"\bas\s+(?:u|i)(?:8|16|32|64)\b", "", expr)
        expr = re.sub(r"_(?:u|i)(?:8|16|32|64)\b", "", expr)
        try:
            values.append(int(eval(expr, {"__builtins__": {}},
                                   {"AnimType_ANIM_NONE": -1})))
        except Exception:
            raise SystemExit(
                "patch_const_output: cannot evaluate `%s` element %r"
                % (name, expr))
    return values


def assert_sizes(text: str) -> None:
    for name, size in SIZES.items():
        m = re.search(
            r"unsafe fn __static_init_%s_\d+\(\) -> \w+_SyncCell<\[[^;\]]*;\s*(\d+)\]>"
            % re.escape(name), text)
        if m is None:
            # Scalar tables (`__test__`) have no count; all in SIZES are arrays.
            raise SystemExit(
                "patch_const_output: `%s` is not a [T; %d] array" % (name, size))
        found = int(m.group(1))
        if found != size:
            raise SystemExit(
                "patch_const_output: `%s` has %d entries, the shipped table has %d"
                % (name, found, size))
    if not re.search(r"__test___10_SyncCell<\*mut c_char>", text):
        raise SystemExit(
            "patch_const_output: `__test__` is not a mutable char pointer")


def assert_values(text: str) -> None:
    for name, (first, last) in NUMERIC.items():
        values = numeric_values(text, name)
        if not values:
            raise SystemExit("patch_const_output: `%s` has no values" % name)
        if values[0] != first:
            raise SystemExit(
                "patch_const_output: `%s[0]` is %d, the shipped value is %d"
                % (name, values[0], first))
        if values[-1] != last:
            raise SystemExit(
                "patch_const_output: `%s[last]` is %d, the shipped value is %d"
                % (name, values[-1], last))

    for name, (first, last) in STRINGS.items():
        body = init_body(text, name)
        values = re.findall(r'c"([^"]*)"', body)
        if not values:
            raise SystemExit("patch_const_output: `%s` has no strings" % name)
        if values[0] != first:
            raise SystemExit(
                "patch_const_output: `%s[0]` is %r, the shipped value is %r"
                % (name, values[0], first))
        if values[-1] != last:
            raise SystemExit(
                "patch_const_output: `%s[last]` is %r, the shipped value is %r"
                % (name, values[-1], last))

    # The remap tables' interior holes are the reason they exist. RemapCiv2 is
    # identity except at these indices; the values are the shipped ones.
    remap2 = numeric_values(text, "RemapCiv2")
    for index, value in ((7, 209), (14, 12), (118, 187), (119, 188),
                         (159, 209), (187, 167), (188, 13)):
        if remap2[index] != value:
            raise SystemExit(
                "patch_const_output: `RemapCiv2[%d]` is %d, the shipped value is %d"
                % (index, remap2[index], value))
    # RemapEmber is CC_EMBER_COLOR (103) everywhere except BLACK (12) at 12.
    ember = numeric_values(text, "RemapEmber")
    if ember[12] != 12 or ember[13] != 103:
        raise SystemExit(
            "patch_const_output: `RemapEmber[12..13]` is %r, the shipped "
            "BLACK/CC_EMBER_COLOR pair is [12, 103]" % (ember[12:14],))

    # Theaters is three fixed char arrays, not string pointers.
    body = init_body(text, "Theaters")
    for needle in ('*b"TEMPERATE\\0\\0\\0\\0\\0\\0\\0"',
                   '*b"SNOW\\0\\0\\0\\0\\0\\0\\0\\0\\0\\0\\0\\0"',
                   '*b"INTERIOR\\0\\0\\0\\0\\0\\0\\0\\0"'):
        if needle not in body:
            raise SystemExit(
                "patch_const_output: `Theaters` lost the shipped %s" % needle)

    # Ground is all zero: every cost and the build flag.
    if "<GroundType>::default(); 9" not in init_body(text, "Ground"):
        raise SystemExit(
            "patch_const_output: `Ground` is not the shipped all-zero table")

    # Keys is the shipped public key and an empty private section.
    body = init_body(text, "Keys")
    if "AihRvNoIbTn85FZRYNZRcT+i6KpU+maCsEqr3Q5q+LDB5tH7Tz2qQ38V" not in body:
        raise SystemExit("patch_const_output: `Keys` lost the shipped public key")
    if "PrivateKey" in body:
        raise SystemExit(
            "patch_const_output: `Keys` carries a private key (CHEAT_KEYS is "
            "not defined in the shipped build)")


def assert_widths(text: str) -> None:
    for name in ("PlayCodes", "CheatCodes", "EditorCodes", "StoppingCoordAbs",
                 "AdjacentCoord"):
        m = re.search(r"unsafe fn __static_init_%s_\d+\(\) -> \w+_SyncCell<"
                      r"\[([^;\]]*);" % re.escape(name), text)
        if m is None or m.group(1).strip() != "u32":
            raise SystemExit(
                "patch_const_output: `%s` is not [u32; N] -- the shipped "
                "Win32 width is 32 bits" % name)
    m = re.search(r"unsafe fn __static_init_AdjacentCell_\d+\(\) -> "
                  r"\w+_SyncCell<\[([^;\]]*);", text)
    if m is None or m.group(1).strip() != "i16":
        raise SystemExit(
            "patch_const_output: `AdjacentCell` is not [i16; N] -- the shipped "
            "CELL width is 16 bits")

    struct = re.search(r"pub struct TheaterDataType \{.*?\n\}", text, re.S)
    if struct is None:
        raise SystemExit("patch_const_output: `TheaterDataType` is missing")
    for field in ("[c_char; 16]", "[c_char; 10]", "[c_char; 4]"):
        if field not in struct.group(0):
            raise SystemExit(
                "patch_const_output: `TheaterDataType` lost the shipped %s" % field)
    ground = re.search(r"pub struct GroundType \{.*?\n\}", text, re.S)
    if ground is None or "[i32; 5]" not in ground.group(0) or "Build: bool" not in ground.group(0):
        raise SystemExit(
            "patch_const_output: `GroundType` is not the shipped "
            "fixed Cost[SPEED_COUNT] plus bool")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_sizes(text)
    assert_values(text)
    assert_widths(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_const_output: a libc-qualified name survived")
    if text.count("{") != text.count("}"):
        raise SystemExit("patch_const_output: braces do not balance")

    dest.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
