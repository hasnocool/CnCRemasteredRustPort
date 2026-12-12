//! `QUEUE.CPP` (REDALERT) -- event queue / multiplayer frame-sync, translated.
//! Closure flattened in `cpp/extracted/queue/`; recorder closure, globals,
//! EventClass ctors and QueueClass FIFO restored by
//! `tools/patch_queue_output.py` with semantics identical to queuestub.cpp.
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

unsafe fn sess_ptr() -> *mut SessionClass {
    &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)
}
unsafe fn out_ptr() -> *mut QueueClass_EventClass__256_ {
    &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)
}
unsafe fn do_ptr() -> *mut QueueClass_EventClass__16384_ {
    &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)
}
pub fn lists_reset() {
    unsafe {
        QueueClass_EventClass__256_::Init(out_ptr());
        QueueClass_EventClass__16384_::Init(do_ptr());
    }
}
pub fn reset_all() {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_26) = false;
        *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_27) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Print_Events_28) = false;
        *std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_29) =
            SpecialDialogType_SDLG_NONE;
        *std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PLAYER_HOUSE) = std::mem::zeroed();
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSES);
        for h in houses.iter_mut() {
            h.IsHuman = false;
            h.IsGiverUpper = false;
            h.Credits = 0;
            h.Power = 0;
            h.Drain = 0;
            h.IQ = 0;
            h.RemapColor = 0;
        }
        let s = sess_ptr();
        *s = std::mem::zeroed();
        (*s).Type = GameType_GAME_NORMAL;
        (*s).CommProtocol = CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP;
        (*s).FrameSendRate = 1;
        *std::cell::LazyCell::force_mut(&mut *&raw mut Options_21) = std::mem::zeroed();
        *std::cell::LazyCell::force_mut(&mut *&raw mut Rule_22) = std::mem::zeroed();
        *std::cell::LazyCell::force_mut(&mut *&raw mut Scen_23) = std::mem::zeroed();
        CNC_MASTER_FLAG = 0;
        CNC_PARANOID_N = 0;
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
        CNC_KBD_CHECK = 0;
        CNC_KBD_GET = 0;
        CNC_MOUSE_X = 0;
        CNC_MOUSE_Y = 0;
        CNC_MONO_EN = 0;
        CNC_MONO_DIS = 0;
        CNC_MONO_ENABLED = false;
        CNC_MONO_PRINTN = 0;
        CNC_MONO_LAST[0] = 0;
        CNC_MSGBOX_N = 0;
        CNC_MSGBOX_LAST = 0;
        CNC_PROGEND_N = 0;
        CNC_EMERG_N = 0;
        CNC_EMERG_LAST = 0;
        CNC_CALLBACK_N = 0;
        CNC_RD_N = 0;
        CNC_DESTROYCONN_N = 0;
        CNC_RECONNECT_MODEM = 0;
        CNC_KBDPROC_N = 0;
        CNC_KBDPROC_LAST = 0;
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_12)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_13)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_14)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_17)).Num = 0;
        let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_18);
        for layer in map.Layer.iter_mut() {
            layer.Num = 0;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_19)).Num = 0;
        lists_reset();
    }
}
pub fn set_frame(v: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25) = v;
    }
}
pub fn frame() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25) }
}
pub fn set_game_active(v: bool) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_26) = v;
    }
}
pub fn game_active() -> bool {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_26) }
}
pub fn set_scenario_crc(v: u64) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_27) = v as u32;
    }
}
pub fn scenario_crc() -> u64 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_27) as u64 }
}
pub fn set_debug_print_events(v: bool) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Print_Events_28) = v;
    }
}
pub fn set_special_dialog(v: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_29) = v as SpecialDialogType;
    }
}
pub fn player_set_id(id: i32) {
    unsafe {
        let pp = *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11);
        (*pp).ID = id as u32;
    }
}
pub fn player_get_id() -> i32 {
    unsafe {
        let pp = *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11);
        (*pp).ID as i32
    }
}
pub fn player_set_house_class(house: i32) {
    unsafe {
        if house < 0 || house >= 20 {
            return;
        }
        let pp = *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11);
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSETYPES);
        (*pp).Class = &raw mut types[house as usize];
    }
}
pub fn set_trap_print_crc(v: i64) {
    unsafe {
        (*sess_ptr()).TrapPrintCRC = v as i32;
    }
}
pub fn event_data_offset() -> i32 {
    std::mem::offset_of!(EventClass, Data) as i32
}
pub fn frameinfo_size() -> i32 {
    std::mem::size_of::<anon_46>() as i32
}
pub fn house_set(
    house: i32,
    ishuman: bool,
    id: i32,
    credits: i32,
    power: i32,
    drain: i32,
    iq: i32,
    remap: i32,
    actlike: i32,
    ini: *const c_char,
) {
    unsafe {
        if house < 0 || house >= 20 {
            return;
        }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSES);
        let h = &mut houses[house as usize];
        h.IsHuman = ishuman;
        h.ID = id as u32;
        h.Credits = credits;
        h.Power = power;
        h.Drain = drain;
        h.IQ = iq;
        h.RemapColor = remap;
        h.ActLike = actlike as HousesType;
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
    id: *mut i32,
    credits: *mut i32,
    power: *mut i32,
    drain: *mut i32,
    giver: *mut i32,
    ini: *mut c_char,
    inicap: i32,
) {
    unsafe {
        if house < 0 || house >= 20 {
            return;
        }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSES);
        let h = &houses[house as usize];
        *ishuman = h.IsHuman as i32;
        *id = h.ID as i32;
        *credits = h.Credits;
        *power = h.Power;
        *drain = h.Drain;
        *giver = h.IsGiverUpper as i32;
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
pub fn session_set(
    type_: i32,
    protocol: i32,
    maxahead: i32,
    sendrate: i32,
    maxplayers: i32,
    numplayers: i32,
    play: i32,
    record: i32,
    attract: i32,
    loadgame: i32,
) {
    unsafe {
        let s = sess_ptr();
        (*s).Type = type_ as GameType;
        (*s).CommProtocol = protocol as CommProtocolType;
        (*s).MaxAhead = maxahead as u32;
        (*s).FrameSendRate = sendrate as u32;
        (*s).MaxPlayers = maxplayers;
        (*s).NumPlayers = numplayers;
        (*s).Play = play;
        (*s).Record = record;
        (*s).Attract = attract as u32;
        (*s).LoadGame = loadgame;
    }
}
pub fn session_get(
    type_: *mut i32,
    protocol: *mut i32,
    maxahead: *mut i32,
    numplayers: *mut i32,
    play: *mut i32,
    loadgame: *mut i32,
    emergency: *mut i32,
) {
    unsafe {
        let s = sess_ptr();
        *type_ = (*s).Type as i32;
        *protocol = (*s).CommProtocol as i32;
        *maxahead = (*s).MaxAhead as i32;
        *numplayers = (*s).NumPlayers;
        *play = (*s).Play;
        *loadgame = (*s).LoadGame;
        *emergency = (*s).EmergencySave;
    }
}
pub fn session_set_master(v: i32) {
    unsafe {
        CNC_MASTER_FLAG = v;
    }
}
pub fn session_add_player(name: *const c_char, id: i32, processtime: i32) {
    unsafe {
        let s = sess_ptr();
        let i = (*s).Players.Num;
        if i >= 8 {
            return;
        }
        let nodes = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_PLAYER_NODES);
        let node = &mut nodes[i as usize];
        let mut j = 0;
        if !name.is_null() {
            while j < 31 && *name.add(j) != 0 {
                node.Name[j] = *name.add(j);
                j += 1;
            }
        }
        node.Name[j] = 0;
        node.Player.ID = id as HousesType;
        node.Player.ProcessTime = processtime;
        (*s).Players.Items[i as usize] = &raw mut nodes[i as usize];
        (*s).Players.Num = i + 1;
    }
}
pub fn session_clear_players() {
    unsafe {
        (*sess_ptr()).Players.Num = 0;
    }
}
pub fn session_player_count() -> i32 {
    unsafe { (*sess_ptr()).Players.Num }
}
pub fn session_player_process_time(i: i32) -> i32 {
    unsafe {
        let s = sess_ptr();
        if i >= 0 && i < (*s).Players.Num {
            (*(*s).Players.Items[i as usize]).Player.ProcessTime
        } else {
            0
        }
    }
}
pub fn set_options_game_speed(v: i32) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_21)).GameSpeed = v;
    }
}
pub fn set_rule_max_iq(v: i32) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_22)).MaxIQ = v;
    }
}
pub fn set_scen_seed(v: u64) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_23))
            .RandomNumber
            .Seed = v as u32;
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
pub fn keyboard_set(checkval: i32, getval: i32) {
    unsafe {
        CNC_KBD_CHECK = checkval as u16;
        CNC_KBD_GET = getval as u16;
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
    timeval: *mut u64,
) -> i32 {
    unsafe {
        *reconn = CNC_RD_RECONN;
        *fresh = CNC_RD_FRESH;
        *oldest = CNC_RD_OLDEST;
        *timeval = CNC_RD_TIME as u64;
        CNC_RD_N
    }
}
pub fn destroy_conn_count() -> i32 {
    unsafe { CNC_DESTROYCONN_N }
}
pub fn reconnect_modem_set(v: i32) -> i32 {
    unsafe {
        let o = CNC_RECONNECT_MODEM;
        CNC_RECONNECT_MODEM = v;
        o
    }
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
        len as i32
    }
}
pub fn msgbox_count() -> i32 {
    unsafe { CNC_MSGBOX_N }
}
pub fn msgbox_last() -> i32 {
    unsafe { CNC_MSGBOX_LAST }
}
pub fn prog_end_count() -> i32 {
    unsafe { CNC_PROGEND_N }
}
pub fn emergency_exit_count() -> i32 {
    unsafe { CNC_EMERG_N }
}
pub fn emergency_exit_last() -> i32 {
    unsafe { CNC_EMERG_LAST }
}
pub fn keyboard_process_count() -> i32 {
    unsafe { CNC_KBDPROC_N }
}
pub fn keyboard_process_last() -> i32 {
    unsafe { CNC_KBDPROC_LAST }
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
pub fn heap_clear() {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_12)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_13)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_14)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)).Num = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_17)).Num = 0;
        let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_18);
        for layer in map.Layer.iter_mut() {
            layer.Num = 0;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_19)).Num = 0;
    }
}
pub fn heap_add_infantry(p: *mut c_void) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_12);
        if h.Num < 64 {
            h.Items[h.Num as usize] = p as *mut InfantryClass;
            h.Num += 1;
        }
    }
}
pub fn heap_add_unit(p: *mut c_void) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Units_13);
        if h.Num < 64 {
            h.Items[h.Num as usize] = p as *mut UnitClass;
            h.Num += 1;
        }
    }
}
pub fn heap_add_vessel(p: *mut c_void) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_14);
        if h.Num < 64 {
            h.Items[h.Num as usize] = p as *mut VesselClass;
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
pub fn heap_add_house(p: *mut c_void) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16);
        if h.Num < 64 {
            h.Items[h.Num as usize] = p as *mut HouseClass;
            h.Num += 1;
        }
    }
}
pub fn heap_add_anim(p: *mut c_void) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Anims_17);
        if h.Num < 64 {
            h.Items[h.Num as usize] = p as *mut AnimClass;
            h.Num += 1;
        }
    }
}
pub fn layer_add(layer: i32, p: *mut c_void) {
    unsafe {
        let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_18);
        if layer >= 0 && layer < 4 && map.Layer[layer as usize].Num < 64 {
            let l = &mut map.Layer[layer as usize];
            l.Items[l.Num as usize] = p as *mut ObjectClass;
            l.Num += 1;
        }
    }
}
pub fn logic_add(p: *mut c_void) {
    unsafe {
        let h = std::cell::LazyCell::force_mut(&mut *&raw mut Logic_19);
        if h.Num < 64 {
            h.Items[h.Num as usize] = p as *mut ObjectClass;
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
            (*QueueClass_EventClass__16384_::operator_index(do_ptr(), i)).Type as i32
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
            (*QueueClass_EventClass__16384_::operator_index(do_ptr(), i)).get_Frame()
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
            (*QueueClass_EventClass__16384_::operator_index(do_ptr(), i)).get_ID()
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
            (*QueueClass_EventClass__16384_::operator_index(do_ptr(), i)).get_IsExecuted() as i32
        } else {
            0
        }
    }
}
pub fn out_whom(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            xTargetClass::As_Target(
                &raw const (*QueueClass_EventClass__256_::operator_index(out_ptr(), i))
                    .Data
                    .MegaMission
                    .Whom,
            )
        } else {
            0
        }
    }
}
pub fn do_whom(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            xTargetClass::As_Target(
                &raw const (*QueueClass_EventClass__16384_::operator_index(do_ptr(), i))
                    .Data
                    .MegaMission
                    .Whom,
            )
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
            (*QueueClass_EventClass__16384_::operator_index(do_ptr(), i))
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
            xTargetClass::As_Target(
                &raw const (*QueueClass_EventClass__256_::operator_index(out_ptr(), i))
                    .Data
                    .MegaMission
                    .Target,
            )
        } else {
            0
        }
    }
}
pub fn do_target(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            xTargetClass::As_Target(
                &raw const (*QueueClass_EventClass__16384_::operator_index(do_ptr(), i))
                    .Data
                    .MegaMission
                    .Target,
            )
        } else {
            0
        }
    }
}
pub fn out_dest(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            xTargetClass::As_Target(
                &raw const (*QueueClass_EventClass__256_::operator_index(out_ptr(), i))
                    .Data
                    .MegaMission
                    .Destination,
            )
        } else {
            0
        }
    }
}
pub fn do_dest(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            xTargetClass::As_Target(
                &raw const (*QueueClass_EventClass__16384_::operator_index(do_ptr(), i))
                    .Data
                    .MegaMission
                    .Destination,
            )
        } else {
            0
        }
    }
}
pub fn out_speed(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            (*QueueClass_EventClass__256_::operator_index(out_ptr(), i))
                .Data
                .MegaMission_F
                .Speed as i32
        } else {
            0
        }
    }
}
pub fn out_max_speed(i: i32) -> i32 {
    unsafe {
        if i >= 0 && i < (*out_ptr()).Count {
            (*QueueClass_EventClass__256_::operator_index(out_ptr(), i))
                .Data
                .MegaMission_F
                .MaxSpeed as i32
        } else {
            0
        }
    }
}
pub fn do_crc(i: i32) -> u64 {
    unsafe {
        if i >= 0 && i < (*do_ptr()).Count {
            (*QueueClass_EventClass__16384_::operator_index(do_ptr(), i))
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
            (*QueueClass_EventClass__16384_::operator_index(do_ptr(), i))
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
            (*QueueClass_EventClass__16384_::operator_index(do_ptr(), i))
                .Data
                .FrameInfo
                .Delay as i32
        } else {
            0
        }
    }
}
pub fn do_add_raw(type_: i32, frame: u32, id: u32, executed: i32) {
    unsafe {
        let mut ev: EventClass = std::mem::zeroed();
        ev.Type = type_ as EventClass_EventType;
        ev.set_Frame(frame & 0x03FF_FFFF);
        ev.set_ID(id & 31);
        ev.set_IsExecuted((executed as u32) & 1);
        QueueClass_EventClass__16384_::Add(do_ptr(), &ev);
    }
}
pub fn out_add_raw(type_: i32, frame: u32, id: u32, executed: i32) {
    unsafe {
        let mut ev: EventClass = std::mem::zeroed();
        ev.Type = type_ as EventClass_EventType;
        ev.set_Frame(frame & 0x03FF_FFFF);
        ev.set_ID(id & 31);
        ev.set_IsExecuted((executed as u32) & 1);
        QueueClass_EventClass__256_::Add(out_ptr(), &ev);
    }
}
pub fn do_set_frame_info(i: i32, crc: u64, cmdcount: i32, delay: i32) {
    unsafe {
        if i < 0 || i >= (*do_ptr()).Count {
            return;
        }
        let ev = QueueClass_EventClass__16384_::operator_index(do_ptr(), i);
        (*ev).Data.FrameInfo.CRC = crc as u32;
        (*ev).Data.FrameInfo.CommandCount = cmdcount as u16;
        (*ev).Data.FrameInfo.Delay = delay as u8;
    }
}
fn cnc_mk_target(v: i32) -> xTargetClass {
    unsafe {
        let mut tc: TARGET_COMPOSITE = std::mem::zeroed();
        tc.Target = v;
        xTargetClass { Target: tc }
    }
}
pub fn event_write_fields(
    evp: *mut c_void,
    type_: i32,
    frame: u32,
    id: u32,
    executed: i32,
    whom: i32,
    mission: i32,
    target: i32,
    dest: i32,
) {
    unsafe {
        let mut ev: EventClass = std::mem::zeroed();
        ev.Type = type_ as EventClass_EventType;
        ev.set_Frame(frame & 0x03FF_FFFF);
        ev.set_ID(id & 31);
        ev.set_IsExecuted((executed as u32) & 1);
        ev.Data.MegaMission.Whom = cnc_mk_target(whom);
        ev.Data.MegaMission.Mission = mission as MissionType;
        ev.Data.MegaMission.Target = cnc_mk_target(target);
        ev.Data.MegaMission.Destination = cnc_mk_target(dest);
        std::ptr::write(evp as *mut EventClass, ev);
    }
}
pub fn event_read_fields(
    evp: *const c_void,
    type_: *mut i32,
    frame: *mut u32,
    id: *mut u32,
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
        *executed = ev.get_IsExecuted() as i32;
        *whom = xTargetClass::As_Target(&raw const ev.Data.MegaMission.Whom);
        *mission = ev.Data.MegaMission.Mission as i32;
        *target = xTargetClass::As_Target(&raw const ev.Data.MegaMission.Target);
        *dest = xTargetClass::As_Target(&raw const ev.Data.MegaMission.Destination);
    }
}

