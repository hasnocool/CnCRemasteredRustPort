use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type MouseType = c_char;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub const MouseType_MOUSE_N: MouseType = 1;
pub const MouseType_MOUSE_NE: MouseType = 2;
pub const MouseType_MOUSE_E: MouseType = 3;
pub const MouseType_MOUSE_SE: MouseType = 4;
pub const MouseType_MOUSE_S: MouseType = 5;
pub const MouseType_MOUSE_SW: MouseType = 6;
pub const MouseType_MOUSE_W: MouseType = 7;
pub const MouseType_MOUSE_NW: MouseType = 8;
pub const MouseType_MOUSE_NO_N: MouseType = 9;
pub const MouseType_MOUSE_NO_NE: MouseType = 10;
pub const MouseType_MOUSE_NO_E: MouseType = 11;
pub const MouseType_MOUSE_NO_SE: MouseType = 12;
pub const MouseType_MOUSE_NO_S: MouseType = 13;
pub const MouseType_MOUSE_NO_SW: MouseType = 14;
pub const MouseType_MOUSE_NO_W: MouseType = 15;
pub const MouseType_MOUSE_NO_NW: MouseType = 16;
pub const MouseType_MOUSE_NO_MOVE: MouseType = 17;
pub const MouseType_MOUSE_CAN_MOVE: MouseType = 18;
pub const MouseType_MOUSE_ENTER: MouseType = 19;
pub const MouseType_MOUSE_DEPLOY: MouseType = 20;
pub const MouseType_MOUSE_CAN_SELECT: MouseType = 21;
pub const MouseType_MOUSE_CAN_ATTACK: MouseType = 22;
pub const MouseType_MOUSE_SELL_BACK: MouseType = 23;
pub const MouseType_MOUSE_SELL_UNIT: MouseType = 24;
pub const MouseType_MOUSE_REPAIR: MouseType = 25;
pub const MouseType_MOUSE_NO_REPAIR: MouseType = 26;
pub const MouseType_MOUSE_NO_SELL_BACK: MouseType = 27;
pub const MouseType_MOUSE_RADAR_CURSOR: MouseType = 28;
pub const MouseType_MOUSE_ION_CANNON: MouseType = 29;
pub const MouseType_MOUSE_NUCLEAR_BOMB: MouseType = 30;
pub const MouseType_MOUSE_AIR_STRIKE: MouseType = 31;
pub const MouseType_MOUSE_DEMOLITIONS: MouseType = 32;
pub const MouseType_MOUSE_AREA_GUARD: MouseType = 33;
pub const MouseType_MOUSE_COUNT: MouseType = 34;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CountDownTimerClass {
    Started: i32,
    Accumulated: i32,
    DelayTime: i32,
}
impl CountDownTimerClass {
    pub unsafe fn Set(this: *mut Self, mut set: i32, mut start: bool) -> i32 {
        (*this).DelayTime = set;
        (*this).Started = 0;
        (*this).Accumulated = 0;
        if start {
            (unsafe { CountDownTimerClass::Start(this) });
        }
        return (unsafe { CountDownTimerClass::Time(this) });
    }
    pub unsafe fn Start(this: *mut Self) -> i32 {
        if !((*this).Started != 0) {
            (*this).Started = ((unsafe { Get_Ticks_0() }) + (1));
        }
        return (unsafe { CountDownTimerClass::Time(this) });
    }
    pub unsafe fn Time(this: *mut Self) -> i32 {
        if ((*this).Started != 0) {
            let mut ticks: i32 = (unsafe { Get_Ticks_0() });
            (*this).Accumulated += ((ticks) - (((*this).Started) - (1)));
            (*this).Started = ((ticks) + (1));
        }
        let mut remain: i32 = (((*this).DelayTime) - ((*this).Accumulated));
        if ((remain) < (0)) {
            remain = 0;
        }
        return (remain);
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CellClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScrollClass {}
impl Default for ScrollClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScrollClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct FileClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RawFileClass {
    pub Name: *const c_char,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MouseClass_MouseStruct {
    pub StartFrame: i32,
    pub FrameCount: i32,
    pub FrameRate: i32,
    pub SmallFrame: i32,
    pub X: i32,
    pub Y: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub IsSmall: u32,
    pub CurrentMouseShape: MouseType,
    pub NormalMouseShape: MouseType,
    pub Frame: i32,
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = std::mem::zeroed();

                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct startup_9_SyncCell<T>(T);
impl<T> std::ops::Deref for startup_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for startup_9_SyncCell<T> {}
unsafe impl<T> Send for startup_9_SyncCell<T> {}

unsafe fn __static_init_startup_9() -> startup_9_SyncCell<bool> {
    startup_9_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static startup_9: std::sync::OnceLock<startup_9_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn startup_9_get() -> &'static bool {
    &startup_9.get_or_init(|| unsafe { __static_init_startup_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn startup_9_get_mut() -> &'static mut bool {
    let cell = startup_9.get_or_init(|| unsafe { __static_init_startup_9() });
    &mut (*(cell as *const startup_9_SyncCell<bool> as *mut startup_9_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MouseShapes_2_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseShapes_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseShapes_2_SyncCell<T> {}
unsafe impl<T> Send for MouseShapes_2_SyncCell<T> {}

unsafe fn __static_init_MouseShapes_2() -> MouseShapes_2_SyncCell<*const c_void> {
    MouseShapes_2_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static MouseShapes_2: std::sync::OnceLock<MouseShapes_2_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseShapes_2_get() -> &'static *const c_void {
    &MouseShapes_2.get_or_init(|| unsafe { __static_init_MouseShapes_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseShapes_2_get_mut() -> &'static mut *const c_void {
    let cell = MouseShapes_2.get_or_init(|| unsafe { __static_init_MouseShapes_2() });
    &mut (*(cell as *const MouseShapes_2_SyncCell<*const c_void> as *mut MouseShapes_2_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Timer_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Timer_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Timer_3_SyncCell<T> {}
unsafe impl<T> Send for Timer_3_SyncCell<T> {}

unsafe fn __static_init_Timer_3() -> Timer_3_SyncCell<CountDownTimerClass> {
    Timer_3_SyncCell(unsafe {
        {
            let mut __v: CountDownTimerClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Timer_3: std::sync::OnceLock<Timer_3_SyncCell<CountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Timer_3_get() -> &'static CountDownTimerClass {
    &Timer_3.get_or_init(|| unsafe { __static_init_Timer_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Timer_3_get_mut() -> &'static mut CountDownTimerClass {
    let cell = Timer_3.get_or_init(|| unsafe { __static_init_Timer_3() });
    &mut (*(cell as *const Timer_3_SyncCell<CountDownTimerClass> as *mut Timer_3_SyncCell<CountDownTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VTable_4_SyncCell<T>(T);
impl<T> std::ops::Deref for VTable_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VTable_4_SyncCell<T> {}
unsafe impl<T> Send for VTable_4_SyncCell<T> {}

unsafe fn __static_init_VTable_4() -> VTable_4_SyncCell<*mut c_void> {
    VTable_4_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static VTable_4: std::sync::OnceLock<VTable_4_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VTable_4_get() -> &'static *mut c_void {
    &VTable_4.get_or_init(|| unsafe { __static_init_VTable_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VTable_4_get_mut() -> &'static mut *mut c_void {
    let cell = VTable_4.get_or_init(|| unsafe { __static_init_VTable_4() });
    &mut (*(cell as *const VTable_4_SyncCell<*mut c_void> as *mut VTable_4_SyncCell<*mut c_void>)).0
}
impl MouseClass {
pub unsafe fn Set_Default_Mouse(&mut self, mouse: MouseType, size: bool) {
        self.NormalMouseShape = mouse;
        (unsafe { self.Override_Mouse_Shape(mouse, size) });
    }
pub unsafe fn Revert_Mouse_Shape(&mut self) {
        (unsafe {
            let _mouse: MouseType = self.NormalMouseShape;
            self.Override_Mouse_Shape(_mouse, false)
        });
    }
pub unsafe fn Mouse_Small(&mut self, mut wwsmall: bool) {
        let control: *const MouseClass_MouseStruct =
            (&mut (*MouseControl_1_get_mut())
                [(self.CurrentMouseShape) as usize] as *mut MouseClass_MouseStruct)
                .cast_const();
        if ((self.IsSmall as i32) == (wwsmall as i32)) {
            return;
        }
        self.IsSmall = (wwsmall as u32);
        if wwsmall {
            if (((*control).SmallFrame) != (-1_i32)) {
                (unsafe {
                    let _hotx: i32 = (*control).X;
                    let _hoty: i32 = (*control).Y;
                    let _cursor: *mut c_void = (unsafe {
                        Extract_Shape_7(
                            (*MouseShapes_2_get_mut()),
                            (((*control).SmallFrame) + ((self.Frame) / (4))),
                        )
                    });
                    Set_Mouse_Cursor_8(_hotx, _hoty, _cursor)
                });
            } else {
                (unsafe {
                    let _hotx: i32 =
                        (*MouseControl_1_get_mut())
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .X;
                    let _hoty: i32 =
                        (*MouseControl_1_get_mut())
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .Y;
                    Set_Mouse_Cursor_8(
                        _hotx,
                        _hoty,
                        (unsafe {
                            Extract_Shape_7(
                                (*MouseShapes_2_get_mut()),
                                (MouseType_MOUSE_NORMAL as i32),
                            )
                        }),
                    )
                });
            }
        } else {
            (unsafe {
                let _hotx: i32 = (*control).X;
                let _hoty: i32 = (*control).Y;
                let _cursor: *mut c_void = (unsafe {
                    Extract_Shape_7(
                        (*MouseShapes_2_get_mut()),
                        (((*control).StartFrame) + ((self.Frame) / (4))),
                    )
                });
                Set_Mouse_Cursor_8(_hotx, _hoty, _cursor)
            });
        }
    }
pub unsafe fn Override_Mouse_Shape(&mut self, mouse: MouseType, mut wwsmall: bool) -> bool {
        let control: *const MouseClass_MouseStruct = (&mut (*MouseControl_1_get_mut())[(mouse) as usize]
            as *mut MouseClass_MouseStruct)
            .cast_const();
        let mut baseshp: i32 = 0_i32;
        if (((*control).SmallFrame) == (-1_i32)) {
            wwsmall = false;
        }
        if (!(*startup_9_get_mut()))
            || ((!(*MouseShapes_2_get_mut()).is_null())
                && (((mouse as i32) != (self.CurrentMouseShape as i32))
                    || ((wwsmall as i32) != (self.IsSmall as i32))))
        {
            (*startup_9_get_mut()) = true;
            (unsafe {
                CountDownTimerClass::Set(
                    &raw mut (*Timer_3_get_mut()),
                    (*control).FrameRate,
                    true,
                )
            });
            self.Frame = 0;
            baseshp = if (wwsmall) {
                (*control).SmallFrame
            } else {
                (*control).StartFrame
            };
            (unsafe {
                let _hotx: i32 = (*control).X;
                let _hoty: i32 = (*control).Y;
                Set_Mouse_Cursor_8(
                    _hotx,
                    _hoty,
                    (unsafe {
                        Extract_Shape_7(
                            (*MouseShapes_2_get_mut()),
                            ((baseshp) + ((self.Frame) / (4))),
                        )
                    }),
                )
            });
            self.CurrentMouseShape = mouse;
            self.IsSmall = (wwsmall as u32);
            return (true);
        }
        return (false);
    }
pub unsafe fn One_Time(&mut self) {
        crate::rec_scroll_one_time();
        let mut file: RawFileClass = std::mem::zeroed();
    RawFileClass::construct(&raw mut file, c"MOUSE.SHP".as_ptr());
        if ((unsafe { file.Is_Available((false as i32)) }) != 0) {
            (*MouseShapes_2_get_mut()) =
                (unsafe { Load_Alloc_Data_5(&mut file) }).cast_const();
        } else {
            (*MouseShapes_2_get_mut()) =
                (unsafe { MixFileClass::Retrieve(c"MOUSE.SHP".as_ptr()) });
        }
        (*VTable_4_get_mut()) = (unsafe {
            Mouse_VTable_From_This_6(((self as *mut MouseClass) as *mut c_void))
        });
    }
pub unsafe fn Init_Clear(&mut self) {
        crate::rec_scroll_init_clear();
        self.IsSmall = (false as u32);
        self.NormalMouseShape = MouseType_MOUSE_NORMAL;
    }
pub unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let mut mouse_shape_ptr: *mut c_void = std::ptr::null_mut();
        let control: *const MouseClass_MouseStruct =
            (&mut (*MouseControl_1_get_mut())
                [(self.CurrentMouseShape) as usize] as *mut MouseClass_MouseStruct)
                .cast_const();
        if ((*control).FrameRate != 0)
            && ((unsafe {
                CountDownTimerClass::Time(
                    &raw mut (*Timer_3_get_mut()),
                )
            }) == (0))
        {
            self.Frame.postfix_inc();
            self.Frame %= (*control).FrameCount;
            (unsafe {
                CountDownTimerClass::Set(
                    &raw mut (*Timer_3_get_mut()),
                    (*control).FrameRate,
                    true,
                )
            });
            if (!(self.IsSmall != 0)) || (((*control).SmallFrame) != (-1_i32)) {
                let baseframe: i32 = if ((self.IsSmall) != 0) {
                    (*control).SmallFrame
                } else {
                    (*control).StartFrame
                };
                mouse_shape_ptr = (unsafe {
                    Extract_Shape_7(
                        (*MouseShapes_2_get_mut()),
                        ((baseframe) + (self.Frame)),
                    )
                });
                if !(mouse_shape_ptr).is_null() {
                    (unsafe {
                        let _hotx: i32 = (*control).X;
                        let _hoty: i32 = (*control).Y;
                        Set_Mouse_Cursor_8(_hotx, _hoty, mouse_shape_ptr)
                    });
                }
            }
        }
        crate::rec_scroll_ai(unsafe { *input }, x, y);
    }
pub unsafe fn Get_Mouse_Shape(&self) -> MouseType {
        return self.NormalMouseShape;
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MouseControl_1_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseControl_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseControl_1_SyncCell<T> {}
unsafe impl<T> Send for MouseControl_1_SyncCell<T> {}

unsafe fn __static_init_MouseControl_1() -> MouseControl_1_SyncCell<[MouseClass_MouseStruct; 34]> {
    MouseControl_1_SyncCell(unsafe {
        [
            MouseClass_MouseStruct {
                StartFrame: 0,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: 86,
                X: 0,
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 1,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 15,
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 2,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 29,
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 3,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 29,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 4,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 29,
                Y: 23,
            },
            MouseClass_MouseStruct {
                StartFrame: 5,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 15,
                Y: 23,
            },
            MouseClass_MouseStruct {
                StartFrame: 6,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 0,
                Y: 23,
            },
            MouseClass_MouseStruct {
                StartFrame: 7,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 0,
                Y: 13,
            },
            MouseClass_MouseStruct {
                StartFrame: 8,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 0,
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 130,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 15,
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 131,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 29,
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 132,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 29,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 133,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 29,
                Y: 23,
            },
            MouseClass_MouseStruct {
                StartFrame: 134,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 15,
                Y: 23,
            },
            MouseClass_MouseStruct {
                StartFrame: 135,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 0,
                Y: 23,
            },
            MouseClass_MouseStruct {
                StartFrame: 136,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 0,
                Y: 13,
            },
            MouseClass_MouseStruct {
                StartFrame: 137,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 0,
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 11,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: 27,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 10,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: 26,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 119,
                FrameCount: 3,
                FrameRate: 4,
                SmallFrame: 148,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 53,
                FrameCount: 9,
                FrameRate: 4,
                SmallFrame: -1_i32,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 12,
                FrameCount: 6,
                FrameRate: 4,
                SmallFrame: -1_i32,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 18,
                FrameCount: 8,
                FrameRate: 4,
                SmallFrame: 140,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 62,
                FrameCount: 24,
                FrameRate: 2,
                SmallFrame: -1_i32,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 154,
                FrameCount: 24,
                FrameRate: 2,
                SmallFrame: -1_i32,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 29,
                FrameCount: 24,
                FrameRate: 2,
                SmallFrame: -1_i32,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 126,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 125,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 87,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: 151,
                X: 0,
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 103,
                FrameCount: 16,
                FrameRate: 2,
                SmallFrame: -1_i32,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 96,
                FrameCount: 7,
                FrameRate: 4,
                SmallFrame: -1_i32,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 88,
                FrameCount: 8,
                FrameRate: 2,
                SmallFrame: -1_i32,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 122,
                FrameCount: 3,
                FrameRate: 4,
                SmallFrame: 127,
                X: 15,
                Y: 12,
            },
            MouseClass_MouseStruct {
                StartFrame: 153,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: 152,
                X: 15,
                Y: 12,
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static MouseControl_1: std::sync::OnceLock<MouseControl_1_SyncCell<[MouseClass_MouseStruct; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseControl_1_get() -> &'static [MouseClass_MouseStruct; 34] {
    &MouseControl_1.get_or_init(|| unsafe { __static_init_MouseControl_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseControl_1_get_mut() -> &'static mut [MouseClass_MouseStruct; 34] {
    let cell = MouseControl_1.get_or_init(|| unsafe { __static_init_MouseControl_1() });
    &mut (*(cell as *const MouseControl_1_SyncCell<[MouseClass_MouseStruct; 34]> as *mut MouseControl_1_SyncCell<[MouseClass_MouseStruct; 34]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *MouseShapes_2_get();
    *Timer_3_get();
    *VTable_4_get();
    *MouseControl_1_get();
}


// ---------------------------------------------------------------------------
// The closure the stub header declares and `mousestub.cpp` defines for the C++
// reference. These route the translated calls onto the crate's recorders.
// ---------------------------------------------------------------------------

unsafe fn Get_Ticks_0() -> i32 {
    crate::rec_ticks() as i32
}

unsafe fn Load_Alloc_Data_5(_file: *mut RawFileClass) -> *mut c_void {
    crate::rec_load_alloc_data()
}

unsafe fn Mouse_VTable_From_This_6(_that: *mut c_void) -> *mut c_void {
    // The shipped read is address-dependent and its result is never read by
    // this unit; the write stays, pinned to an opaque value.
    crate::mouse_vtable_from_this()
}

unsafe fn Extract_Shape_7(buffer: *const c_void, shape: i32) -> *mut c_void {
    crate::rec_extract_shape(buffer, shape)
}

unsafe fn Set_Mouse_Cursor_8(hotx: i32, hoty: i32, cursor: *mut c_void) -> *mut c_void {
    crate::rec_set_mouse_cursor(hotx, hoty, cursor)
}

impl RawFileClass {
    pub unsafe fn construct(this: *mut Self, filename: *const c_char) {
        (*this).Name = filename;
        crate::rec_file_name(filename);
    }

    pub unsafe fn Is_Available(&mut self, _forced: i32) -> i32 {
        crate::rec_file_available()
    }
}

impl MixFileClass {
    pub unsafe fn Retrieve(filename: *const c_char) -> *const c_void {
        crate::rec_mix_retrieve(filename)
    }
}


/// `MouseClass::MouseClass(void)` (`MOUSE.CPP:238-248`). cpp2rust emitted it as
/// a `DefaultConstructibleUnsafe` impl, which the normaliser drops. The shipped
/// game object has static storage, so the fields the constructor does not name
/// are zero; the body below zeroes them and then performs the shipped two shape
/// stores and `Timer.Start()`.
impl MouseClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).IsSmall = 0_u32;
        (*this).CurrentMouseShape = 0;
        (*this).NormalMouseShape = 0;
        (*this).Frame = 0_i32;
        (*this).CurrentMouseShape = MouseType_MOUSE_NORMAL;
        (*this).NormalMouseShape = MouseType_MOUSE_NORMAL;
        CountDownTimerClass::Start(&raw mut (*Timer_3_get_mut()));
    }
}

/// The shipped surface the wrapper and harness read. cpp2rust keeps the C++
/// fields private, so the accessors live beside the struct.
impl MouseClass {
    pub unsafe fn current_shape(&self) -> MouseType {
        self.CurrentMouseShape
    }

    pub unsafe fn normal_shape(&self) -> MouseType {
        self.NormalMouseShape
    }

    pub unsafe fn is_small(&self) -> u32 {
        self.IsSmall
    }

    pub unsafe fn frame(&self) -> i32 {
        self.Frame
    }
}

/// Test/fixture reset of the process-global statics (the shipped `startup`
/// flag, the shapes pointer and the animation timer). The differential harness
/// does not use it -- it drives the C++ reference's own function-local `startup`
/// in lockstep -- but the crate's tests need a known start regardless of order.
pub unsafe fn test_reset_statics() {
    *startup_9_get_mut() = false;
    *MouseShapes_2_get_mut() = std::ptr::null();
    *Timer_3_get_mut() = std::mem::zeroed();
    *VTable_4_get_mut() = std::ptr::null_mut();
}

/// The animation timer alone, for the differential harness's per-case reset.
pub unsafe fn test_reset_timer() {
    *Timer_3_get_mut() = std::mem::zeroed();
}

/// The loaded-shapes pointer alone, for the differential harness.
pub unsafe fn test_reset_shapes() {
    *MouseShapes_2_get_mut() = std::ptr::null();
}
