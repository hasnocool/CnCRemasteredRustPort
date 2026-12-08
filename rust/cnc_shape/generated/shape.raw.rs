extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut _ShapeBuffer_0: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut _ShapeBufferSize_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Set_Shape_Buffer_2(mut buffer: *const ::libc::c_void, mut size: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_0)) = (buffer as *mut u8);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_1)) = size;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _ShapeBuffer_0);
    std::cell::LazyCell::force(&*&raw const _ShapeBufferSize_1);
}
