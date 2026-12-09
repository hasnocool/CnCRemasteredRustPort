pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(Default)]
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
unsafe fn Action(&mut self, flags: u32, _a1: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Sticky_Process(&mut self, flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (1_u32)) != 0) {
            StuckOn_0 =
                (self as *mut GadgetClass);
        }
        if (StuckOn_0
            == (self as *mut GadgetClass))
            && (((flags) & (4_u32)) != 0)
        {
            StuckOn_0 = std::ptr::null_mut();
        }
    }
}

#[repr(C)]
#[derive(Default)]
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
    pub Peer: *mut GadgetClass,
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
        // `CONTROL.CPP:71-76`: the flattened base is
        // `GadgetClass(x, y, w, h, flags, sticky)` over an identical layout.
        GadgetClass::construct_2(this as *mut GadgetClass, x, y, w, h, flags, sticky);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
pub unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe { (*self.Peer).Draw_Me((false as i32)) });
        }
        return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut ControlClass as *mut GadgetClass), forced) });
    }
pub unsafe fn Get_ID(&self) -> u32 {
        return (self.ID);
    }
pub unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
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
        return (unsafe { GadgetClass::Action(&mut *(self as *mut ControlClass as *mut GadgetClass), flags, key) });
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

// ---------------------------------------------------------------------------
// What the translation cannot spell: the statics defined in
// `controlstub.cpp`, the copy constructors the normaliser dropped with
// cpp2rust's runtime traits, and the base notification the module sends.
// ---------------------------------------------------------------------------

/// `GADGET.CPP:65`'s class-static (`GadgetClass *GadgetClass::StuckOn = 0;`).
static mut StuckOn_0: *mut GadgetClass = std::ptr::null_mut();

impl GadgetClass {
    /// `GADGET.CPP:65`'s class-static, read and cleared for the harness.
    pub unsafe fn stuck_on_get() -> *mut GadgetClass {
        StuckOn_0
    }

    pub unsafe fn stuck_on_clear() {
        StuckOn_0 = std::ptr::null_mut();
    }

    /// `GADGET.CPP:133-145`: every field copied from the source gadget.
    pub unsafe fn copy_construct(this: *mut Self, gadget: *const GadgetClass) {
        (*this).X = (*gadget).X;
        (*this).Y = (*gadget).Y;
        (*this).Width = (*gadget).Width;
        (*this).Height = (*gadget).Height;
        (*this).IsToRepaint = (*gadget).IsToRepaint;
        (*this).IsSticky = (*gadget).IsSticky;
        (*this).IsDisabled = (*gadget).IsDisabled;
        (*this).Flags = (*gadget).Flags;
    }

    /// `GADGET.H:138`'s empty base body; the module's call is what the
    /// harness observes, so the notification is recorded with its arguments.
    pub unsafe fn Peer_To_Peer(&mut self, flags: u32, key: *mut KeyNumType,
                               from: *mut ControlClass) {
        crate::rec_peer_notify(flags, if key.is_null() { -1 } else { *key as i32 },
                               unsafe { (*from).ID });
    }
}

impl ControlClass {
    /// `CONTROL.CPP:94-99`: the base copy, then `ID` and the `Peer` link.
    pub unsafe fn copy_construct(this: *mut Self, control: *const ControlClass) {
        GadgetClass::copy_construct(this as *mut GadgetClass,
                                    control as *const GadgetClass);
        (*this).ID = (*control).ID;
        (*this).Peer = (*control).Peer;
    }
}

