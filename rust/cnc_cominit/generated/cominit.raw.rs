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
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct ComInit {}
impl DefaultConstructibleUnsafe for ComInit {
    unsafe fn default_constructor(this: *mut Self) {
        &(unsafe { OleInitialize_3(std::ptr::null_mut()) });
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl DestructibleUnsafe for ComInit {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { OleUninitialize_5() });
    }
}
pub static mut Global_COM_Initializer_4: std::cell::LazyCell<ComInit> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: ComInit = <ComInit>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut Global_COM_Initializer_4,
                ))
            });
            __static
        }
    });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Global_COM_Initializer_4);
}
