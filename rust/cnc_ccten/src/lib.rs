//! The Red Alert TEN connection-control unit, translated from
//! `REDALERT/CCTEN.CPP`.
//!
//! The shipped build pins `TEN` to 0 (`REDALERT/DEFINES.H:186`; the comment at
//! `:177` warns that only one online service may be enabled at a time), so the
//! whole `#if(TEN)` unit compiles out and what is left is exactly the nine
//! fallbacks (published measurement: **35 own live lines**, class set `[]`):
//!
//! * `Init_TEN` -- `return (1);` (`CCTEN.CPP:67-105`, `#else` at `:103-105`)
//! * `Shutdown_TEN` -- empty (`:125-151`; body ends at `:150`)
//! * `Connect_TEN` -- `return;` (`:170-337`, `#else` at `:335-337`)
//! * `Destroy_TEN_Connection(id, error)` -- `id = id; error = error;`
//!   (`:358-427`, `#else` at `:423-427`; both parameters are by value)
//! * `Debug_Mono` -- empty (`:446-462`)
//! * `Send_TEN_Win_Packet` -- empty (`:481-510`)
//! * `Send_TEN_Alliance(whom, ally)` -- `whom = whom; ally = ally;`
//!   (`:531-547`, `#else` at `:544-547`; both parameters are by value)
//! * `Send_TEN_Out_Of_Sync` -- empty (`:567-571`)
//! * `Send_TEN_Packet_Too_Late` -- empty (`:591-595`)
//!
//! There is no state, no vtable and no object model anywhere in the live unit,
//! so the wrapper is typed entry points over the nine fallbacks and nothing
//! more.

#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code
)]

use std::ffi::c_char;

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
    include!("generated.rs");
}

pub use generated::*;

/// `Init_TEN()`: the shipped fallback answers 1, every time
/// (`CCTEN.CPP:103-105`).
pub fn init_ten() -> i32 {
    unsafe { generated::Init_TEN_0() }
}

/// `Shutdown_TEN()`: the shipped fallback is empty (`CCTEN.CPP:150`).
pub fn shutdown_ten() {
    unsafe { generated::Shutdown_TEN_1() }
}

/// `Connect_TEN()`: the shipped fallback returns immediately
/// (`CCTEN.CPP:335-337`).
pub fn connect_ten() {
    unsafe { generated::Connect_TEN_2() }
}

/// `Destroy_TEN_Connection(id, error)`: the shipped fallback self-assigns both
/// by-value parameters, so the caller's copies cannot change
/// (`CCTEN.CPP:423-427`).
pub fn destroy_ten_connection(id: i32, error: i32) {
    unsafe { generated::Destroy_TEN_Connection_3(id, error) }
}

/// `Debug_Mono()`: empty in the shipped build (`CCTEN.CPP:446-462`).
pub fn debug_mono() {
    unsafe { generated::Debug_Mono_4() }
}

/// `Send_TEN_Win_Packet()`: empty in the shipped build (`CCTEN.CPP:481-510`).
pub fn send_ten_win_packet() {
    unsafe { generated::Send_TEN_Win_Packet_5() }
}

/// `Send_TEN_Alliance(whom, ally)`: the shipped fallback self-assigns both
/// by-value parameters (`CCTEN.CPP:544-547`), so neither the pointer nor the
/// flag can change.
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn send_ten_alliance(whom: *mut c_char, ally: i32) {
    unsafe { generated::Send_TEN_Alliance_6(whom, ally) }
}

/// `Send_TEN_Out_Of_Sync()`: empty in the shipped build
/// (`CCTEN.CPP:567-571`).
pub fn send_ten_out_of_sync() {
    unsafe { generated::Send_TEN_Out_Of_Sync_7() }
}

/// `Send_TEN_Packet_Too_Late()`: empty in the shipped build
/// (`CCTEN.CPP:591-595`).
pub fn send_ten_packet_too_late() {
    unsafe { generated::Send_TEN_Packet_Too_Late_8() }
}

/// The unit's whole observable record: there is no state, so the record is
/// the shipped `TEN` macro and the one fallback that answers a value.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CctenRecord {
    /// `REDALERT/DEFINES.H:186`: the shipped macro the unit compiles under.
    pub ten: i32,
    /// `Init_TEN()`'s shipped answer (`CCTEN.CPP:103-105`).
    pub init_answer: i32,
}

/// Snapshot the unit's record: `TEN` is the shipped 0 and `Init_TEN` answers
/// what the fallback returns, 1.
pub fn record() -> CctenRecord {
    CctenRecord {
        ten: 0,
        init_answer: init_ten(),
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_ccten_init() -> i32 {
    init_ten()
}

#[no_mangle]
pub extern "C" fn cnc_ccten_shutdown() {
    shutdown_ten()
}

#[no_mangle]
pub extern "C" fn cnc_ccten_connect() {
    connect_ten()
}

/// # Safety
/// `id`/`error` are by-value parameters the shipped fallback cannot change.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccten_destroy_connection(id: i32, error: i32) {
    destroy_ten_connection(id, error)
}

#[no_mangle]
pub extern "C" fn cnc_ccten_debug_mono() {
    debug_mono()
}

#[no_mangle]
pub extern "C" fn cnc_ccten_send_win_packet() {
    send_ten_win_packet()
}

/// # Safety
/// `whom`/`ally` are by-value parameters the shipped fallback cannot change.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccten_send_alliance(whom: *mut c_char, ally: i32) {
    send_ten_alliance(whom, ally)
}

#[no_mangle]
pub extern "C" fn cnc_ccten_send_out_of_sync() {
    send_ten_out_of_sync()
}

#[no_mangle]
pub extern "C" fn cnc_ccten_send_packet_too_late() {
    send_ten_packet_too_late()
}

#[no_mangle]
pub extern "C" fn cnc_ccten_record() -> CctenRecord {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_ccten_ten_macro() -> i32 {
    0
}
