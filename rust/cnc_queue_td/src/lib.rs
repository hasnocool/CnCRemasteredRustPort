//! `QUEUE.CPP` (TIBERIANDAWN) -- event queue / multiplayer frame-sync,
//! translated. Closure flattened in `cpp/extracted/queue_td/`; recorder
//! closure, globals, EventClass ctors and QueueClass FIFO restored by
//! `tools/patch_queue_td_output.py` with semantics identical to
//! queuestub.cpp.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]
pub use cnc_support::postfix;
#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::postfix::*;
    use crate::VaArg;
    use cnc_support::libcshim::*;
    include!("generated.rs");
}
pub use generated::*;
use std::ffi::{c_char, c_void};

/// C varargs lowered by cpp2rust to `Box<[VaArg]>` (Mono_Printf).
#[derive(Copy, Clone)]
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
    Ptr(*const c_void),
    Float(f64),
}
macro_rules! va_from_int {
    ($($t:ty),*) => {$(
        impl From<$t> for VaArg {
            fn from(value: $t) -> Self { VaArg::Int(value as i64) }
        }
    )*};
}
macro_rules! va_from_uint {
    ($($t:ty),*) => {$(
        impl From<$t> for VaArg {
            fn from(value: $t) -> Self { VaArg::UInt(value as u64) }
        }
    )*};
}
va_from_int!(i8, i16, i32, i64);
va_from_uint!(u8, u16, u32, u64, usize);
impl From<*const c_char> for VaArg {
    fn from(value: *const c_char) -> Self {
        VaArg::Str(value)
    }
}
impl From<*mut c_char> for VaArg {
    fn from(value: *mut c_char) -> Self {
        VaArg::Str(value as *const c_char)
    }
}
impl From<bool> for VaArg {
    fn from(value: bool) -> Self {
        VaArg::Int(value as i64)
    }
}

