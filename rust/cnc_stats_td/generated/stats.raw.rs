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
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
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
impl TimerClass {}
impl DestructibleUnsafe for TimerClass {
    unsafe fn destroy(this: *mut Self) {}
}
pub type anon_3 = u32;
pub const anon_3_COMPLETION_CONNECTION_LOST: anon_3 = 0;
pub const anon_3_COMPLETION_PLAYER_1_WON: anon_3 = 1;
pub const anon_3_COMPLETION_PLAYER_1_WON_BY_RESIGNATION: anon_3 = 2;
pub const anon_3_COMPLETION_PLAYER_1_WON_BY_DISCONNECTION: anon_3 = 3;
pub const anon_3_COMPLETION_PLAYER_2_WON: anon_3 = 4;
pub const anon_3_COMPLETION_PLAYER_2_WON_BY_RESIGNATION: anon_3 = 5;
pub const anon_3_COMPLETION_PLAYER_2_WON_BY_DISCONNECTION: anon_3 = 6;
pub static mut GameTimerInUse_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut GameTimer_9: std::cell::LazyCell<TimerClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: TimerClass = <TimerClass>::zero_init();
            TimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 0);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut GameTimer_9))
        });
        __static
    }
});
pub static mut GameEndTime_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut PacketLater_11: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn Send_Statistics_Packet_12() {}
pub unsafe fn Register_Game_Start_Time_13() {
    (unsafe {
        TimerClass::Set(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameTimer_9)),
            0,
            (true as i32),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameTimerInUse_8)) = true;
}
pub unsafe fn Register_Game_End_Time_14() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameEndTime_10)) = (unsafe {
        TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameTimer_9)))
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameTimerInUse_8)) = false;
}
impl TimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut start: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Accumulated = 0;
        (*this).Started = 0;
        (*this).TickType = timer;
        if (start != 0) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut TimerSystemOn_0)) != 0)
        {
            (unsafe { TimerClass::Start(this) });
        }
    }
}
pub static mut TimerSystemOn_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StatsStubSystemTicks_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StatsStubUserTicks_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl TimerClass {}
impl TimerClass {
    unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        'switch: {
            match { ((*this).TickType as i32) } {
                __v if __v == (BaseTimerEnum_BT_SYSTEM as i32) => {
                    return (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut StatsStubSystemTicks_1,
                    ));
                }
                __v if __v == (BaseTimerEnum_BT_USER as i32) => {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StatsStubUserTicks_2));
                }
                _ => {}
            }
        };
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
        return (*this).Accumulated;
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
    std::cell::LazyCell::force(&*&raw const GameTimerInUse_8);
    std::cell::LazyCell::force(&*&raw const GameTimer_9);
    std::cell::LazyCell::force(&*&raw const GameEndTime_10);
    std::cell::LazyCell::force(&*&raw const PacketLater_11);
    std::cell::LazyCell::force(&*&raw const TimerSystemOn_0);
    std::cell::LazyCell::force(&*&raw const StatsStubSystemTicks_1);
    std::cell::LazyCell::force(&*&raw const StatsStubUserTicks_2);
}
