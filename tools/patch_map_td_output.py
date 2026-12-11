#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/MAP.CPP (cnc_map_td).

Asserts the shipped shape, then:
  * flattens TechnoClass/AircraftClass (ObjectClass fields), MapClass
    (GScreenClass's VectorClass<CellClass> fields -- cpp2rust drops the
    base), DisplayClass (MapClass fields) and MouseClass
    (MapClass+DisplayClass fields) -- the flattened layout matches the
    C++ base-first layout, so implicit upcasts become pointer casts;
  * rebases the flattened constructors onto the base construct_1 (a
    patch-defined MapClass::construct_1 zeroes the vector + own fields);
  * runs the CellClass stub ctor at the placement-new / Init_Cells sites;
  * rewrites the LazyCell global accesses (Map, Special, PlayerPtr,
    Frame, Debug_Force_Crash, ShareAllyVisibility, MPlayerTiberium,
    ScenarioInit, GameToPlay, Aircraft, CellTriggers) to stable
    `_get_mut()` accessors defined at the end of this file;
  * renames the suffixed free recorder functions to stable names the
    crate wrapper implements;
  * casts the implicit upcasts; reroutes the MSVC sprintf_s debug call
    in Clean() through cnc_sprintf.

Usage: patch_map_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_map_td_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if not m:
        raise SystemExit("patch_map_td_output: struct %s not found" % name)
    return m.group(1)


def fix_operator_index_bounds(text: str) -> str:
    # Fix unchecked Vector.offset in operator_index_6/7 for VectorClass_CellClass_.
    # Precondition: index must be in [0, VectorMax) for valid access.
    # On out-of-range, return pointer to static zeroed CellClass to avoid OOB deref.
    old6 = """    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        return &mut (*(*this).Vector.offset((index) as isize));
    }"""
    new6 = """    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, VectorMax) for valid cell access.
        if index < 0 || index >= (*this).VectorMax {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &mut ZERO_CELL;
        }
        return &mut (*(*this).Vector.offset((index) as isize));
    }"""
    old7 = """    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
        return &(*(*this).Vector.offset((index) as isize));
    }"""
    new7 = """    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, VectorMax) for valid cell access.
        if index < 0 || index >= (*this).VectorMax {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &ZERO_CELL;
        }
        return &(*(*this).Vector.offset((index) as isize));
    }"""
    if old6 not in text:
        raise SystemExit("patch: operator_index_6 pattern not found")
    if old7 not in text:
        raise SystemExit("patch: operator_index_7 pattern not found")
    text = text.replace(old6, new6)
    text = text.replace(old7, new7)
    return text

