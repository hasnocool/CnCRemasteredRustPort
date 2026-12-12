//! `TIBERIANDAWN/NETDLG.CPP` -- the live TD network dialogs.
//!
//! Measured with `tools/measure_units.py --defines shipped
//! TIBERIANDAWN/NETDLG.CPP`: **2733 own live lines**. Unlike the Red
//! Alert twin (`cnc_netdlg`, six `//PG` stubs over an `#if (0)` body),
//! the TD body ships compiled in: `Init_Network`/`Shutdown_Network`,
//! `Process_Global_Packet`, `Destroy_Connection`,
//! `Remote_Connect`/`Server_Remote_Connect`/`Client_Remote_Connect`,
//! the Join/New/Fake network-game dialogs, `Compute_Name_CRC`,
//! `Net_Reconnect_Dialog` and `Wait_For_Focus`.
//!
//! The closure is carried by `cpp/extracted/netdlg_td/
//! netdlgstub_td.h`/`.cpp` -- the flattened gadget hierarchy, the
//! IPX/TCPIP/DDE recorders over scripted packet queues, the
//! multiplayer globals and the window layer -- translated with the
//! unit so both halves of the differential harness run the same
//! closure. `tools/prepare_netdlg_td.py` routes the umbrellas and
//! asserts the extraction; `tools/patch_netdlg_td_output.py`
//! flattens the gadget bases and restores the base constructors the
//! translator drops.
//! `GlobalPacketType` and `NodeNameType` keep the shipped union
//! overlays (`GlobalPacketUnion`/`NodeNameUnion`, field `U`): the
//! GameInfo/PlayerInfo/ScenarioInfo/Message/ResponseTime/Reject/
//! Chat structs of the packet, and the Game/Player/Chat structs
//! of the node (SESSION.H), each alias one storage, sized by the
//! largest member.
//! `NameCRC`/`Add_CRC`/`Compute_Name_CRC` are u32 -- Win32 `unsigned long` -- with the
//! shift/add wrapping at 32 bits; the `extern "C"` CRC entry points
//! widen to u64 zero-extended for the C++ harness ABI.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[macro_export]
macro_rules! switch {
    ($e:expr) => {{
        $e
    }};
}

/// `snprintf` for the two stub sites (`Text_String`'s `TXT%d` and
/// `Connection_Name`'s `CONN%d`): formats the single `%d` in `fmt`
/// with `value`, truncated to `size` bytes including the terminator.
pub unsafe fn cnc_snprintf(
    dst: *mut std::ffi::c_char,
    size: usize,
    fmt: *const std::ffi::c_char,
    value: i32,
) {
    unsafe {
        if dst.is_null() || size == 0 {
            return;
        }
        let fmt_str = if fmt.is_null() {
            ""
        } else {
            std::ffi::CStr::from_ptr(fmt).to_str().unwrap_or("")
        };
        let rendered = fmt_str.replacen("%d", &value.to_string(), 1);
        let bytes = rendered.as_bytes();
        let n = bytes.len().min(size - 1);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst as *mut u8, n);
        *dst.add(n) = 0;
    }
}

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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

use std::ffi::{c_char, c_void};

fn lc<T>(p: &mut std::cell::LazyCell<T>) -> &mut T {
    std::cell::LazyCell::force_mut(p)
}

// -- friendly wrappers over the shipped definitions -------------------------

pub fn init_network() -> bool {
    unsafe { Init_Network_172() }
}
pub fn shutdown_network() {
    unsafe { Shutdown_Network_173() }
}
/// # Safety: `packet`/`address` valid for the call (may be null-checked
/// only where the shipped body dereferences unconditionally).
pub unsafe fn process_global_packet(
    packet: *mut GlobalPacketType,
    address: *mut IPXAddressClass,
) -> bool {
    unsafe { Process_Global_Packet_174(packet, address) }
}
pub fn destroy_connection(id: i32, error: i32) {
    unsafe { Destroy_Connection_177(id, error) }
}
pub fn remote_connect() -> bool {
    unsafe { Remote_Connect_179() }
}
pub fn server_remote_connect() -> bool {
    unsafe { Server_Remote_Connect_182() }
}
pub fn client_remote_connect() -> bool {
    unsafe { Client_Remote_Connect_184() }
}
/// # Safety: `name` NUL-terminated.
pub unsafe fn compute_name_crc(name: *mut c_char) -> u32 {
    unsafe { Compute_Name_CRC_176(name) }
}
pub fn net_reconnect_dialog(reconn: i32, fresh: i32, oldest_index: i32, timeval: u64) {
    unsafe { Net_Reconnect_Dialog_198(reconn, fresh, oldest_index, timeval as u32) }
}
pub fn wait_for_focus() {
    unsafe { Wait_For_Focus_203() }
}
/// # Safety: `gamelist` valid.
pub unsafe fn clear_game_list(gamelist: *mut ListClass) {
    unsafe { Clear_Game_List_191(gamelist) }
}
/// # Safety: `playerlist` valid.
pub unsafe fn clear_player_list(playerlist: *mut ListClass) {
    unsafe { Clear_Player_List_188(playerlist) }
}
/// # Safety: `playername`/`playerlist` valid.
pub unsafe fn request_to_join(
    playername: *mut c_char,
    join_index: i32,
    playerlist: *mut ListClass,
    house: HousesType,
    color: i32,
) -> i32 {
    unsafe { Request_To_Join_189(playername, join_index, playerlist, house, color) }
}
pub fn send_join_queries(curgame: i32, gamenow: i32, playernow: i32) {
    unsafe { Send_Join_Queries_187(curgame, gamenow, playernow) }
}
/// # Safety: all pointers valid.
pub unsafe fn get_join_responses(
    joinstate: *mut JoinStateType,
    gamelist: *mut ListClass,
    playerlist: *mut ColorListClass,
    join_index: i32,
) -> JoinEventType {
    unsafe { Get_Join_Responses_190(joinstate, gamelist, playerlist, join_index) }
}
/// # Safety: `playerlist` valid.
pub unsafe fn get_newgame_responses(playerlist: *mut ColorListClass) -> JoinEventType {
    unsafe { Get_NewGame_Responses_197(playerlist) }
}
pub fn net_join_dialog() -> i32 {
    unsafe { Net_Join_Dialog_180() }
}
pub fn net_new_dialog() -> i32 {
    unsafe { Net_New_Dialog_181() }
}
pub fn net_fake_new_dialog() -> i32 {
    unsafe { Net_Fake_New_Dialog_183() }
}
pub fn net_fake_join_dialog() -> i32 {
    unsafe { Net_Fake_Join_Dialog_185() }
}

