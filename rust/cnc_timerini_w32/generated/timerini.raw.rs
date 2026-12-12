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
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct TimerClass {
    pub Started: i32,
    pub Accumulated: i32,
    pub TickType: BaseTimerEnum,
}
impl TimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut start: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Started = 0;
        (*this).Accumulated = 0;
        (*this).TickType = timer;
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
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct CountDownTimerClass {
    pub DelayTime: i32,
    pub Base: TimerClass,
}
impl CountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).DelayTime).write(0_i32);
        TimerClass::construct(&raw mut (*this).Base, timer, 0);
        (*this).DelayTime = 0;
    }
}
impl DestructibleUnsafe for CountDownTimerClass {
    unsafe fn destroy(this: *mut Self) {
        DestructibleUnsafe::destroy(&raw mut (*this).Base);
    }
}
impl DefaultConstructibleUnsafe for CountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CountDownTimerClass::construct(this, BaseTimerEnum_BT_SYSTEM, 0);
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
pub struct WinTimerClass {
    pub TimerHandle: u32,
    pub Frequency: u32,
    pub TrueRate: u32,
    pub SysTicks: u32,
    pub UserTicks: u32,
    pub UserRate: u32,
}
impl WinTimerClass {}
pub static mut BeginCalls_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BeginPeriod_7: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut EndCalls_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut EndPeriod_9: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut SetCalls_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetDelay_11: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut SetResolution_12: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut SetEvent_13: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut KillCalls_14: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut KillId_15: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut NextTimerId_16: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 42_u32 });
pub static mut LastErrorValue_17: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut StartCalls_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DebugBuf_19: std::cell::LazyCell<[libc::c_char; 256]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 256] });
pub static mut WindowsTimer_0: std::cell::LazyCell<*mut WinTimerClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn timeBeginPeriod_20(mut uPeriod: u32) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BeginCalls_6)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BeginPeriod_7)) = uPeriod;
    return ((0) as u32);
}
pub unsafe fn timeEndPeriod_21(mut uPeriod: u32) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCalls_8)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut EndPeriod_9)) = uPeriod;
    return ((0) as u32);
}
pub unsafe fn timeSetEvent_22(
    mut uDelay: u32,
    mut uResolution: u32,
    mut lpFunction: Option<unsafe fn(u32, u32, u64, u64, u64)>,
    mut dwUser: u64,
    mut fuEvent: u32,
) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCalls_10)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDelay_11)) = uDelay;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetResolution_12)) = uResolution;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetEvent_13)) = fuEvent;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut NextTimerId_16));
}
pub unsafe fn timeKillEvent_23(mut uTimerID: u32) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KillCalls_14)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KillId_15)) = uTimerID;
    return ((0) as u32);
}
pub unsafe fn GetLastError_24() -> u64 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastErrorValue_17)) as u64);
}
pub unsafe fn OutputDebugString_25(mut str: *const libc::c_char) {
    (unsafe {
        let ___dest: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DebugBuf_19)).as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize);
        strncpy_26(___dest, str, ___n)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DebugBuf_19))
        [((::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as libc::c_char);
}
impl TimerClass {}
impl TimerClass {
    pub unsafe fn Start(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StartCalls_18)).postfix_inc();
        return (unsafe { TimerClass::Time(this) });
    }
}
impl TimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        return ((*this).Accumulated);
    }
}
impl CountDownTimerClass {}
pub unsafe fn CNC_TIMERINI_W32_Reset_27() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BeginCalls_6)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BeginPeriod_7)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCalls_8)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut EndPeriod_9)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCalls_10)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDelay_11)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetResolution_12)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetEvent_13)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KillCalls_14)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KillId_15)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NextTimerId_16)) = 42_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastErrorValue_17)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StartCalls_18)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DebugBuf_19))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_0)) = std::ptr::null_mut();
}
pub unsafe fn CNC_TIMERINI_W32_BeginCalls_28() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BeginCalls_6));
}
pub unsafe fn CNC_TIMERINI_W32_BeginPeriod_29() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BeginPeriod_7));
}
pub unsafe fn CNC_TIMERINI_W32_EndCalls_30() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCalls_8));
}
pub unsafe fn CNC_TIMERINI_W32_EndPeriod_31() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EndPeriod_9));
}
pub unsafe fn CNC_TIMERINI_W32_SetCalls_32() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCalls_10));
}
pub unsafe fn CNC_TIMERINI_W32_SetDelay_33() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDelay_11));
}
pub unsafe fn CNC_TIMERINI_W32_SetResolution_34() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetResolution_12));
}
pub unsafe fn CNC_TIMERINI_W32_SetEvent_35() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetEvent_13));
}
pub unsafe fn CNC_TIMERINI_W32_KillCalls_36() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut KillCalls_14));
}
pub unsafe fn CNC_TIMERINI_W32_KillId_37() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut KillId_15));
}
pub unsafe fn CNC_TIMERINI_W32_SetNextTimerId_38(mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NextTimerId_16)) = value;
}
pub unsafe fn CNC_TIMERINI_W32_SetLastError_39(mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastErrorValue_17)) = value;
}
pub unsafe fn CNC_TIMERINI_W32_StartCalls_40() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StartCalls_18));
}
pub unsafe fn CNC_TIMERINI_W32_DebugString_41(mut buf: *mut libc::c_char, mut cap: i32) {
    (unsafe {
        strncpy_26(
            buf,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut DebugBuf_19)).as_mut_ptr())
                .cast_const(),
            (((cap) - (1)) as usize),
        )
    });
    (*buf.offset(((cap) - (1)) as isize)) = ('\0' as libc::c_char);
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl WinTimerClass {
    pub unsafe fn construct(this: *mut Self, mut freq: u32, mut partial: i32) {
        (&raw mut (*this).TimerHandle).write(0_u32);
        (&raw mut (*this).Frequency).write(0_u32);
        (&raw mut (*this).TrueRate).write(0_u32);
        (&raw mut (*this).SysTicks).write(0_u32);
        (&raw mut (*this).UserTicks).write(0_u32);
        (&raw mut (*this).UserRate).write(0_u32);
        let mut success: i32 = 0_i32;
        (unsafe { timeBeginPeriod_20((1000_u32).wrapping_div(freq)) });
        (*this).Frequency = freq;
        (*this).SysTicks = 0_u32;
        (*this).UserTicks = 0_u32;
        (*this).TimerHandle = (unsafe {
            timeSetEvent_22(
                (1000_u32).wrapping_div(freq),
                1_u32,
                Some(Timer_Callback_42),
                0_u64,
                (((1) | (256)) as u32),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TimerSystemOn_1)) = {
            success = ((((*this).TimerHandle) != (0_u32)) as i32);
            success
        };
        if (success != 0) {
            if !(partial != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_0)) = this;
                (unsafe {
                    TimerClass::Start(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_2)),
                    )
                });
            }
        } else {
            let mut error_str: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_43(
                    error_str.as_mut_ptr(),
                    c"Error - timer system failed to start. Error code %d\n".as_ptr(),
                    Box::new([(unsafe { GetLastError_24() }).into()]),
                )
            });
            (unsafe { OutputDebugString_25((error_str.as_mut_ptr()).cast_const()) });
        }
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut TimerSystemOn_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TickCount_2: std::cell::LazyCell<TimerClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: TimerClass = <TimerClass>::zero_init();
            TimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 0);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_2))
        });
        __static
    }
});
pub static mut CountDown_3: std::cell::LazyCell<CountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
                CountDownTimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 0);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut CountDown_3,
                ))
            });
            __static
        }
    });