unsafe fn out_ptr() -> *mut QueueClass_EventClass__256_ {
    &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)
}
unsafe fn do_ptr() -> *mut QueueClass_EventClass__2048_ {
    &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)
}
pub fn lists_reset() {
    unsafe {
        QueueClass_EventClass__256_::Init(out_ptr());
        QueueClass_EventClass__2048_::Init(do_ptr());
    }
}
pub fn reset_all() {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_23) = false;
        *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_24) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_45) =
            SpecialDialogType_SDLG_NONE;
        {
            let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSES);
            *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_12) = &raw mut houses[0];
            for h in houses.iter_mut() {
                h.IsHuman = false;
                h.IGaveUp = false;
                h.RemapColor = 0;
            }
        }
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25) = GameType_GAME_NORMAL;
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_26) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut RecordGame_27) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut AllowAttract_28) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29) =
            CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP;
        *std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30) = 1;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_32) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_33) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_34) = 0;
        for i in 0..6 {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_35))[i] = 0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_36))[i] =
                HousesType_HOUSE_NONE;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_37))[i] = [0; 12];
        }
        for i in 0..5 {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_38))[i] = 0;
        }
        *std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_39) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTicks_40) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut ProcessFrames_41) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MetaPacket_42) = std::ptr::null_mut();
        *std::cell::LazyCell::force_mut(&mut *&raw mut MetaSize_43) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame1_46) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame2_47) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_48) = false;
        *std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionLost_49) = false;
        *std::cell::LazyCell::force_mut(&mut *&raw mut Options_18) = std::mem::zeroed();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_22)).SurfacesRestored = 0;
        CNC_CONN_NUM = 0;
        CNC_CONN_SERVICE = 0;
        CNC_CONN_SENDN = 0;
        CNC_CONN_LASTLEN = 0;
        CNC_CONN_LASTACK = 0;
        CNC_CONN_SENTLEN = 0;
        CNC_RESP_TIME = 0;
        CNC_PRIV_SEND = 0;
        CNC_TIMING_RETRY = 0;
        CNC_TIMING_RETRIES = 0;
        CNC_TIMING_TIMEOUT = 0;
        CNC_IN_HEAD = 0;
        CNC_IN_TAIL = 0;
        CNC_KBD_CHECKKEYNUM = 0;
        CNC_KBD_GETKEY = 0;
        CNC_KBD_CHECKKEY = 0;
        CNC_KBD_GETKEYNUM = 0;
        CNC_MOUSE_X = 0;
        CNC_MOUSE_Y = 0;
        CNC_ERASEMOUSE_N = 0;
        CNC_MONO_EN = 0;
        CNC_MONO_DIS = 0;
        CNC_MONO_ENABLED = false;
        CNC_MONO_PRINTN = 0;
        CNC_MONO_LAST[0] = 0;
        CNC_MSGBOX_N = 0;
        CNC_MSGBOX_LAST = 0;
        CNC_DEBUGSTR_N = 0;
        CNC_DEBUGSTR_LAST[0] = 0;
        CNC_CALLBACK_N = 0;
        CNC_RD_N = 0;
        CNC_DESTROYCONN_N = 0;
        CNC_KBDPROC_N = 0;
        CNC_KBDPROC_LAST = 0;
        CNC_STATS_N = 0;
        CNC_REC_LEN = 0;
        CNC_REC_WPOS = 0;
        CNC_REC_RPOS = 0;
        CNC_MAP_INPUTN = 0;
        CNC_MAP_RENDERN = 0;
        CNC_MAP_REDRAWN = 0;
        CNC_MAP_KEY = 0;
        CNC_MAP_X = 0;
        CNC_MAP_Y = 0;
        CNC_EXEC_N = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)).Num = 0;
        lists_reset();
    }
}
pub fn set_frame(v: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11) = v;
    }
}
pub fn frame() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11) }
}
pub fn set_game_active(v: bool) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_23) = v;
    }
}
pub fn game_active() -> bool {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_23) }
}
pub fn set_scenario_crc(v: u64) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_24) = v as u32;
    }
}
pub fn scenario_crc() -> u64 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_24) as u64 }
}
pub fn set_special_dialog(v: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_45) = v as SpecialDialogType;
    }
}
pub fn set_player_house(idx: i32) {
    unsafe {
        if idx < 0 || idx >= 10 {
            return;
        }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSES);
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_12) =
            &raw mut houses[idx as usize];
    }
}
pub fn get_player_house_id() -> i32 {
    unsafe {
        let pp = *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_12);
        let heap = std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16);
        HouseHeapClass::ID(heap as *const HouseHeapClass, pp)
    }
}
pub fn house_set(house: i32, ishuman: bool, igaveup: bool, remap: i32, ini: *const c_char) {
    unsafe {
        if house < 0 || house >= 10 {
            return;
        }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSES);
        let h = &mut houses[house as usize];
        h.IsHuman = ishuman;
        h.IGaveUp = igaveup;
        h.RemapColor = remap;
        if !ini.is_null() {
            let mut i = 0;
            while i < 31 && *ini.add(i) != 0 {
                h.IniName[i] = *ini.add(i);
                i += 1;
            }
            h.IniName[i] = 0;
        }
    }
}
pub fn house_get(
    house: i32,
    ishuman: *mut i32,
    igaveup: *mut i32,
    remap: *mut i32,
    ini: *mut c_char,
    inicap: i32,
) {
    unsafe {
        if house < 0 || house >= 10 {
            return;
        }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSES);
        let h = &houses[house as usize];
        *ishuman = h.IsHuman as i32;
        *igaveup = h.IGaveUp as i32;
        *remap = h.RemapColor;
        if !ini.is_null() && inicap > 0 {
            let mut i = 0;
            while i < (inicap - 1) && h.IniName[i as usize] != 0 {
                *ini.add(i as usize) = h.IniName[i as usize];
                i += 1;
            }
            *ini.add(i as usize) = 0;
        }
    }
}
pub fn globals_set(
    gametoplay: i32,
    playback: i32,
    record: i32,
    attract: i32,
    protocol: i32,
    sendrate: i32,
    maxahead: i32,
    mplayermax: i32,
    mplayercount: i32,
    localid: i32,
    desiredrate: i32,
    processticks: i32,
    processframes: i32,
) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25) = gametoplay as GameType;
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_26) = playback;
        *std::cell::LazyCell::force_mut(&mut *&raw mut RecordGame_27) = record;
        *std::cell::LazyCell::force_mut(&mut *&raw mut AllowAttract_28) = attract;
        *std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29) =
            protocol as CommProtocolType;
        *std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30) = sendrate as u32;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31) = maxahead as u32;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_32) = mplayermax;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_33) = mplayercount;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_34) = localid as u8;
        *std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_39) = desiredrate;
        *std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTicks_40) = processticks;
        *std::cell::LazyCell::force_mut(&mut *&raw mut ProcessFrames_41) = processframes;
    }
}
pub fn globals_get(
    gametoplay: *mut i32,
    playback: *mut i32,
    record: *mut i32,
    protocol: *mut i32,
    maxahead: *mut i32,
    mplayercount: *mut i32,
    localid: *mut i32,
) {
    unsafe {
        *gametoplay = *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25) as i32;
        *playback = *std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_26);
        *record = *std::cell::LazyCell::force_mut(&mut *&raw mut RecordGame_27);
        *protocol = *std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29) as i32;
        *maxahead = *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31) as i32;
        *mplayercount = *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_33);
        *localid = *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_34) as i32;
    }
}
pub fn set_mplayer_id(i: i32, v: i32) {
    unsafe {
        if i >= 0 && i < 6 {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_35))[i as usize] = v as u8;
        }
    }
}
pub fn set_mplayer_house(i: i32, v: i32) {
    unsafe {
        if i >= 0 && i < 6 {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_36))[i as usize] =
                v as HousesType;
        }
    }
}
pub fn set_mplayer_name(i: i32, name: *const c_char) {
    unsafe {
        if i < 0 || i >= 6 {
            return;
        }
        let names = std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_37);
        let mut j = 0;
        if !name.is_null() {
            while j < 11 && *name.add(j) != 0 {
                names[i as usize][j] = *name.add(j);
                j += 1;
            }
        }
        names[i as usize][j] = 0;
    }
}
pub fn set_their_process_time(i: i32, v: i32) {
    unsafe {
        if i >= 0 && i < 5 {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_38))[i as usize] = v;
        }
    }
}
pub fn set_meta(buf: *mut c_void, size: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut MetaPacket_42) = buf as *mut c_char;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MetaSize_43) = size;
    }
}
pub fn set_new_max_ahead(f1: i32, f2: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame1_46) = f1;
        *std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame2_47) = f2;
    }
}
pub fn set_options_game_speed(v: i32) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_18)).GameSpeed = v;
    }
}
pub fn conn_setup(n: i32, ids: *const i32) {
    unsafe {
        CNC_CONN_NUM = if n < 8 { n } else { 8 };
        for i in 0..CNC_CONN_NUM {
            CNC_CONN_IDS[i as usize] = if ids.is_null() {
                i
            } else {
                *ids.add(i as usize)
            };
        }
    }
}
pub fn conn_push_incoming(buf: *const c_void, len: i32, id: i32) {
    unsafe {
        if CNC_IN_TAIL >= 16 {
            return;
        }
        let n = if len < 4096 { len } else { 4096 };
        if n > 0 {
            std::ptr::copy_nonoverlapping(
                buf as *const u8,
                CNC_IN_DATA[CNC_IN_TAIL as usize].as_mut_ptr(),
                n as usize,
            );
        }
        CNC_IN_LEN[CNC_IN_TAIL as usize] = len;
        CNC_IN_ID[CNC_IN_TAIL as usize] = id;
        CNC_IN_TAIL += 1;
    }
}
pub fn conn_clear_incoming() {
    unsafe {
        CNC_IN_HEAD = 0;
        CNC_IN_TAIL = 0;
    }
}
pub fn conn_num_connections() -> i32 {
    unsafe { CNC_CONN_NUM }
}
pub fn conn_service_count() -> i32 {
    unsafe { CNC_CONN_SERVICE }
}
pub fn conn_send_count() -> i32 {
    unsafe { CNC_CONN_SENDN }
}
pub fn conn_last_send_len() -> i32 {
    unsafe { CNC_CONN_LASTLEN }
}
pub fn conn_last_ack() -> i32 {
    unsafe { CNC_CONN_LASTACK }
}
pub fn conn_sent_bytes(buf: *mut c_void, cap: i32) -> i32 {
    unsafe {
        let n = if CNC_CONN_SENTLEN < cap {
            CNC_CONN_SENTLEN
        } else {
            cap
        };
        if n > 0 {
            std::ptr::copy_nonoverlapping(
                std::ptr::addr_of!(CNC_CONN_SENT) as *const u8,
                buf as *mut u8,
                n as usize,
            );
        }
        CNC_CONN_SENTLEN
    }
}
pub fn set_response_time(v: u64) {
    unsafe {
        CNC_RESP_TIME = v as u32;
    }
}
pub fn set_private_num_send(v: i32) {
    unsafe {
        CNC_PRIV_SEND = v;
    }
}
pub fn conn_get_timing(retry: *mut u64, maxretries: *mut i32, timeout: *mut u64) {
    unsafe {
        *retry = CNC_TIMING_RETRY as u64;
        *maxretries = CNC_TIMING_RETRIES;
        *timeout = CNC_TIMING_TIMEOUT as u64;
    }
}
pub fn keyboard_set(checkkeynum: i32, getkey: i32, checkkey: i32, getkeynum: i32) {
    unsafe {
        CNC_KBD_CHECKKEYNUM = checkkeynum;
        CNC_KBD_GETKEY = getkey;
        CNC_KBD_CHECKKEY = checkkey;
        CNC_KBD_GETKEYNUM = getkeynum;
    }
}
pub fn mouse_set(x: i32, y: i32) {
    unsafe {
        CNC_MOUSE_X = x;
        CNC_MOUSE_Y = y;
    }
}
pub fn call_back_count() -> i32 {
    unsafe { CNC_CALLBACK_N }
}
pub fn reconnect_dialog_count() -> i32 {
    unsafe { CNC_RD_N }
}
pub fn reconnect_dialog_last(
    reconn: *mut i32,
    fresh: *mut i32,
    oldest: *mut i32,
    timeval: *mut i32,
) -> i32 {
    unsafe {
        *reconn = CNC_RD_RECONN;
        *fresh = CNC_RD_FRESH;
        *oldest = CNC_RD_OLDEST;
        *timeval = CNC_RD_TIME;
        CNC_RD_N
    }
}
pub fn destroy_conn_count() -> i32 {
    unsafe { CNC_DESTROYCONN_N }
}
pub fn mono_enable_count() -> i32 {
    unsafe { CNC_MONO_EN }
}
pub fn mono_disable_count() -> i32 {
    unsafe { CNC_MONO_DIS }
}
pub fn mono_is_enabled() -> i32 {
    unsafe { CNC_MONO_ENABLED as i32 }
}
pub fn mono_print_count() -> i32 {
    unsafe { CNC_MONO_PRINTN }
}
pub fn mono_last_text(buf: *mut c_char, cap: i32) -> i32 {
    unsafe {
        let mut len: i32 = 0;
        while len < 512 && CNC_MONO_LAST[len as usize] != 0 {
            len += 1;
        }
        if cap > 0 {
            let mut i = 0;
            while i < cap - 1 && i < len {
                *buf.add(i as usize) = CNC_MONO_LAST[i as usize];
                i += 1;
            }
            *buf.add(i as usize) = 0;
        }
        len
    }
}
pub fn msgbox_count() -> i32 {
    unsafe { CNC_MSGBOX_N }
}
pub fn msgbox_last() -> i32 {
    unsafe { CNC_MSGBOX_LAST }
}
pub fn debugstring_count() -> i32 {
    unsafe { CNC_DEBUGSTR_N }
}
pub fn debugstring_last(buf: *mut c_char, cap: i32) -> i32 {
    unsafe {
        let mut len: i32 = 0;
        while len < 512 && CNC_DEBUGSTR_LAST[len as usize] != 0 {
            len += 1;
        }
        if cap > 0 {
            let mut i = 0;
            while i < cap - 1 && i < len {
                *buf.add(i as usize) = CNC_DEBUGSTR_LAST[i as usize];
                i += 1;
            }
            *buf.add(i as usize) = 0;
        }
        len
    }
}
pub fn keyboard_process_count() -> i32 {
    unsafe { CNC_KBDPROC_N }
}
pub fn keyboard_process_last() -> i32 {
    unsafe { CNC_KBDPROC_LAST }
}
pub fn erase_mouse_count() -> i32 {
    unsafe { CNC_ERASEMOUSE_N }
}
pub fn stats_count() -> i32 {
    unsafe { CNC_STATS_N }
}
pub fn set_surfaces_restored(v: i32) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_22)).SurfacesRestored = v;
    }
}
pub fn get_surfaces_restored() -> i32 {
    unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_22)).SurfacesRestored }
}
pub fn rec_file_reset() {
    unsafe {
        CNC_REC_LEN = 0;
        CNC_REC_WPOS = 0;
        CNC_REC_RPOS = 0;
    }
}
pub fn rec_file_rewind() {
    unsafe {
        CNC_REC_RPOS = 0;
    }
}
pub fn rec_file_len() -> i32 {
    unsafe { CNC_REC_LEN }
}
pub fn rec_file_bytes(buf: *mut c_void, cap: i32) -> i32 {
    unsafe {
        let n = if CNC_REC_LEN < cap { CNC_REC_LEN } else { cap };
        if n > 0 {
            std::ptr::copy_nonoverlapping(
                std::ptr::addr_of!(CNC_REC_BUF) as *const u8,
                buf as *mut u8,
                n as usize,
            );
        }
        CNC_REC_LEN
    }
}
pub fn exec_record_reset() {
    unsafe {
        CNC_EXEC_N = 0;
    }
}
pub fn exec_count() -> i32 {
    unsafe { CNC_EXEC_N }
}
pub fn exec_type(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < CNC_EXEC_N {
            CNC_EXEC_TYPE[i as usize]
        } else {
            0
        }
    }
}
pub fn exec_frame(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < CNC_EXEC_N {
            CNC_EXEC_FRAME[i as usize] as i32
        } else {
            0
        }
    }
}
pub fn exec_id(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < CNC_EXEC_N {
            CNC_EXEC_ID[i as usize] as i32
        } else {
            0
        }
    }
}
pub fn exec_whom(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < CNC_EXEC_N {
            CNC_EXEC_WHOM[i as usize]
        } else {
            0
        }
    }
}
pub fn exec_mission(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < CNC_EXEC_N {
            CNC_EXEC_MISSION[i as usize]
        } else {
            0
        }
    }
}
pub fn exec_mplayer_id(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < CNC_EXEC_N {
            CNC_EXEC_MPLAYER[i as usize]
        } else {
            0
        }
    }
}
pub fn heap_clear() {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)).Num = 0;
    }
}
pub fn heap_add_infantry(p: *mut c_void) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13);
        if h.Num < 64 {
            h.Items[h.Num as usize] = p as *mut InfantryClass;
            h.Num += 1;
        }
    }
}
pub fn heap_add_unit(p: *mut c_void) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Units_14);
        if h.Num < 64 {
            h.Items[h.Num as usize] = p as *mut UnitClass;
            h.Num += 1;
        }
    }
}
pub fn heap_add_building(p: *mut c_void) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15);
        if h.Num < 64 {
            h.Items[h.Num as usize] = p as *mut BuildingClass;
            h.Num += 1;
        }
    }
}
pub fn map_input_count() -> i32 {
    unsafe { CNC_MAP_INPUTN }
}
pub fn map_render_count() -> i32 {
    unsafe { CNC_MAP_RENDERN }
}
pub fn map_redraw_count() -> i32 {
    unsafe { CNC_MAP_REDRAWN }
}
pub fn map_input_set(key: i32, x: i32, y: i32) {
    unsafe {
        CNC_MAP_KEY = key;
        CNC_MAP_X = x;
        CNC_MAP_Y = y;
    }
}

