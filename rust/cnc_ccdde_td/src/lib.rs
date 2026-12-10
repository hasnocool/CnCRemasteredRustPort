//! `DDEServerClass` -- `TIBERIANDAWN/CCDDE.CPP` / `CCDDE.H`, translated.
//!
//! The Tiberian Dawn twin of `cnc_ccdde`: the live bodies are the
//! same, with `CC95AlreadyRunning`/`CCDebugString` and the
//! `"CONQUER"` server name in place of the Red Alert spellings. The
//! `*Class` set reaching it is `DDEServerClass` (the module),
//! `Instance_Class` (the DDE client/server object the constructor
//! allocates into the global `DDE_Class` and
//! `Send_Data_To_DDE_Server` pokes through) and `TimerClass` (the
//! heartbeat clock).
//!
//! Shipped shape pinned here and in `cpp/harness/ccdde_diff.cpp`:
//!
//! * The constructor (`CCDDE.CPP:108-122`) nulls `MPlayerGameInfo`,
//!   allocates `DDE_Class = new Instance_Class("REDALERT", "WCHAT")`,
//!   enables its callback, sets `IsEnabled`, and sets the global
//!   `CC95AlreadyRunning` when `Test_Server_Running(local_name)`
//!   succeeds. `MPlayerGameInfoLength`/`LastHeartbeat` are not
//!   written by the shipped body (the generated construct zero-writes
//!   the storage first, as the harness's zeroed placement does).
//! * `Enable`/`Disable` toggle `IsEnabled` and the callback
//!   (`CCDDE.CPP:128-158`); the destructor deletes the game info and
//!   `DDE_Class` (`CCDDE.CPP:179-183`).
//! * `Callback` (`CCDDE.CPP:202-292`): negative lengths are advisories
//!   (-1 connect / -2 disconnect return `TRUE`, anything else
//!   `FALSE`); shorter than two ints is invalid (`FALSE`); otherwise
//!   the two network-order ints are the packet length and type, and
//!   the type dispatches start-game (copies the payload, null-
//!   terminates it, records its length, zeroes the heartbeat),
//!   tickle (debug only), heart-beat (`GameTimer.Time()` when
//!   `GameTimerInUse`, else 0) and unrecognised (debug only) -- all
//!   returning `TRUE`. There is no bound check of the claimed
//!   length against the buffer; the translation keeps that shape.
//! * `Delete_MPlayer_Game_Info` frees and nulls the pointer but does
//!   not reset the length (`CCDDE.CPP:331-339`).
//!   `Time_Since_Heartbeat` is `GameTimer.Time() - LastHeartbeat`
//!   unconditionally (`CCDDE.CPP:355-358`).
//! * `Send_Data_To_DDE_Server` (`CCDDE.CPP:379-414`) opens a poke
//!   connection to `remote_name`, frames the payload with
//!   network-order length (`length + 8`) and type ints, pokes it,
//!   closes, and reports each failure stage through `WWDebugString`.
//!   The dead `#if (0)` `app_exists` pre-check at its head
//!   (`CCDDE.CPP:381-390`: `Test_Server_Running(remote_name)` with a
//!   "Connection to server failed!" early return) stays dead and is
//!   not translated, as with the `#if (0)` bodies in `cnc_dde_td`;
//!   the live body goes straight to `Open_Poke_Connection`.
//!
//! **Win32 width adaptations**: Win32 `long` and `DWORD` are 32-bit,
//! but the shim's Linux `long`/`unsigned long` are 64-bit, so every
//! `long`/`DWORD`-origin value is pinned to 32 bits
//! (`tools/prepare_ccdde_td.py` spells them `int32_t`/`uint32_t` in
//! the extraction; the Rust side is `i32`/`u32`):
//! `Callback`/`DDE_Callback` `length` and the `DDE_ADVISE_*`
//! constants, `TimerClass`'s `Started`/`Accumulated`/`Time`/`Start`/
//! `Stop`/`Set`/`Get_Ticks` and the recorder's `TimerTicks`,
//! `Instance_Class::id_inst` with `DdeUninitialize`/`DdeConnect`'s
//! id, `Poke_Server`'s `poke_length`, `DdeClientTransaction`'s
//! `cbDataSize`/`dwTimeout`/`pdwResult`, and the recorder's
//! `UninitId`/`ConnectId`/`TransactLen`/`TransactTimeout`. No
//! `i64`/`u64` is kept: values above the 32-bit range wrap/truncate
//! exactly as the shipped Win32 build's did.
//!
//! **The closure** (`cpp/extracted/ccdde_td/ccddestub_td.h`) is the DDEML
//! recorders, `Instance_Class`'s shipped live bodies, the flattened
//! `TimerClass`, `WWDebugString` as a recorder and `ntohl`/`htonl`,
//! translated with the module so the Rust side owns the same
//! recorder state the C++ harness reads. The generated global
//! `DDEServer` initialises to zeroed storage, so
//! [`global_server_init`] runs the constructor on it explicitly --
//! the shipped static runs it at startup.
//!
//! `tools/patch_ccdde_td_output.py` restores the constructor and
//! destructors the normaliser dropped and publishes the fields.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    anon_9_DDE_CONNECTION_FAILED, anon_9_DDE_PACKET_GAME_RESULTS, anon_9_DDE_PACKET_HEART_BEAT,
    anon_9_DDE_PACKET_START_MPLAYER_GAME, anon_9_DDE_TICKLE, CNC_CCDDE_TD_Record, DDEServerClass,
    Instance_Class, TimerClass,
};

