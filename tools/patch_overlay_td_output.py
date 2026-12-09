#!/usr/bin/env python3
"""Patch the translated Tiberian Dawn `OverlayClass`.

`TIBERIANDAWN/OVERLAY.CPP` is 152 own live lines: `Read_INI`, `Write_INI`,
`Init`, `Mark`, the two constructors and the pool operators.

The pass restores the `ObjectClass` prefix, the base constructor and dispatch,
the pool `new` in `Read_INI` and `Create_And_Place`, the `Init` body, the
`delete this` hook, the `Class_Of` cast and the `CrtArg::Str` arguments.

Usage: patch_overlay_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

SHIPPED = {
    "RTTIType_RTTI_OVERLAY": 15,
    "RTTIType_RTTI_OVERLAYTYPE": 16,
    "OverlayType_OVERLAY_NONE": -1,
    "OverlayType_OVERLAY_CONCRETE": 0,
    "OverlayType_OVERLAY_SANDBAG_WALL": 1,
    "OverlayType_OVERLAY_ROAD": 18,
    "OverlayType_OVERLAY_SQUISH": 19,
    "OverlayType_OVERLAY_FLAG_SPOT": 27,
    "OverlayType_OVERLAY_WOOD_CRATE": 28,
    "OverlayType_OVERLAY_STEEL_CRATE": 29,
    "OverlayType_OVERLAY_COUNT": 30,
    "HousesType_HOUSE_NONE": -1,
    "MarkType_MARK_UP": 0,
    "MarkType_MARK_DOWN": 1,
    "GameType_GAME_NORMAL": 0,
}

BASE_INIT = """\
        (*this).Coord = 4294967295_u32;
        (*this).IsDown = 0;
        (*this).IsToDamage = 0;
        (*this).IsToDisplay = 0;
        (*this).IsInLimbo = 1;
        (*this).IsSelected = 0;
        (*this).IsSelectedMask = 0;
        (*this).IsAnimAttached = 0;
        (*this).Next = std::ptr::null_mut();
        (*this).Trigger = std::ptr::null_mut();
        (*this).Strength = 255;
