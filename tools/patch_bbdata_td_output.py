#!/usr/bin/env python3
"""Pin the translated Tiberian Dawn bullet table and restore its base chain.

``TIBERIANDAWN/BBDATA.CPP`` is 495 own live lines: nineteen ``static const``
table entries, the ``Pointers`` array, the constructor and ``One_Time``. The
closure's ``ObjectTypeClass``/``AbstractTypeClass`` constructors are out of
line in the extraction, so cpp2rust translates the derived bodies without the
base prefix and never calls the base constructors. This pass:

1. **asserts the shipped shape** -- the five enumerations, both base field
   lists and the derived field list in declaration order;
2. **reads the translated bodies back** and asserts every shipped constant and
   call the unit owns (the constructor's writes, all nineteen table entries in
   ``Pointers`` order, ``One_Time``'s ``_makepath`` + ``MixFileClass::Retrieve``
   assignment, ``As_Reference``'s ``Ptr`` lookup, the ``Load_Alloc_Data`` body);
3. **restores what the translation dropped**:
   - the ``AbstractTypeClass`` prefix in ``ObjectTypeClass`` and the
     ``AbstractTypeClass`` + ``ObjectTypeClass`` prefix in ``BulletTypeClass``,
     so each derived struct is the flattened shipped layout;
   - the base constructor calls (``AbstractTypeClass::construct`` and the
     shipped ``ObjectTypeClass::construct`` argument list);
   - the ``SEEK_SET``/``SEEK_END`` values the CRT spells as macros.

Usage: patch_bbdata_td_output.py IN.rs OUT.rs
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

# `RAWFILE.H:133-210` derives from `FileClass`; the stub carries the base's
# five fields (`WWFILE.H`), which the translation drops from the derived struct.
FILE_FIELDS = (
    ("Data", "*const u8"),
    ("DataSize", "i32"),
    ("Position", "i32"),
    ("OpenFlag", "i32"),
    ("Rights", "i32"),
)

# `TYPE.H:1195-1310`, the derived fields in shipped declaration order.
FIELDS = (
    ("IsHigh", "u32"),
    ("IsArcing", "u32"),
    ("IsHoming", "u32"),
    ("IsDropping", "u32"),
    ("IsInvisible", "u32"),
    ("IsProximityArmed", "u32"),
    ("IsFlameEquipped", "u32"),
    ("IsFueled", "u32"),
    ("IsFaceless", "u32"),
    ("IsInaccurate", "u32"),
    ("IsTranslucent", "u32"),
    ("IsAntiAircraft", "u32"),
    ("Type", "BulletType"),
    ("MaxSpeed", "MPHType"),
    ("Warhead", "WarheadType"),
    ("Explosion", "AnimType"),
    ("ROT", "u8"),
    ("Arming", "i32"),
    ("Range", "i32"),
)

# `BBDATA.CPP:45-300`: the `Pointers` order, including the shipped quirk that
# `ClassSniper` and `ClassBullet` both spell `BULLET_BULLET`.
POINTERS = (
    "ClassSniper", "ClassBullet", "ClassAPDS", "Class120mm", "ClassMissile",
    "ClassMissile2", "ClassPatriot", "ClassDragon", "ClassFlame", "ClassChem",
    "ClassNapalm", "ClassGrenade", "ClassLaser", "ClassNukeUp",
    "ClassNukeDown", "ClassHonestJohn", "ClassSpreadfire", "ClassHeadButt",
    "ClassTRexBite",
)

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
            ininame,
            ArmorType_ARMOR_NONE,
            0,
        );
"""

ABSTRACT_CALL = "        AbstractTypeClass::construct(this.cast(), fullname, name);\n"


def fail(message: str) -> None:
    raise SystemExit("patch_bbdata_td_output: " + message)