use std::ffi::{c_char, c_void};

/// `DDE_ADVISE_CONNECT` (`DDE.H:37`).
pub const DDE_ADVISE_CONNECT: i32 = -1;
/// `DDE_ADVISE_DISCONNECT` (`DDE.H:38`).
pub const DDE_ADVISE_DISCONNECT: i32 = -2;
/// `CF_TEXT`, the clipboard format `Poke_Server` passes.
pub const CF_TEXT: u32 = 1;
/// `XTYP_POKE`, the transaction type `Poke_Server` passes.
pub const XTYP_POKE: u32 = 0x0190;

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- DDEServerClass ---------------------------------------------------------

/// Construct a heap `DDEServerClass` (`CCDDE.CPP:108-122`). As in the
/// shipped body, construction (re)allocates the global `DDE_Class`.
pub fn create() -> *mut DDEServerClass {
    init();
    let mut boxed: Box<DDEServerClass> = unsafe { Box::new(std::mem::zeroed()) };
    unsafe {
        DDEServerClass::construct(&mut *boxed);
    }
    Box::into_raw(boxed)
}

/// Destroy a heap `DDEServerClass`: the shipped destructor deletes
/// the game info and the global `DDE_Class` (`CCDDE.CPP:179-183`).
pub fn destroy(server: *mut DDEServerClass) {
    if server.is_null() {
        return;
    }
    unsafe {
        DDEServerClass::destruct(server);
        drop(Box::from_raw(server));
    }
}

/// Run the shipped constructor on the global `DDEServer` storage and
/// return it. The shipped static constructs at startup; the
/// generated global starts zeroed, so the harness calls this first.
pub fn global_server_init() -> *mut DDEServerClass {
    init();
    unsafe {
        let server = generated::DDEServer_10_get_mut() as *mut DDEServerClass;
        DDEServerClass::construct(server);
        server
    }
}

/// The global `DDEServer` storage (zeroed until
/// [`global_server_init`] runs the constructor on it).
pub fn global_server() -> *mut DDEServerClass {
    init();
    unsafe { generated::DDEServer_10_get_mut() as *mut DDEServerClass }
}

/// `DDEServerClass::Callback` (`CCDDE.CPP:219-309`).
pub fn callback(server: *mut DDEServerClass, data: *mut u8, length: i32) -> i32 {
    if server.is_null() {
        return 0;
    }
    unsafe { DDEServerClass::Callback(server, data, length) }
}

/// `DDE_Callback` (`CCDDE.CPP:86-89`): the wrapper over the global.
pub fn dde_callback(data: *mut u8, length: i32) -> i32 {
    init();
    unsafe { generated::DDE_Callback_29(data, length) }
}

