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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn do_compress_0(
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
    let mut state: i32 = (anon_1_S_HEAD as i32);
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
    'loop_: while ((state) != (anon_1_S_DONE as i32)) {
        'switch: {
            match { state } {
                __v if __v == (anon_1_S_HEAD as i32) => {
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
                                state = (anon_1_S_MATCH as i32);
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
                                state = (anon_1_S_CODE_MATCH as i32);
                                break 'switch;
                            }
                            if (((*m_pos) as i32) == ((*ip.offset((3) as isize)) as i32)) {
                                state = (anon_1_S_MATCH as i32);
                                break 'switch;
                            }
                        } else {
                        }
                    }
                    ip.prefix_inc();
                    if ((ip) >= (ip_end)) {
                        state = (anon_1_S_DONE as i32);
                        break 'switch;
                    }
                    dv ^= ((*ip.offset((-1_i32) as isize)) as u32);
                    dv = (((dv) >> (5)) ^ (((*ip.offset((2) as isize)) as u32) << ((2) * (5))));
                    break 'switch;
                }
                __v if __v == (anon_1_S_MATCH as i32) => {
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
                    state = (anon_1_S_CODE_MATCH as i32);
                    break 'switch;
                }
                __v if __v == (anon_1_S_CODE_MATCH as i32) => {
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
                            state = (anon_1_S_TAIL as i32);
                        } else {
                            if ((m_off) <= (16384_isize)) {
                                m_off -= 1_isize;
                                (*op.postfix_inc()) =
                                    (((32_u32) | ((m_len).wrapping_sub(2_u32))) as u8);
                                state = (anon_1_S_M3_M4_OFFSET as i32);
                            } else {
                                m_off -= 16384_isize;
                                assert!(((m_off) > (0_isize)));
                                assert!(((m_off) <= (32767_isize)));
                                (*op.postfix_inc()) = ((((16_isize)
                                    | (((m_off) & (16384_isize)) >> (11)))
                                    | (((m_len).wrapping_sub(2_u32)) as isize))
                                    as u8);
                                state = (anon_1_S_M3_M4_OFFSET as i32);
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
                                state = (anon_1_S_M3_M4_OFFSET as i32);
                            } else {
                                m_len = (m_len).wrapping_sub(33_u32);
                                (*op.postfix_inc()) = (((32) | (0)) as u8);
                                state = (anon_1_S_M3_M4_LEN as i32);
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
                                state = (anon_1_S_M3_M4_OFFSET as i32);
                            } else {
                                m_len = (m_len).wrapping_sub(9_u32);
                                (*op.postfix_inc()) =
                                    (((16_isize) | (((m_off) & (16384_isize)) >> (11))) as u8);
                                state = (anon_1_S_M3_M4_LEN as i32);
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (anon_1_S_M3_M4_LEN as i32) => {
                    'loop_: while ((m_len) > (255_u32)) {
                        m_len = (m_len).wrapping_sub(255_u32);
                        (*op.postfix_inc()) = 0_u8;
                    }
                    assert!(((m_len) > (0_u32)));
                    (*op.postfix_inc()) = ((m_len) as u8);
                    state = (anon_1_S_M3_M4_OFFSET as i32);
                    break 'switch;
                }
                __v if __v == (anon_1_S_M3_M4_OFFSET as i32) => {
                    (*op.postfix_inc()) = ((((m_off) & (63_isize)) << (2)) as u8);
                    (*op.postfix_inc()) = (((m_off) >> (6)) as u8);
                    state = (anon_1_S_TAIL as i32);
                    break 'switch;
                }
                __v if __v == (anon_1_S_TAIL as i32) => {
                    ii = ip;
                    if ((ip) >= (ip_end)) {
                        state = (anon_1_S_DONE as i32);
                        break 'switch;
                    }
                    dv = ((((((*(ip).offset((2) as isize)) as u32) << (5))
                        ^ ((*(ip).offset((1) as isize)) as u32))
                        << (5))
                        ^ ((*(ip).offset((0) as isize)) as u32));
                    state = (anon_1_S_HEAD as i32);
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
pub type anon_1 = u32;
pub const anon_1_S_HEAD: anon_1 = 0;
pub const anon_1_S_MATCH: anon_1 = 1;
pub const anon_1_S_CODE_MATCH: anon_1 = 2;
pub const anon_1_S_M3_M4_LEN: anon_1 = 3;
pub const anon_1_S_M3_M4_OFFSET: anon_1 = 4;
pub const anon_1_S_TAIL: anon_1 = 5;
pub const anon_1_S_DONE: anon_1 = 6;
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
        r = (unsafe { do_compress_0(in_, in_len, out, out_len, wrkmem) });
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
pub unsafe fn __cpp2rust_init_globals() {}
