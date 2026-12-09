#!/usr/bin/env python3
"""Pin the translated `BulletTypeClass` and repair its dropped base and heap.

``REDALERT/BBDATA.CPP`` is 110 own live lines: the constructor, the two heap
operators, `Init_Heap`, `One_Time`, `As_Reference` and `Read_INI`. cpp2rust
translates the derived bodies, but the extraction's base constructor is
out-of-line, so the raw output omits the flattened `ObjectTypeClass` fields
and never calls the base constructor. It also lowers `new BulletTypeClass(...)`
inside `Init_Heap` to `Box::leak`, which would bypass the shipped heap and
leave every `ID` at -1. This pass:

1. **asserts the shipped shape** -- the three enumerations, the heap boundary
   and both flattened field lists in declaration order;
2. **reads the translated bodies back** and asserts every shipped constant and
   call the unit owns (the constructor's true/false flags, `Type(ID)`,
   `Init_Heap`'s eighteen shipped names, `One_Time`'s `_makepath` +
   `MFCD::Retrieve` assignment, `As_Reference`'s `Ptr`, every `Read_INI` key
   including the `Rotates` inversion and the `Image` string);
3. **restores what the translation dropped**:
   - the `ObjectTypeClass` prefix fields, so the derived struct is the
     flattened shipped layout, and the base constructor call
     (`ObjectTypeClass::construct_2`) with the shipped argument list;
   - `Init_Heap`'s `new` as `operator_new_3` (the shipped heap `Alloc`)
     followed by the constructor;
   - the heap's default constructor (the normaliser drops cpp2rust's
     `DefaultConstructibleUnsafe` impl) and the `BulletTypes` static that
     uses it;
4. removes the residual `libcc2rs::register_static_destructor` call the
   normaliser could not lower.

Usage: patch_bbdata_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `TYPE.H:50-260`, the flattened `AbstractTypeClass` + `ObjectTypeClass`
# prefix, in shipped declaration order.
BASE_FIELDS = (
    ("RTTI", "RTTIType"),
    ("ID", "i32"),
    ("IniName", "[c_char; 24]"),
    ("FullName", "i32"),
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

# `TYPE.H:1366-1528`, in shipped declaration order (the derived part).
FIELDS = (
    ("IsHigh", "u32"),
    ("IsShadow", "u32"),
    ("IsArcing", "u32"),
    ("IsDropping", "u32"),
    ("IsInvisible", "u32"),
    ("IsProximityArmed", "u32"),
    ("IsFlameEquipped", "u32"),
    ("IsFueled", "u32"),
    ("IsFaceless", "u32"),
    ("IsInaccurate", "u32"),
    ("IsTranslucent", "u32"),
    ("IsAntiAircraft", "u32"),
    ("IsAntiGround", "u32"),
    ("IsAntiSub", "u32"),
    ("IsDegenerate", "u32"),
    ("IsSubSurface", "u32"),
    ("IsParachuted", "u32"),
    ("IsGigundo", "u32"),
    ("Type", "BulletType"),
    ("ROT", "u8"),
    ("Arming", "i32"),
    ("Tumble", "i32"),
)

HEAP_NAMES = (
    "Invisible", "Cannon", "Ack", "Torpedo", "FROG", "HeatSeeker",
    "LaserGuided", "Lobbed", "Bomblet", "Ballistic", "Parachute",
    "Fireball", "LeapDog", "Catapult", "AAMissile", "GPSSatellite",
    "NukeUp", "NukeDown",
)

BASE_CALL = """        ObjectTypeClass::construct_2(
            this.cast(),
            RTTIType_RTTI_BULLETTYPE,
            TFixedIHeapClass::ID(BulletTypes_7_get(), this.cast()),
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

HEAP_DEFAULT = '''impl Default for TFixedIHeapClass {
    fn default() -> Self {
        Self {
            Storage: BulletHeapStorage::default(),
            FreeFlag: [false; 18],
            ActivePointers: [std::ptr::null_mut(); 18],
            ActiveCount: 0,
            Size: anon_6_BULLET_HEAP_SLOT as i32,
        }
    }
}
'''

ALLOC_BLOCK = '''        unsafe {
            let __p = BulletTypeClass::operator_new_3(
                ::std::mem::size_of::<BulletTypeClass>(),
            ) as *mut BulletTypeClass;
            if !__p.is_null() {
                BulletTypeClass::construct_2(__p, %s);
            }
            __p
        };'''

INIT_RE = re.compile(
    r"\{\s*let __p: \*mut BulletTypeClass = Box::leak\(Box::new\("
    r"std::mem::zeroed\(\)\)\);\s*"
    r"BulletTypeClass::construct_3\(__p, (c\"[^\"]*\"\.as_ptr\(\))\);\s*"
    r"__p\s*\};",
    re.S,
)


def fail(message: str) -> None:
    raise SystemExit("patch_bbdata_output: " + message)


def assert_shape(text: str) -> None:
    for name, value in (("NONE", 0), ("BULLET", 7), ("BULLETTYPE", 8)):
        if "pub const RTTIType_RTTI_%s: RTTIType = %d;" % (name, value) not in text:
            fail("RTTIType::RTTI_%s is not the shipped %d" % (name, value))
    for name, value in (("ARMOR_NONE", 0), ("ARMOR_CONCRETE", 4),
                        ("ARMOR_COUNT", 5)):
        if "pub const ArmorType_%s: ArmorType = %d;" % (name, value) not in text:
            fail("ArmorType::%s is not the shipped %d" % (name, value))
    if "pub const BulletType_BULLET_NONE: BulletType = -1;" not in text:
        fail("BULLET_NONE is not the shipped -1")
    for name, value in (("BULLET_INVISIBLE", 0), ("BULLET_CANNON", 1),
                        ("BULLET_ACK", 2), ("BULLET_NUKE_UP", 16),
                        ("BULLET_NUKE_DOWN", 17), ("BULLET_COUNT", 18)):
        if "pub const BulletType_%s: BulletType = %d;" % (name, value) not in text:
            fail("BulletType::%s is not the shipped %d" % (name, value))

    for constant, value in (("anon_6_BULLET_HEAP_CAPACITY", 18),
                            ("anon_6_BULLET_HEAP_SLOT", 512)):
        if "pub const %s: anon_6 = %d;" % (constant, value) not in text:
            fail("%s is not the pinned %d" % (constant, value))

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
        ("IsHigh", "(&raw mut (*this).IsHigh).write((false as u32));"),
        ("IsShadow", "(&raw mut (*this).IsShadow).write((true as u32));"),
        ("IsArcing", "(&raw mut (*this).IsArcing).write((false as u32));"),
        ("IsDropping", "(&raw mut (*this).IsDropping).write((false as u32));"),
        ("IsInvisible", "(&raw mut (*this).IsInvisible).write((false as u32));"),
        ("IsProximityArmed",
         "(&raw mut (*this).IsProximityArmed).write((false as u32));"),
        ("IsFlameEquipped",
         "(&raw mut (*this).IsFlameEquipped).write((false as u32));"),
        ("IsFueled", "(&raw mut (*this).IsFueled).write((false as u32));"),
        ("IsFaceless", "(&raw mut (*this).IsFaceless).write((true as u32));"),
        ("IsInaccurate",
         "(&raw mut (*this).IsInaccurate).write((false as u32));"),
        ("IsTranslucent",
         "(&raw mut (*this).IsTranslucent).write((false as u32));"),
        ("IsAntiAircraft",
         "(&raw mut (*this).IsAntiAircraft).write((false as u32));"),
        ("IsAntiGround", "(&raw mut (*this).IsAntiGround).write((true as u32));"),
        ("IsAntiSub", "(&raw mut (*this).IsAntiSub).write((false as u32));"),
        ("IsDegenerate",
         "(&raw mut (*this).IsDegenerate).write((false as u32));"),
        ("IsSubSurface",
         "(&raw mut (*this).IsSubSurface).write((false as u32));"),
        ("IsParachuted",
         "(&raw mut (*this).IsParachuted).write((false as u32));"),
        ("IsGigundo", "(&raw mut (*this).IsGigundo).write((false as u32));"),
        ("Type", "(&raw mut (*this).Type).write((((*this).ID) as BulletType));"),
        ("ROT", "(&raw mut (*this).ROT).write(0_u8);"),
        ("Tumble", "(&raw mut (*this).Tumble).write(0);"),
    )
    for what, needle in checks:
        if needle not in text:
            fail("the constructor lost %s" % what)

    if text.count("pub unsafe fn construct_3(") != 0:
        fail("an unresolved construct_3 survived")
    if text.count("construct_3(") != len(HEAP_NAMES):
        fail("Init_Heap does not carry the eighteen shipped constructions")
    for name in HEAP_NAMES:
        if text.count('construct_3(__p, c"%s".as_ptr());' % name) != 1:
            fail("Init_Heap does not construct %s once" % name)

    if text.count("_makepath_0(") != 2:
        fail("One_Time does not call the flattened _makepath")
    if "MFCD::Retrieve((fullname.as_mut_ptr()).cast_const())" not in text:
        fail("One_Time does not assign MFCD::Retrieve to ImageData")
    if "if !((*bullet).IsInvisible != 0)" not in text:
        fail("One_Time lost the shipped IsInvisible gate")
    if "BulletTypeClass::As_Reference(((index) as BulletType))" not in text:
        fail("One_Time lost As_Reference")

    if "TFixedIHeapClass::Ptr(" not in text or "type_ as i32" not in text:
        fail("As_Reference is not the shipped Ptr lookup")

    for key in ('c"Arm"', 'c"ROT"', 'c"Frames"', 'c"High"', 'c"Shadow"',
                'c"Arcing"', 'c"Dropping"', 'c"Inviso"', 'c"Proximity"',
                'c"Animates"', 'c"Ranged"', 'c"Inaccuate"', 'c"AA"',
                'c"AG"', 'c"ASW"', 'c"Degenerates"', 'c"UnderWater"',
                'c"Parachuted"', 'c"Rotates"', 'c"Translucent"',
                'c"Gigundo"', 'c"Image"'):
        if text.count(key) != 1:
            fail("Read_INI does not read %s once" % key)
    if "(*this).IsFaceless = (!(unsafe {" not in text:
        fail("Read_INI lost the shipped Rotates inversion")
    if "(*this).ROT = ((unsafe {" not in text:
        fail("Read_INI does not store the int ROT as the shipped byte")


