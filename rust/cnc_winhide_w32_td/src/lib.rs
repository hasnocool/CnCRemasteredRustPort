//! `TIBERIANDAWN/WIN32LIB/WINHIDE.CPP` -- `Window_Hide_Mouse`/`Window_Show_Mouse`,
//! translated. Measured: 8 own live lines (shipped defines, IBM=TRUE).
//! Both bodies are inert in the original (the Conditional_*_Mouse calls are
//! commented out); Window_Hide_Mouse still reads WindowList[window] into
//! locals. WindowList storage lives in the stub TU (winhidestub.cpp /
//! generated stub TU, 16x9 zero-initialised); CNC_WINHIDE_W32_TD_* controls drive both
//! sides identically. Out-of-range `window` is UB in the original; the Rust
//! guard returns early only for that case.
//!
//! `generated.rs` is cpp2rust output via tools/regen_winhide_w32_td.sh
//! (prepare strips the trailing DOS Ctrl-Z that aborts cpp2rust;
//! patch adds the out-of-range guard above).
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

pub fn window_hide_mouse(window: i32) {
    unsafe { generated::Window_Hide_Mouse(window) }
}
pub fn window_show_mouse() {
    unsafe { generated::Window_Show_Mouse() }
}
pub fn reset() {
    unsafe { generated::CNC_WINHIDE_W32_TD_Reset() }
}
pub fn set_cell(window: i32, index: i32, value: i32) {
    unsafe { generated::CNC_WINHIDE_W32_TD_SetCell(window, index, value) }
}
pub fn get_cell(window: i32, index: i32) -> i32 {
    unsafe { generated::CNC_WINHIDE_W32_TD_GetCell(window, index) }
}

#[no_mangle]
pub extern "C" fn cnc_winhide_w32_td_window_hide_mouse(window: i32) {
    window_hide_mouse(window)
}
#[no_mangle]
pub extern "C" fn cnc_winhide_w32_td_window_show_mouse() {
    window_show_mouse()
}
#[no_mangle]
pub extern "C" fn cnc_winhide_w32_td_reset() {
    reset();
}
#[no_mangle]
pub extern "C" fn cnc_winhide_w32_td_set_cell(window: i32, index: i32, value: i32) {
    set_cell(window, index, value);
}
#[no_mangle]
pub extern "C" fn cnc_winhide_w32_td_get_cell(window: i32, index: i32) -> i32 {
    get_cell(window, index)
}
