extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(u32, construct_1, value)]
#[cpp_from(NoInitClass, construct_2, ptr)]
#[cpp_into(u32, to_u32)]
pub struct CDTimerClass_FrameTimerClass_ {
    Timer: FrameTimerClass,
    Started: u32,
    DelayTime: u32,
    WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).Started)
            .write(((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32));
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).Started).write(0_u32);
        (&raw mut (*this).DelayTime).write(0_u32);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                ((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32)
                    .wrapping_sub((*this).Started);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            }
            return ((0) as u32);
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(this) });
    }
    pub unsafe fn Stop(this: *mut Self) {
        if (((*this).Started) != (4294967295_u32)) {
            (*this).DelayTime =
                (unsafe { CDTimerClass_FrameTimerClass_::Value((this).cast_const()) });
            (*this).Started = 4294967295_u32;
        }
    }
    pub unsafe fn Start(this: *mut Self) {
        (*this).WasStarted = true;
        if (((*this).Started) == (4294967295_u32)) {
            (*this).Started =
                ((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32);
        }
    }
    pub unsafe fn Is_Active(this: *const Self) -> bool {
        return (((*this).Started) != (4294967295_u32));
    }
}
pub type VoxType = libc::c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
static mut PRECISION_1: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_2(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_0: fixed = <fixed>::zero_init();
        ((unsafe {
            fixed::to_u32(
                &(unsafe {
                    fixed::operator_mul(
                        &(*{
                            fixed::construct_1(&raw mut __tmp_0, lvalue);
                            &mut __tmp_0
                        }),
                        rvalue,
                    )
                }),
            )
        }) as i32)
    };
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
#[cpp_from(i32, construct_1, value)]
#[cpp_into(u32, to_u32)]
pub struct fixed {
    Raw: u32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write((((value as u16) as u32) << (16)));
    }
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(if ((denominator) == (0)) {
            0_u32
        } else {
            ((((numerator as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32)
        });
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64)))
            as u32);
        return &mut (*this);
    }
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        return (*(unsafe { fixed::operator_mul_assign(&mut (*this), rvalue) }));
    }
}
pub unsafe fn min_3(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) < (value2)) {
        return (value1);
    }
    return (value2);
}
pub type anon_4 = u32;
pub const anon_4_ANIMATION_STAGES: anon_4 = 54;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct SuperClass {
    IsPowered: u32,
    IsPresent: u32,
    IsOneTime: u32,
    IsReady: u32,
    Control: CDTimerClass_FrameTimerClass_,
    OldStage: i32,
    VoxRecharge: VoxType,
    VoxCharging: VoxType,
    VoxImpatient: VoxType,
    VoxSuspend: VoxType,
    RechargeTime: i32,
}
impl SuperClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsPowered).write(0_u32);
        (&raw mut (*this).IsPresent).write(0_u32);
        (&raw mut (*this).IsOneTime).write(0_u32);
        (&raw mut (*this).IsReady).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Control, x);
        (&raw mut (*this).OldStage).write(0_i32);
        (&raw mut (*this).VoxRecharge).write((0 as libc::c_char));
        (&raw mut (*this).VoxCharging).write((0 as libc::c_char));
        (&raw mut (*this).VoxImpatient).write((0 as libc::c_char));
        (&raw mut (*this).VoxSuspend).write((0 as libc::c_char));
        (&raw mut (*this).RechargeTime).write(0_i32);
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut recharge: i32,
        mut powered: bool,
        mut charging: VoxType,
        mut ready: VoxType,
        mut impatient: VoxType,
        mut suspend: VoxType,
    ) {
        (&raw mut (*this).IsPowered).write((powered as u32));
        (&raw mut (*this).IsPresent).write((false as u32));
        (&raw mut (*this).IsOneTime).write((false as u32));
        (&raw mut (*this).IsReady).write((false as u32));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Control, 0_u32);
        (&raw mut (*this).OldStage).write(-1_i32);
        (&raw mut (*this).VoxRecharge).write(ready);
        (&raw mut (*this).VoxCharging).write(charging);
        (&raw mut (*this).VoxImpatient).write(impatient);
        (&raw mut (*this).VoxSuspend).write(suspend);
        (&raw mut (*this).RechargeTime).write(recharge);
    }
    pub unsafe fn Is_Ready(this: *const Self) -> bool {
        return (((*this).IsReady) != 0);
    }
    pub unsafe fn Is_Present(this: *const Self) -> bool {
        return (((*this).IsPresent) != 0);
    }
    pub unsafe fn Is_One_Time(this: *const Self) -> bool {
        return (((*this).IsOneTime != 0) && ((*this).IsPresent != 0));
    }
    pub unsafe fn Is_Powered(this: *const Self) -> bool {
        return (((*this).IsPowered) != 0);
    }
    pub unsafe fn Get_Recharge_Time(this: *const Self) -> i32 {
        return ((*this).RechargeTime);
    }
}
impl DefaultConstructibleUnsafe for SuperClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsPowered).write(0_u32);
        (&raw mut (*this).IsPresent).write(0_u32);
        (&raw mut (*this).IsOneTime).write(0_u32);
        (&raw mut (*this).IsReady).write(0_u32);
        {
            let mut __tmp_1: NoInitClass = <NoInitClass>::default();
            CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Control, &mut __tmp_1)
        };
        (&raw mut (*this).OldStage).write(0_i32);
        (&raw mut (*this).VoxRecharge).write((0 as libc::c_char));
        (&raw mut (*this).VoxCharging).write((0 as libc::c_char));
        (&raw mut (*this).VoxImpatient).write((0 as libc::c_char));
        (&raw mut (*this).VoxSuspend).write((0 as libc::c_char));
        (&raw mut (*this).RechargeTime).write(0_i32);
    }
}
impl Default for SuperClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SuperClass = <SuperClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl SuperClass {}
impl SuperClass {
    pub unsafe fn Suspend(this: *mut Self, mut on: bool) -> bool {
        if ((((*this).IsPresent != 0) && (!((*this).IsReady != 0))) && (!((*this).IsOneTime != 0)))
            && ((on as i32)
                == ((unsafe {
                    CDTimerClass_FrameTimerClass_::Is_Active(&raw const (*this).Control)
                }) as i32))
        {
            if !(on) {
                (unsafe { CDTimerClass_FrameTimerClass_::Start(&raw mut (*this).Control) });
            } else {
                (unsafe { CDTimerClass_FrameTimerClass_::Stop(&raw mut (*this).Control) });
            }
            return (true);
        }
        return (false);
    }
}
impl SuperClass {
    pub unsafe fn Enable(
        this: *mut Self,
        mut onetime: bool,
        mut player: bool,
        mut quiet: bool,
    ) -> bool {
        if !((*this).IsPresent != 0) {
            (*this).IsPresent = (true as u32);
            (*this).IsOneTime = (onetime as u32);
            let mut retval: bool = (unsafe { SuperClass::Recharge(this, (player) && (!(quiet))) });
            if quiet {
                (unsafe { SuperClass::Suspend(this, true) });
            }
            return (retval);
        }
        return (false);
    }
}
impl SuperClass {
    pub unsafe fn Remove(this: *mut Self, mut forced: bool) -> bool {
        if ((*this).IsPresent != 0) && ((!((*this).IsOneTime != 0)) || (forced)) {
            (*this).IsReady = (false as u32);
            (*this).IsPresent = (false as u32);
            return (true);
        }
        return (false);
    }
}
impl SuperClass {
    unsafe fn Recharge(this: *mut Self, mut player: bool) -> bool {
        if ((*this).IsPresent != 0) && (!((*this).IsReady != 0)) {
            (*this).OldStage = -1_i32;
            (unsafe { CDTimerClass_FrameTimerClass_::Start(&raw mut (*this).Control) });
            (*this).Control = {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    <CDTimerClass_FrameTimerClass_>::zero_init();
                CDTimerClass_FrameTimerClass_::construct_1(
                    &raw mut __v,
                    ((*this).RechargeTime as u32),
                );
                __v
            };
            if player {
                (unsafe { Speak_5((*this).VoxCharging) });
            }
            return (true);
        }
        return (false);
    }
}
impl SuperClass {
    pub unsafe fn Discharged(this: *mut Self, mut player: bool) -> bool {
        if ((unsafe { CDTimerClass_FrameTimerClass_::Is_Active(&raw const (*this).Control) })
            && ((*this).IsPresent != 0))
            && ((*this).IsReady != 0)
        {
            (*this).IsReady = (false as u32);
            if ((*this).IsOneTime != 0) {
                (*this).IsOneTime = (false as u32);
                return (unsafe { SuperClass::Remove(this, false) });
            } else {
                (unsafe { SuperClass::Recharge(this, player) });
            }
        }
        return (false);
    }
}
impl SuperClass {
    pub unsafe fn AI(this: *mut Self, mut player: bool) -> bool {
        if ((*this).IsPresent != 0) && (!((*this).IsReady != 0)) {
            if !(unsafe { CDTimerClass_FrameTimerClass_::Is_Active(&raw const (*this).Control) }) {
                if (((*this).OldStage) != (-1_i32)) {
                    (*this).OldStage = -1_i32;
                    return (true);
                }
            } else {
                if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Control) })
                    == (0_u32))
                {
                    (*this).IsReady = (true as u32);
                    if player {
                        (unsafe { Speak_5((*this).VoxRecharge) });
                    }
                    return (true);
                } else {
                    if ((unsafe { SuperClass::Anim_Stage((this).cast_const()) })
                        != ((*this).OldStage))
                    {
                        (*this).OldStage = (unsafe { SuperClass::Anim_Stage((this).cast_const()) });
                        return (true);
                    }
                }
            }
        }
        return (false);
    }
}
impl SuperClass {
    pub unsafe fn Anim_Stage(this: *const Self) -> i32 {
        if ((*this).IsPresent != 0) {
            if ((*this).IsReady != 0) {
                return ((anon_4_ANIMATION_STAGES) as i32);
            }
            let mut stage: i32 = (unsafe {
                let mut _rvalue: fixed = <fixed>::zero_init();
                fixed::construct_2(
                    &raw mut _rvalue,
                    ((((*this).RechargeTime as u32).wrapping_sub(
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::Value(&raw const (*this).Control)
                        }),
                    )) as i32),
                    (*this).RechargeTime,
                );
                operator_mul_2((anon_4_ANIMATION_STAGES as i32), &mut _rvalue)
            });
            stage = (unsafe { min_3(stage, ((anon_4_ANIMATION_STAGES as i32) - (1))) });
            return (stage);
        }
        return (0);
    }
}
impl SuperClass {
    pub unsafe fn Impatient_Click(this: *const Self) {
        if !(unsafe { CDTimerClass_FrameTimerClass_::Is_Active(&raw const (*this).Control) }) {
            (unsafe { Speak_5((*this).VoxSuspend) });
        } else {
            (unsafe { Speak_5((*this).VoxImpatient) });
        }
    }
}
impl SuperClass {
    pub unsafe fn Forced_Charge(this: *mut Self, mut player: bool) {
        if ((*this).IsPresent != 0) {
            (*this).IsReady = (true as u32);
            (unsafe { CDTimerClass_FrameTimerClass_::Start(&raw mut (*this).Control) });
            (*this).Control = {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    <CDTimerClass_FrameTimerClass_>::zero_init();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, 0_u32);
                __v
            };
            if player {
                (unsafe { Speak_5((*this).VoxRecharge) });
            }
        }
    }
}
pub static mut Frame_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Super_Last_Speak_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -128_i32 });
pub unsafe fn Speak_5(mut voice: VoxType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Super_Last_Speak_6)) = (voice as i32);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_1);
    std::cell::LazyCell::force(&*&raw const Frame_0);
    std::cell::LazyCell::force(&*&raw const Super_Last_Speak_6);
}
