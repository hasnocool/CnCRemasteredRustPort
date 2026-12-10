#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``target`` needs.

`REDALERT/TARGET.CPP` resolves a target value into the runtime object it
names: the four `TargetClass` constructors, the `xTargetClass`
conversions, the free `As_*` conversions, `Target_Legal`, `As_Cell`,
`As_Coord`, `As_Movement_Coord`, the two `As_Target` packers,
`As_TechnoType` and `As_TriggerType`. It includes the whole object model
through `function.h`; measured, the live lines reach only the target
encoding (`DEFINES.H:421-456,587-613`), the fourteen object pools
(`EXTERNS.H:206-222`), the nine type-class reference tables, the cell
map, the `IsActive` flag, the `Is_Techno` predicate, the two coordinate
queries and the coordinate helpers.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The target encoding.** `RTTIType` 0..32 in the shipped order
   (`RTTI_NONE` through `RTTI_COUNT`), `TARGET_MANTISSA` 24 and
   `TARGET_EXPONENT` 8, `TARGET` the shipped four-byte `long`.
2. **The conversions.** Every `As_*` body still answers its kind test and
   pool lookup; the object switches keep their arms; `As_Techno` keeps
   the `Is_Techno` gate; `Target_Legal` keeps the `TARGET_NONE` and
   `IsActive` tests.
3. **The recorders.** `Target_Coord` and `Docking_Coord` still carry
   their fixture value and call counter.

Then it:

  * restores the shipped 24/8-bit `TARGET_COMPOSITE` packing and the
    7/7-bit `CELL_COMPOSITE` packing, which cpp2rust widened to plain
    `u32` fields, and rewrites the coordinate helpers' composite reads
    (cpp2rust dropped the casts) as the shipped bit extractions;
  * flattens the `AbstractClass` prefix into `ObjectClass`, the
    `ObjectClass` prefix into the techno and plain object kinds, the
    `AbstractTypeClass` prefix into the type classes, and gives
    `TargetClass` its `xTargetClass` prefix -- cpp2rust emits the
    derived types empty, but the shipped layout has the base at offset
    zero and the pointer casts depend on it;
  * restores the explicit base upcasts in the object switches and the
    type-class returns;
  * defines the fourteen pools, the cell map and the nine reference
    tables the shipped headers supplied;
  * leaves no `libc`/shim route and asserts the braces balance.

Usage: patch_target_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

RTTI_VALUES = (
    ("RTTI_NONE", 0), ("RTTI_AIRCRAFT", 1), ("RTTI_AIRCRAFTTYPE", 2),
    ("RTTI_ANIM", 3), ("RTTI_ANIMTYPE", 4), ("RTTI_BUILDING", 5),
    ("RTTI_BUILDINGTYPE", 6), ("RTTI_BULLET", 7), ("RTTI_BULLETTYPE", 8),
    ("RTTI_CELL", 9), ("RTTI_FACTORY", 10), ("RTTI_HOUSE", 11),
    ("RTTI_HOUSETYPE", 12), ("RTTI_INFANTRY", 13),
    ("RTTI_INFANTRYTYPE", 14), ("RTTI_OVERLAY", 15),
    ("RTTI_OVERLAYTYPE", 16), ("RTTI_SMUDGE", 17), ("RTTI_SMUDGETYPE", 18),
    ("RTTI_SPECIAL", 19), ("RTTI_TEAM", 20), ("RTTI_TEAMTYPE", 21),
    ("RTTI_TEMPLATE", 22), ("RTTI_TEMPLATETYPE", 23), ("RTTI_TERRAIN", 24),
    ("RTTI_TERRAINTYPE", 25), ("RTTI_TRIGGER", 26),
    ("RTTI_TRIGGERTYPE", 27), ("RTTI_UNIT", 28), ("RTTI_UNITTYPE", 29),
    ("RTTI_VESSEL", 30), ("RTTI_VESSELTYPE", 31), ("RTTI_COUNT", 32),
)

OBJECT_KINDS = (
    "TechnoClass", "InfantryClass", "UnitClass", "VesselClass",
    "BuildingClass", "AircraftClass", "TerrainClass", "BulletClass",
    "AnimClass", "OverlayClass", "SmudgeClass",
)

