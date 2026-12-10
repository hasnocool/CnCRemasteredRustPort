extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut LockCount_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnlockCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LineCount_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LineSX_3: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut LineSY_4: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut LineDX_5: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut LineDY_6: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut LineColor_7: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
impl GraphicViewPortClass {
    pub unsafe fn Lock(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCount_0)).postfix_inc();
        return (1);
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Unlock(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCount_1)).postfix_inc();
        return (1);
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut color: u8,
    ) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LineCount_2)) < (16)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LineSX_3))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut LineCount_2)) as usize] = sx;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LineSY_4))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut LineCount_2)) as usize] = sy;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LineDX_5))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut LineCount_2)) as usize] = dx;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LineDY_6))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut LineCount_2)) as usize] = dy;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LineColor_7))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut LineCount_2)) as usize] =
                (color as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LineCount_2)).postfix_inc();
    }
}
pub unsafe fn CNC_DRAWRECT_W32_TD_Reset_8() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCount_0)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCount_1)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LineCount_2)) = 0;
}
pub unsafe fn CNC_DRAWRECT_W32_TD_LockCount_9() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCount_0));
}
pub unsafe fn CNC_DRAWRECT_W32_TD_UnlockCount_10() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCount_1));
}
pub unsafe fn CNC_DRAWRECT_W32_TD_LineCount_11() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LineCount_2));
}
pub unsafe fn CNC_DRAWRECT_W32_TD_LineGet_12(
    mut index: i32,
    mut sx: *mut i32,
    mut sy: *mut i32,
    mut dx: *mut i32,
    mut dy: *mut i32,
    mut color: *mut i32,
) {
    (*sx) = (*std::cell::LazyCell::force_mut(&mut *&raw mut LineSX_3))[(index) as usize];
    (*sy) = (*std::cell::LazyCell::force_mut(&mut *&raw mut LineSY_4))[(index) as usize];
    (*dx) = (*std::cell::LazyCell::force_mut(&mut *&raw mut LineDX_5))[(index) as usize];
    (*dy) = (*std::cell::LazyCell::force_mut(&mut *&raw mut LineDY_6))[(index) as usize];
    (*color) = (*std::cell::LazyCell::force_mut(&mut *&raw mut LineColor_7))[(index) as usize];
}
impl GraphicViewPortClass {
    pub unsafe fn Draw_Rect(
        this: *mut Self,
        mut x1_pixel: i32,
        mut y1_pixel: i32,
        mut x2_pixel: i32,
        mut y2_pixel: i32,
        mut color: u8,
    ) {
        (unsafe { GraphicViewPortClass::Lock(this) });
        (unsafe {
            let _sy: i32 = y1_pixel;
            let _dy: i32 = y1_pixel;
            GraphicViewPortClass::Draw_Line(this, x1_pixel, _sy, x2_pixel, _dy, color)
        });
        (unsafe {
            let _sy: i32 = y2_pixel;
            let _dy: i32 = y2_pixel;
            GraphicViewPortClass::Draw_Line(this, x1_pixel, _sy, x2_pixel, _dy, color)
        });
        (unsafe {
            let _sx: i32 = x1_pixel;
            let _dx: i32 = x1_pixel;
            GraphicViewPortClass::Draw_Line(this, _sx, y1_pixel, _dx, y2_pixel, color)
        });
        (unsafe {
            let _sx: i32 = x2_pixel;
            let _dx: i32 = x2_pixel;
            GraphicViewPortClass::Draw_Line(this, _sx, y1_pixel, _dx, y2_pixel, color)
        });
        (unsafe { GraphicViewPortClass::Unlock(this) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const LockCount_0);
    std::cell::LazyCell::force(&*&raw const UnlockCount_1);
    std::cell::LazyCell::force(&*&raw const LineCount_2);
    std::cell::LazyCell::force(&*&raw const LineSX_3);
    std::cell::LazyCell::force(&*&raw const LineSY_4);
    std::cell::LazyCell::force(&*&raw const LineDX_5);
    std::cell::LazyCell::force(&*&raw const LineDY_6);
    std::cell::LazyCell::force(&*&raw const LineColor_7);
}
