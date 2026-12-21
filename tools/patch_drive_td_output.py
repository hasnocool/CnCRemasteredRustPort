#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Tiberian Dawn ``DriveClass`` translation.

Asserts the generated shape, then:
1. restores the base-class field prefixes the translator dropped from
   derived structs (the Radio/Mission/Object chain plus Techno's
   Flasher/Stage/Cargo/Door/Crew bases), as in `patch_techno_td_output.py`;
2. defines the object-model globals the bodies reach (Map, PlayerPtr,
   Options, Special, type tables, ...) as suffixed `LazyCell` statics;
3. restores the `TechnoClass(house)` base initialiser in the normal
   constructor and adds the shipped default constructor/destructor the
   normaliser drops;
4. spells the derived-to-base pointer casts the shipped hierarchy implies;
5. publishes the `FootClass` methods for the wrapper.

Usage: patch_drive_td_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

BASE = {
    "ObjectClass": "AbstractClass",
    "MissionClass": "ObjectClass",
    "RadioClass": "MissionClass",
    "TechnoClass": "RadioClass",
    "FootClass": "TechnoClass",
    "DriveClass": "FootClass",
    "TurretClass": "DriveClass",
    "TarComClass": "TurretClass",
    "UnitClass": "TarComClass",
    "InfantryClass": "FootClass",
    "AircraftClass": "FootClass",
    "BuildingClass": "TechnoClass",
    "AnimClass": "ObjectClass",
    "BulletClass": "ObjectClass",
    "SmudgeClass": "ObjectClass",
    "TeamClass": "AbstractClass",
    "ObjectTypeClass": "AbstractTypeClass",
    "TechnoTypeClass": "ObjectTypeClass",
    "BuildingTypeClass": "TechnoTypeClass",
    "UnitTypeClass": "TechnoTypeClass",
    "InfantryTypeClass": "TechnoTypeClass",
    "AircraftTypeClass": "TechnoTypeClass",
    "BulletTypeClass": "ObjectTypeClass",
    "OverlayTypeClass": "ObjectTypeClass",
    "SmudgeTypeClass": "ObjectTypeClass",
    "MapClass": "SidebarClass",
    "TeamTypeClass": "AbstractTypeClass",
}

TECHNO_EXTRA_BASES = ("FlasherClass", "StageClass", "CargoClass",
                      "DoorClass", "CrewClass")

RAFT = r'''
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// Defined here so the shipped bodies keep their spelling; `lib.rs` drives
// them through the accessors, and the C++ harness drives its own
// definitions from `cpp/extracted/drive_td/drivestub.cpp`.
// ---------------------------------------------------------------------------

macro_rules! switch {
    ($e:expr) => {
        {
            'switch: loop {
                $e;
                break 'switch;
            }
        }
    };
}

pub static mut Frame_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_51: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut Map_54: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_56: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Special_57: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scenario_58: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Ground_62: std::cell::LazyCell<[GroundType; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_126: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_127: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_128: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_129: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_130: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_132: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
'''

DRIVE_DEFAULT = """
    // The shipped `DriveClass(void)` (DRIVE.CPP): Class(0), SimLeptonX(0),
    // SimLeptonY(0) over the implicitly default-constructed FootClass base;
    // the normaliser drops the default constructor.
    pub unsafe fn construct(this: *mut Self) {
        FootClass::construct(this as *mut FootClass);
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).SimLeptonX).write(0_i16);
        (&raw mut (*this).SimLeptonY).write(0_i16);
        (&raw mut (*this).Tiberium).write(0_u8);
        (&raw mut (*this).IsHarvesting).write(0_u32);
        (&raw mut (*this).IsReturning).write(0_u32);
        (&raw mut (*this).IsTurretLockedDown).write(0_u32);
        (&raw mut (*this).IsOnShortTrack).write(0_u32);
        (&raw mut (*this).SpeedAccum).write(0_u8);
        (&raw mut (*this).TrackNumber).write((0 as c_char));
        (&raw mut (*this).TrackIndex).write((0 as c_char));
    }
    // The shipped `~DriveClass` is empty (DRIVE.H); the implicit base
    // destructor still runs, as in the shipped tree.
    pub unsafe fn destroy(this: *mut Self) {
        FootClass::destroy(this as *mut FootClass);
    }
"""