def assert_shape(text: str) -> None:
    for name, value in (("BULLET_NONE", -1), ("BULLET_SNIPER", 0),
                        ("BULLET_APDS", 2), ("BULLET_HE", 3),
                        ("BULLET_SPREADFIRE", 16), ("BULLET_TREXBITE", 18),
                        ("BULLET_COUNT", 19), ("BULLET_FIRST", 0)):
        if "pub const BulletType_%s: BulletType = %d;" % (name, value) not in text:
            fail("BulletType::%s is not the shipped %d" % (name, value))
    for name, value in (("WARHEAD_NONE", -1), ("WARHEAD_SA", 0),
                        ("WARHEAD_FEEDME", 11), ("WARHEAD_COUNT", 12)):
        if "pub const WarheadType_%s: WarheadType = %d;" % (name, value) not in text:
            fail("WarheadType::%s is not the shipped %d" % (name, value))
    for name, value in (("ARMOR_NONE", 0), ("ARMOR_CONCRETE", 4),
                        ("ARMOR_COUNT", 5)):
        if "pub const ArmorType_%s: ArmorType = %d;" % (name, value) not in text:
            fail("ArmorType::%s is not the shipped %d" % (name, value))
    for name, value in (("MPH_LIGHT_SPEED", 255),):
        if "pub const MPHType_%s: MPHType = %d;" % (name, value) not in text:
            fail("MPHType::%s is not the shipped %d" % (name, value))
    for name, value in (("ANIM_NONE", -1), ("ANIM_PIFF", 12),
                        ("ANIM_ATOM_BLAST", 60)):
        if "pub const AnimType_%s: AnimType = %d;" % (name, value) not in text:
            fail("AnimType::%s is not the shipped %d" % (name, value))

    start = text.find("pub struct RawFileClass {")
    if start < 0:
        fail("RawFileClass is missing")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl RawFileClass", body_start)
    if body_end < 0:
        fail("RawFileClass's body is not followed by its impl")
    body = text[body_start:body_end]
    if body.rstrip("\n") != "\n    pub Filename: *const c_char,":
        fail("RawFileClass is not the shipped derived declaration")

    start = text.find("pub struct ObjectTypeClass {")
    if start < 0:
        fail("ObjectTypeClass is missing")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl ObjectTypeClass", body_start)
    if body_end < 0:
        fail("ObjectTypeClass's body is not followed by its impl")
    body = text[body_start:body_end]
    wanted = "".join("\n    pub %s: %s," % pair for pair in OBJECT_FIELDS)
    if body.rstrip("\n") != wanted:
        fail("ObjectTypeClass's fields are not the shipped declaration order")

    start = text.find("pub struct BulletTypeClass {")
    if start < 0:
        fail("BulletTypeClass is missing")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl BulletTypeClass", body_start)
    if body_end < 0:
        fail("BulletTypeClass's body is not followed by its impl")
    body = text[body_start:body_end]
    wanted = "".join("\n    pub %s: %s," % pair for pair in FIELDS)
    if body.rstrip("\n") != wanted:
        fail("BulletTypeClass's own fields are not the shipped declaration order")


def assert_bodies(text: str) -> None:
    checks = (
        ("Explosion", "(*this).Explosion = explosion;"),
        ("IsHigh", "(*this).IsHigh = (is_high as u32);"),
        ("IsAntiAircraft",
         "(*this).IsAntiAircraft = (is_antiaircraft as u32);"),
        ("IsTranslucent", "(*this).IsTranslucent = (is_translucent as u32);"),
        ("IsArcing", "(*this).IsArcing = (is_arcing as u32);"),
        ("IsHoming", "(*this).IsHoming = (is_homing as u32);"),
        ("IsDropping", "(*this).IsDropping = (is_dropping as u32);"),
        ("IsInvisible", "(*this).IsInvisible = (is_invisible as u32);"),
        ("IsProximityArmed",
         "(*this).IsProximityArmed = (is_proximity_armed as u32);"),
        ("IsFlameEquipped",
         "(*this).IsFlameEquipped = (is_flame_equipped as u32);"),
        ("IsFueled", "(*this).IsFueled = (is_fueled as u32);"),
        ("IsFaceless", "(*this).IsFaceless = (is_faceless as u32);"),
        ("IsInaccurate", "(*this).IsInaccurate = (is_inaccurate as u32);"),
        ("Type", "(*this).Type = type_;"),
        ("Warhead", "(*this).Warhead = warhead;"),
        ("MaxSpeed", "(*this).MaxSpeed = maxspeed;"),
        ("ROT", "(*this).ROT = (rot as u8);"),
        ("Arming", "(*this).Arming = arming;"),
        ("Range", "(*this).Range = range;"),
    )
    for what, needle in checks:
        if needle not in text:
            fail("the constructor lost %s" % what)

    if text.count("BulletTypeClass::construct(") != len(POINTERS):
        fail("the table is not the nineteen shipped constructions")
    for name, bullet in (("ClassSniper", "BULLET_BULLET"),
                         ("ClassBullet", "BULLET_BULLET"),
                         ("ClassSpreadfire", "BULLET_SPREADFIRE"),
                         ("ClassFlame", "BULLET_FLAME"),
                         ("ClassTRexBite", "BULLET_TREXBITE")):
        pattern = (r"__static_init_%s_\d+\(\).*?BulletTypeClass::construct\(\s*"
                   r"&raw mut __v,\s*BulletType_%s," % (name, bullet))
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct %s" % (name, bullet))
    for needle in ('c"50cal".as_ptr()', 'c"120mm".as_ptr()',
                   'c"DRAGON".as_ptr()', 'c"MISSILE".as_ptr()',
                   'c"BOMBLET".as_ptr()', 'c"ATOMICUP".as_ptr()',
                   'c"ATOMICDN".as_ptr()', 'c"Laser".as_ptr()',
                   'c"GORE".as_ptr()', 'c"CHEW".as_ptr()'):
        if text.count(needle) < 1:
            fail("the table lost the shipped name %s" % needle)

    if text.count("                        _makepath_0(") != 1:
        fail("One_Time does not call the flattened _makepath")
    if text.count("MixFileClass::Retrieve(") != 1:
        fail("One_Time lost the shipped mixfile branch")
    if text.count("Load_Alloc_Data_23(&mut file)") != 1:
        fail("One_Time does not pass the RawFileClass to the allocator")
    if "if !((*bullet).IsInvisible != 0)" not in text:
        fail("One_Time lost the shipped IsInvisible gate")
    if "(*bullet).IniName.as_ptr()" not in text:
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
    # `AbstractTypeClass` prefix into `ObjectTypeClass`.
    start = text.find("pub struct ObjectTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in ABSTRACT_FIELDS)
    note = ("\n    // `TYPE.H:232-270`, the flattened `AbstractTypeClass` prefix.\n")
    text = text[:body_start] + note + fields + text[body_start:]

    # `AbstractTypeClass` + `ObjectTypeClass` prefixes into `BulletTypeClass`.
    start = text.find("pub struct BulletTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join(
        "\n    pub %s: %s," % pair
        for pair in ABSTRACT_FIELDS + OBJECT_FIELDS
    )
    note = ("\n    // `TYPE.H:232-365`, the flattened base prefix.\n")
    return text[:body_start] + note + fields + text[body_start:]


def flatten_raw_file(text: str) -> str:
    # `RawFileClass : public FileClass`; the shipped `Load_Alloc_Data` reads
    # the base's size, so the derived struct carries the base prefix.
    start = text.find("pub struct RawFileClass {")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in FILE_FIELDS)
    note = ("\n    // `WWFILE.H`, the flattened `FileClass` prefix.\n")
    return text[:body_start] + note + fields + text[body_start:]


