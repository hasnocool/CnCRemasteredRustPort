#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``HouseTypeClass``
translation needs.

``TIBERIANDAWN/HDATA.CPP`` is the house-type table. Measured: 188 own live
lines, class set ``['HouseTypeClass']``. Its own bodies are the ten static
house objects, the one constructor, ``From_Name``, ``One_Time`` and
``As_Reference``; ``HouseTypeClass`` has no base, so nothing is flattened.

**The shipped values are the whole risk.** Every static object passes its own
INI name, text id, suffix, lemon, radar colours, remap colour/table, voice
prefix and seven 1.0 biases. A wrong table selection or a shifted field would
still compile, so every one is asserted here before any rewrite, and the
differential harness pins the state on both sides.

What the translation still needs:

1. **The remap tables.** cpp2rust emits the static objects' `RemapTable`
   arguments as reads of seven stub globals it does not translate
   (``RemapGold_4`` ...). The shipped 256-byte tables are parsed out of
   ``cpp/extracted/hdata_td/hdatastub.cpp`` and appended to the translation as
   ``REMAP_GOLD`` ... ``REMAP_NONE``; the reads are rebound to their
   ``as_ptr()``.
2. **``stricmp``.** The MSVC CRT case-insensitive compare is
   ``cnc_support::libcshim::cnc_strcasecmp``; ``stricmp_25`` is rebound to it.
3. **The shipped values.** The constructor's seven ``1_f32`` biases, the
   colours, the text ids, the names and the table length are asserted.

Usage: patch_hdata_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

TABLES = ("RemapGold", "RemapRed", "RemapBlue", "RemapOrange",
          "RemapGreen", "RemapLtBlue", "RemapNone")

REMOVED_WRAPPER = re.compile(
    r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut "
    r"(Remap[A-Za-z]+)_\d+\)\)\.as_ptr\(\)")

EXPECTED_REMAP_USES = {
    "REMAP_GOLD": 2,
    "REMAP_RED": 1,
    "REMAP_BLUE": 1,
    "REMAP_ORANGE": 1,
    "REMAP_GREEN": 1,
    "REMAP_LTBLUE": 2,
    "REMAP_NONE": 2,
}

# The ten shipped statics (`HDATA.CPP:48-224`): INI name, full name, suffix,
# lemon, colour constant, bright colour constant, remap colour and voice prefix.
STATICS = (
    ("HouseGood", "GoodGuy", 33, "GDI", 0, "COLOR_GOOD", "COLOR_BRIGHT_GOOD", "REMAP_GOLD", "Gold", "G"),
    ("HouseBad", "BadGuy", 34, "NOD", 0, "COLOR_BAD", "COLOR_BRIGHT_BAD", "REMAP_LTBLUE", "LtBlue", "B"),
    ("HouseCivilian", "Neutral", 35, "CIV", 0, "COLOR_NEUTRAL", "COLOR_BRIGHT_NEUTRAL", "REMAP_GOLD", "None", "C"),
    ("HouseJP", "Special", 36, "JP", 0, "COLOR_NEUTRAL", "COLOR_BRIGHT_NEUTRAL", "REMAP_GOLD", "None", "J"),
    ("HouseMulti1", "Multi1", 35, "MP1", 0, "COLOR_NEUTRAL", "COLOR_BRIGHT_NEUTRAL", "REMAP_LTBLUE", "LtBlue", "M"),
    ("HouseMulti2", "Multi2", 35, "MP2", 0, "COLOR_NEUTRAL", "COLOR_BRIGHT_NEUTRAL", "REMAP_ORANGE", "Orange", "M"),
    ("HouseMulti3", "Multi3", 35, "MP3", 0, "COLOR_NEUTRAL", "COLOR_BRIGHT_NEUTRAL", "REMAP_GREEN", "Green", "M"),
    ("HouseMulti4", "Multi4", 35, "MP4", 0, "COLOR_NEUTRAL", "COLOR_BRIGHT_NEUTRAL", "REMAP_BLUE", "Blue", "M"),
    ("HouseMulti5", "Multi5", 35, "MP5", 0, "COLOR_NEUTRAL", "COLOR_BRIGHT_NEUTRAL", "REMAP_GOLD", "Gold", "M"),
    ("HouseMulti6", "Multi6", 35, "MP6", 0, "COLOR_NEUTRAL", "COLOR_BRIGHT_NEUTRAL", "REMAP_RED", "Red", "M"),
)

