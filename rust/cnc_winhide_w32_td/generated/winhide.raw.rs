extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
pub const WindowIndexType_WINDOWFCOL: WindowIndexType = 4;
pub const WindowIndexType_WINDOWBCOL: WindowIndexType = 5;
pub const WindowIndexType_WINDOWCURSORX: WindowIndexType = 6;
pub const WindowIndexType_WINDOWCURSORY: WindowIndexType = 7;
pub const WindowIndexType_WINDOWPADDING: WindowIndexType = 4096;
pub static mut WindowList_0: std::cell::LazyCell<[[i32; 9]; 16]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 9]; 16] });
pub unsafe fn CNC_WINHIDE_W32_TD_Reset_1() {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            j = 0;
            'loop_: while ((j) < (9)) {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(i) as usize]
                        [(j) as usize] = 0;
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
}
pub unsafe fn CNC_WINHIDE_W32_TD_SetCell_2(mut window: i32, mut index: i32, mut value: i32) {
    if ((((window) >= (0)) && ((window) < (16))) && ((index) >= (0))) && ((index) < (9)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
            [(index) as usize] = value;
    }
}
pub unsafe fn CNC_WINHIDE_W32_TD_GetCell_3(mut window: i32, mut index: i32) -> i32 {
    if ((((window) >= (0)) && ((window) < (16))) && ((index) >= (0))) && ((index) < (9)) {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
            [(index) as usize]);
    }
    return (0);
}
pub unsafe fn Window_Hide_Mouse_4(mut window: i32) {
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut w: i32 = 0_i32;
    let mut h: i32 = 0_i32;
    x = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWX) as usize])
        << (3));
    y = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWY) as usize];
    w = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWWIDTH) as usize])
        << (3));
    h = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))[(window) as usize]
        [(WindowIndexType_WINDOWHEIGHT) as usize];
}
pub unsafe fn Window_Show_Mouse_5() {}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const WindowList_0);
}
