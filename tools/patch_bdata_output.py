#!/usr/bin/env python3
"""Pin the translated Red Alert building table and restore its base chain.

``REDALERT/BDATA.CPP`` is 2998 own live lines: 89 static ``BuildingTypeClass``
records, the constructor, ``operator new``/``delete``, ``Init_Heap``,
``One_Time``, ``From_Name``, the object factories, ``Init_Anim``, ``Init``,
``Dimensions``, ``As_Reference``, the occupy/overlap lists, ``Width``,
``Height``, ``Bib_And_Offset``, ``Max_Pips``, ``Raw_Cost``, ``Cost_Of``,
``Flush_For_Placement``, ``Read_INI``, ``Coord_Fixup`` and ``Full_Name``.
``BuildingTypeClass`` derives from ``TechnoTypeClass``, which derives from
``ObjectTypeClass`` and ``AbstractTypeClass``; cpp2rust translates the derived
bodies without the base prefix and never calls the base constructors. This
pass:

1. **asserts the shipped shape** -- the enumerations, the three base field
   lists and the derived field list in declaration order;
2. **reads the translated bodies back** and asserts the shipped constants and
   calls the unit owns;
3. **restores what the translation dropped**:
   - the flattened ``AbstractTypeClass`` / ``ObjectTypeClass`` /
     ``TechnoTypeClass`` prefixes, so each struct is the shipped layout;
   - the three base constructor calls;
   - the ``Init_Heap`` copies onto ``BuildingTypes`` (cpp2rust lowered the
     copy construction to a detached ``Box``);
   - the derived-to-base pointer casts the method bodies need;
   - a manual ``Default`` for the two structs that now carry a 256-byte array.

Usage: patch_bdata_output.py IN.rs OUT.rs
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

# `TYPE.H:180-314`, the flattened `ObjectTypeClass` fields.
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

# `TYPE.H:318-592`, the flattened `TechnoTypeClass` fields.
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
    ("Prerequisite", "i64"),
    ("Risk", "i32"),
    ("Reward", "i32"),
    ("MaxSpeed", "MPHType"),
    ("Speed", "SpeedType"),
    ("MaxAmmo", "i32"),
    ("Ownable", "i64"),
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

# `TYPE.H:593-830`, the derived fields in shipped declaration order.
BUILDING_FIELDS = (
    ("IsBase", "u32"),
    ("IsFake", "u32"),
    ("IsBibbed", "u32"),
    ("IsWall", "u32"),
    ("IsSimpleDamage", "u32"),
    ("IsCaptureable", "u32"),
    ("IsRegulated", "u32"),
    ("IsPowered", "u32"),
    ("IsUnsellable", "u32"),
    ("FoundationFace", "FacingType"),
    ("Adjacent", "i32"),
    ("ToBuild", "RTTIType"),
    ("ExitCoordinate", "u32"),
    ("ExitList", "*const i16"),
    ("Type", "StructType"),
    ("StartFace", "DirType"),
    ("Capacity", "i32"),
    ("Power", "i32"),
    ("Drain", "i32"),
    ("Size", "BSizeType"),
    ("Anims", "[BuildingTypeClass_AnimControlType; 6]"),
    ("OccupyList", "*const i16"),
    ("OverlapList", "*const i16"),
    ("BuildupData", "*const c_void"),
)

ABSTRACT_CALL = "        AbstractTypeClass::construct_2(this.cast(), rtti, id, fullname, name);\n"

OBJECT_CALL = """        ObjectTypeClass::construct_2(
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

TECHNO_CALL = """        TechnoTypeClass::construct_2(
            this.cast(),
            RTTIType_RTTI_BUILDINGTYPE,
            type_ as i32,
            name,
            ininame,
            remap,
            verticaloffset,
            primaryoffset,
            primarylateral,
            primaryoffset,
            primarylateral,
            is_nominal,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            false,
            is_theater,
            is_turret_equipped,
            is_remappable,
            true,
            if is_turret_equipped { 32 } else { 1 },
            SpeedType_SPEED_NONE,
            0,
        );
"""


def fail(message: str) -> None:
    raise SystemExit("patch_bdata_output: " + message)


def struct_fields(text: str, struct: str) -> list:
    start = text.find("pub struct %s {" % struct)
    if start < 0:
        fail("%s is missing" % struct)
    body_start = text.find("{", start) + 1
    body_end = text.find("\n}", body_start)
    body = text[body_start:body_end]
    return re.findall(r"pub (\w+): ([^,]+),", body)


def assert_shape(text: str) -> None:
    for name, value in (("RTTI_NONE", 0), ("RTTI_BUILDINGTYPE", 6),
                        ("ARMOR_NONE", 0), ("ARMOR_COUNT", 5),
                        ("STRUCT_NONE", -1), ("STRUCT_COUNT", 84),
                        ("STRUCT_FIRST", 0), ("BSTATE_CONSTRUCTION", 0),
                        ("BSTATE_COUNT", 6), ("BSIZE_NONE", -1),
                        ("BSIZE_COUNT", 9), ("FACING_NONE", -1),
                        ("DIR_N", 0), ("DIR_NE", 32), ("REMAP_ALTERNATE", 2),
                        ("SPEED_NONE", -1), ("SPEED_FLOAT", 4),
                        ("MZONE_NORMAL", 0), ("MPH_LIGHT_SPEED", 255),
                        ("HOUSE_NEUTRAL", 10), ("THEATER_COUNT", 3)):
        if not re.search(r"pub const \w*_%s: \w+ = %d;" % (name, value), text):
            fail("the enumeration lost %s = %d" % (name, value))

    if struct_fields(text, "AbstractTypeClass") != list(ABSTRACT_FIELDS):
        fail("AbstractTypeClass is not the shipped field order")
    if struct_fields(text, "ObjectTypeClass") != list(OBJECT_FIELDS):
        fail("ObjectTypeClass is not the shipped field order")
    if struct_fields(text, "TechnoTypeClass") != list(TECHNO_FIELDS):
        fail("TechnoTypeClass is not the shipped field order")
    if struct_fields(text, "BuildingTypeClass") != list(BUILDING_FIELDS):
        fail("BuildingTypeClass is not the shipped field order")


def assert_bodies(text: str) -> None:
    for what, needle in (
        ("IsBase", "(&raw mut (*this).IsBase).write((true as u32));"),
        ("IsFake", "(&raw mut (*this).IsFake).write((is_fake as u32));"),
        ("IsWall", "(&raw mut (*this).IsWall).write((is_wall as u32));"),
        ("IsSimpleDamage", "(&raw mut (*this).IsSimpleDamage).write((is_simpledamage as u32));"),
        ("IsRegulated", "(&raw mut (*this).IsRegulated).write((is_regulated as u32));"),
        ("FoundationFace", "(&raw mut (*this).FoundationFace).write(foundation);"),
        ("Adjacent", "(&raw mut (*this).Adjacent).write(1);"),
        ("ToBuild", "(&raw mut (*this).ToBuild).write(tobuild);"),
        ("ExitCoordinate", "(&raw mut (*this).ExitCoordinate).write(exitpoint);"),
        ("ExitList", "(&raw mut (*this).ExitList).write(exitlist);"),
        ("Type", "(&raw mut (*this).Type).write(type_);"),
        ("StartFace", "(&raw mut (*this).StartFace).write(sframe);"),
        ("Size", "(&raw mut (*this).Size).write(size);"),
        ("OccupyList", "(&raw mut (*this).OccupyList).write(sizelist);"),
        ("OverlapList", "(&raw mut (*this).OverlapList).write(overlap);"),
    ):
        if needle not in text:
            fail("the constructor lost %s" % what)

    if text.count("BuildingTypeClass::construct_2(") != 84:
        fail("the table is not the 84 live shipped constructions")
    for name in ("ClassAdvancedTech", "ClassIronCurtain", "ClassWeapon",
                 "ClassChronosphere", "ClassPillbox", "ClassBarracks",
                 "ClassRefinery", "Sandbag", "ClassV19", "ClassBarrel3"):
        if "__static_init_%s_" % name not in text:
            fail("the table lost %s" % name)
    for name in ("ADVANCED_TECH", "IRON_CURTAIN", "WEAP", "CHRONOSPHERE",
                 "PILLBOX", "BARRACKS", "REFINERY", "SANDBAG_WALL", "PUMP",
                 "BARREL3"):
        if "StructType_STRUCT_%s" % name not in text:
            fail("the table lost STRUCT_%s" % name)

    if text.count("Box::leak(Box::new(") != 86:
        fail("the translation is not the 86 detached copies")
    if len(re.findall(r"_makepath_\d+\(", text)) != 7:
        fail("One_Time/Init do not call the flattened _makepath")
    if text.count("MFCD::Retrieve(") != 7:
        fail("One_Time/Init lost the shipped archive lookups")
    if len(re.findall(r"Get_Build_Frame_Count_\d+\(", text)) != 3:
        fail("One_Time/Init lost the shipped frame count")
    if text.count("BuildingTypeClass::Init_Anim(") != 3:
        fail("One_Time/Init lost the animation installs")
    if "Theaters_25_get_mut" not in text and "Theaters_" not in text:
        fail("Init lost the theatre table")
    if text.count("LastTheater") < 1:
        fail("Init lost the theatre latch")
    if "stricmp_" not in text:
        fail("From_Name lost the case-insensitive compare")
    if "TFixedIHeapClass::Ptr(" not in text:
        fail("As_Reference lost the heap lookup")
    if "TFixedIHeapClass::Alloc(" not in text:
        fail("operator new lost the heap allocation")
    if "TFixedIHeapClass::Free(" not in text:
        fail("operator delete lost the heap release")
    if "MapClass::In_Radar(" not in text or "CellClass::Cell_Techno(" not in text:
        fail("Flush_For_Placement lost the map probe")
    if "CellClass::Incoming(" not in text:
        fail("Flush_For_Placement lost the incoming call")
    if "TechnoTypeClass::Read_INI(" not in text:
        fail("BuildingTypeClass::Read_INI lost the base read")
    if "WeaponTypeClass::As_Pointer(" not in text:
        fail("TechnoTypeClass::Read_INI lost the weapon lookup")
    if "_Scale_To_256_" not in text:
        fail("TechnoTypeClass::Read_INI lost the speed scaler")
    if "fixed::operator_mul(" not in text:
        fail("TechnoTypeClass::Read_INI lost the fixed multiply")
    if "BuildingTypeClass::to_StructType(" not in text:
        fail("Full_Name lost the StructType conversion")
    if "TXT_CIVILIAN_BUILDING" not in text and "return (305);" not in text:
        fail("Full_Name lost TXT_CIVILIAN_BUILDING")
    if "AircraftType_AIRCRAFT_HIND" not in text:
        fail("Raw_Cost lost the hind lookup")
    if "UnitType_UNIT_HARVESTER" not in text:
        fail("Raw_Cost lost the harvester lookup")


def flatten_base(text: str) -> str:
    def prefix(struct: str, fields: tuple, note: str) -> None:
        nonlocal text
        start = text.find("pub struct %s {" % struct)
        body_start = text.find("{", start) + 1
        inserted = "".join("\n    pub %s: %s," % pair for pair in fields)
        text = text[:body_start] + "\n    // " + note + inserted + text[body_start:]

    prefix("ObjectTypeClass", ABSTRACT_FIELDS,
           "`TYPE.H:50-110`, the flattened `AbstractTypeClass` prefix.")
    prefix("TechnoTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS,
           "`TYPE.H:50-314`, the flattened base prefix.")
    prefix("BuildingTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS,
           "`TYPE.H:50-592`, the flattened base prefix.")
    prefix("FootClass", (("House", "*mut HouseClass"),),
           "`TechnoClass`'s base field.")
    return text


def restore_constructors(text: str) -> str:
    marker = "pub unsafe fn construct_2("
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


def restore_init_heap(text: str) -> str:
    pattern = re.compile(
        r"\(Box::leak\(Box::new\(\s*\(\*(\w+)_get_mut\(\)\),\s*\)\) "
        r"as \*mut BuildingTypeClass\);", re.S)

    def replace(match: "re.Match") -> str:
        name = match.group(1)
        return (
            "{\n"
            "            let __p = TFixedIHeapClass::Alloc(&raw mut "
            "(*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;\n"
            "            if !__p.is_null() {\n"
            "                *__p = *%s_get_mut();\n"
            "            }\n"
            "        }" % name
        )

    text, count = pattern.subn(replace, text)
    if count != 84:
        fail("Init_Heap replacement changed %d sites, expected 84" % count)
    return text


def fix_casts(text: str) -> str:
    text = text.replace(
        "AbstractTypeClass::Name(this)",
        "AbstractTypeClass::Name(this as *const AbstractTypeClass)")
    text = text.replace(
        "AbstractTypeClass::Full_Name((this).cast_const())",
        "AbstractTypeClass::Full_Name(this as *const AbstractTypeClass)")
    text = text.replace(
        "TechnoTypeClass::Raw_Cost((this).cast_const())",
        "TechnoTypeClass::Raw_Cost(this as *const TechnoTypeClass)")
    text = text.replace(
        "TechnoTypeClass::Cost_Of((this).cast_const())",
        "TechnoTypeClass::Cost_Of(this as *const TechnoTypeClass)")
    text = text.replace(
        "TechnoTypeClass::Full_Name((this).cast_const())",
        "TechnoTypeClass::Full_Name(this as *const TechnoTypeClass)")
    text = text.replace(
        "TechnoTypeClass::Read_INI(this, ini)",
        "TechnoTypeClass::Read_INI(this as *mut TechnoTypeClass, ini)")
    pattern = re.compile(
        r"return \(&raw mut \(\*CNC_Occupier_29_get_mut\(\)\)\s*"
        r"as \*mut FootClass\);", re.S)
    text, count = pattern.subn(
        "return ((&raw mut (*CNC_Occupier_29_get_mut())) as *mut TechnoClass);",
        text)
    if count != 1:
        fail("Cell_Techno's upcast changed (%d)" % count)
    return text


def fix_default(text: str) -> str:
    for struct in ("TechnoTypeClass", "BuildingTypeClass"):
        needle = "#[derive(Copy, Clone, Default)]\npub struct %s {" % struct
        if needle not in text:
            fail("%s is not the derived Default shape" % struct)
        text = text.replace(
            needle, "#[derive(Copy, Clone)]\npub struct %s {" % struct)
        marker = "}\nimpl %s {" % struct
        position = text.find(marker)
        if position < 0:
            fail("%s's impl is missing after the struct" % struct)
        insert = ("}\nimpl Default for %s {\n"
                  "    fn default() -> Self { unsafe { std::mem::zeroed() } }\n"
                  "}\nimpl %s {" % (struct, struct))
        text = text[:position] + insert + text[position + len(marker):]
    return text




def fix_sprintf(text: str) -> str:
    pattern = re.compile(
        r"Box::new\(\[\(unsafe \{\s*"
        r"(ObjectTypeClass::Graphic_Name\(&raw const \(\*\w+\)\))\s*"
        r"\}\)\s*\.into\(\)\]\)", re.S)

    def replace(match: "re.Match") -> str:
        return "Box::new([CrtArg::Str((unsafe { %s }) as *const c_char)])" % match.group(1)

    text, count = pattern.subn(replace, text)
    if count != 2:
        fail("the single-argument sprintf boxes changed (%d)" % count)

    first = re.compile(
        r"\(unsafe \{\s*ObjectTypeClass::Graphic_Name\(&raw const \(\*classptr\)\)\s*\}\)"
        r"\s*\.into\(\),", re.S)
    text, count = first.subn(
        "CrtArg::Str((unsafe { ObjectTypeClass::Graphic_Name(&raw const (*classptr)) }) as *const c_char),",
        text)
    if count != 1:
        fail("the two-argument sprintf first box changed (%d)" % count)
    second = re.compile(
        r"\(\(\*Theaters_15_get_mut\(\)\)\[\(theater\) as usize\]\s*"
        r"\.Suffix\s*\.as_ptr\(\)\)\s*\.into\(\),", re.S)
    text, count = second.subn(
        "CrtArg::Str(((*Theaters_15_get_mut())[(theater) as usize].Suffix.as_ptr()) as *const c_char),",
        text)
    if count != 1:
        fail("the two-argument sprintf second box changed (%d)" % count)
    return text


def fix_graphic_name(text: str) -> str:
    return re.sub(
        r"ObjectTypeClass::Graphic_Name\(&raw const \(\*(\w+)\)\)",
        r"ObjectTypeClass::Graphic_Name(&raw const (*\1) as *const ObjectTypeClass)",
        text)


def fix_create_one_of(text: str) -> str:
    needle = ("            BuildingClass::construct(__p, (*this).Type, htype);\n"
              "            __p\n"
              "        });")
    if text.count(needle) != 1:
        fail("Create_One_Of's return shape changed")
    return text.replace(
        needle,
        "            BuildingClass::construct(__p, (*this).Type, htype);\n"
        "            __p as *mut ObjectClass\n"
        "        });")



def fix_occupier(text: str) -> str:
    pattern = re.compile(
        r"(unsafe fn __static_init_CNC_Occupier_\d+\(\) -> CNC_Occupier_\d+_SyncCell<FootClass> \{\s*"
        r"CNC_Occupier_\d+_SyncCell\(unsafe \{\s*\{\s*"
        r"let mut __v: FootClass = std::mem::zeroed\(\);\s*)"
        r"(\s*__v\s*\}\s*\}\)\s*\})", re.S)

    def replace(match: "re.Match") -> str:
        return (match.group(1)
                + "__v.House = (&raw mut (*CNC_DefaultHouse_26_get_mut())) as *mut HouseClass;"
                + match.group(2))

    text, count = pattern.subn(replace, text)
    if count != 1:
        fail("the CNC_Occupier initialiser changed (%d)" % count)
    return text



def fix_rule(text: str) -> str:
    pattern = re.compile(
        r"(unsafe fn __static_init_Rule_\d+\(\) -> Rule_\d+_SyncCell<RulesClass> \{\s*"
        r"Rule_\d+_SyncCell\(unsafe \{\s*\{\s*"
        r"let mut __v: RulesClass = std::mem::zeroed\(\);\s*)"
        r"(\s*__v\s*\}\s*\}\)\s*\})", re.S)

    def replace(match: "re.Match") -> str:
        return match.group(1) + "__v.BuildupTime.Raw = 6553;" + match.group(2)

    text, count = pattern.subn(replace, text)
    if count != 1:
        fail("the Rule initialiser changed (%d)" % count)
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
    text = restore_constructors(text)
    text = restore_init_heap(text)
    text = fix_sprintf(text)
    text = fix_graphic_name(text)
    text = fix_casts(text)
    text = fix_create_one_of(text)
    text = fix_occupier(text)
    text = fix_rule(text)
    text = fix_default(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")
    if "LazyCell" in text and any("LazyCell" in line for line in text.splitlines()
                                  if not line.lstrip().startswith("///")):
        fail("a LazyCell spelling survived")

    if struct_fields(text, "ObjectTypeClass") != list(ABSTRACT_FIELDS + OBJECT_FIELDS):
        fail("ObjectTypeClass is not the flattened shipped field order")
    if struct_fields(text, "TechnoTypeClass") != list(
            ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS):
        fail("TechnoTypeClass is not the flattened shipped field order")
    if struct_fields(text, "FootClass") != [("House", "*mut HouseClass"), ("NavCom", "i32")]:
        fail("FootClass is not the flattened shipped field order")
    if struct_fields(text, "BuildingTypeClass") != list(
            ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + BUILDING_FIELDS):
        fail("BuildingTypeClass is not the flattened shipped field order")


    for needle in ("AbstractTypeClass::construct_2(this.cast(), rtti, id, fullname, name);",
                   "ObjectTypeClass::construct_2(",
                   "TechnoTypeClass::construct_2("):
        if needle not in text:
            fail("the base constructor chain is missing %r" % needle)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_bdata_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