def flatten_base(text: str) -> str:
    start = text.find("pub struct BulletTypeClass {")
    body_start = text.find("{", start) + 1
    fields = "".join("\n    pub %s: %s," % pair for pair in BASE_FIELDS)
    note = ("\n    // `TYPE.H:50-260`, the flattened `ObjectTypeClass` prefix.\n")
    return text[:body_start] + note + fields + text[body_start:]


def restore_constructor(text: str) -> str:
    marker = "pub unsafe fn construct_2(this: *mut Self, mut name: *const c_char) {"
    if text.count(marker) != 1:
        fail("the BulletTypeClass constructor shape changed")
    position = text.index(marker) + len(marker)
    text = text[:position] + "\n" + BASE_CALL + text[position:]

    marker = "pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {"
    if text.count(marker) != 1:
        fail("the BulletTypeClass NoInit constructor shape changed")
    position = text.index(marker) + len(marker)
    text = (text[:position]
            + "\n        ObjectTypeClass::construct_1(this.cast(), x);"
            + text[position:])
    return text


def restore_init_heap(text: str) -> str:
    def replace(match):
        return ALLOC_BLOCK % match.group(1)
    text, count = INIT_RE.subn(replace, text)
    if count != len(HEAP_NAMES):
        fail("Init_Heap's new-expression count changed (%d)" % count)
    return text