TECHNO_KINDS = (
    "InfantryClass", "UnitClass", "VesselClass", "BuildingClass",
    "AircraftClass",
)

TYPE_CLASSES = (
    "InfantryTypeClass", "UnitTypeClass", "VesselTypeClass",
    "AircraftTypeClass", "BuildingTypeClass", "BulletTypeClass",
    "OverlayTypeClass", "SmudgeTypeClass", "TerrainTypeClass",
    "AnimTypeClass",
)

POOLS = (
    ("Aircraft_16", "TFixedIHeapClass_AircraftClass_"),
    ("Anims_17", "TFixedIHeapClass_AnimClass_"),
    ("Buildings_18", "TFixedIHeapClass_BuildingClass_"),
    ("Bullets_19", "TFixedIHeapClass_BulletClass_"),
    ("Infantry_20", "TFixedIHeapClass_InfantryClass_"),
    ("Overlays_21", "TFixedIHeapClass_OverlayClass_"),
    ("Smudges_22", "TFixedIHeapClass_SmudgeClass_"),
    ("Teams_23", "TFixedIHeapClass_TeamClass_"),
    ("TeamTypes_24", "TFixedIHeapClass_TeamTypeClass_"),
    ("Terrains_25", "TFixedIHeapClass_TerrainClass_"),
    ("Triggers_26", "TFixedIHeapClass_TriggerClass_"),
    ("Units_27", "TFixedIHeapClass_UnitClass_"),
    ("Vessels_28", "TFixedIHeapClass_VesselClass_"),
    ("TriggerTypes_29", "TFixedIHeapClass_TriggerTypeClass_"),
)

TYPE_TABLES = (
    ("Slots_5", "InfantryTypeClass"), ("Slots_6", "UnitTypeClass"),
    ("Slots_7", "VesselTypeClass"), ("Slots_8", "AircraftTypeClass"),
    ("Slots_9", "BuildingTypeClass"), ("Slots_10", "BulletTypeClass"),
    ("Slots_11", "OverlayTypeClass"), ("Slots_12", "SmudgeTypeClass"),
    ("Slots_13", "TerrainTypeClass"), ("Slots_14", "AnimTypeClass"),
)

RAFT_HEADER = """\
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `TARGET.CPP` resolves targets through the fourteen object pools
// (`EXTERNS.H:206-222`), the cell map (`EXTERNS.H:188`) and the nine
// type-class reference tables (`TYPE.H`'s `As_Reference` statics). They
// are defined here so the shipped bodies keep their spelling; `lib.rs`
// drives them through the accessors below, and the C++ harness drives its
// own definitions from `cpp/extracted/target/targetstub.cpp`.
// ---------------------------------------------------------------------------

"""

