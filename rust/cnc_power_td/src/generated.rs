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
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
pub type ColorType = u32;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_PURPLE: ColorType = 1;
pub const ColorType_CYAN: ColorType = 2;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_LTGREEN: ColorType = 4;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
pub const ColorType_BROWN: ColorType = 7;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_LTCYAN: ColorType = 9;
pub const ColorType_LTBLUE: ColorType = 10;
pub const ColorType_BLUE: ColorType = 11;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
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
pub struct MixFileClass {}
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
    pub RadWidth: i32,
    pub RadY: i32,
    pub RadHeight: i32,
}
pub type PowerClass_PowerEnums = u32;
pub const PowerClass_PowerEnums_POWER_STEP_LEVEL: PowerClass_PowerEnums = 100;
pub const PowerClass_PowerEnums_POWER_STEP_FACTOR: PowerClass_PowerEnums = 6;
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
    pub PowX: i32,
    pub PowY: i32,
    pub PowWidth: i32,
    pub PowHeight: i32,
    pub PowLineSpace: i32,
    pub PowLineWidth: i32,
    pub IsToRedraw: u32,
    IsActive: u32,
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
struct _modtable_10_SyncCell<T>(T);
impl<T> std::ops::Deref for _modtable_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _modtable_10_SyncCell<T> {}
unsafe impl<T> Send for _modtable_10_SyncCell<T> {}

unsafe fn __static_init__modtable_10() -> _modtable_10_SyncCell<[i32; 13]> {
    _modtable_10_SyncCell(unsafe { 
    [0, -1_i32, 0, 1, 0, -1_i32, -2_i32, -1_i32, 0, 1, 2, 1, 0]

    })
}

