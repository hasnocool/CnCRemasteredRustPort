#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/QUEUE.CPP.
Base fields hoisted by normalize --hierarchy (hoist_only pairs in
prepare_queue_td.py); this pass rewrites
libc::fprintf/printf to CrtArg-boxed shims, defines the extern globals
(LazyCell statics), EventClass constructors/Execute recorder, QueueClass
FIFO impls, and the ConnMan/Keyboard/Mono/Map/session recorder closure with
semantics identical to cpp/extracted/queue/queuestub.cpp.
Usage: patch_queue_output.py IN.rs OUT.rs
"""
import re, sys
from pathlib import Path

def fail(m):
    print(f"patch_queue: {m}", file=sys.stderr); raise SystemExit(1)

def split_args(s):
    args, depth, cur, i, instr, inchr, esc = [], 0, "", 0, False, False, False
    while i < len(s):
        c = s[i]
        if esc:
            cur += c; esc = False; i += 1; continue
        if c == "\\" and (instr or inchr):
            cur += c; esc = True; i += 1; continue
        if instr:
            cur += c
            if c == '"': instr = False
            i += 1; continue
        if inchr:
            cur += c
            if c == "'": inchr = False
            i += 1; continue
        if c == '"': instr = True; cur += c; i += 1; continue
        if c == "'": inchr = True; cur += c; i += 1; continue
        if c in "([{":
            depth += 1; cur += c; i += 1; continue
        if c in ")]}":
            depth -= 1; cur += c; i += 1; continue
        if c == "," and depth == 0:
            args.append(cur.strip()); cur = ""; i += 1; continue
        cur += c; i += 1
    if cur.strip(): args.append(cur.strip())
    return args

def find_close(s, open_idx):
    depth, instr, inchr, esc, i = 0, False, False, False, open_idx
    while i < len(s):
        c = s[i]
        if esc: esc = False; i += 1; continue
        if c == "\\" and (instr or inchr): esc = True; i += 1; continue
        if instr:
            if c == '"': instr = False
            i += 1; continue
        if inchr:
            if c == "'": inchr = False
            i += 1; continue
        if c == '"': instr = True
        elif c == "'": inchr = True
        elif c == "(": depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0: return i
        i += 1
    fail("unterminated call")

def wrap_arg(a):
    # cnc_sprintf renders CrtArg::Unsigned with %d/%i literally ("%0");
    # the shipped calls pass unsigned fields to %d, so widen them signed.
    if "MaxAhead" in a or "CommandCount" in a or ".Delay" in a:
        return f"CrtArg::Signed(({a}) as i64)"
    if "as_mut_ptr()" in a or ".as_ptr()" in a or "EventNames" in a or "::Name(" in a or "IniName" in a or "ColorNames" in a:
        return f"CrtArg::Str(({a}) as *const c_char)"
    return f"({a}).into()"

def rewrite_variadic(text, callee, shim, skip):
    while True:
        m = re.search(rf"(?<![\w:])libc::\s*{callee}\s*\(", text)
        if not m: return text
        open_idx = text.index("(", m.start())
        close_idx = find_close(text, open_idx)
        args = split_args(text[open_idx+1:close_idx])
        if len(args) < skip: fail(f"{callee} with {len(args)} args")
        head = ", ".join(args[:skip])
        rest = ", ".join(wrap_arg(a) for a in args[skip:])
        boxed = f"Box::new([{rest}])" if rest else "Box::new([] as [CrtArg; 0])"
        new = f"{shim}({head}, {boxed})"
        text = text[:m.start()] + new + text[close_idx+1:]

POSTLUDE = r'''
// ---- recorder closure + globals (patch-restored; mirrors queuestub.cpp) ----
pub static mut CNC_CONN_IDS: [i32; 8] = [0; 8];
pub static mut CNC_CONN_NUM: i32 = 0;
pub static mut CNC_CONN_SERVICE: i32 = 0;
pub static mut CNC_CONN_SENDN: i32 = 0;
pub static mut CNC_CONN_LASTLEN: i32 = 0;
pub static mut CNC_CONN_LASTACK: i32 = 0;
pub static mut CNC_CONN_SENT: [u8; 65536] = [0; 65536];
pub static mut CNC_CONN_SENTLEN: i32 = 0;
pub static mut CNC_RESP_TIME: u32 = 0;
pub static mut CNC_PRIV_SEND: i32 = 0;
pub static mut CNC_TIMING_RETRY: u32 = 0;
pub static mut CNC_TIMING_RETRIES: i32 = 0;
pub static mut CNC_TIMING_TIMEOUT: u32 = 0;
pub static mut CNC_IN_DATA: [[u8; 4096]; 16] = [[0; 4096]; 16];
pub static mut CNC_IN_LEN: [i32; 16] = [0; 16];
pub static mut CNC_IN_ID: [i32; 16] = [0; 16];
pub static mut CNC_IN_HEAD: i32 = 0;
pub static mut CNC_IN_TAIL: i32 = 0;
pub static mut CNC_KBD_CHECKKEYNUM: i32 = 0;
pub static mut CNC_KBD_GETKEY: i32 = 0;
pub static mut CNC_KBD_CHECKKEY: i32 = 0;
pub static mut CNC_KBD_GETKEYNUM: i32 = 0;
pub static mut CNC_MOUSE_X: i32 = 0;
pub static mut CNC_MOUSE_Y: i32 = 0;
pub static mut CNC_ERASEMOUSE_N: i32 = 0;
pub static mut CNC_MONO_EN: i32 = 0;
pub static mut CNC_MONO_DIS: i32 = 0;
pub static mut CNC_MONO_ENABLED: bool = false;
pub static mut CNC_MONO_PRINTN: i32 = 0;
pub static mut CNC_MONO_LAST: [c_char; 512] = [0; 512];
pub static mut CNC_MSGBOX_N: i32 = 0;
pub static mut CNC_MSGBOX_LAST: i32 = 0;
pub static mut CNC_DEBUGSTR_N: i32 = 0;
pub static mut CNC_DEBUGSTR_LAST: [c_char; 512] = [0; 512];
pub static mut CNC_CALLBACK_N: i32 = 0;
pub static mut CNC_RD_N: i32 = 0;
pub static mut CNC_RD_RECONN: i32 = 0;
pub static mut CNC_RD_FRESH: i32 = 0;
pub static mut CNC_RD_OLDEST: i32 = 0;
pub static mut CNC_RD_TIME: i32 = 0;
pub static mut CNC_DESTROYCONN_N: i32 = 0;
pub static mut CNC_KBDPROC_N: i32 = 0;
pub static mut CNC_KBDPROC_LAST: i32 = 0;
pub static mut CNC_STATS_N: i32 = 0;
pub static mut CNC_REC_BUF: [u8; 1048576] = [0; 1048576];
pub static mut CNC_REC_LEN: i32 = 0;
pub static mut CNC_REC_WPOS: i32 = 0;
pub static mut CNC_REC_RPOS: i32 = 0;
pub static mut CNC_MAP_INPUTN: i32 = 0;
pub static mut CNC_MAP_RENDERN: i32 = 0;
pub static mut CNC_MAP_REDRAWN: i32 = 0;
pub static mut CNC_MAP_KEY: i32 = 0;
pub static mut CNC_MAP_X: i32 = 0;
pub static mut CNC_MAP_Y: i32 = 0;
pub static mut CNC_EXEC_TYPE: [i32; 512] = [0; 512];
pub static mut CNC_EXEC_FRAME: [u32; 512] = [0; 512];
pub static mut CNC_EXEC_ID: [u32; 512] = [0; 512];
pub static mut CNC_EXEC_WHOM: [i32; 512] = [0; 512];
pub static mut CNC_EXEC_MISSION: [i32; 512] = [0; 512];
pub static mut CNC_EXEC_MPLAYER: [i32; 512] = [0; 512];
pub static mut CNC_EXEC_N: i32 = 0;
pub static mut CNC_TD_HOUSETYPES: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| unsafe { std::mem::zeroed::<HouseTypeClass>() }));
fn cnc_td_houses_init() -> [HouseClass; 10] {
    let mut arr: [HouseClass; 10] = unsafe { std::mem::zeroed() };
    let names: [&str; 10] = ["GoodGuy","BadGuy","Neutral","JP","Multi1","Multi2","Multi3","Multi4","Multi5","Multi6"];
    unsafe {
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSETYPES);
        for i in 0..10 {
            types[i].House = i as HousesType;
            let nb = names[i].as_bytes();
            for (j, b) in nb.iter().enumerate() { if j < 31 { types[i].IniName[j] = *b as c_char; } }
            types[i].IniName[31] = 0;
            arr[i].Class = &raw mut types[i];
            for (j, b) in nb.iter().enumerate() { if j < 31 { arr[i].IniName[j] = *b as c_char; } }
            arr[i].IniName[31] = 0;
        }
    }
    arr
}
pub static mut CNC_TD_HOUSES: std::cell::LazyCell<[HouseClass; 10]> =
    std::cell::LazyCell::new(|| cnc_td_houses_init());
fn cnc_td_houses_heap_init() -> HouseHeapClass {
    unsafe {
        let mut h: HouseHeapClass = std::mem::zeroed();
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSES);
        for i in 0..10 { h.Items[i] = &raw mut houses[i]; }
        h.Num = 10;
        h
    }
}
pub static mut CNC_TD_WWMOUSE: std::cell::LazyCell<WWMouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed::<WWMouseClass>() });
fn cnc_td_event_length_init() -> [u8; 27] {
    [
        0,
        ::std::mem::size_of::<anon_56>() as u8,
        ::std::mem::size_of::<anon_57>() as u8,
        ::std::mem::size_of::<anon_54>() as u8,
        ::std::mem::size_of::<anon_54>() as u8,
        0, 0,
        ::std::mem::size_of::<anon_62>() as u8,
        0,
        ::std::mem::size_of::<anon_56>() as u8,
        ::std::mem::size_of::<anon_61>() as u8,
        ::std::mem::size_of::<RTTIType>() as u8,
        ::std::mem::size_of::<RTTIType>() as u8,
        ::std::mem::size_of::<anon_54>() as u8,
        ::std::mem::size_of::<anon_63>() as u8,
        0,
        ::std::mem::size_of::<anon_55>() as u8,
        ::std::mem::size_of::<anon_54>() as u8,
        ::std::mem::size_of::<anon_54>() as u8,
        ::std::mem::size_of::<anon_53>() as u8,
        0, 0,
        ::std::mem::size_of::<u8>() as u8,
        ::std::mem::size_of::<anon_64>() as u8,
        ::std::mem::size_of::<anon_59>() as u8,
        ::std::mem::size_of::<anon_65>() as u8,
        ::std::mem::size_of::<anon_66>() as u8,
    ]
}
fn cnc_td_event_names_init() -> [*mut c_char; 27] {
    [
        c"EMPTY".as_ptr() as *mut c_char, c"ALLY".as_ptr() as *mut c_char,
        c"MEGAMISSION".as_ptr() as *mut c_char, c"IDLE".as_ptr() as *mut c_char,
        c"SCATTER".as_ptr() as *mut c_char, c"DESTRUCT".as_ptr() as *mut c_char,
        c"DEPLOY".as_ptr() as *mut c_char, c"PLACE".as_ptr() as *mut c_char,
        c"OPTIONS".as_ptr() as *mut c_char, c"GAMESPEED".as_ptr() as *mut c_char,
        c"PRODUCE".as_ptr() as *mut c_char, c"SUSPEND".as_ptr() as *mut c_char,
        c"ABANDON".as_ptr() as *mut c_char, c"PRIMARY".as_ptr() as *mut c_char,
        c"SPECIAL_PLACE".as_ptr() as *mut c_char, c"EXIT".as_ptr() as *mut c_char,
        c"ANIMATION".as_ptr() as *mut c_char, c"REPAIR".as_ptr() as *mut c_char,
        c"SELL".as_ptr() as *mut c_char, c"SPECIAL".as_ptr() as *mut c_char,
        c"FRAMESYNC".as_ptr() as *mut c_char, c"MESSAGE".as_ptr() as *mut c_char,
        c"RESPONSE_TIME".as_ptr() as *mut c_char, c"FRAMEINFO".as_ptr() as *mut c_char,
        c"ARCHIVE".as_ptr() as *mut c_char, c"TIMING".as_ptr() as *mut c_char,
        c"PROCESS_TIME".as_ptr() as *mut c_char,
    ]
}
pub static mut Frame_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut PlayerPtr_12: std::cell::LazyCell<*mut HouseClass> = std::cell::LazyCell::new(|| unsafe {
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSES);
    &raw mut houses[0]
});
pub static mut Infantry_13: std::cell::LazyCell<StubHeapClass_InfantryClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_InfantryClass_::default());
pub static mut Units_14: std::cell::LazyCell<StubHeapClass_UnitClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_UnitClass_::default());
pub static mut Buildings_15: std::cell::LazyCell<StubHeapClass_BuildingClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_BuildingClass_::default());
pub static mut Houses_16: std::cell::LazyCell<HouseHeapClass> =
    std::cell::LazyCell::new(|| cnc_td_houses_heap_init());
pub static mut Map_17: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());
pub static mut Options_18: std::cell::LazyCell<OptionsClass> =
    std::cell::LazyCell::new(|| OptionsClass::default());
pub static mut Ipx_19: std::cell::LazyCell<ConnManClass> =
    std::cell::LazyCell::new(|| ConnManClass::default());
pub static mut WWMouse_20: std::cell::LazyCell<*mut WWMouseClass> = std::cell::LazyCell::new(|| unsafe {
    &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_WWMOUSE)
});
pub static mut HidPage_21: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed::<GraphicViewPortClass>() });
pub static mut AllSurfaces_22: std::cell::LazyCell<SurfaceMonitorClass> =
    std::cell::LazyCell::new(|| SurfaceMonitorClass::default());
pub static mut GameActive_23: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut ScenarioCRC_24: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut GameToPlay_25: std::cell::LazyCell<GameType> =
    std::cell::LazyCell::new(|| GameType_GAME_NORMAL);
pub static mut PlaybackGame_26: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut RecordGame_27: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut AllowAttract_28: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CommProtocol_29: std::cell::LazyCell<CommProtocolType> =
    std::cell::LazyCell::new(|| CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP);
pub static mut FrameSendRate_30: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 1);
pub static mut MPlayerMaxAhead_31: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerMax_32: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerCount_33: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerLocalID_34: std::cell::LazyCell<u8> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerID_35: std::cell::LazyCell<[u8; 6]> = std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerHouses_36: std::cell::LazyCell<[HousesType; 6]> =
    std::cell::LazyCell::new(|| [-1, -1, -1, -1, -1, -1]);
pub static mut MPlayerNames_37: std::cell::LazyCell<[[c_char; 12]; 6]> =
    std::cell::LazyCell::new(|| [[0; 12]; 6]);
pub static mut TheirProcessTime_38: std::cell::LazyCell<[i32; 5]> =
    std::cell::LazyCell::new(|| [0; 5]);
pub static mut DesiredFrameRate_39: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut ProcessTicks_40: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut ProcessFrames_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MetaPacket_42: std::cell::LazyCell<*mut c_char> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut MetaSize_43: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut RecordFile_44: std::cell::LazyCell<CCFileClass> =
    std::cell::LazyCell::new(|| CCFileClass::default());
pub static mut SpecialDialog_45: std::cell::LazyCell<SpecialDialogType> =
    std::cell::LazyCell::new(|| SpecialDialogType_SDLG_NONE);
pub static mut NewMaxAheadFrame1_46: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut NewMaxAheadFrame2_47: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut GameStatisticsPacketSent_48: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut ConnectionLost_49: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut EventLength_50: std::cell::LazyCell<[u8; 27]> =
    std::cell::LazyCell::new(|| cnc_td_event_length_init());
pub static mut EventNames_51: std::cell::LazyCell<[*mut c_char; 27]> =
    std::cell::LazyCell::new(|| cnc_td_event_names_init());
pub static mut OutList_67: std::cell::LazyCell<QueueClass_EventClass__256_> =
    std::cell::LazyCell::new(|| QueueClass_EventClass__256_::default());
pub static mut DoList_68: std::cell::LazyCell<QueueClass_EventClass__2048_> =
    std::cell::LazyCell::new(|| QueueClass_EventClass__2048_::default());

unsafe fn cnc_td_player_house_id() -> u32 {
    let pp = *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_12);
    let heap = std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16);
    let id = HouseHeapClass::ID(heap as *const HouseHeapClass, pp);
    (id as u32) & 15
}
unsafe fn cnc_td_frame_val() -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as u32
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut src: u16, mut mission: MissionType, mut target: u16, mut destination: u16) {
        (*this) = std::mem::zeroed();
        (*this).set_ID(cnc_td_player_house_id());
        (*this).Type = EventClass_EventType_MEGAMISSION;
        (*this).set_Frame(cnc_td_frame_val() & 0x07FF_FFFF);
        (*this).Data.MegaMission.Whom = src;
        (*this).Data.MegaMission.Mission = mission;
        (*this).Data.MegaMission.Target = target;
        (*this).Data.MegaMission.Destination = destination;
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: EventClass_EventType) {
        (*this) = std::mem::zeroed();
        (*this).set_ID(cnc_td_player_house_id());
        (*this).Type = type_;
        (*this).set_Frame(cnc_td_frame_val() & 0x07FF_FFFF);
    }
    pub unsafe fn Execute(this: *mut Self) {
        if CNC_EXEC_N < 512 {
            CNC_EXEC_TYPE[CNC_EXEC_N as usize] = (*this).Type as i32;
            CNC_EXEC_FRAME[CNC_EXEC_N as usize] = (*this).get_Frame();
            CNC_EXEC_ID[CNC_EXEC_N as usize] = (*this).get_ID();
            CNC_EXEC_WHOM[CNC_EXEC_N as usize] = (*this).Data.MegaMission.Whom as i32;
            CNC_EXEC_MISSION[CNC_EXEC_N as usize] = (*this).Data.MegaMission.Mission as i32;
            CNC_EXEC_MPLAYER[CNC_EXEC_N as usize] = (*this).MPlayerID as i32;
            CNC_EXEC_N += 1;
        }
    }
}
macro_rules! cnc_queue_td_impl {
    ($T:ty, $N:expr) => {
        impl $T {
            pub unsafe fn Add(this: *mut Self, q: *const EventClass) -> i32 {
                if (*this).Count < $N {
                    (*this).Array[(*this).Tail as usize] = *q;
                    (*this).Tail = ((*this).Tail + 1) & ($N - 1);
                    (*this).Count += 1;
                    1
                } else {
                    // TIBERIANDAWN/QUEUE.H:187 Add() Mono_Printf on full.
                    Mono_Printf_113(c"Queue Add failed Count %d size %d tail %d head %d\n".as_ptr(), Box::new([(*this).Count.into(), ($N).into(), (*this).Tail.into(), (*this).Head.into()]));
                    0
                }
            }
            pub unsafe fn First(this: *mut Self) -> *mut EventClass {
                &raw mut (*this).Array[(*this).Head as usize]
            }
            pub unsafe fn Next(this: *mut Self) -> i32 {
                if (*this).Count != 0 {
                    (*this).Head = ((*this).Head + 1) & ($N - 1);
                    (*this).Count -= 1;
                }
                (*this).Count
            }
            pub unsafe fn operator_index(this: *mut Self, index: i32) -> *mut EventClass {
                &raw mut (*this).Array[(((*this).Head + index) & ($N - 1)) as usize]
            }
            pub unsafe fn Init(this: *mut Self) {
                (*this).Count = 0; (*this).Head = 0; (*this).Tail = 0;
            }
            pub unsafe fn Get_Head(this: *const Self) -> i32 { (*this).Head }
            pub unsafe fn Get_Tail(this: *const Self) -> i32 { (*this).Tail }
            pub unsafe fn Get_Array(this: *mut Self) -> *mut EventClass {
                (*this).Array.as_mut_ptr()
            }
        }
    };
}
cnc_queue_td_impl!(QueueClass_EventClass__256_, 256);
cnc_queue_td_impl!(QueueClass_EventClass__2048_, 2048);
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        if (h as i32) < 0 || (h as i32) >= 10 { return std::ptr::null_mut(); }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSES);
        &raw mut houses[(h as usize)]
    }
}
impl HouseHeapClass {
    pub unsafe fn ID(this: *const Self, p: *mut HouseClass) -> i32 {
        for i in 0..(*this).Num {
            if (*this).Items[i as usize] == p { return i; }
        }
        -1
    }
}
impl CountDownTimerClass {
    pub unsafe fn Set(this: *mut Self, set: i32, start: i32) -> i32 {
        (*this).DelayTime = set;
        (*this).Started = start != 0;
        set
    }
    pub unsafe fn Time(this: *const Self) -> i32 { (*this).DelayTime }
    pub unsafe fn Reset(this: *mut Self, start: i32) -> i32 {
        (*this).DelayTime = 0;
        (*this).Started = start != 0;
        0
    }
    pub unsafe fn Stop(this: *mut Self) -> i32 { (*this).Started = false; (*this).DelayTime }
    pub unsafe fn Start(this: *mut Self) -> i32 { (*this).Started = true; (*this).DelayTime }
}
impl ConnManClass {
    pub unsafe fn Num_Connections(this: *const Self) -> i32 { CNC_CONN_NUM }
    pub unsafe fn Connection_ID(this: *const Self, index: i32) -> i32 {
        if index >= 0 && index < CNC_CONN_NUM { CNC_CONN_IDS[index as usize] } else { -1 }
    }
    pub unsafe fn Connection_Index(this: *const Self, id: i32) -> i32 {
        for i in 0..CNC_CONN_NUM { if CNC_CONN_IDS[i as usize] == id { return i; } }
        -1
    }
    pub unsafe fn Service(this: *mut Self) { CNC_CONN_SERVICE += 1; }
    pub unsafe fn Get_Private_Message(this: *mut Self, buf: *mut c_char, len: *mut i32, id: *mut i32) -> i32 {
        if CNC_IN_HEAD >= CNC_IN_TAIL { return 0; }
        let i = CNC_IN_HEAD as usize;
        std::ptr::copy_nonoverlapping(CNC_IN_DATA[i].as_ptr(), buf as *mut u8, CNC_IN_LEN[i] as usize);
        *len = CNC_IN_LEN[i];
        *id = CNC_IN_ID[i];
        CNC_IN_HEAD += 1;
        1
    }
    pub unsafe fn Send_Private_Message(this: *mut Self, buf: *mut c_void, len: i32, ack_req: i32) {
        CNC_CONN_SENDN += 1;
        CNC_CONN_LASTLEN = len;
        CNC_CONN_LASTACK = ack_req;
        if len > 0 {
            let n = if len < 65536 { len } else { 65536 };
            std::ptr::copy_nonoverlapping(buf as *const u8, CNC_CONN_SENT.as_mut_ptr(), n as usize);
            CNC_CONN_SENTLEN = n;
        }
    }
    pub unsafe fn Private_Num_Send(this: *const Self) -> i32 { CNC_PRIV_SEND }
    pub unsafe fn Response_Time(this: *const Self) -> u32 { CNC_RESP_TIME }
    pub unsafe fn Set_Timing(this: *mut Self, retry: u32, maxretries: i32, timeout: u32) {
        CNC_TIMING_RETRY = retry;
        CNC_TIMING_RETRIES = maxretries;
        CNC_TIMING_TIMEOUT = timeout;
    }
    pub unsafe fn Reset_Response_Time(this: *mut Self) {}
    pub unsafe fn Configure_Debug(this: *mut Self, a: i32, b: i32, c: i32, names: *mut *mut c_char, d: i32) {}
    pub unsafe fn Mono_Debug_Print(this: *mut Self, a: i32, b: i32) {}
}
impl MonoClass {
    pub unsafe fn Enable() { CNC_MONO_EN += 1; CNC_MONO_ENABLED = true; }
    pub unsafe fn Disable() { CNC_MONO_DIS += 1; CNC_MONO_ENABLED = false; }
    pub unsafe fn Is_Enabled() -> bool { CNC_MONO_ENABLED }
}
impl CCMessageBox {
    pub unsafe fn Process_2(this: *mut Self, msg: i32, b1: i32, b2: i32, b3: i32, preserve: bool) -> i32 {
        CNC_MSGBOX_N += 1;
        CNC_MSGBOX_LAST = msg;
        0
    }
}
impl CCFileClass {
    pub unsafe fn Write(this: *mut Self, buf: *const c_void, size: i32) -> i32 {
        if size <= 0 { return 0; }
        let mut n = size;
        if CNC_REC_WPOS + n > 1048576 { n = 1048576 - CNC_REC_WPOS; }
        if n < 0 { n = 0; }
        std::ptr::copy_nonoverlapping(buf as *const u8, CNC_REC_BUF.as_mut_ptr().add(CNC_REC_WPOS as usize), n as usize);
        CNC_REC_WPOS += n;
        if CNC_REC_WPOS > CNC_REC_LEN { CNC_REC_LEN = CNC_REC_WPOS; }
        n
    }
    pub unsafe fn Read(this: *mut Self, buf: *mut c_void, size: i32) -> i32 {
        if size <= 0 || CNC_REC_RPOS >= CNC_REC_LEN { return 0; }
        let mut n = size;
        if CNC_REC_RPOS + n > CNC_REC_LEN { n = CNC_REC_LEN - CNC_REC_RPOS; }
        std::ptr::copy_nonoverlapping(CNC_REC_BUF.as_ptr().add(CNC_REC_RPOS as usize), buf as *mut u8, n as usize);
        CNC_REC_RPOS += n;
        n
    }
}
impl MapClass {
    pub unsafe fn Input(this: *mut Self, input: *mut u16, x: *mut i32, y: *mut i32) {
        CNC_MAP_INPUTN += 1;
        *input = CNC_MAP_KEY as u16;
        *x = CNC_MAP_X;
        *y = CNC_MAP_Y;
    }
    pub unsafe fn Render(this: *mut Self) { CNC_MAP_RENDERN += 1; }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, redraw: bool) { CNC_MAP_REDRAWN += 1; }
}
impl WWMouseClass {
    pub unsafe fn Erase_Mouse(this: *mut Self, page: *mut GraphicViewPortClass, erase: i32) {
        CNC_ERASEMOUSE_N += 1;
    }
}
pub unsafe fn Call_Back_108() { CNC_CALLBACK_N += 1; }
pub unsafe fn Check_Key_118() -> i32 { CNC_KBD_CHECKKEY }
pub unsafe fn Check_Key_Num_131() -> i32 { CNC_KBD_CHECKKEYNUM }
pub unsafe fn Get_Key_132() -> i32 { CNC_KBD_GETKEY }
pub unsafe fn Get_Key_Num_119() -> i32 { CNC_KBD_GETKEYNUM }
pub unsafe fn CCDebugString_111(msg: *const c_char) {
    CNC_DEBUGSTR_N += 1;
    let mut i = 0;
    if !msg.is_null() {
        while i < 511 && *msg.add(i) != 0 { CNC_DEBUGSTR_LAST[i] = *msg.add(i); i += 1; }
    }
    CNC_DEBUGSTR_LAST[i] = 0;
}
pub unsafe fn Destroy_Connection_122(id: i32, error: i32) {
    CNC_DESTROYCONN_N += 1;
    for i in 0..CNC_CONN_NUM {
        if CNC_CONN_IDS[i as usize] == id {
            let mut j = i;
            while j < CNC_CONN_NUM - 1 {
                CNC_CONN_IDS[j as usize] = CNC_CONN_IDS[(j + 1) as usize];
                j += 1;
            }
            CNC_CONN_NUM -= 1;
            break;
        }
    }
}
pub unsafe fn Get_Mouse_X_133() -> i32 { CNC_MOUSE_X }
pub unsafe fn Get_Mouse_Y_134() -> i32 { CNC_MOUSE_Y }
pub unsafe fn Keyboard_Process_109(input: *mut u16) {
    CNC_KBDPROC_N += 1;
    CNC_KBDPROC_LAST = (*input) as i32;
}
pub unsafe fn Mono_Clear_Screen_137() {}
pub unsafe fn Mono_Set_Cursor_112(x: i32, y: i32) {}
pub unsafe fn Net_Reconnect_Dialog_117(reconn: i32, fresh: i32, oldest_index: i32, timeval: i32) {
    CNC_RD_N += 1;
    CNC_RD_RECONN = reconn;
    CNC_RD_FRESH = fresh;
    CNC_RD_OLDEST = oldest_index;
    CNC_RD_TIME = timeval;
}
pub unsafe fn Register_Game_End_Time_120() { CNC_STATS_N += 1; }
pub unsafe fn Send_Statistics_Packet_121() { CNC_STATS_N += 1; }
pub unsafe fn rand_136() -> i32 {
    unsafe extern "C" {
        #[link_name = "rand"]
        fn cnc_queue_td_rand() -> i32;
    }
    cnc_queue_td_rand()
}
pub unsafe fn Mono_Printf_113(string: *const c_char, args: Box<[VaArg]>) -> i32 {
    // cnc_sprintf renders CrtArg::Unsigned with %d/%i literally; shipped
    // Mono_Printf calls pass unsigned values to %d (e.g. GameCRC), so
    // widen those args to Signed by conversion kind.
    let mut convs: Vec<char> = Vec::new();
    unsafe {
        let mut p = string;
        while !p.is_null() && *p != 0 {
            if *p == ('%' as c_char) {
                p = p.add(1);
                if *p == ('%' as c_char) { p = p.add(1); continue; }
                while *p != 0 && (((*p as u8).is_ascii_digit()) || *p == ('-' as c_char) || *p == ('+' as c_char) || *p == ('.' as c_char) || *p == (' ' as c_char)) { p = p.add(1); }
                if *p != 0 { convs.push((*p as u8) as char); p = p.add(1); }
            } else { p = p.add(1); }
        }
    }
    let crt: Vec<CrtArg> = args.iter().enumerate().map(|(idx, a)| match a {
        VaArg::UInt(v) if convs.get(idx).map(|c| *c == 'd' || *c == 'i').unwrap_or(false) => CrtArg::Signed(*v as i64),
        VaArg::Int(v) => CrtArg::Signed(*v),
        VaArg::UInt(v) => CrtArg::Unsigned(*v),
        VaArg::Str(p) => CrtArg::Str(*p),
        VaArg::Ptr(p) => CrtArg::Str((*p) as *const c_char),
        VaArg::Float(v) => CrtArg::Signed(*v as i64),
    }).collect();
    let n = cnc_sprintf(CNC_MONO_LAST.as_mut_ptr(), string, crt.into_boxed_slice().into());
    CNC_MONO_PRINTN += 1;
    if n < 0 { 0 } else { n }
}
pub unsafe fn cnc_queue_fprintf(stream: *mut c_void, fmt: *const c_char, args: Box<[CrtArg]>) -> i32 {
    let mut buf = vec![0 as c_char; 8192];
    let n = cnc_sprintf(buf.as_mut_ptr(), fmt, args);
    unsafe extern "C" {
        #[link_name = "fputs"]
        fn cnc_queue_fputs(s: *const c_char, stream: *mut c_void) -> i32;
    }
    if n >= 0 { cnc_queue_fputs(buf.as_ptr(), stream); }
    n
}
pub unsafe fn cnc_queue_printf(fmt: *const c_char, args: Box<[CrtArg]>) -> i32 {
    let mut buf = vec![0 as c_char; 8192];
    let n = cnc_sprintf(buf.as_mut_ptr(), fmt, args);
    unsafe extern "C" {
        #[link_name = "printf"]
        fn cnc_queue_cprintf(fmt2: *const c_char, s: *const c_char) -> i32;
    }
    if n >= 0 { cnc_queue_cprintf(c"%s".as_ptr(), buf.as_ptr()); }
    n
}
'''

def main():
    src, dst = sys.argv[1], sys.argv[2]
    text = Path(src).read_text()
    for n in ["pub struct EventClass", "OutList_67", "QueueClass_EventClass__256_", "Mono_Printf_113"]:
        if n not in text: fail(f"missing marker {n}")
    # ObjectClass fields hoisted into every derived struct by
    # normalize --hierarchy (hoist_only pairs in prepare_queue_td.py).
    # Packet buffers are unaligned by protocol design (compressed events
    # are packed back-to-back); read EventClass fields unaligned. The one
    # assignment site (Extract_Uncompressed, stride-aligned) stays direct.
    # After --bitfields packing the direct sites are get_/set_ calls, so
    # the keep string and the replacements match those forms.
    keep = "(*event).set_IsExecuted( 0_u32);"
    if keep in text:
        text = text.replace(keep, "CNC_KEEP_EVENT_ASSIGN;")
        for f in ["Type", "Data"]:
            text = text.replace(f"(*event).{f}", f"(std::ptr::read_unaligned(event)).{f}")
        text = text.replace("(*event).get_", "(std::ptr::read_unaligned(event)).get_")
        text = text.replace("(*event).set_", "(std::ptr::read_unaligned(event)).set_")
        text = text.replace("CNC_KEEP_EVENT_ASSIGN;", keep)
    else:
        fail("the Extract_Uncompressed IsExecuted keep site is missing")
    # Owner() on derived pointers: read the hoisted field directly.
    for v in ["infp", "unitp", "vesselp", "bldgp"]:
        old = f"ObjectClass::Owner(&raw const (*{v}))"
        if old in text:
            text = text.replace(old, f"(*{v}).IOwner")
    # libc FILE / fopen / fclose.
    text = text.replace("::libc::FILE", "c_void")
    text = re.sub(r"libc::\s*fopen\s*\(", "cnc_fopen(", text)
    text = re.sub(r"libc::\s*fclose\s*\(", "cnc_fclose(", text)
    # Variadic fprintf/printf -> CrtArg-boxed shims.
    text = rewrite_variadic(text, "fprintf", "cnc_queue_fprintf", 2)
    text = rewrite_variadic(text, "printf", "cnc_queue_printf", 1)
    if "libc::" in text:
        fail("unrewritten libc:: remains: " + ", ".join(sorted(set(re.findall(r"libc::\w+", text)))))

    # --- packed QUEUE.H bitfield word guards -------------------------------
    # The normalize --bitfields pass (manifest from prepare_queue_td.py)
    # lowered QUEUE.H:21-23's `Frame:27`, `ID:4`, `IsExecuted:1` into one
    # `pub Bits: u32` word with get_/set_ accessors on EventClass. Assert
    # the packed shape in the struct block (other types legitimately carry
    # .ID/.Frame fields, so a whole-text residual check would
    # false-positive on those).
    ev_start = text.find("pub struct EventClass {")
    if ev_start < 0:
        fail("the EventClass struct is missing")
    ev_body = text[ev_start:text.index("\n}\n", ev_start)]
    if "pub Bits: u32," not in ev_body:
        fail("EventClass does not carry the packed Bits word")
    for flag in ("Frame", "ID", "IsExecuted"):
        if re.search(r"\n\s*pub\s+%s\s*:" % flag, ev_body):
            fail("EventClass still declares %s unpacked" % flag)
    for acc in ("get_Frame", "set_Frame", "get_ID", "set_ID",
                "get_IsExecuted", "set_IsExecuted"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % acc, text):
            fail("the bitfield accessor %s is missing" % acc)
    text = text.rstrip() + "\n" + POSTLUDE
    Path(dst).write_text(text)

if __name__ == "__main__":
    main()
