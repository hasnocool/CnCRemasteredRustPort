use std::ffi::{c_char, c_void};
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_LEFTUP: GadgetClass_FlagEnum = 8;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
pub type MouseType = c_char;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub Power: i32,
    pub Drain: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsSticky: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RadarClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MouseClass {
    pub IsSidebarActive: u32,
}
pub type PowerClass_PowerEnums = u32;
pub const PowerClass_PowerEnums_POWER_X: PowerClass_PowerEnums = 240;
pub const PowerClass_PowerEnums_POWER_Y: PowerClass_PowerEnums = 97;
pub const PowerClass_PowerEnums_POWER_HEIGHT: PowerClass_PowerEnums = 80;
pub const PowerClass_PowerEnums_POWER_WIDTH: PowerClass_PowerEnums = 8;
pub const PowerClass_PowerEnums_POWER_LINE_SPACE: PowerClass_PowerEnums = 5;
pub const PowerClass_PowerEnums_POWER_LINE_WIDTH: PowerClass_PowerEnums = 3;
pub const PowerClass_PowerEnums_POWER_STEP_LEVEL: PowerClass_PowerEnums = 100;
pub const PowerClass_PowerEnums_POWER_STEP_FACTOR: PowerClass_PowerEnums = 5;
#[repr(C)]
#[derive(Copy, Clone)]
struct PowerClass_PowerButtonClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsSticky: u32,
}
impl Default for PowerClass_PowerButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PowerClass_PowerButtonClass =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PowerClass {
    /// Packed bitfields: IsToRedraw bits 0..1.
    pub Bits_IsToRedraw: u32,
    /// Packed bitfields: IsActive bits 0..1.
    Bits_IsActive: u32,
    FlashTimer: u32,
    RecordedDrain: i32,
    RecordedPower: i32,
    DesiredDrainHeight: i32,
    DesiredPowerHeight: i32,
    DrainHeight: i32,
    PowerHeight: i32,
    DrainBounce: i32,
    PowerBounce: i32,
    PowerDir: i16,
    DrainDir: i16,
}
impl PowerClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl Default for PowerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PowerClass = std::mem::zeroed();

                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _modtable_7_SyncCell<T>(T);
impl<T> std::ops::Deref for _modtable_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _modtable_7_SyncCell<T> {}
unsafe impl<T> Send for _modtable_7_SyncCell<T> {}

unsafe fn __static_init__modtable_7() -> _modtable_7_SyncCell<[i32; 13]> {
    _modtable_7_SyncCell(unsafe {
    [0, -1_i32, 0, 1, 0, -1_i32, -2_i32, -1_i32, 0, 1, 2, 1, 0]

    })
}

