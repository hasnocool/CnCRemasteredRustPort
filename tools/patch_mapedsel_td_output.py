#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/MAPEDSEL.CPP (cnc_mapedsel_td).

  * flattens TechnoTypeClass over ObjectTypeClass, the
    ObjectClass -> TechnoClass -> BuildingClass/InfantryClass
    chain, and MapEditClass over MouseClass (cpp2rust drops base
    fields; flattened layouts match the C++ base-first layout);
  * widens MapEditClass's fields for the crate ABI snapshot;
  * renames the suffixed recorder/free functions to stable names
    (the stub TU is translated first, so definitions and call
    sites share the suffixes).

Usage: patch_mapedsel_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mapedsel_td_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if m is None:
        raise SystemExit("patch_mapedsel_td_output: struct %s not found" % name)
    return m.group(1)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Flatten TechnoTypeClass over ObjectTypeClass.
    otype = struct_fields(text, "ObjectTypeClass")
    text = replace_n(text,
        "pub struct TechnoTypeClass {}\n",
        "pub struct TechnoTypeClass {\n%s\n}\n" % otype,
        1, "TechnoTypeClass flatten")

    # Flatten ObjectClass -> TechnoClass -> BuildingClass/InfantryClass.
    obj = struct_fields(text, "ObjectClass")
    tech = struct_fields(text, "TechnoClass")
    text = replace_n(text,
        "pub struct TechnoClass {\n%s\n}" % tech,
        "pub struct TechnoClass {\n%s\n%s\n}" % (obj, tech),
        1, "TechnoClass flatten")
    bldg = struct_fields(text, "BuildingClass")
    text = replace_n(text,
        "pub struct BuildingClass {\n%s\n}" % bldg,
        "pub struct BuildingClass {\n%s\n%s\n%s\n}" % (obj, tech, bldg),
        1, "BuildingClass flatten")
    text = replace_n(text,
        "pub struct InfantryClass {}\n",
        "pub struct InfantryClass {\n%s\n%s\n}\n" % (obj, tech),
        1, "InfantryClass flatten")

    # ObjectTable returns BuildingClass pointers where ObjectClass
    # is expected (Next_Object / Cell_Object stub sites).
    text, n = re.subn(
        r"return \(&mut \(\*ObjectTable_(\d+)_get_mut\(\)\)\s*\[([^\]]*)\]\s*as \*mut BuildingClass\);",
        lambda m: "return (&raw mut (*ObjectTable_%s_get_mut())[%s] as *mut ObjectClass);" % (m.group(1), m.group(2)), text)
    if n != 2:
        raise SystemExit("patch_mapedsel_td_output: ObjectTable casts %d, want 2" % n)
    # Current_Add stub site: ObjectTable element as ObjectClass*.
    text, n = re.subn(
        r"\(&mut \(\*ObjectTable_(\d+)_get_mut\(\)\)\[\(idx\) as usize\]\s*as \*mut BuildingClass\),",
        lambda m: "(&raw mut (*ObjectTable_%s_get_mut())[(idx) as usize] as *mut ObjectClass)," % m.group(1), text)
    if n != 1:
        raise SystemExit("patch_mapedsel_td_output: Current_Add cast %d, want 1" % n)

    # TechnoTypeClass -> ObjectTypeClass upcast at What_Am_I switch.
    text = replace_n(text,
        "ObjectTypeClass::What_Am_I(&raw const (*objtype))",
        "ObjectTypeClass::What_Am_I(&raw const (*objtype) as *const ObjectTypeClass)",
        1, "What_Am_I upcast")

    # COORDINATE (i64) null comparison in Move_Grabbed_Object.
    # cnc_long pin: COORDINATE now i32, normalize spells `(new_coord as i64)`; accept either spelling.
    if text.count("if !((new_coord).is_null()) {") == 1:
        text = replace_n(text, "if !((new_coord).is_null()) {",
                         "if ((new_coord) != 0) {", 1, "new_coord null check")
    else:
        text = replace_n(text, "if !((new_coord as i64).is_null()) {",
                         "if ((new_coord) != 0) {", 1, "new_coord null check")
    # cnc_long pin: `(Default::default() as i32)` cannot infer; shipped spelling infers from target.
    text = replace_n(text, "new_coord = (Default::default() as i32);",
                     "new_coord = Default::default();", 2, "new_coord Default fallback")

    # MouseClass base upcasts.
    text = replace_n(text, "MouseClass::Unselect_All(this)",
                     "MouseClass::Unselect_All(this as *mut MouseClass)", 3,
                     "Unselect_All upcasts")
    text = replace_n(text,
        "            MouseClass::Set_Tactical_Position(\n                this,",
        "            MouseClass::Set_Tactical_Position(\n                this as *mut MouseClass,",
        1, "Set_Tactical_Position upcast")
    # Flatten MapEditClass over MouseClass and widen its fields.
    mouse = struct_fields(text, "MouseClass")
    med = struct_fields(text, "MapEditClass")
    widened = re.sub(r"(?m)^(    )(?!pub )(\w+):", r"\1pub \2:", med)
    text = replace_n(text,
        "pub struct MapEditClass {\n%s\n}" % med,
        "pub struct MapEditClass {\n%s\n%s\n}" % (mouse, widened),
        1, "MapEditClass flatten")

    # Verify_House expects ObjectTypeClass const* (TechnoTypeClass upcast).
    text, n = re.subn(
        r"(MapEditClass::Verify_House\(\s+this,\s+[\w]+,\s+\(unsafe \{.*?ObjectClass::Class_Of\(.*?\)\s*\}\))(\s*,)",
        r"\1 as *const ObjectTypeClass\2", text, flags=re.S)
    if n != 9:
        raise SystemExit("patch_mapedsel_td_output: Verify_House casts %d, want 9" % n)

    # Stable recorder/free-function names.
    text = re.sub(r"\b(CNC_MAPEDSEL_TD_[A-Za-z_]+?)_\d+\b", r"\1", text)
    for name in ("Add_A_Button", "Remove_A_Button", "Cell_Object",
                 "Click_Cell_Calc", "Closest_Free_Spot", "Flag_To_Redraw",
                 "Get_Mouse_X", "Get_Mouse_Y", "Is_Spot_Free",
                 "Override_Mouse_Shape", "Pixel_To_Coord",
                 "Set_Default_Mouse", "XY_Coord", "Coord_X", "Coord_Y",
                 "XY_Cell", "Cell_X", "Cell_Y", "Cell_To_Lepton",
                 "Lepton_To_Cell", "Coord_XCell", "Coord_YCell",
                 "Coord_Cell", "Cell_Coord", "Coord_Whole"):
        text = re.sub(r"\b(%s)_\d+\b" % name, r"\1", text)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
