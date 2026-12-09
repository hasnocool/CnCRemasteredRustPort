#!/usr/bin/env python3
"""Pin the translated Red Alert terrain table and restore its base chain.

``REDALERT/TDATA.CPP`` is the thirty-five-entry terrain-type table: the static
``Mine``..``Clump5Class`` objects, the heap ``Init_Heap`` copy-constructs them
onto, ``operator new``/``delete``, ``As_Reference``, ``Init``, ``From_Name``,
the two creation routines, ``Occupy_List``, ``Overlap_List``, ``One_Time`` and
``Coord_Fixup``.

cpp2rust drops the ``AbstractTypeClass``/``ObjectTypeClass`` prefixes and the
base-constructor calls from the derived struct, leaves the derived-to-base
pointer conversions implicit, and lowers the heap copy construction to a
leaking ``Box::new(*static)`` whose pointer is discarded. This post-pass, each
rewrite guarding its pre-state:

1. flattens the ``AbstractTypeClass`` prefix into ``ObjectTypeClass`` and the
   two base prefixes into ``TerrainTypeClass``;
2. restores the two shipped base-constructor calls
   (``OBJECT.CPP:2173-2204`` over ``ABSTRACT.CPP:131-138``);
3. makes the two derived-to-base conversions explicit (``Get_Image_Data`` and
   the ``Create_One_Of`` return);
4. rebinds the thirty-five ``Init_Heap`` copies onto
   ``TFixedIHeapClass::Alloc``;
5. asserts the layout, the thirty-five table entries, the shipped names, the
   ``Init`` name token and the balanced braces.

Usage: patch_tdata_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `TYPE.H:44-107`, the flattened `AbstractTypeClass` prefix.
ABSTRACT_FIELDS = (
    ("RTTI", "RTTIType"),
    ("ID", "i32"),
    ("IniName", "[c_char; 24]"),
    ("FullName", "i32"),
)

# `TYPE.H:180-267`, the flattened `ObjectTypeClass` fields.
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

# `TYPE.H:1534-1612`, the derived fields in shipped declaration order.
FIELDS = (
    ("Type", "TerrainType"),
    ("CenterBase", "u32"),
    ("Theater", "i32"),
    ("IsWaterBased", "u32"),
)

# The two private list pointers that close the derived struct.
PRIVATE_FIELDS = (
    ("Occupy", "*const i16"),
    ("Overlap", "*const i16"),
)

# `TDATA.CPP:590-640`, the `Init_Heap` order.
POINTERS = (
    "Tree1Class", "Tree2Class", "Tree3Class", "Tree5Class", "Tree6Class",
    "Tree7Class", "Tree8Class", "Tree10Class", "Tree11Class", "Tree12Class",
    "Tree13Class", "Tree14Class", "Tree15Class", "Tree16Class", "Tree17Class",
    "Clump1Class", "Clump2Class", "Clump3Class", "Clump4Class", "Clump5Class",
    "Ice01", "Ice02", "Ice03", "Ice04", "Ice05",
    "Boxes01", "Boxes02", "Boxes03", "Boxes04", "Boxes05", "Boxes06",
    "Boxes07", "Boxes08", "Boxes09", "Mine",
)

NAMES = ("T01", "T02", "T03", "T05", "T06", "T07", "T08", "T10", "T11",
         "T12", "T13", "T14", "T15", "T16", "T17",
         "TC01", "TC02", "TC03", "TC04", "TC05",
         "ICE01", "ICE02", "ICE03", "ICE04", "ICE05",
         "BOXES01", "BOXES02", "BOXES03", "BOXES04", "BOXES05", "BOXES06",
         "BOXES07", "BOXES08", "BOXES09", "MINE")

# The enumerator each static spells in its constructor (`TDATA.CPP:74-480`).
POINTER_TYPES = (
    "TERRAIN_TREE1", "TERRAIN_TREE2", "TERRAIN_TREE3", "TERRAIN_TREE5",
    "TERRAIN_TREE6", "TERRAIN_TREE7", "TERRAIN_TREE8", "TERRAIN_TREE10",
    "TERRAIN_TREE11", "TERRAIN_TREE12", "TERRAIN_TREE13", "TERRAIN_TREE14",
    "TERRAIN_TREE15", "TERRAIN_TREE16", "TERRAIN_TREE17",
    "TERRAIN_CLUMP1", "TERRAIN_CLUMP2", "TERRAIN_CLUMP3", "TERRAIN_CLUMP4",
    "TERRAIN_CLUMP5", "TERRAIN_ICE01", "TERRAIN_ICE02", "TERRAIN_ICE03",
    "TERRAIN_ICE04", "TERRAIN_ICE05", "TERRAIN_BOXES01", "TERRAIN_BOXES02",
    "TERRAIN_BOXES03", "TERRAIN_BOXES04", "TERRAIN_BOXES05",
    "TERRAIN_BOXES06", "TERRAIN_BOXES07", "TERRAIN_BOXES08",
    "TERRAIN_BOXES09", "TERRAIN_MINE",
)

# `TDATA.CPP:499-545`: the base initialiser list, verbatim.
BASE_CALL = """        ObjectTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_TERRAINTYPE,
            terrain as i32,
            true,
            true,
            false,
            false,
            true,
            is_immune,
            true,
            fullname,
            ininame,
        );
