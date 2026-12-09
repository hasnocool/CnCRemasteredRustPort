#!/usr/bin/env python3
"""Pin the translated Tiberian Dawn overlay table and restore its base chain.

``TIBERIANDAWN/ODATA.CPP`` is 642 own live lines: thirty static
``OverlayTypeClass`` objects, their ``Pointers`` array, the constructor, the
two factory methods, ``From_Name``, ``Init``, ``Occupy_List``, ``Radar_Icon``,
``Draw_It`` and ``One_Time``. The closure's ``AbstractTypeClass`` and
``ObjectTypeClass`` constructors are out of line, so cpp2rust translates the
derived bodies without the base prefix and never calls the base constructors.
This pass:

1. asserts the shipped shape: the enumerations, both base field lists, the
   derived field list and the thirty-entry table order;
2. reads the translated bodies back and asserts every shipped constant and
   call the unit owns;
3. restores the flattened base prefixes, the base constructor calls, the
   base-pointer casts the translation cannot infer, and the init hook's
   discarded dereferences.

Usage: patch_odata_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

ABSTRACT_FIELDS = (("IniName", "[c_char; 9]"), ("Name", "i32"))
OBJECT_FIELDS = (
    ("IsCrushable", "u32"), ("IsStealthy", "u32"), ("IsSelectable", "u32"),
    ("IsLegalTarget", "u32"), ("IsInsignificant", "u32"), ("IsImmune", "u32"),
    ("IsFlammable", "u32"), ("IsSentient", "u32"), ("Armor", "ArmorType"),
    ("MaxStrength", "u16"), ("ImageData", "*const c_void"),
    ("RadarIcon", "*const c_void"),
)
OWN_FIELDS = (
    ("Type", "OverlayType"), ("FullName", "i32"), ("Land", "LandType"),
    ("DamageLevels", "i32"), ("DamagePoints", "i32"),
    ("IsTheater", "u32"), ("IsWall", "u32"), ("IsHigh", "u32"),
    ("IsTiberium", "u32"), ("IsWooden", "u32"), ("IsCrate", "u32"),
    ("IsRadarVisible", "u32"),
)
STATICS = (
    "Road", "Concrete", "Sandbag", "Cyclone", "Brick", "Barbwire", "Wood",
    "Tiberium1", "Tiberium2", "Tiberium3", "Tiberium4", "Tiberium5",
    "Tiberium6", "Tiberium7", "Tiberium8", "Tiberium9", "Tiberium10",
    "Tiberium11", "Tiberium12", "Squish", "V12", "V13", "V14", "V15",
    "V16", "V17", "V18", "FlagSpot", "WoodCrate", "SteelCrate",
)
POINTERS = (
    "Concrete", "Sandbag", "Cyclone", "Brick", "Barbwire", "Wood",
    "Tiberium1", "Tiberium2", "Tiberium3", "Tiberium4", "Tiberium5",
    "Tiberium6", "Tiberium7", "Tiberium8", "Tiberium9", "Tiberium10",
    "Tiberium11", "Tiberium12", "Road", "Squish", "V12", "V13", "V14",
    "V15", "V16", "V17", "V18", "FlagSpot", "WoodCrate", "SteelCrate",
)

BASE_CALL = """        ObjectTypeClass::construct(
            this.cast(),
            false,
            false,
            iscrushable,
            true,
            false,
            istarget,
            true,
            false,
            fullname,
            ininame,
            ArmorType_ARMOR_NONE,
            0,
        );
