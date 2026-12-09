extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type anon_0 = u32;
pub const anon_0_TPF_8POINT: anon_0 = 2;
pub const anon_0_TPF_6PT_GRAD: anon_0 = 6;
pub const anon_0_TPF_NOSHADOW: anon_0 = 16;
pub const anon_0_TPF_CENTER: anon_0 = 256;
pub const anon_0_TPF_MEDIUM_COLOR: anon_0 = 4096;
pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;
pub const anon_0_TPF_USE_GRAD_PAL: anon_0 = 16384;
pub type BoxStyleEnum = u32;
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
pub type ColorType = u32;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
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
pub struct GraphicViewPortClass {}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign, move_assign)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Flags: u32,
}
impl GadgetClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Flags).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
        }
    }
}
impl GadgetClass {}
impl GadgetClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct ControlClass {
    pub ID: u32,
}
impl ControlClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).ID).write(0_u32);
        (*this).ID = id;
    }
}
impl ControlClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct ToggleClass {
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}
impl ToggleClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
    }
}
impl ToggleClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TextButtonClass {
    IsBlackBorder: u32,
    String: *const libc::c_char,
    PrintFlags: u16,
}
impl TextButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut text: *const libc::c_char,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        (&raw mut (*this).IsBlackBorder).write(0_u32);
        (&raw mut (*this).String).write(text);
        (&raw mut (*this).PrintFlags).write(0_u16);
        (*this).PrintFlags = style;
        (*this).IsBlackBorder = (blackborder as u32);
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            (unsafe {
                Fancy_Text_Print_5(
                    std::ptr::null(),
                    0_u32,
                    0_u32,
                    (ColorType_TBLACK as u32),
                    (ColorType_TBLACK as u32),
                    (*this).PrintFlags,
                    Box::new([]),
                )
            });
            if ((w) == (-1_i32)) {
                (*this).Width = (((unsafe { String_Pixel_Width_6((*this).String) })
                    .wrapping_add(8_u32)) as i32);
            }
            if ((h) == (-1_i32)) {
                (*this).Height = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))
                    as i32)
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_3)))
                    + (2));
            }
        }
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: u32,
        mut text: i32,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        (&raw mut (*this).IsBlackBorder).write(0_u32);
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (*this).PrintFlags = style;
        (*this).IsBlackBorder = (blackborder as u32);
        (unsafe { (*this).Set_Text_6(text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            (unsafe {
                Fancy_Text_Print_5(
                    std::ptr::null(),
                    0_u32,
                    0_u32,
                    (ColorType_TBLACK as u32),
                    (ColorType_TBLACK as u32),
                    (*this).PrintFlags,
                    Box::new([]),
                )
            });
            if ((w) == (-1_i32)) {
                (*this).Width = (((unsafe { String_Pixel_Width_6((*this).String) })
                    .wrapping_add(8_u32)) as i32);
            }
            if ((h) == (-1_i32)) {
                (*this).Height = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))
                    as i32)
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_3)))
                    + (2));
            }
        }
    }
}
impl DefaultConstructibleUnsafe for TextButtonClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsBlackBorder).write(0_u32);
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (*this).X = {
            (*this).Y = 0;
            (*this).Y
        };
        (*this).Width = {
            (*this).Height = 0;
            (*this).Height
        };
        (*this).IsBlackBorder = 0_u32;
        (*this).String = std::ptr::null();
        (*this).PrintFlags = (anon_0_TPF_8POINT as u16);
    }
}
impl Default for TextButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TextButtonClass = <TextButtonClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl TextButtonClass {}
impl TextButtonClass {}
impl TextButtonClass {
    unsafe fn Set_Text_5(&mut self, text: *const libc::c_char, resize: bool) {
        self.String = text;
        (unsafe { self.Flag_To_Redraw() });
        if (resize) && (!(self.String).is_null()) {
            (unsafe {
                Fancy_Text_Print_5(
                    std::ptr::null(),
                    0_u32,
                    0_u32,
                    (ColorType_TBLACK as u32),
                    (ColorType_TBLACK as u32),
                    self.PrintFlags,
                    Box::new([]),
                )
            });
            self.Width =
                (((unsafe { String_Pixel_Width_6(self.String) }).wrapping_add(8_u32)) as i32);
            self.Height = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))
                as i32)
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_3)))
                + (2));
        }
    }
}
impl TextButtonClass {
    unsafe fn Set_Text_6(&mut self, text: i32, resize: bool) {
        if ((text) != (0)) {
            (unsafe { self.Set_Text_5((unsafe { Text_String_9(text) }), resize) });
        }
    }
}
impl TextButtonClass {
    unsafe fn Draw_Background(&mut self) {
        if (self.IsBlackBorder != 0) {
            (unsafe {
                let _sx: i32 = ((self.X) - (1));
                let _sy: i32 = ((self.Y) - (1));
                let _dx: i32 = (((self.X) + (self.Width)) + (2));
                let _dy: i32 = (((self.Y) + (self.Height)) + (2));
                GraphicViewPortClass::Draw_Rect(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    (ColorType_BLACK as u8),
                )
            });
        }
        let style: BoxStyleEnum = 0_u32;
        if (((self.PrintFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
            if (self.IsDisabled != 0) {
                style = BoxStyleEnum_BOXSTYLE_GREEN_DIS_RAISED;
            } else {
                if (self.IsPressed != 0) {
                    style = BoxStyleEnum_BOXSTYLE_GREEN_DOWN;
                } else {
                    style = BoxStyleEnum_BOXSTYLE_GREEN_RAISED;
                }
            }
        } else {
            if (self.IsDisabled != 0) {
                style = BoxStyleEnum_BOXSTYLE_DIS_RAISED;
            } else {
                if (self.IsPressed != 0) {
                    style = BoxStyleEnum_BOXSTYLE_DOWN;
                } else {
                    style = BoxStyleEnum_BOXSTYLE_RAISED;
                }
            }
        }
        (unsafe {
            let _x: i32 = self.X;
            let _y: i32 = self.Y;
            let _w: i32 = self.Width;
            let _h: i32 = self.Height;
            Draw_Box_10(_x, _y, _w, _h, style, true)
        });
    }
}
impl TextButtonClass {
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        if !(self.String).is_null() {
            let color: i32 = 0_i32;
            if (((self.PrintFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
                let flags: u16 = 0_u16;
                color = (ColorType_GREEN as i32);
                if (self.IsDisabled != 0) {
                    flags = 0_u16;
                } else {
                    if (self.IsPressed != 0) || (self.IsOn != 0) {
                        flags = (((anon_0_TPF_USE_GRAD_PAL as i32)
                            | (anon_0_TPF_BRIGHT_COLOR as i32))
                            as u16);
                    } else {
                        flags = (((anon_0_TPF_USE_GRAD_PAL as i32)
                            | (anon_0_TPF_MEDIUM_COLOR as i32))
                            as u16);
                    }
                }
                (unsafe {
                    let _x: u32 = ((((self.X) + ((self.Width) >> (1))) - (1)) as u32);
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _flag: u16 = ((((self.PrintFlags as i32) | (flags as i32))
                        | (anon_0_TPF_CENTER as i32)) as u16);
                    Fancy_Text_Print_5(
                        text,
                        _x,
                        _y,
                        (color as u32),
                        (ColorType_TBLACK as u32),
                        _flag,
                        Box::new([]),
                    )
                });
            } else {
                if (self.IsDisabled != 0) {
                    color = (ColorType_LTGREY as i32);
                } else {
                    if (self.IsPressed != 0) {
                        if (((self.PrintFlags as i32) & (anon_0_TPF_NOSHADOW as i32)) != 0) {
                            color = (ColorType_GREY as i32);
                        } else {
                            color = (ColorType_LTGREY as i32);
                        }
                    } else {
                        color = (ColorType_WHITE as i32);
                    }
                }
                (unsafe {
                    let _x: u32 = ((((self.X) + ((self.Width) >> (1))) - (1)) as u32);
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _fore: u32 = (if (self.IsOn != 0) {
                        (ColorType_RED as i32)
                    } else {
                        color
                    } as u32);
                    let _flag: u16 =
                        (((self.PrintFlags as i32) | (anon_0_TPF_CENTER as i32)) as u16);
                    Fancy_Text_Print_5(
                        text,
                        _x,
                        _y,
                        _fore,
                        (ColorType_TBLACK as u32),
                        _flag,
                        Box::new([]),
                    )
                });
            }
        }
    }
}
unsafe impl GadgetClass for ControlClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { self.Draw_Me(forced) });
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { self.Draw_Me(forced) });
    }
}
unsafe impl ToggleClass for TextButtonClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_7(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const libc::c_char = self.String;
                self.Draw_Text(_text)
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_8() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Text_5(&mut self, text: *const libc::c_char, resize: bool) {
        self.String = text;
        (unsafe { self.Flag_To_Redraw() });
        if (resize) && (!(self.String).is_null()) {
            (unsafe {
                Fancy_Text_Print_5(
                    std::ptr::null(),
                    0_u32,
                    0_u32,
                    (ColorType_TBLACK as u32),
                    (ColorType_TBLACK as u32),
                    self.PrintFlags,
                    Box::new([]),
                )
            });
            self.Width =
                (((unsafe { String_Pixel_Width_6(self.String) }).wrapping_add(8_u32)) as i32);
            self.Height = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))
                as i32)
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_3)))
                + (2));
        }
    }
    unsafe fn Set_Text_6(&mut self, text: i32, resize: bool) {
        if ((text) != (0)) {
            (unsafe { self.Set_Text_5((unsafe { Text_String_9(text) }), resize) });
        }
    }
    unsafe fn Set_Style(&mut self, style: u16) {
        self.PrintFlags = style;
    }
    unsafe fn Draw_Background(&mut self) {
        if (self.IsBlackBorder != 0) {
            (unsafe {
                let _sx: i32 = ((self.X) - (1));
                let _sy: i32 = ((self.Y) - (1));
                let _dx: i32 = (((self.X) + (self.Width)) + (2));
                let _dy: i32 = (((self.Y) + (self.Height)) + (2));
                GraphicViewPortClass::Draw_Rect(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    (ColorType_BLACK as u8),
                )
            });
        }
        let style: BoxStyleEnum = 0_u32;
        if (((self.PrintFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
            if (self.IsDisabled != 0) {
                style = BoxStyleEnum_BOXSTYLE_GREEN_DIS_RAISED;
            } else {
                if (self.IsPressed != 0) {
                    style = BoxStyleEnum_BOXSTYLE_GREEN_DOWN;
                } else {
                    style = BoxStyleEnum_BOXSTYLE_GREEN_RAISED;
                }
            }
        } else {
            if (self.IsDisabled != 0) {
                style = BoxStyleEnum_BOXSTYLE_DIS_RAISED;
            } else {
                if (self.IsPressed != 0) {
                    style = BoxStyleEnum_BOXSTYLE_DOWN;
                } else {
                    style = BoxStyleEnum_BOXSTYLE_RAISED;
                }
            }
        }
        (unsafe {
            let _x: i32 = self.X;
            let _y: i32 = self.Y;
            let _w: i32 = self.Width;
            let _h: i32 = self.Height;
            Draw_Box_10(_x, _y, _w, _h, style, true)
        });
    }
    unsafe fn Draw_Text(&mut self, text: *const libc::c_char) {
        if !(self.String).is_null() {
            let color: i32 = 0_i32;
            if (((self.PrintFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
                let flags: u16 = 0_u16;
                color = (ColorType_GREEN as i32);
                if (self.IsDisabled != 0) {
                    flags = 0_u16;
                } else {
                    if (self.IsPressed != 0) || (self.IsOn != 0) {
                        flags = (((anon_0_TPF_USE_GRAD_PAL as i32)
                            | (anon_0_TPF_BRIGHT_COLOR as i32))
                            as u16);
                    } else {
                        flags = (((anon_0_TPF_USE_GRAD_PAL as i32)
                            | (anon_0_TPF_MEDIUM_COLOR as i32))
                            as u16);
                    }
                }
                (unsafe {
                    let _x: u32 = ((((self.X) + ((self.Width) >> (1))) - (1)) as u32);
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _flag: u16 = ((((self.PrintFlags as i32) | (flags as i32))
                        | (anon_0_TPF_CENTER as i32)) as u16);
                    Fancy_Text_Print_5(
                        text,
                        _x,
                        _y,
                        (color as u32),
                        (ColorType_TBLACK as u32),
                        _flag,
                        Box::new([]),
                    )
                });
            } else {
                if (self.IsDisabled != 0) {
                    color = (ColorType_LTGREY as i32);
                } else {
                    if (self.IsPressed != 0) {
                        if (((self.PrintFlags as i32) & (anon_0_TPF_NOSHADOW as i32)) != 0) {
                            color = (ColorType_GREY as i32);
                        } else {
                            color = (ColorType_LTGREY as i32);
                        }
                    } else {
                        color = (ColorType_WHITE as i32);
                    }
                }
                (unsafe {
                    let _x: u32 = ((((self.X) + ((self.Width) >> (1))) - (1)) as u32);
                    let _y: u32 = (((self.Y) + (1)) as u32);
                    let _fore: u32 = (if (self.IsOn != 0) {
                        (ColorType_RED as i32)
                    } else {
                        color
                    } as u32);
                    let _flag: u16 =
                        (((self.PrintFlags as i32) | (anon_0_TPF_CENTER as i32)) as u16);
                    Fancy_Text_Print_5(
                        text,
                        _x,
                        _y,
                        _fore,
                        (ColorType_TBLACK as u32),
                        _flag,
                        Box::new([]),
                    )
                });
            }
        }
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_7(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe { self.Draw_Background() });
            (unsafe {
                let _text: *const libc::c_char = self.String;
                self.Draw_Text(_text)
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_8() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