// -- stub controls (the same scripted closure the harness drives) ----------

pub fn stub_reset() {
    unsafe { Stub_ResetAll_135() }
}
pub fn stub_push_key(key: i32) {
    unsafe { Stub_PushKey_120(key) }
}
pub fn stub_clear_keys() {
    unsafe { Stub_ClearKeys_121() }
}
/// # Safety: both pointers valid.
pub fn stub_push_global_packet(packet: *const GlobalPacketType, address: *const IPXAddressClass) {
    unsafe { Stub_PushGlobalPacket_126(packet, address) }
}
pub fn stub_clear_global_packets() {
    unsafe { Stub_ClearGlobalPackets_127() }
}
pub fn stub_pending_global_packets() -> i32 {
    unsafe { Stub_PendingGlobalPackets_128() }
}
pub fn stub_set_tick(now: i64) {
    unsafe { Stub_SetTick_132(now as i32) }
}
pub fn stub_set_mouse_state(count: i32) {
    unsafe { Stub_SetMouseState_133(count) }
}
pub fn stub_set_focus_after_checks(count: i32) {
    unsafe { Stub_SetFocusAfterChecks_134(count) }
}

// -- C ABI boundary for the C++ differential harness -------------------------
// Bool returns are widened to i32 (0/1) for the same reason cnc_netdlg
// widens its u8/bool returns: a 1-byte bool return leaves the upper
// bits of the return register unguaranteed for an int reader.

fn copy_cstr(out: *mut c_char, len: usize, src: *const c_char) -> i32 {
    unsafe {
        if out.is_null() || len == 0 {
            return 0;
        }
        if src.is_null() {
            *out = 0;
            return 0;
        }
        let bytes = std::ffi::CStr::from_ptr(src).to_bytes();
        let n = bytes.len().min(len - 1);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out as *mut u8, n);
        *out.add(n) = 0;
        n as i32
    }
}

