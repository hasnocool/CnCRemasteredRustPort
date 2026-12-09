#!/usr/bin/env python3
"""Pin the translated Red Alert infantry table and restore its base chain.

``REDALERT/IDATA.CPP`` is the twenty-four-entry infantry-type table: the
static ``Dog``..``DrChan`` records, the eighteen-argument constructor, the heap
``operator new``/``delete``, ``Init_Heap``, ``Create_One_Of``,
``Create_And_Place``, ``Occupy_List``, ``From_Name``, ``One_Time``,
``Full_Name``, ``As_Reference``, ``Read_INI`` and ``Dimensions``.

cpp2rust drops the three base prefixes and the base-constructor calls from the
derived struct, leaves the derived-to-base pointer conversions implicit, and
turns the twenty-four ``Init_Heap`` copies into leaked boxes. This post-pass,
each rewrite guarding its pre-state:

1. flattens ``AbstractTypeClass`` into ``ObjectTypeClass``, the two prefixes
   into ``TechnoTypeClass`` and all three into ``InfantryTypeClass``;
2. restores the three shipped base-constructor calls
   (``TECHNO.CPP:6332-6400`` over ``OBJECT.CPP:2173-2204`` over
   ``ABSTRACT.CPP:131-138``);
3. rebinds the twenty-four heap allocations onto
   ``TFixedIHeapClass::Alloc`` and the static copy the shipped ``new``
   performs;
4. makes the derived-to-base conversions explicit (``Graphic_Name``,
   ``Read_INI``, ``AbstractTypeClass::Name`` and the ``Create_One_Of``
   return);
5. turns the ``sprintf("%.4sICON", Graphic_Name())`` argument into the CRT
   string argument the shim needs;
6. asserts the layout, the twenty-four construction names, the heap bounds
   and the balanced braces.

Usage: patch_idata_output.py IN.rs OUT.rs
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

# `TYPE.H:1113-1255`, the derived fields in shipped declaration order.
INFANTRY_FIELDS = (
    ("IsFemale", "u32"),
    ("IsCrawling", "u32"),
    ("IsCapture", "u32"),
    ("IsFraidyCat", "u32"),
    ("IsCivilian", "u32"),
    ("IsBomber", "u32"),
    ("IsDog", "u32"),
    ("IsRemapOverride", "u32"),
    ("Type", "InfantryType"),
    ("Pip", "PipEnum"),
    ("DoControls", "*const DoInfoStruct"),
    ("DoControlsVirtual", "*const DoInfoStruct"),
    ("FireLaunch", "c_char"),
    ("ProneLaunch", "c_char"),
    ("OverrideRemap", "*const u8"),
)

# `IDATA.CPP:1173-1210`, the `Init_Heap` order.
HEAP_NAMES = (
    "E1", "E2", "E3", "E4", "E6", "E7", "SPY", "THF", "MEDI", "GNRL",
    "DOG", "C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8", "C9", "C10",
    "EINSTEIN", "DELPHI", "CHAN",
)

INIT_RE = re.compile(
    r"\(Box::leak\(Box::new\(\s*\(\*(\w+_\d+_get_mut\(\))\),\s*\)\)"
    r"\s*as \*mut InfantryTypeClass\);",
    re.S,
)

ALLOC_BLOCK = '''        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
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
            RTTIType_RTTI_INFANTRYTYPE,
            type_ as i32,
            name,
            ininame,
            RemapType_REMAP_NORMAL,
            verticaloffset,
            primaryoffset,
            0,
            0,
            0,
            is_nominal,
            true,
            true,
            true,
            false,
            false,
            is_theater,
            false,
            true,
            true,
            8,
            SpeedType_SPEED_FOOT,
            horizontaloffset,
        );
"""


def fail(message: str) -> None:
    raise SystemExit("patch_idata_output: " + message)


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


def restore_init_heap(text: str) -> str:
    def replace(match):
        return ALLOC_BLOCK % match.group(1)

    text, count = INIT_RE.subn(replace, text)
    if count != len(HEAP_NAMES):
        fail("Init_Heap's new-expression count changed (%d)" % count)
    for name in HEAP_NAMES:
        if ('c"%s".as_ptr()' % name) not in text:
            fail("the table lost the shipped name %s" % name)
    return text