MARKER = "// The object-model state the translation reaches but could not define."


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit(
            "patch_target_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def fields_of(text: str, name: str) -> str:
    body = struct_body(text, name)
    return body[body.index("{") + 1:].rstrip()


def function_span(text: str, start_marker: str) -> tuple:
    start = text.index(start_marker)
    end = text.index("\npub unsafe fn ", start + 10)
    return start, end


def assert_shape(text: str) -> None:
    for name, value in RTTI_VALUES:
        pattern = r"pub const RTTIType_%s: RTTIType = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            found = re.search(
                r"pub const RTTIType_%s: RTTIType = ([^;]+);" % re.escape(name),
                text)
            seen = found.group(1) if found else "absent"
            raise SystemExit(
                "patch_target_output: %s is %s, the shipped value is %d"
                % (name, seen, value))

    # The composite accesses cpp2rust emitted: the packed fields it widened
    # to plain u32s, and the dropped casts in the helpers.
    for needle, why in (
            ("pub struct anon_0 {", "the TARGET_COMPOSITE packing is missing"),
            ("pub Sub: anon_0,", "the TARGET_COMPOSITE packing is missing"),
            ("(a).Sub.Exponent", "Target_Kind lost the exponent read"),
            ("(a).Sub.Mantissa", "Target_Value lost the mantissa read"),
            ("(coord).Sub.X.Raw", "Coord_X lost the composite read"),
            ("(coord).Sub.Y.Raw", "Coord_Y lost the composite read"),
            ("(cell).Sub.X", "Cell_X/Cell_Coord lost the composite read"),
            ("(cell).Sub.Y", "Cell_Y lost the composite read")):
        if needle not in text:
            raise SystemExit("patch_target_output: " + why)

    for name in ("As_Trigger", "As_Team", "As_TeamType", "As_Animation",
                 "As_Bullet", "As_Aircraft", "As_Techno", "As_Object",
                 "As_Unit", "As_Vessel", "As_Infantry", "As_Building",
                 "Target_Legal", "As_Cell", "As_Coord",
                 "As_Movement_Coord", "As_TechnoType", "As_TriggerType",
                 "Build_Target", "Target_Kind", "Target_Value",
                 "XY_Coord", "Coord_X", "Coord_Y", "Cell_X", "Cell_Y",
                 "Cell_Coord", "Coord_Cell"):
        if not re.search(r"pub unsafe fn %s_\d+\(" % re.escape(name), text):
            raise SystemExit(
                "patch_target_output: `%s` is missing" % name)

    for name in ("As_Abstract", "As_TypeClass", "As_Techno", "As_Object",
                 "As_Cell"):
        if not re.search(r"pub unsafe fn %s\(this:" % re.escape(name), text):
            raise SystemExit(
                "patch_target_output: xTargetClass `%s` is missing" % name)

    for needle, why in (
            ("pub unsafe fn Is_Techno(this: *const Self) -> bool",
             "the Is_Techno predicate is missing"),
            ("pub unsafe fn Target_Coord(this: *const Self) -> u32",
             "the Target_Coord recorder is missing"),
            ("TargetCoordCalls", "the Target_Coord counter is missing"),
            ("pub unsafe fn Docking_Coord(this: *const Self) -> u32",
             "the Docking_Coord recorder is missing"),
            ("DockingCoordCalls", "the Docking_Coord counter is missing"),
            ("pub unsafe fn construct_3(this: *mut Self, mut target: i32)",
             "the TargetClass(TARGET) constructor is missing"),
            ("pub unsafe fn construct_4(this: *mut Self, mut ptr: *const AbstractClass)",
             "the TargetClass(AbstractClass) constructor is missing"),
            ("pub unsafe fn construct_5(this: *mut Self, mut ptr: *const AbstractTypeClass)",
             "the TargetClass(AbstractTypeClass) constructor is missing"),
            ("pub unsafe fn construct_6(this: *mut Self, mut ptr: *const CellClass)",
             "the TargetClass(CellClass) constructor is missing")):
        if needle not in text:
            raise SystemExit("patch_target_output: " + why)

    techno = text[text.index("pub unsafe fn As_Techno_"):
                  text.index("pub unsafe fn As_Object_")]
    if "ObjectClass::Is_Techno" not in techno:
        raise SystemExit(
            "patch_target_output: As_Techno lost the Is_Techno gate")
    if "(obj as *mut TechnoClass)" not in techno:
        raise SystemExit(
            "patch_target_output: As_Techno lost the Techno cast")

    legal = text[text.index("pub unsafe fn Target_Legal_"):
                 text.index("pub unsafe fn As_Cell_")]
    for needle, why in (("(0 as i32)", "the TARGET_NONE test is missing"),
                        ("IsActive", "the IsActive test is missing")):
        if needle not in legal:
            raise SystemExit("patch_target_output: " + why)

    for global_name, _ in POOLS + TYPE_TABLES + (("Map_15", ""),):
        if ("&raw mut %s" % global_name) not in text:
            raise SystemExit(
                "patch_target_output: the %s global is never reached"
                % global_name)


def replace_function(text: str, marker: str, new_body: str) -> str:
    start = text.index(marker)
    end = text.index("\n}\n", start)
    return text[:start] + new_body + text[end + 3:]


