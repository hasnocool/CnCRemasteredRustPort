extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub static mut GVPC_Blit_to_VVPC_Func_0: std::cell::LazyCell<
    Option<
        unsafe fn(
            *mut ::libc::c_void,
            *mut ::libc::c_void,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
        ) -> i32,
    >,
> = std::cell::LazyCell::new(|| unsafe { None });
pub static mut GVPC_Scale_To_VVPC_1: std::cell::LazyCell<
    Option<
        unsafe fn(
            *mut ::libc::c_void,
            *mut ::libc::c_void,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            *mut libc::c_char,
        ) -> i32,
    >,
> = std::cell::LazyCell::new(|| unsafe { None });
pub static mut LogicPage_2: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut IconCacheAllowed_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut Gbuffer_Focus_Loss_Function_4: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct GraphicViewPortClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const GVPC_Blit_to_VVPC_Func_0);
    std::cell::LazyCell::force(&*&raw const GVPC_Scale_To_VVPC_1);
    std::cell::LazyCell::force(&*&raw const LogicPage_2);
    std::cell::LazyCell::force(&*&raw const IconCacheAllowed_3);
    std::cell::LazyCell::force(&*&raw const Gbuffer_Focus_Loss_Function_4);
}
