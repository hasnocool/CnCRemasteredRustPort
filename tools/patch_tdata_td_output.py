#!/usr/bin/env python3
"""Pin the translated Tiberian Dawn terrain table and restore its base chain.

``TIBERIANDAWN/TDATA.CPP`` is the thirty-two-entry terrain-type table: the
static ``Tree1Class``..``Rock7Class`` objects, the ``Pointers`` array, the
eighteen-argument constructor, ``Init``, ``From_Name``, the two creation
routines, ``Occupy_List`` and ``Overlap_List``.

cpp2rust drops the ``AbstractTypeClass``/``ObjectTypeClass`` prefixes and the
base-constructor calls from the derived struct, and leaves the derived-to-base
pointer conversions implicit. This post-pass, each rewrite guarding its
pre-state:

1. flattens the ``AbstractTypeClass`` prefix into ``ObjectTypeClass`` and the
   two base prefixes into ``TerrainTypeClass``;
2. restores the two shipped base-constructor calls
   (``OBJECT.CPP:113-139`` over ``ABSTRACT.CPP:96-102``);
3. makes the two derived-to-base conversions explicit (``Get_Image_Data`` and
   the ``Create_One_Of`` return);
4. asserts the layout, the thirty-two table entries, the shipped names, the
   ``Init`` name token and the balanced braces.

Usage: patch_tdata_td_output.py IN.rs OUT.rs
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

# `TYPE.H:1360-1432`, the derived fields in shipped declaration order.
FIELDS = (
    ("Type", "TerrainType"),
    ("IsDestroyable", "u32"),
    ("IsTransformable", "u32"),
    ("IsTiberiumSpawn", "u32"),
    ("FullName", "i16"),
    ("CenterBase", "u32"),
    ("Theater", "u8"),
)

# The two private list pointers that close the derived struct.
PRIVATE_FIELDS = (
    ("Occupy", "*const i16"),
    ("Overlap", "*const i16"),
)

# `TDATA.CPP:751-784`, the `Pointers` order.
POINTERS = (
    "Tree1Class", "Tree2Class", "Tree3Class", "Tree4Class", "Tree5Class",
    "Tree6Class", "Tree7Class", "Tree8Class", "Tree9Class", "Tree10Class",
    "Tree11Class", "Tree12Class", "Tree13Class", "Tree14Class", "Tree15Class",
    "Tree16Class", "Tree17Class", "Tree18Class", "Split1Class", "Split2Class",
    "Clump1Class", "Clump2Class", "Clump3Class", "Clump4Class", "Clump5Class",
    "Rock1Class", "Rock2Class", "Rock3Class", "Rock4Class", "Rock5Class",
    "Rock6Class", "Rock7Class",
)

NAMES = ("T01", "T02", "T03", "T04", "T05", "T06", "T07", "T08", "T09",
         "T10", "T11", "T12", "T13", "T14", "T15", "T16", "T17", "T18",
         "SPLIT2", "SPLIT3", "TC01", "TC02", "TC03", "TC04", "TC05",
         "ROCK1", "ROCK2", "ROCK3", "ROCK4", "ROCK5", "ROCK6", "ROCK7")

# The enumerator each static spells in its constructor (`TDATA.CPP:47-749`).
POINTER_TYPES = (
    "TERRAIN_TREE1", "TERRAIN_TREE2", "TERRAIN_TREE3", "TERRAIN_TREE4",
    "TERRAIN_TREE5", "TERRAIN_TREE6", "TERRAIN_TREE7", "TERRAIN_TREE8",
    "TERRAIN_TREE9", "TERRAIN_TREE10", "TERRAIN_TREE11", "TERRAIN_TREE12",
    "TERRAIN_TREE13", "TERRAIN_TREE14", "TERRAIN_TREE15", "TERRAIN_TREE16",
    "TERRAIN_TREE17", "TERRAIN_TREE18", "TERRAIN_BLOSSOMTREE1",
    "TERRAIN_BLOSSOMTREE2", "TERRAIN_CLUMP1", "TERRAIN_CLUMP2",
    "TERRAIN_CLUMP3", "TERRAIN_CLUMP4", "TERRAIN_CLUMP5", "TERRAIN_ROCK1",
    "TERRAIN_ROCK2", "TERRAIN_ROCK3", "TERRAIN_ROCK4", "TERRAIN_ROCK5",
    "TERRAIN_ROCK6", "TERRAIN_ROCK7",
)

# `TDATA.CPP:803-838`: the base initialiser list, verbatim.
BASE_CALL = """        ObjectTypeClass::construct(
            this.cast(),
            true,
            is_flammable,
            is_crushable,
            true,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            fullname,
            ininame,
            armor,
            strength,
        );
