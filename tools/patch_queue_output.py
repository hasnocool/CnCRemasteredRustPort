#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/QUEUE.CPP.
Base fields hoisted by normalize --hierarchy (hoist_only pairs in
prepare_queue.py); this pass rewrites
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
pub static mut CNC_KBD_CHECK: u16 = 0;
pub static mut CNC_KBD_GET: u16 = 0;
pub static mut CNC_MOUSE_X: i32 = 0;
pub static mut CNC_MOUSE_Y: i32 = 0;
pub static mut CNC_MONO_EN: i32 = 0;
pub static mut CNC_MONO_DIS: i32 = 0;
pub static mut CNC_MONO_ENABLED: bool = false;
pub static mut CNC_MONO_PRINTN: i32 = 0;
pub static mut CNC_MONO_LAST: [c_char; 512] = [0; 512];
pub static mut CNC_MSGBOX_N: i32 = 0;
pub static mut CNC_MSGBOX_LAST: i32 = 0;
pub static mut CNC_PROGEND_N: i32 = 0;
pub static mut CNC_EMERG_N: i32 = 0;
pub static mut CNC_EMERG_LAST: i32 = 0;
pub static mut CNC_CALLBACK_N: i32 = 0;
pub static mut CNC_RD_N: i32 = 0;
pub static mut CNC_RD_RECONN: i32 = 0;
pub static mut CNC_RD_FRESH: i32 = 0;
pub static mut CNC_RD_OLDEST: i32 = 0;
pub static mut CNC_RD_TIME: u32 = 0;
pub static mut CNC_DESTROYCONN_N: i32 = 0;
pub static mut CNC_RECONNECT_MODEM: i32 = 0;
pub static mut CNC_KBDPROC_N: i32 = 0;
pub static mut CNC_KBDPROC_LAST: i32 = 0;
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
pub static mut CNC_EXEC_N: i32 = 0;
pub static mut CNC_MASTER_FLAG: i32 = 0;
pub static mut CNC_PARANOID_N: i32 = 0;
pub static mut CNC_PLAYER_NODES: std::cell::LazyCell<[NodeNameType; 8]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| unsafe { std::mem::zeroed::<NodeNameType>() }));
pub static mut CNC_HOUSETYPES: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| unsafe { std::mem::zeroed::<HouseTypeClass>() }));
fn cnc_house_init() -> [HouseClass; 20] {
    let mut arr: [HouseClass; 20] = unsafe { std::mem::zeroed() };
    let names: [&str; 20] = ["Spain","Greece","USSR","England","Ukraine","Germany","France","Turkey","GoodGuy","BadGuy","Neutral","JP","Multi1","Multi2","Multi3","Multi4","Multi5","Multi6","Multi7","Multi8"];
    unsafe {
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSETYPES);
        for i in 0..20 {
            types[i].House = i as HousesType;
            let nb = names[i].as_bytes();
            for (j, b) in nb.iter().enumerate() { if j < 31 { types[i].IniName[j] = *b as c_char; } }
            types[i].IniName[31] = 0;
            arr[i].Class = &raw mut types[i];
            for (j, b) in nb.iter().enumerate() { if j < 31 { arr[i].IniName[j] = *b as c_char; } }
            arr[i].IniName[31] = 0;
            arr[i].ID = i as u32;
            arr[i].ActLike = i as HousesType;
        }
    }
    arr
}
pub static mut CNC_HOUSES: std::cell::LazyCell<[HouseClass; 20]> =
    std::cell::LazyCell::new(|| cnc_house_init());
