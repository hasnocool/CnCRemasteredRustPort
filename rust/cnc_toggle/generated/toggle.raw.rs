extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type anon_0 = u32;
pub const anon_0_LEFTPRESS: anon_0 = 1;
pub const anon_0_LEFTHELD: anon_0 = 2;
pub const anon_0_LEFTRELEASE: anon_0 = 4;
pub const anon_0_RIGHTPRESS: anon_0 = 16;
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_1)) = this;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_1)) == (this))
            && (((flags) & (anon_0_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_1)) = std::ptr::null_mut();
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
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        let overbutton: bool = ((((unsafe { Get_Mouse_X_2() }) - (self.X)) < (self.Width))
            && (((unsafe { Get_Mouse_Y_3() }) - (self.Y)) < (self.Height)));
        if !(flags != 0) {
            if overbutton {
                if !(self.IsPressed != 0) {
                    self.IsPressed = (true as u32);
                    (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass)) });
                }
            } else {
                if (self.IsPressed != 0) {
                    self.IsPressed = (false as u32);
                    (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass)) });
                }
            }
        }
        (unsafe { ControlClass::Sticky_Process((self as *mut ToggleClass), flags) });
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            self.IsPressed = (true as u32);
            (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass)) });
            flags &= (!(anon_0_LEFTPRESS as i32) as u32);
            (unsafe { ControlClass::Action((self as *mut ToggleClass), flags, key) });
            (*key) = KeyNumType_KN_NONE;
            return ((true) as i32);
        }
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            if (self.IsPressed != 0) {
                if (self.IsToggleType != 0) && (overbutton) {
                    self.IsOn = (((self.IsOn as i32) == (false as i32)) as u32);
                }
                self.IsPressed = (false as u32);
                (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass)) });
            } else {
                flags &= (!(anon_0_LEFTRELEASE as i32) as u32);
            }
        }
        return (unsafe { ControlClass::Action((self as *mut ToggleClass), flags, key) });
    }
}
unsafe impl ControlClass for ToggleClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        let overbutton: bool = ((((unsafe { Get_Mouse_X_2() }) - (self.X)) < (self.Width))
            && (((unsafe { Get_Mouse_Y_3() }) - (self.Y)) < (self.Height)));
        if !(flags != 0) {
            if overbutton {
                if !(self.IsPressed != 0) {
                    self.IsPressed = (true as u32);
                    (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass)) });
                }
            } else {
                if (self.IsPressed != 0) {
                    self.IsPressed = (false as u32);
                    (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass)) });
                }
            }
        }
        (unsafe { ControlClass::Sticky_Process((self as *mut ToggleClass), flags) });
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            self.IsPressed = (true as u32);
            (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass)) });
            flags &= (!(anon_0_LEFTPRESS as i32) as u32);
            (unsafe { ControlClass::Action((self as *mut ToggleClass), flags, key) });
            (*key) = KeyNumType_KN_NONE;
            return ((true) as i32);
        }
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            if (self.IsPressed != 0) {
                if (self.IsToggleType != 0) && (overbutton) {
                    self.IsOn = (((self.IsOn as i32) == (false as i32)) as u32);
                }
                self.IsPressed = (false as u32);
                (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass)) });
            } else {
                flags &= (!(anon_0_LEFTRELEASE as i32) as u32);
            }
        }
        return (unsafe { ControlClass::Action((self as *mut ToggleClass), flags, key) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