/// `DDEServerClass::Enable` (`CCDDE.CPP:128-134`).
pub fn enable(server: *mut DDEServerClass) {
    if server.is_null() {
        return;
    }
    unsafe { DDEServerClass::Enable(server) }
}

/// `DDEServerClass::Disable` (`CCDDE.CPP:152-158`).
pub fn disable(server: *mut DDEServerClass) {
    if server.is_null() {
        return;
    }
    unsafe { DDEServerClass::Disable(server) }
}

/// `DDEServerClass::Get_MPlayer_Game_Info` (`CCDDE.CPP:310-313`).
pub fn get_mplayer_game_info(server: *mut DDEServerClass) -> *mut c_char {
    if server.is_null() {
        return std::ptr::null_mut();
    }
    unsafe { DDEServerClass::Get_MPlayer_Game_Info(server) }
}

/// `DDEServerClass::Get_MPlayer_Game_Info_Length` (`CCDDE.H:45`).
pub fn get_mplayer_game_info_length(server: *mut DDEServerClass) -> i32 {
    if server.is_null() {
        return 0;
    }
    unsafe { DDEServerClass::Get_MPlayer_Game_Info_Length(server) }
}

/// `DDEServerClass::Delete_MPlayer_Game_Info` (`CCDDE.CPP:331-339`).
pub fn delete_mplayer_game_info(server: *mut DDEServerClass) {
    if server.is_null() {
        return;
    }
    unsafe { DDEServerClass::Delete_MPlayer_Game_Info(server) }
}

/// `DDEServerClass::Time_Since_Heartbeat` (`CCDDE.CPP:355-358`).
pub fn time_since_heartbeat(server: *mut DDEServerClass) -> i32 {
    if server.is_null() {
        return 0;
    }
    unsafe { DDEServerClass::Time_Since_Heartbeat(server) }
}

/// `Send_Data_To_DDE_Server` (`CCDDE.CPP:379-414`).
pub fn send_data_to_dde_server(data: *mut c_char, length: i32, packet_type: i32) -> i32 {
    init();
    unsafe { generated::Send_Data_To_DDE_Server_30(data, length, packet_type) }
}

// --- Instance_Class (the closure's DDE object) ------------------------------

/// Construct an `Instance_Class` over zeroed storage (the shipped
/// body touches no field; see `cnc_dde`).
pub fn instance_create(name1: *const c_char, name2: *const c_char) -> *mut Instance_Class {
    init();
    let mut boxed: Box<Instance_Class> = unsafe { Box::new(std::mem::zeroed()) };
    unsafe {
        Instance_Class::construct(&mut *boxed, name1 as *mut c_char, name2 as *mut c_char);
    }
    Box::into_raw(boxed)
}

/// Destroy an `Instance_Class` (`DDEUninitialize(id_inst)`).
pub fn instance_destroy(instance: *mut Instance_Class) {
    if instance.is_null() {
        return;
    }
    unsafe {
        Instance_Class::destruct(instance);
        drop(Box::from_raw(instance));
    }
}

// --- globals ----------------------------------------------------------------

/// The global `DDE_Class` pointer (`CCDDE.CPP:60`).
pub fn dde_class_get() -> *mut Instance_Class {
    init();
    unsafe { *generated::DDE_Class_27_get() }
}

/// Set the global `DDE_Class` pointer.
pub fn dde_class_set(value: *mut Instance_Class) {
    init();
    unsafe { *generated::DDE_Class_27_get_mut() = value };
}

/// `CC95AlreadyRunning` (`CCDDE.CPP:63`).
pub fn cc95_already_running_get() -> i32 {
    init();
    unsafe { *generated::CC95AlreadyRunning_28_get() }
}

/// Set `CC95AlreadyRunning`.
pub fn cc95_already_running_set(value: i32) {
    init();
    unsafe { *generated::CC95AlreadyRunning_28_get_mut() = value };
}

/// `MainWindow` (the module's extern, `CCDDE.CPP:69`).
pub fn main_window_get() -> *mut c_void {
    init();
    unsafe { *generated::MainWindow_1_get() }
}

/// Set `MainWindow`.
pub fn main_window_set(value: *mut c_void) {
    init();
    unsafe { *generated::MainWindow_1_get_mut() = value };
}

