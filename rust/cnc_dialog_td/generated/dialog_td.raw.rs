extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BoxStyleType {
    pub Filler: i32,
    pub Shadow: i32,
    pub Highlight: i32,
    pub Corner: i32,
}
pub type BoxStyleEnum = u8;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_BLUE_UP: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_RAISED_ARROW: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DOWN: BoxStyleEnum = 6;
pub const BoxStyleEnum_BOXSTYLE_GREEN_RAISED: BoxStyleEnum = 7;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DIS_DOWN: BoxStyleEnum = 8;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DIS_RAISED: BoxStyleEnum = 9;
pub const BoxStyleEnum_BOXSTYLE_GREEN_BOX: BoxStyleEnum = 10;
pub const BoxStyleEnum_BOXSTYLE_GREEN_BORDER: BoxStyleEnum = 11;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 12;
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
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (unsafe { CNC_Record_FillRect_2(x1, y1, x2, y2, color) });
    }
    pub unsafe fn Draw_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (unsafe { CNC_Record_DrawRect_3(x1, y1, x2, y2, color) });
    }
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (unsafe { CNC_Record_DrawLine_4(x1, y1, x2, y2, color) });
    }
    pub unsafe fn Put_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut color: i32) {
        (unsafe { CNC_Record_PutPixel_5(x, y, color) });
    }
    pub unsafe fn Print(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut x: u32,
        mut y: u32,
        mut fore: i32,
        mut back: i32,
    ) {
        (unsafe { CNC_Record_Print_6(text, x, y, fore, back) });
    }
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*this).Width;
    }
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*this).Height;
    }
}
pub unsafe fn Set_Logic_Page_10(page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    (unsafe { CNC_Record_LogicPage_11() });
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9)) = (page);
    return old;
}
pub unsafe fn Set_Logic_Page_12(mut page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    (unsafe { CNC_Record_LogicPage_11() });
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9)) = page;
    return old;
}
pub unsafe fn Conditional_Hide_Mouse_13(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    (unsafe { CNC_Record_HideMouse_14(x1, y1, x2, y2) });
}
pub unsafe fn Conditional_Show_Mouse_15() {
    (unsafe { CNC_Record_ShowMouse_16() });
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MixFileClass {}
impl MixFileClass {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        (unsafe { CNC_Record_Retrieve_17(filename) });
        return (1 as *const ::libc::c_void);
    }
}
pub unsafe fn CC_Texture_Fill_18(
    mut shape: *const ::libc::c_void,
    mut shape_num: i32,
    mut x: i32,
    mut y: i32,
    mut width: i32,
    mut height: i32,
) {
    (unsafe { CNC_Record_TextureFill_19(shape, shape_num, x, y, width, height) });
}
pub unsafe fn Set_Font_35(mut font: *const ::libc::c_void) {
    (unsafe { CNC_Record_SetFont_36(font) });
}
pub unsafe fn Set_Font_Palette_37(mut palette: *mut u8) {
    (unsafe { CNC_Record_SetFontPalette_38((palette).cast_const()) });
}
pub unsafe fn Char_Pixel_Width_39(mut _a0: libc::c_char) -> i32 {
    return 6;
}
pub unsafe fn String_Pixel_Width_40(mut text: *const libc::c_char) -> i32 {
    let mut width: i32 = 0;
    'loop_: while ((*text.postfix_inc()) != 0) {
        width += 6;
    }
    return width;
}
pub unsafe fn Text_String_41(mut string: i32) -> *const libc::c_char {
    let mut out: *mut libc::c_char =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_42)).as_mut_ptr();
    let mut value: i32 = string;
    if ((value) < (0)) {
        (*out.postfix_inc()) = ('-' as libc::c_char);
        value = -value;
    }
    let mut digits: [libc::c_char; 12] = [(0 as libc::c_char); 12];
    let mut count: i32 = 0;
    if ((value) == (0)) {
        digits[(count.postfix_inc()) as usize] = ('0' as libc::c_char);
    }
    'loop_: while (value != 0) {
        digits[(count.postfix_inc()) as usize] =
            (((('0' as libc::c_char) as i32) + ((value) % (10))) as libc::c_char);
        value /= 10;
    }
    'loop_: while (count != 0) {
        (*out.postfix_inc()) = digits[(*count.prefix_dec()) as usize];
    }
    (*out) = ('\0' as libc::c_char);
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_42)).as_mut_ptr()).cast_const();
}
static mut buffer_42: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
pub unsafe fn Dialog_Box_43(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (unsafe { Draw_Box_44(x, y, w, h, BoxStyleEnum_BOXSTYLE_GREEN_BORDER, true) });
}
pub unsafe fn Draw_Box_44(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut up: BoxStyleEnum,
    mut filled: bool,
) {
    w.postfix_dec();
    h.postfix_dec();
    let style: *const BoxStyleType =
        &(*std::cell::LazyCell::force_mut(&mut *&raw mut ButtonColors_45))[(up) as usize];
    if filled {
        if (((*style).Filler) == (141)) {
            (unsafe {
                CC_Texture_Fill_18(
                    (unsafe { MixFileClass::Retrieve(c"BTEXTURE.SHP".as_ptr()) }),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_1)) as i32),
                    x,
                    y,
                    w,
                    h,
                )
            });
        } else {
            (unsafe {
                let _x1: i32 = x;
                let _y1: i32 = y;
                let _x2: i32 = ((x) + (w));
                let _y2: i32 = ((y) + (h));
                GraphicViewPortClass::Fill_Rect(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))),
                    _x1,
                    _y1,
                    _x2,
                    _y2,
                    (*style).Filler,
                )
            });
        }
    }
    'switch: {
        match { (up as i32) } {
            __v if __v == ((BoxStyleEnum_BOXSTYLE_GREEN_BOX) as i32) => {
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = ((x) + (w));
                    let _y2: i32 = ((y) + (h));
                    GraphicViewPortClass::Draw_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Highlight,
                    )
                });
                break 'switch;
            }
            __v if __v == ((BoxStyleEnum_BOXSTYLE_GREEN_BORDER) as i32) => {
                (unsafe {
                    let _x1: i32 = ((x) + (1));
                    let _y1: i32 = ((y) + (1));
                    let _x2: i32 = (((x) + (w)) - (1));
                    let _y2: i32 = (((y) + (h)) - (1));
                    GraphicViewPortClass::Draw_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Highlight,
                    )
                });
                break 'switch;
            }
            _ => {
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = ((y) + (h));
                    let _x2: i32 = ((x) + (w));
                    let _y2: i32 = ((y) + (h));
                    GraphicViewPortClass::Draw_Line(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Shadow,
                    )
                });
                (unsafe {
                    let _x1: i32 = ((x) + (w));
                    let _y1: i32 = y;
                    let _x2: i32 = ((x) + (w));
                    let _y2: i32 = ((y) + (h));
                    GraphicViewPortClass::Draw_Line(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Shadow,
                    )
                });
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = ((x) + (w));
                    let _y2: i32 = y;
                    GraphicViewPortClass::Draw_Line(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Highlight,
                    )
                });
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = x;
                    let _y2: i32 = ((y) + (h));
                    GraphicViewPortClass::Draw_Line(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*style).Highlight,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Put_Pixel(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))),
                        x,
                        ((y) + (h)),
                        (*style).Corner,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Put_Pixel(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))),
                        ((x) + (w)),
                        y,
                        (*style).Corner,
                    )
                });
                break 'switch;
            }
        }
    };
}
static mut ButtonColors_45: std::cell::LazyCell<[BoxStyleType; 12]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            BoxStyleType {
                Filler: 14,
                Shadow: 15,
                Highlight: 13,
                Corner: 14,
            },
            BoxStyleType {
                Filler: 14,
                Shadow: 13,
                Highlight: 15,
                Corner: 14,
            },
            BoxStyleType {
                Filler: 10,
                Shadow: 11,
                Highlight: 9,
                Corner: 10,
            },
            BoxStyleType {
                Filler: 13,
                Shadow: 15,
                Highlight: 12,
                Corner: 13,
            },
            BoxStyleType {
                Filler: 13,
                Shadow: 12,
                Highlight: 15,
                Corner: 14,
            },
            BoxStyleType {
                Filler: 14,
                Shadow: 13,
                Highlight: 15,
                Corner: 14,
            },
            BoxStyleType {
                Filler: 141,
                Shadow: 14,
                Highlight: 12,
                Corner: 13,
            },
            BoxStyleType {
                Filler: 141,
                Shadow: 12,
                Highlight: 14,
                Corner: 13,
            },
            BoxStyleType {
                Filler: 13,
                Shadow: 15,
                Highlight: 12,
                Corner: 13,
            },
            BoxStyleType {
                Filler: 13,
                Shadow: 12,
                Highlight: 14,
                Corner: 13,
            },
            BoxStyleType {
                Filler: 12,
                Shadow: 14,
                Highlight: 14,
                Corner: 12,
            },
            BoxStyleType {
                Filler: 12,
                Shadow: 14,
                Highlight: 14,
                Corner: 12,
            },
        ]
    });
