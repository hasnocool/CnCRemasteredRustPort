#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/TEAM.CPP (TeamClass, TD team AI).
Hoists base fields (Abstract->Object->Mission->Techno->Foot->derived,
TechnoType->derived types; TeamClass already flattened over
AbstractClass), restores base construct calls + dropped ~TeamClass,
defines globals/heaps/target registry (TD TARGET: u16, kind<<12) and
out-of-line stub methods (Distance/As_Target/As_Techno/Target_Legal/
As_Pointer/TeamHeap/Delete_This/Random_Pick).
Usage: patch_team_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def fail(m):
    print(f"patch_team_td: {m}", file=sys.stderr)
    raise SystemExit(1)


BASE = {
    "ObjectClass": "AbstractClass",
    "MissionClass": "ObjectClass",
    "TechnoClass": "MissionClass",
    "FootClass": "TechnoClass",
    "InfantryClass": "FootClass",
    "UnitClass": "FootClass",
    "AircraftClass": "FootClass",
    "BuildingClass": "TechnoClass",
    "InfantryTypeClass": "TechnoTypeClass",
    "UnitTypeClass": "TechnoTypeClass",
    "AircraftTypeClass": "TechnoTypeClass",
    "BuildingTypeClass": "TechnoTypeClass",
}


def struct_fields(text, name):
    m = re.search(r"pub struct " + re.escape(name) + r" \{([^}]*)\}", text, re.S)
    if not m:
        fail(f"struct {name} missing")
    out = []
    for line in m.group(1).splitlines():
        s = line.strip()
        if ":" in s and not s.startswith("//") and not s.startswith("fn"):
            out.append(s)
    return out


def chain(name):
    out = []
    cur = BASE.get(name)
    while cur:
        out.append(cur)
        cur = BASE.get(cur)
    out.reverse()
    return out


