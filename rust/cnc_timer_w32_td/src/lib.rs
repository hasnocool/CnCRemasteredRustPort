//! `TIBERIANDAWN/WIN32LIB/TIMER.CPP` -- `TimerClass`, translated. Measured:
//! 48 own live lines (shipped defines). WinTimerClass tick counters and
//! TimerSystemOn are recorder state (timerstub.cpp / generated stub TU);
//! CNC_TIMER_W32_TD_* controls drive both sides identically. Tick counters
//! return their set value: set the tick between calls to simulate passage.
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

fn alloc() -> *mut TimerClass {
    Box::leak(Box::new(unsafe { std::mem::zeroed::<TimerClass>() }))
}
pub fn new_timer(timer: BaseTimerEnum, on: i32) -> *mut TimerClass {
    let p = alloc();
    unsafe {
        TimerClass::construct(p, timer, on);
    }
    p
}
pub fn timer_time(this: *mut TimerClass) -> i64 {
    unsafe { TimerClass::Time(this) }
}
pub fn timer_set(this: *mut TimerClass, value: i64, start: i32) -> i64 {
    unsafe { TimerClass::Set(this, value, start) }
}
pub fn timer_start(this: *mut TimerClass) -> i64 {
    unsafe { TimerClass::Start(this) }
}
pub fn timer_stop(this: *mut TimerClass) -> i64 {
    unsafe { TimerClass::Stop(this) }
}
pub fn timer_reset(this: *mut TimerClass, start: i32) -> i64 {
    unsafe { TimerClass::Reset(this, start) }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_TIMER_W32_TD_Reset();
    }
}
pub fn recorder_set_sys_tick(v: u32) {
    unsafe {
        generated::CNC_TIMER_W32_TD_SetSysTick(v);
    }
}
pub fn recorder_set_user_tick(v: u32) {
    unsafe {
        generated::CNC_TIMER_W32_TD_SetUserTick(v);
    }
}
pub fn recorder_sys_tick() -> u32 {
    unsafe { generated::CNC_TIMER_W32_TD_GetSysTick() }
}
pub fn recorder_user_tick() -> u32 {
    unsafe { generated::CNC_TIMER_W32_TD_GetUserTick() }
}
pub fn recorder_set_system_on(v: i32) {
    unsafe {
        generated::CNC_TIMER_W32_TD_SetTimerSystemOn(v);
    }
}
pub fn recorder_system_on() -> i32 {
    unsafe { generated::CNC_TIMER_W32_TD_GetTimerSystemOn() }
}
pub fn recorder_set_windows_timer_null(v: i32) {
    unsafe {
        generated::CNC_TIMER_W32_TD_SetWindowsTimerNull(v);
    }
}

#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_new(timer: u32, on: i32) -> *mut TimerClass {
    new_timer(timer, on)
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_time(this: *mut TimerClass) -> i64 {
    if this.is_null() {
        return 0;
    }
    timer_time(this)
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_set(this: *mut TimerClass, value: i64, start: i32) -> i64 {
    if this.is_null() {
        return 0;
    }
    timer_set(this, value, start)
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_start(this: *mut TimerClass) -> i64 {
    if this.is_null() {
        return 0;
    }
    timer_start(this)
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_stop(this: *mut TimerClass) -> i64 {
    if this.is_null() {
        return 0;
    }
    timer_stop(this)
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_reset_obj(this: *mut TimerClass, start: i32) -> i64 {
    if this.is_null() {
        return 0;
    }
    timer_reset(this, start)
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_set_sys_tick(v: u32) {
    recorder_set_sys_tick(v);
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_set_user_tick(v: u32) {
    recorder_set_user_tick(v);
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_sys_tick() -> u32 {
    recorder_sys_tick()
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_user_tick() -> u32 {
    recorder_user_tick()
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_set_system_on(v: i32) {
    recorder_set_system_on(v);
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_system_on() -> i32 {
    recorder_system_on()
}
#[no_mangle]
pub extern "C" fn cnc_timer_w32_td_set_windows_timer_null(v: i32) {
    recorder_set_windows_timer_null(v);
}