def fix_helpers(text: str) -> str:
    # `TARGET.H:41-46`: the exponent is the top byte, the mantissa the low
    # 24 bits (`DEFINES.H:589-602`, little-endian branch).
    text = replace_function(
        text, "pub unsafe fn Target_Kind_",
        "pub unsafe fn Target_Kind_37(mut a: i32) -> RTTIType {\n"
        "    return (((a as u32) >> 24) as RTTIType);\n"
        "}")
    text = replace_function(
        text, "pub unsafe fn Target_Value_",
        "pub unsafe fn Target_Value_38(mut a: i32) -> u32 {\n"
        "    return ((a as u32) & 0x00FFFFFF);\n"
        "}")
    # `INLINE.H`'s coordinate reads: X is the low word, Y the high word;
    # CELL is 7 bits of X over 7 bits of Y (`DEFINES.H:557-575`).
    text = replace_function(
        text, "pub unsafe fn Coord_X_",
        "pub unsafe fn Coord_X_31(mut coord: u32) -> u16 {\n"
        "    return (((coord) & 0x0000FFFF) as u16);\n"
        "}")
    text = replace_function(
        text, "pub unsafe fn Coord_Y_",
        "pub unsafe fn Coord_Y_32(mut coord: u32) -> u16 {\n"
        "    return ((((coord) >> 16) & 0x0000FFFF) as u16);\n"
        "}")
    text = replace_function(
        text, "pub unsafe fn Cell_X_",
        "pub unsafe fn Cell_X_33(mut cell: i16) -> i32 {\n"
        "    return ((((cell as u16)) & 0x7F) as i32);\n"
        "}")
    text = replace_function(
        text, "pub unsafe fn Cell_Y_",
        "pub unsafe fn Cell_Y_34(mut cell: i16) -> i32 {\n"
        "    return ((((cell as u16) >> 7) & 0x7F) as i32);\n"
        "}")
    # `INLINE.H`'s `Cell_Coord`: cell bytes into the cell halves, the
    # lepton halves at the cell centre (256/2).
    text = replace_function(
        text, "pub unsafe fn Cell_Coord_",
        "pub unsafe fn Cell_Coord_35(mut cell: i16) -> u32 {\n"
        "    let mut coord: COORD_COMPOSITE = <COORD_COMPOSITE>::default();\n"
        "    coord.Sub.X.Sub.Cell = (((cell as u16) & 0x7F) as u8);\n"
        "    coord.Sub.X.Sub.Lepton = (((256) / (2)) as u8);\n"
        "    coord.Sub.Y.Sub.Cell = ((((cell as u16) >> 7) & 0x7F) as u8);\n"
        "    coord.Sub.Y.Sub.Lepton = (((256) / (2)) as u8);\n"
        "    return (coord.Coord);\n"
        "}")
    # `COORD.CPP:69`'s `Coord_Cell`: the cell bytes back out.
    text = replace_function(
        text, "pub unsafe fn Coord_Cell_",
        "pub unsafe fn Coord_Cell_36(mut coord: u32) -> i16 {\n"
        "    let mut cell: CELL_COMPOSITE = <CELL_COMPOSITE>::default();\n"
        "    cell.Cell = 0_i16;\n"
        "    cell.Sub = ((cell.Sub & 0x3F80) | ((((coord & 0x0000FFFF) >> 8) & 0x7F) as u16));\n"
        "    cell.Sub = ((cell.Sub & 0x007F) | (((((coord >> 24) & 0x000000FF) & 0x7F) as u16) << 7));\n"
        "    return (cell.Cell);\n"
        "}")
    return text


