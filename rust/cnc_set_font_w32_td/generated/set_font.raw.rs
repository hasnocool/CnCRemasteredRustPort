extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut FontPtr_0: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut FontWidthBlockPtr_1: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut FontWidth_2: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (8 as libc::c_char) });
pub static mut FontHeight_3: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (8 as libc::c_char) });
pub unsafe fn CNC_SETFONT_W32_TD_Reset_4() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_0)) = std::ptr::null();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_1)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_2)) = (8 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_3)) = (8 as libc::c_char);
}
pub unsafe fn CNC_SETFONT_W32_TD_GetFontPtr_5() -> *mut ::libc::c_void {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_0)) as *mut ::libc::c_void);
}
pub unsafe fn CNC_SETFONT_W32_TD_SetFontPtr_6(mut ptr: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_0)) = (ptr).cast_const();
}
pub unsafe fn CNC_SETFONT_W32_TD_GetWidthBlockPtr_7() -> *mut libc::c_char {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_1));
}
pub unsafe fn CNC_SETFONT_W32_TD_GetFontWidth_8() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_2)) as i32);
}
pub unsafe fn CNC_SETFONT_W32_TD_GetFontHeight_9() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_3)) as i32);
}
pub unsafe fn Set_Font_10(mut fontptr: *const ::libc::c_void) -> *mut ::libc::c_void {
    let mut oldfont: *mut ::libc::c_void = std::ptr::null_mut();
    let mut blockptr: *const libc::c_char = std::ptr::null();
    oldfont = ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_0)) as *mut ::libc::c_void);
    if !(fontptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_0)) =
            (fontptr as *mut ::libc::c_void).cast_const();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_1)) =
            (fontptr as *mut libc::c_char).offset(
                ((*(((fontptr as *mut libc::c_char).offset((8) as isize)) as *mut u16)) as i32)
                    as isize,
            );
        blockptr = ((fontptr as *mut libc::c_char).offset(
            ((*(((fontptr as *mut libc::c_char).offset((4) as isize)) as *mut u16)) as i32)
                as isize,
        ))
        .cast_const();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_3)) =
            (*(blockptr.offset((4) as isize)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_2)) =
            (*(blockptr.offset((5) as isize)));
    }
    return (oldfont);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const FontPtr_0);
    std::cell::LazyCell::force(&*&raw const FontWidthBlockPtr_1);
    std::cell::LazyCell::force(&*&raw const FontWidth_2);
    std::cell::LazyCell::force(&*&raw const FontHeight_3);
}
