#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `BaseClass` needs.

``TIBERIANDAWN/BASE.CPP`` is `BaseClass` plus `BaseNodeClass`: the two node
comparison operators, the INI reader/writer, the saved-game load/save pair,
and the four base queries (`Is_Built`, `Get_Building`, `Is_Node`,
`Get_Node`, `Next_Buildable`). It includes the whole object model through
`function.h`; measured, the live lines reach only `ObjectClass` (the
coordinate and the rtti answer), `BuildingClass` (the type pointer), the
building/house type databases, the map cell list, the INI runtime, the file
stream and `sprintf`/`strtok`/`atol`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations.** `StructType` (`DEFINES.H:812-892`): `STRUCT_NONE` -1,
   `STRUCT_WEAP` 0, `STRUCT_POWER` 12, `STRUCT_COUNT` 65, `STRUCT_FIRST` 0.
   `HousesType` (`DEFINES.H:655-670`): `HOUSE_NONE` -1, `HOUSE_GOOD` 0,
   `HOUSE_BAD` 1, `HOUSE_COUNT` 10. `RTTIType` (`DEFINES.H:193-220`):
   `RTTI_NONE` 0, `RTTI_BUILDING` 7.
2. **The node layout.** `BaseNodeClass` is the shipped `StructType` byte and
   the four-byte `COORDINATE`; `BaseClass` is the node vector and the
   `HousesType` byte.
3. **`Read_INI`**: the `BASIC`/`Player`/`GoodGuy` read, the inverted house
   assignment, the `Base`/`Count` read, the `%03d` entry name, the
   `BuildingTypeClass::From_Name(strtok(buf, ","))` and the
   `atol(strtok(NULL, ","))` coordinate, then `Nodes.Add`.
4. **`Write_INI`**: the whole-section delete, the `Count` write, the `%03d`
   name and the `"%s,%d"` value built from
   `BuildingTypeClass::As_Reference(...).IniName` and the node coordinate.
5. **`Load`/`Save`**: the `sizeof(*this)` guard, the `House` and `num_struct`
   words, and the per-node `sizeof(node)` read/write in list order.
6. **`Get_Building`**: `Coord_Cell`, the cell building and the three
   overlappers, the four-slot scan, the `Coord` and `RTTI_BUILDING` tests and
   the `Class->Type` comparison.
7. **`Get_Node`/`Next_Buildable`**: the `Class->Type` and `Coord` match, the
   `STRUCT_NONE` arm and the `Is_Built` hole test.
8. **The operators**: `==` and `!=` compare `Type` and `Coord`; `>` answers
   true unconditionally (`BASE.CPP:107-110`).

Then it:

  * restores the `ObjectClass` prefix the translator dropped from the
    `BuildingClass` struct, so the shipped `(BuildingClass *)obj` cast reads
    `Class` at the shipped offset;
  * defines the map, the two type tables and the four CRT/INI calls the
    translation reaches;
  * gives `cnc_profile_td` the four `WW*PrivateProfile*` bodies, so both sides
    run the shipped INI parser;
  * leaves no `libc`/shim route and asserts the braces balance.

Usage: patch_base_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `DEFINES.H:812-892`.
STRUCT_VALUES = (
    ("STRUCT_NONE", -1),
    ("STRUCT_WEAP", 0),
    ("STRUCT_GTOWER", 1),
    ("STRUCT_ATOWER", 2),
    ("STRUCT_OBELISK", 3),
    ("STRUCT_RADAR", 4),
    ("STRUCT_TURRET", 5),
    ("STRUCT_CONST", 6),
    ("STRUCT_REFINERY", 7),
    ("STRUCT_STORAGE", 8),
    ("STRUCT_HELIPAD", 9),
    ("STRUCT_SAM", 10),
    ("STRUCT_AIRSTRIP", 11),
    ("STRUCT_POWER", 12),
    ("STRUCT_ADVANCED_POWER", 13),
    ("STRUCT_HOSPITAL", 14),
    ("STRUCT_BARRACKS", 15),
    ("STRUCT_TANKER", 16),
    ("STRUCT_REPAIR", 17),
    ("STRUCT_BIO_LAB", 18),
    ("STRUCT_HAND", 19),
    ("STRUCT_TEMPLE", 20),
    ("STRUCT_EYE", 21),
    ("STRUCT_MISSION", 22),
    ("STRUCT_V01", 23),
    ("STRUCT_V37", 59),
    ("STRUCT_SANDBAG_WALL", 60),
    ("STRUCT_WOOD_WALL", 64),
    ("STRUCT_COUNT", 65),
    ("STRUCT_FIRST", 0),
)