def fix_composites(text: str) -> str:
    # `TARGET_COMPOSITE` (`DEFINES.H:592-602`): one 32-bit word, mantissa
    # low, exponent high. cpp2rust widened the bitfields to two u32 fields;
    # restore the packed word and rewrite the field accesses as the shipped
    # extractions and insertions.
    old_target = (
        "#[repr(C)]\n"
        "#[derive(Copy, Clone, Default)]\n"
        "pub struct anon_0 {\n"
        "    pub Mantissa: u32,\n"
        "    pub Exponent: u32,\n"
        "}\n"
        "#[repr(C)]\n"
        "#[derive(Copy, Clone)]\n"
        "pub union TARGET_COMPOSITE {\n"
        "    pub Target: i32,\n"
        "    pub Sub: anon_0,\n"
        "}\n")
    new_target = (
        "#[repr(C)]\n"
        "#[derive(Copy, Clone)]\n"
        "pub union TARGET_COMPOSITE {\n"
        "    pub Target: i32,\n"
        "    pub Sub: u32,\n"
        "}\n")
    if text.count(old_target) != 1:
        raise SystemExit(
            "patch_target_output: the raw TARGET_COMPOSITE shape is missing")
    text = text.replace(old_target, new_target, 1)

    # `CELL_COMPOSITE` (`DEFINES.H:559-575`): one 16-bit word, X low.
    old_cell = (
        "#[repr(C)]\n"
        "#[derive(Copy, Clone, Default)]\n"
        "pub struct anon_4 {\n"
        "    pub X: u32,\n"
        "    pub Y: u32,\n"
        "}\n"
        "#[repr(C)]\n"
        "#[derive(Copy, Clone)]\n"
        "pub union CELL_COMPOSITE {\n"
        "    pub Cell: i16,\n"
        "    pub Sub: anon_4,\n"
        "}\n")
    new_cell = (
        "#[repr(C)]\n"
        "#[derive(Copy, Clone)]\n"
        "pub union CELL_COMPOSITE {\n"
        "    pub Cell: i16,\n"
        "    pub Sub: u16,\n"
        "}\n")
    if text.count(old_cell) != 1:
        raise SystemExit(
            "patch_target_output: the raw CELL_COMPOSITE shape is missing")
    text = text.replace(old_cell, new_cell, 1)

    write_exp = re.compile(r"^([ \t]*)(.+)\.Sub\.Exponent = (.+);$", re.M)
    text, n_exp = write_exp.subn(
        r"\1\2.Sub = ((\2.Sub & 0x00FFFFFF) | (((\3) & 0xFF) << 24));", text)
    if n_exp != 10:
        raise SystemExit(
            "patch_target_output: %d exponent writes, the shipped packing "
            "has 10" % n_exp)
    write_man = re.compile(r"^([ \t]*)(.+)\.Sub\.Mantissa = (.+);$", re.M)
    text, n_man = write_man.subn(
        r"\1\2.Sub = ((\2.Sub & 0xFF000000) | ((\3) & 0x00FFFFFF));", text)
    if n_man != 7:
        raise SystemExit(
            "patch_target_output: %d mantissa writes, the shipped packing "
            "has 7" % n_man)

    for old, new, count in (
            ("(*this).Target.Sub.Exponent",
             "(((*this).Target.Sub >> 24) & 0xFF)", 3),
            ("(*this).Target.Sub.Mantissa",
             "(((*this).Target.Sub) & 0x00FFFFFF)", 2)):
        if text.count(old) != count:
            raise SystemExit(
                "patch_target_output: `%s` occurs %d times, expected %d"
                % (old, text.count(old), count))
        text = text.replace(old, new)
    return text


def flatten_derived(text: str) -> str:
    abstract_fields = fields_of(text, "AbstractClass")
    object_fields = abstract_fields
    for name in ("ObjectClass", "TriggerClass", "TeamClass"):
        old = "pub struct %s {}" % name
        if text.count(old) != 1:
            raise SystemExit(
                "patch_target_output: the raw %s struct is missing or "
                "duplicated" % name)
        text = text.replace(
            old, "pub struct %s {%s\n}" % (name, object_fields), 1)

    # The coordinate recorders live on `AbstractClass` in the closure; the
    # module queries them through `ObjectClass` pointers, so `ObjectClass`
    # carries the same two recorders over its flattened prefix.
    marker = "impl ObjectClass {\n    pub unsafe fn Is_Techno"
    recorders = (
        "impl ObjectClass {\n"
        "    pub unsafe fn Target_Coord(this: *const Self) -> u32 {\n"
        "        (*(&raw const (*this).TargetCoordCalls).cast_mut()).postfix_inc();\n"
        "        return ((*this).TargetCoord);\n"
        "    }\n"
        "    pub unsafe fn Docking_Coord(this: *const Self) -> u32 {\n"
        "        (*(&raw const (*this).DockingCoordCalls).cast_mut()).postfix_inc();\n"
        "        return ((*this).DockingCoord);\n"
        "    }\n"
        "    pub unsafe fn Is_Techno")
    if text.count(marker) != 1:
        raise SystemExit(
            "patch_target_output: the ObjectClass impl is missing")
    text = text.replace(marker, recorders, 1)

    for name in OBJECT_KINDS:
        if name == "ObjectClass":
            continue
        old = "pub struct %s {}" % name
        if text.count(old) != 1:
            raise SystemExit(
                "patch_target_output: the raw %s struct is missing or "
                "duplicated" % name)
        text = text.replace(
            old, "pub struct %s {%s\n}" % (name, object_fields), 1)

    type_fields = fields_of(text, "AbstractTypeClass")
    for name in ("TeamTypeClass", "TriggerTypeClass", "TechnoTypeClass"):
        old = "pub struct %s {}" % name
        if text.count(old) != 1:
            raise SystemExit(
                "patch_target_output: the raw %s struct is missing or "
                "duplicated" % name)
        text = text.replace(
            old, "pub struct %s {%s\n}" % (name, type_fields), 1)
    for name in TYPE_CLASSES:
        old = "pub struct %s {}" % name
        if text.count(old) != 1:
            raise SystemExit(
                "patch_target_output: the raw %s struct is missing or "
                "duplicated" % name)
        text = text.replace(
            old, "pub struct %s {%s\n}" % (name, type_fields), 1)

    # `TargetClass` carries its `xTargetClass` prefix (`TARGET.H:103`).
    old = "pub struct TargetClass {}"
    if text.count(old) != 1:
        raise SystemExit(
            "patch_target_output: the raw TargetClass struct is missing")
    text = text.replace(
        old, "pub struct TargetClass {\n    pub Target: TARGET_COMPOSITE,\n}", 1)
    return text


