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
impl GadgetClass {}
impl GadgetClass {
    unsafe fn Get_ID(&self) -> u32 {
        return ((0) as u32);
    }
}
impl GadgetClass {
    unsafe fn Action(&mut self, flags: u32, _a1: *mut i32) -> i32 {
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
    Peer: *mut GadgetClass,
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
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
        (*this).ID = id;
        (*this).Peer = std::ptr::null_mut();
    }
}
impl ControlClass {}
impl ControlClass {
    unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
    }
}
impl GadgetClass {
    unsafe fn Peer_To_Peer(&mut self, flags: u32, key: *mut i32, from: *mut ControlClass) {
        (unsafe { CNC_Control_Peer_Notify_1(flags, (*key), (*from).ID) });
    }
}
pub static mut StuckOn_0: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
pub struct CNC_Control_PeerRecord {
    pub Calls: i32,
    pub Flags: [u32; 4],
    pub Key: [i32; 4],
    pub FromID: [u32; 4],
}
pub static mut PeerRecord_2: std::cell::LazyCell<CNC_Control_PeerRecord> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Control_PeerRecord>::default() });
pub unsafe fn CNC_Control_Peer_Notify_1(mut flags: u32, mut key: i32, mut from_id: u32) {
    let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut PeerRecord_2)).Calls;
    if ((i) < (4)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PeerRecord_2)).Flags[(i) as usize] = flags;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PeerRecord_2)).Key[(i) as usize] = key;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PeerRecord_2)).FromID[(i) as usize] =
            from_id;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PeerRecord_2))
        .Calls
        .postfix_inc();
}
pub unsafe fn CNC_Control_Peer_Record_Get_3() -> *const CNC_Control_PeerRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PeerRecord_2))
        as *mut CNC_Control_PeerRecord)
        .cast_const();
}
pub unsafe fn CNC_Control_Peer_Record_Reset_4() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PeerRecord_2)).Calls = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PeerRecord_2)).Flags
                    [(i) as usize] = 4294967295_u32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PeerRecord_2)).Key[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PeerRecord_2)).FromID
                    [(i) as usize] = 4294967295_u32;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_Control_Stuck_Reset_5() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_0)) = std::ptr::null_mut();
}
pub unsafe fn CNC_Control_Stuck_Get_6() -> *mut ::libc::c_void {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_0)) as *mut ::libc::c_void);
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
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe {
                let _from: *mut ControlClass = &mut (*(self as *mut ControlClass));
                (*self.Peer).Peer_To_Peer(flags, key, _from)
            });
        }
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (32768_u32)) as i32);
            } else {
                (*key) = 0;
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe {
                let _from: *mut ControlClass = &mut (*(self as *mut ControlClass));
                (*self.Peer).Peer_To_Peer(flags, key, _from)
            });
        }
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (32768_u32)) as i32);
            } else {
                (*key) = 0;
            }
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StuckOn_0);
    std::cell::LazyCell::force(&*&raw const PeerRecord_2);
}
