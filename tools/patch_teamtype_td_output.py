#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/TEAMTYPE.CPP.
Hoists base fields, restores the dropped default ctor + heap operator-new
semantics at the three `new TeamTypeClass()` sites, defines heaps/globals,
INI profile store, strtok/strcat, type-table From_Name/As_Reference.
Usage: patch_teamtype_td_output.py IN.rs OUT.rs
"""
import re, sys
from pathlib import Path
def fail(m): print(f"patch_teamtype_td: {m}", file=sys.stderr); raise SystemExit(1)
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
    for n in ["pub struct TeamTypeClass", "TeamTypes_13", "WWGetPrivateProfileString_16", "strtok_17"]:
        if n not in text: fail(f"missing marker {n}")
    bodies = {n: struct_body(text,n) for n in ["AbstractTypeClass","TechnoTypeClass","TeamTypeClass","InfantryTypeClass","UnitTypeClass","AircraftTypeClass"]}
    fl = {n: field_lines(b) for n,b in bodies.items()}
    hoists = {"TeamTypeClass":["AbstractTypeClass"], "InfantryTypeClass":["TechnoTypeClass"],
              "UnitTypeClass":["TechnoTypeClass"], "AircraftTypeClass":["TechnoTypeClass"]}
    for derived, bases in hoists.items():
        have={n for n,_ in fl[derived]}; adds=[]
        for base in bases:
            for fn,fl_ in fl[base]:
                if fn not in have: adds.append(fl_); have.add(fn)
        marker=f"pub struct {derived} {{"
        at=text.index(marker)+len(marker)
        text=text[:at]+"\n    "+",\n    ".join(adds)+",\n"+text[at:]
    # Set_Name casts (Abstract fields at offset 0 after hoist)
    text=text.replace("AbstractTypeClass::Set_Name(this, (name).cast_const())",
                      "AbstractTypeClass::Set_Name(this as *const AbstractTypeClass, (name).cast_const())")
    text=text.replace("AbstractTypeClass::Set_Name(&raw const (*team), (tbuffer).cast_const())",
                      "AbstractTypeClass::Set_Name((&raw const (*team)) as *const AbstractTypeClass, (tbuffer).cast_const())")
    # heap-new sites
    pat = "let mut __p: *mut TeamTypeClass = Box::leak(Box::new(std::mem::zeroed()));"
    repl = ("let mut __p: *mut TeamTypeClass = TeamTypeHeap::Allocate(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13))) as *mut TeamTypeClass; "
            "if !__p.is_null() { TeamTypeClass::construct_0(__p); (*__p).IsActive = 1; }")
    if text.count(pat)!=3: fail(f"new sites={text.count(pat)}")
    text=text.replace(pat, repl)
    # Init delete ptr -> operator_delete
    init_del = """        {
            let mut __p = ptr;
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };"""
    if init_del not in text: fail("Init delete block missing")
    text=text.replace(init_del, "        TeamTypeClass::operator_delete(ptr as *mut c_void);")
    # Remove delete this -> operator_delete
    rem_del = """        {
            let mut __p = this;
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };"""
    if rem_del not in text: fail("Remove delete block missing")
    text=text.replace(rem_del, "        TeamTypeClass::operator_delete(this as *mut c_void);")
    # Init VTable hack: misaligned read must be unaligned on Rust side
    vtable_old = """(*VTable_12_get_mut()) =
            (*(((ptr as *mut c_char)
                .offset((::std::mem::size_of::<AbstractTypeClass>()) as isize)
                .offset(-((4) as isize))) as *mut *mut c_void)
                .offset((0) as isize));"""
    vtable_new = """(*VTable_12_get_mut()) = std::ptr::read_unaligned(((ptr as *mut c_char).offset((::std::mem::size_of::<AbstractTypeClass>()) as isize).offset(-((4) as isize))) as *const *mut c_void);"""
    if vtable_old not in text: fail("VTable hack missing")
    text = text.replace(vtable_old, vtable_new)
    # CrtArg::Str for %s pointer args
    text=text.replace("(hname).into()", "CrtArg::Str(hname)")
    text=text.replace("((*(*team).Class[(i) as usize]).IniName.as_ptr()).into()",
                      "CrtArg::Str((*(*team).Class[(i) as usize]).IniName.as_ptr())")
    text=text.replace("""                                    (unsafe {
                                        TeamTypeClass::Name_From_Mission(
                                            (*team).MissionList[(i) as usize].Mission,
                                        )
                                    })
                                    .into(),""",
                      """                                    CrtArg::Str(unsafe {
                                        TeamTypeClass::Name_From_Mission(
                                            (*team).MissionList[(i) as usize].Mission,
                                        )
                                    }),""")
    text = text.rstrip() + '''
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
pub static mut TeamTypes_13: std::cell::LazyCell<TeamTypeHeap> =
    std::cell::LazyCell::new(|| cnc_tt_heap_init());
pub static mut Triggers_14: std::cell::LazyCell<TriggerHeap> =
    std::cell::LazyCell::new(|| TriggerHeap::default());
pub static mut Teams_15: std::cell::LazyCell<TeamHeap> =
    std::cell::LazyCell::new(|| TeamHeap::default());
pub static mut ShapeBufferSize_4: std::cell::LazyCell<i64> = std::cell::LazyCell::new(|| 32768);
pub static mut ScenarioInit_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Number_3: std::cell::LazyCell<[u8; 60]> = std::cell::LazyCell::new(|| [0; 60]);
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
impl TeamTypeClass {
    /// Shipped default ctor (TEAMTYPE.CPP:122), dropped by cpp2rust.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).IsRoundAbout = 0; (*this).IsLearning = 0;
        (*this).IsSuicide = 0; (*this).IsAutocreate = 0; (*this).IsMercenary = 0;
        (*this).IsPrebuilt = 0; (*this).IsReinforcable = 0; (*this).IsTransient = 0;
        (*this).RecruitPriority = 0; (*this).InitNum = 0; (*this).MaxAllowed = 0;
        (*this).Fear = 0; (*this).House = HousesType_HOUSE_NONE; (*this).MissionCount = 0;
        (*this).ClassCount = 0;
        for i in 0..5 { (*this).Class[i] = std::ptr::null(); (*this).DesiredNum[i] = 0; }
        for i in 0..9 { (*this).IniName[i] = 0; }
        (*this).IsPrebuilt = 1;
        (*this).IsReinforcable = 1;
        (*this).RecruitPriority = 7;
        (*this).IniName[0] = '\\0' as c_char;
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
pub unsafe fn strtok_17(mut s: *mut c_char, delim: *const c_char) -> *mut c_char {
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
pub unsafe fn cnc_strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut d = dst; while (*d) != 0 { d = d.add(1); }
    let mut s = src; while (*s) != 0 { *d = *s; d = d.add(1); s = s.add(1); }
    *d = 0; dst
}
// INI profile store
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
    cnc_stricmp_pub(a, b) == 0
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
pub unsafe fn WWGetPrivateProfileString_16(section: *const c_char, entry: *const c_char, def: *const c_char, retbuffer: *mut c_char, retlen: i32, _profile: *mut c_char) -> *mut c_char {
    let cap = retlen as usize;
    if entry.is_null() {
        let mut pos = 0usize;
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        for i in 0..128 {
            if store[i].Used && cnc_ini_eq(store[i].Section.as_ptr(), section) {
                let name = store[i].Entry.as_ptr();
                let mut len = 0; while (*name.add(len)) != 0 { len += 1; }
                if pos + len + 1 < cap { cnc_ini_copy(retbuffer.add(pos), cap - pos, name); pos += len + 1; }
            }
        }
        if pos < cap { *retbuffer.add(pos) = 0; }
        return retbuffer;
    }
    let idx = cnc_ini_find(section, entry);
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    let v = if idx >= 0 { store[idx as usize].Value.as_ptr() } else if !def.is_null() { def } else { std::ptr::null() };
    cnc_ini_copy(retbuffer, cap, v);
    retbuffer
}
pub unsafe fn WWWritePrivateProfileString_19(section: *const c_char, entry: *const c_char, string: *const c_char, _profile: *mut c_char) -> bool {
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    if entry.is_null() {
        for i in 0..128 { if store[i].Used && cnc_ini_eq(store[i].Section.as_ptr(), section) { store[i].Used = false; } }
        return true;
    }
    if string.is_null() {
        let idx = cnc_ini_find(section, entry);
        if idx >= 0 { store[idx as usize].Used = false; }
        return true;
    }
    CNC_INI_Set(section, entry, string);
    true
}
// type tables
fn cnc_mk_techno(name: &[u8], rtti: RTTIType, itype: i32) -> TechnoTypeClass {
    let mut t = TechnoTypeClass::default();
    let mut i = 0; while i < name.len() && i < 8 { t.IniName[i] = name[i] as c_char; i += 1; }
    t.IRTTI = rtti; t.IType = itype; t
}
pub static mut CNC_INF_TABLE: std::cell::LazyCell<[InfantryTypeClass; 20]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 20] = [b"E1", b"E2", b"E3", b"E4", b"E5", b"E6", b"RAMBO", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b""];
    let mut a = [InfantryTypeClass::default(); 20];
    for i in 0..20 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_INFANTRYTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_INFANTRYTYPE; a[i].IType = i as i32; a[i].Type = i as InfantryType; }
    a
});
pub static mut CNC_UNIT_TABLE: std::cell::LazyCell<[UnitTypeClass; 22]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 22] = [b"HTNK", b"MTNK", b"LTNK", b"STNK", b"FTNK", b"", b"APC", b"MLRS", b"JEEP", b"BUGGY", b"HARV", b"ARTY", b"MSAM", b"HOVR", b"MHQ", b"GBOT", b"MCV", b"BIKE", b"TRIC", b"TREX", b"RAPT", b"STEG"];
    let mut a = [UnitTypeClass::default(); 22];
    for i in 0..22 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_UNITTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_UNITTYPE; a[i].IType = i as i32; a[i].Type = i as UnitType; }
    a
});
pub static mut CNC_AIR_TABLE: std::cell::LazyCell<[AircraftTypeClass; 5]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 5] = [b"TRAN", b"A10", b"HELI", b"C17", b"ORCA"];
    let mut a = [AircraftTypeClass::default(); 5];
    for i in 0..5 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_AIRCRAFTTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; a[i].IType = i as i32; a[i].Type = i as AircraftType; }
    a
});
impl InfantryTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> InfantryType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INF_TABLE);
            for i in 0..20 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as InfantryType; } }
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
            for i in 0..22 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as UnitType; } }
        }
        UnitType_UNIT_NONE
    }
    pub unsafe fn As_Reference(t: UnitType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UNIT_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl AircraftTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> AircraftType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AIR_TABLE);
            for i in 0..5 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as AircraftType; } }
        }
        AircraftType_AIRCRAFT_NONE
    }
    pub unsafe fn As_Reference(t: AircraftType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AIR_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
pub static mut CNC_HOUSE_TYPES: std::cell::LazyCell<[HouseTypeClass; 10]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 10] = [b"GoodGuy\\0", b"BadGuy\\0", b"Neutral\\0", b"Special\\0", b"Multi1\\0", b"Multi2\\0", b"Multi3\\0", b"Multi4\\0", b"Multi5\\0", b"Multi6\\0"];
    let mut a = [HouseTypeClass::default(); 10];
    for i in 0..10 { a[i].House = i as HousesType; a[i].IniName = names[i].as_ptr() as *const c_char; }
    a
});
pub static mut CNC_HOUSE_OBJS: std::cell::LazyCell<[HouseClass; 10]> = std::cell::LazyCell::new(|| [HouseClass::default(); 10]);
impl HouseTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> HousesType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES);
            for i in 0..10 { if cnc_stricmp_pub(t[i].IniName, name) == 0 { return i as HousesType; } }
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
        if (h as i32) < 0 || (h as i32) >= 10 { return std::ptr::null_mut(); }
        objs[h as usize].Class = &raw const types[h as usize];
        &raw mut objs[h as usize]
    }
}
'''
    if text.count("{") != text.count("}"): fail("braces unbalanced")
    Path(dst).write_text(text)
    print(f"patch_teamtype_td: {src} -> {dst} ok")
if __name__ == "__main__":
    main()
