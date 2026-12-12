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
pub struct Straw {}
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
pub struct Pipe {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_into(i32, to_i32)]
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(u32, construct, value)]
#[cpp_into(u32, to_u32)]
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
pub struct MFCD {}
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
    pub IsSmall: u32,
    CurrentMouseShape: MouseType,
    NormalMouseShape: MouseType,
    Frame: i32,
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsSmall).write((false as u32));
        (&raw mut (*this).CurrentMouseShape).write(MouseType_MOUSE_NORMAL);
        (&raw mut (*this).NormalMouseShape).write(MouseType_MOUSE_NORMAL);
        (&raw mut (*this).Frame).write(0);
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
static mut startup_7: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub static mut MouseShapes_1: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
static mut Timer_3: std::cell::LazyCell<CDTimerClass_SystemTimerClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                <CDTimerClass_SystemTimerClass_>::zero_init();
            CDTimerClass_SystemTimerClass_::construct(&raw mut __v, 0_u32);
            __v
        }
    });
impl MouseClass {
    unsafe fn Set_Default_Mouse(&mut self, mouse: MouseType, size: bool) {
        assert!(((mouse as u32) < (MouseType_MOUSE_COUNT as u32)));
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
    unsafe fn Mouse_Small(&mut self, wsmall: bool) {
        let control: *const MouseClass_MouseStruct =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_2))
                [(self.CurrentMouseShape) as usize] as *mut MouseClass_MouseStruct)
                .cast_const();
        if ((self.IsSmall as i32) == (wsmall as i32)) {
            return;
        }
        self.IsSmall = (wsmall as u32);
        if wsmall {
            if (((*control).SmallFrame) != (-1_i32)) {
                (unsafe {
                    let _hotx: i32 = (*control).X;
                    let _hoty: i32 = (*control).Y;
                    let _cursor: *mut ::libc::c_void = (unsafe {
                        Extract_Shape_6(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)),
                            (((*control).SmallFrame) + ((self.Frame) / (4))),
                        )
                    });
                    Set_Mouse_Cursor_5(_hotx, _hoty, _cursor)
                });
            } else {
                (unsafe {
                    let _hotx: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_2))
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .X;
                    let _hoty: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_2))
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .Y;
                    Set_Mouse_Cursor_5(
                        _hotx,
                        _hoty,
                        (unsafe {
                            Extract_Shape_6(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)),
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
                    Extract_Shape_6(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)),
                        (((*control).StartFrame) + ((self.Frame) / (4))),
                    )
                });
                Set_Mouse_Cursor_5(_hotx, _hoty, _cursor)
            });
        }
    }
}
impl MouseClass {
    unsafe fn Override_Mouse_Shape(&mut self, mouse: MouseType, wsmall: bool) -> bool {
        assert!(((mouse as u32) < (MouseType_MOUSE_COUNT as u32)));
        let control: *const MouseClass_MouseStruct = (&mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut MouseControl_2,
        ))[(mouse) as usize]
            as *mut MouseClass_MouseStruct)
            .cast_const();
        let baseshp: i32 = 0_i32;
        if (((*control).SmallFrame) == (-1_i32)) {
            wsmall = false;
        }
        if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut startup_7)))
            || ((!(*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)).is_null())
                && (((mouse as i32) != (self.CurrentMouseShape as i32))
                    || ((wsmall as i32) != (self.IsSmall as i32))))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut startup_7)) = true;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)) = {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    <CDTimerClass_SystemTimerClass_>::zero_init();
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
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)),
                            baseshp,
                        )
                    }),
                )
            });
            self.CurrentMouseShape = mouse;
            self.IsSmall = (wsmall as u32);
            return (true);
        }
        return (false);
    }
}
static mut MouseControl_2: std::cell::LazyCell<[MouseClass_MouseStruct; 42]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
unsafe impl FileClass for RawFileClass {}
unsafe impl ScrollClass for MouseClass {
    unsafe fn One_Time(&mut self) {
        (unsafe { self.One_Time() });
        object_unsafe!(file, RawFileClass(c"MOUSE.SHP".as_ptr()));
        if ((unsafe { file.Is_Available((false as i32)) }) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)) =
                (unsafe { Load_Alloc_Data_4(&mut file) }).cast_const();
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)) =
                (unsafe { MFCD::Retrieve(c"MOUSE.SHP".as_ptr()) });
        }
    }
    unsafe fn Init_Clear(&mut self) {
        (unsafe { self.Init_Clear() });
        self.IsSmall = (false as u32);
        self.NormalMouseShape = MouseType_MOUSE_NORMAL;
    }
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let control: *const MouseClass_MouseStruct =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_2))
                [(self.CurrentMouseShape) as usize] as *mut MouseClass_MouseStruct)
                .cast_const();
        if ((*control).FrameRate != 0)
            && ((unsafe {
                CDTimerClass_SystemTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)),
                )
            }) == (0_u32))
        {
            self.Frame.postfix_inc();
            self.Frame %= (*control).FrameCount;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)) = {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    <CDTimerClass_SystemTimerClass_>::zero_init();
                CDTimerClass_SystemTimerClass_::construct(
                    &raw mut __v,
                    ((*control).FrameRate as u32),
                );
                __v
            };
            if (!(self.IsSmall != 0)) || (((*control).SmallFrame) != (-1_i32)) {
                let baseframe: i32 = if ((self.IsSmall) != 0) {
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
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)),
                                ((baseframe) + (self.Frame)),
                            )
                        }),
                    )
                });
            }
        }
        (unsafe { self.AI(input, x, y) });
    }
    unsafe fn Override_Mouse_Shape(&mut self, mouse: MouseType, wsmall: bool) -> bool {
        assert!(((mouse as u32) < (MouseType_MOUSE_COUNT as u32)));
        let control: *const MouseClass_MouseStruct = (&mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut MouseControl_2,
        ))[(mouse) as usize]
            as *mut MouseClass_MouseStruct)
            .cast_const();
        let baseshp: i32 = 0_i32;
        if (((*control).SmallFrame) == (-1_i32)) {
            wsmall = false;
        }
        if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut startup_7)))
            || ((!(*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)).is_null())
                && (((mouse as i32) != (self.CurrentMouseShape as i32))
                    || ((wsmall as i32) != (self.IsSmall as i32))))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut startup_7)) = true;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)) = {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    <CDTimerClass_SystemTimerClass_>::zero_init();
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
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)),
                            baseshp,
                        )
                    }),
                )
            });
            self.CurrentMouseShape = mouse;
            self.IsSmall = (wsmall as u32);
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
    unsafe fn Mouse_Small(&mut self, wsmall: bool) {
        let control: *const MouseClass_MouseStruct =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_2))
                [(self.CurrentMouseShape) as usize] as *mut MouseClass_MouseStruct)
                .cast_const();
        if ((self.IsSmall as i32) == (wsmall as i32)) {
            return;
        }
        self.IsSmall = (wsmall as u32);
        if wsmall {
            if (((*control).SmallFrame) != (-1_i32)) {
                (unsafe {
                    let _hotx: i32 = (*control).X;
                    let _hoty: i32 = (*control).Y;
                    let _cursor: *mut ::libc::c_void = (unsafe {
                        Extract_Shape_6(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)),
                            (((*control).SmallFrame) + ((self.Frame) / (4))),
                        )
                    });
                    Set_Mouse_Cursor_5(_hotx, _hoty, _cursor)
                });
            } else {
                (unsafe {
                    let _hotx: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_2))
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .X;
                    let _hoty: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_2))
                            [(MouseType_MOUSE_NORMAL) as usize]
                            .Y;
                    Set_Mouse_Cursor_5(
                        _hotx,
                        _hoty,
                        (unsafe {
                            Extract_Shape_6(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)),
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
                    Extract_Shape_6(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)),
                        (((*control).StartFrame) + ((self.Frame) / (4))),
                    )
                });
                Set_Mouse_Cursor_5(_hotx, _hoty, _cursor)
            });
        }
    }
    unsafe fn Set_Default_Mouse(&mut self, mouse: MouseType, size: bool) {
        assert!(((mouse as u32) < (MouseType_MOUSE_COUNT as u32)));
        self.NormalMouseShape = mouse;
        (unsafe { self.Override_Mouse_Shape(mouse, size) });
    }
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let control: *const MouseClass_MouseStruct =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseControl_2))
                [(self.CurrentMouseShape) as usize] as *mut MouseClass_MouseStruct)
                .cast_const();
        if ((*control).FrameRate != 0)
            && ((unsafe {
                CDTimerClass_SystemTimerClass_::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)),
                )
            }) == (0_u32))
        {
            self.Frame.postfix_inc();
            self.Frame %= (*control).FrameCount;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Timer_3)) = {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    <CDTimerClass_SystemTimerClass_>::zero_init();
                CDTimerClass_SystemTimerClass_::construct(
                    &raw mut __v,
                    ((*control).FrameRate as u32),
                );
                __v
            };
            if (!(self.IsSmall != 0)) || (((*control).SmallFrame) != (-1_i32)) {
                let baseframe: i32 = if ((self.IsSmall) != 0) {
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
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)),
                                ((baseframe) + (self.Frame)),
                            )
                        }),
                    )
                });
            }
        }
        (unsafe { self.AI(input, x, y) });
    }
    unsafe fn One_Time(&mut self) {
        (unsafe { self.One_Time() });
        object_unsafe!(file, RawFileClass(c"MOUSE.SHP".as_ptr()));
        if ((unsafe { file.Is_Available((false as i32)) }) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)) =
                (unsafe { Load_Alloc_Data_4(&mut file) }).cast_const();
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseShapes_1)) =
                (unsafe { MFCD::Retrieve(c"MOUSE.SHP".as_ptr()) });
        }
    }
    unsafe fn Init_Clear(&mut self) {
        (unsafe { self.Init_Clear() });
        self.IsSmall = (false as u32);
        self.NormalMouseShape = MouseType_MOUSE_NORMAL;
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const MouseShapes_1);
    std::cell::LazyCell::force(&*&raw const Timer_3);
    std::cell::LazyCell::force(&*&raw const MouseControl_2);
}
