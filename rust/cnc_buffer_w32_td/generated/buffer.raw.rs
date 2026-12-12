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
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
pub struct BufferClass {
    pub Buffer: *mut ::libc::c_void,
    pub Size: i32,
    pub Allocated: i32,
}
impl BufferClass {
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size;
        if !(buffer).is_null() {
            (*this).Buffer = ((buffer as *mut u8) as *mut ::libc::c_void);
            (*this).Allocated = 0;
        } else {
            (*this).Buffer = (Box::leak(
                (0..((*this).Size as usize))
                    .map(|_| 0_u8)
                    .collect::<Box<[u8]>>(),
            ) as *mut ::libc::c_void);
            (*this).Allocated = 1;
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size;
        (*this).Buffer = (Box::leak(
            (0..((*this).Size as usize))
                .map(|_| 0_u8)
                .collect::<Box<[u8]>>(),
        ) as *mut ::libc::c_void);
        (*this).Allocated = 1;
    }
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut ::libc::c_void {
        return ((*this).Buffer);
    }
    pub unsafe fn Get_Size(this: *mut Self) -> i32 {
        return ((*this).Size);
    }
}
impl DefaultConstructibleUnsafe for BufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Buffer = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).Allocated = 0;
    }
}
impl BufferClass {}
impl BufferClass {}
impl DestructibleUnsafe for BufferClass {
    unsafe fn destroy(this: *mut Self) {
        if ((*this).Allocated != 0) {
            {
                let __p = (*this).Buffer;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<()>(),
                    )))
                }
            };
        }
    }
}
impl CopyAssignableUnsafe for BufferClass {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferClass::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for BufferClass {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("BufferClass::copy_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
