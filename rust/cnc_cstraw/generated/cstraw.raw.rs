extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveAssignableUnsafe)]
pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
}
impl Straw {
    pub unsafe fn Get_From_4(this: *mut Self, pipe: *mut Straw) {
        (unsafe { (*this).Get_From_3((pipe)) });
    }
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_into(*mut ::libc::c_void , to_pmutlibcc_void)]
#[cpp_into(*mut libc::c_char , to_pmutlibcc_char)]
pub struct Buffer {
    BufferPtr: *mut ::libc::c_void,
    Size: i32,
    IsAllocated: bool,
}
impl Buffer {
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
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DestructibleUnsafe, MoveAssignableUnsafe,
)]
#[cpp_from(Buffer, construct_1, ptr)]
#[cpp_from(i32, construct_2, value)]
pub struct CacheStraw {
    #[destroy]
    BufferPtr: Buffer,
    Index: i32,
    Length: i32,
}
impl CacheStraw {
    pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        ConstructFromUnsafe::construct_from(&raw mut (*this).BufferPtr, buffer);
        (&raw mut (*this).Index).write(0);
        (&raw mut (*this).Length).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut length: i32) {
        Buffer::construct_1(&raw mut (*this).BufferPtr, length);
        (&raw mut (*this).Index).write(0);
        (&raw mut (*this).Length).write(0);
    }
    unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
}
impl DefaultConstructibleUnsafe for CacheStraw {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CacheStraw::construct_2(this, 4096);
        }
    }
}
impl DestructibleUnsafe for Straw {
    unsafe fn destroy(this: *mut Self) {
        if !(((*this).ChainTo).is_null()) {
            (*(*this).ChainTo).ChainFrom = (*this).ChainFrom;
        }
        if !(((*this).ChainFrom).is_null()) {
            (unsafe {
                let _pipe: *mut Straw = (*this).ChainTo;
                (*(*this).ChainFrom).Get_From_3(_pipe)
            });
        }
        (*this).ChainFrom = std::ptr::null_mut();
        (*this).ChainTo = std::ptr::null_mut();
    }
}
impl Straw {
    unsafe fn Get_From_3(&mut self, straw: *mut Straw) {
        if ((self.ChainTo) != (straw)) {
            if (!((straw).is_null())) && (!(((*straw).ChainFrom).is_null())) {
                (unsafe { (*(*straw).ChainFrom).Get_From_3(std::ptr::null_mut()) });
                (*straw).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
            }
            self.ChainTo = straw;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Straw);
            }
        }
    }
}
impl Straw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Get(source, slen) });
        }
        return (0);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MoveAssignableUnsafe,
)]
#[cpp_from(Buffer, construct_1, ptr)]
pub struct BufferStraw {
    #[destroy]
    BufferPtr: Buffer,
    Index: i32,
}
impl BufferStraw {
    pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        ConstructFromUnsafe::construct_from(&raw mut (*this).BufferPtr, buffer);
        (&raw mut (*this).Index).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *const ::libc::c_void, mut length: i32) {
        Buffer::construct_3(
            &raw mut (*this).BufferPtr,
            (buffer as *mut ::libc::c_void),
            length,
        );
        (&raw mut (*this).Index).write(0);
    }
    unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
}
impl CopyAssignableUnsafe for BufferStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for CacheStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("CacheStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Straw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Straw::copy_assign is never defined")
    }
}
unsafe impl Straw for BufferStraw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { BufferStraw::Is_Valid((self as *mut BufferStraw)) })
            && (!((source).is_null())))
            && ((slen) > (0))
        {
            let len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0)) {
                let theoretical_max: i32 =
                    ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) - (self.Index));
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_0 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut libc::c_char)
                            .offset((self.Index) as isize)
                            as *const ::libc::c_void)
                    };
                    let mut __tmp_1 = { (len as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_0, source, __tmp_1)
                    }
                    source
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { BufferStraw::Is_Valid((self as *mut BufferStraw)) })
            && (!((source).is_null())))
            && ((slen) > (0))
        {
            let len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0)) {
                let theoretical_max: i32 =
                    ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) - (self.Index));
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_2 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut libc::c_char)
                            .offset((self.Index) as isize)
                            as *const ::libc::c_void)
                    };
                    let mut __tmp_3 = { (len as usize) };
                    if __tmp_3 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_2, source, __tmp_3)
                    }
                    source
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
}
unsafe impl Straw for CacheStraw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { CacheStraw::Is_Valid((self as *mut CacheStraw)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            'loop_: while ((slen) > (0)) {
                if ((self.Length) > (0)) {
                    let tocopy: i32 = if ((self.Length) < (slen)) {
                        self.Length
                    } else {
                        slen
                    };
                    {
                        let mut __tmp_0 = {
                            (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                                as *mut libc::c_char)
                                .offset((self.Index) as isize)
                                as *const ::libc::c_void)
                        };
                        let mut __tmp_1 = { (tocopy as usize) };
                        if __tmp_1 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_0, source, __tmp_1)
                        }
                        source
                    };
                    slen -= tocopy;
                    self.Index += tocopy;
                    total += tocopy;
                    self.Length -= tocopy;
                    source = ((source as *mut libc::c_char).offset((tocopy) as isize)
                        as *mut ::libc::c_void);
                }
                if ((slen) == (0)) {
                    break;
                }
                self.Length = (unsafe {
                    let _buffer: *mut ::libc::c_void =
                        (unsafe { Buffer::to_pmutlibcc_void(&raw const self.BufferPtr) });
                    let _slen: i32 = (unsafe { Buffer::Get_Size(&raw const self.BufferPtr) });
                    self.Get(_buffer, _slen)
                });
                self.Index = 0;
                if ((self.Length) == (0)) {
                    break;
                }
            }
        }
        return (total);
    }
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { CacheStraw::Is_Valid((self as *mut CacheStraw)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            'loop_: while ((slen) > (0)) {
                if ((self.Length) > (0)) {
                    let tocopy: i32 = if ((self.Length) < (slen)) {
                        self.Length
                    } else {
                        slen
                    };
                    {
                        let mut __tmp_2 = {
                            (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                                as *mut libc::c_char)
                                .offset((self.Index) as isize)
                                as *const ::libc::c_void)
                        };
                        let mut __tmp_3 = { (tocopy as usize) };
                        if __tmp_3 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_2, source, __tmp_3)
                        }
                        source
                    };
                    slen -= tocopy;
                    self.Index += tocopy;
                    total += tocopy;
                    self.Length -= tocopy;
                    source = ((source as *mut libc::c_char).offset((tocopy) as isize)
                        as *mut ::libc::c_void);
                }
                if ((slen) == (0)) {
                    break;
                }
                self.Length = (unsafe {
                    let _buffer: *mut ::libc::c_void =
                        (unsafe { Buffer::to_pmutlibcc_void(&raw const self.BufferPtr) });
                    let _slen: i32 = (unsafe { Buffer::Get_Size(&raw const self.BufferPtr) });
                    self.Get(_buffer, _slen)
                });
                self.Index = 0;
                if ((self.Length) == (0)) {
                    break;
                }
            }
        }
        return (total);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
