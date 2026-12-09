extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn Init_MPATH_0() -> i32 {
    return (1);
}
pub unsafe fn Shutdown_MPATH_1() {}
pub unsafe fn Connect_MPATH_2() {
    return;
}
pub unsafe fn Destroy_MPATH_Connection_3(mut id: i32, mut error: i32) {
    id = id;
    error = error;
}
pub unsafe fn __cpp2rust_init_globals() {}
