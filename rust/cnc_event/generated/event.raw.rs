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
pub struct anon_0 {
    pub Mantissa: u32,
    pub Exponent: u32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union TARGET_COMPOSITE {
    pub Target: i32,
    pub Sub: anon_0,
}
impl Default for TARGET_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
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
pub type MissionType = libc::c_char;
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
pub type MPHType = u8;
pub const MPHType_MPH_IMMOBILE: MPHType = 0;
pub const MPHType_MPH_VERY_SLOW: MPHType = 5;
pub const MPHType_MPH_KINDA_SLOW: MPHType = 6;
pub const MPHType_MPH_SLOW: MPHType = 8;
pub const MPHType_MPH_SLOW_ISH: MPHType = 10;
pub const MPHType_MPH_MEDIUM_SLOW: MPHType = 12;
pub const MPHType_MPH_MEDIUM: MPHType = 18;
pub const MPHType_MPH_MEDIUM_FAST: MPHType = 30;
pub const MPHType_MPH_MEDIUM_FASTER: MPHType = 35;
pub const MPHType_MPH_FAST: MPHType = 40;
pub const MPHType_MPH_ROCKET: MPHType = 60;
pub const MPHType_MPH_VERY_FAST: MPHType = 100;
pub const MPHType_MPH_LIGHT_SPEED: MPHType = 255;
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = 0;
pub const AnimType_ANIM_BEACON: AnimType = 1;
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = 0;
pub const SpeedType_SPEED_SLOW: SpeedType = 1;
pub const SpeedType_SPEED_FAST: SpeedType = 2;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct SpecialClass {
    pub IsShadowGrow: u32,
    pub IsSpeedBuild: u32,
    pub IsFromInstall: u32,
    pub IsCaptureTheFlag: u32,
    pub IsInert: u32,
    pub IsThreePoint: u32,
    pub IsTGrowth: u32,
    pub IsTSpread: u32,
    pub IsFromWChat: u32,
    pub UseMCVDeploy: u32,
    pub IsMCVDeploy: u32,
    pub IsEarlyWin: u32,
    pub ModernBalance: u32,
    pub SaveLoadPadding: [u8; 128],
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            SpecialClass {
                IsShadowGrow: 0_u32,
                IsSpeedBuild: 0_u32,
                IsFromInstall: 0_u32,
                IsCaptureTheFlag: 0_u32,
                IsInert: 0_u32,
                IsThreePoint: 0_u32,
                IsTGrowth: 0_u32,
                IsTSpread: 0_u32,
                IsFromWChat: 0_u32,
                UseMCVDeploy: 0_u32,
                IsMCVDeploy: 0_u32,
                IsEarlyWin: 0_u32,
                ModernBalance: 0_u32,
                SaveLoadPadding: [0_u8; 128],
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
pub struct xTargetClass {
    Target: TARGET_COMPOSITE,
}
impl xTargetClass {
    pub unsafe fn As_TARGET(this: *const Self) -> i32 {
        return ((*this).Target.Target);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        return ((*this).Target.Sub.Mantissa);
    }
    pub unsafe fn Invalidate(this: *mut Self) {
        (*this).Target.Sub.Exponent = (RTTIType_RTTI_NONE as u32);
        (*this).Target.Sub.Mantissa = (-1_i32 as u32);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (((*this).Target.Sub.Exponent as i32) != (RTTIType_RTTI_NONE as i32));
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_from(i16, construct_2, value)]
#[cpp_from(i32, construct_3, value)]
pub struct TargetClass {}
impl TargetClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {}
    pub unsafe fn construct_4(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (*this).Target.Sub.Exponent = (rtti as u32);
        (*this).Target.Sub.Mantissa = (id as u32);
    }
    pub unsafe fn construct_2(this: *mut Self, mut cell: i16) {
        (*this).Target.Sub.Exponent = (RTTIType_RTTI_CELL as u32);
        (*this).Target.Sub.Mantissa = (cell as u32);
    }
    pub unsafe fn construct_3(this: *mut Self, mut target: i32) {
        (*this).Target.Target = target;
    }
}
impl DefaultConstructibleUnsafe for TargetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (unsafe { xTargetClass::Invalidate(this) });
    }
}
impl Default for TargetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TargetClass = <TargetClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub ID: u32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(0_u32);
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type EventClass_EventType = u8;
pub const EventClass_EventType_EMPTY: EventClass_EventType = 0;
pub const EventClass_EventType_ALLY: EventClass_EventType = 1;
pub const EventClass_EventType_MEGAMISSION: EventClass_EventType = 2;
pub const EventClass_EventType_MEGAMISSION_F: EventClass_EventType = 3;
pub const EventClass_EventType_IDLE: EventClass_EventType = 4;
pub const EventClass_EventType_SCATTER: EventClass_EventType = 5;
pub const EventClass_EventType_DESTRUCT: EventClass_EventType = 6;
pub const EventClass_EventType_DEPLOY: EventClass_EventType = 7;
pub const EventClass_EventType_PLACE: EventClass_EventType = 8;
pub const EventClass_EventType_OPTIONS: EventClass_EventType = 9;
pub const EventClass_EventType_GAMESPEED: EventClass_EventType = 10;
pub const EventClass_EventType_PRODUCE: EventClass_EventType = 11;
pub const EventClass_EventType_SUSPEND: EventClass_EventType = 12;
pub const EventClass_EventType_ABANDON: EventClass_EventType = 13;
pub const EventClass_EventType_PRIMARY: EventClass_EventType = 14;
pub const EventClass_EventType_SPECIAL_PLACE: EventClass_EventType = 15;
pub const EventClass_EventType_EXIT: EventClass_EventType = 16;
pub const EventClass_EventType_ANIMATION: EventClass_EventType = 17;
pub const EventClass_EventType_REPAIR: EventClass_EventType = 18;
pub const EventClass_EventType_SELL: EventClass_EventType = 19;
pub const EventClass_EventType_SELLCELL: EventClass_EventType = 20;
pub const EventClass_EventType_SPECIAL: EventClass_EventType = 21;
pub const EventClass_EventType_FRAMESYNC: EventClass_EventType = 22;
pub const EventClass_EventType_MESSAGE: EventClass_EventType = 23;
pub const EventClass_EventType_RESPONSE_TIME: EventClass_EventType = 24;
pub const EventClass_EventType_FRAMEINFO: EventClass_EventType = 25;
pub const EventClass_EventType_SAVEGAME: EventClass_EventType = 26;
pub const EventClass_EventType_ARCHIVE: EventClass_EventType = 27;
pub const EventClass_EventType_ADDPLAYER: EventClass_EventType = 28;
pub const EventClass_EventType_TIMING: EventClass_EventType = 29;
pub const EventClass_EventType_PROCESS_TIME: EventClass_EventType = 30;
pub const EventClass_EventType_LAST_EVENT: EventClass_EventType = 31;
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
pub struct anon_6 {
    pub Data: SpecialClass,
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
pub struct anon_7 {
    pub Cell: i16,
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
pub struct anon_8 {
    pub Whom: xTargetClass,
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
pub struct anon_9 {
    pub What: AnimType,
    pub Owner: HousesType,
    pub Where: u32,
    pub Visible: i32,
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
pub struct anon_10 {
    pub Value: i32,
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
pub struct anon_11 {
    pub Whom: xTargetClass,
    pub Mission: MissionType,
    pub Target: xTargetClass,
    pub Destination: xTargetClass,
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
pub struct anon_12 {
    pub Whom: xTargetClass,
    pub Mission: MissionType,
    pub Target: xTargetClass,
    pub Destination: xTargetClass,
    pub Speed: SpeedType,
    pub MaxSpeed: MPHType,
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
pub struct anon_13 {
    pub Whom: xTargetClass,
    pub Mission: MissionType,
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
pub struct anon_14 {
    pub Whom: xTargetClass,
    pub Where: xTargetClass,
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
pub struct anon_15 {
    pub Whom: xTargetClass,
    pub Target: xTargetClass,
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
pub struct anon_16 {
    pub Type: RTTIType,
    pub ID: i32,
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
pub struct anon_17 {
    pub Type: RTTIType,
    pub Cell: i16,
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
pub struct anon_18 {
    pub ID: i32,
    pub Cell: i16,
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
pub struct anon_19 {
    pub CRC: u32,
    pub CommandCount: u16,
    pub Delay: u8,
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
pub struct anon_20 {
    pub Pointer: *mut ::libc::c_void,
    pub Size: u32,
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
pub struct anon_21 {
    pub DesiredFrameRate: u16,
    pub MaxAhead: u16,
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
pub struct anon_22 {
    pub AverageTicks: u16,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_5 {
    pub Options: anon_6,
    pub SellCell: anon_7,
    pub Target: anon_8,
    pub Anim: anon_9,
    pub General: anon_10,
    pub MegaMission: anon_11,
    pub MegaMission_F: anon_12,
    pub Mission: anon_13,
    pub NavCom: anon_14,
    pub TarCom: anon_15,
    pub Specific: anon_16,
    pub Place: anon_17,
    pub Special: anon_18,
    pub FrameInfo: anon_19,
    pub Variable: anon_20,
    pub Timing: anon_21,
    pub ProcessTime: anon_22,
}
impl Default for anon_5 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(SpecialClass, construct_1, value)]
#[cpp_from(EventClass_EventType, construct_2, value)]
pub struct EventClass {
    pub Type: EventClass_EventType,
    pub Frame: u32,
    pub ID: u32,
    pub IsExecuted: u32,
    pub Data: anon_5,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut data: SpecialClass) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = EventClass_EventType_SPECIAL;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
        (*this).Data.Options.Data = data;
    }
    pub unsafe fn construct_3(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut target: TargetClass,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
        (*this).Data.Target.Whom = target;
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: EventClass_EventType) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
    }
    pub unsafe fn construct_4(this: *mut Self, mut type_: EventClass_EventType, mut val: i32) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = type_;
        (*this).Data.General.Value = val;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
    }
    pub unsafe fn construct_5(this: *mut Self, mut type_: EventClass_EventType, mut cell: i16) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
        (*this).Data.SellCell.Cell = cell;
    }
    pub unsafe fn construct_6(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut src: TargetClass,
        mut dest: TargetClass,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
        (*this).Data.NavCom.Whom = src;
        (*this).Data.NavCom.Where = dest;
    }
    pub unsafe fn construct_7(
        this: *mut Self,
        mut src: TargetClass,
        mut mission: MissionType,
        mut target: TargetClass,
        mut destination: TargetClass,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = EventClass_EventType_MEGAMISSION;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
        (*this).Data.MegaMission.Whom = src;
        (*this).Data.MegaMission.Mission = mission;
        (*this).Data.MegaMission.Target = target;
        (*this).Data.MegaMission.Destination = destination;
    }
    pub unsafe fn construct_8(
        this: *mut Self,
        mut src: TargetClass,
        mut mission: MissionType,
        mut target: TargetClass,
        mut destination: TargetClass,
        mut speed: SpeedType,
        mut maxspeed: MPHType,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = EventClass_EventType_MEGAMISSION_F;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
        (*this).Data.MegaMission_F.Whom = src;
        (*this).Data.MegaMission_F.Mission = mission;
        (*this).Data.MegaMission_F.Target = target;
        (*this).Data.MegaMission_F.Destination = destination;
        (*this).Data.MegaMission_F.Speed = speed;
        (*this).Data.MegaMission_F.MaxSpeed = maxspeed;
    }
    pub unsafe fn construct_9(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut object: RTTIType,
        mut id: i32,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
        (*this).Data.Specific.Type = object;
        (*this).Data.Specific.ID = id;
    }
    pub unsafe fn construct_10(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut object: RTTIType,
        mut cell: i16,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
        (*this).Data.Place.Type = object;
        (*this).Data.Place.Cell = cell;
    }
    pub unsafe fn construct_11(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut id: i32,
        mut cell: i16,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
        (*this).Data.Special.ID = id;
        (*this).Data.Special.Cell = cell;
    }
    pub unsafe fn construct_12(
        this: *mut Self,
        mut anim: AnimType,
        mut owner: HousesType,
        mut coord: u32,
        mut visible: i32,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = EventClass_EventType_ANIMATION;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
        (*this).Data.Anim.What = anim;
        (*this).Data.Anim.Owner = owner;
        (*this).Data.Anim.Where = coord;
        (*this).Data.Anim.Visible = visible;
    }
    pub unsafe fn construct_13(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut ptr: *mut ::libc::c_void,
        mut size: u32,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2))).ID;
        (*this).Type = type_;
        (*this).Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_1)) as u32);
        (*this).Data.Variable.Pointer = ptr;
        (*this).Data.Variable.Size = size;
    }
    pub unsafe fn operator_eq(this: *mut Self, q: *mut EventClass) -> i32 {
        return ((({
            let sa = core::slice::from_raw_parts(
                (this as *const ::libc::c_void) as *const u8,
                ::std::mem::size_of::<EventClass>(),
            );
            let sb = core::slice::from_raw_parts(
                ((q) as *const ::libc::c_void) as *const u8,
                ::std::mem::size_of::<EventClass>(),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) == (0)) as i32);
    }
}
impl DefaultConstructibleUnsafe for EventClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsExecuted).write(0_u32);
        (&raw mut (*this).Data).write(<anon_5>::default());
        (*this).Type = EventClass_EventType_EMPTY;
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = <EventClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut EventLength_3: std::cell::LazyCell<[u8; 31]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8,
        (::std::mem::size_of::<anon_10>() as u8),
        (::std::mem::size_of::<anon_11>() as u8),
        (::std::mem::size_of::<anon_12>() as u8),
        (::std::mem::size_of::<anon_8>() as u8),
        (::std::mem::size_of::<anon_8>() as u8),
        0_u8,
        0_u8,
        (::std::mem::size_of::<anon_17>() as u8),
        0_u8,
        (::std::mem::size_of::<anon_10>() as u8),
        (::std::mem::size_of::<anon_16>() as u8),
        (::std::mem::size_of::<RTTIType>() as u8),
        (::std::mem::size_of::<RTTIType>() as u8),
        (::std::mem::size_of::<anon_8>() as u8),
        (::std::mem::size_of::<anon_18>() as u8),
        0_u8,
        (::std::mem::size_of::<anon_9>() as u8),
        (::std::mem::size_of::<anon_8>() as u8),
        (::std::mem::size_of::<anon_8>() as u8),
        (::std::mem::size_of::<anon_7>() as u8),
        (::std::mem::size_of::<anon_6>() as u8),
        0_u8,
        0_u8,
        (::std::mem::size_of::<u8>() as u8),
        (::std::mem::size_of::<anon_19>() as u8),
        0_u8,
        (::std::mem::size_of::<anon_14>() as u8),
        (::std::mem::size_of::<u32>() as u8),
        (::std::mem::size_of::<anon_21>() as u8),
        (::std::mem::size_of::<anon_22>() as u8),
    ]
});
pub static mut EventNames_4: std::cell::LazyCell<[*mut libc::c_char; 31]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"EMPTY".as_ptr()).cast_mut(),
            (c"ALLY".as_ptr()).cast_mut(),
            (c"MEGAMISSION".as_ptr()).cast_mut(),
            (c"MEGAMISSION_F".as_ptr()).cast_mut(),
            (c"IDLE".as_ptr()).cast_mut(),
            (c"SCATTER".as_ptr()).cast_mut(),
            (c"DESTRUCT".as_ptr()).cast_mut(),
            (c"DEPLOY".as_ptr()).cast_mut(),
            (c"PLACE".as_ptr()).cast_mut(),
            (c"OPTIONS".as_ptr()).cast_mut(),
            (c"GAMESPEED".as_ptr()).cast_mut(),
            (c"PRODUCE".as_ptr()).cast_mut(),
            (c"SUSPEND".as_ptr()).cast_mut(),
            (c"ABANDON".as_ptr()).cast_mut(),
            (c"PRIMARY".as_ptr()).cast_mut(),
            (c"SPECIAL_PLACE".as_ptr()).cast_mut(),
            (c"EXIT".as_ptr()).cast_mut(),
            (c"ANIMATION".as_ptr()).cast_mut(),
            (c"REPAIR".as_ptr()).cast_mut(),
            (c"SELL".as_ptr()).cast_mut(),
            (c"SELLCELL".as_ptr()).cast_mut(),
            (c"SPECIAL".as_ptr()).cast_mut(),
            (c"FRAMESYNC".as_ptr()).cast_mut(),
            (c"MESSAGE".as_ptr()).cast_mut(),
            (c"RESPONSE_TIME".as_ptr()).cast_mut(),
            (c"FRAMEINFO".as_ptr()).cast_mut(),
            (c"SAVEGAME".as_ptr()).cast_mut(),
            (c"ARCHIVE".as_ptr()).cast_mut(),
            (c"ADDPLAYER".as_ptr()).cast_mut(),
            (c"TIMING".as_ptr()).cast_mut(),
            (c"PROCESS_TIME".as_ptr()).cast_mut(),
        ]
    });
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl EventClass {}
impl WeaklyEqualityComparableWithUnsafe for EventClass {
    unsafe fn equal(this: *const Self, q: *const Self) -> bool {
        ((EventClass::operator_eq(this.cast_mut(), q.cast_mut())) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const EventLength_3);
    std::cell::LazyCell::force(&*&raw const EventNames_4);
}