fn copy_fixed(out: *mut c_char, len: usize, src: *const c_char, max: usize) -> i32 {
    unsafe {
        if out.is_null() || len == 0 {
            return 0;
        }
        let mut n = 0usize;
        while n < max && n < len - 1 && *src.add(n) != 0 {
            *out.add(n) = *src.add(n);
            n += 1;
        }
        *out.add(n) = 0;
        n as i32
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_init_network() -> i32 {
    init_network() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_shutdown_network() {
    shutdown_network()
}
/// # Safety: pointers valid for the call.
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_process_global_packet(
    packet: *mut GlobalPacketType,
    address: *mut IPXAddressClass,
) -> i32 {
    process_global_packet(packet, address) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_destroy_connection(id: i32, error: i32) {
    destroy_connection(id, error)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_remote_connect() -> i32 {
    remote_connect() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_server_remote_connect() -> i32 {
    server_remote_connect() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_client_remote_connect() -> i32 {
    client_remote_connect() as i32
}
/// # Safety: `name` NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_compute_name_crc(name: *mut c_char) -> u64 {
    // The C++ side declares Win32 `unsigned long` (64-bit on the
    // Linux harness build); widen the u32 CRC zero-extended.
    compute_name_crc(name) as u64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_net_reconnect_dialog(
    reconn: i32,
    fresh: i32,
    oldest_index: i32,
    timeval: u64,
) {
    net_reconnect_dialog(reconn, fresh, oldest_index, timeval)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_wait_for_focus() {
    wait_for_focus()
}
/// # Safety: `list` valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_clear_game_list(list: *mut ListClass) {
    clear_game_list(list)
}
/// # Safety: `list` valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_clear_player_list(list: *mut ListClass) {
    clear_player_list(list)
}
/// # Safety: pointers valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_request_to_join(
    playername: *mut c_char,
    join_index: i32,
    playerlist: *mut ListClass,
    house: i32,
    color: i32,
) -> i32 {
    request_to_join(
        playername,
        join_index,
        playerlist,
        house as HousesType,
        color,
    )
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_send_join_queries(
    curgame: i32,
    gamenow: i32,
    playernow: i32,
) {
    send_join_queries(curgame, gamenow, playernow)
}
/// # Safety: pointers valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_get_join_responses(
    joinstate: *mut i32,
    gamelist: *mut ListClass,
    playerlist: *mut ColorListClass,
    join_index: i32,
) -> i32 {
    get_join_responses(
        joinstate as *mut JoinStateType,
        gamelist,
        playerlist,
        join_index,
    ) as i32
}
/// # Safety: `playerlist` valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_get_newgame_responses(
    playerlist: *mut ColorListClass,
) -> i32 {
    get_newgame_responses(playerlist) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_net_join_dialog() -> i32 {
    net_join_dialog()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_net_new_dialog() -> i32 {
    net_new_dialog()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_net_fake_new_dialog() -> i32 {
    net_fake_new_dialog()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_net_fake_join_dialog() -> i32 {
    net_fake_join_dialog()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_reset() {
    stub_reset()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_push_key(key: i32) {
    stub_push_key(key)
}
/// # Safety: pointers valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_push_global_packet(
    packet: *const GlobalPacketType,
    address: *const IPXAddressClass,
) {
    stub_push_global_packet(packet, address)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_tick(now: i64) {
    stub_set_tick(now)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_mouse_state(count: i32) {
    stub_set_mouse_state(count)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_focus_after(count: i32) {
    stub_set_focus_after_checks(count)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_global_packet_size() -> usize {
    std::mem::size_of::<GlobalPacketType>()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_node_name_size() -> usize {
    std::mem::size_of::<NodeNameType>()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_ipx_address_size() -> usize {
    std::mem::size_of::<IPXAddressClass>()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_list_class_size() -> usize {
    std::mem::size_of::<ListClass>()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_color_list_size() -> usize {
    std::mem::size_of::<ColorListClass>()
}

// Int-global selectors for stub_set_int/stub_get_int:
//  0 MPlayerCount      1 MPlayerColorIdx   2 MPlayerPrefColor
//  3 MPlayerHouse      4 MPlayerLocalID    5 MPlayerBases
//  6 MPlayerCredits    7 MPlayerTiberium   8 MPlayerGoodies
//  9 MPlayerGhosts    10 MPlayerSolo      11 MPlayerUnitCount
// 12 ScenarioIdx      13 Scenario         14 BuildLevel
// 15 Seed             16 IsBridge         17 NetOpen
// 18 NetStealth       19 GameInFocus      20 InMainLoop
// 21 IsV107           22 GameToPlay       23 Special.IsCaptureTheFlag
// 24 Special.IsTGrowth 25 Special.IsTSpread 26 Options.GameSpeed
// 27 Stub_VersionValue 28 Ipx.InitResult  29 Ipx.NumSendScript
// 30 Winsock.Connected 31 Stub_SpawnWChatResult 32 Stub_SendDDEResult
// 33 SeenBuff.Width    34 SeenBuff.Height 35 MPlayerMax
// 36 GameStatisticsPacketSent 37 AllSurfaces.SurfacesRestored
// 38 Ipx.CreateResult
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_int(which: i32, value: i32) {
    unsafe {
        match which {
            0 => *MPlayerCount_56_get_mut() = value,
            1 => *MPlayerColorIdx_58_get_mut() = value,
            2 => *MPlayerPrefColor_59_get_mut() = value,
            3 => *MPlayerHouse_60_get_mut() = value as HousesType,
            4 => *MPlayerLocalID_57_get_mut() = value as u8,
            5 => *MPlayerBases_61_get_mut() = value,
            6 => *MPlayerCredits_62_get_mut() = value,
            7 => *MPlayerTiberium_63_get_mut() = value,
            8 => *MPlayerGoodies_64_get_mut() = value,
            9 => *MPlayerGhosts_65_get_mut() = value,
            10 => *MPlayerSolo_66_get_mut() = value,
            11 => *MPlayerUnitCount_67_get_mut() = value,
            12 => *ScenarioIdx_39_get_mut() = value,
            13 => *Scenario_38_get_mut() = value as u32,
            14 => *BuildLevel_75_get_mut() = value as u32,
            15 => *Seed_76_get_mut() = value,
            16 => *IsBridge_43_get_mut() = value,
            17 => *NetOpen_41_get_mut() = value != 0,
            18 => *NetStealth_42_get_mut() = value != 0,
            19 => *GameInFocus_26_get_mut() = value != 0,
            20 => *InMainLoop_27_get_mut() = value != 0,
            21 => *IsV107_40_get_mut() = value != 0,
            22 => *GameToPlay_37_get_mut() = value as GameEnum,
            23 => (*Special_36_get_mut()).IsCaptureTheFlag = value as u32,
            24 => (*Special_36_get_mut()).IsTGrowth = value as u32,
            25 => (*Special_36_get_mut()).IsTSpread = value as u32,
            26 => (*Options_33_get_mut()).GameSpeed = value as u32,
            27 => *Stub_VersionValue_86_get_mut() = value,
            28 => (*Ipx_29_get_mut()).InitResult = value,
            29 => (*Ipx_29_get_mut()).NumSendScript = value,
            30 => (*Winsock_30_get_mut()).Connected = value,
            31 => *Stub_SpawnWChatResult_89_get_mut() = value,
            32 => *Stub_SendDDEResult_91_get_mut() = value,
            33 => (*SeenBuff_18_get_mut()).Width = value,
            34 => (*SeenBuff_18_get_mut()).Height = value,
            35 => *MPlayerMax_78_get_mut() = value,
            36 => *GameStatisticsPacketSent_79_get_mut() = value != 0,
            37 => (*AllSurfaces_21_get_mut()).SurfacesRestored = value,
            38 => (*Ipx_29_get_mut()).CreateResult = value != 0,
            _ => {}
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_get_int(which: i32) -> i32 {
    unsafe {
        match which {
            0 => *MPlayerCount_56_get(),
            1 => *MPlayerColorIdx_58_get(),
            2 => *MPlayerPrefColor_59_get(),
            3 => *MPlayerHouse_60_get() as i32,
            4 => *MPlayerLocalID_57_get() as i32,
            5 => *MPlayerBases_61_get(),
            6 => *MPlayerCredits_62_get(),
            7 => *MPlayerTiberium_63_get(),
            8 => *MPlayerGoodies_64_get(),
            9 => *MPlayerGhosts_65_get(),
            10 => *MPlayerSolo_66_get(),
            11 => *MPlayerUnitCount_67_get(),
            12 => *ScenarioIdx_39_get(),
            13 => *Scenario_38_get() as i32,
            14 => *BuildLevel_75_get() as i32,
            15 => *Seed_76_get(),
            16 => *IsBridge_43_get(),
            17 => *NetOpen_41_get() as i32,
            18 => *NetStealth_42_get() as i32,
            19 => *GameInFocus_26_get() as i32,
            20 => *InMainLoop_27_get() as i32,
            21 => *IsV107_40_get() as i32,
            22 => *GameToPlay_37_get() as i32,
            23 => (*Special_36_get()).IsCaptureTheFlag as i32,
            24 => (*Special_36_get()).IsTGrowth as i32,
            25 => (*Special_36_get()).IsTSpread as i32,
            26 => (*Options_33_get()).GameSpeed as i32,
            27 => *Stub_VersionValue_86_get(),
            28 => (*Ipx_29_get()).InitResult,
            29 => (*Ipx_29_get()).NumSendScript,
            30 => (*Winsock_30_get()).Connected,
            31 => *Stub_SpawnWChatResult_89_get(),
            32 => *Stub_SendDDEResult_91_get(),
            33 => (*SeenBuff_18_get()).Width,
            34 => (*SeenBuff_18_get()).Height,
            35 => *MPlayerMax_78_get(),
            36 => *GameStatisticsPacketSent_79_get() as i32,
            37 => (*AllSurfaces_21_get()).SurfacesRestored,
            38 => (*Ipx_29_get()).CreateResult as i32,
            _ => 0,
        }
    }
}
// u64 selectors: 0 MPlayerMaxAhead, 1 Ipx.ResponseTimeScript, 2 TickCount.Now
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_u64(which: i32, value: u64) {
    unsafe {
        match which {
            0 => *MPlayerMaxAhead_68_get_mut() = value as u32,
            1 => (*Ipx_29_get_mut()).ResponseTimeScript = value as u32,
            2 => (*TickCount_17_get_mut()).Now = value as i32,
            _ => {}
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_get_u64(which: i32) -> u64 {
    unsafe {
        match which {
            0 => (*MPlayerMaxAhead_68_get()) as u64,
            1 => (*Ipx_29_get()).ResponseTimeScript as u64,
            2 => (*TickCount_17_get()).Now as u64,
            _ => 0,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_mplayer_name(s: *const c_char) {
    unsafe {
        let dst = (*MPlayerName_51_get_mut()).as_mut_ptr();
        let n = if s.is_null() {
            0
        } else {
            std::ffi::CStr::from_ptr(s).to_bytes().len()
        };
        for i in 0..12 {
            *dst.add(i) = if i < n { *s.add(i) } else { 0 };
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_mplayer_game_name(s: *const c_char) {
    unsafe {
        let dst = (*MPlayerGameName_52_get_mut()).as_mut_ptr();
        let n = if s.is_null() {
            0
        } else {
            std::ffi::CStr::from_ptr(s).to_bytes().len()
        };
        for i in 0..12 {
            *dst.add(i) = if i < n { *s.add(i) } else { 0 };
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_get_mplayer_name(out: *mut c_char, len: usize) -> i32 {
    unsafe { copy_fixed(out, len, (*MPlayerName_51_get()).as_ptr(), 12) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_get_mplayer_game_name(
    out: *mut c_char,
    len: usize,
) -> i32 {
    unsafe { copy_fixed(out, len, (*MPlayerGameName_52_get()).as_ptr(), 12) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_mplayer_id(i: i32, v: i32) {
    unsafe { (*MPlayerID_54_get_mut())[i as usize] = v as u8 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_get_mplayer_id(i: i32) -> i32 {
    unsafe { (*MPlayerID_54_get())[i as usize] as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_mplayer_house_arr(i: i32, v: i32) {
    unsafe { (*MPlayerHouses_55_get_mut())[i as usize] = v as HousesType }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_get_mplayer_house_arr(i: i32) -> i32 {
    unsafe { (*MPlayerHouses_55_get())[i as usize] as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_mplayer_name_arr(i: i32, s: *const c_char) {
    unsafe {
        let dst = (*MPlayerNames_53_get_mut())[i as usize].as_mut_ptr();
        let n = if s.is_null() {
            0
        } else {
            std::ffi::CStr::from_ptr(s).to_bytes().len()
        };
        for k in 0..12 {
            *dst.add(k) = if k < n { *s.add(k) } else { 0 };
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_get_mplayer_name_arr(
    i: i32,
    out: *mut c_char,
    len: usize,
) -> i32 {
    unsafe { copy_fixed(out, len, (*MPlayerNames_53_get())[i as usize].as_ptr(), 12) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_their_process_time(i: i32, v: i32) {
    unsafe { (*TheirProcessTime_74_get_mut())[i as usize] = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_get_their_process_time(i: i32) -> i32 {
    unsafe { (*TheirProcessTime_74_get())[i as usize] }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_house_is_human(h: i32) -> i32 {
    unsafe {
        let p = HouseClass::As_Pointer(h as HousesType);
        (*p).IsHuman as i32
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_house_is_started(h: i32) -> i32 {
    unsafe {
        let p = HouseClass::As_Pointer(h as HousesType);
        (*p).IsStarted as i32
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_set_house_flags(h: i32, human: i32, started: i32) {
    unsafe {
        let p = HouseClass::As_Pointer(h as HousesType);
        (*p).IsHuman = human as u32;
        (*p).IsStarted = started as u32;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_send_calls() -> i32 {
    unsafe { (*Ipx_29_get()).SendCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_ack() -> i32 {
    unsafe { (*Ipx_29_get()).LastAck }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_len() -> i32 {
    unsafe { (*Ipx_29_get()).LastLen }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_sent_command() -> i32 {
    unsafe { (*Ipx_29_get()).LastSent.Command as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_sent_name(
    out: *mut c_char,
    len: usize,
) -> i32 {
    unsafe { copy_fixed(out, len, (*Ipx_29_get()).LastSent.Name.as_ptr(), 12) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_sent_gameinfo_isopen() -> i32 {
    unsafe { (*Ipx_29_get()).LastSent.U.GameInfo.IsOpen as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_sent_gameinfo_version() -> u64 {
    unsafe { (*Ipx_29_get()).LastSent.U.GameInfo.Version as u64 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_sent_player_house() -> i32 {
    unsafe { (*Ipx_29_get()).LastSent.U.PlayerInfo.House as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_sent_player_color() -> i32 {
    unsafe { (*Ipx_29_get()).LastSent.U.PlayerInfo.Color as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_sent_player_namecrc() -> u64 {
    unsafe { (*Ipx_29_get()).LastSent.U.PlayerInfo.NameCRC as u64 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_service_calls() -> i32 {
    unsafe { (*Ipx_29_get()).ServiceCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_timing_retry() -> i32 {
    unsafe { (*Ipx_29_get()).TimingRetry }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_timing_max_retries() -> i32 {
    unsafe { (*Ipx_29_get()).TimingMaxRetries }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_timing_timeout() -> i32 {
    unsafe { (*Ipx_29_get()).TimingTimeout }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_bridge_num(out: *mut u8, len: usize) -> i32 {
    unsafe {
        if out.is_null() {
            return 0;
        }
        let n = len.min(4);
        std::ptr::copy_nonoverlapping((*Ipx_29_get()).BridgeNetNum.as_ptr(), out, n);
        n as i32
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_create_calls() -> i32 {
    unsafe { (*Ipx_29_get()).CreateCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_create_id() -> i32 {
    unsafe { (*Ipx_29_get()).LastCreateID }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_create_name(
    out: *mut c_char,
    len: usize,
) -> i32 {
    unsafe { copy_cstr(out, len, (*Ipx_29_get()).LastCreateName.as_ptr()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_delete_calls() -> i32 {
    unsafe { (*Ipx_29_get()).DeleteCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_last_delete_id() -> i32 {
    unsafe { (*Ipx_29_get()).LastDeleteID }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_ipx_get_calls() -> i32 {
    unsafe { (*Ipx_29_get()).GetCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messages_add_calls() -> i32 {
    unsafe { (*Messages_35_get()).AddMessageCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messages_last_message(
    out: *mut c_char,
    len: usize,
) -> i32 {
    unsafe { copy_cstr(out, len, (*Messages_35_get()).LastMessage.as_ptr()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messages_last_color() -> i32 {
    unsafe { (*Messages_35_get()).LastColor }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messages_last_timeout() -> i32 {
    unsafe { (*Messages_35_get()).LastTimeout }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messages_last_magic() -> i32 {
    unsafe { (*Messages_35_get()).LastMagic as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messages_last_crc() -> i32 {
    unsafe { (*Messages_35_get()).LastCRC as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messages_editing() -> i32 {
    unsafe { (*Messages_35_get()).Editing }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messages_draw_calls() -> i32 {
    unsafe { (*Messages_35_get()).DrawCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messages_input_calls() -> i32 {
    unsafe { (*Messages_35_get()).InputCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messages_manage_calls() -> i32 {
    unsafe { (*Messages_35_get()).ManageCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messages_add_edit_calls() -> i32 {
    unsafe { (*Messages_35_get()).AddEditCalls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_games_count() -> i32 {
    unsafe { DynamicVectorClass_NodeNameType_ptr_::Count(&raw const (*Games_80_get())) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_players_count() -> i32 {
    unsafe { DynamicVectorClass_NodeNameType_ptr_::Count(&raw const (*Players_81_get())) }
}
fn fill_fixed(dst: *mut c_char, s: *const c_char, max: usize) {
    unsafe {
        for i in 0..max {
            *dst.add(i) = 0;
        }
        if !s.is_null() {
            let n = std::ffi::CStr::from_ptr(s).to_bytes().len().min(max - 1);
            std::ptr::copy_nonoverlapping(s as *const u8, dst as *mut u8, n);
        }
    }
}
/// # Safety: `name`/`net`/`node` valid (net 4 bytes, node 6 bytes).
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_add_game(
    name: *const c_char,
    isopen: i32,
    version: u64,
    lasttime: u64,
    net: *const u8,
    node: *const u8,
) {
    unsafe {
        let who = Box::into_raw(Box::new(NodeNameType::default()));
        fill_fixed((*who).Name.as_mut_ptr(), name, 12);
        if !net.is_null() {
            std::ptr::copy_nonoverlapping(net, (*who).Address.NetworkNumber.as_mut_ptr(), 4);
        }
        if !node.is_null() {
            std::ptr::copy_nonoverlapping(node, (*who).Address.NodeAddress.as_mut_ptr(), 6);
        }
        (*who).U.Game.IsOpen = isopen as u8;
        (*who).U.Game.Version = version as u32;
        (*who).U.Game.LastTime = lasttime as u32;
        DynamicVectorClass_NodeNameType_ptr_::Add(&raw mut (*Games_80_get_mut()), who);
    }
}
/// # Safety: `name`/`net`/`node` valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_add_player(
    name: *const c_char,
    house: i32,
    color: i32,
    id: i32,
    net: *const u8,
    node: *const u8,
) {
    unsafe {
        let who = Box::into_raw(Box::new(NodeNameType::default()));
        fill_fixed((*who).Name.as_mut_ptr(), name, 12);
        if !net.is_null() {
            std::ptr::copy_nonoverlapping(net, (*who).Address.NetworkNumber.as_mut_ptr(), 4);
        }
        if !node.is_null() {
            std::ptr::copy_nonoverlapping(node, (*who).Address.NodeAddress.as_mut_ptr(), 6);
        }
        (*who).U.Player.House = house as HousesType;
        (*who).U.Player.Color = color as u8;
        (*who).U.Player.ID = id as HousesType;
        DynamicVectorClass_NodeNameType_ptr_::Add(&raw mut (*Players_81_get_mut()), who);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_game_name(i: i32, out: *mut c_char, len: usize) -> i32 {
    unsafe {
        let who = *DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
            &raw mut (*Games_80_get_mut()),
            i,
        );
        copy_fixed(out, len, (*who).Name.as_ptr(), 12)
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_game_isopen(i: i32) -> i32 {
    unsafe {
        let who = *DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
            &raw mut (*Games_80_get_mut()),
            i,
        );
        (*who).U.Game.IsOpen as i32
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_game_version(i: i32) -> u64 {
    unsafe {
        let who = *DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
            &raw mut (*Games_80_get_mut()),
            i,
        );
        (*who).U.Game.Version as u64
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_game_lasttime(i: i32) -> u64 {
    unsafe {
        let who = *DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
            &raw mut (*Games_80_get_mut()),
            i,
        );
        (*who).U.Game.LastTime as u64
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_player_name(
    i: i32,
    out: *mut c_char,
    len: usize,
) -> i32 {
    unsafe {
        let who = *DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
            &raw mut (*Players_81_get_mut()),
            i,
        );
        copy_fixed(out, len, (*who).Name.as_ptr(), 12)
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_player_house(i: i32) -> i32 {
    unsafe {
        let who = *DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
            &raw mut (*Players_81_get_mut()),
            i,
        );
        (*who).U.Player.House as i32
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_player_color(i: i32) -> i32 {
    unsafe {
        let who = *DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
            &raw mut (*Players_81_get_mut()),
            i,
        );
        (*who).U.Player.Color as i32
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_player_id(i: i32) -> i32 {
    unsafe {
        let who = *DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
            &raw mut (*Players_81_get_mut()),
            i,
        );
        (*who).U.Player.ID as i32
    }
}
/// # Safety: `name` valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_scenario_add(name: *const c_char, filenum: i32) {
    unsafe {
        // Storage owned by the global scenario vector for the life of
        // the harness process, mirroring the C++ side's strdup storage;
        // the dialog strupr()s these buffers in place.
        let bytes = if name.is_null() {
            Vec::new()
        } else {
            std::ffi::CStr::from_ptr(name).to_bytes().to_vec()
        };
        let stored = malloc(bytes.len() + 1) as *mut c_char;
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), stored as *mut u8, bytes.len());
        *stored.add(bytes.len()) = 0;
        // The generated vectors carry no Add (NETDLG.CPP never calls
        // it on these two); append through the storage directly,
        // mirroring the stub template's Add.
        let scenarios = MPlayerScenarios_82_get_mut();
        if scenarios.ItemCount < 64 {
            scenarios.Items[scenarios.ItemCount as usize] = stored;
            scenarios.ItemCount += 1;
        }
        let filenums = MPlayerFilenum_83_get_mut();
        if filenums.ItemCount < 64 {
            filenums.Items[filenums.ItemCount as usize] = filenum;
            filenums.ItemCount += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_scenarios_count() -> i32 {
    unsafe { DynamicVectorClass_char_ptr_::Count(&raw const (*MPlayerScenarios_82_get())) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_gpacket_command() -> i32 {
    unsafe { (*GPacket_47_get()).Command as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_gpacket_name(out: *mut c_char, len: usize) -> i32 {
    unsafe { copy_fixed(out, len, (*GPacket_47_get()).Name.as_ptr(), 12) }
}
extern "C" {
    fn malloc(size: usize) -> *mut c_void;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_alloc_meta() {
    unsafe {
        let p = malloc(64) as *mut c_char;
        *MetaPacket_45_get_mut() = p;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_meta_is_null() -> i32 {
    unsafe { (*MetaPacket_45_get()).is_null() as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_read_settings_calls() -> i32 {
    unsafe { *Stub_ReadSettingsCalls_87_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_write_settings_calls() -> i32 {
    unsafe { *Stub_WriteSettingsCalls_88_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messagebox_calls() -> i32 {
    unsafe { *Stub_MessageBoxCalls_92_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messagebox_last_text() -> i32 {
    unsafe { *Stub_LastMessageBoxText_93_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_messagebox_last_caption() -> i32 {
    unsafe { *Stub_LastMessageBoxCaption_94_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_debug_calls() -> i32 {
    unsafe { *Stub_DebugStringCalls_95_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_debug_last(out: *mut c_char, len: usize) -> i32 {
    unsafe { copy_cstr(out, len, (*Stub_LastDebugString_96_get()).as_ptr()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_print_calls() -> i32 {
    unsafe { *Stub_TextPrintCalls_97_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_print_last_text(out: *mut c_char, len: usize) -> i32 {
    unsafe { copy_cstr(out, len, (*Stub_LastPrintText_98_get()).as_ptr()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_print_last_x() -> i32 {
    unsafe { *Stub_LastPrintX_99_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_print_last_y() -> i32 {
    unsafe { *Stub_LastPrintY_100_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_print_last_fore() -> i32 {
    unsafe { *Stub_LastPrintFore_101_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_print_last_back() -> i32 {
    unsafe { *Stub_LastPrintBack_102_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_print_last_flags() -> i32 {
    unsafe { *Stub_LastPrintFlags_103_get() as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_dialogbox_calls() -> i32 {
    unsafe { *Stub_DialogBoxCalls_104_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_drawbox_calls() -> i32 {
    unsafe { *Stub_DrawBoxCalls_105_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_loadtitle_calls() -> i32 {
    unsafe { *Stub_LoadTitleCalls_106_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_setpalette_calls() -> i32 {
    unsafe { *Stub_SetPaletteCalls_107_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_blit_calls() -> i32 {
    unsafe { *Stub_BlitCalls_108_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_showmouse_calls() -> i32 {
    unsafe { *Stub_ShowMouseCalls_110_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_hidemouse_calls() -> i32 {
    unsafe { *Stub_HideMouseCalls_111_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_callback_calls() -> i32 {
    unsafe { *Stub_CallBackCalls_85_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_focus_checks() -> i32 {
    unsafe { *Stub_FocusChecks_112_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_showwindow_calls() -> i32 {
    unsafe { *Stub_ShowWindowCalls_114_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_setforeground_calls() -> i32 {
    unsafe { *Stub_SetForegroundCalls_115_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_senddde_calls() -> i32 {
    unsafe { *Stub_SendDDECalls_90_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_netdlg_td_stub_tick_now() -> i64 {
    unsafe { (*TickCount_17_get()).Now as i64 }
}

// -- safe Rust wrappers over the stub ABI (used by tests/parity.rs) ----------

pub fn stub_set_int(which: i32, value: i32) {
    unsafe { cnc_netdlg_td_stub_set_int(which, value) }
}
pub fn stub_get_int(which: i32) -> i32 {
    unsafe { cnc_netdlg_td_stub_get_int(which) }
}
pub fn stub_set_u64(which: i32, value: u64) {
    unsafe { cnc_netdlg_td_stub_set_u64(which, value) }
}
pub fn stub_get_u64(which: i32) -> u64 {
    unsafe { cnc_netdlg_td_stub_get_u64(which) }
}
/// # Safety: `s` NUL-terminated or null.
pub fn stub_set_mplayer_name(s: *const c_char) {
    unsafe { cnc_netdlg_td_stub_set_mplayer_name(s) }
}
/// # Safety: `s` NUL-terminated or null.
pub fn stub_set_mplayer_game_name(s: *const c_char) {
    unsafe { cnc_netdlg_td_stub_set_mplayer_game_name(s) }
}
/// # Safety: `out` valid for `len` bytes.
pub fn stub_get_mplayer_name(out: *mut c_char, len: usize) -> i32 {
    unsafe { cnc_netdlg_td_stub_get_mplayer_name(out, len) }
}
/// # Safety: `out` valid for `len` bytes.
pub fn stub_get_mplayer_game_name(out: *mut c_char, len: usize) -> i32 {
    unsafe { cnc_netdlg_td_stub_get_mplayer_game_name(out, len) }
}
pub fn stub_set_mplayer_id(i: i32, v: i32) {
    unsafe { cnc_netdlg_td_stub_set_mplayer_id(i, v) }
}
pub fn stub_get_mplayer_id(i: i32) -> i32 {
    unsafe { cnc_netdlg_td_stub_get_mplayer_id(i) }
}
pub fn stub_set_mplayer_house_arr(i: i32, v: i32) {
    unsafe { cnc_netdlg_td_stub_set_mplayer_house_arr(i, v) }
}
pub fn stub_get_mplayer_house_arr(i: i32) -> i32 {
    unsafe { cnc_netdlg_td_stub_get_mplayer_house_arr(i) }
}
/// # Safety: `s` NUL-terminated or null.
pub fn stub_set_mplayer_name_arr(i: i32, s: *const c_char) {
    unsafe { cnc_netdlg_td_stub_set_mplayer_name_arr(i, s) }
}
pub fn stub_set_their_process_time(i: i32, v: i32) {
    unsafe { cnc_netdlg_td_stub_set_their_process_time(i, v) }
}
pub fn stub_get_their_process_time(i: i32) -> i32 {
    unsafe { cnc_netdlg_td_stub_get_their_process_time(i) }
}
pub fn stub_house_is_human(h: i32) -> i32 {
    unsafe { cnc_netdlg_td_stub_house_is_human(h) }
}
pub fn stub_house_is_started(h: i32) -> i32 {
    unsafe { cnc_netdlg_td_stub_house_is_started(h) }
}
pub fn stub_set_house_flags(h: i32, human: i32, started: i32) {
    unsafe { cnc_netdlg_td_stub_set_house_flags(h, human, started) }
}
pub fn stub_games_count() -> i32 {
    unsafe { cnc_netdlg_td_stub_games_count() }
}
pub fn stub_players_count() -> i32 {
    unsafe { cnc_netdlg_td_stub_players_count() }
}
/// # Safety: `name`/`net`/`node` valid (net 4 bytes, node 6 bytes).
pub fn stub_add_game(
    name: *const c_char,
    isopen: i32,
    version: u64,
    lasttime: u64,
    net: *const u8,
    node: *const u8,
) {
    unsafe { cnc_netdlg_td_stub_add_game(name, isopen, version, lasttime, net, node) }
}
/// # Safety: `name`/`net`/`node` valid.
pub fn stub_add_player(
    name: *const c_char,
    house: i32,
    color: i32,
    id: i32,
    net: *const u8,
    node: *const u8,
) {
    unsafe { cnc_netdlg_td_stub_add_player(name, house, color, id, net, node) }
}
pub fn stub_game_isopen(i: i32) -> i32 {
    unsafe { cnc_netdlg_td_stub_game_isopen(i) }
}
pub fn stub_game_version(i: i32) -> u64 {
    unsafe { cnc_netdlg_td_stub_game_version(i) }
}
pub fn stub_game_lasttime(i: i32) -> u64 {
    unsafe { cnc_netdlg_td_stub_game_lasttime(i) }
}
pub fn stub_player_house(i: i32) -> i32 {
    unsafe { cnc_netdlg_td_stub_player_house(i) }
}
pub fn stub_player_color(i: i32) -> i32 {
    unsafe { cnc_netdlg_td_stub_player_color(i) }
}
