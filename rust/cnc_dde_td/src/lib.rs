//! `Instance_Class` -- `TIBERIANDAWN/DDE.CPP` / `DDE.H`, translated.
//!
//! The Tiberian Dawn twin of `cnc_dde`: the TD copy carries no
//! `#ifdef WIN32` guard, but its live bodies are the same, so it is
//! translated the same way. The `*Class` set reaching it is
//! `Instance_Class` itself.
//!
//! Shipped shape pinned here and in `cpp/harness/dde_diff.cpp`:
//!
//! * The constructor is an early `return` (`DDE.CPP:81-86`): the real
//!   `DdeInitialize` path has been `#if (0)` since 5/8/2019, so
//!   construction touches no field. `Register_Server`, the static
//!   `callback` definition and the `dde_callback` switch are likewise
//!   `#if (0)` and stay dead; `dde_callback`'s live body touches its
//!   parameters and returns `NULL`.
//! * The destructor is `DdeUninitialize(id_inst)` (`DDE.CPP:148-151`).
//! * `Enable_Callback` stores the flag in the static `process_pokes`
//!   and echoes it (`DDE.CPP:170-174`).
//! * `Open_Poke_Connection` stores `DdeConnect(id_inst, name,
//!   poke_topic, NULL)` in `conv_handle` and reports non-null
//!   (`DDE.CPP:254-268`); `Close_Poke_Connection` disconnects and
//!   clears the handle, or returns `TRUE` when there is none
//!   (`DDE.CPP:286-296`); `Test_Server_Running` is open-then-close
//!   (`DDE.CPP:225-234`).
//! * `Poke_Server` is one `DdeClientTransaction(..., CF_TEXT,
//!   XTYP_POKE, 60*1000, NULL)` reporting non-null (`DDE.CPP:317-334`).
//!
//! **The closure** (`cpp/extracted/dde_td/ddestub_td.h`) is the Win32 DDEML
//! surface the live bodies call -- `DdeUninitialize`, `DdeConnect`,
//! `DdeDisconnect`, `DdeClientTransaction`, the `HSZ`/`HCONV`/
//! `HDDEDATA` handle types and `CF_TEXT`/`XTYP_POKE` -- supplied by
//! `ddestub.cpp` as recorders with harness-set results, translated
//! with the module so the Rust side owns the same recorder state the
//! C++ harness reads. Objects are constructed over zeroed storage on
//! both sides (the shipped constructor writes no field).
//!
//! **Win32 width adaptations**: Win32 `DWORD` is 32-bit, but the
//! repo shim typedefs it to `unsigned long` (64-bit on Linux), so
//! every `DWORD`-origin value is pinned to `u32`/`uint32_t`:
//! `id_inst` (`DDE.H:155`), `Poke_Server`'s length (`DDE.H:85`),
//! `dde_callback`'s `dwData1`/`dwData2` (`DDE.H:145-146`), the DDEML
//! `idInst`/`cbDataSize`/`dwTimeout` parameters, the recorder fields
//! mirroring them, and `POKE_TIMEOUT` (the `60*1000` macro at
//! `DDE.CPP:315`, passed as the `DWORD` `dwTimeout`). Values above
//! `u32::MAX` therefore truncate as they would on Win32; the harness
//! exercises only small values. No Win32-origin 64-bit type remains
//! (the generated recorder reset's `isize` offset is Rust-internal).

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

pub use generated::{CNC_DDE_TD_Record, Instance_Class};

use generated::*;
use std::ffi::{c_char, c_void};

/// `DDE_ADVISE_CONNECT` (`DDE.H:37`).
pub const DDE_ADVISE_CONNECT: i32 = -1;
/// `DDE_ADVISE_DISCONNECT` (`DDE.H:38`).
pub const DDE_ADVISE_DISCONNECT: i32 = -2;
/// `CF_TEXT`, the clipboard format `Poke_Server` passes.
pub const CF_TEXT: u32 = 1;
/// `XTYP_POKE`, the transaction type `Poke_Server` passes.
pub const XTYP_POKE: u32 = 0x0190;
/// `POKE_TIMEOUT` (`DDE.CPP:309`): 60 seconds, in milliseconds.
pub const POKE_TIMEOUT: u32 = 60 * 1000;

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

/// Construct an `Instance_Class` (`DDE.CPP:80-84`). The shipped body
/// touches no field; the storage is zeroed first, as in the harness.
pub fn create(name1: *const c_char, name2: *const c_char) -> *mut Instance_Class {
    init();
    let mut boxed: Box<Instance_Class> = unsafe { Box::new(std::mem::zeroed()) };
    unsafe {
        Instance_Class::construct(&mut *boxed, name1 as *mut c_char, name2 as *mut c_char);
    }
    Box::into_raw(boxed)
}