"""


def fail(message: str) -> None:
    raise SystemExit("patch_overlay_td_output: " + message)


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
    pool_get = getter("Overlays")
    types_get = getter("OverlayTypeRecords")
    gameactive_get = getter("GameActive")
    scenario_get = getter("ScenarioInit")
    shapebuffer_get = getter("ShapeBufferSize")
    gameplay_get = getter("GameToPlay")
    cratecount_get = getter("CrateCount")
    special_get = getter("Special")
    strtok_get = getter("OverlayStrtokState")
    types_ready_get = getter("OverlayTypesReady")
    delete_hook = re.search(r"CNC_Overlay_Delete_This_\d+", text)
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
    expect(text, "[CellClass; 16384]", "the 128 by 128 cell array")
    expect(text, "1,\n            (::std::mem::size_of::<OverlayClass>() as i32),",
           "the transitory pool capacity")
    for member in ("fn Init(", "fn Mark(", "fn Read_INI(", "fn Write_INI(",
                   "fn operator_new(", "fn operator_delete(", "fn Create_And_Place("):
        expect(text, member, "an OverlayClass member")

    # The base padding in OverlayClass (the derived class shadows the name).
    marker = "pub struct OverlayClass {"
    start = text.find(marker)
    if start < 0:
        fail("missing OverlayClass")
    end = text.find("}", start)
    body = text[start:end]
    if "pub BaseSaveLoadPadding" not in body:
        body = body.replace(
            "    pub IsRecentlyCreated: u32,",
            "    pub IsRecentlyCreated: u32,\n    pub BaseSaveLoadPadding: [u8; 8],",
            1,
        )
        text = text[:start] + body + text[end:]

    # The base prefix in OverlayClass.
    text = replace_once(
        text,
        "mut house: HousesType,\n    ) {\n        (&raw mut (*this).Class).write((unsafe { OverlayTypeClass::As_Reference(type_) }));",
        "mut house: HousesType,\n    ) {\n" + BASE_INIT
        + "        (&raw mut (*this).Class).write((unsafe { OverlayTypeClass::As_Reference(type_) }));",
        "the ObjectClass base constructor",
    )

    text = replace_once(
        text,
        "(unsafe { (*this).Unlimbo((unsafe { Cell_Coord_4(pos) }), DirType_DIR_N) });",
        "(unsafe { ObjectClass::Unlimbo(&mut *(this as *mut OverlayClass as *mut ObjectClass), (unsafe { Cell_Coord_4(pos) }), DirType_DIR_N) });",
        "the constructor's Unlimbo",
    )

    text = replace_once(
        text,
        "ObjectClass::Set_Active(&raw mut (*(ptr as *mut OverlayClass)))",
        "ObjectClass::Set_Active(&raw mut (*(ptr as *mut OverlayClass)) as *mut ObjectClass)",
        "operator new's Set_Active",
    )

    text = replace_function(
        text,
        "pub unsafe fn Init() {",
        "pub unsafe fn Init() {\n"
        "        (unsafe {\n"
        "            OverlayHeapClass::Free_All(\n"
        "                &raw mut (*" + pool_get + "()),\n"
        "            )\n"
        "        });\n"
        "    }\n",
    )

    # The derived Mark calls the base body.
    text = replace_once(
        text,
        "if (unsafe { self.Mark(mark) }) {",
        "if (unsafe { ObjectClass::Mark(&mut *(self as *mut OverlayClass as *mut ObjectClass), mark) }) {",
        "OverlayClass::Mark's base call",
    )

    text = replace_once(
        text,
        "        return &(*self.Class);",
        "        return (self.Class as *const ObjectTypeClass);",
        "OverlayClass::Class_Of",
    )

    # The base's virtual Mark calls route at the one concrete class.
    text = replace_once(
        text,
        "(unsafe { self.Mark(MarkType_MARK_UP) });",
        "(unsafe { OverlayClass::Mark(&mut *(self as *mut ObjectClass as *mut OverlayClass), MarkType_MARK_UP) });",
        "Limbo's Mark(MARK_UP)",
    )
    text = replace_once(
        text,
        "if (unsafe { self.Mark(MarkType_MARK_DOWN) }) {",
        "if (unsafe { OverlayClass::Mark(&mut *(self as *mut ObjectClass as *mut OverlayClass), MarkType_MARK_DOWN) }) {",
        "Unlimbo's Mark(MARK_DOWN)",
    )

    # The de-virtualised type fixup (`TYPE.H:1947` masks the lepton byte).
    text = replace_once(
        text,
        "self.Coord = (unsafe { (*(unsafe { self.Class_Of() })).Coord_Fixup(coord) });",
        "self.Coord = (unsafe { OverlayTypeClass::Coord_Fixup(&*(self.Class_Of() as *const OverlayTypeClass), coord) });",
        "Unlimbo's Coord_Fixup",
    )

    # The virtual accessors cpp2rust dropped from the bases.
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

    # The type base's `Set_Name` takes its own `Self`.
    text = text.replace(
        "ObjectTypeClass::Set_Name(this, name)",
        "ObjectTypeClass::Set_Name(this as *mut OverlayTypeClass as *mut ObjectTypeClass, name)",
    )
    text = text.replace(
        "ObjectTypeClass::Set_Name(\n                        &raw mut (*OverlayTypeRecords_20_get_mut())[(i) as usize],",
        "ObjectTypeClass::Set_Name(\n                        &raw mut (*OverlayTypeRecords_20_get_mut())[(i) as usize] as *mut OverlayTypeClass as *mut ObjectTypeClass,",
    )

    # Read_INI's pool `new`.
    text = replace_once(
        text,
        "                        let mut __p: *mut OverlayClass =\n"
        "                            Box::leak(Box::new(std::mem::zeroed()));\n"
        "                        OverlayClass::construct_2(__p, classid, cell, HousesType_HOUSE_NONE);\n"
        "                        __p",
        "                        let mut __p: *mut OverlayClass =\n"
        "                            OverlayClass::operator_new(std::mem::size_of::<OverlayClass>())\n"
        "                                as *mut OverlayClass;\n"
        "                        if !__p.is_null() {\n"
        "                            OverlayClass::construct_1(__p, classid, cell, HousesType_HOUSE_NONE);\n"
        "                        }\n"
        "                        __p",
        "Read_INI's new OverlayClass",
    )

    # Create_And_Place's pool `new`.
    text = replace_once(
        text,
        "        if !({\n"
        "            let mut __p: *mut OverlayClass = Box::leak(Box::new(std::mem::zeroed()));\n"
        "            OverlayClass::construct_1(__p, self.Type, cell, HousesType_HOUSE_NONE);\n"
        "            __p\n"
        "        })\n"
        "        .is_null()\n"
        "        {\n"
        "            return (true);\n"
        "        }",
        "        let mut __p: *mut OverlayClass =\n"
        "            OverlayClass::operator_new(std::mem::size_of::<OverlayClass>())\n"
        "                as *mut OverlayClass;\n"
        "        if !__p.is_null() {\n"
        "            OverlayClass::construct_1(__p, self.Type, cell, HousesType_HOUSE_NONE);\n"
        "            return (true);\n"
        "        }",
        "Create_And_Place's new OverlayClass",
    )

    text = replace_function(
        text,
        "pub unsafe fn " + delete_hook + "(",
        "pub unsafe fn " + delete_hook + "(mut object: *mut OverlayClass) {\n"
        "    if !object.is_null() {\n"
        "        if *" + gameactive_get + "() {\n"
        "            ObjectClass::Limbo(&mut *(object as *mut ObjectClass));\n"
        "        }\n"
        "        OverlayClass::operator_delete((object as *mut c_void));\n"
        "    }\n"
        "}\n",
    )

    text = text.replace(
        "unsafe fn Mark(&mut self, mark: MarkType) -> bool {",
        "pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {",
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
        r"\(\(\*\(unsafe \{\s*OverlayTypeClass::As_Reference\(\(\*cellptr\)\.Overlay\)\s*\}\)\)\s*"
        r"\.IniName\s*\.as_ptr\(\)\)\s*\.into\(\)",
        "CrtArg::Str((*(unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) })).IniName.as_ptr())",
        text,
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

    text = text.rstrip() + "\n\n" + (
        "pub unsafe fn overlay_map_mut() -> &'static mut MapClass { " + map_get + "() }\n"
        "pub unsafe fn overlay_pool_mut() -> &'static mut OverlayHeapClass { " + pool_get + "() }\n"
        "pub unsafe fn overlay_types_mut() -> &'static mut [OverlayTypeClass; 30] { " + types_get + "() }\n"
        "pub unsafe fn overlay_game_active_mut() -> &'static mut bool { " + gameactive_get + "() }\n"
        "pub unsafe fn overlay_scenario_init_mut() -> &'static mut i32 { " + scenario_get + "() }\n"
        "pub unsafe fn overlay_shape_buffer_size_mut() -> &'static mut i64 { " + shapebuffer_get + "() }\n"
        "pub unsafe fn overlay_game_to_play_mut() -> &'static mut GameType { " + gameplay_get + "() }\n"
        "pub unsafe fn overlay_crate_count_mut() -> &'static mut i32 { " + cratecount_get + "() }\n"
        "pub unsafe fn overlay_special_mut() -> &'static mut SpecialClass { " + special_get + "() }\n"
        "pub unsafe fn overlay_strtok_state_mut() -> &'static mut *mut c_char { " + strtok_get + "() }\n"
        "pub unsafe fn overlay_types_ready_mut() -> &'static mut bool { " + types_ready_get + "() }\n"
    ) + "\n"

    if text.count("{") != text.count("}"):
        fail("braces are unbalanced")
    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