pub fn out_count() -> i32 {
    unsafe { (*out_ptr()).Count }
}
pub fn do_count() -> i32 {
    unsafe { (*do_ptr()).Count }
}
pub fn out_type(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            (*QueueClass_EventClass__256_::operator_index(out_ptr(), i)).Type as i32
        } else {
            0
        }
    }
}
pub fn do_type(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i)).Type as i32
        } else {
            0
        }
    }
}
pub fn out_frame(i: i32) -> u32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            (*QueueClass_EventClass__256_::operator_index(out_ptr(), i)).get_Frame()
        } else {
            0
        }
    }
}
pub fn do_frame(i: i32) -> u32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i)).get_Frame()
        } else {
            0
        }
    }
}
pub fn out_id(i: i32) -> u32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            (*QueueClass_EventClass__256_::operator_index(out_ptr(), i)).get_ID()
        } else {
            0
        }
    }
}
pub fn do_id(i: i32) -> u32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i)).get_ID()
        } else {
            0
        }
    }
}
pub fn out_executed(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            (*QueueClass_EventClass__256_::operator_index(out_ptr(), i)).get_IsExecuted() as i32
        } else {
            0
        }
    }
}
pub fn do_executed(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i)).get_IsExecuted() as i32
        } else {
            0
        }
    }
}
pub fn out_whom(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            (*QueueClass_EventClass__256_::operator_index(out_ptr(), i))
                .Data
                .MegaMission
                .Whom as i32
        } else {
            0
        }
    }
}
pub fn do_whom(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i))
                .Data
                .MegaMission
                .Whom as i32
        } else {
            0
        }
    }
}
pub fn out_mission(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            (*QueueClass_EventClass__256_::operator_index(out_ptr(), i))
                .Data
                .MegaMission
                .Mission as i32
        } else {
            0
        }
    }
}
pub fn do_mission(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i))
                .Data
                .MegaMission
                .Mission as i32
        } else {
            0
        }
    }
}
pub fn out_target(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            (*QueueClass_EventClass__256_::operator_index(out_ptr(), i))
                .Data
                .MegaMission
                .Target as i32
        } else {
            0
        }
    }
}
pub fn do_target(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i))
                .Data
                .MegaMission
                .Target as i32
        } else {
            0
        }
    }
}
pub fn out_dest(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            (*QueueClass_EventClass__256_::operator_index(out_ptr(), i))
                .Data
                .MegaMission
                .Destination as i32
        } else {
            0
        }
    }
}
pub fn do_dest(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i))
                .Data
                .MegaMission
                .Destination as i32
        } else {
            0
        }
    }
}
pub fn out_mplayer_id(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            (*QueueClass_EventClass__256_::operator_index(out_ptr(), i)).MPlayerID as i32
        } else {
            0
        }
    }
}
pub fn do_mplayer_id(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i)).MPlayerID as i32
        } else {
            0
        }
    }
}
pub fn do_crc(i: i32) -> u64 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i))
                .Data
                .FrameInfo
                .CRC as u64
        } else {
            0
        }
    }
}
pub fn do_cmd_count(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i))
                .Data
                .FrameInfo
                .CommandCount as i32
        } else {
            0
        }
    }
}
pub fn do_delay(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__2048_::operator_index(do_ptr(), i))
                .Data
                .FrameInfo
                .Delay as i32
        } else {
            0
        }
    }
}
pub fn do_add_raw(type_: i32, frame: u32, id: u32, mplayerid: i32, executed: i32) {
    unsafe {
        let mut ev: EventClass = std::mem::zeroed();
        ev.Type = type_ as EventClass_EventType;
        ev.set_Frame(frame & 0x07FF_FFFF);
        ev.set_ID(id & 15);
        ev.MPlayerID = mplayerid as u8;
        ev.set_IsExecuted((executed as u32) & 1);
        QueueClass_EventClass__2048_::Add(do_ptr(), &ev);
    }
}
pub fn out_add_raw(type_: i32, frame: u32, id: u32, mplayerid: i32, executed: i32) {
    unsafe {
        let mut ev: EventClass = std::mem::zeroed();
        ev.Type = type_ as EventClass_EventType;
        ev.set_Frame(frame & 0x07FF_FFFF);
        ev.set_ID(id & 15);
        ev.MPlayerID = mplayerid as u8;
        ev.set_IsExecuted((executed as u32) & 1);
        QueueClass_EventClass__256_::Add(out_ptr(), &ev);
    }
}
pub fn do_set_frame_info(i: i32, crc: u64, cmdcount: i32, delay: i32) {
    unsafe {
        if i < 0 || i >= (*do_ptr()).Count {
            return;
        }
        let ev = QueueClass_EventClass__2048_::operator_index(do_ptr(), i);
        (*ev).Data.FrameInfo.CRC = crc as u32;
        (*ev).Data.FrameInfo.CommandCount = cmdcount as u16;
        (*ev).Data.FrameInfo.Delay = delay as u8;
    }
}
pub fn event_write_fields(
    evp: *mut c_void,
    type_: i32,
    frame: u32,
    id: u32,
    mplayerid: i32,
    executed: i32,
    whom: i32,
    mission: i32,
    target: i32,
    dest: i32,
) {
    unsafe {
        let mut ev: EventClass = std::mem::zeroed();
        ev.Type = type_ as EventClass_EventType;
        ev.set_Frame(frame & 0x07FF_FFFF);
        ev.set_ID(id & 15);
        ev.MPlayerID = mplayerid as u8;
        ev.set_IsExecuted((executed as u32) & 1);
        ev.Data.MegaMission.Whom = whom as u16;
        ev.Data.MegaMission.Mission = mission as MissionType;
        ev.Data.MegaMission.Target = target as u16;
        ev.Data.MegaMission.Destination = dest as u16;
        std::ptr::write(evp as *mut EventClass, ev);
    }
}
pub fn event_read_fields(
    evp: *const c_void,
    type_: *mut i32,
    frame: *mut u32,
    id: *mut u32,
    mplayerid: *mut i32,
    executed: *mut i32,
    whom: *mut i32,
    mission: *mut i32,
    target: *mut i32,
    dest: *mut i32,
) {
    unsafe {
        let ev = &*(evp as *const EventClass);
        *type_ = ev.Type as i32;
        *frame = ev.get_Frame();
        *id = ev.get_ID();
        *mplayerid = ev.MPlayerID as i32;
        *executed = ev.get_IsExecuted() as i32;
        *whom = ev.Data.MegaMission.Whom as i32;
        *mission = ev.Data.MegaMission.Mission as i32;
        *target = ev.Data.MegaMission.Target as i32;
        *dest = ev.Data.MegaMission.Destination as i32;
    }
}