/// `GameTimerInUse` (the module's extern, `CCDDE.CPP:71`).
pub fn game_timer_in_use_get() -> bool {
    init();
    unsafe { *generated::GameTimerInUse_3_get() }
}

/// Set `GameTimerInUse` (the stub TU's setter shape).
pub fn game_timer_in_use_set(value: i32) {
    init();
    unsafe { generated::CNC_CCDDE_TD_GameTimerInUse_Set_18(value) }
}

/// The global `GameTimer` (`CCDDE.CPP:67`).
pub fn game_timer_get() -> *mut TimerClass {
    init();
    unsafe { generated::GameTimer_2_get_mut() as *mut TimerClass }
}

/// `Instance_Class::id_inst` (the closure's static, `DDE.CPP:52`).
pub fn id_inst_get() -> u32 {
    init();
    unsafe { *generated::id_inst_5_get() }
}

/// Set `Instance_Class::id_inst`.
pub fn id_inst_set(value: u32) {
    init();
    unsafe { *generated::id_inst_5_get_mut() = value };
}

/// `Instance_Class::process_pokes` (the closure's static, `DDE.CPP:53`).
pub fn process_pokes_get() -> i32 {
    init();
    unsafe { *generated::process_pokes_6_get() }
}

/// `Instance_Class::ascii_name` (the closure's static, `DDE.CPP:54`).
pub fn ascii_name_get() -> *const c_char {
    init();
    unsafe { generated::ascii_name_7_get().as_ptr() }
}

// --- recorder / input plumbing (the stub TU's C ABI) -----------------------

/// The shared recorder; layout identical to `CNC_CCDDE_TD_Record` in
/// `cpp/extracted/ccdde_td/ccddestub_td.h`.
pub fn record_get() -> *const CNC_CCDDE_TD_Record {
    init();
    unsafe { generated::CNC_CCDDE_TD_Record_Get_11() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_CCDDE_TD_Record_Reset_12() }
}

pub fn connect_result_set(handle: *mut c_void) {
    init();
    unsafe { generated::CNC_CCDDE_TD_Connect_Result_Set_13(handle) }
}

pub fn transact_result_set(result: *mut c_void) {
    init();
    unsafe { generated::CNC_CCDDE_TD_Transact_Result_Set_14(result) }
}

pub fn disconnect_result_set(result: i32) {
    init();
    unsafe { generated::CNC_CCDDE_TD_Disconnect_Result_Set_15(result) }
}

pub fn uninit_result_set(result: i32) {
    init();
    unsafe { generated::CNC_CCDDE_TD_Uninit_Result_Set_16(result) }
}

pub fn timer_ticks_set(ticks: i32) {
    init();
    unsafe { generated::CNC_CCDDE_TD_Timer_Ticks_Set_17(ticks) }
}

