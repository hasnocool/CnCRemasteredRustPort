#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Red Alert ``DriveClass`` translation.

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

Usage: patch_drive_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

BASE = {
    "ObjectClass": "AbstractClass",
    "StageClass": "ObjectClass",
    "MissionClass": "StageClass",
    "CargoClass": "MissionClass",
    "FlasherClass": "CargoClass",
    "DoorClass": "FlasherClass",
    "RadioClass": "DoorClass",
    "TechnoClass": "RadioClass",
    "FootClass": "TechnoClass",
    "DriveClass": "FootClass",
    "TurretClass": "DriveClass",
    "TarComClass": "TurretClass",
    "UnitClass": "TarComClass",
    "InfantryClass": "FootClass",
    "AircraftClass": "FootClass",
    "VesselClass": "FootClass",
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
    "VesselTypeClass": "TechnoTypeClass",
    "BulletTypeClass": "ObjectTypeClass",
    "OverlayTypeClass": "ObjectTypeClass",
    "SmudgeTypeClass": "ObjectTypeClass",
    "TeamTypeClass": "AbstractTypeClass",
    "RadarClass": "SidebarClass",
    "MapClass": "RadarClass",
}

TECHNO_EXTRA_BASES = ()

RAFT = r'''
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// Defined here so the shipped bodies keep their spelling; `lib.rs` drives
// them through the accessors, and the C++ harness drives its own
// definitions from `cpp/extracted/foot/footstub.cpp`.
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

pub static mut AllowVoice_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Frame_53: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OutList_72: std::cell::LazyCell<FootOutList> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_74: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Ground_210: std::cell::LazyCell<[GroundType; 9]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
impl fixed {
    pub unsafe fn construct_4(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        if denominator == 0 {
            (*this).Data.Raw = 0;
        } else {
            (*this).Data.Raw = (((numerator as i64) * ((*PRECISION_16_get_mut()) as i64)) / (denominator as i64)) as u32;
        }
    }
}
impl FootClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32, mut house: HousesType) {
        TechnoClass::construct_2(this as *mut TechnoClass, rtti, id, house);
        (*this).Speed = 0;
        fixed::construct_1(&raw mut (*this).SpeedBias, 1);
        (*this).XFormOffset = 0x80000000u32 as i32;
        (*this).YFormOffset = 0x80000000u32 as i32;
        (*this).NavCom = 0;
        (*this).SuspendedNavCom = 0;
        (*this).Group = 255;
        (*this).PathThreshhold = MoveType_MOVE_CLOAK;
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).PathDelay, 0);
        (*this).TryTryAgain = 10;
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).BaseAttackTimer, 0);
        (*this).FormationSpeed = SpeedType_SPEED_FOOT;
        (*this).FormationMaxSpeed = MPHType_MPH_IMMOBILE;
        (*this).HeadToCoord = 0;
        (*this).Path[0] = FacingType_FACING_NONE;
        for _i in 0..10 {
            (*this).NavQueue[_i] = 0;
        }
    }
    pub unsafe fn Optimize_Moves(_this: *mut Self, _path: *mut PathType, _threshhold: MoveType) -> i32 {
        0
    }
}
impl DriveClass {
    pub unsafe fn destroy(_this: *mut Self) {}
}
impl FacingClass {
    pub unsafe fn Rotation_Adjust(_this: *mut Self, _rate: i32) -> i32 {
        0
    }
}
impl TechnoClass {
    pub unsafe fn Is_In_Same_Zone(_this: *const Self, _cell: i16) -> bool {
        false
    }
}

pub static mut PlayerPtr_83: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut MissionControl_96: std::cell::LazyCell<[MissionControlEntry; 64]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Rule_132: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_88: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut SpecialFlag_92: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut ScenarioInit_93: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MapTriggerID_104: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub struct DynamicVectorClass<T> {
    pub Items: [T; 1024],
    pub ActiveCount: i32,
}
pub type DynamicVectorClass_TriggerClass_ptr_ = DynamicVectorClass<*mut TriggerClass>;
pub static mut MapTriggers_105: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_179: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_180: std::cell::LazyCell<[BuildingTypeClass; 87]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_181: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_182: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_183: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_185: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
'''




