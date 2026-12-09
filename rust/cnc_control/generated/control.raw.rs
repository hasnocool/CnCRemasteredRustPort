extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
}
impl GadgetClass {
    pub unsafe fn construct_2(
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
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Flags = flags;
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((1) | (4)) as u32);
        }
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
    }
}
impl CopyConstructibleUnsafe for GadgetClass {
    unsafe fn copy_constructor(this: *mut Self, gadget: *const GadgetClass) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = (*gadget).X;
        (*this).Y = (*gadget).Y;
        (*this).Width = (*gadget).Width;
        (*this).Height = (*gadget).Height;
        (*this).IsToRepaint = (*gadget).IsToRepaint;
        (*this).IsSticky = (*gadget).IsSticky;
        (*this).IsDisabled = (*gadget).IsDisabled;
        (*this).Flags = (*gadget).Flags;
    }
}
impl GadgetClass {}
impl GadgetClass {
    unsafe fn Action(&mut self, flags: u32, _a1: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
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
    unsafe fn Sticky_Process(&mut self, flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (1_u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_0)) =
                (self as *mut GadgetClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_0))
            == (self as *mut GadgetClass))
            && (((flags) & (4_u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_0)) = std::ptr::null_mut();
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MoveConstructibleUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ControlClass {
    pub ID: u32,
    Peer: *mut GadgetClass,
}
impl ControlClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
}
impl CopyConstructibleUnsafe for ControlClass {
    unsafe fn copy_constructor(this: *mut Self, control: *const ControlClass) {
        (&raw mut (*this).ID).write((*control).ID);
        (&raw mut (*this).Peer).write((*control).Peer);
    }
}
impl ControlClass {}
impl ControlClass {
    unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
    }
}
unsafe impl GadgetClass for ControlClass {
    unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe { (*self.Peer).Draw_Me((false as i32)) });
        }
        return (unsafe { self.Draw_Me(forced) });
    }
    unsafe fn Get_ID(&self) -> u32 {
        return (self.ID);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
            } else {
                (*key) = KeyNumType_KN_NONE;
            }
        }
        if !(self.Peer).is_null() {
            (unsafe {
                let _from: *mut ControlClass = &mut (*(self as *mut ControlClass));
                (*self.Peer).Peer_To_Peer(flags, key, _from)
            });
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
            } else {
                (*key) = KeyNumType_KN_NONE;
            }
        }
        if !(self.Peer).is_null() {
            (unsafe {
                let _from: *mut ControlClass = &mut (*(self as *mut ControlClass));
                (*self.Peer).Peer_To_Peer(flags, key, _from)
            });
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Get_ID(&self) -> u32 {
        return (self.ID);
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe { (*self.Peer).Draw_Me((false as i32)) });
        }
        return (unsafe { self.Draw_Me(forced) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
