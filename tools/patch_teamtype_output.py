#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/TEAMTYPE.CPP.
Hoists base fields, restores the dropped default ctor + heap operator-new
semantics at the `new TeamTypeClass()` site, defines heaps/globals,
CCINIClass store, strtok/Random_Pick, type-table From_Name/As_Reference.
Usage: patch_teamtype_output.py IN.rs OUT.rs
"""
import re, sys
from pathlib import Path
def fail(m): print(f"patch_teamtype: {m}", file=sys.stderr); raise SystemExit(1)
def struct_body(text, name):
    m = re.search(rf"pub struct {name} \{{", text)
    if not m: fail(f"struct {name} missing")
    b = m.end()-1; d = 0
    for i in range(b, len(text)):
        if text[i]=='{': d+=1
        elif text[i]=='}':
            d-=1
            if d==0: return text[b+1:i]
    fail("unterminated")
def field_lines(body):
    out=[]
    for line in body.splitlines():
        mm=re.match(r"\s*(pub\s+)?(\w+)\s*:", line)
        if mm: out.append((mm.group(2), line.strip().rstrip(",")))
    return out
def main():
    src, dst = sys.argv[1], sys.argv[2]
    text = Path(src).read_text()
    for n in ["pub struct TeamTypeClass", "TeamTypes_19", "TriggerTypes_20", "strtok_27", "Random_Pick_23"]:
        if n not in text: fail(f"missing marker {n}")
    bodies = {n: struct_body(text,n) for n in ["AbstractTypeClass","TechnoTypeClass","TeamTypeClass","InfantryTypeClass","UnitTypeClass","AircraftTypeClass","VesselTypeClass"]}
    fl = {n: field_lines(b) for n,b in bodies.items()}
    hoists = {"TeamTypeClass":["AbstractTypeClass"], "InfantryTypeClass":["TechnoTypeClass"],
              "UnitTypeClass":["TechnoTypeClass"], "AircraftTypeClass":["TechnoTypeClass"],
              "VesselTypeClass":["TechnoTypeClass"]}
    for derived, bases in hoists.items():
        have={n for n,_ in fl[derived]}; adds=[]
        for base in bases:
            for fn,fl_ in fl[base]:
                if fn not in have: adds.append(fl_); have.add(fn)
        marker=f"pub struct {derived} {{"
        at=text.index(marker)+len(marker)
        text=text[:at]+"\n    "+",\n    ".join(adds)+",\n"+text[at:]
    text=text.replace("AbstractTypeClass::Set_Name(this, (name).cast_const())",
                      "AbstractTypeClass::Set_Name(this as *const AbstractTypeClass, (name).cast_const())")
    pat = """let mut __p: *mut TeamTypeClass =
                            Box::leak(Box::new(std::mem::zeroed()));"""
    repl = ("let mut __p: *mut TeamTypeClass = TeamTypeHeap::Allocate(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19))) as *mut TeamTypeClass; "
            "if !__p.is_null() { TeamTypeClass::construct_0(__p); (*__p).IsActive = 1; }")
    if text.count(pat)!=1: fail(f"new sites={text.count(pat)}")
    text=text.replace(pat, repl)
    # Destroy_All_Of delete team -> unregister + free (C++ ~TeamClass unregisters)
    del_old = """                        {
                            let mut __p = team;
                            if !__p.is_null() {
                                
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };"""
    if del_old not in text: fail("Destroy_All_Of delete block missing")
    text=text.replace(del_old, "                        cnc_team_delete(team);")
    text=text.replace("((*(*this).Members[(i) as usize].Class).IniName.as_ptr()).into()",
                      "CrtArg::Str((*(*this).Members[(i) as usize].Class).IniName.as_ptr())")
    text = text.rstrip() + APPEND
    if text.count("{") != text.count("}"): fail("braces unbalanced")
    Path(dst).write_text(text)
    print(f"patch_teamtype: {src} -> {dst} ok")
APPEND = r'''
// ---- heap storage, globals, INI store, type tables (patch-restored) ----
pub static mut CNC_TT_STORAGE: std::cell::LazyCell<[TeamTypeClass; 60]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| unsafe { std::mem::zeroed::<TeamTypeClass>() }));
fn cnc_tt_heap_init() -> TeamTypeHeap {
    let mut h = TeamTypeHeap::default();
    unsafe {
        let storage = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TT_STORAGE);
        for i in 0..60 { h.Slots[i] = &raw mut storage[i]; h.Active[i] = false; }
    }
    h
}
pub static mut CNC_TRIGGER_STORAGE: std::cell::LazyCell<[TriggerTypeClass; 64]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| TriggerTypeClass::default()));
fn cnc_trigger_heap_init() -> TriggerTypeHeap {
    let mut h = TriggerTypeHeap::default();
    unsafe {
        let storage = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TRIGGER_STORAGE);
        for i in 0..64 { h.Slots[i] = &raw mut storage[i]; }
    }
    h
}
pub static mut TeamTypes_19: std::cell::LazyCell<TeamTypeHeap> =
    std::cell::LazyCell::new(|| cnc_tt_heap_init());
pub static mut TriggerTypes_20: std::cell::LazyCell<TriggerTypeHeap> =
    std::cell::LazyCell::new(|| cnc_trigger_heap_init());
pub static mut Teams_21: std::cell::LazyCell<TeamHeap> =
    std::cell::LazyCell::new(|| TeamHeap::default());
pub static mut ScenarioInit_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut NewINIFormat_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
impl TeamTypeHeap {
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        for i in 0..60 { if !(*this).Active[i] { (*this).Active[i] = true; return (*this).Slots[i] as *mut c_void; } }
        std::ptr::null_mut()
    }
    pub unsafe fn Free(this: *mut Self, p: *mut TeamTypeClass) -> i32 {
        let id = TeamTypeHeap::ID(this as *const Self, p);
        if id >= 0 { (*this).Active[id as usize] = false; }
        0
    }
    pub unsafe fn Free_All(this: *mut Self) {
        for i in 0..60 { (*this).Active[i] = false; }
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        let mut n = 0; for i in 0..60 { if (*this).Active[i] { n += 1; } } n
    }
    pub unsafe fn Ptr(this: *const Self, index: i32) -> *mut TeamTypeClass {
        let mut n = -1;
        for i in 0..60 { if (*this).Active[i] { n += 1; if n == index { return (*this).Slots[i]; } } }
        std::ptr::null_mut()
    }
    pub unsafe fn ID(this: *const Self, p: *const TeamTypeClass) -> i32 {
        for i in 0..60 { if (*this).Slots[i] as *const TeamTypeClass == p { return i as i32; } }
        -1
    }
}
impl TriggerTypeHeap {
    pub unsafe fn Ptr(this: *const Self, id: i32) -> *mut TriggerTypeClass {
        if id < 0 || id >= 64 { return std::ptr::null_mut(); }
        (*this).Slots[id as usize]
    }
    pub unsafe fn Logical_ID(this: *const Self, t: *const TriggerCCPtr) -> i32 {
        (*t).ID
    }
    pub unsafe fn ID(this: *const Self, p: *const TriggerTypeClass) -> i32 {
        for i in 0..64 { if (*this).Slots[i] as *const TriggerTypeClass == p { return i as i32; } }
        -1
    }
}
impl TeamHeap {
    pub unsafe fn Unregister(this: *mut Self, p: *mut TeamClass) {
        for i in 0..(*this).ActiveCount as usize {
            if (*this).P[i] == p {
                for j in i..((*this).ActiveCount as usize - 1) { (*this).P[j] = (*this).P[j + 1]; }
                (*this).ActiveCount -= 1;
                break;
            }
        }
    }
}
pub unsafe fn cnc_team_delete(p: *mut TeamClass) {
    if p.is_null() { return; }
    let teams = std::cell::LazyCell::force_mut(&mut *&raw mut Teams_21);
    TeamHeap::Unregister(teams as *mut TeamHeap, p);
    let _ = Box::from_raw(p);
}
pub unsafe fn CNC_TriggerType_ID_9(p: *const TriggerTypeClass) -> i32 {
    TriggerTypeHeap::ID(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_20)), p)
}
pub unsafe fn As_TriggerType_25(a: i64) -> *mut TriggerTypeClass {
    if !Is_Target_TriggerType_8(a) { return std::ptr::null_mut(); }
    TriggerTypeHeap::Ptr(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_20)), Target_Value_5(a) as i32)
}
impl TeamTypeClass {
    /// Shipped default ctor (TEAMTYPE.CPP:162), dropped by cpp2rust.
    pub unsafe fn construct_0(this: *mut Self) {
        AbstractTypeClass::construct_1(this as *mut AbstractTypeClass, RTTIType_RTTI_TEAMTYPE,
            TeamTypeHeap::ID(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)), this), 0, c"".as_ptr());
        (*this).IsRoundAbout = 0; (*this).IsSuicide = 0; (*this).IsAutocreate = 0;
        (*this).IsPrebuilt = 1; (*this).IsReinforcable = 1; (*this).IsTransient = 0;
        (*this).RecruitPriority = 7; (*this).InitNum = 0; (*this).MaxAllowed = 0;
        (*this).Fear = 0; (*this).House = HousesType_HOUSE_NONE; (*this).Trigger.ID = -1;
        (*this).Origin = -1; (*this).Number = 0; (*this).MissionCount = 0; (*this).ClassCount = 0;
        for i in 0..5 { (*this).Members[i].Class = std::ptr::null(); (*this).Members[i].Quantity = 0; }
    }
}
impl TeamClass {
    pub unsafe fn construct_1(this: *mut Self, cls: *const TeamTypeClass, house: *mut HouseClass) {
        (*this).Class = cls; (*this).House = house;
        CNC_TEAM_REC_A[CNC_TEAM_REC_N] = this as *mut c_void;
        CNC_TEAM_REC_B[CNC_TEAM_REC_N] = cls as *mut c_void;
        if CNC_TEAM_REC_N < 63 { CNC_TEAM_REC_N += 1; }
    }
}
pub static mut CNC_TEAM_REC_A: [*mut c_void; 64] = [std::ptr::null_mut(); 64];
pub static mut CNC_TEAM_REC_B: [*mut c_void; 64] = [std::ptr::null_mut(); 64];
pub static mut CNC_TEAM_REC_N: usize = 0;
// strtok (C semantics, static state)
pub static mut CNC_STRTOK_SAVE: *mut c_char = std::ptr::null_mut();
pub unsafe fn strtok_27(mut s: *mut c_char, delim: *const c_char) -> *mut c_char {
    if s.is_null() { s = CNC_STRTOK_SAVE; }
    if s.is_null() || (*s) == 0 { CNC_STRTOK_SAVE = std::ptr::null_mut(); return std::ptr::null_mut(); }
    let start = s;
    while (*s) != 0 && !std::ffi::CStr::from_ptr(delim).to_bytes().contains(&((*s) as u8)) { s = s.add(1); }
    if (*s) != 0 {
        *s = 0;
        CNC_STRTOK_SAVE = s.add(1);
    } else { CNC_STRTOK_SAVE = s; }
    start
}
// Random_Pick (stub-scripted; default returns low bound)
pub static mut CNC_RANDOM_PICK_VALUE: i32 = 0;
pub static mut CNC_RANDOM_PICK_SET: bool = false;
pub unsafe fn Random_Pick_23(low: i32, high: i32) -> i32 {
    if high < low { return low; }
    let mut v = if CNC_RANDOM_PICK_SET { CNC_RANDOM_PICK_VALUE } else { low };
    if v < low { v = low; }
    if v > high { v = high; }
    v
}
'''
APPEND += r'''
// INI store (CCINIClass backing; C++ stub uses strcmp)
pub struct CncIniEntry { pub Section: [c_char; 32], pub Entry: [c_char; 64], pub Value: [c_char; 512], pub Used: bool }
pub static mut CNC_INI_STORE: std::cell::LazyCell<[CncIniEntry; 128]> = std::cell::LazyCell::new(|| {
    [const { CncIniEntry { Section: [0; 32], Entry: [0; 64], Value: [0; 512], Used: false } }; 128]
});
unsafe fn cnc_ini_copy(dst: *mut c_char, cap: usize, src: *const c_char) {
    let mut i = 0;
    if !src.is_null() { while i + 1 < cap && (*src.add(i)) != 0 { *dst.add(i) = *src.add(i); i += 1; } }
    *dst.add(i) = 0;
}
unsafe fn cnc_ini_eq(a: *const c_char, b: *const c_char) -> bool {
    if a.is_null() || b.is_null() { return a == b; }
    let mut i = 0;
    loop {
        if (*a.add(i)) != (*b.add(i)) { return false; }
        if (*a.add(i)) == 0 { return true; }
        i += 1;
    }
}
unsafe fn cnc_ini_find(section: *const c_char, entry: *const c_char) -> i32 {
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    for i in 0..128 {
        if store[i].Used && cnc_ini_eq(store[i].Section.as_ptr(), section) && cnc_ini_eq(store[i].Entry.as_ptr(), entry) { return i as i32; }
    }
    -1
}
pub unsafe fn CNC_INI_Set(section: *const c_char, entry: *const c_char, value: *const c_char) {
    let mut idx = cnc_ini_find(section, entry);
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    if idx < 0 { for j in 0..128 { if !store[j].Used { idx = j as i32; break; } } }
    if idx < 0 { return; }
    let e = &mut store[idx as usize];
    e.Used = true;
    cnc_ini_copy(e.Section.as_mut_ptr(), 32, section);
    cnc_ini_copy(e.Entry.as_mut_ptr(), 64, entry);
    cnc_ini_copy(e.Value.as_mut_ptr(), 512, value);
}
pub unsafe fn CNC_INI_ClearAll() {
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    for i in 0..128 { store[i].Used = false; }
}
impl CCINIClass {
    pub unsafe fn Entry_Count(this: *mut Self, section: *const c_char) -> i32 {
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        let mut n = 0;
        for i in 0..128 { if store[i].Used && cnc_ini_eq(store[i].Section.as_ptr(), section) { n += 1; } }
        n
    }
    pub unsafe fn Get_Entry(this: *mut Self, section: *const c_char, index: i32) -> *const c_char {
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        let mut n = -1;
        for j in 0..128 {
            if store[j].Used && cnc_ini_eq(store[j].Section.as_ptr(), section) {
                n += 1;
                if n == index { return store[j].Entry.as_ptr(); }
            }
        }
        c"".as_ptr()
    }
    pub unsafe fn Get_String(this: *mut Self, section: *const c_char, entry: *const c_char, def: *const c_char, buf: *mut c_char, len: i32) -> bool {
        let idx = cnc_ini_find(section, entry);
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        let v = if idx >= 0 { store[idx as usize].Value.as_ptr() } else if !def.is_null() { def } else { c"".as_ptr() };
        if !buf.is_null() && len > 0 { cnc_ini_copy(buf, len as usize, v); }
        idx >= 0
    }
    pub unsafe fn Clear(this: *mut Self, section: *const c_char) {
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        for i in 0..128 { if store[i].Used && cnc_ini_eq(store[i].Section.as_ptr(), section) { store[i].Used = false; } }
    }
    pub unsafe fn Put_String(this: *mut Self, section: *const c_char, entry: *const c_char, value: *const c_char) -> bool {
        CNC_INI_Set(section, entry, value);
        true
    }
}
// type tables
fn cnc_mk_techno(name: &[u8], rtti: RTTIType, itype: i32) -> TechnoTypeClass {
    let mut t = TechnoTypeClass::default();
    let mut i = 0; while i < name.len() && i < 8 { t.IniName[i] = name[i] as c_char; i += 1; }
    t.IRTTI = rtti; t.IType = itype; t
}
pub static mut CNC_INF_TABLE: std::cell::LazyCell<[InfantryTypeClass; 24]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 24] = [b"E1", b"E2", b"E3", b"E4", b"ENGY", b"TANY", b"SPY", b"THIEF", b"MEDIC", b"GENERAL", b"DOG", b"C1", b"C2", b"C3", b"C4", b"C5", b"C6", b"C7", b"C8", b"C9", b"C10", b"EINSTEIN", b"DELPHI", b"CHAN"];
    let mut a = [InfantryTypeClass::default(); 24];
    for i in 0..24 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_INFANTRYTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_INFANTRYTYPE; a[i].IType = i as i32; a[i].Type = i as InfantryType; }
    a
});
pub static mut CNC_UNIT_TABLE: std::cell::LazyCell<[UnitTypeClass; 14]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 14] = [b"HTNK", b"MTNK", b"MTNK2", b"LTNK", b"APC", b"MINELAY", b"JEEP", b"HARV", b"ARTY", b"MRJ", b"MGG", b"MCV", b"V2RL", b"TRUCK"];
    let mut a = [UnitTypeClass::default(); 14];
    for i in 0..14 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_UNITTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_UNITTYPE; a[i].IType = i as i32; a[i].Type = i as UnitType; }
    a
});
pub static mut CNC_VESSEL_TABLE: std::cell::LazyCell<[VesselTypeClass; 5]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 5] = [b"SS", b"DD", b"CA", b"TRAN", b"PT"];
    let mut a = [VesselTypeClass::default(); 5];
    for i in 0..5 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_VESSELTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_VESSELTYPE; a[i].IType = i as i32; a[i].Type = i as VesselType; }
    a
});
pub static mut CNC_AIR_TABLE: std::cell::LazyCell<[AircraftTypeClass; 7]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 7] = [b"TRAN", b"BADGER", b"U2", b"MIG", b"YAK", b"LONGBOW", b"HIND"];
    let mut a = [AircraftTypeClass::default(); 7];
    for i in 0..7 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_AIRCRAFTTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; a[i].IType = i as i32; a[i].Type = i as AircraftType; }
    a
});
impl InfantryTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> InfantryType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INF_TABLE);
            for i in 0..24 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as InfantryType; } }
        }
        InfantryType_INFANTRY_NONE
    }
    pub unsafe fn As_Reference(t: InfantryType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INF_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl UnitTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> UnitType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UNIT_TABLE);
            for i in 0..14 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as UnitType; } }
        }
        UnitType_UNIT_NONE
    }
    pub unsafe fn As_Reference(t: UnitType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UNIT_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl VesselTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> VesselType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_VESSEL_TABLE);
            for i in 0..5 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as VesselType; } }
        }
        VesselType_VESSEL_NONE
    }
    pub unsafe fn As_Reference(t: VesselType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_VESSEL_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl AircraftTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> AircraftType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AIR_TABLE);
            for i in 0..7 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as AircraftType; } }
        }
        AircraftType_AIRCRAFT_NONE
    }
    pub unsafe fn As_Reference(t: AircraftType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AIR_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
pub unsafe fn cnc_stricmp_pub(a: *const c_char, b: *const c_char) -> i32 {
    if a.is_null() || b.is_null() { return if a == b { 0 } else if a.is_null() { -1 } else { 1 }; }
    let mut i = 0;
    loop {
        let ca = (*a.add(i) as u8).to_ascii_lowercase() as i32;
        let cb = (*b.add(i) as u8).to_ascii_lowercase() as i32;
        if ca != cb { return ca - cb; }
        if ca == 0 { return 0; }
        i += 1;
    }
}
pub static mut CNC_HOUSE_TYPES: std::cell::LazyCell<[HouseTypeClass; 20]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 20] = [b"Spain\\0", b"Greece\\0", b"USSR\\0", b"England\\0", b"Ukraine\\0", b"Germany\\0", b"France\\0", b"Turkey\\0", b"GoodGuy\\0", b"BadGuy\\0", b"Neutral\\0", b"Special\\0", b"Multi1\\0", b"Multi2\\0", b"Multi3\\0", b"Multi4\\0", b"Multi5\\0", b"Multi6\\0", b"Multi7\\0", b"Multi8\\0"];
    let mut a = [HouseTypeClass::default(); 20];
    for i in 0..20 { a[i].House = i as HousesType; a[i].IniName = names[i].as_ptr() as *const c_char; }
    a
});
pub static mut CNC_HOUSE_OBJS: std::cell::LazyCell<[HouseClass; 20]> = std::cell::LazyCell::new(|| [HouseClass::default(); 20]);
impl HouseTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> HousesType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES);
            for i in 0..20 { if cnc_stricmp_pub(t[i].IniName, name) == 0 { return i as HousesType; } }
        }
        HousesType_HOUSE_NONE
    }
    pub unsafe fn As_Reference(h: HousesType) -> *const HouseTypeClass {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES);
        &raw const t[h as usize]
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        let objs = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_OBJS);
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES);
        if (h as i32) < 0 || (h as i32) >= 20 { return std::ptr::null_mut(); }
        objs[h as usize].Class = &raw const types[h as usize];
        &raw mut objs[h as usize]
    }
}
'''
if __name__ == "__main__":
    main()
