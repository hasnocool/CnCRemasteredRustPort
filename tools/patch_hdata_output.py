#!/usr/bin/env python3
"""Pin the translated `HouseTypeClass` and repair its dropped base and heap.

``REDALERT/HDATA.CPP`` is the house-type table: twenty static objects, the one
constructor, ``Init_Heap``, ``From_Name``, ``One_Time``, ``As_Reference``,
``Remap_Table``, ``Read_INI`` and the heap ``operator new``/``delete``.

cpp2rust drops the ``AbstractTypeClass`` prefix and the base-constructor call
from the derived class, turns the twenty ``new HouseTypeClass(HouseX)``
expressions into leaked boxes, and leaves the external ``HouseTypes``,
``ColorRemaps`` and ``stricmp`` undefined. This post-pass, each rewrite guarding
its pre-state:

1. flattens the four ``AbstractTypeClass`` fields into ``HouseTypeClass``;
2. restores the shipped base-constructor call;
3. rebinds the twenty heap allocations onto ``TFixedIHeapClass::Alloc`` and the
   static copy the shipped ``new`` performs;
4. replaces the ``LazyCell`` accesses and publishes the closure state
   (``HouseTypes``, the eleven ``ColorRemaps`` entries, ``stricmp``);
5. asserts the layout, the enum values, the twenty construction names and the
   balanced braces.

Usage: patch_hdata_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `TYPE.H:50-107`'s prefix, in shipped declaration order.
BASE_FIELDS = (
    ("RTTI", "RTTIType"),
    ("ID", "i32"),
    ("IniName", "[c_char; 24]"),
    ("FullName", "i32"),
)

# `TYPE.H:102-179`'s derived part.
FIELDS = (
    ("House", "HousesType"),
    ("Suffix", "[c_char; 256]"),
    ("Lemon", "u32"),
    ("RemapColor", "PlayerColorType"),
    ("Prefix", "c_char"),
    ("FirepowerBias", "i32"),
    ("GroundspeedBias", "i32"),
    ("AirspeedBias", "i32"),
    ("ArmorBias", "i32"),
    ("ROFBias", "i32"),
    ("CostBias", "i32"),
    ("BuildSpeedBias", "i32"),
)

# The twenty shipped statics, in `Init_Heap`'s allocation order.
HEAP_NAMES = (
    "HouseSpain", "HouseGreece", "HouseUSSR", "HouseEngland", "HouseUkraine",
    "HouseGermany", "HouseFrance", "HouseTurkey", "HouseGood", "HouseBad",
    "HouseCivilian", "HouseJP", "HouseMulti1", "HouseMulti2", "HouseMulti3",
    "HouseMulti4", "HouseMulti5", "HouseMulti6", "HouseMulti7", "HouseMulti8",
)

INIT_RE = re.compile(
    r"\(Box::leak\(Box::new\(\s*\(\*(House[A-Za-z0-9_]+_get_mut\(\))\),\s*\)\)"
    r" as \*mut HouseTypeClass\);",
    re.S,
)

ALLOC_BLOCK = '''        {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *%s;
            }
        }'''

BASE_CALL = """        AbstractTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_HOUSETYPE,
            house as i32,
            fullname,
            ini,
        );