# `DEFINES.H:655-670`.
HOUSE_VALUES = (
    ("HOUSE_NONE", -1),
    ("HOUSE_GOOD", 0),
    ("HOUSE_BAD", 1),
    ("HOUSE_NEUTRAL", 2),
    ("HOUSE_JP", 3),
    ("HOUSE_MULTI1", 4),
    ("HOUSE_MULTI6", 9),
    ("HOUSE_COUNT", 10),
    ("HOUSE_FIRST", 0),
)

# `DEFINES.H:193-220`.
RTTI_VALUES = (
    ("RTTI_NONE", 0),
    ("RTTI_BUILDING", 7),
    ("RTTI_SPECIAL", 24),
)

# `BDATA.CPP`'s shipped short names, by `StructType`.
BUILDING_NAMES = (
    ("STRUCT_WEAP", "WEAP"),
    ("STRUCT_GTOWER", "GTWR"),
    ("STRUCT_ATOWER", "ATWR"),
    ("STRUCT_OBELISK", "OBLI"),
    ("STRUCT_RADAR", "HQ"),
    ("STRUCT_TURRET", "GUN"),
    ("STRUCT_CONST", "FACT"),
    ("STRUCT_REFINERY", "PROC"),
    ("STRUCT_STORAGE", "SILO"),
    ("STRUCT_HELIPAD", "HPAD"),
    ("STRUCT_SAM", "SAM"),
    ("STRUCT_AIRSTRIP", "AFLD"),
    ("STRUCT_POWER", "NUKE"),
    ("STRUCT_ADVANCED_POWER", "NUK2"),
    ("STRUCT_HOSPITAL", "HOSP"),
    ("STRUCT_BARRACKS", "PYLE"),
    ("STRUCT_TANKER", "ARCO"),
    ("STRUCT_REPAIR", "FIX"),
    ("STRUCT_BIO_LAB", "BIO"),
    ("STRUCT_HAND", "HAND"),
    ("STRUCT_TEMPLE", "TMPL"),
    ("STRUCT_EYE", "EYE"),
    ("STRUCT_MISSION", "MISS"),
)

# `HDATA.CPP:43-...`'s shipped house names.
HOUSE_NAMES = (
    ("HOUSE_GOOD", "GoodGuy"),
    ("HOUSE_BAD", "BadGuy"),
    ("HOUSE_NEUTRAL", "Neutral"),
    ("HOUSE_JP", "Special"),
    ("HOUSE_MULTI1", "Multi1"),
    ("HOUSE_MULTI2", "Multi2"),
    ("HOUSE_MULTI3", "Multi3"),
    ("HOUSE_MULTI4", "Multi4"),
    ("HOUSE_MULTI5", "Multi5"),
    ("HOUSE_MULTI6", "Multi6"),
)

