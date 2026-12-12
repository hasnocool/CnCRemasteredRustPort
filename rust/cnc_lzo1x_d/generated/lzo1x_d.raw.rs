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
pub unsafe fn lzo1x_decompress_0(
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
    let mut state: i32 = (anon_1_S_START as i32);
    (*out_len) = 0_u32;
    op = out;
    ip = in_;
    'loop_: while ((state) != (anon_1_S_EOF_FOUND as i32)) {
        'switch: {
            match { state } {
                __v if __v == (anon_1_S_START as i32) => {
                    if (((*ip) as i32) > (17)) {
                        t = ((((*ip.postfix_inc()) as i32) - (17)) as u32);
                        state = (anon_1_S_FIRST_LITERAL_RUN as i32);
                    } else {
                        state = (anon_1_S_OUTER_HEAD as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_1_S_OUTER_HEAD as i32) => {
                    {
                        t = ((*ip.postfix_inc()) as u32);
                        if ((t) >= (16_u32)) {
                            state = (anon_1_S_MATCH as i32);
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
                        state = (anon_1_S_FIRST_LITERAL_RUN as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_1_S_FIRST_LITERAL_RUN as i32) => {
                    let mut __do_while = true;
                    'loop_: while __do_while || ((*t.prefix_dec()) > (0_u32)) {
                        __do_while = false;
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                    }
                    t = ((*ip.postfix_inc()) as u32);
                    if ((t) >= (16_u32)) {
                        state = (anon_1_S_MATCH as i32);
                        break 'switch;
                    }
                    m_pos = (op.offset(-((1) as isize)).offset(-((2048) as isize))).cast_const();
                    m_pos = (m_pos).wrapping_sub(((t) >> (2)) as usize);
                    m_pos = (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (2)) as usize);
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    (*op.postfix_inc()) = (*m_pos.postfix_inc());
                    state = (anon_1_S_MATCH_DONE as i32);
                    break 'switch;
                }
                __v if __v == (anon_1_S_INNER_TEST as i32) => {
                    {
                        state = (anon_1_S_INNER_BODY as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_1_S_INNER_BODY as i32) => {
                    if ((t) < (16_u32)) {
                        m_pos = (op.offset(-((1) as isize))).cast_const();
                        m_pos = (m_pos).wrapping_sub(((t) >> (2)) as usize);
                        m_pos =
                            (m_pos).wrapping_sub((((*ip.postfix_inc()) as i32) << (2)) as usize);
                        (*op.postfix_inc()) = (*m_pos.postfix_inc());
                        (*op.postfix_inc()) = (*m_pos.postfix_inc());
                        state = (anon_1_S_MATCH_DONE as i32);
                    } else {
                        state = (anon_1_S_MATCH as i32);
                    }
                    break 'switch;
                }
                __v if __v == (anon_1_S_MATCH as i32) => {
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
                            state = (anon_1_S_EOF_FOUND as i32);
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
                    state = (anon_1_S_MATCH_DONE as i32);
                    break 'switch;
                }
                __v if __v == (anon_1_S_MATCH_DONE as i32) => {
                    t = ((((*ip.offset((-2_i32) as isize)) as i32) & (3)) as u32);
                    if ((t) == (0_u32)) {
                        state = (anon_1_S_OUTER_HEAD as i32);
                        break 'switch;
                    }
                    let mut __do_while = true;
                    'loop_: while __do_while || ((*t.prefix_dec()) > (0_u32)) {
                        __do_while = false;
                        (*op.postfix_inc()) = (*ip.postfix_inc());
                    }
                    t = ((*ip.postfix_inc()) as u32);
                    state = (anon_1_S_INNER_TEST as i32);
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
pub type anon_1 = u32;
pub const anon_1_S_START: anon_1 = 0;
pub const anon_1_S_OUTER_HEAD: anon_1 = 1;
pub const anon_1_S_FIRST_LITERAL_RUN: anon_1 = 2;
pub const anon_1_S_INNER_TEST: anon_1 = 3;
pub const anon_1_S_INNER_BODY: anon_1 = 4;
pub const anon_1_S_MATCH: anon_1 = 5;
pub const anon_1_S_MATCH_DONE: anon_1 = 6;
pub const anon_1_S_EOF_FOUND: anon_1 = 7;
pub unsafe fn __cpp2rust_init_globals() {}
