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
pub type LCWStraw_CompControl = u32;
pub const LCWStraw_CompControl_COMPRESS: LCWStraw_CompControl = 0;
pub const LCWStraw_CompControl_DECOMPRESS: LCWStraw_CompControl = 1;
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
pub struct LCWStraw {
    Control: LCWStraw_CompControl,
    Counter: i32,
    Buffer: *mut libc::c_char,
    Buffer2: *mut libc::c_char,
    BlockSize: i32,
    SafetyMargin: i32,
    BlockHeader: anon_0,
}
impl LCWStraw {
    pub unsafe fn construct(
        this: *mut Self,
        mut control: LCWStraw_CompControl,
        mut blocksize: i32,
    ) {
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
        if ((control as i32) == (LCWStraw_CompControl_COMPRESS as i32)) {
            (*this).Buffer2 = Box::leak(
                (0..((((*this).BlockSize) + ((*this).SafetyMargin)) as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            );
        }
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl LCWStraw {}
impl DestructibleUnsafe for LCWStraw {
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
pub unsafe fn LCW_Uncomp_1(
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
impl CopyAssignableUnsafe for LCWStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("LCWStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Straw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Straw::copy_assign is never defined")
    }
}
unsafe impl Straw for LCWStraw {
    unsafe fn Get(&mut self, destbuf: *mut ::libc::c_void, slen: i32) -> i32 {
        assert!(!((self.Buffer).is_null()));
        let total: i32 = 0;
        if ((destbuf).is_null()) || ((slen) < (1)) {
            return (0);
        }
        'loop_: while ((slen) > (0)) {
            if (self.Counter != 0) {
                let len: i32 = if ((slen) < (self.Counter)) {
                    slen
                } else {
                    self.Counter
                };
                if ((self.Control as i32) == (LCWStraw_CompControl_DECOMPRESS as i32)) {
                    {
                        let mut __tmp_0 = {
                            ((&mut (*self.Buffer.offset(
                                ((self.BlockHeader.UncompCount as i32) - (self.Counter)) as isize,
                            )) as *mut libc::c_char)
                                as *const ::libc::c_void)
                        };
                        let mut __tmp_1 = { (len as usize) };
                        if __tmp_1 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_0, destbuf, __tmp_1)
                        }
                        destbuf
                    };
                } else {
                    {
                        let mut __tmp_2 = {
                            ((&mut (*self.Buffer2.offset(
                                (((self.BlockHeader.CompCount as usize)
                                    .wrapping_add((::std::mem::size_of::<anon_0>() as usize)))
                                .wrapping_sub((self.Counter as usize)))
                                    as isize,
                            )) as *mut libc::c_char)
                                as *const ::libc::c_void)
                        };
                        let mut __tmp_3 = { (len as usize) };
                        if __tmp_3 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_2, destbuf, __tmp_3)
                        }
                        destbuf
                    };
                }
                destbuf =
                    ((destbuf as *mut libc::c_char).offset((len) as isize) as *mut ::libc::c_void);
                slen -= len;
                self.Counter -= len;
                total += len;
            }
            if ((slen) == (0)) {
                break;
            }
            if ((self.Control as i32) == (LCWStraw_CompControl_DECOMPRESS as i32)) {
                let incount: i32 = (unsafe {
                    let _buffer: *mut ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *mut ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Get(_buffer, _slen)
                });
                if ((incount as usize) != (::std::mem::size_of::<anon_0>())) {
                    break;
                }
                let ptr: *mut ::libc::c_void = ((&mut (*self.Buffer.offset(
                    (((self.BlockSize) + (self.SafetyMargin)) - (self.BlockHeader.CompCount as i32))
                        as isize,
                )) as *mut libc::c_char)
                    as *mut ::libc::c_void);
                incount = (unsafe {
                    let _slen: i32 = (self.BlockHeader.CompCount as i32);
                    self.Get(ptr, _slen)
                });
                if ((incount) != (self.BlockHeader.CompCount as i32)) {
                    break;
                }
                (unsafe {
                    LCW_Uncomp_1(
                        (ptr).cast_const(),
                        (self.Buffer as *mut ::libc::c_void),
                        0_u32,
                    )
                });
                self.Counter = (self.BlockHeader.UncompCount as i32);
            } else {
                self.BlockHeader.UncompCount = ((unsafe {
                    let _buffer: *mut ::libc::c_void = (self.Buffer as *mut ::libc::c_void);
                    let _slen: i32 = self.BlockSize;
                    self.Get(_buffer, _slen)
                }) as u16);
                if ((self.BlockHeader.UncompCount as i32) == (0)) {
                    break;
                }
                self.BlockHeader.CompCount = ((unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                    let _dest: *mut ::libc::c_void = ((&mut (*self
                        .Buffer2
                        .offset((::std::mem::size_of::<anon_0>()) as isize))
                        as *mut libc::c_char)
                        as *mut ::libc::c_void);
                    let _length: i32 = (self.BlockHeader.UncompCount as i32);
                    LCW_Comp_2(_source, _dest, _length)
                }) as u16);
                {
                    let mut __tmp_4 = { (self.Buffer2 as *mut ::libc::c_void) };
                    let mut __tmp_5 =
                        { ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void) };
                    if ::std::mem::size_of::<anon_0>() != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            __tmp_5,
                            __tmp_4,
                            ::std::mem::size_of::<anon_0>(),
                        )
                    }
                    __tmp_4
                };
                self.Counter = (((self.BlockHeader.CompCount as usize)
                    .wrapping_add((::std::mem::size_of::<anon_0>() as usize)))
                    as i32);
            }
        }
        return (total);
    }
    unsafe fn Get(&mut self, destbuf: *mut ::libc::c_void, slen: i32) -> i32 {
        assert!(!((self.Buffer).is_null()));
        let total: i32 = 0;
        if ((destbuf).is_null()) || ((slen) < (1)) {
            return (0);
        }
        'loop_: while ((slen) > (0)) {
            if (self.Counter != 0) {
                let len: i32 = if ((slen) < (self.Counter)) {
                    slen
                } else {
                    self.Counter
                };
                if ((self.Control as i32) == (LCWStraw_CompControl_DECOMPRESS as i32)) {
                    {
                        let mut __tmp_6 = {
                            ((&mut (*self.Buffer.offset(
                                ((self.BlockHeader.UncompCount as i32) - (self.Counter)) as isize,
                            )) as *mut libc::c_char)
                                as *const ::libc::c_void)
                        };
                        let mut __tmp_7 = { (len as usize) };
                        if __tmp_7 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_6, destbuf, __tmp_7)
                        }
                        destbuf
                    };
                } else {
                    {
                        let mut __tmp_8 = {
                            ((&mut (*self.Buffer2.offset(
                                (((self.BlockHeader.CompCount as usize)
                                    .wrapping_add((::std::mem::size_of::<anon_0>() as usize)))
                                .wrapping_sub((self.Counter as usize)))
                                    as isize,
                            )) as *mut libc::c_char)
                                as *const ::libc::c_void)
                        };
                        let mut __tmp_9 = { (len as usize) };
                        if __tmp_9 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_8, destbuf, __tmp_9)
                        }
                        destbuf
                    };
                }
                destbuf =
                    ((destbuf as *mut libc::c_char).offset((len) as isize) as *mut ::libc::c_void);
                slen -= len;
                self.Counter -= len;
                total += len;
            }
            if ((slen) == (0)) {
                break;
            }
            if ((self.Control as i32) == (LCWStraw_CompControl_DECOMPRESS as i32)) {
                let incount: i32 = (unsafe {
                    let _buffer: *mut ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *mut ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Get(_buffer, _slen)
                });
                if ((incount as usize) != (::std::mem::size_of::<anon_0>())) {
                    break;
                }
                let ptr: *mut ::libc::c_void = ((&mut (*self.Buffer.offset(
                    (((self.BlockSize) + (self.SafetyMargin)) - (self.BlockHeader.CompCount as i32))
                        as isize,
                )) as *mut libc::c_char)
                    as *mut ::libc::c_void);
                incount = (unsafe {
                    let _slen: i32 = (self.BlockHeader.CompCount as i32);
                    self.Get(ptr, _slen)
                });
                if ((incount) != (self.BlockHeader.CompCount as i32)) {
                    break;
                }
                (unsafe {
                    LCW_Uncomp_1(
                        (ptr).cast_const(),
                        (self.Buffer as *mut ::libc::c_void),
                        0_u32,
                    )
                });
                self.Counter = (self.BlockHeader.UncompCount as i32);
            } else {
                self.BlockHeader.UncompCount = ((unsafe {
                    let _buffer: *mut ::libc::c_void = (self.Buffer as *mut ::libc::c_void);
                    let _slen: i32 = self.BlockSize;
                    self.Get(_buffer, _slen)
                }) as u16);
                if ((self.BlockHeader.UncompCount as i32) == (0)) {
                    break;
                }
                self.BlockHeader.CompCount = ((unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                    let _dest: *mut ::libc::c_void = ((&mut (*self
                        .Buffer2
                        .offset((::std::mem::size_of::<anon_0>()) as isize))
                        as *mut libc::c_char)
                        as *mut ::libc::c_void);
                    let _length: i32 = (self.BlockHeader.UncompCount as i32);
                    LCW_Comp_2(_source, _dest, _length)
                }) as u16);
                {
                    let mut __tmp_10 = { (self.Buffer2 as *mut ::libc::c_void) };
                    let mut __tmp_11 =
                        { ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void) };
                    if ::std::mem::size_of::<anon_0>() != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            __tmp_11,
                            __tmp_10,
                            ::std::mem::size_of::<anon_0>(),
                        )
                    }
                    __tmp_10
                };
                self.Counter = (((self.BlockHeader.CompCount as usize)
                    .wrapping_add((::std::mem::size_of::<anon_0>() as usize)))
                    as i32);
            }
        }
        return (total);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
