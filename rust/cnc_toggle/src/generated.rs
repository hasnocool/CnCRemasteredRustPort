pub type anon_0 = u32;
pub const anon_0_LEFTPRESS: anon_0 = 1;
pub const anon_0_LEFTHELD: anon_0 = 2;
pub const anon_0_LEFTRELEASE: anon_0 = 4;
pub const anon_0_RIGHTPRESS: anon_0 = 16;
pub type KeyNumType = u32;
pub static mut StuckOn_1: *mut ControlClass = std::ptr::null_mut();
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
pub unsafe fn Sticky_Process(this: *mut Self, mut flags: u32) {
        if ((*this).IsSticky != 0) && (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            StuckOn_1 = this;
        }
        if (StuckOn_1 == (this))
            && (((flags) & (anon_0_LEFTRELEASE as u32)) != 0)
        {
            StuckOn_1 = std::ptr::null_mut();
        }
    }
pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if (forced != 0) || ((*this).IsToRepaint != 0) {
            (*this).IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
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
                ControlClass::Peer_To_Peer((*this).Peer, flags, key, _arg2)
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
#[derive(Copy, Clone, Default)]
pub struct ToggleClass {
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

    /// Packed bitfields: IsPressed bits 0..1, IsOn bits 1..2, IsToggleType bits 2..3.
    pub Bits: u32,
}
impl ToggleClass {
    #[inline]
    pub fn get_IsPressed(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPressed(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsOn(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOn(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToggleType(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToggleType(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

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
        ControlClass::construct(
            this as *mut ToggleClass as *mut ControlClass,
            id,
            x,
            y,
            w,
            h,
            ((anon_0_LEFTPRESS as u32) | (anon_0_LEFTRELEASE as u32)),
            (true) as i32,
        );
        (*this).set_IsPressed((false as u32));
        (*this).set_IsOn((false as u32));
        (*this).set_IsToggleType((false as u32));
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).set_IsOn( (true as u32));
        (unsafe { ControlClass::Flag_To_Redraw(this as *mut ControlClass) });
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).set_IsOn( (false as u32));
        (unsafe { ControlClass::Flag_To_Redraw(this as *mut ControlClass) });
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let overbutton: bool = ((((unsafe { crate::get_mouse_x() }) - (self.X)) < (self.Width))
            && (((unsafe { crate::get_mouse_y() }) - (self.Y)) < (self.Height)));
        if !(flags != 0) {
            if overbutton {
                if !(self.get_IsPressed() != 0) {
                    self.set_IsPressed( (true as u32));
                    (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass as *mut ControlClass)) });
                }
            } else {
                if (self.get_IsPressed() != 0) {
                    self.set_IsPressed( (false as u32));
                    (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass as *mut ControlClass)) });
                }
            }
        }
        (unsafe { ControlClass::Sticky_Process((self as *mut ToggleClass as *mut ControlClass), flags) });
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            self.set_IsPressed( (true as u32));
            (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass as *mut ControlClass)) });
            flags &= (!(anon_0_LEFTPRESS as i32) as u32);
            (unsafe { ControlClass::Action((self as *mut ToggleClass as *mut ControlClass), flags, key) });
            (*key) = KeyNumType_KN_NONE;
            return ((true) as i32);
        }
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            if (self.get_IsPressed() != 0) {
                if (self.get_IsToggleType() != 0) && (overbutton) {
                    self.set_IsOn( (((self.get_IsOn() as i32) == (false as i32)) as u32));
                }
                self.set_IsPressed( (false as u32));
                (unsafe { ControlClass::Flag_To_Redraw((self as *mut ToggleClass as *mut ControlClass)) });
            } else {
                flags &= (!(anon_0_LEFTRELEASE as i32) as u32);
            }
        }
        return (unsafe { ControlClass::Action((self as *mut ToggleClass as *mut ControlClass), flags, key) });
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
