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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut CallCount_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastSize_1: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut LastPtr_2: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut LastName_3: std::cell::LazyCell<[libc::c_char; 128]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 128] });
pub unsafe fn Load_Data_4(
    mut name: *const libc::c_char,
    mut ptr: *mut ::libc::c_void,
    mut size: u32,
) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CallCount_0)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastSize_1)) = size;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastPtr_2)) = ptr;
    if !(name).is_null() {
        (unsafe {
            let ___dest: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut LastName_3)).as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize);
            strncpy_5(___dest, name, ___n)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastName_3))
            [((::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastName_3))[(0) as usize] =
            ('\0' as libc::c_char);
    }
    return (size);
}
pub unsafe fn CNC_LOADPAL_W32_TD_Reset_6() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CallCount_0)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastSize_1)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastPtr_2)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastName_3))[(0) as usize] =
        ('\0' as libc::c_char);
}
pub unsafe fn CNC_LOADPAL_W32_TD_CallCount_7() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CallCount_0));
}
pub unsafe fn CNC_LOADPAL_W32_TD_LastSize_8() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastSize_1));
}
pub unsafe fn CNC_LOADPAL_W32_TD_LastPtr_9() -> *mut ::libc::c_void {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastPtr_2));
}
pub unsafe fn CNC_LOADPAL_W32_TD_LastName_10() -> *const libc::c_char {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastName_3)).as_mut_ptr())
        .cast_const();
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Load_Palette_11(
    mut palette_file_name: *mut libc::c_char,
    mut palette_pointer: *mut ::libc::c_void,
) {
    (unsafe { Load_Data_4((palette_file_name).cast_const(), palette_pointer, 768_u32) });
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const CallCount_0);
    std::cell::LazyCell::force(&*&raw const LastSize_1);
    std::cell::LazyCell::force(&*&raw const LastPtr_2);
    std::cell::LazyCell::force(&*&raw const LastName_3);
}
