#!/usr/bin/env python3
"""Pin the translated Tiberian Dawn infantry table and restore its base chain.

``TIBERIANDAWN/IDATA.CPP`` is the infantry-type table: twenty static
``InfantryTypeClass`` records, their DO-control tables, the twenty-seven-
argument constructor, ``From_Name``, ``One_Time``, ``Init``, the two creation
routines, ``Occupy_List``, ``Who_Can_Build_Me`` and ``Full_Name``.

cpp2rust drops the three base prefixes and the base-constructor calls from the
derived struct, leaves the derived-to-base pointer conversion implicit, and
keeps the shipped ``new`` expressions. This post-pass, each rewrite guarding
its pre-state:

1. flattens ``AbstractTypeClass`` into ``ObjectTypeClass``, both into
   ``TechnoTypeClass`` and all three into ``InfantryTypeClass``;
2. restores the three shipped base-constructor calls (``TECHNO.CPP:149-230``
   over ``OBJECT.CPP:113-135`` over ``ABSTRACT.CPP:97-103``);
3. makes the ``Create_One_Of`` return conversion explicit;
4. asserts the layout, the twenty constructions, the enumerations and the
   balanced braces.

Usage: patch_idata_td_output.py IN.rs OUT.rs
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
    # Pinned: `Pre` is cnc_long (i32); pre-pin LP64 `long` gave i64.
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

# `TYPE.H:1074-1160`, the derived fields in shipped declaration order.
INFANTRY_FIELDS = (
    ("IsFemale", "u32"),
    ("IsCrawling", "u32"),
    ("IsCapture", "u32"),
    ("IsFraidyCat", "u32"),
    ("IsCivilian", "u32"),
    ("IsAvoidingTiberium", "u32"),
    ("Type", "InfantryType"),
    ("DoControls", "[DoInfoStruct; 34]"),
    ("FireLaunch", "c_char"),
    ("ProneLaunch", "c_char"),
)

# `IDATA.CPP:103-1538`, the twenty static records.
TABLE_NAMES = (
    "E1", "E2", "E3", "E4", "E5", "E7", "Commando",
    "C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8", "C9", "C10",
    "Moebius", "Delphi", "DrChan",
)

ABSTRACT_CALL = (
    "        AbstractTypeClass::construct_1(this.cast(), fullname, name);\n"
)

OBJECT_CALL = """        ObjectTypeClass::construct(
            this.cast(),
            true,
            false,
            true,
            true,
            true,
            true,
            false,
            false,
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
            true,
            is_nominal,
            false,
            false,
            true,
            true,
            true,
            true,
            false,
            false,
            is_theater,
            false,
            false,
            false,
            true,
            false,
            ammo,
            strength,
            maxspeed,
            sightrange,
            cost,
            scenario,
            risk,
            reward,
            ownable,
            primary,
            secondary,
            ArmorType_ARMOR_NONE,
        );
"""


def fail(message: str) -> None:
    raise SystemExit("patch_idata_td_output: " + message)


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
    text = insert_after("InfantryTypeClass", TECHNO_CALL)
    return text


def restore_casts(text: str) -> str:
    needle = """            InfantryClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p
        });"""
    if text.count(needle) != 1:
        fail("the Create_One_Of return moved")
    text = text.replace(needle, """            InfantryClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p as *mut ObjectClass
        });""")

    # `sprintf("%.4sICON", IniName)`: the `%s` argument is a pointer, which
    # the automatic `.into()` cannot turn into `CrtArg`.
    needle = "Box::new([((*uclass).IniName.as_ptr()).into()]),"
    if text.count(needle) != 3:
        fail("the One_Time/Init sprintf arguments moved")
    text = text.replace(needle, "Box::new([CrtArg::Str((*uclass).IniName.as_ptr())]),")

    # `TechnoTypeClass::Full_Name()` from the derived method.
    needle = "TechnoTypeClass::Full_Name((this).cast_const())"
    if text.count(needle) != 1:
        fail("the Full_Name base call moved")
    text = text.replace(needle, "TechnoTypeClass::Full_Name(this.cast())")
    return text


def assert_shape(text: str) -> None:
    for name, value in (("INFANTRY_NONE", -1), ("INFANTRY_FIRST", 0),
                        ("INFANTRY_COUNT", 20)):
        if "pub const InfantryType_%s: InfantryType = %d;" % (name, value) not in text:
            fail("InfantryType_%s is not the shipped value" % name)
    if "pub const WeaponType_WEAPON_COUNT: WeaponType = 25;" not in text:
        fail("WEAPON_COUNT is not the shipped value")
    if "pub const DoType_DO_COUNT: DoType = 34;" not in text:
        fail("DO_COUNT is not the shipped value")
    if "pub const StructType_STRUCT_EYE: StructType = 21;" not in text:
        fail("STRUCT_EYE is not the shipped value")
    if "pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;" not in text:
        fail("MISSION_DECONSTRUCTION is not the shipped value")
    if "pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;" not in text:
        fail("RTTI_INFANTRYTYPE is not the shipped value")

    if text.count("InfantryTypeClass::construct(") != len(TABLE_NAMES):
        fail("the table is not the twenty shipped constructions")
    for name in TABLE_NAMES:
        if ("*%s_" % name) not in text:
            fail("the table lost the shipped record %s" % name)
    if text.count("_makepath_11(") != 4:
        fail("the unit does not make the three shipped names")
    if text.count("MixFileClass::Retrieve(") != 3:
        fail("the unit lost the shipped mixfile branches")
    if text.count("Get_Resolution_Factor_10(") != 3:
        fail("the unit lost the resolution branch")
    if "(*Pointers_22_get_mut())" not in text:
        fail("As_Reference lost the shipped Pointers table")
    if "*Pointers_22_get();" not in text:
        fail("the Pointers array is not initialised")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = flatten(text, "ObjectTypeClass", ABSTRACT_FIELDS)
    text = flatten(text, "TechnoTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS)
    text = flatten(text, "InfantryTypeClass",
                   ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS)
    text = restore_constructors(text)
    text = restore_casts(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")

    checks = (
        ("ObjectTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS),
        ("TechnoTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS),
        ("InfantryTypeClass", ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS
         + INFANTRY_FIELDS),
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
    print("patch_idata_td_output: base flattened, %d base calls restored"
          % 3)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
