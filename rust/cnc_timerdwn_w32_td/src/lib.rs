//! `TIBERIANDAWN/WIN32LIB/TIMERDWN.CPP` -- `CountDownTimerClass`, translated.
//! cnc_long pin: Win32 long -> i32 throughout.
//! Measured: 25 own live lines (shipped defines). TimerClass is a recorder
//! stub (timerdwnstub.cpp / generated stub TU) mirroring TIMER.CPP over a
//! tick source advancing by one per Get_Ticks call; CNC_TIMERDWN_W32_TD_*
//! controls drive both sides identically. The patch restores the shipped
//! base-class layout (cpp2rust flattens the private base away).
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

fn alloc() -> *mut CountDownTimerClass {
    Box::leak(Box::new(unsafe {
        std::mem::zeroed::<CountDownTimerClass>()
    }))
}
pub fn new_countdown_set(timer: BaseTimerEnum, set: i32, on: i32) -> *mut CountDownTimerClass {
    let p = alloc();
    unsafe {
        CountDownTimerClass::construct_1(p, timer, set, on);
    }
    p
}
pub fn new_countdown(timer: BaseTimerEnum, on: i32) -> *mut CountDownTimerClass {
    let p = alloc();
    unsafe {
        CountDownTimerClass::construct_2(p, timer, on);
    }
    p
}
pub fn countdown_time(this: *mut CountDownTimerClass) -> i32 {
    unsafe { CountDownTimerClass::Time(this) }
}
pub fn countdown_set(this: *mut CountDownTimerClass, set: i32, start: i32) -> i32 {
    unsafe { CountDownTimerClass::Set(this, set, start) }
}
pub fn countdown_reset(this: *mut CountDownTimerClass, start: i32) -> i32 {
    unsafe { CountDownTimerClass::Reset(this, start) }
}
pub fn countdown_start(this: *mut CountDownTimerClass) -> i32 {
    unsafe { CountDownTimerClass::Start(this) }
}
pub fn countdown_stop(this: *mut CountDownTimerClass) -> i32 {
    unsafe { CountDownTimerClass::Stop(this) }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_TIMERDWN_W32_TD_Reset();
    }
}
pub fn recorder_set_tick(v: i32) {
    unsafe {
        generated::CNC_TIMERDWN_W32_TD_SetTick(v);
    }
}
pub fn recorder_tick() -> i32 {
    unsafe { generated::CNC_TIMERDWN_W32_TD_Tick() }
}

#[no_mangle]
pub extern "C" fn cnc_timerdwn_w32_td_new_set(
    timer: u32,
    set: i32,
    on: i32,
) -> *mut CountDownTimerClass {
    new_countdown_set(timer, set, on)
}
#[no_mangle]
pub extern "C" fn cnc_timerdwn_w32_td_new(timer: u32, on: i32) -> *mut CountDownTimerClass {
    new_countdown(timer, on)
}
#[no_mangle]
pub extern "C" fn cnc_timerdwn_w32_td_time(this: *mut CountDownTimerClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    countdown_time(this)
}
#[no_mangle]
pub extern "C" fn cnc_timerdwn_w32_td_set(
    this: *mut CountDownTimerClass,
    set: i32,
    start: i32,
) -> i32 {
    if this.is_null() {
        return 0;
    }
    countdown_set(this, set, start)
}
#[no_mangle]
pub extern "C" fn cnc_timerdwn_w32_td_reset_obj(this: *mut CountDownTimerClass, start: i32) -> i32 {
    if this.is_null() {
        return 0;
    }
    countdown_reset(this, start)
}
#[no_mangle]
pub extern "C" fn cnc_timerdwn_w32_td_start(this: *mut CountDownTimerClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    countdown_start(this)
}
#[no_mangle]
pub extern "C" fn cnc_timerdwn_w32_td_stop(this: *mut CountDownTimerClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    countdown_stop(this)
}
#[no_mangle]
pub extern "C" fn cnc_timerdwn_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_timerdwn_w32_td_set_tick(v: i32) {
    recorder_set_tick(v);
}
#[no_mangle]
pub extern "C" fn cnc_timerdwn_w32_td_tick() -> i32 {
    recorder_tick()
}