def main():
    src, dst = sys.argv[1], sys.argv[2]
    text = Path(src).read_text()
    for n in ["pub struct TeamClass {", "pub struct FootClass {", "Teams_27", "Waypoint_21", "CNC_Record_24"]:
        if n not in text:
            fail(f"missing marker {n}")
    # --- hoist base fields (TeamClass already flattened in TD output) ---
    own = {}
    for name in list(BASE) + list(set(BASE.values())):
        if name not in own:
            own[name] = struct_fields(text, name)
    for name in BASE:
        flat = []
        seen = set()
        for anc in chain(name):
            for f in own.get(anc, []):
                fn = f.split(":")[0].replace("pub ", "").strip()
                if fn in seen:
                    f = f.replace(fn + ":", fn + "_" + anc + ":", 1)
                    fn = fn + "_" + anc
                seen.add(fn)
                flat.append(f)
        for f in own.get(name, []):
            fn = f.split(":")[0].replace("pub ", "").strip()
            if fn in seen:
                f = f.replace(fn + ":", fn + "_" + name + ":", 1)
                fn = fn + "_" + name
            seen.add(fn)
            flat.append(f)
        body = "\n".join("    " + f for f in flat)
        new_block = "pub struct %s {\n%s\n}" % (name, body)
        text, n = re.subn(r"pub struct " + re.escape(name) + r" \{[^}]*\}", new_block.replace("\\", "\\\\"), text, count=1)
        if n != 1:
            fail(f"could not rewrite struct {name}")
    # --- derived-to-base casts ---
    for base in ("AbstractClass", "ObjectClass", "MissionClass", "TechnoClass", "FootClass"):
        text = re.sub(r"%s::([A-Za-z0-9_]+)\(\s*&raw const \(\*([A-Za-z0-9_]+)\)" % base,
                      lambda m, b=base: "%s::%s(&raw const (*(%s as *const %s))" % (b, m.group(1), m.group(2), b), text)
        text = re.sub(r"%s::([A-Za-z0-9_]+)\(\s*&raw mut \(\*([A-Za-z0-9_]+)\)" % base,
                      lambda m, b=base: "%s::%s(&raw mut (*(%s as *mut %s))" % (b, m.group(1), m.group(2), b), text)
        text = re.sub(r"%s::([A-Za-z0-9_]+)\(this([,)])" % base,
                      lambda m, b=base: "%s::%s(this as *mut %s%s" % (b, m.group(1), b, m.group(2)), text)
    # Recruit Add casts (derived -> FootClass*)
    text = text.replace("TeamClass::Add(this, infantry,", "TeamClass::Add(this, (infantry as *mut FootClass),")
    text = text.replace("TeamClass::Add(this, unit,", "TeamClass::Add(this, (unit as *mut FootClass),")
    # Class pointer comparisons in Recruit (infantry/unit Class -> TechnoTypeClass*)
    text = text.replace("(((*infantry).Class)", "((((*infantry).Class) as *const TechnoTypeClass)")
    text = text.replace("(((*unit).Class)", "((((*unit).Class) as *const TechnoTypeClass)")
    # AbstractClass::What_Am_I on dereferenced Member pointer
    text = text.replace("AbstractClass::What_Am_I(&raw const (*(*this).Member))",
                        "AbstractClass::What_Am_I(&raw const (*((*this).Member as *const AbstractClass)))")
    # operator_new Set_Active arg
    text = text.replace("AbstractClass::Set_Active(&raw mut (*(ptr as *mut TeamClass)))",
                        "AbstractClass::Set_Active(&raw mut (*(ptr as *mut AbstractClass)))")
    # --- base construct calls inserted at top of derived constructs ---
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
        if not m:
            fail(f"{cls}::{ctor} site missing")
        at = m.end()
        text = text[:at] + "\n        " + call + text[at:]
    leaf = [
        ("InfantryClass", "FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_INFANTRY, id);"),
        ("UnitClass", "FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_UNIT, id);"),
        ("AircraftClass", "FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_AIRCRAFT, id);"),
        ("BuildingClass", "TechnoClass::construct_2(this as *mut TechnoClass, RTTIType_RTTI_BUILDING, id);"),
    ]
    for cls, call in leaf:
        pat = re.compile(r"(impl " + cls + r" \{.*?pub unsafe fn construct\(this: \*mut Self, mut id: i32\) \{)", re.S)
        m = pat.search(text)
        if not m:
            fail(f"{cls}::construct site missing")
        at = m.end()
        text = text[:at] + "\n        " + call + text[at:]
    # TeamClass main ctor -> AbstractClass default base (RTTI_NONE, ID 0; shipped TD ctor chain)
    pat = re.compile(r"(impl TeamClass \{.*?pub unsafe fn construct_1\([^)]*\) \{)", re.S)
    m = pat.search(text)
    if not m:
        fail("TeamClass::construct_1 site missing")
    at = m.end()
    text = text[:at] + "\n        (*this).RTTI = RTTIType_RTTI_NONE; (*this).ID = 0; (*this).RTTIPad = 0;" + text[at:]
    # AbstractClass ctor leaves IsActive (operator_new Set_Active wins)
    if text.count("(&raw mut (*this).IsActive).write(0_u32);") != 2:
        fail("IsActive write count != 2")
    text = text.replace("(&raw mut (*this).IsActive).write(0_u32);\n", "")
    # pub-ify TeamClass private methods
    text, n_priv = re.subn(r"\nunsafe fn ", "\npub unsafe fn ", text)
    if n_priv < 3:
        fail(f"private method pub-ify count {n_priv}")
    # Map_26 is Boxed: deref Box at raw-ptr sites
    text = re.sub(r"&raw const \(\s*\*\s*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Map_26\s*,?\s*\)\s*\)",
                  r"&raw const (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26))", text)
    text = re.sub(r"&raw mut \(\s*\*\s*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Map_26\s*,?\s*\)\s*\)",
                  r"&raw mut (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26))", text)
    # Init VTable capture: shipped unaligned read at sizeof(AbstractClass)-4;
    # spell as read_unaligned (Rust debug alignment checks would abort).
    vtable_old = """        (*VTable_34_get_mut()) =
            (*(((ptr as *mut c_char)
                .offset((::std::mem::size_of::<AbstractClass>()) as isize)
                .offset(-((4) as isize))) as *mut *mut c_void)
                .offset((0) as isize));"""
    vtable_new = """        (*VTable_34_get_mut()) = unsafe {
            ((ptr as *mut u8).add(::std::mem::size_of::<AbstractClass>() - 4) as *const *mut c_void).read_unaligned()
        };"""
    if vtable_old not in text:
        fail("VTable capture site missing")
    text = text.replace(vtable_old, vtable_new, 1)
    # pub-ify TeamClass private fields
    for _f in ("IsAltered", "IsMoving", "IsNextMission", "Suspended", "CurrentMission", "TimeOut", "Member", "Quantity", "SaveLoadPadding"):
        text = text.replace("    " + _f + ":", "    pub " + _f + ":", 1)
    text = text.rstrip() + '''
// ---- globals, heaps, target registry, stub out-of-line methods (patch-restored) ----
pub static mut Frame_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut ScenarioInit_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Waypoint_21: std::cell::LazyCell<[i16; 28]> = std::cell::LazyCell::new(|| [0; 28]);
pub static mut CNC_Rec_22: std::cell::LazyCell<[CNCRec; 512]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_RecN_23: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Map_26: std::cell::LazyCell<Box<MapClass>> = std::cell::LazyCell::new(|| Box::new(unsafe { std::mem::zeroed() }));
pub static mut Teams_27: std::cell::LazyCell<TeamHeap> = std::cell::LazyCell::new(|| TeamHeap { Active: [false; 64] });
pub static mut TeamTypes_28: std::cell::LazyCell<TeamTypeHeap> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_29: std::cell::LazyCell<CNCList_BuildingClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_30: std::cell::LazyCell<CNCList_InfantryClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_31: std::cell::LazyCell<CNCList_UnitClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Houses_40: std::cell::LazyCell<[HouseClass; 10]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_TeamPool_46: std::cell::LazyCell<[TeamClass; 64]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_TargetReg_47: std::cell::LazyCell<Box<[*mut ObjectClass; 131072]>> = std::cell::LazyCell::new(|| Box::new([std::ptr::null_mut(); 131072]));
pub static mut CNC_GameActive_48: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
impl TeamHeap {
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_46);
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
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_46);
        let mut n = -1;
        for i in 0..64 { if (*this).Active[i] { n += 1; if n == index { return &raw mut pool[i]; } } }
        std::ptr::null_mut()
    }
    pub unsafe fn ID(this: *const Self, p: *const TeamClass) -> i32 {
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_46);
        for i in 0..64 { if &raw const pool[i] == p { return i as i32; } }
        -1
    }
}
pub unsafe fn CNC_Register_41(mut obj: *mut ObjectClass) {
    if obj.is_null() { return; }
    let kind = CNC_KindOf_0((*obj).RTTI) as usize;
    let id = (*obj).ID;
    if kind < 32 && id >= 0 && id < 4096 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TargetReg_47))[kind * 4096 + id as usize] = obj;
    }
}
pub unsafe fn CNC_FindTarget_42(mut target: u16) -> *mut ObjectClass {
    let kind = Target_Kind_4(target) as usize;
    let id = Target_Value_3(target);
    if kind >= 32 || id < 0 || id >= 4096 { return std::ptr::null_mut(); }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TargetReg_47))[kind * 4096 + id as usize]
}
pub unsafe fn As_Techno_38(mut target: u16, mut check_active: bool) -> *mut TechnoClass {
    let obj = CNC_FindTarget_42(target);
    if obj.is_null() { return std::ptr::null_mut(); }
    if check_active && (*obj).IsActive == 0 { return std::ptr::null_mut(); }
    obj as *mut TechnoClass
}
pub unsafe fn Target_Legal_35(mut target: u16) -> bool {
    if target == 0 { return false; }
    if Is_Target_Cell_5(target) { return true; }
    let obj = CNC_FindTarget_42(target);
    if !obj.is_null() { return (*obj).IsActive != 0; }
    true
}
pub unsafe fn As_Coord_43(mut target: u16) -> u32 {
    if !Target_Legal_35(target) { return 0; }
    if Is_Target_Cell_5(target) { return Cell_Coord_13(Target_Value_3(target) as i16); }
    let obj = CNC_FindTarget_42(target);
    if !obj.is_null() { return ObjectClass::Target_Coord(&raw const (*(obj as *const ObjectClass))); }
    0
}
pub unsafe fn As_Cell_39(mut target: u16) -> i16 { Coord_Cell_14(As_Coord_43(target)) }
pub unsafe fn As_Target_36(mut cell: i16) -> u16 { Build_Target_2(KindType_KIND_CELL as i32, cell as i32) }
pub unsafe fn As_Target_45(mut coord: u32) -> u16 { Build_Target_2(KindType_KIND_CELL as i32, Coord_Cell_14(coord) as i32) }
pub unsafe fn Random_Pick_37(mut _low: i32, mut _high: i32) -> i32 { _low }
pub unsafe fn sqrt_16(mut x: f64) -> f64 { x.sqrt() }
impl HouseClass {
    pub unsafe fn As_Pointer(mut h: HousesType) -> *mut HouseClass {
        if (h as i32) < 0 || (h as i32) >= 10 { return std::ptr::null_mut(); }
        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_40))[(h as i32) as usize]
    }
}
impl AbstractClass {
    pub unsafe fn Delete_This(this: *mut Self) {
        TeamClass::destruct(this as *mut TeamClass);
        TeamClass::operator_delete(this as *mut c_void);
    }
}
impl ObjectClass {
    pub unsafe fn Distance_5(this: *const Self, mut target: u16) -> i32 {
        Distance_15((*this).Coord, As_Coord_43(target))
    }
    pub unsafe fn Distance_6(this: *const Self, mut coord: u32) -> i32 {
        Distance_15((*this).Coord, coord)
    }
    pub unsafe fn Distance_7(this: *const Self, mut cell: i16) -> i32 {
        Distance_15((*this).Coord, Cell_Coord_13(cell))
    }
    pub unsafe fn Distance_8(this: *const Self, obj: *const AbstractClass) -> i32 {
        Distance_15((*this).Coord, ObjectClass::Target_Coord(obj as *const ObjectClass))
    }
}
impl TeamClass {
    /// Shipped ~TeamClass (TD TEAM.CPP:154), dropped by cpp2rust.
    /// The ID<0 guard deviates from the shipped unchecked index (the
    /// harness registers every type before creating a team).
    pub unsafe fn destruct(this: *mut Self) {
        let game_active = *std::cell::LazyCell::force_mut(&mut *&raw mut CNC_GameActive_48);
        if game_active && !((*this).Class).is_null() {
            let id = TeamTypeHeap::ID(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_28)), (*this).Class);
            if id >= 0 {
                let n = (*Number_32_get_mut())[id as usize];
                (*Number_32_get_mut())[id as usize] = n.wrapping_sub(1);
            }
            while !((*this).Member).is_null() {
                let m = (*this).Member;
                TeamClass::Remove(this, m, -1);
            }
            if (*(*this).Class).IsTransient != 0 && id >= 0 && (*Number_32_get_mut())[id as usize] == 0 {
                // shipped: delete (TeamTypeClass*)Class; Rust: leak (no free)
            }
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn construct_default(this: *mut Self) {
        (*this).IsPrebuilt = 1; (*this).IsReinforcable = 1;
        (*this).RecruitPriority = 7; (*this).House = HousesType_HOUSE_NONE;
    }
}
impl TechnoTypeClass {
    pub unsafe fn construct_default(this: *mut Self) { (*this).Primary = WeaponType_WEAPON_NONE; }
}
impl HouseTypeClass {
    pub unsafe fn construct_default(this: *mut Self) { (*this).House = HousesType_HOUSE_NONE; }
}
'''
    # --- packed TEAM.H bitfield word guards --------------------------------
    # The normalize --bitfields pass (manifest from prepare_team_td.py)
    # lowered TEAM.H's ten `unsigned Is...:1` TeamClass flags
    # (IsForcedActive..Suspended) into one `pub Bits: u32` word with
    # get_/set_ accessors. The translator would otherwise give each flag
    # its own u32, inflating TeamClass by 36 bytes and shifting every
    # following field off its shipped offset. Assert the packed shape so
    # a manifest or pass regression fails here rather than as a mis-sized
    # team record.
    team_fields = struct_fields(text, "TeamClass")
    if "pub Bits: u32," not in team_fields:
        fail("TeamClass does not carry the packed Bits word")
    for decl in team_fields:
        for flag in ("IsForcedActive", "IsHasBeen", "IsFullStrength",
                     "IsUnderStrength", "IsReforming", "IsLagging",
                     "IsAltered", "IsMoving", "IsNextMission", "Suspended"):
            if re.match(r"(?:pub )?" + flag + r"\s*:", decl):
                fail("TeamClass still declares %s unpacked" % flag)
    for acc in ("get_IsForcedActive", "set_IsForcedActive",
                "get_IsHasBeen", "set_IsHasBeen",
                "get_IsFullStrength", "set_IsFullStrength",
                "get_IsUnderStrength", "set_IsUnderStrength",
                "get_IsReforming", "set_IsReforming",
                "get_IsLagging", "set_IsLagging",
                "get_IsAltered", "set_IsAltered",
                "get_IsMoving", "set_IsMoving",
                "get_IsNextMission", "set_IsNextMission",
                "get_Suspended", "set_Suspended"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % acc, text):
            fail("the bitfield accessor %s is missing" % acc)
    if re.search(r"\.(?:IsForcedActive|IsHasBeen|IsFullStrength|"
                 r"IsUnderStrength|IsReforming|IsLagging|IsAltered|"
                 r"IsMoving|IsNextMission|Suspended)\b", text):
        fail("an unpacked TEAM.H bitfield access survived")
    Path(dst).write_text(text)


if __name__ == "__main__":
    main()
