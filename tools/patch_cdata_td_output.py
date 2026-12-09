#!/usr/bin/env python3
"""Pin the translated Tiberian Dawn template table and restore its base chain.

``TIBERIANDAWN/CDATA.CPP`` owns 217 static ``TemplateTypeClass`` entries, the
216-entry ``Pointers`` array, the nine-argument constructor, ``From_Name``,
``Occupy_List``, ``Init``, the two creation routines and the empty
``One_Time``. The closure's ``ObjectTypeClass``/``AbstractTypeClass``
constructors are out of line in the extraction, so cpp2rust translates the
derived bodies without the base prefix and never calls the base constructors.
This pass:

1. asserts the shipped shape -- the five enumerations, both base field lists
   and the derived field list in declaration order;
2. reads the translated bodies back and asserts every shipped constant and
   call the unit owns (the constructor's writes, the 217 constructions, the
   ``Pointers`` order, ``From_Name``'s loop, ``Occupy_List``'s map walk,
   ``Init``'s theater gate and name token, the two creation records);
3. restores the flattened base prefixes and the two base constructor calls.

Usage: patch_cdata_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `TYPE.H:232-270`, the flattened `AbstractTypeClass` prefix.
ABSTRACT_FIELDS = (
    ("IniName", "[c_char; 9]"),
    ("Name", "i32"),
)

# `TYPE.H:272-365`, the flattened `ObjectTypeClass` fields.
OBJECT_FIELDS = (
    ("IsCrushable", "u32"),
    ("IsStealthy", "u32"),
    ("IsSelectable", "u32"),
    ("IsLegalTarget", "u32"),
    ("IsInsignificant", "u32"),
    ("IsImmune", "u32"),
    ("IsFlammable", "u32"),
    ("IsSentient", "u32"),
    ("Armor", "ArmorType"),
    ("MaxStrength", "u16"),
    ("ImageData", "*const c_void"),
    ("RadarIcon", "*const c_void"),
)

# `TYPE.H:1457-1606`, the derived fields in shipped declaration order.
FIELDS = (
    ("Type", "TemplateType"),
    ("Theater", "u8"),
    ("Land", "LandType"),
    ("FullName", "i32"),
    ("Width", "u8"),
    ("Height", "u8"),
    ("AltLand", "LandType"),
    ("AltIcons", "*const c_char"),
)

# `CDATA.CPP:2252-2470`, the `Pointers` order.
POINTERS = tuple(
    "Clear Water Water2 Shore1 Shore2 Shore3 Shore4 Shore5 Shore11 Shore12 "
    "Shore13 Shore14 Shore15 Slope1 Slope2 Slope3 Slope4 Slope5 Slope6 "
    "Slope7 Slope8 Slope9 Slope10 Slope11 Slope12 Slope13 Slope14 Slope15 "
    "Slope16 Slope17 Slope18 Slope19 Slope20 Slope21 Slope22 Slope23 "
    "Slope24 Slope25 Slope26 Slope27 Slope28 Slope29 Slope30 Slope31 "
    "Slope32 Slope33 Slope34 Slope35 Slope36 Slope37 Slope38 Shore32 "
    "Shore33 Shore20 Shore21 Shore22 Shore23 Brush1 Brush2 Brush3 Brush4 "
    "Brush5 Brush6 Brush7 Brush8 Brush9 Brush10 Patch1 Patch2 Patch3 Patch4 "
    "Patch5 Patch6 Patch7 Patch8 Shore16 Shore17 Shore18 Shore19 Patch13 "
    "Patch14 Patch15 Boulder1 Boulder2 Boulder3 Boulder4 Boulder5 Boulder6 "
    "Shore6 Shore7 Shore8 Shore9 Shore10 Road1 Road2 Road3 Road4 Road5 Road6 "
    "Road7 Road8 Road9 Road10 Road11 Road12 Road13 Road14 Road15 Road16 "
    "Road17 Road18 Road19 Road20 Road21 Road22 Road23 Road24 Road25 Road26 "
    "Road27 Road28 Road29 Road30 Road31 Road32 Road33 Road34 Road35 Road36 "
    "Road37 Road38 Road39 Road40 Road41 Road42 Road43 River1 River2 River3 "
    "River4 River5 River6 River7 River8 River9 River10 River11 River12 "
    "River13 River14 River15 River16 River17 River18 River19 River20 River21 "
    "River22 River23 River24 River25 Ford1 Ford2 Falls1 Falls2 Bridge1 "
    "Bridge1d Bridge2 Bridge2d Bridge3 Bridge3d Bridge4 Bridge4d Shore24 "
    "Shore25 Shore26 Shore27 Shore28 Shore29 Shore30 Shore31 Patch16 Patch17 "
    "Patch18 Patch19 Patch20 Shore34 Shore35 Shore36 Shore37 Shore38 Shore39 "
    "Shore40 Shore41 Shore42 Shore43 Shore44 Shore45 Shore46 Shore47 Shore48 "
    "Shore49 Shore50 Shore51 Shore52 Shore53 Shore54 Shore55 Shore56 Shore57 "
    "Shore58 Shore59 Shore60 Shore61 Shore62 Shore63".split()
)

ABSTRACT_CALL = ("        AbstractTypeClass::construct(this.cast(), fullname, name);\n")

OBJECT_CALL = """        ObjectTypeClass::construct(
            this.cast(),
            false,
            false,
            false,
            true,
            false,
            false,
            true,
            true,
            fullname,
            ininame,
            ArmorType_ARMOR_NONE,
            0,
        );