def fix_upcasts(text: str) -> str:
    # Free `As_Object`: eight derived-to-base assignments.
    start, end = function_span(text, "pub unsafe fn As_Object_")
    body = text[start:end]
    pattern = re.compile(r"object = \(unsafe \{\n(.*?)\n(\s*)\}\);", re.S)
    new, count = pattern.subn(
        lambda m: "object = ((unsafe {\n%s\n%s}) as *mut ObjectClass);"
        % (m.group(1), m.group(2)), body)
    if count != 8:
        raise SystemExit(
            "patch_target_output: As_Object has %d kind arms, the shipped "
            "switch has 8" % count)
    text = text[:start] + new + text[end:]

    # `xTargetClass::As_Abstract`: eleven derived-to-base assignments.
    start, end = function_span(text, "pub unsafe fn As_Abstract(")
    body = text[start:end]
    pattern = re.compile(r"abst = \(unsafe \{\n(.*?)\n(\s*)\}\);", re.S)
    new, count = pattern.subn(
        lambda m: "abst = ((unsafe {\n%s\n%s}) as *mut AbstractClass);"
        % (m.group(1), m.group(2)), body)
    if count != 11:
        raise SystemExit(
            "patch_target_output: As_Abstract has %d kind arms, the shipped "
            "switch has 11" % count)
    text = text[:start] + new + text[end:]

    # `xTargetClass::As_Object`: ten derived-to-base assignments.
    start, end = function_span(text, "pub unsafe fn As_Object(this:")
    body = text[start:end]
    pattern = re.compile(r"object = \(unsafe \{\n(.*?)\n(\s*)\}\);", re.S)
    new, count = pattern.subn(
        lambda m: "object = ((unsafe {\n%s\n%s}) as *mut ObjectClass);"
        % (m.group(1), m.group(2)), body)
    if count != 10:
        raise SystemExit(
            "patch_target_output: xTargetClass::As_Object has %d kind arms, "
            "the shipped switch has 10" % count)
    text = text[:start] + new + text[end:]

    # `xTargetClass::As_Techno`: five derived-to-base assignments.
    start, end = function_span(text, "pub unsafe fn As_Techno(this:")
    body = text[start:end]
    pattern = re.compile(r"techno = \(unsafe \{\n(.*?)\n(\s*)\}\);", re.S)
    new, count = pattern.subn(
        lambda m: "techno = ((unsafe {\n%s\n%s}) as *mut TechnoClass);"
        % (m.group(1), m.group(2)), body)
    if count != 5:
        raise SystemExit(
            "patch_target_output: xTargetClass::As_Techno has %d kind arms, "
            "the shipped switch has 5" % count)
    text = text[:start] + new + text[end:]

    # `xTargetClass::As_TypeClass`: two pool returns and ten reference
    # returns, all widened to `AbstractTypeClass *`.
    start, end = function_span(text, "pub unsafe fn As_TypeClass(")
    body = text[start:end]
    pattern = re.compile(r"return \(unsafe \{\n(.*?)\n(\s*)\}\);", re.S)
    new, count = pattern.subn(
        lambda m: "return ((unsafe {\n%s\n%s}) as *mut AbstractTypeClass);"
        % (m.group(1), m.group(2)), body)
    if count != 2:
        raise SystemExit(
            "patch_target_output: As_TypeClass has %d pool arms, the "
            "shipped switch has 2" % count)
    body = new
    pattern = re.compile(r"\}\) as \*mut (?!AbstractTypeClass)(\w+TypeClass)\);")
    new, count = pattern.subn(
        r"}) as *mut \1) as *mut AbstractTypeClass;", body)
    if count != 10:
        raise SystemExit(
            "patch_target_output: As_TypeClass has %d reference arms, the "
            "shipped switch has 10" % count)
    text = text[:start] + new + text[end:]

    # Free `As_TechnoType`: five reference returns widened to
    # `TechnoTypeClass const *`.
    start, end = function_span(text, "pub unsafe fn As_TechnoType_")
    body = text[start:end]
    pattern = re.compile(
        r"return \(unsafe \{ (\w+TypeClass)::As_Reference\(val\) \}\);")
    new, count = pattern.subn(
        r"return ((unsafe { \1::As_Reference(val) }) as *const TechnoTypeClass);",
        body)
    if count != 5:
        raise SystemExit(
            "patch_target_output: As_TechnoType has %d kind arms, the "
            "shipped switch has 5" % count)
    text = text[:start] + new + text[end:]

    # The coordinate queries answer through the `ObjectClass` recorders.
    for old, new in (("AbstractClass::Target_Coord", "ObjectClass::Target_Coord"),
                     ("AbstractClass::Docking_Coord", "ObjectClass::Docking_Coord")):
        if text.count(old) != 1:
            raise SystemExit(
                "patch_target_output: `%s` occurs %d times, expected 1"
                % (old, text.count(old)))
        text = text.replace(old, new, 1)
    return text


