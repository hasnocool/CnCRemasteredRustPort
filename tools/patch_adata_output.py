#!/usr/bin/env python3
"""Pin the translated Red Alert animation table and restore its base chain.

``REDALERT/ADATA.CPP`` is the animation-type table: 86 static
``AnimTypeClass`` records, the twenty-six-argument constructor, the heap
operators, ``Init_Heap``, ``One_Time``, ``Init``, ``Anim_Name`` and
``As_Reference``.

cpp2rust drops the two base prefixes and the base-constructor calls from the
derived struct, leaves the derived-to-base pointer conversions implicit, and
turns the 86 ``new AnimTypeClass`` expressions into leaked boxes. This
post-pass, each rewrite guarding its pre-state:

1. flattens ``AbstractTypeClass`` into ``ObjectTypeClass`` and both into
   ``AnimTypeClass``;
2. restores the two shipped base-constructor calls (``OBJECT.CPP:2173-2204``
   over ``ABSTRACT.CPP:131-138``);
3. rebinds the 86 heap allocations onto ``TFixedIHeapClass::Alloc`` and the
   static copy the shipped ``new`` performs;
4. drops the derived ``Default`` (the 256-byte ``GraphicName`` has none);
5. asserts the layout, the enumerations, the table's names and the balanced
   braces.

Usage: patch_adata_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `TYPE.H:50-110`, the flattened `AbstractTypeClass` prefix.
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

# `TYPE.H:1662-1900`, the derived fields in shipped declaration order.
ANIM_FIELDS = (
    ("IsNormalized", "u32"),
    ("IsGroundLayer", "u32"),
    ("IsTranslucent", "u32"),
    ("IsWhiteTrans", "u32"),
    ("IsFlameThrower", "u32"),
    ("IsScorcher", "u32"),
    ("IsCraterForming", "u32"),
    ("IsSticky", "u32"),
    ("IsTheater", "u32"),
    ("Type", "AnimType"),
    ("Size", "i32"),
    ("Biggest", "i32"),
    ("Damage", "fixed"),
    ("Delay", "i32"),
    ("Start", "i32"),
    ("LoopStart", "i32"),
    ("LoopEnd", "i32"),
    ("Stages", "i32"),
    ("Loops", "i32"),
    ("Sound", "VocType"),
    ("ChainTo", "AnimType"),
    ("VirtualStages", "i32"),
    ("VirtualScale", "i32"),
    ("VirtualName", "*const c_char"),
    ("VirtualAnim", "AnimType"),
)

# The 86 shipped `new AnimTypeClass` calls (`FIXIT_ANTS`' three are absent).
HEAP_COUNT = 86

INIT_RE = re.compile(
    r"\(Box::leak\(Box::new\(\s*\(\*(\w+_\d+_get_mut\(\))\),\s*\)\)"
    r"\s*as \*mut AnimTypeClass\);",
    re.S,
)

ALLOC_BLOCK = '''        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *%s;
            }
        }'''

ABSTRACT_CALL = (
    "        AbstractTypeClass::construct_2(this.cast(), rtti, id, name, ini);\n"
)

OBJECT_CALL = """        ObjectTypeClass::construct_2(
            this.cast(),
            RTTIType_RTTI_ANIMTYPE,
            anim as i32,
            true,
            true,
            false,
            false,
            true,
            true,
            false,
            0,
            name,
        );
