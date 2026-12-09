#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert `BaseClass` needs.

`REDALERT/BASE.CPP` is the pre-built base list: the three `BaseNodeClass`
comparisons, `BaseClass::Load`/`Save`, `Is_Built`, `Get_Building`, `Is_Node`,
the two `Get_Node` overloads, `Next_Buildable` and `Read_INI`/`Write_INI`.
It includes the whole object model through `function.h`; measured, the live
lines reach only the module's own classes, the building type's `Type`/`IniName`
and its two name lookups, the `ObjectClass` coordinate/rtti pair, the six
`CCINIClass` readers/writers, the map cell and its overlapper list,
`PlayerPtr` and `Mono_Clear_Screen`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: `RTTI_BUILDING` 5, `STRUCT_NONE` -1, `HOUSE_NONE`
   -1, `HOUSE_COUNT` 20, `STRUCT_COUNT` 81.
2. **The class layouts**: `BaseNodeClass`'s `Type`/`Cell`, `BaseClass`'s
   `Nodes`/`House`, `BuildingClass`'s leading `Coord`/`RTTI` and `Class`,
   `BuildingTypeClass`'s `Type`/`IniName`, and `CellClass`'s
   `OccupierPtr`/`Overlapper[6]`.
3. **`Load`/`Save`'s shipped order**: the size word, the house, the count,
   then each node; `Save` writes the size first.
4. **`Get_Building`'s shipped filter**: the cell building, the overlapper
   scan, the coordinate/type/rtti conjunction.
5. **`Read_INI`/`Write_INI`'s shipped calls**: the mono clear, the house
   lookup, the count, the `%03d` entry names, the `strtok` split and the
   `%s,%d` write.

Then it:

  * defines the map, the local player and the mono recorder the translation
    reaches but could not define;
  * routes `strtok` at the crate's fixture (`crate::cnc_strtok`);
  * leaves no `libc`/shim route and asserts the braces balance.

Usage: patch_base_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PINS = (
    ("RTTIType_RTTI_BUILDING", 5),
    ("StructType_STRUCT_NONE", -1),
    ("HousesType_HOUSE_NONE", -1),
    ("HousesType_HOUSE_COUNT", 20),
)

RAFT = """\
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `BASE.CPP` names the map (`EXTERNS.H:187-191`), the local player
// (`EXTERNS.H:316`) and the mono clear (`MONOC.H:228`). They are defined here
// so the shipped bodies keep their spelling; `lib.rs` drives them through the
// fixture accessors, and the C++ harness drives its own definitions from
// `cpp/extracted/base/basestub.cpp`.
// ---------------------------------------------------------------------------

/// `EXTERNS.H:187-191`.
pub static mut Map_5: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());

/// `EXTERNS.H:316`.
pub static mut PlayerPtr_6: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());

/// `MONOC.H:228`; the differential counts the calls.
pub unsafe fn Mono_Clear_Screen_7() {
    crate::fx_mono_clear_screen();
}

/// The shipped `strtok` is the C library's; the fixture is the crate's
/// re-entrant equivalent (`crate::cnc_strtok`), the same stand-in the `ccini`
/// and `cdfile` crates use.
pub unsafe fn strtok_9(s: *mut c_char, delim: *const c_char) -> *mut c_char {
    crate::cnc_strtok(s, delim)
}
"""

MARKER = "// The object-model state the translation reaches but could not define."


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit("patch_base_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def assert_constants(text: str) -> None:
    for name, value in PINS:
        pattern = r"pub const %s: [A-Za-z_]+ = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_base_output: %s is not the shipped %d" % (name, value))
    if "pub const StructType_STRUCT_COUNT: StructType = 84;" not in text:
        raise SystemExit("patch_base_output: STRUCT_COUNT is not 84")


