#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/TEAM.CPP.
Hoists base fields (Abstract->Object->Mission->Techno->Foot->derived,
TechnoType->derived types, TeamClass<-AbstractClass), restores base
construct calls + dropped ~TeamClass, defines globals/heaps/target
registry and out-of-line stub methods (Distance/As_Target/As_Techno/
Target_Legal/As_Pointer/TeamHeap).
Usage: patch_team_output.py IN.rs OUT.rs
"""
import re, sys
from pathlib import Path
def fail(m): print(f"patch_team: {m}", file=sys.stderr); raise SystemExit(1)
BASE = {
    "ObjectClass": "AbstractClass",
    "MissionClass": "ObjectClass",
    "TechnoClass": "MissionClass",
    "FootClass": "TechnoClass",
    "InfantryClass": "FootClass",
    "UnitClass": "FootClass",
    "AircraftClass": "FootClass",
    "VesselClass": "FootClass",
    "BuildingClass": "TechnoClass",
    "TeamClass": "AbstractClass",
    "InfantryTypeClass": "TechnoTypeClass",
    "UnitTypeClass": "TechnoTypeClass",
    "AircraftTypeClass": "TechnoTypeClass",
    "VesselTypeClass": "TechnoTypeClass",
    "BuildingTypeClass": "TechnoTypeClass",
}
def struct_fields(text, name):
    m = re.search(r"pub struct " + re.escape(name) + r" \{([^}]*)\}", text, re.S)
    if not m: fail(f"struct {name} missing")
    out = []
    for line in m.group(1).splitlines():
        s = line.strip()
        if ":" in s and not s.startswith("//") and not s.startswith("fn"): out.append(s)
    return out
def chain(name):
    out = []; cur = BASE.get(name)
    while cur: out.append(cur); cur = BASE.get(cur)
    out.reverse(); return out
def main():
    src, dst = sys.argv[1], sys.argv[2]
    text = Path(src).read_text()
    for n in ["pub struct TeamClass {", "pub struct FootClass {", "Teams_31", "Scen_28", "CNC_Record_21"]:
        if n not in text: fail(f"missing marker {n}")
    # --- hoist base fields ---
    own = {}
    for name in list(BASE) + list(set(BASE.values())):
        if name not in own: own[name] = struct_fields(text, name)
    for name in BASE:
        flat = []; seen = set()
        for anc in chain(name):
            for f in own.get(anc, []):
                fn = f.split(":")[0].replace("pub ", "").strip()
                if fn in seen:
                    f = f.replace(fn + ":", fn + "_" + anc + ":", 1); fn = fn + "_" + anc
                seen.add(fn); flat.append(f)
        for f in own.get(name, []):
            fn = f.split(":")[0].replace("pub ", "").strip()
            if fn in seen:
                f = f.replace(fn + ":", fn + "_" + name + ":", 1); fn = fn + "_" + name
            seen.add(fn); flat.append(f)
        body = "\n".join("    " + f for f in flat)
        new_block = "pub struct %s {\n%s\n}" % (name, body)
        text, n = re.subn(r"pub struct " + re.escape(name) + r" \{[^}]*\}", new_block.replace("\\", "\\\\"), text, count=1)
        if n != 1: fail(f"could not rewrite struct {name}")
    # --- derived-to-base casts for &raw const/mut (*var) and (this) args ---
    for base in ("AbstractClass","ObjectClass","MissionClass","TechnoClass","FootClass"):
        text = re.sub(r"%s::([A-Za-z0-9_]+)\(\s*&raw const \(\*([A-Za-z0-9_]+)\)" % base,
                      lambda m, b=base: "%s::%s(&raw const (*(%s as *const %s))" % (b, m.group(1), m.group(2), b), text)
        text = re.sub(r"%s::([A-Za-z0-9_]+)\(\s*&raw mut \(\*([A-Za-z0-9_]+)\)" % base,
                      lambda m, b=base: "%s::%s(&raw mut (*(%s as *mut %s))" % (b, m.group(1), m.group(2), b), text)
        text = re.sub(r"%s::([A-Za-z0-9_]+)\(this([,)])" % base,
                      lambda m, b=base: "%s::%s(this as *mut %s%s" % (b, m.group(1), b, m.group(2)), text)
    # Distance_10 second arg (trial foot -> AbstractClass const*)
    for var in ("trial_unit", "trial_infantry", "trial_vessel"):
        text = text.replace("ObjectClass::Distance_7(&raw const (*(team_member as *const AbstractClass)), %s)" % var,
                            "ObjectClass::Distance_7(&raw const (*(team_member as *const AbstractClass)), (%s as *const ObjectClass))" % var)
    # bare derived vars in Add/Can_Add calls
    text = text.replace("TeamClass::Add(this, best)", "TeamClass::Add(this, (best as *mut FootClass))")
    for _v in ("infantry", "aircraft", "unit", "vessel"):
        text = re.sub(r"(TeamClass::Can_Add\(\s*\(this\)\.cast_const\(\),\s*)" + _v + r"(,)", r"\g<1>(" + _v + r" as *mut FootClass)\2", text)
    # trial_* Ptr results assigned to *const FootClass
    for _idx in ("unit_index", "infantry_index", "vessel_index"):
        text = text.replace("                                " + _idx + ",\n                            )\n                        });",
                            "                                " + _idx + ",\n                            ) as *const FootClass\n                        });")
    # Distance_10 trial args -> *const AbstractClass
    text = re.sub(r"(ObjectClass::Distance_7\([\s\S]*?\s*)trial_(unit|infantry|vessel)(\s*,?\s*\))",
                  r"\g<1>(trial_\2 as *const AbstractClass)\3", text)
    # AbstractClass::What_Am_I/As_Target on dereferenced Member/leader/cell-object pointers
    text = re.sub(r"(AbstractClass::(?:What_Am_I|As_Target)\(\s*)&raw const \(\*\(unsafe \{(.+?)\}\)\)",
                  r"\1&raw const (*((unsafe {\2}) as *const AbstractClass))", text, flags=re.S)
    # Class pointer comparisons in Recruit (Unit/Vessel)
    text = text.replace("(((*unit).Class)", "((((*unit).Class) as *const TechnoTypeClass)")
    text = text.replace("(((*vessel).Class)", "((((*vessel).Class) as *const TechnoTypeClass)")
    # operator_new Set_Active arg
    text = text.replace("AbstractClass::Set_Active(&raw mut (*(ptr as *mut TeamClass)))",
                        "AbstractClass::Set_Active(&raw mut (*(ptr as *mut AbstractClass)))")
    # --- translator truncation: ((*b).Hous)) == ((*this).House) ---
    text, n_hous = re.subn(r"\(\(\*(\w+)\)\.\w+\)\)\s*([!=]=)\s*\(\(\*this\)\.(\w+)\)",
                           r"((*\1).\3.Ptr) \2 ((*this).\3.Ptr)", text)
    if n_hous == 0: fail("CCPtr truncation pattern missing")
    # --- base construct calls inserted at top of derived constructs ---
    def insert_after(sig_pat, insert, why):
        nonlocal text
        m = re.search(sig_pat, text)
        if not m: fail(f"construct site missing: {why}")
        at = m.end()
        text = text[:at] + "\n        " + insert + text[at:]
    # ObjectClass::construct_2 -> AbstractClass::construct_2(this, rtti, id)
    insert_after(r"pub unsafe fn construct_2\(this: \*mut Self, mut rtti: RTTIType, mut id: i32\) \{\n(?P<body>(?:.*\n)*?)    pub unsafe fn construct_1\(this: \*mut Self, mut x: \*const NoInitClass\) \{\n        \(\&raw mut \(\*this\)\.Coord\)",
                 "AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);", "ObjectClass c2") if False else None
    # Simpler targeted inserts by unique following lines:
    pairs = [
        ("ObjectClass", "construct_2", "AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);"),
        ("MissionClass", "construct_2", "ObjectClass::construct_2(this as *mut ObjectClass, rtti, id);"),
        ("TechnoClass", "construct_2", "MissionClass::construct_2(this as *mut MissionClass, rtti, id);"),
        ("FootClass", "construct_2", "TechnoClass::construct_2(this as *mut TechnoClass, rtti, id);"),
        ("ObjectClass", "construct_1", "AbstractClass::construct_1(this as *mut AbstractClass, x);"),
        ("MissionClass", "construct_1", "ObjectClass::construct_1(this as *mut ObjectClass, x);"),
        ("TechnoClass", "construct_1", "MissionClass::construct_1(this as *mut MissionClass, x);"),
        ("FootClass", "construct_1", "TechnoClass::construct_1(this as *mut TechnoClass, x);"),
    ]
    for cls, ctor, call in pairs:
        pat = re.compile(r"(impl " + cls + r" \{.*?pub unsafe fn " + ctor + r"\([^)]*\) \{)", re.S)
        m = pat.search(text)
        if not m: fail(f"{cls}::{ctor} site missing")
        at = m.end()
        text = text[:at] + "\n        " + call + text[at:]
    # Derived leaf constructs (named `construct`, one id arg)
    leaf = [
        ("InfantryClass", "FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_INFANTRY, id);"),
        ("UnitClass", "FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_UNIT, id);"),
        ("AircraftClass", "FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_AIRCRAFT, id);"),
        ("VesselClass", "FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_VESSEL, id);"),
        ("BuildingClass", "TechnoClass::construct_2(this as *mut TechnoClass, RTTIType_RTTI_BUILDING, id);"),
    ]
    for cls, call in leaf:
        pat = re.compile(r"(impl " + cls + r" \{.*?pub unsafe fn construct\(this: \*mut Self, mut id: i32\) \{)", re.S)
        m = pat.search(text)
        if not m: fail(f"{cls}::construct site missing")
        at = m.end()
        text = text[:at] + "\n        " + call + text[at:]
    # TeamClass constructs -> AbstractClass base
    pat = re.compile(r"(impl TeamClass \{.*?pub unsafe fn construct_2\([^)]*\) \{)", re.S)
    m = pat.search(text)
    if not m: fail("TeamClass::construct_2 site missing")
    at = m.end()
    text = text[:at] + "\n        AbstractClass::construct_2(this as *mut AbstractClass, RTTIType_RTTI_TEAM, TeamHeap::ID(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_31)), this as *const TeamClass));" + text[at:]
    pat = re.compile(r"(impl TeamClass \{.*?pub unsafe fn construct_1\(this: \*mut Self, mut x: \*const NoInitClass\) \{)", re.S)
    m = pat.search(text)
    if not m: fail("TeamClass::construct_1 site missing")
    at = m.end()
    text = text[:at] + "\n        AbstractClass::construct_1(this as *mut AbstractClass, x);" + text[at:]
    # AbstractClass ctor leaves IsActive (operator_new Set_Active wins, shipped semantics)
    if text.count("(&raw mut (*this).IsActive).write(0_u32);") != 2: fail("IsActive write count != 2")
    text = text.replace("(&raw mut (*this).IsActive).write(0_u32);\n", "")
    # pub-ify TeamClass private methods (Calc_Center/Recruit/TMission_* etc. for tests)
    text, n_priv = re.subn(r"\nunsafe fn ", "\npub unsafe fn ", text)
    if n_priv < 10: fail(f"private method pub-ify count {n_priv}")
    # Calc_Center reads MissionList[CurrentMission] with CurrentMission==-1 (shipped UB read);
    # guard it (C++ stub reads out-of-bounds garbage, never HOUND_DOG in our scenarios).
    hound_old = """        if (((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .MissionList[((*this).CurrentMission) as usize]
            .Mission as i32)
            == (TeamMissionType_TMISSION_HOUND_DOG as i32))"""
    hound_new = """        if ((((*this).CurrentMission) >= (0)) && (((*(unsafe { CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .MissionList[((*this).CurrentMission) as usize]
            .Mission as i32)
            == (TeamMissionType_TMISSION_HOUND_DOG as i32)))"""
    if hound_old not in text: fail("hound guard site missing")
    text = text.replace(hound_old, hound_new)
    # Map_26 is Boxed (512KB stack overflow in debug otherwise): deref Box at raw-ptr sites
    text = re.sub(r"&raw const \(\s*\*\s*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Map_26\s*,?\s*\)\s*\)",
                  r"&raw const (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26))", text)
    text = re.sub(r"&raw mut \(\s*\*\s*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Map_26\s*,?\s*\)\s*\)",
                  r"&raw mut (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26))", text)
    # pub-ify TeamClass private fields (lib snapshot/tests access)
    for _f in ("CurrentMission", "TimeOut", "Member", "Quantity", "SaveLoadPadding"):
        text = text.replace("    " + _f + ":", "    pub " + _f + ":", 1)
    # --- delete this sites -> destruct + operator_delete ---
    del_pat = re.compile(r"\{\s*let mut __p = this;\s*if !__p\.is_null\(\) \{\s*::std::mem::drop\(Box::from_raw\(__p\)\)\s*\}\s*\};", re.S)
    n_del = len(del_pat.findall(text))
    if n_del == 0: fail("delete-this sites missing")
    text = del_pat.sub("TeamClass::destruct(this); TeamClass::operator_delete(this as *mut c_void);", text)
    # --- CDTimer/CCPtr Copy derives ---
    text = text.replace("#[derive(Clone)]\npub struct CDTimerClass_FrameTimerClass_", "#[derive(Copy, Clone, Default)]\npub struct CDTimerClass_FrameTimerClass_")
    text = text.rstrip() + '''
// ---- globals, heaps, target registry, stub out-of-line methods (patch-restored) ----
pub static mut Frame_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut ScenarioInit_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Rec_19: std::cell::LazyCell<[CNCRec; 512]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_RecN_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_MissionRecruitable_22: std::cell::LazyCell<[bool; 64]> = std::cell::LazyCell::new(|| [true; 64]);
pub static mut Map_26: std::cell::LazyCell<Box<MapClass>> = std::cell::LazyCell::new(|| Box::new(unsafe { std::mem::zeroed() }));
pub static mut TeamFormData_27: std::cell::LazyCell<[TeamFormDataStruct; 20]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scen_28: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Rule_29: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| RulesClass { StrayDistance: 2, SuspendDelay: 0, PatrolTime: 1, IronCurtainDuration: 0 });
pub static mut Session_30: std::cell::LazyCell<SessionClass> = std::cell::LazyCell::new(|| SessionClass { Type: GameEnum_GAME_NORMAL });
pub static mut Teams_31: std::cell::LazyCell<TeamHeap> = std::cell::LazyCell::new(|| TeamHeap { Active: [false; 64] });
pub static mut Buildings_32: std::cell::LazyCell<CNCList_BuildingClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_33: std::cell::LazyCell<CNCList_InfantryClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_34: std::cell::LazyCell<CNCList_UnitClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_35: std::cell::LazyCell<CNCList_AircraftClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Vessels_36: std::cell::LazyCell<CNCList_VesselClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut LogicTriggers_37: std::cell::LazyCell<CNCList_TriggerClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Houses_38: std::cell::LazyCell<[HouseClass; 20]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_TeamPool_39: std::cell::LazyCell<[TeamClass; 64]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_TargetReg_40: std::cell::LazyCell<Box<[*mut ObjectClass; 32768]>> = std::cell::LazyCell::new(|| Box::new([std::ptr::null_mut(); 32768]));
impl TeamHeap {
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_39);
        for i in 0..64 { if !(*this).Active[i] { (*this).Active[i] = true; return &raw mut pool[i] as *mut c_void; } }
        std::ptr::null_mut()
    }
    pub unsafe fn Free(this: *mut Self, p: *mut TeamClass) -> i32 {
        let id = TeamHeap::ID(this as *const Self, p);
        if id >= 0 { (*this).Active[id as usize] = false; }
        0
    }
    pub unsafe fn Free_All(this: *mut Self) { for i in 0..64 { (*this).Active[i] = false; } }
    pub unsafe fn Count(this: *const Self) -> i32 { let mut n = 0; for i in 0..64 { if (*this).Active[i] { n += 1; } } n }
    pub unsafe fn Ptr(this: *const Self, index: i32) -> *mut TeamClass {
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_39);
        let mut n = -1;
        for i in 0..64 { if (*this).Active[i] { n += 1; if n == index { return &raw mut pool[i]; } } }
        std::ptr::null_mut()
    }
    pub unsafe fn ID(this: *const Self, p: *const TeamClass) -> i32 {
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_39);
        for i in 0..64 { if &raw const pool[i] == p { return i as i32; } }
        -1
    }
}
pub unsafe fn CNC_Register_41(mut obj: *mut ObjectClass) {
    if obj.is_null() { return; }
    let kind = (*obj).RTTI as usize;
    let id = (*obj).ID;
    if kind < 32 && id >= 0 && id < 1024 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TargetReg_40))[kind * 1024 + id as usize] = obj;
    }
}
pub unsafe fn CNC_FindTarget_42(mut target: i32) -> *mut ObjectClass {
    let kind = Target_Kind_3(target) as usize;
    let id = Target_Value_2(target);
    if kind >= 32 || id < 0 || id >= 1024 { return std::ptr::null_mut(); }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TargetReg_40))[kind * 1024 + id as usize]
}
pub unsafe fn As_Techno_46(mut target: i32, mut check_active: bool) -> *mut TechnoClass {
    let obj = CNC_FindTarget_42(target);
    if obj.is_null() { return std::ptr::null_mut(); }
    if check_active && (*obj).IsActive == 0 { return std::ptr::null_mut(); }
    obj as *mut TechnoClass
}
pub unsafe fn Target_Legal_41(mut target: i32) -> bool {
    if target == 0 { return false; }
    if Is_Target_Cell_4(target) { return true; }
    let obj = CNC_FindTarget_42(target);
    if !obj.is_null() { return (*obj).IsActive != 0; }
    true
}
pub unsafe fn As_Coord_43(mut target: i32) -> u32 {
    if !Target_Legal_41(target) { return 0; }
    if Is_Target_Cell_4(target) { return Cell_Coord_12(Target_Value_2(target) as i16); }
    let obj = CNC_FindTarget_42(target);
    if !obj.is_null() { return ObjectClass::Target_Coord(&raw const (*(obj as *const ObjectClass))); }
    0
}
pub unsafe fn As_Cell_42(mut target: i32) -> i16 { Coord_Cell_13(As_Coord_43(target)) }
pub unsafe fn As_Target_38(mut cell: i16) -> i32 { Build_Target_1(RTTIType_RTTI_CELL, cell as i32) }
pub unsafe fn As_Target_45(mut coord: u32) -> i32 { Build_Target_1(RTTIType_RTTI_CELL, Coord_Cell_13(coord) as i32) }
pub unsafe fn Percent_Chance_44(mut _percent: i32) -> bool { false }
pub unsafe fn sqrt_15(mut x: f64) -> f64 { x.sqrt() }
pub unsafe fn Sound_Effect_47(mut _sound: i32, mut _coord: u32) {}
impl HouseClass {
    pub unsafe fn As_Pointer(mut h: HousesType) -> *mut HouseClass {
        if (h as i32) < 0 || (h as i32) >= 20 { return std::ptr::null_mut(); }
        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_38))[(h as i32) as usize]
    }
}
impl AbstractClass {
    pub unsafe fn Distance(this: *const Self, mut target: i32) -> i32 {
        Distance_14(0, As_Coord_43(target))
    }
}
impl ObjectClass {
    pub unsafe fn Distance_5(this: *const Self, mut target: i32) -> i32 {
        Distance_14((*this).Coord, As_Coord_43(target))
    }
    pub unsafe fn Distance_6(this: *const Self, mut coord: u32) -> i32 {
        Distance_14((*this).Coord, coord)
    }
    pub unsafe fn Distance_7(this: *const Self, obj: *const AbstractClass) -> i32 {
        Distance_14((*this).Coord, ObjectClass::Target_Coord(obj as *const ObjectClass))
    }
}
impl TeamClass {
    /// Shipped ~TeamClass (TEAM.CPP:288), dropped by cpp2rust.
    pub unsafe fn destruct(this: *mut Self) {
        let game_active = *std::cell::LazyCell::force_mut(&mut *&raw mut CNC_GameActive_48);
        if game_active && CCPtr_TeamTypeClass_::Is_Valid(&raw const (*this).Class) {
            while !SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member).is_null() {
                let m = SmartPtr_FootClass_::to_pmutFootClass(&raw const (*this).Member);
                TeamClass::Remove(this, m, -1);
            }
            let cls = CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Class);
            (*cls).Number -= 1;
            if CCPtr_TriggerClass_::Is_Valid(&raw const (*this).Trigger) {
                let trig = CCPtr_TriggerClass_::operator_arrow(&raw const (*this).Trigger);
                if (*trig).AttachCount == 0 {
                    // shipped: delete (TriggerClass*)Trigger; Rust: leak (no free)
                }
                CCPtr_TriggerClass_::operator_assign_12(&raw mut (*this).Trigger, std::ptr::null_mut());
            }
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn construct_default(this: *mut Self) {
        (*this).IsActive = 1; (*this).IsPrebuilt = 1; (*this).IsReinforcable = 1;
        (*this).RecruitPriority = 7; (*this).Origin = -1;
        (*this).IniName[0] = 0;
    }
}
impl TechnoTypeClass {
    pub unsafe fn construct_default(this: *mut Self) { (*this).Speed = SpeedType_SPEED_NONE; }
}
impl HouseTypeClass {
    pub unsafe fn construct_default(this: *mut Self) { (*this).House = HousesType_HOUSE_NONE; }
}
pub static mut CNC_GameActive_48: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
'''
    # --- packed TEAM.H bitfield word guards --------------------------------
    # The normalize --bitfields pass (manifest from prepare_team.py)
    # lowered TEAM.H's twelve `unsigned Is...:1` TeamClass flags
    # (IsForcedActive..Suspended, including JustAltered and IsLeaveMap)
    # into one `pub Bits: u32` word with get_/set_ accessors. The
    # translator would otherwise give each flag its own u32, inflating
    # TeamClass by 44 bytes and shifting every following field off its
    # shipped offset. Assert the packed shape so a manifest or pass
    # regression fails here rather than as a mis-sized team record.
    team_fields = struct_fields(text, "TeamClass")
    if "pub Bits: u32," not in team_fields:
        fail("TeamClass does not carry the packed Bits word")
    for decl in team_fields:
        for flag in ("IsForcedActive", "IsHasBeen", "IsFullStrength",
                     "IsUnderStrength", "IsReforming", "IsLagging",
                     "IsAltered", "JustAltered", "IsMoving",
                     "IsNextMission", "IsLeaveMap", "Suspended"):
            if re.match(r"(?:pub )?" + flag + r"\s*:", decl):
                fail("TeamClass still declares %s unpacked" % flag)
    for acc in ("get_IsForcedActive", "set_IsForcedActive",
                "get_IsHasBeen", "set_IsHasBeen",
                "get_IsFullStrength", "set_IsFullStrength",
                "get_IsUnderStrength", "set_IsUnderStrength",
                "get_IsReforming", "set_IsReforming",
                "get_IsLagging", "set_IsLagging",
                "get_IsAltered", "set_IsAltered",
                "get_JustAltered", "set_JustAltered",
                "get_IsMoving", "set_IsMoving",
                "get_IsNextMission", "set_IsNextMission",
                "get_IsLeaveMap", "set_IsLeaveMap",
                "get_Suspended", "set_Suspended"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % acc, text):
            fail("the bitfield accessor %s is missing" % acc)
    if re.search(r"\.(?:IsForcedActive|IsHasBeen|IsFullStrength|"
                 r"IsUnderStrength|IsReforming|IsLagging|IsAltered|"
                 r"JustAltered|IsMoving|IsNextMission|IsLeaveMap|"
                 r"Suspended)\b", text):
        fail("an unpacked TEAM.H bitfield access survived")
    Path(dst).write_text(text)
if __name__ == "__main__":
    main()