/// Destroy an `Instance_Class`: the shipped destructor runs
/// `DdeUninitialize(id_inst)` (`DDE.CPP:148-151`).
pub fn destroy(instance: *mut Instance_Class) {
    if instance.is_null() {
        return;
    }
    unsafe {
        Instance_Class::destruct(instance);
        drop(Box::from_raw(instance));
    }
}

/// `Instance_Class::Enable_Callback` (`DDE.CPP:170-174`).
pub fn enable_callback(instance: *mut Instance_Class, flag: i32) -> i32 {
    if instance.is_null() {
        return 0;
    }
    unsafe { Instance_Class::Enable_Callback(instance, flag) }
}

/// `Instance_Class::Test_Server_Running` (`DDE.CPP:225-234`).
pub fn test_server_running(instance: *mut Instance_Class, name: *mut c_void) -> i32 {
    if instance.is_null() {
        return 0;
    }
    unsafe { Instance_Class::Test_Server_Running(instance, name) }
}

/// `Instance_Class::Open_Poke_Connection` (`DDE.CPP:254-268`).
pub fn open_poke_connection(instance: *mut Instance_Class, name: *mut c_void) -> i32 {
    if instance.is_null() {
        return 0;
    }
    unsafe { Instance_Class::Open_Poke_Connection(instance, name) }
}

/// `Instance_Class::Close_Poke_Connection` (`DDE.CPP:286-296`).
pub fn close_poke_connection(instance: *mut Instance_Class) -> i32 {
    if instance.is_null() {
        return 0;
    }
    unsafe { Instance_Class::Close_Poke_Connection(instance) }
}

/// `Instance_Class::Poke_Server` (`DDE.CPP:310-330`).
pub fn poke_server(instance: *mut Instance_Class, data: *mut u8, length: u32) -> i32 {
    if instance.is_null() {
        return 0;
    }
    unsafe { Instance_Class::Poke_Server(instance, data, length) }
}

/// `Instance_Class::dde_callback` (`DDE.CPP:361-373`): the live body
/// touches its parameters and returns `NULL`.
pub fn dde_callback(
    dde_event: u32,
    u_fmt: u32,
    hconv: *mut c_void,
    hsz1: *mut c_void,
    hsz2: *mut c_void,
    hdata: *mut c_void,
    data1: u32,
    data2: u32,
) -> *mut c_void {
    unsafe {
        Instance_Class::dde_callback(dde_event, u_fmt, hconv, hsz1, hsz2, hdata, data1, data2)
    }
}

// --- static members ---------------------------------------------------------

/// `Instance_Class::id_inst` (`DDE.CPP:52`).
pub fn id_inst_get() -> u32 {
    init();
    unsafe { *id_inst_1_get() }
}

/// Set `Instance_Class::id_inst`.
pub fn id_inst_set(value: u32) {
    init();
    unsafe { *id_inst_1_get_mut() = value };
}

/// `Instance_Class::process_pokes` (`DDE.CPP:53`).
pub fn process_pokes_get() -> i32 {
    init();
    unsafe { *process_pokes_2_get() }
}

/// Set `Instance_Class::process_pokes`.
pub fn process_pokes_set(value: i32) {
    init();
    unsafe { *process_pokes_2_get_mut() = value };
}

/// `Instance_Class::ascii_name` (`DDE.CPP:54`): the 32-byte buffer.
pub fn ascii_name_get() -> *const c_char {
    init();
    unsafe { ascii_name_3_get().as_ptr() }
}

// --- recorder / input plumbing (the stub TU's C ABI) -----------------------

/// The shared DDEML recorder; layout identical to `CNC_DDE_TD_Record` in
/// `cpp/extracted/dde_td/ddestub_td.h`.
pub fn record_get() -> *const CNC_DDE_TD_Record {
    init();
    unsafe { generated::CNC_DDE_TD_Record_Get_5() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_DDE_TD_Record_Reset_6() }
}

pub fn connect_result_set(handle: *mut c_void) {
    init();
    unsafe { generated::CNC_DDE_TD_Connect_Result_Set_7(handle) }
}

pub fn transact_result_set(result: *mut c_void) {
    init();
    unsafe { generated::CNC_DDE_TD_Transact_Result_Set_8(result) }
}

