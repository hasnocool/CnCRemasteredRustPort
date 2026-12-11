#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/MAPEDPLC.CPP (cnc_mapedplc_td).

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

Usage: patch_mapedplc_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mapedplc_td_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if m is None:
        raise SystemExit("patch_mapedplc_td_output: struct %s not found" % name)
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
        "commands = (&mut neutbtn as *mut TextButtonClass);",
        "commands = ((&raw mut neutbtn) as *mut ControlClass);",
        1, "commands assignment")
    text, n = re.subn(
        r"ControlClass::Add_Tail\(&raw mut (\w+),",
        r"ControlClass::Add_Tail((&raw mut \1) as *mut ControlClass,", text)
    if n != 18:
        raise SystemExit("patch_mapedplc_td_output: Add_Tail casts %d, want 18" % n)
    text, n = re.subn(
        r"GadgetClass::Turn_(On|Off)\(&raw mut (\w+)\)",
        r"GadgetClass::Turn_\1((&raw mut \2) as *mut GadgetClass)", text)
    if n == 0:
        raise SystemExit("patch_mapedplc_td_output: Turn_On/Off casts 0")
    for meth in ("Render", "Set_Cursor_Pos"):
        text, n = re.subn(
            r"MouseClass::%s\(this\)" % meth,
            "MouseClass::%s(this as *mut MouseClass)" % meth, text)
        if n == 0:
            raise SystemExit("patch_mapedplc_td_output: MouseClass::%s casts 0" % meth)
    text, n = re.subn(
        r"MouseClass::Set_Cursor_Shape\(this,",
        "MouseClass::Set_Cursor_Shape(this as *mut MouseClass,", text)
    if n == 0:
        raise SystemExit("patch_mapedplc_td_output: Set_Cursor_Shape casts 0")
    text, n = re.subn(
        r"MouseClass::operator_index\(&raw mut \(\*this\),",
        "MouseClass::operator_index(this as *mut MouseClass,", text)
    if n == 0:
        raise SystemExit("patch_mapedplc_td_output: operator_index casts 0")
    text, n = re.subn(
        r"MouseClass::Overpass\(this\)",
        "MouseClass::Overpass(this as *mut MouseClass)", text)
    # Objects[] store in Prep_For_Add_Category.
    text, n2 = re.subn(
        r"\.Objects\[\(idx\) as usize\] = \(&mut \(\*ObjectTable_(\d+)_get_mut\(\)\)\[\(\*ObjectCursor_(\d+)_get_mut\(\)\) as usize\]\s+as \*mut TemplateTypeClass\);",
        r".Objects[(idx) as usize] = (&raw const (*ObjectTable_\1_get_mut())[(*ObjectCursor_\2_get_mut()) as usize] as *const ObjectTypeClass);",
        text)
    if n2 != 1:
        raise SystemExit("patch_mapedplc_td_output: Objects store cast %d, want 1" % n2)
    text = replace_n(text,
        "ObjectTypeClass::Create_One_Of(\n                        &raw const (*objtype),",
        "ObjectTypeClass::Create_One_Of(\n                        (&raw const (*objtype) as *const ObjectTypeClass),",
        1, "Create_One_Of upcast")
    text = replace_n(text,
        "ObjectClass::Unlimbo(\n                        &raw mut (*obj),",
        "ObjectClass::Unlimbo(\n                        (&raw mut (*obj) as *mut ObjectClass),",
        1, "Unlimbo upcast")

    # COORDINATE (i64) null comparison in Place_Object infantry path.
    # normalize now spells the cast explicitly (`(obj_coord as i64)`),
    # which has no `is_null` on i64; accept either spelling.
    if text.count("if (obj_coord).is_null() {") == 1:
        text = replace_n(text, "if (obj_coord).is_null() {",
                         "if ((obj_coord) == 0) {", 1, "obj_coord null check")
    else:
        text = replace_n(text, "if (obj_coord as i64).is_null() {",
                         "if ((obj_coord) == 0) {", 1, "obj_coord null check")
    # normalize now spells the fallback as `(Default::default() as i32)`,
    # which cannot infer the Default type; the shipped spelling infers
    # i32 from the assignment target.
    text = replace_n(text, "obj_coord = (Default::default() as i32);",
                     "obj_coord = Default::default();", 1,
                     "obj_coord Default fallback")
    text, n = re.subn(r"(?m)^    \*PooledObjects_\d+_get\(\);$",
                      lambda m: m.group(0).replace("*PooledObjects", "PooledObjects"), text)
    if n != 1:
        raise SystemExit("patch_mapedplc_td_output: PooledObjects touch %d, want 1" % n)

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
    _rs = re.search(r"record_(\d+)_get_mut", text).group(1)
    drop_impls = drop_impls.replace("record_23", "record_" + _rs)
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

    # object_unsafe!(name, Ctor::construct_N(args)) stack-object
    # constructions (TD dialog buttons): expand inline.
    _lines = text.splitlines(True)
    _out = []
    _pending = False
    _name = None
    _n_macro = 0
    _construct = False
    for _line in _lines:
        if "object_unsafe!(" in _line:
            _n_macro += 1
            _pending = True
            continue
        if _pending and _name is None:
            _m = re.match(r"\s*(\w+),\s*$", _line)
            if _m:
                _name = _m.group(1)
                _indent = _line[:len(_line) - len(_line.lstrip())]
                _out.append("%slet mut %s: TextButtonClass = unsafe { std::mem::zeroed() };\n" % (_indent, _name))
                continue
        if _construct and _line.strip() == ");" and len(_line) - len(_line.lstrip()) == 8:
            _out.append("        ;\n")
            _construct = False
            continue
        if _pending and _name is not None and "TextButtonClass::construct_" in _line:
            _line = re.sub(r"TextButtonClass::construct_(\d+)\(",
                           r"TextButtonClass::construct_\1(&raw mut %s, " % _name, _line, count=1)
            _pending = False
            _name = None
            _construct = True
        _out.append(_line)
    text = "".join(_out)
    if _n_macro == 0:
        # normalize_cpp2rust.py's `_expand_object_unsafe` already rewrote
        # every `object_unsafe!(name, TextButtonClass::construct_N(args))`
        # to the zeroed-local + `construct_N(&raw mut name, args)` form
        # before this patch runs (see the loaddlg precedent in
        # patch_loaddlg_output.py), so the loop above found no macros.
        # Canonicalise the bare `std::mem::zeroed()` locals to the shipped
        # `unsafe { std::mem::zeroed() }` spelling and require all 19.
        text, _n_zeroed = re.subn(
            r"let mut (\w+): TextButtonClass = std::mem::zeroed\(\);",
            r"let mut \1: TextButtonClass = unsafe { std::mem::zeroed() };",
            text)
        if _n_zeroed != 19:
            raise SystemExit(
                "patch_mapedplc_td_output: expanded TextButtonClass "
                "zeroed sites %d, want 19" % _n_zeroed)
    elif _n_macro != 19:
        raise SystemExit("patch_mapedplc_td_output: object_unsafe sites %d, want 19" % _n_macro)

    text, n = re.subn(
        r"(MapEditClass::Set_House_Buttons\((?:[^)]|\n)*?)commands,",
        r"\1(commands as *mut GadgetClass),", text)
    text = replace_n(text,
        "GadgetClass::Turn_On(&raw mut (*btn))",
        "GadgetClass::Turn_On((&raw mut (*btn)) as *mut GadgetClass)",
        1, "Turn_On btn cast")
    text = replace_n(text,
        "GadgetClass::Turn_Off(&raw mut (*btn))",
        "GadgetClass::Turn_Off((&raw mut (*btn)) as *mut GadgetClass)",
        1, "Turn_Off btn cast")

    # Stable recorder names.
    text = re.sub(r"\b(CNC_MAPEDPLC_TD_[A-Za-z_]+?)_\d+\b", r"\1", text)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