def fix_debug_force_crash(text: str) -> str:
    # Deliberate null-deref crash in Logic() when Debug_Force_Crash set.
    # Replace UB null write with unreachable!() — same crash intent, no UB.
    old = """        if (*Debug_Force_Crash_get_mut()) {
            (*(std::ptr::null_mut())) = 1;
        }"""
    new = """        if *Debug_Force_Crash_get_mut() {
            unreachable!()
        }"""
    if old not in text:
        raise SystemExit("patch: Debug_Force_Crash pattern not found")
    return text.replace(old, new)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # --- flatten structs -------------------------------------------------
    object_fields = struct_fields(text, "ObjectClass")
    vector_fields = struct_fields(text, "VectorClass_CellClass_")
    map_fields = struct_fields(text, "MapClass")
    display_fields = struct_fields(text, "DisplayClass")
    full_map_fields = vector_fields + "\n" + map_fields

    text = replace_n(text,
        "pub struct TechnoClass {\n    pub House: *mut HouseClass,\n}",
        "pub struct TechnoClass {\n%s\n    pub House: *mut HouseClass,\n}" % object_fields,
        1, "TechnoClass flatten")
    text = replace_n(text,
        "pub struct AircraftClass {\n    pub Altitude: i32,\n}",
        "pub struct AircraftClass {\n%s\n    pub House: *mut HouseClass,\n    pub Altitude: i32,\n}" % object_fields,
        1, "AircraftClass flatten")
    text = replace_n(text,
        "pub struct MapClass {\n%s\n}" % map_fields,
        "pub struct MapClass {\n%s\n}" % full_map_fields,
        1, "MapClass flatten")
    text = replace_n(text,
        "pub struct DisplayClass {\n%s\n}" % display_fields,
        "pub struct DisplayClass {\n%s\n%s\n}" % (full_map_fields, display_fields),
        1, "DisplayClass flatten")
    text = replace_n(text,
        "pub struct MouseClass {}",
        "pub struct MouseClass {\n%s\n%s\n}" % (full_map_fields, display_fields),
        1, "MouseClass flatten")

    # --- constructors rebase ---------------------------------------------
    text = replace_n(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).TacticalCoord).write(0_u32);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        MapClass::construct_1(this as *mut MapClass, x);\n        (&raw mut (*this).TacticalCoord).write(0_u32);",
        1, "DisplayClass construct rebase")
    text = replace_n(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {}\n}\nimpl Default for MouseClass {",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        DisplayClass::construct_1(this as *mut DisplayClass, x);\n    }\n}\nimpl Default for MouseClass {",
        1, "MouseClass construct rebase")

    # --- GScreenClass base calls ------------------------------------------
    n = text.count("GScreenClass::One_Time(this)")
    if n != 1:
        raise SystemExit("patch_map_td_output: GScreenClass::One_Time(this) x%d" % n)
    text = text.replace("GScreenClass::One_Time(this)",
                        "GScreenClass::One_Time(this as *mut GScreenClass)")
    n = text.count("GScreenClass::Init_Clear(this)")
    if n != 1:
        raise SystemExit("patch_map_td_output: GScreenClass::Init_Clear(this) x%d" % n)
    text = text.replace("GScreenClass::Init_Clear(this)",
                        "GScreenClass::Init_Clear(this as *mut GScreenClass)")

    # --- placement-new CellClass: run the stub ctor ------------------------
    block = """                    {
                        let mut __p: *mut CellClass = Box::leak(Box::new(std::mem::zeroed()));
                        
                        __p
                    };"""
    if text.count(block) != 1:
        raise SystemExit("patch_map_td_output: cell construction blocks x%d"
                         % text.count(block))
    text = text.replace(block,
        """                    {
                        CellClass::construct(&raw mut (*((*this).Vector.offset(i as isize))));
                    }""", 1)
    # Init_Cells: `Map[index] = CellClass()` zeroed temp -> run the ctor.
    init_block = """                    })) = {
                        let mut __v: CellClass = std::mem::zeroed();
                        
                        __v
                    };"""
    if text.count(init_block) != 1:
        raise SystemExit("patch_map_td_output: Init_Cells temp block x%d"
                         % text.count(init_block))
    text = text.replace(init_block,
        """                    })) = {
                        let mut __v: CellClass = std::mem::zeroed();
                        CellClass::construct(&raw mut __v);
                        __v
                    };""", 1)

    # --- publish MapClass fields for the crate wrapper ---------------------
    for field in ("XSize: i32,", "YSize: i32,", "Size: i32,",
                  "TiberiumGrowth: [i16; 50],", "TiberiumGrowthCount: i32,",
                  "TiberiumSpread: [i16; 50],", "TiberiumSpreadCount: i32,",
                  "TiberiumScan: i16,", "IsForwardScan: u32,",
                  "SaveLoadPadding: [u8; 1024],"):
        text = replace_n(text, "\n    %s" % field, "\n    pub %s" % field,
                         3, "publish MapClass.%s" % field)

    # --- Clean vtable identity read (AbstractClass is a ZST) ------------
    text = replace_n(text,
        'let mut abstract_vtable: u32 =\n            (*((&mut abstract_object as *mut AbstractClass) as *mut u32));',
        'let mut abstract_vtable: u32 = abstract_object.VtableWord;',
        1, 'abstract_vtable read')

    # --- MapClass Default initializer (flattened vector fields) -----
    text = replace_n(text,
        '            MapClass {\n                MapCellX: 0_i32,',
        '            MapClass {\n                Vector: std::ptr::null_mut(),\n                VectorMax: 0,\n                IsAllocated: 0,\n                MapCellX: 0_i32,',
        1, 'MapClass Default vector fields')

    # --- CrtArg string arguments -------------------------------------------
    text = replace_n(text, "[(root).into()]", "[CrtArg::Str(root)]", 2, "root CrtArg")
    text = replace_n(text, "(type_text).into(),", "CrtArg::Str(type_text),", 1, "type_text CrtArg")
    text = replace_n(text, "(ini_name).into(),", "CrtArg::Str(ini_name),", 1, "ini_name CrtArg")

    # --- sprintf_s debug call -> cnc_sprintf -------------------------------
    text, n_sprintf = re.subn(r"sprintf_s_\d+\(\s*_dest,\s*_size,", "cnc_sprintf(_dest,", text, count=1)
    if n_sprintf != 1:
        raise SystemExit("patch_map_td_output: sprintf_s call site changed")

    text, n_limbo = re.subn(
        r"\(if active_fail \{\s*c\"inactive\"\.as_ptr\(\)\s*\} else \{\s*c\"limbo\"\.as_ptr\(\)\s*\}\)\s*\.into\(\),",
        'CrtArg::Str(if active_fail { c"inactive".as_ptr() } else { c"limbo".as_ptr() }),',
        text, count=1)
    if n_limbo != 1:
        raise SystemExit("patch_map_td_output: limbo CrtArg site changed")

    # --- stable free-function names ---------------------------------------
    free_map = [
        ("Add_CRC_", "Add_CRC"),
        ("Get_Icon_Set_Map_", "Get_Icon_Set_Map"),
        ("GlyphX_Debug_Print_", "GlyphX_Debug_Print"),
        ("Random_Pick_", "Random_Pick"),
    ]
    for prefix, stable in free_map:
        pat = re.compile(r"\b%s\d+\b" % re.escape(prefix))
        found = pat.findall(text)
        if not found:
            raise SystemExit("patch_map_td_output: %s* not found" % prefix)
        text = pat.sub(stable, text)

    # --- globals: LazyCell accesses -> stable accessors --------------------
    globals_map = [
        ("Map", "MouseClass"),
        ("Special", "SpecialClass"),
        ("PlayerPtr", "*mut HouseClass"),
        ("Frame", "i64"),
        ("Debug_Force_Crash", "bool"),
        ("ShareAllyVisibility", "bool"),
        ("MPlayerTiberium", "i32"),
        ("ScenarioInit", "i32"),
        ("GameToPlay", "GameType"),
        ("Aircraft", "AircraftList"),
        ("CellTriggers", "VectorClass_TriggerClass_ptr_"),
    ]
    suffixes = {}
    for name, _ty in globals_map:
        found = sorted(set(re.findall(r"\b%s_\d+\b" % name, text)))
        if len(found) != 1:
            raise SystemExit("patch_map_td_output: global %s suffixes %r" % (name, found))
        suffixes[name] = found[0]

    for name, _ty in globals_map:
        suffixed = suffixes[name]
        text = re.sub(
            r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut %s,?\s*\)\)" % re.escape(suffixed),
            "(*%s_get_mut())" % name, text, flags=re.S)
        text = re.sub(r"&mut \*&raw mut %s\b" % re.escape(suffixed),
                      "%s_get_mut()" % name, text)
        text = re.sub(
            r"std::cell::LazyCell::force_mut\(\s*%s_get_mut\(\),?\s*\)" % name,
            "%s_get_mut()" % name, text)
        if suffixed in text:
            raise SystemExit("patch_map_td_output: %s remains after rewrite" % suffixed)
    if re.search(r"LazyCell::force_mut\(", text):
        raise SystemExit("patch_map_td_output: LazyCell::force_mut remains")
    # --- Frame % count: Frame global stays i64 in generated output, count is i32;
    # original C++ is cnc_long (i32) % int, so cast Frame to i32 (Win32 long width).
    text = replace_n(text,
        "((*Frame_get_mut()) % (count))",
        "(((*Frame_get_mut()) as i32) % (count))",
        1, "Frame rem i32 cast")

    # --- upcasts ------------------------------------------------------------
    text = re.sub(r"(MapClass::\w+\(\s*)(&raw mut \(\*Map_get_mut\(\)\))",
                  r"\1(\2 as *mut MapClass)", text)
    text = re.sub(r"(MapClass::\w+\(\s*)(&raw const \(\*Map_get_mut\(\)\))",
                  r"\1(\2 as *const MapClass)", text)
    text = re.sub(r"(DisplayClass::\w+\(\s*)(&raw mut \(\*Map_get_mut\(\)\))",
                  r"\1(\2 as *mut DisplayClass)", text)
    text = re.sub(r"(VectorClass_CellClass_::\w+\(\s*)(&raw mut \(\*this\))",
                  r"\1(\2 as *mut VectorClass_CellClass_)", text)
    text = re.sub(r"(VectorClass_CellClass_::\w+\(\s*)(&raw const \(\*this\))",
                  r"\1(\2 as *const VectorClass_CellClass_)", text)
    text = re.sub(r"(VectorClass_CellClass_::\w+\(\s*)(this\b)",
                  r"\1(this as *mut VectorClass_CellClass_)", text)
    text = re.sub(r"(VectorClass_CellClass_::\w+\(\s*)(&raw mut \(\*Map_get_mut\(\)\))",
                  r"\1(\2 as *mut VectorClass_CellClass_)", text)
    text = re.sub(r"(VectorClass_CellClass_::\w+\(\s*)(&raw const \(\*Map_get_mut\(\)\))",
                  r"\1(\2 as *const VectorClass_CellClass_)", text)
    text = re.sub(r"(ObjectClass::\w+\(\s*)(&raw const \(\*aircraft\))",
                  r"\1(\2 as *const ObjectClass)", text)
    text = re.sub(r"(TechnoClass::\w+\(\s*)(&raw const \(\*aircraft\))",
                  r"\1(\2 as *const TechnoClass)", text)
    text = replace_n(text, "object = aircraft;", "object = aircraft as *mut ObjectClass;", 1,
                     "aircraft upcast assignment")

    accessor_lines = []
    for name, ty in globals_map:
        accessor_lines.append(
            "pub static mut %s: %s = unsafe { std::mem::zeroed() };\n"
            "#[allow(non_snake_case)]\npub unsafe fn %s_get_mut() -> &'static mut %s { &mut *&raw mut %s }\n"
            % (name, ty, name, ty, name))
    text += "\n// Stable globals (patch_map_td_output).\n" + "".join(accessor_lines)

    # --- MapClass::construct_1 (TD MapClass declares no ctor in MAP.H) -----
    text += '''
// Patch-defined MapClass::construct_1: TD MAP.H declares no MapClass
// ctor, so cpp2rust emits none; the DisplayClass NoInit rebase above
// needs the zeroing of the VectorClass prefix + own fields.
impl MapClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        VectorClass_CellClass_::construct_1(this as *mut VectorClass_CellClass_, x);
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(0);
        (&raw mut (*this).MapCellHeight).write(0);
        (&raw mut (*this).TotalValue).write(0);
        (&raw mut (*this).XSize).write(0);
        (&raw mut (*this).YSize).write(0);
        (&raw mut (*this).Size).write(0);
        (&raw mut (*this).TiberiumGrowth).write([0; 50]);
        (&raw mut (*this).TiberiumGrowthCount).write(0);
        (&raw mut (*this).TiberiumSpread).write([0; 50]);
        (&raw mut (*this).TiberiumSpreadCount).write(0);
        (&raw mut (*this).TiberiumScan).write(0);
        (&raw mut (*this).IsForwardScan).write(0);
        (&raw mut (*this).SaveLoadPadding).write([0; 1024]);
    }
}
'''
    text = fix_operator_index_bounds(text)
    text = fix_debug_force_crash(text)
    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
