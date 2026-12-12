extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type MouseType = libc::c_char;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for CountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).DelayTime).write(0_i32);
        (*this).Started = 0;
        (*this).Accumulated = 0;
        (*this).DelayTime = 0;
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CellClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
pub struct ScrollClass {}
impl DefaultConstructibleUnsafe for ScrollClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for ScrollClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScrollClass = <ScrollClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct FileClass {}
impl DestructibleUnsafe for FileClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
pub struct RawFileClass {
    pub Name: *const libc::c_char,
}
impl RawFileClass {}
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
pub struct MixFileClass {}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
struct MouseClass_MouseStruct {
    pub StartFrame: i32,
    pub FrameCount: i32,
    pub FrameRate: i32,
    pub SmallFrame: i32,
    pub X: i32,
    pub Y: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct MouseClass {
    IsSmall: u32,
    CurrentMouseShape: MouseType,
    NormalMouseShape: MouseType,
    Frame: i32,
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsSmall).write(0_u32);
        (&raw mut (*this).CurrentMouseShape).write((0 as libc::c_char));
        (&raw mut (*this).NormalMouseShape).write((0 as libc::c_char));
        (&raw mut (*this).Frame).write(0_i32);
        (*this).CurrentMouseShape = MouseType_MOUSE_NORMAL;
        (*this).NormalMouseShape = MouseType_MOUSE_NORMAL;
        (unsafe {
            CountDownTimerClass::Start(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)),
            )
        });
    }
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = <MouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut startup_9: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
static mut MouseShapes_2: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
static mut Timer_3: std::cell::LazyCell<CountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
static mut VTable_4: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl MouseClass {
    unsafe fn Set_Default_Mouse(&mut self, mouse: MouseType, size: bool) {
        self.NormalMouseShape = mouse;
        (unsafe { self.Override_Mouse_Shape(mouse, size) });
    }
}
impl MouseClass {
    unsafe fn Revert_Mouse_Shape(&mut self) {
        (unsafe {
            let _mouse: MouseType = self.NormalMouseShape;
            self.Override_Mouse_Shape(_mouse, false)
        });
    }
}
impl MouseClass {
    unsafe fn Mouse_Small(&mut self, wwsmall: bool) {
        let control: *const MouseClass_MouseStruct =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_1))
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
                    let _cursor: *mut ::libc::c_void = (unsafe {
                        Extract_Shape_7(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)),
                            (((*control).SmallFrame) + ((self.Frame) / (4))),
                        )
                    });
                    Set_Mouse_Cursor_8(_hotx, _hoty, _cursor)
                });
            } else {
                (unsafe {
                    let _hotx: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_1))
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .X;
                    let _hoty: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_1))
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .Y;
                    Set_Mouse_Cursor_8(
                        _hotx,
                        _hoty,
                        (unsafe {
                            Extract_Shape_7(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)),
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
                let _cursor: *mut ::libc::c_void = (unsafe {
                    Extract_Shape_7(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)),
                        (((*control).StartFrame) + ((self.Frame) / (4))),
                    )
                });
                Set_Mouse_Cursor_8(_hotx, _hoty, _cursor)
            });
        }
    }
}
impl MouseClass {
    unsafe fn Override_Mouse_Shape(&mut self, mouse: MouseType, wwsmall: bool) -> bool {
        let control: *const MouseClass_MouseStruct = (&mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut MouseControl_1,
        ))[(mouse) as usize]
            as *mut MouseClass_MouseStruct)
            .cast_const();
        let baseshp: i32 = 0_i32;
        if (((*control).SmallFrame) == (-1_i32)) {
            wwsmall = false;
        }
        if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut startup_9)))
            || ((!(*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)).is_null())
                && (((mouse as i32) != (self.CurrentMouseShape as i32))
                    || ((wwsmall as i32) != (self.IsSmall as i32))))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut startup_9)) = true;
            (unsafe {
                CountDownTimerClass::Set(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)),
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
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)),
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
}
static mut MouseControl_1: std::cell::LazyCell<[MouseClass_MouseStruct; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
unsafe impl FileClass for RawFileClass {}
unsafe impl ScrollClass for MouseClass {
    unsafe fn One_Time(&mut self) {
        (unsafe { self.One_Time() });
        object_unsafe!(file, RawFileClass(c"MOUSE.SHP".as_ptr()));
        if ((unsafe { file.Is_Available((false as i32)) }) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)) =
                (unsafe { Load_Alloc_Data_5(&mut file) }).cast_const();
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)) =
                (unsafe { MixFileClass::Retrieve(c"MOUSE.SHP".as_ptr()) });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VTable_4)) = (unsafe {
            Mouse_VTable_From_This_6(((self as *mut MouseClass) as *mut ::libc::c_void))
        });
    }
    unsafe fn Init_Clear(&mut self) {
        (unsafe { self.Init_Clear() });
        self.IsSmall = (false as u32);
        self.NormalMouseShape = MouseType_MOUSE_NORMAL;
    }
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let mouse_shape_ptr: *mut ::libc::c_void = std::ptr::null_mut();
        let control: *const MouseClass_MouseStruct =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_1))
                [(self.CurrentMouseShape) as usize] as *mut MouseClass_MouseStruct)
                .cast_const();
        if ((*control).FrameRate != 0)
            && ((unsafe {
                CountDownTimerClass::Time(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)),
                )
            }) == (0))
        {
            self.Frame.postfix_inc();
            self.Frame %= (*control).FrameCount;
            (unsafe {
                CountDownTimerClass::Set(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)),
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
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)),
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
        (unsafe { self.AI(input, x, y) });
    }
    unsafe fn Override_Mouse_Shape(&mut self, mouse: MouseType, wwsmall: bool) -> bool {
        let control: *const MouseClass_MouseStruct = (&mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut MouseControl_1,
        ))[(mouse) as usize]
            as *mut MouseClass_MouseStruct)
            .cast_const();
        let baseshp: i32 = 0_i32;
        if (((*control).SmallFrame) == (-1_i32)) {
            wwsmall = false;
        }
        if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut startup_9)))
            || ((!(*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)).is_null())
                && (((mouse as i32) != (self.CurrentMouseShape as i32))
                    || ((wwsmall as i32) != (self.IsSmall as i32))))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut startup_9)) = true;
            (unsafe {
                CountDownTimerClass::Set(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)),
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
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)),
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
    unsafe fn Revert_Mouse_Shape(&mut self) {
        (unsafe {
            let _mouse: MouseType = self.NormalMouseShape;
            self.Override_Mouse_Shape(_mouse, false)
        });
    }
    unsafe fn Get_Mouse_Shape(&self) -> MouseType {
        return self.NormalMouseShape;
    }
    unsafe fn Mouse_Small(&mut self, wwsmall: bool) {
        let control: *const MouseClass_MouseStruct =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_1))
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
                    let _cursor: *mut ::libc::c_void = (unsafe {
                        Extract_Shape_7(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)),
                            (((*control).SmallFrame) + ((self.Frame) / (4))),
                        )
                    });
                    Set_Mouse_Cursor_8(_hotx, _hoty, _cursor)
                });
            } else {
                (unsafe {
                    let _hotx: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_1))
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .X;
                    let _hoty: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_1))
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .Y;
                    Set_Mouse_Cursor_8(
                        _hotx,
                        _hoty,
                        (unsafe {
                            Extract_Shape_7(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)),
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
                let _cursor: *mut ::libc::c_void = (unsafe {
                    Extract_Shape_7(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)),
                        (((*control).StartFrame) + ((self.Frame) / (4))),
                    )
                });
                Set_Mouse_Cursor_8(_hotx, _hoty, _cursor)
            });
        }
    }
    unsafe fn Set_Default_Mouse(&mut self, mouse: MouseType, size: bool) {
        self.NormalMouseShape = mouse;
        (unsafe { self.Override_Mouse_Shape(mouse, size) });
    }
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let mouse_shape_ptr: *mut ::libc::c_void = std::ptr::null_mut();
        let control: *const MouseClass_MouseStruct =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_1))
                [(self.CurrentMouseShape) as usize] as *mut MouseClass_MouseStruct)
                .cast_const();
        if ((*control).FrameRate != 0)
            && ((unsafe {
                CountDownTimerClass::Time(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)),
                )
            }) == (0))
        {
            self.Frame.postfix_inc();
            self.Frame %= (*control).FrameCount;
            (unsafe {
                CountDownTimerClass::Set(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)),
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
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)),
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
        (unsafe { self.AI(input, x, y) });
    }
    unsafe fn One_Time(&mut self) {
        (unsafe { self.One_Time() });
        object_unsafe!(file, RawFileClass(c"MOUSE.SHP".as_ptr()));
        if ((unsafe { file.Is_Available((false as i32)) }) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)) =
                (unsafe { Load_Alloc_Data_5(&mut file) }).cast_const();
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_2)) =
                (unsafe { MixFileClass::Retrieve(c"MOUSE.SHP".as_ptr()) });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VTable_4)) = (unsafe {
            Mouse_VTable_From_This_6(((self as *mut MouseClass) as *mut ::libc::c_void))
        });
    }
    unsafe fn Init_Clear(&mut self) {
        (unsafe { self.Init_Clear() });
        self.IsSmall = (false as u32);
        self.NormalMouseShape = MouseType_MOUSE_NORMAL;
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const MouseShapes_2);
    std::cell::LazyCell::force(&*&raw const Timer_3);
    std::cell::LazyCell::force(&*&raw const VTable_4);
    std::cell::LazyCell::force(&*&raw const MouseControl_1);
}
