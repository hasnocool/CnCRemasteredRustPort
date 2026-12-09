#!/usr/bin/env python3
"""Patch the translated Tiberian Dawn `SmudgeClass`.

The unit is `TIBERIANDAWN/SMUDGE.CPP` (144 own live lines): `Init`, `Mark`,
`Read_INI`, `Write_INI`, `Disown`, the two pool operators and the constructor.
`cpp/extracted/smudge_td/smudgestub.h` supplies the flattened object model.

This pass asserts the shipped shape, then restores what cpp2rust dropped:

1. the `ObjectTypeClass` prefix in `SmudgeTypeClass` / `OverlayTypeClass`;
2. the base padding byte run in `SmudgeClass` so the `ObjectClass` cast is
   layout-correct;
3. the base `Unlimbo`/`Limbo`/`Mark` dispatch, and the base's virtual `Mark`
   calls routed at the one concrete derived class;
4. the pool `new` in `Read_INI` and the `Init` body (`Free_All`);
5. the `delete this` hook, the `Set_Name` upcasts and the `Class_Of` upcast.

Usage: patch_smudge_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

SHIPPED = {
    "RTTIType_RTTI_SMUDGE": 17,
    "RTTIType_RTTI_SMUDGETYPE": 18,
    "MarkType_MARK_UP": 0,
    "MarkType_MARK_DOWN": 1,
    "SmudgeType_SMUDGE_NONE": -1,
    "SmudgeType_SMUDGE_CRATER1": 0,
    "SmudgeType_SMUDGE_BIB1": 12,
    "SmudgeType_SMUDGE_COUNT": 15,
    "HousesType_HOUSE_NONE": -1,
    "OverlayType_OVERLAY_NONE": -1,
    "OverlayType_OVERLAY_SANDBAG_WALL": 1,
    "OverlayType_OVERLAY_WOOD_WALL": 5,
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
    raise SystemExit("patch_smudge_td_output: " + message)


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

    smudges_get = re.search(r"Smudges_\d+_get_mut", text)
    delete_hook = re.search(r"CNC_Smudge_Delete_This_\d+", text)
    if not smudges_get or not delete_hook:
        fail("the translated pool/hook are missing")
    smudges_get = smudges_get.group(0)
    delete_hook = delete_hook.group(0)

    def getter(prefix):
        match = re.search(prefix + r"_\d+_get_mut", text)
        if not match:
            fail("missing getter for " + prefix)
        return match.group(0)

    map_get = getter("Map")
    pool_get = getter("Smudges")
    smudge_types_get = getter("SmudgeTypeRecords")
    overlay_types_get = getter("OverlayTypeRecords")
    gameactive_get = getter("GameActive")
    scenario_get = getter("ScenarioInit")
    shapebuffer_get = getter("ShapeBufferSize")
    strtok_get = getter("SmudgeStrtokState")
    types_ready_get = getter("SmudgeTypesReady")

    # 1. The shipped constants, before any rewrite.
    for name, value in SHIPPED.items():
        pattern = r"pub const %s: \w+ = (-?\d+);" % re.escape(name)
        match = re.search(pattern, text)
        if not match:
            fail("missing constant %s" % name)
        if int(match.group(1)) != value:
            fail("%s is %s, the shipped value is %d"
                 % (name, match.group(1), value))

    # 2. The shipped geometry and members.
    expect(text, "((128) * (128))", "MAP_CELL_TOTAL")
    expect(text, "((h) * (128))", "the Mark loop's MAP_CELL_W")
    expect(text, "[CellClass; 16384]", "the 128 by 128 cell array")
    for member in ("fn Init(", "fn Mark(", "fn Disown(", "fn Read_INI(",
                   "fn Write_INI(", "fn operator_new(", "fn operator_delete("):
        expect(text, member, "a SmudgeClass member")

    # 3. The base type prefix cpp2rust dropped from the two type records.
    text = hoist_type_fields(text, "SmudgeTypeClass")
    text = hoist_type_fields(text, "OverlayTypeClass")

    # 4. The base padding in SmudgeClass: the derived `SaveLoadPadding` keeps
    #    its name, so the base's eight bytes get their own field.
    marker = "pub struct SmudgeClass {"
    start = text.find(marker)
    if start < 0:
        fail("missing SmudgeClass")
    end = text.find("}", start)
    body = text[start:end]
    if "pub BaseSaveLoadPadding" not in body:
        body = body.replace(
            "    pub IsRecentlyCreated: u32,",
            "    pub IsRecentlyCreated: u32,\n    pub BaseSaveLoadPadding: [u8; 8],",
            1,
        )
        text = text[:start] + body + text[end:]

    # 5. `Set_Name` takes an `ObjectTypeClass *`.
    text = re.sub(
        r"ObjectTypeClass::Set_Name\(\s*&raw mut \(\*t\),",
        "ObjectTypeClass::Set_Name(&raw mut (*t) as *mut ObjectTypeClass,",
        text,
    )

    # 6. The constructor's `Unlimbo` is the base body.
    text = replace_once(
        text,
        "if !(unsafe { (*this).Unlimbo(pos, DirType_DIR_N) }) {",
        "if !(unsafe { ObjectClass::Unlimbo(&mut *(this as *mut ObjectClass), pos, DirType_DIR_N) }) {",
        "the constructor's Unlimbo",
    )

    # 6b. The implicit `ObjectClass()` base constructor cpp2rust dropped.
    text = replace_once(
        text,
        "    ) {\n        (&raw mut (*this).Class).write((unsafe { SmudgeTypeClass::As_Reference(type_) }));",
        "    ) {\n"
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
        "        (&raw mut (*this).Class).write((unsafe { SmudgeTypeClass::As_Reference(type_) }));",
        "the ObjectClass base constructor",
    )

    # 7. `operator new` sets the base flag through the base type.
    text = replace_once(
        text,
        "ObjectClass::Set_Active(&raw mut (*(ptr as *mut SmudgeClass)))",
        "ObjectClass::Set_Active(&raw mut (*(ptr as *mut SmudgeClass)) as *mut ObjectClass)",
        "operator new's Set_Active",
    )

    # 8. `Init` is `Smudges.Free_All()`; the shipped VTable probe is not
    #    observable and the temporary object never reaches the pool.
    text = replace_function(
        text,
        "pub unsafe fn Init() {",
        "pub unsafe fn Init() {\n"
        "        (unsafe {\n"
        "            SmudgeHeapClass::Free_All(\n"
        "                &raw mut (*" + smudges_get + "()),\n"
        "            )\n"
        "        });\n"
        "    }\n",
    )

    # 9. `Read_INI`'s `new SmudgeClass` is the shipped pool operator new,
    #    then the constructor.
    new_pattern = re.compile(
        r"\{\s*"
        r"let mut __p: \*mut SmudgeClass = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\s*"
        r"SmudgeClass::construct_2\(\s*__p,\s*smudge,\s*"
        r"\(unsafe \{ Cell_Coord_10\(cell\) \}\),\s*"
        r"HousesType_HOUSE_NONE,\s*\);\s*"
        r"__p\s*\}",
        re.S,
    )
    new_pool = (
        "{\n"
        "                        let mut __p: *mut SmudgeClass = "
        "SmudgeClass::operator_new(::std::mem::size_of::<SmudgeClass>()) "
        "as *mut SmudgeClass;\n"
        "                        if !__p.is_null() {\n"
        "                            SmudgeClass::construct_1(\n"
        "                                __p,\n"
        "                                smudge,\n"
        "                                (unsafe { Cell_Coord_10(cell) }),\n"
        "                                HousesType_HOUSE_NONE,\n"
        "                            );\n"
        "                        }\n"
        "                        __p\n"
        "                    }"
    )
    text, count = new_pattern.subn(new_pool, text)
    if count != 1:
        fail("Read_INI's new SmudgeClass expected one site, found %d" % count)

    # 10. The derived `Mark` calls the base body, not itself.
    text = replace_once(
        text,
        "if (unsafe { self.Mark(mark) }) {",
        "if (unsafe { ObjectClass::Mark(&mut *(self as *mut SmudgeClass as *mut ObjectClass), mark) }) {",
        "SmudgeClass::Mark's base call",
    )

    # 11. The base's virtual `Mark` calls route at the one concrete class.
    text = replace_once(
        text,
        "(unsafe { self.Mark(MarkType_MARK_UP) });",
        "(unsafe { SmudgeClass::Mark(&mut *(self as *mut ObjectClass as *mut SmudgeClass), MarkType_MARK_UP) });",
        "Limbo's Mark(MARK_UP)",
    )
    text = replace_once(
        text,
        "if (unsafe { self.Mark(MarkType_MARK_DOWN) }) {",
        "if (unsafe { SmudgeClass::Mark(&mut *(self as *mut ObjectClass as *mut SmudgeClass), MarkType_MARK_DOWN) }) {",
        "Unlimbo's Mark(MARK_DOWN)",
    )
    text = text.replace(
        "(unsafe { (*this).Mark(MarkType_MARK_OVERLAP_UP) });",
        "(unsafe { SmudgeClass::Mark(&mut *(this as *mut SmudgeClass), MarkType_MARK_OVERLAP_UP) });",
    )
    text = text.replace(
        "(unsafe { (*this).Mark(MarkType_MARK_OVERLAP_DOWN) });",
        "(unsafe { SmudgeClass::Mark(&mut *(this as *mut SmudgeClass), MarkType_MARK_OVERLAP_DOWN) });",
    )

    # 12. The `delete this` hook: the destructor's reached body, then the pool
    #     operator delete.
    text = replace_function(
        text,
        "pub unsafe fn " + delete_hook + "(",
        "pub unsafe fn " + delete_hook + "(mut object: *mut SmudgeClass) {\n"
        "    if !object.is_null() {\n"
        "        if *" + gameactive_get + "() {\n"
        "            ObjectClass::Limbo(&mut *(object as *mut ObjectClass));\n"
        "        }\n"
        "        SmudgeClass::operator_delete((object as *mut c_void));\n"
        "    }\n"
        "}\n",
    )

    # 13. The crate's API reaches `Mark` and the class pointer.
    text = text.replace(
        "unsafe fn Mark(&mut self, mark: MarkType) -> bool {",
        "pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {",
    )
    text = text.replace(
        "    Class: *const SmudgeTypeClass,",
        "    pub Class: *const SmudgeTypeClass,",
    )

    # 14. The derived `Class_Of` upcast.
    text = replace_once(
        text,
        "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n        return &(*self.Class);",
        "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n        return (self.Class as *const ObjectTypeClass);",
        "SmudgeClass::Class_Of",
    )

    # 14. The virtual accessors cpp2rust dropped from the type base.
    if "pub unsafe fn Coord_Fixup" not in text:
        text = replace_once(
            text,
            "impl ObjectTypeClass {\n    pub unsafe fn Set_Name(this: *mut Self, mut buf: *const c_char) {",
            "impl ObjectTypeClass {\n"
            "    pub unsafe fn Coord_Fixup(&self, coord: u32) -> u32 { coord }\n"
            "    pub unsafe fn Get_Image_Data(&self) -> *const c_void { self.ImageData }\n"
            "    pub unsafe fn Set_Name(this: *mut Self, mut buf: *const c_char) {",
            "ObjectTypeClass accessors",
        )

    # 15. The static destructor hook is not part of the reached closure.
    text = re.sub(
        r"\s*register_static_destructor\(\|\| \{.*?\}\);",
        "",
        text,
        flags=re.S,
    )

    # 16. `CrtArg` needs the explicit `Str` variant for pointer arguments.
    text = text.replace(
        "((*stype).IniName.as_ptr()).into(),",
        "CrtArg::Str((*stype).IniName.as_ptr()),",
    )
    text = text.replace(
        "Box::new([(section).into()]),",
        "Box::new([CrtArg::Str(section)]),",
    )
    text = text.replace(
        "Box::new([(entry).into(), (string).into()]),",
        "Box::new([CrtArg::Str(entry), CrtArg::Str(string)]),",
    )

    # 17. `memmove` is lowered as a non-overlapping copy; the INI writer's
    #     insertion moves overlapping ranges.
    text = text.replace(
        "::std::ptr::copy_nonoverlapping(",
        "::std::ptr::copy(",
    )

    # 18. Stable accessors for the crate API.
    text = text.rstrip() + "\n\n" + (
        "pub unsafe fn smudge_map_mut() -> &'static mut MapClass { " + map_get + "() }\n"
        "pub unsafe fn smudge_pool_mut() -> &'static mut SmudgeHeapClass { " + pool_get + "() }\n"
        "pub unsafe fn smudge_types_mut() -> &'static mut [SmudgeTypeClass; 16] { " + smudge_types_get + "() }\n"
        "pub unsafe fn overlay_types_mut() -> &'static mut [OverlayTypeClass; 32] { " + overlay_types_get + "() }\n"
        "pub unsafe fn smudge_game_active_mut() -> &'static mut bool { " + gameactive_get + "() }\n"
        "pub unsafe fn smudge_scenario_init_mut() -> &'static mut i32 { " + scenario_get + "() }\n"
        "pub unsafe fn smudge_shape_buffer_size_mut() -> &'static mut i64 { " + shapebuffer_get + "() }\n"
        "pub unsafe fn smudge_strtok_state_mut() -> &'static mut *mut c_char { " + strtok_get + "() }\n"
        "pub unsafe fn smudge_types_ready_mut() -> &'static mut bool { " + types_ready_get + "() }\n"
    ) + "\n"

    if text.count("{") != text.count("}"):
        fail("braces are unbalanced")
    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
