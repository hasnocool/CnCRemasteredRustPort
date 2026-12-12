//! `REDALERT/WIN32LIB/DELAY.CPP` -- `Delay(int)`, translated. Measured:
//! 11 own live lines (shipped defines). TimerClass is a recorder stub
//! (delaystub.cpp / generated stub TU) mirroring TIMER.CPP over a tick
//! source advancing by one per Get_Ticks call; CNC_DELAY_W32_* controls
//! drive both sides identically.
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

pub fn delay(duration: i32) {
    unsafe {
        generated::Delay(duration);
    }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_DELAY_W32_Reset();
    }
}
pub fn recorder_set_tick(v: i64) {
    unsafe {
        generated::CNC_DELAY_W32_SetTick(v as i32);
    }
}
pub fn recorder_tick() -> i64 {
    unsafe { generated::CNC_DELAY_W32_Tick().into() }
}
pub fn recorder_time_calls() -> i64 {
    unsafe { generated::CNC_DELAY_W32_TimeCalls().into() }
}
pub fn recorder_ctor_count() -> i64 {
    unsafe { generated::CNC_DELAY_W32_CtorCount().into() }
}

#[no_mangle]
pub extern "C" fn cnc_delay_w32_delay(duration: i32) {
    delay(duration);
}
#[no_mangle]
pub extern "C" fn cnc_delay_w32_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_delay_w32_set_tick(v: i64) {
    recorder_set_tick(v);
}
#[no_mangle]
pub extern "C" fn cnc_delay_w32_tick() -> i64 {
    recorder_tick()
}
#[no_mangle]
pub extern "C" fn cnc_delay_w32_time_calls() -> i64 {
    recorder_time_calls()
}
#[no_mangle]
pub extern "C" fn cnc_delay_w32_ctor_count() -> i64 {
    recorder_ctor_count()
}
