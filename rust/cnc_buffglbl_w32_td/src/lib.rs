//! `TIBERIANDAWN/WIN32LIB/BUFFGLBL.CPP` -- GraphicBufferClass global fixup
//! function pointers, translated. Measured: 5 own live lines (shipped
//! defines). The unit defines five globals and no functions:
//! `GVPC_Blit_to_VVPC_Func`, `GVPC_Scale_To_VVPC`, `LogicPage`,
//! `IconCacheAllowed` (= TRUE) and `Gbuffer_Focus_Loss_Function` (= NULL).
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
mod generated;
pub use generated::*;
use std::ffi::{c_char, c_void};

pub type BlitToVVPCFunc =
    unsafe fn(*mut c_void, *mut c_void, i32, i32, i32, i32, i32, i32, i32) -> i32;
pub type ScaleToVVPCFunc = unsafe fn(
    *mut c_void,
    *mut c_void,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    *mut c_char,
) -> i32;
pub type FocusLossFunc = unsafe fn();

pub fn logic_page() -> *mut GraphicViewPortClass {
    unsafe { *generated::LogicPage_2_get() }
}
pub fn set_logic_page(p: *mut GraphicViewPortClass) {
    unsafe {
        *generated::LogicPage_2_get_mut() = p;
    }
}
pub fn icon_cache_allowed() -> i32 {
    unsafe { *generated::IconCacheAllowed_3_get() }
}
pub fn set_icon_cache_allowed(v: i32) {
    unsafe {
        *generated::IconCacheAllowed_3_get_mut() = v;
    }
}
pub fn focus_loss_function() -> Option<FocusLossFunc> {
    unsafe { *generated::Gbuffer_Focus_Loss_Function_4_get() }
}
pub fn set_focus_loss_function(f: Option<FocusLossFunc>) {
    unsafe {
        *generated::Gbuffer_Focus_Loss_Function_4_get_mut() = f;
    }
}
pub fn blit_to_vvpc() -> Option<BlitToVVPCFunc> {
    unsafe { *std::cell::LazyCell::force(&*(&raw const generated::GVPC_Blit_to_VVPC_Func)) }
}
pub fn set_blit_to_vvpc(f: Option<BlitToVVPCFunc>) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *(&raw mut generated::GVPC_Blit_to_VVPC_Func)) = f;
    }
}
pub fn scale_to_vvpc() -> Option<ScaleToVVPCFunc> {
    unsafe { *std::cell::LazyCell::force(&*(&raw const generated::GVPC_Scale_To_VVPC)) }
}
pub fn set_scale_to_vvpc(f: Option<ScaleToVVPCFunc>) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *(&raw mut generated::GVPC_Scale_To_VVPC)) = f;
    }
}
pub fn reset_all() {
    set_logic_page(std::ptr::null_mut());
    set_icon_cache_allowed(1);
    set_focus_loss_function(None);
    set_blit_to_vvpc(None);
    set_scale_to_vvpc(None);
}

fn fn_to_void<T>(f: Option<T>) -> *mut c_void {
    match f {
        Some(v) => unsafe { std::mem::transmute_copy(&v) },
        None => std::ptr::null_mut(),
    }
}
fn void_to_fn<T>(p: *mut c_void) -> Option<T> {
    if p.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute_copy(&p) })
    }
}

#[no_mangle]
pub extern "C" fn cnc_buffglbl_w32_td_logic_page() -> *mut c_void {
    logic_page() as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_buffglbl_w32_td_set_logic_page(p: *mut c_void) {
    set_logic_page(p as *mut GraphicViewPortClass);
}
#[no_mangle]
pub extern "C" fn cnc_buffglbl_w32_td_icon_cache_allowed() -> i32 {
    icon_cache_allowed()
}
#[no_mangle]
pub extern "C" fn cnc_buffglbl_w32_td_set_icon_cache_allowed(v: i32) {
    set_icon_cache_allowed(v);
}
#[no_mangle]
pub extern "C" fn cnc_buffglbl_w32_td_focus_loss_function() -> *mut c_void {
    fn_to_void(focus_loss_function())
}
#[no_mangle]
pub extern "C" fn cnc_buffglbl_w32_td_set_focus_loss_function(p: *mut c_void) {
    set_focus_loss_function(void_to_fn(p));
}
#[no_mangle]
pub extern "C" fn cnc_buffglbl_w32_td_blit_to_vvpc() -> *mut c_void {
    fn_to_void(blit_to_vvpc())
}
#[no_mangle]
pub extern "C" fn cnc_buffglbl_w32_td_set_blit_to_vvpc(p: *mut c_void) {
    set_blit_to_vvpc(void_to_fn(p));
}
#[no_mangle]
pub extern "C" fn cnc_buffglbl_w32_td_scale_to_vvpc() -> *mut c_void {
    fn_to_void(scale_to_vvpc())
}
#[no_mangle]
pub extern "C" fn cnc_buffglbl_w32_td_set_scale_to_vvpc(p: *mut c_void) {
    set_scale_to_vvpc(void_to_fn(p));
}
#[no_mangle]
pub extern "C" fn cnc_buffglbl_w32_td_reset_all() {
    reset_all();
}