"""


def fail(message: str) -> None:
    raise SystemExit("patch_adata_output: " + message)


def flatten(text: str, struct: str, fields) -> str:
    start = text.find("pub struct %s {" % struct)
    if start < 0:
        fail("%s is missing" % struct)
    body_start = text.find("{", start) + 1
    inserted = "".join("\n    pub %s: %s," % pair for pair in fields)
    note = "\n    // The flattened shipped base prefix.\n"
    return text[:body_start] + note + inserted + text[body_start:]


def restore_constructors(text: str) -> str:
    marker = "pub unsafe fn construct_2(\n        this: *mut Self,"

    def insert_after(impl: str, call: str) -> str:
        start = text.find("impl %s {" % impl)
        if start < 0:
            fail("%s's impl is missing" % impl)
        position = text.find(marker, start)
        if position < 0:
            fail("%s's constructor is missing" % impl)
        body = text.find(") {", position + len(marker)) + len(") {")
        return text[:body] + "\n" + call + text[body:]

    text = insert_after("ObjectTypeClass", ABSTRACT_CALL)
    text = insert_after("AnimTypeClass", OBJECT_CALL)
    return text


def restore_init_heap(text: str) -> str:
    def replace(match):
        return ALLOC_BLOCK % match.group(1)

    text, count = INIT_RE.subn(replace, text)
    if count != HEAP_COUNT:
        fail("Init_Heap's new-expression count changed (%d)" % count)
    return text


def drop_default(text: str, struct: str) -> str:
    needle = "#[derive(Copy, Clone, Default)]\npub struct %s {" % struct
    if text.count(needle) != 1:
        fail("the %s derive moved" % struct)
    return text.replace(needle, "#[derive(Copy, Clone)]\npub struct %s {" % struct)


def assert_shape(text: str) -> None:
    for name, value in (("ANIM_NONE", -1), ("ANIM_FBALL1", 0),
                        ("ANIM_BEACON", 80), ("ANIM_BEACON_VIRTUAL", 85),
                        ("ANIM_COUNT", 86), ("ANIM_FIRST", 0)):
        if "pub const AnimType_%s: AnimType = %d;" % (name, value) not in text:
            fail("AnimType_%s is not the shipped value" % name)
    if "pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;" not in text:
        fail("RTTI_ANIMTYPE is not the shipped value")
    for name, value in (("VOC_NONE", -1), ("VOC_MINEBLOW", 34),
                        ("VOC_KABOOM30", 76), ("VOC_KABOOM25", 77)):
        if "pub const VocType_%s: VocType = %d;" % (name, value) not in text:
            fail("VocType_%s is not the shipped value" % name)
    if "pub const anon_5_ANIM_HEAP_CAPACITY: anon_5 = 128;" not in text:
        fail("ANIM_HEAP_CAPACITY is not the shipped value")
    if "pub const anon_5_ANIM_HEAP_SLOT: anon_5 = 1024;" not in text:
        fail("ANIM_HEAP_SLOT is not the shipped value")

    if text.count("AnimTypeClass::construct_2(") != HEAP_COUNT:
        fail("the table is not the %d shipped constructions" % HEAP_COUNT)
    for name in ("ATOMSFX", "SPUTDOOR", "FBALL1", "BEACON", "FIRE3"):
        if 'c"%s"' % name not in text and 'c"%s"' % name.lower() not in text:
            fail("the table lost the shipped name %s" % name)
    if text.count("_makepath_3(") != 3:
        fail("the unit does not make both shipped names")
    if text.count("MFCD::Retrieve(") != 2:
        fail("the unit lost the shipped mixfile branches")
    if "As_Reference(AnimType_ANIM_BEACON_VIRTUAL)" not in text:
        fail("Init lost the virtual beacon copy")
    if "As_Reference(AnimType_ANIM_BEACON)" not in text:
        fail("Init lost the beacon source")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = flatten(text, "ObjectTypeClass", ABSTRACT_FIELDS)
    text = flatten(text, "AnimTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS)
    text = restore_constructors(text)
    text = restore_init_heap(text)
    text = drop_default(text, "AnimTypeClass")

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")

    checks = (
        ("ObjectTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS),
        ("AnimTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS + ANIM_FIELDS),
    )
    for struct, wanted in checks:
        start = text.find("pub struct %s {" % struct)
        body_start = text.find("{", start) + 1
        body_end = text.find("}\nimpl %s" % struct, body_start)
        got = re.findall(r"pub (\w+): ([^,\n]+),", text[body_start:body_end])
        if got != list(wanted):
            fail("%s is not the flattened shipped field order" % struct)

    if text.count("{") != text.count("}"):
        fail("braces do not balance")

    dest.write_text(text)
    print("patch_adata_output: base flattened, %d heap allocations restored"
          % HEAP_COUNT)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
