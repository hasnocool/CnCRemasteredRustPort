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
pub type LZOStraw_CompControl = u32;
pub const LZOStraw_CompControl_COMPRESS: LZOStraw_CompControl = 0;
pub const LZOStraw_CompControl_DECOMPRESS: LZOStraw_CompControl = 1;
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
pub struct LZOStraw {
    Control: LZOStraw_CompControl,
    Counter: i32,
    Buffer: *mut libc::c_char,
    Buffer2: *mut libc::c_char,
    BlockSize: i32,
    SafetyMargin: i32,
    BlockHeader: anon_0,
}
impl LZOStraw {
    pub unsafe fn construct(
        this: *mut Self,
        mut control: LZOStraw_CompControl,
        mut blocksize: i32,
    ) {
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
        if ((control as i32) == (LZOStraw_CompControl_COMPRESS as i32)) {
            (*this).Buffer2 = Box::leak(
                (0..((((*this).BlockSize) + ((*this).SafetyMargin)) as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            );
        }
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
impl LZOStraw {}
impl DestructibleUnsafe for LZOStraw {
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
pub unsafe fn lzo1x_1_compress_2(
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
pub unsafe fn lzo1x_decompress_1(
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
impl CopyAssignableUnsafe for LZOStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("LZOStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Straw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Straw::copy_assign is never defined")
    }
}
unsafe impl Straw for LZOStraw {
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
                if ((self.Control as i32) == (LZOStraw_CompControl_DECOMPRESS as i32)) {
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
            if ((self.Control as i32) == (LZOStraw_CompControl_DECOMPRESS as i32)) {
                let incount: i32 = (unsafe {
                    let _buffer: *mut ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *mut ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Get(_buffer, _slen)
                });
                if ((incount as usize) != (::std::mem::size_of::<anon_0>())) {
                    break;
                }
                let staging_buffer: *mut libc::c_char = Box::leak(
                    (0..(self.BlockHeader.CompCount as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                )
                .as_mut_ptr();
                incount = (unsafe {
                    let _slen: i32 = (self.BlockHeader.CompCount as i32);
                    self.Get((staging_buffer as *mut ::libc::c_void), _slen)
                });
                if ((incount) != (self.BlockHeader.CompCount as i32)) {
                    break;
                }
                let length: u32 = (::std::mem::size_of::<*mut libc::c_char>() as u32);
                (unsafe {
                    let _src_len: u32 = (self.BlockHeader.CompCount as u32);
                    let _dst: *mut u8 = (self.Buffer as *mut u8);
                    lzo1x_decompress_1(
                        (staging_buffer as *mut u8).cast_const(),
                        _src_len,
                        _dst,
                        (&mut length as *mut u32),
                        std::ptr::null_mut(),
                    )
                });
                {
                    let __p = staging_buffer;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
                        )))
                    }
                };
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
                let dictionary: *mut libc::c_char = Box::leak(
                    (0
                        ..((((16384_usize)
                            .wrapping_mul((::std::mem::size_of::<*mut u8>() as usize)))
                            as u32) as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                )
                .as_mut_ptr();
                let length: u32 = (((::std::mem::size_of::<*mut libc::c_char>() as usize)
                    .wrapping_sub((::std::mem::size_of::<anon_0>() as usize)))
                    as u32);
                (unsafe {
                    let _src: *const u8 = (self.Buffer as *mut u8).cast_const();
                    let _src_len: u32 = (self.BlockHeader.UncompCount as u32);
                    let _dst: *mut u8 = ((&mut (*self
                        .Buffer2
                        .offset((::std::mem::size_of::<anon_0>()) as isize))
                        as *mut libc::c_char) as *mut u8);
                    lzo1x_1_compress_2(
                        _src,
                        _src_len,
                        _dst,
                        (&mut length as *mut u32),
                        (dictionary as *mut ::libc::c_void),
                    )
                });
                self.BlockHeader.CompCount = (length as u16);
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
                if ((self.Control as i32) == (LZOStraw_CompControl_DECOMPRESS as i32)) {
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
            if ((self.Control as i32) == (LZOStraw_CompControl_DECOMPRESS as i32)) {
                let incount: i32 = (unsafe {
                    let _buffer: *mut ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *mut ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Get(_buffer, _slen)
                });
                if ((incount as usize) != (::std::mem::size_of::<anon_0>())) {
                    break;
                }
                let staging_buffer: *mut libc::c_char = Box::leak(
                    (0..(self.BlockHeader.CompCount as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                )
                .as_mut_ptr();
                incount = (unsafe {
                    let _slen: i32 = (self.BlockHeader.CompCount as i32);
                    self.Get((staging_buffer as *mut ::libc::c_void), _slen)
                });
                if ((incount) != (self.BlockHeader.CompCount as i32)) {
                    break;
                }
                let length: u32 = (::std::mem::size_of::<*mut libc::c_char>() as u32);
                (unsafe {
                    let _src_len: u32 = (self.BlockHeader.CompCount as u32);
                    let _dst: *mut u8 = (self.Buffer as *mut u8);
                    lzo1x_decompress_1(
                        (staging_buffer as *mut u8).cast_const(),
                        _src_len,
                        _dst,
                        (&mut length as *mut u32),
                        std::ptr::null_mut(),
                    )
                });
                {
                    let __p = staging_buffer;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
                        )))
                    }
                };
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
                let dictionary: *mut libc::c_char = Box::leak(
                    (0
                        ..((((16384_usize)
                            .wrapping_mul((::std::mem::size_of::<*mut u8>() as usize)))
                            as u32) as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                )
                .as_mut_ptr();
                let length: u32 = (((::std::mem::size_of::<*mut libc::c_char>() as usize)
                    .wrapping_sub((::std::mem::size_of::<anon_0>() as usize)))
                    as u32);
                (unsafe {
                    let _src: *const u8 = (self.Buffer as *mut u8).cast_const();
                    let _src_len: u32 = (self.BlockHeader.UncompCount as u32);
                    let _dst: *mut u8 = ((&mut (*self
                        .Buffer2
                        .offset((::std::mem::size_of::<anon_0>()) as isize))
                        as *mut libc::c_char) as *mut u8);
                    lzo1x_1_compress_2(
                        _src,
                        _src_len,
                        _dst,
                        (&mut length as *mut u32),
                        (dictionary as *mut ::libc::c_void),
                    )
                });
                self.BlockHeader.CompCount = (length as u16);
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
