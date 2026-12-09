#!/usr/bin/env python3
"""Pin the translated Red Alert unit table and restore its base chain.

``REDALERT/UDATA.CPP`` is the fourteen-entry unit-type table: the static
``UnitV2Launcher``..``UnitConvoyTruck`` objects, the heap ``Init_Heap``
copy-constructs them onto, ``operator new``/``delete``, ``As_Reference``,
``From_Name``, ``One_Time``, the two creation routines, ``Dimensions``,
``Max_Pips``, ``Turret_Adjust`` and ``Read_INI``.

cpp2rust drops the ``AbstractTypeClass``/``ObjectTypeClass``/``TechnoTypeClass``
prefixes and the base-constructor calls from the derived struct, leaves the
derived-to-base pointer conversions implicit, and lowers the heap copy
construction to a leaking ``Box::new(*static)`` whose pointer is discarded.
This post-pass, each rewrite guarding its pre-state:

1. flattens the three base prefixes into ``ObjectTypeClass``,
   ``TechnoTypeClass`` and ``UnitTypeClass``;
2. restores the three shipped base-constructor calls
   (``OBJECT.CPP:2173-2204`` over ``ABSTRACT.CPP:131-138``,
   ``TECHNO.CPP:6332-6400``, ``UDATA.CPP:792-881``);
3. makes the derived-to-base conversions explicit;
4. drops the unused ``Default`` derives the flattened array fields cannot
   satisfy;
5. rebinds the fourteen ``Init_Heap`` copies onto
   ``TFixedIHeapClass::Alloc``;
6. asserts the layout, the fourteen table entries, the shipped names, the
   ``One_Time`` tokens and the balanced braces.

Usage: patch_udata_output.py IN.rs OUT.rs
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

# `TYPE.H:846-1010`, the derived fields in shipped declaration order.
FIELDS = (
    ("IsCrateGoodie", "u32"),
    ("IsCrusher", "u32"),
    ("IsToHarvest", "u32"),
    ("IsRadarEquipped", "u32"),
    ("IsFireAnim", "u32"),
    ("IsLockTurret", "u32"),
    ("IsGigundo", "u32"),
    ("IsAnimating", "u32"),
    ("IsJammer", "u32"),
    ("IsGapper", "u32"),
    ("IsNoFireWhileMoving", "u32"),
    ("Type", "UnitType"),
    ("TurretOffset", "i8"),
    ("Mission", "MissionType"),
    ("Explosion", "AnimType"),
    ("MaxSize", "i32"),
)

# `UDATA.CPP:923-947`, the shipped `Init_Heap` order.
POINTERS = (
    "UnitHTank", "UnitMTank", "UnitMTank2", "UnitLTank", "UnitAPC",
    "UnitMineLayer", "UnitJeep", "UnitHarvester", "UnitArty", "UnitMRJammer",
    "UnitMGG", "UnitMCV", "UnitV2Launcher", "UnitConvoyTruck",
)

NAMES = ("4TNK", "3TNK", "2TNK", "1TNK", "APC", "MNLY", "JEEP", "HARV",
         "ARTY", "MRJ", "MGG", "MCV", "V2RL", "TRUK")

POINTER_TYPES = (
    "UNIT_HTANK", "UNIT_MTANK", "UNIT_MTANK2", "UNIT_LTANK", "UNIT_APC",
    "UNIT_MINELAYER", "UNIT_JEEP", "UNIT_HARVESTER", "UNIT_ARTY",
    "UNIT_MRJ", "UNIT_MGG", "UNIT_MCV", "UNIT_V2_LAUNCHER", "UNIT_TRUCK",
)

# `UDATA.CPP:792-881`: the three initialiser lists, verbatim.
OBJECT_CALL = (
    "        AbstractTypeClass::construct(this.cast(), rtti, id, fullname, name);\n")

TECHNO_CALL = """        ObjectTypeClass::construct(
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

UNIT_CALL = """        TechnoTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_UNITTYPE,
            type_ as i32,
            name,
            ininame,
            remap,
            verticaloffset,
            primaryoffset,
            primarylateral,
            secondaryoffset,
            secondarylateral,
            is_nominal,
            is_stealthy,
            true,
            true,
            is_insignificant,
            false,
            false,
            is_turret_equipped,
            true,
            true,
            rotation,
            SpeedType_SPEED_TRACK,
            0,
        );
"""


def fail(message: str) -> None:
    raise SystemExit("patch_udata_output: " + message)


def insert_fields(text: str, struct: str, fields: tuple) -> str:
    start = text.find("pub struct %s {" % struct)
    if start < 0:
        fail("%s is missing" % struct)
    body_start = text.find("{", start) + 1
    rendered = "".join("\n    pub %s: %s," % pair for pair in fields)
    return text[:body_start] + rendered + text[body_start:]


def restore_constructors(text: str) -> str:
    marker = "pub unsafe fn construct(\n        this: *mut Self,"
    positions = [m.start() for m in re.finditer(re.escape(marker), text)]
    if len(positions) != 4:
        fail("the four constructor shapes changed (%d)" % len(positions))

    for impl, call in (("ObjectTypeClass", OBJECT_CALL),
                       ("TechnoTypeClass", TECHNO_CALL),
                       ("UnitTypeClass", UNIT_CALL)):
        start = text.find("impl %s {" % impl)
        if start < 0:
            fail("%s's impl is missing" % impl)
        position = text.find(marker, start)
        if position < 0:
            fail("%s's constructor is missing" % impl)
        body = text.find(") {", position + len(marker)) + len(") {")
        text = text[:body] + "\n" + call + text[body:]
    return text


def restore_casts(text: str) -> str:
    needle = "AbstractTypeClass::Name(this)"
    if text.count(needle) != 1:
        fail("the Graphic_Name base call moved")
    text = text.replace(needle, "AbstractTypeClass::Name(this.cast())")

    needle = "ObjectTypeClass::Graphic_Name(&raw const (*uclass))"
    if text.count(needle) != 2:
        fail("the One_Time name calls moved")
    text = text.replace(
        needle, "ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast())")

    # cpp2rust lowers the `%s` argument to `.into()`, which `CrtArg` does not
    # implement; the shipped call passes the name pointer.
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

    needle = "TechnoTypeClass::Read_INI(this, ini)"
    if text.count(needle) != 1:
        fail("the Read_INI base call moved")
    text = text.replace(needle, "TechnoTypeClass::Read_INI(this.cast(), ini)")

    needle = "            __p\n        });"
    if text.count(needle) != 1:
        fail("the Create_One_Of return moved")
    text = text.replace(needle, "            __p as *mut ObjectClass\n        });")
    return text


def drop_default_derives(text: str) -> str:
    for struct in ("TechnoTypeClass", "UnitTypeClass"):
        start = text.find("pub struct %s {" % struct)
        if start < 0:
            fail("%s is missing" % struct)
        derive = text.rfind("#[derive(", 0, start)
        if derive < 0:
            fail("%s's derive is missing" % struct)
        end = text.find(")]", derive) + 2
        current = text[derive:end]
        if "Default" in current:
            text = text[:derive] + current.replace(", Default", "") + text[end:]
    return text


def rebind_init_heap(text: str) -> str:
    match = re.search(r"pub unsafe fn (UnitTypes_\d+_get_mut)\(", text)
    if match is None:
        fail("the UnitTypes accessor is missing")
    accessor = match.group(1)
    pattern = re.compile(
        r"\(Box::leak\(Box::new\(\s*\(\*(\w+_\d+_get_mut)\(\)\),\s*\)\)"
        r" as \*mut UnitTypeClass\);")
    names = pattern.findall(text)
    if len(names) != len(POINTERS):
        fail("Init_Heap is not the fourteen shipped copies (%d)" % len(names))

    def replace(match: "re.Match[str]") -> str:
        return (
            "{\n"
            "            let __p = TFixedIHeapClass::Alloc(&raw mut *%s());\n"
            "            if !__p.is_null() {\n"
            "                *__p = *%s();\n"
            "            }\n"
            "        }" % (accessor, match.group(1))
        )

    return pattern.sub(replace, text)


def assert_shape(text: str) -> None:
    for name, value in (("UNIT_NONE", -1), ("UNIT_HTANK", 0),
                        ("UNIT_TRUCK", 13), ("UNIT_COUNT", 14),
                        ("UNIT_FIRST", 0)):
        if "pub const UnitType_%s: UnitType = %d;" % (name, value) not in text:
            fail("UnitType_%s is not the shipped value" % name)
    if "pub const RTTIType_RTTI_UNITTYPE: RTTIType = 29;" not in text:
        fail("RTTI_UNITTYPE is not the shipped value")
    if "pub const SpeedType_SPEED_TRACK: SpeedType = 1;" not in text:
        fail("SPEED_TRACK is not the shipped value")
    if "pub const SpeedType_SPEED_WHEEL: SpeedType = 2;" not in text:
        fail("SPEED_WHEEL is not the shipped value")

    for name in NAMES:
        needle = 'c"%s".as_ptr()' % name
        if needle not in text:
            fail("the table lost the shipped name %s" % needle)

    if text.count("UnitTypeClass::construct(") != len(POINTERS):
        fail("the table is not the fourteen shipped constructions")
    for name, enumerator in zip(POINTERS, POINTER_TYPES):
        pattern = (r"__static_init_%s_\d+\(\).*?UnitTypeClass::construct\(\s*"
                   r"&raw mut __v,\s*UnitType_%s," % (name, enumerator))
        if re.search(pattern, text, re.S) is None:
            fail("%s does not construct its shipped enumerator" % name)

    if text.count("_makepath_") < 2:
        fail("One_Time does not call the flattened _makepath")
    if text.count("MFCD::Retrieve(") != 6:
        fail("One_Time lost the shipped mixfile branches")
    if text.count("cnc_sprintf(") != 1:
        fail("One_Time lost the shipped sprintf")
    # The flattened helper's definition plus the two call sites `max` expands
    # into.
    if text.count("Get_Build_Frame_Width_") != 3:
        fail("One_Time lost the shipped frame width")
    if text.count("Get_Build_Frame_Height_") != 3:
        fail("One_Time lost the shipped frame height")
    if text.count("UnitClass::construct(") != 2:
        fail("the two creation routines lost the construction")
    if text.count("UnitClass::Unlimbo(") != 1:
        fail("Create_And_Place lost the limbo call")
    if text.count("CCINIClass::Get_Bool(") != 2:
        fail("Read_INI lost the two Get_Bool reads")
    if "Dir_To_32_" not in text:
        fail("Turret_Adjust lost Dir_To_32")
    # The flattened accessor's definition plus the `Max_Pips` call.
    if text.count("Max_Passengers(") != 2:
        fail("Max_Pips lost Max_Passengers")
    if text.count("TechnoReadIniCalls_") < 1:
        fail("the Read_INI recorder is missing")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = insert_fields(text, "ObjectTypeClass", ABSTRACT_FIELDS)
    text = insert_fields(
        text, "TechnoTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS)
    text = insert_fields(
        text, "UnitTypeClass",
        ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS)
    text = restore_constructors(text)
    text = restore_casts(text)
    text = drop_default_derives(text)
    text = rebind_init_heap(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")

    for struct, fields in (
            ("ObjectTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS),
            ("TechnoTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS),
            ("UnitTypeClass",
             ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + FIELDS)):
        start = text.find("pub struct %s {" % struct)
        body_start = text.find("{", start) + 1
        body_end = text.find("}\nimpl %s" % struct, body_start)
        got = re.findall(r"(?:pub )?(\w+): ([^,\n]+),", text[body_start:body_end])
        if got != list(fields):
            fail("%s is not the flattened shipped field order" % struct)

    if text.count("{") != text.count("}"):
        fail("braces do not balance")

    dest.write_text(text)
    print("patch_udata_output: bases flattened, 14 entries pinned, %d bytes"
          % len(text))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