RAFT_HEADER = """\
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `BASE.CPP` names the map, the building/house type tables and the four
// `WW*PrivateProfile*` entry points; `EXTERNS.H`, `BDATA.CPP`, `HDATA.CPP`
// and `PROFILE.CPP` supply them in the shipped tree. They are defined here so
// the shipped bodies keep their spelling; `lib.rs` drives them through the
// accessors below, and the C++ harness drives its own definitions from
// `cpp/extracted/base_td/basestub.cpp` and `cpp/extracted/profile_td/`.
// ---------------------------------------------------------------------------

/// `EXTERNS.H:123-125`'s map, every cell in the shipped constructor state.
pub static mut Map_2: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());

/// `BDATA.CPP`'s type table, every slot carrying its `StructType` and the
/// shipped short name.
pub static mut BuildingTypes_0: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| {
        let mut table: [BuildingTypeClass; 65] = [BuildingTypeClass::default(); 65];
        let mut index = 0;
        while index < 65 {
            table[index].Type = index as StructType;
            index += 1;
        }
BUILDING_NAME_LINES
        table
    });

/// `HDATA.CPP`'s house table, every slot carrying its shipped `IniName`.
pub static mut HouseTypes_1: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| {
        let mut table: [HouseTypeClass; 10] = [HouseTypeClass::default(); 10];
HOUSE_NAME_LINES
        table
    });

/// The map, for the harness and the `Get_Building` body.
pub unsafe fn base_map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Map_2)
}

/// The building type table.
pub unsafe fn base_building_types_mut() -> &'static mut [BuildingTypeClass; 65] {
    std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_0)
}

/// The house type table.
pub unsafe fn base_house_types_mut() -> &'static mut [HouseTypeClass; 10] {
    std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_1)
}

/// The MSVC CRT `char` case-insensitive compare both `From_Name` bodies call.
pub unsafe fn stricmp_4(a: *const c_char, b: *const c_char) -> i32 {
    cnc_strcasecmp(a, b)
}

/// `PROFILE.CPP`'s four entry points. The Rust side routes them at the
/// translated profile unit, so both sides parse the same buffer.
pub unsafe fn WWGetPrivateProfileString_5(
    section: *const c_char,
    entry: *const c_char,
    def: *const c_char,
    retbuffer: *mut c_char,
    retlen: i32,
    profile: *mut c_char,
) -> *mut c_char {
    cnc_profile_td::WWGetPrivateProfileString(
        section, entry, def, retbuffer, retlen, profile,
    )
}

pub unsafe fn WWGetPrivateProfileInt_6(
    section: *const c_char,
    entry: *const c_char,
    def: i32,
    profile: *mut c_char,
) -> i32 {
    cnc_profile_td::WWGetPrivateProfileInt(section, entry, def, profile)
}

pub unsafe fn WWWritePrivateProfileString_10(
    section: *const c_char,
    entry: *const c_char,
    string: *const c_char,
    profile: *mut c_char,
) -> bool {
    cnc_profile_td::WWWritePrivateProfileString(section, entry, string, profile)
}

pub unsafe fn WWWritePrivateProfileInt_11(
    section: *const c_char,
    entry: *const c_char,
    value: i32,
    profile: *mut c_char,
) -> bool {
    cnc_profile_td::WWWritePrivateProfileInt(section, entry, value, profile)
}

/// `strtok`: the C contract, including the `NULL` continuation call.
static mut STRTOK_NEXT_8: *mut c_char = std::ptr::null_mut();

pub unsafe fn strtok_8(text: *mut c_char, delim: *const c_char) -> *mut c_char {
    let mut start = if text.is_null() { STRTOK_NEXT_8 } else { text };
    if start.is_null() {
        return std::ptr::null_mut();
    }
    while *start != 0 && !cnc_strchr(delim, *start as i32).is_null() {
        start = start.add(1);
    }
    if *start == 0 {
        STRTOK_NEXT_8 = std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let mut end = start;
    while *end != 0 && cnc_strchr(delim, *end as i32).is_null() {
        end = end.add(1);
    }
    if *end != 0 {
        *end = 0;
        STRTOK_NEXT_8 = end.add(1);
    } else {
        STRTOK_NEXT_8 = std::ptr::null_mut();
    }
    start
}

/// `atol` over the four-byte `long`.
pub unsafe fn atol_9(text: *const c_char) -> i32 {
    cnc_atoi(text)
}
"""

