use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type MouseType = u8;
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
pub const MouseType_MOUSE_NUCLEAR_BOMB: MouseType = 29;
pub const MouseType_MOUSE_AIR_STRIKE: MouseType = 30;
pub const MouseType_MOUSE_DEMOLITIONS: MouseType = 31;
pub const MouseType_MOUSE_AREA_GUARD: MouseType = 32;
pub const MouseType_MOUSE_HEAL: MouseType = 33;
pub const MouseType_MOUSE_DAMAGE: MouseType = 34;
pub const MouseType_MOUSE_GREPAIR: MouseType = 35;
pub const MouseType_MOUSE_STAY_ATTACK: MouseType = 36;
pub const MouseType_MOUSE_NO_DEPLOY: MouseType = 37;
pub const MouseType_MOUSE_NO_ENTER: MouseType = 38;
pub const MouseType_MOUSE_NO_GREPAIR: MouseType = 39;
pub const MouseType_MOUSE_CHRONO_SELECT: MouseType = 40;
pub const MouseType_MOUSE_CHRONO_DEST: MouseType = 41;
pub const MouseType_MOUSE_COUNT: MouseType = 42;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Straw {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Pipe {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SystemTimerClass {}
impl SystemTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> i32 {
        return (unsafe { Get_Ticks_0() });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { Get_Ticks_0() });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CDTimerClass_SystemTimerClass_ {
    Timer: SystemTimerClass,
    DelayTime: u32,
    Started: u32,
    WasStarted: bool,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn construct(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<SystemTimerClass>::default());
        (&raw mut (*this).DelayTime).write((set as u32));
        (&raw mut (*this).Started).write(
            (((unsafe { SystemTimerClass::operator_call(&raw const (*this).Timer) }) as i32)
                as u32),
        );
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                ((((unsafe { SystemTimerClass::operator_call(&raw const (*this).Timer) }) as i32)
                    - ((*this).Started as i32)) as u32);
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
pub struct MFCD {}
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
    /// Packed bitfields: IsSmall bits 0..1.
    pub Bits: u32,
    pub CurrentMouseShape: MouseType,
    pub NormalMouseShape: MouseType,
    pub Frame: i32,
}
impl MouseClass {
    #[inline]
    pub fn get_IsSmall(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSmall(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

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
struct startup_7_SyncCell<T>(T);
impl<T> std::ops::Deref for startup_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for startup_7_SyncCell<T> {}
unsafe impl<T> Send for startup_7_SyncCell<T> {}

unsafe fn __static_init_startup_7() -> startup_7_SyncCell<bool> {
    startup_7_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static startup_7: std::sync::OnceLock<startup_7_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn startup_7_get() -> &'static bool {
    &startup_7.get_or_init(|| unsafe { __static_init_startup_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn startup_7_get_mut() -> &'static mut bool {
    let cell = startup_7.get_or_init(|| unsafe { __static_init_startup_7() });
    &mut (*(cell as *const startup_7_SyncCell<bool> as *mut startup_7_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MouseShapes_1_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseShapes_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseShapes_1_SyncCell<T> {}
unsafe impl<T> Send for MouseShapes_1_SyncCell<T> {}

unsafe fn __static_init_MouseShapes_1() -> MouseShapes_1_SyncCell<*const c_void> {
    MouseShapes_1_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static MouseShapes_1: std::sync::OnceLock<MouseShapes_1_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseShapes_1_get() -> &'static *const c_void {
    &MouseShapes_1.get_or_init(|| unsafe { __static_init_MouseShapes_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseShapes_1_get_mut() -> &'static mut *const c_void {
    let cell = MouseShapes_1.get_or_init(|| unsafe { __static_init_MouseShapes_1() });
    &mut (*(cell as *const MouseShapes_1_SyncCell<*const c_void> as *mut MouseShapes_1_SyncCell<*const c_void>)).0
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

unsafe fn __static_init_Timer_3() -> Timer_3_SyncCell<CDTimerClass_SystemTimerClass_> {
    Timer_3_SyncCell(unsafe {
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                std::mem::zeroed();
            CDTimerClass_SystemTimerClass_::construct(&raw mut __v, 0_u32);
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Timer_3: std::sync::OnceLock<Timer_3_SyncCell<CDTimerClass_SystemTimerClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Timer_3_get() -> &'static CDTimerClass_SystemTimerClass_ {
    &Timer_3.get_or_init(|| unsafe { __static_init_Timer_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Timer_3_get_mut() -> &'static mut CDTimerClass_SystemTimerClass_ {
    let cell = Timer_3.get_or_init(|| unsafe { __static_init_Timer_3() });
    &mut (*(cell as *const Timer_3_SyncCell<CDTimerClass_SystemTimerClass_> as *mut Timer_3_SyncCell<CDTimerClass_SystemTimerClass_>)).0
}
impl MouseClass {
pub unsafe fn Set_Default_Mouse(&mut self, mouse: MouseType, size: bool) {
        assert!(((mouse as u32) < (MouseType_MOUSE_COUNT as u32)));
        self.NormalMouseShape = mouse;
        (unsafe { self.Override_Mouse_Shape(mouse, size) });
    }
pub unsafe fn Revert_Mouse_Shape(&mut self) {
        (unsafe {
            let _mouse: MouseType = self.NormalMouseShape;
            self.Override_Mouse_Shape(_mouse, false)
        });
    }
pub unsafe fn Mouse_Small(&mut self, mut wsmall: bool) {
        let control: *const MouseClass_MouseStruct =
            (&mut (*MouseControl_2_get_mut())
                [(self.CurrentMouseShape) as usize] as *mut MouseClass_MouseStruct)
                .cast_const();
        if ((self.get_IsSmall() as i32) == (wsmall as i32)) {
            return;
        }
        self.set_IsSmall( (wsmall as u32));
        if wsmall {
            if (((*control).SmallFrame) != (-1_i32)) {
                (unsafe {
                    let _hotx: i32 = (*control).X;
                    let _hoty: i32 = (*control).Y;
                    let _cursor: *mut c_void = (unsafe {
                        Extract_Shape_6(
                            (*MouseShapes_1_get_mut()),
                            (((*control).SmallFrame) + ((self.Frame) / (4))),
                        )
                    });
                    Set_Mouse_Cursor_5(_hotx, _hoty, _cursor)
                });
            } else {
                (unsafe {
                    let _hotx: i32 =
                        (*MouseControl_2_get_mut())
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .X;
                    let _hoty: i32 =
                        (*MouseControl_2_get_mut())
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .Y;
                    Set_Mouse_Cursor_5(
                        _hotx,
                        _hoty,
                        (unsafe {
                            Extract_Shape_6(
                                (*MouseShapes_1_get_mut()),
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
                    Extract_Shape_6(
                        (*MouseShapes_1_get_mut()),
                        (((*control).StartFrame) + ((self.Frame) / (4))),
                    )
                });
                Set_Mouse_Cursor_5(_hotx, _hoty, _cursor)
            });
        }
    }
pub unsafe fn Override_Mouse_Shape(&mut self, mouse: MouseType, mut wsmall: bool) -> bool {
        assert!(((mouse as u32) < (MouseType_MOUSE_COUNT as u32)));
        let control: *const MouseClass_MouseStruct = (&mut (*MouseControl_2_get_mut())[(mouse) as usize]
            as *mut MouseClass_MouseStruct)
            .cast_const();
        let mut baseshp: i32 = 0_i32;
        if (((*control).SmallFrame) == (-1_i32)) {
            wsmall = false;
        }
        if (!(*startup_7_get_mut()))
            || ((!(*MouseShapes_1_get_mut()).is_null())
                && (((mouse as i32) != (self.CurrentMouseShape as i32))
                    || ((wsmall as i32) != (self.get_IsSmall() as i32))))
        {
            (*startup_7_get_mut()) = true;
            (*Timer_3_get_mut()) = {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_SystemTimerClass_::construct(
                    &raw mut __v,
                    ((*control).FrameRate as u32),
                );
                __v
            };
            self.Frame = 0;
            baseshp = if (wsmall) {
                (*control).SmallFrame
            } else {
                (*control).StartFrame
            };
            if ((baseshp) == (-1_i32)) {
                baseshp = (*control).StartFrame;
            }
            (unsafe {
                let _hotx: i32 = (*control).X;
                let _hoty: i32 = (*control).Y;
                Set_Mouse_Cursor_5(
                    _hotx,
                    _hoty,
                    (unsafe {
                        Extract_Shape_6(
                            (*MouseShapes_1_get_mut()),
                            baseshp,
                        )
                    }),
                )
            });
            self.CurrentMouseShape = mouse;
            self.set_IsSmall( (wsmall as u32));
            return (true);
        }
        return (false);
    }
pub unsafe fn One_Time(&mut self) {
        crate::rec_scroll_one_time();
        let mut file: RawFileClass = std::mem::zeroed();
    RawFileClass::construct(&raw mut file, c"MOUSE.SHP".as_ptr());
        if ((unsafe { file.Is_Available((false as i32)) }) != 0) {
            (*MouseShapes_1_get_mut()) =
                (unsafe { Load_Alloc_Data_4(&mut file) }).cast_const();
        } else {
            (*MouseShapes_1_get_mut()) =
                (unsafe { MFCD::Retrieve(c"MOUSE.SHP".as_ptr()) });
        }
    }
pub unsafe fn Init_Clear(&mut self) {
        crate::rec_scroll_init_clear();
        self.set_IsSmall( (false as u32));
        self.NormalMouseShape = MouseType_MOUSE_NORMAL;
    }
pub unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let control: *const MouseClass_MouseStruct =
            (&mut (*MouseControl_2_get_mut())
                [(self.CurrentMouseShape) as usize] as *mut MouseClass_MouseStruct)
                .cast_const();
        if ((*control).FrameRate != 0)
            && ((unsafe {
                CDTimerClass_SystemTimerClass_::to_u32(
                    &raw const (*Timer_3_get_mut()),
                )
            }) == (0_u32))
        {
            self.Frame.postfix_inc();
            self.Frame %= (*control).FrameCount;
            (*Timer_3_get_mut()) = {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_SystemTimerClass_::construct(
                    &raw mut __v,
                    ((*control).FrameRate as u32),
                );
                __v
            };
            if (!(self.get_IsSmall() != 0)) || (((*control).SmallFrame) != (-1_i32)) {
                let mut baseframe: i32 = if ((self.get_IsSmall()) != 0) {
                    (*control).SmallFrame
                } else {
                    (*control).StartFrame
                };
                if ((baseframe) == (-1_i32)) {
                    baseframe = (*control).StartFrame;
                }
                (unsafe {
                    let _hotx: i32 = (*control).X;
                    let _hoty: i32 = (*control).Y;
                    Set_Mouse_Cursor_5(
                        _hotx,
                        _hoty,
                        (unsafe {
                            Extract_Shape_6(
                                (*MouseShapes_1_get_mut()),
                                ((baseframe) + (self.Frame)),
                            )
                        }),
                    )
                });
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
struct MouseControl_2_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseControl_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseControl_2_SyncCell<T> {}
unsafe impl<T> Send for MouseControl_2_SyncCell<T> {}

unsafe fn __static_init_MouseControl_2() -> MouseControl_2_SyncCell<[MouseClass_MouseStruct; 42]> {
    MouseControl_2_SyncCell(unsafe {
        [
            MouseClass_MouseStruct {
                StartFrame: 0,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: 80,
                X: 0,
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 1,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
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
                Y: ((23) / (2)),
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
                X: ((29) / (2)),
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
                Y: ((23) / (2)),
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
                StartFrame: 124,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 125,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 29,
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 126,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 29,
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 127,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 29,
                Y: 23,
            },
            MouseClass_MouseStruct {
                StartFrame: 128,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: 23,
            },
            MouseClass_MouseStruct {
                StartFrame: 129,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 0,
                Y: 23,
            },
            MouseClass_MouseStruct {
                StartFrame: 130,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 0,
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 131,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: 0,
                Y: 0,
            },
            MouseClass_MouseStruct {
                StartFrame: 14,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: 33,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 10,
                FrameCount: 4,
                FrameRate: 4,
                SmallFrame: 29,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 113,
                FrameCount: 3,
                FrameRate: 4,
                SmallFrame: 142,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 59,
                FrameCount: 9,
                FrameRate: 4,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 15,
                FrameCount: 6,
                FrameRate: 4,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 21,
                FrameCount: 8,
                FrameRate: 4,
                SmallFrame: 134,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 68,
                FrameCount: 12,
                FrameRate: 2,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 148,
                FrameCount: 12,
                FrameRate: 2,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 35,
                FrameCount: 24,
                FrameRate: 2,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 120,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 119,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 81,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: 145,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 90,
                FrameCount: 7,
                FrameRate: 4,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 82,
                FrameCount: 8,
                FrameRate: 2,
                SmallFrame: 213,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 116,
                FrameCount: 3,
                FrameRate: 4,
                SmallFrame: 121,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 147,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: 146,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 160,
                FrameCount: 4,
                FrameRate: 4,
                SmallFrame: 194,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 164,
                FrameCount: 3,
                FrameRate: 4,
                SmallFrame: 167,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 170,
                FrameCount: 24,
                FrameRate: 2,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 195,
                FrameCount: 8,
                FrameRate: 4,
                SmallFrame: 203,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 211,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 212,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 213,
                FrameCount: 1,
                FrameRate: 0,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 97,
                FrameCount: 8,
                FrameRate: 3,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
            MouseClass_MouseStruct {
                StartFrame: 105,
                FrameCount: 8,
                FrameRate: 2,
                SmallFrame: -1_i32,
                X: ((29) / (2)),
                Y: ((23) / (2)),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static MouseControl_2: std::sync::OnceLock<MouseControl_2_SyncCell<[MouseClass_MouseStruct; 42]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseControl_2_get() -> &'static [MouseClass_MouseStruct; 42] {
    &MouseControl_2.get_or_init(|| unsafe { __static_init_MouseControl_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseControl_2_get_mut() -> &'static mut [MouseClass_MouseStruct; 42] {
    let cell = MouseControl_2.get_or_init(|| unsafe { __static_init_MouseControl_2() });
    &mut (*(cell as *const MouseControl_2_SyncCell<[MouseClass_MouseStruct; 42]> as *mut MouseControl_2_SyncCell<[MouseClass_MouseStruct; 42]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *MouseShapes_1_get();
    *Timer_3_get();
    *MouseControl_2_get();
}


// ---------------------------------------------------------------------------
// The closure the stub header declares and `mousestub.cpp` defines for the C++
// reference. These route the translated calls onto the crate's recorders.
// ---------------------------------------------------------------------------

unsafe fn Get_Ticks_0() -> i32 {
    crate::rec_ticks() as i32
}

unsafe fn Load_Alloc_Data_4(_file: *mut RawFileClass) -> *mut c_void {
    crate::rec_load_alloc_data()
}

unsafe fn Set_Mouse_Cursor_5(hotx: i32, hoty: i32, cursor: *mut c_void) -> *mut c_void {
    crate::rec_set_mouse_cursor(hotx, hoty, cursor)
}

unsafe fn Extract_Shape_6(buffer: *const c_void, shape: i32) -> *mut c_void {
    crate::rec_extract_shape(buffer, shape)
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

impl MFCD {
    pub unsafe fn Retrieve(filename: *const c_char) -> *const c_void {
        crate::rec_mix_retrieve(filename)
    }
}


/// `MouseClass::MouseClass(void)` (`MOUSE.CPP:68-73`). cpp2rust emitted it as
/// a `DefaultConstructibleUnsafe` impl, which the normaliser drops. The shipped
/// game object has static storage, so the fields the constructor does not name
/// are zero; the body below zeroes them and then performs the shipped two shape
/// stores. The shipped constructor does not touch the animation timer.
impl MouseClass {
    pub unsafe fn construct(this: *mut Self) {
        // `MOUSE.H:101`'s `IsSmall:1` lives in the packed `Bits` word
        // (see the --bitfields manifest in prepare_mouse.py), so the
        // constructor clears it through the generated setter.
        (*this).set_IsSmall(0_u32);
        (*this).CurrentMouseShape = 0;
        (*this).NormalMouseShape = 0;
        (*this).Frame = 0_i32;
        (*this).CurrentMouseShape = MouseType_MOUSE_NORMAL;
        (*this).NormalMouseShape = MouseType_MOUSE_NORMAL;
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
        self.get_IsSmall()
    }

    pub unsafe fn frame(&self) -> i32 {
        self.Frame
    }
}

/// Test/fixture reset of a `CDTimerClass<SystemTimerClass>` at the current
/// tick, which is what the shipped `Timer = 0` static initialisation and the
/// C++ harness's `Timer = CDTimerClass<SystemTimerClass>()` both construct.
pub unsafe fn test_reset_timer() {
    let mut value: CDTimerClass_SystemTimerClass_ = std::mem::zeroed();
    CDTimerClass_SystemTimerClass_::construct(&raw mut value, 0_u32);
    *Timer_3_get_mut() = value;
}

/// The loaded-shapes pointer alone, for the differential harness's per-case
/// reset.
pub unsafe fn test_reset_shapes() {
    *MouseShapes_1_get_mut() = std::ptr::null();
}

/// Test/fixture reset of the process-global statics (the shipped `startup`
/// flag, the shapes pointer and the animation timer). The differential harness
/// does not use it -- it drives the C++ reference's own function-local
/// `startup` in lockstep -- but the crate's tests need a known start regardless
/// of order.
pub unsafe fn test_reset_statics() {
    *startup_7_get_mut() = false;
    *MouseShapes_1_get_mut() = std::ptr::null();
    test_reset_timer();
}
