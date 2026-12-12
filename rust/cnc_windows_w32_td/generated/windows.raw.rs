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
pub unsafe fn MAX_0(mut a: u16, mut b: u16) -> u16 {
    return if ((b as i32) > (a as i32)) { b } else { a };
}
pub type anon_1 = u32;
pub const anon_1_WINDOWX: anon_1 = 0;
pub const anon_1_WINDOWY: anon_1 = 1;
pub const anon_1_WINDOWWIDTH: anon_1 = 2;
pub const anon_1_WINDOWHEIGHT: anon_1 = 3;
pub const anon_1_WINDOWFCOL: anon_1 = 4;
pub const anon_1_WINDOWBCOL: anon_1 = 5;
pub const anon_1_WINDOWCURSORX: anon_1 = 6;
pub const anon_1_WINDOWCURSORY: anon_1 = 7;
pub const anon_1_WINDOWMAX: anon_1 = 8;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {
    pub StubId: i32,
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).StubId).write(0_i32);
        (*this).StubId = 3;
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
pub static mut WindowList_2: std::cell::LazyCell<[[i32; 9]; 16]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 9]; 16] });
pub static mut FontWidth_3: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (8 as libc::c_char) });
pub static mut FontHeight_4: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (8 as libc::c_char) });
pub static mut FontXSpacing_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FontYSpacing_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FontWidthBlockPtr_7: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Common_8: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (' ' as libc::c_char),
            ('e' as libc::c_char),
            ('t' as libc::c_char),
            ('a' as libc::c_char),
            ('i' as libc::c_char),
            ('n' as libc::c_char),
            ('o' as libc::c_char),
            ('s' as libc::c_char),
            ('r' as libc::c_char),
            ('l' as libc::c_char),
            ('h' as libc::c_char),
            ('c' as libc::c_char),
            ('d' as libc::c_char),
            ('u' as libc::c_char),
            ('p' as libc::c_char),
            ('m' as libc::c_char),
        ]
    });
pub static mut Dipthong_9: std::cell::LazyCell<[[libc::c_char; 8]; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [
                ('t' as libc::c_char),
                ('a' as libc::c_char),
                ('s' as libc::c_char),
                ('i' as libc::c_char),
                ('o' as libc::c_char),
                (' ' as libc::c_char),
                ('w' as libc::c_char),
                ('b' as libc::c_char),
            ],
            [
                (' ' as libc::c_char),
                ('r' as libc::c_char),
                ('n' as libc::c_char),
                ('s' as libc::c_char),
                ('d' as libc::c_char),
                ('a' as libc::c_char),
                ('l' as libc::c_char),
                ('m' as libc::c_char),
            ],
            [
                ('h' as libc::c_char),
                (' ' as libc::c_char),
                ('i' as libc::c_char),
                ('e' as libc::c_char),
                ('o' as libc::c_char),
                ('r' as libc::c_char),
                ('a' as libc::c_char),
                ('s' as libc::c_char),
            ],
            [
                ('n' as libc::c_char),
                ('r' as libc::c_char),
                ('t' as libc::c_char),
                ('l' as libc::c_char),
                ('c' as libc::c_char),
                (' ' as libc::c_char),
                ('s' as libc::c_char),
                ('y' as libc::c_char),
            ],
            [
                ('n' as libc::c_char),
                ('s' as libc::c_char),
                ('t' as libc::c_char),
                ('c' as libc::c_char),
                ('l' as libc::c_char),
                ('o' as libc::c_char),
                ('e' as libc::c_char),
                ('r' as libc::c_char),
            ],
            [
                (' ' as libc::c_char),
                ('d' as libc::c_char),
                ('t' as libc::c_char),
                ('g' as libc::c_char),
                ('e' as libc::c_char),
                ('s' as libc::c_char),
                ('i' as libc::c_char),
                ('o' as libc::c_char),
            ],
            [
                ('n' as libc::c_char),
                ('r' as libc::c_char),
                (' ' as libc::c_char),
                ('u' as libc::c_char),
                ('f' as libc::c_char),
                ('m' as libc::c_char),
                ('s' as libc::c_char),
                ('w' as libc::c_char),
            ],
            [
                (' ' as libc::c_char),
                ('t' as libc::c_char),
                ('e' as libc::c_char),
                ('p' as libc::c_char),
                ('.' as libc::c_char),
                ('i' as libc::c_char),
                ('c' as libc::c_char),
                ('a' as libc::c_char),
            ],
            [
                ('e' as libc::c_char),
                (' ' as libc::c_char),
                ('o' as libc::c_char),
                ('i' as libc::c_char),
                ('a' as libc::c_char),
                ('d' as libc::c_char),
                ('u' as libc::c_char),
                ('r' as libc::c_char),
            ],
            [
                (' ' as libc::c_char),
                ('l' as libc::c_char),
                ('a' as libc::c_char),
                ('e' as libc::c_char),
                ('i' as libc::c_char),
                ('y' as libc::c_char),
                ('o' as libc::c_char),
                ('d' as libc::c_char),
            ],
            [
                ('e' as libc::c_char),
                ('i' as libc::c_char),
                ('a' as libc::c_char),
                (' ' as libc::c_char),
                ('o' as libc::c_char),
                ('t' as libc::c_char),
                ('r' as libc::c_char),
                ('u' as libc::c_char),
            ],
            [
                ('e' as libc::c_char),
                ('t' as libc::c_char),
                ('o' as libc::c_char),
                ('a' as libc::c_char),
                ('k' as libc::c_char),
                ('h' as libc::c_char),
                ('l' as libc::c_char),
                ('r' as libc::c_char),
            ],
            [
                (' ' as libc::c_char),
                ('e' as libc::c_char),
                ('i' as libc::c_char),
                ('u' as libc::c_char),
                (',' as libc::c_char),
                ('.' as libc::c_char),
                ('o' as libc::c_char),
                ('a' as libc::c_char),
            ],
            [
                ('n' as libc::c_char),
                ('s' as libc::c_char),
                ('r' as libc::c_char),
                ('c' as libc::c_char),
                ('t' as libc::c_char),
                ('l' as libc::c_char),
                ('a' as libc::c_char),
                ('i' as libc::c_char),
            ],
            [
                ('l' as libc::c_char),
                ('e' as libc::c_char),
                ('o' as libc::c_char),
                ('i' as libc::c_char),
                ('r' as libc::c_char),
                ('a' as libc::c_char),
                ('t' as libc::c_char),
                ('p' as libc::c_char),
            ],
            [
                ('e' as libc::c_char),
                ('a' as libc::c_char),
                ('o' as libc::c_char),
                ('i' as libc::c_char),
                ('p' as libc::c_char),
                (' ' as libc::c_char),
                ('b' as libc::c_char),
                ('m' as libc::c_char),
            ],
        ]
    });
