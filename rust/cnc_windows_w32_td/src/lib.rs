//! `TIBERIANDAWN/WIN32LIB/WINDOWS.CPP` -- window text printing, translated.
//! The viewport is a recorder stub (windowsstub.cpp / generated stub TU);
//! Char/String_Pixel_Width are the real FONT.CPP formulas over the stub
//! width block. Varargs follow the msglist pattern: cpp2rust lowers them
//! to Box<[VaArg]> and never advances the arg pointer, so the typed
//! wrappers below support the single-substitution cases the shipped
//! callers use (%d / %s once per call).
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
    use crate::{VaArg, VaArgAccess};
    use cnc_support::libcshim::*;
    include!("generated.rs");
}
pub use generated::*;
use std::ffi::{c_char, c_void, CStr};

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

pub trait FromVaArg {
    unsafe fn from_va(arg: &VaArg) -> Self;
}
impl FromVaArg for *const c_char {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Str(p) => p,
            VaArg::Ptr(p) => p as *const c_char,
            VaArg::Int(v) => v as usize as *const c_char,
            VaArg::UInt(v) => v as usize as *const c_char,
            VaArg::Float(_) => std::ptr::null(),
        }
    }
}
impl FromVaArg for *mut c_char {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Str(p) => p as *mut c_char,
            VaArg::Ptr(p) => p as *mut c_char,
            VaArg::Int(v) => v as usize as *mut c_char,
            VaArg::UInt(v) => v as usize as *mut c_char,
            VaArg::Float(_) => std::ptr::null_mut(),
        }
    }
}
impl FromVaArg for i32 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v as i32,
            VaArg::UInt(v) => v as i32,
            VaArg::Str(p) => p as usize as i32,
            VaArg::Ptr(p) => p as usize as i32,
            VaArg::Float(v) => v as i32,
        }
    }
}
pub trait VaArgAccess {
    fn arg<T: FromVaArg>(&self) -> T;
}
impl VaArgAccess for *const VaArg {
    fn arg<T: FromVaArg>(&self) -> T {
        unsafe { T::from_va(&**self) }
    }
}

pub fn window_print_text(s: *const c_char) {
    unsafe {
        generated::Window_Print(s, Box::new([] as [VaArg; 0]));
    }
}
pub fn window_print_int(v: i32) {
    unsafe {
        generated::Window_Print(c"%d".as_ptr(), Box::new([VaArg::Int(v as i64)]));
    }
}
pub fn window_print_str(s: *const c_char) {
    unsafe {
        generated::Window_Print(c"%s".as_ptr(), Box::new([VaArg::Str(s)]));
    }
}
pub fn window_int_print(num: i32) {
    unsafe {
        generated::Window_Int_Print(num);
    }
}
pub fn standard_more_prompt(prompt: *const c_char, space: i32, fcolor: i32, bcolor: i32) {
    unsafe {
        generated::Standard_More_Prompt(prompt, space, fcolor, bcolor);
    }
}
pub fn set_more_prompt(prompt: *const c_char, space: i32, fcolor: i32, bcolor: i32) {
    unsafe {
        generated::Set_More_Prompt(prompt, space, fcolor, bcolor);
    }
}
pub fn set_more_on() {
    unsafe {
        generated::Set_More_On();
    }
}
pub fn set_more_off() {
    unsafe {
        generated::Set_More_Off();
    }
}
pub fn change_window(windnum: i32) -> i32 {
    unsafe { generated::Change_Window(windnum) }
}
pub fn change_new_window(windnum: i32) -> i32 {
    unsafe { generated::Change_New_Window(windnum) }
}
pub fn new_window() {
    unsafe {
        generated::New_Window();
    }
}
pub fn new_viewport() -> *mut GraphicViewPortClass {
    let p = Box::leak(Box::new(unsafe {
        std::mem::zeroed::<GraphicViewPortClass>()
    }));
    p
}
pub fn window_list_set(win: usize, idx: usize, v: i32) {
    unsafe {
        generated::WindowList_2_get_mut()[win][idx] = v;
    }
}
pub fn window_list_get(win: usize, idx: usize) -> i32 {
    unsafe { generated::WindowList_2_get()[win][idx] }
}
pub fn win_x() -> u32 {
    unsafe { *generated::WinX_16_get() }
}
pub fn win_y() -> u32 {
    unsafe { *generated::WinY_17_get() }
}
pub fn win_w() -> u32 {
    unsafe { *generated::WinW_21_get() }
}
pub fn win_h() -> u32 {
    unsafe { *generated::WinH_20_get() }
}
pub fn win_cx() -> u32 {
    unsafe { *generated::WinCx_18_get() }
}
pub fn win_cy() -> u32 {
    unsafe { *generated::WinCy_19_get() }
}
pub fn win_c() -> u32 {
    unsafe { *generated::WinC_15_get() }
}
pub fn win_b() -> u32 {
    unsafe { *generated::WinB_14_get() }
}
pub fn window_columns() -> i32 {
    unsafe { *generated::WindowColumns_11_get() }
}
pub fn window_lines() -> i32 {
    unsafe { *generated::WindowLines_12_get() }
}
pub fn window_width() -> i32 {
    unsafe { *generated::WindowWidth_13_get() }
}
pub fn more_on() -> i32 {
    unsafe { *generated::MoreOn_23_get() }
}
pub fn more_text() -> String {
    let p = unsafe { *generated::TXT_MoreText_24_get() };
    if p.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    }
}
pub fn more_space() -> i32 {
    unsafe { *generated::MoreSpace_73_get() }
}
pub fn scroll_counter() -> i32 {
    unsafe { *generated::ScrollCounter_63_get() }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_WINDOWS_W32_TD_Reset();
    }
}
pub fn recorder_set_width_block(p: *mut c_void) {
    unsafe {
        generated::CNC_WINDOWS_W32_TD_SetWidthBlock(p);
    }
}
pub fn recorder_set_spacing_x(v: i32) {
    unsafe {
        generated::CNC_WINDOWS_W32_TD_SetFontXSpacing(v);
    }
}
pub fn recorder_set_spacing_y(v: i32) {
    unsafe {
        generated::CNC_WINDOWS_W32_TD_SetFontYSpacing(v);
    }
}
pub fn recorder_set_logic_page(p: *mut c_void) {
    unsafe {
        generated::CNC_WINDOWS_W32_TD_SetLogicPage(p);
    }
}
pub fn recorder_print_calls() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_PrintCalls() }
}
pub fn recorder_print_last_text() -> String {
    let mut buf = vec![0u8; 512];
    unsafe {
        generated::CNC_WINDOWS_W32_TD_PrintLastText(buf.as_mut_ptr() as *mut c_char, 512);
    }
    String::from_utf8_lossy(&buf[..buf.iter().position(|b| *b == 0).unwrap_or(512)]).into_owned()
}
pub fn recorder_print_last() -> (i32, i32, i32, i32) {
    (
        unsafe { generated::CNC_WINDOWS_W32_TD_PrintLastX() },
        unsafe { generated::CNC_WINDOWS_W32_TD_PrintLastY() },
        unsafe { generated::CNC_WINDOWS_W32_TD_PrintLastF() },
        unsafe { generated::CNC_WINDOWS_W32_TD_PrintLastB() },
    )
}
pub fn recorder_fill_calls() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_FillCalls() }
}
pub fn recorder_fill_last() -> (i32, i32, i32, i32, i32) {
    (
        unsafe { generated::CNC_WINDOWS_W32_TD_FillLastX1() },
        unsafe { generated::CNC_WINDOWS_W32_TD_FillLastY1() },
        unsafe { generated::CNC_WINDOWS_W32_TD_FillLastX2() },
        unsafe { generated::CNC_WINDOWS_W32_TD_FillLastY2() },
        unsafe { generated::CNC_WINDOWS_W32_TD_FillLastColor() },
    )
}
pub fn recorder_blit_calls() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_BlitCalls() }
}

