#!/usr/bin/env python3
"""Pin the translated Tiberian Dawn animation table and restore its base chain.

``TIBERIANDAWN/ADATA.CPP`` is 2112 own live lines: 85 live ``static const``
records (101 declarations counting the 16 under ``#ifdef NEVER``), the
``Pointers`` array, the twenty-four-argument constructor and ``One_Time``. The closure's ``ObjectTypeClass``/``AbstractTypeClass``
constructors are out of line in the extraction, so cpp2rust translates the
derived bodies without the base prefix and never calls the base constructors.
This pass:

1. **asserts the shipped shape** -- the enumerations, both base field lists and
   the derived field list in declaration order;
2. **reads the translated bodies back** and asserts every shipped constant and
   call the unit owns (the constructor's writes, all 85 table entries in
   ``Pointers`` order, ``One_Time``'s ``_makepath`` + ``MixFileClass::Retrieve``
   assignment, ``As_Reference``'s ``Pointers`` lookup, the ``Load_Alloc_Data``
   body);
3. **restores what the translation dropped**:
   - the ``AbstractTypeClass`` prefix in ``ObjectTypeClass`` and the
     ``AbstractTypeClass`` + ``ObjectTypeClass`` prefix in ``AnimTypeClass``,
     so each derived struct is the flattened shipped layout;
   - the base constructor calls (``AbstractTypeClass::construct`` and the
     shipped ``ObjectTypeClass::construct`` argument list);
   - the ``SEEK_SET``/``SEEK_END`` values the CRT spells as macros;
   - the file-class base-pointer cast on the allocator call.

Usage: patch_adata_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `TYPE.H:232-264`, the flattened `AbstractTypeClass` prefix.
ABSTRACT_FIELDS = (
    ("IniName", "[c_char; 9]"),
    ("Name", "i32"),
)

# `TYPE.H:272-387`, the flattened `ObjectTypeClass` fields.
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

# `TYPE.H:1528-1680`, the derived fields in shipped declaration order.
FIELDS = (
    ("IsNormalized", "u32"),
    ("IsGroundLayer", "u32"),
    ("IsTranslucent", "u32"),
    ("IsWhiteTrans", "u32"),
    ("IsFlameThrower", "u32"),
    ("IsScorcher", "u32"),
    ("IsCraterForming", "u32"),
    ("IsSticky", "u32"),
    ("Type", "AnimType"),
    ("Size", "i32"),
    ("Biggest", "i32"),
    ("Damage", "u32"),
    ("Delay", "u8"),
    ("Start", "i32"),
    ("LoopStart", "i32"),
    ("LoopEnd", "i32"),
    ("Stages", "i32"),
    ("Loops", "c_char"),
    ("Sound", "VocType"),
    ("ChainTo", "AnimType"),
    ("VirtualStages", "i32"),
    ("VirtualScale", "i32"),
    ("VirtualAnim", "AnimType"),
)

# `ADATA.CPP:2440-2535`: the `Pointers` order, read off the shipped array.
POINTERS = (
    "FBall1", "Grenade", "Frag1", "Frag3", "VehHit1", "VehHit2", "VehHit3",
    "ArtExp1", "Napalm1", "Napalm2", "Napalm3", "SmokePuff", "Piff",
    "PiffPiff", "FlameN", "FlameNE", "FlameE", "FlameSE", "FlameS",
    "FlameSW", "FlameW", "FlameNW", "ChemN", "ChemNE", "ChemE", "ChemSE",
    "ChemS", "ChemSW", "ChemW", "ChemNW", "Fire3", "Fire2", "Fire1",
    "Fire4", "Gunfire", "SmokeM", "BurnSmall", "BurnMed", "BurnBig",
    "OnFireSmall", "OnFireMed", "OnFireBig", "SAMN", "SAMNE", "SAME",
    "SAMSE", "SAMS", "SAMSW", "SAMW", "SAMNW", "GUNN", "GUNNE", "GUNE",
    "GUNSE", "GUNS", "GUNSW", "GUNW", "GUNNW", "LZSmoke", "IonCannon",
    "AtomBomb", "CDeviator", "CDollar", "CEarth", "CEmpulse", "CInvun",
    "CMine", "CRapid", "CStealth", "CMissile", "AtomDoor", "MoveFlash",
    "OilFieldBurn", "TricDie", "TRexDie", "StegDie", "RaptDie", "ChemBall",
    "Flag", "Beacon", "Fire3Virtual", "Fire2Virtual", "Fire1Virtual",
    "Fire4Virtual", "BeaconVirtual",
)

ABSTRACT_CALL = "        AbstractTypeClass::construct(this.cast(), fullname, name);\n"

BASE_CALL = """        ObjectTypeClass::construct(
            this.cast(),
            true,
            false,
            false,
            true,
            false,
            false,
            true,
            true,
            0,
            name,
            ArmorType_ARMOR_NONE,
            0,
        );
