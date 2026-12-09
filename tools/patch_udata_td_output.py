#!/usr/bin/env python3
"""Pin the translated Tiberian Dawn unit table and restore its base chain.

``TIBERIANDAWN/UDATA.CPP`` is the twenty-two-entry unit-type table: the static
``UnitVisceroid``..``UnitSteg`` records, the forty-eight-argument constructor,
the ``Pointers`` array, ``Occupy_List``, ``From_Name``, ``One_Time``, the
theater ``Init``, the two creation routines, ``Who_Can_Build_Me``,
``As_Reference``, ``Dimensions``, ``Repair_Cost``, ``Repair_Step`` and
``Max_Pips``.

cpp2rust drops the three base prefixes and the base-constructor calls from the
derived struct, leaves the derived-to-base pointer conversions implicit, and
turns the twenty-two static ``UnitTypeClass`` values into lazily initialised
globals. This post-pass, each rewrite guarding its pre-state:

1. flattens ``AbstractTypeClass`` into ``ObjectTypeClass``, the two prefixes
   into ``TechnoTypeClass`` and all three into ``UnitTypeClass``;
2. restores the three shipped base-constructor calls
   (``TECHNO.CPP:149-230`` over ``OBJECT.CPP:113-139`` over
   ``ABSTRACT.CPP:96-101``);
3. makes the derived-to-base conversions explicit (``Max_Passengers`` and the
   ``Create_One_Of`` return);
4. turns the two ``sprintf("%s...", IniName)`` arguments into the CRT string
   argument the shim needs;
5. asserts the layout, the twenty-two construction names, the heap bounds and
   the balanced braces.

Usage: patch_udata_td_output.py IN.rs OUT.rs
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

# `TYPE.H:395-620`, the flattened `TechnoTypeClass` fields.
TECHNO_FIELDS = (
    ("IsLeader", "u32"),
    ("IsScanner", "u32"),
    ("IsNominal", "u32"),
    ("IsTheater", "u32"),
    ("IsTurretEquipped", "u32"),
    ("IsTwoShooter", "u32"),
    ("IsRepairable", "u32"),
    ("IsBuildable", "u32"),
    ("IsCrew", "u32"),
    ("IsTransporter", "u32"),
    ("SightRange", "i32"),
    ("Cost", "i32"),
    ("Scenario", "u8"),
    ("Level", "u8"),
    ("Pre", "i32"),
    ("Risk", "i32"),
    ("Reward", "i32"),
    ("MaxSpeed", "MPHType"),
    ("MaxAmmo", "i32"),
    ("Ownable", "u16"),
    ("CameoData", "*const c_void"),
    ("Primary", "WeaponType"),
    ("Secondary", "WeaponType"),
)

# `TYPE.H:858-1070`, the derived fields in shipped declaration order.
UNIT_FIELDS = (
    ("IsCrateGoodie", "u32"),
    ("IsPieceOfEight", "u32"),
    ("IsCrusher", "u32"),
    ("IsToHarvest", "u32"),
    ("IsChunkyShape", "u32"),
    ("IsRadarEquipped", "u32"),
    ("IsFireAnim", "u32"),
    ("IsLockTurret", "u32"),
    ("IsTracked", "u32"),
    ("IsGigundo", "u32"),
    ("IsCloakable", "u32"),
    ("IsAnimating", "u32"),
    ("Type", "UnitType"),
    ("Speed", "SpeedType"),
    ("ROT", "u8"),
    ("TurretOffset", "i8"),
    ("Mission", "MissionType"),
    ("Explosion", "AnimType"),
    ("MaxSize", "i32"),
)

# `UDATA.CPP:1359-1384`, the `Pointers` order and each record's `IniName`.
NAMES = (
    "HTNK", "MTNK", "LTNK", "STNK", "FTNK", "VICE", "APC", "MSAM",
    "JEEP", "BGGY", "HARV", "ARTY", "MLRS", "LST", "MHQ", "BOAT",
    "MCV", "BIKE", "TRIC", "TREX", "RAPT", "STEG",
)

ABSTRACT_CALL = (
    "        AbstractTypeClass::construct(this.cast(), fullname, name);\n"
)

OBJECT_CALL = """        ObjectTypeClass::construct(
            this.cast(),
            true,
            is_flammable,
            is_crushable,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            name,
            ininame,
            armor,
            strength,
        );
"""

TECHNO_CALL = """        TechnoTypeClass::construct(
            this.cast(),
            name,
            ininame,
            level,
            pre,
            is_leader,
            false,
            is_nominal,
            is_transporter,
            false,
            is_crushable,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            false,
            is_twoshooter,
            is_turret_equipped,
            is_repairable,
            is_buildable,
            is_crew,
            ammo,
            strength,
            maxSpeed,
            sightrange,
            cost,
            scenario,
            risk,
            reward,
            ownable,
            primary,
            secondary,
            armor,
        );
