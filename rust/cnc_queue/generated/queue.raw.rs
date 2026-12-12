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
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn MAX_0(mut a: i32, mut b: i32) -> i32 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn MIN_1(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { a } else { b };
}
pub unsafe fn max_2(mut a: u32, mut b: u32) -> u32 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn max_3(mut a: u32, mut b: i32) -> u32 {
    return if ((a) > (b as u32)) { a } else { (b as u32) };
}
pub unsafe fn max_4(mut a: i32, mut b: i32) -> i32 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn cnc_queue_max_long_5(mut a: i32, mut b: i32) -> i32 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn min_6(mut a: u32, mut b: u32) -> u32 {
    return if ((a) < (b)) { a } else { b };
}
pub unsafe fn min_7(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { a } else { b };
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
    pub Sub: anon_8,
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
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub unsafe fn operator_inc_9(h: *mut HousesType) -> HousesType {
    (*h) = ((((*h) as i32) + (1)) as HousesType);
    return (*h);
}
pub unsafe fn operator_post_inc_10(h: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut o: HousesType = (*h);
    (*h) = ((((*h) as i32) + (1)) as HousesType);
    return o;
}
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
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type FacingType = libc::c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
pub type CommProtocolType = u32;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP: CommProtocolType = 0;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_E_COMP: CommProtocolType = 1;
pub const CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP: CommProtocolType = 2;
pub const CommProtocolType_COMM_PROTOCOL_COUNT: CommProtocolType = 3;
pub type SpecialDialogType = u8;
pub const SpecialDialogType_SDLG_NONE: SpecialDialogType = 0;
pub const SpecialDialogType_SDLG_OPTIONS: SpecialDialogType = 1;
pub const SpecialDialogType_SDLG_SURRENDER: SpecialDialogType = 2;
pub const SpecialDialogType_SDLG_SPECIAL: SpecialDialogType = 3;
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
    CppFromUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_into(RTTIType, to_RTTIType)]
pub struct xTargetClass {
    Target: TARGET_COMPOSITE,
}
impl xTargetClass {
    pub unsafe fn to_RTTIType(this: *const Self) -> RTTIType {
        return (((*this).Target.Sub.Exponent) as RTTIType);
    }
    pub unsafe fn operator_eq_2(this: *mut Self, tgt: *mut xTargetClass) -> i32 {
        return if (((*tgt).Target.Target) == ((*this).Target.Target)) {
            1
        } else {
            0
        };
    }
    pub unsafe fn operator_eq_3(this: *const Self, tgt: *const xTargetClass) -> i32 {
        return if (((*tgt).Target.Target) == ((*this).Target.Target)) {
            1
        } else {
            0
        };
    }
    pub unsafe fn As_TARGET(this: *const Self) -> i32 {
        return (*this).Target.Target;
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (*this).Target.Target;
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        return (*this).Target.Sub.Mantissa;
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct FrameTimerClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(u32, construct, value)]
#[cpp_into(u32, to_u32)]
pub struct CDTimerClass_SystemTimerClass_ {
    pub DelayTime: u32,
    pub WasStarted: bool,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn construct(this: *mut Self, mut set: u32) {
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (*this).DelayTime;
    }
    pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut v: u32,
    ) -> *mut CDTimerClass_SystemTimerClass_ {
        (*this).DelayTime = v;
        (*this).WasStarted = false;
        return &mut (*this);
    }
}
impl DefaultConstructibleUnsafe for CDTimerClass_SystemTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CDTimerClass_SystemTimerClass_::construct(this, 0_u32);
        }
    }
}
impl Default for CDTimerClass_SystemTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    <CDTimerClass_SystemTimerClass_>::zero_init();
                CDTimerClass_SystemTimerClass_::construct(&raw mut __v, 0_u32);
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
#[cpp_into(u32, to_u32)]
pub struct CDTimerClass_FrameTimerClass_ {
    pub DelayTime: u32,
    pub WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (*this).DelayTime;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: [libc::c_char; 32],
    pub Type: i32,
}
impl HouseTypeClass {
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return (*this).IniName.as_ptr();
    }
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Type).write(0);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub IniName: [libc::c_char; 32],
    pub ID: u32,
    pub IsHuman: bool,
    pub ActLike: HousesType,
    pub RemapColor: i32,
    pub Credits: i32,
    pub Power: i32,
    pub Drain: i32,
    pub IQ: i32,
    pub IsGiverUpper: bool,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).ActLike).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).RemapColor).write(0);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).Power).write(0);
        (&raw mut (*this).Drain).write(0);
        (&raw mut (*this).IQ).write(0);
        (&raw mut (*this).IsGiverUpper).write(false);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub Coord: u32,
    pub IRTTI: RTTIType,
    pub IOwner: HousesType,
    pub IType: i32,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return (*this).IOwner;
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).IRTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).IOwner).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IType).write(0);
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryTypeClass {
    pub Type: i32,
    pub IniName: [libc::c_char; 9],
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitTypeClass {
    pub Type: i32,
    pub IniName: [libc::c_char; 9],
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftTypeClass {
    pub Type: i32,
    pub IniName: [libc::c_char; 9],
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct VesselTypeClass {
    pub Type: i32,
    pub IniName: [libc::c_char; 9],
}
impl DefaultConstructibleUnsafe for VesselTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for VesselTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselTypeClass = <VesselTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingTypeClass {
    pub Type: i32,
    pub IniName: [libc::c_char; 9],
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(i32, to_i32)]
pub struct InfantryClass {
    pub PrimaryFacing: FacingType,
    pub Speed: i32,
    pub NavCom: i32,
    pub Mission: MissionType,
    pub TarCom: i32,
    pub Class: *mut InfantryTypeClass,
}
impl InfantryClass {
    pub unsafe fn Get_Mission(this: *const Self) -> MissionType {
        return (*this).Mission;
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).IType as i32);
    }
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).PrimaryFacing).write(FacingType_FACING_NONE);
        (&raw mut (*this).Speed).write(0);
        (&raw mut (*this).NavCom).write(0);
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).TarCom).write(0);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = <InfantryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(i32, to_i32)]
pub struct UnitClass {
    pub PrimaryFacing: FacingType,
    pub SecondaryFacing: FacingType,
    pub Class: *mut UnitTypeClass,
}
impl UnitClass {
    pub unsafe fn Get_Mission(this: *const Self) -> MissionType {
        return MissionType_MISSION_NONE;
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).IType as i32);
    }
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).PrimaryFacing).write(FacingType_FACING_NONE);
        (&raw mut (*this).SecondaryFacing).write(FacingType_FACING_NONE);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = <UnitClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(i32, to_i32)]
