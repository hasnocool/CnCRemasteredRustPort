#!/usr/bin/env python3
"""Pin the translated Red Alert vessel table and restore its base chain.

``REDALERT/VDATA.CPP`` is the five-entry vessel-type table: the static
``VesselSubmarine``..``VesselPTBoat`` records, the fourteen-argument
constructor, the heap operators, ``Init_Heap``, ``As_Reference``, the two
creation routines, ``Dimensions``, ``One_Time``, ``Turret_Adjust``,
``Overlap_List``, ``From_Name`` and ``Max_Pips``.

cpp2rust drops the three base prefixes and the base-constructor calls from the
derived struct, leaves the derived-to-base pointer conversions implicit, and
turns the five ``new VesselTypeClass`` expressions into leaked boxes. This
post-pass, each rewrite guarding its pre-state:

1. flattens ``AbstractTypeClass`` into ``ObjectTypeClass``, the two prefixes
   into ``TechnoTypeClass`` and all three into ``VesselTypeClass``;
2. restores the three shipped base-constructor calls
   (``TECHNO.CPP:6332-6400`` over ``OBJECT.CPP:2173-2204`` over
   ``ABSTRACT.CPP:131-138``);
3. rebinds the five heap allocations onto ``TFixedIHeapClass::Alloc`` and the
   static copy the shipped ``new`` performs;
4. makes the derived-to-base conversions explicit (``Graphic_Name``,
   ``Max_Passengers`` and the ``Create_One_Of`` return);
5. drops the derived ``Default`` (the 256-byte ``GraphicName`` has none);
6. asserts the layout, the five construction names, the heap bounds and the
   balanced braces.

Usage: patch_vdata_output.py IN.rs OUT.rs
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

# `TYPE.H:318-620`, the flattened `TechnoTypeClass` fields.
TECHNO_FIELDS = (
    ("Remap", "RemapType"),
    ("IsDoubleOwned", "u32"),
    ("IsInvisible", "u32"),
    ("IsLeader", "u32"),
    ("IsScanner", "u32"),
    ("IsNominal", "u32"),
    ("IsTheater", "u32"),
    ("IsTurretEquipped", "u32"),
    ("IsRepairable", "u32"),
    ("IsCrew", "u32"),
    ("IsRemappable", "u32"),
    ("IsCloakable", "u32"),
    ("IsSelfHealing", "u32"),
    ("IsExploding", "u32"),
    ("MZone", "MZoneType"),
    ("ThreatRange", "u16"),
    ("MaxPassengers", "i32"),
    ("SightRange", "i32"),
    ("Cost", "i32"),
    ("Level", "u32"),
    ("Prerequisite", "i32"),
    ("Risk", "i32"),
    ("Reward", "i32"),
    ("MaxSpeed", "MPHType"),
    ("Speed", "SpeedType"),
    ("MaxAmmo", "i32"),
    ("Ownable", "i32"),
    ("CameoData", "*const c_void"),
    ("Rotation", "i32"),
    ("ROT", "i32"),
    ("PrimaryWeapon", "*const WeaponTypeClass"),
    ("SecondaryWeapon", "*const WeaponTypeClass"),
    ("HorizontalOffset", "i32"),
    ("VerticalOffset", "i32"),
    ("PrimaryOffset", "i32"),
    ("PrimaryLateral", "i32"),
    ("SecondaryOffset", "i32"),
    ("SecondaryLateral", "i32"),
    ("Points", "i32"),
)

# `TYPE.H:1024-1091`, the derived fields in shipped declaration order.
VESSEL_FIELDS = (
    ("IsPieceOfEight", "u32"),
    ("Type", "VesselType"),
    ("TurretOffset", "i8"),
    ("Mission", "MissionType"),
    ("Explosion", "AnimType"),
    ("MaxSize", "i32"),
)

# `VDATA.CPP:47-180`, the `Init_Heap` allocation order.
HEAP_NAMES = (
    "VesselSubmarine", "VesselDestroyer", "VesselCruiser",
    "VesselTransport", "VesselPTBoat",
)

INIT_RE = re.compile(
    r"\(Box::leak\(Box::new\(\s*\(\*(\w+_\d+_get_mut\(\))\),\s*\)\)"
    r"\s*as \*mut VesselTypeClass\);",
    re.S,
)

ALLOC_BLOCK = '''        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*VesselTypes_14_get_mut()))
                as *mut VesselTypeClass;
            if !__p.is_null() {
                *__p = *%s;
            }
        }'''

ABSTRACT_CALL = (
    "        AbstractTypeClass::construct(this.cast(), rtti, id, fullname, name);\n"
)

OBJECT_CALL = """        ObjectTypeClass::construct(
            this.cast(),
            rtti,
            id,
            true,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            is_footprint,
            name,
            ininame,
        );