pub unsafe fn Format_Window_String_46(
    mut string: *mut libc::c_char,
    mut maxlinelen: i32,
    width: *mut i32,
    height: *mut i32,
) -> i32 {
    let mut linelen: i32 = 0_i32;
    let mut lines: i32 = 0;
    (*width) = 0;
    (*height) = 0;
    if !(!(string).is_null()) {
        return (0);
    }
    'loop_: while ((*string) != 0) {
        linelen = 0;
        (*height) += (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_22)) as i32)
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_21)));
        lines.postfix_inc();
        'loop_: while (((linelen) < (maxlinelen))
            && (((*string) as i32) != (('\r' as libc::c_char) as i32)))
            && (((*string) as i32) != (('\0' as libc::c_char) as i32))
        {
            linelen += (unsafe { Char_Pixel_Width_39((*string.postfix_inc())) });
        }
        if ((linelen) >= (maxlinelen)) {
            'loop_: while ((((*string) as i32) != ((' ' as libc::c_char) as i32))
                && (((*string) as i32) != (('\r' as libc::c_char) as i32)))
                && (((*string) as i32) != (('\0' as libc::c_char) as i32))
            {
                linelen -= (unsafe { Char_Pixel_Width_39((*string.postfix_dec())) });
            }
        }
        if ((linelen) > (*width)) {
            (*width) = linelen;
        }
        if ((*string) != 0) {
            (*string.postfix_inc()) = ('\r' as libc::c_char);
        }
    }
    return (lines);
}
pub unsafe fn Window_Box_47(mut window: WindowNumberType, mut style: BoxStyleEnum) {
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut w: i32 = 0_i32;
    let mut h: i32 = 0_i32;
    let mut border: i32 = 0_i32;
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
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))
        == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
            as *mut GraphicViewPortClass))
    {
        (unsafe {
            let _x1: i32 = x;
            let _y1: i32 = y;
            let _x2: i32 = ((x) + (w));
            let _y2: i32 = ((y) + (h));
            Conditional_Hide_Mouse_13(_x1, _y1, _x2, _y2)
        });
    }
    (unsafe { Draw_Box_44(x, y, w, h, style, true) });
    border = (*std::cell::LazyCell::force_mut(&mut *&raw mut _border_48))[(style) as usize]
        [(1) as usize];
    if (border != 0) {
        (unsafe {
            let _x: i32 = ((x) + (border));
            let _y: i32 = ((y) + (border));
            let _w: i32 = ((w) - ((border) << (1)));
            let _h: i32 = ((h) - ((border) << (1)));
            Draw_Box_44(_x, _y, _w, _h, style, false)
        });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))
        == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
            as *mut GraphicViewPortClass))
    {
        (unsafe { Conditional_Show_Mouse_15() });
    }
}
static mut _border_48: std::cell::LazyCell<[[i32; 2]; 12]> = std::cell::LazyCell::new(|| unsafe {
    [
        [0, 0],
        [2, 4],
        [1, 1],
        [2, 1],
        [0, 0],
        [20, 0],
        [0, 0],
        [2, 4],
        [0, 0],
        [20, 0],
        [0, 1],
        [0; 2],
    ]
});
pub unsafe fn Simple_Text_Print_49(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
) {
    let mut font: *const ::libc::c_void = std::ptr::null();
    let mut point: i32 = 0_i32;
    let mut shadow: i32 = 0_i32;
    let mut fontpalette: [u8; 16] = [0_u8; 16];
    {
        let mut __tmp_0 = { ((&mut fontpalette[(0) as usize] as *mut u8) as *mut ::libc::c_void) };
        let mut __tmp_1 = { (back as i32) };
        let byte_0 = __tmp_0 as *mut u8;
        for offset in 0..16_usize {
            *byte_0.offset(offset as isize) = __tmp_1 as u8;
        }
        __tmp_0
    };
    if (((flag as i32) & (15)) == (5)) {
        fontpalette[(3) as usize] = 12_u8;
        fontpalette[(9) as usize] = 15_u8;
        fontpalette[(10) as usize] = 200_u8;
        fontpalette[(11) as usize] = 201_u8;
        fontpalette[(12) as usize] = 202_u8;
        fontpalette[(13) as usize] = 203_u8;
        fontpalette[(14) as usize] = 204_u8;
        fontpalette[(15) as usize] = 205_u8;
    }
    let mut tempstr: *mut libc::c_char = std::ptr::null_mut();
    if !(text).is_null() {
        tempstr = Box::leak(
            (0..(libc::strlen(text)).wrapping_add(1_usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
        let mut tempptr: *mut libc::c_char = tempstr;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (((libc::strlen(text)) as i32) + (1))) {
                'for_body: {
                    if (((*text.offset((i) as isize)) as i32) != (-1_i32)) {
                        (*tempptr) = (*text.offset((i) as isize));
                        tempptr.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
    }
    if ((((flag as i32) & (15)) == (6)) || (((flag as i32) & (15)) == (9)))
        || (((flag as i32) & (15)) == (8))
    {
        if (((flag as i32) & (16384)) != 0) {
            {
                let mut __tmp_2 =
                    { ((&mut fontpalette[(0) as usize] as *mut u8) as *mut ::libc::c_void) };
                let mut __tmp_3 = {
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _textfontpal_52))
                        [((fore) & (15_u32)) as usize]
                        .as_mut_ptr() as *const ::libc::c_void)
                };
                if 16_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 16_usize)
                }
                __tmp_2
            };
        } else {
            {
                let mut __tmp_4 =
                    { ((&mut fontpalette[(4) as usize] as *mut u8) as *mut ::libc::c_void) };
                let mut __tmp_5 = { (fore as i32) };
                let byte_0 = __tmp_4 as *mut u8;
                for offset in 0..12_usize {
                    *byte_0.offset(offset as isize) = __tmp_5 as u8;
                }
                __tmp_4
            };
        }
        if (((flag as i32) & (4096)) != 0) {
            fore = ((*std::cell::LazyCell::force_mut(&mut *&raw mut _textpalmedium_53))
                [((fore) & (15_u32)) as usize] as u32);
            {
                let mut __tmp_6 =
                    { ((&mut fontpalette[(4) as usize] as *mut u8) as *mut ::libc::c_void) };
                let mut __tmp_7 = { (fore as i32) };
                let byte_0 = __tmp_6 as *mut u8;
                for offset in 0..12_usize {
                    *byte_0.offset(offset as isize) = __tmp_7 as u8;
                }
                __tmp_6
            };
        } else {
            if (((flag as i32) & (8192)) != 0) {
                fore = ((*std::cell::LazyCell::force_mut(&mut *&raw mut _textpalbright_54))
                    [((fore) & (15_u32)) as usize] as u32);
                {
                    let mut __tmp_8 =
                        { ((&mut fontpalette[(4) as usize] as *mut u8) as *mut ::libc::c_void) };
                    let mut __tmp_9 = { (fore as i32) };
                    let byte_0 = __tmp_8 as *mut u8;
                    for offset in 0..12_usize {
                        *byte_0.offset(offset as isize) = __tmp_9 as u8;
                    }
                    __tmp_8
                };
            } else {
                fore = (fontpalette[(1) as usize] as u32);
            }
        }
    }
    point = ((flag as i32) & (15_u16 as i32));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut yspace_50)) = 0;
    'switch: {
        match { point } {
            __v if __v == 8 => {
                font = (*std::cell::LazyCell::force_mut(&mut *&raw mut Green12FontPtr_33));
                break 'switch;
            }
            __v if __v == 9 => {
                font = (*std::cell::LazyCell::force_mut(&mut *&raw mut Green12GradFontPtr_34));
                break 'switch;
            }
            __v if __v == 7 => {
                font = (*std::cell::LazyCell::force_mut(&mut *&raw mut MapFontPtr_26));
                (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51)) -= 1;
                break 'switch;
            }
            __v if __v == 5 => {
                font = (*std::cell::LazyCell::force_mut(&mut *&raw mut VCRFontPtr_27));
                break 'switch;
            }
            __v if __v == 6 => {
                font = (*std::cell::LazyCell::force_mut(&mut *&raw mut GradFont6Ptr_28));
                (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51)) -= 1;
                break 'switch;
            }
            __v if __v == 3 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51)) += 1;
                font = (*std::cell::LazyCell::force_mut(&mut *&raw mut Font3Ptr_29));
                flag = (((flag as i32) & (!(((32) | (64)) | (16)))) as u16);
                break 'switch;
            }
            __v if __v == 1 => {
                font = (*std::cell::LazyCell::force_mut(&mut *&raw mut Font6Ptr_30));
                (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51)) -= 1;
                break 'switch;
            }
            __v if __v == 2 => {
                font = (*std::cell::LazyCell::force_mut(&mut *&raw mut Font8Ptr_31));
                (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51)) -= 2;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut yspace_50)) -= 4;
                break 'switch;
            }
            __v if __v == 4 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51)) -= 4;
                font = (*std::cell::LazyCell::force_mut(&mut *&raw mut FontLEDPtr_32));
                break 'switch;
            }
            _ => {
                font = (*std::cell::LazyCell::force_mut(&mut *&raw mut FontPtr_23));
                break 'switch;
            }
        }
    };
    shadow = ((flag as i32) & ((((16) | (32)) | (64)) | (128)));
    'switch: {
        match { shadow } {
            __v if __v == 16 => {
                fontpalette[(2) as usize] = (back as u8);
                fontpalette[(3) as usize] = (back as u8);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51)) -= 1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut yspace_50)) -= 2;
                break 'switch;
            }
            __v if __v == 32 => {
                fontpalette[(2) as usize] = 12_u8;
                fontpalette[(3) as usize] = (back as u8);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51)) -= 1;
                break 'switch;
            }
            __v if __v == 128 => {
                fontpalette[(2) as usize] = (((((14) * (16)) + (7)) + (1)) as u8);
                fontpalette[(3) as usize] = (back as u8);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51)) -= 1;
                break 'switch;
            }
            __v if __v == 64 => {
                fontpalette[(2) as usize] = 12_u8;
                fontpalette[(3) as usize] = 12_u8;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51)) -= 1;
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    fontpalette[(0) as usize] = (back as u8);
    fontpalette[(1) as usize] = (fore as u8);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_20)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut xspace_51));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_21)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut yspace_50));
    (unsafe { Set_Font_35(font) });
    (unsafe { Set_Font_Palette_37(fontpalette.as_mut_ptr()) });
    if (!(text).is_null()) && ((*text) != 0) {
        'switch: {
            match { ((flag as i32) & ((256) | (512))) } {
                __v if __v == 256 => {
                    x = (x).wrapping_sub(
                        (((unsafe { String_Pixel_Width_40((tempstr).cast_const()) }) >> (1))
                            as u32),
                    );
                    break 'switch;
                }
                __v if __v == 512 => {
                    x = (x).wrapping_sub(
                        ((unsafe { String_Pixel_Width_40((tempstr).cast_const()) }) as u32),
                    );
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if ((x)
            < ((unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7)),
                )
            }) as u32))
            && ((y)
                < ((unsafe {
                    GraphicViewPortClass::Get_Height(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7)),
                    )
                }) as u32))
        {
            (unsafe {
                GraphicViewPortClass::Print(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_9))),
                    (tempstr).cast_const(),
                    x,
                    y,
                    (fore as i32),
                    (back as i32),
                )
            });
        }
    }
    if !(tempstr).is_null() {
        {
            let __p = tempstr;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    }
}
static mut yspace_50: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut xspace_51: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut _textfontpal_52: std::cell::LazyCell<[[u8; 16]; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [
                0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
                0_u8, 0_u8,
            ],
            [
                0_u8, 26_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 27_u8, 27_u8,
                26_u8, 25_u8, 24_u8,
            ],
            [
                0_u8, 135_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 136_u8, 136_u8,
                135_u8, 119_u8, 2_u8,
            ],
            [
                0_u8, 159_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 142_u8, 143_u8,
                159_u8, 41_u8, 167_u8,
            ],
            [
                0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
                0_u8, 0_u8,
            ],
            [
                0_u8, 157_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 180_u8, 180_u8,
                157_u8, 158_u8, 5_u8,
            ],
            [
                0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
                0_u8, 0_u8,
            ],
            [
                0_u8, 179_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 180_u8, 180_u8,
                179_u8, 178_u8, 176_u8,
            ],
            [
                0_u8, 123_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 122_u8, 122_u8,
                123_u8, 125_u8, 127_u8,
            ],
            [
                0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
                0_u8, 0_u8,
            ],
            [
                0_u8, 203_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 204_u8, 204_u8,
                203_u8, 202_u8, 201_u8,
            ],
            [
                0_u8, 1_u8, 4_u8, 166_u8, 41_u8, 3_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
                0_u8, 0_u8, 0_u8,
            ],
            [
                0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
                0_u8, 0_u8,
            ],
            [
                0_u8, 203_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 204_u8, 204_u8,
                203_u8, 202_u8, 201_u8,
            ],
            [
                0_u8, 203_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 204_u8, 204_u8,
                203_u8, 202_u8, 201_u8,
            ],
            [
                0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
                0_u8, 0_u8,
            ],
        ]
    });