pub struct VesselClass {
    pub PrimaryFacing: FacingType,
    pub Speed: i32,
    pub NavCom: i32,
    pub Mission: MissionType,
    pub TarCom: i32,
    pub Strength: i32,
    pub Class: *mut VesselTypeClass,
}
impl VesselClass {
    pub unsafe fn Get_Mission(this: *const Self) -> MissionType {
        return (*this).Mission;
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).IType as i32);
    }
}
impl DefaultConstructibleUnsafe for VesselClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).PrimaryFacing).write(FacingType_FACING_NONE);
        (&raw mut (*this).Speed).write(0);
        (&raw mut (*this).NavCom).write(0);
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).TarCom).write(0);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for VesselClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselClass = <VesselClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(i32, to_i32)]
pub struct BuildingClass {
    pub PrimaryFacing: FacingType,
    pub Class: *mut BuildingTypeClass,
}
impl BuildingClass {
    pub unsafe fn Get_Mission(this: *const Self) -> MissionType {
        return MissionType_MISSION_NONE;
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).IType as i32);
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).PrimaryFacing).write(FacingType_FACING_NONE);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = <BuildingClass>::zero_init();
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
#[cpp_into(i32, to_i32)]
pub struct AircraftClass {}
impl AircraftClass {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).IType as i32);
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(i32, to_i32)]
pub struct AnimClass {
    pub xObject: i32,
    pub OwnerHouse: i32,
    pub Loops: i32,
}
impl AnimClass {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).IType as i32);
    }
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).xObject).write(0);
        (&raw mut (*this).OwnerHouse).write(0);
        (&raw mut (*this).Loops).write(0);
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = <AnimClass>::zero_init();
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
#[cpp_into(i32, to_i32)]
pub struct BulletClass {}
impl BulletClass {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).IType as i32);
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
#[cpp_into(i32, to_i32)]
pub struct OverlayClass {}
impl OverlayClass {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).IType as i32);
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
#[cpp_into(i32, to_i32)]
pub struct SmudgeClass {}
impl SmudgeClass {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).IType as i32);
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
#[cpp_into(i32, to_i32)]
pub struct TemplateClass {}
impl TemplateClass {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).IType as i32);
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
#[cpp_into(i32, to_i32)]
pub struct TerrainClass {}
impl TerrainClass {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).IType as i32);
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
pub struct MissionClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct StubHeapClass_InfantryClass_ {
    pub Items: [*mut InfantryClass; 64],
    pub Num: i32,
}
impl StubHeapClass_InfantryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn Active_Ptr(this: *const Self, mut index: i32) -> *mut ::libc::c_void {
        return if (((index) >= (0)) && ((index) < ((*this).Num))) {
            ((*this).Items[(index) as usize] as *mut ::libc::c_void)
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for StubHeapClass_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            StubHeapClass_InfantryClass_ {
                Items: [std::ptr::null_mut(); 64],
                Num: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct StubHeapClass_UnitClass_ {
    pub Items: [*mut UnitClass; 64],
    pub Num: i32,
}
impl StubHeapClass_UnitClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn Active_Ptr(this: *const Self, mut index: i32) -> *mut ::libc::c_void {
        return if (((index) >= (0)) && ((index) < ((*this).Num))) {
            ((*this).Items[(index) as usize] as *mut ::libc::c_void)
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for StubHeapClass_UnitClass_ {
    fn default() -> Self {
        unsafe {
            StubHeapClass_UnitClass_ {
                Items: [std::ptr::null_mut(); 64],
                Num: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct StubHeapClass_VesselClass_ {
    pub Items: [*mut VesselClass; 64],
    pub Num: i32,
}
impl StubHeapClass_VesselClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn Active_Ptr(this: *const Self, mut index: i32) -> *mut ::libc::c_void {
        return if (((index) >= (0)) && ((index) < ((*this).Num))) {
            ((*this).Items[(index) as usize] as *mut ::libc::c_void)
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for StubHeapClass_VesselClass_ {
    fn default() -> Self {
        unsafe {
            StubHeapClass_VesselClass_ {
                Items: [std::ptr::null_mut(); 64],
                Num: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct StubHeapClass_BuildingClass_ {
    pub Items: [*mut BuildingClass; 64],
    pub Num: i32,
}
impl StubHeapClass_BuildingClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn Active_Ptr(this: *const Self, mut index: i32) -> *mut ::libc::c_void {
        return if (((index) >= (0)) && ((index) < ((*this).Num))) {
            ((*this).Items[(index) as usize] as *mut ::libc::c_void)
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for StubHeapClass_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            StubHeapClass_BuildingClass_ {
                Items: [std::ptr::null_mut(); 64],
                Num: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct StubHeapClass_HouseClass_ {
    pub Items: [*mut HouseClass; 64],
    pub Num: i32,
}
impl StubHeapClass_HouseClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn Active_Ptr(this: *const Self, mut index: i32) -> *mut ::libc::c_void {
        return if (((index) >= (0)) && ((index) < ((*this).Num))) {
            ((*this).Items[(index) as usize] as *mut ::libc::c_void)
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for StubHeapClass_HouseClass_ {
    fn default() -> Self {
        unsafe {
            StubHeapClass_HouseClass_ {
                Items: [std::ptr::null_mut(); 64],
                Num: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct StubHeapClass_AnimClass_ {
    pub Items: [*mut AnimClass; 64],
    pub Num: i32,
}
impl StubHeapClass_AnimClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn Active_Ptr(this: *const Self, mut index: i32) -> *mut ::libc::c_void {
        return if (((index) >= (0)) && ((index) < ((*this).Num))) {
            ((*this).Items[(index) as usize] as *mut ::libc::c_void)
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for StubHeapClass_AnimClass_ {
    fn default() -> Self {
        unsafe {
            StubHeapClass_AnimClass_ {
                Items: [std::ptr::null_mut(); 64],
                Num: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LayerClass {
    pub Items: [*mut ObjectClass; 64],
    pub Num: i32,
}
impl LayerClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return (*this).Items[(index) as usize];
    }
}
impl DefaultConstructibleUnsafe for LayerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).Num).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LayerClass = <LayerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LogicClass {
    pub Items: [*mut ObjectClass; 64],
    pub Num: i32,
}
impl LogicClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return (*this).Items[(index) as usize];
    }
}
impl DefaultConstructibleUnsafe for LogicClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).Num).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for LogicClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LogicClass = <LogicClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct MapClass {
    pub Layer: [LayerClass; 4],
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Layer).write(std::array::from_fn::<_, 4, _>(|_| {
            let mut __v: LayerClass = <LayerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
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
pub struct CCFileClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct NodeNamePlayer {
    pub ID: HousesType,
    pub ProcessTime: i32,
}
impl DefaultConstructibleUnsafe for NodeNamePlayer {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).ProcessTime).write(0);
    }
}
impl Default for NodeNamePlayer {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NodeNamePlayer = <NodeNamePlayer>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct NodeNameType {
    pub Name: [libc::c_char; 32],
    pub Player: NodeNamePlayer,
}
impl DefaultConstructibleUnsafe for NodeNameType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 32]);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Player);
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for NodeNameType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NodeNameType = <NodeNameType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PlayerVectorClass {
    pub Items: [*mut NodeNameType; 8],
    pub Num: i32,
}
impl PlayerVectorClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut NodeNameType {
        return (*this).Items[(index) as usize];
    }
}
impl DefaultConstructibleUnsafe for PlayerVectorClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 8]);
        (&raw mut (*this).Num).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (8)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for PlayerVectorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerVectorClass = <PlayerVectorClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: GameType,
    pub CommProtocol: CommProtocolType,
    pub MaxAhead: u32,
    pub FrameSendRate: u32,
    pub DesiredFrameRate: i32,
    pub ProcessTicks: i32,
    pub ProcessFrames: i32,
    pub LoadGame: i32,
    pub EmergencySave: i32,
    pub Record: i32,
    pub Play: i32,
    pub Attract: u32,
    pub MaxPlayers: i32,
    pub NumPlayers: i32,
    pub TrapPrintCRC: i32,
    pub RecordFile: CCFileClass,
    pub Players: PlayerVectorClass,
    pub LastMessage: [libc::c_char; 128],
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameType_GAME_NORMAL);
        (&raw mut (*this).CommProtocol).write(CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP);
        (&raw mut (*this).MaxAhead).write(0_u32);
        (&raw mut (*this).FrameSendRate).write(1_u32);
        (&raw mut (*this).DesiredFrameRate).write(0);
        (&raw mut (*this).ProcessTicks).write(0);
        (&raw mut (*this).ProcessFrames).write(0);
        (&raw mut (*this).LoadGame).write(0);
        (&raw mut (*this).EmergencySave).write(0);
        (&raw mut (*this).Record).write(0);
        (&raw mut (*this).Play).write(0);
        (&raw mut (*this).Attract).write(0_u32);
        (&raw mut (*this).MaxPlayers).write(0);
        (&raw mut (*this).NumPlayers).write(0);
        (&raw mut (*this).TrapPrintCRC).write(0);
        (&raw mut (*this).RecordFile).write(<CCFileClass>::default());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Players);
        (&raw mut (*this).LastMessage).write([(0 as libc::c_char); 128]);
        (*this).LastMessage[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = <SessionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OptionsClass {
    pub GameSpeed: i32,
}
impl DefaultConstructibleUnsafe for OptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GameSpeed).write(0);
    }
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = <OptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RuleClass {
    pub MaxIQ: i32,
    pub MessageDelay: i32,
}
impl DefaultConstructibleUnsafe for RuleClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MaxIQ).write(0);
        (&raw mut (*this).MessageDelay).write(0);
    }
}
impl Default for RuleClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RuleClass = <RuleClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(u32, to_u32)]
pub struct RandomClass {
    pub Seed: u32,
}
impl RandomClass {
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (*this).Seed;
    }
}
impl DefaultConstructibleUnsafe for RandomClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Seed).write(0_u32);
    }
}
impl Default for RandomClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RandomClass = <RandomClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct ScenarioClass {
    pub RandomNumber: RandomClass,
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).RandomNumber);
    }
}
pub type ConnManClass_ConnManTag = i32;
pub const ConnManClass_ConnManTag_CONNECTION_NONE: ConnManClass_ConnManTag = -1;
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
pub struct ConnManClass {}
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
pub struct KeyboardClass {}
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
pub struct MonoClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct WWMessageBox {
    pub Caption: i32,
}
impl WWMessageBox {
    pub unsafe fn construct(this: *mut Self, mut caption: i32) {
        (&raw mut (*this).Caption).write(caption);
    }
}
impl DefaultConstructibleUnsafe for WWMessageBox {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            WWMessageBox::construct(this, 0);
        }
    }
}
impl Default for WWMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWMessageBox = <WWMessageBox>::zero_init();
                WWMessageBox::construct(&raw mut __v, 0);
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
pub const EventClass_EventType_PROPOSE_DRAW: EventClass_EventType = 31;
pub const EventClass_EventType_RETRACT_DRAW: EventClass_EventType = 32;
pub const EventClass_EventType_LAST_EVENT: EventClass_EventType = 33;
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
pub struct anon_33 {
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
pub struct anon_34 {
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
pub struct anon_35 {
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
pub struct anon_36 {
    pub What: i32,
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
pub struct anon_37 {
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
pub struct anon_38 {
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
pub struct anon_39 {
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
pub struct anon_40 {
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
pub struct anon_41 {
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
pub struct anon_42 {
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
pub struct anon_43 {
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
pub struct anon_44 {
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
pub struct anon_45 {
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
pub struct anon_46 {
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
pub struct anon_47 {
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
pub struct anon_48 {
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
pub struct anon_49 {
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
pub union anon_32 {
    pub Options: anon_33,
    pub SellCell: anon_34,
    pub Target: anon_35,
    pub Anim: anon_36,
    pub General: anon_37,
    pub MegaMission: anon_38,
    pub MegaMission_F: anon_39,
    pub Mission: anon_40,
    pub NavCom: anon_41,
    pub TarCom: anon_42,
    pub Specific: anon_43,
    pub Place: anon_44,
    pub Special: anon_45,
    pub FrameInfo: anon_46,
    pub Variable: anon_47,
    pub Timing: anon_48,
    pub ProcessTime: anon_49,
}
impl Default for anon_32 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct EventClass {
    pub Type: EventClass_EventType,
    pub Frame: u32,
    pub ID: u32,
    pub IsExecuted: u32,
    pub Data: anon_32,
}
impl EventClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct QueueClass_EventClass__256_ {
    pub Count: i32,
    Head: i32,
    Tail: i32,
    Array: [EventClass; 256],
}
impl Default for QueueClass_EventClass__256_ {
    fn default() -> Self {
        unsafe {
            QueueClass_EventClass__256_ {
                Count: 0_i32,
                Head: 0_i32,
                Tail: 0_i32,
                Array: [<EventClass>::default(); 256],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct QueueClass_EventClass__16384_ {
    pub Count: i32,
    Head: i32,
    Tail: i32,
    Array: [EventClass; 16384],
}
impl Default for QueueClass_EventClass__16384_ {
    fn default() -> Self {
        unsafe {
            QueueClass_EventClass__16384_ {
                Count: 0_i32,
                Head: 0_i32,
                Tail: 0_i32,
                Array: [<EventClass>::default(); 16384],
            }
        }
    }
}
pub static mut GameCRC_54: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut CRC_55: std::cell::LazyCell<[u32; 32]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32,
        0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32,
        0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32,
    ]
});
pub static mut ColorNames_56: std::cell::LazyCell<[*mut libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"Yellow".as_ptr()).cast_mut(),
            (c"LtBlue".as_ptr()).cast_mut(),
            (c"Red".as_ptr()).cast_mut(),
            (c"Green".as_ptr()).cast_mut(),
            (c"Orange".as_ptr()).cast_mut(),
            (c"Grey".as_ptr()).cast_mut(),
            (c"Blue".as_ptr()).cast_mut(),
            (c"Brown".as_ptr()).cast_mut(),
        ]
    });
pub static mut NetMonoMode_52: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut NewMonoMode_53: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut IsMono_57: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub type RetcodeEnum = u32;
pub const RetcodeEnum_RC_NORMAL: RetcodeEnum = 0;
pub const RetcodeEnum_RC_PLAYER_READY: RetcodeEnum = 1;
pub const RetcodeEnum_RC_SCENARIO_MISMATCH: RetcodeEnum = 2;
pub const RetcodeEnum_RC_DOLIST_FULL: RetcodeEnum = 3;
pub const RetcodeEnum_RC_SERIAL_PROCESSED: RetcodeEnum = 4;
pub const RetcodeEnum_RC_PLAYER_LEFT: RetcodeEnum = 5;
pub const RetcodeEnum_RC_HUNG_UP: RetcodeEnum = 6;
pub const RetcodeEnum_RC_NOT_RESPONDING: RetcodeEnum = 7;
pub const RetcodeEnum_RC_CANCEL: RetcodeEnum = 8;
pub unsafe fn Queue_Mission_58(
    mut whom: TargetClass,
    mut mission: MissionType,
    mut target: i32,
    mut destination: i32,
) -> bool {
    if !((unsafe {
        let mut _q: EventClass = <EventClass>::zero_init();
        EventClass::construct_1(
            &raw mut _q,
            whom,
            mission,
            {
                let mut __v: TargetClass = <TargetClass>::zero_init();
                TargetClass::construct_3(&raw mut __v, target);
                __v
            },
            {
                let mut __v: TargetClass = <TargetClass>::zero_init();
                TargetClass::construct_3(&raw mut __v, destination);
                __v
            },
        );
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            &mut _q,
        )
    }) != 0)
    {
        return (false);
    } else {
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Queue_Mission_59(
    mut whom: TargetClass,
    mut mission: MissionType,
    mut target: i32,
    mut destination: i32,
    mut speed: SpeedType,
    mut maxspeed: MPHType,
) -> bool {
    if !((unsafe {
        let mut _q: EventClass = <EventClass>::zero_init();
        EventClass::construct_2(
            &raw mut _q,
            whom,
            mission,
            {
                let mut __v: TargetClass = <TargetClass>::zero_init();
                TargetClass::construct_3(&raw mut __v, target);
                __v
            },
            {
                let mut __v: TargetClass = <TargetClass>::zero_init();
                TargetClass::construct_3(&raw mut __v, destination);
                __v
            },
            speed,
            maxspeed,
        );
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            &mut _q,
        )
    }) != 0)
    {
        return (false);
    } else {
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Queue_Options_60() -> bool {
    if !((unsafe {
        let mut _q: EventClass = <EventClass>::zero_init();
        EventClass::construct_3(&raw mut _q, EventClass_EventType_OPTIONS);
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            &mut _q,
        )
    }) != 0)
    {
        return (false);
    } else {
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Queue_Exit_61() -> bool {
    if !((unsafe {
        let mut _q: EventClass = <EventClass>::zero_init();
        EventClass::construct_3(&raw mut _q, EventClass_EventType_EXIT);
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            &mut _q,
        )
    }) != 0)
    {
        return (false);
    } else {
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Queue_AI_62() {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Play != 0) {
        (unsafe { Queue_Playback_63() });
    } else {
        'switch: {
            match { ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32) } {
                __v if __v == (GameType_GAME_SKIRMISH as i32)
                    || __v == (GameType_GAME_NORMAL as i32) =>
                {
                    (unsafe { Queue_AI_Normal_64() });
                    break 'switch;
                }
                __v if __v == (GameType_GAME_MODEM as i32)
                    || __v == (GameType_GAME_NULL_MODEM as i32)
                    || __v == (GameType_GAME_IPX as i32)
                    || __v == (GameType_GAME_INTERNET as i32)
                    || __v == (GameType_GAME_TEN as i32)
                    || __v == (GameType_GAME_MPATH as i32) =>
                {
                    (unsafe { Queue_AI_Multiplayer_65() });
                    break 'switch;
                }
                _ => {}
            }
        };
    }
}
pub unsafe fn Queue_AI_Normal_64() {
    'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)).Count != 0) {
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        }))
        .IsExecuted = (false as u32);
        if !((unsafe {
            QueueClass_EventClass__16384_::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                (unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                    )
                }),
            )
        }) != 0)
        {}
        (unsafe {
            QueueClass_EventClass__256_::Next(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Record != 0) {
        (unsafe { Queue_Record_66() });
    }
    if !((unsafe {
        Execute_DoList_67(
            1,
            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11))).Class).House,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    }) != 0)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_26)) = false;
        return;
    }
    (unsafe { Clean_DoList_68(std::ptr::null_mut()) });
}
pub unsafe fn Queue_AI_Multiplayer_65() {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
        == (GameType_GAME_SKIRMISH as i32))
    {
        return;
    };
    return;
}
pub unsafe fn Wait_For_Players_69(
    mut first_time: i32,
    mut net: *mut ConnManClass,
    mut resend_delta: i32,
    mut dialog_time: i32,
    mut timeout: i32,
    mut multi_packet_buf: *mut libc::c_char,
    mut my_sent: i32,
    mut their_frame: *mut i32,
    mut their_sent: *mut u16,
    mut their_recv: *mut u16,
) -> RetcodeEnum {
    let mut event: *mut EventClass = std::ptr::null_mut();
    let mut packetlen: i32 = 0_i32;
    let mut id: i32 = 0_i32;
    let mut messages_this_loop: i32 = 0_i32;
    let mut message_limit: i32 = 0_i32;
    let mut num_ready: i32 = 0_i32;
    object_unsafe!(retry_timer, CDTimerClass_SystemTimerClass_(0_u32));
    object_unsafe!(dialog_timer, CDTimerClass_SystemTimerClass_(0_u32));
    object_unsafe!(timeout_timer, CDTimerClass_SystemTimerClass_(0_u32));
    let mut reconnect_dlg: i32 = 0;
    let mut input: u16 = 0_u16;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut rc: RetcodeEnum = 0_u32;
    num_ready = 0;
    (unsafe {
        CDTimerClass_SystemTimerClass_::operator_assign_4(
            &raw mut retry_timer,
            (resend_delta as u32),
        )
    });
    (unsafe {
        CDTimerClass_SystemTimerClass_::operator_assign_4(
            &raw mut dialog_timer,
            (dialog_time as u32),
        )
    });
    (unsafe {
        CDTimerClass_SystemTimerClass_::operator_assign_4(&raw mut timeout_timer, (timeout as u32))
    });
    'loop_: while true {
        (unsafe {
            KeyboardClass::Check(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))
                    .cast_const()),
            )
        });
        (unsafe { Update_Queue_Mono_70(net, 2) });
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_u32(&raw const retry_timer) }) != 0) {
            (unsafe {
                CDTimerClass_SystemTimerClass_::operator_assign_4(
                    &raw mut retry_timer,
                    (resend_delta as u32),
                )
            });
            (unsafe { Update_Queue_Mono_70(net, 3) });
            (unsafe { Send_FrameSync_71(net, my_sent) });
        }
        (unsafe { ConnManClass::Service(&raw mut (*net)) });
        if (!((unsafe { CDTimerClass_SystemTimerClass_::to_u32(&raw const dialog_timer) }) != 0))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_29)) as i32)
                == (SpecialDialogType_SDLG_NONE as i32))
        {
            if ((reconnect_dlg) == (0)) && ((first_time) == (0)) {
                let mut fp: *mut ::libc::FILE = std::ptr::null_mut();
                let mut i: i32 = 0_i32;
                let mut housep: *mut HouseClass = std::ptr::null_mut();
                fp = libc::fopen(c"recon.txt".as_ptr(), c"wt".as_ptr());
                if !(fp).is_null() {
                    (unsafe {
                        libc::fprintf(
                            fp as *mut ::libc::FILE,
                            c"# Connections: %d\n".as_ptr() as *const libc::c_char,
                            (unsafe {
                                ConnManClass::Num_Connections(&raw const (*(net).cast_const()))
                            }),
                        )
                    });
                    (unsafe {
                        libc::fprintf(
                            fp as *mut ::libc::FILE,
                            c"   My Frame #: %d\n".as_ptr() as *const libc::c_char,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)),
                        )
                    });
                    i = 0;
                    'loop_: while ((i)
                        < (unsafe {
                            ConnManClass::Num_Connections(&raw const (*(net).cast_const()))
                        }))
                    {
                        'for_body: {
                            housep = (unsafe {
                                HouseClass::As_Pointer(
                                    ((unsafe {
                                        ConnManClass::Connection_ID(
                                            &raw const (*(net).cast_const()),
                                            i,
                                        )
                                    }) as HousesType),
                                )
                            });
                            (unsafe {
                                libc::fprintf(
                                    fp as *mut ::libc::FILE,
                                    c"%15s: Their Sent:%d  Their Recv:%d  Their Frame:%d\n".as_ptr()
                                        as *const libc::c_char,
                                    ((*housep).IniName.as_mut_ptr()),
                                    ((*their_sent.offset((i) as isize)) as i32),
                                    ((*their_recv.offset((i) as isize)) as i32),
                                    (*their_frame.offset((i) as isize)),
                                )
                            });
                        }
                        i.postfix_inc();
                    }
                    libc::fclose(fp);
                }
            }
            if ((unsafe {
                Process_Reconnect_Dialog_72(
                    (&mut timeout_timer as *mut CDTimerClass_SystemTimerClass_),
                    their_frame,
                    (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }),
                    (((first_time) == (0)) as i32),
                    (((reconnect_dlg) == (0)) as i32),
                )
            }) != 0)
            {
                return (RetcodeEnum_RC_CANCEL);
            }
            reconnect_dlg = 1;
        }
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_u32(&raw const timeout_timer) }) != 0) {
            if (first_time != 0) {
                return (RetcodeEnum_RC_NOT_RESPONDING);
            } else {
                (unsafe { Update_Queue_Mono_70(net, 4) });
                if ((unsafe { Handle_Timeout_73(net, their_frame, their_sent, their_recv) }) != 0) {
                    (unsafe {
                        MapClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                            true,
                        )
                    });
                    (unsafe {
                        MapClass::Render(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                        )
                    });
                    (unsafe {
                        CDTimerClass_SystemTimerClass_::operator_assign_4(
                            &raw mut retry_timer,
                            (resend_delta as u32),
                        )
                    });
                    (unsafe {
                        CDTimerClass_SystemTimerClass_::operator_assign_4(
                            &raw mut dialog_timer,
                            (dialog_time as u32),
                        )
                    });
                    (unsafe {
                        CDTimerClass_SystemTimerClass_::operator_assign_4(
                            &raw mut timeout_timer,
                            (timeout as u32),
                        )
                    });
                } else {
                    return (RetcodeEnum_RC_NOT_RESPONDING);
                }
            }
        }
        messages_this_loop = 0;
        message_limit = 5;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
            == (GameType_GAME_TEN as i32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
                == (GameType_GAME_MPATH as i32))
        {
            message_limit = 9999;
        }
        'loop_: while ((messages_this_loop.postfix_inc()) < (message_limit))
            && ((unsafe {
                ConnManClass::Get_Private_Message(
                    &raw mut (*net),
                    multi_packet_buf,
                    (&mut packetlen as *mut i32),
                    (&mut id as *mut i32),
                )
            }) != 0)
        {
            (unsafe {
                KeyboardClass::Check(
                    &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))
                        .cast_const()),
                )
            });
            (unsafe { Update_Queue_Mono_70(net, 5) });
            event = (multi_packet_buf as *mut EventClass);
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
                == (GameType_GAME_MODEM as i32))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
                    == (GameType_GAME_NULL_MODEM as i32))
            {
                rc = (unsafe { Process_Serial_Packet_74(multi_packet_buf, first_time) });
                if ((rc as i32) == (RetcodeEnum_RC_SERIAL_PROCESSED as i32)) {
                    (unsafe { ConnManClass::Service(&raw mut (*net)) });
                    (unsafe {
                        CDTimerClass_SystemTimerClass_::operator_assign_4(
                            &raw mut retry_timer,
                            (resend_delta as u32),
                        )
                    });
                    (unsafe {
                        CDTimerClass_SystemTimerClass_::operator_assign_4(
                            &raw mut dialog_timer,
                            (dialog_time as u32),
                        )
                    });
                    (unsafe {
                        CDTimerClass_SystemTimerClass_::operator_assign_4(
                            &raw mut timeout_timer,
                            (timeout as u32),
                        )
                    });
                    continue 'loop_;
                } else if ((rc as i32) == (RetcodeEnum_RC_PLAYER_LEFT as i32)) {
                    if (first_time != 0) {
                        num_ready.postfix_inc();
                    }
                    break;
                } else if ((rc as i32) == (RetcodeEnum_RC_HUNG_UP as i32)) {
                    return (RetcodeEnum_RC_NOT_RESPONDING);
                } else if ((rc as i32) != (RetcodeEnum_RC_NORMAL as i32)) {
                    break;
                }
            }
            rc = (unsafe {
                Process_Receive_Packet_75(
                    net,
                    multi_packet_buf,
                    id,
                    packetlen,
                    their_frame,
                    their_sent,
                    their_recv,
                )
            });
            if ((rc as i32) == (RetcodeEnum_RC_PLAYER_READY as i32)) {
                num_ready.postfix_inc();
            } else if ((rc as i32) == (RetcodeEnum_RC_SCENARIO_MISMATCH as i32)) {
                return (RetcodeEnum_RC_SCENARIO_MISMATCH);
            } else if ((rc as i32) == (RetcodeEnum_RC_DOLIST_FULL as i32)) {
                return (RetcodeEnum_RC_DOLIST_FULL);
            }
            (unsafe { ConnManClass::Service(&raw mut (*net)) });
        }
        (unsafe {
            Print_Framesync_Values_76(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).MaxAhead,
                (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }),
                their_recv,
                their_sent,
                (my_sent as u16),
            )
        });
        if (first_time != 0) {
            if ((num_ready)
                >= (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }))
            {
                break;
            }
        } else {
            if ((unsafe {
                Can_Advance_77(
                    net,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).MaxAhead as i32),
                    their_frame,
                    their_sent,
                    their_recv,
                )
            }) != 0)
            {
                break;
            }
        }
        (unsafe { Call_Back_78() });
        if ((!(first_time != 0))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_29)) as i32)
                == (SpecialDialogType_SDLG_NONE as i32)))
            && ((reconnect_dlg) == (0))
        {
            (unsafe {
                MapClass::Input(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                    &mut input,
                    &mut x,
                    &mut y,
                )
            });
            if (input != 0) {
                (unsafe { Keyboard_Process_79(&mut input) });
            }
            (unsafe {
                MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)))
            });
        }
    }
    if (reconnect_dlg != 0) {
        (unsafe {
            MapClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)),
                true,
            )
        });
        (unsafe {
            MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)))
        });
    }
    return (RetcodeEnum_RC_NORMAL);
}
pub unsafe fn Generate_Timing_Event_80(mut net: *mut ConnManClass, mut my_sent: i32) {
    let mut resp_time: u32 = 0_u32;
    object_unsafe!(ev, EventClass);
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
        == (GameType_GAME_TEN as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
            == (GameType_GAME_MPATH as i32))
    {
        return;
    }
    resp_time = (unsafe { ConnManClass::Response_Time(&raw const (*(net).cast_const())) });
    if ((my_sent) > (5)) {
        (unsafe {
            let _retry: u32 = (resp_time).wrapping_add(10_u32);
            let _timeout: u32 = ((resp_time).wrapping_mul(4_u32)).wrapping_add(15_u32);
            ConnManClass::Set_Timing(&raw mut (*net), _retry, -1_i32, _timeout)
        });
        if (unsafe {
            SessionClass::Am_I_Master(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)),
            )
        }) {
            ev.Type = EventClass_EventType_RESPONSE_TIME;
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).CommProtocol as i32)
                == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
            {
                ev.Data.FrameInfo.Delay = ((unsafe {
                    let _a: u32 = (((((resp_time).wrapping_div(8_u32)).wrapping_add(
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20))
                            .FrameSendRate)
                            .wrapping_sub(1_u32)),
                    ))
                    .wrapping_div(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate,
                    ))
                    .wrapping_mul(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate,
                    ));
                    let _b: u32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20))
                        .FrameSendRate)
                        .wrapping_mul(2_u32));
                    max_2(_a, _b)
                }) as u8);
            } else {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
                    == (GameType_GAME_MODEM as i32))
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
                        == (GameType_GAME_NULL_MODEM as i32))
                {
                    ev.Data.FrameInfo.Delay =
                        ((unsafe { max_3(((resp_time).wrapping_div(8_u32)), 5) }) as u8);
                } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type
                    as i32)
                    == (GameType_GAME_IPX as i32))
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
                        == (GameType_GAME_INTERNET as i32))
                {
                    ev.Data.FrameInfo.Delay =
                        ((unsafe { max_3(((resp_time).wrapping_div(8_u32)), 2) }) as u8);
                } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type
                    as i32)
                    == (GameType_GAME_TEN as i32))
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
                        == (GameType_GAME_MPATH as i32))
                {
                    ev.Data.FrameInfo.Delay =
                        ((unsafe { max_3(((resp_time).wrapping_div(8_u32)), 5) }) as u8);
                }
            }
            (unsafe {
                QueueClass_EventClass__256_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                    &ev,
                )
            });
        }
    }
}
pub unsafe fn Generate_Real_Timing_Event_81(mut net: *mut ConnManClass, mut my_sent: i32) {
    let mut resp_time: u32 = 0_u32;
    object_unsafe!(ev, EventClass);
    let mut highest_ticks: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut specified_frame_rate: i32 = 0_i32;
    let mut maxahead: i32 = 0_i32;
    if ((my_sent) < (5)) {
        return;
    }
    highest_ticks = 0;
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            PlayerVectorClass::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Players,
            )
        }))
    {
        'for_body: {
            if (((*(unsafe {
                PlayerVectorClass::operator_index(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Players,
                    i,
                )
            }))
            .Player
            .ProcessTime)
                == (-1_i32))
            {
                return;
            }
            if (((*(unsafe {
                PlayerVectorClass::operator_index(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Players,
                    i,
                )
            }))
            .Player
            .ProcessTime)
                > (highest_ticks))
            {
                highest_ticks = (*(unsafe {
                    PlayerVectorClass::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20))
                            .Players,
                        i,
                    )
                }))
                .Player
                .ProcessTime;
            }
        }
        i.postfix_inc();
    }
    if ((highest_ticks) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).DesiredFrameRate = 60;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).DesiredFrameRate =
            ((60) / (highest_ticks));
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_21)).GameSpeed) == (0)) {
        specified_frame_rate = 60;
    } else {
        specified_frame_rate =
            ((60) / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_21)).GameSpeed));
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).DesiredFrameRate = (unsafe {
        MIN_1(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).DesiredFrameRate,
            specified_frame_rate,
        )
    });
    resp_time = (unsafe { ConnManClass::Response_Time(&raw const (*(net).cast_const())) });
    maxahead = ((((resp_time).wrapping_mul(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).DesiredFrameRate as u32),
    ))
    .wrapping_div((((2) * (60)) as u32))) as i32);
    maxahead = ((((((maxahead as u32).wrapping_add(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate,
    ))
    .wrapping_sub(1_u32))
    .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate))
    .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate))
        as i32);
    maxahead = (unsafe {
        MAX_0(
            maxahead,
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate as i32)
                * (3)),
        )
    });
    ev.Type = EventClass_EventType_TIMING;
    ev.Data.Timing.DesiredFrameRate =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).DesiredFrameRate as u16);
    ev.Data.Timing.MaxAhead = (maxahead as u16);
    (unsafe {
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            &ev,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
        == (GameType_GAME_INTERNET as i32))
    {
        (unsafe {
            let _retry: u32 = (resp_time).wrapping_add(10_u32);
            let _timeout: u32 =
                (((resp_time).wrapping_add(10_u32)).wrapping_mul(8_u32)).wrapping_add(15_u32);
            ConnManClass::Set_Timing(&raw mut (*net), _retry, -1_i32, _timeout)
        });
    } else {
        (unsafe {
            let _retry: u32 = (resp_time).wrapping_add(10_u32);
            let _timeout: u32 = ((resp_time).wrapping_mul(4_u32)).wrapping_add(15_u32);
            ConnManClass::Set_Timing(&raw mut (*net), _retry, -1_i32, _timeout)
        });
    }
}
pub unsafe fn Generate_Process_Time_Event_82(mut net: *mut ConnManClass) {
    object_unsafe!(ev, EventClass);
    let mut avgticks: i32 = 0_i32;
    let mut resp_time: u32 = 0_u32;
    resp_time = (unsafe { ConnManClass::Response_Time(&raw const (*(net).cast_const())) });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
        == (GameType_GAME_INTERNET as i32))
    {
        (unsafe {
            let _retry: u32 = (resp_time).wrapping_add(10_u32);
            let _timeout: u32 =
                (((resp_time).wrapping_add(10_u32)).wrapping_mul(8_u32)).wrapping_add(15_u32);
            ConnManClass::Set_Timing(&raw mut (*net), _retry, -1_i32, _timeout)
        });
    } else {
        (unsafe {
            let _retry: u32 = (resp_time).wrapping_add(10_u32);
            let _timeout: u32 = ((resp_time).wrapping_mul(4_u32)).wrapping_add(15_u32);
            ConnManClass::Set_Timing(&raw mut (*net), _retry, -1_i32, _timeout)
        });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsMono_57)) != 0) {
        (unsafe { MonoClass::Enable() });
        (unsafe { Mono_Set_Cursor_83(0, 23) });
        (unsafe {
            Mono_Printf_84(
                c"Processing Ticks:%03d Frames:%03d\n".as_ptr(),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).ProcessTicks)
                        .into(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).ProcessFrames)
                        .into(),
                ]),
            )
        });
        (unsafe { MonoClass::Disable() });
    }
    avgticks = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).ProcessTicks)
        / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).ProcessFrames));
    ev.Type = EventClass_EventType_PROCESS_TIME;
    ev.Data.ProcessTime.AverageTicks = (avgticks as u16);
    (unsafe {
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            &ev,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).ProcessTicks = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).ProcessFrames = 0;
}
pub unsafe fn Process_Send_Period_85(mut net: *mut ConnManClass) -> i32 {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) as u32)
        != (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) as u32).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate)
                .wrapping_sub(1_u32)),
        ))
        .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate))
        .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate)))
    {
        (unsafe { ConnManClass::Service(&raw mut (*net)) });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsMono_57)) != 0) {
            (unsafe { MonoClass::Disable() });
        }
        return (0);
    }
    return (1);
}
pub unsafe fn Send_Packets_86(
    mut net: *mut ConnManClass,
    mut multi_packet_buf: *mut libc::c_char,
    mut multi_packet_max: i32,
    mut max_ahead: i32,
    mut my_sent: i32,
) -> i32 {
    let mut cap: i32 = 0_i32;
    let mut do_once: i32 = 0_i32;
    let mut ack_req: i32 = 0_i32;
    let mut packetlen: i32 = 0_i32;
    if ((unsafe { ConnManClass::Private_Num_Send(&raw const (*(net).cast_const())) }) >= (4)) {
        cap = 0;
        do_once = 1;
    } else if ((unsafe { ConnManClass::Private_Num_Send(&raw const (*(net).cast_const())) }) >= (2))
    {
        cap = 5;
        do_once = 1;
    } else {
        cap = (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)).Count;
        do_once = 0;
    }
    if ((cap) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)).Count)) {
        cap = (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)).Count;
    }
    if ((cap)
        > (((256) * (64)) - ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)).Count)))
    {
        cap =
            (((256) * (64)) - ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)).Count));
    }
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
        == (GameType_GAME_INTERNET as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
            == (GameType_GAME_MODEM as i32)))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
            == (GameType_GAME_NULL_MODEM as i32))
    {
        cap = (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)).Count;
        do_once = 0;
    }
    'loop_: while true {
        (unsafe {
            KeyboardClass::Check(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))
                    .cast_const()),
            )
        });
        (unsafe { Update_Queue_Mono_70(net, 1) });
        if (((cap) == (0))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)).Count) == (0)))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).NumPlayers) == (1))
        {
            ack_req = 0;
        } else {
            ack_req = 1;
        }
        packetlen = (unsafe {
            Build_Send_Packet_87(
                (multi_packet_buf as *mut ::libc::c_void),
                multi_packet_max,
                max_ahead,
                my_sent,
                cap,
            )
        });
        (unsafe {
            ConnManClass::Send_Private_Message(
                &raw mut (*net),
                (multi_packet_buf as *mut ::libc::c_void),
                packetlen,
                ack_req,
            )
        });
        (unsafe { ConnManClass::Service(&raw mut (*net)) });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)).Count) == (0))
            || (do_once != 0)
        {
            break;
        }
    }
    return (cap);
}
pub unsafe fn Send_FrameSync_71(mut net: *mut ConnManClass, mut cmd_count: i32) {
    object_unsafe!(packet, EventClass);
    {
        let mut __tmp_0 = { ((&mut packet as *mut EventClass) as *mut ::libc::c_void) };
        let byte_0 = __tmp_0 as *mut u8;
        for offset in 0..::std::mem::size_of::<EventClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_0
    };
    packet.Type = EventClass_EventType_FRAMESYNC;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).CommProtocol as i32)
        == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
    {
        packet.Frame = (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) as u32)
            .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).MaxAhead))
        .wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate)
                .wrapping_sub(1_u32)),
        ))
        .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate))
        .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate);
    } else {
        packet.Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) as u32)
            .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).MaxAhead);
    }
    packet.ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11))).ID;
    packet.Data.FrameInfo.CRC = (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_27));
    packet.Data.FrameInfo.CommandCount = (cmd_count as u16);
    packet.Data.FrameInfo.Delay =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).MaxAhead as u8);
    (unsafe {
        ConnManClass::Send_Private_Message(
            &raw mut (*net),
            ((&mut packet as *mut EventClass) as *mut ::libc::c_void),
            (((::std::mem::offset_of!(EventClass, Data) as usize)
                .wrapping_add((::std::mem::size_of::<anon_46>() as usize))) as i32),
            0,
        )
    });
    return;
}
pub unsafe fn Process_Receive_Packet_75(
    mut net: *mut ConnManClass,
    mut multi_packet_buf: *mut libc::c_char,
    mut id: i32,
    mut packetlen: i32,
    mut their_frame: *mut i32,
    mut their_sent: *mut u16,
    mut their_recv: *mut u16,
) -> RetcodeEnum {
    let mut event: *mut EventClass = std::ptr::null_mut();
    let mut index: i32 = 0_i32;
    let mut retcode: RetcodeEnum = RetcodeEnum_RC_NORMAL;
    let mut i: i32 = 0_i32;
    event = (multi_packet_buf as *mut EventClass);
    index = (unsafe { ConnManClass::Connection_Index(&raw const (*(net).cast_const()), id) });
    if ((*their_frame.offset((index) as isize))
        < (((*event).Frame as i32) - ((*event).Data.FrameInfo.Delay as i32)))
    {
        if ((*their_frame.offset((index) as isize)) == (-1_i32)) {
            retcode = RetcodeEnum_RC_PLAYER_READY;
        }
        (*their_frame.offset((index) as isize)) =
            (((*event).Frame as i32) - ((*event).Data.FrameInfo.Delay as i32));
    }
    if (((*event).Data.FrameInfo.CommandCount as i32)
        > ((*their_sent.offset((index) as isize)) as i32))
    {
        if (((((*their_sent.offset((index) as isize)) as i32)
            - ((*event).Data.FrameInfo.CommandCount as i32))
            .abs())
            > (500))
        {
            let mut fp: *mut ::libc::FILE = std::ptr::null_mut();
            fp = libc::fopen(c"badcount.txt".as_ptr(), c"wt".as_ptr());
            if !(fp).is_null() {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Event Type:%s\n".as_ptr() as *const libc::c_char,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut EventNames_31))
                            [((*event).Type) as usize]),
                    )
                });
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Frame:%d  ID:%d  IsExec:%d\n".as_ptr() as *const libc::c_char,
                        ((*event).Frame as i32),
                        ((*event).ID as i32),
                        ((*event).IsExecuted as i32),
                    )
                });
                if (((*event).Type as i32) != (EventClass_EventType_FRAMEINFO as i32)) {
                    (unsafe {
                        libc::fprintf(
                            fp as *mut ::libc::FILE,
                            c"Wrong Event Type!\n".as_ptr() as *const libc::c_char,
                        )
                    });
                } else {
                    (unsafe {
                        libc::fprintf(
                            fp as *mut ::libc::FILE,
                            c"CRC:%x  CommandCount:%d  Delay:%d\n".as_ptr() as *const libc::c_char,
                            ((*event).Data.FrameInfo.CRC),
                            ((*event).Data.FrameInfo.CommandCount as i32),
                            ((*event).Data.FrameInfo.Delay as i32),
                        )
                    });
                }
            }
        }
        (*their_sent.offset((index) as isize)) = (*event).Data.FrameInfo.CommandCount;
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Print_Events_28)) {
        if (((*event).Type as i32) == (EventClass_EventType_FRAMESYNC as i32)) {
            (unsafe {
                libc::printf(
                    c"(%d) Received FRAMESYNC: ".as_ptr() as *const libc::c_char,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)),
                )
            });
        } else {
            (unsafe {
                libc::printf(
                    c"(%d) Received FRAMEINFO: ".as_ptr() as *const libc::c_char,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)),
                )
            });
        }
        (unsafe {
            libc::printf(
                c"EvFrame:%d ID:%d CRC:%x CmdCount:%d Delay:%d\n".as_ptr() as *const libc::c_char,
                ((*event).Frame as i32),
                ((*event).ID as i32),
                ((*event).Data.FrameInfo.CRC),
                ((*event).Data.FrameInfo.CommandCount as i32),
                ((*event).Data.FrameInfo.Delay as i32),
            )
        });
    }
    if (((*event).Type as i32) != (EventClass_EventType_FRAMESYNC as i32)) {
        i = (unsafe {
            Breakup_Receive_Packet_88((multi_packet_buf as *mut ::libc::c_void), packetlen)
        });
        if ((i) == (-1_i32)) {
            return (RetcodeEnum_RC_DOLIST_FULL);
        }
        if (((*event).Type as i32) == (EventClass_EventType_FRAMEINFO as i32)) && ((i) > (0)) {
            i.postfix_dec();
        }
        (*their_recv.offset((index) as isize)) =
            (((*their_recv.offset((index) as isize)) as i32) + i) as u16;
    } else if (((*event).Data.FrameInfo.CRC)
        != (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_27)))
    {
        return (RetcodeEnum_RC_SCENARIO_MISMATCH);
    }
    return (retcode);
}
pub unsafe fn Process_Serial_Packet_74(
    mut multi_packet_buf: *mut libc::c_char,
    mut first_time: i32,
) -> RetcodeEnum {
    multi_packet_buf;
    first_time;
    return (RetcodeEnum_RC_NORMAL);
}
pub unsafe fn Can_Advance_77(
    mut net: *mut ConnManClass,
    mut max_ahead: i32,
    mut their_frame: *mut i32,
    mut their_sent: *mut u16,
    mut their_recv: *mut u16,
) -> i32 {
    let mut their_oldest_frame: i32 = 0_i32;
    let mut count_ok: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).NumPlayers) == (1)) {
        return (1);
    }
    their_oldest_frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) + (1000));
    i = 0;
    'loop_: while ((i)
        < (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }))
    {
        'for_body: {
            if ((*their_frame.offset((i) as isize)) < (their_oldest_frame)) {
                their_oldest_frame = (*their_frame.offset((i) as isize));
            }
        }
        i.postfix_inc();
    }
    count_ok = 1;
    i = 0;
    'loop_: while ((i)
        < (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }))
    {
        'for_body: {
            if (((*their_recv.offset((i) as isize)) as i32)
                < ((*their_sent.offset((i) as isize)) as i32))
            {
                count_ok = 0;
                break 'loop_;
            }
        }
        i.postfix_inc();
    }
    if (count_ok != 0)
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25))
            < ((their_oldest_frame) + (max_ahead)))
    {
        return (1);
    }
    return (0);
}
pub unsafe fn Process_Reconnect_Dialog_72(
    mut timeout_timer: *mut CDTimerClass_SystemTimerClass_,
    mut their_frame: *mut i32,
    mut num_conn: i32,
    mut reconn: i32,
    mut fresh: i32,
) -> i32 {
    let mut new_time: i32 = 0_i32;
    let mut oldest_index: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    new_time = (((unsafe { CDTimerClass_SystemTimerClass_::to_u32(&raw const (*timeout_timer)) })
        .wrapping_div(60_u32)) as i32);
    if (fresh != 0)
        || ((new_time) != (*std::cell::LazyCell::force_mut(&mut *&raw mut displayed_time_89)))
    {
        if (reconn != 0) {
            j = 2147483647;
            oldest_index = 0;
            i = 0;
            'loop_: while ((i) < (num_conn)) {
                'for_body: {
                    if ((*their_frame.offset((i) as isize)) < (j)) {
                        j = (*their_frame.offset((i) as isize));
                        oldest_index = i;
                    }
                }
                i.postfix_inc();
            }
        }
        (unsafe { Net_Reconnect_Dialog_90(reconn, fresh, oldest_index, (new_time as u32)) });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut displayed_time_89)) = new_time;
    if ((unsafe {
        KeyboardClass::Check(
            &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))
                .cast_const()),
        )
    }) != 0)
    {
        if (((unsafe {
            KeyboardClass::Get(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))),
            )
        }) as i32)
            == (27))
        {
            return (1);
        }
    }
    return (0);
}
static mut displayed_time_89: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Handle_Timeout_73(
    mut net: *mut ConnManClass,
    mut their_frame: *mut i32,
    mut their_sent: *mut u16,
    mut their_recv: *mut u16,
) -> i32 {
    let mut oldest_index: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut id: i32 = 0_i32;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
        == (GameType_GAME_MODEM as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
            == (GameType_GAME_NULL_MODEM as i32))
    {
        if ((unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }) != 0) {
            if !((unsafe { Reconnect_Modem_91() }) != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).EmergencySave = 1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).EmergencySave = 0;
                return (0);
            } else {
                return (1);
            }
        }
    } else if (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
        == (GameType_GAME_IPX as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
            == (GameType_GAME_INTERNET as i32)))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
            == (GameType_GAME_TEN as i32)))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
            == (GameType_GAME_MPATH as i32))
    {
        j = 2147483647;
        oldest_index = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }))
        {
            'for_body: {
                if ((*their_frame.offset((i) as isize)) < (j)) {
                    j = (*their_frame.offset((i) as isize));
                    oldest_index = i;
                }
            }
            i.postfix_inc();
        }
        id = (unsafe {
            ConnManClass::Connection_ID(&raw const (*(net).cast_const()), oldest_index)
        });
        if ((id) != (ConnManClass_ConnManTag_CONNECTION_NONE as i32)) {
            i = oldest_index;
            'loop_: while ((i)
                < ((unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) })
                    - (1)))
            {
                'for_body: {
                    (*their_frame.offset((i) as isize)) =
                        (*their_frame.offset(((i) + (1)) as isize));
                    (*their_sent.offset((i) as isize)) = (*their_sent.offset(((i) + (1)) as isize));
                    (*their_recv.offset((i) as isize)) = (*their_recv.offset(((i) + (1)) as isize));
                }
                i.postfix_inc();
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
                == (GameType_GAME_IPX as i32))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
                    == (GameType_GAME_INTERNET as i32))
            {
                (unsafe { Destroy_Connection_92(id, 1) });
            }
        }
    }
    return (1);
}
pub unsafe fn Stop_Game_93() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).LoadGame = (false as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).EmergencySave = (false as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_26)) = false;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsMono_57)) != 0) {
        (unsafe { MonoClass::Disable() });
    };
    return;
}
pub unsafe fn Build_Send_Packet_87(
    mut buf: *mut ::libc::c_void,
    mut bufsize: i32,
    mut frame_delay: i32,
    mut num_cmds: i32,
    mut cap: i32,
) -> i32 {
    let mut size: i32 = 0;
    let mut finfo: *mut EventClass = std::ptr::null_mut();
    finfo = (buf as *mut EventClass);
    (*finfo).Type = EventClass_EventType_FRAMEINFO;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).CommProtocol as i32)
        == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
    {
        (*finfo).Frame = (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25))
            + (frame_delay)) as u32)
            .wrapping_add(
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate)
                    .wrapping_sub(1_u32)),
            ))
        .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate))
        .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate);
    } else {
        (*finfo).Frame =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) + (frame_delay)) as u32);
    }
    (*finfo).ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11))).ID;
    (*finfo).Data.FrameInfo.CRC = (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54));
    (*finfo).Data.FrameInfo.CommandCount = (num_cmds as u16);
    (*finfo).Data.FrameInfo.Delay = (frame_delay as u8);
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).CommProtocol as i32)
        == (CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP as i32))
    {
        size =
            ((size as usize).wrapping_add((::std::mem::size_of::<EventClass>() as usize))) as i32;
    } else {
        size = ((size as usize).wrapping_add(
            (((::std::mem::offset_of!(EventClass, Data) as usize)
                .wrapping_add((::std::mem::size_of::<anon_46>() as usize))) as usize),
        )) as i32;
    }
    'switch: {
        match { ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).CommProtocol as i32) }
        {
            __v if __v == ((CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP) as i32) => {
                size =
                    (unsafe { Add_Uncompressed_Events_94(buf, bufsize, frame_delay, size, cap) });
                break 'switch;
            }
            __v if __v == ((CommProtocolType_COMM_PROTOCOL_SINGLE_E_COMP) as i32)
                || __v == ((CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP) as i32) =>
            {
                size = (unsafe { Add_Compressed_Events_95(buf, bufsize, frame_delay, size, cap) });
                break 'switch;
            }
            _ => {
                size = 0;
                break 'switch;
            }
        }
    };
    return (size);
}
pub unsafe fn Add_Uncompressed_Events_94(
    mut buf: *mut ::libc::c_void,
    mut bufsize: i32,
    mut frame_delay: i32,
    mut size: i32,
    mut cap: i32,
) -> i32 {
    let mut num: i32 = 0;
    let mut ev_size: i32 = 0_i32;
    'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)).Count != 0)
        && ((num) < (cap))
    {
        (unsafe {
            KeyboardClass::Check(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))
                    .cast_const()),
            )
        });
        if (((*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        }))
        .Type as i32)
            == (EventClass_EventType_ADDPLAYER as i32))
        {
            ev_size = (((::std::mem::size_of::<EventClass>() as usize).wrapping_add(
                ((*(unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                    )
                }))
                .Data
                .Variable
                .Size as usize),
            )) as i32);
        } else {
            ev_size = (::std::mem::size_of::<EventClass>() as i32);
        }
        if (((size) + (ev_size)) > (bufsize)) {
            return (size);
        }
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        }))
        .Frame =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) + (frame_delay)) as u32);
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        }))
        .ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11))).ID;
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        }))
        .IsExecuted = 0_u32;
        if !((unsafe {
            QueueClass_EventClass__16384_::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                (unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                    )
                }),
            )
        }) != 0)
        {
            return (size);
        }
        if (((*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        }))
        .Type as i32)
            == (EventClass_EventType_ADDPLAYER as i32))
        {
            {
                let mut __tmp_1 =
                    { ((buf as *mut libc::c_char).offset((size) as isize) as *mut ::libc::c_void) };
                let mut __tmp_2 = {
                    ((unsafe {
                        QueueClass_EventClass__256_::First(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                        )
                    }) as *const ::libc::c_void)
                };
                if ::std::mem::size_of::<EventClass>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_2,
                        __tmp_1,
                        ::std::mem::size_of::<EventClass>(),
                    )
                }
                __tmp_1
            };
            size = ((size as usize).wrapping_add((::std::mem::size_of::<EventClass>() as usize)))
                as i32;
            {
                let mut __tmp_3 =
                    { ((buf as *mut libc::c_char).offset((size) as isize) as *mut ::libc::c_void) };
                let mut __tmp_4 = {
                    ((*(unsafe {
                        QueueClass_EventClass__256_::First(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                        )
                    }))
                    .Data
                    .Variable
                    .Pointer)
                        .cast_const()
                };
                let mut __tmp_5 = {
                    ((*(unsafe {
                        QueueClass_EventClass__256_::First(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                        )
                    }))
                    .Data
                    .Variable
                    .Size as usize)
                };
                if __tmp_5 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
                }
                __tmp_3
            };
            size = ((size as u32).wrapping_add(
                (*(unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                    )
                }))
                .Data
                .Variable
                .Size,
            )) as i32;
        } else {
            {
                let mut __tmp_6 =
                    { ((buf as *mut libc::c_char).offset((size) as isize) as *mut ::libc::c_void) };
                let mut __tmp_7 = {
                    ((unsafe {
                        QueueClass_EventClass__256_::First(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                        )
                    }) as *const ::libc::c_void)
                };
                if ::std::mem::size_of::<EventClass>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_7,
                        __tmp_6,
                        ::std::mem::size_of::<EventClass>(),
                    )
                }
                __tmp_6
            };
            size = ((size as usize).wrapping_add((::std::mem::size_of::<EventClass>() as usize)))
                as i32;
        }
        num.postfix_inc();
        (unsafe {
            QueueClass_EventClass__256_::Next(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        });
    }
    return (size);
}
pub unsafe fn Add_Compressed_Events_95(
    mut buf: *mut ::libc::c_void,
    mut bufsize: i32,
    mut frame_delay: i32,
    mut size: i32,
    mut cap: i32,
) -> i32 {
    let mut num: i32 = 0;
    let mut eventtype: EventClass_EventType = 0_u8;
    object_unsafe!(prevevent, EventClass);
    let mut datasize: i32 = 0_i32;
    let mut storedsize: i32 = 0_i32;
    let mut unitsptr: *mut u8 = std::ptr::null_mut();
    let mut numunits: u8 = 0_u8;
    let mut missiondup: bool = false;
    {
        let mut __tmp_8 = { ((&mut prevevent as *mut EventClass) as *mut ::libc::c_void) };
        let byte_0 = __tmp_8 as *mut u8;
        for offset in 0..::std::mem::size_of::<EventClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_8
    };
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Print_Events_28)) {
        (unsafe {
            libc::printf(
                c"\n(%d) Building Send Packet\n".as_ptr() as *const libc::c_char,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)),
            )
        });
    }
    'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)).Count != 0)
        && ((num) < (cap))
    {
        (unsafe {
            KeyboardClass::Check(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))
                    .cast_const()),
            )
        });
        eventtype = (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        }))
        .Type;
        datasize = ((*std::cell::LazyCell::force_mut(&mut *&raw mut EventLength_30))
            [(eventtype) as usize] as i32);
        if ((eventtype as i32) == (EventClass_EventType_ADDPLAYER as i32)) {
            storedsize = ((((datasize as usize)
                .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize)))
            .wrapping_add(
                ((*(unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                    )
                }))
                .Data
                .Variable
                .Size as usize),
            )) as i32);
        } else {
            storedsize = (((datasize as usize)
                .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize)))
                as i32);
        }
        if ((prevevent.Type as i32) == (EventClass_EventType_MEGAMISSION as i32)) {
            if ((eventtype as i32) == (EventClass_EventType_MEGAMISSION as i32)) {
                if ((((*(unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                    )
                }))
                .Data
                .MegaMission
                .Mission as i32)
                    == (prevevent.Data.MegaMission.Mission as i32))
                    && ((unsafe {
                        let _tgt: *mut xTargetClass = &mut prevevent.Data.MegaMission.Target;
                        xTargetClass::operator_eq_2(
                            &raw mut (*(unsafe {
                                QueueClass_EventClass__256_::First(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_50,
                                    )),
                                )
                            }))
                            .Data
                            .MegaMission
                            .Target,
                            _tgt,
                        )
                    }) != 0))
                    && ((unsafe {
                        let _tgt: *mut xTargetClass = &mut prevevent.Data.MegaMission.Destination;
                        xTargetClass::operator_eq_2(
                            &raw mut (*(unsafe {
                                QueueClass_EventClass__256_::First(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_50,
                                    )),
                                )
                            }))
                            .Data
                            .MegaMission
                            .Destination,
                            _tgt,
                        )
                    }) != 0)
                {
                    datasize = (::std::mem::size_of::<xTargetClass>() as i32);
                    storedsize = datasize;
                    numunits.postfix_inc();
                    missiondup = true;
                } else {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Print_Events_28)) {
                        (unsafe {
                            libc::printf(c"  New MEGAMISSION run:\n".as_ptr() as *const libc::c_char)
                        });
                    }
                    (*unitsptr) = numunits;
                    unitsptr = (buf as *mut u8)
                        .offset((size) as isize)
                        .offset((::std::mem::size_of::<EventClass_EventType>()) as isize);
                    storedsize = ((storedsize as usize)
                        .wrapping_add((::std::mem::size_of::<u8>() as usize)))
                        as i32;
                    numunits = 1_u8;
                    missiondup = false;
                }
            } else {
                (*unitsptr) = numunits;
                unitsptr = std::ptr::null_mut();
                numunits = 0_u8;
                missiondup = false;
            }
        } else if ((eventtype as i32) == (EventClass_EventType_MEGAMISSION as i32)) {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Print_Events_28)) {
                (unsafe {
                    libc::printf(c"  New MEGAMISSION run:\n".as_ptr() as *const libc::c_char)
                });
            }
            unitsptr = (buf as *mut u8)
                .offset((size) as isize)
                .offset((::std::mem::size_of::<EventClass_EventType>()) as isize);
            storedsize =
                ((storedsize as usize).wrapping_add((::std::mem::size_of::<u8>() as usize))) as i32;
            numunits = 1_u8;
            missiondup = false;
        }
        if (((size) + (storedsize)) > (bufsize)) {
            break;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).CommProtocol as i32)
            == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
        {
            (*(unsafe {
                QueueClass_EventClass__256_::First(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                )
            }))
            .Frame =
                (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) + (frame_delay))
                    as u32)
                    .wrapping_add(
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20))
                            .FrameSendRate)
                            .wrapping_sub(1_u32)),
                    ))
                .wrapping_div(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate,
                ))
                .wrapping_mul(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate,
                );
        } else {
            (*(unsafe {
                QueueClass_EventClass__256_::First(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                )
            }))
            .Frame = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) + (frame_delay))
                as u32);
        }
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        }))
        .ID = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11))).ID;
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        }))
        .IsExecuted = 0_u32;
        if !((unsafe {
            QueueClass_EventClass__16384_::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                (unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                    )
                }),
            )
        }) != 0)
        {
            break;
        }
        'switch: {
            match { (eventtype as i32) } {
                __v if __v == ((EventClass_EventType_RESPONSE_TIME) as i32) => {
                    (*(((buf as *mut libc::c_char).offset((size) as isize))
                        as *mut EventClass_EventType)) = eventtype;
                    {
                        let mut __tmp_9 = {
                            ((buf as *mut libc::c_char)
                                .offset((size) as isize)
                                .offset((::std::mem::size_of::<EventClass_EventType>()) as isize)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_10 = {
                            ((&mut (*(unsafe {
                                QueueClass_EventClass__256_::First(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_50,
                                    )),
                                )
                            }))
                            .Data
                            .FrameInfo
                            .Delay as *mut u8)
                                as *const ::libc::c_void)
                        };
                        let mut __tmp_11 = { (datasize as usize) };
                        if __tmp_11 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, __tmp_11)
                        }
                        __tmp_9
                    };
                    size = ((size as usize).wrapping_add(
                        ((datasize as usize).wrapping_add(
                            (::std::mem::size_of::<EventClass_EventType>() as usize),
                        )),
                    )) as i32;
                    break 'switch;
                }
                __v if __v == ((EventClass_EventType_MEGAMISSION) as i32) => {
                    if missiondup {
                        (*unitsptr) = numunits;
                        {
                            let mut __tmp_12 = {
                                ((buf as *mut libc::c_char).offset((size) as isize)
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_13 = {
                                ((&mut (*(unsafe {
                                    QueueClass_EventClass__256_::First(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_50,
                                        )),
                                    )
                                }))
                                .Data
                                .MegaMission
                                .Whom as *mut xTargetClass)
                                    as *const ::libc::c_void)
                            };
                            let mut __tmp_14 = { (datasize as usize) };
                            if __tmp_14 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_13, __tmp_12, __tmp_14)
                            }
                            __tmp_12
                        };
                        size += datasize;
                    } else {
                        (*unitsptr) = numunits;
                        (*(((buf as *mut libc::c_char).offset((size) as isize))
                            as *mut EventClass_EventType)) = eventtype;
                        {
                            let mut __tmp_15 = {
                                ((buf as *mut libc::c_char)
                                    .offset((size) as isize)
                                    .offset(
                                        (::std::mem::size_of::<EventClass_EventType>()) as isize,
                                    )
                                    .offset((::std::mem::size_of::<u8>()) as isize)
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_16 = {
                                ((&mut (*(unsafe {
                                    QueueClass_EventClass__256_::First(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_50,
                                        )),
                                    )
                                }))
                                .Data
                                .MegaMission as *mut anon_38)
                                    as *const ::libc::c_void)
                            };
                            let mut __tmp_17 = { (datasize as usize) };
                            if __tmp_17 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_16, __tmp_15, __tmp_17)
                            }
                            __tmp_15
                        };
                        size = ((size as usize).wrapping_add(
                            (((datasize as usize).wrapping_add(
                                (::std::mem::size_of::<EventClass_EventType>() as usize),
                            ))
                            .wrapping_add((::std::mem::size_of::<u8>() as usize))),
                        )) as i32;
                    }
                    break 'switch;
                }
                __v if __v == ((EventClass_EventType_ADDPLAYER) as i32) => {
                    (*(((buf as *mut libc::c_char).offset((size) as isize))
                        as *mut EventClass_EventType)) = eventtype;
                    {
                        let mut __tmp_18 = {
                            ((buf as *mut libc::c_char)
                                .offset((size) as isize)
                                .offset((::std::mem::size_of::<EventClass_EventType>()) as isize)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_19 = {
                            ((&mut (*(unsafe {
                                QueueClass_EventClass__256_::First(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_50,
                                    )),
                                )
                            }))
                            .Data
                            .Variable
                            .Size as *mut u32)
                                as *const ::libc::c_void)
                        };
                        let mut __tmp_20 = { (datasize as usize) };
                        if __tmp_20 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_19, __tmp_18, __tmp_20)
                        }
                        __tmp_18
                    };
                    size = ((size as usize).wrapping_add(
                        ((datasize as usize).wrapping_add(
                            (::std::mem::size_of::<EventClass_EventType>() as usize),
                        )),
                    )) as i32;
                    {
                        let mut __tmp_21 = {
                            ((buf as *mut libc::c_char).offset((size) as isize)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_22 = {
                            ((*(unsafe {
                                QueueClass_EventClass__256_::First(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_50,
                                    )),
                                )
                            }))
                            .Data
                            .Variable
                            .Pointer)
                                .cast_const()
                        };
                        let mut __tmp_23 = {
                            ((*(unsafe {
                                QueueClass_EventClass__256_::First(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_50,
                                    )),
                                )
                            }))
                            .Data
                            .Variable
                            .Size as usize)
                        };
                        if __tmp_23 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_22, __tmp_21, __tmp_23)
                        }
                        __tmp_21
                    };
                    size = ((size as u32).wrapping_add(
                        (*(unsafe {
                            QueueClass_EventClass__256_::First(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_50,
                                )),
                            )
                        }))
                        .Data
                        .Variable
                        .Size,
                    )) as i32;
                    break 'switch;
                }
                _ => {
                    (*(((buf as *mut libc::c_char).offset((size) as isize))
                        as *mut EventClass_EventType)) = eventtype;
                    {
                        let mut __tmp_24 = {
                            ((buf as *mut libc::c_char)
                                .offset((size) as isize)
                                .offset((::std::mem::size_of::<EventClass_EventType>()) as isize)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_25 = {
                            ((&mut (*(unsafe {
                                QueueClass_EventClass__256_::First(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_50,
                                    )),
                                )
                            }))
                            .Data as *mut anon_32)
                                as *const ::libc::c_void)
                        };
                        let mut __tmp_26 = { (datasize as usize) };
                        if __tmp_26 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_25, __tmp_24, __tmp_26)
                        }
                        __tmp_24
                    };
                    size = ((size as usize).wrapping_add(
                        ((datasize as usize).wrapping_add(
                            (::std::mem::size_of::<EventClass_EventType>() as usize),
                        )),
                    )) as i32;
                    break 'switch;
                }
            }
        };
        num.postfix_inc();
        {
            let mut __tmp_27 = { ((&mut prevevent as *mut EventClass) as *mut ::libc::c_void) };
            let mut __tmp_28 = {
                ((unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
                    )
                }) as *const ::libc::c_void)
            };
            if ::std::mem::size_of::<EventClass>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_28,
                    __tmp_27,
                    ::std::mem::size_of::<EventClass>(),
                )
            }
            __tmp_27
        };
        (unsafe {
            QueueClass_EventClass__256_::Next(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_50)),
            )
        });
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Print_Events_28)) {
        (unsafe { libc::printf(c"\n".as_ptr() as *const libc::c_char) });
    }
    return (size);
}
pub unsafe fn Breakup_Receive_Packet_88(mut buf: *mut ::libc::c_void, mut bufsize: i32) -> i32 {
    let mut count: i32 = 0;
    'switch: {
        match { ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).CommProtocol as i32) }
        {
            __v if __v == ((CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP) as i32) => {
                count = (unsafe { Extract_Uncompressed_Events_96(buf, bufsize) });
                break 'switch;
            }
            _ => {
                count = (unsafe { Extract_Compressed_Events_97(buf, bufsize) });
                break 'switch;
            }
        }
    };
    return (count);
}
pub unsafe fn Extract_Uncompressed_Events_96(
    mut buf: *mut ::libc::c_void,
    mut bufsize: i32,
) -> i32 {
    let mut count: i32 = 0;
    let mut pos: i32 = 0;
    let mut leftover: i32 = bufsize;
    let mut event: *mut EventClass = std::ptr::null_mut();
    'loop_: while ((leftover as usize) >= (::std::mem::size_of::<EventClass>())) {
        (unsafe {
            KeyboardClass::Check(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))
                    .cast_const()),
            )
        });
        event = (((buf as *mut libc::c_char).offset((pos) as isize)) as *mut EventClass);
        if (((*event).Type as i32) != (EventClass_EventType_FRAMESYNC as i32)) {
            (*event).IsExecuted = 0_u32;
            if (((*event).Type as i32) == (EventClass_EventType_ADDPLAYER as i32)) {
                (*event).Data.Variable.Pointer = (Box::leak(
                    (0..((*event).Data.Variable.Size as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                ) as *mut ::libc::c_void);
                {
                    let mut __tmp_29 = { (*event).Data.Variable.Pointer };
                    let mut __tmp_30 = {
                        ((buf as *mut libc::c_char)
                            .offset((::std::mem::size_of::<EventClass>()) as isize)
                            as *const ::libc::c_void)
                    };
                    let mut __tmp_31 = { ((*event).Data.Variable.Size as usize) };
                    if __tmp_31 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_30, __tmp_29, __tmp_31)
                    }
                    __tmp_29
                };
                pos = ((pos as u32).wrapping_add((*event).Data.Variable.Size)) as i32;
                leftover = ((leftover as u32).wrapping_sub((*event).Data.Variable.Size)) as i32;
            }
            if !((unsafe {
                QueueClass_EventClass__16384_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                    &(*event),
                )
            }) != 0)
            {
                if (((*event).Type as i32) == (EventClass_EventType_ADDPLAYER as i32)) {
                    {
                        let __p = (*event).Data.Variable.Pointer;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<()>(),
                            )))
                        }
                    };
                }
                return (-1_i32);
            }
            count.postfix_inc();
        }
        pos = ((pos as usize).wrapping_add((::std::mem::size_of::<EventClass>() as usize))) as i32;
        leftover = ((leftover as usize)
            .wrapping_sub((::std::mem::size_of::<EventClass>() as usize)))
            as i32;
    }
    return (count);
}
pub unsafe fn Extract_Compressed_Events_97(mut buf: *mut ::libc::c_void, mut bufsize: i32) -> i32 {
    let mut pos: i32 = 0;
    let mut leftover: i32 = bufsize;
    let mut event: *mut EventClass = std::ptr::null_mut();
    let mut count: i32 = 0;
    let mut datasize: i32 = 0;
    object_unsafe!(eventdata, EventClass);
    let mut numunits: u8 = 0_u8;
    {
        let mut __tmp_32 = { ((&mut eventdata as *mut EventClass) as *mut ::libc::c_void) };
        let byte_0 = __tmp_32 as *mut u8;
        for offset in 0..::std::mem::size_of::<EventClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_32
    };
    datasize = (((((::std::mem::offset_of!(EventClass, Data) as usize)
        .wrapping_add((::std::mem::size_of::<anon_46>() as usize))) as usize)
        .wrapping_sub((::std::mem::size_of::<EventClass_EventType>() as usize)))
        as i32);
    event = (((buf as *mut libc::c_char).offset((pos) as isize)) as *mut EventClass);
    'loop_: while ((leftover)
        >= ((datasize) + (::std::mem::size_of::<EventClass_EventType>() as i32)))
    {
        (unsafe {
            KeyboardClass::Check(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))
                    .cast_const()),
            )
        });
        if (((*event).Type as i32) != (EventClass_EventType_FRAMESYNC as i32)) {
            if (((*event).Type as i32) == (EventClass_EventType_FRAMEINFO as i32)) {
                eventdata.Frame = (*event).Frame;
                eventdata.ID = (*event).ID;
                pos = ((pos as usize).wrapping_add(
                    (((::std::mem::offset_of!(EventClass, Data) as usize)
                        .wrapping_sub((::std::mem::size_of::<EventClass_EventType>() as usize)))
                        as usize),
                )) as i32;
                leftover = ((leftover as usize).wrapping_sub(
                    (((::std::mem::offset_of!(EventClass, Data) as usize)
                        .wrapping_sub((::std::mem::size_of::<EventClass_EventType>() as usize)))
                        as usize),
                )) as i32;
            } else if (((*event).Type as i32) == (EventClass_EventType_MEGAMISSION as i32)) {
                numunits = (*((buf as *mut u8)
                    .offset((pos) as isize)
                    .offset((::std::mem::size_of::<EventClass_EventType>()) as isize)));
                pos = ((pos as usize).wrapping_add((::std::mem::size_of::<u8>() as usize))) as i32;
                leftover = ((leftover as usize)
                    .wrapping_sub((::std::mem::size_of::<u8>() as usize)))
                    as i32;
            }
            {
                let mut __tmp_33 =
                    { ((&mut eventdata.Data as *mut anon_32) as *mut ::libc::c_void) };
                let byte_0 = __tmp_33 as *mut u8;
                for offset in 0..::std::mem::size_of::<anon_32>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_33
            };
            eventdata.Type = (*event).Type;
            datasize = ((*std::cell::LazyCell::force_mut(&mut *&raw mut EventLength_30))
                [(eventdata.Type) as usize] as i32);
            'switch: {
                match { (eventdata.Type as i32) } {
                    __v if __v == ((EventClass_EventType_RESPONSE_TIME) as i32) => {
                        {
                            let mut __tmp_34 = {
                                ((&mut eventdata.Data.FrameInfo.Delay as *mut u8)
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_35 = {
                                ((buf as *mut libc::c_char).offset((pos) as isize).offset(
                                    (::std::mem::size_of::<EventClass_EventType>()) as isize,
                                ) as *const ::libc::c_void)
                            };
                            let mut __tmp_36 = { (datasize as usize) };
                            if __tmp_36 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_35, __tmp_34, __tmp_36)
                            }
                            __tmp_34
                        };
                        break 'switch;
                    }
                    __v if __v == ((EventClass_EventType_ADDPLAYER) as i32) => {
                        {
                            let mut __tmp_37 = {
                                ((&mut eventdata.Data.Variable.Size as *mut u32)
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_38 = {
                                ((buf as *mut libc::c_char).offset((pos) as isize).offset(
                                    (::std::mem::size_of::<EventClass_EventType>()) as isize,
                                ) as *const ::libc::c_void)
                            };
                            let mut __tmp_39 = { (datasize as usize) };
                            if __tmp_39 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_38, __tmp_37, __tmp_39)
                            }
                            __tmp_37
                        };
                        eventdata.Data.Variable.Pointer = (Box::leak(
                            (0..(eventdata.Data.Variable.Size as usize))
                                .map(|_| (0 as libc::c_char))
                                .collect::<Box<[libc::c_char]>>(),
                        )
                            as *mut ::libc::c_void);
                        {
                            let mut __tmp_40 = { eventdata.Data.Variable.Pointer };
                            let mut __tmp_41 = {
                                ((buf as *mut libc::c_char)
                                    .offset((pos) as isize)
                                    .offset(
                                        (::std::mem::size_of::<EventClass_EventType>()) as isize,
                                    )
                                    .offset((datasize) as isize)
                                    as *const ::libc::c_void)
                            };
                            let mut __tmp_42 = { (eventdata.Data.Variable.Size as usize) };
                            if __tmp_42 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_41, __tmp_40, __tmp_42)
                            }
                            __tmp_40
                        };
                        pos = ((pos as u32).wrapping_add(eventdata.Data.Variable.Size)) as i32;
                        leftover =
                            ((leftover as u32).wrapping_sub(eventdata.Data.Variable.Size)) as i32;
                        break 'switch;
                    }
                    __v if __v == ((EventClass_EventType_MEGAMISSION) as i32) => {
                        {
                            let mut __tmp_43 = {
                                ((&mut eventdata.Data.MegaMission as *mut anon_38)
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_44 = {
                                ((buf as *mut libc::c_char).offset((pos) as isize).offset(
                                    (::std::mem::size_of::<EventClass_EventType>()) as isize,
                                ) as *const ::libc::c_void)
                            };
                            let mut __tmp_45 = { (datasize as usize) };
                            if __tmp_45 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_44, __tmp_43, __tmp_45)
                            }
                            __tmp_43
                        };
                        if ((numunits as i32) > (1)) {
                            pos = ((pos as usize).wrapping_add(
                                ((datasize as usize).wrapping_add(
                                    (::std::mem::size_of::<EventClass_EventType>() as usize),
                                )),
                            )) as i32;
                            leftover = ((leftover as usize).wrapping_sub(
                                ((datasize as usize).wrapping_add(
                                    (::std::mem::size_of::<EventClass_EventType>() as usize),
                                )),
                            )) as i32;
                            datasize = (::std::mem::size_of::<xTargetClass>() as i32);
                            'loop_: while (numunits != 0) {
                                (unsafe {
                                    KeyboardClass::Check(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Keyboard_24,
                                        ))
                                        .cast_const()),
                                    )
                                });
                                if !((unsafe {
                                    QueueClass_EventClass__16384_::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut DoList_51,
                                        )),
                                        &eventdata,
                                    )
                                }) != 0)
                                {
                                    return (-1_i32);
                                }
                                count.postfix_inc();
                                numunits.postfix_dec();
                                {
                                    let mut __tmp_46 = {
                                        ((&mut eventdata.Data.MegaMission.Whom as *mut xTargetClass)
                                            as *mut ::libc::c_void)
                                    };
                                    let mut __tmp_47 = {
                                        ((buf as *mut libc::c_char).offset((pos) as isize)
                                            as *const ::libc::c_void)
                                    };
                                    let mut __tmp_48 = { (datasize as usize) };
                                    if __tmp_48 != 0 {
                                        ::std::ptr::copy_nonoverlapping(
                                            __tmp_47, __tmp_46, __tmp_48,
                                        )
                                    }
                                    __tmp_46
                                };
                                if ((numunits as i32) == (1)) {
                                    datasize = ((datasize as usize).wrapping_sub(
                                        (::std::mem::size_of::<EventClass_EventType>() as usize),
                                    )) as i32;
                                    break;
                                } else {
                                    pos += datasize;
                                    leftover -= datasize;
                                }
                            }
                        }
                        break 'switch;
                    }
                    _ => {
                        {
                            let mut __tmp_49 =
                                { ((&mut eventdata.Data as *mut anon_32) as *mut ::libc::c_void) };
                            let mut __tmp_50 = {
                                ((buf as *mut libc::c_char).offset((pos) as isize).offset(
                                    (::std::mem::size_of::<EventClass_EventType>()) as isize,
                                ) as *const ::libc::c_void)
                            };
                            let mut __tmp_51 = { (datasize as usize) };
                            if __tmp_51 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_50, __tmp_49, __tmp_51)
                            }
                            __tmp_49
                        };
                        break 'switch;
                    }
                }
            };
            if !((unsafe {
                QueueClass_EventClass__16384_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                    &eventdata,
                )
            }) != 0)
            {
                if ((eventdata.Type as i32) == (EventClass_EventType_ADDPLAYER as i32)) {
                    {
                        let __p = eventdata.Data.Variable.Pointer;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<()>(),
                            )))
                        }
                    };
                }
                return (-1_i32);
            }
            count.postfix_inc();
            pos = ((pos as usize).wrapping_add(
                ((datasize as usize)
                    .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize))),
            )) as i32;
            leftover = ((leftover as usize).wrapping_sub(
                ((datasize as usize)
                    .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize))),
            )) as i32;
            if (leftover != 0) {
                event = (((buf as *mut libc::c_char).offset((pos) as isize)) as *mut EventClass);
                datasize = ((*std::cell::LazyCell::force_mut(&mut *&raw mut EventLength_30))
                    [((*event).Type) as usize] as i32);
                if (((*event).Type as i32) == (EventClass_EventType_MEGAMISSION as i32)) {
                    datasize = ((datasize as usize)
                        .wrapping_add((::std::mem::size_of::<u8>() as usize)))
                        as i32;
                }
            }
        } else {
            pos = ((pos as usize).wrapping_add(
                ((datasize as usize)
                    .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize))),
            )) as i32;
            leftover = ((leftover as usize).wrapping_sub(
                ((datasize as usize)
                    .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize))),
            )) as i32;
            event = (((buf as *mut libc::c_char).offset((pos) as isize)) as *mut EventClass);
            datasize = (((((::std::mem::offset_of!(EventClass, Data) as usize)
                .wrapping_add((::std::mem::size_of::<anon_46>() as usize)))
                as usize)
                .wrapping_sub((::std::mem::size_of::<EventClass_EventType>() as usize)))
                as i32);
        }
    }
    return (count);
}
pub unsafe fn Execute_DoList_67(
    mut max_houses: i32,
    mut base_house: HousesType,
    mut net: *mut ConnManClass,
    mut skip_crc: *mut CDTimerClass_FrameTimerClass_,
    mut their_frame: *mut i32,
    mut their_sent: *mut u16,
    mut their_recv: *mut u16,
) -> i32 {
    let mut house: HousesType = (0 as libc::c_char);
    let mut hptr: *mut HouseClass = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    let mut index: i32 = 0_i32;
    let mut check_crc: i32 = 0_i32;
    (unsafe { Check_Mirror_98() });
    i = 0;
    'loop_: while ((i) < (max_houses)) {
        'for_body: {
            house = (((i) + (base_house as i32)) as HousesType);
            hptr = (unsafe { HouseClass::As_Pointer(house) });
            if !(!(hptr).is_null()) {
                break 'for_body;
            }
            if !((*hptr).IsHuman) {
                break 'for_body;
            }
            j = 0;
            'loop_: while ((j)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)).Count))
            {
                'for_body: {
                    if !(net).is_null() {
                        (unsafe { Update_Queue_Mono_70(net, 6) });
                    }
                    if ((((*(unsafe {
                        QueueClass_EventClass__16384_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                            j,
                        )
                    }))
                    .ID) == ((*hptr).ID))
                        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) as u32)
                            >= ((*(unsafe {
                                QueueClass_EventClass__16384_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_51,
                                    )),
                                    j,
                                )
                            }))
                            .Frame)))
                        && (!((*(unsafe {
                            QueueClass_EventClass__16384_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DoList_51,
                                )),
                                j,
                            )
                        }))
                        .IsExecuted
                            != 0))
                    {
                        if (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) as u32)
                            > ((*(unsafe {
                                QueueClass_EventClass__16384_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_51,
                                    )),
                                    j,
                                )
                            }))
                            .Frame))
                            && (((*(unsafe {
                                QueueClass_EventClass__16384_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_51,
                                    )),
                                    j,
                                )
                            }))
                            .Type as i32)
                                != (EventClass_EventType_FRAMEINFO as i32)))
                            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type
                                as i32)
                                != (GameType_GAME_NORMAL as i32)))
                            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type
                                as i32)
                                != (GameType_GAME_SKIRMISH as i32))
                        {
                            (unsafe {
                                Dump_Packet_Too_Late_Stuff_99(
                                    (&mut (*(unsafe {
                                        QueueClass_EventClass__16384_::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut DoList_51,
                                            )),
                                            j,
                                        )
                                    })) as *mut EventClass),
                                    net,
                                    their_frame,
                                    their_sent,
                                    their_recv,
                                )
                            });
                            {
                                let mut __tmp_52: WWMessageBox = <WWMessageBox>::zero_init();
                                (unsafe {
                                    WWMessageBox::Process_2(
                                        &mut (*{
                                            WWMessageBox::construct(&raw mut __tmp_52, 0);
                                            &mut __tmp_52
                                        }),
                                        268,
                                        0,
                                        0,
                                        0,
                                        false,
                                    )
                                })
                            };
                            return (0);
                        }
                        if (((*(unsafe {
                            QueueClass_EventClass__16384_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DoList_51,
                                )),
                                j,
                            )
                        }))
                        .Type as i32)
                            == (EventClass_EventType_EXIT as i32))
                            || (((*(unsafe {
                                QueueClass_EventClass__16384_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_51,
                                    )),
                                    j,
                                )
                            }))
                            .Type as i32)
                                == (EventClass_EventType_OPTIONS as i32))
                        {
                            if (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Debug_Print_Events_28,
                            )) {
                                if (((*(unsafe {
                                    QueueClass_EventClass__16384_::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut DoList_51,
                                        )),
                                        j,
                                    )
                                }))
                                .Type as i32)
                                    == (EventClass_EventType_EXIT as i32))
                                {
                                    (unsafe {
                                        libc:: printf ( c"(%d) Executing EXIT, ID:%d (%s), EvFrame:%d\n" .as_ptr() as *const libc::c_char , ( (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) ) , ( ( ( * ( unsafe { QueueClass_EventClass__16384_ :: operator_index ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)) , j , ) } ) ) . ID as i32 ) ) , ( ( * ( ( unsafe { HouseClass::As_Pointer ( ( ( ( ( * ( unsafe { QueueClass_EventClass__16384_ :: operator_index ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)) , j , ) } ) ) . ID ) ) as HousesType ) , ) } ) ) ) . IniName .as_mut_ptr() ) , ( ( ( * ( unsafe { QueueClass_EventClass__16384_ :: operator_index ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)) , j , ) } ) ) . Frame as i32 ) ) , )
                                    });
                                }
                            }
                            if (((*(unsafe {
                                QueueClass_EventClass__16384_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_51,
                                    )),
                                    j,
                                )
                            }))
                            .ID) == ((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_11,
                            )))
                            .ID))
                            {
                                (unsafe {
                                    EventClass::Execute(
                                        &raw mut (*(unsafe {
                                            QueueClass_EventClass__16384_::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut DoList_51,
                                                )),
                                                j,
                                            )
                                        })),
                                    )
                                });
                            } else if (((*(unsafe {
                                QueueClass_EventClass__16384_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_51,
                                    )),
                                    j,
                                )
                            }))
                            .Type as i32)
                                == (EventClass_EventType_EXIT as i32))
                            {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20))
                                    .Type as i32)
                                    == (GameType_GAME_MODEM as i32))
                                    || (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_20,
                                    ))
                                    .Type as i32)
                                        == (GameType_GAME_NULL_MODEM as i32))
                                {
                                } else if ((((((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_20,
                                ))
                                .Type as i32)
                                    == (GameType_GAME_IPX as i32))
                                    || (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_20,
                                    ))
                                    .Type as i32)
                                        == (GameType_GAME_INTERNET as i32)))
                                    || (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_20,
                                    ))
                                    .Type as i32)
                                        == (GameType_GAME_TEN as i32)))
                                    || (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_20,
                                    ))
                                    .Type as i32)
                                        == (GameType_GAME_MPATH as i32)))
                                    && (!(net).is_null())
                                {
                                    index = (unsafe {
                                        ConnManClass::Connection_Index(
                                            &raw const (*(net).cast_const()),
                                            (house as i32),
                                        )
                                    });
                                    if ((index) != (-1_i32)) {
                                        k = index;
                                        'loop_: while ((k)
                                            < ((unsafe {
                                                ConnManClass::Num_Connections(
                                                    &raw const (*(net).cast_const()),
                                                )
                                            }) - (1)))
                                        {
                                            'for_body: {
                                                (*their_frame.offset((k) as isize)) =
                                                    (*their_frame.offset(((k) + (1)) as isize));
                                                (*their_sent.offset((k) as isize)) =
                                                    (*their_sent.offset(((k) + (1)) as isize));
                                                (*their_recv.offset((k) as isize)) =
                                                    (*their_recv.offset(((k) + (1)) as isize));
                                            }
                                            k.postfix_inc();
                                        }
                                        if (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_20,
                                        ))
                                        .Type as i32)
                                            == (GameType_GAME_IPX as i32))
                                            || (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Session_20,
                                            ))
                                            .Type
                                                as i32)
                                                == (GameType_GAME_INTERNET as i32))
                                        {
                                            (unsafe { Destroy_Connection_92((house as i32), 0) });
                                        }
                                    }
                                }
                                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20))
                                    .Play
                                    != 0)
                                    && (((*(unsafe {
                                        QueueClass_EventClass__16384_::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut DoList_51,
                                            )),
                                            j,
                                        )
                                    }))
                                    .Type as i32)
                                        == (EventClass_EventType_EXIT as i32))
                                {
                                    (*hptr).IsHuman = false;
                                    (*hptr).IQ =
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_22))
                                            .MaxIQ;
                                    (unsafe { HouseClass::Computer_Paranoid(&raw mut (*hptr)) });
                                    (unsafe {
                                        strcpy_100(
                                            (*hptr).IniName.as_mut_ptr(),
                                            (unsafe { Text_String_101(294) }),
                                        )
                                    });
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20))
                                        .NumPlayers
                                        .postfix_dec();
                                }
                            }
                        } else if (((*(unsafe {
                            QueueClass_EventClass__16384_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DoList_51,
                                )),
                                j,
                            )
                        }))
                        .Type as i32)
                            == (EventClass_EventType_FRAMEINFO as i32))
                        {
                            if (!(!(skip_crc).is_null()))
                                || ((unsafe {
                                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*skip_crc))
                                }) == (0_u32))
                            {
                                check_crc = 1;
                            } else {
                                check_crc = 0;
                            }
                            if ((check_crc != 0)
                                && (((*(unsafe {
                                    QueueClass_EventClass__16384_::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut DoList_51,
                                        )),
                                        j,
                                    )
                                }))
                                .Frame as i32)
                                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25))))
                                && (((*(unsafe {
                                    QueueClass_EventClass__16384_::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut DoList_51,
                                        )),
                                        j,
                                    )
                                }))
                                .Data
                                .FrameInfo
                                .Delay as i32)
                                    < (32))
                            {
                                index = ((((*(unsafe {
                                    QueueClass_EventClass__16384_::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut DoList_51,
                                        )),
                                        j,
                                    )
                                }))
                                .Frame as i32)
                                    - ((*(unsafe {
                                        QueueClass_EventClass__16384_::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut DoList_51,
                                            )),
                                            j,
                                        )
                                    }))
                                    .Data
                                    .FrameInfo
                                    .Delay as i32))
                                    & (31));
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CRC_55))
                                    [(index) as usize])
                                    != ((*(unsafe {
                                        QueueClass_EventClass__16384_::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut DoList_51,
                                            )),
                                            j,
                                        )
                                    }))
                                    .Data
                                    .FrameInfo
                                    .CRC))
                                {
                                    (unsafe {
                                        Print_CRCs_102(
                                            (&mut (*(unsafe {
                                                QueueClass_EventClass__16384_::operator_index(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut DoList_51,
                                                    )),
                                                    j,
                                                )
                                            }))
                                                as *mut EventClass),
                                        )
                                    });
                                    return (1);
                                }
                            }
                        } else {
                            (unsafe {
                                EventClass::Execute(
                                    &raw mut (*(unsafe {
                                        QueueClass_EventClass__16384_::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut DoList_51,
                                            )),
                                            j,
                                        )
                                    })),
                                )
                            });
                        }
                        (*(unsafe {
                            QueueClass_EventClass__16384_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DoList_51,
                                )),
                                j,
                            )
                        }))
                        .IsExecuted = 1_u32;
                    }
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    return (1);
}
pub unsafe fn Clean_DoList_68(mut net: *mut ConnManClass) {
    'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)).Count != 0) {
        (unsafe {
            KeyboardClass::Check(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))
                    .cast_const()),
            )
        });
        if !(net).is_null() {
            (unsafe { Update_Queue_Mono_70(net, 7) });
        }
        if (((*(unsafe {
            QueueClass_EventClass__16384_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
            )
        }))
        .IsExecuted)
            != 0)
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) as u32)
                > ((*(unsafe {
                    QueueClass_EventClass__16384_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                    )
                }))
                .Frame))
        {
            (unsafe {
                QueueClass_EventClass__16384_::Next(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                )
            });
        } else {
            break;
        }
    }
}
pub unsafe fn Queue_Record_66() {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    j = 0;
    i = 0;
    'loop_: while ((i) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)).Count)) {
        'for_body: {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25))
                == ((*(unsafe {
                    QueueClass_EventClass__16384_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                        i,
                    )
                }))
                .Frame as i32))
                && (!((*(unsafe {
                    QueueClass_EventClass__16384_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                        i,
                    )
                }))
                .IsExecuted
                    != 0))
            {
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        let _buf: *const ::libc::c_void = ((&mut j as *mut i32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        CCFileClass::Write(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).RecordFile,
            _buf,
            _size,
        )
    });
    i = 0;
    'loop_: while ((i) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)).Count)) {
        'for_body: {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25))
                == ((*(unsafe {
                    QueueClass_EventClass__16384_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                        i,
                    )
                }))
                .Frame as i32))
                && (!((*(unsafe {
                    QueueClass_EventClass__16384_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                        i,
                    )
                }))
                .IsExecuted
                    != 0))
            {
                (unsafe {
                    CCFileClass::Write(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20))
                            .RecordFile,
                        ((&mut (*(unsafe {
                            QueueClass_EventClass__16384_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DoList_51,
                                )),
                                i,
                            )
                        })) as *mut EventClass) as *const ::libc::c_void),
                        (::std::mem::size_of::<EventClass>() as i32),
                    )
                });
                j.postfix_dec();
            }
        }
        i.postfix_inc();
    }
}
pub unsafe fn Queue_Playback_63() {
    let mut numevents: i32 = 0_i32;
    object_unsafe!(event, EventClass);
    let mut i: i32 = 0_i32;
    let mut ok: i32 = 0_i32;
    let mut max_houses: i32 = 0_i32;
    let mut base_house: HousesType = (0 as libc::c_char);
    let mut key: i32 = 0_i32;
    let mut testframe: i32 = 0_i32;
    if ((unsafe {
        KeyboardClass::Check(
            &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))
                .cast_const()),
        )
    }) != 0)
    {
        key = ((unsafe {
            KeyboardClass::Get(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_24))),
            )
        }) as i32);
        if ((key) == (27))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Attract != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_26)) = false;
            return;
        }
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Attract != 0)
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) > (0)))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut mx_103))
            != (unsafe { Get_Mouse_X_105() }))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut my_104))
                != (unsafe { Get_Mouse_Y_106() })))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_26)) = false;
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut mx_103)) = (unsafe { Get_Mouse_X_105() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut my_104)) = (unsafe { Get_Mouse_Y_106() });
    (unsafe { Compute_Game_CRC_107() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CRC_55))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) & (31)) as usize] =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54));
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25))
        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).TrapPrintCRC))
    {
        (unsafe { Print_CRCs_102(std::ptr::null_mut()) });
        (unsafe { Prog_End_108(c"Queue_Playback reached CRC print frame".as_ptr(), true) });
        (unsafe { Emergency_Exit_109(0) });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) == (0))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
            != (GameType_GAME_NORMAL as i32))
    {
        return;
    }
    testframe = ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) as u32)
        .wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate)
                .wrapping_sub(1_u32)),
        ))
    .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate))
    .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).FrameSendRate))
        as i32);
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
            != (GameType_GAME_SKIRMISH as i32)))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).CommProtocol as i32)
            == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
    {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)) != (testframe)) {
            return;
        }
    }
    ok = 1;
    if (((unsafe {
        let _buf: *mut ::libc::c_void = ((&mut numevents as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        CCFileClass::Read(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).RecordFile,
            _buf,
            _size,
        )
    }) as usize)
        == (::std::mem::size_of::<i32>()))
    {
        i = 0;
        'loop_: while ((i) < (numevents)) {
            'for_body: {
                if (((unsafe {
                    CCFileClass::Read(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20))
                            .RecordFile,
                        ((&mut event as *mut EventClass) as *mut ::libc::c_void),
                        (::std::mem::size_of::<EventClass>() as i32),
                    )
                }) as usize)
                    == (::std::mem::size_of::<EventClass>()))
                {
                    event.IsExecuted = 0_u32;
                    (unsafe {
                        QueueClass_EventClass__16384_::Add(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_51)),
                            &event,
                        )
                    });
                } else {
                    ok = 0;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
    } else {
        ok = 0;
    }
    if !(ok != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_26)) = false;
        return;
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Type as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        max_houses = 1;
        base_house =
            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11))).Class).House;
    } else {
        max_houses = (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).MaxPlayers;
        base_house = HousesType_HOUSE_MULTI1;
    }
    if !((unsafe {
        Execute_DoList_67(
            max_houses,
            base_house,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    }) != 0)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_26)) = false;
        return;
    }
    (unsafe { Clean_DoList_68(std::ptr::null_mut()) });
}
static mut mx_103: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut my_104: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Compute_Game_CRC_107() {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut vessp: *mut VesselClass = std::ptr::null_mut();
    let mut infp: *mut InfantryClass = std::ptr::null_mut();
    let mut unitp: *mut UnitClass = std::ptr::null_mut();
    let mut bldgp: *mut BuildingClass = std::ptr::null_mut();
    let mut objp: *mut ObjectClass = std::ptr::null_mut();
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)) = 0_u32;
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            StubHeapClass_InfantryClass_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_12)),
            )
        }))
    {
        'for_body: {
            infp = ((unsafe {
                StubHeapClass_InfantryClass_::Active_Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_12)),
                    i,
                )
            }) as *mut InfantryClass);
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    ((((*infp).Coord as i32) + ((*infp).PrimaryFacing as i32)) as u32),
                )
            });
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    ((((*infp).Speed) + ((*infp).NavCom as i32)) as u32),
                )
            });
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    ((((*infp).Mission as i32) + ((*infp).TarCom as i32)) as u32),
                )
            });
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            StubHeapClass_UnitClass_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_13)),
            )
        }))
    {
        'for_body: {
            unitp = ((unsafe {
                StubHeapClass_UnitClass_::Active_Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_13)),
                    i,
                )
            }) as *mut UnitClass);
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    (((((*unitp).Coord as i32) + ((*unitp).PrimaryFacing as i32))
                        + ((*unitp).SecondaryFacing as i32)) as u32),
                )
            });
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            StubHeapClass_VesselClass_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_14)),
            )
        }))
    {
        'for_body: {
            vessp = ((unsafe {
                StubHeapClass_VesselClass_::Active_Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_14)),
                    i,
                )
            }) as *mut VesselClass);
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    ((((*vessp).Coord as i32) + ((*vessp).PrimaryFacing as i32)) as u32),
                )
            });
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    ((((*vessp).Speed) + ((*vessp).NavCom as i32)) as u32),
                )
            });
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    ((*vessp).Strength as u32),
                )
            });
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    ((((*vessp).Mission as i32) + ((*vessp).TarCom as i32)) as u32),
                )
            });
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            StubHeapClass_BuildingClass_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
            )
        }))
    {
        'for_body: {
            bldgp = ((unsafe {
                StubHeapClass_BuildingClass_::Active_Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                    i,
                )
            }) as *mut BuildingClass);
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    ((((*bldgp).Coord as i32) + ((*bldgp).PrimaryFacing as i32)) as u32),
                )
            });
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            StubHeapClass_HouseClass_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
            )
        }))
    {
        'for_body: {
            housep = ((unsafe {
                StubHeapClass_HouseClass_::Active_Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                    i,
                )
            }) as *mut HouseClass);
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    (((((*housep).Credits) + ((*housep).Power)) + ((*housep).Drain)) as u32),
                )
            });
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i) < (4)) {
        'for_body: {
            j = 0;
            'loop_: while ((j)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).Layer
                            [(i) as usize],
                    )
                }))
            {
                'for_body: {
                    objp = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                .Layer[(i) as usize],
                            j,
                        )
                    });
                    (unsafe {
                        Add_CRC_110(
                            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                                as *mut u32),
                            ((((*objp).Coord as i32)
                                + ((unsafe {
                                    ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                                }) as i32)) as u32),
                        )
                    });
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            LogicClass::Count(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_19)))
        }))
    {
        'for_body: {
            objp = (unsafe {
                LogicClass::operator_index(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_19)),
                    i,
                )
            });
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    ((((*objp).Coord as i32)
                        + ((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                            as i32)) as u32),
                )
            });
        }
        i.postfix_inc();
    }
    (unsafe {
        Add_CRC_110(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)) as *mut u32),
            (unsafe {
                RandomClass::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_23))
                        .RandomNumber,
                )
            }),
        )
    });
}
pub unsafe fn Add_CRC_110(mut crc: *mut u32, mut val: u32) {
    let mut hibit: i32 = 0_i32;
    if (((*crc) & (2147483648_u32)) != 0) {
        hibit = 1;
    } else {
        hibit = 0;
    }
    (*crc) <<= 1;
    (*crc) = (*crc).wrapping_add(val);
    (*crc) = (*crc).wrapping_add((hibit as u32));
}
pub unsafe fn Print_CRCs_102(mut ev: *mut EventClass) {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut infp: *mut InfantryClass = std::ptr::null_mut();
    let mut unitp: *mut UnitClass = std::ptr::null_mut();
    let mut vesselp: *mut VesselClass = std::ptr::null_mut();
    let mut bldgp: *mut BuildingClass = std::ptr::null_mut();
    let mut objp: *mut ObjectClass = std::ptr::null_mut();
    let mut fp: *mut ::libc::FILE = std::ptr::null_mut();
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    let mut house: HousesType = (0 as libc::c_char);
    let mut color: i32 = 0_i32;
    (unsafe { Mono_Clear_Screen_111() });
    (unsafe { Mono_Set_Cursor_83(0, 0) });
    fp = libc::fopen(c"OUT.TXT".as_ptr(), c"wt".as_ptr());
    if (fp).is_null() {
        return;
    }
    i = 0;
    'loop_: while ((i) < (32)) {
        'for_body: {
            (unsafe {
                libc::fprintf(
                    fp as *mut ::libc::FILE,
                    c"CRC[%d]=%x\n".as_ptr() as *const libc::c_char,
                    (i),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CRC_55))[(i) as usize]),
                )
            });
        }
        i.postfix_inc();
    }
    house = HousesType_HOUSE_MULTI1;
    'loop_: while ((house as i32) <= (HousesType_HOUSE_MULTI8 as i32)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)) = 0_u32;
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !(housep).is_null() {
                let mut actlike: HousesType = (*housep).ActLike;
                color = (*housep).RemapColor;
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"%s: IsHuman:%d  Color:%s  ID:%d  ActLike:%s\n".as_ptr()
                            as *const libc::c_char,
                        ((*housep).IniName.as_mut_ptr()),
                        ((*housep).IsHuman as i32),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorNames_56))
                            [(color) as usize]),
                        ((*housep).ID),
                        (unsafe {
                            HouseTypeClass::Name(
                                &raw const (*((*(unsafe { HouseClass::As_Pointer(actlike) }))
                                    .Class)
                                    .cast_const()),
                            )
                        }),
                    )
                });
                (unsafe {
                    Add_CRC_110(
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                            as *mut u32),
                        (((((*housep).Credits) + ((*housep).Power)) + ((*housep).Drain)) as u32),
                    )
                });
                (unsafe {
                    Mono_Printf_84(
                        c"House %s:%x\n".as_ptr(),
                        Box::new([
                            (unsafe {
                                HouseTypeClass::Name(&raw const (*((*housep).Class).cast_const()))
                            })
                            .into(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)).into(),
                        ]),
                    )
                });
            }
        }
        (unsafe {
            let _h: *mut HousesType = &mut house;
            operator_post_inc_10(_h, 0)
        });
    }
    house = HousesType_HOUSE_MULTI1;
    'loop_: while ((house as i32) <= (HousesType_HOUSE_MULTI8 as i32)) {
        'for_body: {
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !(housep).is_null() {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)) = 0_u32;
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"-------------------- %s Infantry -------------------\n".as_ptr()
                            as *const libc::c_char,
                        (unsafe {
                            HouseTypeClass::Name(&raw const (*((*housep).Class).cast_const()))
                        }),
                    )
                });
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        StubHeapClass_InfantryClass_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_12,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        infp = ((unsafe {
                            StubHeapClass_InfantryClass_::Active_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_12,
                                )),
                                i,
                            )
                        }) as *mut InfantryClass);
                        if (((unsafe { ObjectClass::Owner(&raw const (*infp)) }) as i32)
                            == (house as i32))
                        {
                            (unsafe {
                                Add_CRC_110(
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameCRC_54,
                                    )) as *mut u32),
                                    ((((*infp).Coord as i32) + ((*infp).PrimaryFacing as i32))
                                        as u32),
                                )
                            });
                            (unsafe {
                                Add_CRC_110(
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameCRC_54,
                                    )) as *mut u32),
                                    ((((*infp).Speed) + ((*infp).NavCom as i32)) as u32),
                                )
                            });
                            (unsafe {
                                Add_CRC_110(
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameCRC_54,
                                    )) as *mut u32),
                                    ((((*infp).Mission as i32) + ((*infp).TarCom as i32)) as u32),
                                )
                            });
                            (unsafe {
                                libc:: fprintf ( fp as *mut ::libc::FILE , c"COORD:%x   Facing:%d   Mission:%d   Type:%d   Tgt:%x Speed:%d NavCom:%x\n" .as_ptr() as *const libc::c_char , ( ( * infp ) . Coord ) , ( ( ( * infp ) . PrimaryFacing as i32 ) ) , ( ( ( unsafe { InfantryClass :: Get_Mission ( &raw const ( * ( infp ) .cast_const() ) , ) } ) as i32 ) ) , ( ( * ( * infp ) . Class ) . Type ) , ( ( unsafe { InfantryClass :: As_Target ( &raw const ( * ( infp ) .cast_const() ) , ) } ) ) , ( ( * infp ) . Speed ) , ( ( * infp ) . NavCom ) , )
                            });
                        }
                    }
                    i.postfix_inc();
                }
                (unsafe {
                    Mono_Printf_84(
                        c"%s Infantry:%x\n".as_ptr(),
                        Box::new([
                            (unsafe {
                                HouseTypeClass::Name(&raw const (*((*housep).Class).cast_const()))
                            })
                            .into(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)).into(),
                        ]),
                    )
                });
            }
        }
        (unsafe {
            let _h: *mut HousesType = &mut house;
            operator_post_inc_10(_h, 0)
        });
    }
    house = HousesType_HOUSE_MULTI1;
    'loop_: while ((house as i32) <= (HousesType_HOUSE_MULTI8 as i32)) {
        'for_body: {
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !(housep).is_null() {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)) = 0_u32;
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"-------------------- %s Units -------------------\n".as_ptr()
                            as *const libc::c_char,
                        (unsafe {
                            HouseTypeClass::Name(&raw const (*((*housep).Class).cast_const()))
                        }),
                    )
                });
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        StubHeapClass_UnitClass_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_13)),
                        )
                    }))
                {
                    'for_body: {
                        unitp = ((unsafe {
                            StubHeapClass_UnitClass_::Active_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_13,
                                )),
                                i,
                            )
                        }) as *mut UnitClass);
                        if (((unsafe { ObjectClass::Owner(&raw const (*unitp)) }) as i32)
                            == (house as i32))
                        {
                            (unsafe {
                                Add_CRC_110(
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameCRC_54,
                                    )) as *mut u32),
                                    (((((*unitp).Coord as i32) + ((*unitp).PrimaryFacing as i32))
                                        + ((*unitp).SecondaryFacing as i32))
                                        as u32),
                                )
                            });
                            (unsafe {
                                libc:: fprintf ( fp as *mut ::libc::FILE , c"COORD:%x   Facing:%d   Facing2:%d   Mission:%d   Type:%d   Tgt:%x\n" .as_ptr() as *const libc::c_char , ( ( * unitp ) . Coord ) , ( ( ( * unitp ) . PrimaryFacing as i32 ) ) , ( ( ( * unitp ) . SecondaryFacing as i32 ) ) , ( ( ( unsafe { UnitClass :: Get_Mission ( &raw const ( * ( unitp ) .cast_const() ) , ) } ) as i32 ) ) , ( ( * ( * unitp ) . Class ) . Type ) , ( ( unsafe { UnitClass :: As_Target ( &raw const ( * ( unitp ) .cast_const() ) , ) } ) ) , )
                            });
                        }
                    }
                    i.postfix_inc();
                }
                (unsafe {
                    Mono_Printf_84(
                        c"%s Units:%x\n".as_ptr(),
                        Box::new([
                            (unsafe {
                                HouseTypeClass::Name(&raw const (*((*housep).Class).cast_const()))
                            })
                            .into(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)).into(),
                        ]),
                    )
                });
            }
        }
        (unsafe {
            let _h: *mut HousesType = &mut house;
            operator_post_inc_10(_h, 0)
        });
    }
    house = HousesType_HOUSE_MULTI1;
    'loop_: while ((house as i32) <= (HousesType_HOUSE_MULTI8 as i32)) {
        'for_body: {
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !(housep).is_null() {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)) = 0_u32;
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"-------------------- %s Vessels -------------------\n".as_ptr()
                            as *const libc::c_char,
                        (unsafe {
                            HouseTypeClass::Name(&raw const (*((*housep).Class).cast_const()))
                        }),
                    )
                });
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        StubHeapClass_VesselClass_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_14)),
                        )
                    }))
                {
                    'for_body: {
                        vesselp = ((unsafe {
                            StubHeapClass_VesselClass_::Active_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Vessels_14,
                                )),
                                i,
                            )
                        }) as *mut VesselClass);
                        if (((unsafe { ObjectClass::Owner(&raw const (*vesselp)) }) as i32)
                            == (house as i32))
                        {
                            (unsafe {
                                Add_CRC_110(
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameCRC_54,
                                    )) as *mut u32),
                                    ((((*vesselp).Coord as i32) + ((*vesselp).PrimaryFacing as i32))
                                        as u32),
                                )
                            });
                            (unsafe {
                                Add_CRC_110(
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameCRC_54,
                                    )) as *mut u32),
                                    ((((*vesselp).Speed) + ((*vesselp).NavCom as i32)) as u32),
                                )
                            });
                            (unsafe {
                                Add_CRC_110(
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameCRC_54,
                                    )) as *mut u32),
                                    ((*vesselp).Strength as u32),
                                )
                            });
                            (unsafe {
                                Add_CRC_110(
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameCRC_54,
                                    )) as *mut u32),
                                    ((((*vesselp).Mission as i32) + ((*vesselp).TarCom as i32))
                                        as u32),
                                )
                            });
                            (unsafe {
                                libc:: fprintf ( fp as *mut ::libc::FILE , c"COORD:%x   Facing:%d   Mission:%d   Strength:%d Type:%d   Tgt:%x\n" .as_ptr() as *const libc::c_char , ( ( * vesselp ) . Coord ) , ( ( ( * vesselp ) . PrimaryFacing as i32 ) ) , ( ( ( unsafe { VesselClass :: Get_Mission ( &raw const ( * ( vesselp ) .cast_const() ) , ) } ) as i32 ) ) , ( ( * vesselp ) . Strength ) , ( ( * ( * vesselp ) . Class ) . Type ) , ( ( unsafe { VesselClass :: As_Target ( &raw const ( * ( vesselp ) .cast_const() ) , ) } ) ) , )
                            });
                        }
                    }
                    i.postfix_inc();
                }
                (unsafe {
                    Mono_Printf_84(
                        c"%s Vessels:%x\n".as_ptr(),
                        Box::new([
                            (unsafe {
                                HouseTypeClass::Name(&raw const (*((*housep).Class).cast_const()))
                            })
                            .into(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)).into(),
                        ]),
                    )
                });
            }
        }
        (unsafe {
            let _h: *mut HousesType = &mut house;
            operator_post_inc_10(_h, 0)
        });
    }
    house = HousesType_HOUSE_MULTI1;
    'loop_: while ((house as i32) <= (HousesType_HOUSE_MULTI8 as i32)) {
        'for_body: {
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !(housep).is_null() {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)) = 0_u32;
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"-------------------- %s Buildings -------------------\n".as_ptr()
                            as *const libc::c_char,
                        (unsafe {
                            HouseTypeClass::Name(&raw const (*((*housep).Class).cast_const()))
                        }),
                    )
                });
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        StubHeapClass_BuildingClass_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_15,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        bldgp = ((unsafe {
                            StubHeapClass_BuildingClass_::Active_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_15,
                                )),
                                i,
                            )
                        }) as *mut BuildingClass);
                        if (((unsafe { ObjectClass::Owner(&raw const (*bldgp)) }) as i32)
                            == (house as i32))
                        {
                            (unsafe {
                                Add_CRC_110(
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameCRC_54,
                                    )) as *mut u32),
                                    ((((*bldgp).Coord as i32) + ((*bldgp).PrimaryFacing as i32))
                                        as u32),
                                )
                            });
                            (unsafe {
                                libc::fprintf(
                                    fp as *mut ::libc::FILE,
                                    c"COORD:%x   Facing:%d   Mission:%d   Type:%d   Tgt:%x\n"
                                        .as_ptr()
                                        as *const libc::c_char,
                                    ((*bldgp).Coord),
                                    ((*bldgp).PrimaryFacing as i32),
                                    ((unsafe {
                                        BuildingClass::Get_Mission(
                                            &raw const (*(bldgp).cast_const()),
                                        )
                                    }) as i32),
                                    ((*(*bldgp).Class).Type),
                                    (unsafe {
                                        BuildingClass::As_Target(&raw const (*(bldgp).cast_const()))
                                    }),
                                )
                            });
                        }
                    }
                    i.postfix_inc();
                }
                (unsafe {
                    Mono_Printf_84(
                        c"%s Buildings:%x\n".as_ptr(),
                        Box::new([
                            (unsafe {
                                HouseTypeClass::Name(&raw const (*((*housep).Class).cast_const()))
                            })
                            .into(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)).into(),
                        ]),
                    )
                });
            }
        }
        (unsafe {
            let _h: *mut HousesType = &mut house;
            operator_post_inc_10(_h, 0)
        });
    }
    let mut animp: *mut AnimClass = std::ptr::null_mut();
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c"-------------------- Animations -------------------\n".as_ptr()
                as *const libc::c_char,
        )
    });
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            StubHeapClass_AnimClass_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_17)),
            )
        }))
    {
        'for_body: {
            animp = ((unsafe {
                StubHeapClass_AnimClass_::Active_Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_17)),
                    i,
                )
            }) as *mut AnimClass);
            (unsafe {
                libc::fprintf(
                    fp as *mut ::libc::FILE,
                    c"Target:%x OwnerHouse:%d Loops:%d\n".as_ptr() as *const libc::c_char,
                    ((*animp).xObject),
                    ((*animp).OwnerHouse),
                    ((*animp).Loops),
                )
            });
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)) = 0_u32;
    i = 0;
    'loop_: while ((i) < (4)) {
        'for_body: {
            (unsafe {
                libc::fprintf(
                    fp as *mut ::libc::FILE,
                    c">>>> MAP LAYER %d <<<<\n".as_ptr() as *const libc::c_char,
                    (i),
                )
            });
            j = 0;
            'loop_: while ((j)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18)).Layer
                            [(i) as usize],
                    )
                }))
            {
                'for_body: {
                    objp = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_18))
                                .Layer[(i) as usize],
                            j,
                        )
                    });
                    (unsafe {
                        Add_CRC_110(
                            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                                as *mut u32),
                            ((((*objp).Coord as i32)
                                + ((unsafe {
                                    ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                                }) as i32)) as u32),
                        )
                    });
                    (unsafe {
                        libc::fprintf(
                            fp as *mut ::libc::FILE,
                            c"Object %d: %x ".as_ptr() as *const libc::c_char,
                            (j),
                            ((*objp).Coord),
                        )
                    });
                    if (((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                        as i32)
                        == (RTTIType_RTTI_AIRCRAFT as i32))
                    {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Aircraft  (Type:%d) ".as_ptr() as *const libc::c_char,
                                (unsafe {
                                    AircraftClass::to_i32(
                                        &raw const (*(objp as *mut AircraftClass)),
                                    )
                                }),
                            )
                        });
                    } else if (((unsafe {
                        ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                    }) as i32)
                        == (RTTIType_RTTI_ANIM as i32))
                    {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Anim      (Type:%d) ".as_ptr() as *const libc::c_char,
                                (unsafe {
                                    AnimClass::to_i32(&raw const (*(objp as *mut AnimClass)))
                                }),
                            )
                        });
                    } else if (((unsafe {
                        ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                    }) as i32)
                        == (RTTIType_RTTI_BUILDING as i32))
                    {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Building  (Type:%d) ".as_ptr() as *const libc::c_char,
                                (unsafe {
                                    BuildingClass::to_i32(
                                        &raw const (*(objp as *mut BuildingClass)),
                                    )
                                }),
                            )
                        });
                    } else if (((unsafe {
                        ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                    }) as i32)
                        == (RTTIType_RTTI_BULLET as i32))
                    {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Bullet    (Type:%d) ".as_ptr() as *const libc::c_char,
                                (unsafe {
                                    BulletClass::to_i32(&raw const (*(objp as *mut BulletClass)))
                                }),
                            )
                        });
                    } else if (((unsafe {
                        ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                    }) as i32)
                        == (RTTIType_RTTI_INFANTRY as i32))
                    {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Infantry  (Type:%d) ".as_ptr() as *const libc::c_char,
                                (unsafe {
                                    InfantryClass::to_i32(
                                        &raw const (*(objp as *mut InfantryClass)),
                                    )
                                }),
                            )
                        });
                    } else if (((unsafe {
                        ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                    }) as i32)
                        == (RTTIType_RTTI_OVERLAY as i32))
                    {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Overlay   (Type:%d) ".as_ptr() as *const libc::c_char,
                                (unsafe {
                                    OverlayClass::to_i32(&raw const (*(objp as *mut OverlayClass)))
                                }),
                            )
                        });
                    } else if (((unsafe {
                        ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                    }) as i32)
                        == (RTTIType_RTTI_SMUDGE as i32))
                    {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Smudge    (Type:%d) ".as_ptr() as *const libc::c_char,
                                (unsafe {
                                    SmudgeClass::to_i32(&raw const (*(objp as *mut SmudgeClass)))
                                }),
                            )
                        });
                    } else if (((unsafe {
                        ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                    }) as i32)
                        == (RTTIType_RTTI_TEMPLATE as i32))
                    {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Template  (Type:%d) ".as_ptr() as *const libc::c_char,
                                (unsafe {
                                    TemplateClass::to_i32(
                                        &raw const (*(objp as *mut TemplateClass)),
                                    )
                                }),
                            )
                        });
                    } else if (((unsafe {
                        ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                    }) as i32)
                        == (RTTIType_RTTI_TERRAIN as i32))
                    {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Terrain   (Type:%d) ".as_ptr() as *const libc::c_char,
                                (unsafe {
                                    TerrainClass::to_i32(&raw const (*(objp as *mut TerrainClass)))
                                }),
                            )
                        });
                    } else if (((unsafe {
                        ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                    }) as i32)
                        == (RTTIType_RTTI_UNIT as i32))
                    {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Unit      (Type:%d) ".as_ptr() as *const libc::c_char,
                                (unsafe {
                                    UnitClass::to_i32(&raw const (*(objp as *mut UnitClass)))
                                }),
                            )
                        });
                    } else if (((unsafe {
                        ObjectClass::What_Am_I(&raw const (*(objp).cast_const()))
                    }) as i32)
                        == (RTTIType_RTTI_VESSEL as i32))
                    {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Vessel    (Type:%d) ".as_ptr() as *const libc::c_char,
                                (unsafe {
                                    VesselClass::to_i32(&raw const (*(objp as *mut VesselClass)))
                                }),
                            )
                        });
                    }
                    house = (unsafe { ObjectClass::Owner(&raw const (*(objp).cast_const())) });
                    if ((house as i32) != (HousesType_HOUSE_NONE as i32)) {
                        housep = (unsafe { HouseClass::As_Pointer(house) });
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Owner: %s\n".as_ptr() as *const libc::c_char,
                                ((*(*housep).Class).IniName.as_mut_ptr()),
                            )
                        });
                    } else {
                        (unsafe {
                            libc::fprintf(
                                fp as *mut ::libc::FILE,
                                c"Owner: NONE\n".as_ptr() as *const libc::c_char,
                            )
                        });
                    }
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        Mono_Printf_84(
            c"Map Layers:%x  \n".as_ptr(),
            Box::new([(*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)).into()]),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)) = 0_u32;
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c">>>> LOGIC LAYER <<<<\n".as_ptr() as *const libc::c_char,
        )
    });
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            LogicClass::Count(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_19)))
        }))
    {
        'for_body: {
            objp = (unsafe {
                LogicClass::operator_index(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_19)),
                    i,
                )
            });
            (unsafe {
                Add_CRC_110(
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54))
                        as *mut u32),
                    ((((*objp).Coord as i32)
                        + ((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                            as i32)) as u32),
                )
            });
            (unsafe {
                libc::fprintf(
                    fp as *mut ::libc::FILE,
                    c"Object %d: %x ".as_ptr() as *const libc::c_char,
                    (i),
                    ((*objp).Coord),
                )
            });
            if (((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) }) as i32)
                == (RTTIType_RTTI_AIRCRAFT as i32))
            {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Aircraft  (Type:%d) ".as_ptr() as *const libc::c_char,
                        (unsafe {
                            AircraftClass::to_i32(&raw const (*(objp as *mut AircraftClass)))
                        }),
                    )
                });
            } else if (((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                as i32)
                == (RTTIType_RTTI_ANIM as i32))
            {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Anim      (Type:%d) ".as_ptr() as *const libc::c_char,
                        (unsafe { AnimClass::to_i32(&raw const (*(objp as *mut AnimClass))) }),
                    )
                });
            } else if (((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                as i32)
                == (RTTIType_RTTI_BUILDING as i32))
            {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Building  (Type:%d) ".as_ptr() as *const libc::c_char,
                        (unsafe {
                            BuildingClass::to_i32(&raw const (*(objp as *mut BuildingClass)))
                        }),
                    )
                });
            } else if (((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                as i32)
                == (RTTIType_RTTI_BULLET as i32))
            {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Bullet    (Type:%d) ".as_ptr() as *const libc::c_char,
                        (unsafe { BulletClass::to_i32(&raw const (*(objp as *mut BulletClass))) }),
                    )
                });
            } else if (((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                as i32)
                == (RTTIType_RTTI_INFANTRY as i32))
            {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Infantry  (Type:%d) ".as_ptr() as *const libc::c_char,
                        (unsafe {
                            InfantryClass::to_i32(&raw const (*(objp as *mut InfantryClass)))
                        }),
                    )
                });
            } else if (((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                as i32)
                == (RTTIType_RTTI_OVERLAY as i32))
            {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Overlay   (Type:%d) ".as_ptr() as *const libc::c_char,
                        (unsafe {
                            OverlayClass::to_i32(&raw const (*(objp as *mut OverlayClass)))
                        }),
                    )
                });
            } else if (((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                as i32)
                == (RTTIType_RTTI_SMUDGE as i32))
            {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Smudge    (Type:%d) ".as_ptr() as *const libc::c_char,
                        (unsafe { SmudgeClass::to_i32(&raw const (*(objp as *mut SmudgeClass))) }),
                    )
                });
            } else if (((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                as i32)
                == (RTTIType_RTTI_TEMPLATE as i32))
            {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Template  (Type:%d) ".as_ptr() as *const libc::c_char,
                        (unsafe {
                            TemplateClass::to_i32(&raw const (*(objp as *mut TemplateClass)))
                        }),
                    )
                });
            } else if (((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                as i32)
                == (RTTIType_RTTI_TERRAIN as i32))
            {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Terrain   (Type:%d) ".as_ptr() as *const libc::c_char,
                        (unsafe {
                            TerrainClass::to_i32(&raw const (*(objp as *mut TerrainClass)))
                        }),
                    )
                });
            } else if (((unsafe { ObjectClass::What_Am_I(&raw const (*(objp).cast_const())) })
                as i32)
                == (RTTIType_RTTI_UNIT as i32))
            {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Unit      (Type:%d) ".as_ptr() as *const libc::c_char,
                        (unsafe { UnitClass::to_i32(&raw const (*(objp as *mut UnitClass))) }),
                    )
                });
            }
            house = (unsafe { ObjectClass::Owner(&raw const (*(objp).cast_const())) });
            if ((house as i32) != (HousesType_HOUSE_NONE as i32)) {
                housep = (unsafe { HouseClass::As_Pointer(house) });
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Owner: %s\n".as_ptr() as *const libc::c_char,
                        ((*(*housep).Class).IniName.as_mut_ptr()),
                    )
                });
            } else {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Owner: NONE\n".as_ptr() as *const libc::c_char,
                    )
                });
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        Mono_Printf_84(
            c"Logic:%x  \n".as_ptr(),
            Box::new([(*std::cell::LazyCell::force_mut(&mut *&raw mut GameCRC_54)).into()]),
        )
    });
    (unsafe {
        Mono_Printf_84(
            c"Random Number:%x  \n".as_ptr(),
            Box::new([((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_23))
                .RandomNumber
                .Seed)
                .into()]),
        )
    });
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c"\nRandom Number:%x\n".as_ptr() as *const libc::c_char,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_23))
                .RandomNumber
                .Seed),
        )
    });
    (unsafe {
        Mono_Printf_84(
            c"My Frame:%d  \n".as_ptr(),
            Box::new([(*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)).into()]),
        )
    });
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c"My Frame:%d\n".as_ptr() as *const libc::c_char,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)),
        )
    });
    if !(ev).is_null() {
        (unsafe {
            libc::fprintf(
                fp as *mut ::libc::FILE,
                c"\n".as_ptr() as *const libc::c_char,
            )
        });
        (unsafe {
            libc::fprintf(
                fp as *mut ::libc::FILE,
                c"Offending event:\n".as_ptr() as *const libc::c_char,
            )
        });
        (unsafe {
            libc::fprintf(
                fp as *mut ::libc::FILE,
                c"  Type:         %d\n".as_ptr() as *const libc::c_char,
                ((*ev).Type as i32),
            )
        });
        (unsafe {
            libc::fprintf(
                fp as *mut ::libc::FILE,
                c"  Frame:        %d\n".as_ptr() as *const libc::c_char,
                ((*ev).Frame as i32),
            )
        });
        (unsafe {
            libc::fprintf(
                fp as *mut ::libc::FILE,
                c"  ID:           %x\n".as_ptr() as *const libc::c_char,
                ((*ev).ID as i32),
            )
        });
        (unsafe {
            libc::fprintf(
                fp as *mut ::libc::FILE,
                c"  CRC:          %x\n".as_ptr() as *const libc::c_char,
                ((*ev).Data.FrameInfo.CRC),
            )
        });
        (unsafe {
            libc::fprintf(
                fp as *mut ::libc::FILE,
                c"  CommandCount: %d\n".as_ptr() as *const libc::c_char,
                ((*ev).Data.FrameInfo.CommandCount as i32),
            )
        });
        (unsafe {
            libc::fprintf(
                fp as *mut ::libc::FILE,
                c"  Delay:        %d\n".as_ptr() as *const libc::c_char,
                ((*ev).Data.FrameInfo.Delay as i32),
            )
        });
    }
    libc::fclose(fp);
}
pub unsafe fn Init_Queue_Mono_112(mut net: *mut ConnManClass) {
    net = net;
}
pub unsafe fn Update_Queue_Mono_70(mut net: *mut ConnManClass, mut flow_index: i32) {
    flow_index = flow_index;
    net = net;
}
pub unsafe fn Print_Framesync_Values_76(
    mut curframe: i32,
    mut max_ahead: u32,
    mut num_connections: i32,
    mut their_recv: *mut u16,
    mut their_sent: *mut u16,
    mut my_sent: u16,
) {
    curframe = curframe;
    max_ahead = max_ahead;
    num_connections = num_connections;
    their_recv = their_recv;
    their_sent = their_sent;
    my_sent = my_sent;
}
pub unsafe fn Dump_Packet_Too_Late_Stuff_99(
    mut event: *mut EventClass,
    mut net: *mut ConnManClass,
    mut their_frame: *mut i32,
    mut their_sent: *mut u16,
    mut their_recv: *mut u16,
) {
    let mut fp: *mut ::libc::FILE = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    let mut house: HousesType = (0 as libc::c_char);
    fp = libc::fopen(c"toolate.txt".as_ptr(), c"wt".as_ptr());
    if !(!(fp).is_null()) {
        return;
    }
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c"----------------- Event data: ----------------------\n".as_ptr()
                as *const libc::c_char,
        )
    });
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c"Type:       %s\n".as_ptr() as *const libc::c_char,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut EventNames_31))
                [((*event).Type) as usize]),
        )
    });
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c"Frame:      %d\n".as_ptr() as *const libc::c_char,
            ((*event).Frame as i32),
        )
    });
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c"ID:         %d\n".as_ptr() as *const libc::c_char,
            ((*event).ID as i32),
        )
    });
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            PlayerVectorClass::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).Players,
            )
        }))
    {
        'for_body: {
            if (((*event).ID as i32)
                == ((*(unsafe {
                    PlayerVectorClass::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20))
                            .Players,
                        i,
                    )
                }))
                .Player
                .ID as i32))
            {
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"Player\'s Name: %s".as_ptr() as *const libc::c_char,
                        ((*(unsafe {
                            PlayerVectorClass::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_20,
                                ))
                                .Players,
                                i,
                            )
                        }))
                        .Name
                        .as_mut_ptr()),
                    )
                });
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c"\n".as_ptr() as *const libc::c_char,
        )
    });
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c"--------------------- My data: ---------------------\n".as_ptr()
                as *const libc::c_char,
        )
    });
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c"My Frame:%d\n".as_ptr() as *const libc::c_char,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_25)),
        )
    });
    (unsafe {
        libc::fprintf(
            fp as *mut ::libc::FILE,
            c"My MaxAhead:%d\n".as_ptr() as *const libc::c_char,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_20)).MaxAhead),
        )
    });
    if !(net).is_null() {
        (unsafe {
            libc::fprintf(
                fp as *mut ::libc::FILE,
                c"-------------------- Frame Stats: ------------------\n".as_ptr()
                    as *const libc::c_char,
            )
        });
        (unsafe {
            libc::fprintf(
                fp as *mut ::libc::FILE,
                c"Name          ID  TheirFrame  TheirSent  TheirRecv\n".as_ptr()
                    as *const libc::c_char,
            )
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }))
        {
            'for_body: {
                house =
                    ((unsafe { ConnManClass::Connection_ID(&raw const (*(net).cast_const()), i) })
                        as HousesType);
                (unsafe {
                    libc::fprintf(
                        fp as *mut ::libc::FILE,
                        c"%12s  %2d    %6d      %6d      %6d\n".as_ptr() as *const libc::c_char,
                        ((*(unsafe { HouseClass::As_Pointer(house) }))
                            .IniName
                            .as_mut_ptr()),
                        (unsafe {
                            ConnManClass::Connection_ID(&raw const (*(net).cast_const()), i)
                        }),
                        (*their_frame.offset((i) as isize)),
                        ((*their_sent.offset((i) as isize)) as i32),
                        ((*their_recv.offset((i) as isize)) as i32),
                    )
                });
            }
            i.postfix_inc();
        }
    }
    libc::fclose(fp);
}
pub unsafe fn Check_Mirror_98() {}
impl DefaultConstructibleUnsafe for EventClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("EventClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for QueueClass_EventClass__16384_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("QueueClass_EventClass__16384_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for QueueClass_EventClass__256_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("QueueClass_EventClass__256_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for StubHeapClass_AnimClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("StubHeapClass_AnimClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for StubHeapClass_BuildingClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("StubHeapClass_BuildingClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for StubHeapClass_HouseClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("StubHeapClass_HouseClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for StubHeapClass_InfantryClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("StubHeapClass_InfantryClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for StubHeapClass_UnitClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("StubHeapClass_UnitClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for StubHeapClass_VesselClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("StubHeapClass_VesselClass_::default_constructor is never defined")
    }
}
impl WeaklyEqualityComparableWithUnsafe for xTargetClass {
    unsafe fn equal(this: *const Self, tgt: *const Self) -> bool {
        ((xTargetClass::operator_eq_3(this, tgt)) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const GameCRC_54);
    std::cell::LazyCell::force(&*&raw const CRC_55);
    std::cell::LazyCell::force(&*&raw const ColorNames_56);
    std::cell::LazyCell::force(&*&raw const NetMonoMode_52);
    std::cell::LazyCell::force(&*&raw const NewMonoMode_53);
    std::cell::LazyCell::force(&*&raw const IsMono_57);
}