pub fn queue_mission(
    whom: TargetClass,
    mission: MissionType,
    target: i32,
    destination: i32,
) -> bool {
    unsafe { Queue_Mission_58(whom, mission, target, destination) }
}
pub fn queue_mission_f(
    whom: TargetClass,
    mission: MissionType,
    target: i32,
    destination: i32,
    speed: SpeedType,
    maxspeed: MPHType,
) -> bool {
    unsafe { Queue_Mission_59(whom, mission, target, destination, speed, maxspeed) }
}
pub fn queue_options() -> bool {
    unsafe { Queue_Options_60() }
}
pub fn queue_exit() -> bool {
    unsafe { Queue_Exit_61() }
}
pub fn queue_ai() {
    unsafe { Queue_AI_62() }
}
pub fn add_uncompressed_events(
    buf: *mut c_void,
    bufsize: i32,
    frame_delay: i32,
    size: i32,
    cap: i32,
) -> i32 {
    unsafe { Add_Uncompressed_Events_94(buf, bufsize, frame_delay, size, cap) }
}
pub fn add_compressed_events(
    buf: *mut c_void,
    bufsize: i32,
    frame_delay: i32,
    size: i32,
    cap: i32,
) -> i32 {
    unsafe { Add_Compressed_Events_95(buf, bufsize, frame_delay, size, cap) }
}
pub fn extract_uncompressed_events(buf: *mut c_void, bufsize: i32) -> i32 {
    unsafe { Extract_Uncompressed_Events_96(buf, bufsize) }
}
pub fn extract_compressed_events(buf: *mut c_void, bufsize: i32) -> i32 {
    unsafe { Extract_Compressed_Events_97(buf, bufsize) }
}
pub fn add_crc(crc: *mut u64, val: u64) {
    unsafe {
        let mut c = *crc as u32;
        Add_CRC_110(&mut c, val as u32);
        *crc = c as u64;
    }
}
pub fn dump_packet_too_late(
    event: *mut EventClass,
    net: *mut ConnManClass,
    their_frame: *mut i64,
    their_sent: *mut u16,
    their_recv: *mut u16,
) {
    unsafe {
        Dump_Packet_Too_Late_Stuff_99(event, net, their_frame as *mut i32, their_sent, their_recv)
    }
}
pub fn check_mirror() {
    unsafe { Check_Mirror_98() }
}
pub fn event_size() -> usize {
    std::mem::size_of::<EventClass>()
}
pub fn event_length_of(type_: i32) -> i32 {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut EventLength_30))[type_ as usize] as i32
    }
}