pub fn queue_mission(whom: u16, mission: MissionType, target: u16, destination: u16) -> bool {
    unsafe { Queue_Mission_76(whom, mission, target, destination) }
}
pub fn queue_options() -> bool {
    unsafe { Queue_Options_77() }
}
pub fn queue_exit() -> bool {
    unsafe { Queue_Exit_78() }
}
pub fn queue_ai() {
    unsafe { Queue_AI_79() }
}
pub fn add_uncompressed_events(
    buf: *mut c_void,
    bufsize: i32,
    frame_delay: i32,
    size: i32,
    cap: i32,
) -> i32 {
    unsafe { Add_Uncompressed_Events_123(buf, bufsize, frame_delay, size, cap) }
}
pub fn add_compressed_events(
    buf: *mut c_void,
    bufsize: i32,
    frame_delay: i32,
    size: i32,
    cap: i32,
) -> i32 {
    unsafe { Add_Compressed_Events_124(buf, bufsize, frame_delay, size, cap) }
}
pub fn extract_uncompressed_events(buf: *mut c_void, bufsize: i32) -> i32 {
    unsafe { Extract_Uncompressed_Events_125(buf, bufsize) }
}
pub fn extract_compressed_events(buf: *mut c_void, bufsize: i32) -> i32 {
    unsafe { Extract_Compressed_Events_126(buf, bufsize) }
}
pub fn add_crc(crc: *mut u64, val: u64) {
    unsafe {
        let mut c = *crc as u32;
        Add_CRC_135(&mut c, val as u32);
        *crc = c as u64;
    }
}
pub fn print_crcs(ev: *mut EventClass) {
    unsafe { Print_CRCs_128(ev) }
}
pub fn dump_packet_too_late(event: *mut EventClass) {
    unsafe { Dump_Packet_Too_Late_Stuff_127(event) }
}
pub fn event_size() -> usize {
    std::mem::size_of::<EventClass>()
}
pub fn event_length_of(type_: i32) -> i32 {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut EventLength_50))[type_ as usize] as i32
    }
}
pub fn event_data_offset() -> i32 {
    std::mem::offset_of!(EventClass, Data) as i32
}
pub fn frameinfo_size() -> i32 {
    std::mem::size_of::<anon_64>() as i32
}

