extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub struct NoInitClass {}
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
pub struct SystemTimerClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(u32, construct_1, value)]
pub struct CDTimerClass_SystemTimerClass_ {
    pub DelayTime: u32,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).DelayTime).write(set);
    }
    pub unsafe fn operator_assign_3(
        this: *mut Self,
        mut set: u32,
    ) -> *mut CDTimerClass_SystemTimerClass_ {
        (*this).DelayTime = set;
        return &mut (*this);
    }
}
impl DefaultConstructibleUnsafe for CDTimerClass_SystemTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CDTimerClass_SystemTimerClass_::construct_1(this, 0_u32);
        }
    }
}
impl Default for CDTimerClass_SystemTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    <CDTimerClass_SystemTimerClass_>::zero_init();
                CDTimerClass_SystemTimerClass_::construct_1(&raw mut __v, 0_u32);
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
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct HelpClass {}
impl HelpClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {}
}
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ScrollClass {
    IsAutoScroll: u32,
    Inertia: i32,
}
impl ScrollClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsAutoScroll).write(0_u32);
        (&raw mut (*this).Inertia).write(0_i32);
    }
}
impl DefaultConstructibleUnsafe for ScrollClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsAutoScroll).write((true as u32));
        (&raw mut (*this).Inertia).write(0_i32);
        (unsafe {
            CDTimerClass_SystemTimerClass_::operator_assign_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Counter_0)),
                1_u32,
            )
        });
        (*this).Inertia = 0;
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
static mut Counter_0: std::cell::LazyCell<CDTimerClass_SystemTimerClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                <CDTimerClass_SystemTimerClass_>::zero_init();
            CDTimerClass_SystemTimerClass_::construct_1(&raw mut __v, 0_u32);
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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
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
pub struct CNC_Scroll_BaseRecord {
    pub AICalls: i32,
    pub AIX: [i32; 4],
    pub AIY: [i32; 4],
    pub AIInput: [u32; 4],
    pub InitIOCalls: i32,
}
pub static mut BaseRecord_1: std::cell::LazyCell<CNC_Scroll_BaseRecord> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Scroll_BaseRecord>::default() });
impl HelpClass {
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1)).AICalls;
        if ((i) < (4)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1)).AIX[(i) as usize] = x;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1)).AIY[(i) as usize] = y;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1)).AIInput[(i) as usize] =
                ((*input) as u32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1))
            .AICalls
            .postfix_inc();
    }
}
impl HelpClass {
    unsafe fn Init_IO(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1))
            .InitIOCalls
            .postfix_inc();
    }
}
pub unsafe fn CNC_Scroll_Base_Record_Get_2() -> *const CNC_Scroll_BaseRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1))
        as *mut CNC_Scroll_BaseRecord)
        .cast_const();
}
pub unsafe fn CNC_Scroll_Base_Record_Reset_3() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1)).AICalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1)).InitIOCalls = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1)).AIX[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1)).AIY[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseRecord_1)).AIInput
                    [(i) as usize] = 4294967295_u32;
            }
            i.postfix_inc();
        }
    }
}
unsafe impl HelpClass for ScrollClass {
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        (unsafe { self.AI(input, x, y) });
    }
    unsafe fn Init_IO(&mut self) {
        (unsafe {
            CDTimerClass_SystemTimerClass_::operator_assign_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Counter_0)),
                0_u32,
            )
        });
        (unsafe { self.Init_IO() });
    }
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        (unsafe { self.AI(input, x, y) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Counter_0);
    std::cell::LazyCell::force(&*&raw const BaseRecord_1);
}
