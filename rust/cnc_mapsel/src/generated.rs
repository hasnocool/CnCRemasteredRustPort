use std::ffi::{c_char};
pub type MouseType = u8;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub const MouseType_MOUSE_CAN_ATTACK: MouseType = 22;
pub const MouseType_MOUSE_COUNT: MouseType = 42;
pub type ColorType = u16;
pub const ColorType_WHITE: ColorType = 15;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RGBClass {
    pub Red: u8,
    pub Green: u8,
    pub Blue: u8,
}
impl RGBClass {
    pub unsafe fn construct_1(this: *mut Self, mut red: u8, mut green: u8, mut blue: u8) {
        (&raw mut (*this).Red).write((((red as i32) >> (2)) as u8));
        (&raw mut (*this).Green).write((((green as i32) >> (2)) as u8));
        (&raw mut (*this).Blue).write((((blue as i32) >> (2)) as u8));
    }
}
impl Default for RGBClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RGBClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_0 = u32;
pub const anon_0_COLOR_COUNT: anon_0 = 256;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PaletteClass {
    pub SetCalls: i32,
    Palette: [RGBClass; 256],
}
impl PaletteClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut index: u32) -> *mut RGBClass {
        return &mut ((*this).Palette
            [((index).wrapping_rem((anon_0_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut index: u32) -> *const RGBClass {
        return &((*this).Palette[((index).wrapping_rem((anon_0_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn Set(this: *mut Self) {
        (*this).SetCalls.postfix_inc();
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SystemTimerClass {}
impl SystemTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> i32 {
        return (unsafe { crate::system_tick() });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { crate::system_tick() });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(Clone)]
pub struct BasicTimerClass_SystemTimerClass_ {
    Timer: SystemTimerClass,
    Started: u32,
}
impl BasicTimerClass_SystemTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<SystemTimerClass>::default());
        (&raw mut (*this).Started).write(
            ((unsafe { SystemTimerClass::operator_call(&raw const (*this).Timer) }) as u32)
                .wrapping_sub(set),
        );
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        return (((unsafe { SystemTimerClass::operator_call(&raw const (*this).Timer) }) as u32)
            .wrapping_sub((*this).Started));
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct CDTimerClass_SystemTimerClass_ {
    Timer: SystemTimerClass,
    Started: u32,
    DelayTime: u32,
    WasStarted: bool,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<SystemTimerClass>::default());
        (&raw mut (*this).Started).write(
            (unsafe { SystemTimerClass::operator_call(&raw const (*this).Timer) }) as u32,
        );
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                (unsafe { BasicTimerClass_SystemTimerClass_::Value(this as *const BasicTimerClass_SystemTimerClass_) });
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            } else {
                return ((0) as u32);
            }
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_SystemTimerClass_::Value(this) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct antmission_5_SyncCell<T>(T);
impl<T> std::ops::Deref for antmission_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for antmission_5_SyncCell<T> {}
unsafe impl<T> Send for antmission_5_SyncCell<T> {}

unsafe fn __static_init_antmission_5() -> antmission_5_SyncCell<[*const c_char; 5]> {
    antmission_5_SyncCell(unsafe { 
        [
            std::ptr::null(),
            c"SCA01EA.INI".as_ptr(),
            c"SCA02EA.INI".as_ptr(),
            c"SCA03EA.INI".as_ptr(),
            c"SCA04EA.INI".as_ptr(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static antmission_5: std::sync::OnceLock<antmission_5_SyncCell<[*const c_char; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn antmission_5_get() -> &'static [*const c_char; 5] {
    &antmission_5.get_or_init(|| unsafe { __static_init_antmission_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn antmission_5_get_mut() -> &'static mut [*const c_char; 5] {
    let cell = antmission_5.get_or_init(|| unsafe { __static_init_antmission_5() });
    &mut (*(cell as *const antmission_5_SyncCell<[*const c_char; 5]> as *mut antmission_5_SyncCell<[*const c_char; 5]>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct point {
    pub x: i32,
    pub y: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCoords_6_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCoords_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCoords_6_SyncCell<T> {}
unsafe impl<T> Send for MapCoords_6_SyncCell<T> {}

unsafe fn __static_init_MapCoords_6() -> MapCoords_6_SyncCell<[[[point; 3]; 14]; 2]> {
    MapCoords_6_SyncCell(unsafe { 
        [
            [
                [
                    point { x: 185, y: 123 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 173, y: 112 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 196, y: 100 },
                    point { x: 200, y: 112 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 175, y: 113 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 187, y: 91 },
                    point { x: 202, y: 93 },
                    point { x: 206, y: 105 },
                ],
                [
                    point { x: 207, y: 161 },
                    point { x: 212, y: 172 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 172, y: 92 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 132, y: 119 },
                    point { x: 146, y: 125 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 199, y: 73 },
                    point { x: 205, y: 86 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 236, y: 114 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 219, y: 64 },
                    point { x: 225, y: 76 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 256, y: 69 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 262, y: 77 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 249, y: 97 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
            ],
            [
                [
                    point { x: 178, y: 105 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 163, y: 101 },
                    point { x: 163, y: 113 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 160, y: 89 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 142, y: 101 },
                    point { x: 142, y: 117 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 212, y: 163 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 155, y: 133 },
                    point { x: 171, y: 144 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 216, y: 103 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 132, y: 145 },
                    point { x: 154, y: 154 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 122, y: 117 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 117, y: 130 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 99, y: 107 },
                    point { x: 109, y: 146 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 134, y: 125 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 32, y: 156 },
                    point { x: 46, y: 171 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 108, y: 97 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
            ],
        ]
    
    })
}

/// The static, initialised exactly once.
pub static MapCoords_6: std::sync::OnceLock<MapCoords_6_SyncCell<[[[point; 3]; 14]; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCoords_6_get() -> &'static [[[point; 3]; 14]; 2] {
    &MapCoords_6.get_or_init(|| unsafe { __static_init_MapCoords_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCoords_6_get_mut() -> &'static mut [[[point; 3]; 14]; 2] {
    let cell = MapCoords_6.get_or_init(|| unsafe { __static_init_MapCoords_6() });
    &mut (*(cell as *const MapCoords_6_SyncCell<[[[point; 3]; 14]; 2]> as *mut MapCoords_6_SyncCell<[[[point; 3]; 14]; 2]>)).0
}
pub unsafe fn Map_Selection_8() -> *const c_char {
    return std::ptr::null();
}
pub unsafe fn Mouse_Over_Spot_9(mut house: i32, mut scenario: i32) -> i32 {
    let mut retval: i32 = -1_i32;
    {
        let mut selection: i32 = 0;
        'loop_: while ((selection) < (3))
            && (((*MapCoords_6_get_mut())[(house) as usize]
                [(scenario) as usize][(selection) as usize]
                .x)
                != (-1_i32))
        {
            'for_body: {
                let mut mousex: i32 = ((unsafe { crate::get_mouse_x() }) / (2));
                let mut mousey: i32 = ((unsafe { crate::get_mouse_y() }) / (2));
                if ((((mousex)
                    >= ((*MapCoords_6_get_mut())
                        [(house) as usize][(scenario) as usize][(selection) as usize]
                        .x))
                    && ((mousey)
                        >= ((*MapCoords_6_get_mut())
                            [(house) as usize][(scenario) as usize]
                            [(selection) as usize]
                            .y)))
                    && ((mousex)
                        <= (((*MapCoords_6_get_mut())
                            [(house) as usize][(scenario) as usize]
                            [(selection) as usize]
                            .x)
                            + (11))))
                    && ((mousey)
                        <= (((*MapCoords_6_get_mut())
                            [(house) as usize][(scenario) as usize]
                            [(selection) as usize]
                            .y)
                            + (9)))
                {
                    retval = selection;
                    break 'loop_;
                }
            }
            selection.postfix_inc();
        }
    }
    return (retval);
}
pub unsafe fn Cycle_Call_Back_Delay_12(mut time: i32, pal: *mut PaletteClass) {
    'loop_: while (time.postfix_dec() != 0) {
        if !((unsafe {
            CDTimerClass_SystemTimerClass_::to_u32(
                &raw const (*_ftimer_13_get_mut()),
            )
        }) != 0)
        {
            (*_ftimer_13_get_mut()) = {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_SystemTimerClass_::construct_1(&raw mut __v, (((60) / (6)) as u32));
                __v
            };
            if (*_up_14_get_mut()) {
                (*val_15_get_mut()) += 20;
                if ((*val_15_get_mut()) > (150)) {
                    (*val_15_get_mut()) = 150;
                    (*_up_14_get_mut()) = false;
                }
            } else {
                (*val_15_get_mut()) -= 20;
                if ((*val_15_get_mut()) < (32)) {
                    (*val_15_get_mut()) = 32;
                    (*_up_14_get_mut()) = true;
                }
            }
            (unsafe {
                let _rgb: *const RGBClass = &(*(unsafe {
                    PaletteClass::operator_index_2(
                        &raw mut GamePalette_1,
                        (ColorType_WHITE as u32),
                    )
                }));
                
                    (*(unsafe { PaletteClass::operator_index_2(&raw mut (*pal), 254_u32,) })) =
                        *_rgb
                
            });
            (unsafe {
                RGBClass::Adjust(
                    &raw mut (*(unsafe {
                        PaletteClass::operator_index_2(&raw mut (*pal), 254_u32)
                    })),
                    (*val_15_get_mut()),
                    &BlackColor_2,
                )
            });
            (unsafe { PaletteClass::Set(&raw mut (*pal)) });
        }
        (unsafe { crate::call_back_delay(1) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ftimer_13_SyncCell<T>(T);
impl<T> std::ops::Deref for _ftimer_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ftimer_13_SyncCell<T> {}
unsafe impl<T> Send for _ftimer_13_SyncCell<T> {}

unsafe fn __static_init__ftimer_13() -> _ftimer_13_SyncCell<CDTimerClass_SystemTimerClass_> {
    _ftimer_13_SyncCell(unsafe { 
        {
            let mut __static = {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_SystemTimerClass_::construct_1(&raw mut __v, 0_u32);
                __v
            };
            __static
        }
    
    })
}

/// The static, initialised exactly once.
pub static _ftimer_13: std::sync::OnceLock<_ftimer_13_SyncCell<CDTimerClass_SystemTimerClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ftimer_13_get() -> &'static CDTimerClass_SystemTimerClass_ {
    &_ftimer_13.get_or_init(|| unsafe { __static_init__ftimer_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ftimer_13_get_mut() -> &'static mut CDTimerClass_SystemTimerClass_ {
    let cell = _ftimer_13.get_or_init(|| unsafe { __static_init__ftimer_13() });
    &mut (*(cell as *const _ftimer_13_SyncCell<CDTimerClass_SystemTimerClass_> as *mut _ftimer_13_SyncCell<CDTimerClass_SystemTimerClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _up_14_SyncCell<T>(T);
impl<T> std::ops::Deref for _up_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _up_14_SyncCell<T> {}
unsafe impl<T> Send for _up_14_SyncCell<T> {}

unsafe fn __static_init__up_14() -> _up_14_SyncCell<bool> {
    _up_14_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static _up_14: std::sync::OnceLock<_up_14_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _up_14_get() -> &'static bool {
    &_up_14.get_or_init(|| unsafe { __static_init__up_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _up_14_get_mut() -> &'static mut bool {
    let cell = _up_14.get_or_init(|| unsafe { __static_init__up_14() });
    &mut (*(cell as *const _up_14_SyncCell<bool> as *mut _up_14_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct val_15_SyncCell<T>(T);
impl<T> std::ops::Deref for val_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for val_15_SyncCell<T> {}
unsafe impl<T> Send for val_15_SyncCell<T> {}

unsafe fn __static_init_val_15() -> val_15_SyncCell<i32> {
    val_15_SyncCell(unsafe {  255 
    })
}

/// The static, initialised exactly once.
pub static val_15: std::sync::OnceLock<val_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn val_15_get() -> &'static i32 {
    &val_15.get_or_init(|| unsafe { __static_init_val_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn val_15_get_mut() -> &'static mut i32 {
    let cell = val_15.get_or_init(|| unsafe { __static_init_val_15() });
    &mut (*(cell as *const val_15_SyncCell<i32> as *mut val_15_SyncCell<i32>)).0
}
pub unsafe fn Set_Mouse_17(
    mut shape: MouseType,
    start: *mut i32,
    count: *mut i32,
    delay: *mut i32,
    xspot: *mut i32,
    yspot: *mut i32,
) {
    'switch: {
        match { (shape as i32) } {
            __v if __v == (MouseType_MOUSE_NORMAL as i32) => {
                (*start) = 0;
                (*count) = 1;
                (*delay) = 0;
                (*xspot) = 0;
                (*yspot) = 0;
                break 'switch;
            }
            _ => {
                (*start) = 21;
                (*count) = 8;
                (*delay) = 4;
                (*xspot) = 14;
                (*yspot) = 11;
                break 'switch;
            }
        }
    };
}
pub unsafe fn __cpp2rust_init_globals() {
    *antmission_5_get();
    *MapCoords_6_get();
}


// ---------------------------------------------------------------------------
// The closure's out-of-line body and the two palette globals, re-emitted here
// because they live outside the translated unit (`RGB.CPP`, `EXTERNS.H`) and
// in the C++ harness's stub.
// ---------------------------------------------------------------------------

/// `GamePalette` (`EXTERNS.H:320`). The harness fills entries through the
/// C ABI; the unit only reads `GamePalette[WHITE]`.
pub static mut GamePalette_1: PaletteClass = PaletteClass {
    SetCalls: 0,
    Palette: [RGBClass { Red: 0, Green: 0, Blue: 0 }; 256],
};

/// `BlackColor` (`RGB.CPP:44`): black, the fade target.
pub static mut BlackColor_2: RGBClass = RGBClass { Red: 0, Green: 0, Blue: 0 };

impl RGBClass {
    /// `RGBClass::Adjust` -- `RGB.CPP:67-87`, body verbatim.
    pub unsafe fn Adjust(this: *mut Self, ratio: i32, rgb: *const RGBClass) {
        let mut ratio = ratio;
        ratio &= 0x00FF;

        let mut value = ((*rgb).Red as i32) - ((*this).Red as i32);
        (*this).Red = (((*this).Red as i32) + (value * ratio) / 256) as u8;

        value = ((*rgb).Green as i32) - ((*this).Green as i32);
        (*this).Green = (((*this).Green as i32) + (value * ratio) / 256) as u8;

        value = ((*rgb).Blue as i32) - ((*this).Blue as i32);
        (*this).Blue = (((*this).Blue as i32) + (value * ratio) / 256) as u8;
    }
}