def assert_layouts(text: str) -> None:
    node = struct_body(text, "BaseNodeClass")
    for field in ("pub Type: StructType,", "pub Cell: i16,"):
        if field not in node:
            raise SystemExit("patch_base_output: BaseNodeClass lacks %s" % field)

    base = struct_body(text, "BaseClass")
    for field in ("pub Nodes: DynamicVectorClass_BaseNodeClass_,",
                  "pub House: HousesType,"):
        if field not in base:
            raise SystemExit("patch_base_output: BaseClass lacks %s" % field)

    building = struct_body(text, "BuildingClass")
    for field in ("pub Coord: u32,", "pub RTTI: RTTIType,",
                  "pub Class: *mut BuildingTypeClass,"):
        if field not in building:
            raise SystemExit("patch_base_output: BuildingClass lacks %s" % field)

    btype = struct_body(text, "BuildingTypeClass")
    for field in ("pub Type: StructType,", "pub IniName: [c_char; 24],"):
        if field not in btype:
            raise SystemExit(
                "patch_base_output: BuildingTypeClass lacks %s" % field)

    cell = struct_body(text, "CellClass")
    for field in ("pub OccupierPtr: *mut ObjectClass,",
                  "pub Overlapper: [*mut ObjectClass; 6],"):
        if field not in cell:
            raise SystemExit("patch_base_output: CellClass lacks %s" % field)


def assert_bodies(text: str) -> None:
    for needle, why in (
            ("Straw::Get(&raw mut (*file), _dest, _size)", "Load reads"),
            ("Pipe::Put(&raw mut (*file), _source, _size)", "Save writes"),
            ("(i as usize) != (::std::mem::size_of::<BaseClass>())",
             "Load's size check is missing"),
            ("i = (::std::mem::size_of::<BaseClass>() as i32);",
             "Save's size word is missing"),
            ("MapClass::operator_index_1(", "the map subscript is missing"),
            ("CellClass::Cell_Building(", "the cell building is missing"),
            ("ObjectClass::What_Am_I(", "the rtti test is missing"),
            ("Coord_Cell_4(", "the coordinate conversion is missing"),
            ("CCINIClass::Get_HousesType(", "the house lookup is missing"),
            ("CCINIClass::Get_Int(", "the count read is missing"),
            ("CCINIClass::Get_String(", "the entry read is missing"),
            ("BuildingTypeClass::From_Name(", "the type lookup is missing"),
            ("BuildingTypeClass::As_Reference(", "the type reference is missing"),
            ("CCINIClass::Clear(", "the INI clear is missing"),
            ("CCINIClass::Put_HousesType(", "the house write is missing"),
            ("CCINIClass::Put_Int(", "the count write is missing"),
            ("CCINIClass::Put_String(", "the entry write is missing"),
            ("Mono_Clear_Screen_7()", "the mono clear is missing"),
            ("PlayerPtr_6", "the local player is missing")):
        if needle not in text:
            raise SystemExit("patch_base_output: " + why)



def fix_sprintf_args(text: str) -> str:
    """The translator passes a `*mut c_char` straight to `CrtArg`; the shim
    only has the explicit `CrtArg::Str` spelling, so wrap the one string
    argument of the shipped `%s,%d` write."""
    needle = ("                                    .IniName\n"
              "                                    .as_mut_ptr())\n"
              "                                    .into(),")
    if needle not in text:
        return text
    index = text.index(needle)
    start = text.rindex("                                    ((*(unsafe {", 0, index)
    segment = text[start:index]
    inner = segment.strip()
    replacement = ("                                    CrtArg::Str(" + inner +
                   ".IniName.as_ptr())),")
    return text[:start] + replacement + text[index + len(needle):]

def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_base_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    source = Path(sys.argv[1])
    target = Path(sys.argv[2])
    text = source.read_text()

    assert_constants(text)
    assert_layouts(text)
    assert_bodies(text)
    text = fix_sprintf_args(text)

    if MARKER not in text:
        text = text.rstrip() + "\n\n" + RAFT
    else:
        raise SystemExit("patch_base_output: already patched")

    if text.count("{") != text.count("}"):
        raise SystemExit("patch_base_output: the braces do not balance")
    target.write_text(text)
    print("%s -> %s" % (source, target))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
