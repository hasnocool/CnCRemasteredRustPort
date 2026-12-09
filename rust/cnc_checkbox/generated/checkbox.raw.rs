extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_BOX: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_BORDER: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 6;
pub type anon_0 = u32;
pub const anon_0_LEFTPRESS: anon_0 = 1;
pub const anon_0_LEFTHELD: anon_0 = 2;
pub const anon_0_LEFTRELEASE: anon_0 = 4;
pub const anon_0_RIGHTPRESS: anon_0 = 16;
pub const anon_0_KEYBOARD: anon_0 = 256;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Peer: *mut ControlClass,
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
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Flags = flags;
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((anon_0_LEFTPRESS as i32) | (anon_0_LEFTRELEASE as i32)) as u32);
        }
        (*this).ID = id;
        (*this).Peer = std::ptr::null_mut();
    }
    pub unsafe fn Peer_To_Peer(
        this: *mut Self,
        mut _a0: u32,
        _a1: *mut KeyNumType,
        _a2: *mut ControlClass,
    ) {
    }
}
impl ControlClass {}
impl ControlClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
}
impl ControlClass {
    pub unsafe fn Sticky_Process(this: *mut Self, mut flags: u32) {
        if ((*this).IsSticky != 0) && (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_2)) = this;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_2)) == (this))
            && (((flags) & (anon_0_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_2)) = std::ptr::null_mut();
        }
    }
}
impl ControlClass {
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if (forced != 0) || ((*this).IsToRepaint != 0) {
            (*this).IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl ControlClass {
    pub unsafe fn Action(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            if ((*this).ID != 0) {
                (*key) = ((((*this).ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
            } else {
                (*key) = KeyNumType_KN_NONE;
            }
        }
        if !((*this).Peer).is_null() {
            (unsafe {
                let _arg2: *mut ControlClass = &mut (*this);
                ControlClass::Peer_To_Peer(&raw mut (*(*this).Peer), flags, key, _arg2)
            });
        }
        if (flags != 0) {
            (*this).IsToRepaint = (true as u32);
            (unsafe { ControlClass::Sticky_Process(this, flags) });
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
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
impl ToggleClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (unsafe { ControlClass::Flag_To_Redraw(this) });
    }
}
impl ToggleClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { ControlClass::Flag_To_Redraw(this) });
    }
}
impl ToggleClass {
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if (forced != 0) || ((*this).IsToRepaint != 0) {
            (*this).IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl ToggleClass {
    unsafe fn Action(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut overbutton: bool = ((((unsafe { Get_Mouse_X_3() }) - ((*this).X))
            < ((*this).Width))
            && (((unsafe { Get_Mouse_Y_4() }) - ((*this).Y)) < ((*this).Height)));
        if !(flags != 0) {
            if overbutton {
                if !((*this).IsPressed != 0) {
                    (*this).IsPressed = (true as u32);
                    (unsafe { ControlClass::Flag_To_Redraw(this) });
                }
            } else {
                if ((*this).IsPressed != 0) {
                    (*this).IsPressed = (false as u32);
                    (unsafe { ControlClass::Flag_To_Redraw(this) });
                }
            }
        }
        (unsafe { ControlClass::Sticky_Process(this, flags) });
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            (*this).IsPressed = (true as u32);
            (unsafe { ControlClass::Flag_To_Redraw(this) });
            flags &= (!(anon_0_LEFTPRESS as i32) as u32);
            (unsafe { ControlClass::Action(this, flags, key) });
            (*key) = KeyNumType_KN_NONE;
            return ((true) as i32);
        }
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            if ((*this).IsPressed != 0) {
                if ((*this).IsToggleType != 0) && (overbutton) {
                    (*this).IsOn = ((((*this).IsOn) == (false as u32)) as u32);
                }
                (*this).IsPressed = (false as u32);
                (unsafe { ControlClass::Flag_To_Redraw(this) });
            } else {
                flags &= (!(anon_0_LEFTRELEASE as i32) as u32);
            }
        }
        return (unsafe { ControlClass::Action(this, flags, key) });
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
pub struct CheckBoxClass {}
impl CheckBoxClass {
    pub unsafe fn construct(this: *mut Self, mut id: u32, mut x: i32, mut y: i32) {}
}
impl CheckBoxClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ToggleClass::Draw_Me((self as *mut CheckBoxClass), forced) }) != 0) {
            (unsafe { Hide_Mouse_5() });
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_6(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_DOWN, false)
            });
            (unsafe {
                let _sx: i32 = ((self.X) + (1));
                let _sy: i32 = ((self.Y) + (1));
                let _dx: i32 = (((self.X) + (self.Width)) - (2));
                let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                GraphicViewPortClass::Fill_Rect(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    13_u8,
                )
            });
            if (self.IsOn != 0) {
                (unsafe {
                    let _sx: i32 = ((self.X) + (1));
                    let _sy: i32 = ((self.Y) + (1));
                    let _dx: i32 = (((self.X) + (self.Width)) - (2));
                    let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        4_u8,
                    )
                });
            }
            (unsafe { Show_Mouse_7() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl CheckBoxClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            if (self.IsOn != 0) {
                (unsafe { ToggleClass::Turn_Off((self as *mut CheckBoxClass)) });
            } else {
                (unsafe { ToggleClass::Turn_On((self as *mut CheckBoxClass)) });
            }
        }
        return (unsafe { ToggleClass::Action((self as *mut CheckBoxClass), flags, key) });
    }
}
unsafe impl ToggleClass for CheckBoxClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ToggleClass::Draw_Me((self as *mut CheckBoxClass), forced) }) != 0) {
            (unsafe { Hide_Mouse_5() });
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_6(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_DOWN, false)
            });
            (unsafe {
                let _sx: i32 = ((self.X) + (1));
                let _sy: i32 = ((self.Y) + (1));
                let _dx: i32 = (((self.X) + (self.Width)) - (2));
                let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                GraphicViewPortClass::Fill_Rect(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    13_u8,
                )
            });
            if (self.IsOn != 0) {
                (unsafe {
                    let _sx: i32 = ((self.X) + (1));
                    let _sy: i32 = ((self.Y) + (1));
                    let _dx: i32 = (((self.X) + (self.Width)) - (2));
                    let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        4_u8,
                    )
                });
            }
            (unsafe { Show_Mouse_7() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            if (self.IsOn != 0) {
                (unsafe { ToggleClass::Turn_Off((self as *mut CheckBoxClass)) });
            } else {
                (unsafe { ToggleClass::Turn_On((self as *mut CheckBoxClass)) });
            }
        }
        return (unsafe { ToggleClass::Action((self as *mut CheckBoxClass), flags, key) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