"""

ABSTRACT_CALL = ("        AbstractTypeClass::construct(this.cast(), fullname, name);\n")


def fail(message: str) -> None:
    raise SystemExit("patch_tdata_td_output: " + message)


def flatten_object(text: str) -> str:
    start = text.find("pub struct ObjectTypeClass {")
    if start < 0:
        fail("ObjectTypeClass is missing")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in ABSTRACT_FIELDS)
    note = "\n    // `TYPE.H:232-270`, the flattened `AbstractTypeClass` prefix.\n"
    return text[:body_start] + note + fields + text[body_start:]


def flatten_terrain(text: str) -> str:
    start = text.find("pub struct TerrainTypeClass {")
    if start < 0:
        fail("TerrainTypeClass is missing")
    body_start = text.find("{", start) + 1
    fields = "".join(
        "\n    pub %s: %s," % pair
        for pair in ABSTRACT_FIELDS + OBJECT_FIELDS
    )
    note = "\n    // `TYPE.H:232-365`, the flattened base prefix.\n"
    return text[:body_start] + note + fields + text[body_start:]


def restore_constructors(text: str) -> str:
    marker = "pub unsafe fn construct(this: *mut Self, mut name: i32, mut ini: *const c_char) {"
    if text.count(marker) != 1:
        fail("the AbstractTypeClass constructor shape changed")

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
    body = text.find(") {", position + len(marker)) + len(") {")
    text = text[:body] + "\n" + ABSTRACT_CALL + text[body:]

    terrain_start = text.find("impl TerrainTypeClass {")
    if terrain_start < 0:
        fail("TerrainTypeClass's impl is missing")
    position = text.find(marker, terrain_start)
    if position < 0:
        fail("TerrainTypeClass's constructor is missing")
    body = text.find(") {", position + len(marker)) + len(") {")
    text = text[:body] + "\n" + BASE_CALL + text[body:]
    return text


def restore_casts(text: str) -> str:
    needle = "ObjectTypeClass::Get_Image_Data(&raw const (*terrain))"
    if text.count(needle) != 1:
        fail("the Init base call moved")
    text = text.replace(
        needle, "ObjectTypeClass::Get_Image_Data((&raw const (*terrain)).cast())")

    needle = "            __p\n        });"
    if text.count(needle) != 1:
        fail("the Create_One_Of return moved")
    text = text.replace(needle, "            __p as *mut ObjectClass\n        });")
    return text


def assert_shape(text: str) -> None:
    for name, value in (("TERRAIN_NONE", -1), ("TERRAIN_TREE1", 0),
                        ("TERRAIN_BLOSSOMTREE1", 18), ("TERRAIN_CLUMP1", 20),
                        ("TERRAIN_ROCK1", 25), ("TERRAIN_ROCK7", 31),
                        ("TERRAIN_COUNT", 32), ("TERRAIN_FIRST", 0)):
        if "pub const TerrainType_%s: TerrainType = %d;" % (name, value) not in text:
            fail("TerrainType_%s is not the shipped value" % name)
    for name, value in (("THEATER_NONE", -1), ("THEATER_DESERT", 0),
                        ("THEATER_JUNGLE", 1), ("THEATER_TEMPERATE", 2),
                        ("THEATER_WINTER", 3), ("THEATER_COUNT", 4)):
        if "pub const TheaterType_%s: TheaterType = %d;" % (name, value) not in text:
            fail("TheaterType_%s is not the shipped value" % name)
    for name, value in (("ARMOR_NONE", 0), ("ARMOR_WOOD", 1),
                        ("ARMOR_STEEL", 3), ("ARMOR_COUNT", 5)):
        if "pub const ArmorType_%s: ArmorType = %d;" % (name, value) not in text:
            fail("ArmorType_%s is not the shipped value" % name)
    for name, value in (("HOUSE_NONE", -1), ("HOUSE_GOOD", 0),
                        ("HOUSE_COUNT", 10), ("HOUSE_FIRST", 0)):
        if "pub const HousesType_%s: HousesType = %d;" % (name, value) not in text:
            fail("HousesType_%s is not the shipped value" % name)

    for name in NAMES:
        needle = 'c"%s".as_ptr()' % name
        if needle not in text:
            fail("the table lost the shipped name %s" % needle)

    if text.count("TerrainTypeClass::construct(") != len(POINTERS):
        fail("the table is not the thirty-two shipped constructions")
    for name, enumerator in zip(POINTERS, POINTER_TYPES):
        pattern = (r"__static_init_%s_\d+\(\).*?TerrainTypeClass::construct\(\s*"
                   r"&raw mut __v,\s*TerrainType_%s," % (name, enumerator))
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct its shipped enumerator" % name)

    if text.count("_makepath_") < 1:
        fail("Init does not call the flattened _makepath")
    if text.count("MixFileClass::Retrieve(") != 1:
        fail("Init lost the shipped mixfile branch")
    if "let mut fullname: [c_char; 512]" not in text:
        fail("Init lost the _MAX_FNAME+_MAX_EXT buffer")
    if not re.search(r"Get_Radar_Icon_\d+\(", text):
        fail("Init lost the radar-icon recorder")
    if not re.search(r"\(\*IsTheaterShape_\d+_get_mut\(\)\) =\s*\n?\s*true;", text):
        fail("Init lost the theater-shape flag")
    if "return ((*this).Occupy);" not in text:
        fail("Occupy_List lost the shipped list")
    if "return ((*this).Overlap);" not in text:
        fail("Overlap_List lost the shipped list")
    if text.count("[32767_i16]") < 2:
        fail("the fallback lists lost REFRESH_EOL")
    # `TDATA.CPP:104`: `XYP_COORD(11,41)` keeps the shipped truncating form.
    if "(((11) * (256)) / (24))" not in text or "(((41) * (256)) / (24))" not in text:
        fail("Tree1Class lost the shipped XYP_COORD composition")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = flatten_object(text)
    text = flatten_terrain(text)
    text = restore_constructors(text)
    text = restore_casts(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")

    start = text.find("pub struct ObjectTypeClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl ObjectTypeClass", body_start)
    got = re.findall(r"pub (\w+): ([^,\n]+),", text[body_start:body_end])
    if got != list(ABSTRACT_FIELDS + OBJECT_FIELDS):
        fail("ObjectTypeClass is not the flattened shipped field order")

    start = text.find("pub struct TerrainTypeClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl TerrainTypeClass", body_start)
    got = re.findall(r"(?:pub )?(\w+): ([^,\n]+),", text[body_start:body_end])
    if got != list(ABSTRACT_FIELDS + OBJECT_FIELDS + FIELDS + PRIVATE_FIELDS):
        fail("TerrainTypeClass is not the flattened shipped field order")

    if text.count("{") != text.count("}"):
        fail("braces do not balance")

    dest.write_text(text)
    print("patch_tdata_td_output: base flattened, 32 entries pinned, %d bytes"
          % len(text))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