def restore_casts(text: str) -> str:
    needle = "ObjectTypeClass::Graphic_Name(&raw const (*uclass))"
    if text.count(needle) != 2:
        fail("the One_Time Graphic_Name calls moved")
    text = text.replace(
        needle, "ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast())")

    needle = "AbstractTypeClass::Name(this)"
    if text.count(needle) != 5:
        fail("the Name base calls moved (%d)" % text.count(needle))
    text = text.replace(needle, "AbstractTypeClass::Name(this.cast())")

    needle = "TechnoTypeClass::Full_Name((this).cast_const())"
    if text.count(needle) != 1:
        fail("the Full_Name base call moved")
    text = text.replace(needle, "TechnoTypeClass::Full_Name(this as *const TechnoTypeClass)")

    needle = "TechnoTypeClass::Read_INI(this, ini)"
    if text.count(needle) != 1:
        fail("the Read_INI base call moved")
    text = text.replace(needle, "TechnoTypeClass::Read_INI(this.cast(), ini)")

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


def fix_sprintf(text: str) -> str:
    needle = """Box::new([(unsafe {
                                ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast())
                            })
                            .into()]),"""
    if text.count(needle) != 1:
        fail("the One_Time sprintf argument moved (%d)" % text.count(needle))
    replacement = """Box::new([CrtArg::Str(unsafe {
                                ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast())
                            })]),"""
    return text.replace(needle, replacement)


def assert_shape(text: str) -> None:
    for name, value in (("INFANTRY_NONE", -1), ("INFANTRY_E1", 0),
                        ("INFANTRY_DOG", 10), ("INFANTRY_CHAN", 23),
                        ("INFANTRY_COUNT", 24), ("INFANTRY_FIRST", 0)):
        if "pub const InfantryType_%s: InfantryType = %d;" % (name, value) not in text:
            fail("InfantryType_%s is not the shipped value" % name)
    if "pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 14;" not in text:
        fail("RTTI_INFANTRYTYPE is not the shipped value")
    if "pub const SpeedType_SPEED_FOOT: SpeedType = 0;" not in text:
        fail("SPEED_FOOT is not the shipped value")
    if "pub const RemapType_REMAP_NORMAL: RemapType = 1;" not in text:
        fail("REMAP_NORMAL is not the shipped value")
    if "pub const PipEnum_PIP_FULL: PipEnum = 1;" not in text:
        fail("PIP_FULL is not the shipped value")
    if "pub const PipEnum_PIP_ENGINEER: PipEnum = 5;" not in text:
        fail("PIP_ENGINEER is not the shipped value")
    if "pub const PipEnum_PIP_CIVILIAN: PipEnum = 6;" not in text:
        fail("PIP_CIVILIAN is not the shipped value")
    if "pub const PipEnum_PIP_COMMANDO: PipEnum = 7;" not in text:
        fail("PIP_COMMANDO is not the shipped value")
    if "pub const DoType_DO_COUNT: DoType = 21;" not in text:
        fail("DO_COUNT is not the shipped value")
    if "pub const HousesType_HOUSE_USSR: HousesType = 2;" not in text:
        fail("HOUSE_USSR is not the shipped value")
    if "pub const HousesType_HOUSE_GOOD: HousesType = 8;" not in text:
        fail("HOUSE_GOOD is not the shipped value")
    if "pub const anon_18_INFANTRY_HEAP_CAPACITY: anon_18 = 32;" not in text:
        fail("INFANTRY_HEAP_CAPACITY is not the shipped value")
    if "pub const anon_18_INFANTRY_HEAP_SLOT: anon_18 = 1024;" not in text:
        fail("INFANTRY_HEAP_SLOT is not the shipped value")

    if text.count("InfantryTypeClass::construct(") != len(HEAP_NAMES):
        fail("the table is not the twenty-four shipped constructions")
    if text.count("Box::leak") != len(HEAP_NAMES) + 2:
        fail("Init_Heap's new-expression count changed")

    if text.count("_makepath_5(") != 3:
        fail("One_Time does not make both shipped names")
    if text.count("MFCD::Retrieve(") != 2:
        fail("One_Time lost the shipped mixfile branches")
    if "MapClass::operator_index(" not in text:
        fail("Create_And_Place lost the Map lookup")
    if "CellClass::Closest_Free_Spot(" not in text:
        fail("Create_And_Place lost Closest_Free_Spot")
    if "Cell_Coord_4(" not in text:
        fail("Create_And_Place lost Cell_Coord")
    if text.count("CCINIClass::Get_Bool(") != 4:
        fail("Read_INI lost a shipped override")
    if "TechnoTypeClass::Read_INI(" not in text:
        fail("Read_INI lost the base call")
    if "(*width) = 14;" not in text or "(*height) = 20;" not in text:
        fail("Dimensions is not the shipped WIN32 branch")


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
    text = restore_init_heap(text)
    text = restore_casts(text)
    text = fix_sprintf(text)
    text = drop_default(text, "TechnoTypeClass")
    text = drop_default(text, "InfantryTypeClass")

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
    print("patch_idata_output: base flattened, %d heap allocations restored"
          % len(HEAP_NAMES))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
