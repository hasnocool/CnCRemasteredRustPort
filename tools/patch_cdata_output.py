#!/usr/bin/env python3
"""Pin the translated Red Alert template table and restore its base chain.

``REDALERT/CDATA.CPP`` owns 402 static ``TemplateTypeClass`` entries, the
fixed-heap ``Init_Heap``/``_Watcom_Ugh_Hack`` construction, the four-argument
constructor, ``From_Name``, ``Land_Type``, ``Occupy_List``, ``Init``,
``Coord_Fixup``, the two creation routines and the empty ``One_Time``. The
closure's ``ObjectTypeClass``/``AbstractTypeClass`` constructors are out of
line in the extraction, so cpp2rust translates the derived bodies without the
base prefix and never calls the base constructors. It also lowers each
``new TemplateTypeClass(static)`` to a leaking ``Box`` instead of the shipped
fixed heap. This pass:

1. asserts the shipped shape -- the six enumerations, both base field lists
   and the derived field list in declaration order;
2. reads the translated bodies back and asserts every shipped constant and
   call the unit owns (the constructor's writes, the 209 + 191 heap
   constructions, ``From_Name``'s loop, ``Land_Type``'s control-map lookup,
   ``Occupy_List``'s map walk, ``Init``'s theater gate, ``Coord_Fixup``, the
   two creation records);
3. restores the flattened base prefixes, the two base constructor calls, the
   fixed-heap allocations and the derived-to-base casts.

Usage: patch_cdata_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `TYPE.H:50-100`, the flattened `AbstractTypeClass` prefix.
ABSTRACT_FIELDS = (
    ("RTTI", "RTTIType"),
    ("ID", "i32"),
    ("IniName", "[c_char; 24]"),
    ("FullName", "i32"),
)

# `TYPE.H:180-317`, the flattened `ObjectTypeClass` fields.
OBJECT_FIELDS = (
    ("GraphicName", "[c_char; 256]"),
    ("IsCrushable", "u32"),
    ("IsStealthy", "u32"),
    ("IsSelectable", "u32"),
    ("IsLegalTarget", "u32"),
    ("IsInsignificant", "u32"),
    ("IsImmune", "u32"),
    ("IsSentient", "u32"),
    ("IsFootprint", "u32"),
    ("Armor", "ArmorType"),
    ("MaxStrength", "u16"),
    ("ImageData", "*const c_void"),
    ("DimensionData", "*mut Rect"),
    ("RadarIcon", "*const c_void"),
)

# `TYPE.H:1607-1668`, the derived fields in shipped declaration order.
FIELDS = (
    ("Type", "TemplateType"),
    ("Theater", "u8"),
    ("Width", "u8"),
    ("Height", "u8"),
)

ABSTRACT_CALL = ("        AbstractTypeClass::construct(this.cast(), rtti, id, "
                 "fullname, name);\n")

OBJECT_CALL = """        ObjectTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_TEMPLATETYPE,
            (iconset as i32),
            false,
            true,
            false,
            false,
            true,
            true,
            false,
            fullname,
            ininame,
        );