#[no_mangle]
pub extern "C" fn cnc_queue_reset_all() {
    reset_all();
}
#[no_mangle]
pub extern "C" fn cnc_queue_lists_reset() {
    lists_reset();
}
#[no_mangle]
pub extern "C" fn cnc_queue_set_frame(v: i32) {
    set_frame(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_get_frame() -> i32 {
    frame()
}
#[no_mangle]
pub extern "C" fn cnc_queue_set_game_active(v: i32) {
    set_game_active(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_queue_get_game_active() -> i32 {
    game_active() as i32
}
#[no_mangle]
pub extern "C" fn cnc_queue_set_scenario_crc(v: u64) {
    set_scenario_crc(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_get_scenario_crc() -> u64 {
    scenario_crc()
}
#[no_mangle]
pub extern "C" fn cnc_queue_set_debug_print_events(v: i32) {
    set_debug_print_events(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_queue_set_special_dialog(v: i32) {
    set_special_dialog(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_player_set_id(id: i32) {
    player_set_id(id);
}
#[no_mangle]
pub extern "C" fn cnc_queue_player_get_id() -> i32 {
    player_get_id()
}
#[no_mangle]
pub extern "C" fn cnc_queue_player_set_house_class(house: i32) {
    player_set_house_class(house);
}
#[no_mangle]
pub extern "C" fn cnc_queue_set_trap_print_crc(v: i64) {
    set_trap_print_crc(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_event_data_offset() -> i32 {
    event_data_offset()
}
#[no_mangle]
pub extern "C" fn cnc_queue_frameinfo_size() -> i32 {
    frameinfo_size()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_house_set(
    house: i32,
    ishuman: i32,
    id: i32,
    credits: i32,
    power: i32,
    drain: i32,
    iq: i32,
    remap: i32,
    actlike: i32,
    ini: *const c_char,
) {
    house_set(
        house,
        ishuman != 0,
        id,
        credits,
        power,
        drain,
        iq,
        remap,
        actlike,
        ini,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_house_get(
    house: i32,
    ishuman: *mut i32,
    id: *mut i32,
    credits: *mut i32,
    power: *mut i32,
    drain: *mut i32,
    giver: *mut i32,
    ini: *mut c_char,
    inicap: i32,
) {
    house_get(
        house, ishuman, id, credits, power, drain, giver, ini, inicap,
    );
}
#[no_mangle]
pub extern "C" fn cnc_queue_session_set(
    type_: i32,
    protocol: i32,
    maxahead: i32,
    sendrate: i32,
    maxplayers: i32,
    numplayers: i32,
    play: i32,
    record: i32,
    attract: i32,
    loadgame: i32,
) {
    session_set(
        type_, protocol, maxahead, sendrate, maxplayers, numplayers, play, record, attract,
        loadgame,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_session_get(
    type_: *mut i32,
    protocol: *mut i32,
    maxahead: *mut i32,
    numplayers: *mut i32,
    play: *mut i32,
    loadgame: *mut i32,
    emergency: *mut i32,
) {
    session_get(
        type_, protocol, maxahead, numplayers, play, loadgame, emergency,
    );
}
#[no_mangle]
pub extern "C" fn cnc_queue_session_set_master(v: i32) {
    session_set_master(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_session_add_player(
    name: *const c_char,
    id: i32,
    processtime: i32,
) {
    session_add_player(name, id, processtime);
}
#[no_mangle]
pub extern "C" fn cnc_queue_session_clear_players() {
    session_clear_players();
}
#[no_mangle]
pub extern "C" fn cnc_queue_session_player_count() -> i32 {
    session_player_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_session_player_process_time(i: i32) -> i32 {
    session_player_process_time(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_set_options_game_speed(v: i32) {
    set_options_game_speed(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_set_rule_max_iq(v: i32) {
    set_rule_max_iq(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_set_scen_seed(v: u64) {
    set_scen_seed(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_conn_setup(n: i32, ids: *const i32) {
    conn_setup(n, ids);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_conn_push_incoming(buf: *const c_void, len: i32, id: i32) {
    conn_push_incoming(buf, len, id);
}
#[no_mangle]
pub extern "C" fn cnc_queue_conn_clear_incoming() {
    conn_clear_incoming();
}
#[no_mangle]
pub extern "C" fn cnc_queue_conn_num_connections() -> i32 {
    conn_num_connections()
}
#[no_mangle]
pub extern "C" fn cnc_queue_conn_service_count() -> i32 {
    conn_service_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_conn_send_count() -> i32 {
    conn_send_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_conn_last_send_len() -> i32 {
    conn_last_send_len()
}
#[no_mangle]
pub extern "C" fn cnc_queue_conn_last_ack() -> i32 {
    conn_last_ack()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_conn_sent_bytes(buf: *mut c_void, cap: i32) -> i32 {
    conn_sent_bytes(buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_queue_set_response_time(v: u64) {
    set_response_time(v);
}
#[no_mangle]
pub extern "C" fn cnc_queue_set_private_num_send(v: i32) {
    set_private_num_send(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_conn_get_timing(
    retry: *mut u64,
    maxretries: *mut i32,
    timeout: *mut u64,
) {
    conn_get_timing(retry, maxretries, timeout);
}
#[no_mangle]
pub extern "C" fn cnc_queue_keyboard_set(checkval: i32, getval: i32) {
    keyboard_set(checkval, getval);
}
#[no_mangle]
pub extern "C" fn cnc_queue_mouse_set(x: i32, y: i32) {
    mouse_set(x, y);
}
#[no_mangle]
pub extern "C" fn cnc_queue_call_back_count() -> i32 {
    call_back_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_reconnect_dialog_count() -> i32 {
    reconnect_dialog_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_reconnect_dialog_last(
    reconn: *mut i32,
    fresh: *mut i32,
    oldest: *mut i32,
    timeval: *mut u64,
) -> i32 {
    reconnect_dialog_last(reconn, fresh, oldest, timeval);
    reconnect_dialog_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_destroy_conn_count() -> i32 {
    destroy_conn_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_reconnect_modem_set(v: i32) -> i32 {
    reconnect_modem_set(v)
}
#[no_mangle]
pub extern "C" fn cnc_queue_mono_enable_count() -> i32 {
    mono_enable_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_mono_disable_count() -> i32 {
    mono_disable_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_mono_is_enabled() -> i32 {
    mono_is_enabled()
}
#[no_mangle]
pub extern "C" fn cnc_queue_mono_print_count() -> i32 {
    mono_print_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_mono_last_text(buf: *mut c_char, cap: i32) -> i32 {
    mono_last_text(buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_queue_msgbox_count() -> i32 {
    msgbox_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_msgbox_last() -> i32 {
    msgbox_last()
}
#[no_mangle]
pub extern "C" fn cnc_queue_prog_end_count() -> i32 {
    prog_end_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_emergency_exit_count() -> i32 {
    emergency_exit_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_emergency_exit_last() -> i32 {
    emergency_exit_last()
}
#[no_mangle]
pub extern "C" fn cnc_queue_keyboard_process_count() -> i32 {
    keyboard_process_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_keyboard_process_last() -> i32 {
    keyboard_process_last()
}
#[no_mangle]
pub extern "C" fn cnc_queue_rec_file_reset() {
    rec_file_reset();
}
#[no_mangle]
pub extern "C" fn cnc_queue_rec_file_rewind() {
    rec_file_rewind();
}
#[no_mangle]
pub extern "C" fn cnc_queue_rec_file_len() -> i32 {
    rec_file_len()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_rec_file_bytes(buf: *mut c_void, cap: i32) -> i32 {
    rec_file_bytes(buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_queue_exec_record_reset() {
    exec_record_reset();
}
#[no_mangle]
pub extern "C" fn cnc_queue_exec_count() -> i32 {
    exec_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_exec_type(i: i32) -> i32 {
    exec_type(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_exec_frame(i: i32) -> i32 {
    exec_frame(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_exec_id(i: i32) -> i32 {
    exec_id(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_exec_whom(i: i32) -> i32 {
    exec_whom(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_exec_mission(i: i32) -> i32 {
    exec_mission(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_heap_clear() {
    heap_clear();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_heap_add_infantry(p: *mut c_void) {
    heap_add_infantry(p);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_heap_add_unit(p: *mut c_void) {
    heap_add_unit(p);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_heap_add_vessel(p: *mut c_void) {
    heap_add_vessel(p);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_heap_add_building(p: *mut c_void) {
    heap_add_building(p);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_heap_add_house(p: *mut c_void) {
    heap_add_house(p);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_heap_add_anim(p: *mut c_void) {
    heap_add_anim(p);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_layer_add(layer: i32, p: *mut c_void) {
    layer_add(layer, p);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_logic_add(p: *mut c_void) {
    logic_add(p);
}
#[no_mangle]
pub extern "C" fn cnc_queue_map_input_count() -> i32 {
    map_input_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_map_render_count() -> i32 {
    map_render_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_map_redraw_count() -> i32 {
    map_redraw_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_map_input_set(key: i32, x: i32, y: i32) {
    map_input_set(key, x, y);
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_count() -> i32 {
    out_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_count() -> i32 {
    do_count()
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_type(i: i32) -> i32 {
    out_type(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_type(i: i32) -> i32 {
    do_type(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_frame(i: i32) -> u32 {
    out_frame(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_frame(i: i32) -> u32 {
    do_frame(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_id(i: i32) -> u32 {
    out_id(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_id(i: i32) -> u32 {
    do_id(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_executed(i: i32) -> i32 {
    out_executed(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_executed(i: i32) -> i32 {
    do_executed(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_whom(i: i32) -> i32 {
    out_whom(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_whom(i: i32) -> i32 {
    do_whom(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_mission(i: i32) -> i32 {
    out_mission(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_mission(i: i32) -> i32 {
    do_mission(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_target(i: i32) -> i32 {
    out_target(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_target(i: i32) -> i32 {
    do_target(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_dest(i: i32) -> i32 {
    out_dest(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_dest(i: i32) -> i32 {
    do_dest(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_speed(i: i32) -> i32 {
    out_speed(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_max_speed(i: i32) -> i32 {
    out_max_speed(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_crc(i: i32) -> u64 {
    do_crc(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_cmd_count(i: i32) -> i32 {
    do_cmd_count(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_delay(i: i32) -> i32 {
    do_delay(i)
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_add_raw(type_: i32, frame: u32, id: u32, executed: i32) {
    do_add_raw(type_, frame, id, executed);
}
#[no_mangle]
pub extern "C" fn cnc_queue_out_add_raw(type_: i32, frame: u32, id: u32, executed: i32) {
    out_add_raw(type_, frame, id, executed);
}
#[no_mangle]
pub extern "C" fn cnc_queue_do_set_frame_info(i: i32, crc: u64, cmdcount: i32, delay: i32) {
    do_set_frame_info(i, crc, cmdcount, delay);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_event_write_fields(
    evp: *mut c_void,
    type_: i32,
    frame: u32,
    id: u32,
    executed: i32,
    whom: i32,
    mission: i32,
    target: i32,
    dest: i32,
) {
    event_write_fields(evp, type_, frame, id, executed, whom, mission, target, dest);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_event_read_fields(
    evp: *const c_void,
    type_: *mut i32,
    frame: *mut u32,
    id: *mut u32,
    executed: *mut i32,
    whom: *mut i32,
    mission: *mut i32,
    target: *mut i32,
    dest: *mut i32,
) {
    event_read_fields(evp, type_, frame, id, executed, whom, mission, target, dest);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_mission(
    whom: TargetClass,
    mission: MissionType,
    target: i32,
    destination: i32,
) -> bool {
    queue_mission(whom, mission, target, destination)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_mission_f(
    whom: TargetClass,
    mission: MissionType,
    target: i32,
    destination: i32,
    speed: SpeedType,
    maxspeed: MPHType,
) -> bool {
    queue_mission_f(whom, mission, target, destination, speed, maxspeed)
}
#[no_mangle]
pub extern "C" fn cnc_queue_options() -> bool {
    queue_options()
}
#[no_mangle]
pub extern "C" fn cnc_queue_exit() -> bool {
    queue_exit()
}
#[no_mangle]
pub extern "C" fn cnc_queue_ai() {
    queue_ai();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_add_uncompressed_events(
    buf: *mut c_void,
    bufsize: i32,
    frame_delay: i32,
    size: i32,
    cap: i32,
) -> i32 {
    add_uncompressed_events(buf, bufsize, frame_delay, size, cap)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_add_compressed_events(
    buf: *mut c_void,
    bufsize: i32,
    frame_delay: i32,
    size: i32,
    cap: i32,
) -> i32 {
    add_compressed_events(buf, bufsize, frame_delay, size, cap)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_extract_uncompressed_events(
    buf: *mut c_void,
    bufsize: i32,
) -> i32 {
    extract_uncompressed_events(buf, bufsize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_extract_compressed_events(
    buf: *mut c_void,
    bufsize: i32,
) -> i32 {
    extract_compressed_events(buf, bufsize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_add_crc(crc: *mut u64, val: u64) {
    add_crc(crc, val);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_queue_dump_packet_too_late(
    event: *mut EventClass,
    net: *mut ConnManClass,
    their_frame: *mut i64,
    their_sent: *mut u16,
    their_recv: *mut u16,
) {
    dump_packet_too_late(event, net, their_frame, their_sent, their_recv);
}
#[no_mangle]
pub extern "C" fn cnc_queue_check_mirror() {
    check_mirror();
}
#[no_mangle]
pub extern "C" fn cnc_queue_event_size() -> usize {
    event_size()
}
#[no_mangle]
pub extern "C" fn cnc_queue_event_length_of(type_: i32) -> i32 {
    event_length_of(type_)
}