pub static mut CNC_PLAYER_HOUSE: std::cell::LazyCell<HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed::<HouseClass>() });
pub static mut CNC_KEYBOARD_OBJ: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed::<KeyboardClass>() });
fn cnc_session_init() -> SessionClass {
    unsafe {
        let mut s: SessionClass = std::mem::zeroed();
        s.Type = GameType_GAME_NORMAL;
        s.CommProtocol = CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP;
        s.FrameSendRate = 1;
        s
    }
}
fn cnc_event_length_init() -> [u8; 33] {
    [
        0,
        ::std::mem::size_of::<anon_37>() as u8,
        ::std::mem::size_of::<anon_38>() as u8,
        ::std::mem::size_of::<anon_39>() as u8,
        ::std::mem::size_of::<anon_35>() as u8,
        ::std::mem::size_of::<anon_35>() as u8,
        0, 0,
        ::std::mem::size_of::<anon_44>() as u8,
        0,
        ::std::mem::size_of::<anon_37>() as u8,
        ::std::mem::size_of::<anon_43>() as u8,
        ::std::mem::size_of::<RTTIType>() as u8,
        ::std::mem::size_of::<RTTIType>() as u8,
        ::std::mem::size_of::<anon_35>() as u8,
        ::std::mem::size_of::<anon_45>() as u8,
        0,
        ::std::mem::size_of::<anon_36>() as u8,
        ::std::mem::size_of::<anon_35>() as u8,
        ::std::mem::size_of::<anon_35>() as u8,
        ::std::mem::size_of::<anon_34>() as u8,
        ::std::mem::size_of::<anon_33>() as u8,
        0, 0,
        ::std::mem::size_of::<u8>() as u8,
        ::std::mem::size_of::<anon_46>() as u8,
        0,
        ::std::mem::size_of::<anon_41>() as u8,
        ::std::mem::size_of::<u32>() as u8, // Variable.Size is cnc_ulong (pinned)
        ::std::mem::size_of::<anon_48>() as u8,
        ::std::mem::size_of::<anon_49>() as u8,
        0, 0,
    ]
}
fn cnc_event_names_init() -> [*mut c_char; 33] {
    [
        c"EMPTY".as_ptr() as *mut c_char, c"ALLY".as_ptr() as *mut c_char,
        c"MEGAMISSION".as_ptr() as *mut c_char, c"MEGAMISSION_F".as_ptr() as *mut c_char,
        c"IDLE".as_ptr() as *mut c_char, c"SCATTER".as_ptr() as *mut c_char,
        c"DESTRUCT".as_ptr() as *mut c_char, c"DEPLOY".as_ptr() as *mut c_char,
        c"PLACE".as_ptr() as *mut c_char, c"OPTIONS".as_ptr() as *mut c_char,
        c"GAMESPEED".as_ptr() as *mut c_char, c"PRODUCE".as_ptr() as *mut c_char,
        c"SUSPEND".as_ptr() as *mut c_char, c"ABANDON".as_ptr() as *mut c_char,
        c"PRIMARY".as_ptr() as *mut c_char, c"SPECIAL_PLACE".as_ptr() as *mut c_char,
        c"EXIT".as_ptr() as *mut c_char, c"ANIMATION".as_ptr() as *mut c_char,
        c"REPAIR".as_ptr() as *mut c_char, c"SELL".as_ptr() as *mut c_char,
        c"SELLCELL".as_ptr() as *mut c_char, c"SPECIAL".as_ptr() as *mut c_char,
        c"FRAMESYNC".as_ptr() as *mut c_char, c"MESSAGE".as_ptr() as *mut c_char,
        c"RESPONSE_TIME".as_ptr() as *mut c_char, c"FRAMEINFO".as_ptr() as *mut c_char,
        c"SAVEGAME".as_ptr() as *mut c_char, c"ARCHIVE".as_ptr() as *mut c_char,
        c"ADDPLAYER".as_ptr() as *mut c_char, c"TIMING".as_ptr() as *mut c_char,
        c"PROCESS_TIME".as_ptr() as *mut c_char, c"PROPOSE_DRAW".as_ptr() as *mut c_char,
        c"RETRACT_DRAW".as_ptr() as *mut c_char,
    ]
}
pub static mut PlayerPtr_11: std::cell::LazyCell<*mut HouseClass> = std::cell::LazyCell::new(|| unsafe {
    &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PLAYER_HOUSE)
});
pub static mut Infantry_12: std::cell::LazyCell<StubHeapClass_InfantryClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_InfantryClass_::default());
pub static mut Units_13: std::cell::LazyCell<StubHeapClass_UnitClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_UnitClass_::default());
pub static mut Vessels_14: std::cell::LazyCell<StubHeapClass_VesselClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_VesselClass_::default());
pub static mut Buildings_15: std::cell::LazyCell<StubHeapClass_BuildingClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_BuildingClass_::default());
pub static mut Houses_16: std::cell::LazyCell<StubHeapClass_HouseClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_HouseClass_::default());
pub static mut Anims_17: std::cell::LazyCell<StubHeapClass_AnimClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_AnimClass_::default());
pub static mut Map_18: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());
pub static mut Logic_19: std::cell::LazyCell<LogicClass> =
    std::cell::LazyCell::new(|| LogicClass::default());