#[no_mangle]
pub extern "C" fn cnc_queue_td_reset_all() {
    reset_all();
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_lists_reset() {
    lists_reset();
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_frame(v: i32) {
    set_frame(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_get_frame() -> i32 {
    frame()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_game_active(v: i32) {
    set_game_active(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_get_game_active() -> i32 {
    game_active() as i32
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_scenario_crc(v: u64) {
    set_scenario_crc(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_get_scenario_crc() -> u64 {
    scenario_crc()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_special_dialog(v: i32) {
    set_special_dialog(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_player_house(idx: i32) {
    set_player_house(idx);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_get_player_house_id() -> i32 {
    get_player_house_id()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_house_set(
    house: i32,
    ishuman: i32,
    igaveup: i32,
    remap: i32,
    ini: *const c_char,
) {
    house_set(house, ishuman != 0, igaveup != 0, remap, ini);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_house_get(
    house: i32,
    ishuman: *mut i32,
    igaveup: *mut i32,
    remap: *mut i32,
    ini: *mut c_char,
    inicap: i32,
) {
    house_get(house, ishuman, igaveup, remap, ini, inicap);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_globals_set(
    gametoplay: i32,
    playback: i32,
    record: i32,
    attract: i32,
    protocol: i32,
    sendrate: i32,
    maxahead: i32,
    mplayermax: i32,
    mplayercount: i32,
    localid: i32,
    desiredrate: i32,
    processticks: i32,
    processframes: i32,
) {
    globals_set(
        gametoplay,
        playback,
        record,
        attract,
        protocol,
        sendrate,
        maxahead,
        mplayermax,
        mplayercount,
        localid,
        desiredrate,
        processticks,
        processframes,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_globals_get(
    gametoplay: *mut i32,
    playback: *mut i32,
    record: *mut i32,
    protocol: *mut i32,
    maxahead: *mut i32,
    mplayercount: *mut i32,
    localid: *mut i32,
) {
    globals_get(
        gametoplay,
        playback,
        record,
        protocol,
        maxahead,
        mplayercount,
        localid,
    );
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_mplayer_id(i: i32, v: i32) {
    set_mplayer_id(i, v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_mplayer_house(i: i32, v: i32) {
    set_mplayer_house(i, v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_set_mplayer_name(i: i32, name: *const c_char) {
    set_mplayer_name(i, name);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_their_process_time(i: i32, v: i32) {
    set_their_process_time(i, v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_set_meta(buf: *mut c_void, size: i32) {
    set_meta(buf, size);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_new_max_ahead(f1: i32, f2: i32) {
    set_new_max_ahead(f1, f2);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_options_game_speed(v: i32) {
    set_options_game_speed(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_conn_setup(n: i32, ids: *const i32) {
    conn_setup(n, ids);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_conn_push_incoming(buf: *const c_void, len: i32, id: i32) {
    conn_push_incoming(buf, len, id);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_conn_clear_incoming() {
    conn_clear_incoming();
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_conn_num_connections() -> i32 {
    conn_num_connections()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_conn_service_count() -> i32 {
    conn_service_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_conn_send_count() -> i32 {
    conn_send_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_conn_last_send_len() -> i32 {
    conn_last_send_len()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_conn_last_ack() -> i32 {
    conn_last_ack()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_conn_sent_bytes(buf: *mut c_void, cap: i32) -> i32 {
    conn_sent_bytes(buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_response_time(v: u64) {
    set_response_time(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_private_num_send(v: i32) {
    set_private_num_send(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_conn_get_timing(
    retry: *mut u64,
    maxretries: *mut i32,
    timeout: *mut u64,
) {
    conn_get_timing(retry, maxretries, timeout);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_keyboard_set(
    checkkeynum: i32,
    getkey: i32,
    checkkey: i32,
    getkeynum: i32,
) {
    keyboard_set(checkkeynum, getkey, checkkey, getkeynum);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_mouse_set(x: i32, y: i32) {
    mouse_set(x, y);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_call_back_count() -> i32 {
    call_back_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_reconnect_dialog_count() -> i32 {
    reconnect_dialog_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_reconnect_dialog_last(
    reconn: *mut i32,
    fresh: *mut i32,
    oldest: *mut i32,
    timeval: *mut i32,
) -> i32 {
    reconnect_dialog_last(reconn, fresh, oldest, timeval);
    reconnect_dialog_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_destroy_conn_count() -> i32 {
    destroy_conn_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_mono_enable_count() -> i32 {
    mono_enable_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_mono_disable_count() -> i32 {
    mono_disable_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_mono_is_enabled() -> i32 {
    mono_is_enabled()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_mono_print_count() -> i32 {
    mono_print_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_mono_last_text(buf: *mut c_char, cap: i32) -> i32 {
    mono_last_text(buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_msgbox_count() -> i32 {
    msgbox_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_msgbox_last() -> i32 {
    msgbox_last()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_debugstring_count() -> i32 {
    debugstring_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_debugstring_last(buf: *mut c_char, cap: i32) -> i32 {
    debugstring_last(buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_keyboard_process_count() -> i32 {
    keyboard_process_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_keyboard_process_last() -> i32 {
    keyboard_process_last()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_erase_mouse_count() -> i32 {
    erase_mouse_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_stats_count() -> i32 {
    stats_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_set_surfaces_restored(v: i32) {
    set_surfaces_restored(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_get_surfaces_restored() -> i32 {
    get_surfaces_restored()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_rec_file_reset() {
    rec_file_reset();
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_rec_file_rewind() {
    rec_file_rewind();
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_rec_file_len() -> i32 {
    rec_file_len()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_rec_file_bytes(buf: *mut c_void, cap: i32) -> i32 {
    rec_file_bytes(buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_exec_record_reset() {
    exec_record_reset();
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_exec_count() -> i32 {
    exec_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_exec_type(i: i32) -> i32 {
    exec_type(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_exec_frame(i: i32) -> i32 {
    exec_frame(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_exec_id(i: i32) -> i32 {
    exec_id(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_exec_whom(i: i32) -> i32 {
    exec_whom(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_exec_mission(i: i32) -> i32 {
    exec_mission(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_exec_mplayer_id(i: i32) -> i32 {
    exec_mplayer_id(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_heap_clear() {
    heap_clear();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_heap_add_infantry(p: *mut c_void) {
    heap_add_infantry(p);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_heap_add_unit(p: *mut c_void) {
    heap_add_unit(p);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_heap_add_building(p: *mut c_void) {
    heap_add_building(p);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_map_input_count() -> i32 {
    map_input_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_map_render_count() -> i32 {
    map_render_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_map_redraw_count() -> i32 {
    map_redraw_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_map_input_set(key: i32, x: i32, y: i32) {
    map_input_set(key, x, y);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_out_count() -> i32 {
    out_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_count() -> i32 {
    do_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_out_type(i: i32) -> i32 {
    out_type(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_type(i: i32) -> i32 {
    do_type(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_out_frame(i: i32) -> u32 {
    out_frame(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_frame(i: i32) -> u32 {
    do_frame(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_out_id(i: i32) -> u32 {
    out_id(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_id(i: i32) -> u32 {
    do_id(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_out_executed(i: i32) -> i32 {
    out_executed(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_executed(i: i32) -> i32 {
    do_executed(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_out_whom(i: i32) -> i32 {
    out_whom(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_whom(i: i32) -> i32 {
    do_whom(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_out_mission(i: i32) -> i32 {
    out_mission(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_mission(i: i32) -> i32 {
    do_mission(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_out_target(i: i32) -> i32 {
    out_target(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_target(i: i32) -> i32 {
    do_target(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_out_dest(i: i32) -> i32 {
    out_dest(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_dest(i: i32) -> i32 {
    do_dest(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_out_mplayer_id(i: i32) -> i32 {
    out_mplayer_id(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_mplayer_id(i: i32) -> i32 {
    do_mplayer_id(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_crc(i: i32) -> u64 {
    do_crc(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_cmd_count(i: i32) -> i32 {
    do_cmd_count(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_delay(i: i32) -> i32 {
    do_delay(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_add_raw(
    type_: i32,
    frame: u32,
    id: u32,
    mplayerid: i32,
    executed: i32,
) {
    do_add_raw(type_, frame, id, mplayerid, executed);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_out_add_raw(
    type_: i32,
    frame: u32,
    id: u32,
    mplayerid: i32,
    executed: i32,
) {
    out_add_raw(type_, frame, id, mplayerid, executed);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_do_set_frame_info(i: i32, crc: u64, cmdcount: i32, delay: i32) {
    do_set_frame_info(i, crc, cmdcount, delay);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_event_write_fields(
    evp: *mut c_void,
    type_: i32,
    frame: u32,
    id: u32,
    mplayerid: i32,
    executed: i32,
    whom: i32,
    mission: i32,
    target: i32,
    dest: i32,
) {
    event_write_fields(
        evp, type_, frame, id, mplayerid, executed, whom, mission, target, dest,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_event_read_fields(
    evp: *const c_void,
    type_: *mut i32,
    frame: *mut u32,
    id: *mut u32,
    mplayerid: *mut i32,
    executed: *mut i32,
    whom: *mut i32,
    mission: *mut i32,
    target: *mut i32,
    dest: *mut i32,
) {
    event_read_fields(
        evp, type_, frame, id, mplayerid, executed, whom, mission, target, dest,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_mission(
    whom: u16,
    mission: MissionType,
    target: u16,
    destination: u16,
) -> bool {
    queue_mission(whom, mission, target, destination)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_options() -> bool {
    queue_options()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_exit() -> bool {
    queue_exit()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_ai() {
    queue_ai();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_add_uncompressed_events(
    buf: *mut c_void,
    bufsize: i32,
    frame_delay: i32,
    size: i32,
    cap: i32,
) -> i32 {
    add_uncompressed_events(buf, bufsize, frame_delay, size, cap)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_add_compressed_events(
    buf: *mut c_void,
    bufsize: i32,
    frame_delay: i32,
    size: i32,
    cap: i32,
) -> i32 {
    add_compressed_events(buf, bufsize, frame_delay, size, cap)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_extract_uncompressed_events(
    buf: *mut c_void,
    bufsize: i32,
) -> i32 {
    extract_uncompressed_events(buf, bufsize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_extract_compressed_events(
    buf: *mut c_void,
    bufsize: i32,
) -> i32 {
    extract_compressed_events(buf, bufsize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_add_crc(crc: *mut u64, val: u64) {
    add_crc(crc, val);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_print_crcs(ev: *mut EventClass) {
    print_crcs(ev);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_td_dump_packet_too_late(event: *mut EventClass) {
    dump_packet_too_late(event);
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_event_size() -> usize {
    event_size()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_event_length_of(type_: i32) -> i32 {
    event_length_of(type_)
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_event_data_offset() -> i32 {
    event_data_offset()
}
#[no_mangle]
pub extern "C" fn cnc_queue_td_frameinfo_size() -> i32 {
    frameinfo_size()
}
