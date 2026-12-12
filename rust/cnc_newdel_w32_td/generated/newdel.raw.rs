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
pub type MemoryFlagType = u32;
pub const MemoryFlagType_MEM_NORMAL: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_NEW: MemoryFlagType = 1;
pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 2;
pub const MemoryFlagType_MEM_REAL: MemoryFlagType = 4;
pub const MemoryFlagType_MEM_TEMP: MemoryFlagType = 8;
pub const MemoryFlagType_MEM_LOCK: MemoryFlagType = 16;
pub static mut AllocCount_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FreeCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastAllocSize_2: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut LastAllocFlags_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastAllocPtr_4: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut LastFreePtr_5: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn Alloc_6(mut bytes_to_alloc: u32, mut flags: MemoryFlagType) -> *mut ::libc::c_void {
    let mut p: *mut ::libc::c_void = libcc2rs::malloc_unsafe(
        (if (bytes_to_alloc != 0) {
            bytes_to_alloc
        } else {
            1_u32
        } as usize),
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocCount_0)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocSize_2)) = bytes_to_alloc;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocFlags_3)) = (flags as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocPtr_4)) = p;
    return (p);
}
pub unsafe fn Free_7(mut pointer: *const ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FreeCount_1)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastFreePtr_5)) =
        (pointer as *mut ::libc::c_void);
    libcc2rs::free_unsafe((pointer as *mut ::libc::c_void));
}
pub unsafe fn CNC_NEWDEL_W32_TD_Reset_8() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocCount_0)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FreeCount_1)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocSize_2)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocFlags_3)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocPtr_4)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastFreePtr_5)) = std::ptr::null_mut();
}
pub unsafe fn CNC_NEWDEL_W32_TD_AllocCount_9() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocCount_0));
}
pub unsafe fn CNC_NEWDEL_W32_TD_FreeCount_10() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FreeCount_1));
}
pub unsafe fn CNC_NEWDEL_W32_TD_LastAllocSize_11() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocSize_2));
}
pub unsafe fn CNC_NEWDEL_W32_TD_LastAllocFlags_12() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocFlags_3));
}
pub unsafe fn CNC_NEWDEL_W32_TD_LastAllocPtr_13() -> *mut ::libc::c_void {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocPtr_4));
}
pub unsafe fn CNC_NEWDEL_W32_TD_LastFreePtr_14() -> *mut ::libc::c_void {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastFreePtr_5));
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn operator_new_15(mut size: usize) -> *mut ::libc::c_void {
    return (unsafe { Alloc_6((size as u32), MemoryFlagType_MEM_NEW) });
}
pub unsafe fn operator_new_arr_16(mut size: usize) -> *mut ::libc::c_void {
    return (unsafe { Alloc_6((size as u32), MemoryFlagType_MEM_NEW) });
}
pub unsafe fn operator_delete_17(mut ptr: *mut ::libc::c_void) {
    (unsafe { Free_7((ptr).cast_const()) });
}
pub unsafe fn operator_delete_arr_18(mut ptr: *mut ::libc::c_void) {
    (unsafe { Free_7((ptr).cast_const()) });
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const AllocCount_0);
    std::cell::LazyCell::force(&*&raw const FreeCount_1);
    std::cell::LazyCell::force(&*&raw const LastAllocSize_2);
    std::cell::LazyCell::force(&*&raw const LastAllocFlags_3);
    std::cell::LazyCell::force(&*&raw const LastAllocPtr_4);
    std::cell::LazyCell::force(&*&raw const LastFreePtr_5);
}