MARKER = "// The object-model state the translation reaches but could not define."


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit("patch_base_td_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def assert_constants(text: str) -> None:
    for name, value in STRUCT_VALUES:
        pattern = r"pub const StructType_%s: StructType = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_base_td_output: %s is not %d" % (name, value))
    for name, value in HOUSE_VALUES:
        pattern = r"pub const HousesType_%s: HousesType = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_base_td_output: %s is not %d" % (name, value))
    for name, value in RTTI_VALUES:
        pattern = r"pub const RTTIType_%s: RTTIType = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_base_td_output: %s is not %d" % (name, value))

    node = struct_body(text, "BaseNodeClass")
    for field, ty in (("Type", "StructType"), ("Coord", "u32")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, ty), node):
            raise SystemExit(
                "patch_base_td_output: BaseNodeClass::%s is not %s"
                % (field, ty))

    base = struct_body(text, "BaseClass")
    for field, ty in (("Nodes", "DynamicVectorClass_BaseNodeClass_"),
                      ("House", "HousesType")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, ty), base):
            raise SystemExit(
                "patch_base_td_output: BaseClass::%s is not %s"
                % (field, ty))

    obj = struct_body(text, "ObjectClass")
    for field, ty in (("Coord", "u32"), ("RTTI", "RTTIType")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, ty), obj):
            raise SystemExit(
                "patch_base_td_output: ObjectClass::%s is not %s"
                % (field, ty))

    file = struct_body(text, "FileClass")
    for field, ty in (("Data", "*mut u8"), ("DataSize", "i32"),
                      ("Length", "i32"), ("Position", "i32")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, re.escape(ty)),
                         file):
            raise SystemExit(
                "patch_base_td_output: FileClass::%s is not %s"
                % (field, ty))

    # `Coord_Cell`'s shipped assembly.
    if "((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32)))" not in text:
        raise SystemExit(
            "patch_base_td_output: Coord_Cell is not the shipped assembly")

    # The `Read_INI` shape.
    for needle, why in (
            ('c"BASIC".as_ptr()', "the BASIC section is missing"),
            ('c"Player".as_ptr()', "the Player entry is missing"),
            ('c"GoodGuy".as_ptr()', "the GoodGuy default is missing"),
            ("(*this).House = HousesType_HOUSE_BAD;",
             "the inverted house assignment is missing"),
            ('c"Count".as_ptr()', "the Count entry is missing"),
            ('c"%03d".as_ptr()', "the entry-name format is missing"),
            ("BuildingTypeClass::From_Name(", "the building name lookup is missing"),
            ("strtok_8(", "the tokenizer is missing"),
            ("atol_9(", "the coordinate parse is missing"),
            ("DynamicVectorClass_BaseNodeClass_::Add(",
             "the node add is missing")):
        if needle not in text:
            raise SystemExit("patch_base_td_output: " + why)

    # The `Write_INI` shape.
    for needle, why in (
            ("WWWritePrivateProfileString_10(", "the INI writer is missing"),
            ("WWWritePrivateProfileInt_11(", "the count writer is missing"),
            ("BuildingTypeClass::As_Reference(", "the type reference is missing"),
            (".IniName", "the type name read is missing"),
            ('c"%s,%d".as_ptr()', "the value format is missing")):
        if needle not in text:
            raise SystemExit("patch_base_td_output: " + why)

    # The `Load`/`Save` shape.
    for needle, why in (
            ("std::mem::size_of::<BaseClass>()", "the class-size guard is missing"),
            ("std::mem::size_of::<BaseNodeClass>()", "the node-size guard is missing"),
            ("FileClass::Read(", "the stream read is missing"),
            ("FileClass::Write(", "the stream write is missing"),
            ("DynamicVectorClass_BaseNodeClass_::Count(",
             "the node count is missing")):
        if needle not in text:
            raise SystemExit("patch_base_td_output: " + why)

    # The `Get_Building` shape.
    for needle, why in (
            ("Coord_Cell_3(", "the cell conversion is missing"),
            ("CellClass::Cell_Building(", "the cell building read is missing"),
            (".Overlapper[(0) as usize]", "the first overlapper is missing"),
            (".Overlapper[(1) as usize]", "the second overlapper is missing"),
            (".Overlapper[(2) as usize]", "the third overlapper is missing"),
            ("ObjectClass::What_Am_I(", "the rtti test is missing"),
            ("RTTIType_RTTI_BUILDING", "the building rtti is missing"),
            ("(*(obj[(i) as usize] as *mut BuildingClass))",
             "the building cast is missing")):
        if needle not in text:
            raise SystemExit("patch_base_td_output: " + why)

    # The `Get_Node`/`Next_Buildable` shape.
    for needle, why in (
            ("Get_Node_14(", "the node lookup is missing"),
            ("(*obj).Class", "the node type comparison is missing"),
            ("(*obj).Coord", "the node coordinate comparison is missing"),
            ("StructType_STRUCT_NONE", "the none arm is missing"),
            ("BaseClass::Is_Built(", "the built test is missing")):
        if needle not in text:
            raise SystemExit("patch_base_td_output: " + why)

    # The operators.
    if "operator_eq(" not in text:
        raise SystemExit("patch_base_td_output: the equality operator is missing")
    if "operator_ne(" not in text:
        raise SystemExit("patch_base_td_output: the inequality operator is missing")
    if "operator_gt(" not in text:
        raise SystemExit("patch_base_td_output: the greater-than operator is missing")
    if "return ((true) as i32);" not in text:
        raise SystemExit("patch_base_td_output: `operator >` is not unconditional")