"""
ABSTRACT_CALL = "        AbstractTypeClass::construct(this.cast(), name, ini);\n"


def fail(message):
    raise SystemExit("patch_odata_td_output: " + message)


def assert_shape(text):
    for name, value in (("OVERLAY_NONE", -1), ("OVERLAY_CONCRETE", 0),
                        ("OVERLAY_TIBERIUM1", 6), ("OVERLAY_ROAD", 18),
                        ("OVERLAY_STEEL_CRATE", 29), ("OVERLAY_COUNT", 30)):
        if "pub const OverlayType_%s: OverlayType = %d;" % (name, value) not in text:
            fail("OverlayType::%s is not the shipped %d" % (name, value))
    for name, value in (("THEATER_NONE", -1), ("THEATER_DESERT", 0),
                        ("THEATER_WINTER", 3), ("THEATER_COUNT", 4)):
        if "pub const TheaterType_%s: TheaterType = %d;" % (name, value) not in text:
            fail("TheaterType::%s is not the shipped %d" % (name, value))
    for name, value in (("LAND_CLEAR", 0), ("LAND_WALL", 4),
                        ("LAND_TIBERIUM", 5), ("LAND_BEACH", 6)):
        if "pub const LandType_%s: LandType = %d;" % (name, value) not in text:
            fail("LandType::%s is not the shipped %d" % (name, value))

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

    if text.count("[*const OverlayTypeClass; 30]") < 2:
        fail("the Pointers table is not the shipped thirty entries")


def assert_bodies(text):
    for what, needle in (
            ("IsRadarVisible", "(*this).IsRadarVisible = (isradarvisible as u32);"),
            ("IsCrate", "(*this).IsCrate = (iscrate as u32);"),
            ("IsWooden", "(*this).IsWooden = (iswooden as u32);"),
            ("IsHigh", "(*this).IsHigh = (high as u32);"),
            ("IsTheater", "(*this).IsTheater = (theater as u32);"),
            ("IsTiberium", "(*this).IsTiberium = (istiberium as u32);"),
            ("Type", "(*this).Type = iconset;"),
            ("Land", "(*this).Land = ground;"),
            ("IsWall", "(*this).IsWall = (walltype as u32);"),
            ("DamageLevels", "(*this).DamageLevels = damagelevels;"),
            ("DamagePoints", "(*this).DamagePoints = damagepoints;")):
        if needle not in text:
            fail("the constructor lost %s" % what)

    if text.count("OverlayTypeClass::construct(") != len(STATICS):
        fail("the table is not the thirty shipped constructions")
    for name in STATICS:
        pattern = (r"__static_init_%s_\d+\(\).*?OverlayTypeClass::construct\(\s*"
                   r"&raw mut __v," % name)
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct its record" % name)
    for needle in ('c"ROAD".as_ptr()', 'c"CONC".as_ptr()',
                   'c"SBAG".as_ptr()', 'c"TI12".as_ptr()',
                   'c"WCRATE".as_ptr()', 'c"SCRATE".as_ptr()'):
        if needle not in text:
            fail("the table lost the shipped name %s" % needle)

    if "let mut fullname: [c_char; 512]" not in text:
        fail("Init lost the _MAX_FNAME+_MAX_EXT buffer")
    if "MixFileClass::Retrieve(" not in text:
        fail("Init lost the shipped mixfile branch")
    if "(*overlay).IniName.as_ptr()" not in text:
        fail("Init does not build the name from IniName")
    if "(*overlay).IsTheater != 0" not in text:
        fail("Init lost the theatre branch")
    if "Get_Radar_Icon_41(" not in text:
        fail("Init lost the radar-icon call")

    if text.count("return &(*(*Pointers_3_get_mut())[(type_) as usize]);") != 1:
        fail("As_Reference is not the shipped Pointers lookup")

    block = text[text.find("unsafe fn __static_init_Pointers_3()"):]
    block = block[:block.find("pub static Pointers_3:")]
    order = re.findall(r"\(\*(\w+?)_\d+_get_mut\(\)\)", block)
    if tuple(order) != POINTERS:
        fail("Pointers is not the shipped table order: %r" % (order,))


def flatten_base(text):
    start = text.find("pub struct ObjectTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in ABSTRACT_FIELDS)
    note = "\n    // `TYPE.H:232-270`, the flattened `AbstractTypeClass` prefix.\n"
    text = text[:body_start] + note + fields + text[body_start:]

    start = text.find("pub struct OverlayTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join(
        "\n    pub %s: %s," % pair
        for pair in ABSTRACT_FIELDS + OBJECT_FIELDS
    )
    note = "\n    // `TYPE.H:232-365`, the flattened base prefix.\n"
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
    # Rust has no inheritance; the shipped base-method calls and the factory
    # return need the explicit pointer cast.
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
    end = text.find("\n}\n", start)
    block = text[start:end]
    if "return ({" not in block or "__p\n        })" not in block:
        fail("Create_One_Of's return shape changed")
    block = block.replace("__p\n        })", "__p.cast()\n        })")
    return text[:start] + block + text[end:]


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
    text = restore_constructors(text)
    text = restore_casts(text)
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
    print("patch_odata_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
