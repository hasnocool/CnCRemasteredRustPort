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
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign, move_assign)]
pub struct ControlClass {
    pub ID: u32,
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
        (&raw mut (*this).ID).write(0_u32);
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
        (*this).ID = id;
    }
}
impl ControlClass {}
impl ControlClass {
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}
impl ControlClass {
    unsafe fn Sticky_Process(&mut self, flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (1_u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_0)) =
                (self as *mut ControlClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_0))
            == (self as *mut ControlClass))
            && (((flags) & (4_u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_0)) = std::ptr::null_mut();
        }
    }
}
impl ControlClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (32768_u32)) as i32);
            } else {
                (*key) = 0;
            }
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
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
impl ToggleClass {
    unsafe fn Turn_On(&mut self) {
        self.IsOn = (true as u32);
        (unsafe { self.Flag_To_Redraw() });
    }
}
impl ToggleClass {
    unsafe fn Turn_Off(&mut self) {
        self.IsOn = (false as u32);
        (unsafe { self.Flag_To_Redraw() });
    }
}
pub static mut StuckOn_0: std::cell::LazyCell<*mut ControlClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut CNC_Toggle_MouseX_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Toggle_MouseY_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Get_Mouse_X_1() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Toggle_MouseX_3));
}
pub unsafe fn Get_Mouse_Y_2() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Toggle_MouseY_4));
}
unsafe impl ControlClass for ToggleClass {
    unsafe fn Turn_On(&mut self) {
        self.IsOn = (true as u32);
        (unsafe { self.Flag_To_Redraw() });
    }
    unsafe fn Turn_Off(&mut self) {
        self.IsOn = (false as u32);
        (unsafe { self.Flag_To_Redraw() });
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !(flags != 0) {
            if ((((unsafe { Get_Mouse_X_1() }) - (self.X)) as u32) < (self.Width as u32))
                && ((((unsafe { Get_Mouse_Y_2() }) - (self.Y)) as u32) < (self.Height as u32))
            {
                if !(self.IsPressed != 0) {
                    self.IsPressed = (true as u32);
                    (unsafe { self.Flag_To_Redraw() });
                }
            } else {
                if (self.IsPressed != 0) {
                    self.IsPressed = (false as u32);
                    (unsafe { self.Flag_To_Redraw() });
                }
            }
        }
        (unsafe { self.Sticky_Process(flags) });
        if (((flags) & (1_u32)) != 0) {
            self.IsPressed = (true as u32);
            (unsafe { self.Flag_To_Redraw() });
            flags &= (!1 as u32);
            (unsafe { self.Action(flags, key) });
            (*key) = 0;
            return ((true) as i32);
        }
        if (((flags) & (4_u32)) != 0) {
            if (self.IsPressed != 0) {
                if (self.IsToggleType != 0) {
                    self.IsOn = (((self.IsOn as i32) == (false as i32)) as u32);
                }
                self.IsPressed = (false as u32);
            } else {
                flags &= (!4 as u32);
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !(flags != 0) {
            if ((((unsafe { Get_Mouse_X_1() }) - (self.X)) as u32) < (self.Width as u32))
                && ((((unsafe { Get_Mouse_Y_2() }) - (self.Y)) as u32) < (self.Height as u32))
            {
                if !(self.IsPressed != 0) {
                    self.IsPressed = (true as u32);
                    (unsafe { self.Flag_To_Redraw() });
                }
            } else {
                if (self.IsPressed != 0) {
                    self.IsPressed = (false as u32);
                    (unsafe { self.Flag_To_Redraw() });
                }
            }
        }
        (unsafe { self.Sticky_Process(flags) });
        if (((flags) & (1_u32)) != 0) {
            self.IsPressed = (true as u32);
            (unsafe { self.Flag_To_Redraw() });
            flags &= (!1 as u32);
            (unsafe { self.Action(flags, key) });
            (*key) = 0;
            return ((true) as i32);
        }
        if (((flags) & (4_u32)) != 0) {
            if (self.IsPressed != 0) {
                if (self.IsToggleType != 0) {
                    self.IsOn = (((self.IsOn as i32) == (false as i32)) as u32);
                }
                self.IsPressed = (false as u32);
            } else {
                flags &= (!4 as u32);
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StuckOn_0);
    std::cell::LazyCell::force(&*&raw const CNC_Toggle_MouseX_3);
    std::cell::LazyCell::force(&*&raw const CNC_Toggle_MouseY_4);
}