"""

ALLOC = """        let __p = TemplateHeap::Alloc(&raw mut (*TemplateTypes_11_get_mut()));
        *__p = *%s;"""


def fail(message: str) -> None:
    raise SystemExit("patch_cdata_output: " + message)


def struct_body(text: str, name: str) -> str:
    start = text.find("pub struct %s {" % name)
    if start < 0:
        fail("%s is missing" % name)
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl %s" % name, body_start)
    if body_end < 0:
        fail("%s's body is not followed by its impl" % name)
    return text[body_start:body_end]


def block_bounds(text: str, start: int) -> tuple[int, int]:
    body_start = text.find("{", start) + 1
    depth = 1
    for position in range(body_start, len(text)):
        if text[position] == "{":
            depth += 1
        elif text[position] == "}":
            depth -= 1
            if depth == 0:
                return body_start, position
    fail("unbalanced function body")


def assert_shape(text: str) -> None:
    for name, value in (("TEMPLATE_CLEAR1", 0), ("TEMPLATE_WATER", 1),
                        ("TEMPLATE_WATER2", 2), ("TEMPLATE_SHORE01", 3),
                        ("TEMPLATE_XTRA0016", 399), ("TEMPLATE_COUNT", 400),
                        ("TEMPLATE_NONE", 65535), ("TEMPLATE_FIRST", 0)):
        if "pub const TemplateType_%s: TemplateType = %d;" % (name, value) not in text:
            fail("TemplateType::%s is not the shipped %d" % (name, value))
    for name, value in (("LAND_CLEAR", 0), ("LAND_ROAD", 1),
                        ("LAND_WATER", 2), ("LAND_ROCK", 3),
                        ("LAND_WALL", 4), ("LAND_TIBERIUM", 5),
                        ("LAND_BEACH", 6), ("LAND_ROUGH", 7),
                        ("LAND_RIVER", 8), ("LAND_COUNT", 9),
                        ("LAND_NONE", -1)):
        if "pub const LandType_%s: LandType = %d;" % (name, value) not in text:
            fail("LandType::%s is not the shipped %d" % (name, value))
    for name, value in (("ARMOR_NONE", 0), ("ARMOR_CONCRETE", 4),
                        ("ARMOR_COUNT", 5)):
        if "pub const ArmorType_%s: ArmorType = %d;" % (name, value) not in text:
            fail("ArmorType::%s is not the shipped %d" % (name, value))
    for name, value in (("HOUSE_NONE", -1), ("HOUSE_SPAIN", 0),
                        ("HOUSE_GOOD", 8), ("HOUSE_NEUTRAL", 10),
                        ("HOUSE_COUNT", 20)):
        if "pub const HousesType_%s: HousesType = %d;" % (name, value) not in text:
            fail("HousesType::%s is not the shipped %d" % (name, value))
    for name, value in (("THEATER_NONE", -1), ("THEATER_TEMPERATE", 0),
                        ("THEATER_SNOW", 1), ("THEATER_INTERIOR", 2),
                        ("THEATER_COUNT", 3)):
        if "pub const TheaterType_%s: TheaterType = %d;" % (name, value) not in text:
            fail("TheaterType::%s is not the shipped %d" % (name, value))
    if "pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 23;" not in text:
        fail("RTTI_TEMPLATETYPE is not the shipped 23")

    wanted = "".join("\n    pub %s: %s," % pair for pair in OBJECT_FIELDS)
    if struct_body(text, "ObjectTypeClass").rstrip("\n") != wanted:
        fail("ObjectTypeClass's fields are not the shipped declaration order")
    wanted = "".join("\n    pub %s: %s," % pair for pair in FIELDS)
    if struct_body(text, "TemplateTypeClass").rstrip("\n") != wanted:
        fail("TemplateTypeClass's own fields are not the shipped declaration order")


def assert_bodies(text: str) -> None:
    checks = (
        ("Type", "(&raw mut (*this).Type).write(iconset);"),
        ("Theater", "(&raw mut (*this).Theater).write((theater as u8));"),
        ("Width", "(&raw mut (*this).Width).write(0_u8);"),
        ("Height", "(&raw mut (*this).Height).write(0_u8);"),
    )
    for what, needle in checks:
        if needle not in text:
            fail("the constructor lost %s" % what)

    if text.count("TemplateTypeClass::construct(") != 401:
        fail("the table is not the 401 shipped constructions")
    for needle in ('c"CLEAR1".as_ptr()', 'c"W1".as_ptr()',
                   'c"SH01".as_ptr()', 'c"XTRA0016".as_ptr()'):
        if text.count(needle) < 1:
            fail("the table lost the shipped name %s" % needle)

    for function, count in (("Init_Heap", 209), ("_Watcom_Ugh_Hack_", 191)):
        start = text.find("pub unsafe fn %s" % function)
        if start < 0:
            fail("%s is missing" % function)
        body_start, body_end = block_bounds(text, start)
        body = text[body_start:body_end]
        allocations = re.findall(
            r"&\(Box::leak\(Box::new\(\s*\(\*(\w+?_\d+_get_mut\(\))\),\s*\)\) "
            r"as \*mut TemplateTypeClass\);", body)
        if len(allocations) != count:
            fail("%s is not the %d shipped allocations" % (function, count))
        if function == "Init_Heap":
            if allocations[0] != "Clear_13_get_mut()":
                fail("Init_Heap does not start with Clear")
            if allocations[-1] != "Road36_49_get_mut()":
                fail("Init_Heap does not end with Road36")
        else:
            if allocations[0] != "Road37_50_get_mut()":
                fail("_Watcom_Ugh_Hack does not start with Road37")
            if allocations[-1] != "Xtra0016_412_get_mut()":
                fail("_Watcom_Ugh_Hack does not end with Xtra0016")

    if text.count("pub unsafe fn One_Time() {}") != 1:
        fail("One_Time is not the shipped empty body")
    if text.count("pub unsafe fn From_Name(") != 1:
        fail("From_Name is missing")
    if "return (TemplateType_TEMPLATE_NONE);" not in text:
        fail("From_Name lost the shipped sentinel")
    if "stricmp_" not in text:
        fail("From_Name does not use the shipped stricmp")

    if "IconsetClass::Control_Map" not in text:
        fail("Land_Type lost the control-map query")
    if "return (LandType_LAND_CLEAR);" not in text:
        fail("Land_Type lost the shipped fallback")
    if "IconsetClass::Map_Data" not in text:
        fail("Occupy_List lost the icon map")
    if "(*ptr) = 32767_i16;" not in text:
        fail("Occupy_List lost REFRESH_EOL")
    if "(*map.postfix_inc())" not in text:
        fail("Occupy_List lost the map walk")

    if text.count("MFCD::Retrieve(") != 1:
        fail("Init lost the shipped name-token retrieve")
    if "Theater as i32) & ((1) << (theater as i32)" not in text:
        fail("Init lost the shipped theater gate")
    if "_makepath_" not in text:
        fail("Init lost the flattened _makepath")
    if "Get_IconSet_MapWidth_" not in text or "Get_IconSet_MapHeight_" not in text:
        fail("Init lost the iconset dimension writes")

    if "return (unsafe { Coord_Whole_3(coord) });" not in text:
        fail("Coord_Fixup is not the shipped Coord_Whole")
    if text.count("TemplateClass::construct(__p, (*this).Type, cell);") != 1:
        fail("Create_And_Place lost the shipped construction")
    if text.count("TemplateClass::construct(__p, (*this).Type, (-1_i32 as i16));") != 1:
        fail("Create_One_Of lost the shipped construction")

    if "TemplateHeap::Ptr(" not in text:
        fail("As_Reference lost the fixed-heap lookup")


def flatten_base(text: str) -> str:
    # `AbstractTypeClass` prefix into `ObjectTypeClass`.
    start = text.find("pub struct ObjectTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in ABSTRACT_FIELDS)
    note = ("\n    // `TYPE.H:50-100`, the flattened `AbstractTypeClass` prefix.\n")
    text = text[:body_start] + note + fields + text[body_start:]

    # `AbstractTypeClass` + `ObjectTypeClass` prefixes into `TemplateTypeClass`.
    start = text.find("pub struct TemplateTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join(
        "\n    pub %s: %s," % pair
        for pair in ABSTRACT_FIELDS + OBJECT_FIELDS
    )
    note = ("\n    // `TYPE.H:50-317`, the flattened base prefix.\n")
    return text[:body_start] + note + fields + text[body_start:]


def restore_constructors(text: str) -> str:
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

    template_start = text.find("impl TemplateTypeClass {")
    if template_start < 0:
        fail("TemplateTypeClass's impl is missing")
    position = text.find(marker, template_start)
    if position < 0:
        fail("TemplateTypeClass's constructor is missing")
    position += len(marker)
    body = text.find(") {", position) + len(") {")
    text = text[:body] + "\n" + OBJECT_CALL + text[body:]
    return text


def restore_heap(text: str) -> str:
    pattern = re.compile(
        r"&\(Box::leak\(Box::new\(\s*\(\*(\w+?_\d+_get_mut\(\))\),\s*\)\) "
        r"as \*mut TemplateTypeClass\);")
    text, count = pattern.subn(lambda m: ALLOC % m.group(1), text)
    if count != 400:
        fail("the heap is not the 400 shipped allocations (%d)" % count)
    if "Box::leak(Box::new(\n            (*" in text:
        fail("a leaking Box allocation survived")
    return text


def restore_heap_init(text: str) -> str:
    # cpp2rust drops the `TemplateHeap` constructor and zero-initialises the
    # static; the shipped constructor marks every slot free.
    marker = "let mut __v: TemplateHeap = std::mem::zeroed();"
    start = text.find("unsafe fn __static_init_TemplateTypes_11()")
    if start < 0:
        fail("the TemplateHeap static initialiser is missing")
    position = text.find(marker, start)
    if position < 0:
        fail("the TemplateHeap static initialiser shape changed")
    position += len(marker)
    text = (text[:position]
            + "\n            for __slot in 0..__v.FreeFlag.len() {"
              "\n                __v.FreeFlag[__slot] = true;"
              "\n            }"
            + text[position:])
    return text


def fix_default(text: str) -> str:
    # Arrays longer than 32 have no `Default`; the two base structs carry the
    # 24/256-byte name arrays. `ObjectTypeClass` already has the manual
    # `zeroed` impl; add the same for the derived class.
    text = text.replace(
        "#[derive(Copy, Clone, Default)]\npub struct ObjectTypeClass {",
        "#[derive(Copy, Clone)]\npub struct ObjectTypeClass {")
    text = text.replace(
        "#[derive(Copy, Clone, Default)]\npub struct TemplateTypeClass {",
        "#[derive(Copy, Clone)]\npub struct TemplateTypeClass {")
    marker = "impl TemplateTypeClass {"
    if "impl Default for TemplateTypeClass" not in text:
        text = text.replace(
            marker,
            "impl Default for TemplateTypeClass {\n"
            "    fn default() -> Self { unsafe { std::mem::zeroed() } }\n"
            "}\n" + marker, 1)
    return text


def restore_casts(text: str) -> str:
    # `TemplateTypeClass` derives from `ObjectTypeClass`/`ObjectClass`; the
    # translation keeps the derived pointer, so the implicit base upcasts the
    # shipped source spells need the explicit cast.
    text = text.replace(
        "ObjectTypeClass::Get_Image_Data(this)",
        "ObjectTypeClass::Get_Image_Data(this.cast())")
    text = text.replace(
        "TemplateClass::construct(__p, (*this).Type, (-1_i32 as i16));\n"
        "            __p",
        "TemplateClass::construct(__p, (*this).Type, (-1_i32 as i16));\n"
        "            __p as *mut ObjectClass")
    return text


def restore_globals(text: str) -> str:
    # Force every static through the accessor, without a discarded dereference.
    text = re.sub(r"^    \*(\w+_get\(\));$", r"    let _ = \1;", text,
                  flags=re.M)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    assert_bodies(text)
    text = flatten_base(text)
    text = restore_constructors(text)
    text = restore_heap(text)
    text = restore_heap_init(text)
    text = fix_default(text)
    text = restore_casts(text)
    text = restore_globals(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")
    if any("LazyCell" in line for line in text.splitlines()
           if not line.lstrip().startswith("///")):
        fail("a LazyCell spelling survived")

    got = re.findall(r"pub (\w+): ([^,]+),", struct_body(text, "ObjectTypeClass"))
    if got != list(ABSTRACT_FIELDS + OBJECT_FIELDS):
        fail("ObjectTypeClass is not the flattened shipped field order")
    got = re.findall(r"pub (\w+): ([^,]+),", struct_body(text, "TemplateTypeClass"))
    if got != list(ABSTRACT_FIELDS + OBJECT_FIELDS + FIELDS):
        fail("TemplateTypeClass is not the flattened shipped field order")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_cdata_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