"""

ABSTRACT_CALL = (
    "        AbstractTypeClass::construct(this.cast(), rtti, id, fullname, name);\n")


def fail(message: str) -> None:
    raise SystemExit("patch_tdata_output: " + message)


def flatten_object(text: str) -> str:
    start = text.find("pub struct ObjectTypeClass {")
    if start < 0:
        fail("ObjectTypeClass is missing")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in ABSTRACT_FIELDS)
    note = "\n    // `TYPE.H:44-107`, the flattened `AbstractTypeClass` prefix.\n"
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
    note = "\n    // `TYPE.H:44-267`, the flattened base prefix.\n"
    return text[:body_start] + note + fields + text[body_start:]


def restore_constructors(text: str) -> str:
    abstract_start = text.find("impl AbstractTypeClass {")
    if abstract_start < 0 or "mut rtti: RTTIType" not in text[
            abstract_start:abstract_start + 400]:
        fail("the AbstractTypeClass constructor shape changed")

    marker = "pub unsafe fn construct(\n        this: *mut Self,"
    positions = [m.start() for m in re.finditer(re.escape(marker), text)]
    if len(positions) != 3:
        fail("the three constructor shapes changed (%d)" % len(positions))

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


def drop_default_derives(text: str) -> str:
    start = text.find("pub struct TerrainTypeClass {")
    if start < 0:
        fail("TerrainTypeClass is missing")
    derive = text.rfind("#[derive(", 0, start)
    if derive < 0:
        fail("TerrainTypeClass's derive is missing")
    end = text.find(")]", derive) + 2
    current = text[derive:end]
    if "Default" in current:
        text = text[:derive] + current.replace(", Default", "") + text[end:]
    return text


def restore_casts(text: str) -> str:
    needle = "AbstractTypeClass::Name(this)"
    if text.count(needle) != 1:
        fail("the Graphic_Name base call moved")
    text = text.replace(needle, "AbstractTypeClass::Name(this.cast())")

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


def rebind_init_heap(text: str) -> str:
    match = re.search(r"pub unsafe fn (TerrainTypes_\d+_get_mut)\(", text)
    if match is None:
        fail("the TerrainTypes accessor is missing")
    accessor = match.group(1)
    pattern = re.compile(
        r"\(Box::leak\(Box::new\(\s*\(\*(\w+_\d+_get_mut)\(\)\),\s*\)\)"
        r" as \*mut TerrainTypeClass\);")
    names = pattern.findall(text)
    if len(names) != len(POINTERS):
        fail("Init_Heap is not the thirty-five shipped copies (%d)" % len(names))

    def replace(match: "re.Match[str]") -> str:
        return (
            "{\n"
            "            let __p = TFixedIHeapClass::Alloc(&raw mut *%s());\n"
            "            if !__p.is_null() {\n"
            "                *__p = *%s();\n"
            "            }\n"
            "        }" % (accessor, match.group(1))
        )

    return pattern.sub(replace, text)


def assert_shape(text: str) -> None:
    for name, value in (("TERRAIN_NONE", -1), ("TERRAIN_TREE1", 0),
                        ("TERRAIN_CLUMP1", 15), ("TERRAIN_ICE01", 20),
                        ("TERRAIN_BOXES01", 25), ("TERRAIN_MINE", 34),
                        ("TERRAIN_COUNT", 35), ("TERRAIN_FIRST", 0)):
        if "pub const TerrainType_%s: TerrainType = %d;" % (name, value) not in text:
            fail("TerrainType_%s is not the shipped value" % name)
    for name, value in (("THEATER_NONE", -1), ("THEATER_TEMPERATE", 0),
                        ("THEATER_SNOW", 1), ("THEATER_INTERIOR", 2),
                        ("THEATER_COUNT", 3)):
        if "pub const TheaterType_%s: TheaterType = %d;" % (name, value) not in text:
            fail("TheaterType_%s is not the shipped value" % name)
    for name, value in (("ARMOR_NONE", 0), ("ARMOR_WOOD", 1),
                        ("ARMOR_STEEL", 3), ("ARMOR_COUNT", 5)):
        if "pub const ArmorType_%s: ArmorType = %d;" % (name, value) not in text:
            fail("ArmorType_%s is not the shipped value" % name)
    if "pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 25;" not in text:
        fail("RTTI_TERRAINTYPE is not the shipped value")

    for name in NAMES:
        needle = 'c"%s".as_ptr()' % name
        if needle not in text:
            fail("the table lost the shipped name %s" % needle)

    if text.count("TerrainTypeClass::construct(") != len(POINTERS):
        fail("the table is not the thirty-five shipped constructions")
    for name, enumerator in zip(POINTERS, POINTER_TYPES):
        pattern = (r"__static_init_%s_\d+\(\).*?TerrainTypeClass::construct\(\s*"
                   r"&raw mut __v,\s*TerrainType_%s," % (name, enumerator))
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct its shipped enumerator" % name)

    if text.count("_makepath_") < 1:
        fail("Init does not call the flattened _makepath")
    if text.count("MFCD::Retrieve(") != 1:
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
    # `TDATA.CPP:88`: `XYP_COORD(12,24)` stays the shipped helper call.
    if "XYP_COORD_" not in text or "(12, 24)" not in text:
        fail("Mine lost the shipped XYP_COORD composition")
    if text.count("Coord_Whole_") < 1:
        fail("Coord_Fixup lost the shipped Coord_Whole")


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
    text = drop_default_derives(text)
    text = rebind_init_heap(text)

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
    print("patch_tdata_output: base flattened, 35 entries pinned, %d bytes"
          % len(text))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
