use std::ffi::{c_char, c_void};
#[repr(C)]

pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
        /// Dispatch tag: which implementation actually backs this segment.
    pub Kind: StrawKind,
    /// A source straw's `SourceState`; null for every other segment.
    pub Source: *mut c_void,
}
impl Straw {
pub unsafe fn Get_From_4(this: *mut Self, pipe: *mut Straw) {
        (unsafe { (*this).Get_From_3((pipe)) });
    }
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
unsafe fn Get(&mut self, source: *mut c_void, mut slen: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { straw_dispatch_Get((self.ChainTo), source, slen) });
        }
        return (0);
    }}
pub type LCWStraw_CompControl = u32;
pub const LCWStraw_CompControl_COMPRESS: LCWStraw_CompControl = 0;
pub const LCWStraw_CompControl_DECOMPRESS: LCWStraw_CompControl = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct anon_0 {
    pub CompCount: u16,
    pub UncompCount: u16,
}
#[repr(C)]

pub struct LCWStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    /// Dispatch tag (base prefix): which implementation actually backs this segment.
    pub Kind: StrawKind,

    Control: LCWStraw_CompControl,
    Counter: i32,
    Buffer: *mut c_char,
    Buffer2: *mut c_char,
    BlockSize: i32,
    SafetyMargin: i32,
    BlockHeader: anon_0,
}
impl LCWStraw {    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Self) {
        let chain: &mut Straw = unsafe { &mut *this.cast::<Straw>() };
        let other: *mut Straw = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Straw>()
        };
        Straw::Get_From_3(chain, other)
    }
    pub unsafe fn get_from_base_shim(this: *mut Self, next: *mut Straw) {
        let chain: &mut Straw = unsafe { &mut *this.cast::<Straw>() };
        Straw::Get_From_3(chain, next)
    }
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, slen: i32) -> i32 {
        Self::Get(this, source, slen)
    }
    pub unsafe fn destroy_shim(this: &mut Self) {
        Self::__destruct(this)
    }
    unsafe fn __destruct(this: &mut Self) {
        // cpp2rust lowered `new char[n]` to a leaked `Vec<c_char>` whose pointer
        // was taken with `as_mut_ptr()` and then `mem::forget`ed. Reclaiming it
        // means rebuilding that Vec with the same length and capacity, which is
        // `BlockSize + SafetyMargin`.
        let n: usize = (((*this).BlockSize + (*this).SafetyMargin) as usize);
        if !((*this).Buffer).is_null() {
            drop(Vec::from_raw_parts((*this).Buffer, n, n));
            (*this).Buffer = std::ptr::null_mut();
        }
        if !((*this).Buffer2).is_null() {
            drop(Vec::from_raw_parts((*this).Buffer2, n, n));
            (*this).Buffer2 = std::ptr::null_mut();
        }
    }