def append_raft(text: str) -> str:
    if MARKER in text:
        raise SystemExit(
            "patch_target_output: the raft block is already present")
    marker = "pub unsafe fn __cpp2rust_init_globals()"
    if marker not in text:
        raise SystemExit(
            "patch_target_output: the cpp2rust globals hook is missing")
    raft = RAFT_HEADER
    for global_name, heap_type in POOLS:
        raft += (
            "pub static mut %s: std::cell::LazyCell<%s> =\n"
            "    std::cell::LazyCell::new(|| %s::default());\n"
            % (global_name, heap_type, heap_type))
    raft += (
        "pub static mut Map_15: std::cell::LazyCell<MapEditClass> =\n"
        "    std::cell::LazyCell::new(|| MapEditClass::default());\n")
    for global_name, class_name in TYPE_TABLES:
        raft += (
            "pub static mut %s: std::cell::LazyCell<[%s; 64]> =\n"
            "    std::cell::LazyCell::new(|| [%s::default(); 64]);\n"
            % (global_name, class_name, class_name))
    i = text.index(marker)
    return text[:i] + raft + "\n" + text[i:]


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        raise SystemExit(
            "patch_target_output: a libc or libcc2rs spelling survived")
    if re.search(r"DefaultConstructibleUnsafe::", text):
        raise SystemExit(
            "patch_target_output: a dropped runtime trait is still called")
    for leftover in (".Sub.Exponent", ".Sub.Mantissa"):
        if leftover in text:
            raise SystemExit(
                "patch_target_output: a widened composite field survived: %s"
                % leftover)
    depth = 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth < 0:
                raise SystemExit(
                    "patch_target_output: the braces do not balance")
    if depth != 0:
        raise SystemExit(
            "patch_target_output: the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_target_output.py IN.rs OUT.rs", file=sys.stderr)
        return 1
    source = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = source.read_text()
    assert_shape(text)
    text = fix_helpers(text)
    text = fix_composites(text)
    text = flatten_derived(text)
    text = fix_upcasts(text)
    text = append_raft(text)
    check_shape(text)
    dest.write_text(text)
    print("patch_target_output: %s -> %s" % (source, dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