def restore_building_prefix(text: str) -> str:
    old = """pub struct BuildingClass {
    pub Class: *const BuildingTypeClass,
    pub Id: i32,
}"""
    new = """pub struct BuildingClass {
    /* The `ObjectClass` prefix `Get_Building` casts back through; the
    ** translator dropped it because the class has no out-of-line body. */
    pub Coord: u32,
    pub RTTI: RTTIType,
    pub Class: *const BuildingTypeClass,
    pub Id: i32,
}"""
    if old not in text:
        raise SystemExit(
            "patch_base_td_output: the BuildingClass struct is not the translated one")
    return text.replace(old, new, 1)



def fix_cell_building_upcast(text: str) -> str:
    old = """        obj[(0) as usize] = (unsafe {
            CellClass::Cell_Building(
                &raw const (*(unsafe {
                    MapClass::operator_index_1(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_2)),
                        cell,
                    )
                })),
            )
        });"""
    new = """        obj[(0) as usize] = (unsafe {
            CellClass::Cell_Building(
                &raw const (*(unsafe {
                    MapClass::operator_index_1(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_2)),
                        cell,
                    )
                })),
            ) as *mut ObjectClass
        });"""
    if old not in text:
        raise SystemExit(
            "patch_base_td_output: the cell-building upcast is absent or changed")
    return text.replace(old, new, 1)


def fix_sprintf_string(text: str) -> str:
    old = """                            Box::new([
                                ((*(unsafe {
                                    BuildingTypeClass::As_Reference(
                                        (*(unsafe {
                                            DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                                &raw mut (*this).Nodes,
                                                i,
                                            )
                                        }))
                                        .Type,
                                    )
                                }))
                                .IniName)
                                    .into(),"""
    new = """                            Box::new([
                                CrtArg::Str(
                                    (*(unsafe {
                                        BuildingTypeClass::As_Reference(
                                            (*(unsafe {
                                                DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                                    &raw mut (*this).Nodes,
                                                    i,
                                                )
                                            }))
                                            .Type,
                                        )
                                    }))
                                    .IniName,
                                ),"""
    if old not in text:
        raise SystemExit(
            "patch_base_td_output: the IniName sprintf argument is absent or changed")
    return text.replace(old, new, 1)


def fix_sprintf_coord(text: str) -> str:
    old = """                                ((*(unsafe {
                                    DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                        &raw mut (*this).Nodes,
                                        i,
                                    )
                                }))
                                .Coord)
                                    .into(),"""
    new = """                                CrtArg::Signed(
                                    ((*(unsafe {
                                        DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                            &raw mut (*this).Nodes,
                                            i,
                                        )
                                    }))
                                    .Coord) as i64,
                                ),"""
    if old not in text:
        raise SystemExit(
            "patch_base_td_output: the Coord sprintf argument is absent or changed")
    return text.replace(old, new, 1)

def append_raft(text: str) -> str:
    if MARKER in text:
        raise SystemExit("patch_base_td_output: the raft block is already present")
    marker = "pub unsafe fn __cpp2rust_init_globals()"
    if marker not in text:
        raise SystemExit(
            "patch_base_td_output: the cpp2rust globals hook is missing")
    building_lines = "\n".join(
        '        table[StructType_%s as usize].IniName = c"%s".as_ptr();'
        % (name, ini) for name, ini in BUILDING_NAMES)
    house_lines = "\n".join(
        '        table[HousesType_%s as usize].IniName = c"%s".as_ptr();'
        % (name, ini) for name, ini in HOUSE_NAMES)
    raft = (RAFT_HEADER
            .replace("BUILDING_NAME_LINES", building_lines)
            .replace("HOUSE_NAME_LINES", house_lines))
    i = text.index(marker)
    return text[:i] + raft + "\n" + text[i:]


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        raise SystemExit(
            "patch_base_td_output: a libc or libcc2rs spelling survived")
    if re.search(r"DefaultConstructibleUnsafe::", text):
        raise SystemExit(
            "patch_base_td_output: a dropped runtime trait is still called")
    depth = 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth < 0:
                raise SystemExit(
                    "patch_base_td_output: the braces do not balance")
    if depth != 0:
        raise SystemExit(
            "patch_base_td_output: the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_base_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 1
    source = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = source.read_text()
    assert_constants(text)
    text = restore_building_prefix(text)
    text = fix_cell_building_upcast(text)
    text = fix_sprintf_string(text)
    text = fix_sprintf_coord(text)
    text = append_raft(text)
    check_shape(text)
    dest.write_text(text)
    print("patch_base_td_output: %s -> %s" % (source, dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