pub unsafe fn construct(
        this: *mut Self,
        mut control: LCWStraw_CompControl,
        mut blocksize: i32,
    ) {
        (&raw mut (*this).Kind).write(StrawKind::LCWStraw);
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).Counter).write(0);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Buffer2).write(std::ptr::null_mut());
        (&raw mut (*this).BlockSize).write(blocksize);
        (&raw mut (*this).SafetyMargin).write(0_i32);
        (&raw mut (*this).BlockHeader).write(<anon_0>::default());
        (*this).SafetyMargin = ((((*this).BlockSize) / (128)) + (1));
        (*this).Buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((((*this).BlockSize) + ((*this).SafetyMargin)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        if ((control as i32) == (LCWStraw_CompControl_COMPRESS as i32)) {
            (*this).Buffer2 = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((((*this).BlockSize) + ((*this).SafetyMargin)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        }
    }
unsafe fn Get(&mut self, mut destbuf: *mut c_void, mut slen: i32) -> i32 {
        let chain: *mut Straw = unsafe { std::ptr::from_mut(self).cast::<Straw>() };
        
        assert!(!((self.Buffer).is_null()));
        let mut total: i32 = 0;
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
                            )) as *mut c_char)
                                as *const c_void)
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
                            )) as *mut c_char)
                                as *const c_void)
                        };
                        let mut __tmp_9 = { (len as usize) };
                        if __tmp_9 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_8, destbuf, __tmp_9)
                        }
                        destbuf
                    };
                }
                destbuf =
                    ((destbuf as *mut c_char).offset((len) as isize) as *mut c_void);
                slen -= len;
                self.Counter -= len;
                total += len;
            }
            if ((slen) == (0)) {
                break;
            }
            if ((self.Control as i32) == (LCWStraw_CompControl_DECOMPRESS as i32)) {
                let mut incount: i32 = (unsafe {
                    let _buffer: *mut c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *mut c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    Straw::Get(&mut *chain, _buffer, _slen)
                });
                if ((incount as usize) != (::std::mem::size_of::<anon_0>())) {
                    break;
                }
                let ptr: *mut c_void = ((&mut (*self.Buffer.offset(
                    (((self.BlockSize) + (self.SafetyMargin)) - (self.BlockHeader.CompCount as i32))
                        as isize,
                )) as *mut c_char)
                    as *mut c_void);
                incount = (unsafe {
                    let _slen: i32 = (self.BlockHeader.CompCount as i32);
                    Straw::Get(&mut *chain, ptr, _slen)
                });
                if ((incount) != (self.BlockHeader.CompCount as i32)) {
                    break;
                }
                (unsafe {
                    LCW_Uncomp_1(
                        (ptr).cast_const(),
                        (self.Buffer as *mut c_void),
                        0_u32,
                    )
                });
                self.Counter = (self.BlockHeader.UncompCount as i32);
            } else {
                self.BlockHeader.UncompCount = ((unsafe {
                    let _buffer: *mut c_void = (self.Buffer as *mut c_void);
                    let _slen: i32 = self.BlockSize;
                    Straw::Get(&mut *chain, _buffer, _slen)
                }) as u16);
                if ((self.BlockHeader.UncompCount as i32) == (0)) {
                    break;
                }
                self.BlockHeader.CompCount = ((unsafe {
                    let _source: *const c_void = (self.Buffer as *const c_void);
                    let _dest: *mut c_void = ((&mut (*self
                        .Buffer2
                        .offset((::std::mem::size_of::<anon_0>()) as isize))
                        as *mut c_char)
                        as *mut c_void);
                    let _length: i32 = (self.BlockHeader.UncompCount as i32);
                    LCW_Comp_2(_source, _dest, _length)
                }) as u16);
                {
                    let mut __tmp_10 = { (self.Buffer2 as *mut c_void) };
                    let mut __tmp_11 =
                        { ((&mut self.BlockHeader as *mut anon_0) as *const c_void) };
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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn LCW_Uncomp_1(
    mut source: *const c_void,
    mut dest: *mut c_void,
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
            'loop__2: while (count.postfix_dec() != 0) {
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
                    'loop__3: while (count.postfix_dec() != 0) {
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
                    'loop__4: while ((dest_ptr) < (copy_ptr)) {
                        (*dest_ptr.postfix_inc()) = data;
                    }
                    word_dest_ptr = (dest_ptr as *mut u32);
                    dest_ptr = (dest_ptr).wrapping_add(((count) & (4294967292_u32)) as usize);
                    'loop__5: while ((word_dest_ptr) < (dest_ptr as *mut u32)) {
                        (*word_dest_ptr) = word_data;
                        (*(word_dest_ptr.offset((1) as isize))) = word_data;
                        word_dest_ptr = (word_dest_ptr).wrapping_add((2 as i32) as usize);
                    }
                    copy_ptr = dest_ptr.offset(((count) & (3_u32)) as isize);
                    'loop__6: while ((dest_ptr) < (copy_ptr)) {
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
                        'loop__7: while (count.postfix_dec() != 0) {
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
                        'loop__8: while (count.postfix_dec() != 0) {
                            (*dest_ptr.postfix_inc()) = (*copy_ptr.postfix_inc());
                        }
                    }
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}

/// Which implementation a Straw segment actually runs. Generated from
/// the derived types present in this closure; variant 0 is the base,
/// which is what a zero-initialised segment gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum StrawKind {
    Straw = 0,
    LCWStraw = 1,
    Source = 2,
}
impl Default for StrawKind {
    fn default() -> Self {
        StrawKind::Straw
    }
}

/// Virtual dispatch for `Straw::Get` through the chain.
/// Generated -- do not edit by hand.
#[allow(unused_variables)]
pub unsafe fn straw_dispatch_Get(p: *mut Straw, source: *mut c_void, length: i32) -> i32 {
    unsafe {
        match (*p).Kind {
            StrawKind::Straw => Straw::Get(&mut *(p as *mut Straw), source, length),
            StrawKind::LCWStraw => LCWStraw::Get_shim(&mut *(p as *mut LCWStraw), source, length),
            StrawKind::Source => crate::source_get(p, source, length),
        }
    }
}

pub use crate::lcw_comp::LCW_Comp_Port as LCW_Comp_2;

pub unsafe fn __cpp2rust_init_globals() {}

