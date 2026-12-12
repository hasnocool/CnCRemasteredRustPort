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
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TimerClass {
    Started: i32,
    Accumulated: i32,
    TickType: BaseTimerEnum,
}
impl TimerClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CountDownTimerClass {
    pub DelayTime: i32,
}
impl CountDownTimerClass {}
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
pub struct HelpClass {}
impl DefaultConstructibleUnsafe for HelpClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for HelpClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HelpClass = <HelpClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct ScrollClass {
    IsAutoScroll: u32,
    Inertia: i32,
}
impl DefaultConstructibleUnsafe for ScrollClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsAutoScroll).write(0_u32);
        (&raw mut (*this).Inertia).write(0_i32);
        (*this).IsAutoScroll = (true as u32);
        (unsafe {
            CountDownTimerClass::Set(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Counter_2)),
                1,
                1,
            )
        });
        (*this).Inertia = 0;
        (unsafe {
            CountDownTimerClass::Start(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Counter_2)),
            )
        });
    }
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
static mut Counter_2: std::cell::LazyCell<CountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
            CountDownTimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 0);
            __v
        }
    });
impl ScrollClass {
    pub unsafe fn Set_Autoscroll(this: *mut Self, mut control: i32) -> bool {
        let mut old: bool = ((*this).IsAutoScroll != 0);
        'switch: {
            match { control } {
                __v if __v == -1_i32 => {
                    (*this).IsAutoScroll = (!((*this).IsAutoScroll != 0) as u32);
                    break 'switch;
                }
                _ => {
                    (*this).IsAutoScroll = (control as u32);
                    break 'switch;
                }
            }
        };
        return (old);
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
impl CountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).DelayTime).write(0_i32);
        (*this).DelayTime = 0;
        if (on != 0) {
            (unsafe { CountDownTimerClass::Start(this) });
        }
    }
}
pub static mut CountDownStubTicks_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TimerSystemOn_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
impl TimerClass {}
impl TimerClass {
    unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownStubTicks_0));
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
impl TimerClass {
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Set(this, 0, start) });
    }
}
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
impl CountDownTimerClass {
    pub unsafe fn Stop(this: *mut Self) -> i32 {
        (unsafe { TimerClass::Stop(this) });
        return (unsafe { CountDownTimerClass::Time(this) });
    }
}
impl CountDownTimerClass {
    pub unsafe fn Start(this: *mut Self) -> i32 {
        (unsafe { TimerClass::Start(this) });
        return (unsafe { CountDownTimerClass::Time(this) });
    }
}
impl CountDownTimerClass {
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Reset(this, start) });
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
pub struct CNC_Scroll_BaseRecord {
    pub AICalls: i32,
    pub AIX: [i32; 4],
    pub AIY: [i32; 4],
    pub AIInput: [u32; 4],
    pub InitIOCalls: i32,
    pub CodeCalls: i32,
    pub DecodeCalls: i32,
}
pub static mut BaseRecord_3: std::cell::LazyCell<CNC_Scroll_BaseRecord> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Scroll_BaseRecord>::default() });
impl HelpClass {
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3)).AICalls;
        if ((i) < (4)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3)).AIX[(i) as usize] = x;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3)).AIY[(i) as usize] = y;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3)).AIInput[(i) as usize] =
                ((*input) as u32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3))
            .AICalls
            .postfix_inc();
    }
}
impl HelpClass {
    unsafe fn Init_IO(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3))
            .InitIOCalls
            .postfix_inc();
    }
}
impl HelpClass {
    unsafe fn Code_Pointers(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3))
            .CodeCalls
            .postfix_inc();
    }
}
impl HelpClass {
    unsafe fn Decode_Pointers(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3))
            .DecodeCalls
            .postfix_inc();
    }
}
pub unsafe fn CNC_Scroll_Base_Record_Get_4() -> *const CNC_Scroll_BaseRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3))
        as *mut CNC_Scroll_BaseRecord)
        .cast_const();
}
pub unsafe fn CNC_Scroll_Base_Record_Reset_5() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3)).AICalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3)).InitIOCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3)).CodeCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3)).DecodeCalls = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3)).AIX[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3)).AIY[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_3)).AIInput
                    [(i) as usize] = 4294967295_u32;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_Scroll_Set_Ticks_6(mut ticks: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownStubTicks_0)) = ticks;
}
pub unsafe fn CNC_Scroll_Get_Ticks_7() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownStubTicks_0));
}
unsafe impl HelpClass for ScrollClass {
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        (unsafe { self.AI(input, x, y) });
    }
    unsafe fn Init_IO(&mut self) {
        (unsafe {
            CountDownTimerClass::Set(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Counter_2)),
                0,
                1,
            )
        });
        (unsafe { self.Init_IO() });
    }
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        (unsafe { self.AI(input, x, y) });
    }
    unsafe fn Code_Pointers(&mut self) {
        (unsafe { self.Code_Pointers() });
    }
    unsafe fn Decode_Pointers(&mut self) {
        (unsafe { self.Decode_Pointers() });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Counter_2);
    std::cell::LazyCell::force(&*&raw const CountDownStubTicks_0);
    std::cell::LazyCell::force(&*&raw const TimerSystemOn_1);
    std::cell::LazyCell::force(&*&raw const BaseRecord_3);
}