def fail(msg):
    raise SystemExit("patch_drive_output: " + msg)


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
        fail("usage: patch_drive_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct FootClass {", "FootClass struct missing"),
            ("pub struct TechnoClass {", "TechnoClass struct missing"),
            ("HousesType_HOUSE_COUNT: HousesType = 20", "HOUSE_COUNT is not 20"),
            ("StructType_STRUCT_COUNT: StructType = 87", "STRUCT_COUNT is not 87"),
            ("pub unsafe fn construct_2(", "FootClass normal constructor missing"),
            ("pub Speed:", "FootClass Speed missing"),
            ("Map_74", "Map global missing"),
            ("pub struct DriveClass {", "DriveClass struct missing")):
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
    anchor2 = "pub unsafe fn construct_2(\n        this: *mut Self,\n        mut rtti: RTTIType,\n        mut id: i32,\n        mut house: HousesType,\n    ) {"
    if anchor2 not in text:
        fail("FootClass construct_2 anchor missing")
    text = text.replace(anchor2, anchor2 + "\n        TechnoClass::construct_2(this as *mut TechnoClass, rtti, id, house);", 1)
    anchor1 = "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {"
    if anchor1 not in text:
        fail("FootClass construct_1 anchor missing")
    text = text.replace(anchor1, anchor1 + "\n        TechnoClass::construct_1(this as *mut TechnoClass, x);", 1)

    # --- DriveClass ctor: restore FootClass base initialiser ---
    _di = text.index("impl DriveClass {")
    _da = "pub unsafe fn construct_2(\n        this: *mut Self,\n        mut rtti: RTTIType,\n        mut id: i32,\n        mut house: HousesType,\n    ) {"
    _dp = text.index(_da, _di)
    text = text[:_dp] + _da + "\n        FootClass::construct_2(this as *mut FootClass, rtti, id, house);" + text[_dp+len(_da):]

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
    # Normalize inserts the bitfield accessor impl right after the
    # struct, so the methods live in a LATER `impl FootClass` block:
    # publish every block (the foot_td trap).
    _spans = []
    _pos = 0
    while True:
        try:
            _s0 = text.index("impl FootClass {", _pos)
        except ValueError:
            break
        _e0 = text.index("\nimpl ", _s0 + 1) if "\nimpl " in text[_s0 + 1:] else len(text)
        _spans.append((_s0, _e0))
        _pos = _e0
    for _s0, _e0 in reversed(_spans):
        block = text[_s0:_e0]
        block2 = re.sub(r"\n(    |)unsafe fn ", r"\npub unsafe fn ", block)
        block2 = block2.replace("\nunsafe fn ", "\npub unsafe fn ")
        block2 = block2.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);",
                                "(&raw mut (*this).SaveLoadPadding_FootClass).write([0_u8; 16]);")
        block2 = re.sub(r"\n(    |)unsafe fn construct_1", r"\npub unsafe fn construct_1", block2)
        text = text[:_s0] + block2 + text[_e0:]

    # --- publish DriveClass methods (every impl block; see above) ---
    _spans = []
    _pos = 0
    while True:
        try:
            _s0 = text.index("impl DriveClass {", _pos)
        except ValueError:
            break
        _e0 = text.index("\nimpl ", _s0 + 1) if "\nimpl " in text[_s0 + 1:] else len(text)
        _spans.append((_s0, _e0))
        _pos = _e0
    for _s0, _e0 in reversed(_spans):
        _dblock = re.sub(r"\n(    |)unsafe fn ", r"\npub unsafe fn ", text[_s0:_e0])
        _dblock = _dblock.replace("\nunsafe fn ", "\npub unsafe fn ")
        text = text[:_s0] + _dblock + text[_e0:]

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

    sub(r"\(self\.Speed\) = \(speed as u8\);", "(self.Speed) = (speed as i32);")
    sub(r"\(\(obj\) != \(this\)\)", "((obj) != (this as *mut ObjectClass))")
    sub(r"CrewClass::construct_1\(&raw mut \(\*\(this as \*mut CrewClass\)\)\.Crew, x\);",
        "CrewClass::construct_1(&raw mut (*this).Crew, x);")
    sub(r"CrewClass::Made_A_Kill\(&raw mut \(\*\(this as \*mut CrewClass\)\)\.Crew\)",
        "CrewClass::Made_A_Kill(&raw mut (*this).Crew)")
    sub(r"#\[repr\(C\)\]\n\npub struct fixed",
        "#[repr(C)]\n#[derive(Copy, Clone)]\npub struct fixed")
    # Per-class SaveLoadPadding writes target the class's own (renamed) field.
    for _cls in list(BASE):
        _anc = chain(_cls)
        if not any(any(f.split(":")[0].replace("pub ", "").strip() == "SaveLoadPadding" for f in own.get(a, [])) for a in _anc):
            continue
        _impl = "impl %s {" % _cls
        if _impl not in text:
            continue
        _spans = []
        _pos = 0
        while True:
            try:
                _s0 = text.index(_impl, _pos)
            except ValueError:
                break
            _e0 = text.index("\nimpl ", _s0 + 10) if "\nimpl " in text[_s0 + 10:] else len(text)
            _spans.append((_s0, _e0))
            _pos = _e0
        for _s0, _e0 in reversed(_spans):
            _block = text[_s0:_e0].replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);",
                                          "(&raw mut (*this).SaveLoadPadding_%s).write([0_u8; 16]);" % _cls)
            text = text[:_s0] + _block + text[_e0:]
    sub(r"(?<![\w:])(As_Building_104|As_Cell_105|As_Target_103|Dir_Facing_99|Facing_Dir_213|Sim_Random_Pick_92|Sound_Effect_212|Sound_Effect_93|Target_Legal_97)\(",
        r"crate::\1(")

    # Default impls for restored classes: zeroed bodies (the translator's
    # field lists predate the restore).
    for _cls in list(BASE):
        text = re.sub(r"impl Default for %s \{\n    fn default\(\) -> Self \{\n        unsafe \{\n            %s \{.*?\n            \}\n        \}\n    \}\n\}" % (_cls, _cls),
                   "impl Default for %s {\n    fn default() -> Self { unsafe { std::mem::zeroed() } }\n}" % _cls, text, flags=re.S)
    sub(r"pub unsafe fn Greatest_Threat\(&self, mut method: ThreatType\)",
        "pub unsafe fn Greatest_Threat(&mut self, mut method: ThreatType)")
    sub(r"let _object: \*mut ObjectClass = \(self as \*mut FootClass\);",
        "let _object: *mut ObjectClass = ((self as *mut FootClass) as *mut ObjectClass);")
    sub(r"(HouseClass::Is_Ally_5\(.*?)(\(self as \*mut FootClass\))",
        lambda m: "%s((&raw mut *self) as *const FootClass)" % m.group(1), flags=re.S)

    sub(r"(TechnoClass::In_Range_60\(.*?)(source, primary, true)",
        lambda m: "%s(source as *const ObjectClass), primary, true" % m.group(1), flags=re.S)

    # HOUSE.H HouseControl.MaxUnit: the stub closure drops it (foot bodies
    # never reach it), but the harness drives it via
    # cnc_foot_house_set_max_unit, so restore the shipped field.
    sub(r"(pub struct HouseClass_HouseControl \{\n    pub TechLevel: i32,\n)",
        r"\1    pub MaxUnit: u32,\n", required=False,
        why="HouseClass_HouseControl TechLevel anchor missing")
    # Sell_Back's shipped `delete this`: the translator lowers it to a
    # Box::from_raw drop of the inner FootClass pointer, but the wrapper
    # owns the Box<Foot> allocation (and the harness inspects/destroys the
    # object after the call, as on the TD side where Delete_This is a
    # recorder). Elide the free; the wrapper's destroy owns it.
    sub(r"\n            \{\n                let mut __p = \(self as \*mut FootClass\);\n                if !__p\.is_null\(\) \{\n                    ::std::mem::drop\(Box::from_raw\(__p\)\)\n                \}\n            \};",
        "", required=False, why="Sell_Back delete-this block missing")

    # DriveClass self casts to base classes
    for base in ("AbstractClass", "ObjectClass", "MissionClass", "RadioClass",
                 "CrewClass", "FootClass", "TechnoClass", "DoorClass", "StageClass", "FlasherClass", "CargoClass"):
        sub(r"(%s::[A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*mut DriveClass\)" % base,
            lambda m, b=base: "%s(((self as *mut DriveClass) as *mut %s)" % (m.group(1), b))
        sub(r"(%s::[A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*const DriveClass\)" % base,
            lambda m, b=base: "%s(((self as *const DriveClass) as *const %s)" % (m.group(1), b))
    # inherited FootClass method calls on DriveClass self/this
    for meth in ("Mark", "Set_Speed", "Start_Driver"):
        sub(r"self\.%s\(" % meth, "FootClass::%s(&mut *((&raw mut *self) as *mut FootClass), " % meth)
        sub(r"\(\*this\)\.%s\(" % meth, "FootClass::%s(&mut *(this as *mut FootClass), " % meth)
    sub(r"self\.Can_Enter_Cell\(", "FootClass::Can_Enter_Cell(&*((&raw const *self) as *const FootClass), ")
    sub(r"\(\*this\)\.Can_Enter_Cell\(", "FootClass::Can_Enter_Cell(&*(this as *const FootClass), ")
    sub(r"self\.Override_Mission\(", "MissionClass::Override_Mission((&raw mut *self) as *mut MissionClass, ")
    sub(r"\(\*this\)\.Override_Mission\(", "MissionClass::Override_Mission(this as *mut MissionClass, ")
    sub(r"\(\s*\*\s*this\s*\)\s*\.\s*Override_Mission\s*\(", "MissionClass::Override_Mission(this as *mut MissionClass, ")
    sub(r"(TechnoClass::Mark\()(&raw mut \(\*\(self as \*mut FootClass\)\))",
        r"\1((\2) as *mut TechnoClass)")

    # Is_Ally blockage argument is a FootClass in the shipped call
    sub(r"(HouseClass::Is_Ally_5\([^)]*?)(\(blockage\)\.cast_const\(\))",
        lambda m: "%s((blockage).cast_const() as *const FootClass)" % m.group(1), flags=re.S)
    # Goodie_Check this argument
    sub(r"(CellClass::Goodie_Check\([^,]*,\s*)this(,|\))",
        lambda m: "%s(this as *mut FootClass)%s" % (m.group(1), m.group(2)))
    # Contact_With_Whom / Transmit_Message building argument casts
    sub(r"Contact_With_Whom\(\(\(self as \*mut DriveClass\) as \*mut RadioClass\)\) \}?\) != \(b\)",
        "Contact_With_Whom(((self as *mut DriveClass) as *mut RadioClass)) }) != (b as *mut TechnoClass)")
    sub(r"(RadioClass::Transmit_Message_16\([^)]*?)(\bb,)",
        lambda m: "%s(b as *mut RadioClass,)" % m.group(1), flags=re.S)

    sub(r"\(blockage\)\.cast_const\(\)", "((blockage).cast_const() as *const FootClass)")
    sub(r"(CellClass::Goodie_Check(?:[^()]|\([^()]*\))*?)\bthis,", lambda m: "%s(this as *mut FootClass)," % m.group(1), flags=re.S)
    sub(r"(RadioClass::Transmit_Message_16(?:[^()]|\([^()]*\))*?)\bb,", lambda m: "%s(b as *mut RadioClass)," % m.group(1), flags=re.S)

    sub(r"(\n\s*)this,(\n\s*false,\n\s*\))", r"\1(this as *mut FootClass),\2")
    sub(r"\(Default::default\(\) as i32\)", "(0 as i32)")
    sub(r"(RadioClass::Transmit_Message_16\(\(\(self as \*mut DriveClass\) as \*mut RadioClass\),\n\s*RadioMessageType_RADIO_HELLO,\n\s*)b,", r"\1(b as *mut RadioClass),")
    sub(r"Contact_With_Whom\(\(\(self as \*mut DriveClass\) as \*mut RadioClass\)\) \}?\) != \(b\)",
        "Contact_With_Whom(((self as *mut DriveClass) as *mut RadioClass)) }) != (b as *mut TechnoClass)")

    # DriveClass::Stop_Driver tail calls the FootClass base (shipped
    # qualified call), not itself.
    sub(r"return \(unsafe \{ self\.Stop_Driver\(\) \}\);",
        "return (unsafe { FootClass::Stop_Driver(&mut *((&raw mut *self) as *mut FootClass)) });")

    # DriveClass overrides tail-call the FootClass base (shipped qualified
    # calls the translator misresolves to self-calls).
    sub(r"\(unsafe \{ self\.AI\(\) \}\);",
        "(unsafe { FootClass::AI((&raw mut *self) as *mut FootClass) });")
    sub(r"\(unsafe \{ self\.Assign_Destination\(target\) \}\);",
        "(unsafe { FootClass::Assign_Destination((&raw mut *self) as *mut FootClass, target) });")
    sub(r"\(unsafe \{ self\.Per_Cell_Process\(why\) \}\);",
        "(unsafe { FootClass::Per_Cell_Process((&raw mut *self) as *mut FootClass, why) });")
    sub(r"\(unsafe \{ self\.Debug_Dump\(mono\) \}\);",
        "(unsafe { FootClass::Debug_Dump((&raw const *self) as *const FootClass, mono) });")
    # Pinned: TCountDownTimerClass Started/DelayTime are cnc_long (i32)
    # while Frame_53 lowers as i64; cast the two timer reads to i32.
    _frame = "(*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53))"
    _set_old = "(*this).Started = %s;" % _frame
    if text.count(_set_old) != 1:
        fail("TCountDownTimerClass::Set Frame read not found")
    text = text.replace(_set_old, "(*this).Started = ((%s) as i32);" % _frame, 1)
    _time_old = "- (%s - ((*this).Started))" % _frame
    if text.count(_time_old) != 1:
        fail("TCountDownTimerClass::Time Frame read not found")
    text = text.replace(_time_old, "- (((%s) as i32) - ((*this).Started))" % _frame, 1)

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
         / "cpp/extracted/drive/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(text, _manifest, BASE, fail)
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_drive_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
