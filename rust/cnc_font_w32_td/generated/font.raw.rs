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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub XAdd: i32,
    pub Offset: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_XAdd(this: *mut Self) -> i32 {
        return ((*this).XAdd);
    }
    pub unsafe fn Get_Offset(this: *mut Self) -> i32 {
        return ((*this).Offset);
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).XAdd).write(0_i32);
        (&raw mut (*this).Offset).write(0_i32);
        (*this).Width = 0;
        (*this).XAdd = 0;
        (*this).Offset = 0;
    }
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
pub static mut FontWidthBlockPtr_0: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut FontXSpacing_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn CNC_FONT_W32_TD_Reset_2() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_0)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_1)) = 0;
}
pub unsafe fn CNC_FONT_W32_TD_SetFontXSpacing_3(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_1)) = value;
}
pub unsafe fn CNC_FONT_W32_TD_GetFontXSpacing_4() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_1));
}
pub unsafe fn CNC_FONT_W32_TD_SetWidthBlockPtr_5(mut ptr: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_0)) =
        (ptr as *mut libc::c_char);
}
pub unsafe fn CNC_FONT_W32_TD_GetWidthBlockPtr_6() -> *mut ::libc::c_void {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_0))
        as *mut ::libc::c_void);
}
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
pub unsafe fn MAX_7(mut a: u16, mut b: u16) -> u16 {
    return if ((b as i32) > (a as i32)) { b } else { a };
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Char_Pixel_Width_8(mut chr: libc::c_char) -> i32 {
    let mut width: i32 = 0_i32;
    width = ((((*((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_0))
        .offset(((chr as u8) as i32) as isize))) as u8) as i32)
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_1)));
    return (width);
}
pub unsafe fn String_Pixel_Width_9(mut string: *const libc::c_char) -> u32 {
    let mut width: u16 = 0_u16;
    let mut largest: u16 = 0_u16;
    if !(!(string).is_null()) {
        return ((0) as u32);
    }
    width = 0_u16;
    'loop_: while ((*string) != 0) {
        if (((*string) as i32) == (('\r' as libc::c_char) as i32)) {
            string.postfix_inc();
            largest = (unsafe { MAX_7(largest, width) });
            width = 0_u16;
        } else {
            width =
                ((width as i32) + (unsafe { Char_Pixel_Width_8((*string.postfix_inc())) })) as u16;
        }
    }
    largest = (unsafe { MAX_7(largest, width) });
    return ((largest) as u32);
}
pub unsafe fn Get_Next_Text_Print_XY_10(
    gp: *mut GraphicViewPortClass,
    mut offset: u32,
    mut x: *mut i32,
    mut y: *mut i32,
) {
    let mut buffwidth: i32 = 0_i32;
    if (offset != 0) {
        buffwidth = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*gp)) })
            + (unsafe { GraphicViewPortClass::Get_XAdd(&raw mut (*gp)) }));
        offset = (offset)
            .wrapping_sub(((unsafe { GraphicViewPortClass::Get_Offset(&raw mut (*gp)) }) as u32));
        (*x) = (((offset).wrapping_rem((buffwidth as u32))) as i32);
        (*y) = (((offset).wrapping_div((buffwidth as u32))) as i32);
    } else {
        (*x) = {
            (*y) = 0;
            (*y)
        };
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const FontWidthBlockPtr_0);
    std::cell::LazyCell::force(&*&raw const FontXSpacing_1);
}
