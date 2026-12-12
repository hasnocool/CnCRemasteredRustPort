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
#[cpp_into(*mut ::libc::c_void , to_pmutlibcc_void)]
#[cpp_into(*mut libc::c_char , to_pmutlibcc_char)]
pub struct Buffer {
    BufferPtr: *mut ::libc::c_void,
    Size: i32,
    IsAllocated: bool,
}
impl Buffer {
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut libc::c_char, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut ::libc::c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
    pub unsafe fn construct_3(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(buffer);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
    pub unsafe fn construct_4(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut ::libc::c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
    pub unsafe fn construct_1(this: *mut Self, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
        if ((size) > (0)) {
            (*this).BufferPtr = (Box::leak(
                (0..(size as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            ) as *mut ::libc::c_void);
            (*this).IsAllocated = true;
        }
    }
    pub unsafe fn to_pmutlibcc_void(this: *const Self) -> *mut ::libc::c_void {
        return ((*this).BufferPtr);
    }
    pub unsafe fn to_pmutlibcc_char(this: *const Self) -> *mut libc::c_char {
        return ((*this).BufferPtr as *mut libc::c_char);
    }
    pub unsafe fn Get_Buffer(this: *const Self) -> *mut ::libc::c_void {
        return ((*this).BufferPtr);
    }
    pub unsafe fn Get_Size(this: *const Self) -> i32 {
        return ((*this).Size);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).BufferPtr).is_null()));
    }
}
impl CopyConstructibleUnsafe for Buffer {
    unsafe fn copy_constructor(this: *mut Self, buffer: *const Buffer) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).IsAllocated).write(false);
        (*this).BufferPtr = (*buffer).BufferPtr;
        (*this).Size = (*buffer).Size;
    }
}
impl DefaultConstructibleUnsafe for Buffer {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            Buffer::construct_3(this, std::ptr::null_mut(), 0);
        }
    }
}
impl Buffer {}
impl Buffer {}
impl Buffer {}
impl Buffer {}
impl CopyAssignableUnsafe for Buffer {
    unsafe fn copy_assign(this: *mut Self, buffer: *const Buffer) -> *mut Buffer {
        if ((unsafe { Buffer::to_pmutlibcc_void(&raw const (*buffer)) })
            != (this as *mut ::libc::c_void))
        {
            if (*this).IsAllocated {
                {
                    let __p = (*this).BufferPtr;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<()>(),
                        )))
                    }
                };
            }
            (*this).IsAllocated = false;
            (*this).BufferPtr = (*buffer).BufferPtr;
            (*this).Size = (*buffer).Size;
        }
        return &mut (*this);
    }
}
impl DestructibleUnsafe for Buffer {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { Buffer::Reset(this) });
    }
}
impl Buffer {
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).IsAllocated {
            {
                let __p = (*this).BufferPtr;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<()>(),
                    )))
                }
            };
        }
        (*this).BufferPtr = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).IsAllocated = false;
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
