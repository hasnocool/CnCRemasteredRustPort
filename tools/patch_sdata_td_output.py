#!/usr/bin/env python3
"""Pin the translated Tiberian Dawn smudge table and restore its base chain.

``TIBERIANDAWN/SDATA.CPP`` is the fifteen-entry smudge-type table: the static
``Crater1``..``Bibx3`` objects, the ``Pointers`` array, the seven-argument
constructor, ``From_Name``, ``Occupy_List``, ``Init``, the two creation
routines, ``Draw_It`` and the empty ``One_Time``.

cpp2rust drops the ``AbstractTypeClass``/``ObjectTypeClass`` prefixes and the
base-constructor calls from the derived struct, and leaves the derived-to-base
pointer conversions implicit. This post-pass, each rewrite guarding its
pre-state:

1. flattens the ``AbstractTypeClass`` prefix into ``ObjectTypeClass`` and the
   two base prefixes into ``SmudgeTypeClass``;
2. restores the two shipped base-constructor calls
   (``OBJECT.CPP:113-139`` over ``ABSTRACT.CPP:96-102``);
3. makes the two derived-to-base conversions explicit (``Get_Image_Data`` and
   the ``Create_One_Of`` return);
4. asserts the layout, the fifteen table entries, the shipped names, the
   ``Init`` name token and the balanced braces.

Usage: patch_sdata_td_output.py IN.rs OUT.rs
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

# `TYPE.H:1952-2005`, the derived fields in shipped declaration order.
FIELDS = (
    ("Type", "SmudgeType"),
    ("FullName", "i32"),
    ("Width", "i32"),
    ("Height", "i32"),
    ("IsCrater", "u32"),
    ("IsBib", "u32"),
)

# `SDATA.CPP:47-180`, the `Pointers` order.
POINTERS = (
    "Crater1", "Crater2", "Crater3", "Crater4", "Crater5", "Crater6",
    "Scorch1", "Scorch2", "Scorch3", "Scorch4", "Scorch5", "Scorch6",
    "Bibx1", "Bibx2", "Bibx3",
)

NAMES = ("CR1", "CR2", "CR3", "CR4", "CR5", "CR6",
         "SC1", "SC2", "SC3", "SC4", "SC5", "SC6", "BIB1", "BIB2", "BIB3")

# The enumerator each static spells in its constructor (`SDATA.CPP:47-180`).
POINTER_TYPES = (
    "SMUDGE_CRATER1", "SMUDGE_CRATER2", "SMUDGE_CRATER3", "SMUDGE_CRATER4",
    "SMUDGE_CRATER5", "SMUDGE_CRATER6", "SMUDGE_SCORCH1", "SMUDGE_SCORCH2",
    "SMUDGE_SCORCH3", "SMUDGE_SCORCH4", "SMUDGE_SCORCH5", "SMUDGE_SCORCH6",
    "SMUDGE_BIB1", "SMUDGE_BIB2", "SMUDGE_BIB3",
)

# `SDATA.CPP:216-225`: the base initialiser list, verbatim.
BASE_CALL = """        ObjectTypeClass::construct(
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

ABSTRACT_CALL = ("        AbstractTypeClass::construct(this.cast(), fullname, name);\n")


def fail(message: str) -> None:
    raise SystemExit("patch_sdata_td_output: " + message)


def flatten_object(text: str) -> str:
    start = text.find("pub struct ObjectTypeClass {")
    if start < 0:
        fail("ObjectTypeClass is missing")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in ABSTRACT_FIELDS)
    note = "\n    // `TYPE.H:232-270`, the flattened `AbstractTypeClass` prefix.\n"
    return text[:body_start] + note + fields + text[body_start:]