/// The static, initialised exactly once.
pub static _modtable_7: std::sync::OnceLock<_modtable_7_SyncCell<[i32; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _modtable_7_get() -> &'static [i32; 13] {
    &_modtable_7.get_or_init(|| unsafe { __static_init__modtable_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _modtable_7_get_mut() -> &'static mut [i32; 13] {
    let cell = _modtable_7.get_or_init(|| unsafe { __static_init__modtable_7() });
    &mut (*(cell as *const _modtable_7_SyncCell<[i32; 13]> as *mut _modtable_7_SyncCell<[i32; 13]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerShape_5_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerShape_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerShape_5_SyncCell<T> {}
unsafe impl<T> Send for PowerShape_5_SyncCell<T> {}

unsafe fn __static_init_PowerShape_5() -> PowerShape_5_SyncCell<*const c_void> {
    PowerShape_5_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static PowerShape_5: std::sync::OnceLock<PowerShape_5_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerShape_5_get() -> &'static *const c_void {
    &PowerShape_5.get_or_init(|| unsafe { __static_init_PowerShape_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerShape_5_get_mut() -> &'static mut *const c_void {
    let cell = PowerShape_5.get_or_init(|| unsafe { __static_init_PowerShape_5() });
    &mut (*(cell as *const PowerShape_5_SyncCell<*const c_void> as *mut PowerShape_5_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerBarShape_6_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerBarShape_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerBarShape_6_SyncCell<T> {}
unsafe impl<T> Send for PowerBarShape_6_SyncCell<T> {}

unsafe fn __static_init_PowerBarShape_6() -> PowerBarShape_6_SyncCell<*const c_void> {
    PowerBarShape_6_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static PowerBarShape_6: std::sync::OnceLock<PowerBarShape_6_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerBarShape_6_get() -> &'static *const c_void {
    &PowerBarShape_6.get_or_init(|| unsafe { __static_init_PowerBarShape_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerBarShape_6_get_mut() -> &'static mut *const c_void {
    let cell = PowerBarShape_6.get_or_init(|| unsafe { __static_init_PowerBarShape_6() });
    &mut (*(cell as *const PowerBarShape_6_SyncCell<*const c_void> as *mut PowerBarShape_6_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerButton_4_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerButton_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerButton_4_SyncCell<T> {}
unsafe impl<T> Send for PowerButton_4_SyncCell<T> {}

unsafe fn __static_init_PowerButton_4() -> PowerButton_4_SyncCell<PowerClass_PowerButtonClass> {
    PowerButton_4_SyncCell(unsafe {
        {
            // The shipped default constructor (`POWER.H:64`):
            // `GadgetClass(0,0,0,0,LEFTPRESS|LEFTRELEASE|LEFTHELD
            // |LEFTUP|RIGHTPRESS,true)` with the sticky OR.
            let mut __v: PowerClass_PowerButtonClass = std::mem::zeroed();
            __v.X = 0_i32;
            __v.Y = 0_i32;
            __v.Width = 0_i32;
            __v.Height = 0_i32;
            __v.IsSticky = 1_u32;
            __v.Flags = (1_u32 | 4_u32 | 2_u32 | 8_u32 | 16_u32);
            if __v.IsSticky != 0 {
                __v.Flags |= 1_u32 | 4_u32;
            }
            __v
        }

    })
}
/// The static, initialised exactly once.
pub static PowerButton_4: std::sync::OnceLock<PowerButton_4_SyncCell<PowerClass_PowerButtonClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerButton_4_get() -> &'static PowerClass_PowerButtonClass {
    &PowerButton_4.get_or_init(|| unsafe { __static_init_PowerButton_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerButton_4_get_mut() -> &'static mut PowerClass_PowerButtonClass {
    let cell = PowerButton_4.get_or_init(|| unsafe { __static_init_PowerButton_4() });
    &mut (*(cell as *const PowerButton_4_SyncCell<PowerClass_PowerButtonClass> as *mut PowerButton_4_SyncCell<PowerClass_PowerButtonClass>)).0
}
impl PowerClass {
unsafe fn Init_Clear(&mut self) {
        (unsafe { crate::rec_base(2, 0, 0, 0, 0) });
        self.RecordedDrain = -1_i32;
        self.RecordedPower = -1_i32;
        self.DesiredDrainHeight = 0;
        self.DesiredPowerHeight = 0;
        self.DrainHeight = 0;
        self.PowerHeight = 0;
        self.PowerBounce = 0;
        self.DrainBounce = 0;
        self.DrainDir = 0_i16;
        self.PowerDir = 0_i16;
        self.FlashTimer = 0_u32;
    }
unsafe fn One_Time(&mut self) {
        (unsafe { crate::rec_base(1, 0, 0, 0, 0) });
        (*PowerButton_4_get_mut()).X =
            ((PowerClass_PowerEnums_POWER_X as i32) * (1));
        (*PowerButton_4_get_mut()).Y =
            ((PowerClass_PowerEnums_POWER_Y as i32) * (1));
        (*PowerButton_4_get_mut()).Width =
            (((PowerClass_PowerEnums_POWER_WIDTH as i32) * (1)) - (1));
        (*PowerButton_4_get_mut()).Height =
            ((PowerClass_PowerEnums_POWER_HEIGHT as i32) * (1));
        (*PowerShape_5_get_mut()) =
            (unsafe { crate::mfcd_retrieve(c"POWER.SHP".as_ptr()) });
        (*PowerBarShape_6_get_mut()) =
            (unsafe { crate::mfcd_retrieve(c"POWERBAR.SHP".as_ptr()) });
    }
unsafe fn Draw_It(&mut self, complete: bool) {
        if (complete) || (self.get_IsToRedraw() != 0) {
            if (unsafe {
                crate::rec_lock(crate::LOCK_SUCCEEDS)
            }) {
                if (crate::MAP.IsSidebarActive != 0) {
                    self.set_IsToRedraw( (false as u32));
                    let mut flags: u16 = 0_u16;
                    let mut remap: *const c_void = std::ptr::null();
                    if ((self.FlashTimer) > (1_u32))
                        && ((((self.FlashTimer).wrapping_rem(3_u32)) & (1_u32)) != (0_u32))
                    {
                        flags = (((flags as i32) | (256)) as u16);
                        remap = (crate::FADING_RED
                            .as_mut_ptr()
                            as *const c_void);
                    }
                    (unsafe {
                        crate::rec_draw_shape(
                            (*PowerBarShape_6_get_mut()),
                            0,
                            ((240) * (1)),
                            ((88) * (1)),
                            WindowNumberType_WINDOW_MAIN,
                            ((((flags as i32) | (0)) | (16)) as u16),
                            remap,
                        )
                    });
                    let mut bottom: i32 = ((((PowerClass_PowerEnums_POWER_Y as i32)
                        + (PowerClass_PowerEnums_POWER_HEIGHT as i32))
                        - (1))
                        * (1));
                    let mut power_height: i32 = if ((self.PowerHeight) == (self.DesiredPowerHeight)) {
                        ((self.PowerHeight)
                            + (((*_modtable_7_get_mut())
                                [(self.PowerBounce) as usize])
                                * (self.PowerDir as i32)))
                    } else {
                        self.PowerHeight
                    };
                    let mut drain_height: i32 = if ((self.DrainHeight) == (self.DesiredDrainHeight)) {
                        ((self.DrainHeight)
                            + (((*_modtable_7_get_mut())
                                [(self.DrainBounce) as usize])
                                * (self.DrainDir as i32)))
                    } else {
                        self.DrainHeight
                    };
                    power_height = (unsafe {
                        crate::bound(
                            power_height,
                            0,
                            ((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)),
                        )
                    });
                    drain_height = (unsafe {
                        crate::bound(
                            drain_height,
                            0,
                            ((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)),
                        )
                    });
                    if (power_height != 0) {
                        let mut color1: i32 = 3;
                        let mut color2: i32 = 4;
                        if (((*crate::PLAYER_PTR)
                            .Drain)
                            > ((*crate::PLAYER_PTR)
                                .Power))
                        {
                            color1 = 214;
                            color2 = 211;
                        }
                        if (((*crate::PLAYER_PTR)
                            .Drain)
                            > (((*crate::PLAYER_PTR)
                                .Power)
                                * (2)))
                        {
                            color1 = 235;
                            color2 = 230;
                        }
                        bottom = (((175) * (1)) + (1));
                        (unsafe {
                            let _sy: i32 = ((bottom) - (power_height));
                            let _dy: i32 = bottom;
                            crate::fill_rect(((245) * (1)),
                                _sy,
                                (((245) * (1)) + (1)),
                                _dy,
                                (color2 as u8),
                            )
                        });
                        (unsafe {
                            let _sy: i32 = ((bottom) - (power_height));
                            let _dy: i32 = bottom;
                            crate::fill_rect(((246) * (1)),
                                _sy,
                                (((246) * (1)) + (1)),
                                _dy,
                                (color1 as u8),
                            )
                        });
                    }
                    (unsafe {
                        crate::rec_draw_shape(
                            (*PowerShape_5_get_mut()),
                            0,
                            (((PowerClass_PowerEnums_POWER_X as i32) * (1)) + (1)),
                            ((bottom) - ((drain_height) + ((2) * (1)))),
                            WindowNumberType_WINDOW_MAIN,
                            (((flags as i32) | (0)) as u16),
                            remap,
                        )
                    });
                }
                (unsafe {
                    crate::rec_unlock()
                });
            };
        }
        (unsafe { crate::rec_base(3, (complete as i32), 0, 0, 0) });
    }
unsafe fn AI(&mut self, input: *mut i32, x: i32, y: i32) {
        if (crate::MAP.IsSidebarActive != 0) {
            let olddrain: i32 = self.DrainHeight;
            let oldpower: i32 = self.PowerHeight;
            if (((*crate::PLAYER_PTR).Power)
                != (self.RecordedPower))
            {
                self.DesiredPowerHeight = (unsafe {
                    PowerClass::Power_Height(
                        (self as *mut PowerClass),
                        (*crate::PLAYER_PTR).Power,
                    )
                });
                self.RecordedPower =
                    (*crate::PLAYER_PTR).Power;
                self.PowerBounce = 12;
                if ((self.PowerHeight) > (self.DesiredPowerHeight)) {
                    self.PowerDir = (-1_i32 as i16);
                } else if ((self.PowerHeight) < (self.DesiredPowerHeight)) {
                    self.PowerDir = 1_i16;
                } else {
                    self.PowerBounce = 0;
                }
            }
            if (((*crate::PLAYER_PTR).Drain)
                != (self.RecordedDrain))
            {
                self.DesiredDrainHeight = (unsafe {
                    PowerClass::Power_Height(
                        (self as *mut PowerClass),
                        (*crate::PLAYER_PTR).Drain,
                    )
                });
                self.RecordedDrain =
                    (*crate::PLAYER_PTR).Drain;
                self.DrainBounce = 12;
                if ((self.DrainHeight) > (self.DesiredDrainHeight)) {
                    self.DrainDir = (-1_i32 as i16);
                } else if ((self.DrainHeight) < (self.DesiredDrainHeight)) {
                    self.DrainDir = 1_i16;
                } else {
                    self.DrainBounce = 0;
                }
            }
            if (self.DrainBounce != 0) && ((self.DrainHeight) == (self.DesiredDrainHeight)) {
                self.set_IsToRedraw( (true as u32));
                (unsafe { crate::rec_redraw(0) });
                self.DrainBounce.postfix_dec();
            } else {
                if ((self.DrainHeight) != (self.DesiredDrainHeight)) {
                    self.DrainHeight += (self.DrainDir as i32);
                }
            }
            if (self.PowerBounce != 0) && ((self.PowerHeight) == (self.DesiredPowerHeight)) {
                self.set_IsToRedraw( (true as u32));
                (unsafe { crate::rec_redraw(0) });
                self.PowerBounce.postfix_dec();
            } else {
                if ((self.PowerHeight) != (self.DesiredPowerHeight)) {
                    self.PowerHeight += (self.PowerDir as i32);
                }
            }
            if ((olddrain) != (self.DrainHeight)) || ((oldpower) != (self.PowerHeight)) {
                self.set_IsToRedraw( (true as u32));
                (unsafe { crate::rec_redraw(0) });
            }
            if ((self.FlashTimer) > (0_u32)) {
                self.set_IsToRedraw( (true as u32));
                (unsafe { crate::rec_redraw(0) });
            }
        }
        (unsafe { crate::rec_base(4, 0, x, y, 0) });
    }
unsafe fn Refresh_Cells(&mut self, cell: i16, list: *const i16) {
        if (((*list) as i32) == (32766)) {
            self.set_IsToRedraw( (true as u32));
            (unsafe { crate::rec_redraw(0) });
        }
        (unsafe { crate::rec_base(5, 0, 0, 0, (cell as i32)) });
    }
unsafe fn Power_Height(this: *mut Self, mut value: i32) -> i32 {
        let mut num: i32 = ((value) / (PowerClass_PowerEnums_POWER_STEP_LEVEL as i32));
        let mut retval: i32 = 0;
        {
            let mut lp: i32 = 0;
            'loop_: while ((lp) < (num)) {
                'for_body: {
                    retval = ((retval)
                        + ((((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)) - (retval))
                            / (PowerClass_PowerEnums_POWER_STEP_FACTOR as i32)));
                    value -= (PowerClass_PowerEnums_POWER_STEP_LEVEL as i32);
                }
                lp.postfix_inc();
            }
        }
        if (value != 0) {
            retval = ((retval)
                + ((((((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)) - (retval))
                    / (PowerClass_PowerEnums_POWER_STEP_FACTOR as i32))
                    * (value))
                    / (PowerClass_PowerEnums_POWER_STEP_LEVEL as i32)));
        }
        retval = (unsafe {
            crate::bound(
                retval,
                0,
                ((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)),
            )
        });
        return (retval);
    }
pub unsafe fn Flash_Power(this: *mut Self) {
        (*this).FlashTimer = 15_u32;
        (*this).set_IsToRedraw( (true as u32));
        (unsafe { crate::rec_redraw(0) });
    }
}

impl PowerClass_PowerButtonClass {
unsafe fn Action(&mut self, mut flags: u32, key: *mut i32) -> i32 {
        if !(crate::MAP.IsSidebarActive != 0) {
            return ((false) as i32);
        }
        (unsafe {
            crate::rec_mouse_shape(0, false)
        });
        if ((unsafe {
            crate::power_fraction()
        }) < (1))
            && (((*crate::PLAYER_PTR).Power) > (0))
        {
            (unsafe {
                crate::rec_help(683,
                    -1_i32,
                    -1_i32,
                    (crate::grey_scheme_color() as i32),
                    false,
                    0,
                )
            });
        } else {
            (unsafe {
                crate::rec_help(682,
                    -1_i32,
                    -1_i32,
                    (crate::grey_scheme_color() as i32),
                    false,
                    0,
                )
            });
        }
        (unsafe { crate::rec_action(flags, (*key)) });
        return ((true) as i32);
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *PowerShape_5_get();
    *PowerBarShape_6_get();
    *PowerButton_4_get();
}