pub fn disconnect_result_set(result: i32) {
    init();
    unsafe { generated::CNC_DDE_TD_Disconnect_Result_Set_9(result) }
}

pub fn uninit_result_set(result: i32) {
    init();
    unsafe { generated::CNC_DDE_TD_Uninit_Result_Set_10(result) }
}

// --- C ABI for the differential harness ------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_create(
    name1: *const c_char,
    name2: *const c_char,
) -> *mut Instance_Class {
    create(name1, name2)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_destroy(instance: *mut Instance_Class) {
    destroy(instance)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_enable_callback(
    instance: *mut Instance_Class,
    flag: i32,
) -> i32 {
    enable_callback(instance, flag)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_test_server_running(
    instance: *mut Instance_Class,
    name: *mut c_void,
) -> i32 {
    test_server_running(instance, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_open_poke_connection(
    instance: *mut Instance_Class,
    name: *mut c_void,
) -> i32 {
    open_poke_connection(instance, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_close_poke_connection(instance: *mut Instance_Class) -> i32 {
    close_poke_connection(instance)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_poke_server(
    instance: *mut Instance_Class,
    data: *mut u8,
    length: u32,
) -> i32 {
    poke_server(instance, data, length)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_dde_callback(
    dde_event: u32,
    u_fmt: u32,
    hconv: *mut c_void,
    hsz1: *mut c_void,
    hsz2: *mut c_void,
    hdata: *mut c_void,
    data1: u32,
    data2: u32,
) -> *mut c_void {
    dde_callback(dde_event, u_fmt, hconv, hsz1, hsz2, hdata, data1, data2)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_id_inst_get() -> u32 {
    id_inst_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_id_inst_set(value: u32) {
    id_inst_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_process_pokes_get() -> i32 {
    process_pokes_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_process_pokes_set(value: i32) {
    process_pokes_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_ascii_name_get() -> *const c_char {
    ascii_name_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_record_get() -> *const CNC_DDE_TD_Record {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_connect_result_set(handle: *mut c_void) {
    connect_result_set(handle)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_transact_result_set(result: *mut c_void) {
    transact_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_disconnect_result_set(result: i32) {
    disconnect_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_uninit_result_set(result: i32) {
    uninit_result_set(result)
}

// --- field getters/setters for the harness ---------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_get_conv_handle(instance: *mut Instance_Class) -> *mut c_void {
    (*instance).conv_handle
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_set_conv_handle(
    instance: *mut Instance_Class,
    handle: *mut c_void,
) {
    (*instance).conv_handle = handle;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_get_poke_topic(instance: *mut Instance_Class) -> *mut c_void {
    (*instance).poke_topic
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_set_poke_topic(
    instance: *mut Instance_Class,
    topic: *mut c_void,
) {
    (*instance).poke_topic = topic;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_get_poke_item(instance: *mut Instance_Class) -> *mut c_void {
    (*instance).poke_item
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_set_poke_item(
    instance: *mut Instance_Class,
    item: *mut c_void,
) {
    (*instance).poke_item = item;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_get_local_name(instance: *mut Instance_Class) -> *mut c_void {
    (*instance).local_name
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_set_local_name(
    instance: *mut Instance_Class,
    name: *mut c_void,
) {
    (*instance).local_name = name;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_get_remote_name(instance: *mut Instance_Class) -> *mut c_void {
    (*instance).remote_name
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_set_remote_name(
    instance: *mut Instance_Class,
    name: *mut c_void,
) {
    (*instance).remote_name = name;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_get_system_topic(instance: *mut Instance_Class) -> *mut c_void {
    (*instance).system_topic
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_set_system_topic(
    instance: *mut Instance_Class,
    topic: *mut c_void,
) {
    (*instance).system_topic = topic;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_get_instance_handle(
    instance: *mut Instance_Class,
) -> *mut c_void {
    (*instance).instance
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_set_instance_handle(
    instance: *mut Instance_Class,
    handle: *mut c_void,
) {
    (*instance).instance = handle;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_get_hwnd(instance: *mut Instance_Class) -> *mut c_void {
    (*instance).hwnd
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_set_hwnd(instance: *mut Instance_Class, hwnd: *mut c_void) {
    (*instance).hwnd = hwnd;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_get_dde_error(instance: *mut Instance_Class) -> i32 {
    (*instance).dde_error
}

#[no_mangle]
pub unsafe extern "C" fn cnc_dde_td_set_dde_error(instance: *mut Instance_Class, error: i32) {
    (*instance).dde_error = error;
}
