#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Tiberian Dawn ``FootClass`` translation.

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

Usage: patch_foot_td_output.py IN.rs OUT.rs
"""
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
// definitions from `cpp/extracted/foot_td/footstub.cpp`.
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
pub static mut SpecialFlag_30: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut MPlayerBlitz_31: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerBases_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut OutList_33: std::cell::LazyCell<FootOutList> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_35: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AllowVoice_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut PlayerPtr_44: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut GameToPlay_45: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut Weapons_47: std::cell::LazyCell<[WeaponTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_48: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_49: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Teams_63: std::cell::LazyCell<DynamicVectorClass_TeamClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_121: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_122: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_123: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_124: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_125: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_127: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });

'''

FOOT_DEFAULT = '''
    // The shipped `FootClass(void)` (FOOT.CPP): Speed(0) plus the body
    // writes; the normaliser drops the default constructor.
    pub unsafe fn construct(this: *mut Self) {
        TechnoClass::construct(this as *mut TechnoClass);
        (*this).set_IsInitiated(0);
        (*this).set_IsNewNavCom(0);
        (*this).set_IsPlanningToLook(0);
        (*this).set_IsDeploying(0);
        (*this).set_IsFiring(0);
        (*this).set_IsRotating(0);
        (*this).set_IsDriving(0);
        (*this).set_IsUnloading(0);
        (&raw mut (*this).Speed).write(0_u8);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).SuspendedNavCom).write(0_u16);
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).Group).write(0_u8);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Path).write([(0 as c_char); 9]);
        TCountDownTimerClass::construct(&raw mut (*this).PathDelay, 0_i32);
        (&raw mut (*this).TryTryAgain).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).BaseAttackTimer, 0_i32);
        (&raw mut (*this).HeadToCoord).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
        (*this).set_IsDriving(0);
        (*this).set_IsInitiated(0);
        (*this).set_IsPlanningToLook(0);
        (*this).set_IsDeploying(0);
        (*this).set_IsNewNavCom(0);
        (*this).set_IsFiring(0);
        (*this).set_IsRotating(0);
        (*this).set_IsUnloading(0);
        (*this).NavCom = (0_u16);
        (*this).SuspendedNavCom = (0_u16);
        (*this).Path[(0) as usize] = FacingType_FACING_NONE;
        (*this).HeadToCoord = 0_u32;
        (*this).Member = std::ptr::null_mut();
        (*this).Team = std::ptr::null_mut();
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 0_i32);
            (*this).PathDelay = _arg0;
        });
        (*this).TryTryAgain = (anon_34_PATH_RETRY as i32);
        if !((*this).House).is_null() {
            (*(*this).House).CurUnits.postfix_inc();
        }
        (*this).Group = (-1_i32 as u8);
    }
    // The shipped `~FootClass` (FOOT.CPP): decrement the house unit count
    // while the game is active.
    pub unsafe fn destroy(this: *mut Self) {
        if crate::rec_game_active() && !((*this).House).is_null() {
            (*(*this).House).CurUnits.postfix_dec();
        }
    }
'''


def fail(msg):
    raise SystemExit("patch_foot_td_output: " + msg)


def struct_block(text, name):
    m = re.search(r"pub struct " + re.escape(name) + r" \{([^}]*)\}", text, re.S)
    if not m:
        fail("struct %s not found" % name)
    return m.group(0)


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
        fail("usage: patch_foot_td_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct FootClass {", "FootClass struct missing"),
            ("pub struct TechnoClass {", "TechnoClass struct missing"),
            ("HousesType_HOUSE_COUNT: HousesType = 10", "HOUSE_COUNT is not 10"),
            ("StructType_STRUCT_COUNT: StructType = 65", "STRUCT_COUNT is not 65"),
            ("pub unsafe fn construct_1(this: *mut Self, mut house: HousesType)",
             "FootClass normal constructor missing"),
            ("pub Speed:", "FootClass Speed missing"),
            ("Map_35", "Map global missing")):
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
        if name == "FootClass":
            flat = [("pub " + f if f.startswith("HeadToCoord:") else f) for f in flat]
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
    anchor = "pub unsafe fn construct_1(this: *mut Self, mut house: HousesType) {"
    if anchor not in text:
        fail("FootClass construct_1 anchor missing")
    text = text.replace(anchor,
                        anchor + "\n        TechnoClass::construct_1(this as *mut TechnoClass, house);", 1)
    text = text.replace(anchor + "\n        TechnoClass::construct_1(this as *mut TechnoClass, house);",
                        anchor + "\n        TechnoClass::construct_1(this as *mut TechnoClass, house);", 1)
    # insert default ctor + dtor right after construct_1 closes: anchor at Head_To_Coord
    head_anchor = "pub unsafe fn Head_To_Coord(this: *const Self) -> u32 {"
    if head_anchor not in text:
        fail("Head_To_Coord anchor missing")
    text = text.replace(head_anchor, FOOT_DEFAULT + head_anchor, 1)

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
    sub(r"AbstractClass::What_Am_I\(\(self as \*const FootClass\)\)",
        "AbstractClass::What_Am_I((self as *const FootClass) as *const AbstractClass)")
    for base in ("AbstractClass", "ObjectClass", "MissionClass", "RadioClass",
                 "CrewClass", "FootClass", "TechnoClass"):
        sub(r"(%s::[A-Za-z_][A-Za-z0-9_]*)\(\s*&raw const \(\*([A-Za-z_]\w*)\)" % base,
            lambda m, b=base: "%s(&raw const (*(%s as *const %s))" % (m.group(1), m.group(2), b))
        sub(r"(%s::[A-Za-z_][A-Za-z0-9_]*)\(\s*&raw mut \(\*([A-Za-z_]\w*)\)" % base,
            lambda m, b=base: "%s(&raw mut (*(%s as *mut %s))" % (m.group(1), m.group(2), b))

    # self casts through the flattened FootClass pointer
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*mut FootClass\)",
        lambda m: "%s::%s(((self as *mut FootClass) as *mut %s)" % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*const FootClass\)",
        lambda m: "%s::%s(((self as *const FootClass) as *const %s)" % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*mut FootClass\),",
        lambda m: "%s::%s(((self as *mut FootClass) as *mut %s)," % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*const FootClass\),",
        lambda m: "%s::%s(((self as *const FootClass) as *const %s)," % (m.group(1), m.group(2), m.group(1)))
    # Map Pick_Up/Place_Down object argument is `this` as ObjectClass*
    sub(r"MapClass::(Pick_Up|Place_Down)\((.*?)(\(self as \*mut FootClass\))",
        lambda m: "MapClass::%s(%s((self as *mut FootClass) as *mut ObjectClass)" % (m.group(1), m.group(2)), flags=re.S)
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
        "(*(unsafe { ObjectClass::Class_Of(((self as *mut FootClass) as *mut ObjectClass)) } as *const InfantryTypeClass)).Type")
    sub(r"ObjectClass::Class_Of\(&raw const \(\*\(techno as \*const ObjectClass\)\)\)",
        "(ObjectClass::Class_Of(&raw const (*(techno as *const ObjectClass))) as *const TechnoTypeClass)")
    sub(r"\(\*\(unsafe \{ ObjectClass::Class_Of\(\(\(self as \*const FootClass\) as \*const ObjectClass\)\) \}\)\)(\s*)\.IsCivilian",
        lambda m: "(*(unsafe { ObjectClass::Class_Of(((self as *const FootClass) as *const ObjectClass)) } as *const InfantryTypeClass)).IsCivilian")
    # HeadToCoord default writes
    sub(r"\(Default::default\(\) as u32\)", "(0_u32)")
    # free-function recorder routing to the crate root
    sub(r"\b(Target_Legal_38|As_Techno_46|As_Coord_61|As_Cell_58|As_Building_64|As_Target_39|Speak_40|Speak_50|Speak_51|IRandom_55|Sound_Effect_52|Dir_Facing_139|Direction_141|Distance_68|Get_Mouse_X_42|Get_Mouse_Y_43)\(",
        r"crate::\1(")

    # --- publish FootClass methods ---
    # Every `impl FootClass` block (the methods impl the bitfields pass's
    # accessor impl precedes it, so publish all of them, not just the
    # first).
    _spans = [(m.start(), m.end()) for m in
              re.finditer(r"impl FootClass \{", text)]
    for _s, _se in reversed(_spans):
        _end = text.find("\nimpl ", _se)
        if _end < 0:
            _end = len(text)
        _block = text[_s:_end]
        _block2 = re.sub(r"\n(    |)unsafe fn ", r"\npub unsafe fn ", _block)
        _block2 = _block2.replace("\nunsafe fn ", "\npub unsafe fn ")
        _block2 = _block2.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);",
                                "(&raw mut (*this).SaveLoadPadding_FootClass).write([0_u8; 16]);")
        _block2 = re.sub(r"\n(    |)unsafe fn construct_1", r"\npub unsafe fn construct_1", _block2)
        text = text[:_s] + _block2 + text[_end:]

    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass")

    sub(r"self\.Owner\(\)",
        "ObjectClass::Owner(((self as *const FootClass) as *const ObjectClass))")
    sub(r"ObjectClass::Class_Of\(\(\(self as \*mut FootClass\) as \*const ObjectClass\)\)\.Type",
        "(*(ObjectClass::Class_Of(((self as *mut FootClass) as *const ObjectClass)) as *const BuildingTypeClass)).Type")
    sub(r"ObjectClass::Class_Of\(this as \*const ObjectClass\)",
        "ObjectClass::Class_Of(this as *const ObjectClass)")

    sub(r"pub unsafe fn Debug_Dump\(&self, mono: \*mut MonoClass\) \{",
        "#[allow(unconditional_panic)]\npub unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {")

    # --- raft globals after the first line ---
    first_nl = text.index("\n")
    text = text[:first_nl + 1] + RAFT + text[first_nl + 1:]

    for bad in ("libc::", "libcc2rs"):
        if bad in text:
            fail("stray %s route remains" % bad)
    if text.count("{") != text.count("}"):
        fail("braces do not balance")

    # --- packed FOOT.H/ABSTRACT.H bitfield word guards -----------------------
    # The normalize --bitfields pass (manifest from prepare_foot_td.py)
    # lowered FootClass's eight `unsigned Is...:1` members into one
    # `pub Bits: u32` word and AbstractClass's two flags into
    # `Bits_IsActive`, with get_/set_ accessors on each. The base-field
    # restore above copies both words into every flattened derived struct.
    for _cls in ("FootClass", "DriveClass", "TurretClass", "UnitClass",
                 "InfantryClass", "AircraftClass"):
        _body = struct_block(text, _cls)
        if _body.count("pub Bits: u32,") != 1:
            fail("packed Bits word missing for %s" % _cls)
        if _body.count("pub Bits_IsActive: u32,") != 1:
            fail("packed Bits_IsActive word missing for %s" % _cls)
    if struct_block(text, "AbstractClass").count("pub Bits_IsActive: u32,") != 1:
        fail("packed Bits_IsActive word missing for AbstractClass")
    for _acc in ("get_IsInitiated", "set_IsInitiated",
                 "get_IsUnloading", "set_IsUnloading",
                 "get_IsActive", "set_IsActive",
                 "get_IsRecentlyCreated", "set_IsRecentlyCreated"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % _acc, text):
            fail("bitfield accessor %s is missing" % _acc)
    if re.search(r"\.(?:%s)\b" % "|".join((
            "IsInitiated", "IsNewNavCom", "IsPlanningToLook", "IsDeploying",
            "IsFiring", "IsRotating", "IsDriving", "IsUnloading",
            "IsActive", "IsRecentlyCreated")), text):
        fail("an unpacked FOOT.H/ABSTRACT.H bitfield access survived the pass")

    Path(sys.argv[2]).write_text(text)
    print("patch_foot_td_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
