#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/MAPEDIT.CPP (cnc_mapedit).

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

Usage: patch_mapedit_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mapedit_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if m is None:
        raise SystemExit("patch_mapedit_output: struct %s not found" % name)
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

    # Flatten MouseClass -> MapEditClass (unless already flattened).
    mouse = struct_fields(text, "MouseClass")
    med = struct_fields(text, "MapEditClass")
    if "pub TacticalCoord" not in med:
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
    bldg = struct_fields(text, "BuildingClass")
    text = replace_n(text,
        "pub struct BuildingClass {\n%s\n}" % bldg,
        "pub struct BuildingClass {\n%s\n%s\n%s\n}" % (obj, tech, bldg),
        1, "BuildingClass flatten")
    unit = struct_fields(text, "UnitClass")
    text = replace_n(text,
        "pub struct UnitClass {\n%s\n}" % unit,
        "pub struct UnitClass {\n%s\n%s\n%s\n}" % (obj, tech, unit),
        1, "UnitClass flatten")
    otype = struct_fields(text, "ObjectTypeClass")
    ttype = struct_fields(text, "TechnoTypeClass")
    text = replace_n(text,
        "pub struct TechnoTypeClass {\n%s\n}" % ttype,
        "pub struct TechnoTypeClass {\n%s\n%s\n}" % (otype, ttype),
        1, "TechnoTypeClass flatten")
    text = replace_n(text,
        "pub struct InfantryClass {}\n",
        "pub struct InfantryClass {\n%s\n%s\n}\n" % (obj, tech),
        1, "InfantryClass flatten")

    # Flatten ObjectTypeClass -> the nine edit subclasses.
    otype = struct_fields(text, "ObjectTypeClass")
    btype = struct_fields(text, "BuildingTypeClass")
    text = replace_n(text,
        "pub struct BuildingTypeClass {\n%s\n}" % btype,
        "pub struct BuildingTypeClass {\n%s\n%s\n}" % (otype, btype),
        1, "BuildingTypeClass flatten")
    for name in ("TemplateTypeClass", "OverlayTypeClass", "SmudgeTypeClass",
                 "TerrainTypeClass", "UnitTypeClass", "InfantryTypeClass",
                 "VesselTypeClass", "AircraftTypeClass"):
        text = replace_n(text,
            "pub struct %s {}\n" % name,
            "pub struct %s {\n%s\n}\n" % (name, otype),
            1, "%s flatten" % name)

    # Flatten GadgetClass -> GaugeClass -> TriColorGaugeClass,
    # Dial8Class, TextLabelClass, EditClass (via ControlClass).
    gauge = struct_fields(text, "GaugeClass")
    text = replace_n(text,
        "pub struct GaugeClass {\n%s\n}" % gauge,
        "pub struct GaugeClass {\n%s\n%s\n}" % (gadget, gauge),
        1, "GaugeClass flatten")
    text = replace_n(text,
        "pub struct TriColorGaugeClass {}\n",
        "pub struct TriColorGaugeClass {\n%s\n%s\n}\n" % (gadget, gauge),
        1, "TriColorGaugeClass flatten")
    dial = struct_fields(text, "Dial8Class")
    text = replace_n(text,
        "pub struct Dial8Class {\n%s\n}" % dial,
        "pub struct Dial8Class {\n%s\n%s\n}" % (gadget, dial),
        1, "Dial8Class flatten")
    text = replace_n(text,
        "pub struct TextLabelClass {}\n",
        "pub struct TextLabelClass {\n%s\n}\n" % gadget,
        1, "TextLabelClass flatten")
    text = replace_n(text,
        "pub struct EditClass {}\n",
        "pub struct EditClass {\n%s\n    pub Next: *mut ControlClass,\n}\n" % gadget,
        1, "EditClass flatten")

    # Upcasts exposed by flattening (generic sites).
    text, n = re.subn(
        r"\(&mut (\w+) as \*mut TextButtonClass\)",
        r"((&raw mut \1) as *mut ControlClass)", text)
    text, n = re.subn(
        r"ControlClass::Add_Tail\(&raw mut (\w+),",
        r"ControlClass::Add_Tail((&raw mut \1) as *mut ControlClass,", text)
    text, n = re.subn(
        r"MouseClass::Render\(this\)",
        "MouseClass::Render(this as *mut MouseClass)", text)
    text, n = re.subn(
        r"MouseClass::operator_index\(&raw mut \(\*this\),",
        "MouseClass::operator_index(this as *mut MouseClass,", text)
    text, n = re.subn(
        r"MouseClass::operator_index\(&raw mut \(\*\(self as \*mut MapEditClass\)\),",
        "MouseClass::operator_index((self as *mut MapEditClass) as *mut MouseClass,", text)
    text, n = re.subn(
        r"MouseClass::(Set_Cursor_Pos\w*|Set_Cursor_Shape|Overpass)\(this,",
        r"MouseClass::\1(this as *mut MouseClass,", text)
    text, n = re.subn(
        r"MouseClass::(Set_Cursor_Pos\w*|Set_Cursor_Shape|Overpass)\(\(self as \*mut MapEditClass\),",
        r"MouseClass::\1((self as *mut MapEditClass) as *mut MouseClass,", text)
    text, n = re.subn(
        r"MouseClass::(Set_Cursor_Pos\w*|Set_Cursor_Shape|Overpass)\(this\)",
        r"MouseClass::\1(this as *mut MouseClass)", text)
    text, n2 = re.subn(
        r"\.Objects\[\(idx\) as usize\] = \(&mut \(\*ObjectTable_(\d+)_get_mut\(\)\)\[\(\*ObjectCursor_(\d+)_get_mut\(\)\) as usize\]\s+as \*mut TemplateTypeClass\);",
        r".Objects[(idx) as usize] = (&raw const (*ObjectTable_\1_get_mut())[(*ObjectCursor_\2_get_mut()) as usize] as *const ObjectTypeClass);",
        text)
    if n2 != 1:
        raise SystemExit("patch_mapedit_output: Objects store cast %d, want 1" % n2)
    text = replace_n(text,
        "        return (obj);\n",
        "        return (obj as *mut ObjectClass);\n",
        1, "Create_One_Of return cast")

    # Turn_On/Turn_Off on TextButtonClass fields: wrap the raw arg.
    lines = text.splitlines(True)
    for i, line in enumerate(lines):
        if "GadgetClass::Turn_" in line and "as *mut GadgetClass" not in line and "&raw mut" in line:
            line = line.replace("(&raw mut ", "((&raw mut ", 1)
            idx = line.rfind("))")
            if idx >= 0:
                line = line[:idx] + ") as *mut GadgetClass))" + line[idx+2:]
            lines[i] = line
    text = "".join(lines)

    # cpp2rust drops ~ObjectClass; the recorder counts deletes
    # through Drop impls (delete lowers to drop(Box::from_raw(..))).
    drop_impls = (
        "impl Drop for ObjectClass {\n"
        "    fn drop(&mut self) {\n"
        "        unsafe {\n"
        "            (*record_28_get_mut()).ObjectDeleteCalls += 1;\n"
        "            (*record_28_get_mut()).LastDeletedTemplate = self.TemplateIdx;\n"
        "        }\n"
        "    }\n"
        "}\n"
        "impl Drop for TechnoClass {\n"
        "    fn drop(&mut self) {\n"
        "        unsafe {\n"
        "            (*record_28_get_mut()).ObjectDeleteCalls += 1;\n"
        "            (*record_28_get_mut()).LastDeletedTemplate = self.TemplateIdx;\n"
        "        }\n"
        "    }\n"
        "}\n"
        "impl Drop for BuildingClass {\n"
        "    fn drop(&mut self) {\n"
        "        unsafe {\n"
        "            (*record_28_get_mut()).ObjectDeleteCalls += 1;\n"
        "            (*record_28_get_mut()).LastDeletedTemplate = self.TemplateIdx;\n"
        "        }\n"
        "    }\n"
        "}\n"
        "impl Drop for InfantryClass {\n"
        "    fn drop(&mut self) {\n"
        "        unsafe {\n"
        "            (*record_28_get_mut()).ObjectDeleteCalls += 1;\n"
        "            (*record_28_get_mut()).LastDeletedTemplate = self.TemplateIdx;\n"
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
        "#[derive(Copy, Clone)]\npub struct BuildingClass {",
        "#[derive(Clone)]\npub struct BuildingClass {",
        1, "BuildingClass Copy derive")
    text = replace_n(text,
        "#[derive(Copy, Clone, Default)]\npub struct InfantryClass {",
        "#[derive(Clone, Default)]\npub struct InfantryClass {",
        1, "InfantryClass Copy derive")

    text = replace_n(text,
        "((*this).Items[(i) as usize)) == ((*(object)))",
        "((*this).Items[(i) as usize] == (*(object)))",
        1, "Delete comparison parens")

    # MapEditClass Default: generated initializer omits the
    # flattened MouseClass fields.
    text = replace_n(text,
        "            MapEditClass {\n                Objects: [std::ptr::null(); 64],",
        "            MapEditClass {\n                TacticalCoord: 0_i32,\n                ZoneCell: 0_i32,\n                ZoneOffset: 0_i16,\n                TacPixelX: 0_i32,\n                TacPixelY: 0_i32,\n                TacLeptonWidth: 0_i16,\n                TacLeptonHeight: 0_i16,\n                PendingObjectPtr: std::ptr::null_mut(),\n                PendingObject: std::ptr::null(),\n                PendingHouse: (0 as c_char),\n                TotalValue: 0_i32,\n                CurrentCell: 0_i32,\n                Objects: [std::ptr::null(); 64],",
        1, "MapEditClass Default fields")
    # Delete comparison: field-wise (no PartialEq on BaseNodeClass).
    text = replace_n(text,
        "((*this).Items[(i) as usize] == (*(object)))",
        "(((*this).Items[(i) as usize].Type == (*(object)).Type) && ((*this).Items[(i) as usize].Cell == (*(object)).Cell) && ((*this).Items[(i) as usize].Building == (*(object)).Building))",
        1, "Delete field comparison")
    # Class_Of upcast in Mouse_Moved.
    text = replace_n(text,
        "objtype = (unsafe { ObjectClass::Class_Of(&raw mut (*(*this).GrabbedObject)) });",
        "objtype = (unsafe { ObjectClass::Class_Of(&raw mut (*(*this).GrabbedObject)) } as *const ObjectTypeClass);",
        1, "Class_Of upcast")
    # Fatal's libc::printf -> crate shim (added in lib.rs).
    text = text.replace("libc::printf(", "cnc_printf(")
    # MouseClass::Unselect_All / Set_Tactical_Position casts.
    text, n = re.subn(
        r"MouseClass::(Unselect_All|Set_Tactical_Position)\(this([,)])",
        r"MouseClass::\1(this as *mut MouseClass\2", text)
    # Add/Remove_A_Button argument casts (line-wise, like Turn_).
    lines = text.splitlines(True)
    for i, line in enumerate(lines):
        if "_A_Button_" in line and "&mut (*" in line and "as *mut GadgetClass" not in line:
            line = line.replace("(&mut ", "((&raw mut ", 1)
            idx = line.rfind("))")
            if idx >= 0:
                line = line[:idx] + ") as *mut GadgetClass))" + line[idx+2:]
            lines[i] = line
    text = "".join(lines)

    text = text.replace(
        "MouseClass::Render((self as *mut MapEditClass))",
        "MouseClass::Render((self as *mut MapEditClass) as *mut MouseClass)")
    text, n = re.subn(
        r"MouseClass::(Set_Tactical_Position|operator_index)\(\s*\n?\s*\(self as \*mut MapEditClass\),",
        r"MouseClass::\1((self as *mut MapEditClass) as *mut MouseClass,", text)
    text = replace_n(text,
        "GaugeClass::Set_Value(&raw mut (*(*this).HealthGauge),",
        "GaugeClass::Set_Value((&raw mut (*(*this).HealthGauge)) as *mut GaugeClass,",
        2, "HealthGauge Set_Value casts")
    text, n = re.subn(
        r"GaugeClass::Set_Maximum\(&raw mut \(\*self\.HealthGauge\),",
        "GaugeClass::Set_Maximum((&raw mut (*self.HealthGauge)) as *mut GaugeClass,", text)
    text = replace_n(text,
        "ObjectTypeClass::What_Am_I(&raw const (*objtype))",
        "ObjectTypeClass::What_Am_I(&raw const (*objtype) as *const ObjectTypeClass)",
        2, "What_Am_I upcast")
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

    # Remaining upcasts + visibility for the virtual methods
    # lib.rs calls (generated as private inherent methods).
    text, n = re.subn(
        r"MouseClass::Set_Tactical_Position\(\s*\n?\s*this,",
        "MouseClass::Set_Tactical_Position(this as *mut MouseClass,", text)
    text, n = re.subn(
        r"MouseClass::operator_index\(\s*\n?\s*&raw mut \(\*\(self as \*mut MapEditClass\)\),",
        "MouseClass::operator_index((self as *mut MapEditClass) as *mut MouseClass,", text)
    text = text.replace(
        "ObjectClass::Mark(&raw mut (*building), 3)",
        "ObjectClass::Mark((&raw mut (*building)) as *mut ObjectClass, 3)")
    text = text.replace(
        "GaugeClass::Get_Value(&raw const (*self.HealthGauge))",
        "GaugeClass::Get_Value((&raw const (*self.HealthGauge)) as *const GaugeClass)")
    text = text.replace("TickCountClass::to_u64(", "TickCountClass::to_u64_2(")
    # cnc_long pin: TickCount now cnc_ulong -> to_u32_2 definition, unsuffixed call.
    text = text.replace("TickCountClass::to_u32(", "TickCountClass::to_u32_2(")
    text = replace_n(text, "(tptr).into(),", "CrtArg::Str(tptr),", 1, "sprintf %s arg")
    text, n = re.subn(
        r"(?m)^(\s*)unsafe fn (One_Time|Init_IO|AI|Draw_It|Scroll_Map|Read_INI|Write_INI|Detach)\(",
        r"\1pub unsafe fn \2(", text)
    if n < 8:
        raise SystemExit("patch_mapedit_output: pub virtuals %d, want >=8" % n)

    text = replace_n(text,
        "let wayname: [c_char; 4] = [(0 as c_char); 4];",
        "let mut wayname: [c_char; 4] = [(0 as c_char); 4];",
        1, "wayname mutability")

    text = replace_n(text,
        "let buf: [c_char; 40] = [(0 as c_char); 40];",
        "let mut buf: [c_char; 40] = [(0 as c_char); 40];",
        1, "Draw_It buf mutability")
    text, n = re.subn(r"(?m)^    \*PooledObjects_\d+_get\(\);$",
                      lambda m: m.group(0).replace("*PooledObjects", "PooledObjects"), text)
    if n != 1:
        raise SystemExit("patch_mapedit_output: PooledObjects touch %d, want 1" % n)

    # PooledObjects is BuildingClass[8]: ObjectClass*-typed
    # return/store sites need the ObjectClass cast.
    text, n = re.subn(
        r"\(&mut \(\*PooledObjects_(\d+)_get_mut\(\)\)\s*\[([^\]]*)\]\s*as \*mut BuildingClass\)",
        r"(&raw mut (*PooledObjects_\1_get_mut())[\2] as *mut ObjectClass)",
        text)

    text, n = re.subn(
        r"as \*mut ObjectClass\)\)\s*\n\s*\.PrimaryFacing;",
        "as *mut TechnoClass))\n            .PrimaryFacing;", text)
    if n != 1:
        raise SystemExit("patch_mapedit_output: PrimaryFacing cast %d, want 1" % n)

    text, n = re.subn(
        r"\.Building = \(&raw mut \(\*PooledObjects_\d+_get_mut\(\)\)\[\(pooled_idx\) as usize\] as \*mut ObjectClass\);",
        lambda m: m.group(0).replace("as *mut ObjectClass", "as *mut BuildingClass"), text)
    if n != 1:
        raise SystemExit("patch_mapedit_output: Building field cast %d, want 1" % n)

    # Parent virtual calls generated as recursive self-calls:
    # qualify them to MouseClass (flattened layout, same address).
    _up = "(self as *mut MapEditClass as *mut MouseClass)"
    text = text.replace("self.One_Time()",
        "MouseClass::One_Time(&mut *%s)" % _up)
    text = text.replace("self.Init_IO()",
        "MouseClass::Init_IO(&mut *%s)" % _up)
    text = text.replace("self.AI(input, x, y)",
        "MouseClass::AI(&mut *%s, input, x, y)" % _up)
    text = text.replace("self.Draw_It(forced)",
        "MouseClass::Draw_It(&mut *%s, forced)" % _up)
    text = text.replace("self.Scroll_Map(facing, distance, really)",
        "MouseClass::Scroll_Map(&mut *%s, facing, distance, really)" % _up)
    text = text.replace("self.Read_INI(ini)",
        "MouseClass::Read_INI(&mut *%s, ini)" % _up)
    text = text.replace("self.Write_INI(ini)",
        "MouseClass::Write_INI(&mut *%s, ini)" % _up)

    # Stable recorder names.
    text = re.sub(r"\b(CNC_MAPEDIT_[A-Za-z_]+?)_\d+\b", r"\1", text)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
