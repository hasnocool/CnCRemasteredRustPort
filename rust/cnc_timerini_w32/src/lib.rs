//! `REDALERT/WIN32LIB/TIMERINI.CPP` -- `WinTimerClass` and the timer
//! callback, translated. The mmsystem timer functions and TimerClass are
//! recorder stubs (timerinistub.cpp / generated stub TU); CNC_TIMERINI_*
//! controls drive both sides identically. The destructor is restored by
//! the patch (the normaliser drops its trait impl).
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
    use cnc_support::libcshim::*;
    include!("generated.rs");
}
pub use generated::*;
use std::ffi::c_char;

pub fn new_wintimer(freq: u32, partial: i32) -> *mut WinTimerClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<WinTimerClass>() }));
    unsafe {
        WinTimerClass::construct(p, freq, partial);
    }
    p
}
pub fn destroy_wintimer(this: *mut WinTimerClass) {
    unsafe {
        WinTimerClass::destroy_wintimer(this);
    }
}
pub fn wintimer_update(this: *mut WinTimerClass) {
    unsafe {
        WinTimerClass::Update_Tick_Count(this);
    }
}
pub fn wintimer_sys_ticks(this: *mut WinTimerClass) -> u32 {
    unsafe { WinTimerClass::Get_System_Tick_Count(this) }
}
pub fn wintimer_user_ticks(this: *mut WinTimerClass) -> u32 {
    unsafe { WinTimerClass::Get_User_Tick_Count(this) }
}
pub fn timer_system_on() -> i32 {
    unsafe { *generated::TimerSystemOn_1_get() }
}
pub fn windows_timer() -> *mut WinTimerClass {
    unsafe { *generated::WindowsTimer_0_get() }
}
pub fn in_timer_callback() -> i32 {
    unsafe { *generated::InTimerCallback_5_get() }
}
pub fn timer_callback(event_id: u32, res1: u32, user: u64, res2: u64, res3: u64) {
    unsafe {
        generated::Timer_Callback(event_id, res1, user, res2, res3);
    }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_TIMERINI_W32_Reset();
    }
}
pub fn recorder_begin_calls() -> i32 {
    unsafe { generated::CNC_TIMERINI_W32_BeginCalls() }
}
pub fn recorder_begin_period() -> u32 {
    unsafe { generated::CNC_TIMERINI_W32_BeginPeriod() }
}
pub fn recorder_end_calls() -> i32 {
    unsafe { generated::CNC_TIMERINI_W32_EndCalls() }
}
pub fn recorder_end_period() -> u32 {
    unsafe { generated::CNC_TIMERINI_W32_EndPeriod() }
}
pub fn recorder_set_calls() -> i32 {
    unsafe { generated::CNC_TIMERINI_W32_SetCalls() }
}
pub fn recorder_set_delay() -> u32 {
    unsafe { generated::CNC_TIMERINI_W32_SetDelay() }
}
pub fn recorder_set_resolution() -> u32 {
    unsafe { generated::CNC_TIMERINI_W32_SetResolution() }
}
pub fn recorder_set_event() -> u32 {
    unsafe { generated::CNC_TIMERINI_W32_SetEvent() }
}
pub fn recorder_kill_calls() -> i32 {
    unsafe { generated::CNC_TIMERINI_W32_KillCalls() }
}
pub fn recorder_kill_id() -> u32 {
    unsafe { generated::CNC_TIMERINI_W32_KillId() }
}
pub fn recorder_set_next_timer_id(v: u32) {
    unsafe {
        generated::CNC_TIMERINI_W32_SetNextTimerId(v);
    }
}
pub fn recorder_set_last_error(v: u64) {
    unsafe {
        generated::CNC_TIMERINI_W32_SetLastError(v);
    }
}
pub fn recorder_start_calls() -> i32 {
    unsafe { generated::CNC_TIMERINI_W32_StartCalls() }
}
pub fn recorder_debug_string(buf: *mut c_char, cap: i32) {
    unsafe {
        generated::CNC_TIMERINI_W32_DebugString(buf, cap);
    }
}

#[no_mangle]
pub extern "C" fn cnc_timerini_w32_new(freq: u32, partial: i32) -> *mut WinTimerClass {
    new_wintimer(freq, partial)
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_destroy(this: *mut WinTimerClass) {
    if this.is_null() {
        return;
    }
    destroy_wintimer(this);
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_update(this: *mut WinTimerClass) {
    if this.is_null() {
        return;
    }
    wintimer_update(this);
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_sys_ticks(this: *mut WinTimerClass) -> u32 {
    if this.is_null() {
        return 0;
    }
    wintimer_sys_ticks(this)
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_user_ticks(this: *mut WinTimerClass) -> u32 {
    if this.is_null() {
        return 0;
    }
    wintimer_user_ticks(this)
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_system_on() -> i32 {
    timer_system_on()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_windows_timer() -> *mut WinTimerClass {
    windows_timer()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_in_callback() -> i32 {
    in_timer_callback()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_callback(
    event_id: u32,
    res1: u32,
    user: u64,
    res2: u64,
    res3: u64,
) {
    timer_callback(event_id, res1, user, res2, res3);
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_begin_calls() -> i32 {
    recorder_begin_calls()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_begin_period() -> u32 {
    recorder_begin_period()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_end_calls() -> i32 {
    recorder_end_calls()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_end_period() -> u32 {
    recorder_end_period()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_set_calls() -> i32 {
    recorder_set_calls()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_set_delay() -> u32 {
    recorder_set_delay()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_set_resolution() -> u32 {
    recorder_set_resolution()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_set_event() -> u32 {
    recorder_set_event()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_kill_calls() -> i32 {
    recorder_kill_calls()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_kill_id() -> u32 {
    recorder_kill_id()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_set_next_timer_id(v: u32) {
    recorder_set_next_timer_id(v);
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_set_last_error(v: u64) {
    recorder_set_last_error(v);
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_start_calls() -> i32 {
    recorder_start_calls()
}
#[no_mangle]
pub extern "C" fn cnc_timerini_w32_debug_string(buf: *mut c_char, cap: i32) {
    if buf.is_null() {
        return;
    }
    recorder_debug_string(buf, cap);
}
