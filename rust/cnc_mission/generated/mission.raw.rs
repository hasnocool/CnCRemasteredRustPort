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
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 2;
pub const RTTIType_RTTI_ANIM: RTTIType = 3;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;
pub const RTTIType_RTTI_BUILDING: RTTIType = 5;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BULLET: RTTIType = 7;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 8;
pub const RTTIType_RTTI_CELL: RTTIType = 9;
pub const RTTIType_RTTI_FACTORY: RTTIType = 10;
pub const RTTIType_RTTI_HOUSE: RTTIType = 11;
pub const RTTIType_RTTI_HOUSETYPE: RTTIType = 12;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 13;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 19;
pub const RTTIType_RTTI_TEAM: RTTIType = 20;
pub const RTTIType_RTTI_TEAMTYPE: RTTIType = 21;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 22;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 23;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 24;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 25;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 26;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 27;
pub const RTTIType_RTTI_UNIT: RTTIType = 28;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 29;
pub const RTTIType_RTTI_VESSEL: RTTIType = 30;
pub const RTTIType_RTTI_VESSELTYPE: RTTIType = 31;
pub const RTTIType_RTTI_COUNT: RTTIType = 32;
pub type MissionType = i8;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_QMOVE: MissionType = 3;
pub const MissionType_MISSION_RETREAT: MissionType = 4;
pub const MissionType_MISSION_GUARD: MissionType = 5;
pub const MissionType_MISSION_STICKY: MissionType = 6;
pub const MissionType_MISSION_ENTER: MissionType = 7;
pub const MissionType_MISSION_CAPTURE: MissionType = 8;
pub const MissionType_MISSION_HARVEST: MissionType = 9;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 10;
pub const MissionType_MISSION_RETURN: MissionType = 11;
pub const MissionType_MISSION_STOP: MissionType = 12;
pub const MissionType_MISSION_AMBUSH: MissionType = 13;
pub const MissionType_MISSION_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_HARMLESS: MissionType = 22;
pub const MissionType_MISSION_COUNT: MissionType = 23;
pub const MissionType_MISSION_FIRST: MissionType = 0;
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
#[cpp_into(u32, to_u32)]
pub struct CDTimerClass_FrameTimerClass_ {
    pub Timer: FrameTimerClass,
    pub Started: u32,
    pub DelayTime: u32,
    pub WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).Started).write(0_u32);
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
        (*this).Started = (((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) })
            - (0 as i32)) as u32);
    }
    pub unsafe fn construct_2(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).Started).write(0_u32);
        (&raw mut (*this).DelayTime).write(0_u32);
        (&raw mut (*this).WasStarted).write(false);
        (*this).Started = 0_u32;
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                (((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) })
                    - ((*this).Started as i32)) as u32);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            } else {
                return ((0) as u32);
            }
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(this) });
    }
}
impl DestructibleUnsafe for CDTimerClass_FrameTimerClass_ {
    unsafe fn destroy(this: *mut Self) {}
}
static mut PRECISION_1: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_2(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return (unsafe { fixed::operator_mul(&raw const (*rvalue), lvalue) });
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
#[cpp_from(u32, construct_2, value)]
#[cpp_from(*const libc::c_char , construct_3, value)]
pub struct fixed {
    pub Raw: u32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = ((value as u32) << (16));
    }
    pub unsafe fn construct_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = ((value) << (16));
    }
    pub unsafe fn construct_3(this: *mut Self, mut ascii: *const libc::c_char) {
        (&raw mut (*this).Raw).write(0_u32);
        if (ascii).is_null() {
            (*this).Raw = 0_u32;
            return;
        }
        let mut wholepart: *const libc::c_char = ascii;
        'loop_: while ((unsafe { isspace_3((((*ascii) as u8) as i32)) }) != 0) {
            ascii.postfix_inc();
        }
        let mut tptr: *const libc::c_char = ascii;
        'loop_: while ((unsafe { isdigit_4((((*tptr) as u8) as i32)) }) != 0) {
            tptr.postfix_inc();
        }
        if (((*tptr) as i32) == (('%' as libc::c_char) as i32)) {
            (*this).Raw = (((((unsafe { atoi_5(ascii) }) as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64),
            ))
            .wrapping_div((100_u64 as u64))) as u32);
        } else {
            let mut whole: u32 = 0_u32;
            if (!(wholepart).is_null()) && (((*wholepart) as i32) != (('.' as libc::c_char) as i32))
            {
                whole = ((unsafe { atoi_5(wholepart) }) as u32);
            }
            let mut fraction: u32 = 0_u32;
            let mut fracpart: *const libc::c_char =
                (libc::strchr(ascii, (('.' as libc::c_char) as i32)) as *const libc::c_char);
            if !(fracpart).is_null() {
                fracpart.postfix_inc();
            }
            if !(fracpart).is_null() {
                let mut frac: u32 = ((unsafe { atoi_5(fracpart) }) as u32);
                let mut base: u32 = 1_u32;
                let mut fptr: *const libc::c_char = fracpart;
                'loop_: while ((unsafe { isdigit_4((((*fptr) as u8) as i32)) }) != 0) {
                    fptr.postfix_inc();
                    base = (base).wrapping_mul((10_u32 as u32));
                }
                fraction = ((((frac as u64).wrapping_mul(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64),
                ))
                .wrapping_div((base as u64))) as u32);
            }
            (*this).Raw = ((((whole) & (65535_u32)) << (16)) | ((fraction) & (65535_u32)));
        }
    }
    pub unsafe fn operator_eq_9(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Raw)
            == ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)))));
    }
    pub unsafe fn operator_ne_10(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Raw)
            != ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)))));
    }
    pub unsafe fn operator_mul(this: *const Self, mut rvalue: i32) -> i32 {
        object_unsafe!(result, fixed, &(*this));
        result.Raw = (result.Raw).wrapping_mul((rvalue as u32));
        return ((((result.Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64)))
            as i32);
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Raw).write(0_u32);
    }
}
impl CopyConstructibleUnsafe for fixed {
    unsafe fn copy_constructor(this: *mut Self, rvalue: *const fixed) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = (*rvalue).Raw;
    }
}
impl CopyAssignableUnsafe for fixed {
    unsafe fn copy_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (*rvalue).Raw;
        return &mut (*this);
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ObjectClass {
    pub RTTI: RTTIType,
    pub Height: i32,
    pub Strength: i16,
    pub AICalls: i32,
}
impl ObjectClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).AICalls).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).AICalls).write(0_i32);
        (*this).RTTI = RTTIType_RTTI_NONE;
        (*this).Height = 0;
        (*this).Strength = 0_i16;
        (*this).AICalls = 0;
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
    pub unsafe fn AI(this: *mut Self) {
        (*this).AICalls.postfix_inc();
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
pub struct CCINIClass {}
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
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct MissionClass {
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    Timer: CDTimerClass_FrameTimerClass_,
}
impl MissionClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write(0);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u32);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Mission).write(0_i8);
        (&raw mut (*this).SuspendedMission).write(0_i8);
        (&raw mut (*this).MissionQueue).write(0_i8);
        (&raw mut (*this).Status).write(0_i32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Timer, x);
    }
    pub unsafe fn Shorten_Mission_Timer(this: *mut Self) {
        (unsafe {
            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                <CDTimerClass_FrameTimerClass_>::zero_init();
            CDTimerClass_FrameTimerClass_::construct_1(&raw mut _arg0, 0_u32);
            assign_unsafe!((*this).Timer = _arg0)
        });
    }
}
impl DestructibleUnsafe for MissionClass {
    unsafe fn destroy(this: *mut Self) {
        DestructibleUnsafe::destroy(&raw mut (*this).Timer);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct MissionControlClass {
    pub Mission: MissionType,
    pub IsNoThreat: u32,
    pub IsZombie: u32,
    pub IsRecruitable: u32,
    pub IsParalyzed: u32,
    pub IsRetaliate: u32,
    pub IsScatter: u32,
    pub Rate: fixed,
    pub AARate: fixed,
}
impl MissionControlClass {
    pub unsafe fn Normal_Delay(this: *const Self) -> i32 {
        return (unsafe { operator_mul_2(((15) * (60)), &(*this).Rate) });
    }
    pub unsafe fn AA_Delay(this: *const Self) -> i32 {
        return (unsafe { operator_mul_2(((15) * (60)), &(*this).AARate) });
    }
}
impl DefaultConstructibleUnsafe for MissionControlClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).IsNoThreat).write((false as u32));
        (&raw mut (*this).IsZombie).write((false as u32));
        (&raw mut (*this).IsRecruitable).write((true as u32));
        (&raw mut (*this).IsParalyzed).write((false as u32));
        (&raw mut (*this).IsRetaliate).write((true as u32));
        (&raw mut (*this).IsScatter).write((true as u32));
        fixed::construct_3(&raw mut (*this).Rate, c".016".as_ptr());
        fixed::construct_3(&raw mut (*this).AARate, c".016".as_ptr());
    }
}
impl Default for MissionControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MissionControlClass = <MissionControlClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl MissionClass {}
impl MissionClass {
    unsafe fn Mission_Sleep(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Ambush(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Attack(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Capture(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Guard(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Guard_Area(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Harvest(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Hunt(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Move(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Retreat(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Return(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Stop(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Unload(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Enter(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Construction(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Deconstruction(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Repair(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Missile(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Set_Mission(&mut self, mission: MissionType) {
        ();
        self.Mission = mission;
        self.MissionQueue = MissionType_MISSION_NONE;
    }
}
impl MissionClass {
    unsafe fn Get_Mission(&self) -> MissionType {
        ();
        return (if ((self.Mission as i32) == (MissionType_MISSION_NONE as i32)) {
            self.MissionQueue
        } else {
            self.Mission
        });
    }
}
impl MissionClass {
    unsafe fn AI(&mut self) {
        ();
        (unsafe { ObjectClass::AI((self as *mut MissionClass)) });
        if (((((unsafe { ObjectClass::What_Am_I((self as *mut MissionClass)) }) as i32)
            == (RTTIType_RTTI_INFANTRY as i32))
            || (((unsafe { ObjectClass::What_Am_I((self as *mut MissionClass)) }) as i32)
                == (RTTIType_RTTI_UNIT as i32)))
            || (((unsafe { ObjectClass::What_Am_I((self as *mut MissionClass)) }) as i32)
                == (RTTIType_RTTI_VESSEL as i32)))
            && ((self.Height) > (0))
        {
            return;
        };
        if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const self.Timer) }) == (0_u32))
            && ((self.Strength as i32) > (0))
        {
            'switch: {
                match { (self.Mission as i32) } {
                    __v if __v == (MissionType_MISSION_HARMLESS as i32)
                        || __v == (MissionType_MISSION_SLEEP as i32) =>
                    {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Sleep() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_STICKY as i32)
                        || __v == (MissionType_MISSION_GUARD as i32) =>
                    {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Guard() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_ENTER as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Enter() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_CONSTRUCTION as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Construction() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_DECONSTRUCTION as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Deconstruction() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_CAPTURE as i32)
                        || __v == (MissionType_MISSION_SABOTAGE as i32) =>
                    {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Capture() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_QMOVE as i32)
                        || __v == (MissionType_MISSION_MOVE as i32) =>
                    {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Move() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_ATTACK as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Attack() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_RETREAT as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Retreat() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_HARVEST as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Harvest() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_GUARD_AREA as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Guard_Area() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_RETURN as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Return() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_STOP as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Stop() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_AMBUSH as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Ambush() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_HUNT as i32)
                        || __v == (MissionType_MISSION_RESCUE as i32) =>
                    {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Hunt() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_UNLOAD as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Unload() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_REPAIR as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Repair() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_MISSILE as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Missile() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Sleep() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                }
            };
        };
    }
}
impl MissionClass {
    unsafe fn Commence(&mut self) -> bool {
        ();
        if ((self.MissionQueue as i32) != (MissionType_MISSION_NONE as i32)) {
            self.Mission = self.MissionQueue;
            self.MissionQueue = MissionType_MISSION_NONE;
            (unsafe {
                let mut _arg0: CDTimerClass_FrameTimerClass_ =
                    <CDTimerClass_FrameTimerClass_>::zero_init();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut _arg0, 0_u32);
                assign_unsafe!(self.Timer = _arg0)
            });
            self.Status = 0;
            return (true);
        }
        return (false);
    }
}
impl MissionClass {
    unsafe fn Assign_Mission(&mut self, order: MissionType) {
        ();
        if ((order as i32) == (MissionType_MISSION_QMOVE as i32)) {
            order = MissionType_MISSION_MOVE;
        }
        if ((order as i32) != (MissionType_MISSION_NONE as i32))
            && ((self.Mission as i32) != (order as i32))
        {
            self.MissionQueue = order;
        }
    }
}
impl MissionClass {
    pub unsafe fn Mission_From_Name(mut name: *const libc::c_char) -> MissionType {
        let mut order: MissionType = 0_i8;
        if !(name).is_null() {
            order = MissionType_MISSION_FIRST;
            'loop_: while ((order as i32) < (MissionType_MISSION_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_8(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Missions_6))
                                [(order) as usize],
                            name,
                        )
                    }) == (0))
                    {
                        return (order);
                    }
                }
                order = (((order as i32) + (1)) as MissionType);
            }
        }
        return (MissionType_MISSION_NONE);
    }
}
impl MissionClass {
    pub unsafe fn Mission_Name(mut mission: MissionType) -> *const libc::c_char {
        if ((mission as i32) != (MissionType_MISSION_NONE as i32)) {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Missions_6))
                [(mission) as usize]);
        }
        return (c"None").as_ptr();
    }
}
impl MissionClass {
    unsafe fn Override_Mission(&mut self, mission: MissionType, _a1: i32, _a2: i32) {
        ();
        if ((self.MissionQueue as i32) != (MissionType_MISSION_NONE as i32)) {
            self.SuspendedMission = self.MissionQueue;
        } else {
            self.SuspendedMission = self.Mission;
        }
        (unsafe { self.Assign_Mission(mission) });
    }
}
impl MissionClass {
    unsafe fn Restore_Mission(&mut self) -> bool {
        ();
        if ((self.SuspendedMission as i32) != (MissionType_MISSION_NONE as i32)) {
            (unsafe {
                let _order: MissionType = self.SuspendedMission;
                self.Assign_Mission(_order)
            });
            self.SuspendedMission = MissionType_MISSION_NONE;
            return (true);
        }
        return (false);
    }
}
impl MissionClass {
    pub unsafe fn Is_Recruitable_Mission(mut mission: MissionType) -> bool {
        if ((mission as i32) == (MissionType_MISSION_NONE as i32)) {
            return (true);
        }
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_7))
            [(mission) as usize]
            .IsRecruitable)
            != 0);
    }
}
impl MissionControlClass {
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        if (((*this).Mission as i32) == (MissionType_MISSION_NONE as i32)) {
            return (c"<none>").as_ptr();
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Missions_6))
            [((*this).Mission) as usize]);
    }
}
impl MissionControlClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present(
                &raw const (*ini),
                (unsafe { MissionControlClass::Name((this).cast_const()) }),
                std::ptr::null(),
            )
        }) {
            (*this).IsNoThreat = ((unsafe {
                let _section: *const libc::c_char =
                    (unsafe { MissionControlClass::Name((this).cast_const()) });
                let _defvalue: bool = ((*this).IsNoThreat != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"NoThreat".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsZombie = ((unsafe {
                let _section: *const libc::c_char =
                    (unsafe { MissionControlClass::Name((this).cast_const()) });
                let _defvalue: bool = ((*this).IsZombie != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Zombie".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsRecruitable = ((unsafe {
                let _section: *const libc::c_char =
                    (unsafe { MissionControlClass::Name((this).cast_const()) });
                let _defvalue: bool = ((*this).IsRecruitable != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"Recruitable".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            (*this).IsParalyzed = ((unsafe {
                let _section: *const libc::c_char =
                    (unsafe { MissionControlClass::Name((this).cast_const()) });
                let _defvalue: bool = ((*this).IsParalyzed != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"Paralyzed".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            (*this).IsRetaliate = ((unsafe {
                let _section: *const libc::c_char =
                    (unsafe { MissionControlClass::Name((this).cast_const()) });
                let _defvalue: bool = ((*this).IsRetaliate != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"Retaliate".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            (*this).IsScatter = ((unsafe {
                let _section: *const libc::c_char =
                    (unsafe { MissionControlClass::Name((this).cast_const()) });
                let _defvalue: bool = ((*this).IsScatter != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Scatter".as_ptr(), _defvalue)
            }) as u32);
            (unsafe {
                let mut _rvalue: fixed = <fixed>::zero_init();
                (unsafe {
                    let _section: *const libc::c_char =
                        (unsafe { MissionControlClass::Name((this).cast_const()) });
                    let mut _defvalue: fixed = <fixed>::zero_init();
                    ConstructFromUnsafe::construct_from(&raw mut _defvalue, &(*this).Rate);
                    CCINIClass::Get_Fixed(
                        &raw const (*ini),
                        &raw mut _rvalue,
                        _section,
                        c"Rate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).Rate = _rvalue)
            });
            (unsafe {
                let mut _rvalue: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _defvalue: fixed = {
                        let mut __v: fixed = <fixed>::zero_init();
                        fixed::construct_1(&raw mut __v, 0);
                        __v
                    };
                    CCINIClass::Get_Fixed(
                        &raw const (*ini),
                        &raw mut _rvalue,
                        (unsafe { MissionControlClass::Name((this).cast_const()) }),
                        c"AARate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                assign_unsafe!((*this).AARate = _rvalue)
            });
            if (unsafe { fixed::operator_eq_9(&raw const (*this).AARate, 0) }) {
                (unsafe {
                    let _rvalue: *const fixed = &(*this).Rate;
                    assign_unsafe!((*this).AARate = *_rvalue)
                });
            }
            return (true);
        }
        return (false);
    }
}
impl WeaklyEqualityComparableWithUnsafe for fixed {
    unsafe fn equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Raw) == ((*rvalue).Raw));
    }
    unsafe fn not_equal(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Raw) != ((*rvalue).Raw));
    }
}
unsafe impl ObjectClass for MissionClass {
    unsafe fn Get_Mission(&self) -> MissionType {
        ();
        return (if ((self.Mission as i32) == (MissionType_MISSION_NONE as i32)) {
            self.MissionQueue
        } else {
            self.Mission
        });
    }
    unsafe fn Assign_Mission(&mut self, order: MissionType) {
        ();
        if ((order as i32) == (MissionType_MISSION_QMOVE as i32)) {
            order = MissionType_MISSION_MOVE;
        }
        if ((order as i32) != (MissionType_MISSION_NONE as i32))
            && ((self.Mission as i32) != (order as i32))
        {
            self.MissionQueue = order;
        }
    }
    unsafe fn Commence(&mut self) -> bool {
        ();
        if ((self.MissionQueue as i32) != (MissionType_MISSION_NONE as i32)) {
            self.Mission = self.MissionQueue;
            self.MissionQueue = MissionType_MISSION_NONE;
            (unsafe {
                let mut _arg0: CDTimerClass_FrameTimerClass_ =
                    <CDTimerClass_FrameTimerClass_>::zero_init();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut _arg0, 0_u32);
                assign_unsafe!(self.Timer = _arg0)
            });
            self.Status = 0;
            return (true);
        }
        return (false);
    }
    unsafe fn AI(&mut self) {
        ();
        (unsafe { ObjectClass::AI((self as *mut MissionClass)) });
        if (((((unsafe { ObjectClass::What_Am_I((self as *mut MissionClass)) }) as i32)
            == (RTTIType_RTTI_INFANTRY as i32))
            || (((unsafe { ObjectClass::What_Am_I((self as *mut MissionClass)) }) as i32)
                == (RTTIType_RTTI_UNIT as i32)))
            || (((unsafe { ObjectClass::What_Am_I((self as *mut MissionClass)) }) as i32)
                == (RTTIType_RTTI_VESSEL as i32)))
            && ((self.Height) > (0))
        {
            return;
        };
        if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const self.Timer) }) == (0_u32))
            && ((self.Strength as i32) > (0))
        {
            'switch: {
                match { (self.Mission as i32) } {
                    __v if __v == (MissionType_MISSION_HARMLESS as i32)
                        || __v == (MissionType_MISSION_SLEEP as i32) =>
                    {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Sleep() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_STICKY as i32)
                        || __v == (MissionType_MISSION_GUARD as i32) =>
                    {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Guard() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_ENTER as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Enter() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_CONSTRUCTION as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Construction() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_DECONSTRUCTION as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Deconstruction() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_CAPTURE as i32)
                        || __v == (MissionType_MISSION_SABOTAGE as i32) =>
                    {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Capture() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_QMOVE as i32)
                        || __v == (MissionType_MISSION_MOVE as i32) =>
                    {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Move() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_ATTACK as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Attack() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_RETREAT as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Retreat() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_HARVEST as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Harvest() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_GUARD_AREA as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Guard_Area() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_RETURN as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Return() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_STOP as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Stop() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_AMBUSH as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Ambush() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_HUNT as i32)
                        || __v == (MissionType_MISSION_RESCUE as i32) =>
                    {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Hunt() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_UNLOAD as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Unload() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_REPAIR as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Repair() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_MISSILE as i32) => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Missile() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            let mut _arg0: CDTimerClass_FrameTimerClass_ =
                                <CDTimerClass_FrameTimerClass_>::zero_init();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut _arg0,
                                ((unsafe { self.Mission_Sleep() }) as u32),
                            );
                            assign_unsafe!(self.Timer = _arg0)
                        });
                        break 'switch;
                    }
                }
            };
        };
    }
    unsafe fn Mission_Sleep(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Ambush(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Attack(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Capture(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Guard(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Guard_Area(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Harvest(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Hunt(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Move(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Retreat(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Return(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Stop(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Unload(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Enter(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Construction(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Deconstruction(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Repair(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Missile(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Set_Mission(&mut self, mission: MissionType) {
        ();
        self.Mission = mission;
        self.MissionQueue = MissionType_MISSION_NONE;
    }
    unsafe fn Override_Mission(&mut self, mission: MissionType, _a1: i32, _a2: i32) {
        ();
        if ((self.MissionQueue as i32) != (MissionType_MISSION_NONE as i32)) {
            self.SuspendedMission = self.MissionQueue;
        } else {
            self.SuspendedMission = self.Mission;
        }
        (unsafe { self.Assign_Mission(mission) });
    }
    unsafe fn Restore_Mission(&mut self) -> bool {
        ();
        if ((self.SuspendedMission as i32) != (MissionType_MISSION_NONE as i32)) {
            (unsafe {
                let _order: MissionType = self.SuspendedMission;
                self.Assign_Mission(_order)
            });
            self.SuspendedMission = MissionType_MISSION_NONE;
            return (true);
        }
        return (false);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_1);
}
