extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn OutputDebugStringW95_0(mut _a0: *const libc::c_char, __args: Box<[VaArg]>) {}
pub unsafe fn __cpp2rust_init_globals() {}
