#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/CONQUER.CPP.
Hoists ObjectClass/TechnoTypeClass fields into flattened structs,
defines every suffixed LazyCell global (storage, type/house tables,
TD byte palettes, heaps, trap object), supplies stub-TU free
functions and HouseClass::As_Pointer with conquer_tdstub.cpp
semantics. Usage: patch_conquer_td_output.py IN.rs OUT.rs
"""
import re, sys
from pathlib import Path
def fail(m): print(f"patch_conquer_td: {m}", file=sys.stderr); raise SystemExit(1)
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
    for n in ["pub struct ObjectClass", "Main_Game_221", "KN_To_Facing_262", "Map_148", "CurrentObject_125"]:
        if n not in text: fail(f"missing marker {n}")
    obj_fields = [ln for _, ln in field_lines(struct_body(text, "ObjectClass"))]
    for derived in ["TechnoClass", "FootClass", "BuildingClass", "UnitClass", "InfantryClass", "AircraftClass", "AnimClass", "BulletClass"]:
        marker = f"pub struct {derived} {{"
        at = text.index(marker) + len(marker)
        text = text[:at] + "\n    " + ",\n    ".join(obj_fields) + ",\n" + text[at:]
    tech_fields = [ln for _, ln in field_lines(struct_body(text, "TechnoTypeClass"))]
    for derived in ["UnitTypeClass", "BuildingTypeClass", "InfantryTypeClass", "AircraftTypeClass"]:
        marker = f"pub struct {derived} {{"
        at = text.index(marker) + len(marker)
        text = text[:at] + "\n    " + ",\n    ".join(tech_fields) + ",\n" + text[at:]
    text, n1 = re.subn(r"(ObjectClass::\w+\()&raw mut \(\*(\w+)\)([,)])", r"\1&raw mut (*\2) as *mut ObjectClass\3", text)
    text, n2 = re.subn(r"(ObjectClass::\w+\()&raw const \(\*(\w+)\)([,)])", r"\1&raw const (*\2) as *const ObjectClass\3", text)
    for tn, en in [("UnitTypeClass", "UnitType"), ("BuildingTypeClass", "StructType"), ("InfantryTypeClass", "InfantryType"), ("AircraftTypeClass", "AircraftType")]:
        pat = f"return (unsafe {{ {tn}::As_Reference(((id) as {en})) }});"
        rep = f"return (unsafe {{ {tn}::As_Reference(((id) as {en})) as *const TechnoTypeClass }});"
        if pat not in text: fail(f"Fetch cast site missing: {tn}")
        text = text.replace(pat, rep)
    # VK_HOME fallthrough into VK_H body (cpp2rust drops fallthrough):
    # duplicate the VK_H arm body at the end of the VK_HOME arm.
    home_guard = "__v if __v == 36 => {"
    h_guard = "__v if __v == 72 => {"
    hi = text.find(home_guard); hj = text.find(h_guard, hi)
    if hi < 0 or hj < 0: fail("VK_HOME/VK_H arms missing")
    h_body_start = hj + len(h_guard)
    h_end = text.find("\n        __v if", h_body_start)
    if h_end < 0: fail("VK_H arm end missing")
    h_body = text[h_body_start:h_end]
    h_body = h_body[:h_body.rfind('}')]
    home_close = text.rfind("\n        }", hi, hj)
    if home_close < 0: fail("VK_HOME arm close missing")
    text = text[:home_close] + h_body + text[home_close:]
    text = text.replace("(basename).into()", "cnc_conquer_crt_str(basename)")
    text = text.replace("(base).into()", "cnc_conquer_crt_str(base)")
    text = text.replace("(name).into()", "cnc_conquer_crt_str(name as *const c_char)")
    text, n6 = re.subn(r"\(\(\*std::cell::LazyCell::force_mut\(&mut \*&\s*raw mut Theaters_217\)\)\s*\[\(theater\) as usize\]\s*\.Root\)\s*\.into\(\)",
                       r"cnc_conquer_crt_str(((*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_217))[(theater) as usize].Root))", text)
    text, n7 = re.subn(r"\((unsafe \{\s*IPXManagerClass::Connection_Name\(.*?\)\s*\})\)\s*\.into\(\)",
                       r"cnc_conquer_crt_str(\1)", text, flags=re.S)
    # cpp2rust switch! macro sites -> labeled blocks (2 sites);
    # unlabeled arm breaks become break 'switch, loop breaks stay.
    for _ in range(2):
        i = text.find("switch!(")
        if i < 0: break
        j = text.index("(", i)
        depth = 0; k = j
        while k < len(text):
            if text[k] == '(': depth += 1
            elif text[k] == ')':
                depth -= 1
                if depth == 0: break
            k += 1
        text = text[:i] + "'switch: {" + text[j+1:k] + "}" + text[k+1:]
        start = i
        # find end of labeled block (matching brace of 'switch: {')
        b = text.index("{", start)
        d = 0; e = b
        while e < len(text):
            if text[e] == '{': d += 1
            elif text[e] == '}':
                d -= 1
                if d == 0: break
            e += 1
        seg = text[start:e+1]
        stack = ['S']; bound = 0; out = []; idx = 0
        while idx < len(seg):
            ch = seg[idx]
            if ch == '{':
                head = seg[bound:idx]
                if head.rstrip().endswith('=>'): stack.append('A')
                elif re.search(r"\b(for|while|loop)\b", head) and not head.rstrip().endswith('=>'): stack.append('L')
                elif 'match' in head: stack.append('M')
                else: stack.append('B')
                out.append(ch); bound = idx + 1; idx += 1
            elif ch == '}':
                if len(stack) > 1: stack.pop()
                out.append(ch); bound = idx + 1; idx += 1
            elif ch == ';':
                out.append(ch); bound = idx + 1; idx += 1
            elif seg.startswith('break;', idx) and 'L' not in stack:
                out.append("break 'switch;"); idx += 6; bound = idx
            else:
                out.append(ch); idx += 1
        text = text[:start] + ''.join(out) + text[e+1:]
    text = text.replace("::libc::SEEK_END", "2")
    # TD Color_Cycle memmoves overlap by design (byte rotation);
    # copy_nonoverlapping aborts on overlap in debug builds.
    text = text.replace("copy_nonoverlapping", "copy")
    text, n8 = re.subn(r"\(\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&\s*raw mut GPacket_141,\s*\)\)\s*\.Name\s*\.as_mut_ptr\(\)\)\s*\.into\(\)",
                       r"cnc_conquer_crt_str(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141)).Name.as_mut_ptr() as *const c_char))", text)
    text, n9 = re.subn(r"\(\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&\s*raw mut GPacket_141,\s*\)\)\s*\.Message\s*\.Buf\s*\.as_mut_ptr\(\)\)\s*\.into\(\)",
                       r"cnc_conquer_crt_str(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141)).Message.Buf.as_mut_ptr() as *const c_char))", text)
    # TrapThis comparisons: cast to the heap element type being compared
    out = []; pos = 0
    for m in re.finditer(r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&\s*raw mut TrapThis_135,\s*\)\)", text):
        back = text[max(0, m.start()-400):m.start()]
        hm = None
        for hm2 in re.finditer(r"(Aircraft|Anim|Building|Bullet|Infantry|Unit)Heap::", back):
            hm = hm2
        out.append(text[pos:m.end()])
        if hm: out.append(f" as *mut {hm.group(1)}Class")
        pos = m.end()
    out.append(text[pos:])
    text = ''.join(out)
    text = text.rstrip() + APPEND
    if text.count("{") != text.count("}"): fail("braces unbalanced")
    Path(dst).write_text(text)
    print(f"patch_conquer_td: {src} -> {dst} ok")

APPEND = r'''
// ---- globals storage, tables, stub-TU free functions (patch-restored) ----
pub static mut CNC_InitGame_Result: i32 = 1;
pub static mut CNC_SelectGame_Count: i32 = 0;
pub static mut CNC_Rec_QueueAI_Plain: i32 = 0;
pub static mut CNC_Rec_SpeakAI_Plain: i32 = 0;
pub static mut CNC_Rec_PlayMovieGlyphX_Plain: i32 = 0;
pub static mut CNC_Rec_DLLDraw_Plain: i32 = 0;
pub static mut CNC_Rec_GlyphDebug_Plain: i32 = 0;
pub static mut CNC_Rec_PaletteSet_Plain: i32 = 0;
pub static mut CNC_Rec_FadePalette_Plain: i32 = 0;
pub static mut CNC_Rec_CCDebug_Plain: i32 = 0;
pub static mut CNC_Rec_ShutdownNetwork_Plain: i32 = 0;
pub static mut CNC_Rec_UninitGame_Plain: i32 = 0;
pub static mut CNC_Rec_FreeScen_Plain: i32 = 0;
pub static mut CNC_HouseTypeTable_Rust: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| unsafe { std::mem::zeroed::<HouseTypeClass>() }));
macro_rules! cnc_lazy_zeroed { ($name:ident, $t:ty) => {
    pub static mut $name: std::cell::LazyCell<$t> =
        std::cell::LazyCell::new(|| unsafe { std::mem::zeroed::<$t>() });
} }
cnc_lazy_zeroed!(Aircraft_129, AircraftHeap);
cnc_lazy_zeroed!(Anims_130, AnimHeap);
cnc_lazy_zeroed!(BlackPalette_119, [u8; 768]);
cnc_lazy_zeroed!(Buildings_126, BuildingHeap);
cnc_lazy_zeroed!(Bullets_131, BulletHeap);
cnc_lazy_zeroed!(CNC_AircraftTypeTable_123, [AircraftTypeClass; 5]);
cnc_lazy_zeroed!(CNC_BuildingTypeTable_121, [BuildingTypeClass; 64]);
cnc_lazy_zeroed!(CNC_HouseTable_124, [HouseClass; 10]);
cnc_lazy_zeroed!(CNC_InfantryTypeTable_122, [InfantryTypeClass; 20]);
cnc_lazy_zeroed!(CNC_Rec_Blit_111, i32);
cnc_lazy_zeroed!(CNC_Rec_CenterMap_93, i32);
cnc_lazy_zeroed!(CNC_Rec_DrawLine_113, i32);
cnc_lazy_zeroed!(CNC_Rec_FlagRedraw_94, i32);
cnc_lazy_zeroed!(CNC_Rec_HelpText_96, i32);
cnc_lazy_zeroed!(CNC_Rec_MouseErase_106, i32);
cnc_lazy_zeroed!(CNC_Rec_OutListAdd_95, i32);
cnc_lazy_zeroed!(CNC_Rec_PrevNext_108, i32);
cnc_lazy_zeroed!(CNC_Rec_RecordRead_102, i32);
cnc_lazy_zeroed!(CNC_Rec_RecordWrite_101, i32);
cnc_lazy_zeroed!(CNC_Rec_Select_91, i32);
cnc_lazy_zeroed!(CNC_Rec_SetTactical_107, i32);
cnc_lazy_zeroed!(CNC_Rec_TextureFill_112, i32);
cnc_lazy_zeroed!(CNC_Rec_ThemeAI_98, i32);
cnc_lazy_zeroed!(CNC_Rec_ThemeStop_97, i32);
cnc_lazy_zeroed!(CNC_Rec_Unselect_92, i32);
cnc_lazy_zeroed!(CNC_UnitTypeTable_120, [UnitTypeClass; 22]);
cnc_lazy_zeroed!(CommProtocol_202, i32);
cnc_lazy_zeroed!(ConnectionLost_182, bool);
cnc_lazy_zeroed!(CurrentObject_125, ObjectVector);
cnc_lazy_zeroed!(DDEServer_152, DDEClass);
cnc_lazy_zeroed!(Debug_Check_Map_178, bool);
cnc_lazy_zeroed!(Debug_Flag_176, bool);
cnc_lazy_zeroed!(Debug_Map_177, bool);
cnc_lazy_zeroed!(Debug_Trap_Check_Heap_179, bool);
cnc_lazy_zeroed!(DesiredFrameRate_203, i32);
cnc_lazy_zeroed!(EndCountDown_208, i32);
cnc_lazy_zeroed!(FrameTimer_212, CountDownTimerClass);
cnc_lazy_zeroed!(Frame_187, u64);
cnc_lazy_zeroed!(GAddress_143, IPXAddressClass);
cnc_lazy_zeroed!(GPacket_141, GPacketStruct);
cnc_lazy_zeroed!(GPacketlen_142, i32);
cnc_lazy_zeroed!(GProductID_144, i32);
cnc_lazy_zeroed!(GamePalette_118, [u8; 768]);
cnc_lazy_zeroed!(GameStatisticsPacketSent_180, bool);
cnc_lazy_zeroed!(GameToPlay_190, GameType);
cnc_lazy_zeroed!(GeneralMix_215, *mut MixFileClass);
cnc_lazy_zeroed!(HidPage_159, GraphicBufferClass);
cnc_lazy_zeroed!(HiddenPage_160, GraphicBufferClass);
cnc_lazy_zeroed!(Infantry_128, InfantryHeap);
cnc_lazy_zeroed!(Ipx_147, IPXManagerClass);
cnc_lazy_zeroed!(LastMessage_211, [c_char; 80]);
cnc_lazy_zeroed!(LogicPage_158, *mut GraphicBufferClass);
cnc_lazy_zeroed!(Logic_155, LogicClass);
cnc_lazy_zeroed!(MPlayerColorIdx_196, i32);
cnc_lazy_zeroed!(MPlayerGameName_200, [c_char; 80]);
cnc_lazy_zeroed!(MPlayerGhosts_199, bool);
cnc_lazy_zeroed!(MPlayerMax_195, i32);
cnc_lazy_zeroed!(MPlayerObiWan_198, bool);
cnc_lazy_zeroed!(MPlayerTColors_197, [i32; 8]);
cnc_lazy_zeroed!(Map_148, DisplayClass);
cnc_lazy_zeroed!(MessageAddress_194, IPXAddressClass);
cnc_lazy_zeroed!(Messages_139, MessageClass);
cnc_lazy_zeroed!(ModemService_201, bool);
cnc_lazy_zeroed!(MoviesMix_214, *mut MixFileClass);
cnc_lazy_zeroed!(NetProtect_210, bool);
cnc_lazy_zeroed!(Options_150, OptionsClass);
cnc_lazy_zeroed!(OutList_136, EventVector);
cnc_lazy_zeroed!(PacketLater_181, *mut c_void);
cnc_lazy_zeroed!(PlaybackGame_191, bool);
cnc_lazy_zeroed!(PlayerLoses_173, bool);
cnc_lazy_zeroed!(PlayerPtr_157, *mut HouseClass);
cnc_lazy_zeroed!(PlayerRestarts_174, bool);
cnc_lazy_zeroed!(PlayerWins_172, bool);
cnc_lazy_zeroed!(ProcessFrames_207, u64);
cnc_lazy_zeroed!(ProcessTicks_206, u64);
cnc_lazy_zeroed!(ProcessTimer_213, CountDownTimerClass);
cnc_lazy_zeroed!(RecordFile_138, CCFileClass);
cnc_lazy_zeroed!(RecordGame_192, bool);
cnc_lazy_zeroed!(RunningAsDLL_168, bool);
cnc_lazy_zeroed!(SampleType_186, i32);
cnc_lazy_zeroed!(ScenarioInit_169, i32);
cnc_lazy_zeroed!(Score_156, ScoreClass);
cnc_lazy_zeroed!(ScoreMix_216, *mut MixFileClass);
cnc_lazy_zeroed!(SeenBuff_161, GraphicBufferClass);
cnc_lazy_zeroed!(SpareTicks_188, i32);
cnc_lazy_zeroed!(SpecialDialog_189, SpecialDialogType);
cnc_lazy_zeroed!(SuperRecord_193, bool);
cnc_lazy_zeroed!(SysMemPage_162, GraphicBufferClass);
cnc_lazy_zeroed!(Theme_149, ThemeClass);
cnc_lazy_zeroed!(TotalLocks_184, i32);
cnc_lazy_zeroed!(TrapCheckHeap_205, bool);
cnc_lazy_zeroed!(TrapCoord_134, u64);
cnc_lazy_zeroed!(TrapFrame_204, u64);
cnc_lazy_zeroed!(TrapObjType_133, RTTIType);
cnc_lazy_zeroed!(TrapObject_132, TrapObjectStruct);
cnc_lazy_zeroed!(TrapThis_135, *mut ObjectClass);
cnc_lazy_zeroed!(Units_127, UnitHeap);
cnc_lazy_zeroed!(Views_167, [u64; 4]);
cnc_lazy_zeroed!(VisiblePage_163, GraphicBufferClass);
cnc_lazy_zeroed!(WWMouse_154, *mut WWMouseClass);
cnc_lazy_zeroed!(WindowList_166, [[i32; 4]; 9]);
cnc_lazy_zeroed!(_ShapeBuffer_164, *mut u8);
cnc_lazy_zeroed!(_ShapeBufferSize_165, u64);
pub static mut AllowVoice_175: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut GameActive_170: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut GameInFocus_171: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut NetOpen_209: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut SourceName_218: std::cell::LazyCell<[*const c_char; 11]> = std::cell::LazyCell::new(|| [
    b"North\0".as_ptr() as *const c_char, b"East\0".as_ptr() as *const c_char,
    b"South\0".as_ptr() as *const c_char, b"West\0".as_ptr() as *const c_char,
    b"Shipping\0".as_ptr() as *const c_char, b"Beach\0".as_ptr() as *const c_char,
    b"Air\0".as_ptr() as *const c_char, b"Visible\0".as_ptr() as *const c_char,
    b"EnemyBase\0".as_ptr() as *const c_char, b"HomeBase\0".as_ptr() as *const c_char,
    b"Ocean\0".as_ptr() as *const c_char,
]);
pub static mut Theaters_217: std::cell::LazyCell<[TheaterDataType; 4]> = std::cell::LazyCell::new(|| [
    TheaterDataType { Name: b"DESERT\0".as_ptr() as *const c_char, Root: b"DESERT\0".as_ptr() as *const c_char, Suffix: b"DES\0".as_ptr() as *const c_char },
    TheaterDataType { Name: b"JUNGLE\0".as_ptr() as *const c_char, Root: b"JUNGLE\0".as_ptr() as *const c_char, Suffix: b"JUN\0".as_ptr() as *const c_char },
    TheaterDataType { Name: b"TEMPERATE\0".as_ptr() as *const c_char, Root: b"TEMPERAT\0".as_ptr() as *const c_char, Suffix: b"TEM\0".as_ptr() as *const c_char },
    TheaterDataType { Name: b"WINTER\0".as_ptr() as *const c_char, Root: b"WINTER\0".as_ptr() as *const c_char, Suffix: b"WIN\0".as_ptr() as *const c_char },
]);
pub unsafe fn cnc_conquer_td_tables_init() {
    let units = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitTypeTable_120);
    for i in 0..22 { (*units)[i].IType = i as i32; (*units)[i].IRTTI = RTTIType_RTTI_UNITTYPE; (*units)[i].Type = i as UnitType; }
    let buildings = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BuildingTypeTable_121);
    for i in 0..64 { (*buildings)[i].IType = i as i32; (*buildings)[i].IRTTI = RTTIType_RTTI_BUILDINGTYPE; (*buildings)[i].Type = i as StructType; }
    let infantry = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryTypeTable_122);
    for i in 0..20 { (*infantry)[i].IType = i as i32; (*infantry)[i].IRTTI = RTTIType_RTTI_INFANTRYTYPE; (*infantry)[i].Type = i as InfantryType; }
    let aircraft = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AircraftTypeTable_123);
    for i in 0..5 { (*aircraft)[i].IType = i as i32; (*aircraft)[i].IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; (*aircraft)[i].Type = i as AircraftType; }
    let htypes = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTypeTable_Rust);
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTable_124);
    for i in 0..10 {
        (*htypes)[i].House = i as HousesType;
        (*houses)[i].Class = &raw mut (*htypes)[i];
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        let idx = h as i32;
        if idx < 0 || idx >= 10 { return std::ptr::null_mut(); }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTable_124);
        &raw mut (*houses)[idx as usize]
    }
}
impl PartialEq for IPXAddressClass {
    fn eq(&self, _other: &Self) -> bool { true }
}
pub unsafe fn cnc_conquer_crt_str(p: *const c_char) -> CrtArg { CrtArg::Str(p) }
pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
pub unsafe fn cnc_strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut d = dst;
    while *d != 0 { d = d.add(1); }
    let mut s = src;
    while *s != 0 { *d = *s; d = d.add(1); s = s.add(1); }
    *d = 0;
    dst
}
pub unsafe fn Get_Shape_Header_Data_298(ptr: *mut c_void) -> *mut c_void { ptr }
pub unsafe fn As_Object_329(target: i64) -> *mut ObjectClass {
    let cur = std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125);
    for i in 0..(*cur).N {
        let o = (*cur).P[i as usize];
        if !o.is_null() && (*o).TargetValue == target { return o; }
    }
    macro_rules! scan { ($heap:ident, $t:ty) => {{
        let heap = std::cell::LazyCell::force_mut(&mut *&raw mut $heap);
        for i in 0..(*heap).ActiveCount {
            let o: *mut $t = (*heap).P[i as usize];
            if !o.is_null() && (*o).TargetValue == target { return o as *mut ObjectClass; }
        }
    }} }
    scan!(Units_127, UnitClass);
    scan!(Infantry_128, InfantryClass);
    scan!(Aircraft_129, AircraftClass);
    scan!(Buildings_126, BuildingClass);
    scan!(Anims_130, AnimClass);
    scan!(Bullets_131, BulletClass);
    std::ptr::null_mut()
}
pub unsafe fn Init_Game_222(_argc: i32, _argv: *mut *mut c_char) -> bool { CNC_InitGame_Result != 0 }
pub unsafe fn Select_Game_224(_fade: bool) -> bool {
    if CNC_SelectGame_Count > 0 { CNC_SelectGame_Count -= 1; return true; }
    false
}
pub unsafe fn CCDebugString_223(_txt: *const c_char) { CNC_Rec_CCDebug_Plain += 1; }
pub unsafe fn Fade_Palette_To_225(_pal: *mut u8, _speed: i32, _unused: *mut c_void) { CNC_Rec_FadePalette_Plain += 1; }
pub unsafe fn Hide_Mouse_226() {}
pub unsafe fn Show_Mouse_227() {}
pub unsafe fn Register_Game_Start_Time_228() {}
pub unsafe fn Special_Dialog_230() {}
pub unsafe fn Surrender_Dialog_231() -> bool { false }
pub unsafe fn Send_Statistics_Packet_232() {}
pub unsafe fn Shutdown_Network_233() { CNC_Rec_ShutdownNetwork_Plain += 1; }
pub unsafe fn Free_Scenario_Descriptions_234() { CNC_Rec_FreeScen_Plain += 1; }
pub unsafe fn Uninit_Game_235() { CNC_Rec_UninitGame_Plain += 1; }
pub unsafe fn Queue_Options_238() {}
pub unsafe fn Text_String_243(_txt: i32) -> *const c_char { b"\0".as_ptr() as *const c_char }
pub unsafe fn Wait_Vert_Blank_249() {}
pub unsafe fn Set_Palette_250(_pal: *mut u8) { CNC_Rec_PaletteSet_Plain += 1; }
pub unsafe fn Speak_AI_252() { CNC_Rec_SpeakAI_Plain += 1; }
pub unsafe fn Destroy_Connection_253(_id: i32, _flag: i32) {}
pub unsafe fn Compute_Name_CRC_254(_name: *const c_char) -> u16 { 0 }
pub unsafe fn MPlayerID_To_ColorIndex_255(_id: i32) -> i32 { 0 }
pub unsafe fn Process_Global_Packet_256(_packet: *mut GPacketStruct, _addr: *mut IPXAddressClass) {}
pub unsafe fn Get_Mouse_State_264() -> bool { false }
pub unsafe fn Check_For_Focus_Loss_265() {}
pub unsafe fn Reallocate_Big_Shape_Buffer_266() {}
pub unsafe fn Queue_AI_269() { CNC_Rec_QueueAI_Plain += 1; }
pub unsafe fn Register_Game_End_Time_270() {}
pub unsafe fn Do_Win_271() {}
pub unsafe fn Do_Lose_272() {}
pub unsafe fn Do_Restart_273() {}
pub unsafe fn IRandom_274(_low: i32, _high: i32) -> i32 { 0 }
pub unsafe fn Computer_Message_275() {}
pub unsafe fn Play_Movie_GlyphX_286(_name: *const c_char, _theme: ThemeType) { CNC_Rec_PlayMovieGlyphX_Plain += 1; }
pub unsafe fn GlyphX_Debug_Print_287(_txt: *const c_char) { CNC_Rec_GlyphDebug_Plain += 1; }
pub unsafe fn Get_Build_Frame_Width_294(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Get_Build_Frame_Height_295(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Get_Build_Frame_Count_296(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Build_Frame_297(_shapefile: *const c_void, _shapenum: i32, _buffer: *mut c_void) -> u64 { 0 }
pub unsafe fn Get_Last_Frame_Length_300() -> i32 { 0 }
pub type VaArg = CrtArg;
pub unsafe fn Mono_Printf_301(_fmt: *const c_char, _args: Box<[VaArg]>) -> i32 { 0 }
pub unsafe fn Get_Key_302() -> i32 { 0 }
pub unsafe fn DLL_Draw_Intercept_304(_shape_number: i32, _x: i32, _y: i32, _width: i32, _height: i32, _flags: i32, _object: *mut ObjectClass, _shape_file_name: *const c_char, _override_owner: c_char, _scale: i32) { CNC_Rec_DLLDraw_Plain += 1; }
pub unsafe fn DLL_Draw_Pip_Intercept_308(_object: *const ObjectClass, _pip: i32) { CNC_Rec_DLLDraw_Plain += 1; }
pub unsafe fn DLL_Draw_Line_Intercept_310(_x: i32, _y: i32, _x1: i32, _y1: i32, _color: u8, _frame: i32) { CNC_Rec_DLLDraw_Plain += 1; }
pub unsafe fn Buffer_Frame_To_Page_311(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut c_char, _window: *mut GraphicViewPortClass, _flags: i32, _ghostdata: *const c_void, _fadingdata: *const c_void, _scale: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_312(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut c_char, _window: *mut GraphicViewPortClass, _flags: i32, _fadingdata: *const c_void, _scale: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_313(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut c_char, _window: *mut GraphicViewPortClass, _flags: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_314(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut c_char, _window: *mut GraphicViewPortClass, _flags: i32, _ghostdata: *const c_void, _predoffset: i32) {}
pub unsafe fn GetVolumeInformation_321(_root: *const c_char, _volume_name: *mut c_char, _size: u64, _serial: *mut u64, _max_len: *mut u64, _flags: *mut u64, _fs_name: *mut c_char, _fs_size: u64) -> i32 { 0 }
pub unsafe fn CreateFile_322(_name: *const c_char, _access: u64, _share: u64, _sec: *mut c_void, _disp: u64, _attr: u64, _tmpl: *mut c_void) -> *mut c_void { (-1_isize) as *mut c_void }
pub unsafe fn CloseHandle_323(_h: *mut c_void) -> i32 { 1 }
pub unsafe fn GetLastError_324() -> u64 { 0 }
'''

if __name__ == "__main__":
    main()