pub static mut LogicPage_10: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut PrintCalls_26: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PrintText_27: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut PrintX_28: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PrintY_29: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PrintF_30: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PrintB_31: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FillCalls_32: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FillX1_33: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FillY1_34: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FillX2_35: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FillY2_36: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FillColor_37: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BlitCalls_38: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
impl GraphicViewPortClass {
    pub unsafe fn Print(
        this: *mut Self,
        mut string: *const libc::c_char,
        mut x_pixel: i32,
        mut y_pixel: i32,
        mut fcolor: i32,
        mut bcolor: i32,
    ) -> u32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintCalls_26)).postfix_inc();
        (unsafe {
            let ___dest: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintText_27)).as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
            strncpy_39(___dest, string, ___n)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintText_27))
            [((::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintX_28)) = x_pixel;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintY_29)) = y_pixel;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintF_30)) = fcolor;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintB_31)) = bcolor;
        return ((0) as u32);
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut color: u8,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FillCalls_32)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FillX1_33)) = sx;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FillY1_34)) = sy;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FillX2_35)) = dx;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FillY2_36)) = dy;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FillColor_37)) = (color as i32);
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Blit(
        this: *mut Self,
        dest: *mut GraphicViewPortClass,
        mut x_pixel: i32,
        mut y_pixel: i32,
        mut dx_pixel: i32,
        mut dy_pixel: i32,
        mut pixel_width: i32,
        mut pixel_height: i32,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitCalls_38)).postfix_inc();
        return (0);
    }
}
pub unsafe fn Char_Pixel_Width_40(mut chr: libc::c_char) -> i32 {
    let mut width: i32 = 0_i32;
    width = ((((*((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_7))
        .offset(((chr as u8) as i32) as isize))) as u8) as i32)
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_5)));
    return (width);
}
pub unsafe fn String_Pixel_Width_41(mut string: *const libc::c_char) -> u32 {
    let mut width: u16 = 0_u16;
    let mut largest: u16 = 0_u16;
    if !(!(string).is_null()) {
        return ((0) as u32);
    }
    width = 0_u16;
    'loop_: while ((*string) != 0) {
        if (((*string) as i32) == (('\r' as libc::c_char) as i32)) {
            string.postfix_inc();
            largest = (unsafe { MAX_0(largest, width) });
            width = 0_u16;
        } else {
            width =
                ((width as i32) + (unsafe { Char_Pixel_Width_40((*string.postfix_inc())) })) as u16;
        }
    }
    largest = (unsafe { MAX_0(largest, width) });
    return ((largest) as u32);
}
pub unsafe fn CNC_WINDOWS_W32_TD_Reset_42() {
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 9]; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_7)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_5)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_3)) = (8 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) = (8 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_10)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintCalls_26)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintText_27))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintX_28)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintY_29)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintF_30)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintB_31)) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintB_31))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintF_30))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintY_29))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FillCalls_32)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FillX1_33)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FillY1_34)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FillX2_35)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FillY2_36)) = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FillColor_37)) = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FillColor_37))
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FillY2_36))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FillX2_35))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FillY1_34))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitCalls_38)) = 0;
}
pub unsafe fn CNC_WINDOWS_W32_TD_SetWidthBlock_43(mut ptr: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidthBlockPtr_7)) =
        (ptr as *mut libc::c_char);
}
pub unsafe fn CNC_WINDOWS_W32_TD_SetFontXSpacing_44(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_5)) = value;
}
pub unsafe fn CNC_WINDOWS_W32_TD_SetFontYSpacing_45(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6)) = value;
}
pub unsafe fn CNC_WINDOWS_W32_TD_SetLogicPage_46(mut ptr: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_10)) =
        (ptr as *mut GraphicViewPortClass);
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintCalls_47() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintCalls_26));
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintLastText_48(mut buf: *mut libc::c_char, mut cap: i32) {
    (unsafe {
        strncpy_39(
            buf,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut PrintText_27)).as_mut_ptr())
                .cast_const(),
            (((cap) - (1)) as usize),
        )
    });
    (*buf.offset(((cap) - (1)) as isize)) = ('\0' as libc::c_char);
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintLastX_49() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintX_28));
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintLastY_50() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintY_29));
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintLastF_51() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintF_30));
}
pub unsafe fn CNC_WINDOWS_W32_TD_PrintLastB_52() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PrintB_31));
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillCalls_53() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FillCalls_32));
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillLastX1_54() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FillX1_33));
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillLastY1_55() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FillY1_34));
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillLastX2_56() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FillX2_35));
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillLastY2_57() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FillY2_36));
}
pub unsafe fn CNC_WINDOWS_W32_TD_FillLastColor_58() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FillColor_37));
}
pub unsafe fn CNC_WINDOWS_W32_TD_BlitCalls_59() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitCalls_38));
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn MAX_60(mut a: i32, mut b: i32) -> i32 {
    return if ((b) > (a)) { b } else { a };
}
pub unsafe fn MIN_61(mut a: i32, mut b: i32) -> i32 {
    return if ((b) < (a)) { b } else { a };
}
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
pub static mut ScrollCounter_62: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Line_63: std::cell::LazyCell<[libc::c_char; 84]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 84] });
pub static mut Pos_64: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut PPos_65: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut WPos_66: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MainSource_67: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut AltSource_68: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Char_69: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 2] });
pub static mut Stack_70: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut WordWrapFlag_71: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut MoreSpace_72: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 7 });
pub static mut MoreFColor_73: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MoreBColor_74: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WindowColumns_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 40 });
pub static mut WindowLines_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 25 });
pub static mut WindowWidth_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 40 });
pub static mut WinB_14: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut WinC_15: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 1_u32 });
pub static mut WinX_16: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut WinY_17: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut WinCx_18: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut WinCy_19: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut WinH_20: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 25_u32 });
pub static mut WinW_21: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 40_u32 });
pub static mut Window_22: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut MoreOn_23: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut TXT_MoreText_24: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (c"--More--".as_ptr()).cast_mut() });
pub static mut Window_More_Ptr_25: std::cell::LazyCell<
    Option<unsafe fn(*const libc::c_char, i32, i32, i32)>,