pub static mut Session_20: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| cnc_session_init());
pub static mut Options_21: std::cell::LazyCell<OptionsClass> =
    std::cell::LazyCell::new(|| OptionsClass::default());
pub static mut Rule_22: std::cell::LazyCell<RuleClass> =
    std::cell::LazyCell::new(|| RuleClass::default());
pub static mut Scen_23: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| ScenarioClass::default());
pub static mut Keyboard_24: std::cell::LazyCell<*mut KeyboardClass> = std::cell::LazyCell::new(|| unsafe {
    &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KEYBOARD_OBJ)
});
pub static mut Frame_25: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut GameActive_26: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut ScenarioCRC_27: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut Debug_Print_Events_28: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut SpecialDialog_29: std::cell::LazyCell<SpecialDialogType> =
    std::cell::LazyCell::new(|| SpecialDialogType_SDLG_NONE);
pub static mut EventLength_30: std::cell::LazyCell<[u8; 33]> =
    std::cell::LazyCell::new(|| cnc_event_length_init());
pub static mut EventNames_31: std::cell::LazyCell<[*mut c_char; 33]> =
    std::cell::LazyCell::new(|| cnc_event_names_init());
pub static mut OutList_50: std::cell::LazyCell<QueueClass_EventClass__256_> =
    std::cell::LazyCell::new(|| QueueClass_EventClass__256_::default());
pub static mut DoList_51: std::cell::LazyCell<QueueClass_EventClass__16384_> =
    std::cell::LazyCell::new(|| QueueClass_EventClass__16384_::default());