"""

TECHNO_CALL = """        TechnoTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_VESSELTYPE,
            type_ as i32,
            name,
            ininame,
            RemapType_REMAP_NORMAL,
            verticaloffset,
            primaryoffset,
            primarylateral,
            secondaryoffset,
            secondarylateral,
            is_nominal,
            false,
            true,
            true,
            false,
            false,
            false,
            is_turret_equipped,
            true,
            true,
            rotation,
            SpeedType_SPEED_FLOAT,
            0,
        );
"""


def fail(message: str) -> None:
    raise SystemExit("patch_vdata_output: " + message)


def flatten(text: str, struct: str, fields) -> str:
    start = text.find("pub struct %s {" % struct)
    if start < 0:
        fail("%s is missing" % struct)
    body_start = text.find("{", start) + 1
    inserted = "".join("\n    pub %s: %s," % pair for pair in fields)
    note = "\n    // The flattened shipped base prefix.\n"
    return text[:body_start] + note + inserted + text[body_start:]


def restore_constructors(text: str) -> str:
    marker = "pub unsafe fn construct(\n        this: *mut Self,"
    positions = [m.start() for m in re.finditer(re.escape(marker), text)]
    if len(positions) < 4:
        fail("the base constructor shapes changed (%d)" % len(positions))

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
    text = insert_after("TechnoTypeClass", OBJECT_CALL)
    text = insert_after("VesselTypeClass", TECHNO_CALL)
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
    needle = "ObjectTypeClass::Graphic_Name(&raw const (*uclass))"
    if text.count(needle) != 2:
        fail("the One_Time Graphic_Name calls moved")
    text = text.replace(
        needle, "ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast())")

    needle = "AbstractTypeClass::Name(this)"
    if text.count(needle) != 1:
        fail("the Graphic_Name base call moved")
    text = text.replace(needle, "AbstractTypeClass::Name(this.cast())")

    # `sprintf("%sICON", Graphic_Name())`: the `%s` argument is a pointer,
    # which the automatic `.into()` cannot turn into `CrtArg`.
    needle = """Box::new([(unsafe {
                                    ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast())
                                })
                                .into()]),"""
    if text.count(needle) != 1:
        fail("the One_Time sprintf argument moved")
    text = text.replace(needle, """Box::new([CrtArg::Str(unsafe {
                                    ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast())
                                })]),""")

    needle = "TechnoTypeClass::Max_Passengers(this)"
    if text.count(needle) != 1:
        fail("the Max_Pips base call moved")
    text = text.replace(needle, "TechnoTypeClass::Max_Passengers(this.cast())")

    needle = "            __p\n        });"
    if text.count(needle) != 1:
        fail("the Create_One_Of return moved")
    text = text.replace(needle, "            __p as *mut ObjectClass\n        });")
    return text


def drop_default(text: str, struct: str) -> str:
    needle = "#[derive(Copy, Clone, Default)]\npub struct %s {" % struct
    if text.count(needle) != 1:
        fail("the %s derive moved" % struct)
    return text.replace(needle, "#[derive(Copy, Clone)]\npub struct %s {" % struct)


def assert_shape(text: str) -> None:
    for name, value in (("VESSEL_NONE", -1), ("VESSEL_SS", 0),
                        ("VESSEL_PT", 4), ("VESSEL_COUNT", 5),
                        ("VESSEL_FIRST", 0)):
        if "pub const VesselType_%s: VesselType = %d;" % (name, value) not in text:
            fail("VesselType_%s is not the shipped value" % name)
    if "pub const RTTIType_RTTI_VESSELTYPE: RTTIType = 31;" not in text:
        fail("RTTI_VESSELTYPE is not the shipped value")
    if "pub const MissionType_MISSION_GUARD: MissionType = 5;" not in text:
        fail("MISSION_GUARD is not the shipped value")
    if "pub const SpeedType_SPEED_FLOAT: SpeedType = 4;" not in text:
        fail("SPEED_FLOAT is not the shipped value")
    if "pub const DirType_DIR_S: DirType = 128;" not in text:
        fail("DIR_S is not the shipped value")
    if "pub const AnimType_ANIM_FBALL1: AnimType = 0;" not in text:
        fail("ANIM_FBALL1 is not the shipped value")
    if "pub const anon_13_VESSEL_HEAP_CAPACITY: anon_13 = 32;" not in text:
        fail("VESSEL_HEAP_CAPACITY is not the shipped value")
    if "pub const anon_13_VESSEL_HEAP_SLOT: anon_13 = 768;" not in text:
        fail("VESSEL_HEAP_SLOT is not the shipped value")

    for name in ("SS", "DD", "CA", "LST", "PT"):
        needle = 'c"%s".as_ptr()' % name
        if needle not in text:
            fail("the table lost the shipped name %s" % needle)
    for text_id in (379, 380, 381, 382, 383):
        if re.search(r"VesselTypeClass::construct\(\s*&raw mut __v,.*?\n\s*%d,"
                     % text_id, text, re.S) is None:
            fail("the table lost the text id %d" % text_id)

    if text.count("VesselTypeClass::construct(") != len(HEAP_NAMES):
        fail("the table is not the five shipped constructions")
    for name, enumerator in zip(
            HEAP_NAMES, ("VESSEL_SS", "VESSEL_DD", "VESSEL_CA",
                         "VESSEL_TRANSPORT", "VESSEL_PT")):
        pattern = (r"__static_init_%s_\d+\(\).*?VesselTypeClass::construct\(\s*"
                   r"&raw mut __v,\s*VesselType_%s," % (name, enumerator))
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct its shipped enumerator" % name)

    if text.count("_makepath_11(") != 3:
        fail("One_Time does not make both shipped names")
    if text.count("MFCD::Retrieve(") != 2:
        fail("One_Time lost the shipped mixfile branches")
    if "(*uclass).MaxSize).cast_mut()) = 26;" not in text:
        fail("One_Time lost the MaxSize write")
    if "Normal_Move_Point_8(" not in text:
        fail("Turret_Adjust lost Normal_Move_Point")
    if "(*ptr) = 32767_i16;" in text:
        fail("Overlap_List is not the shipped static list")
    if "return (&(*_ship_30_get_mut())[(0) as usize]" not in text:
        fail("Overlap_List lost the shipped static list")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = flatten(text, "ObjectTypeClass", ABSTRACT_FIELDS)
    text = flatten(text, "TechnoTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS)
    text = flatten(text, "VesselTypeClass",
                   ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS)
    text = restore_constructors(text)
    text = restore_init_heap(text)
    text = restore_casts(text)
    text = drop_default(text, "TechnoTypeClass")
    text = drop_default(text, "VesselTypeClass")

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")

    checks = (
        ("ObjectTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS),
        ("TechnoTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS),
        ("VesselTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS
         + VESSEL_FIELDS),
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
    print("patch_vdata_output: base flattened, %d heap allocations restored"
          % len(HEAP_NAMES))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