#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_window_print_text(s: *const c_char) {
    if s.is_null() {
        return;
    }
    window_print_text(s);
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_window_print_int(v: i32) {
    window_print_int(v);
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_window_print_str(s: *const c_char) {
    window_print_str(s);
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_window_int_print(num: i32) {
    window_int_print(num);
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_standard_more_prompt(
    prompt: *const c_char,
    space: i32,
    fcolor: i32,
    bcolor: i32,
) {
    standard_more_prompt(prompt, space, fcolor, bcolor);
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_set_more_prompt(
    prompt: *const c_char,
    space: i32,
    fcolor: i32,
    bcolor: i32,
) {
    set_more_prompt(prompt, space, fcolor, bcolor);
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_set_more_on() {
    set_more_on();
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_set_more_off() {
    set_more_off();
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_change_window(windnum: i32) -> i32 {
    change_window(windnum)
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_change_new_window(windnum: i32) -> i32 {
    change_new_window(windnum)
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_new_window() {
    new_window();
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_new_viewport() -> *mut GraphicViewPortClass {
    new_viewport()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_window_list_set(win: usize, idx: usize, v: i32) {
    window_list_set(win, idx, v);
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_window_list_get(win: usize, idx: usize) -> i32 {
    window_list_get(win, idx)
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_win_x() -> u32 {
    win_x()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_win_y() -> u32 {
    win_y()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_win_w() -> u32 {
    win_w()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_win_h() -> u32 {
    win_h()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_win_cx() -> u32 {
    win_cx()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_win_cy() -> u32 {
    win_cy()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_win_c() -> u32 {
    win_c()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_win_b() -> u32 {
    win_b()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_window_columns() -> i32 {
    window_columns()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_window_lines() -> i32 {
    window_lines()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_window_width() -> i32 {
    window_width()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_more_on() -> i32 {
    more_on()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_set_width_block(p: *mut c_void) {
    recorder_set_width_block(p);
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_set_spacing_x(v: i32) {
    recorder_set_spacing_x(v);
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_set_spacing_y(v: i32) {
    recorder_set_spacing_y(v);
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_set_logic_page(p: *mut c_void) {
    recorder_set_logic_page(p);
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_print_calls() -> i32 {
    recorder_print_calls()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_print_last_text(buf: *mut c_char, cap: i32) {
    if buf.is_null() {
        return;
    }
    unsafe {
        generated::CNC_WINDOWS_W32_TD_PrintLastText(buf, cap);
    }
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_print_last_x() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_PrintLastX() }
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_print_last_y() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_PrintLastY() }
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_print_last_f() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_PrintLastF() }
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_print_last_b() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_PrintLastB() }
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_fill_calls() -> i32 {
    recorder_fill_calls()
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_fill_last_x1() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_FillLastX1() }
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_fill_last_y1() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_FillLastY1() }
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_fill_last_x2() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_FillLastX2() }
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_fill_last_y2() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_FillLastY2() }
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_fill_last_color() -> i32 {
    unsafe { generated::CNC_WINDOWS_W32_TD_FillLastColor() }
}
#[no_mangle]
pub extern "C" fn cnc_windows_w32_td_blit_calls() -> i32 {
    recorder_blit_calls()
}