"""


def fail(message: str) -> None:
    raise SystemExit("patch_cdata_td_output: " + message)


def struct_body(text: str, name: str) -> str:
    start = text.find("pub struct %s {" % name)
    if start < 0:
        fail("%s is missing" % name)
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl %s" % name, body_start)
    if body_end < 0:
        fail("%s's body is not followed by its impl" % name)
    return text[body_start:body_end]


def assert_shape(text: str) -> None:
    for name, value in (("TEMPLATE_CLEAR1", 0), ("TEMPLATE_WATER", 1),
                        ("TEMPLATE_WATER2", 2), ("TEMPLATE_SHORE63", 215),
                        ("TEMPLATE_COUNT", 216), ("TEMPLATE_NONE", 255),
                        ("TEMPLATE_FIRST", 0)):
        if "pub const TemplateType_%s: TemplateType = %d;" % (name, value) not in text:
            fail("TemplateType::%s is not the shipped %d" % (name, value))
    for name, value in (("LAND_CLEAR", 0), ("LAND_ROAD", 1),
                        ("LAND_WATER", 2), ("LAND_ROCK", 3),
                        ("LAND_WALL", 4), ("LAND_TIBERIUM", 5),
                        ("LAND_BEACH", 6), ("LAND_COUNT", 7)):
        if "pub const LandType_%s: LandType = %d;" % (name, value) not in text:
            fail("LandType::%s is not the shipped %d" % (name, value))
    for name, value in (("ARMOR_NONE", 0), ("ARMOR_CONCRETE", 4),
                        ("ARMOR_COUNT", 5)):
        if "pub const ArmorType_%s: ArmorType = %d;" % (name, value) not in text:
            fail("ArmorType::%s is not the shipped %d" % (name, value))
    for name, value in (("HOUSE_NONE", -1), ("HOUSE_GOOD", 0),
                        ("HOUSE_NEUTRAL", 2), ("HOUSE_COUNT", 10)):
        if "pub const HousesType_%s: HousesType = %d;" % (name, value) not in text:
            fail("HousesType::%s is not the shipped %d" % (name, value))
    for name, value in (("THEATER_NONE", -1), ("THEATER_DESERT", 0),
                        ("THEATER_JUNGLE", 1), ("THEATER_TEMPERATE", 2),
                        ("THEATER_WINTER", 3), ("THEATER_COUNT", 4)):
        if "pub const TheaterType_%s: TheaterType = %d;" % (name, value) not in text:
            fail("TheaterType::%s is not the shipped %d" % (name, value))

    wanted = "".join("\n    pub %s: %s," % pair for pair in OBJECT_FIELDS)
    if struct_body(text, "ObjectTypeClass").rstrip("\n") != wanted:
        fail("ObjectTypeClass's fields are not the shipped declaration order")
    wanted = "".join("\n    pub %s: %s," % pair for pair in FIELDS)
    if struct_body(text, "TemplateTypeClass").rstrip("\n") != wanted:
        fail("TemplateTypeClass's own fields are not the shipped declaration order")


def assert_bodies(text: str) -> None:
    checks = (
        ("Theater", "(*this).Theater = (theater as u8);"),
        ("AltIcons", "(*this).AltIcons = alticons;"),
        ("AltLand", "(*this).AltLand = altland;"),
        ("Type", "(*this).Type = iconset;"),
        ("Land", "(*this).Land = land;"),
        ("Width", "(*this).Width = (width as u8);"),
        ("Height", "(*this).Height = (height as u8);"),
    )
    for what, needle in checks:
        if needle not in text:
            fail("the constructor lost %s" % what)

    if text.count("TemplateTypeClass::construct(") != 217:
        fail("the table is not the 217 shipped constructions")
    for name, icon in (("Empty", "TEMPLATE_CLEAR1"), ("Clear", "TEMPLATE_CLEAR1"),
                       ("Water", "TEMPLATE_WATER"),
                       ("Shore63", "TEMPLATE_SHORE63"),
                       ("Bridge4d", "TEMPLATE_BRIDGE4D")):
        pattern = (r"__static_init_%s_\d+\(\).*?TemplateTypeClass::construct\(\s*"
                   r"&raw mut __v,\s*TemplateType_%s," % (name, icon))
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct %s" % (name, icon))
    for needle in ('c"CLEAR1".as_ptr()', 'c"W1".as_ptr()', 'c"D01".as_ptr()',
                   'c"SH63".as_ptr()', 'c"BRIDGE4D".as_ptr()'):
        if text.count(needle) < 1:
            fail("the table lost the shipped name %s" % needle)

    if text.count("pub unsafe fn One_Time() {}") != 1:
        fail("One_Time is not the shipped empty body")
    if text.count("pub unsafe fn From_Name(") != 1:
        fail("From_Name is missing")
    if "return (TemplateType_TEMPLATE_NONE);" not in text:
        fail("From_Name lost the shipped sentinel")
    if "stricmp_" not in text:
        fail("From_Name does not use the shipped stricmp")

    if "let mut map: [u8; 104]" not in text:
        fail("Occupy_List lost the 13*8 control map")
    if "(*ptr) = 32767_i16;" not in text:
        fail("Occupy_List lost REFRESH_EOL")
    if "Get_Icon_Set_Map_3(" not in text:
        fail("Occupy_List lost the icon control map accessor")

    if text.count("MixFileClass::Retrieve(") != 1:
        fail("Init lost the shipped name-token retrieve")
    if "Theater as i32) & ((1) << (theater as i32)" not in text:
        fail("Init lost the shipped theater gate")
    if "_makepath_5(" not in text:
        fail("Init lost the flattened _makepath")

    if text.count("TemplateClass::construct(__p, (*this).Type, cell);") != 1:
        fail("Create_And_Place lost the shipped construction")
    if text.count("TemplateClass::construct(__p, (*this).Type, (-1_i32 as i16));") != 1:
        fail("Create_One_Of lost the shipped construction")

    block = text[text.find("unsafe fn __static_init_Pointers_11()"):]
    block = block[:block.find("pub static Pointers_11:")]
    order = re.findall(r"\(\*(\w+?)_\d+_get_mut\(\)\)", block)
    if tuple(order) != POINTERS:
        fail("Pointers is not the shipped table order: %r" % (order,))


def flatten_base(text: str) -> str:
    # `AbstractTypeClass` prefix into `ObjectTypeClass`.
    start = text.find("pub struct ObjectTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in ABSTRACT_FIELDS)
    note = ("\n    // `TYPE.H:232-270`, the flattened `AbstractTypeClass` prefix.\n")
    text = text[:body_start] + note + fields + text[body_start:]

    # `AbstractTypeClass` + `ObjectTypeClass` prefixes into `TemplateTypeClass`.
    start = text.find("pub struct TemplateTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join(
        "\n    pub %s: %s," % pair
        for pair in ABSTRACT_FIELDS + OBJECT_FIELDS
    )
    note = ("\n    // `TYPE.H:232-365`, the flattened base prefix.\n")
    return text[:body_start] + note + fields + text[body_start:]


def restore_constructors(text: str) -> str:
    marker = "pub unsafe fn construct(\n        this: *mut Self,"
    positions = [m.start() for m in re.finditer(re.escape(marker), text)]
    if len(positions) != 2:
        fail("the two base constructor shapes changed (%d)" % len(positions))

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
    print("patch_cdata_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
