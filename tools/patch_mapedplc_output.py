#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/MAPEDPLC.CPP (cnc_mapedplc).

  * flattens GadgetClass -> ControlClass -> TextButtonClass /
    ListClass, MouseClass -> MapEditClass, ObjectClass ->
    TechnoClass -> BuildingClass / InfantryClass, and
    ObjectTypeClass -> its nine subclasses (cpp2rust drops base
    fields; flattened layouts match the C++ base-first layout);
  * casts the upcast sites the flattening exposes (Add_Tail
    receivers, commands assignment, Turn_On/Turn_Off buttons,
    MouseClass methods on MapEditClass, the Objects[] store);
  * renames the suffixed recorder functions to stable names
    (the stub TU is translated first, so definitions and call
    sites share the suffixes).

Usage: patch_mapedplc_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mapedplc_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if m is None:
        raise SystemExit("patch_mapedplc_output: struct %s not found" % name)
    return m.group(1)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Flatten GadgetClass -> ControlClass -> TextButtonClass/ListClass.
    gadget = struct_fields(text, "GadgetClass")
    text = replace_n(text,
        "pub struct ControlClass {\n    pub Next: *mut ControlClass,\n}\n",
        "pub struct ControlClass {\n%s\n    pub Next: *mut ControlClass,\n}\n" % gadget,
        1, "ControlClass flatten")
    text = replace_n(text,
        "pub struct TextButtonClass {}\n",
        "pub struct TextButtonClass {\n%s\n    pub Next: *mut ControlClass,\n}\n" % gadget,
        1, "TextButtonClass flatten")
    list_fields = struct_fields(text, "ListClass")
    text = replace_n(text,
        "pub struct ListClass {\n%s\n}" % list_fields,
        "pub struct ListClass {\n%s\n%s\n}" % (gadget, list_fields),
        1, "ListClass flatten")

    # Flatten MouseClass -> MapEditClass.
    mouse = struct_fields(text, "MouseClass")
    med = struct_fields(text, "MapEditClass")
    text = replace_n(text,
        "pub struct MapEditClass {\n%s\n}" % med,
        "pub struct MapEditClass {\n%s\n%s\n}" % (mouse, med),
        1, "MapEditClass flatten")

    # Flatten ObjectClass -> TechnoClass -> BuildingClass/InfantryClass.
    obj = struct_fields(text, "ObjectClass")
    tech = struct_fields(text, "TechnoClass")
    text = replace_n(text,
        "pub struct TechnoClass {\n%s\n}" % tech,
        "pub struct TechnoClass {\n%s\n%s\n}" % (obj, tech),
        1, "TechnoClass flatten")
    text = replace_n(text,
        "pub struct BuildingClass {}\n",
        "pub struct BuildingClass {\n%s\n%s\n}\n" % (obj, tech),
        1, "BuildingClass flatten")
    text = replace_n(text,
        "pub struct InfantryClass {}\n",
        "pub struct InfantryClass {\n%s\n%s\n}\n" % (obj, tech),
        1, "InfantryClass flatten")

    # Flatten ObjectTypeClass -> the nine edit subclasses.
    otype = struct_fields(text, "ObjectTypeClass")
    for name in ("TemplateTypeClass", "OverlayTypeClass", "SmudgeTypeClass",
                 "TerrainTypeClass", "UnitTypeClass", "InfantryTypeClass",
                 "VesselTypeClass", "BuildingTypeClass", "AircraftTypeClass"):
        text = replace_n(text,
            "pub struct %s {}\n" % name,
            "pub struct %s {\n%s\n}\n" % (name, otype),
            1, "%s flatten" % name)

    # Upcasts exposed by flattening.
    text = replace_n(text,
        "commands = (&mut nextbtn as *mut TextButtonClass);",
        "commands = ((&raw mut nextbtn) as *mut ControlClass);",
        1, "commands assignment")
    text, n = re.subn(
        r"ControlClass::Add_Tail\(&raw mut (\w+),",
        r"ControlClass::Add_Tail((&raw mut \1) as *mut ControlClass,", text)
    if n != 13:
        raise SystemExit("patch_mapedplc_output: Add_Tail casts %d, want 13" % n)
    text, n = re.subn(
        r"GadgetClass::Turn_(On|Off)\(&raw mut (\w+)\)",
        r"GadgetClass::Turn_\1((&raw mut \2) as *mut GadgetClass)", text)
    if n == 0:
        raise SystemExit("patch_mapedplc_output: Turn_On/Off casts 0")
    for meth in ("Render", "Set_Cursor_Pos"):
        text, n = re.subn(
            r"MouseClass::%s\(this\)" % meth,
            "MouseClass::%s(this as *mut MouseClass)" % meth, text)
        if n == 0:
            raise SystemExit("patch_mapedplc_output: MouseClass::%s casts 0" % meth)
    text, n = re.subn(
        r"MouseClass::Set_Cursor_Shape\(this,",
        "MouseClass::Set_Cursor_Shape(this as *mut MouseClass,", text)
    if n == 0:
        raise SystemExit("patch_mapedplc_output: Set_Cursor_Shape casts 0")
    text, n = re.subn(
        r"MouseClass::operator_index\(&raw mut \(\*this\),",
        "MouseClass::operator_index(this as *mut MouseClass,", text)
    if n == 0:
        raise SystemExit("patch_mapedplc_output: operator_index casts 0")
    text, n = re.subn(
        r"MouseClass::Overpass\(this\)",
        "MouseClass::Overpass(this as *mut MouseClass)", text)
    # Objects[] store in Prep_For_Add_Category.
    text = replace_n(text,
        ".Objects[(idx) as usize] = (&mut (*ObjectTable_34_get_mut())[(*ObjectCursor_42_get_mut()) as usize]\n                                as *mut TemplateTypeClass);",
        ".Objects[(idx) as usize] = (&raw const (*ObjectTable_34_get_mut())[(*ObjectCursor_42_get_mut()) as usize] as *const ObjectTypeClass);",
        1, "Objects store cast")

    text = replace_n(text,
        "ObjectTypeClass::Create_One_Of(\n                        &raw const (*objtype),",
        "ObjectTypeClass::Create_One_Of(\n                        (&raw const (*objtype) as *const ObjectTypeClass),",
        1, "Create_One_Of upcast")
    text = replace_n(text,
        "ObjectClass::Unlimbo(\n                        &raw mut (*obj),",
        "ObjectClass::Unlimbo(\n                        (&raw mut (*obj) as *mut ObjectClass),",
        1, "Unlimbo upcast")

    # COORDINATE (i64) null comparison in Place_Object infantry path.
    # cnc_long pin: COORDINATE now i32, normalize spells `(obj_coord as i64)`; accept either spelling.
    if text.count("if (obj_coord).is_null() {") == 1:
        text = replace_n(text, "if (obj_coord).is_null() {",
                         "if ((obj_coord) == 0) {", 1, "obj_coord null check")
    else:
        text = replace_n(text, "if (obj_coord as i64).is_null() {",
                         "if ((obj_coord) == 0) {", 1, "obj_coord null check")
    # cnc_long pin: `(Default::default() as i32)` cannot infer; shipped spelling infers from target.
    text = replace_n(text, "obj_coord = (Default::default() as i32);",
                     "obj_coord = Default::default();", 1, "obj_coord Default fallback")
    # Non-Copy array touch in init-globals.
    text = replace_n(text, "    *PooledObjects_36_get();\n",
                     "    PooledObjects_36_get();\n", 1, "PooledObjects init touch")

    text = replace_n(text,
        "        return (obj);\n    }\npub unsafe fn Prep_For_Add_Category",
        "        return (obj as *mut ObjectClass);\n    }\npub unsafe fn Prep_For_Add_Category",
        1, "Create_One_Of return cast")

    # cpp2rust drops ~ObjectClass; the recorder counts deletes
    # through Drop impls (delete lowers to drop(Box::from_raw(..))).
    drop_impls = (
        "impl Drop for ObjectClass {\n"
        "    fn drop(&mut self) {\n"
        "        unsafe {\n"
        "            (*record_23_get_mut()).ObjectDeleteCalls += 1;\n"
        "            (*record_23_get_mut()).LastDeletedTemplate = self.TemplateIdx;\n"
        "        }\n"
        "    }\n"
        "}\n"
        "impl Drop for TechnoClass {\n"
        "    fn drop(&mut self) {\n"
        "        unsafe {\n"
        "            (*record_23_get_mut()).ObjectDeleteCalls += 1;\n"
        "            (*record_23_get_mut()).LastDeletedTemplate = self.TemplateIdx;\n"
        "        }\n"
        "    }\n"
        "}\n"
        "impl Drop for BuildingClass {\n"
        "    fn drop(&mut self) {\n"
        "        unsafe {\n"
        "            (*record_23_get_mut()).ObjectDeleteCalls += 1;\n"
        "            (*record_23_get_mut()).LastDeletedTemplate = self.TemplateIdx;\n"
        "        }\n"
        "    }\n"
        "}\n"
        "impl Drop for InfantryClass {\n"
        "    fn drop(&mut self) {\n"
        "        unsafe {\n"
        "            (*record_23_get_mut()).ObjectDeleteCalls += 1;\n"
        "            (*record_23_get_mut()).LastDeletedTemplate = self.TemplateIdx;\n"
        "        }\n"
        "    }\n"
        "}\n"
    )
    text = replace_n(text, "\nimpl ObjectClass {\n", "\n" + drop_impls + "impl ObjectClass {\n", 1, "ObjectClass Drop impls")

    text = replace_n(text,
        "#[derive(Copy, Clone)]\npub struct TechnoClass {",
        "#[derive(Clone)]\npub struct TechnoClass {",
        1, "TechnoClass Copy derive")
    text = replace_n(text,
        "#[derive(Copy, Clone, Default)]\npub struct BuildingClass {",
        "#[derive(Clone, Default)]\npub struct BuildingClass {",
        1, "BuildingClass Copy derive")
    text = replace_n(text,
        "#[derive(Copy, Clone, Default)]\npub struct InfantryClass {",
        "#[derive(Clone, Default)]\npub struct InfantryClass {",
        1, "InfantryClass Copy derive")

    # Stable recorder names.
    text = re.sub(r"\b(CNC_MAPEDPLC_[A-Za-z_]+?)_\d+\b", r"\1", text)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