pub static mut TimerThreadHandle_4: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut InTimerCallback_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl WinTimerClass {}
impl DestructibleUnsafe for WinTimerClass {
    unsafe fn destroy(this: *mut Self) {
        if ((*this).TimerHandle != 0) {
            (unsafe { timeKillEvent_23((*this).TimerHandle) });
            (*this).TimerHandle = 0_u32;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TimerSystemOn_1)) = 0;
        (unsafe { timeEndPeriod_21((1000_u32).wrapping_div((*this).Frequency)) });
    }
}
pub unsafe fn Timer_Callback_42(
    mut _a0: u32,
    mut _a1: u32,
    mut _a2: u64,
    mut _a3: u64,
    mut _a4: u64,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InTimerCallback_5)).postfix_inc();
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_0)).is_null() {
        (unsafe {
            WinTimerClass::Update_Tick_Count(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WindowsTimer_0))),
            )
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InTimerCallback_5)).postfix_dec();
}
impl WinTimerClass {
    pub unsafe fn Update_Tick_Count(this: *mut Self) {
        (*this).SysTicks.postfix_inc();
        (*this).UserTicks.postfix_inc();
    }
}
impl WinTimerClass {
    pub unsafe fn Get_System_Tick_Count(this: *mut Self) -> u32 {
        return ((*this).SysTicks);
    }
}
impl WinTimerClass {
    pub unsafe fn Get_User_Tick_Count(this: *mut Self) -> u32 {
        return ((*this).UserTicks);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const BeginCalls_6);
    std::cell::LazyCell::force(&*&raw const BeginPeriod_7);
    std::cell::LazyCell::force(&*&raw const EndCalls_8);
    std::cell::LazyCell::force(&*&raw const EndPeriod_9);
    std::cell::LazyCell::force(&*&raw const SetCalls_10);
    std::cell::LazyCell::force(&*&raw const SetDelay_11);
    std::cell::LazyCell::force(&*&raw const SetResolution_12);
    std::cell::LazyCell::force(&*&raw const SetEvent_13);
    std::cell::LazyCell::force(&*&raw const KillCalls_14);
    std::cell::LazyCell::force(&*&raw const KillId_15);
    std::cell::LazyCell::force(&*&raw const NextTimerId_16);
    std::cell::LazyCell::force(&*&raw const LastErrorValue_17);
    std::cell::LazyCell::force(&*&raw const StartCalls_18);
    std::cell::LazyCell::force(&*&raw const DebugBuf_19);
    std::cell::LazyCell::force(&*&raw const WindowsTimer_0);
    std::cell::LazyCell::force(&*&raw const TimerSystemOn_1);
    std::cell::LazyCell::force(&*&raw const TickCount_2);
    std::cell::LazyCell::force(&*&raw const CountDown_3);
    std::cell::LazyCell::force(&*&raw const TimerThreadHandle_4);
    std::cell::LazyCell::force(&*&raw const InTimerCallback_5);
}
