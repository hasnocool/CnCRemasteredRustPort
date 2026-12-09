#!/usr/bin/env python3
"""Pin the translated Tiberian Dawn building table and restore its base chain.

``TIBERIANDAWN/BDATA.CPP`` is 4156 own live lines: 65 live static
``BuildingTypeClass`` records, the 65-entry ``Pointers`` array, the
forty-eight-argument constructor, ``One_Time``, ``From_Name``,
``Create_And_Place``, ``Create_One_Of``, ``Init_Anim``, ``Legal_Placement``,
``Who_Can_Build_Me``, ``Init``, ``Dimensions``, ``As_Reference``,
``Occupy_List``, ``Overlap_List``, ``Width``/``Height``, ``Repair_Cost``/
``Repair_Step``, ``Bib_And_Offset``, ``Max_Pips``, ``Full_Name``, ``Raw_Cost``
and ``Cost_Of``. ``BuildingTypeClass`` derives from ``TechnoTypeClass``, which
derives from ``ObjectTypeClass`` and ``AbstractTypeClass``; cpp2rust
translates the derived bodies without the base prefix and never calls the
base constructors. This pass:

1. asserts the shipped shape -- the enumerations, the three base field lists
   and the derived field list in declaration order;
2. reads the translated bodies back and asserts the shipped constants and
   calls the unit owns (the constructor's writes, the 65 constructions, the
   ``Pointers`` order, ``From_Name``'s loop, ``One_Time``'s name tokens,
   ``Init``'s theater gate, the repair constants, the two creation records);
3. restores what the translation dropped:
   - the flattened ``AbstractTypeClass`` / ``ObjectTypeClass`` /
     ``TechnoTypeClass`` prefixes, so each struct is the shipped layout;
   - the three base constructor calls;
   - the derived-to-base pointer casts the method bodies need;
   - the ``sprintf`` argument boxes (``cnc_support`` takes ``CrtArg``);
   - the discarded static dereferences in ``__cpp2rust_init_globals``.

Usage: patch_bdata_td_output.py IN.rs OUT.rs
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
    ("Pre", "i64"),
    ("Risk", "i32"),
    ("Reward", "i32"),
    ("MaxSpeed", "MPHType"),
    ("MaxAmmo", "i32"),
    ("Ownable", "u16"),
    ("CameoData", "*const c_void"),
    ("Primary", "WeaponType"),
    ("Secondary", "WeaponType"),
)

# `TYPE.H:587-856`, the derived fields in shipped declaration order.
BUILDING_FIELDS = (
    ("IsBibbed", "u32"),
    ("IsWall", "u32"),
    ("IsFactory", "u32"),
    ("IsSimpleDamage", "u32"),
    ("IsSturdy", "u32"),
    ("IsCaptureable", "u32"),
    ("IsRegulated", "u32"),
    ("IsUnsellable", "u32"),
    ("ToBuild", "RTTIType"),
    ("ExitPoint", "u32"),
    ("ExitList", "*const i16"),
    ("Type", "StructType"),
    ("CanEnter", "u64"),
    ("StartFace", "DirType"),
    ("Capacity", "u32"),
    ("Power", "i32"),
    ("Drain", "i32"),
    ("Size", "BSizeType"),
    ("Anims", "[BuildingTypeClass_AnimControlType; 6]"),
    ("OccupyList", "*const i16"),
    ("OverlapList", "*const i16"),
    ("BuildupData", "*const c_void"),
)

# `BDATA.CPP:1390-1682`, the `Pointers` order (the live `STRUCT_COUNT` rows).
POINTERS = tuple(
    "ClassWeapon ClassGTower ClassATower ClassObelisk ClassCommand ClassTurret "
    "ClassConst ClassRefinery ClassStorage ClassHelipad ClassSAM "
    "ClassAirStrip ClassPower ClassAdvancedPower ClassHospital ClassBarracks "
    "ClassTanker ClassRepair ClassBioLab ClassHand ClassTemple ClassEye "
    "ClassMission ClassV01 ClassV02 ClassV03 ClassV04 ClassV05 ClassV06 "
    "ClassV07 ClassV08 ClassV09 ClassV10 ClassV11 ClassV12 ClassV13 "
    "ClassV14 ClassV15 ClassV16 ClassV17 ClassV18 ClassV19 ClassV20 "
    "ClassV21 ClassV22 ClassV23 ClassV24 ClassV25 ClassV26 ClassV27 "
    "ClassV28 ClassV29 ClassV30 ClassV31 ClassV32 ClassV33 ClassV34 "
    "ClassV35 ClassV36 ClassV37 Sandbag Cyclone Brick Barbwire Wood"
    .split()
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
            false,
            is_scanner,
            is_nominal,
            false,
            is_flammable,
            false,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            is_theater,
            is_twoshooter,
            is_turret_equipped,
            is_repairable,
            is_buildable,
            is_crew,
            -1,
            strength.wrapping_mul(2),
            MPHType_MPH_IMMOBILE,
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
    raise SystemExit("patch_bdata_td_output: " + message)


def struct_body(text: str, name: str) -> str:
    start = text.find("pub struct %s {" % name)
    if start < 0:
        fail("%s is missing" % name)
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl %s" % name, body_start)
    if body_end < 0:
        fail("%s's body is not followed by its impl" % name)
    return text[body_start:body_end]


def struct_fields(text: str, name: str) -> list:
    return re.findall(r"pub (\w+): ([^,]+),", struct_body(text, name))


def assert_shape(text: str) -> None:
    for name, value in (("RTTI_NONE", 0), ("RTTI_BUILDINGTYPE", 8),
                        ("RTTI_SPECIAL", 24), ("ARMOR_NONE", 0),
                        ("ARMOR_CONCRETE", 4), ("ARMOR_COUNT", 5),
                        ("STRUCT_NONE", -1), ("STRUCT_WEAP", 0),
                        ("STRUCT_REFINERY", 7), ("STRUCT_V01", 23),
                        ("STRUCT_SANDBAG_WALL", 60), ("STRUCT_COUNT", 65),
                        ("STRUCT_FIRST", 0), ("BSTATE_CONSTRUCTION", 0),
                        ("BSTATE_COUNT", 6), ("BSIZE_11", 0),
                        ("BSIZE_COUNT", 9), ("DIR_N", 0), ("DIR_NE", 32),
                        ("MPH_IMMOBILE", 0), ("MPH_LIGHT_SPEED", 255),
                        ("HOUSE_NONE", -1), ("HOUSE_GOOD", 0),
                        ("HOUSE_NEUTRAL", 2), ("HOUSE_COUNT", 10),
                        ("THEATER_NONE", -1), ("THEATER_DESERT", 0),
                        ("THEATER_TEMPERATE", 2), ("THEATER_COUNT", 4),
                        ("SMUDGE_BIB1", 12), ("SMUDGE_COUNT", 15),
                        ("AIRCRAFT_ORCA", 4), ("AIRCRAFT_COUNT", 5),
                        ("UNIT_HARVESTER", 10), ("UNIT_COUNT", 22),
                        ("WEAPON_NONE", -1), ("WEAPON_COUNT", 25),
                        ("LAND_CLEAR", 0), ("LAND_WATER", 2),
                        ("LAND_BEACH", 6), ("LAND_COUNT", 7)):
        if not re.search(r"pub const \w*_%s: \w+ = -?\d+;" % name, text):
            fail("the enumeration lost %s" % name)
        if not re.search(r"pub const \w*_%s: \w+ = %d;" % (name, value), text):
            fail("the enumeration lost %s = %d" % (name, value))

    if struct_fields(text, "AbstractTypeClass") != list(ABSTRACT_FIELDS):
        fail("AbstractTypeClass is not the shipped field order")
    if struct_fields(text, "ObjectTypeClass") != list(OBJECT_FIELDS):
        fail("ObjectTypeClass is not the shipped field order")
    if struct_fields(text, "TechnoTypeClass") != list(TECHNO_FIELDS):
        fail("TechnoTypeClass is not the shipped field order")
    # The three private fields are declared without `pub` in the extraction.
    got = re.findall(r"(\w+): ([^,]+),", struct_body(text, "BuildingTypeClass"))
    if got != list(BUILDING_FIELDS):
        fail("BuildingTypeClass is not the shipped field order")


def assert_bodies(text: str) -> None:
    for what, needle in (
        ("CanEnter", "(*this).CanEnter = canenter;"),
        ("Capacity", "(*this).Capacity = capacity;"),
        ("Drain", "(*this).Drain = drain;"),
        ("ExitList", "(*this).ExitList = exitlist;"),
        ("ExitPoint", "(*this).ExitPoint = exitpoint;"),
        ("IsBibbed", "(*this).IsBibbed = (is_bibbed as u32);"),
        ("IsCaptureable", "(*this).IsCaptureable = (is_captureable as u32);"),
        ("IsFactory", "(*this).IsFactory = (is_factory as u32);"),
        ("IsRegulated", "(*this).IsRegulated = (is_regulated as u32);"),
        ("IsUnsellable", "(*this).IsUnsellable = (is_unsellable as u32);"),
        ("IsSimpleDamage", "(*this).IsSimpleDamage = (is_simpledamage as u32);"),
        ("IsSturdy", "(*this).IsSturdy = (is_sturdy as u32);"),
        ("IsWall", "(*this).IsWall = (is_wall as u32);"),
        ("OccupyList", "(*this).OccupyList = sizelist;"),
        ("OverlapList", "(*this).OverlapList = overlap;"),
        ("Power", "(*this).Power = power;"),
        ("Size", "(*this).Size = size;"),
        ("StartFace", "(*this).StartFace = sframe;"),
        ("ToBuild", "(*this).ToBuild = tobuild;"),
        ("Type", "(*this).Type = type_;"),
        ("Risk", "(*this).Risk = 0;"),
    ):
        if needle not in text:
            fail("the constructor lost %s" % what)

    if text.count("BuildingTypeClass::construct(") != 65:
        fail("the table is not the 65 live shipped constructions")
    for name, icon in (("ClassTemple", "TEMPLE"), ("ClassWeapon", "WEAP"),
                       ("ClassRefinery", "REFINERY"), ("ClassV01", "V01"),
                       ("ClassV37", "V37"), ("Sandbag", "SANDBAG_WALL"),
                       ("Cyclone", "CYCLONE_WALL"), ("Brick", "BRICK_WALL"),
                       ("Barbwire", "BARBWIRE_WALL"), ("Wood", "WOOD_WALL")):
        pattern = (r"__static_init_%s_\d+\(\).*?BuildingTypeClass::construct\(\s*"
                   r"&raw mut __v,\s*StructType_STRUCT_%s," % (name, icon))
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct STRUCT_%s" % (name, icon))
    for needle in ('c"TMPL".as_ptr()', 'c"WEAP".as_ptr()', 'c"GUN".as_ptr()',
                   'c"SBAG".as_ptr()', 'c"WOOD".as_ptr()'):
        if text.count(needle) < 1:
            fail("the table lost the shipped name %s" % needle)

    if text.count("pub unsafe fn From_Name(") != 1:
        fail("From_Name is missing")
    if "return (StructType_STRUCT_NONE);" not in text:
        fail("From_Name lost the shipped sentinel")
    if "stricmp_" not in text:
        fail("From_Name does not use the shipped stricmp")

    if text.count('c"%sICNH".as_ptr()') != 1:
        fail("One_Time lost the resolution-factor cameo token")
    if text.count('c"%sICON".as_ptr()') != 1:
        fail("One_Time lost the icon cameo token")
    if text.count('c"%sMAKE".as_ptr()') != 1:
        fail("One_Time lost the buildup token")
    if text.count('c".SHP".as_ptr()') != 4:
        fail("One_Time/Init lost the shape extension")
    if "LastTheater_1_get_mut" not in text:
        fail("Init lost the theater latch")
    if text.count('c"%.4sICNH".as_ptr()') != 1:
        fail("Init lost the theater-specific cameo token")
    if "MixFileClass::Retrieve(" not in text:
        fail("One_Time/Init lost the name-token retrieve")
    if text.count("MixFileClass::Retrieve(") != 6:
        fail("One_Time/Init lost the six archive lookups")

    if "BuildingTypeClass_BuildingTypeClassRepairEnums_REPAIR_PERCENT" not in text:
        fail("Repair_Cost lost the shipped percentage")
    if "BuildingTypeClass_BuildingTypeClassRepairEnums_REPAIR_STEP" not in text:
        fail("Repair_Step lost the shipped step")
    if "Fixed_To_Cardinal_6(" not in text:
        fail("Repair_Cost lost the fixed multiply")
    if "AircraftType_AIRCRAFT_ORCA" not in text:
        fail("Raw_Cost lost the Orca lookup")
    if "UnitType_UNIT_HARVESTER" not in text:
        fail("Raw_Cost lost the harvester lookup")
    if "return (649);" not in text:
        fail("Full_Name lost TXT_CIVILIAN_BUILDING")
    if "return (698);" not in text:
        fail("Full_Name lost TXT_PRISON")
    if "BuildingClass::construct_1(" not in text:
        fail("the creation routines lost the recorded construction")
    if "BuildingClass::Unlimbo(" not in text:
        fail("Create_And_Place lost the shipped unlimbo")
    if "BuildingHeap::Ptr(" not in text:
        fail("Who_Can_Build_Me lost the heap scan")
    if "HouseClass::Can_Build(" not in text:
        fail("Who_Can_Build_Me lost the legality query")

    block = text[text.find("unsafe fn __static_init_Pointers_25()"):]
    block = block[:block.find("pub static Pointers_25:")]
    order = re.findall(r"\(\*(\w+?)_\d+_get_mut\(\)\)", block)
    if tuple(order) != POINTERS:
        fail("Pointers is not the shipped table order: %r" % (order,))


def flatten_base(text: str) -> str:
    def prefix(struct: str, fields: tuple, note: str) -> None:
        nonlocal text
        start = text.find("pub struct %s {" % struct)
        if start < 0:
            fail("%s is missing" % struct)
        body_start = text.find("{", start) + 1
        inserted = "".join("\n    pub %s: %s," % pair for pair in fields)
        text = text[:body_start] + "\n    // " + note + inserted + text[body_start:]

    prefix("ObjectTypeClass", ABSTRACT_FIELDS,
           "`TYPE.H:232-270`, the flattened `AbstractTypeClass` prefix.")
    prefix("TechnoTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS,
           "`TYPE.H:232-365`, the flattened base prefix.")
    prefix("BuildingTypeClass",
           ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS,
           "`TYPE.H:232-620`, the flattened base prefix.")

    # The three list/token fields are private in the shipped declaration; the
    # crate reads them through the snapshot.
    for field in ("OccupyList", "OverlapList", "BuildupData"):
        needle = "\n    %s: " % field
        if needle not in text:
            fail("BuildingTypeClass lost the private %s field" % field)
        text = text.replace(needle, "\n    pub %s: " % field, 1)
    return text


def restore_constructors(text: str) -> str:
    marker = "pub unsafe fn construct(\n        this: *mut Self,"
    for struct, call in (("ObjectTypeClass", ABSTRACT_CALL),
                         ("TechnoTypeClass", OBJECT_CALL),
                         ("BuildingTypeClass", TECHNO_CALL)):
        start = text.find("impl %s {" % struct)
        if start < 0:
            fail("%s's impl is missing" % struct)
        position = text.find(marker, start)
        if position < 0:
            fail("%s's constructor is missing" % struct)
        position += len(marker)
        body = text.find(") {", position) + len(") {")
        text = text[:body] + "\n" + call + text[body:]
    return text


def restore_casts(text: str) -> str:
    for method in ("Full_Name", "Raw_Cost", "Cost_Of"):
        text = text.replace(
            "TechnoTypeClass::%s((this).cast_const())" % method,
            "TechnoTypeClass::%s(this as *const TechnoTypeClass)" % method)
    text = text.replace(
        "BuildingClass::construct_1(__p, (*this).Type, htype);\n"
        "            __p",
        "BuildingClass::construct_1(__p, (*this).Type, htype);\n"
        "            __p as *mut ObjectClass")
    return text


def fix_sprintf(text: str) -> str:
    pattern = re.compile(
        r"Box::new\(\[\(\((\*\(\w+\)\.IniName\.as_ptr\(\))\)\.into\(\)\]\)")

    def replace(match: "re.Match") -> str:
        return "Box::new([CrtArg::Str(%s as *const c_char)])" % match.group(1)

    text, count = pattern.subn(replace, text)
    if count != 4:
        fail("the sprintf argument boxes changed (%d)" % count)
    return text


def restore_globals(text: str) -> str:
    # Force every static through the accessor, without a discarded dereference.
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
    text = restore_casts(text)
    text = fix_sprintf(text)
    text = restore_globals(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")
    if any("LazyCell" in line for line in text.splitlines()
           if not line.lstrip().startswith("///")):
        fail("a LazyCell spelling survived")

    if struct_fields(text, "ObjectTypeClass") != list(ABSTRACT_FIELDS + OBJECT_FIELDS):
        fail("ObjectTypeClass is not the flattened shipped field order")
    if struct_fields(text, "TechnoTypeClass") != list(
            ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS):
        fail("TechnoTypeClass is not the flattened shipped field order")
    if struct_fields(text, "BuildingTypeClass") != list(
            ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + BUILDING_FIELDS):
        fail("BuildingTypeClass is not the flattened shipped field order")

    for needle in ("AbstractTypeClass::construct(this.cast(), fullname, name);",
                   "ObjectTypeClass::construct(",
                   "TechnoTypeClass::construct("):
        if needle not in text:
            fail("the base constructor chain is missing %r" % needle)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_bdata_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
