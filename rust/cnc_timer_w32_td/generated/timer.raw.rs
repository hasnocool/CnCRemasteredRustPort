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
pub struct WinTimerClass {
    TimerHandle: u32,
    Frequency: u32,
    TrueRate: u32,
    SysTicks: u32,
    UserTicks: u32,
    UserRate: u32,
}
impl WinTimerClass {
    pub unsafe fn construct(this: *mut Self, mut freq: u32, mut partial: i32) {
        (&raw mut (*this).TimerHandle).write(0_u32);
        (&raw mut (*this).Frequency).write(0_u32);
        (&raw mut (*this).TrueRate).write(0_u32);
        (&raw mut (*this).SysTicks).write(0_u32);
        (&raw mut (*this).UserTicks).write(0_u32);
        (&raw mut (*this).UserRate).write(0_u32);
        (*this).TimerHandle = 0_u32;
        (*this).Frequency = freq;
        (*this).TrueRate = 0_u32;
        (*this).SysTicks = 0_u32;
        (*this).UserTicks = 0_u32;
        (*this).UserRate = 0_u32;
    }
}
impl DefaultConstructibleUnsafe for WinTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            WinTimerClass::construct(this, 60_u32, 0);
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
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
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Set(this, 0, start) });
    }
}
impl DestructibleUnsafe for TimerClass {
    unsafe fn destroy(this: *mut Self) {}
}
pub static mut StubSysTick_2: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1000_u32 });
pub static mut StubUserTick_3: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 500_u32 });
pub static mut StubWinTimer_4: std::cell::LazyCell<WinTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: WinTimerClass = <WinTimerClass>::zero_init();
                WinTimerClass::construct(&raw mut __v, 60_u32, 0);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut StubWinTimer_4,
                ))
            });
            __static
        }
    });
pub static mut TimerSystemOn_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut WindowsTimer_0: std::cell::LazyCell<*mut WinTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubWinTimer_4))
            as *mut WinTimerClass)
    });
impl WinTimerClass {}
impl DestructibleUnsafe for WinTimerClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl WinTimerClass {
    pub unsafe fn Update_Tick_Count(this: *mut Self) {
        (*this).SysTicks = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSysTick_2));
        (*this).UserTicks = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubUserTick_3));
    }
}
impl WinTimerClass {
    pub unsafe fn Get_System_Tick_Count(this: *mut Self) -> u32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSysTick_2));
    }
}
impl WinTimerClass {
    pub unsafe fn Get_User_Tick_Count(this: *mut Self) -> u32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubUserTick_3));
    }
}
pub unsafe fn CNC_TIMER_W32_TD_Reset_5() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSysTick_2)) = 1000_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubUserTick_3)) = 500_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TimerSystemOn_1)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_0)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubWinTimer_4))
            as *mut WinTimerClass);
}
pub unsafe fn CNC_TIMER_W32_TD_SetSysTick_6(mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSysTick_2)) = value;
}
pub unsafe fn CNC_TIMER_W32_TD_SetUserTick_7(mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubUserTick_3)) = value;
}
pub unsafe fn CNC_TIMER_W32_TD_GetSysTick_8() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSysTick_2));
}
pub unsafe fn CNC_TIMER_W32_TD_GetUserTick_9() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubUserTick_3));
}
pub unsafe fn CNC_TIMER_W32_TD_SetTimerSystemOn_10(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TimerSystemOn_1)) = value;
}
pub unsafe fn CNC_TIMER_W32_TD_GetTimerSystemOn_11() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TimerSystemOn_1));
}
pub unsafe fn CNC_TIMER_W32_TD_SetWindowsTimerNull_12(mut null_value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_0)) = if (null_value != 0) {
        std::ptr::null_mut()
    } else {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubWinTimer_4))
            as *mut WinTimerClass)
    };
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl TimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Accumulated = 0;
        (*this).Started = 0;
        (*this).TickType = timer;
        if (on != 0) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut TimerSystemOn_1)) != 0) {
            (unsafe { TimerClass::Start(this) });
        }
    }
}
impl TimerClass {}
impl TimerClass {
    unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_0)).is_null() {
            'switch: {
                match { ((*this).TickType as i32) } {
                    __v if __v == (BaseTimerEnum_BT_SYSTEM as i32) => {
                        return ((unsafe {
                            WinTimerClass::Get_System_Tick_Count(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut WindowsTimer_0,
                                ))),
                            )
                        }) as i32);
                    }
                    __v if __v == (BaseTimerEnum_BT_USER as i32) => {
                        return ((unsafe {
                            WinTimerClass::Get_User_Tick_Count(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut WindowsTimer_0,
                                ))),
                            )
                        }) as i32);
                    }
                    _ => {}
                }
            };
        }
        return 0;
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StubSysTick_2);
    std::cell::LazyCell::force(&*&raw const StubUserTick_3);
    std::cell::LazyCell::force(&*&raw const StubWinTimer_4);
    std::cell::LazyCell::force(&*&raw const TimerSystemOn_1);
    std::cell::LazyCell::force(&*&raw const WindowsTimer_0);
}
