#!/usr/bin/env python3
"""Patch the translated Tiberian Dawn `TemplateClass`.

`TIBERIANDAWN/TEMPLATE.CPP` is 127 own live lines: `Read_INI`, `Write_INI`,
the two constructors, `As_Target`, `Init`, `Mark` and the pool operators.

The pass restores the `ObjectTypeClass` prefix, the base padding, the base
constructor and dispatch, the pool `new` in `Read_INI`, the `Init` body, the
`delete this` hook and the `CrtArg::Str` arguments.

Usage: patch_template_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

SHIPPED = {
    "RTTIType_RTTI_TEMPLATE": 20,
    "RTTIType_RTTI_TEMPLATETYPE": 21,
    "MarkType_MARK_UP": 0,
    "MarkType_MARK_DOWN": 1,
    "TemplateType_TEMPLATE_CLEAR1": 0,
    "TemplateType_TEMPLATE_NONE": 255,
    "HousesType_HOUSE_NONE": -1,
    "KindType_KIND_TEMPLATE": 7,
}

TYPE_FIELDS = """\
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
"""


def fail(message: str) -> None:
    raise SystemExit("patch_template_td_output: " + message)


def expect(text: str, needle: str, label: str) -> None:
    if needle not in text:
        fail("missing %s (%s)" % (label, needle))


def replace_once(text: str, needle: str, replacement: str, label: str) -> str:
    count = text.count(needle)
    if count != 1:
        fail("%s expected exactly one site, found %d" % (label, count))
    return text.replace(needle, replacement, 1)


def replace_function(text: str, signature: str, replacement: str) -> str:
    start = text.find(signature)
    if start < 0:
        fail("missing function %s" % signature)
    brace = text.find("{", start)
    depth = 0
    end = brace
    while end < len(text):
        if text[end] == "{":
            depth += 1
        elif text[end] == "}":
            depth -= 1
            if depth == 0:
                end += 1
                break
        end += 1
    if depth != 0:
        fail("unbalanced function %s" % signature)
    return text[:start] + replacement + text[end:]


def hoist_type_fields(text: str, struct: str) -> str:
    marker = "pub struct %s {" % struct
    start = text.find(marker)
    if start < 0:
        fail("missing struct %s" % struct)
    body_start = start + len(marker)
    if "pub IniName: [c_char; 9]," in text[body_start:text.find("}", body_start)]:
        return text
    return text[:body_start] + "\n" + TYPE_FIELDS + text[body_start:]


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    def getter(prefix):
        match = re.search(prefix + r"_\d+_get_mut", text)
        if not match:
            fail("missing getter for " + prefix)
        return match.group(0)

    map_get = getter("Map")
    pool_get = getter("Templates")
    types_get = getter("TemplateTypeRecords")
    gameactive_get = getter("GameActive")
    scenario_get = getter("ScenarioInit")
    shapebuffer_get = getter("ShapeBufferSize")
    strtok_get = getter("TemplateStrtokState")
    types_ready_get = getter("TemplateTypesReady")
    delete_hook = re.search(r"CNC_Template_Delete_This_\d+", text)
    if not delete_hook:
        fail("missing delete hook")
    delete_hook = delete_hook.group(0)

    for name, value in SHIPPED.items():
        pattern = r"pub const %s: \w+ = (-?\d+);" % re.escape(name)
        match = re.search(pattern, text)
        if not match:
            fail("missing constant %s" % name)
        if int(match.group(1)) != value:
            fail("%s is %s, the shipped value is %d"
                 % (name, match.group(1), value))

    expect(text, "((128) * (128))", "MAP_CELL_TOTAL")
    expect(text, "((y) * (128))", "the Mark loop's MAP_CELL_W")
    expect(text, "[CellClass; 16384]", "the 128 by 128 cell array")
    for member in ("fn Init(", "fn Mark(", "fn Read_INI(", "fn Write_INI(",
                   "fn operator_new(", "fn operator_delete(", "fn As_Target("):
        expect(text, member, "a TemplateClass member")

    text = hoist_type_fields(text, "TemplateTypeClass")

    # Base padding in TemplateClass.
    marker = "pub struct TemplateClass {"
    start = text.find(marker)
    if start < 0:
        fail("missing TemplateClass")
    end = text.find("}", start)
    body = text[start:end]
    if "pub BaseSaveLoadPadding" not in body:
        body = body.replace(
            "    pub IsRecentlyCreated: u32,",
            "    pub IsRecentlyCreated: u32,\n    pub BaseSaveLoadPadding: [u8; 8],",
            1,
        )
        text = text[:start] + body + text[end:]

    text = re.sub(
        r"ObjectTypeClass::Set_Name\(\s*&raw mut \(\*t\),",
        "ObjectTypeClass::Set_Name(&raw mut (*t) as *mut ObjectTypeClass,",
        text,
    )

    # The implicit ObjectClass base constructor.
    text = replace_once(
        text,
        "mut pos: i16) {\n        (&raw mut (*this).Class).write((unsafe { TemplateTypeClass::As_Reference(type_) }));",
        "mut pos: i16) {\n"
        "        (*this).Coord = 4294967295_u32;\n"
        "        (*this).IsDown = 0;\n"
        "        (*this).IsToDamage = 0;\n"
        "        (*this).IsToDisplay = 0;\n"
        "        (*this).IsInLimbo = 1;\n"
        "        (*this).IsSelected = 0;\n"
        "        (*this).IsSelectedMask = 0;\n"
        "        (*this).IsAnimAttached = 0;\n"
        "        (*this).Next = std::ptr::null_mut();\n"
        "        (*this).Trigger = std::ptr::null_mut();\n"
        "        (*this).Strength = 255;\n"
        "        (&raw mut (*this).Class).write((unsafe { TemplateTypeClass::As_Reference(type_) }));",
        "the ObjectClass base constructor",
    )

    text = replace_once(
        text,
        "(unsafe { (*this).Unlimbo((unsafe { Cell_Coord_7(pos) }), DirType_DIR_N) });",
        "(unsafe { ObjectClass::Unlimbo(&mut *(this as *mut ObjectClass), (unsafe { Cell_Coord_7(pos) }), DirType_DIR_N) });",
        "the constructor's Unlimbo",
    )

    text = replace_once(
        text,
        "ObjectClass::Set_Active(&raw mut (*(ptr as *mut TemplateClass)))",
        "ObjectClass::Set_Active(&raw mut (*(ptr as *mut TemplateClass)) as *mut ObjectClass)",
        "operator new's Set_Active",
    )

    text = replace_function(
        text,
        "pub unsafe fn Init() {",
        "pub unsafe fn Init() {\n"
        "        (unsafe {\n"
        "            TemplateHeapClass::Free_All(\n"
        "                &raw mut (*" + pool_get + "()),\n"
        "            )\n"
        "        });\n"
        "    }\n",
    )

    new_pattern = re.compile(
        r"\{\s*"
        r"let mut __p: \*mut TemplateClass = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\s*"
        r"TemplateClass::construct_1\(__p, temp, cell\);\s*"
        r"__p\s*\}",
        re.S,
    )
    new_pool = (
        "{\n"
        "                    let mut __p: *mut TemplateClass = "
        "TemplateClass::operator_new(::std::mem::size_of::<TemplateClass>()) "
        "as *mut TemplateClass;\n"
        "                    if !__p.is_null() {\n"
        "                        TemplateClass::construct_1(__p, temp, cell);\n"
        "                    }\n"
        "                    __p\n"
        "                }"
    )
    text, count = new_pattern.subn(new_pool, text)
    if count != 1:
        fail("Read_INI's new TemplateClass expected one site, found %d" % count)

    # The derived Mark calls the base body.
    text = replace_once(
        text,
        "if (!(iset).is_null()) && (unsafe { self.Mark(mark) }) {",
        "if (!(iset).is_null()) && (unsafe { ObjectClass::Mark(&mut *(self as *mut TemplateClass as *mut ObjectClass), mark) }) {",
        "TemplateClass::Mark's base call",
    )

    # The base's virtual Mark calls route at the one concrete class.
    text = replace_once(
        text,
        "(unsafe { self.Mark(MarkType_MARK_UP) });",
        "(unsafe { TemplateClass::Mark(&mut *(self as *mut ObjectClass as *mut TemplateClass), MarkType_MARK_UP) });",
        "Limbo's Mark(MARK_UP)",
    )
    text = replace_once(
        text,
        "if (unsafe { self.Mark(MarkType_MARK_DOWN) }) {",
        "if (unsafe { TemplateClass::Mark(&mut *(self as *mut ObjectClass as *mut TemplateClass), MarkType_MARK_DOWN) }) {",
        "Unlimbo's Mark(MARK_DOWN)",
    )
    text = text.replace(
        "(unsafe { (*this).Mark(MarkType_MARK_OVERLAP_UP) });",
        "(unsafe { TemplateClass::Mark(&mut *(this as *mut TemplateClass), MarkType_MARK_OVERLAP_UP) });",
    )
    text = text.replace(
        "(unsafe { (*this).Mark(MarkType_MARK_OVERLAP_DOWN) });",
        "(unsafe { TemplateClass::Mark(&mut *(this as *mut TemplateClass), MarkType_MARK_OVERLAP_DOWN) });",
    )

    text = replace_function(
        text,
        "pub unsafe fn " + delete_hook + "(",
        "pub unsafe fn " + delete_hook + "(mut object: *mut TemplateClass) {\n"
        "    if !object.is_null() {\n"
        "        if *" + gameactive_get + "() {\n"
        "            ObjectClass::Limbo(&mut *(object as *mut ObjectClass));\n"
        "        }\n"
        "        TemplateClass::operator_delete((object as *mut c_void));\n"
        "    }\n"
        "}\n",
    )

    text = text.replace(
        "unsafe fn Mark(&mut self, mark: MarkType) -> bool {",
        "pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {",
    )
    text = replace_once(
        text,
        "unsafe fn As_Target(&self) -> u16 {",
        "pub unsafe fn As_Target(&self) -> u16 {",
        "TemplateClass::As_Target",
    )
    text = text.replace(
        "    Class: *const TemplateTypeClass,",
        "    pub Class: *const TemplateTypeClass,",
    )
    text = replace_once(
        text,
        "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n        return &(*self.Class);",
        "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n        return (self.Class as *const ObjectTypeClass);",
        "TemplateClass::Class_Of",
    )

    # The virtual accessors cpp2rust dropped from the type base.
    if "pub unsafe fn Can_Enter_Cell" not in text:
        text = replace_once(
            text,
            "pub unsafe fn Mark_For_Redraw(this: *mut Self) {",
            "pub unsafe fn Can_Enter_Cell(&self, _a0: i16, _facing: FacingType) -> MoveType {\n"
            "        MoveType_MOVE_OK\n"
            "    }\n"
            "    pub unsafe fn Mark_For_Redraw(this: *mut Self) {",
            "ObjectClass::Can_Enter_Cell",
        )
    if "pub unsafe fn Get_Image_Data" not in text.split("impl TemplateTypeClass", 1)[-1].split("impl", 1)[0]:
        text = replace_once(
            text,
            "impl TemplateTypeClass {\n",
            "impl TemplateTypeClass {\n"
            "    pub unsafe fn Coord_Fixup(&self, coord: u32) -> u32 { coord }\n"
            "    pub unsafe fn Get_Image_Data(&self) -> *const c_void { self.ImageData }\n",
            "TemplateTypeClass accessors",
        )
    obj_block = text.split("impl ObjectTypeClass", 1)[-1].split("impl", 1)[0]
    if "pub unsafe fn Coord_Fixup" not in obj_block:
        text = replace_once(
            text,
            "impl ObjectTypeClass {\n    pub unsafe fn Set_Name(this: *mut Self, mut buf: *const c_char) {",
            "impl ObjectTypeClass {\n"
            "    pub unsafe fn Coord_Fixup(&self, coord: u32) -> u32 { coord }\n"
            "    pub unsafe fn Get_Image_Data(&self) -> *const c_void { self.ImageData }\n"
            "    pub unsafe fn Set_Name(this: *mut Self, mut buf: *const c_char) {",
            "ObjectTypeClass accessors",
        )

    text = re.sub(
        r"\s*register_static_destructor\(\|\| \{.*?\}\);",
        "",
        text,
        flags=re.S,
    )
    text = text.replace(
        "::std::ptr::copy_nonoverlapping(",
        "::std::ptr::copy(",
    )

    # CrtArg pointer arguments.
    text = text.replace(
        "Box::new([(section).into()]),",
        "Box::new([CrtArg::Str(section)]),",
    )
    text = text.replace(
        "Box::new([(entry).into(), (string).into()]),",
        "Box::new([CrtArg::Str(entry), CrtArg::Str(string)]),",
    )
    text = re.sub(
        r"\(\(\*\(unsafe \{\s*TemplateTypeClass::As_Reference\(\(\*ptr\)\.TType\)\s*\}\)\)\s*"
        r"\.IniName\s*\.as_ptr\(\)\)\s*\.into\(\)",
        "CrtArg::Str((*(unsafe { TemplateTypeClass::As_Reference((*ptr).TType) })).IniName.as_ptr())",
        text,
    )

    text = text.rstrip() + "\n\n" + (
        "pub unsafe fn template_map_mut() -> &'static mut MapClass { " + map_get + "() }\n"
        "pub unsafe fn template_pool_mut() -> &'static mut TemplateHeapClass { " + pool_get + "() }\n"
        "pub unsafe fn template_types_mut() -> &'static mut [TemplateTypeClass; 32] { " + types_get + "() }\n"
        "pub unsafe fn template_game_active_mut() -> &'static mut bool { " + gameactive_get + "() }\n"
        "pub unsafe fn template_scenario_init_mut() -> &'static mut i32 { " + scenario_get + "() }\n"
        "pub unsafe fn template_shape_buffer_size_mut() -> &'static mut i64 { " + shapebuffer_get + "() }\n"
        "pub unsafe fn template_strtok_state_mut() -> &'static mut *mut c_char { " + strtok_get + "() }\n"
        "pub unsafe fn template_types_ready_mut() -> &'static mut bool { " + types_ready_get + "() }\n"
    ) + "\n"

    if text.count("{") != text.count("}"):
        fail("braces are unbalanced")
    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
