#[repr(C)]
#[derive(Copy, Clone, Default)]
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
unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
unsafe fn Sticky_Process(&mut self, mut flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (1_u32)) != 0) {
            (*StuckOn_0_get_mut()) =
                (self as *mut ControlClass);
        }
        if ((*StuckOn_0_get_mut())
            == (self as *mut ControlClass))
            && (((flags) & (4_u32)) != 0)
        {
            (*StuckOn_0_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut i32) -> i32 {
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
#[derive(Copy, Clone, Default)]
pub struct ToggleClass {
    pub ID: u32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,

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
        // `ToggleClass(unsigned id, int x, int y, int w, int h)`
        //   : ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true)
        // from `TOGGLE.CPP:62-67`; the flattened layout is identical.
        ControlClass::construct(this as *mut ControlClass, id, x, y, w, h, 5_u32, 1);
        (*this).set_IsPressed(0_u32);
        (*this).set_IsOn(0_u32);
        (*this).set_IsToggleType(0_u32);
        (*this).set_IsPressed( (false as u32));
        (*this).set_IsOn( (false as u32));
        (*this).set_IsToggleType( (false as u32));
    }
pub unsafe fn Turn_On(&mut self) {
        self.set_IsOn( (true as u32));
        (unsafe { self.Flag_To_Redraw() });
    }
pub unsafe fn Turn_Off(&mut self) {
        self.set_IsOn( (false as u32));
        (unsafe { self.Flag_To_Redraw() });
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut i32) -> i32 {
        if !(flags != 0) {
            if ((((unsafe { Get_Mouse_X_1() }) - (self.X)) as u32) < (self.Width as u32))
                && ((((unsafe { Get_Mouse_Y_2() }) - (self.Y)) as u32) < (self.Height as u32))
            {
                if !(self.get_IsPressed() != 0) {
                    self.set_IsPressed( (true as u32));
                    (unsafe { self.Flag_To_Redraw() });
                }
            } else {
                if (self.get_IsPressed() != 0) {
                    self.set_IsPressed( (false as u32));
                    (unsafe { self.Flag_To_Redraw() });
                }
            }
        }
        (unsafe { self.Sticky_Process(flags) });
        if (((flags) & (1_u32)) != 0) {
            self.set_IsPressed( (true as u32));
            (unsafe { self.Flag_To_Redraw() });
            flags &= (!1 as u32);
            (unsafe { ControlClass::Action(&mut *(self as *mut ToggleClass as *mut ControlClass), flags, key) });
            (*key) = 0;
            return ((true) as i32);
        }
        if (((flags) & (4_u32)) != 0) {
            if (self.get_IsPressed() != 0) {
                if (self.get_IsToggleType() != 0) {
                    self.set_IsOn( (((self.get_IsOn() as i32) == (false as i32)) as u32));
                }
                self.set_IsPressed( (false as u32));
            } else {
                flags &= (!4 as u32);
            }
        }
        return (unsafe { ControlClass::Action(&mut *(self as *mut ToggleClass as *mut ControlClass), flags, key) });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StuckOn_0_SyncCell<T>(T);
impl<T> std::ops::Deref for StuckOn_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StuckOn_0_SyncCell<T> {}
unsafe impl<T> Send for StuckOn_0_SyncCell<T> {}

unsafe fn __static_init_StuckOn_0() -> StuckOn_0_SyncCell<*mut ControlClass> {
    StuckOn_0_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static StuckOn_0: std::sync::OnceLock<StuckOn_0_SyncCell<*mut ControlClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_0_get() -> &'static *mut ControlClass {
    &StuckOn_0.get_or_init(|| unsafe { __static_init_StuckOn_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_0_get_mut() -> &'static mut *mut ControlClass {
    let cell = StuckOn_0.get_or_init(|| unsafe { __static_init_StuckOn_0() });
    &mut (*(cell as *const StuckOn_0_SyncCell<*mut ControlClass> as *mut StuckOn_0_SyncCell<*mut ControlClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Toggle_MouseX_3_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Toggle_MouseX_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Toggle_MouseX_3_SyncCell<T> {}
unsafe impl<T> Send for CNC_Toggle_MouseX_3_SyncCell<T> {}

unsafe fn __static_init_CNC_Toggle_MouseX_3() -> CNC_Toggle_MouseX_3_SyncCell<i32> {
    CNC_Toggle_MouseX_3_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Toggle_MouseX_3: std::sync::OnceLock<CNC_Toggle_MouseX_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Toggle_MouseX_3_get() -> &'static i32 {
    &CNC_Toggle_MouseX_3.get_or_init(|| unsafe { __static_init_CNC_Toggle_MouseX_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Toggle_MouseX_3_get_mut() -> &'static mut i32 {
    let cell = CNC_Toggle_MouseX_3.get_or_init(|| unsafe { __static_init_CNC_Toggle_MouseX_3() });
    &mut (*(cell as *const CNC_Toggle_MouseX_3_SyncCell<i32> as *mut CNC_Toggle_MouseX_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Toggle_MouseY_4_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Toggle_MouseY_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Toggle_MouseY_4_SyncCell<T> {}
unsafe impl<T> Send for CNC_Toggle_MouseY_4_SyncCell<T> {}

unsafe fn __static_init_CNC_Toggle_MouseY_4() -> CNC_Toggle_MouseY_4_SyncCell<i32> {
    CNC_Toggle_MouseY_4_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Toggle_MouseY_4: std::sync::OnceLock<CNC_Toggle_MouseY_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Toggle_MouseY_4_get() -> &'static i32 {
    &CNC_Toggle_MouseY_4.get_or_init(|| unsafe { __static_init_CNC_Toggle_MouseY_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Toggle_MouseY_4_get_mut() -> &'static mut i32 {
    let cell = CNC_Toggle_MouseY_4.get_or_init(|| unsafe { __static_init_CNC_Toggle_MouseY_4() });
    &mut (*(cell as *const CNC_Toggle_MouseY_4_SyncCell<i32> as *mut CNC_Toggle_MouseY_4_SyncCell<i32>)).0
}
pub unsafe fn Get_Mouse_X_1() -> i32 {
    return (*CNC_Toggle_MouseX_3_get_mut());
}
pub unsafe fn Get_Mouse_Y_2() -> i32 {
    return (*CNC_Toggle_MouseY_4_get_mut());
}

pub unsafe fn __cpp2rust_init_globals() {
    *StuckOn_0_get();
    *CNC_Toggle_MouseX_3_get();
    *CNC_Toggle_MouseY_4_get();
}

impl ToggleClass {
    // The flattened base's two methods, reached over the identical prefix --
    // `GADGET.CPP:668-671` and `GADGET.CPP:691-700` through the stub.
    unsafe fn Flag_To_Redraw(&mut self) {
        ControlClass::Flag_To_Redraw(&mut *(self as *mut ToggleClass as *mut ControlClass));
    }

    unsafe fn Sticky_Process(&mut self, flags: u32) {
        ControlClass::Sticky_Process(
            &mut *(self as *mut ToggleClass as *mut ControlClass),
            flags,
        );
    }
}

// ---------------------------------------------------------------------------
// Stable names for the lowered C++ statics. cpp2rust numbers globals per
// translation unit, and the crate wrapper must not depend on those numbers.
// The state is the shipped `GADGET.CPP:64` sticky pointer and the cursor the
// forced-call path reads through `WIN32LIB/MOUSE.H:114-117`.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_toggle_mouse_set(mouse_x: i32, mouse_y: i32) {
    *CNC_Toggle_MouseX_3_get_mut() = mouse_x;
    *CNC_Toggle_MouseY_4_get_mut() = mouse_y;
}

pub unsafe fn cnc_toggle_stuck_get() -> *mut ControlClass {
    *StuckOn_0_get_mut()
}

pub unsafe fn cnc_toggle_stuck_reset() {
    *StuckOn_0_get_mut() = std::ptr::null_mut();
}
