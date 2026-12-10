#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/SAVELOAD.CPP.
Hoists MemFile/Pipe/Straw/Techno base fields, collapses the pipe chain
locals onto the base Pipe/Straw structs, defines all globals and
collaborators (in-memory files, recorder heaps, Session/Rule/Theme)
mirroring cpp/extracted/saveload/saveloadstub.cpp.
Usage: patch_saveload_output.py IN.rs OUT.rs
"""
import re, sys
from pathlib import Path
def fail(m): print(f"patch_saveload: {m}", file=sys.stderr); raise SystemExit(1)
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
def hoist(text, derived, base):
    have={n for n,_ in field_lines(struct_body(text,derived))}
    adds=[l for n,l in field_lines(struct_body(text,base)) if n not in have]
    marker=f"pub struct {derived} {{"
    at=text.index(marker)+len(marker)
    return text[:at]+"\n    "+",\n    ".join(adds)+",\n"+text[at:]
def main():
    src,dst=sys.argv[1],sys.argv[2]
    text=Path(src).read_text()
    for n in ["Map_14", "PlayerPtr_36", "Put_All_62", "Reconcile_Players_90"]:
        if n not in text: fail(f"missing marker {n}")
    text=text.replace("::libc::SEEK_CUR","1").replace("::libc::SEEK_SET","0")
    text=text.replace("(*this).File = file;", "(*this).File = file as *mut MemFileClass;")
    text=text.replace("(*this).File = (file);", "(*this).File = (file) as *mut MemFileClass;")
    text=text.replace("(descr).into()", "CrtArg::Str(descr)")
    for derived in ["BufferIOFileClass","RawFileClass","CCFileClass"]:
        text=hoist(text, derived, "MemFileClass")
    for derived in ["FilePipe","SHAPipe","BlowPipe","LZOPipe"]:
        text=hoist(text, derived, "Pipe")
    for derived in ["FileStraw","SHAStraw","BlowStraw","LZOStraw"]:
        text=hoist(text, derived, "Straw")
    for derived in ["InfantryTypeClass","UnitTypeClass","AircraftTypeClass","BuildingTypeClass"]:
        text=hoist(text, derived, "TechnoTypeClass")
    # dropped base-ctor calls in file classes
    old_ctor = "pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char) {}"
    if text.count(old_ctor) != 3: fail(f"file ctor sites={text.count(old_ctor)}")
    text=text.replace(old_ctor, "pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char) { MemFileClass::construct_1(this as *mut MemFileClass, name); }")
    # MemFileClass method call sites on derived locals
    text=text.replace("MemFileClass::Seek(&raw mut file,", "MemFileClass::Seek(&raw mut file as *mut MemFileClass,")
    text=text.replace("MemFileClass::Is_Available(&raw mut file)", "MemFileClass::Is_Available(&raw mut file as *mut MemFileClass)")
    text=text.replace("MemFileClass::Is_Available(&raw mut scenario_file)", "MemFileClass::Is_Available(&raw mut scenario_file as *mut MemFileClass)")
    text=text.replace("MemFileClass::Close(&raw mut file)", "MemFileClass::Close(&raw mut file as *mut MemFileClass)")
    text=text.replace("MemFileClass::Size(&raw mut scenario_file)", "MemFileClass::Size(&raw mut scenario_file as *mut MemFileClass)")
    # pipe-chain locals collapse onto base Pipe/Straw
    reps = [
      ("""let mut fpipe: FilePipe = std::mem::zeroed();
    FilePipe::construct(&raw mut fpipe, (&mut file as *mut BufferIOFileClass));""",
       """let mut fpipe: Pipe = Pipe::default();
    fpipe.File = &raw mut file as *mut MemFileClass; fpipe.IsFile = true;"""),
      ("let mut sha: SHAPipe = <SHAPipe>::default();", "let mut sha: Pipe = Pipe::default();"),
      ("""let mut bpipe: BlowPipe = std::mem::zeroed();
    BlowPipe::construct(&raw mut bpipe, (anon_7_ENCRYPT as i32));""",
       "let mut bpipe: Pipe = Pipe::default();"),
      ("""let mut pipe: LZOPipe = std::mem::zeroed();
    LZOPipe::construct(&raw mut pipe, (anon_8_COMPRESS as i32), 4096);""",
       "let mut pipe: Pipe = Pipe::default();"),
      ("""let mut fstraw: FileStraw = std::mem::zeroed();
    FileStraw::construct_2(&raw mut fstraw, &mut file);""",
       """let mut fstraw: Straw = Straw::default();
    fstraw.File = &raw mut file as *mut MemFileClass; fstraw.IsFile = true;"""),
      ("let mut sha: SHAStraw = <SHAStraw>::default();", "let mut sha: Straw = Straw::default();"),
      ("""let mut bstraw: BlowStraw = std::mem::zeroed();
    BlowStraw::construct(&raw mut bstraw, (anon_9_DECRYPT as i32));""",
       "let mut bstraw: Straw = Straw::default();"),
      ("""let mut straw: LZOStraw = std::mem::zeroed();
    LZOStraw::construct(&raw mut straw, (anon_10_DECOMPRESS as i32), 4096);""",
       "let mut straw: Straw = Straw::default();"),
      ("""let mut straw: FileStraw = std::mem::zeroed();
    FileStraw::construct_1(&raw mut straw, &mut file);""",
       """let mut straw: Straw = Straw::default();
    straw.File = &raw mut file as *mut MemFileClass; straw.IsFile = true;"""),
    ]
    for old, new in reps:
        if old not in text: fail(f"pipe local missing: {old[:60]!r}")
        text=text.replace(old, new, 1)
    text=text.replace("BlowPipe::Key(", "cnc_noop_key_pipe(")
    text=text.replace("BlowStraw::Key(", "cnc_noop_key_straw(")
    text=text.replace("SHAPipe::Result(&raw mut sha,", "SHA_Pipe_Result(&raw mut sha,")
    text=text.replace("SHAStraw::Result(&raw mut sha,", "SHA_Straw_Result(&raw mut sha,")
    text=text.rstrip()+APPEND
    if text.count("{") != text.count("}"): fail("braces unbalanced")
    Path(dst).write_text(text)
    print(f"patch_saveload: {src} -> {dst} ok")
APPEND = r'''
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
    let v: Vec<CncMemFile> = (0..16).map(|_| CncMemFile { Name: [0; 64], Data: vec![0u8; 262144].into_boxed_slice(), Len: 0, Used: false }).collect();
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
    let n = len.min(262144) as usize;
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
impl MemFileClass {
    pub unsafe fn Seek(this: *mut Self, pos: i64, dir: i32) -> i64 {
        if dir == 1 { (*this).Pos += pos; } else { (*this).Pos = pos; }
        (*this).Pos
    }
    pub unsafe fn Size(this: *mut Self) -> i64 {
        let f = cnc_mem_find((*this).Name.as_ptr(), false);
        if f.is_null() { 0 } else { (*f).Len }
    }
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        if CNC_FAIL_OPEN != 0 { return false; }
        !cnc_mem_find((*this).Name.as_ptr(), false).is_null()
    }
    pub unsafe fn Close(this: *mut Self) { (*this).Pos = 0; }
}
impl CCFileClass {
    pub unsafe fn Get_CD_Drive() -> i32 { CNC_Record_Str("Get_CD_Drive"); 0 }
}
pub unsafe fn cnc_noop_key_pipe(_t: *mut Pipe, _k: *mut c_void, _l: i32) {}
pub unsafe fn cnc_noop_key_straw(_t: *mut Straw, _k: *mut c_void, _l: i32) {}
pub unsafe fn SHA_Pipe_Result(_t: *mut Pipe, digest: *mut c_char) {
    for i in 0..20 { *digest.add(i) = 0; }
}
pub unsafe fn SHA_Straw_Result(_t: *mut Straw, digest: *mut c_char) {
    for i in 0..20 { *digest.add(i) = 0; }
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, buf: *const c_void, size: i32) -> i32 {
        if CNC_FAIL_WRITE != 0 { return 0; }
        if (*this).IsFile {
            let file = (*this).File;
            if file.is_null() { return 0; }
            let f = cnc_mem_find((*file).Name.as_ptr(), true);
            if f.is_null() { return 0; }
            if (*file).Pos + (size as i64) > 262144 { return 0; }
            std::ptr::copy_nonoverlapping(buf as *const u8, (*f).Data.as_mut_ptr().cast::<u8>().add((*file).Pos as usize), size as usize);
            (*file).Pos += size as i64;
            if (*file).Pos > (*f).Len { (*f).Len = (*file).Pos; }
            return size;
        }
        if !(*this).Next.is_null() { return Pipe::Put((*this).Next, buf, size); }
        size
    }
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, buf: *mut c_void, size: i32) -> i32 {
        if (*this).IsFile {
            let file = (*this).File;
            if file.is_null() { return 0; }
            let f = cnc_mem_find((*file).Name.as_ptr(), false);
            if f.is_null() { return 0; }
            let avail = ((*f).Len - (*file).Pos).max(0);
            let n = (size as i64).min(avail) as usize;
            std::ptr::copy_nonoverlapping((*f).Data.as_ptr().cast::<u8>().add((*file).Pos as usize), buf as *mut u8, n);
            (*file).Pos += n as i64;
            return n as i32;
        }
        if !(*this).Next.is_null() { return Straw::Get((*this).Next, buf, size); }
        0
    }
}
unsafe fn heap_save_common(name: &str, id: i32, file: *mut Pipe, fail: bool) -> bool {
    CNC_Record_Str(&format!("Save:{}", name));
    if fail { return false; }
    Pipe::Put(file, &raw const id as *const c_void, 4) == 4
}
unsafe fn heap_load_common(name: &str, id: i32, file: *mut Straw, fail: bool) -> bool {
    CNC_Record_Str(&format!("Load:{}", name));
    if fail { return false; }
    let mut v = 0i32;
    if Straw::Get(file, &raw mut v as *mut c_void, 4) != 4 { return false; }
    v == id
}
impl HeapStub {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool {
        let name = if (*this).Name.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr((*this).Name).to_string_lossy().into_owned() };
        heap_save_common(&name, (*this).Id, file, (*this).FailSave)
    }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool {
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
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("Layer", 900, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("Layer", 900, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Layer"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Layer"); }
}
impl MapClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("Map", 800, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("Map", 800, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Map"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Map"); }
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, shape: *const i16) {
        CNC_Record_Str(&format!("Set_Cursor_Shape:{}", if shape.is_null() { 0 } else { 1 }));
    }
    pub unsafe fn Init_IO(this: *mut Self) { CNC_Record_Str("Map.Init_IO"); }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, v: bool) {
        CNC_Record_Str(&format!("Flag_To_Redraw:{}", if v { 1 } else { 0 }));
    }
    pub unsafe fn Reload_Sidebar(this: *mut Self) { CNC_Record_Str("Map.Reload_Sidebar"); }
}
impl LogicClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("Logic", 910, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("Logic", 910, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Logic"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Logic"); }
}
impl ScoreClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("Score", 920, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("Score", 920, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Score"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Score"); }
}
impl BaseClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("Base", 930, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("Base", 930, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Base"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Base"); }
}
impl ChronalVortexClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("ChronalVortex", 940, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("ChronalVortex", 940, file, false) }
}
impl SessionClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> i32 { if heap_save_common("Session", 950, file, false) { 1 } else { 0 } }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> i32 { if heap_load_common("Session", 950, file, false) { 1 } else { 0 } }
    pub unsafe fn Read_Scenario_Descriptions(this: *mut Self) { CNC_Record_Str("Session.Read_Scenario_Descriptions"); }
}
impl RuleClass {
    pub unsafe fn General(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.General"); }
    pub unsafe fn Recharge(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Recharge"); }
    pub unsafe fn AI(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.AI"); }
    pub unsafe fn Powerups(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Powerups"); }
    pub unsafe fn Land_Types(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Land_Types"); }
    pub unsafe fn Themes(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Themes"); }
    pub unsafe fn IQ(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.IQ"); }
    pub unsafe fn Objects(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Objects"); }
    pub unsafe fn Difficulty(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Difficulty"); }
}
impl ThemeClass {
    pub unsafe fn Queue_Song(this: *mut Self, theme: ThemeType) {
        CNC_Record_Str(&format!("Queue_Song:{}", theme as i32));
    }
}
impl CCINIClass {
    pub unsafe fn Load(this: *mut Self, file: CCFileClass, flag: bool) -> i32 {
        let mut s = String::new();
        let mut i = 0; while i < 64 && file.Name[i] != 0 { s.push(file.Name[i] as u8 as char); i += 1; }
        CNC_Record_Str(&format!("CCINI.Load:{}:{}", s, if flag { 1 } else { 0 }));
        1
    }
}
'''
APPEND += r'''
impl CarryoverClass {
    pub unsafe fn Get_Next(this: *const Self) -> *const c_void {
        let mut n: *mut CarryoverClass = std::ptr::null_mut();
        std::ptr::copy_nonoverlapping((*this).Pad.as_ptr(), &raw mut n as *mut *mut CarryoverClass as *mut c_char, std::mem::size_of::<*mut CarryoverClass>());
        n as *const c_void
    }
    pub unsafe fn Remove(this: *mut Self) { CNC_Record_Str("Carryover.Remove"); }
    pub unsafe fn Zap(this: *mut Self) { CNC_Record_Str("Carryover.Zap"); }
    pub unsafe fn Add_Tail(this: *mut Self, other: *mut CarryoverClass) {
        CNC_Record_Str("Carryover.Add_Tail");
        std::ptr::write_bytes((*this).Pad.as_mut_ptr(), 0, 8);
        let mut tail = other;
        loop {
            let nxt = CarryoverClass::Get_Next(tail as *const CarryoverClass) as *mut CarryoverClass;
            if nxt.is_null() { break; }
            tail = nxt;
        }
        std::ptr::copy_nonoverlapping(&raw const this as *const *mut CarryoverClass as *const c_char, (*tail).Pad.as_mut_ptr(), std::mem::size_of::<*mut CarryoverClass>());
    }
}
impl ObjectTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, _a: bool) -> *const i16 {
        static LIST: [i16; 2] = [0, 32767];
        LIST.as_ptr()
    }
}
pub static mut CNC_AS_OBJ: std::cell::LazyCell<ObjectClass> =
    std::cell::LazyCell::new(|| ObjectClass::default());
pub unsafe fn As_Object_88(target: i64) -> *mut ObjectClass {
    let o = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AS_OBJ);
    o.ITarget = target;
    &raw mut *o
}
pub static mut CNC_AS_TRIG: std::cell::LazyCell<TriggerClass> =
    std::cell::LazyCell::new(|| TriggerClass::default());
pub unsafe fn As_Trigger_81(target: i64) -> *mut TriggerClass {
    let o = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AS_TRIG);
    o.ITarget = target;
    &raw mut *o
}
pub static mut CNC_HOUSE_TYPES_SL: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|i| {
        let names: [&[u8]; 20] = [b"Spain\0", b"Greece\0", b"USSR\0", b"England\0", b"Ukraine\0", b"Germany\0", b"France\0", b"Turkey\0", b"GoodGuy\0", b"BadGuy\0", b"Neutral\0", b"Special\0", b"Multi1\0", b"Multi2\0", b"Multi3\0", b"Multi4\0", b"Multi5\0", b"Multi6\0", b"Multi7\0", b"Multi8\0"];
        let mut h = HouseTypeClass::default();
        h.House = i as HousesType;
        h.IniName = names[i].as_ptr() as *const c_char;
        h
    }));
pub static mut CNC_HOUSE_OBJS_SL: std::cell::LazyCell<[HouseClass; 20]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|i| {
        let names: [&[u8]; 20] = [b"Spain", b"Greece", b"USSR", b"England", b"Ukraine", b"Germany", b"France", b"Turkey", b"GoodGuy", b"BadGuy", b"Neutral", b"Special", b"Multi1", b"Multi2", b"Multi3", b"Multi4", b"Multi5", b"Multi6", b"Multi7", b"Multi8"];
        let mut h = HouseClass::default();
        h.ActLike = i as HousesType;
        let n = names[i];
        let mut k = 0; while k < n.len() && k < 8 { h.IniName[k] = n[k] as c_char; k += 1; }
        h
    }));
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        let objs = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_OBJS_SL);
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES_SL);
        if (h as i32) < 0 || (h as i32) >= 20 { return std::ptr::null_mut(); }
        objs[h as usize].Class = &raw mut types[h as usize];
        &raw mut objs[h as usize]
    }
    pub unsafe fn Init_Unit_Trackers(this: *mut Self) { CNC_Record_Str("Init_Unit_Trackers"); }
}
fn cnc_mk_techno2(name: &[u8], rtti: RTTIType, itype: i32) -> TechnoTypeClass {
    let mut t = TechnoTypeClass::default();
    let mut i = 0; while i < name.len() && i < 8 { t.IniName[i] = name[i] as c_char; i += 1; }
    t.IRTTI = rtti; t.IType = itype; t
}
pub static mut CNC_INF_TABLE_SL: std::cell::LazyCell<[InfantryTypeClass; 24]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 24] = [b"E1", b"E2", b"E3", b"E4", b"ENGY", b"TANY", b"SPY", b"THIEF", b"MEDIC", b"GENERAL", b"DOG", b"C1", b"C2", b"C3", b"C4", b"C5", b"C6", b"C7", b"C8", b"C9", b"C10", b"EINSTEIN", b"DELPHI", b"CHAN"];
    std::array::from_fn(|i| {
        let mut a = InfantryTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_INFANTRYTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_INFANTRYTYPE; a.IType = i as i32; a.Type = i as InfantryType;
        a
    })
});
pub static mut CNC_UNIT_TABLE_SL: std::cell::LazyCell<[UnitTypeClass; 14]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 14] = [b"HTNK", b"MTNK", b"MTNK2", b"LTNK", b"APC", b"MINELAY", b"JEEP", b"HARV", b"ARTY", b"MRJ", b"MGG", b"MCV", b"V2RL", b"TRUCK"];
    std::array::from_fn(|i| {
        let mut a = UnitTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_UNITTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_UNITTYPE; a.IType = i as i32; a.Type = i as UnitType;
        a
    })
});
pub static mut CNC_AIR_TABLE_SL: std::cell::LazyCell<[AircraftTypeClass; 7]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 7] = [b"TRAN", b"BADGER", b"U2", b"MIG", b"YAK", b"LONGBOW", b"HIND"];
    std::array::from_fn(|i| {
        let mut a = AircraftTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_AIRCRAFTTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; a.IType = i as i32; a.Type = i as AircraftType;
        a
    })
});
pub static mut CNC_BLD_TABLE_SL: std::cell::LazyCell<[BuildingTypeClass; 65]> = std::cell::LazyCell::new(|| {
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
pub unsafe fn Call_Back_63() { CNC_Record_Str("Call_Back"); }
pub unsafe fn Clear_Scenario_76() { CNC_Record_Str("Clear_Scenario"); }
pub unsafe fn Force_CD_Available_78(cd: i32) -> bool {
    CNC_Record_Str(&format!("Force_CD_Available:{}", cd));
    CNC_FORCE_CD != 0
}
pub unsafe fn Prog_End_85(msg: *const c_char, alert: bool) {
    let s = if msg.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr(msg).to_string_lossy().into_owned() };
    CNC_Record_Str(&format!("Prog_End:{}:{}", s, if alert { 1 } else { 0 }));
}
pub unsafe fn DLLSave_71(_file: *mut Pipe) -> bool { CNC_Record_Str("DLLSave"); true }
pub unsafe fn DLLLoad_75(_file: *mut Straw) -> bool { CNC_Record_Str("DLLLoad"); true }
pub unsafe fn DLL_Code_Pointers_86() { CNC_Record_Str("DLL_Code_Pointers"); }
pub unsafe fn DLL_Decode_Pointers_87() { CNC_Record_Str("DLL_Decode_Pointers"); }
pub unsafe fn Post_Load_Game_84(load_net: i32) { CNC_Record_Str(&format!("Post_Load_Game:{}", load_net)); }
pub unsafe fn Emergency_Exit_79(code: i32) { CNC_Record_Str(&format!("Emergency_Exit:{}", code)); }
pub unsafe fn Text_String_91(_id: i32) -> *const c_char { c"Computer".as_ptr() }
pub static mut CNC_IS_COUNTERSTRIKE: i32 = 0;
pub unsafe fn Is_Mission_Counterstrike_77(_f: *mut c_char) -> bool { CNC_Record_Str("Is_Mission_Counterstrike"); CNC_IS_COUNTERSTRIKE != 0 }
pub unsafe fn Get_CD_Index_80(drive: i32, minimum: i32) -> i32 { CNC_Record_Str(&format!("Get_CD_Index:{}:{}", drive, minimum)); 0 }
pub unsafe fn cpp2rust_exit(code: i32) -> ! { std::process::exit(code); }
pub static mut CNC_HEAP_NAMES_INIT: bool = false;
pub unsafe fn CNC_HeapNames_Init() {
    if CNC_HEAP_NAMES_INIT { return; }
    CNC_HEAP_NAMES_INIT = true;
    let defs: [&[u8]; 17] = [b"Houses\0", b"TeamTypes\0", b"Teams\0", b"TriggerTypes\0", b"Triggers\0", b"Aircraft\0", b"Anims\0", b"Buildings\0", b"Bullets\0", b"Infantry\0", b"Overlays\0", b"Smudges\0", b"Templates\0", b"Terrains\0", b"Units\0", b"Factories\0", b"Vessels\0"];
    let heaps: [*mut HeapStub; 17] = [
        std::cell::LazyCell::force_mut(&mut *&raw mut Houses_18),
        std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19),
        std::cell::LazyCell::force_mut(&mut *&raw mut Teams_20),
        std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_21),
        std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_22),
        std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_23),
        std::cell::LazyCell::force_mut(&mut *&raw mut Anims_24),
        std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_25),
        std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_26),
        std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_27),
        std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_28),
        std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_29),
        std::cell::LazyCell::force_mut(&mut *&raw mut Templates_30),
        std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_31),
        std::cell::LazyCell::force_mut(&mut *&raw mut Units_32),
        std::cell::LazyCell::force_mut(&mut *&raw mut Factories_33),
        std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_34),
    ];
    let ids: [i32; 17] = [100,101,102,115,103,104,105,106,107,108,109,110,111,112,113,114,116];
    for (i, n) in defs.iter().enumerate() {
        let h = &mut *heaps[i];
        h.Name = n.as_ptr() as *const c_char;
        h.Id = ids[i];
    }
}
'''
APPEND += r'''
pub static mut Map_14: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| MapClass::default());
pub static mut Logic_15: std::cell::LazyCell<LogicClass> = std::cell::LazyCell::new(|| LogicClass::default());
pub static mut Score_16: std::cell::LazyCell<ScoreClass> = std::cell::LazyCell::new(|| ScoreClass::default());
pub static mut Base_17: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| BaseClass::default());
pub static mut Houses_18: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut TeamTypes_19: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Teams_20: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut TriggerTypes_21: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Triggers_22: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Aircraft_23: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Anims_24: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Buildings_25: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Bullets_26: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Infantry_27: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Overlays_28: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Smudges_29: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Templates_30: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Terrains_31: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Units_32: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Factories_33: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Vessels_34: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut CurrentObject_35: std::cell::LazyCell<SelectedObjectsType> = std::cell::LazyCell::new(|| SelectedObjectsType::default());
pub static mut PlayerPtr_36: std::cell::LazyCell<*mut HouseClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Frame_37: std::cell::LazyCell<i64> = std::cell::LazyCell::new(|| 0);
pub static mut BuildLevel_38: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut RunningAsDLL_39: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut RequiredCD_40: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| -2);
pub static mut ScenarioInit_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Whom_42: std::cell::LazyCell<HousesType> = std::cell::LazyCell::new(|| HousesType_HOUSE_NONE);
pub static mut Scen_43: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| ScenarioClass::default());
pub static mut Session_44: std::cell::LazyCell<SessionClass> = std::cell::LazyCell::new(|| SessionClass::default());
pub static mut Special_45: std::cell::LazyCell<SpecialClass> = std::cell::LazyCell::new(|| SpecialClass::default());
pub static mut Options_46: std::cell::LazyCell<GameOptionsClass> = std::cell::LazyCell::new(|| GameOptionsClass::default());
pub static mut Rule_47: std::cell::LazyCell<RuleClass> = std::cell::LazyCell::new(|| RuleClass::default());
pub static mut RuleINI_48: std::cell::LazyCell<CCINIClass> = std::cell::LazyCell::new(|| CCINIClass::default());
pub static mut Theme_49: std::cell::LazyCell<ThemeClass> = std::cell::LazyCell::new(|| ThemeClass::default());
pub static mut Carryover_50: std::cell::LazyCell<*mut CarryoverClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut MapTriggers_51: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> = std::cell::LazyCell::new(|| DynamicVectorClass_TriggerClass_ptr_::default());
pub static mut LogicTriggers_52: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> = std::cell::LazyCell::new(|| DynamicVectorClass_TriggerClass_ptr_::default());
pub static mut HouseTriggers_53: std::cell::LazyCell<[DynamicVectorClass_TriggerClass_ptr_; 20]> = std::cell::LazyCell::new(|| std::array::from_fn(|_| DynamicVectorClass_TriggerClass_ptr_::default()));
pub static mut ChronalVortex_54: std::cell::LazyCell<ChronalVortexClass> = std::cell::LazyCell::new(|| ChronalVortexClass::default());
pub static mut IsTanyaDead_55: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut SaveTanya_56: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut Debug_Unshroud_57: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut Seed_58: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut GameVersion_59: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| 0);
pub static mut FastKey_11: std::cell::LazyCell<[c_char; 64]> = std::cell::LazyCell::new(|| [0; 64]);
pub static mut _staging_buffer_12: std::cell::LazyCell<[c_char; 4096]> = std::cell::LazyCell::new(|| [0; 4096]);
'''
if __name__ == "__main__":
    main()
