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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCtorCount_0)).postfix_inc();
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
pub static mut StubTick_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1000 });
pub static mut StubTimeCalls_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubCtorCount_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl TimerClass {}
impl TimerClass {
    unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_1)).postfix_inc());
    }
}
impl TimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTimeCalls_2)).postfix_inc();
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
pub unsafe fn CNC_DELAY_W32_Reset_3() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_1)) = 1000;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTimeCalls_2)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCtorCount_0)) = 0;
}
pub unsafe fn CNC_DELAY_W32_SetTick_4(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_1)) = value;
}
pub unsafe fn CNC_DELAY_W32_Tick_5() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_1));
}
pub unsafe fn CNC_DELAY_W32_TimeCalls_6() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTimeCalls_2));
}
pub unsafe fn CNC_DELAY_W32_CtorCount_7() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCtorCount_0));
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn Delay_8(mut duration: i32) {
    let mut count: u32 = 0_u32;
    object_unsafe!(timer, TimerClass(BaseTimerEnum_BT_SYSTEM, 1));
    'loop_: while (duration.postfix_dec() != 0) {
        count = ((((unsafe { TimerClass::Time(&raw mut timer) }) as i64) + (1_i64)) as u32);
        'loop_: while ((count) >= ((unsafe { TimerClass::Time(&raw mut timer) }) as u32)) {}
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StubTick_1);
    std::cell::LazyCell::force(&*&raw const StubTimeCalls_2);
    std::cell::LazyCell::force(&*&raw const StubCtorCount_0);
}
