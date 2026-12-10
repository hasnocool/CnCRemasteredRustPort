extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut PacketTransport_0: std::cell::LazyCell<*mut WinsockInterfaceClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct WinsockInterfaceClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PacketTransport_0);
}