"""


def fail(message: str) -> None:
    raise SystemExit("patch_udata_td_output: " + message)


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
    text = insert_after("UnitTypeClass", TECHNO_CALL)
    return text


def restore_casts(text: str) -> str:
    needle = "TechnoTypeClass::Max_Passengers(this)"
    if text.count(needle) != 1:
        fail("the Max_Pips base call moved")
    text = text.replace(needle, "TechnoTypeClass::Max_Passengers(this.cast())")

    needle = "            __p\n        });"
    if text.count(needle) != 1:
        fail("the Create_One_Of return moved")
    text = text.replace(needle, "            __p as *mut ObjectClass\n        });")
    return text


def fix_sprintf(text: str) -> str:
    needle = "Box::new([((*uclass).IniName.as_ptr()).into()]),"
    if text.count(needle) != 3:
        fail("the One_Time/Init sprintf arguments moved (%d)" % text.count(needle))
    return text.replace(needle, "Box::new([CrtArg::Str((*uclass).IniName.as_ptr())]),")


def assert_shape(text: str) -> None:
    for name, value in (("UNIT_NONE", -1), ("UNIT_HTANK", 0),
                        ("UNIT_STEG", 21), ("UNIT_COUNT", 22),
                        ("UNIT_FIRST", 0)):
        if "pub const UnitType_%s: UnitType = %d;" % (name, value) not in text:
            fail("UnitType_%s is not the shipped value" % name)
    if "pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;" not in text:
        fail("RTTI_UNITTYPE is not the shipped value")
    if "pub const MissionType_MISSION_GUARD: MissionType = 4;" not in text:
        fail("MISSION_GUARD is not the shipped value")
    if "pub const MissionType_MISSION_HARVEST: MissionType = 8;" not in text:
        fail("MISSION_HARVEST is not the shipped value")
    if "pub const MissionType_MISSION_HUNT: MissionType = 13;" not in text:
        fail("MISSION_HUNT is not the shipped value")
    if "pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;" not in text:
        fail("MISSION_DECONSTRUCTION is not the shipped value")
    if "pub const SpeedType_SPEED_FLOAT: SpeedType = 6;" not in text:
        fail("SPEED_FLOAT is not the shipped value")
    if "pub const SpeedType_SPEED_TRACK: SpeedType = 1;" not in text:
        fail("SPEED_TRACK is not the shipped value")
    if "pub const MPHType_MPH_MEDIUM: MPHType = 18;" not in text:
        fail("MPH_MEDIUM is not the shipped value")
    if "pub const MPHType_MPH_FAST: MPHType = 40;" not in text:
        fail("MPH_FAST is not the shipped value")
    if "pub const DirType_DIR_MAX: DirType = 254;" not in text:
        fail("DIR_MAX is not the shipped value")
    if "pub const TheaterType_THEATER_WINTER: TheaterType = 3;" not in text:
        fail("THEATER_WINTER is not the shipped value")
    if "UnitTypeClass_UnitTypeClassRepairEnums_REPAIR_STEP:\n" not in text:
        fail("REPAIR_STEP is missing")
    if "UnitTypeClass_UnitTypeClassRepairEnums_FULL_LOAD_CREDITS:\n" not in text:
        fail("FULL_LOAD_CREDITS is missing")
    if "[*const UnitTypeClass; 22]" not in text:
        fail("Pointers is not the twenty-two shipped entries")
    if "[WeaponTypeClass; 25]" not in text:
        fail("Weapons is not the twenty-five shipped entries")
    if "pub const UnitTypeClass_UnitTypeClassRepairEnums_FULL_LOAD_CREDITS:\n    UnitTypeClass_UnitTypeClassRepairEnums = 700;" not in text:
        fail("FULL_LOAD_CREDITS is not the shipped value")
    if "pub const UnitTypeClass_UnitTypeClassRepairEnums_REPAIR_STEP:\n    UnitTypeClass_UnitTypeClassRepairEnums = 4;" not in text:
        fail("REPAIR_STEP is not the shipped value")

    for name in NAMES:
        if 'c"%s".as_ptr()' % name not in text:
            fail("the table lost the shipped name %s" % name)
    if text.count("UnitTypeClass::construct(") != len(NAMES):
        fail("the table is not the twenty-two shipped constructions")

    if text.count("_makepath_22(") != 4:
        fail("One_Time/Init do not make the shipped names")
    if text.count("MixFileClass::Retrieve(") != 4:
        fail("One_Time/Init lost the shipped mixfile branches")
    if "(*uclass).MaxSize" not in text:
        fail("One_Time lost the MaxSize write")
    if "Get_Build_Frame_Width_8(" not in text:
        fail("One_Time lost Get_Build_Frame_Width")
    if "Get_Build_Frame_Height_9(" not in text:
        fail("One_Time lost Get_Build_Frame_Height")
    if "Random_Pick_11(" not in text:
        fail("Create_And_Place lost Random_Pick")
    if "Cell_Coord_0(" not in text:
        fail("Create_And_Place lost Cell_Coord")
    if "BuildingHeap::Ptr(" not in text:
        fail("Who_Can_Build_Me lost the Buildings walk")
    if "HouseClass::Can_Build(" not in text:
        fail("Who_Can_Build_Me lost the legality query")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = flatten(text, "ObjectTypeClass", ABSTRACT_FIELDS)
    text = flatten(text, "TechnoTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS)
    text = flatten(text, "UnitTypeClass",
                   ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS)
    text = restore_constructors(text)
    text = restore_casts(text)
    text = fix_sprintf(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")

    checks = (
        ("ObjectTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS),
        ("TechnoTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS),
        ("UnitTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS
         + UNIT_FIELDS),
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
    print("patch_udata_td_output: base flattened, %d table constructions"
          % len(NAMES))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
