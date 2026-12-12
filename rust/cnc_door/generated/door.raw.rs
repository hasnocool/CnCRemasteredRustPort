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
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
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
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(u32, construct_1, value)]
#[cpp_from(NoInitClass, construct_2, ptr)]
pub struct BasicTimerClass_FrameTimerClass_ {
    Timer: FrameTimerClass,
    Started: u32,
}
impl BasicTimerClass_FrameTimerClass_ {
    pub unsafe fn Value(this: *const Self) -> u32 {
        return (((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32)
            .wrapping_sub((*this).Started));
    }
}
impl DestructibleUnsafe for BasicTimerClass_FrameTimerClass_ {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(u32, construct_1, value)]
#[cpp_from(NoInitClass, construct_2, ptr)]
#[cpp_into(u32, to_u32)]
pub struct CDTimerClass_FrameTimerClass_ {
    DelayTime: u32,
    WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                (unsafe { BasicTimerClass_FrameTimerClass_::Value((this).cast_const()) });
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            } else {
                return ((0) as u32);
            }
        }
        return (remain);
    }
}
impl DestructibleUnsafe for CDTimerClass_FrameTimerClass_ {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_assign, copy_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct StageClass {
    Stage: u32,
    #[destroy]
    Timer: CDTimerClass_FrameTimerClass_,
    Rate: i32,
}
impl StageClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Stage).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Timer, x);
        (&raw mut (*this).Rate).write(0_i32);
    }
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return (((*this).Stage) as i32);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return ((*this).Rate);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = (stage as u32);
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: i32) {
        (*this).Timer = {
            let mut __v: CDTimerClass_FrameTimerClass_ =
                <CDTimerClass_FrameTimerClass_>::zero_init();
            CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, (rate as u32));
            __v
        };
        (*this).Rate = rate;
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn About_To_Change(this: *const Self) -> bool {
        return (((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Timer) })
            == (0_u32))
            && (((*this).Rate) != (0)));
    }
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if (unsafe { StageClass::About_To_Change((this).cast_const()) }) {
            (*this).Stage.postfix_inc();
            (*this).Timer = {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    <CDTimerClass_FrameTimerClass_>::zero_init();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, ((*this).Rate as u32));
                __v
            };
            return (true);
        }
        return (false);
    }
}
impl DefaultConstructibleUnsafe for StageClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Stage).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u32);
        (&raw mut (*this).Rate).write(0);
    }
}
pub type anon_1 = u32;
pub const anon_1_IS_CLOSED: anon_1 = 0;
pub const anon_1_IS_OPENING: anon_1 = 1;
pub const anon_1_IS_OPEN: anon_1 = 2;
pub const anon_1_IS_CLOSING: anon_1 = 3;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct DoorClass {
    #[destroy]
    Control: StageClass,
    Stages: u8,
    State: anon_1,
    IsToRedraw: u32,
}
impl DoorClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        StageClass::construct_1(&raw mut (*this).Control, x);
        (&raw mut (*this).Stages).write(0_u8);
        (&raw mut (*this).State).write(0_u32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
    }
    pub unsafe fn Time_To_Redraw(this: *mut Self) -> bool {
        return (((*this).IsToRedraw) != 0);
    }
    pub unsafe fn Clear_Redraw_Flag(this: *mut Self) {
        (*this).IsToRedraw = (false as u32);
    }
    pub unsafe fn Is_Door_Opening(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_1_IS_OPENING as i32));
    }
    pub unsafe fn Is_Door_Closing(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_1_IS_CLOSING as i32));
    }
    pub unsafe fn Is_Door_Open(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_1_IS_OPEN as i32));
    }
    pub unsafe fn Is_Door_Closed(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_1_IS_CLOSED as i32));
    }
}
impl DefaultConstructibleUnsafe for DoorClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Control);
        (&raw mut (*this).Stages).write(0_u8);
        (&raw mut (*this).State).write(0_u32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (*this).State = anon_1_IS_CLOSED;
        (*this).IsToRedraw = (false as u32);
        (*this).Stages = 0_u8;
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl DoorClass {
    pub unsafe fn AI(this: *mut Self) {
        if (unsafe { StageClass::Graphic_Logic(&raw mut (*this).Control) }) {
            if ((unsafe { StageClass::Fetch_Stage(&raw const (*this).Control) })
                >= ((*this).Stages as i32))
            {
                (unsafe { StageClass::Set_Rate(&raw mut (*this).Control, 0) });
                'switch: {
                    match { ((*this).State as i32) } {
                        __v if __v == (anon_1_IS_OPENING as i32) => {
                            (*this).State = anon_1_IS_OPEN;
                            break 'switch;
                        }
                        __v if __v == (anon_1_IS_CLOSING as i32) => {
                            (*this).State = anon_1_IS_CLOSED;
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
            (*this).IsToRedraw = (true as u32);
        }
    }
}
impl DoorClass {
    pub unsafe fn Open_Door(this: *mut Self, mut rate: i32, mut stages: i32) -> bool {
        'switch: {
            match { ((*this).State as i32) } {
                __v if __v == (anon_1_IS_CLOSED as i32) || __v == (anon_1_IS_CLOSING as i32) => {
                    (*this).State = anon_1_IS_OPENING;
                    (*this).Stages = (((stages) - (1)) as u8);
                    (unsafe { StageClass::Set_Stage(&raw mut (*this).Control, 0) });
                    (unsafe { StageClass::Set_Rate(&raw mut (*this).Control, rate) });
                    return (true);
                }
                _ => {}
            }
        };
        return (false);
    }
}
impl DoorClass {
    pub unsafe fn Close_Door(this: *mut Self, mut rate: i32, mut stages: i32) -> bool {
        'switch: {
            match { ((*this).State as i32) } {
                __v if __v == (anon_1_IS_OPEN as i32) || __v == (anon_1_IS_OPENING as i32) => {
                    (*this).State = anon_1_IS_CLOSING;
                    (*this).Stages = (((stages) - (1)) as u8);
                    (unsafe { StageClass::Set_Stage(&raw mut (*this).Control, 0) });
                    (unsafe { StageClass::Set_Rate(&raw mut (*this).Control, rate) });
                    return (true);
                }
                _ => {}
            }
        };
        return (false);
    }
}
impl DoorClass {
    pub unsafe fn Door_Stage(this: *const Self) -> i32 {
        'switch: {
            match { ((*this).State as i32) } {
                __v if __v == (anon_1_IS_CLOSING as i32) => {
                    return ((((*this).Stages as i32) - (1))
                        - (unsafe { StageClass::Fetch_Stage(&raw const (*this).Control) }));
                }
                __v if __v == (anon_1_IS_CLOSED as i32) => {
                    return (0);
                }
                __v if __v == (anon_1_IS_OPENING as i32) => {
                    return (unsafe { StageClass::Fetch_Stage(&raw const (*this).Control) });
                }
                __v if __v == (anon_1_IS_OPEN as i32) => {
                    return (((*this).Stages as i32) - (1));
                }
                _ => {}
            }
        };
        return (0);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut Frame_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Frame_0);
}