COLOR_VALUES = {
    "COLOR_GOOD": 180,
    "COLOR_BRIGHT_GOOD": 176,
    "COLOR_BAD": 123,
    "COLOR_BRIGHT_BAD": 127,
    "COLOR_NEUTRAL": 205,
    "COLOR_BRIGHT_NEUTRAL": 202,
}

STRUCT_FIELDS = (
    "pub House: HousesType,",
    "pub IniName: *const c_char,",
    "pub FullName: i32,",
    "pub Suffix: [c_char; 4],",
    "pub Lemon: u32,",
    "pub Color: u8,",
    "pub BrightColor: u8,",
    "pub RemapTable: *const u8,",
    "pub RemapColor: PlayerColorType,",
    "pub Prefix: c_char,",
    "pub FirepowerBias: f32,",
    "pub GroundspeedBias: f32,",
    "pub AirspeedBias: f32,",
    "pub ArmorBias: f32,",
    "pub ROFBias: f32,",
    "pub CostBias: f32,",
    "pub BuildSpeedBias: f32,",
)


def fail(message: str) -> None:
    raise SystemExit("patch_hdata_td_output: " + message)


def parse_tables() -> dict:
    stub = (Path(__file__).resolve().parent.parent / "cpp" / "extracted" /
            "hdata_td" / "hdatastub.cpp").read_text()
    tables = {}
    for name in TABLES:
        match = re.search(
            r"unsigned char const %s\[256\] = \{(.*?)\};" % name,
            stub, re.S)
        if not match:
            fail("the stub TU is missing the shipped %s table" % name)
        body = "\n".join(line.split("//", 1)[0]
                         for line in match.group(1).splitlines())
        values = [int(v) for v in re.findall(r"\b\d+\b", body)]
        if len(values) != 256:
            fail("the shipped %s table has %d entries, expected 256"
                 % (name, len(values)))
        if any(v < 0 or v > 255 for v in values):
            fail("the shipped %s table has a non-byte value" % name)
        tables[name] = values
    return tables


def rust_name(name: str) -> str:
    return "REMAP_" + name[len("Remap"):].upper()


def rust_table(name: str, values: list) -> str:
    lines = []
    for start in range(0, 256, 16):
        chunk = ", ".join(str(v) for v in values[start:start + 16])
        lines.append("    " + chunk + ",")
    return ("/// The shipped `CONST.CPP:294-427` `%s` bytes.\n"
            "pub static %s: [u8; 256] = [\n%s\n];\n"
            % (name, rust_name(name), "\n".join(lines)))


