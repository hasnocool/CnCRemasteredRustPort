extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn Size_Of_Region_0(mut width: i32, mut height: i32) -> i64 {
    return (((width) * (height)) as i64);
}
pub unsafe fn __cpp2rust_init_globals() {}
