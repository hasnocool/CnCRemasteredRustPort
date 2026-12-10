#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/SAVELOAD.CPP.
RawFileClass alias, Techno field hoisting (for sizeof parity), unaligned
VTable access, and definitions of all globals/collaborators (in-memory
files, recorder heaps) mirroring cpp/extracted/saveload_td/saveloadstub.cpp.
Usage: patch_saveload_td_output.py IN.rs OUT.rs
"""
import re, sys
from pathlib import Path
def fail(m): print(f"patch_saveload_td: {m}", file=sys.stderr); raise SystemExit(1)
def struct_body(text, name):
    m=re.search(rf"pub struct {name} \{{", text)
    if not m: fail(f"struct {name} missing")
    b=m.end()-1; d=0
    for i in range(b,len(text)):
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
    src,dst=sys.argv[1],sys.argv[2]
    text=Path(src).read_text()
    for n in ["pub struct RawFileClass {}","Map_6","PlayerPtr_26","strtok" ]:
        pass
    if "pub struct RawFileClass {}" not in text: fail("RawFileClass shape")
    text=text.replace("#[repr(C)]\n#[derive(Copy, Clone, Default)]\npub struct RawFileClass {}","pub type RawFileClass = FileClass;")
    text=text.replace("::libc::SEEK_CUR","1")
    # hoist Techno fields into subclasses (sizeof parity: 108)
    tbody=struct_body(text,"TechnoTypeClass")
    tfields=field_lines(tbody)
    for derived in ["InfantryTypeClass","UnitTypeClass","AircraftTypeClass","BuildingTypeClass"]:
        have={n for n,_ in field_lines(struct_body(text,derived))}
        adds=[l for n,l in tfields if n not in have]
        marker=f"pub struct {derived} {{"
        at=text.index(marker)+len(marker)
        text=text[:at]+"\n    "+",\n    ".join(adds)+",\n"+text[at:]
    text=text.replace("Box::new([(descr).into()])","Box::new([CrtArg::Str(descr)])")
    # VTable unaligned
    gv="""    return (*(((ptr as *mut c_char)
        .offset((base_size) as isize)
        .offset(-((4) as isize))) as *mut *mut c_void)
        .offset((0) as isize));"""
    if gv not in text: fail("Get_VTable body missing")
    text=text.replace(gv,"""    return std::ptr::read_unaligned(((ptr as *mut c_char).offset((base_size) as isize).offset(-((4) as isize))) as *const *mut c_void);""")
    sv="""    (*(((ptr as *mut c_char)
        .offset((base_size) as isize)
        .offset(-((4) as isize))) as *mut *mut c_void)
        .offset((0) as isize)) = vtable;"""
    if sv not in text: fail("Set_VTable body missing")
    text=text.replace(sv,"""    std::ptr::write_unaligned(((ptr as *mut c_char).offset((base_size) as isize).offset(-((4) as isize))) as *mut *mut c_void, vtable);""")
    text=text.rstrip()+r'''
// ---- globals and collaborators (mirror saveloadstub.cpp) ----
pub static mut CNC_REC_LOG: std::cell::LazyCell<[[c_char; 64]; 256]> =
    std::cell::LazyCell::new(|| [[0; 64]; 256]);
pub static mut CNC_REC_N: usize = 0;
pub unsafe fn CNC_Record_Call(what: *const c_char) {
    if CNC_REC_N < 256 {
        let log = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_REC_LOG);
        for k in 0..64 { log[CNC_REC_N][k] = 0; }
        let mut i = 0;
        while i < 63 && !what.is_null() && (*what.add(i)) != 0 { log[CNC_REC_N][i] = *what.add(i); i += 1; }
        log[CNC_REC_N][i] = 0;
        CNC_REC_N += 1;
    }
}
pub unsafe fn CNC_Record_Str(s: &str) {
    let mut buf = [0 as c_char; 128];
    for (i, b) in s.bytes().enumerate() { if i < 127 { buf[i] = b as c_char; } }
    CNC_Record_Call(buf.as_ptr());
}
pub struct CncMemFile { pub Name: [c_char; 64], pub Data: Box<[u8]>, pub Len: i64, pub Used: bool }
pub static mut CNC_MEMFILES: std::cell::LazyCell<Box<[CncMemFile; 16]>> = std::cell::LazyCell::new(|| {
    let v: Vec<CncMemFile> = (0..16).map(|_| CncMemFile { Name: [0; 64], Data: vec![0u8; 65536].into_boxed_slice(), Len: 0, Used: false }).collect();
    match v.into_boxed_slice().try_into() { Ok(a) => a, Err(_) => panic!("memfiles16") }
});
pub static mut CNC_FAIL_OPEN: i32 = 0;
pub static mut CNC_FAIL_WRITE: i32 = 0;
pub static mut CNC_FORCE_CD: i32 = 1;
unsafe fn cnc_mem_find(name: *const c_char, create: bool) -> *mut CncMemFile {
    let files = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MEMFILES);
    for i in 0..16 {
        if files[i].Used {
            let mut eq = true; let mut k = 0;
            while (*name.add(k)) != 0 || files[i].Name[k] != 0 { if (*name.add(k)) != files[i].Name[k] { eq = false; break; } k += 1; }
            if eq { return &raw mut files[i]; }
        }
    }
    if !create { return std::ptr::null_mut(); }
    for i in 0..16 {
        if !files[i].Used {
            files[i].Used = true; files[i].Len = 0;
            let mut k = 0; while k < 63 && (*name.add(k)) != 0 { files[i].Name[k] = *name.add(k); k += 1; } files[i].Name[k] = 0;
            return &raw mut files[i];
        }
    }
    std::ptr::null_mut()
}
pub unsafe fn CNC_File_Put(name: *const c_char, data: *const u8, len: i64) {
    let f = cnc_mem_find(name, true);
    if f.is_null() { return; }
    let n = len.min(65536) as usize;
    std::ptr::copy_nonoverlapping(data, (*f).Data.as_mut_ptr().cast::<u8>(), n);
    (*f).Len = len;
}
pub unsafe fn CNC_File_Get(name: *const c_char, buf: *mut u8, cap: i64) -> i64 {
    let f = cnc_mem_find(name, false);
    if f.is_null() { return -1; }
    let n = ((*f).Len).min(cap) as usize;
    std::ptr::copy_nonoverlapping((*f).Data.as_ptr().cast::<u8>(), buf, n);
    (*f).Len
}
pub unsafe fn CNC_File_ClearAll() {
    let files = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MEMFILES);
    for f in files.iter_mut() { f.Used = false; f.Len = 0; }
}
impl FileClass {
    pub unsafe fn Open_2(this: *mut Self, filename: *const c_char, rights: i32) -> i32 {
        CNC_HeapNames_Init();
        if CNC_FAIL_OPEN != 0 { return 0; }
        let mut k = 0; while k < 63 && (*filename.add(k)) != 0 { (*this).Name[k] = *filename.add(k); k += 1; } (*this).Name[k] = 0;
        (*this).Mode = rights;
        if rights == 1 {
            let f = cnc_mem_find((*this).Name.as_ptr(), true);
            if f.is_null() { return 0; }
            (*f).Len = 0;
        } else if cnc_mem_find((*this).Name.as_ptr(), false).is_null() { return 0; }
        (*this).Pos = 0; (*this).IsOpen = true;
        1
    }
    pub unsafe fn Open_1(this: *mut Self, rights: i32) -> i32 {
        Self::Open_2(this, c"SAVEGAME.000".as_ptr(), rights)
    }
    pub unsafe fn Seek(this: *mut Self, pos: i64, dir: i32) -> i64 {
        if dir == 1 { (*this).Pos += pos; } else { (*this).Pos = pos; }
        (*this).Pos
    }
    pub unsafe fn Size(this: *mut Self) -> i64 {
        let f = cnc_mem_find((*this).Name.as_ptr(), false);
        if f.is_null() { 0 } else { (*f).Len }
    }
    pub unsafe fn Read(this: *mut Self, buf: *mut c_void, size: i32) -> i32 {
        let f = cnc_mem_find((*this).Name.as_ptr(), false);
        if f.is_null() || !(*this).IsOpen { return 0; }
        let avail = ((*f).Len - (*this).Pos).max(0);
        let n = (size as i64).min(avail) as usize;
        std::ptr::copy_nonoverlapping((*f).Data.as_ptr().cast::<u8>().add((*this).Pos as usize), buf as *mut u8, n);
        (*this).Pos += n as i64;
        n as i32
    }
    pub unsafe fn Write(this: *mut Self, buf: *const c_void, size: i32) -> i32 {
        if CNC_FAIL_WRITE != 0 { return 0; }
        let f = cnc_mem_find((*this).Name.as_ptr(), false);
        if f.is_null() || !(*this).IsOpen { return 0; }
        if (*this).Pos + (size as i64) > 65536 { return 0; }
        std::ptr::copy_nonoverlapping(buf as *const u8, (*f).Data.as_mut_ptr().cast::<u8>().add((*this).Pos as usize), size as usize);
        (*this).Pos += size as i64;
        if (*this).Pos > (*f).Len { (*f).Len = (*this).Pos; }
        size
    }
    pub unsafe fn Close(this: *mut Self) { (*this).IsOpen = false; }
}
unsafe fn heap_save_common(name: &str, id: i32, file: *mut FileClass, fail: bool) -> bool {
    CNC_Record_Str(&format!("Save:{}", name));
    if fail { return false; }
    FileClass::Write(file, &raw const id as *const c_void, 4) == 4
}
unsafe fn heap_load_common(name: &str, id: i32, file: *mut FileClass, fail: bool) -> bool {
    CNC_Record_Str(&format!("Load:{}", name));
    if fail { return false; }
    let mut v = 0i32;
    if FileClass::Read(file, &raw mut v as *mut c_void, 4) != 4 { return false; }
    v == id
}
impl HeapStub {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        let name = if (*this).Name.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr((*this).Name).to_string_lossy().into_owned() };
        heap_save_common(&name, (*this).Id, file, (*this).FailSave)
    }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        let name = if (*this).Name.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr((*this).Name).to_string_lossy().into_owned() };
        heap_load_common(&name, (*this).Id, file, (*this).FailLoad)
    }
    pub unsafe fn Code_Pointers(this: *mut Self) {
        let name = if (*this).Name.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr((*this).Name).to_string_lossy().into_owned() };
        CNC_Record_Str(&format!("Code:{}", name));
    }
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        let name = if (*this).Name.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr((*this).Name).to_string_lossy().into_owned() };
        CNC_Record_Str(&format!("Decode:{}", name));
    }
}
impl LayerClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool { heap_save_common("Layer", 900, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool { heap_load_common("Layer", 900, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Layer"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Layer"); }
}
impl MapClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool { heap_save_common("Map", 800, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool { heap_load_common("Map", 800, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Map"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Map"); }
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, shape: *const i16) {
        CNC_Record_Str(&format!("Set_Cursor_Shape:{}", if shape.is_null() { 0 } else { 1 }));
    }
    pub unsafe fn Init_IO(this: *mut Self) { CNC_Record_Str("Map.Init_IO"); }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, v: bool) {
        CNC_Record_Str(&format!("Flag_To_Redraw:{}", if v { 1 } else { 0 }));
    }
}
impl LogicClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool { heap_save_common("Logic", 910, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool { heap_load_common("Logic", 910, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Logic"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Logic"); }
}
impl ScoreClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool { heap_save_common("Score", 920, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool { heap_load_common("Score", 920, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Score"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Score"); }
}
impl BaseClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool { heap_save_common("Base", 930, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool { heap_load_common("Base", 930, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Base"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Base"); }
}
impl ObjectTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, _a: bool) -> *const i16 {
        static LIST: [i16; 2] = [0, 32767];
        LIST.as_ptr()
    }
}
pub static mut CNC_AS_OBJ: std::cell::LazyCell<ObjectClass> =
    std::cell::LazyCell::new(|| ObjectClass::default());
pub unsafe fn As_Object_70(target: u16) -> *mut ObjectClass {
    let o = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AS_OBJ);
    o.ITarget = target;
    &raw mut *o
}
pub static mut CNC_HOUSE_TYPES_SL: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|i| {
        let names: [&[u8]; 10] = [b"GoodGuy\0", b"BadGuy\0", b"Neutral\0", b"Special\0", b"Multi1\0", b"Multi2\0", b"Multi3\0", b"Multi4\0", b"Multi5\0", b"Multi6\0"];
        let mut h = HouseTypeClass::default();
        h.House = i as HousesType;
        h.IniName = names[i].as_ptr() as *const c_char;
        h
    }));
pub static mut CNC_HOUSE_OBJS_SL: std::cell::LazyCell<[HouseClass; 10]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|i| {
        let mut h = HouseClass::default();
        h.ActLike = i as HousesType;
        h
    }));
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        let objs = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_OBJS_SL);
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES_SL);
        if (h as i32) < 0 || (h as i32) >= 10 { return std::ptr::null_mut(); }
        objs[h as usize].Class = &raw mut types[h as usize];
        &raw mut objs[h as usize]
    }
    pub unsafe fn Init_Data(this: *mut Self, color: i32, like: HousesType, credits: i32) {
        CNC_Record_Str(&format!("Init_Data:{}:{}:{}", color, like as i32, credits));
        (*this).RemapColor = color; (*this).ActLike = like; (*this).Credits = credits;
    }
    pub unsafe fn Init_Unit_Trackers(this: *mut Self) { CNC_Record_Str("Init_Unit_Trackers"); }
}
fn cnc_mk_techno2(name: &[u8], rtti: RTTIType, itype: i32) -> TechnoTypeClass {
    let mut t = TechnoTypeClass::default();
    let mut i = 0; while i < name.len() && i < 8 { t.IniName[i] = name[i] as c_char; i += 1; }
    t.IRTTI = rtti; t.IType = itype; t
}
pub static mut CNC_INF_TABLE_SL: std::cell::LazyCell<[InfantryTypeClass; 20]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 20] = [b"E1", b"E2", b"E3", b"E4", b"E5", b"E6", b"RAMBO", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b""];
    std::array::from_fn(|i| {
        let mut a = InfantryTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_INFANTRYTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_INFANTRYTYPE; a.IType = i as i32; a.Type = i as InfantryType;
        a
    })
});
pub static mut CNC_UNIT_TABLE_SL: std::cell::LazyCell<[UnitTypeClass; 22]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 22] = [b"HTNK", b"MTNK", b"LTNK", b"STNK", b"FTNK", b"", b"APC", b"MLRS", b"JEEP", b"BUGGY", b"HARV", b"ARTY", b"MSAM", b"HOVR", b"MHQ", b"GBOT", b"MCV", b"BIKE", b"TRIC", b"TREX", b"RAPT", b"STEG"];
    std::array::from_fn(|i| {
        let mut a = UnitTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_UNITTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_UNITTYPE; a.IType = i as i32; a.Type = i as UnitType;
        a
    })
});
pub static mut CNC_AIR_TABLE_SL: std::cell::LazyCell<[AircraftTypeClass; 5]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 5] = [b"TRAN", b"A10", b"HELI", b"C17", b"ORCA"];
    std::array::from_fn(|i| {
        let mut a = AircraftTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_AIRCRAFTTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; a.IType = i as i32; a.Type = i as AircraftType;
        a
    })
});
pub static mut CNC_BLD_TABLE_SL: std::cell::LazyCell<[BuildingTypeClass; 52]> = std::cell::LazyCell::new(|| {
    std::array::from_fn(|i| {
        let mut a = BuildingTypeClass::default();
        a.IRTTI = RTTIType_RTTI_BUILDINGTYPE; a.IType = i as i32; a.Type = i as StructType;
        a
    })
});
impl InfantryTypeClass {
    pub unsafe fn As_Reference(t: InfantryType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INF_TABLE_SL);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(t: UnitType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UNIT_TABLE_SL);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(t: AircraftType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AIR_TABLE_SL);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(t: StructType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BLD_TABLE_SL);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
pub unsafe fn Call_Back_56() { CNC_Record_Str("Call_Back"); }
pub unsafe fn Clear_Scenario_61() { CNC_Record_Str("Clear_Scenario"); }
pub unsafe fn Fixup_Scenario_65() { CNC_Record_Str("Fixup_Scenario"); }
pub unsafe fn Force_CD_Available_62(cd: i32) -> bool {
    CNC_Record_Str(&format!("Force_CD_Available:{}", cd));
    CNC_FORCE_CD != 0
}
pub unsafe fn Prog_End_63(msg: *const c_char, alert: bool) {
    let s = if msg.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr(msg).to_string_lossy().into_owned() };
    CNC_Record_Str(&format!("Prog_End:{}:{}", s, if alert { 1 } else { 0 }));
}
pub unsafe fn Check_Ptr_68(ptr: *mut c_void, file: *const c_char, line: i32) {
    let s = if file.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr(file).to_string_lossy().into_owned() };
    CNC_Record_Str(&format!("Check_Ptr:{}:{}:{}", if ptr.is_null() { 0 } else { 1 }, s, line));
}
pub unsafe fn Set_Scenario_Name_69(name: *mut c_char, scenario: u32, player: ScenarioPlayerType, dir: ScenarioDirType, var: ScenarioVarType) {
    CNC_Record_Str(&format!("Set_Scenario_Name:{}:{}:{}:{}", scenario, player as i32, dir as i32, var as i32));
    if !name.is_null() {
        let s = format!("SCEN{:03}", scenario);
        let bytes = s.as_bytes();
        let mut i = 0; while i < bytes.len() && i < 511 { *name.add(i) = bytes[i] as c_char; i += 1; }
        *name.add(i) = 0;
    }
}
pub unsafe fn DLLSave_55(_file: *mut FileClass) -> bool { CNC_Record_Str("DLLSave"); true }
pub unsafe fn DLLLoad_60(_file: *mut FileClass) -> bool { CNC_Record_Str("DLLLoad"); true }
pub unsafe fn DLL_Code_Pointers_66() { CNC_Record_Str("DLL_Code_Pointers"); }
pub unsafe fn DLL_Decode_Pointers_67() { CNC_Record_Str("DLL_Decode_Pointers"); }
pub unsafe fn cpp2rust_exit(code: i32) -> ! { std::process::exit(code); }
pub static mut CNC_HEAP_NAMES_INIT: bool = false;
pub unsafe fn CNC_HeapNames_Init() {
    if CNC_HEAP_NAMES_INIT { return; }
    CNC_HEAP_NAMES_INIT = true;
    let defs: [&[u8]; 15] = [b"Houses\0", b"TeamTypes\0", b"Teams\0", b"Triggers\0", b"Aircraft\0", b"Anims\0", b"Buildings\0", b"Bullets\0", b"Infantry\0", b"Overlays\0", b"Smudges\0", b"Templates\0", b"Terrains\0", b"Units\0", b"Factories\0"];
    let heaps: [*mut HeapStub; 15] = [
        std::cell::LazyCell::force_mut(&mut *&raw mut Houses_10),
        std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_11),
        std::cell::LazyCell::force_mut(&mut *&raw mut Teams_12),
        std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_13),
        std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_14),
        std::cell::LazyCell::force_mut(&mut *&raw mut Anims_15),
        std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_16),
        std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_17),
        std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_18),
        std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_19),
        std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_20),
        std::cell::LazyCell::force_mut(&mut *&raw mut Templates_21),
        std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22),
        std::cell::LazyCell::force_mut(&mut *&raw mut Units_23),
        std::cell::LazyCell::force_mut(&mut *&raw mut Factories_24),
    ];
    let ids: [i32; 15] = [100,101,102,103,104,105,106,107,108,109,110,111,112,113,114];
    for (i, n) in defs.iter().enumerate() {
        let h = &mut *heaps[i];
        h.Name = n.as_ptr() as *const c_char;
        h.Id = ids[i];
    }
}
pub static mut Map_6: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| MapClass::default());
pub static mut Logic_7: std::cell::LazyCell<LogicClass> = std::cell::LazyCell::new(|| LogicClass::default());
pub static mut Score_8: std::cell::LazyCell<ScoreClass> = std::cell::LazyCell::new(|| ScoreClass::default());
pub static mut Base_9: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| BaseClass::default());
pub static mut Houses_10: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut TeamTypes_11: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Teams_12: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Triggers_13: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Aircraft_14: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Anims_15: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Buildings_16: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Bullets_17: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Infantry_18: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Overlays_19: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Smudges_20: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Templates_21: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Terrains_22: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Units_23: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Factories_24: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut CurrentObject_25: std::cell::LazyCell<SelectedObjectsType> = std::cell::LazyCell::new(|| SelectedObjectsType::default());
pub static mut PlayerPtr_26: std::cell::LazyCell<*mut HouseClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Scenario_27: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut Frame_28: std::cell::LazyCell<i64> = std::cell::LazyCell::new(|| 0);
pub static mut WinMovie_29: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut LoseMovie_30: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut BriefMovie_31: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut ActionMovie_32: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut BriefingText_33: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut Waypoint_34: std::cell::LazyCell<[i16; 28]> = std::cell::LazyCell::new(|| [0; 28]);
pub static mut ScenDir_35: std::cell::LazyCell<ScenarioDirType> = std::cell::LazyCell::new(|| ScenarioDirType_SCEN_DIR_NONE);
pub static mut ScenVar_36: std::cell::LazyCell<ScenarioVarType> = std::cell::LazyCell::new(|| ScenarioVarType_SCEN_VAR_NONE);
pub static mut CarryOverMoney_37: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CarryOverPercent_38: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut BuildLevel_39: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut Views_40: std::cell::LazyCell<[i16; 4]> = std::cell::LazyCell::new(|| [0; 4]);
pub static mut EndCountDown_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut RunningAsDLL_42: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut RequiredCD_43: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| -2);
pub static mut GameToPlay_44: std::cell::LazyCell<GameType> = std::cell::LazyCell::new(|| GameType_GAME_NORMAL);
pub static mut ScenarioInit_45: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Whom_46: std::cell::LazyCell<HousesType> = std::cell::LazyCell::new(|| HousesType_HOUSE_NONE);
pub static mut ScenPlayer_47: std::cell::LazyCell<ScenarioPlayerType> = std::cell::LazyCell::new(|| ScenarioPlayerType_SCEN_PLAYER_NONE);
pub static mut ScenarioName_48: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
'''
    if text.count("{") != text.count("}"): fail("braces unbalanced")
    Path(dst).write_text(text)
    print(f"patch_saveload_td: {src} -> {dst} ok")
if __name__=="__main__":
    main()