"""


def fail(message: str) -> None:
    raise SystemExit("patch_adata_td_output: " + message)


def assert_shape(text: str) -> None:
    for name, value in (("ANIM_NONE", -1), ("ANIM_FBALL1", 0),
                        ("ANIM_GRENADE", 1), ("ANIM_BEACON_VIRTUAL", 84),
                        ("ANIM_COUNT", 85), ("ANIM_FIRST", 0),
                        ("RTTI_ANIMTYPE", 12), ("THEATER_COUNT", 4),
                        ("ARMOR_COUNT", 5), ("VOC_NONE", -1),
                        ("VOC_FLAMER1", 40), ("VOC_GUN20", 43),
                        ("VOC_ION_CANNON", 49), ("VOC_NUKE_EXPLODE", 53),
                        ("VOC_XPLOBIG4", 77), ("VOC_XPLOBIG6", 78),
                        ("VOC_XPLOS", 81), ("VOC_XPLOSML2", 82)):
        if "pub const AnimType_%s: AnimType = %d;" % (name, value) not in text \
                and "pub const VocType_%s: VocType = %d;" % (name, value) not in text \
                and "pub const %s: i32 = %d;" % (name, value) not in text \
                and "pub const RTTIType_%s: RTTIType = %d;" % (name, value) not in text \
                and "pub const TheaterType_%s: TheaterType = %d;" % (name, value) not in text \
                and "pub const ArmorType_%s: ArmorType = %d;" % (name, value) not in text:
            fail("the enumeration lost %s = %d" % (name, value))

    def fields(struct: str, expected: tuple) -> None:
        start = text.find("pub struct %s {" % struct)
        if start < 0:
            fail("%s is missing" % struct)
        body_start = text.find("{", start) + 1
        body_end = text.find("}\n", body_start)
        body = text[body_start:body_end]
        got = re.findall(r"pub (\w+): ([^,]+),", body)
        if got != list(expected):
            fail("%s is not the shipped field order: %r" % (struct, got))

    fields("AbstractTypeClass", ABSTRACT_FIELDS)
    fields("ObjectTypeClass", OBJECT_FIELDS)
    fields("AnimTypeClass", FIELDS)


def assert_bodies(text: str) -> None:
    for what, needle in (
        ("IsNormalized", "(*this).IsNormalized = (isnormal as u32);"),
        ("IsGroundLayer", "(*this).IsGroundLayer = (ground as u32);"),
        ("IsTranslucent", "(*this).IsTranslucent = (istrans as u32);"),
        ("IsWhiteTrans", "(*this).IsWhiteTrans = (iswhitetrans as u32);"),
        ("IsFlameThrower", "(*this).IsFlameThrower = (isflame as u32);"),
        ("IsScorcher", "(*this).IsScorcher = (isscorcher as u32);"),
        ("IsCraterForming", "(*this).IsCraterForming = (iscrater as u32);"),
        ("IsSticky", "(*this).IsSticky = (issticky as u32);"),
        ("Type", "(*this).Type = anim;"),
        ("Size", "(*this).Size = size;"),
        ("Biggest", "(*this).Biggest = biggest;"),
        ("Damage", "(*this).Damage = damage;"),
        ("Delay", "(*this).Delay = (delaytime as u8);"),
        ("Start", "(*this).Start = start;"),
        ("LoopStart", "(*this).LoopStart = loopstart;"),
        ("LoopEnd", "(*this).LoopEnd = loopend;"),
        ("Stages", "(*this).Stages = stages;"),
        ("Loops", "(*this).Loops = (loops as c_char);"),
        ("Sound", "(*this).Sound = sound;"),
        ("ChainTo", "(*this).ChainTo = chainto;"),
        ("VirtualStages", "(*this).VirtualStages = virtualstages;"),
        ("VirtualScale", "(*this).VirtualScale = virtualscale;"),
        ("VirtualAnim", "(*this).VirtualAnim = virtualanim;"),
    ):
        if needle not in text:
            fail("the constructor lost %s" % what)

    if text.count("AnimTypeClass::construct(") != 85:
        fail("the table is not the 85 live shipped constructions")
    for name, anim in (("FBall1", "ANIM_FBALL1"), ("Grenade", "ANIM_GRENADE"),
                       ("Frag1", "ANIM_FRAG1"), ("Fire3", "ANIM_FIRE_SMALL"),
                       ("Beacon", "ANIM_BEACON"),
                       ("BeaconVirtual", "ANIM_BEACON_VIRTUAL")):
        pattern = (r"__static_init_%s_\d+\(\).*?AnimTypeClass::construct\(\s*"
                   r"&raw mut __v,\s*AnimType_%s," % (name, anim))
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct %s" % (name, anim))
    for needle in ('c"FBALL1".as_ptr()', 'c"VEH-HIT2".as_ptr()',
                   'c"FRAG1".as_ptr()', 'c"FRAG3".as_ptr()',
                   'c"ATOMSFX".as_ptr()', 'c"MOVEFLSH".as_ptr()',
                   'c"BEACON".as_ptr()', 'c"TRIC".as_ptr()',
                   'c"TREX".as_ptr()', 'c"MINIGUN".as_ptr()'):
        if needle not in text:
            fail("the table lost the shipped name %s" % needle)

    if text.count("_makepath_0(") != 2:
        fail("One_Time does not call the flattened _makepath")
    if text.count("MixFileClass::Retrieve(") != 1:
        fail("One_Time lost the shipped mixfile branch")
    if text.count("Load_Alloc_Data_89(&mut file)") != 1:
        fail("One_Time does not pass the RawFileClass to the allocator")
    if "if ((unsafe { RawFileClass::Is_Available(&raw mut file, 0) }) != 0)" not in text:
        fail("One_Time lost the shipped Is_Available gate")
    if ".IniName" not in text:
        fail("One_Time does not build the name from IniName")
    if "let mut fullname: [c_char; 512]" not in text:
        fail("One_Time lost the _MAX_FNAME+_MAX_EXT buffer")

    if "return &(*(*Pointers_3_get_mut())[(type_) as usize]);" not in text:
        fail("As_Reference is not the shipped Pointers lookup")

    if "let mut size: i32 = (unsafe { FileClass::Size(&raw mut (*file)) });" not in text:
        fail("Load_Alloc_Data does not size the file")
    if "FileClass::Read(&raw mut (*file), (ptr as *mut c_void), size)" not in text:
        fail("Load_Alloc_Data does not read the file")

    block = text[text.find("unsafe fn __static_init_Pointers_3()"):]
    block = block[:block.find("pub static Pointers_3:")]
    order = re.findall(r"\(\*(\w+?)_\d+_get_mut\(\)\)", block)
    if tuple(order) != POINTERS:
        fail("Pointers is not the shipped table order: %r" % (order,))


def flatten_base(text: str) -> str:
    start = text.find("pub struct ObjectTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in ABSTRACT_FIELDS)
    note = ("\n    // `TYPE.H:232-264`, the flattened `AbstractTypeClass` prefix.\n")
    text = text[:body_start] + note + fields + text[body_start:]

    start = text.find("pub struct AnimTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join(
        "\n    pub %s: %s," % pair
        for pair in ABSTRACT_FIELDS + OBJECT_FIELDS
    )
    note = ("\n    // `TYPE.H:232-387`, the flattened base prefix.\n")
    return text[:body_start] + note + fields + text[body_start:]


def restore_constructors(text: str) -> str:
    marker = "pub unsafe fn construct(\n        this: *mut Self,"
    if text.count(marker) != 2:
        fail("the two base constructor shapes changed (%d)"
             % text.count(marker))
    object_start = text.find("impl ObjectTypeClass {")
    if object_start < 0:
        fail("ObjectTypeClass's impl is missing")
    position = text.find(marker, object_start)
    if position < 0:
        fail("ObjectTypeClass's constructor is missing")
    position += len(marker)
    body = text.find(") {", position) + len(") {")
    text = text[:body] + "\n" + ABSTRACT_CALL + text[body:]

    anim_start = text.find("impl AnimTypeClass {")
    if anim_start < 0:
        fail("AnimTypeClass's impl is missing")
    position = text.find(marker, anim_start)
    if position < 0:
        fail("AnimTypeClass's constructor is missing")
    position += len(marker)
    body = text.find(") {", position) + len(") {")
    text = text[:body] + "\n" + BASE_CALL + text[body:]
    return text


def restore_allocator_call(text: str) -> str:
    needle = "Load_Alloc_Data_89(&mut file)"
    if text.count(needle) != 1:
        fail("the allocator call shape changed")
    return text.replace(needle, "Load_Alloc_Data_89((&raw mut file).cast())")


def restore_seek(text: str) -> str:
    for name, value in (("SEEK_SET", 0), ("SEEK_END", 2)):
        needle = "::libc::%s" % name
        if needle not in text:
            fail("the Seek branch lost %s" % name)
        text = text.replace(needle, "%d /* %s */" % (value, name))
    return text


def restore_globals(text: str) -> str:
    return re.sub(r"^    \*(\w+_get\(\));$", r"    let _ = \1;", text,
                  flags=re.M)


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
    text = restore_allocator_call(text)
    text = restore_seek(text)
    text = restore_globals(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")
    if any("LazyCell" in line for line in text.splitlines()
           if not line.lstrip().startswith("///")):
        fail("a LazyCell spelling survived")

    start = text.find("pub struct ObjectTypeClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl ObjectTypeClass", body_start)
    body = text[body_start:body_end]
    got = re.findall(r"pub (\w+): ([^,]+),", body)
    if got != list(ABSTRACT_FIELDS + OBJECT_FIELDS):
        fail("ObjectTypeClass is not the flattened shipped field order")

    start = text.find("pub struct AnimTypeClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl AnimTypeClass", body_start)
    body = text[body_start:body_end]
    got = re.findall(r"pub (\w+): ([^,]+),", body)
    if got != list(ABSTRACT_FIELDS + OBJECT_FIELDS + FIELDS):
        fail("AnimTypeClass is not the flattened shipped field order")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_adata_td_output: %d bytes written to %s"
          % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
