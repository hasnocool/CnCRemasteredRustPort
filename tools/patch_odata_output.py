#!/usr/bin/env python3
"""Pin the translated Red Alert overlay table and restore its base chain.

``REDALERT/ODATA.CPP`` is 571 own live lines: twenty-five static
``OverlayTypeClass`` objects, the fixed-heap constructor/allocator/delete, the
constructor, the two factory methods, ``From_Name``, ``Init_Heap``, ``Init``,
``Occupy_List``, ``Radar_Icon``, ``Draw_It``, ``One_Time``, ``As_Reference``
and ``Coord_Fixup``. The closure's base constructors are out of line, so
cpp2rust translates the derived bodies without the base prefix and never
calls the base constructors. This pass:

1. asserts the shipped shape: the enumerations, both base field lists, the
   derived field list and the twenty-five-entry heap order;
2. reads the translated bodies back and asserts every shipped constant and
   call the unit owns;
3. restores the flattened base prefixes, the base constructor calls, the
   base-pointer casts, the ``Init_Heap`` heap allocations (cpp2rust lowers
   the copy-construction to a plain ``Box``), and the init hook.

Usage: patch_odata_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

ABSTRACT_FIELDS = (
    ("RTTI", "RTTIType"), ("ID", "i32"), ("IniName", "[c_char; 24]"),
    ("FullName", "i32"),
)
OBJECT_FIELDS = (
    ("GraphicName", "[c_char; 256]"), ("IsCrushable", "u32"),
    ("IsStealthy", "u32"), ("IsSelectable", "u32"), ("IsLegalTarget", "u32"),
    ("IsInsignificant", "u32"), ("IsImmune", "u32"), ("IsSentient", "u32"),
    ("IsFootprint", "u32"), ("Armor", "ArmorType"), ("MaxStrength", "u16"),
    ("ImageData", "*const c_void"), ("DimensionData", "*mut Rect"),
    ("RadarIcon", "*const c_void"),
)
OWN_FIELDS = (
    ("Type", "OverlayType"), ("Land", "LandType"), ("DamageLevels", "i32"),
    ("DamagePoints", "i32"), ("IsTheater", "u32"), ("IsWall", "u32"),
    ("IsHigh", "u32"), ("IsTiberium", "u32"), ("IsWooden", "u32"),
    ("IsCrate", "u32"), ("IsRadarVisible", "u32"),
)
STATICS = (
    "Sandbag", "Cyclone", "Brick", "Barbwire", "Wood", "Fence", "Gold1",
    "Gold2", "Gold3", "Gold4", "Gems1", "Gems2", "Gems3", "Gems4", "V12",
    "V13", "V14", "V15", "V16", "V17", "V18", "FlagSpot", "WoodCrate",
    "WaterCrate", "SteelCrate",
)
INIT_ORDER = (
    "Sandbag", "Cyclone", "Brick", "Barbwire", "Wood", "Gold1", "Gold2",
    "Gold3", "Gold4", "Gems1", "Gems2", "Gems3", "Gems4", "V12", "V13",
    "V14", "V15", "V16", "V17", "V18", "FlagSpot", "WoodCrate",
    "SteelCrate", "Fence", "WaterCrate",
)

ABSTRACT_CALL = "        AbstractTypeClass::construct(this.cast(), rtti, id, name, ini);\n"
BASE_CALL = """        ObjectTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_OVERLAYTYPE,
            (iconset as i32),
            false,
            true,
            false,
            istarget,
            true,
            false,
            false,
            fullname,
            ininame,
        );