// --- C ABI for the differential harness ------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_create() -> *mut DDEServerClass {
    create()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_destroy(server: *mut DDEServerClass) {
    destroy(server)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_global_server_init() -> *mut DDEServerClass {
    global_server_init()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_global_server() -> *mut DDEServerClass {
    global_server()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_callback(
    server: *mut DDEServerClass,
    data: *mut u8,
    length: i32,
) -> i32 {
    callback(server, data, length)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_dde_callback(data: *mut u8, length: i32) -> i32 {
    dde_callback(data, length)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_enable(server: *mut DDEServerClass) {
    enable(server)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_disable(server: *mut DDEServerClass) {
    disable(server)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_get_mplayer_game_info(
    server: *mut DDEServerClass,
) -> *mut c_char {
    get_mplayer_game_info(server)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_get_mplayer_game_info_length(
    server: *mut DDEServerClass,
) -> i32 {
    get_mplayer_game_info_length(server)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_delete_mplayer_game_info(server: *mut DDEServerClass) {
    delete_mplayer_game_info(server)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_time_since_heartbeat(server: *mut DDEServerClass) -> i32 {
    time_since_heartbeat(server)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_send_data_to_dde_server(
    data: *mut c_char,
    length: i32,
    packet_type: i32,
) -> i32 {
    send_data_to_dde_server(data, length, packet_type)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_instance_create(
    name1: *const c_char,
    name2: *const c_char,
) -> *mut Instance_Class {
    instance_create(name1, name2)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_instance_destroy(instance: *mut Instance_Class) {
    instance_destroy(instance)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_dde_class_get() -> *mut Instance_Class {
    dde_class_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_dde_class_set(value: *mut Instance_Class) {
    dde_class_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_cc95_already_running_get() -> i32 {
    cc95_already_running_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_cc95_already_running_set(value: i32) {
    cc95_already_running_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_main_window_get() -> *mut c_void {
    main_window_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_main_window_set(value: *mut c_void) {
    main_window_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_game_timer_in_use_get() -> i32 {
    game_timer_in_use_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_game_timer_in_use_set(value: i32) {
    game_timer_in_use_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_game_timer_started_get() -> i32 {
    unsafe { (*game_timer_get()).Started }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_game_timer_started_set(value: i32) {
    unsafe { (*game_timer_get()).Started = value };
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_game_timer_accumulated_get() -> i32 {
    unsafe { (*game_timer_get()).Accumulated }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_game_timer_accumulated_set(value: i32) {
    unsafe { (*game_timer_get()).Accumulated = value };
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_game_timer_tick_type_get() -> u32 {
    unsafe { (*game_timer_get()).TickType }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_id_inst_get() -> u32 {
    id_inst_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_id_inst_set(value: u32) {
    id_inst_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_process_pokes_get() -> i32 {
    process_pokes_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_ascii_name_get() -> *const c_char {
    ascii_name_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_record_get() -> *const CNC_CCDDE_TD_Record {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_connect_result_set(handle: *mut c_void) {
    connect_result_set(handle)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_transact_result_set(result: *mut c_void) {
    transact_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_disconnect_result_set(result: i32) {
    disconnect_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_uninit_result_set(result: i32) {
    uninit_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_timer_ticks_set(ticks: i32) {
    timer_ticks_set(ticks)
}

// --- server field getters/setters for the harness --------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_get_is_enabled(server: *mut DDEServerClass) -> i32 {
    (*server).IsEnabled
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_set_is_enabled(server: *mut DDEServerClass, value: i32) {
    (*server).IsEnabled = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_get_last_heartbeat(server: *mut DDEServerClass) -> i32 {
    (*server).LastHeartbeat
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_set_last_heartbeat(server: *mut DDEServerClass, value: i32) {
    (*server).LastHeartbeat = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_get_info_length(server: *mut DDEServerClass) -> i32 {
    (*server).MPlayerGameInfoLength
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_set_info_length(server: *mut DDEServerClass, value: i32) {
    (*server).MPlayerGameInfoLength = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_get_info_ptr(server: *mut DDEServerClass) -> *mut c_char {
    (*server).MPlayerGameInfo
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_set_info_ptr(
    server: *mut DDEServerClass,
    value: *mut c_char,
) {
    (*server).MPlayerGameInfo = value;
}

// --- instance field getters/setters for the harness ------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_instance_get_conv_handle(
    instance: *mut Instance_Class,
) -> *mut c_void {
    (*instance).conv_handle
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_instance_set_conv_handle(
    instance: *mut Instance_Class,
    handle: *mut c_void,
) {
    (*instance).conv_handle = handle;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_instance_get_poke_topic(
    instance: *mut Instance_Class,
) -> *mut c_void {
    (*instance).poke_topic
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_instance_set_poke_topic(
    instance: *mut Instance_Class,
    topic: *mut c_void,
) {
    (*instance).poke_topic = topic;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_instance_get_remote_name(
    instance: *mut Instance_Class,
) -> *mut c_void {
    (*instance).remote_name
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_instance_set_remote_name(
    instance: *mut Instance_Class,
    name: *mut c_void,
) {
    (*instance).remote_name = name;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_instance_get_local_name(
    instance: *mut Instance_Class,
) -> *mut c_void {
    (*instance).local_name
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ccdde_td_instance_set_local_name(
    instance: *mut Instance_Class,
    name: *mut c_void,
) {
    (*instance).local_name = name;
}