"""

CLOSURE = r'''
// ---------------------------------------------------------------------------
// The closure state cpp2rust cannot declare.
//
// `EXTERNS.H:224` (`HouseTypes`), `EXTERNS.H:165` (`ColorRemaps`) and the CRT
// `stricmp` are defined outside the unit. `hdatastub.cpp` carries the same
// state; the harness compares both sides.
pub static mut HouseTypes_3: TFixedIHeapClass = unsafe { std::mem::zeroed() };

static REMAP_MARKER_0: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 1; m };
static REMAP_MARKER_1: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 2; m };
static REMAP_MARKER_2: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 3; m };
static REMAP_MARKER_3: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 4; m };
static REMAP_MARKER_4: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 5; m };
static REMAP_MARKER_5: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 6; m };
static REMAP_MARKER_6: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 7; m };
static REMAP_MARKER_7: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 8; m };
static REMAP_MARKER_8: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 9; m };
static REMAP_MARKER_9: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 10; m };
static REMAP_MARKER_10: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 11; m };

/// `DEFINES.H:3498-3512`'s eleven colour schemes. The real `RemapTable`
/// bytes come from `GLOBALS.CPP`; the unit only stores the address, so the
/// markers stand in and pin the per-colour identity.
pub static mut ColorRemaps_0: [RemapControlType; 11] = [
    RemapControlType { BrightColor: 0, Color: 0, RemapTable: REMAP_MARKER_0.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 1, RemapTable: REMAP_MARKER_1.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 2, RemapTable: REMAP_MARKER_2.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 3, RemapTable: REMAP_MARKER_3.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 4, RemapTable: REMAP_MARKER_4.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 5, RemapTable: REMAP_MARKER_5.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 6, RemapTable: REMAP_MARKER_6.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 7, RemapTable: REMAP_MARKER_7.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 8, RemapTable: REMAP_MARKER_8.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 9, RemapTable: REMAP_MARKER_9.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 10, RemapTable: REMAP_MARKER_10.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
];

/// The MSVC CRT `char` case-insensitive compare.
pub unsafe fn stricmp_24(a: *const c_char, b: *const c_char) -> i32 {
    crate::libcshim::cnc_strcasecmp(a, b)
}
'''


def fail(message: str) -> None:
    raise SystemExit("patch_hdata_output: " + message)


def flatten_base(text: str) -> str:
    old = "pub struct HouseTypeClass {\n    pub House: HousesType,"
    if text.count(old) != 1:
        fail("the HouseTypeClass struct moved; the flatten is no longer anchored")
    fields = "".join("    pub %s: %s,\n" % (name, ty)
                     for name, ty in BASE_FIELDS)
    return text.replace(old, "pub struct HouseTypeClass {\n" + fields +
                        "    pub House: HousesType,", 1)


def restore_constructor(text: str) -> str:
    marker = "        (&raw mut (*this).House).write(house);"
    if text.count(marker) != 1:
        fail("the translated constructor moved; the base call is no longer anchored")
    text = text.replace(marker, BASE_CALL + marker, 1)
    if "AbstractTypeClass::construct(" not in text:
        fail("the base constructor call was not restored")
    return text


def restore_init_heap(text: str) -> str:
    def replace(match):
        return ALLOC_BLOCK % match.group(1)

    text, count = INIT_RE.subn(replace, text)
    if count != len(HEAP_NAMES):
        fail("Init_Heap's new-expression count changed (%d)" % count)
    for name in HEAP_NAMES:
        if text.count("*%s_" % name) < 1:
            fail("Init_Heap does not copy %s" % name)
    return text


def restore_name_calls(text: str) -> str:
    # The flattened struct keeps the AbstractTypeClass prefix at the same
    # address, so the shipped base `Name()` is reachable by cast.
    if "AbstractTypeClass::Name(this)" not in text:
        fail("the Read_INI base Name() call moved")
    text = text.replace("AbstractTypeClass::Name(this)",
                        "AbstractTypeClass::Name(this.cast())")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # --- shape and shipped values, before any rewrite ----------------------
    if "pub struct HouseTypeClass {" not in text:
        fail("HouseTypeClass is missing")
    if "pub struct AbstractTypeClass {" not in text:
        fail("AbstractTypeClass is missing")
    for needle in ("pub const RTTIType_RTTI_HOUSETYPE: RTTIType = 12;",
                   "pub const HousesType_HOUSE_COUNT: HousesType = 20;",
                   "pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;",
                   "pub Suffix: [c_char; 256],",
                   "pub const anon_2_HOUSE_HEAP_CAPACITY: anon_2 = 32;",
                   "pub const anon_2_HOUSE_HEAP_SLOT: anon_2 = 512;"):
        if needle not in text:
            fail("the translation is missing the shipped value %r" % needle)
    if text.count("pub unsafe fn operator_new(") != 1:
        fail("the heap operator new moved")
    if text.count("pub unsafe fn operator_delete(") != 1:
        fail("the heap operator delete moved")

    # --- flatten, restore the base constructor, rewire the heap -----------
    text = flatten_base(text)
    text = restore_constructor(text)
    text = restore_init_heap(text)
    text = restore_name_calls(text)

    # --- the external state and the LazyCell spellings --------------------
    for name in ("HouseTypes_3", "ColorRemaps_0"):
        pattern = "(*std::cell::LazyCell::force_mut(&mut *&raw mut %s))" % name
        if pattern not in text:
            fail("the `%s` access moved" % name)
        text = text.replace(pattern, "(*&raw mut %s)" % name)
    for leftover in text.splitlines():
        if "LazyCell::force_mut" in leftover and not leftover.lstrip().startswith("///"):
            fail("a LazyCell spelling survived: %r" % leftover)

    text = text.rstrip("\n") + "\n" + CLOSURE
    if "pub static mut HouseTypes_3:" not in text:
        fail("the closure state was not published")

    # --- final field order and balance ------------------------------------
    start = text.find("pub struct HouseTypeClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl HouseTypeClass", body_start)
    body = text[body_start:body_end]
    got = re.findall(r"pub (\w+): ([^,\n]+),", body)
    wanted = list(BASE_FIELDS + FIELDS)
    if got != wanted:
        fail("HouseTypeClass is %r, the flattened shipped order is %r"
             % (got, wanted))
    if text.count("{") != text.count("}"):
        fail("braces do not balance")
    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")

    dest.write_text(text)
    print("patch_hdata_output: base flattened, %d heap allocations restored, "
          "closure published" % len(HEAP_NAMES))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