"""


def fail(message):
    raise SystemExit("patch_odata_output: " + message)


def block_bounds(text, start):
    i = text.index("{", start)
    depth = 0
    for j in range(i, len(text)):
        if text[j] == "{":
            depth += 1
        elif text[j] == "}":
            depth -= 1
            if depth == 0:
                return i, j + 1
    fail("an unbalanced block")


def assert_shape(text):
    for name, value in (("OVERLAY_NONE", -1), ("OVERLAY_SANDBAG_WALL", 0),
                        ("OVERLAY_GOLD1", 5), ("OVERLAY_FENCE", 23),
                        ("OVERLAY_WATER_CRATE", 24), ("OVERLAY_COUNT", 25)):
        if "pub const OverlayType_%s: OverlayType = %d;" % (name, value) not in text:
            fail("OverlayType::%s is not the shipped %d" % (name, value))
    for name, value in (("THEATER_NONE", -1), ("THEATER_TEMPERATE", 0),
                        ("THEATER_SNOW", 1), ("THEATER_INTERIOR", 2),
                        ("THEATER_COUNT", 3)):
        if "pub const TheaterType_%s: TheaterType = %d;" % (name, value) not in text:
            fail("TheaterType::%s is not the shipped %d" % (name, value))
    for name, value in (("LAND_CLEAR", 0), ("LAND_WALL", 4),
                        ("LAND_TIBERIUM", 5), ("LAND_ROUGH", 7)):
        if "pub const LandType_%s: LandType = %d;" % (name, value) not in text:
            fail("LandType::%s is not the shipped %d" % (name, value))
    for name, value in (("ARMOR_NONE", 0), ("ARMOR_CONCRETE", 4)):
        if "pub const ArmorType_%s: ArmorType = %d;" % (name, value) not in text:
            fail("ArmorType::%s is not the shipped %d" % (name, value))
    if "pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;" not in text:
        fail("RTTI_OVERLAYTYPE is not the shipped 16")

    for struct, fields, marker in (
            ("ObjectTypeClass", OBJECT_FIELDS, "}\nimpl ObjectTypeClass"),
            ("OverlayTypeClass", OWN_FIELDS, "}\nimpl OverlayTypeClass")):
        start = text.find("pub struct %s {" % struct)
        if start < 0:
            fail("%s is missing" % struct)
        body_start = text.find("{", start) + 1
        body_end = text.find(marker, body_start)
        body = text[body_start:body_end]
        wanted = "".join("\n    pub %s: %s," % pair for pair in fields)
        if body.rstrip("\n") != wanted:
            fail("%s's fields are not the shipped declaration order" % struct)

    if text.count("[*mut OverlayTypeClass; 32]") != 1:
        fail("the fixed heap is not the shipped 32 slots")


def assert_bodies(text):
    for what, needle in (
            ("IsTheater", "(&raw mut (*this).IsTheater).write((theater as u32));"),
            ("IsWall", "(&raw mut (*this).IsWall).write((walltype as u32));"),
            ("IsHigh", "(&raw mut (*this).IsHigh).write((high as u32));"),
            ("IsTiberium", "(&raw mut (*this).IsTiberium).write((istiberium as u32));"),
            ("IsWooden", "(&raw mut (*this).IsWooden).write((iswooden as u32));"),
            ("IsCrate", "(&raw mut (*this).IsCrate).write((iscrate as u32));"),
            ("IsRadarVisible", "(&raw mut (*this).IsRadarVisible).write((isradarvisible as u32));"),
            ("Type", "(&raw mut (*this).Type).write(iconset);"),
            ("Land", "(&raw mut (*this).Land).write(ground);"),
            ("DamageLevels", "(&raw mut (*this).DamageLevels).write(damagelevels);"),
            ("DamagePoints", "(&raw mut (*this).DamagePoints).write(damagepoints);"),
            ("IsCrushable", "(*this).IsCrushable = (iscrushable as u32);")):
        if needle not in text:
            fail("the constructor lost %s" % what)

    if text.count("OverlayTypeClass::construct(") != len(STATICS):
        fail("the table is not the twenty-five shipped constructions")
    for name in STATICS:
        pattern = (r"__static_init_%s_\d+\(\).*?OverlayTypeClass::construct\(\s*"
                   r"&raw mut __v," % name)
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct its record" % name)
    for needle in ('c"SBAG".as_ptr()', 'c"FENC".as_ptr()',
                   'c"GOLD01".as_ptr()', 'c"GEM04".as_ptr()',
                   'c"WCRATE".as_ptr()', 'c"WWCRATE".as_ptr()'):
        if needle not in text:
            fail("the table lost the shipped name %s" % needle)

    if "let mut fullname: [c_char; 512]" not in text:
        fail("Init lost the _MAX_FNAME+_MAX_EXT buffer")
    if "MFCD::Retrieve(" not in text:
        fail("Init lost the shipped mixfile branch")
    if "(*overlay).IniName.as_mut_ptr()" not in text:
        fail("Init does not build the name from IniName")
    if "(*overlay).IsTheater != 0" not in text:
        fail("Init lost the theatre branch")
    if "Get_Radar_Icon_40(" not in text:
        fail("Init lost the radar-icon call")
    if "TFixedIHeapClass::Ptr(" not in text:
        fail("As_Reference is not the shipped heap lookup")

    start = text.find("pub unsafe fn Init_Heap() {")
    if start < 0:
        fail("Init_Heap is missing")
    begin, end = block_bounds(text, start)
    block = text[start:end]
    order = re.findall(r"\(\*(\w+?)_\d+_get_mut\(\)\)", block)
    if tuple(order) != INIT_ORDER:
        fail("Init_Heap is not the shipped allocation order: %r" % (order,))


def drop_default_derives(text):
    # `[c_char; 256]` does not implement `Default`; the translated structs are
    # always built through `construct`, never `Default::default`.
    for struct in ("ObjectTypeClass", "OverlayTypeClass"):
        text = text.replace(
            "#[derive(Copy, Clone, Default)]\npub struct %s {" % struct,
            "#[derive(Copy, Clone)]\npub struct %s {" % struct)
    return text


def flatten_base(text):
    start = text.find("pub struct ObjectTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in ABSTRACT_FIELDS)
    note = "\n    // `TYPE.H:50-107`, the flattened `AbstractTypeClass` prefix.\n"
    text = text[:body_start] + note + fields + text[body_start:]

    start = text.find("pub struct OverlayTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join(
        "\n    pub %s: %s," % pair
        for pair in ABSTRACT_FIELDS + OBJECT_FIELDS
    )
    note = "\n    // `TYPE.H:50-310`, the flattened base prefix.\n"
    return text[:body_start] + note + fields + text[body_start:]


def restore_constructors(text):
    marker = "pub unsafe fn construct(\n        this: *mut Self,"
    object_start = text.find("impl ObjectTypeClass {")
    if object_start < 0:
        fail("ObjectTypeClass's impl is missing")
    position = text.find(marker, object_start)
    if position < 0:
        fail("ObjectTypeClass's constructor is missing")
    position += len(marker)
    body = text.find(") {", position) + len(") {")
    text = text[:body] + "\n" + ABSTRACT_CALL + text[body:]

    overlay_start = text.find("impl OverlayTypeClass {")
    if overlay_start < 0:
        fail("OverlayTypeClass's impl is missing")
    position = text.find(marker, overlay_start)
    if position < 0:
        fail("OverlayTypeClass's constructor is missing")
    position += len(marker)
    body = text.find(") {", position) + len(") {")
    text = text[:body] + "\n" + BASE_CALL + text[body:]
    return text


def restore_casts(text):
    text = text.replace("ObjectTypeClass::Get_Image_Data(this)",
                        "ObjectTypeClass::Get_Image_Data(this.cast())")
    text = text.replace("ObjectTypeClass::Get_Radar_Data(this)",
                        "ObjectTypeClass::Get_Radar_Data(this.cast())")
    text = text.replace("ObjectTypeClass::Get_Image_Data(&raw const (*overlay))",
                        "ObjectTypeClass::Get_Image_Data((&raw const (*overlay)).cast())")
    marker = "pub unsafe fn Create_One_Of"
    start = text.find(marker)
    if start < 0:
        fail("Create_One_Of is missing")
    begin, end = block_bounds(text, start)
    block = text[start:end]
    if "return ({" not in block or "__p\n        })" not in block:
        fail("Create_One_Of's return shape changed")
    block = block.replace("__p\n        })", "__p.cast()\n        })")
    return text[:start] + block + text[end:]


def restore_init_heap(text):
    start = text.find("pub unsafe fn Init_Heap() {")
    if start < 0:
        fail("Init_Heap is missing")
    begin, end = block_bounds(text, start)
    block = text[start:end]
    order = re.findall(r"\(\*(\w+?)_\d+_get_mut\(\)\)", block)
    if tuple(order) != INIT_ORDER:
        fail("Init_Heap is not the shipped allocation order")
    accessors = re.findall(r"\(\*(\w+_\d+_get_mut\(\))\)", block)
    lines = []
    for accessor in accessors:
        lines.append(
            "        let __p = OverlayTypeClass::operator_new("
            "::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;\n"
            "        *__p = *%s;" % accessor)
    body = "pub unsafe fn Init_Heap() {\n" + "\n".join(lines) + "\n}"
    return text[:start] + body + text[end:]


def restore_globals(text):
    text, n = re.subn(r"^    \*(\w+_get\(\));$", r"    let _ = \1;", text,
                      flags=re.M)
    if n < 10:
        fail("the init hook moved (%d entries)" % n)
    return text


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert_shape(text)
    assert_bodies(text)
    text = flatten_base(text)
    text = drop_default_derives(text)
    text = restore_constructors(text)
    text = restore_casts(text)
    text = restore_init_heap(text)
    text = restore_globals(text)
    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")

    start = text.find("pub struct ObjectTypeClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl ObjectTypeClass", body_start)
    body = text[body_start:body_end]
    got = re.findall(r"pub (\w+): ([^,]+),", body)
    if got != list(ABSTRACT_FIELDS + OBJECT_FIELDS):
        fail("ObjectTypeClass is not the flattened shipped field order")
    start = text.find("pub struct OverlayTypeClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl OverlayTypeClass", body_start)
    body = text[body_start:body_end]
    got = re.findall(r"pub (\w+): ([^,]+),", body)
    if got != list(ABSTRACT_FIELDS + OBJECT_FIELDS + OWN_FIELDS):
        fail("OverlayTypeClass is not the flattened shipped field order")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)
    dest.write_text(text)
    print("patch_odata_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
