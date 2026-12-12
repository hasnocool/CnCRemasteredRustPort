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
pub static mut Files_6: std::cell::LazyCell<[*mut ::libc::FILE; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
pub static mut OpenCalls_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CloseCalls_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut AllocCalls_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastAllocSize_10: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub unsafe fn Open_File_11(mut file_name: *const libc::c_char, mut mode: i32) -> i32 {
    let mut f: *mut ::libc::FILE = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_7)).postfix_inc();
    if ((mode) == (2)) {
        f = libc::fopen(file_name, c"r+b".as_ptr());
        if !(!(f).is_null()) {
            f = libc::fopen(file_name, c"w+b".as_ptr());
        }
    } else {
        f = libc::fopen(file_name, c"rb".as_ptr());
    }
    if !(!(f).is_null()) {
        return (-1_i32);
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize])
                .is_null())
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize] = f;
                return (i);
            }
        }
        i.postfix_inc();
    }
    libc::fclose(f);
    return (-1_i32);
}
pub unsafe fn Close_File_12(mut handle: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CloseCalls_8)).postfix_inc();
    if (((handle) >= (0)) && ((handle) < (16)))
        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(handle) as usize])
            .is_null())
    {
        libc::fclose((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(handle) as usize]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(handle) as usize] =
            std::ptr::null_mut();
    }
}
pub unsafe fn Read_File_13(mut handle: i32, mut buf: *mut ::libc::c_void, mut bytes: u32) -> i32 {
    if (((handle) < (0)) || ((handle) >= (16)))
        || (!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(handle) as usize])
            .is_null()))
    {
        return (0);
    }
    return ((libcc2rs::fread_unsafe(
        buf,
        1_usize,
        (bytes as usize),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(handle) as usize],
    )) as i32);
}
pub unsafe fn Alloc_14(mut bytes_to_alloc: u32, mut flags: MemoryFlagType) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocCalls_9)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocSize_10)) = bytes_to_alloc;
    return (libcc2rs::malloc_unsafe((bytes_to_alloc as usize)));
}
pub unsafe fn CNC_LOADFONT_W32_TD_Reset_15() {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize]).is_null()
            {
                libc::fclose(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize],
                );
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Files_6))[(i) as usize] =
                std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_7)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CloseCalls_8)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocCalls_9)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocSize_10)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_0)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_1)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_2)) = std::ptr::null();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_3)) = (8 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) = (8 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_5)) = std::ptr::null_mut();
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetFontXSpacing_16() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_0));
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetFontXSpacing_17(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_0)) = value;
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetFontYSpacing_18() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_1));
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetFontYSpacing_19(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_1)) = value;
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetFontPtr_20() -> *mut ::libc::c_void {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_2)) as *mut ::libc::c_void);
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetFontPtr_21(mut ptr: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_2)) = (ptr).cast_const();
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetFontWidth_22() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_3)) as i32);
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetFontWidth_23(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_3)) = (value as libc::c_char);
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetFontHeight_24() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32);
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetFontHeight_25(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) = (value as libc::c_char);
}
pub unsafe fn CNC_LOADFONT_W32_TD_GetWidthBlockPtr_26() -> *mut libc::c_char {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_5));
}
pub unsafe fn CNC_LOADFONT_W32_TD_SetWidthBlockPtr_27(mut ptr: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_5)) =
        (ptr as *mut libc::c_char);
}
pub unsafe fn CNC_LOADFONT_W32_TD_OpenCalls_28() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OpenCalls_7));
}
pub unsafe fn CNC_LOADFONT_W32_TD_CloseCalls_29() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CloseCalls_8));
}
pub unsafe fn CNC_LOADFONT_W32_TD_AllocCalls_30() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocCalls_9));
}
pub unsafe fn CNC_LOADFONT_W32_TD_LastAllocSize_31() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAllocSize_10));
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut FontXSpacing_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FontYSpacing_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FontPtr_2: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut FontWidth_3: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (8 as libc::c_char) });
pub static mut FontHeight_4: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (8 as libc::c_char) });
pub static mut FontWidthBlockPtr_5: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn Load_Font_32(mut name: *const libc::c_char) -> *mut ::libc::c_void {
    let mut valid: libc::c_char = (0 as libc::c_char);
    let mut fh: i32 = 0_i32;
    let mut size: u16 = 0_u16;
    let mut ptr: *mut libc::c_char = std::ptr::null_mut();
    fh = (unsafe { Open_File_11(name, 1) });
    if ((fh) >= (0)) {
        if ((unsafe {
            Read_File_13(
                fh,
                (((&mut size as *mut u16) as *mut libc::c_char) as *mut ::libc::c_void),
                2_u32,
            )
        }) != (2))
        {
            return std::ptr::null_mut();
        }
        ptr =
            ((unsafe { Alloc_14((size as u32), MemoryFlagType_MEM_NORMAL) }) as *mut libc::c_char);
        (*(ptr as *mut i16)) = (size as i16);
        (unsafe {
            Read_File_13(
                fh,
                (ptr.offset((2) as isize) as *mut ::libc::c_void),
                (((size as i32) - (2)) as u32),
            )
        });
        (unsafe { Close_File_12(fh) });
    } else {
        return ((*libcc2rs::cpp2rust_errno_unsafe()) as *mut ::libc::c_void);
    }
    valid = (0 as libc::c_char);
    if (((*(ptr.offset((2) as isize))) as i32) == (0)) {
        if (((*(ptr.offset((3) as isize))) as i32) == (5)) {
            valid = (1 as libc::c_char);
        }
    }
    if !(valid != 0) {
        return std::ptr::null_mut();
    }
    return ((ptr) as *mut ::libc::c_void);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Files_6);
    std::cell::LazyCell::force(&*&raw const OpenCalls_7);
    std::cell::LazyCell::force(&*&raw const CloseCalls_8);
    std::cell::LazyCell::force(&*&raw const AllocCalls_9);
    std::cell::LazyCell::force(&*&raw const LastAllocSize_10);
    std::cell::LazyCell::force(&*&raw const FontXSpacing_0);
    std::cell::LazyCell::force(&*&raw const FontYSpacing_1);
    std::cell::LazyCell::force(&*&raw const FontPtr_2);
    std::cell::LazyCell::force(&*&raw const FontWidth_3);
    std::cell::LazyCell::force(&*&raw const FontHeight_4);
    std::cell::LazyCell::force(&*&raw const FontWidthBlockPtr_5);
}
