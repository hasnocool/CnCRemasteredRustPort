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
pub type LZOPipe_CompControl = u32;
pub const LZOPipe_CompControl_COMPRESS: LZOPipe_CompControl = 0;
pub const LZOPipe_CompControl_DECOMPRESS: LZOPipe_CompControl = 1;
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
pub struct LZOPipe {
    Control: LZOPipe_CompControl,
    Counter: i32,
    Buffer: *mut libc::c_char,
    Buffer2: *mut libc::c_char,
    BlockSize: i32,
    SafetyMargin: i32,
    BlockHeader: anon_0,
}
impl LZOPipe {
    pub unsafe fn construct(this: *mut Self, mut control: LZOPipe_CompControl, mut blocksize: i32) {
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).Counter).write(0);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Buffer2).write(std::ptr::null_mut());
        (&raw mut (*this).BlockSize).write(blocksize);
        (&raw mut (*this).SafetyMargin).write(0_i32);
        (&raw mut (*this).BlockHeader).write(<anon_0>::default());
        (*this).SafetyMargin = (*this).BlockSize;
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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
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
impl LZOPipe {}
impl DestructibleUnsafe for LZOPipe {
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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn do_compress_3(
    mut in_: *const u8,
    mut in_len: u32,
    mut out: *mut u8,
    mut out_len: *mut u32,
    mut wrkmem: *mut ::libc::c_void,
) -> i32 {
    let mut ip: *const u8 = std::ptr::null();
    let mut dv: u32 = 0_u32;
    let mut op: *mut u8 = std::ptr::null_mut();
    let in_end: *const u8 = in_.offset((in_len) as isize);
    let ip_end: *const u8 = in_
        .offset((in_len) as isize)
        .offset(-((9) as isize))
        .offset(-((4) as isize));
    let mut ii: *const u8 = std::ptr::null();
    let dict: *mut *const u8 = (wrkmem as *mut *const u8);
    let mut m_pos: *const u8 = std::ptr::null();
    let mut m_len: u32 = 0_u32;
    let mut m_off: isize = 0_isize;
    let mut lit: u32 = 0_u32;
    let mut state: i32 = (anon_4_S_HEAD as i32);
    op = out;
    ip = in_;
    ii = ip;
    dv = ((((((*(ip).offset((2) as isize)) as u32) << (5))
        ^ ((*(ip).offset((1) as isize)) as u32))
        << (5))
        ^ ((*(ip).offset((0) as isize)) as u32));
    (*dict.offset(
        (((((40799_u32 as u32).wrapping_mul((dv))) >> (5)) & (16383_u32)) << (0)) as isize,
    )) = (ip);
    ip.postfix_inc();
    dv ^= ((*ip.offset((-1_i32) as isize)) as u32);
    dv = (((dv) >> (5)) ^ (((*ip.offset((2) as isize)) as u32) << ((2) * (5))));
    (*dict.offset(
        (((((40799_u32 as u32).wrapping_mul((dv))) >> (5)) & (16383_u32)) << (0)) as isize,
    )) = (ip);
    ip.postfix_inc();
    dv ^= ((*ip.offset((-1_i32) as isize)) as u32);
    dv = (((dv) >> (5)) ^ (((*ip.offset((2) as isize)) as u32) << ((2) * (5))));
    (*dict.offset(
        (((((40799_u32 as u32).wrapping_mul((dv))) >> (5)) & (16383_u32)) << (0)) as isize,
    )) = (ip);
    ip.postfix_inc();
    dv ^= ((*ip.offset((-1_i32) as isize)) as u32);
    dv = (((dv) >> (5)) ^ (((*ip.offset((2) as isize)) as u32) << ((2) * (5))));
    (*dict.offset(
        (((((40799_u32 as u32).wrapping_mul((dv))) >> (5)) & (16383_u32)) << (0)) as isize,
    )) = (ip);
    ip.postfix_inc();
    'loop_: while ((state) != (anon_4_S_DONE as i32)) {
        'switch: {
            match { state } {
                __v if __v == (anon_4_S_HEAD as i32) => {
                    let mut dindex: u32 =
                        (((((40799_u32 as u32).wrapping_mul((dv))) >> (5)) & (16383_u32)) << (0));
                    m_pos = (*dict.offset((dindex) as isize));
                    (*dict.offset((dindex) as isize)) = (ip);
                    if ((((m_pos) < (in_))
                        || (({
                            m_off = (((ip as usize - m_pos as usize) / ::std::mem::size_of::<u8>())
                                as i64 as isize);
                            m_off
                        }) <= (0_isize)))
                        || ((m_off) > (49151_isize)))
                    {
                    } else if (((*m_pos.offset((0) as isize)) as i32)
                        != ((*ip.offset((0) as isize)) as i32))
                        || (((*m_pos.offset((1) as isize)) as i32)
                            != ((*ip.offset((1) as isize)) as i32))
                    {
                    } else {
                        if (((*m_pos.offset((2) as isize)) as i32)
                            == ((*ip.offset((2) as isize)) as i32))
                        {
                            lit = ((((ip as usize - ii as usize) / ::std::mem::size_of::<u8>())
                                as i64) as u32);
                            m_pos = (m_pos).wrapping_add((3 as i32) as usize);
                            if ((m_off) <= (2048_isize)) {
                                state = (anon_4_S_MATCH as i32);
                                break 'switch;
                            }
                            if ((lit) == (3_u32)) {
                                assert!(((op.offset(-((2) as isize))) > (out)));
                                (*op.offset((-2_i32) as isize)) = (((*op.offset((-2_i32) as isize))
                                    as i32)
                                    | (((3) as u8) as i32))
                                    as u8;
                                (*op.postfix_inc()) = (*ii.postfix_inc());
                                (*op.postfix_inc()) = (*ii.postfix_inc());
                                (*op.postfix_inc()) = (*ii.postfix_inc());
                                state = (anon_4_S_CODE_MATCH as i32);
                                break 'switch;
                            }
                            if (((*m_pos) as i32) == ((*ip.offset((3) as isize)) as i32)) {
                                state = (anon_4_S_MATCH as i32);
                                break 'switch;
                            }
                        } else {
                        }
                    }
                    ip.prefix_inc();
                    if ((ip) >= (ip_end)) {
                        state = (anon_4_S_DONE as i32);
                        break 'switch;
                    }
                    dv ^= ((*ip.offset((-1_i32) as isize)) as u32);
                    dv = (((dv) >> (5)) ^ (((*ip.offset((2) as isize)) as u32) << ((2) * (5))));
                    break 'switch;
                }
                __v if __v == (anon_4_S_MATCH as i32) => {
                    if ((lit) > (0_u32)) {
                        let mut t: u32 = lit;
                        if ((t) <= (3_u32)) {
                            assert!(((op.offset(-((2) as isize))) > (out)));
                            (*op.offset((-2_i32) as isize)) =
                                (((*op.offset((-2_i32) as isize)) as i32) | (((t) as u8) as i32))
                                    as u8;
                        } else {
                            if ((t) <= (18_u32)) {
                                (*op.postfix_inc()) = (((t).wrapping_sub(3_u32)) as u8);
                            } else {
                                let mut tt: u32 = (t).wrapping_sub(18_u32);
                                (*op.postfix_inc()) = 0_u8;
                                'loop_: while ((tt) > (255_u32)) {
                                    tt = (tt).wrapping_sub(255_u32);
                                    (*op.postfix_inc()) = 0_u8;
                                }
                                assert!(((tt) > (0_u32)));
                                (*op.postfix_inc()) = ((tt) as u8);
                            }
                        }
                        let mut __do_while = true;
                        'loop_: while __do_while || ((*t.prefix_dec()) > (0_u32)) {
                            __do_while = false;
                            (*op.postfix_inc()) = (*ii.postfix_inc());
                        }
                    }
                    state = (anon_4_S_CODE_MATCH as i32);
                    break 'switch;
                }
                __v if __v == (anon_4_S_CODE_MATCH as i32) => {
                    assert!(((ii) == (ip)));
                    ip = (ip).wrapping_add((3 as i32) as usize);
                    if (((((((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32))
                        || (((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32)))
                        || (((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32)))
                        || (((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32)))
                        || (((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32)))
                        || (((*m_pos.postfix_inc()) as i32) != ((*ip.postfix_inc()) as i32))
                    {
                        ip.prefix_dec();
                        m_len = ((((ip as usize - ii as usize) / ::std::mem::size_of::<u8>())
                            as i64) as u32);
                        assert!(((m_len) >= (3_u32)));
                        assert!(((m_len) <= (8_u32)));
                        if ((m_off) <= (2048_isize)) {
                            m_off -= 1_isize;
                            (*op.postfix_inc()) = ((((((m_len).wrapping_sub(1_u32)) << (5))
                                as isize)
                                | (((m_off) & (7_isize)) << (2)))
                                as u8);
                            (*op.postfix_inc()) = (((m_off) >> (3)) as u8);
                            state = (anon_4_S_TAIL as i32);
                        } else {
                            if ((m_off) <= (16384_isize)) {
                                m_off -= 1_isize;
                                (*op.postfix_inc()) =
                                    (((32_u32) | ((m_len).wrapping_sub(2_u32))) as u8);
                                state = (anon_4_S_M3_M4_OFFSET as i32);
                            } else {
                                m_off -= 16384_isize;
                                assert!(((m_off) > (0_isize)));
                                assert!(((m_off) <= (32767_isize)));
                                (*op.postfix_inc()) = ((((16_isize)
                                    | (((m_off) & (16384_isize)) >> (11)))
                                    | (((m_len).wrapping_sub(2_u32)) as isize))
                                    as u8);
                                state = (anon_4_S_M3_M4_OFFSET as i32);
                            }
                        }
                    } else {
                        let mut end: *const u8 = std::ptr::null();
                        end = in_end;
                        'loop_: while ((ip) < (end)) && (((*m_pos) as i32) == ((*ip) as i32)) {
                            m_pos.postfix_inc();
                            ip.postfix_inc();
                        }
                        m_len = ((((ip as usize - ii as usize) / ::std::mem::size_of::<u8>())
                            as i64) as u32);
                        assert!(((m_len) >= (3_u32)));
                        if ((m_off) <= (16384_isize)) {
                            m_off -= 1_isize;
                            if ((m_len) <= (33_u32)) {
                                (*op.postfix_inc()) =
                                    (((32_u32) | ((m_len).wrapping_sub(2_u32))) as u8);
                                state = (anon_4_S_M3_M4_OFFSET as i32);
                            } else {
                                m_len = (m_len).wrapping_sub(33_u32);
                                (*op.postfix_inc()) = (((32) | (0)) as u8);
                                state = (anon_4_S_M3_M4_LEN as i32);
                            }
                        } else {
                            m_off -= 16384_isize;
                            assert!(((m_off) > (0_isize)));
                            assert!(((m_off) <= (32767_isize)));
                            if ((m_len) <= (9_u32)) {
                                (*op.postfix_inc()) = ((((16_isize)
                                    | (((m_off) & (16384_isize)) >> (11)))
                                    | (((m_len).wrapping_sub(2_u32)) as isize))
                                    as u8);
                                state = (anon_4_S_M3_M4_OFFSET as i32);
                            } else {
                                m_len = (m_len).wrapping_sub(9_u32);
                                (*op.postfix_inc()) =
                                    (((16_isize) | (((m_off) & (16384_isize)) >> (11))) as u8);
                                state = (anon_4_S_M3_M4_LEN as i32);
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (anon_4_S_M3_M4_LEN as i32) => {
                    'loop_: while ((m_len) > (255_u32)) {
                        m_len = (m_len).wrapping_sub(255_u32);
                        (*op.postfix_inc()) = 0_u8;
                    }
                    assert!(((m_len) > (0_u32)));
                    (*op.postfix_inc()) = ((m_len) as u8);
                    state = (anon_4_S_M3_M4_OFFSET as i32);
                    break 'switch;
                }
                __v if __v == (anon_4_S_M3_M4_OFFSET as i32) => {
                    (*op.postfix_inc()) = ((((m_off) & (63_isize)) << (2)) as u8);
                    (*op.postfix_inc()) = (((m_off) >> (6)) as u8);
                    state = (anon_4_S_TAIL as i32);
                    break 'switch;
                }
                __v if __v == (anon_4_S_TAIL as i32) => {
                    ii = ip;
                    if ((ip) >= (ip_end)) {
                        state = (anon_4_S_DONE as i32);
                        break 'switch;
                    }
                    dv = ((((((*(ip).offset((2) as isize)) as u32) << (5))
                        ^ ((*(ip).offset((1) as isize)) as u32))
                        << (5))
                        ^ ((*(ip).offset((0) as isize)) as u32));
                    state = (anon_4_S_HEAD as i32);
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    if ((((in_end as usize - ii as usize) / ::std::mem::size_of::<u8>()) as i64) > (0_i64)) {
        let mut t: u32 =
            ((((in_end as usize - ii as usize) / ::std::mem::size_of::<u8>()) as i64) as u32);
        if ((op) == (out)) && ((t) <= (238_u32)) {
            (*op.postfix_inc()) = (((17_u32).wrapping_add(t)) as u8);
        } else {
            if ((t) <= (3_u32)) {
                (*op.offset((-2_i32) as isize)) =
                    (((*op.offset((-2_i32) as isize)) as i32) | (((t) as u8) as i32)) as u8;
            } else {
                if ((t) <= (18_u32)) {
                    (*op.postfix_inc()) = (((t).wrapping_sub(3_u32)) as u8);
                } else {
                    let mut tt: u32 = (t).wrapping_sub(18_u32);
                    (*op.postfix_inc()) = 0_u8;
                    'loop_: while ((tt) > (255_u32)) {
                        tt = (tt).wrapping_sub(255_u32);
                        (*op.postfix_inc()) = 0_u8;
                    }
                    assert!(((tt) > (0_u32)));
                    (*op.postfix_inc()) = ((tt) as u8);
                }
            }
        }
        let mut __do_while = true;
        'loop_: while __do_while || ((*t.prefix_dec()) > (0_u32)) {
            __do_while = false;
            (*op.postfix_inc()) = (*ii.postfix_inc());
        }
    }
    (*out_len) = ((((op as usize - out as usize) / ::std::mem::size_of::<u8>()) as i64) as u32);
    return 0;
}
pub type anon_4 = u32;
pub const anon_4_S_HEAD: anon_4 = 0;
pub const anon_4_S_MATCH: anon_4 = 1;
pub const anon_4_S_CODE_MATCH: anon_4 = 2;
pub const anon_4_S_M3_M4_LEN: anon_4 = 3;
pub const anon_4_S_M3_M4_OFFSET: anon_4 = 4;
pub const anon_4_S_TAIL: anon_4 = 5;
pub const anon_4_S_DONE: anon_4 = 6;
pub unsafe fn lzo1x_1_compress_1(
    mut in_: *const u8,
    mut in_len: u32,
    mut out: *mut u8,
    mut out_len: *mut u32,
    mut wrkmem: *mut ::libc::c_void,
) -> i32 {
    let mut op: *mut u8 = out;
    let mut r: i32 = 0;
    if ((in_len) <= (0_u32)) {
        (*out_len) = 0_u32;
    } else if ((in_len) <= (((9) + (4)) as u32)) {
        (*op.postfix_inc()) = (((17_u32).wrapping_add(in_len)) as u8);
        let mut __do_while = true;
        'loop_: while __do_while || ((*in_len.prefix_dec()) > (0_u32)) {
            __do_while = false;
            (*op.postfix_inc()) = (*in_.postfix_inc());
        }
        (*out_len) = ((((op as usize - out as usize) / ::std::mem::size_of::<u8>()) as i64) as u32);
    } else {
        r = (unsafe { do_compress_3(in_, in_len, out, out_len, wrkmem) });
    }
    if ((r) == (0)) {
        op = out.offset((*out_len) as isize);
        (*op.postfix_inc()) = (((16) | (1)) as u8);
        (*op.postfix_inc()) = 0_u8;
        (*op.postfix_inc()) = 0_u8;
        (*out_len) = (*out_len).wrapping_add(3_u32);
    }
    return r;
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn lzo1x_decompress_2(
    mut in_: *const u8,
    mut in_len: u32,
    mut out: *mut u8,
    mut out_len: *mut u32,
    mut _a4: *mut ::libc::c_void,
) -> i32 {
    let mut op: *mut u8 = std::ptr::null_mut();
    let mut ip: *const u8 = std::ptr::null();
    let mut t: u32 = 0_u32;
    let mut m_pos: *const u8 = std::ptr::null();
    let ip_end: *const u8 = in_.offset((in_len) as isize);
    let mut state: i32 = (anon_5_S_START as i32);
    (*out_len) = 0_u32;
    op = out;
    ip = in_;
    'loop_: while ((state) != (anon_5_S_EOF_FOUND as i32)) {
        'switch: {
            match { state } {
                __v if __v == (anon_5_S_START as i32) => {
                    if (((*ip) as i32) > (17)) {
                        t = ((((*ip.postfix_inc()) as i32) - (17)) as u32);
                        state = (anon_5_S_FIRST_LITERAL_RUN as i32);
                    } else {
                        state = (anon_5_S_OUTER_HEAD as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_5_S_OUTER_HEAD as i32) => {
                    {
                        t = ((*ip.postfix_inc()) as u32);
                        if ((t) >= (16_u32)) {
                            state = (anon_5_S_MATCH as i32);
                            break 'switch;
                        }
                        if ((t) == (0_u32)) {
                            t = 15_u32;
                            'loop_: while (((*ip) as i32) == (0)) {
                                {
                                    t = (t).wrapping_add(255_u32);
                                    ip.postfix_inc()
                                };
                            }
                            t = (t).wrapping_add(((*ip.postfix_inc()) as u32));
                        }
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                        state = (anon_5_S_FIRST_LITERAL_RUN as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_5_S_FIRST_LITERAL_RUN as i32) => {
                    let mut __do_while = true;
                    'loop_: while __do_while || ((*t.prefix_dec()) > (0_u32)) {
                        __do_while = false;
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                    }
                    t = ((*ip.postfix_inc()) as u32);
                    if ((t) >= (16_u32)) {
                        state = (anon_5_S_MATCH as i32);
                        break 'switch;
                    }
                    m_pos = (op.offset(-((1) as isize)).offset(-((2048) as isize))).cast_const();
                    m_pos = (m_pos).wrapping_sub(((t) >> (2)) as usize);
                    m_pos = (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (2)) as usize);
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    state = (anon_5_S_MATCH_DONE as i32);
                    break 'switch;
                }
                __v if __v == (anon_5_S_INNER_TEST as i32) => {
                    {
                        state = (anon_5_S_INNER_BODY as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_5_S_INNER_BODY as i32) => {
                    if ((t) < (16_u32)) {
                        m_pos = (op.offset(-((1) as isize))).cast_const();
                        m_pos = (m_pos).wrapping_sub(((t) >> (2)) as usize);
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (2)) as usize);
                        (*op.postfix_inc()) = (*m_pos.postfix_inc());
                        (*op.postfix_inc()) = (*m_pos.postfix_inc());
                        state = (anon_5_S_MATCH_DONE as i32);
                    } else {
                        state = (anon_5_S_MATCH as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_5_S_MATCH as i32) => {
                    if ((t) >= (64_u32)) {
                        m_pos = (op.offset(-((1) as isize))).cast_const();
                        m_pos = (m_pos).wrapping_sub((((t) >> (2)) & (7_u32)) as usize);
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (3)) as usize);
                        t = ((t) >> (5)).wrapping_sub(1_u32);
                    } else if ((t) >= (32_u32)) {
                        t &= 31_u32;
                        if ((t) == (0_u32)) {
                            t = 31_u32;
                            'loop_: while (((*ip) as i32) == (0)) {
                                {
                                    t = (t).wrapping_add(255_u32);
                                    ip.postfix_inc()
                                };
                            }
                            t = (t).wrapping_add(((*ip.postfix_inc()) as u32));
                        }
                        m_pos = (op.offset(-((1) as isize))).cast_const();
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) >> (2)) as usize);
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (6)) as usize);
                    } else {
                        m_pos = (op).cast_const();
                        m_pos = (m_pos).wrapping_sub((((t) & (8_u32)) << (11)) as usize);
                        t &= 7_u32;
                        if ((t) == (0_u32)) {
                            t = 7_u32;
                            'loop_: while (((*ip) as i32) == (0)) {
                                {
                                    t = (t).wrapping_add(255_u32);
                                    ip.postfix_inc()
                                };
                            }
                            t = (t).wrapping_add(((*ip.postfix_inc()) as u32));
                        }
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) >> (2)) as usize);
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (6)) as usize);
                        if ((m_pos) == ((op).cast_const())) {
                            state = (anon_5_S_EOF_FOUND as i32);
                            break 'switch;
                        }
                        m_pos = (m_pos).wrapping_sub((16384 as i32) as usize);
                    }
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    let mut __do_while = true;
                    'loop_: while __do_while || ((*t.prefix_dec()) > (0_u32)) {
                        __do_while = false;
                        (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    }
                    state = (anon_5_S_MATCH_DONE as i32);
                    break 'switch;
                }
                __v if __v == (anon_5_S_MATCH_DONE as i32) => {
                    t = ((((*ip.offset((-2_i32) as isize)) as i32) & (3)) as u32);
                    if ((t) == (0_u32)) {
                        state = (anon_5_S_OUTER_HEAD as i32);
                        break 'switch;
                    }
                    let mut __do_while = true;
                    'loop_: while __do_while || ((*t.prefix_dec()) > (0_u32)) {
                        __do_while = false;
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                    }
                    t = ((*ip.postfix_inc()) as u32);
                    state = (anon_5_S_INNER_TEST as i32);
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    assert!(((t) == (1_u32)));
    (*out_len) = ((((op as usize - out as usize) / ::std::mem::size_of::<u8>()) as i64) as u32);
    return (if ((ip) == (ip_end)) { 0 } else { (-1_i32) });
}
pub type anon_5 = u32;
pub const anon_5_S_START: anon_5 = 0;
pub const anon_5_S_OUTER_HEAD: anon_5 = 1;
pub const anon_5_S_FIRST_LITERAL_RUN: anon_5 = 2;
pub const anon_5_S_INNER_TEST: anon_5 = 3;
pub const anon_5_S_INNER_BODY: anon_5 = 4;
pub const anon_5_S_MATCH: anon_5 = 5;
pub const anon_5_S_MATCH_DONE: anon_5 = 6;
pub const anon_5_S_EOF_FOUND: anon_5 = 7;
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
impl CopyAssignableUnsafe for Buffer {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Buffer::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for Buffer {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("Buffer::copy_constructor is never defined")
    }
}
impl DestructibleUnsafe for Buffer {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("Buffer::destroy is never defined")
    }
}
impl CopyAssignableUnsafe for LZOPipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("LZOPipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Pipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Pipe::copy_assign is never defined")
    }
}
unsafe impl Pipe for LZOPipe {
    unsafe fn Flush(&mut self) -> i32 {
        assert!(!((self.Buffer).is_null()));
        let total: i32 = 0;
        if ((self.Counter) > (0)) {
            if ((self.Control as i32) == (LZOPipe_CompControl_DECOMPRESS as i32)) {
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
                let len: u32 = (::std::mem::size_of::<*mut libc::c_char>() as u32);
                let dictionary: *mut libc::c_char = Box::leak(
                    (0
                        ..((((16384_usize)
                            .wrapping_mul((::std::mem::size_of::<*mut u8>() as usize)))
                            as u32) as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                )
                .as_mut_ptr();
                (unsafe {
                    let _src: *const u8 = (self.Buffer as *mut u8).cast_const();
                    let _src_len: u32 = (self.Counter as u32);
                    let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                    lzo1x_1_compress_1(
                        _src,
                        _src_len,
                        _dst,
                        (&mut len as *mut u32),
                        (dictionary as *mut ::libc::c_void),
                    )
                });
                {
                    let __p = dictionary;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
                        )))
                    }
                };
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
                    self.Put(_source, (len as i32))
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
        if ((self.Control as i32) == (LZOPipe_CompControl_DECOMPRESS as i32)) {
            'loop_: while ((slen) > (0)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    let len: i32 = (if ((slen)
                        < ((::std::mem::size_of::<anon_0>() as i32) - (self.Counter)))
                    {
                        (slen as usize)
                    } else {
                        ((::std::mem::size_of::<anon_0>() as usize)
                            .wrapping_sub((self.Counter as usize)))
                    } as i32);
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
                        let length: u32 = (::std::mem::size_of::<*mut libc::c_char>() as u32);
                        (unsafe {
                            let _src: *const u8 = (self.Buffer as *mut u8).cast_const();
                            let _src_len: u32 = (self.BlockHeader.CompCount as u32);
                            let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                            lzo1x_decompress_2(
                                _src,
                                _src_len,
                                _dst,
                                (&mut length as *mut u32),
                                std::ptr::null_mut(),
                            )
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
                    let len: u32 = (::std::mem::size_of::<*mut libc::c_char>() as u32);
                    let dictionary: *mut libc::c_char = Box::leak(
                        (0..((((16384_usize)
                            .wrapping_mul((::std::mem::size_of::<*mut u8>() as usize)))
                            as u32) as usize))
                            .map(|_| (0 as libc::c_char))
                            .collect::<Box<[libc::c_char]>>(),
                    )
                    .as_mut_ptr();
                    (unsafe {
                        let _src: *const u8 = (self.Buffer as *mut u8).cast_const();
                        let _src_len: u32 = (self.BlockSize as u32);
                        let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                        lzo1x_1_compress_1(
                            _src,
                            _src_len,
                            _dst,
                            (&mut len as *mut u32),
                            (dictionary as *mut ::libc::c_void),
                        )
                    });
                    {
                        let __p = dictionary;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<libc::c_char>(),
                            )))
                        }
                    };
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
                        self.Put(_source, (len as i32))
                    });
                    self.Counter = 0;
                }
            }
            'loop_: while ((slen) >= (self.BlockSize)) {
                let len: u32 = (::std::mem::size_of::<*mut libc::c_char>() as u32);
                let dictionary: *mut libc::c_char = Box::leak(
                    (0
                        ..((((16384_usize)
                            .wrapping_mul((::std::mem::size_of::<*mut u8>() as usize)))
                            as u32) as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                )
                .as_mut_ptr();
                (unsafe {
                    let _src_len: u32 = (self.BlockSize as u32);
                    let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                    lzo1x_1_compress_1(
                        (source as *mut u8).cast_const(),
                        _src_len,
                        _dst,
                        (&mut len as *mut u32),
                        (dictionary as *mut ::libc::c_void),
                    )
                });
                {
                    let __p = dictionary;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
                        )))
                    }
                };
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
                    self.Put(_source, (len as i32))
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
        if ((self.Control as i32) == (LZOPipe_CompControl_DECOMPRESS as i32)) {
            'loop_: while ((slen) > (0)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    let len: i32 = (if ((slen)
                        < ((::std::mem::size_of::<anon_0>() as i32) - (self.Counter)))
                    {
                        (slen as usize)
                    } else {
                        ((::std::mem::size_of::<anon_0>() as usize)
                            .wrapping_sub((self.Counter as usize)))
                    } as i32);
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
                        let length: u32 = (::std::mem::size_of::<*mut libc::c_char>() as u32);
                        (unsafe {
                            let _src: *const u8 = (self.Buffer as *mut u8).cast_const();
                            let _src_len: u32 = (self.BlockHeader.CompCount as u32);
                            let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                            lzo1x_decompress_2(
                                _src,
                                _src_len,
                                _dst,
                                (&mut length as *mut u32),
                                std::ptr::null_mut(),
                            )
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
                    let len: u32 = (::std::mem::size_of::<*mut libc::c_char>() as u32);
                    let dictionary: *mut libc::c_char = Box::leak(
                        (0..((((16384_usize)
                            .wrapping_mul((::std::mem::size_of::<*mut u8>() as usize)))
                            as u32) as usize))
                            .map(|_| (0 as libc::c_char))
                            .collect::<Box<[libc::c_char]>>(),
                    )
                    .as_mut_ptr();
                    (unsafe {
                        let _src: *const u8 = (self.Buffer as *mut u8).cast_const();
                        let _src_len: u32 = (self.BlockSize as u32);
                        let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                        lzo1x_1_compress_1(
                            _src,
                            _src_len,
                            _dst,
                            (&mut len as *mut u32),
                            (dictionary as *mut ::libc::c_void),
                        )
                    });
                    {
                        let __p = dictionary;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<libc::c_char>(),
                            )))
                        }
                    };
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
                        self.Put(_source, (len as i32))
                    });
                    self.Counter = 0;
                }
            }
            'loop_: while ((slen) >= (self.BlockSize)) {
                let len: u32 = (::std::mem::size_of::<*mut libc::c_char>() as u32);
                let dictionary: *mut libc::c_char = Box::leak(
                    (0
                        ..((((16384_usize)
                            .wrapping_mul((::std::mem::size_of::<*mut u8>() as usize)))
                            as u32) as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                )
                .as_mut_ptr();
                (unsafe {
                    let _src_len: u32 = (self.BlockSize as u32);
                    let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                    lzo1x_1_compress_1(
                        (source as *mut u8).cast_const(),
                        _src_len,
                        _dst,
                        (&mut len as *mut u32),
                        (dictionary as *mut ::libc::c_void),
                    )
                });
                {
                    let __p = dictionary;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
                        )))
                    }
                };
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
                    self.Put(_source, (len as i32))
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
            if ((self.Control as i32) == (LZOPipe_CompControl_DECOMPRESS as i32)) {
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
                let len: u32 = (::std::mem::size_of::<*mut libc::c_char>() as u32);
                let dictionary: *mut libc::c_char = Box::leak(
                    (0
                        ..((((16384_usize)
                            .wrapping_mul((::std::mem::size_of::<*mut u8>() as usize)))
                            as u32) as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                )
                .as_mut_ptr();
                (unsafe {
                    let _src: *const u8 = (self.Buffer as *mut u8).cast_const();
                    let _src_len: u32 = (self.Counter as u32);
                    let _dst: *mut u8 = (self.Buffer2 as *mut u8);
                    lzo1x_1_compress_1(
                        _src,
                        _src_len,
                        _dst,
                        (&mut len as *mut u32),
                        (dictionary as *mut ::libc::c_void),
                    )
                });
                {
                    let __p = dictionary;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
                        )))
                    }
                };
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
                    self.Put(_source, (len as i32))
                });
                self.Counter = 0;
            }
        }
        total += (unsafe { self.Flush() });
        return (total);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
