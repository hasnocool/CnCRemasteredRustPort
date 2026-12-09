extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type WindowNumberType = u32;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub type ShapeFlags_Type = u32;
pub const ShapeFlags_Type_SHAPE_NORMAL: ShapeFlags_Type = 0;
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
pub struct KeyFrameHeaderType {
    pub frames: u16,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub largest_frame_size: u16,
    pub flags: i16,
}
pub unsafe fn Get_Build_Frame_Width_0(mut dataptr: *const ::libc::c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).width);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Height_1(mut dataptr: *const ::libc::c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).height);
    }
    return ((0) as u16);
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
pub struct GraphicViewPortClass {}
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
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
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
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((1) | (4)) as u32);
        }
    }
}
impl ControlClass {}
impl ControlClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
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
        (&raw mut (*this).IsPressed).write(0_u32);
        (&raw mut (*this).IsOn).write(0_u32);
        (&raw mut (*this).IsToggleType).write(0_u32);
        (*this).IsPressed = (false as u32);
        (*this).IsOn = (false as u32);
        (*this).IsToggleType = (false as u32);
    }
}
impl ToggleClass {}
pub type ShapeButtonClass_ShapeButtonClassEnums = u32;
pub const ShapeButtonClass_ShapeButtonClassEnums_UP_SHAPE: ShapeButtonClass_ShapeButtonClassEnums =
    0;
pub const ShapeButtonClass_ShapeButtonClassEnums_DOWN_SHAPE:
    ShapeButtonClass_ShapeButtonClassEnums = 1;
pub const ShapeButtonClass_ShapeButtonClassEnums_DISABLED_SHAPE:
    ShapeButtonClass_ShapeButtonClassEnums = 2;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct ShapeButtonClass {
    pub ReflectButtonState: u32,
    ShapeData: *const ::libc::c_void,
}
impl ShapeButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut shape: *const ::libc::c_void,
        mut x: i32,
        mut y: i32,
    ) {
        (&raw mut (*this).ReflectButtonState).write(0_u32);
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).ReflectButtonState = (false as u32);
        (unsafe { (*this).Set_Shape(shape) });
    }
}
impl DefaultConstructibleUnsafe for ShapeButtonClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ReflectButtonState).write(0_u32);
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (*this).ReflectButtonState = (false as u32);
    }
}
impl Default for ShapeButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl ShapeButtonClass {}
impl ShapeButtonClass {
    unsafe fn Set_Shape(&mut self, data: *const ::libc::c_void) {
        self.ShapeData = data;
        if !(self.ShapeData).is_null() {
            self.Width = ((unsafe { Get_Build_Frame_Width_0(self.ShapeData) }) as i32);
            self.Height = ((unsafe { Get_Build_Frame_Height_1(self.ShapeData) }) as i32);
        }
    }
}
unsafe impl ToggleClass for ShapeButtonClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) && (!(self.ShapeData).is_null()) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = (((self.X) + (self.Width)) - (1));
                    let _y2: i32 = (((self.Y) + (self.Height)) - (1));
                    Conditional_Hide_Mouse_4(_x1, _y1, _x2, _y2)
                });
            }
            let shapenum: i32 = 0;
            if (self.IsDisabled != 0) {
                shapenum = (ShapeButtonClass_ShapeButtonClassEnums_DISABLED_SHAPE as i32);
            } else {
                if !(self.ReflectButtonState != 0) {
                    if (self.IsPressed != 0) {
                        shapenum = (ShapeButtonClass_ShapeButtonClassEnums_DOWN_SHAPE as i32);
                    } else {
                        shapenum = (ShapeButtonClass_ShapeButtonClassEnums_UP_SHAPE as i32);
                    }
                } else {
                    shapenum = (self.IsOn as i32);
                }
            }
            (unsafe {
                let _shapefile: *const ::libc::c_void = self.ShapeData;
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                CC_Draw_Shape_5(
                    _shapefile,
                    shapenum,
                    _x,
                    _y,
                    WindowNumberType_WINDOW_MAIN,
                    ShapeFlags_Type_SHAPE_NORMAL,
                )
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_6() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Shape(&mut self, data: *const ::libc::c_void) {
        self.ShapeData = data;
        if !(self.ShapeData).is_null() {
            self.Width = ((unsafe { Get_Build_Frame_Width_0(self.ShapeData) }) as i32);
            self.Height = ((unsafe { Get_Build_Frame_Height_1(self.ShapeData) }) as i32);
        }
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) && (!(self.ShapeData).is_null()) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = (((self.X) + (self.Width)) - (1));
                    let _y2: i32 = (((self.Y) + (self.Height)) - (1));
                    Conditional_Hide_Mouse_4(_x1, _y1, _x2, _y2)
                });
            }
            let shapenum: i32 = 0;
            if (self.IsDisabled != 0) {
                shapenum = (ShapeButtonClass_ShapeButtonClassEnums_DISABLED_SHAPE as i32);
            } else {
                if !(self.ReflectButtonState != 0) {
                    if (self.IsPressed != 0) {
                        shapenum = (ShapeButtonClass_ShapeButtonClassEnums_DOWN_SHAPE as i32);
                    } else {
                        shapenum = (ShapeButtonClass_ShapeButtonClassEnums_UP_SHAPE as i32);
                    }
                } else {
                    shapenum = (self.IsOn as i32);
                }
            }
            (unsafe {
                let _shapefile: *const ::libc::c_void = self.ShapeData;
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                CC_Draw_Shape_5(
                    _shapefile,
                    shapenum,
                    _x,
                    _y,
                    WindowNumberType_WINDOW_MAIN,
                    ShapeFlags_Type_SHAPE_NORMAL,
                )
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_6() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