def restore_allocator_call(text: str) -> str:
    # The shipped call takes `FileClass &`; the translation keeps the derived
    # `&mut RawFileClass`, which needs the base-pointer cast.
    needle = "Load_Alloc_Data_23(&mut file)"
    if text.count(needle) != 1:
        fail("the allocator call shape changed")
    return text.replace(needle, "Load_Alloc_Data_23((&raw mut file).cast())")


def restore_constructors(text: str) -> str:
    marker = ("pub unsafe fn construct(this: *mut Self, mut name: i32, "
              "mut ini: *const c_char) {")
    if text.count(marker) != 1:
        fail("the AbstractTypeClass constructor shape changed")
    # The base constructor already writes its own prefix; no call to add.

    marker = "pub unsafe fn construct(\n        this: *mut Self,"
    positions = [m.start() for m in re.finditer(re.escape(marker), text)]
    if len(positions) != 2:
        fail("the two base constructor shapes changed (%d)" % len(positions))
    # `ObjectTypeClass` is the first of the two translated base constructors.
    object_start = text.find("impl ObjectTypeClass {")
    if object_start < 0:
        fail("ObjectTypeClass's impl is missing")
    position = text.find(marker, object_start)
    if position < 0:
        fail("ObjectTypeClass's constructor is missing")
    position += len(marker)
    # Skip to the end of the parameter list, then into the body.
    body = text.find(") {", position) + len(") {")
    text = text[:body] + "\n" + ABSTRACT_CALL + text[body:]

    bullet_start = text.find("impl BulletTypeClass {")
    if bullet_start < 0:
        fail("BulletTypeClass's impl is missing")
    position = text.find(marker, bullet_start)
    if position < 0:
        fail("BulletTypeClass's constructor is missing")
    position += len(marker)
    body = text.find(") {", position) + len(") {")
    text = text[:body] + "\n" + BASE_CALL + text[body:]
    return text


def restore_seek(text: str) -> str:
    # `SEEK_SET`/`SEEK_END` are CRT macros; cpp2rust keeps the libc spelling.
    for name, value in (("SEEK_SET", 0), ("SEEK_END", 2)):
        needle = "::libc::%s" % name
        if needle not in text:
            fail("the Seek branch lost %s" % name)
        text = text.replace(needle, "%d /* %s */" % (value, name))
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
    text = flatten_raw_file(text)
    text = restore_constructors(text)
    text = restore_allocator_call(text)
    text = restore_seek(text)
    text = restore_globals(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")
    if any("LazyCell" in line for line in text.splitlines()
           if not line.lstrip().startswith("///")):
        fail("a LazyCell spelling survived")

    start = text.find("pub struct RawFileClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl RawFileClass", body_start)
    body = text[body_start:body_end]
    got = re.findall(r"pub (\w+): ([^,]+),", body)
    if got != list(FILE_FIELDS) + [("Filename", "*const c_char")]:
        fail("RawFileClass is not the flattened shipped field order")

    start = text.find("pub struct ObjectTypeClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl ObjectTypeClass", body_start)
    body = text[body_start:body_end]
    got = re.findall(r"pub (\w+): ([^,]+),", body)
    if got != list(ABSTRACT_FIELDS + OBJECT_FIELDS):
        fail("ObjectTypeClass is not the flattened shipped field order")

    start = text.find("pub struct BulletTypeClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl BulletTypeClass", body_start)
    body = text[body_start:body_end]
    got = re.findall(r"pub (\w+): ([^,]+),", body)
    if got != list(ABSTRACT_FIELDS + OBJECT_FIELDS + FIELDS):
        fail("BulletTypeClass is not the flattened shipped field order")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_bbdata_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