static mut _textpalmedium_53: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 25_u8, 119_u8, 41_u8, 0_u8, 158_u8, 0_u8, 178_u8, 125_u8, 0_u8, 202_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8,
    ]
});
static mut _textpalbright_54: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 24_u8, 2_u8, 4_u8, 0_u8, 5_u8, 0_u8, 176_u8, 127_u8, 0_u8, 201_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8,
    ]
});
pub unsafe fn Fancy_Text_Print_55(
    mut text: i32,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
    __args: Box<[VaArg]>,
) {
    let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    let mut arg: *const VaArg = ::std::ptr::null();
    if ((text) != (0)) {
        arg = __args.as_ptr();
        let mut tptr: *const libc::c_char = (unsafe { Text_String_41(text) });
        (unsafe { vsprintf_56(buffer.as_mut_ptr(), tptr, arg) });
        (unsafe {
            Simple_Text_Print_49((buffer.as_mut_ptr()).cast_const(), x, y, fore, back, flag)
        });
    } else {
        (unsafe { Simple_Text_Print_49(std::ptr::null(), x, y, fore, back, flag) });
    }
}
pub unsafe fn Fancy_Text_Print_57(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
    __args: Box<[VaArg]>,
) {
    let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    let mut arg: *const VaArg = ::std::ptr::null();
    if !(text).is_null() {
        arg = __args.as_ptr();
        (unsafe { vsprintf_56(buffer.as_mut_ptr(), text, arg) });
        (unsafe {
            Simple_Text_Print_49((buffer.as_mut_ptr()).cast_const(), x, y, fore, back, flag)
        });
    } else {
        (unsafe { Simple_Text_Print_49(std::ptr::null(), x, y, fore, back, flag) });
    }
}
pub unsafe fn Conquer_Clip_Text_Print_58(
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
    mut width: u32,
    mut tabs: *const i32,
) {
    let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    if !(text).is_null() {
        (unsafe { strcpy_59(buffer.as_mut_ptr(), text) });
        (unsafe { Simple_Text_Print_49(std::ptr::null(), 0_u32, 0_u32, 0_u32, 0_u32, flag) });
        let mut source: *mut libc::c_char = (&mut buffer[(0) as usize] as *mut libc::c_char);
        let mut offset: u32 = 0_u32;
        let mut processing: i32 = (true as i32);
        'loop_: while (processing != 0) && ((offset) < (width)) {
            let mut ptr: *mut libc::c_char =
                (unsafe { strchr_60(source, (('\t' as libc::c_char) as i32)) });
            if !(ptr).is_null() {
                (*ptr) = ('\0' as libc::c_char);
            }
            if ((*source) != 0) {
                let mut w: i32 = 0;
                let mut bptr: *mut libc::c_char = source;
                let mut __do_while = true;
                'loop_: while __do_while
                    || (((*bptr) != 0) && (((offset).wrapping_add((w as u32))) < (width)))
                {
                    __do_while = false;
                    w += (unsafe { Char_Pixel_Width_39((*bptr.postfix_inc())) });
                }
                if (((offset).wrapping_add((w as u32))) >= (width)) {
                    bptr.postfix_dec();
                    w -= (unsafe { Char_Pixel_Width_39((*bptr)) });
                    (*bptr) = ('\0' as libc::c_char);
                    processing = 0;
                }
                (unsafe {
                    Simple_Text_Print_49(
                        (source).cast_const(),
                        (x).wrapping_add(offset),
                        y,
                        fore,
                        back,
                        flag,
                    )
                });
                offset = (offset).wrapping_add((w as u32));
            }
            if !(ptr).is_null() {
                if !(tabs).is_null() {
                    'loop_: while ((offset) > ((*tabs) as u32)) {
                        tabs.postfix_inc();
                    }
                    offset = ((*tabs) as u32);
                } else {
                    offset = (((offset).wrapping_add((((1) / (50)) as u32))).wrapping_add(1_u32))
                        .wrapping_mul(50_u32);
                }
                source = ptr.offset((1) as isize);
            } else {
                break;
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