> = std::cell::LazyCell::new(|| unsafe { Some(Standard_More_Prompt_75) });
pub unsafe fn Standard_More_Prompt_75(
    mut prompt: *const libc::c_char,
    mut space: i32,
    mut fcolor: i32,
    mut bcolor: i32,
) {
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut moresize: i32 = 0_i32;
    moresize = (((space) - (1))
        * (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_3)) as i32)
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_5))));
    x = (((((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_16))
        .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_21))))
        << (3))
        .wrapping_sub((moresize as u32))) as i32);
    y = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_17)).wrapping_add(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)).wrapping_sub(1_u32))
            .wrapping_mul(
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32)
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6)))
                    as u32),
            ),
    )) as i32);
    (unsafe {
        let _fcolor: i32 = if (fcolor != 0) {
            fcolor
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut Window_22)) as usize]
                [(anon_1_WINDOWBCOL) as usize]
        };
        let _bcolor: i32 = if (bcolor != 0) {
            bcolor
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut Window_22)) as usize]
                [(anon_1_WINDOWFCOL) as usize]
        };
        GraphicViewPortClass::Print(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_10))),
            prompt,
            x,
            y,
            _fcolor,
            _bcolor,
        )
    });
    (unsafe {
        let _sx: i32 = x;
        let _sy: i32 = y;
        let _dx: i32 = (((x) + (moresize)) - (1));
        let _dy: i32 = (((y)
            + (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32)
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6))))
            - (1));
        GraphicViewPortClass::Fill_Rect(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_10))),
            _sx,
            _sy,
            _dx,
            _dy,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinB_14)) as u8),
        )
    });
}
pub unsafe fn Set_More_Prompt_76(
    mut prompt: *const libc::c_char,
    mut space: i32,
    mut fcolor: i32,
    mut bcolor: i32,
) {
    if !(prompt).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TXT_MoreText_24)) =
            (prompt as *mut libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreSpace_72)) = space;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreFColor_73)) = fcolor;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreBColor_74)) = bcolor;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TXT_MoreText_24)) =
            (c"<MORE>".as_ptr()).cast_mut();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreSpace_72)) = 7;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreFColor_73)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreBColor_74)) = 0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreBColor_74))
        };
    }
}
pub unsafe fn Set_More_On_77() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreOn_23)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScrollCounter_62)) = 0;
}
pub unsafe fn Set_More_Off_78() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreOn_23)) = 0;
}
pub unsafe fn Change_Window_79(mut windnum: i32) -> i32 {
    let mut oldwindow: i32 = 0_i32;
    let mut data: *mut i32 = std::ptr::null_mut();
    oldwindow = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Window_22)) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Window_22)) = (windnum as u32);
    data = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))[(windnum) as usize]
        [(0) as usize] as *mut i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_16)) = ((*data.postfix_inc()) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_17)) = ((*data.postfix_inc()) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_21)) = ((*data.postfix_inc()) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_20)) = ((*data.postfix_inc()) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinC_15)) = ((*data.postfix_inc()) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinB_14)) = ((*data.postfix_inc()) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) = ((*data.postfix_inc()) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)) = ((*data.postfix_inc()) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScrollCounter_62)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) =
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)).wrapping_div(
            ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_3)) as i32)
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_5)))
                as u32),
        )) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowLines_12)) =
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_20)).wrapping_sub(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6)) as u32),
        ))
        .wrapping_div(
            ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32)
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6)))
                as u32),
        )) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowWidth_13)) =
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_21)) << (3)) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowColumns_11)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowWidth_13))
            / (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_3)) as i32)
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_5))));
    return (oldwindow);
}
pub unsafe fn Change_New_Window_80(mut windnum: i32) -> i32 {
    let mut oldwindow: i32 = 0_i32;
    oldwindow = (unsafe { Change_Window_79(windnum) });
    (unsafe { New_Window_81() });
    return (oldwindow);
}
pub unsafe fn New_Window_81() {
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut w: i32 = 0_i32;
    let mut h: i32 = 0_i32;
    x = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_16)) << (3)) as i32);
    y = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_17)) as i32);
    w = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_16))
        .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_21))))
        << (3)) as i32);
    h = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_17))
        .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_20)))) as i32);
    (unsafe {
        GraphicViewPortClass::Fill_Rect(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_10))),
            x,
            y,
            ((w) - (1)),
            ((h) - (1)),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinB_14)) as u8),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) = ({
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66))
    } as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScrollCounter_62)) = 0;
}
pub unsafe fn Window_Int_Print_82(mut num: i32) {
    (unsafe { Window_Print_83(c"%d".as_ptr(), Box::new([(num).into()])) });
}
pub unsafe fn Window_Print_83(mut string: *const libc::c_char, __args: Box<[VaArg]>) {
    let mut oldcx: i32 = 0_i32;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut c: libc::c_char = (0 as libc::c_char);
    let mut buffer: [libc::c_char; 10] = [(0 as libc::c_char); 10];
    let mut old_c: i32 = 0_i32;
    let mut old_b: i32 = 0_i32;
    let mut arg: *const VaArg = ::std::ptr::null();
    arg = __args.as_ptr();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WordWrapFlag_71)) = (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Pos_64)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PPos_65)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PPos_65))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))[(0) as usize] = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))[(1) as usize] =
            (0 as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))[(1) as usize]
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainSource_67)) =
        ((&(*string.offset((0) as isize)) as *const libc::c_char) as *const libc::c_char
            as *mut libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AltSource_68)) = std::ptr::null_mut();
    old_c = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinC_15)) as i32);
    old_b = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinB_14)) as i32);
    'loop_: while true {
        c = (unsafe { Fetch_Char_84() });
        if !(c != 0) {
            break;
        }
        if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut AltSource_68)).is_null()) {
            if ((c as i32) == (('%' as libc::c_char) as i32)) {
                'switch: {
                    match {
                        (unsafe {
                            tolower_85(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))
                                    [(0) as usize] as i32),
                            )
                        })
                    } {
                        __v if __v == (('s' as libc::c_char) as i32) => {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut AltSource_68)) =
                                arg.arg::<*mut libc::c_char>();
                            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut AltSource_68))
                                .is_null()
                            {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Stack_70)) =
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))
                                        [(1) as usize];
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))
                                    [(0) as usize] = {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))
                                        [(1) as usize] = ('\0' as libc::c_char);
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))
                                        [(1) as usize]
                                };
                                c = (unsafe { Fetch_Char_84() });
                            }
                            break 'switch;
                        }
                        __v if __v == (('d' as libc::c_char) as i32) => {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut AltSource_68)) =
                                buffer.as_mut_ptr();
                            (unsafe {
                                sprintf_86(
                                    buffer.as_mut_ptr(),
                                    c"%d".as_ptr(),
                                    Box::new([(arg.arg::<i32>()).into()]),
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Stack_70)) =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))
                                    [(1) as usize];
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))
                                [(0) as usize] = {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))
                                    [(1) as usize] = ('\0' as libc::c_char);
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))
                                    [(1) as usize]
                            };
                            c = (unsafe { Fetch_Char_84() });
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
            }
        }
        switch!(match (c as i32) {
            __v if __v == 25 => {
                (unsafe { Flush_Line_87() });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) =
                    ((unsafe { Fetch_Char_84() }) as i32);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) = (unsafe {
                    MAX_60(0, (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)))
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) = (unsafe {
                    MIN_61(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowColumns_11)) - (1)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) =
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66))
                        * (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_3)) as i32)
                            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_5))))
                        as u32);
                break;
            }
            __v if __v == 26 => {
                (unsafe { Flush_Line_87() });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)) =
                    ((unsafe { Fetch_Char_84() }) as u32);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)) = ((unsafe {
                    MIN_61(
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowLines_12)) as i32)
                            - (1)),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)) as i32),
                    )
                })
                    as u32);
                break;
            }
            __v if __v == 1 => {
                (unsafe { Flush_Line_87() });
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Window_More_Ptr_25)).is_none() {
                    (unsafe {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Window_More_Ptr_25))
                            .unwrap()(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TXT_MoreText_24))
                                .cast_const(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreSpace_72)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreFColor_73)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreBColor_74)),
                        )
                    });
                }
                break;
            }
            __v if __v == 12 => {
                (unsafe { New_Window_81() });
                break;
            }
            __v if __v == ((13) | (4096)) => {
                (unsafe { Flush_Line_87() });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScrollCounter_62)).postfix_inc();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) = 0_u32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)).postfix_inc();
                break;
            }
            __v if __v == 2 => {
                (unsafe { Flush_Line_87() });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WinB_14)) =
                    ((unsafe { Fetch_Char_84() }) as u32);
                break;
            }
            __v if __v == 6 => {
                (unsafe { Flush_Line_87() });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WinC_15)) =
                    ((unsafe { Fetch_Char_84() }) as u32);
                break;
            }
            __v if __v == ((9) | (4096)) => {
                (unsafe { Flush_Line_87() });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) =
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) + (8)) & (65528))
                        - (1));
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66))
                    >= (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowColumns_11)))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) = 0;
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) =
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66))
                        * (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_3)) as i32)
                            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_5))))
                        as u32);
                break;
            }
            __v if __v == 20 => {
                (unsafe { Flush_Line_87() });
                oldcx = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) as i32);
                x = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_16)) << (3)) as i32);
                y = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_17)).wrapping_add(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)).wrapping_mul(
                        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32)
                            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6)))
                            as u32),
                    )),
                )) as i32);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) =
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) + (8)) & (65528))
                        - (1));
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66))
                    >= (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowColumns_11)))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) = ({
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) = 0;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66))
                    }
                        as u32);
                    (unsafe {
                        let _sx: i32 = ((x) + (oldcx));
                        let _sy: i32 = y;
                        let _dx: i32 = (((x)
                            + (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowWidth_13)))
                            - (1));
                        let _dy: i32 = (((y)
                            + (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))
                                as i32)
                                + (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FontYSpacing_6,
                                ))))
                            - (1));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_10,
                            ))),
                            _sx,
                            _sy,
                            _dx,
                            _dy,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinB_14)) as u8),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScrollCounter_62))
                        .postfix_inc();
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)).postfix_inc();
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66))
                            * (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_3))
                                as i32)
                                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_5))))
                            as u32);
                    (unsafe {
                        let _sx: i32 = ((x) + (oldcx));
                        let _sy: i32 = y;
                        let _dx: i32 = ((((x as u32).wrapping_add(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)),
                        ))
                        .wrapping_sub(1_u32)) as i32);
                        let _dy: i32 = (((y)
                            + (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))
                                as i32)
                                + (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FontYSpacing_6,
                                ))))
                            - (1));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_10,
                            ))),
                            _sx,
                            _sy,
                            _dx,
                            _dy,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinB_14)) as u8),
                        )
                    });
                }
                break;
            }
            __v if __v == ((27) | (4096)) => {
                c = (127 as libc::c_char);
            }
            _ => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PPos_65)) +=
                    (unsafe { Char_Pixel_Width_40(c) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63))
                    [((*std::cell::LazyCell::force_mut(&mut *&raw mut Pos_64)).postfix_inc())
                        as usize] = c;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut Pos_64)) as usize] =
                    ('\0' as libc::c_char);
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)).wrapping_add(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut PPos_65)) as u32),
                )) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowWidth_13)) as u32))
                {
                    (unsafe { Flush_Line_87() });
                }
                break;
            }
        });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Pos_64)) != 0) {
        (unsafe { Flush_Line_87() });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut Window_22)) as usize]
        [(anon_1_WINDOWCURSORX) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut Window_22)) as usize]
        [(anon_1_WINDOWCURSORY) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut Window_22)) as usize]
        [(anon_1_WINDOWFCOL) as usize] = ({
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WinC_15)) = (old_c as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WinC_15))
    } as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut Window_22)) as usize]
        [(anon_1_WINDOWBCOL) as usize] = ({
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WinB_14)) = (old_b as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WinB_14))
    } as i32);
}
pub unsafe fn Scroll_Window_88() {
    let mut y: i32 = 0_i32;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScrollCounter_62))
        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowLines_12)) - (1)))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut MoreOn_23)) != 0)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScrollCounter_62)) = 0;
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Window_More_Ptr_25)).is_none() {
            (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Window_More_Ptr_25)).unwrap()(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut TXT_MoreText_24)).cast_const(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreSpace_72)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreFColor_73)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MoreBColor_74)),
                )
            });
        }
    }
    y = (((((*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_20)).wrapping_div(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32)
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6))) as u32),
    ))
    .wrapping_sub(1_u32))
    .wrapping_mul(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32)
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6))) as u32),
    )) as i32);
    (unsafe {
        let _dest: *mut GraphicViewPortClass =
            &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_10)));
        let _x_pixel: i32 =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_16)) << (3)) as i32);
        let _y_pixel: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_17))
            .wrapping_add(
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32)
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6)))
                    as u32),
            )) as i32);
        let _dx_pixel: i32 =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_16)) << (3)) as i32);
        let _dy_pixel: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_17)) as i32);
        let _pixel_height: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_20))
            .wrapping_sub(
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32)
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6)))
                    as u32),
            )) as i32);
        GraphicViewPortClass::Blit(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_10))),
            _dest,
            _x_pixel,
            _y_pixel,
            _dx_pixel,
            _dy_pixel,
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_21)) << (3)) as i32),
            _pixel_height,
        )
    });
    (unsafe {
        let _sx: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_16)) << (3)) as i32);
        let _sy: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_17))
            .wrapping_add((y as u32))) as i32);
        let _dx: i32 = (((((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_16))
            .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_21))))
            << (3))
            .wrapping_sub(1_u32)) as i32);
        let _dy: i32 = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_17))
            .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_20))))
        .wrapping_sub(1_u32)) as i32);
        GraphicViewPortClass::Fill_Rect(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_10))),
            _sx,
            _sy,
            _dx,
            _dy,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinB_14)) as u8),
        )
    });
}
pub unsafe fn Flush_Line_87() {
    let mut breakit: i32 = 0_i32;
    let mut breaksize: i32 = 0_i32;
    let mut breakwidth: i32 = 0_i32;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut breakpoint: i32 = 0_i32;
    let mut breakchar: libc::c_char = (0 as libc::c_char);
    let mut index: i32 = 0_i32;
    'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19))
        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowLines_12)) as u32))
    {
        (unsafe { Scroll_Window_88() });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19))
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowLines_12)) as u32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)).postfix_dec();
        }
    }
    x = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut WinX_16)) << (3))
        .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)))) as i32);
    y = (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinY_17)).wrapping_add(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)).wrapping_mul(
            ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4)) as i32)
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6)))
                as u32),
        )),
    )) as i32);
    breakwidth = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowWidth_13));
    breakpoint = (*std::cell::LazyCell::force_mut(&mut *&raw mut Pos_64));
    breaksize = (*std::cell::LazyCell::force_mut(&mut *&raw mut PPos_65));
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18))
        .wrapping_add((breaksize as u32)))
        > (breakwidth as u32))
    {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScrollCounter_62))
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowLines_12)) - (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut MoreOn_23)) != 0)
        {
            breakwidth -= ((*std::cell::LazyCell::force_mut(&mut *&raw mut MoreSpace_72))
                * (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontWidth_3)) as i32)
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_5))));
        }
        breakwidth = ((breakwidth as u32)
            .wrapping_sub((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18))))
            as i32;
        breakit = 0;
        index = ((breakpoint) - (1));
        'loop_: while ((index) > (0)) {
            'for_body: {
                breakchar =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63))[(index) as usize];
                breaksize -= (unsafe { Char_Pixel_Width_40(breakchar) });
                if !(breakit != 0) {
                    if ((breaksize) <= (breakwidth)) {
                        breakit = index;
                    }
                }
                if (breakit != 0) && ((breakchar as i32) == (32)) {
                    breakpoint = index;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WordWrapFlag_71)) =
                        (0 as libc::c_char);
                    break 'loop_;
                }
            }
            index.postfix_dec();
        }
        if !(index != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) != 0)
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut WordWrapFlag_71)) != 0))
            {
                breakpoint = {
                    breaksize = 0;
                    breaksize
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WordWrapFlag_71)) =
                    (1 as libc::c_char);
            } else {
                breakpoint = breakit;
            }
        }
    }
    breakchar = (*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63))[(breakpoint) as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63))[(breakpoint) as usize] =
        ('\0' as libc::c_char);
    (unsafe {
        GraphicViewPortClass::Print(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_10))),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63)).as_mut_ptr()).cast_const(),
            x,
            y,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinC_15)) as i32),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinB_14)) as i32),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)).wrapping_add((breaksize as u32));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63))[(breakpoint) as usize] = breakchar;
    if ((breakchar as i32) == (32)) {
        breakpoint.postfix_inc();
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63))[(breakpoint) as usize] as i32)
        == (32))
    {
        breakpoint.postfix_inc();
    }
    (unsafe {
        let ___dest: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63)).as_mut_ptr();
        let ___src: *const libc::c_char =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63))[(breakpoint) as usize]
                as *mut libc::c_char)
                .cast_const();
        strcpy_89(___dest, ___src)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Pos_64)) = ((libc::strlen(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63)).as_mut_ptr()).cast_const(),
    )) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PPos_65)) = ((unsafe {
        String_Pixel_Width_41(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Line_63)).as_mut_ptr()).cast_const(),
        )
    }) as i32);
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Pos_64)) != 0)
        || ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18))
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowWidth_13)) as u32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCx_18)) = ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66)) = 0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WPos_66))
        } as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WinCy_19)).postfix_inc();
        (unsafe { Flush_Line_87() });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScrollCounter_62)).postfix_inc();
    }
}
pub unsafe fn In_Char_90(mut str: *mut libc::c_char) {
    let mut c: libc::c_char = (0 as libc::c_char);
    let mut next: libc::c_char = (0 as libc::c_char);
    c = {
        next = ('\0' as libc::c_char);
        next
    };
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut AltSource_68)).is_null() {
        if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut AltSource_68))) as i32)
            == (('\0' as libc::c_char) as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AltSource_68)) = std::ptr::null_mut();
            c = (*std::cell::LazyCell::force_mut(&mut *&raw mut Stack_70));
        } else {
            c = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut AltSource_68)).postfix_inc());
        }
    }
    if (!(c != 0)) && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut MainSource_67)).is_null()) {
        if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut MainSource_67))) as i32)
            == (('\0' as libc::c_char) as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MainSource_67)) = std::ptr::null_mut();
        } else {
            c = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut MainSource_67)).postfix_inc());
        }
    }
    if (((c as i32) & (128)) != 0) {
        c = ((c as i32) & 127) as libc::c_char;
        next = (((c as i32) & ((7 as libc::c_char) as i32)) as libc::c_char);
        c = ((((c as i32) & ((120 as libc::c_char) as i32)) >> (3)) as libc::c_char);
        next = (*std::cell::LazyCell::force_mut(&mut *&raw mut Dipthong_9))[(c) as usize]
            [(next) as usize];
        c = (*std::cell::LazyCell::force_mut(&mut *&raw mut Common_8))[(c) as usize];
    }
    (*str.postfix_inc()) = c;
    (*str) = next;
}
pub unsafe fn Fetch_Char_84() -> libc::c_char {
    let mut c: libc::c_char = (0 as libc::c_char);
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))[(0) as usize] != 0) {
        (unsafe {
            In_Char_90(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))[(0) as usize]
                    as *mut libc::c_char),
            )
        });
    }
    c = (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))[(0) as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))[(0) as usize] =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))[(1) as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))[(1) as usize] =
        ('\0' as libc::c_char);
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))[(0) as usize] != 0) {
        (unsafe {
            In_Char_90(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Char_69))[(0) as usize]
                    as *mut libc::c_char),
            )
        });
    }
    return (c);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const WindowList_2);
    std::cell::LazyCell::force(&*&raw const FontWidth_3);
    std::cell::LazyCell::force(&*&raw const FontHeight_4);
    std::cell::LazyCell::force(&*&raw const FontXSpacing_5);
    std::cell::LazyCell::force(&*&raw const FontYSpacing_6);
    std::cell::LazyCell::force(&*&raw const FontWidthBlockPtr_7);
    std::cell::LazyCell::force(&*&raw const Common_8);
    std::cell::LazyCell::force(&*&raw const Dipthong_9);
    std::cell::LazyCell::force(&*&raw const LogicPage_10);
    std::cell::LazyCell::force(&*&raw const PrintCalls_26);
    std::cell::LazyCell::force(&*&raw const PrintText_27);
    std::cell::LazyCell::force(&*&raw const PrintX_28);
    std::cell::LazyCell::force(&*&raw const PrintY_29);
    std::cell::LazyCell::force(&*&raw const PrintF_30);
    std::cell::LazyCell::force(&*&raw const PrintB_31);
    std::cell::LazyCell::force(&*&raw const FillCalls_32);
    std::cell::LazyCell::force(&*&raw const FillX1_33);
    std::cell::LazyCell::force(&*&raw const FillY1_34);
    std::cell::LazyCell::force(&*&raw const FillX2_35);
    std::cell::LazyCell::force(&*&raw const FillY2_36);
    std::cell::LazyCell::force(&*&raw const FillColor_37);
    std::cell::LazyCell::force(&*&raw const BlitCalls_38);
    std::cell::LazyCell::force(&*&raw const ScrollCounter_62);
    std::cell::LazyCell::force(&*&raw const Line_63);
    std::cell::LazyCell::force(&*&raw const Pos_64);
    std::cell::LazyCell::force(&*&raw const PPos_65);
    std::cell::LazyCell::force(&*&raw const WPos_66);
    std::cell::LazyCell::force(&*&raw const MainSource_67);
    std::cell::LazyCell::force(&*&raw const AltSource_68);
    std::cell::LazyCell::force(&*&raw const Char_69);
    std::cell::LazyCell::force(&*&raw const Stack_70);
    std::cell::LazyCell::force(&*&raw const WordWrapFlag_71);
    std::cell::LazyCell::force(&*&raw const MoreSpace_72);
    std::cell::LazyCell::force(&*&raw const MoreFColor_73);
    std::cell::LazyCell::force(&*&raw const MoreBColor_74);
    std::cell::LazyCell::force(&*&raw const WindowColumns_11);
    std::cell::LazyCell::force(&*&raw const WindowLines_12);
    std::cell::LazyCell::force(&*&raw const WindowWidth_13);
    std::cell::LazyCell::force(&*&raw const WinB_14);
    std::cell::LazyCell::force(&*&raw const WinC_15);
    std::cell::LazyCell::force(&*&raw const WinX_16);
    std::cell::LazyCell::force(&*&raw const WinY_17);
    std::cell::LazyCell::force(&*&raw const WinCx_18);
    std::cell::LazyCell::force(&*&raw const WinCy_19);
    std::cell::LazyCell::force(&*&raw const WinH_20);
    std::cell::LazyCell::force(&*&raw const WinW_21);
    std::cell::LazyCell::force(&*&raw const Window_22);
    std::cell::LazyCell::force(&*&raw const MoreOn_23);
    std::cell::LazyCell::force(&*&raw const TXT_MoreText_24);
    std::cell::LazyCell::force(&*&raw const Window_More_Ptr_25);
}