def restore_name_calls(text: str) -> str:
    # The flattened struct keeps the base prefix at the same address, so the
    # shipped `Name()` (an `AbstractTypeClass` inline) is reachable by cast.
    text = text.replace("ObjectTypeClass::Name(this)",
                        "ObjectTypeClass::Name(this.cast())")
    return text


def restore_defaults(text: str) -> str:
    start = text.find("unsafe fn __static_init_BulletTypes_7()")
    if start < 0:
        fail("the BulletTypes static initialiser is missing")
    end = text.find("\n}\n", start)
    if end < 0:
        fail("the BulletTypes static initialiser has no end")
    replacement = (
        "unsafe fn __static_init_BulletTypes_7() -> "
        "BulletTypes_7_SyncCell<TFixedIHeapClass> {\n"
        "    BulletTypes_7_SyncCell(<TFixedIHeapClass as Default>::default())\n"
        "}"
    )
    text = text[:start] + replacement + text[end + 3:]
    if "register_static_destructor" in text:
        fail("a register_static_destructor call survived")
    if "<TFixedIHeapClass as Default>::default()" not in text:
        fail("the BulletTypes static does not use the heap default")

    if "    *BulletTypes_7_get();\n" not in text:
        fail("the globals initialiser does not force BulletTypes")
    text = text.replace("    *BulletTypes_7_get();\n",
                        "    let _ = BulletTypes_7_get();\n", 1)

    text = restore_flattened_default(text)

    text = text.rstrip("\n") + "\n\n" + HEAP_DEFAULT
    if text.count("impl Default for TFixedIHeapClass {") != 1:
        fail("the heap default is duplicated")
    return text


def restore_flattened_default(text: str) -> str:
    # `[c_char; 256]` has no `Default`, and the flattened struct now carries
    # `GraphicName`; nothing in the translation needs `BulletTypeClass::
    # default()` once `Init_Heap` goes through the heap `operator new`.
    old = ("#[derive(Copy, Clone, Default)]\n"
           "pub struct BulletTypeClass {")
    if text.count(old) != 1:
        fail("the BulletTypeClass derive shape changed")
    return text.replace(old, "#[derive(Copy, Clone)]\npub struct BulletTypeClass {", 1)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    assert_bodies(text)
    text = restore_init_heap(text)
    text = flatten_base(text)
    text = restore_constructor(text)
    text = restore_name_calls(text)
    text = restore_defaults(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")
    if any("LazyCell" in line for line in text.splitlines()
           if not line.lstrip().startswith("///")):
        fail("a LazyCell spelling survived")

    start = text.find("pub struct BulletTypeClass {")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl BulletTypeClass", body_start)
    body = text[body_start:body_end]
    got = re.findall(r"pub (\w+): ([^,]+),", body)
    wanted = list(BASE_FIELDS + FIELDS)
    if got != wanted:
        fail("BulletTypeClass is not the flattened shipped field order")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_bbdata_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