/// The static, initialised exactly once.
pub static _modtable_10: std::sync::OnceLock<_modtable_10_SyncCell<[i32; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _modtable_10_get() -> &'static [i32; 13] {
    &_modtable_10.get_or_init(|| unsafe { __static_init__modtable_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _modtable_10_get_mut() -> &'static mut [i32; 13] {
    let cell = _modtable_10.get_or_init(|| unsafe { __static_init__modtable_10() });
    &mut (*(cell as *const _modtable_10_SyncCell<[i32; 13]> as *mut _modtable_10_SyncCell<[i32; 13]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerShape_6_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerShape_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerShape_6_SyncCell<T> {}
unsafe impl<T> Send for PowerShape_6_SyncCell<T> {}

unsafe fn __static_init_PowerShape_6() -> PowerShape_6_SyncCell<*const c_void> {
    PowerShape_6_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static PowerShape_6: std::sync::OnceLock<PowerShape_6_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerShape_6_get() -> &'static *const c_void {
    &PowerShape_6.get_or_init(|| unsafe { __static_init_PowerShape_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerShape_6_get_mut() -> &'static mut *const c_void {
    let cell = PowerShape_6.get_or_init(|| unsafe { __static_init_PowerShape_6() });
    &mut (*(cell as *const PowerShape_6_SyncCell<*const c_void> as *mut PowerShape_6_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerBarShape_7_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerBarShape_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerBarShape_7_SyncCell<T> {}
unsafe impl<T> Send for PowerBarShape_7_SyncCell<T> {}

unsafe fn __static_init_PowerBarShape_7() -> PowerBarShape_7_SyncCell<*const c_void> {
    PowerBarShape_7_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static PowerBarShape_7: std::sync::OnceLock<PowerBarShape_7_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerBarShape_7_get() -> &'static *const c_void {
    &PowerBarShape_7.get_or_init(|| unsafe { __static_init_PowerBarShape_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerBarShape_7_get_mut() -> &'static mut *const c_void {
    let cell = PowerBarShape_7.get_or_init(|| unsafe { __static_init_PowerBarShape_7() });
    &mut (*(cell as *const PowerBarShape_7_SyncCell<*const c_void> as *mut PowerBarShape_7_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerButton_5_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerButton_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerButton_5_SyncCell<T> {}
unsafe impl<T> Send for PowerButton_5_SyncCell<T> {}

unsafe fn __static_init_PowerButton_5() -> PowerButton_5_SyncCell<PowerClass_PowerButtonClass> {
    PowerButton_5_SyncCell(unsafe {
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
pub static PowerButton_5: std::sync::OnceLock<PowerButton_5_SyncCell<PowerClass_PowerButtonClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerButton_5_get() -> &'static PowerClass_PowerButtonClass {
    &PowerButton_5.get_or_init(|| unsafe { __static_init_PowerButton_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerButton_5_get_mut() -> &'static mut PowerClass_PowerButtonClass {
    let cell = PowerButton_5.get_or_init(|| unsafe { __static_init_PowerButton_5() });
    &mut (*(cell as *const PowerButton_5_SyncCell<PowerClass_PowerButtonClass> as *mut PowerButton_5_SyncCell<PowerClass_PowerButtonClass>)).0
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
    }
unsafe fn One_Time(&mut self) {
        (unsafe { crate::rec_base(1, 0, 0, 0, 0) });
        let factor: i32 = (unsafe { crate::get_resolution_factor() });
        self.PowX = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut crate::SEEN_BUFF,
            )
        }) - (crate::MAP.RadWidth));
        self.PowY = (((crate::MAP.RadY)
            + (crate::MAP.RadHeight))
            + ((13) << (factor)));
        self.PowWidth = ((8) << (factor));
        self.PowHeight = ((unsafe {
            GraphicViewPortClass::Get_Height(
                &raw mut crate::SEEN_BUFF,
            )
        }) - (self.PowY));
        self.PowLineSpace = ((5) << (factor));
        self.PowLineWidth = ((self.PowWidth) - (4));
        (*PowerButton_5_get_mut()).X = self.PowX;
        (*PowerButton_5_get_mut()).Y = self.PowY;
        (*PowerButton_5_get_mut()).Width =
            ((self.PowWidth) - (1));
        (*PowerButton_5_get_mut()).Height = self.PowHeight;
        (*PowerShape_6_get_mut()) = (unsafe {
            crate::mix_retrieve(if ((factor) != 0) {
                c"HPOWER.SHP".as_ptr()
            } else {
                c"POWER.SHP".as_ptr()
            })
        });
        (*PowerBarShape_7_get_mut()) =
            (unsafe { crate::hires_retrieve((c"PWRBAR.SHP".as_ptr()).cast_mut()) });
    }
unsafe fn Draw_It(&mut self, complete: bool) {
        let mut power_color: i32 = 0_i32;
        if (complete) || (self.IsToRedraw != 0) {
            if (unsafe {
                GraphicViewPortClass::Lock(
                    crate::LOGIC_PAGE,
                )
            }) {
                if (crate::MAP.IsSidebarActive != 0) {
                    self.IsToRedraw = (false as u32);
                    let bottom: i32 = (((self.PowY) + (self.PowHeight)) - (1));
                    let mut power_height: i32 = if ((self.PowerHeight) == (self.DesiredPowerHeight)) {
                        ((self.PowerHeight)
                            + (((*_modtable_10_get_mut())
                                [(self.PowerBounce) as usize])
                                * (self.PowerDir as i32)))
                    } else {
                        self.PowerHeight
                    };
                    let mut drain_height: i32 = if ((self.DrainHeight) == (self.DesiredDrainHeight)) {
                        ((self.DrainHeight)
                            + (((*_modtable_10_get_mut())
                                [(self.DrainBounce) as usize])
                                * (self.DrainDir as i32)))
                    } else {
                        self.DrainHeight
                    };
                    power_height = (unsafe { crate::bound(power_height, 0, ((self.PowHeight) - (2))) });
                    drain_height = (unsafe { crate::bound(drain_height, 0, ((self.PowHeight) - (2))) });
                    crate::WINDOW_LIST
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWX) as usize] = 0;
                    crate::WINDOW_LIST
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWY) as usize] = 0;
                    crate::WINDOW_LIST
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWWIDTH) as usize] = (unsafe {
                        GraphicViewPortClass::Get_Width(
                            &raw mut crate::SEEN_BUFF,
                        )
                    });
                    crate::WINDOW_LIST
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWHEIGHT) as usize] = ((bottom) - (power_height));
                    (unsafe {
                        let _x: i32 = self.PowX;
                        let _y: i32 = self.PowY;
                        crate::rec_draw_shape(
                            (*PowerBarShape_7_get_mut()),
                            0,
                            _x,
                            _y,
                            WindowNumberType_WINDOW_CUSTOM,
                            16_u16,
                        )
                    });
                    (unsafe {
                        let _x: i32 = self.PowX;
                        let _y: i32 = ((self.PowY) + (100));
                        crate::rec_draw_shape(
                            (*PowerBarShape_7_get_mut()),
                            1,
                            _x,
                            _y,
                            WindowNumberType_WINDOW_CUSTOM,
                            16_u16,
                        )
                    });
                    crate::WINDOW_LIST
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWY) as usize] = ((bottom) - (power_height));
                    crate::WINDOW_LIST
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWHEIGHT) as usize] = ((unsafe {
                        GraphicViewPortClass::Get_Height(
                            &raw mut crate::SEEN_BUFF,
                        )
                    })
                        - (crate::WINDOW_LIST
                            [(WindowNumberType_WINDOW_CUSTOM) as usize]
                            [(WindowIndexType_WINDOWY) as usize]));
                    if (power_height != 0) {
                        power_color = 0;
                        if (((*crate::PLAYER_PTR)
                            .Drain)
                            > ((*crate::PLAYER_PTR)
                                .Power))
                        {
                            power_color = 2;
                        }
                        if (((*crate::PLAYER_PTR)
                            .Drain)
                            > (((*crate::PLAYER_PTR)
                                .Power)
                                * (2)))
                        {
                            power_color = 4;
                        }
                        (unsafe {
                            let _x: i32 = self.PowX;
                            let _y: i32 = ((self.PowY)
                                - (crate::WINDOW_LIST
                                    [(WindowNumberType_WINDOW_CUSTOM) as usize]
                                    [(WindowIndexType_WINDOWY) as usize]));
                            crate::rec_draw_shape(
                                (*PowerBarShape_7_get_mut()),
                                ((2) + (power_color)),
                                _x,
                                _y,
                                WindowNumberType_WINDOW_CUSTOM,
                                16_u16,
                            )
                        });
                        (unsafe {
                            let _x: i32 = self.PowX;
                            let _y: i32 = (((self.PowY)
                                - (crate::WINDOW_LIST[(WindowNumberType_WINDOW_CUSTOM) as usize]
                                    [(WindowIndexType_WINDOWY) as usize]))
                                + (100));
                            crate::rec_draw_shape(
                                (*PowerBarShape_7_get_mut()),
                                ((3) + (power_color)),
                                _x,
                                _y,
                                WindowNumberType_WINDOW_CUSTOM,
                                16_u16,
                            )
                        });
                    }
                    (unsafe {
                        crate::rec_draw_shape(
                            (*PowerShape_6_get_mut()),
                            0,
                            self.PowX,
                            (((bottom) - (drain_height)) + (1)),
                            WindowNumberType_WINDOW_MAIN,
                            0_u16,
                        )
                    });
                }
                (unsafe {
                    GraphicViewPortClass::Unlock(
                        crate::LOGIC_PAGE,
                    )
                });
            }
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
                self.IsToRedraw = (true as u32);
                (unsafe { crate::rec_redraw(0) });
                self.DrainBounce.postfix_dec();
            } else {
                if ((self.DrainHeight) != (self.DesiredDrainHeight)) {
                    self.DrainHeight += (self.DrainDir as i32);
                }
            }
            if (self.PowerBounce != 0) && ((self.PowerHeight) == (self.DesiredPowerHeight)) {
                self.IsToRedraw = (true as u32);
                (unsafe { crate::rec_redraw(0) });
                self.PowerBounce.postfix_dec();
            } else {
                if ((self.PowerHeight) != (self.DesiredPowerHeight)) {
                    self.PowerHeight += (self.PowerDir as i32);
                }
            }
            if ((olddrain) != (self.DrainHeight)) || ((oldpower) != (self.PowerHeight)) {
                self.IsToRedraw = (true as u32);
                (unsafe { crate::rec_redraw(0) });
            }
        }
        (unsafe { crate::rec_base(4, 0, x, y, 0) });
    }
unsafe fn Refresh_Cells(&mut self, cell: i16, list: *const i16) {
        if (((*list) as i32) == (32766)) {
            self.IsToRedraw = (true as u32);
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
                        + (((((*this).PowHeight) - (2)) - (retval))
                            / (PowerClass_PowerEnums_POWER_STEP_FACTOR as i32)));
                    value -= (PowerClass_PowerEnums_POWER_STEP_LEVEL as i32);
                }
                lp.postfix_inc();
            }
        }
        if (value != 0) {
            retval = ((retval)
                + (((((((*this).PowHeight) - (2)) - (retval))
                    / (PowerClass_PowerEnums_POWER_STEP_FACTOR as i32))
                    * (value))
                    / (PowerClass_PowerEnums_POWER_STEP_LEVEL as i32)));
        }
        retval = (unsafe { crate::bound(retval, 0, (((*this).PowHeight) - (2))) });
        return (retval);
    }
}

impl PowerClass_PowerButtonClass {
unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !(crate::MAP.IsSidebarActive != 0) {
            return ((false) as i32);
        }
        (unsafe {
            crate::rec_mouse_shape(0)
        });
        if ((unsafe {
            crate::power_fraction()
        }) < (256))
            && (((*crate::PLAYER_PTR).Power) > (0))
        {
            (unsafe {
                crate::rec_help(683, -1, -1, 3)
            });
        } else {
            (unsafe {
                crate::rec_help(682, -1, -1, 3)
            });
        }
        (unsafe { crate::rec_action(flags, (*key)) });
        return ((true) as i32);
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *PowerShape_6_get();
    *PowerBarShape_7_get();
    *PowerButton_5_get();
}