def assert_shape(text: str) -> None:
    for field in STRUCT_FIELDS:
        if field not in text:
            fail("the HouseTypeClass struct is missing `%s`" % field)
    if text.count("pub struct HouseTypeClass {") != 1:
        fail("the HouseTypeClass struct is missing or duplicated")

    # The two enumerations, verbatim (`DEFINES.H:655-670`, `:685-697`).
    for needle in ("HousesType_HOUSE_NONE: HousesType = -1",
                   "HousesType_HOUSE_COUNT: HousesType = 10",
                   "PlayerColorType_REMAP_NONE: PlayerColorType = -1",
                   "PlayerColorType_REMAP_GOLD: PlayerColorType = 0",
                   "PlayerColorType_REMAP_LTBLUE: PlayerColorType = 1",
                   "PlayerColorType_REMAP_RED: PlayerColorType = 2",
                   "PlayerColorType_REMAP_GREEN: PlayerColorType = 3",
                   "PlayerColorType_REMAP_ORANGE: PlayerColorType = 4",
                   "PlayerColorType_REMAP_BLUE: PlayerColorType = 5"):
        if needle not in text:
            fail("the enumeration value is not the shipped one: %r" % needle)

    # `From_Name`'s loop bound and successor.
    if "(house as i32) < (HousesType_HOUSE_COUNT as i32)" not in text:
        fail("From_Name does not loop to HOUSE_COUNT")
    if "house = (((house as i32) + (1)) as HousesType);" not in text:
        fail("From_Name does not advance the house by one")

    # `One_Time` writes COLOR_BAD / COLOR_BRIGHT_BAD into the special house.
    if "One_Time" not in text or "COLOR_BAD_11_get_mut" not in text:
        fail("One_Time does not write the shipped COLOR_BAD")
    if "COLOR_BRIGHT_BAD_12_get_mut" not in text:
        fail("One_Time does not write the shipped COLOR_BRIGHT_BAD")

    # The six colour constants, each exactly once with its shipped value.
    colour_defs = re.findall(
        r"unsafe fn __static_init_(COLOR\w+)_\d+\(\) -> \w+SyncCell<i32> \{\s*"
        r"\w+SyncCell\(unsafe \{\s*(\d+)", text)
    found = {name: int(value) for name, value in colour_defs}
    if found != COLOR_VALUES:
        fail("the colour constants are %r, expected %r"
             % (found, COLOR_VALUES))

    # Every static object's constructor call, with its shipped arguments.
    for (name, ini, fullname, suffix, lemon, color, bright, remap_color,
         remap_table, prefix) in STATICS:
        if "pub static %s_" % name not in text:
            fail("the static %s is missing" % name)
        call = re.search(
            r"unsafe fn __static_init_%s_\d+\(\).*?HouseTypeClass::construct\((.*?)\);"
            % name, text, re.S)
        if not call:
            fail("the %s constructor call is missing" % name)
        args = call.group(1)
        for needle in ('c"%s".as_ptr()' % ini,
                       "c\"%s\".as_ptr()" % suffix,
                       "%d," % fullname,
                       "%d," % lemon,
                       "PlayerColorType_%s," % remap_color,
                       "('%s' as c_char)" % prefix):
            if needle not in args:
                fail("the %s constructor does not pass %r" % (name, needle))
        for constant in (color, bright):
            if not re.search(r"\(\*%s_\d+_get_mut\(\)\)" % constant, args):
                fail("the %s constructor does not pass %r" % (name, constant))
        if not re.search(r"Remap%s_\d+" % remap_table, args):
            fail("the %s constructor does not point at %s"
                 % (name, remap_table))

    # The seven 1.0 biases, once in the constructor.
    if text.count("Bias = 1_f32;") != 7:
        fail("the constructor does not set the seven shipped 1.0 biases")
    if "cnc_strncpy((*this).Suffix.as_mut_ptr(), ext, 3_usize)" not in text:
        fail("the constructor does not copy the three-character suffix")

    # `Pointers` holds the ten statics in HOUSEGOOD..MULTI6 order.
    pointers = re.search(r"unsafe fn __static_init_Pointers_\d+\(\).*?\{(.*?)\n    \}",
                         text, re.S)
    if not pointers:
        fail("the Pointers table initialiser is missing")
    order = re.findall(r"House(\w+)_\d+_get_mut\(\)", pointers.group(1))
    expected = ["Good", "Bad", "Civilian", "JP", "Multi1", "Multi2",
                "Multi3", "Multi4", "Multi5", "Multi6"]
    if order != expected:
        fail("the Pointers table order is %r, expected %r" % (order, expected))

    if text.count("stricmp_25") != 1:
        fail("the shipped stricmp call is missing or duplicated")


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_hdata_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()

    assert_shape(text)

    tables = parse_tables()

    def rebind(match: re.Match) -> str:
        # `RemapLtBlue` -> `REMAP_LTBLUE`.
        return "REMAP_%s.as_ptr()" % match.group(1)[len("Remap"):].upper()

    text = REMOVED_WRAPPER.sub(rebind, text)
    for name, count in EXPECTED_REMAP_USES.items():
        if text.count(name + ".as_ptr()") != count:
            fail("the %s rebind did not match its %d shipped uses"
                 % (name, count))

    text = text.replace("stricmp_25(", "cnc_strcasecmp(", 1)
    if "stricmp_25" in text or "cnc_strcasecmp" not in text:
        fail("the stricmp rebind is missing")

    appendix = [
        "\n// ---------------------------------------------------------------------------",
        "// The remap tables the static objects point at, verbatim from the shipped",
        "// `CONST.CPP:294-427` (parsed out of `hdatastub.cpp` so there is one copy of",
        "// the bytes). The static initialisers rebind `RemapTable` onto these.",
        "// ---------------------------------------------------------------------------",
        "",
    ]
    for name in TABLES:
        appendix.append(rust_table(name, tables[name]))
    text = text.rstrip("\n") + "\n" + "\n".join(appendix)

    for name in TABLES:
        if "pub static %s: [u8; 256]" % rust_name(name) not in text:
            fail("the appended %s table is missing" % name)
    if re.search(r"Remap[A-Za-z]+_\d+", text):
        fail("a numbered remap reference survived the rewrite")

    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