def fail(msg):
    raise SystemExit("patch_drive_td_output: " + msg)


def struct_fields(text, name):
    m = re.search(r"pub struct " + re.escape(name) + r" \{([^}]*)\}", text, re.S)
    if not m:
        fail("struct %s not found" % name)
    fields = []
    for line in m.group(1).splitlines():
        line = line.strip()
        if re.match(r"(pub )?[A-Za-z_]\w*\s*:", line):
            fields.append(line)
    return fields


def chain(name):
    base = BASE.get(name)
    if base is None:
        return []
    out = chain(base)
    out.append(base)
    if name == "TechnoClass":
        out.extend(TECHNO_EXTRA_BASES)
    return out


def main():
    if len(sys.argv) != 3:
        fail("usage: patch_drive_td_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct DriveClass {", "DriveClass struct missing"),
            ("pub struct FootClass {", "FootClass struct missing"),
            ("pub struct TechnoClass {", "TechnoClass struct missing"),
            ("HousesType_HOUSE_COUNT: HousesType = 10", "HOUSE_COUNT is not 10"),
            ("StructType_STRUCT_COUNT: StructType = 65", "STRUCT_COUNT is not 65"),
            ("pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType)",
             "DriveClass normal constructor missing"),
            ("pub Class:", "DriveClass Class missing"),
            ("Map_54", "Map global missing")):
        if needle not in text:
            fail(why)

    # --- restore dropped base-class prefixes ---
    own = {}
    for name in list(BASE) + list(BASE.values()) + list(TECHNO_EXTRA_BASES):
        if name not in own:
            try:
                own[name] = struct_fields(text, name)
            except SystemExit:
                own[name] = []
    for name in BASE:
        if not own.get(name) and name not in ("FootClass", "TechnoClass"):
            continue
        flat = []
        seen = set()
        for anc in chain(name):
            for f in own.get(anc, []):
                fname = f.split(":")[0].replace("pub ", "").strip()
                if fname in seen:
                    f = f.replace(fname + ":", fname + "_" + anc + ":", 1)
                    fname = fname + "_" + anc
                seen.add(fname)
                flat.append(f)
        for f in own[name]:
            fname = f.split(":")[0].replace("pub ", "").strip()
            if fname in seen:
                f = f.replace(fname + ":", fname + "_" + name + ":", 1)
                fname = fname + "_" + name
            seen.add(fname)
            flat.append(f)
        if name in ("FootClass", "DriveClass"):
            flat = [("pub " + f if f.startswith(("HeadToCoord:", "SpeedAccum:", "TrackNumber:", "TrackIndex:")) else f) for f in flat]
        body = "\n".join("    " + f for f in flat)
        new_block = "pub struct %s {\n%s\n}" % (name, body)
        text, n = re.subn(r"pub struct " + re.escape(name) + r" \{[^}]*\}",
                          new_block.replace("\\", "\\\\"), text, count=1)
        if n != 1:
            fail("could not rewrite struct %s" % name)

    def sub(pat, repl, flags=0, why="", required=False):
        nonlocal text
        text, n = re.subn(pat, repl, text, flags=flags)
        if n == 0 and required:
            fail("pattern not found: " + (why or pat[:60]))
        return n

    # --- constructors ---
    anchor = "pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {"
    if anchor not in text:
        fail("DriveClass construct_1 anchor missing")
    text = text.replace(anchor,
                        anchor + "\n        FootClass::construct_1(this as *mut FootClass, house);", 1)
    # insert default ctor + dtor right after construct_1: anchor at to_UnitType
    head_anchor = "pub unsafe fn to_UnitType(this: *const Self) -> UnitType {"
    if head_anchor not in text:
        fail("to_UnitType anchor missing")
    text = text.replace(head_anchor, DRIVE_DEFAULT + head_anchor, 1)

    # --- generic derived-to-base casts (techno_td precedent) ---
    sub(r"ObjectClass::Class_Of\(this\)",
        "ObjectClass::Class_Of(this as *const ObjectClass)")
    sub(r"MissionClass::Assign_Mission\(this,",
        "MissionClass::Assign_Mission(this as *mut MissionClass,")
    sub(r"let _object: \*mut ObjectClass = this;",
        "let _object: *mut ObjectClass = (this as *mut ObjectClass);")
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\(this\)\.cast_const\(\),",
        lambda m: "%s::%s((this).cast_const() as *const %s," % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(this,",
        lambda m: "%s::%s(this as *mut %s," % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(this\)",
        lambda m: "%s::%s(this as *mut %s)" % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\(this\)\.cast_const\(\)\)",
        lambda m: "%s::%s((this).cast_const() as *const %s)" % (m.group(1), m.group(2), m.group(1)))
    sub(r"AbstractClass::What_Am_I\(\s*&raw const \(\*([A-Za-z_]\w*)\)\)",
        lambda m: "AbstractClass::What_Am_I(&raw const (*(%s as *const AbstractClass)))" % m.group(1))
    sub(r"AbstractClass::What_Am_I\(\(self as \*const DriveClass\)\)",
        "AbstractClass::What_Am_I((self as *const DriveClass) as *const AbstractClass)")
    for base in ("AbstractClass", "ObjectClass", "MissionClass", "RadioClass",
                 "CrewClass", "FootClass", "TechnoClass"):
        sub(r"(%s::[A-Za-z_][A-Za-z0-9_]*)\(\s*&raw const \(\*([A-Za-z_]\w*)\)" % base,
            lambda m, b=base: "%s(&raw const (*(%s as *const %s))" % (m.group(1), m.group(2), b))
        sub(r"(%s::[A-Za-z_][A-Za-z0-9_]*)\(\s*&raw mut \(\*([A-Za-z_]\w*)\)" % base,
            lambda m, b=base: "%s(&raw mut (*(%s as *mut %s))" % (m.group(1), m.group(2), b))

    # self casts through the flattened FootClass pointer
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*mut DriveClass\)",
        lambda m: "%s::%s(((&raw mut *self) as *mut %s)" % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*const DriveClass\)",
        lambda m: "%s::%s(((&raw const *self) as *const %s)" % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*mut DriveClass\),",
        lambda m: "%s::%s(((&raw mut *self) as *mut %s)," % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*const DriveClass\),",
        lambda m: "%s::%s(((&raw const *self) as *const %s)," % (m.group(1), m.group(2), m.group(1)))
    # Map Pick_Up/Place_Down object argument is `this` as ObjectClass*
    sub(r"MapClass::(Pick_Up|Place_Down)\((.*?)(\(self as \*mut DriveClass\))",
        lambda m: "MapClass::%s(%s((&raw mut *self) as *mut ObjectClass)" % (m.group(1), m.group(2)), flags=re.S)
    # Is_Ally_4 object arguments
    sub(r"(HouseClass::Is_Ally_4\(\s*&raw const \(\*\(self\.House\)\.cast_const\(\)\),\s*)(source|techno)",
        lambda m: "%s(%s as *const ObjectClass)" % (m.group(1), m.group(2)))
    # In_Range_40 source argument
    sub(r"(TechnoClass::In_Range_40\([^,]+,\s*)(source)",
        lambda m: "%s(%s as *const ObjectClass)" % (m.group(1), m.group(2)), flags=re.S)
    # Contact_With_Whom results read as ObjectClass*/AbstractClass*
    sub(r"&raw const \(\*\(unsafe \{\s*RadioClass::Contact_With_Whom\((.*?)\)\s*\}\)\)",
        lambda m: "&raw const (*(unsafe { RadioClass::Contact_With_Whom(%s) } as *mut ObjectClass))" % m.group(1), flags=re.S)
    sub(r"AbstractClass::What_Am_I\(\s*&raw const \(\*\(unsafe \{\s*RadioClass::Contact_With_Whom\((.*?)\)\s*\} as \*mut ObjectClass\)\)",
        lambda m: "AbstractClass::What_Am_I(&raw const (*(unsafe { RadioClass::Contact_With_Whom(%s) } as *const AbstractClass))" % m.group(1), flags=re.S)
    sub(r"let _object: \*const AbstractClass = \(unsafe \{\s*RadioClass::Contact_With_Whom\((.*?)\)\s*\}\)",
        lambda m: "let _object: *const AbstractClass = (unsafe { RadioClass::Contact_With_Whom(%s) } as *const AbstractClass)" % m.group(1), flags=re.S)
    sub(r"(RadioMessageType_RADIO_DOCKING,\s*)(contact,)",
        lambda m: "%s(contact as *mut RadioClass)" % m.group(1))

    # Class_Of() field reads through the derived type classes
    sub(r"\(\*\(unsafe \{ ObjectClass::Class_Of\(\(\(self as \*mut FootClass\) as \*mut ObjectClass\)\) \}\)\)\.Type",
        "(*(unsafe { ObjectClass::Class_Of(((self as *mut DriveClass) as *mut ObjectClass)) } as *const InfantryTypeClass)).Type")
    sub(r"ObjectClass::Class_Of\(&raw const \(\*\(techno as \*const ObjectClass\)\)\)",
        "(ObjectClass::Class_Of(&raw const (*(techno as *const ObjectClass))) as *const TechnoTypeClass)")
    sub(r"\(\*\(unsafe \{ ObjectClass::Class_Of\(\(\(self as \*const FootClass\) as \*const ObjectClass\)\) \}\)\)(\s*)\.IsCivilian",
        lambda m: "(*(unsafe { ObjectClass::Class_Of(((self as *const DriveClass) as *const ObjectClass)) } as *const InfantryTypeClass)).IsCivilian")
    # HeadToCoord default writes
    sub(r"\(Default::default\(\) as u32\)", "(0_u32)")
    # free-function recorder routing to the crate root
    sub(r"\b(Target_Legal_38|As_Techno_46|As_Coord_61|As_Cell_58|As_Building_64|As_Target_39|Speak_40|Speak_50|Speak_51|IRandom_55|Sound_Effect_52|Dir_Facing_139|Direction_141|Distance_68|Get_Mouse_X_42|Get_Mouse_Y_43)\(",
        r"crate::\1(")

    # --- publish DriveClass methods ---
    start = text.index("impl DriveClass {")
    end = text.index("\nimpl ", start + 1)
    block = text[start:end]
    block2 = re.sub(r"\n(    |)unsafe fn ", r"\npub unsafe fn ", block)
    block2 = block2.replace("\nunsafe fn ", "\npub unsafe fn ")
    block2 = block2.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);",
                            "(&raw mut (*this).SaveLoadPadding_FootClass).write([0_u8; 16]);")
    block2 = re.sub(r"\n(    |)unsafe fn construct_1", r"\npub unsafe fn construct_1", block2)
    text = text[:start] + block2 + text[end:]

    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass")

    sub(r"self\.Owner\(\)",
        "ObjectClass::Owner(((self as *const FootClass) as *const ObjectClass))")
    sub(r"ObjectClass::Class_Of\(\(\(self as \*mut FootClass\) as \*const ObjectClass\)\)\.Type",
        "(*(ObjectClass::Class_Of(((self as *mut DriveClass) as *const ObjectClass)) as *const BuildingTypeClass)).Type")
    sub(r"ObjectClass::Class_Of\(this as \*const ObjectClass\)",
        "ObjectClass::Class_Of(this as *const ObjectClass)")

    sub(r"pub unsafe fn Debug_Dump\(&self, mono: \*mut MonoClass\) \{",
        "#[allow(unconditional_panic)]\npub unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {")

    sub(r"return &\(\*self\.Class\);",
        "return self.Class as *const ObjectTypeClass;")
    sub(r"return \(\*\(unsafe \{ ObjectClass::Class_Of\(this as \*const ObjectClass\) \}\)\)\.Type;",
        "return (*(unsafe { ObjectClass::Class_Of(this as *const ObjectClass) } as *const OverlayTypeClass)).Type;")
    sub(r"(RadioClass::Contact_With_Whom\(.*?\))\s*\n?\s*!= \(self as \*mut DriveClass\)",
        lambda m: "%s != ((&raw mut *self) as *mut TechnoClass)" % m.group(1), flags=re.S)
    sub(r"\b(Target_Legal_52|As_Techno_53|As_Cell_63|As_Building_61|As_Target_159|Bound_158|Cardinal_To_Fixed_65|Dir_Facing_68|Distance_160|Facing_Dir_162|Fixed_To_Cardinal_64|Sound_Effect_161|Sound_Effect_59)\(",
        r"crate::\1(")

    # Qualified-base calls the translator de-qualified into recursion.
    sub(r"\(unsafe \{ self\.Approach_Target\(\) \}\);",
        "(unsafe { FootClass::Approach_Target((&raw mut *self) as *mut FootClass) });")
    sub(r"\(unsafe \{ self\.Per_Cell_Process\(center\) \}\);\n    \}",
        "(unsafe { FootClass::Per_Cell_Process((&raw mut *self) as *mut FootClass, center) });\n    }")
    sub(r"\(unsafe \{ self\.Assign_Destination\(target\) \}\)",
        "(unsafe { FootClass::Assign_Destination((&raw mut *self) as *mut FootClass, target) })")
    sub(r"\(\*\(this as \*mut UnitClass\)\)\.Class", "(*this).Class")
    sub(r"\(\*\(this as \*const UnitClass\)\)\.Class", "(*this).Class")

    sub(r"(HouseClass::Is_Ally_4\(\s*&raw const \(\*\(\(\*this\)\.House\)\.cast_const\(\)\),\s*)(blockage,)",
        lambda m: "%s(blockage as *const ObjectClass)" % m.group(1))
    sub(r"(CellClass::Goodie_Check\()(.*?)(\bthis,)",
        lambda m: "%s%s(this as *mut FootClass)," % (m.group(1), m.group(2)), flags=re.S)
    sub(r"(ObjectClass::Center_Coord\(.*?)\} as \*mut ObjectClass\)",
        lambda m: "%s})" % m.group(1), flags=re.S)
    sub(r"\(Default::default\(\) as c_char\)", "(0 as c_char)")
    sub(r"(ObjectClass::Record_The_Kill\(.*?)(\(self as \*mut DriveClass\))",
        lambda m: "%s((self as *mut DriveClass) as *mut TechnoClass)" % m.group(1), flags=re.S)

    sub(r"(RadioMessageType_RADIO_HELLO,\s*)(b,)",
        lambda m: "%s(b as *mut RadioClass)" % m.group(1))

    # --- raft globals after the first line ---
    first_nl = text.index("\n")
    text = text[:first_nl + 1] + RAFT + text[first_nl + 1:]

    for bad in ("libc::", "libcc2rs"):
        if bad in text:
            fail("stray %s route remains" % bad)
    if text.count("{") != text.count("}"):
        fail("braces do not balance")


    # --- packed bitfield words: duplicate ancestor accessors onto derived
    # structs, rewrite remaining unpacked accesses, then guard. See
    # tools/bf_patch_helpers.py (shared with the other derived-class TUs).
    import bf_patch_helpers as _bfh
    _manifest = json.loads(
        (Path(__file__).resolve().parent.parent
         / "cpp/extracted/drive_td/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(
        text, _manifest, BASE, fail,
        extra_ancestors={"TechnoClass": list(TECHNO_EXTRA_BASES)})
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_drive_td_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
