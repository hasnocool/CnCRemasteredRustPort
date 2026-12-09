#!/usr/bin/env python3
"""Check the ``CONST`` (Tiberian Dawn) translation against the shipped tables.

``TIBERIANDAWN/CONST.CPP`` is data only: 18 initialised globals, no functions
and no methods. Measured: 248 own live lines, class set
``['WarheadTypeClass', 'WeaponTypeClass']`` -- both only a table element type.
So this post-pass has no control flow to repair. What it asserts is the data,
before anything is written:

1. **Every table's total size.** Each lowered initializer's declared element
   count is compared with the shipped one -- the 25 weapons, 12 warheads, 7
   lands, 4 theaters, 256 entries in every facing and remap table.
2. **Boundary sentinels of every table**, including the two type-class tables
   (first and last element, every field) and all seven ground rows.
3. **The shipped Win32 widths and layouts.** ``COORDINATE``/``CELL`` are 32-
   and 16-bit; ``WeaponTypeClass`` is 12 bytes with the shipped field order;
   ``WarheadTypeClass`` is 28 bytes with the five-entry modifier table;
   ``TheaterDataType`` is 16/10/4 char arrays; ``GroundType`` is
   ``int Color; unsigned char Cost[7]; bool Build``.
4. **The remap tables' 176..191 hole** in every table and the identity
   ``RemapGold``/``RemapNone``.

Usage: patch_const_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# name -> shipped element count.
SIZES = {
    "SourceName": 11,
    "StoppingCoordAbs": 5,
    "Weapons": 25,
    "Warheads": 12,
    "Pixel2Lepton": 24,
    "AdjacentCell": 8,
    "AdjacentCoord": 8,
    "Facing8": 256,
    "Facing32": 256,
    "Ground": 7,
    "Theaters": 4,
    "RemapGold": 256,
    "RemapRed": 256,
    "RemapBlue": 256,
    "RemapOrange": 256,
    "RemapGreen": 256,
    "RemapLtBlue": 256,
    "RemapNone": 256,
}

# name -> (first sentinel, last sentinel) for numeric tables.
NUMERIC = {
    "StoppingCoordAbs": (0x00800080, 0x00C000C0),
    "Pixel2Lepton": (0, 245),
    "AdjacentCell": (-64, -65),
    "AdjacentCoord": (0xFF000000, 0xFF00FF00),
    "Facing8": (0, 0),
    "Facing32": (0, 0),
    "RemapRed": (0, 255),
    "RemapBlue": (0, 255),
    "RemapOrange": (0, 255),
    "RemapGreen": (0, 255),
    "RemapLtBlue": (0, 255),
}

# `CONST.CPP:73-107`, first and last weapon rows.
WEAPON_FIRST = ("BULLET_SNIPER", 125, 40, 0x0580, "VOC_SNIPER", "ANIM_NONE")
WEAPON_LAST = ("BULLET_TREXBITE", 155, 30, 0x0180, "VOC_DINOATK1", "ANIM_NONE")

# `CONST.CPP:111-124`, first and last warhead rows.
WARHEAD_FIRST = (2, False, False, False, [0x100, 0x80, 0x90, 0x40, 0x40])
WARHEAD_LAST = (1, True, True, False, [0x100, 0xC0, 0x80, 0x20, 0x08])

# The 176..191 hole of each shipped remap table (`CONST.CPP:294-427`).
REMAP_HOLES = {
    "RemapRed": [127, 126, 125, 124, 122, 46, 120, 47, 125, 124, 123, 122,
                 42, 121, 120, 120],
    "RemapBlue": [2, 119, 118, 135, 136, 138, 112, 12, 118, 135, 136, 137,
                  138, 139, 114, 112],
    "RemapOrange": [24, 25, 26, 27, 29, 31, 46, 47, 26, 27, 28, 29, 30, 31,
                    43, 47],
    "RemapGreen": [5, 165, 166, 167, 159, 142, 140, 199, 166, 167, 157, 3,
                   159, 143, 142, 141],
    "RemapLtBlue": [161, 200, 201, 202, 204, 205, 206, 12, 201, 202, 203,
                    204, 205, 115, 198, 114],
    "RemapGold": list(range(176, 192)),
    "RemapNone": list(range(176, 192)),
}


def fail(message: str) -> None:
    raise SystemExit("patch_const_td_output: " + message)


def init_body(text: str, name: str) -> str:
    start = text.find("unsafe fn __static_init_%s_" % name)
    if start == -1:
        fail("`%s` was not lowered" % name)
    body = text.find("SyncCell(unsafe", start)
    if body == -1:
        fail("`%s` has no initializer body" % name)
    end = text.find("\n}", body)
    if end == -1:
        fail("`%s` has no end" % name)
    return text[body:end]


def numeric_values(text: str, name: str) -> list:
    body = init_body(text, name)
    start = body.find("[")
    end = body.rfind("]")
    if start == -1 or end == -1:
        fail("`%s` has no array literal" % name)
    segment = body[start + 1:end].strip()
    values = []
    for expr in segment.split(","):
        expr = expr.strip()
        if not expr:
            continue
        expr = re.sub(r"\bas\s+(?:u|i)(?:8|16|32|64)\b", "", expr)
        expr = re.sub(r"_(?:u|i)(?:8|16|32|64)\b", "", expr)
        try:
            values.append(int(eval(expr, {"__builtins__": {}}, {})))
        except Exception:
            fail("cannot evaluate `%s` element %r" % (name, expr))
    return values


def assert_sizes(text: str) -> None:
    for name, size in SIZES.items():
        m = re.search(
            r"unsafe fn __static_init_%s_\d+\(\) -> \w+_SyncCell<\[[^;\]]*;\s*(\d+)\]>"
            % re.escape(name), text)
        if m is None:
            fail("`%s` is not a [T; %d] array" % (name, size))
        found = int(m.group(1))
        if found != size:
            fail("`%s` has %d entries, the shipped table has %d"
                 % (name, found, size))


def assert_values(text: str) -> None:
    for name, (first, last) in NUMERIC.items():
        values = numeric_values(text, name)
        if not values:
            fail("`%s` has no values" % name)
        if values[0] != first:
            fail("`%s[0]` is %d, the shipped value is %d"
                 % (name, values[0], first))
        if values[-1] != last:
            fail("`%s[last]` is %d, the shipped value is %d"
                 % (name, values[-1], last))

    body = init_body(text, "SourceName")
    names = re.findall(r'c"([^"]*)"', body)
    if names != ["North", "East", "South", "West", "Shipping", "Beach",
                 "Air", "Visible", "EnemyBase", "HomeBase", "Ocean"]:
        fail("SourceName is not the eleven shipped strings")

    # The two type-class tables, every field of the first and last row.
    weapons = init_body(text, "Weapons")
    rows = weapons.split("WeaponTypeClass {")[1:]
    if len(rows) != 25:
        fail("Weapons has %d rows, the shipped table has 25" % len(rows))

    def weapon_row(row):
        def field(name):
            m = re.search(r"%s:\s*([A-Za-z0-9_]+)" % name, row)
            if m is None:
                fail("a weapon row omits %s" % name)
            return m.group(1)
        return (field("Fires").split("_", 1)[1],
                int(re.search(r"Attack:\s*(\d+)", row).group(1)),
                int(re.search(r"ROF:\s*(\d+)", row).group(1)),
                int(re.search(r"Range:\s*(\d+)", row).group(1)),
                field("Sound").split("_", 1)[1],
                field("Anim").split("_", 1)[1])

    first = weapon_row(rows[0])
    last = weapon_row(rows[-1])
    if first != WEAPON_FIRST:
        fail("Weapons[0] is %r, the shipped row is %r" % (first, WEAPON_FIRST))
    if last != WEAPON_LAST:
        fail("Weapons[last] is %r, the shipped row is %r" % (last, WEAPON_LAST))

    warheads = init_body(text, "Warheads")
    rows = warheads.split("WarheadTypeClass {")[1:]
    if len(rows) != 12:
        fail("Warheads has %d rows, the shipped table has 12" % len(rows))

    def warhead_row(row):
        return (
            int(re.search(r"SpreadFactor:\s*(\d+)", row).group(1)),
            "IsWallDestroyer: true" in row,
            "IsWoodDestroyer: true" in row,
            "IsTiberiumDestroyer: true" in row,
            [int(x) for x in re.search(r"Modifier:\s*\[([^\]]*)\]", row)
             .group(1).replace("_u32", "").split(",")],
        )

    first = warhead_row(rows[0])
    last = warhead_row(rows[-1])
    if first != WARHEAD_FIRST:
        fail("Warheads[0] is %r, the shipped row is %r"
             % (first, WARHEAD_FIRST))
    if last != WARHEAD_LAST:
        fail("Warheads[last] is %r, the shipped row is %r"
             % (last, WARHEAD_LAST))

    # Ground: every row's colour, seven costs and build flag (`CONST.CPP:261-280`).
    ground = init_body(text, "Ground")
    colours = [int(x) for x in re.findall(r"Color:\s*(\d+)", ground)]
    costs = [[int(v.replace("_u8", "")) for v in m.split(",")]
             for m in re.findall(r"Cost:\s*\[([^\]]*)\]", ground)]
    builds = re.findall(r"Build:\s*(true|false)", ground)
    want_colours = [66, 68, 11, 13, 13, 143, 66]
    want_costs = [
        [0x70, 0x70, 0x70, 0xA0, 0xFF, 0xC0, 0x00],
        [0xC0, 0xA0, 0xA0, 0xA0, 0xFF, 0xC0, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0xFF, 0xC0, 0xFF],
        [0x00, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00],
        [0x70, 0x70, 0x70, 0xA0, 0xFF, 0xC0, 0x00],
        [0x70, 0x70, 0x70, 0xA0, 0xFF, 0xC0, 0x00],
    ]
    want_builds = ["true", "true", "false", "false", "false", "false", "false"]
    if colours != want_colours:
        fail("Ground colours are %r, the shipped ones are %r"
             % (colours, want_colours))
    if costs != want_costs:
        fail("Ground costs are not the shipped rows")
    if builds != want_builds:
        fail("Ground build flags are %r, the shipped ones are %r"
             % (builds, want_builds))

    # Theaters: four fixed char arrays, not string pointers.
    body = init_body(text, "Theaters")
    for needle in ('*b"DESERT\\0\\0\\0\\0\\0\\0\\0\\0\\0\\0"',
                   '*b"JUNGLE\\0\\0\\0\\0\\0\\0\\0\\0\\0\\0"',
                   '*b"TEMPERATE\\0\\0\\0\\0\\0\\0\\0"',
                   '*b"TEMPERAT\\0\\0"',
                   '*b"WINTER\\0\\0\\0\\0\\0\\0\\0\\0\\0\\0"'):
        if needle not in body:
            fail("Theaters lost the shipped %s" % needle)

    # The remap holes are the reason the tables exist.
    for name, want in REMAP_HOLES.items():
        values = numeric_values(text, name)
        got = values[176:192]
        if got != want:
            fail("`%s[176..191]` is %r, the shipped hole is %r"
                 % (name, got, want))


def assert_widths(text: str) -> None:
    for name in ("StoppingCoordAbs", "AdjacentCoord"):
        m = re.search(r"unsafe fn __static_init_%s_\d+\(\) -> \w+_SyncCell<"
                      r"\[([^;\]]*);" % re.escape(name), text)
        if m is None or m.group(1).strip() != "u32":
            fail("`%s` is not [u32; N] -- the shipped Win32 width is 32 bits"
                 % name)
    m = re.search(r"unsafe fn __static_init_AdjacentCell_\d+\(\) -> "
                  r"\w+_SyncCell<\[([^;\]]*);", text)
    if m is None or m.group(1).strip() != "i16":
        fail("`AdjacentCell` is not [i16; N] -- the shipped CELL width is 16 bits")

    weapon = re.search(r"pub struct WeaponTypeClass \{.*?\n\}", text, re.S)
    if weapon is None:
        fail("`WeaponTypeClass` is missing")
    fields = re.findall(r"pub (\w+): (\w+)", weapon.group(0))
    want = [("Fires", "BulletType"), ("Attack", "u8"), ("ROF", "u8"),
            ("Range", "i32"), ("Sound", "VocType"), ("Anim", "AnimType")]
    if fields != want:
        fail("WeaponTypeClass is %r, the shipped layout is %r"
             % (fields, want))

    warhead = re.search(r"pub struct WarheadTypeClass \{.*?\n\}", text, re.S)
    if warhead is None:
        fail("`WarheadTypeClass` is missing")
    fields = re.findall(r"pub (\w+): ([^,]+),", warhead.group(0))
    want = [("SpreadFactor", "i32"), ("IsWallDestroyer", "bool"),
            ("IsWoodDestroyer", "bool"), ("IsTiberiumDestroyer", "bool"),
            ("Modifier", "[u32; 5]")]
    if fields != want:
        fail("WarheadTypeClass is %r, the shipped layout is %r"
             % (fields, want))

    struct = re.search(r"pub struct TheaterDataType \{.*?\n\}", text, re.S)
    if struct is None:
        fail("`TheaterDataType` is missing")
    for field in ("[c_char; 16]", "[c_char; 10]", "[c_char; 4]"):
        if field not in struct.group(0):
            fail("`TheaterDataType` lost the shipped %s" % field)

    ground = re.search(r"pub struct GroundType \{.*?\n\}", text, re.S)
    if ground is None:
        fail("`GroundType` is missing")
    for field in ("pub Color: i32", "pub Cost: [u8; 7]", "pub Build: bool"):
        if field not in ground.group(0):
            fail("`GroundType` lost the shipped %r" % field)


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
        fail("a libc-qualified name survived")
    if text.count("{") != text.count("}"):
        fail("braces do not balance")

    dest.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
