extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type MemoryFlagType = u32;
pub const MemoryFlagType_MEM_NORMAL: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_NEW: MemoryFlagType = 1;
pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 2;
pub const MemoryFlagType_MEM_REAL: MemoryFlagType = 4;
pub const MemoryFlagType_MEM_TEMP: MemoryFlagType = 8;
pub const MemoryFlagType_MEM_LOCK: MemoryFlagType = 16;
pub static mut MinRam_2: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| unsafe { 0_u64 });
pub static mut MaxRam_3: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| unsafe { 0_u64 });
pub static mut TotalRam_4: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| unsafe { 0_u64 });
pub static mut Memory_Calls_5: std::cell::LazyCell<u64> =
    std::cell::LazyCell::new(|| unsafe { 0_u64 });
pub static mut Memory_Error_0: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub static mut Memory_Error_Exit_1: std::cell::LazyCell<Option<unsafe fn(*mut libc::c_char)>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn DPMI_Lock_6(mut _a0: *const ::libc::c_void, _a1: i64) {}
pub unsafe fn DPMI_Unlock_7(mut _a0: *const ::libc::c_void, _a1: i64) {}
pub unsafe fn Alloc_8(mut bytes_to_alloc: u64, mut flags: MemoryFlagType) -> *mut ::libc::c_void {
    let mut mem_ptr: *mut ::libc::c_void = std::ptr::null_mut();
    mem_ptr = libcc2rs::malloc_unsafe((bytes_to_alloc as usize));
    if (!(!(mem_ptr).is_null()))
        && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_0)).is_none())
    {
        (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_0)).unwrap()() });
    }
    if (!(mem_ptr).is_null()) && (((flags as i32) & (MemoryFlagType_MEM_CLEAR as i32)) != 0) {
        {
            let byte_0 = mem_ptr as *mut u8;
            for offset in 0..(bytes_to_alloc as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            mem_ptr
        };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Calls_5)).postfix_inc();
    return (mem_ptr);
}
pub unsafe fn Free_9(mut pointer: *const ::libc::c_void) {
    if !(pointer).is_null() {
        libcc2rs::free_unsafe((pointer as *mut ::libc::c_void));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Calls_5)).postfix_dec();
    }
}
pub unsafe fn Resize_Alloc_10(
    mut original_ptr: *mut ::libc::c_void,
    mut new_size_in_bytes: u64,
) -> *mut ::libc::c_void {
    let mut temp: *mut u64 = std::ptr::null_mut();
    temp = (original_ptr as *mut u64);
    temp = ((libcc2rs::realloc_unsafe((temp as *mut ::libc::c_void), (new_size_in_bytes as usize)))
        as *mut u64);
    if (temp).is_null() {
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_0)).is_none()) {
            (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_0)).unwrap()()
            });
        }
        return std::ptr::null_mut();
    }
    return ((temp) as *mut ::libc::c_void);
}
pub unsafe fn Ram_Free_11(mut _a0: MemoryFlagType) -> i64 {
    return ((((64) * (1024)) * (1024)) as i64);
}
pub unsafe fn Heap_Size_12(mut _a0: MemoryFlagType) -> i64 {
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut TotalRam_4)) != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalRam_4)) =
            ((unsafe { Total_Ram_Free_13(MemoryFlagType_MEM_NORMAL) }) as u64);
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut TotalRam_4)) as i64);
}
pub unsafe fn Total_Ram_Free_13(mut _a0: MemoryFlagType) -> i64 {
    return ((((64) * (1024)) * (1024)) as i64);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const MinRam_2);
    std::cell::LazyCell::force(&*&raw const MaxRam_3);
    std::cell::LazyCell::force(&*&raw const TotalRam_4);
    std::cell::LazyCell::force(&*&raw const Memory_Calls_5);
    std::cell::LazyCell::force(&*&raw const Memory_Error_0);
    std::cell::LazyCell::force(&*&raw const Memory_Error_Exit_1);
}