unsafe fn cnc_player_id() -> u32 {
    let pp = *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11);
    if pp.is_null() { 0 } else { (*pp).ID }
}
unsafe fn cnc_frame_val() -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) as u32
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut src: TargetClass, mut mission: MissionType, mut target: TargetClass, mut destination: TargetClass) {
        (*this).Type = EventClass_EventType_EMPTY;
        (*this).set_Frame(0);
        (*this).set_ID(0);
        (*this).set_IsExecuted(0);
        (*this).Data = std::mem::zeroed();
        (*this).set_ID(cnc_player_id() & 31);
        (*this).Type = EventClass_EventType_MEGAMISSION;
        (*this).set_Frame(cnc_frame_val() & 0x03FF_FFFF);
        (*this).Data.MegaMission.Whom = xTargetClass { Target: src.Target };
        (*this).Data.MegaMission.Mission = mission;
        (*this).Data.MegaMission.Target = xTargetClass { Target: target.Target };
        (*this).Data.MegaMission.Destination = xTargetClass { Target: destination.Target };
    }
    pub unsafe fn construct_2(this: *mut Self, mut src: TargetClass, mut mission: MissionType, mut target: TargetClass, mut destination: TargetClass, mut speed: SpeedType, mut maxspeed: MPHType) {
        (*this).Type = EventClass_EventType_EMPTY;
        (*this).set_Frame(0);
        (*this).set_ID(0);
        (*this).set_IsExecuted(0);
        (*this).Data = std::mem::zeroed();
        (*this).set_ID(cnc_player_id() & 31);
        (*this).Type = EventClass_EventType_MEGAMISSION_F;
        (*this).set_Frame(cnc_frame_val() & 0x03FF_FFFF);
        (*this).Data.MegaMission_F.Whom = xTargetClass { Target: src.Target };
        (*this).Data.MegaMission_F.Mission = mission;
        (*this).Data.MegaMission_F.Target = xTargetClass { Target: target.Target };
        (*this).Data.MegaMission_F.Destination = xTargetClass { Target: destination.Target };
        (*this).Data.MegaMission_F.Speed = speed;
        (*this).Data.MegaMission_F.MaxSpeed = maxspeed;
    }
    pub unsafe fn construct_3(this: *mut Self, mut type_: EventClass_EventType) {
        (*this).Type = EventClass_EventType_EMPTY;
        (*this).set_Frame(0);
        (*this).set_ID(0);
        (*this).set_IsExecuted(0);
        (*this).Data = std::mem::zeroed();
        (*this).set_ID(cnc_player_id() & 31);
        (*this).Type = type_;
        (*this).set_Frame(cnc_frame_val() & 0x03FF_FFFF);
    }
    pub unsafe fn Execute(this: *mut Self) {
        if CNC_EXEC_N < 512 {
            CNC_EXEC_TYPE[CNC_EXEC_N as usize] = (*this).Type as i32;
            CNC_EXEC_FRAME[CNC_EXEC_N as usize] = (*this).get_Frame();
            CNC_EXEC_ID[CNC_EXEC_N as usize] = (*this).get_ID();
            CNC_EXEC_WHOM[CNC_EXEC_N as usize] = xTargetClass::As_Target(&raw const (*this).Data.MegaMission.Whom);
            CNC_EXEC_MISSION[CNC_EXEC_N as usize] = (*this).Data.MegaMission.Mission as i32;
            CNC_EXEC_N += 1;
        }
    }
}
macro_rules! cnc_queue_impl {
    ($T:ty, $N:expr) => {
        impl $T {
            pub unsafe fn Add(this: *mut Self, q: *const EventClass) -> i32 {
                if (*this).Count < $N {
                    (*this).Array[(*this).Tail as usize] = *q;
                    (*this).Tail = ((*this).Tail + 1) & ($N - 1);
                    (*this).Count += 1;
                    1
                } else { 0 }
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
cnc_queue_impl!(QueueClass_EventClass__256_, 256);
cnc_queue_impl!(QueueClass_EventClass__16384_, 16384);
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        if (h as i32) < 0 || (h as i32) >= 20 { return std::ptr::null_mut(); }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSES);
        &raw mut houses[(h as usize)]
    }
    pub unsafe fn Computer_Paranoid(this: *mut Self) { CNC_PARANOID_N += 1; }
}
impl SessionClass {
    pub unsafe fn Am_I_Master(this: *const Self) -> bool { CNC_MASTER_FLAG != 0 }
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
    pub unsafe fn Configure_Debug(this: *mut Self, a: i32, b: i32, c: i32, names: *mut *mut c_char, d: i32, e: i32) {}
    pub unsafe fn Mono_Debug_Print(this: *mut Self, a: i32, b: i32) {}
}
impl KeyboardClass {
    pub unsafe fn Check(this: *const Self) -> u16 { CNC_KBD_CHECK }
    pub unsafe fn Get(this: *mut Self) -> u16 { CNC_KBD_GET }
}
impl MonoClass {
    pub unsafe fn Enable() { CNC_MONO_EN += 1; CNC_MONO_ENABLED = true; }
    pub unsafe fn Disable() { CNC_MONO_DIS += 1; CNC_MONO_ENABLED = false; }
    pub unsafe fn Is_Enabled() -> bool { CNC_MONO_ENABLED }
}
impl WWMessageBox {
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
pub unsafe fn Call_Back_78() { CNC_CALLBACK_N += 1; }
pub unsafe fn Destroy_Connection_92(id: i32, error: i32) {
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
pub unsafe fn Emergency_Exit_109(code: i32) { CNC_EMERG_N += 1; CNC_EMERG_LAST = code; }
pub unsafe fn Get_Mouse_X_105() -> i32 { CNC_MOUSE_X }
pub unsafe fn Get_Mouse_Y_106() -> i32 { CNC_MOUSE_Y }
pub unsafe fn Keyboard_Process_79(input: *mut u16) {
    CNC_KBDPROC_N += 1;
    CNC_KBDPROC_LAST = (*input) as i32;
}
pub unsafe fn Mono_Clear_Screen_111() {}
pub unsafe fn Mono_Set_Cursor_83(x: i32, y: i32) {}
pub unsafe fn Net_Reconnect_Dialog_90(reconn: i32, fresh: i32, oldest_index: i32, timeval: u32) {
    CNC_RD_N += 1;
    CNC_RD_RECONN = reconn;
    CNC_RD_FRESH = fresh;
    CNC_RD_OLDEST = oldest_index;
    CNC_RD_TIME = timeval;
}
pub unsafe fn Prog_End_108(why: *const c_char, fatal: bool) { CNC_PROGEND_N += 1; }
pub unsafe fn Reconnect_Modem_91() -> i32 { CNC_RECONNECT_MODEM }
pub unsafe fn Text_String_101(string: i32) -> *const c_char {
    if string == 294 { c"Computer".as_ptr() } else { c"".as_ptr() }
}
pub unsafe fn Mono_Printf_84(string: *const c_char, args: Box<[VaArg]>) -> i32 {
    let crt: Vec<CrtArg> = args.iter().map(|a| match a {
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
    for n in ["pub struct EventClass", "OutList_50", "QueueClass_EventClass__256_", "Mono_Printf_84"]:
        if n not in text: fail(f"missing marker {n}")
    # FIXIT_VERSION_3 (DEFINES.H) adds PROPOSE_DRAW=31/RETRACT_DRAW=32 before
    # LAST_EVENT=33 (EVENT.H). Translator emits them from queue.h; enforce
    # here too so regen from a header missing them still yields 33.
    if "EventClass_EventType_PROPOSE_DRAW" not in text:
        old_last = "pub const EventClass_EventType_LAST_EVENT: EventClass_EventType = 31;"
        if old_last not in text: fail("LAST_EVENT=31 marker missing")
        text = text.replace(old_last,
            "pub const EventClass_EventType_PROPOSE_DRAW: EventClass_EventType = 31;\n"
            "pub const EventClass_EventType_RETRACT_DRAW: EventClass_EventType = 32;\n"
            "pub const EventClass_EventType_LAST_EVENT: EventClass_EventType = 33;")
    # xTargetClass.Target hoisted into TargetClass by normalize
    # --hierarchy; make the hoisted field pub (xTargetClass's own stays
    # pub-ified below).
    if "pub struct TargetClass {\n    Target: TARGET_COMPOSITE," not in text: fail("TargetClass hoisted Target missing")
    text = text.replace("pub struct TargetClass {\n    Target: TARGET_COMPOSITE,",
                        "pub struct TargetClass {\n    pub Target: TARGET_COMPOSITE,")
    # Box the 16384-event DoList array: its by-value Default would put a
    # ~3MB temporary on the stack (overflows test threads in debug).
    if "Array: [EventClass; 16384]," not in text: fail("DoList Array field missing")
    text = text.replace("Array: [EventClass; 16384],", "Array: Box<[EventClass; 16384]>,")
    if "Array: [<EventClass>::default(); 16384]," not in text: fail("DoList Default Array missing")
    text = text.replace("#[derive(Copy, Clone)]\npub struct QueueClass_EventClass__16384_ {",
                        "#[derive(Clone)]\npub struct QueueClass_EventClass__16384_ {")
    text = text.replace("Array: [<EventClass>::default(); 16384],",
                        "Array: { let v: Vec<EventClass> = vec![<EventClass>::default(); 16384]; match <Box<[EventClass; 16384]>>::try_from(v.into_boxed_slice()) { Ok(b) => b, Err(_) => panic!(\"dolistsize\") } },")
    # xTargetClass.Target is private in the generated struct; the patch
    # constructors and lib wrappers build xTargetClass values directly.
    text = text.replace("pub struct xTargetClass {\n    Target: TARGET_COMPOSITE,",
                        "pub struct xTargetClass {\n    pub Target: TARGET_COMPOSITE,")
    # ObjectClass fields hoisted into every derived struct by
    # normalize --hierarchy (hoist_only pairs in prepare_queue.py).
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
    # The normalize --bitfields pass (manifest from prepare_queue.py)
    # lowered QUEUE.H:18-20's `Frame:26`, `ID:5`, `IsExecuted:1` into one
    # `pub Bits: u32` word with get_/set_ accessors on EventClass, putting
    # `Data` back at the shipped offset 8. Assert the packed shape in the
    # struct block (other types legitimately carry .ID/.Frame fields, so a
    # whole-text residual check would false-positive on those).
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
