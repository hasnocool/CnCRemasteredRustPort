extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn LCW_Uncomp_0(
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
pub unsafe fn __cpp2rust_init_globals() {}
