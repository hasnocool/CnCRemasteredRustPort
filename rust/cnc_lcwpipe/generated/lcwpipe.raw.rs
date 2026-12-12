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
pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
}
impl Pipe {
    pub unsafe fn Put_To_6(this: *mut Self, pipe: *mut Pipe) {
        (unsafe { (*this).Put_To_5((pipe)) });
    }
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
    }
}
pub type LCWPipe_CompControl = u32;
pub const LCWPipe_CompControl_COMPRESS: LCWPipe_CompControl = 0;
pub const LCWPipe_CompControl_DECOMPRESS: LCWPipe_CompControl = 1;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
struct anon_0 {
    pub CompCount: u16,
    pub UncompCount: u16,
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, MoveAssignableUnsafe)]
pub struct LCWPipe {
    Control: LCWPipe_CompControl,
    Counter: i32,
    Buffer: *mut libc::c_char,
    Buffer2: *mut libc::c_char,
    BlockSize: i32,
    SafetyMargin: i32,
    BlockHeader: anon_0,
}
impl LCWPipe {
    pub unsafe fn construct(this: *mut Self, mut control: LCWPipe_CompControl, mut blocksize: i32) {
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).Counter).write(0);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Buffer2).write(std::ptr::null_mut());
        (&raw mut (*this).BlockSize).write(blocksize);
        (&raw mut (*this).SafetyMargin).write(0_i32);
        (&raw mut (*this).BlockHeader).write(<anon_0>::default());
        (*this).SafetyMargin = ((((*this).BlockSize) / (128)) + (1));
        (*this).Buffer = Box::leak(
            (0..((((*this).BlockSize) + ((*this).SafetyMargin)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
        (*this).Buffer2 = Box::leak(
            (0..((((*this).BlockSize) + ((*this).SafetyMargin)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
        (*this).BlockHeader.CompCount = 65535_u16;
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl LCWPipe {}
impl DestructibleUnsafe for LCWPipe {
    unsafe fn destroy(this: *mut Self) {
        {
            let __p = (*this).Buffer;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
        (*this).Buffer = std::ptr::null_mut();
        {
            let __p = (*this).Buffer2;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
        (*this).Buffer2 = std::ptr::null_mut();
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn LCW_Uncomp_2(
    mut source: *const ::libc::c_void,
    mut dest: *mut ::libc::c_void,
    mut _a2: u32,
) -> i32 {
    let mut source_ptr: *mut u8 = std::ptr::null_mut();
    let mut dest_ptr: *mut u8 = std::ptr::null_mut();
    let mut copy_ptr: *mut u8 = std::ptr::null_mut();
    let mut op_code: u8 = 0_u8;
    let mut data: u8 = 0_u8;
    let mut count: u32 = 0_u32;
    let mut word_dest_ptr: *mut u32 = std::ptr::null_mut();
    let mut word_data: u32 = 0_u32;
    source_ptr = (source as *mut u8);
    dest_ptr = (dest as *mut u8);
    'loop_: while true {
        op_code = (*source_ptr.postfix_inc());
        if !(((op_code as i32) & (128)) != 0) {
            count = ((((op_code as i32) >> (4)) + (3)) as u32);
            copy_ptr = dest_ptr.offset(
                -((((*source_ptr.postfix_inc()) as u32)
                    .wrapping_add((((op_code as u32) & (15_u32)) << (8))))
                    as isize),
            );
            'loop_: while (count.postfix_dec() != 0) {
                (*dest_ptr.postfix_inc()) = (*copy_ptr.postfix_inc());
            }
        } else {
            if !(((op_code as i32) & (64)) != 0) {
                if ((op_code as i32) == (128)) {
                    return (((((dest_ptr as usize - (dest as *mut u8) as usize)
                        / ::std::mem::size_of::<u8>()) as i64) as u32)
                        as i32);
                } else {
                    count = (((op_code as i32) & (63)) as u32);
                    'loop_: while (count.postfix_dec() != 0) {
                        (*dest_ptr.postfix_inc()) = (*source_ptr.postfix_inc());
                    }
                }
            } else {
                if ((op_code as i32) == (254)) {
                    count = ((*source_ptr) as u32)
                        .wrapping_add((((*(source_ptr.offset((1) as isize))) as u32) << (8)));
                    word_data = ({
                        data = (*(source_ptr.offset((2) as isize)));
                        data
                    } as u32);
                    word_data = ((((word_data) << (24)).wrapping_add(((word_data) << (16))))
                        .wrapping_add(((word_data) << (8))))
                    .wrapping_add(word_data);
                    source_ptr = (source_ptr).wrapping_add((3 as i32) as usize);
                    copy_ptr = dest_ptr
                        .offset((4) as isize)
                        .offset(-(((dest_ptr as usize) & (3_usize)) as isize));
                    count = ((count as i64)
                        - (((copy_ptr as usize - dest_ptr as usize) / ::std::mem::size_of::<u8>())
                            as i64)) as u32;
                    'loop_: while ((dest_ptr) < (copy_ptr)) {
                        (*dest_ptr.postfix_inc()) = data;
                    }
                    word_dest_ptr = (dest_ptr as *mut u32);
                    dest_ptr = (dest_ptr).wrapping_add(((count) & (4294967292_u32)) as usize);
                    'loop_: while ((word_dest_ptr) < (dest_ptr as *mut u32)) {
                        (*word_dest_ptr) = word_data;
                        (*(word_dest_ptr.offset((1) as isize))) = word_data;
                        word_dest_ptr = (word_dest_ptr).wrapping_add((2 as i32) as usize);
                    }
                    copy_ptr = dest_ptr.offset(((count) & (3_u32)) as isize);
                    'loop_: while ((dest_ptr) < (copy_ptr)) {
                        (*dest_ptr.postfix_inc()) = data;
                    }
                } else {
                    if ((op_code as i32) == (255)) {
                        count = ((*source_ptr) as u32)
                            .wrapping_add((((*(source_ptr.offset((1) as isize))) as u32) << (8)));
                        copy_ptr = (dest as *mut u8)
                            .offset(((*(source_ptr.offset((2) as isize))) as i32) as isize)
                            .offset(
                                (((*(source_ptr.offset((3) as isize))) as u32) << (8)) as isize,
                            );
                        source_ptr = (source_ptr).wrapping_add((4 as i32) as usize);
                        'loop_: while (count.postfix_dec() != 0) {
                            (*dest_ptr.postfix_inc()) = (*copy_ptr.postfix_inc());
                        }
                    } else {
                        count = ((((op_code as i32) & (63)) + (3)) as u32);
                        copy_ptr = (dest as *mut u8)
                            .offset(((*source_ptr) as i32) as isize)
                            .offset(
                                (((*(source_ptr.offset((1) as isize))) as u32) << (8)) as isize,
                            );
                        source_ptr = (source_ptr).wrapping_add((2 as i32) as usize);
                        'loop_: while (count.postfix_dec() != 0) {
                            (*dest_ptr.postfix_inc()) = (*copy_ptr.postfix_inc());
                        }
                    }
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
impl DestructibleUnsafe for Pipe {
    unsafe fn destroy(this: *mut Self) {
        if !(((*this).ChainTo).is_null()) {
            (*(*this).ChainTo).ChainFrom = (*this).ChainFrom;
        }
        if !(((*this).ChainFrom).is_null()) {
            (unsafe {
                let _pipe: *mut Pipe = (*this).ChainTo;
                (*(*this).ChainFrom).Put_To_5(_pipe)
            });
        }
        (*this).ChainFrom = std::ptr::null_mut();
        (*this).ChainTo = std::ptr::null_mut();
    }
}
impl Pipe {
    unsafe fn Put_To_5(&mut self, pipe: *mut Pipe) {
        if ((self.ChainTo) != (pipe)) {
            if (!((pipe).is_null())) && (!(((*pipe).ChainFrom).is_null())) {
                (unsafe { (*(*pipe).ChainFrom).Put_To_5(std::ptr::null_mut()) });
                (*pipe).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
                (unsafe { (*self.ChainTo).Flush() });
            }
            self.ChainTo = pipe;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Pipe);
            }
        }
    }
}
impl Pipe {
    unsafe fn Put(&mut self, source: *const ::libc::c_void, length: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Put(source, length) });
        }
        return (length);
    }
}
impl Pipe {
    unsafe fn Flush(&mut self) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Flush() });
        }
        return (0);
    }
}
impl CopyAssignableUnsafe for LCWPipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("LCWPipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Pipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Pipe::copy_assign is never defined")
    }
}
unsafe impl Pipe for LCWPipe {
    unsafe fn Flush(&mut self) -> i32 {
        assert!(!((self.Buffer).is_null()));
        let total: i32 = 0;
        if ((self.Counter) > (0)) {
            if ((self.Control as i32) == (LCWPipe_CompControl_DECOMPRESS as i32)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    total += (unsafe {
                        let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                        let _slen: i32 = self.Counter;
                        self.Put(_source, _slen)
                    });
                    self.Counter = 0;
                }
                if ((self.Counter) > (0)) {
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                        let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                        self.Put(_source, _slen)
                    });
                    total += (unsafe {
                        let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                        let _slen: i32 = self.Counter;
                        self.Put(_source, _slen)
                    });
                    self.Counter = 0;
                    self.BlockHeader.CompCount = 65535_u16;
                }
            } else {
                let len: i32 = (unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                    let _dest: *mut ::libc::c_void = (self.Buffer2 as *mut ::libc::c_void);
                    let _length: i32 = self.Counter;
                    LCW_Comp_1(_source, _dest, _length)
                });
                self.BlockHeader.CompCount = (len as u16);
                self.BlockHeader.UncompCount = (self.Counter as u16);
                total += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Put(_source, _slen)
                });
                total += (unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer2 as *const ::libc::c_void);
                    self.Put(_source, len)
                });
                self.Counter = 0;
            }
        }
        total += (unsafe { self.Flush() });
        return (total);
    }
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { self.Put(source, slen) });
        }
        assert!(!((self.Buffer).is_null()));
        let total: i32 = 0;
        if ((self.Control as i32) == (LCWPipe_CompControl_DECOMPRESS as i32)) {
            'loop_: while ((slen) > (0)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    let len: i32 =
                        if ((slen) < ((::std::mem::size_of::<anon_0>() as i32) - (self.Counter))) {
                            slen
                        } else {
                            ((::std::mem::size_of::<anon_0>() as i32) - (self.Counter))
                        };
                    {
                        let mut __tmp_0 = {
                            ((&mut (*self.Buffer.offset((self.Counter) as isize))
                                as *mut libc::c_char)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_1 = { (len as usize) };
                        if __tmp_1 != 0 {
                            ::std::ptr::copy_nonoverlapping(source, __tmp_0, __tmp_1)
                        }
                        __tmp_0
                    };
                    source = ((source as *mut libc::c_char).offset((len) as isize)
                        as *const ::libc::c_void);
                    slen -= len;
                    self.Counter += len;
                    if ((self.Counter as usize) == (::std::mem::size_of::<anon_0>())) {
                        {
                            let mut __tmp_2 =
                                { ((&mut self.BlockHeader as *mut anon_0) as *mut ::libc::c_void) };
                            let mut __tmp_3 = { (self.Buffer as *const ::libc::c_void) };
                            if ::std::mem::size_of::<anon_0>() != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_3,
                                    __tmp_2,
                                    ::std::mem::size_of::<anon_0>(),
                                )
                            }
                            __tmp_2
                        };
                        self.Counter = 0;
                    }
                }
                if ((slen) > (0)) {
                    let len: i32 =
                        if ((slen) < ((self.BlockHeader.CompCount as i32) - (self.Counter))) {
                            slen
                        } else {
                            ((self.BlockHeader.CompCount as i32) - (self.Counter))
                        };
                    {
                        let mut __tmp_4 = {
                            ((&mut (*self.Buffer.offset((self.Counter) as isize))
                                as *mut libc::c_char)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_5 = { (len as usize) };
                        if __tmp_5 != 0 {
                            ::std::ptr::copy_nonoverlapping(source, __tmp_4, __tmp_5)
                        }
                        __tmp_4
                    };
                    slen -= len;
                    source = ((source as *mut libc::c_char).offset((len) as isize)
                        as *const ::libc::c_void);
                    self.Counter += len;
                    if ((self.Counter) == (self.BlockHeader.CompCount as i32)) {
                        (unsafe {
                            let _source: *const ::libc::c_void =
                                (self.Buffer as *const ::libc::c_void);
                            let _dest: *mut ::libc::c_void = (self.Buffer2 as *mut ::libc::c_void);
                            LCW_Uncomp_2(_source, _dest, 0_u32)
                        });
                        total += (unsafe {
                            let _source: *const ::libc::c_void =
                                (self.Buffer2 as *const ::libc::c_void);
                            let _slen: i32 = (self.BlockHeader.UncompCount as i32);
                            self.Put(_source, _slen)
                        });
                        self.Counter = 0;
                        self.BlockHeader.CompCount = 65535_u16;
                    }
                }
            }
        } else {
            if ((self.Counter) > (0)) {
                let tocopy: i32 = if ((slen) < ((self.BlockSize) - (self.Counter))) {
                    slen
                } else {
                    ((self.BlockSize) - (self.Counter))
                };
                {
                    let mut __tmp_6 = {
                        ((&mut (*self.Buffer.offset((self.Counter) as isize)) as *mut libc::c_char)
                            as *mut ::libc::c_void)
                    };
                    let mut __tmp_7 = { (tocopy as usize) };
                    if __tmp_7 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_6, __tmp_7)
                    }
                    __tmp_6
                };
                source = ((source as *mut libc::c_char).offset((tocopy) as isize)
                    as *const ::libc::c_void);
                slen -= tocopy;
                self.Counter += tocopy;
                if ((self.Counter) == (self.BlockSize)) {
                    let len: i32 = (unsafe {
                        let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                        let _dest: *mut ::libc::c_void = (self.Buffer2 as *mut ::libc::c_void);
                        let _length: i32 = self.BlockSize;
                        LCW_Comp_1(_source, _dest, _length)
                    });
                    self.BlockHeader.CompCount = (len as u16);
                    self.BlockHeader.UncompCount = (self.BlockSize as u16);
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                        let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                        self.Put(_source, _slen)
                    });
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            (self.Buffer2 as *const ::libc::c_void);
                        self.Put(_source, len)
                    });
                    self.Counter = 0;
                }
            }
            'loop_: while ((slen) >= (self.BlockSize)) {
                let len: i32 = (unsafe {
                    let _dest: *mut ::libc::c_void = (self.Buffer2 as *mut ::libc::c_void);
                    let _length: i32 = self.BlockSize;
                    LCW_Comp_1(source, _dest, _length)
                });
                source = ((source as *mut libc::c_char).offset((self.BlockSize) as isize)
                    as *const ::libc::c_void);
                slen -= self.BlockSize;
                self.BlockHeader.CompCount = (len as u16);
                self.BlockHeader.UncompCount = (self.BlockSize as u16);
                total += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Put(_source, _slen)
                });
                total += (unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer2 as *const ::libc::c_void);
                    self.Put(_source, len)
                });
            }
            if ((slen) > (0)) {
                {
                    let mut __tmp_8 = { (self.Buffer as *mut ::libc::c_void) };
                    let mut __tmp_9 = { (slen as usize) };
                    if __tmp_9 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_8, __tmp_9)
                    }
                    __tmp_8
                };
                self.Counter = slen;
            }
        }
        return (total);
    }
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { self.Put(source, slen) });
        }
        assert!(!((self.Buffer).is_null()));
        let total: i32 = 0;
        if ((self.Control as i32) == (LCWPipe_CompControl_DECOMPRESS as i32)) {
            'loop_: while ((slen) > (0)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    let len: i32 =
                        if ((slen) < ((::std::mem::size_of::<anon_0>() as i32) - (self.Counter))) {
                            slen
                        } else {
                            ((::std::mem::size_of::<anon_0>() as i32) - (self.Counter))
                        };
                    {
                        let mut __tmp_10 = {
                            ((&mut (*self.Buffer.offset((self.Counter) as isize))
                                as *mut libc::c_char)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_11 = { (len as usize) };
                        if __tmp_11 != 0 {
                            ::std::ptr::copy_nonoverlapping(source, __tmp_10, __tmp_11)
                        }
                        __tmp_10
                    };
                    source = ((source as *mut libc::c_char).offset((len) as isize)
                        as *const ::libc::c_void);
                    slen -= len;
                    self.Counter += len;
                    if ((self.Counter as usize) == (::std::mem::size_of::<anon_0>())) {
                        {
                            let mut __tmp_12 =
                                { ((&mut self.BlockHeader as *mut anon_0) as *mut ::libc::c_void) };
                            let mut __tmp_13 = { (self.Buffer as *const ::libc::c_void) };
                            if ::std::mem::size_of::<anon_0>() != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_13,
                                    __tmp_12,
                                    ::std::mem::size_of::<anon_0>(),
                                )
                            }
                            __tmp_12
                        };
                        self.Counter = 0;
                    }
                }
                if ((slen) > (0)) {
                    let len: i32 =
                        if ((slen) < ((self.BlockHeader.CompCount as i32) - (self.Counter))) {
                            slen
                        } else {
                            ((self.BlockHeader.CompCount as i32) - (self.Counter))
                        };
                    {
                        let mut __tmp_14 = {
                            ((&mut (*self.Buffer.offset((self.Counter) as isize))
                                as *mut libc::c_char)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_15 = { (len as usize) };
                        if __tmp_15 != 0 {
                            ::std::ptr::copy_nonoverlapping(source, __tmp_14, __tmp_15)
                        }
                        __tmp_14
                    };
                    slen -= len;
                    source = ((source as *mut libc::c_char).offset((len) as isize)
                        as *const ::libc::c_void);
                    self.Counter += len;
                    if ((self.Counter) == (self.BlockHeader.CompCount as i32)) {
                        (unsafe {
                            let _source: *const ::libc::c_void =
                                (self.Buffer as *const ::libc::c_void);
                            let _dest: *mut ::libc::c_void = (self.Buffer2 as *mut ::libc::c_void);
                            LCW_Uncomp_2(_source, _dest, 0_u32)
                        });
                        total += (unsafe {
                            let _source: *const ::libc::c_void =
                                (self.Buffer2 as *const ::libc::c_void);
                            let _slen: i32 = (self.BlockHeader.UncompCount as i32);
                            self.Put(_source, _slen)
                        });
                        self.Counter = 0;
                        self.BlockHeader.CompCount = 65535_u16;
                    }
                }
            }
        } else {
            if ((self.Counter) > (0)) {
                let tocopy: i32 = if ((slen) < ((self.BlockSize) - (self.Counter))) {
                    slen
                } else {
                    ((self.BlockSize) - (self.Counter))
                };
                {
                    let mut __tmp_16 = {
                        ((&mut (*self.Buffer.offset((self.Counter) as isize)) as *mut libc::c_char)
                            as *mut ::libc::c_void)
                    };
                    let mut __tmp_17 = { (tocopy as usize) };
                    if __tmp_17 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_16, __tmp_17)
                    }
                    __tmp_16
                };
                source = ((source as *mut libc::c_char).offset((tocopy) as isize)
                    as *const ::libc::c_void);
                slen -= tocopy;
                self.Counter += tocopy;
                if ((self.Counter) == (self.BlockSize)) {
                    let len: i32 = (unsafe {
                        let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                        let _dest: *mut ::libc::c_void = (self.Buffer2 as *mut ::libc::c_void);
                        let _length: i32 = self.BlockSize;
                        LCW_Comp_1(_source, _dest, _length)
                    });
                    self.BlockHeader.CompCount = (len as u16);
                    self.BlockHeader.UncompCount = (self.BlockSize as u16);
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                        let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                        self.Put(_source, _slen)
                    });
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            (self.Buffer2 as *const ::libc::c_void);
                        self.Put(_source, len)
                    });
                    self.Counter = 0;
                }
            }
            'loop_: while ((slen) >= (self.BlockSize)) {
                let len: i32 = (unsafe {
                    let _dest: *mut ::libc::c_void = (self.Buffer2 as *mut ::libc::c_void);
                    let _length: i32 = self.BlockSize;
                    LCW_Comp_1(source, _dest, _length)
                });
                source = ((source as *mut libc::c_char).offset((self.BlockSize) as isize)
                    as *const ::libc::c_void);
                slen -= self.BlockSize;
                self.BlockHeader.CompCount = (len as u16);
                self.BlockHeader.UncompCount = (self.BlockSize as u16);
                total += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Put(_source, _slen)
                });
                total += (unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer2 as *const ::libc::c_void);
                    self.Put(_source, len)
                });
            }
            if ((slen) > (0)) {
                {
                    let mut __tmp_18 = { (self.Buffer as *mut ::libc::c_void) };
                    let mut __tmp_19 = { (slen as usize) };
                    if __tmp_19 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_18, __tmp_19)
                    }
                    __tmp_18
                };
                self.Counter = slen;
            }
        }
        return (total);
    }
    unsafe fn Flush(&mut self) -> i32 {
        assert!(!((self.Buffer).is_null()));
        let total: i32 = 0;
        if ((self.Counter) > (0)) {
            if ((self.Control as i32) == (LCWPipe_CompControl_DECOMPRESS as i32)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    total += (unsafe {
                        let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                        let _slen: i32 = self.Counter;
                        self.Put(_source, _slen)
                    });
                    self.Counter = 0;
                }
                if ((self.Counter) > (0)) {
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                        let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                        self.Put(_source, _slen)
                    });
                    total += (unsafe {
                        let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                        let _slen: i32 = self.Counter;
                        self.Put(_source, _slen)
                    });
                    self.Counter = 0;
                    self.BlockHeader.CompCount = 65535_u16;
                }
            } else {
                let len: i32 = (unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                    let _dest: *mut ::libc::c_void = (self.Buffer2 as *mut ::libc::c_void);
                    let _length: i32 = self.Counter;
                    LCW_Comp_1(_source, _dest, _length)
                });
                self.BlockHeader.CompCount = (len as u16);
                self.BlockHeader.UncompCount = (self.Counter as u16);
                total += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Put(_source, _slen)
                });
                total += (unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer2 as *const ::libc::c_void);
                    self.Put(_source, len)
                });
                self.Counter = 0;
            }
        }
        total += (unsafe { self.Flush() });
        return (total);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
