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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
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
pub struct TimerClass {
    Started: i32,
    Accumulated: i32,
    TickType: BaseTimerEnum,
}
impl TimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Accumulated = 0;
        (*this).Started = 0;
        (*this).TickType = timer;
        if (on != 0) {
            (unsafe { TimerClass::Start(this) });
        }
    }
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Set(this, 0, start) });
    }
}
impl DestructibleUnsafe for TimerClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for TimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TimerClass::construct(this, BaseTimerEnum_BT_SYSTEM, 0);
        }
    }
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct CountDownTimerClass {
    DelayTime: i32,
}
impl CountDownTimerClass {
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Reset(this, start) });
    }
    pub unsafe fn Stop(this: *mut Self) -> i32 {
        (unsafe { TimerClass::Stop(this) });
        return (unsafe { CountDownTimerClass::Time(this) });
    }
    pub unsafe fn Start(this: *mut Self) -> i32 {
        (unsafe { TimerClass::Start(this) });
        return (unsafe { CountDownTimerClass::Time(this) });
    }
}
impl DestructibleUnsafe for CountDownTimerClass {
    unsafe fn destroy(this: *mut Self) {}
}
pub static mut StubTick_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1000 });
impl TimerClass {}
impl TimerClass {
    unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_0)).postfix_inc());
    }
}
impl TimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        if ((*this).Started != 0) {
            let mut ticks: i32 = (unsafe { TimerClass::Get_Ticks(this) });
            (*this).Accumulated += ((ticks) - (((*this).Started) - (1)));
            (*this).Started = ((ticks) + (1));
        }
        return ((*this).Accumulated);
    }
}
impl TimerClass {
    pub unsafe fn Stop(this: *mut Self) -> i32 {
        let mut time: i32 = (unsafe { TimerClass::Time(this) });
        (*this).Started = 0;
        return (time);
    }
}
impl TimerClass {
    pub unsafe fn Start(this: *mut Self) -> i32 {
        if !((*this).Started != 0) {
            (*this).Started = ((unsafe { TimerClass::Get_Ticks(this) }) + (1));
        }
        return (unsafe { TimerClass::Time(this) });
    }
}
impl TimerClass {
    pub unsafe fn Set(this: *mut Self, mut value: i32, mut start: i32) -> i32 {
        (*this).Started = 0;
        (*this).Accumulated = value;
        if (start != 0) {
            return (unsafe { TimerClass::Start(this) });
        }
        return (unsafe { TimerClass::Time(this) });
    }
}
pub unsafe fn CNC_TIMERDWN_W32_TD_Reset_1() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_0)) = 1000;
}
pub unsafe fn CNC_TIMERDWN_W32_TD_SetTick_2(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_0)) = value;
}
pub unsafe fn CNC_TIMERDWN_W32_TD_Tick_3() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_0));
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl CountDownTimerClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut timer: BaseTimerEnum,
        mut set: i32,
        mut on: i32,
    ) {
        (&raw mut (*this).DelayTime).write(0_i32);
        (unsafe { CountDownTimerClass::Set(this, set, on) });
    }
    pub unsafe fn construct_2(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).DelayTime).write(0_i32);
        (*this).DelayTime = 0;
        if (on != 0) {
            (unsafe { CountDownTimerClass::Start(this) });
        }
    }
}
impl CountDownTimerClass {}
impl CountDownTimerClass {}
impl CountDownTimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        let mut ticks: i32 = (((*this).DelayTime) - (unsafe { TimerClass::Time(this) }));
        if ((ticks) < (0)) {
            ticks = 0;
        }
        return (ticks);
    }
}
impl CountDownTimerClass {
    pub unsafe fn Set(this: *mut Self, mut value: i32, mut start: i32) -> i32 {
        (*this).DelayTime = value;
        (unsafe { TimerClass::Reset(this, start) });
        return (unsafe { CountDownTimerClass::Time(this) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StubTick_0);
}
