extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type ConfirmationClass_ConfirmationClassEnum = u32;
pub const ConfirmationClass_ConfirmationClassEnum_BUTTON_YES:
    ConfirmationClass_ConfirmationClassEnum = 1;
pub const ConfirmationClass_ConfirmationClassEnum_BUTTON_NO:
    ConfirmationClass_ConfirmationClassEnum = 2;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ConfirmationClass {}
impl DefaultConstructibleUnsafe for ConfirmationClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for ConfirmationClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ConfirmationClass = <ConfirmationClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl ConfirmationClass {
    pub unsafe fn Process_3(this: *mut Self, mut text: i32) -> bool {
        text;
        return true;
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
