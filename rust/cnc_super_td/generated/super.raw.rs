extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type VoxType = libc::c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_ACCOMPLISHED: VoxType = 0;
pub const VoxType_VOX_FAIL: VoxType = 1;
pub const VoxType_VOX_NO_FACTORY: VoxType = 2;
pub const VoxType_VOX_CONSTRUCTION: VoxType = 3;
pub const VoxType_VOX_UNIT_READY: VoxType = 4;
pub const VoxType_VOX_NEW_CONSTRUCT: VoxType = 5;
pub const VoxType_VOX_DEPLOY: VoxType = 6;
pub const VoxType_VOX_DEAD_GDI: VoxType = 7;
pub const VoxType_VOX_DEAD_NOD: VoxType = 8;
pub const VoxType_VOX_DEAD_CIV: VoxType = 9;
pub const VoxType_VOX_NO_CASH: VoxType = 10;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 11;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 12;
pub const VoxType_VOX_CANCELED: VoxType = 13;
pub const VoxType_VOX_BUILDING: VoxType = 14;
pub const VoxType_VOX_LOW_POWER: VoxType = 15;
pub const VoxType_VOX_NO_POWER: VoxType = 16;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 17;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 18;
pub const VoxType_VOX_INCOMING_MISSILE: VoxType = 19;
pub const VoxType_VOX_ENEMY_PLANES: VoxType = 20;
pub const VoxType_VOX_INCOMING_NUKE: VoxType = 21;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 22;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 23;
pub const VoxType_VOX_NOD_CAPTURED: VoxType = 24;
pub const VoxType_VOX_GDI_CAPTURED: VoxType = 25;
pub const VoxType_VOX_ION_CHARGING: VoxType = 26;
pub const VoxType_VOX_ION_READY: VoxType = 27;
pub const VoxType_VOX_NUKE_AVAILABLE: VoxType = 28;
pub const VoxType_VOX_NUKE_LAUNCHED: VoxType = 29;
pub const VoxType_VOX_UNIT_LOST: VoxType = 30;
pub const VoxType_VOX_STRUCTURE_LOST: VoxType = 31;
pub const VoxType_VOX_NEED_HARVESTER: VoxType = 32;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 33;
pub const VoxType_VOX_AIRSTRIKE_READY: VoxType = 34;
pub const VoxType_VOX_NOT_READY: VoxType = 35;
pub const VoxType_VOX_TRANSPORT_SIGHTED: VoxType = 36;
pub const VoxType_VOX_TRANSPORT_LOADED: VoxType = 37;
pub const VoxType_VOX_PREPARE: VoxType = 38;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 39;
pub const VoxType_VOX_SUSPENDED: VoxType = 40;
pub const VoxType_VOX_REPAIRING: VoxType = 41;
pub const VoxType_VOX_ENEMY_STRUCTURE: VoxType = 42;
pub const VoxType_VOX_GDI_STRUCTURE: VoxType = 43;
pub const VoxType_VOX_NOD_STRUCTURE: VoxType = 44;
pub const VoxType_VOX_ENEMY_UNIT: VoxType = 45;
pub const VoxType_VOX_COUNT: VoxType = 46;
pub const VoxType_VOX_FIRST: VoxType = 0;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct, value)]
#[cpp_into(i32, to_i32)]
pub struct TCountDownTimerClass {
    Started: i32,
    DelayTime: i32,
}
impl TCountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut set: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).DelayTime).write(0_i32);
        (unsafe { TCountDownTimerClass::Set(this, set) });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { TCountDownTimerClass::Time(this) });
    }
    pub unsafe fn Set(this: *mut Self, mut set: i32) {
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
        (*this).DelayTime = set;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Started = -1_i32;
        (*this).DelayTime = 0;
    }
    pub unsafe fn Get_Start(this: *const Self) -> i32 {
        return ((*this).Started);
    }
    pub unsafe fn Get_Delay(this: *const Self) -> i32 {
        return ((*this).DelayTime);
    }
    pub unsafe fn Active(this: *const Self) -> bool {
        return (((*this).Started) != (-1_i32));
    }
    pub unsafe fn Expired(this: *const Self) -> i32 {
        return (((unsafe { TCountDownTimerClass::Time(this) }) == (0)) as i32);
    }
    pub unsafe fn Time(this: *const Self) -> i32 {
        let mut remain: i32 = (((*this).DelayTime)
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0)) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return (remain);
    }
    pub unsafe fn operator_assign_11(this: *mut Self, mut set: i32) -> *mut TCountDownTimerClass {
        (unsafe { TCountDownTimerClass::Set(this, set) });
        return &mut (*this);
    }
}
impl DestructibleUnsafe for TCountDownTimerClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for TCountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TCountDownTimerClass::construct(this, 0);
        }
    }
}
pub unsafe fn Fixed_To_Cardinal_1(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
pub unsafe fn Cardinal_To_Fixed_2(mut base: u32, mut cardinal: u32) -> u32 {
    let mut value: u32 = (cardinal as u32);
    if ((base) == (0_u32)) {
        return (value as u32);
    }
    value <<= 8;
    return (((value).wrapping_div((base as u32))) as u32);
}
pub type anon_3 = u32;
pub const anon_3_ANIMATION_STAGES: anon_3 = 102;
#[repr(C)]
#[derive(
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
#[memberwise(move_assign, copy_assign)]
pub struct SuperClass {
    IsPresent: u32,
    IsOneTime: u32,
    IsReady: u32,
    IsSuspended: u32,
    #[destroy]
    Control: TCountDownTimerClass,
    OldStage: i32,
    SuspendTime: i32,
    VoxRecharge: VoxType,
    VoxCharging: VoxType,
    VoxImpatient: VoxType,
    VoxSuspend: VoxType,
    RechargeTime: i32,
}
impl SuperClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut recharge: i32,
        mut ready: VoxType,
        mut charging: VoxType,
        mut impatient: VoxType,
        mut suspend: VoxType,
    ) {
        (&raw mut (*this).IsPresent).write(0_u32);
        (&raw mut (*this).IsOneTime).write(0_u32);
        (&raw mut (*this).IsReady).write(0_u32);
        (&raw mut (*this).IsSuspended).write(0_u32);
        TCountDownTimerClass::construct(&raw mut (*this).Control, 0);
        (&raw mut (*this).OldStage).write(0_i32);
        (&raw mut (*this).SuspendTime).write(0_i32);
        (&raw mut (*this).VoxRecharge).write((0 as libc::c_char));
        (&raw mut (*this).VoxCharging).write((0 as libc::c_char));
        (&raw mut (*this).VoxImpatient).write((0 as libc::c_char));
        (&raw mut (*this).VoxSuspend).write((0 as libc::c_char));
        (&raw mut (*this).RechargeTime).write(0_i32);
        (*this).IsPresent = (false as u32);
        (*this).IsOneTime = (false as u32);
        (*this).IsReady = (false as u32);
        (*this).IsSuspended = (false as u32);
        (*this).OldStage = -1_i32;
        (unsafe { TCountDownTimerClass::operator_assign_11(&raw mut (*this).Control, 0) });
        (*this).RechargeTime = recharge;
        (*this).SuspendTime = 0;
        (*this).VoxRecharge = ready;
        (*this).VoxCharging = charging;
        (*this).VoxImpatient = impatient;
        (*this).VoxSuspend = suspend;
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
    pub unsafe fn Get_Recharge_Time(this: *const Self) -> i32 {
        return ((*this).RechargeTime);
    }
}
impl DefaultConstructibleUnsafe for SuperClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            SuperClass::construct(
                this,
                0,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
                VoxType_VOX_NONE,
            );
        }
    }
}
impl SuperClass {}
impl SuperClass {
    pub unsafe fn Suspend(this: *mut Self, mut on: bool) -> bool {
        if (((*this).IsPresent != 0) && (!((*this).IsReady != 0))) && (!((*this).IsOneTime != 0)) {
            if ((on as i32) != ((*this).IsSuspended as i32)) {
                if on {
                    (*this).SuspendTime =
                        (unsafe { TCountDownTimerClass::to_i32(&raw const (*this).Control) });
                } else {
                    (unsafe {
                        let _set: i32 = (*this).SuspendTime;
                        TCountDownTimerClass::operator_assign_11(&raw mut (*this).Control, _set)
                    });
                }
                (*this).IsSuspended = (on as u32);
                return (true);
            }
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
            (*this).IsSuspended = (false as u32);
            (*this).OldStage = -1_i32;
            (unsafe {
                let _set: i32 = (*this).RechargeTime;
                TCountDownTimerClass::operator_assign_11(&raw mut (*this).Control, _set)
            });
            if (player) && (((*this).VoxCharging as i32) != (VoxType_VOX_NONE as i32)) {
                (unsafe { Speak_4((*this).VoxCharging) });
            }
            return (true);
        }
        return (false);
    }
}
impl SuperClass {
    pub unsafe fn Discharged(this: *mut Self, mut player: bool) -> bool {
        if ((!((*this).IsSuspended != 0)) && ((*this).IsPresent != 0)) && ((*this).IsReady != 0) {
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
            if ((*this).IsSuspended != 0) {
                if (((*this).OldStage) != (-1_i32)) {
                    (*this).OldStage = -1_i32;
                    return (true);
                }
            } else {
                if ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).Control) }) != 0) {
                    (*this).IsReady = (true as u32);
                    if (player) && (((*this).VoxRecharge as i32) != (VoxType_VOX_NONE as i32)) {
                        (unsafe { Speak_4((*this).VoxRecharge) });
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
                return ((anon_3_ANIMATION_STAGES) as i32);
            }
            let mut time: i32 = (unsafe { TCountDownTimerClass::Time(&raw const (*this).Control) });
            if ((*this).IsSuspended != 0) {
                time = (*this).SuspendTime;
            }
            return ((unsafe {
                Fixed_To_Cardinal_1(
                    (anon_3_ANIMATION_STAGES as u32),
                    (unsafe {
                        let _base: u32 = ((*this).RechargeTime as u32);
                        let _cardinal: u32 = ((((*this).RechargeTime) - (time)) as u32);
                        Cardinal_To_Fixed_2(_base, _cardinal)
                    }),
                )
            }) as i32);
        }
        return (0);
    }
}
impl SuperClass {
    pub unsafe fn Impatient_Click(this: *const Self) {
        if ((*this).IsSuspended != 0) {
            if (((*this).VoxSuspend as i32) != (VoxType_VOX_NONE as i32)) {
                (unsafe { Speak_4((*this).VoxSuspend) });
            }
        } else {
            if (((*this).VoxImpatient as i32) != (VoxType_VOX_NONE as i32)) {
                (unsafe { Speak_4((*this).VoxImpatient) });
            }
        }
    }
}
impl SuperClass {
    pub unsafe fn Forced_Charge(this: *mut Self, mut player: bool) {
        if ((*this).IsPresent != 0) {
            (*this).IsReady = (true as u32);
            (*this).IsSuspended = (false as u32);
            if (player) && (((*this).VoxRecharge as i32) != (VoxType_VOX_NONE as i32)) {
                (unsafe { Speak_4((*this).VoxRecharge) });
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