def flatten_smudge(text: str) -> str:
    start = text.find("pub struct SmudgeTypeClass {")
    if start < 0:
        fail("SmudgeTypeClass is missing")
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

    smudge_start = text.find("impl SmudgeTypeClass {")
    if smudge_start < 0:
        fail("SmudgeTypeClass's impl is missing")
    position = text.find(marker, smudge_start)
    if position < 0:
        fail("SmudgeTypeClass's constructor is missing")
    body = text.find(") {", position + len(marker)) + len(") {")
    text = text[:body] + "\n" + BASE_CALL + text[body:]
    return text


def restore_casts(text: str) -> str:
    needle = "ObjectTypeClass::Get_Image_Data(this)"
    if text.count(needle) != 1:
        fail("the Draw_It base call moved")
    text = text.replace(needle, "ObjectTypeClass::Get_Image_Data(this.cast())")

    needle = "            __p\n        });"
    if text.count(needle) != 1:
        fail("the Create_One_Of return moved")
    text = text.replace(needle, "            __p as *mut ObjectClass\n        });")
    return text


def assert_shape(text: str) -> None:
    for name, value in (("SMUDGE_NONE", -1), ("SMUDGE_CRATER1", 0),
                        ("SMUDGE_BIB1", 12), ("SMUDGE_BIB3", 14),
                        ("SMUDGE_COUNT", 15), ("SMUDGE_FIRST", 0)):
        if "pub const SmudgeType_%s: SmudgeType = %d;" % (name, value) not in text:
            fail("SmudgeType_%s is not the shipped value" % name)
    for name, value in (("THEATER_NONE", -1), ("THEATER_DESERT", 0),
                        ("THEATER_JUNGLE", 1), ("THEATER_TEMPERATE", 2),
                        ("THEATER_WINTER", 3), ("THEATER_COUNT", 4)):
        if "pub const TheaterType_%s: TheaterType = %d;" % (name, value) not in text:
            fail("TheaterType_%s is not the shipped value" % name)
    if "pub const ArmorType_ARMOR_NONE: ArmorType = 0;" not in text:
        fail("ARMOR_NONE is not the shipped value")

    for name in NAMES:
        needle = 'c"%s".as_ptr()' % name
        if needle not in text:
            fail("the table lost the shipped name %s" % needle)

    if text.count("SmudgeTypeClass::construct(") != len(POINTERS):
        fail("the table is not the fifteen shipped constructions")
    for name, enumerator in zip(POINTERS, POINTER_TYPES):
        pattern = (r"__static_init_%s_\d+\(\).*?SmudgeTypeClass::construct\(\s*"
                   r"&raw mut __v,\s*SmudgeType_%s," % (name, enumerator))
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct its shipped enumerator" % name)

    if text.count("                            _makepath_7(") != 1:
        fail("Init does not call the flattened _makepath")
    if text.count("MixFileClass::Retrieve(") != 1:
        fail("Init lost the shipped mixfile branch")
    if "let mut fullname: [c_char; 512]" not in text:
        fail("Init lost the _MAX_FNAME+_MAX_EXT buffer")
    if "CC_Draw_Shape_39(" not in text:
        fail("Draw_It lost the draw recorder")
    if "(*IsTheaterShape_5_get_mut()) = true;" not in text:
        fail("Draw_It lost the theater-shape flag")
    if "return ((*_occupy_38_get_mut()).as_mut_ptr())" not in text:
        fail("Occupy_List lost the shipped static list")
    if "(*ptr) = 32767_i16;" not in text:
        fail("Occupy_List lost REFRESH_EOL")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = flatten_object(text)
    text = flatten_smudge(text)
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

    start = text.find("pub struct SmudgeTypeClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl SmudgeTypeClass", body_start)
    got = re.findall(r"pub (\w+): ([^,\n]+),", text[body_start:body_end])
    if got != list(ABSTRACT_FIELDS + OBJECT_FIELDS + FIELDS):
        fail("SmudgeTypeClass is not the flattened shipped field order")

    if text.count("{") != text.count("}"):
        fail("braces do not balance")

    dest.write_text(text)
    print("patch_sdata_td_output: base flattened, 15 entries pinned, %d bytes"
          % len(text))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
