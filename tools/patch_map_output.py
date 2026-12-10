#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/MAP.CPP (cnc_map).

Asserts the shipped shape, then:
  * flattens TechnoClass/AircraftClass (ObjectClass fields), DisplayClass
    (MapClass fields) and MouseClass (MapClass+DisplayClass fields) --
    cpp2rust drops base fields; the flattened layout matches the C++
    base-first layout, so the implicit upcasts become pointer casts;
  * rebases the flattened constructors onto the base construct_1;
  * rewrites the LazyCell global accesses (Map, Rule, Session, Scen,
    Special, PlayerPtr, Frame, NewINIFormat, Debug_Force_Crash,
    Aircraft, TemplateTypes, MapTriggers, DisplayClass::Layer) to
    stable `_get_mut()` accessors defined at the end of this file;
  * renames the suffixed free recorder functions and CellClass view
    overloads to stable names the crate wrapper implements;
  * casts the two GScreenClass base calls.

Usage: patch_map_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_map_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if not m:
        raise SystemExit("patch_map_output: struct %s not found" % name)
    return m.group(1)


def fix_operator_index_bounds(text: str) -> str:
    # Fix unchecked Data.offset in operator_index_6/7 for VectorClass_CellClass_.
    # Precondition: index must be in [0, Count_) for valid access.
    # On out-of-range, return pointer to static zeroed CellClass to avoid OOB deref.
    old6 = """    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        return &mut (*(*this).Data.offset((index) as isize));
    }"""
    new6 = """    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, Count_) for valid cell access.
        if index < 0 || index >= (*this).Count_ {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &mut ZERO_CELL;
        }
        return &mut (*(*this).Data.offset((index) as isize));
    }"""
    old7 = """    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
        return &(*(*this).Data.offset((index) as isize));
    }"""
    new7 = """    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, Count_) for valid cell access.
        if index < 0 || index >= (*this).Count_ {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &ZERO_CELL;
        }
        return &(*(*this).Data.offset((index) as isize));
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
    map_fields = struct_fields(text, "MapClass")
    display_fields = struct_fields(text, "DisplayClass")

    text = replace_n(text,
        "pub struct TechnoClass {\n    pub House: *mut HouseClass,\n}",
        "pub struct TechnoClass {\n%s\n    pub House: *mut HouseClass,\n}" % object_fields,
        1, "TechnoClass flatten")
    text = replace_n(text,
        "pub struct AircraftClass {}",
        "pub struct AircraftClass {\n%s\n    pub House: *mut HouseClass,\n}" % object_fields,
        1, "AircraftClass flatten")
    text = replace_n(text,
        "pub struct DisplayClass {\n%s\n}" % display_fields,
        "pub struct DisplayClass {\n%s\n%s\n}" % (map_fields, display_fields),
        1, "DisplayClass flatten")
    text = replace_n(text,
        "pub struct MouseClass {}",
        "pub struct MouseClass {\n%s\n%s\n}" % (map_fields, display_fields),
        1, "MouseClass flatten")

    # --- constructors rebase ---------------------------------------------
    # DisplayClass::construct_1: zero the MapClass prefix first.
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
        raise SystemExit("patch_map_output: GScreenClass::One_Time(this) x%d" % n)
    text = text.replace("GScreenClass::One_Time(this)",
                        "GScreenClass::One_Time(this as *mut GScreenClass)")
    n = text.count("GScreenClass::Init_Clear(this)")
    if n != 1:
        raise SystemExit("patch_map_output: GScreenClass::Init_Clear(this) x%d" % n)
    text = text.replace("GScreenClass::Init_Clear(this)",
                        "GScreenClass::Init_Clear(this as *mut GScreenClass)")


    # --- placement-new CellClass: run the stub ctor ------------------------
    # cpp2rust lowers `new (&Data[i]) T()` / `new (&Array[i]) CellClass` to
    # a leaked zeroed box; the shipped ctor defaults (TEMPLATE_NONE,
    # LAND_NONE override, ClearToMove=1, ...) must run instead. The two
    # sites carry identical text; the first is VectorClass::Resize, the
    # second MapClass::Init_Cells.
    block = """                    {
                        let __p: *mut CellClass = Box::leak(Box::new(std::mem::zeroed()));
                        
                        __p
                    };"""
    if text.count(block) != 2:
        raise SystemExit("patch_map_output: cell construction blocks x%d"
                         % text.count(block))
    first = text.index(block)
    text = (text[:first]
            + """                    {
                        CellClass::construct(&raw mut *((*this).Data.offset(i as isize)));
                    }"""
            + text[first + len(block):])
    second = text.index(block)
    text = (text[:second]
            + """                    {
                        CellClass::construct(&raw mut (*MapClass::operator_index_42(this, index as i16)));
                    }"""
            + text[second + len(block):])


    # --- publish MapClass fields for the crate wrapper ---------------------
    for field in ("Array: VectorClass_CellClass_,", "XSize: i32,", "YSize: i32,",
                  "Size: i32,", "Crates: [CrateClass; 256],",
                  "TiberiumGrowth: [i16; 64],", "TiberiumGrowthCount: i32,",
                  "TiberiumGrowthExcess: i32,", "TiberiumSpread: [i16; 64],",
                  "TiberiumSpreadCount: i32,", "TiberiumSpreadExcess: i32,",
                  "TiberiumScan: i16,", "SaveLoadPadding: [u8; 1024],"):
        text = replace_n(text, "\n    %s" % field, "\n    pub %s" % field,
                         3, "publish MapClass.%s" % field)


    # --- Set_Mapped/Set_Visible HousesType overloads -------------------------
    # The numbered overloads are the HouseClass* ones the shipped
    # Shroud_The_Map calls; the plain names are the HousesType overloads.
    for prefix, stable in (("Set_Mapped_", "Set_Mapped"),
                           ("Set_Visible_", "Set_Visible")):
        pat = re.compile(r"\b%s\d+\b" % re.escape(prefix))
        found = pat.findall(text)
        if len(set(found)) != 1:
            raise SystemExit("patch_map_output: %s suffixes %r" % (prefix, found))
        text = pat.sub(stable, text)

    # --- stable free-function names ---------------------------------------
    free_map = [
        ("As_Target_", "As_Target"),
        ("As_Trigger_", "As_Trigger"),
        ("Detach_This_From_All_", "Detach_This_From_All"),
        ("Get_Icon_Set_Map_", "Get_Icon_Set_Map"),
        ("Is_Target_Trigger_", "Is_Target_Trigger"),
        ("On_Update_Map_Cell_", "On_Update_Map_Cell"),
        ("Random_Pick_", "Random_Pick"),
        ("Shake_The_Screen_", "Shake_The_Screen"),
    ]
    for prefix, stable in free_map:
        pat = re.compile(r"\b%s\d+\b" % re.escape(prefix))
        found = pat.findall(text)
        if not found:
            raise SystemExit("patch_map_output: %s* not found" % prefix)
        text = pat.sub(stable, text)

    # --- CellClass view overloads ------------------------------------------
    for old, new in (("Is_Mapped_17", "Is_Mapped_house"),
                     ("Is_Visible_19", "Is_Visible_house"),
                     ("Is_Visible_20", "Is_Visible_type")):
        text = replace_n(text, old, new, text.count(old), old)
        if text.count(new) == 0:
            raise SystemExit("patch_map_output: %s missing" % old)

    # --- globals: LazyCell accesses -> stable accessors --------------------
    globals_map = [
        ("Map", "MouseClass"),
        ("Rule", "RulesClass"),
        ("Session", "SessionClass"),
        ("Scen", "ScenarioClass"),
        ("Special", "SpecialClass"),
        ("PlayerPtr", "*mut HouseClass"),
        ("Frame", "i64"),
        ("NewINIFormat", "i32"),
        ("Debug_Force_Crash", "bool"),
        ("Aircraft", "AircraftList"),
        ("TemplateTypes", "TemplateTypeList"),
        ("MapTriggers", "TriggerList"),
        ("Layer", "[LayerClass; 4]"),
    ]
    suffixes = {}
    for name, _ty in globals_map:
        found = sorted(set(re.findall(r"\b%s_\d+\b" % name, text)))
        if len(found) != 1:
            raise SystemExit("patch_map_output: global %s suffixes %r" % (name, found))
        suffixes[name] = found[0]

    for name, _ty in globals_map:
        suffixed = suffixes[name]
        # (*LazyCell::force_mut(&mut *&raw mut X_N)) -> (*X_get_mut())
        # (the pattern may span lines)
        text = re.sub(
            r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut %s,?\s*\)\)" % re.escape(suffixed),
            "(*%s_get_mut())" % name, text, flags=re.S)
        # &mut *&raw mut X_N -> X_get_mut()   (remaining bare sites)
        text = re.sub(r"&mut \*&raw mut %s\b" % re.escape(suffixed),
                      "%s_get_mut()" % name, text)
        # LazyCell::force_mut(X_get_mut()) leftovers from multiline sites
        text = re.sub(
            r"std::cell::LazyCell::force_mut\(\s*%s_get_mut\(\),?\s*\)" % name,
            "%s_get_mut()" % name, text)
        if suffixed in text:
            raise SystemExit("patch_map_output: %s remains after rewrite" % suffixed)
    if re.search(r"LazyCell::force_mut\(", text):
        raise SystemExit("patch_map_output: LazyCell::force_mut remains")

    # --- upcast the global Map at MapClass/DisplayClass call sites ----------
    text = re.sub(r"(MapClass::\w+\(\s*)(&raw mut \(\*Map_get_mut\(\)\))",
                  r"\1(\2 as *mut MapClass)", text)
    text = re.sub(r"(MapClass::\w+\(\s*)(&raw const \(\*Map_get_mut\(\)\))",
                  r"\1(\2 as *const MapClass)", text)
    text = re.sub(r"(DisplayClass::\w+\(\s*)(&raw mut \(\*Map_get_mut\(\)\))",
                  r"\1(\2 as *mut DisplayClass)", text)


    # --- remaining upcasts ---------------------------------------------------
    text = replace_n(text, "GScreenClass::Flag_To_Redraw(this,",
                     "GScreenClass::Flag_To_Redraw(this as *mut GScreenClass,", 1,
                     "Flag_To_Redraw cast")
    text = re.sub(r"(ObjectClass::\w+\(\s*)(&raw const \(\*aircraft\))",
                  r"\1(\2 as *const ObjectClass)", text)
    text = re.sub(r"(TechnoClass::\w+\(\s*)(&raw const \(\*aircraft\))",
                  r"\1(\2 as *const TechnoClass)", text)
    text = replace_n(text, "object = aircraft;", "object = aircraft as *mut ObjectClass;", 1,
                     "aircraft upcast assignment")
    text = re.sub(r"(MapClass\s*::\s*\w+\s*\(\s*)(&raw const \(\*Map_get_mut\(\)\))",
                  r"\1(\2 as *const MapClass)", text)
    text = re.sub(r"(MapClass\s*::\s*\w+\s*\(\s*)(&raw mut \(\*Map_get_mut\(\)\))",
                  r"\1(\2 as *mut MapClass)", text)


    # --- publish VectorClass storage for the crate wrapper -------------------
    text = replace_n(text, "pub struct VectorClass_CellClass_ {\n    Data:",
                     "pub struct VectorClass_CellClass_ {\n    pub Data:", 1,
                     "publish VectorClass.Data")
    text = replace_n(text, "\n    Count_: i32,\n    Capacity_: i32,\n}",
                     "\n    pub Count_: i32,\n    pub Capacity_: i32,\n}", 1,
                     "publish VectorClass counts")

    accessor_lines = []
    for name, ty in globals_map:
        accessor_lines.append(
            "pub static mut %s: %s = unsafe { std::mem::zeroed() };\n"
            "#[allow(non_snake_case)]\npub unsafe fn %s_get_mut() -> &'static mut %s { &mut *&raw mut %s }\n"
            % (name, ty, name, ty, name))
    text += "\n// Stable globals (patch_map_output).\n" + "".join(accessor_lines)

    text = fix_operator_index_bounds(text)
    text = fix_debug_force_crash(text)
    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
