#!/usr/bin/env python3
"""Pin the translated Red Alert smudge table and restore its base chain.

``REDALERT/SDATA.CPP`` is the fifteen-entry smudge-type table: the static
``Crater1``..``Bibx3`` records, the seven-argument constructor, the heap
operators, ``Init_Heap``, ``From_Name``, ``Occupy_List``, ``Init``, the two
creation routines, ``Draw_It`` and the empty ``One_Time``.

cpp2rust drops the ``AbstractTypeClass``/``ObjectTypeClass`` prefixes and the
base-constructor calls from the derived struct, leaves the derived-to-base
pointer conversions implicit, and turns the fifteen ``new SmudgeTypeClass``
expressions into leaked boxes. This post-pass, each rewrite guarding its
pre-state:

1. flattens the ``AbstractTypeClass`` prefix into ``ObjectTypeClass`` and the
   two base prefixes into ``SmudgeTypeClass``;
2. restores the two shipped base-constructor calls
   (``OBJECT.CPP:2173-2204`` over ``ABSTRACT.CPP:131-138``);
3. rebinds the fifteen heap allocations onto ``TFixedIHeapClass::Alloc`` and
   the static copy the shipped ``new`` performs;
4. makes the two derived-to-base conversions explicit (``Get_Image_Data`` and
   the ``Create_One_Of`` return);
5. asserts the layout, the fifteen construction names, the heap bounds and the
   balanced braces.

Usage: patch_sdata_output.py IN.rs OUT.rs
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

# `TYPE.H:1995-2049`, the derived fields in shipped declaration order.
FIELDS = (
    ("Type", "SmudgeType"),
    ("Width", "i32"),
    ("Height", "i32"),
    ("IsCrater", "u32"),
    ("IsBib", "u32"),
)

# `SDATA.CPP:47-180`, the `Init_Heap` allocation order.
HEAP_NAMES = (
    "Crater1", "Crater2", "Crater3", "Crater4", "Crater5", "Crater6",
    "Scorch1", "Scorch2", "Scorch3", "Scorch4", "Scorch5", "Scorch6",
    "Bibx1", "Bibx2", "Bibx3",
)

INIT_RE = re.compile(
    r"\(Box::leak\(Box::new\(\s*\(\*(\w+_\d+_get_mut\(\))\),\s*\)\)"
    r"\s*as \*mut SmudgeTypeClass\);",
    re.S,
)

ALLOC_BLOCK = '''        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *%s;
            }
        }'''

BASE_CALL = """        ObjectTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_SMUDGETYPE,
            smudge as i32,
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

ABSTRACT_CALL = (
    "        AbstractTypeClass::construct(this.cast(), rtti, id, fullname, name);\n"
)


def fail(message: str) -> None:
    raise SystemExit("patch_sdata_output: " + message)


def flatten_object(text: str) -> str:
    start = text.find("pub struct ObjectTypeClass {")
    if start < 0:
        fail("ObjectTypeClass is missing")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in ABSTRACT_FIELDS)
    note = "\n    // `TYPE.H:44-107`, the flattened `AbstractTypeClass` prefix.\n"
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
    note = "\n    // `TYPE.H:44-267`, the flattened base prefix.\n"
    return text[:body_start] + note + fields + text[body_start:]


def restore_constructors(text: str) -> str:
    if text.count("mut rtti: RTTIType,") != 2:
        fail("the AbstractTypeClass constructor shape changed")

    marker = "pub unsafe fn construct(\n        this: *mut Self,"
    positions = [m.start() for m in re.finditer(re.escape(marker), text)]
    if len(positions) < 3:
        fail("the base constructor shapes changed (%d)" % len(positions))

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


def restore_init_heap(text: str) -> str:
    def replace(match):
        return ALLOC_BLOCK % match.group(1)

    text, count = INIT_RE.subn(replace, text)
    if count != len(HEAP_NAMES):
        fail("Init_Heap's new-expression count changed (%d)" % count)
    for name in HEAP_NAMES:
        if ("*%s_" % name) not in text:
            fail("Init_Heap does not copy %s" % name)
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
    for name, value in (("THEATER_NONE", -1), ("THEATER_TEMPERATE", 0),
                        ("THEATER_SNOW", 1), ("THEATER_INTERIOR", 2),
                        ("THEATER_COUNT", 3)):
        if "pub const TheaterType_%s: TheaterType = %d;" % (name, value) not in text:
            fail("TheaterType_%s is not the shipped value" % name)
    if "pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;" not in text:
        fail("RTTI_SMUDGETYPE is not the shipped value")
    if "pub const anon_9_SMUDGE_HEAP_CAPACITY: anon_9 = 32;" not in text:
        fail("SMUDGE_HEAP_CAPACITY is not the shipped value")
    if "pub const anon_9_SMUDGE_HEAP_SLOT: anon_9 = 512;" not in text:
        fail("SMUDGE_HEAP_SLOT is not the shipped value")

    for name in ("CR1", "CR2", "CR3", "CR4", "CR5", "CR6",
                 "SC1", "SC2", "SC3", "SC4", "SC5", "SC6",
                 "BIB1", "BIB2", "BIB3"):
        needle = 'c"%s".as_ptr()' % name
        if needle not in text:
            fail("the table lost the shipped name %s" % needle)

    if text.count("SmudgeTypeClass::construct(") != len(HEAP_NAMES):
        fail("the table is not the fifteen shipped constructions")
    for name in HEAP_NAMES:
        pattern = (r"__static_init_%s_\d+\(\).*?SmudgeTypeClass::construct\(\s*"
                   r"&raw mut __v,\s*SmudgeType_SMUDGE_" % name)
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct its shipped enumerator" % name)

    if text.count("                            _makepath_7(") != 1:
        fail("Init does not call the flattened _makepath")
    if text.count("MFCD::Retrieve(") != 1:
        fail("Init lost the shipped mixfile branch")
    if "let mut fullname: [c_char; 512]" not in text:
        fail("Init lost the _MAX_FNAME+_MAX_EXT buffer")
    if "CC_Draw_Shape_40(" not in text:
        fail("Draw_It lost the draw recorder")
    if "return ((*_occupy_39_get_mut()).as_mut_ptr())" not in text:
        fail("Occupy_List lost the shipped static list")
    if "(*ptr) = 32767_i16;" not in text:
        fail("Occupy_List lost REFRESH_EOL")
    if "TFixedIHeapClass::Ptr(" not in text:
        fail("As_Reference lost the heap lookup")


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
    text = restore_init_heap(text)
    text = restore_casts(text)

    # `GraphicName` is 256 bytes, which this toolchain does not implement
    # `Default` for; the shipped object is zero-initialised explicitly, so the
    # derived `Default` is not used anywhere.
    needle = "#[derive(Copy, Clone, Default)]\npub struct SmudgeTypeClass {"
    if text.count(needle) != 1:
        fail("the SmudgeTypeClass derive moved")
    text = text.replace(needle, "#[derive(Copy, Clone)]\npub struct SmudgeTypeClass {")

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
    print("patch_sdata_output: base flattened, %d heap allocations restored"
          % len(HEAP_NAMES))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
