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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type KindType = u8;
pub const KindType_KIND_NONE: KindType = 0;
pub const KindType_KIND_CELL: KindType = 1;
pub const KindType_KIND_UNIT: KindType = 2;
pub const KindType_KIND_INFANTRY: KindType = 3;
pub const KindType_KIND_BUILDING: KindType = 4;
pub const KindType_KIND_TERRAIN: KindType = 5;
pub const KindType_KIND_AIRCRAFT: KindType = 6;
pub const KindType_KIND_TEMPLATE: KindType = 7;
pub const KindType_KIND_BULLET: KindType = 8;
pub const KindType_KIND_ANIMATION: KindType = 9;
pub const KindType_KIND_TRIGGER: KindType = 10;
pub const KindType_KIND_TEAM: KindType = 11;
pub const KindType_KIND_TEAMTYPE: KindType = 12;
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
pub unsafe fn CNC_KindOf_0(mut rtti: RTTIType) -> i32 {
    'switch: {
        match { (rtti as i32) } {
            __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                return (KindType_KIND_INFANTRY as i32);
            }
            __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                return (KindType_KIND_UNIT as i32);
            }
            __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                return (KindType_KIND_AIRCRAFT as i32);
            }
            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                return (KindType_KIND_BUILDING as i32);
            }
            __v if __v == (RTTIType_RTTI_TEAM as i32) => {
                return (KindType_KIND_TEAM as i32);
            }
            _ => {
                return (rtti as i32);
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type MissionType = libc::c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_RETREAT: MissionType = 3;
pub const MissionType_MISSION_GUARD: MissionType = 4;
pub const MissionType_MISSION_STICKY: MissionType = 5;
pub const MissionType_MISSION_ENTER: MissionType = 6;
pub const MissionType_MISSION_CAPTURE: MissionType = 7;
pub const MissionType_MISSION_HARVEST: MissionType = 8;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 9;
pub const MissionType_MISSION_RETURN: MissionType = 10;
pub const MissionType_MISSION_STOP: MissionType = 11;
pub const MissionType_MISSION_AMBUSH: MissionType = 12;
pub const MissionType_MISSION_HUNT: MissionType = 13;
pub const MissionType_MISSION_TIMED_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_COUNT: MissionType = 22;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub type TeamMissionType = libc::c_char;
pub const TeamMissionType_TMISSION_NONE: TeamMissionType = -1;
pub const TeamMissionType_TMISSION_ATTACKBASE: TeamMissionType = 0;
pub const TeamMissionType_TMISSION_ATTACKUNITS: TeamMissionType = 1;
pub const TeamMissionType_TMISSION_ATTACKCIVILIANS: TeamMissionType = 2;
pub const TeamMissionType_TMISSION_RAMPAGE: TeamMissionType = 3;
pub const TeamMissionType_TMISSION_DEFENDBASE: TeamMissionType = 4;
pub const TeamMissionType_TMISSION_MOVE: TeamMissionType = 5;
pub const TeamMissionType_TMISSION_MOVECELL: TeamMissionType = 6;
pub const TeamMissionType_TMISSION_RETREAT: TeamMissionType = 7;
pub const TeamMissionType_TMISSION_GUARD: TeamMissionType = 8;
pub const TeamMissionType_TMISSION_LOOP: TeamMissionType = 9;
pub const TeamMissionType_TMISSION_ATTACKTARCOM: TeamMissionType = 10;
pub const TeamMissionType_TMISSION_UNLOAD: TeamMissionType = 11;
pub const TeamMissionType_TMISSION_COUNT: TeamMissionType = 12;
pub const TeamMissionType_TMISSION_FIRST: TeamMissionType = 0;
pub type ThreatType = u16;
pub const ThreatType_THREAT_NORMAL: ThreatType = 0;
pub const ThreatType_THREAT_RANGE: ThreatType = 1;
pub const ThreatType_THREAT_AREA: ThreatType = 2;
pub const ThreatType_THREAT_AIR: ThreatType = 4;
pub const ThreatType_THREAT_INFANTRY: ThreatType = 8;
pub const ThreatType_THREAT_VEHICLES: ThreatType = 16;
pub const ThreatType_THREAT_BUILDINGS: ThreatType = 32;
pub const ThreatType_THREAT_TIBERIUM: ThreatType = 64;
pub const ThreatType_THREAT_BOATS: ThreatType = 128;
pub const ThreatType_THREAT_CIVILIANS: ThreatType = 256;
pub const ThreatType_THREAT_CAPTURE: ThreatType = 512;
pub unsafe fn operator_bitor_1(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) | (b as i32)) as ThreatType);
}
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type DoType = libc::c_char;
pub const DoType_DO_NOTHING: DoType = -1;
pub const DoType_DO_STAND_READY: DoType = 0;
pub const DoType_DO_STAND_GUARD: DoType = 1;
pub const DoType_DO_PRONE: DoType = 2;
pub const DoType_DO_WALK: DoType = 3;
pub const DoType_DO_FIRE_WEAPON: DoType = 4;
pub const DoType_DO_LIE_DOWN: DoType = 5;
pub const DoType_DO_CRAWL: DoType = 6;
pub const DoType_DO_GET_UP: DoType = 7;
pub const DoType_DO_FIRE_PRONE: DoType = 8;
pub const DoType_DO_IDLE1: DoType = 9;
pub const DoType_DO_IDLE2: DoType = 10;
pub const DoType_DO_ON_GUARD: DoType = 11;
pub const DoType_DO_FIGHT_READY: DoType = 12;
pub const DoType_DO_PUNCH: DoType = 13;
pub const DoType_DO_KICK: DoType = 14;
pub const DoType_DO_PUNCH_HIT1: DoType = 15;
pub const DoType_DO_PUNCH_HIT2: DoType = 16;
pub const DoType_DO_KICK_HIT1: DoType = 17;
pub const DoType_DO_KICK_HIT2: DoType = 18;
pub const DoType_DO_KICK_DEATH: DoType = 19;
pub const DoType_DO_READY_WEAPON: DoType = 20;
pub const DoType_DO_GUN_DEATH: DoType = 21;
pub const DoType_DO_EXPLOSION_DEATH: DoType = 22;
pub const DoType_DO_EXPLOSION2_DEATH: DoType = 23;
pub const DoType_DO_GRENADE_DEATH: DoType = 24;
pub const DoType_DO_FIRE_DEATH: DoType = 25;
pub const DoType_DO_GESTURE1: DoType = 26;
pub const DoType_DO_SALUTE1: DoType = 27;
pub const DoType_DO_GESTURE2: DoType = 28;
pub const DoType_DO_SALUTE2: DoType = 29;
pub const DoType_DO_PULL_GUN: DoType = 30;
pub const DoType_DO_PLEAD: DoType = 31;
pub const DoType_DO_PLEAD_DEATH: DoType = 32;
pub const DoType_DO_COUNT: DoType = 33;
pub const DoType_DO_FIRST: DoType = 0;
pub type StructType = libc::c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_WEAP: StructType = 0;
pub const StructType_STRUCT_GTOWER: StructType = 1;
pub const StructType_STRUCT_ATOWER: StructType = 2;
pub const StructType_STRUCT_OBELISK: StructType = 3;
pub const StructType_STRUCT_RADAR: StructType = 4;
pub const StructType_STRUCT_TURRET: StructType = 5;
pub const StructType_STRUCT_CONST: StructType = 6;
pub const StructType_STRUCT_REFINERY: StructType = 7;
pub const StructType_STRUCT_STORAGE: StructType = 8;
pub const StructType_STRUCT_HELIPAD: StructType = 9;
pub const StructType_STRUCT_SAM: StructType = 10;
pub const StructType_STRUCT_AIRSTRIP: StructType = 11;
pub const StructType_STRUCT_POWER: StructType = 12;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 13;
pub const StructType_STRUCT_HOSPITAL: StructType = 14;
pub const StructType_STRUCT_BARRACKS: StructType = 15;
pub const StructType_STRUCT_TANKER: StructType = 16;
pub const StructType_STRUCT_REPAIR: StructType = 17;
pub const StructType_STRUCT_BIO_LAB: StructType = 18;
pub const StructType_STRUCT_HAND: StructType = 19;
pub const StructType_STRUCT_TEMPLE: StructType = 20;
pub const StructType_STRUCT_EYE: StructType = 21;
pub const StructType_STRUCT_MISSION: StructType = 22;
pub const StructType_STRUCT_COUNT: StructType = 23;
pub type InfantryType = libc::c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_E7: InfantryType = 5;
pub const InfantryType_INFANTRY_RAMBO: InfantryType = 6;
pub const InfantryType_INFANTRY_C1: InfantryType = 7;
pub const InfantryType_INFANTRY_C2: InfantryType = 8;
pub const InfantryType_INFANTRY_C3: InfantryType = 9;
pub const InfantryType_INFANTRY_C4: InfantryType = 10;
pub const InfantryType_INFANTRY_C5: InfantryType = 11;
pub const InfantryType_INFANTRY_C6: InfantryType = 12;
pub const InfantryType_INFANTRY_C7: InfantryType = 13;
pub const InfantryType_INFANTRY_C8: InfantryType = 14;
pub const InfantryType_INFANTRY_C9: InfantryType = 15;
pub const InfantryType_INFANTRY_C10: InfantryType = 16;
pub const InfantryType_INFANTRY_MOEBIUS: InfantryType = 17;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 18;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 19;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 20;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_LTANK: UnitType = 2;
pub const UnitType_UNIT_STANK: UnitType = 3;
pub const UnitType_UNIT_FTANK: UnitType = 4;
pub const UnitType_UNIT_VICE: UnitType = 5;
pub const UnitType_UNIT_APC: UnitType = 6;
pub const UnitType_UNIT_MLRS: UnitType = 7;
pub const UnitType_UNIT_JEEP: UnitType = 8;
pub const UnitType_UNIT_BUGGY: UnitType = 9;
pub const UnitType_UNIT_HARVESTER: UnitType = 10;
pub const UnitType_UNIT_ARTY: UnitType = 11;
pub const UnitType_UNIT_MSAM: UnitType = 12;
pub const UnitType_UNIT_HOVER: UnitType = 13;
pub const UnitType_UNIT_MHQ: UnitType = 14;
pub const UnitType_UNIT_GUNBOAT: UnitType = 15;
pub const UnitType_UNIT_MCV: UnitType = 16;
pub const UnitType_UNIT_BIKE: UnitType = 17;
pub const UnitType_UNIT_TRIC: UnitType = 18;
pub const UnitType_UNIT_TREX: UnitType = 19;
pub const UnitType_UNIT_RAPT: UnitType = 20;
pub const UnitType_UNIT_STEG: UnitType = 21;
pub const UnitType_UNIT_COUNT: UnitType = 22;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type WeaponType = libc::c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_COUNT: WeaponType = 0;
pub const WeaponType_WEAPON_FIRST: WeaponType = -1;
pub unsafe fn Build_Target_2(mut kind: i32, mut value: i32) -> u16 {
    return ((((kind as u32) << (12)) | ((value as u32) & (4095_u32))) as u16);
}
pub unsafe fn Target_Value_3(mut t: u16) -> i32 {
    return ((t as i32) & (4095));
}
pub unsafe fn Target_Kind_4(mut t: u16) -> i32 {
    return (((t as i32) >> (12)) & (15));
}
pub unsafe fn Is_Target_Cell_5(mut t: u16) -> bool {
    return ((unsafe { Target_Kind_4(t) }) == (KindType_KIND_CELL as i32));
}
pub unsafe fn Is_Target_Object_6(mut t: u16) -> bool {
    return ((t as i32) != ((0_u16) as i32))
        && ((unsafe { Target_Kind_4(t) }) != (KindType_KIND_CELL as i32));
}
pub unsafe fn Coord_X_7(mut c: u32) -> i32 {
    return (((c) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_8(mut c: u32) -> i32 {
    return ((((c) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn XY_Coord_9(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) | ((((y) & (65535)) as u32) << (16))) as u32);
}
pub unsafe fn Cell_X_10(mut cell: i16) -> i32 {
    return ((cell as i32) & (127));
}
pub unsafe fn Cell_Y_11(mut cell: i16) -> i32 {
    return (((cell as i32) >> (7)) & (127));
}
pub unsafe fn XY_Cell_12(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_13(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (((unsafe { Cell_X_10(cell) }) * (256)) + ((256) / (2)));
        let _y: i32 = (((unsafe { Cell_Y_11(cell) }) * (256)) + ((256) / (2)));
        XY_Coord_9(_x, _y)
    });
}
pub unsafe fn Coord_Cell_14(mut coord: u32) -> i16 {
    return (unsafe {
        let _x: i32 = (((unsafe { Coord_X_7(coord) }) >> (8)) & (255));
        let _y: i32 = (((unsafe { Coord_Y_8(coord) }) >> (8)) & (255));
        XY_Cell_12(_x, _y)
    });
}
pub unsafe fn Distance_15(mut a: u32, mut b: u32) -> i32 {
    let mut dx: i32 = ((unsafe { Coord_X_7(a) }) - (unsafe { Coord_X_7(b) }));
    let mut dy: i32 = ((unsafe { Coord_Y_8(a) }) - (unsafe { Coord_Y_8(b) }));
    return (((unsafe { sqrt_16(((((dx) * (dx)) + ((dy) * (dy))) as f64)) }) / (256_f64)) as i32);
}
pub unsafe fn Distance_17(mut a: i16, mut b: i16) -> i32 {
    return (unsafe {
        let _a: u32 = (unsafe { Cell_Coord_13(a) });
        let _b: u32 = (unsafe { Cell_Coord_13(b) });
        Distance_15(_a, _b)
    });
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CNCRec {
    pub Kind: i32,
    pub Obj: *mut ::libc::c_void,
    pub A: i32,
    pub B: i32,
}
pub unsafe fn CNC_Record_24(mut kind: i32, mut obj: *mut ::libc::c_void, mut a: i32, mut b: i32) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)) < (512)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_22))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)) as usize]
            .Kind = kind;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_22))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)) as usize]
            .Obj = obj;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_22))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)) as usize]
            .A = a;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_22))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)) as usize]
            .B = b;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)).postfix_inc();
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
#[cpp_from(NoInitClass, construct_2, ptr)]
#[cpp_into(i32, to_i32)]
pub struct TCountDownTimerClass {
    pub Started: i32,
    pub DelayTime: i32,
}
impl TCountDownTimerClass {
    pub unsafe fn construct_1(this: *mut Self, mut set: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).DelayTime).write(0_i32);
        (unsafe { TCountDownTimerClass::Set(this, set) });
    }
    pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Started).write(0);
        (&raw mut (*this).DelayTime).write(0);
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { TCountDownTimerClass::Time(this) });
    }
    pub unsafe fn Set(this: *mut Self, mut set: i32) {
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_18));
        (*this).DelayTime = set;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Started = -1_i32;
        (*this).DelayTime = 0;
    }
    pub unsafe fn Get_Start(this: *const Self) -> i32 {
        return (*this).Started;
    }
    pub unsafe fn Get_Delay(this: *const Self) -> i32 {
        return (*this).DelayTime;
    }
    pub unsafe fn Active(this: *const Self) -> bool {
        return (((*this).Started) != (-1_i32));
    }
    pub unsafe fn Expired(this: *const Self) -> i32 {
        return (((unsafe { TCountDownTimerClass::Time(this) }) == (0)) as i32);
    }
    pub unsafe fn Time(this: *const Self) -> i32 {
        let mut remain: i32 = (((*this).DelayTime)
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_18)) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return remain;
    }
    pub unsafe fn operator_assign_11(this: *mut Self, mut set: i32) -> *mut TCountDownTimerClass {
        (unsafe { TCountDownTimerClass::Set(this, set) });
        return &mut (*this);
    }
}
impl DefaultConstructibleUnsafe for TCountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TCountDownTimerClass::construct_1(this, 0);
        }
    }
}
impl Default for TCountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TCountDownTimerClass = <TCountDownTimerClass>::zero_init();
                TCountDownTimerClass::construct_1(&raw mut __v, 0);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Primary: WeaponType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
}
impl TechnoTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return (*this).MaxPassengersVal;
    }
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IRTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).IType).write(0);
        (&raw mut (*this).Primary).write(WeaponType_WEAPON_NONE);
        (&raw mut (*this).ThreatRange).write(0);
        (&raw mut (*this).MaxPassengersVal).write(0);
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryTypeClass {
    pub IsDog: bool,
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsDog).write(false);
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
pub struct UnitTypeClass {}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
    pub IsFixedWing: bool,
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsFixedWing).write(false);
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
pub struct BuildingTypeClass {}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamMissionTag {
    pub Mission: TeamMissionType,
    pub Argument: i32,
}
impl DefaultConstructibleUnsafe for TeamMissionTag {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Mission).write(TeamMissionType_TMISSION_NONE);
        (&raw mut (*this).Argument).write(0);
    }
}
impl Default for TeamMissionTag {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamMissionTag = <TeamMissionTag>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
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
pub type TeamTypeClass_TeamTypeClassEnums = u32;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT: TeamTypeClass_TeamTypeClassEnums =
    5;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_MISSIONS: TeamTypeClass_TeamTypeClassEnums = 20;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub IniName: [libc::c_char; 9],
    pub IsActive: u32,
    pub IsRoundAbout: u32,
    pub IsLearning: u32,
    pub IsSuicide: u32,
    pub IsAutocreate: u32,
    pub IsMercenary: u32,
    pub IsPrebuilt: u32,
    pub IsReinforcable: u32,
    pub IsTransient: u32,
    pub RecruitPriority: i32,
    pub InitNum: u8,
    pub MaxAllowed: u8,
    pub Fear: u8,
    pub House: HousesType,
    pub MissionCount: i32,
    pub MissionList: [TeamMissionTag; 20],
    pub ClassCount: u8,
    pub Class: [*const TechnoTypeClass; 5],
    pub DesiredNum: [u8; 5],
    pub SaveLoadPadding: [u8; 32],
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRoundAbout).write(0_u32);
        (&raw mut (*this).IsLearning).write(0_u32);
        (&raw mut (*this).IsSuicide).write(0_u32);
        (&raw mut (*this).IsAutocreate).write(0_u32);
        (&raw mut (*this).IsMercenary).write(0_u32);
        (&raw mut (*this).IsPrebuilt).write(1_u32);
        (&raw mut (*this).IsReinforcable).write(1_u32);
        (&raw mut (*this).IsTransient).write(0_u32);
        (&raw mut (*this).RecruitPriority).write(7);
        (&raw mut (*this).InitNum).write(0_u8);
        (&raw mut (*this).MaxAllowed).write(0_u8);
        (&raw mut (*this).Fear).write(0_u8);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).MissionCount).write(0);
        (&raw mut (*this).MissionList).write(std::array::from_fn::<_, 20, _>(|_| {
            let mut __v: TeamMissionTag = <TeamMissionTag>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).ClassCount).write(0_u8);
        (&raw mut (*this).Class).write([std::ptr::null(); 5]);
        (&raw mut (*this).DesiredNum).write([0_u8; 5]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).IniName[(0) as usize] = (0 as libc::c_char);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (5)) {
                'for_body: {
                    (*this).Class[(i) as usize] = std::ptr::null();
                    (*this).DesiredNum[(i) as usize] = 0_u8;
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (32)) {
                'for_body: {
                    (*this).SaveLoadPadding[(i) as usize] = 0_u8;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub IsHuman: u32,
    pub IsPlayerControl: u32,
    pub AllyFlag: bool,
}
impl HouseClass {
    pub unsafe fn Is_Ally(this: *const Self, mut other: *const HouseClass) -> bool {
        return (*this).AllyFlag;
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).IsHuman).write(0_u32);
        (&raw mut (*this).IsPlayerControl).write(0_u32);
        (&raw mut (*this).AllyFlag).write(false);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct AbstractClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
}
impl AbstractClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).RTTIPad).write(0_u32);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).RTTIPad).write(0_u32);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).RTTI;
    }
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = 1_u32;
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (unsafe {
            let _kind: i32 = (unsafe { CNC_KindOf_0((*this).RTTI) });
            let _value: i32 = (*this).ID;
            Build_Target_2(_kind, _value)
        });
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (unsafe { AbstractClass::Center_Coord(this) });
    }
}
impl DefaultConstructibleUnsafe for AbstractClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).RTTIPad).write(0_u32);
    }
}
impl Default for AbstractClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractClass = <AbstractClass>::zero_init();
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
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
}
impl ObjectClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).ObjPad).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).ObjPad).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return (*this).OwnerHouse;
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
pub struct MissionClass {
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
}
impl MissionClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write(0);
    }
    pub unsafe fn Assign_Mission(this: *mut Self, mut m: MissionType) {
        (*this).Mission = m;
        (unsafe { CNC_Record_24(1, (this as *mut ::libc::c_void), (m as i32), 0) });
    }
    pub unsafe fn Commence(this: *mut Self) {
        (unsafe { CNC_Record_24(6, (this as *mut ::libc::c_void), 0, 0) });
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
pub struct TechnoClass {
    pub House: *mut HouseClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
}
impl TechnoClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).TarCom).write((0_u16));
        (&raw mut (*this).SuspendedTarCom).write((0_u16));
        (&raw mut (*this).Ammo).write(0);
        (&raw mut (*this).TypePtr).write(std::ptr::null());
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).TarCom).write((0_u16));
        (&raw mut (*this).SuspendedTarCom).write((0_u16));
        (&raw mut (*this).Ammo).write(0);
        (&raw mut (*this).TypePtr).write(std::ptr::null());
    }
    pub unsafe fn Class_Of(this: *const Self) -> *const TechnoTypeClass {
        return &(*(*this).TypePtr);
    }
    pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        return (*this).TypePtr;
    }
    pub unsafe fn Assign_Target(this: *mut Self, mut t: u16) {
        (*this).TarCom = t;
        (unsafe { CNC_Record_24(2, (this as *mut ::libc::c_void), (t as i32), 0) });
    }
    pub unsafe fn In_Range(this: *const Self, mut coord: u32, mut which: i32) -> bool {
        return false;
    }
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Risk(this: *const Self) -> i32 {
        return 0;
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
pub struct FootClass {
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub ArchiveTarget: u16,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsInitiated: u32,
    pub IsALoaner: u32,
    pub FootPad: u32,
    pub RiskVal: i32,
    pub InRadio: bool,
    pub GreatestThreatVal: u16,
    pub SafetyCell: i16,
    pub Attached: *mut FootClass,
}
impl FootClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).NavCom).write((0_u16));
        (&raw mut (*this).SuspendedNavCom).write((0_u16));
        (&raw mut (*this).ArchiveTarget).write((0_u16));
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).IsInitiated).write(0_u32);
        (&raw mut (*this).IsALoaner).write(0_u32);
        (&raw mut (*this).FootPad).write(0_u32);
        (&raw mut (*this).RiskVal).write(0);
        (&raw mut (*this).InRadio).write(false);
        (&raw mut (*this).GreatestThreatVal).write((0_u16));
        (&raw mut (*this).SafetyCell).write((-1_i32 as i16));
        (&raw mut (*this).Attached).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).NavCom).write((0_u16));
        (&raw mut (*this).SuspendedNavCom).write((0_u16));
        (&raw mut (*this).ArchiveTarget).write((0_u16));
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).IsInitiated).write(0_u32);
        (&raw mut (*this).IsALoaner).write(0_u32);
        (&raw mut (*this).FootPad).write(0_u32);
        (&raw mut (*this).RiskVal).write(0);
        (&raw mut (*this).InRadio).write(false);
        (&raw mut (*this).GreatestThreatVal).write((0_u16));
        (&raw mut (*this).SafetyCell).write((-1_i32 as i16));
        (&raw mut (*this).Attached).write(std::ptr::null_mut());
    }
    pub unsafe fn Assign_Destination(this: *mut Self, mut t: u16) {
        (*this).NavCom = t;
        (unsafe { CNC_Record_24(3, (this as *mut ::libc::c_void), (t as i32), 0) });
    }
    pub unsafe fn Enter_Idle_Mode(this: *mut Self) {
        (*this).Mission = MissionType_MISSION_GUARD;
        (unsafe { CNC_Record_24(4, (this as *mut ::libc::c_void), 0, 0) });
    }
    pub unsafe fn Is_Something_Attached(this: *const Self) -> bool {
        return !(((*this).Attached).is_null());
    }
    pub unsafe fn Attached_Object(this: *const Self) -> *mut FootClass {
        return (*this).Attached;
    }
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return (*this).InRadio;
    }
    pub unsafe fn Risk(this: *const Self) -> i32 {
        return (*this).RiskVal;
    }
    pub unsafe fn Greatest_Threat(this: *const Self, mut threat: ThreatType) -> u16 {
        return (*this).GreatestThreatVal;
    }
    pub unsafe fn Safety_Point(
        this: *const Self,
        mut from: i16,
        mut near_cell: i16,
        mut a: i32,
        mut b: i32,
    ) -> i16 {
        return (*this).SafetyCell;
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
#[cpp_from(i32, construct, value)]
pub struct InfantryClass {
    pub Type: InfantryType,
    pub Class: *const InfantryTypeClass,
}
impl InfantryClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        (&raw mut (*this).Type).write(InfantryType_INFANTRY_NONE);
        (&raw mut (*this).Class).write(std::ptr::null());
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: InfantryType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: InfantryType) -> bool {
        return (((*this).Type as i32) != (t as i32));
    }
    pub unsafe fn Do_Action(this: *mut Self, mut action: DoType) {
        (unsafe { CNC_Record_24(7, (this as *mut ::libc::c_void), (action as i32), 0) });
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
#[cpp_from(i32, construct, value)]
pub struct UnitClass {
    pub Type: UnitType,
    pub Class: *const UnitTypeClass,
}
impl UnitClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
        (&raw mut (*this).Class).write(std::ptr::null());
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: UnitType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: UnitType) -> bool {
        return (((*this).Type as i32) != (t as i32));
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
#[cpp_from(i32, construct, value)]
pub struct AircraftClass {
    pub Class: *const AircraftTypeClass,
    pub Altitude: i32,
    pub LZClearVal: bool,
    pub NewLZVal: u16,
}
impl AircraftClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Altitude).write(0);
        (&raw mut (*this).LZClearVal).write(false);
        (&raw mut (*this).NewLZVal).write((0_u16));
    }
    pub unsafe fn Is_LZ_Clear(this: *const Self, mut target: u16) -> bool {
        return (*this).LZClearVal;
    }
    pub unsafe fn New_LZ(this: *const Self, mut target: u16, mut force: bool) -> u16 {
        return (*this).NewLZVal;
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
#[cpp_from(i32, construct, value)]
pub struct BuildingClass {
    pub Type: StructType,
    pub Class: *const BuildingTypeClass,
}
impl BuildingClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
        (&raw mut (*this).Class).write(std::ptr::null());
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: StructType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: StructType) -> bool {
        return (((*this).Type as i32) != (t as i32));
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub ThreatVal: i32,
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ThreatVal).write(0);
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = <CellClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub Cells: [CellClass; 16384],
}
impl MapClass {
    pub unsafe fn Cell_Threat(this: *const Self, mut cell: i16, mut house: HousesType) -> i32 {
        return (*this).Cells[(((cell as u16) as i32) & (16383)) as usize].ThreatVal;
    }
    pub unsafe fn Cell_Distance(this: *const Self, mut a: i16, mut b: i16) -> i32 {
        return (unsafe { Distance_17(a, b) });
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamHeap {
    pub Active: [bool; 64],
}
impl DefaultConstructibleUnsafe for TeamHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Active).write([false; 64]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Active[(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TeamHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamHeap = <TeamHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeHeap {
    pub Regs: [*mut TeamTypeClass; 64],
    pub N: i32,
}
impl TeamTypeHeap {
    pub unsafe fn Register(this: *mut Self, mut p: *mut TeamTypeClass) {
        if (((*this).N) < (64)) {
            (*this).Regs[((*this).N.postfix_inc()) as usize] = p;
        }
    }
    pub unsafe fn ID(this: *const Self, mut p: *const TeamTypeClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).N)) {
                'for_body: {
                    if ((((*this).Regs[(i) as usize]).cast_const()) == (p)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
}
impl DefaultConstructibleUnsafe for TeamTypeHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Regs).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).N).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Regs[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TeamTypeHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeHeap = <TeamTypeHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CNCList_BuildingClass_ {
    pub P: [*mut BuildingClass; 64],
    pub N: i32,
}
impl CNCList_BuildingClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_BuildingClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CNCList_InfantryClass_ {
    pub P: [*mut InfantryClass; 64],
    pub N: i32,
}
impl CNCList_InfantryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut InfantryClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_InfantryClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CNCList_UnitClass_ {
    pub P: [*mut UnitClass; 64],
    pub N: i32,
}
impl CNCList_UnitClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut UnitClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_UnitClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_UnitClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct TeamClass {
    pub Class: *const TeamTypeClass,
    pub House: *mut HouseClass,
    pub IsForcedActive: u32,
    pub IsHasBeen: u32,
    pub IsFullStrength: u32,
    pub IsUnderStrength: u32,
    pub IsReforming: u32,
    pub IsLagging: u32,
    IsAltered: u32,
    IsMoving: u32,
    IsNextMission: u32,
    Suspended: u32,
    pub Center: i16,
    pub ObjectiveCenter: i16,
    pub MissionTarget: u16,
    pub Target: u16,
    pub Total: i32,
    pub Risk: i32,
    pub SuspendTimer: TCountDownTimerClass,
    CurrentMission: i32,
    TimeOut: TCountDownTimerClass,
    Member: *mut FootClass,
    Quantity: [u8; 5],
    SaveLoadPadding: [u8; 32],
}
impl TeamClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: *const TeamTypeClass,
        mut owner: *mut HouseClass,
    ) {
        (&raw mut (*this).Class).write(type_);
        (&raw mut (*this).House).write(owner);
        (&raw mut (*this).IsForcedActive).write(0_u32);
        (&raw mut (*this).IsHasBeen).write(0_u32);
        (&raw mut (*this).IsFullStrength).write(0_u32);
        (&raw mut (*this).IsUnderStrength).write(0_u32);
        (&raw mut (*this).IsReforming).write(0_u32);
        (&raw mut (*this).IsLagging).write(0_u32);
        (&raw mut (*this).IsAltered).write(0_u32);
        (&raw mut (*this).IsMoving).write(0_u32);
        (&raw mut (*this).IsNextMission).write(0_u32);
        (&raw mut (*this).Suspended).write(0_u32);
        (&raw mut (*this).Center).write(0_i16);
        (&raw mut (*this).ObjectiveCenter).write(0_i16);
        (&raw mut (*this).MissionTarget).write(0_u16);
        (&raw mut (*this).Target).write(0_u16);
        (&raw mut (*this).Total).write(0_i32);
        (&raw mut (*this).Risk).write(0_i32);
        TCountDownTimerClass::construct_1(&raw mut (*this).SuspendTimer, 0);
        (&raw mut (*this).CurrentMission).write(0_i32);
        TCountDownTimerClass::construct_1(&raw mut (*this).TimeOut, 0);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Quantity).write([0_u8; 5]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        {
            let mut __tmp_0 = { ((*this).Quantity.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 5]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        (*this).IsAltered = (true as u32);
        (*this).IsForcedActive = (false as u32);
        (*this).IsFullStrength = (false as u32);
        (*this).IsUnderStrength = (true as u32);
        (*this).IsReforming = (false as u32);
        (*this).IsLagging = (false as u32);
        (*this).IsMoving = (false as u32);
        (*this).IsHasBeen = (false as u32);
        (*this).Center = 0_i16;
        (*this).Target = (0_u16);
        (*this).ObjectiveCenter = 0_i16;
        (*this).MissionTarget = (0_u16);
        (*this).Member = std::ptr::null_mut();
        (*this).Total = 0;
        (*this).Risk = 0;
        (*this).CurrentMission = -1_i32;
        (*this).IsNextMission = (true as u32);
        (unsafe { TCountDownTimerClass::operator_assign_11(&raw mut (*this).TimeOut, 0) });
        (unsafe { TCountDownTimerClass::Clear(&raw mut (*this).SuspendTimer) });
        (*this).Suspended = (false as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Number_32))[(unsafe {
            TeamTypeHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_28)),
                (*this).Class,
            )
        }) as usize]
            .postfix_inc();
    }
    pub unsafe fn Force_Active(this: *mut Self) {
        (*this).IsForcedActive = (true as u32);
        (*this).IsUnderStrength = (false as u32);
    }
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).IsForcedActive).write(0_u32);
        (&raw mut (*this).IsHasBeen).write(0_u32);
        (&raw mut (*this).IsFullStrength).write(0_u32);
        (&raw mut (*this).IsUnderStrength).write(0_u32);
        (&raw mut (*this).IsReforming).write(0_u32);
        (&raw mut (*this).IsLagging).write(0_u32);
        (&raw mut (*this).IsAltered).write(0_u32);
        (&raw mut (*this).IsMoving).write(0_u32);
        (&raw mut (*this).IsNextMission).write(0_u32);
        (&raw mut (*this).Suspended).write(0_u32);
        (&raw mut (*this).Center).write(0_i16);
        (&raw mut (*this).ObjectiveCenter).write(0_i16);
        (&raw mut (*this).MissionTarget).write(0_u16);
        (&raw mut (*this).Target).write(0_u16);
        (&raw mut (*this).Total).write(0_i32);
        (&raw mut (*this).Risk).write(0_i32);
        TCountDownTimerClass::construct_1(&raw mut (*this).SuspendTimer, 0);
        (&raw mut (*this).CurrentMission).write(0_i32);
        TCountDownTimerClass::construct_1(&raw mut (*this).TimeOut, 0);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Quantity).write([0_u8; 5]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).IsActive = (false as u32);
        (*this).Member = std::ptr::null_mut();
        (*this).IsAltered = (true as u32);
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
pub static mut Number_32: std::cell::LazyCell<[u8; 60]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 60] });
static mut Success_33: std::cell::LazyCell<[u8; 60]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 60] });
static mut VTable_34: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl TeamClass {
    pub unsafe fn Init() {
        let mut ptr: *mut TeamClass = std::ptr::null_mut();
        (unsafe {
            TeamHeap::Free_All(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)))
        });
        {
            let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Number_32)).as_mut_ptr()
                as *mut ::libc::c_void) as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 60]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Number_32)).as_mut_ptr()
                as *mut ::libc::c_void)
        };
        {
            let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Success_33)).as_mut_ptr()
                as *mut ::libc::c_void) as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 60]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Success_33)).as_mut_ptr()
                as *mut ::libc::c_void)
        };
        ptr = {
            let __p: *mut TeamClass = Box::leak(Box::new(<TeamClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VTable_34)) =
            (*(((ptr as *mut libc::c_char)
                .offset((::std::mem::size_of::<AbstractClass>()) as isize)
                .offset(-((4) as isize))) as *mut *mut ::libc::c_void)
                .offset((0) as isize));
        {
            let __p = ptr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl TeamClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            TeamHeap::Allocate(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)))
        });
        if !(ptr).is_null() {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut TeamClass))) });
        }
        return (ptr);
    }
}
impl TeamClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TeamClass)).IsActive = (false as u32);
        }
        (unsafe {
            TeamHeap::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)),
                (ptr as *mut TeamClass),
            )
        });
    }
}
impl DestructibleUnsafe for TeamClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_19))
            && (!((*this).Class).is_null())
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Number_32))[(unsafe {
                TeamTypeHeap::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_28)),
                    (*this).Class,
                )
            }) as usize]
                .postfix_dec();
            'loop_: while !((*this).Member).is_null() {
                (unsafe {
                    let _arg0: *mut FootClass = (*this).Member;
                    TeamClass::Remove(this, _arg0, -1_i32)
                });
            }
            if ((*(*this).Class).IsTransient != 0)
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Number_32))[(unsafe {
                    TeamTypeHeap::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_28)),
                        (*this).Class,
                    )
                })
                    as usize]
                    != 0))
            {
                {
                    let __p = ((*this).Class as *mut TeamTypeClass);
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
        }
    }
}
impl TeamClass {}
impl TeamClass {
    pub unsafe fn Assign_Mission_Target(this: *mut Self, mut new_target: u16) {
        let mut unit: *mut FootClass = (*this).Member;
        'loop_: while !(unit).is_null() {
            let mut tar: bool = (((*unit).TarCom as i32) == ((*this).MissionTarget as i32));
            let mut nav: bool = (((*unit).NavCom as i32) == ((*this).MissionTarget as i32));
            if (tar) || (nav) {
                (unsafe {
                    MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_GUARD)
                });
                if nav {
                    (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (0_u16)) });
                }
                if tar {
                    (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (0_u16)) });
                }
            }
            unit = ((*unit).Member as *mut FootClass);
        }
        if (((*this).Target as i32) == ((*this).MissionTarget as i32))
            || (!(unsafe { Target_Legal_35((*this).Target) }))
        {
            (*this).MissionTarget = {
                (*this).Target = new_target;
                (*this).Target
            };
        } else {
            (*this).MissionTarget = new_target;
        }
    }
}
impl TeamClass {
    pub unsafe fn AI(this: *mut Self) {
        let mut desired: i32 = 0;
        let mut old_under: i32 = ((*this).IsUnderStrength as i32);
        let mut old_full: i32 = ((*this).IsFullStrength as i32);
        if ((*this).Suspended != 0) {
            if !((unsafe { TCountDownTimerClass::Expired(&raw const (*this).SuspendTimer) }) != 0) {
                return;
            }
            (*this).Suspended = (false as u32);
        }
        if ((*this).IsAltered != 0) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*(*this).Class).ClassCount as i32)) {
                    'for_body: {
                        desired += ((*(*this).Class).DesiredNum[(index) as usize] as i32);
                    }
                    index.postfix_inc();
                }
            }
            if ((*this).Total != 0) {
                (*this).IsFullStrength = ((((*this).Total) == (desired)) as u32);
                if ((*(*this).House).IsHuman != 0) {
                    (*this).IsUnderStrength = (false as u32);
                } else {
                    if ((*(*this).Class).IsReinforcable != 0) {
                        (*this).IsUnderStrength = ((((*this).Total) <= ((desired) / (3))) as u32);
                    } else {
                        (*this).IsUnderStrength = (!((*this).IsHasBeen != 0) as u32);
                    }
                }
                (*this).IsAltered = (false as u32);
            } else {
                (*this).IsUnderStrength = (true as u32);
                (*this).IsFullStrength = (false as u32);
                (*this).Center = 0_i16;
                if ((*(*this).House).IsHuman != 0) || ((*this).IsHasBeen != 0) {
                    (unsafe { AbstractClass::Delete_This(this) });
                    return;
                }
            }
            if ((old_under) != ((*this).IsUnderStrength as i32)) {
                (*this).IsReforming = (true as u32);
            }
        }
        if ((*this).IsMoving != 0) && ((*this).IsUnderStrength != 0) {
            (*this).IsMoving = (false as u32);
            (*this).CurrentMission = -1_i32;
            if ((*this).Total != 0) {
                (unsafe {
                    let _center: *mut i16 = &mut (*this).Center;
                    let _obj_center: *mut i16 = &mut (*this).ObjectiveCenter;
                    TeamClass::Calc_Center((this).cast_const(), _center, _obj_center)
                });
                let mut dest: i16 = (*this).Center;
                let mut max: i32 = 2147483647;
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            CNCList_BuildingClass_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_29,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut b: *mut BuildingClass = (unsafe {
                                CNCList_BuildingClass_::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_29,
                                    )),
                                    index,
                                )
                            });
                            if (((!(b).is_null()) && (!((*b).IsInLimbo != 0)))
                                && (((*b).House) == ((*this).House)))
                                && (((*(*b).Class).Primary as i32)
                                    == (WeaponType_WEAPON_NONE as i32))
                            {
                                let mut cell: i16 = (unsafe {
                                    Coord_Cell_14(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*b)) }),
                                    )
                                });
                                let mut dist: i32 = ((unsafe {
                                    MapClass::Cell_Distance(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_26,
                                        )),
                                        cell,
                                        (*this).Center,
                                    )
                                }) * ((unsafe {
                                    MapClass::Cell_Threat(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_26,
                                        )),
                                        cell,
                                        (*(*(*this).House).Class).House,
                                    )
                                }) + (1)));
                                if (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*b),
                                        StructType_STRUCT_REPAIR,
                                    )
                                }) {
                                    dist >>= 1;
                                }
                                if ((dist) < (max)) {
                                    cell = (unsafe {
                                        let _from: i16 = (*this).Center;
                                        FootClass::Safety_Point(
                                            &raw const (*((*this).Member).cast_const()),
                                            _from,
                                            cell,
                                            2,
                                            4,
                                        )
                                    });
                                    if ((cell as i32) != (-1_i32)) {
                                        max = dist;
                                        dest = cell;
                                    }
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
                (*this).Target = (unsafe { As_Target_36(dest) });
                (unsafe { TeamClass::Coordinate_Move(this) });
                return;
            } else {
                (*this).Center = 0_i16;
            }
        }
        if (!((*this).IsMoving != 0))
            && (((*this).IsFullStrength != 0) || ((*this).IsForcedActive != 0))
        {
            (*this).IsMoving = (true as u32);
            (*this).IsHasBeen = (true as u32);
            (*this).IsUnderStrength = (false as u32);
            let mut techno: *mut FootClass = (*this).Member;
            let mut doaction: DoType = if ((unsafe { Random_Pick_37(1, 2) }) == (1)) {
                DoType_DO_GESTURE1
            } else {
                DoType_DO_GESTURE2
            };
            'loop_: while !(techno).is_null() {
                if (!((*techno).IsInLimbo != 0))
                    && (((unsafe { AbstractClass::What_Am_I(&raw const (*techno)) }) as i32)
                        == (RTTIType_RTTI_INFANTRY as i32))
                {
                    (unsafe {
                        InfantryClass::Do_Action(
                            &raw mut (*(techno as *mut InfantryClass)),
                            doaction,
                        )
                    });
                }
                if ((*this).IsReforming != 0) || ((*this).IsForcedActive != 0) {
                    (*techno).IsInitiated = (true as u32);
                }
                techno = (*techno).Member;
            }
            (*this).CurrentMission = -1_i32;
            (*this).IsNextMission = (true as u32);
            (*this).IsForcedActive = (false as u32);
        }
        if (((*this).IsReforming != 0) || ((*this).IsMoving != 0))
            || (((*this).Center as i32) == (0))
        {
            (unsafe {
                let _center: *mut i16 = &mut (*this).Center;
                let _obj_center: *mut i16 = &mut (*this).ObjectiveCenter;
                TeamClass::Calc_Center((this).cast_const(), _center, _obj_center)
            });
        }
        if (!((*this).IsMoving != 0))
            || (((!((*this).IsFullStrength != 0)) && ((*(*this).Class).IsReinforcable != 0))
                && (!((*(*this).House).IsHuman != 0)))
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*(*this).Class).ClassCount as i32)) {
                    'for_body: {
                        if (((*this).Quantity[(index) as usize] as i32)
                            < ((*(*this).Class).DesiredNum[(index) as usize] as i32))
                        {
                            (unsafe { TeamClass::Recruit(this, index) });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        if (!(!((*this).Member).is_null())) && ((*this).IsHasBeen != 0) {
            (unsafe { AbstractClass::Delete_This(this) });
            return;
        }
        if (((*this).IsMoving != 0) && (!((*this).IsReforming != 0)))
            && ((*this).IsNextMission != 0)
        {
            (*this).IsNextMission = (false as u32);
            (*this).CurrentMission.postfix_inc();
            if (((*this).CurrentMission) < ((*(*this).Class).MissionCount)) {
                let mut mission: *const TeamMissionTag = (&(*(*this).Class).MissionList
                    [((*this).CurrentMission) as usize]
                    as *const TeamMissionTag);
                (unsafe {
                    TCountDownTimerClass::operator_assign_11(
                        &raw mut (*this).TimeOut,
                        (((*mission).Argument) * (((15) * (60)) / (10))),
                    )
                });
                (*this).Target = (0_u16);
                'switch: {
                    match { ((*mission).Mission as i32) } {
                        __v if __v == (TeamMissionType_TMISSION_MOVECELL as i32) => {
                            (unsafe {
                                TeamClass::Assign_Mission_Target(
                                    this,
                                    (unsafe { As_Target_36(((*mission).Argument as i16)) }),
                                )
                            });
                            break 'switch;
                        }
                        __v if __v == (TeamMissionType_TMISSION_MOVE as i32)
                            || __v == (TeamMissionType_TMISSION_UNLOAD as i32) =>
                        {
                            if (((*mission).Argument) < (28)) {
                                (unsafe {
                                    TeamClass::Assign_Mission_Target(
                                        this,
                                        (unsafe {
                                            As_Target_36(
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Waypoint_21,
                                                ))
                                                    [((*mission).Argument) as usize],
                                            )
                                        }),
                                    )
                                });
                            } else {
                                (unsafe {
                                    TeamClass::Assign_Mission_Target(
                                        this,
                                        ((*mission).Argument as u16),
                                    )
                                });
                            }
                            break 'switch;
                        }
                        __v if __v == (TeamMissionType_TMISSION_ATTACKTARCOM as i32) => {
                            (unsafe {
                                TeamClass::Assign_Mission_Target(this, ((*mission).Argument as u16))
                            });
                            break 'switch;
                        }
                        _ => {
                            (unsafe { TeamClass::Assign_Mission_Target(this, (0_u16)) });
                            break 'switch;
                        }
                    }
                };
            } else {
                (unsafe { AbstractClass::Delete_This(this) });
                return;
            }
        }
        if (((!((*this).Member).is_null()) && ((*this).IsMoving != 0))
            && (!((*this).IsReforming != 0)))
            && (!((*this).IsUnderStrength != 0))
        {
            if !(unsafe { Target_Legal_35((*this).Target) }) {
                (*this).Target = (*this).MissionTarget;
            }
            let mut mission: *const TeamMissionTag = (&(*(*this).Class).MissionList
                [((*this).CurrentMission) as usize]
                as *const TeamMissionTag);
            'switch: {
                match { ((*mission).Mission as i32) } {
                    __v if __v == (TeamMissionType_TMISSION_ATTACKBASE as i32) => {
                        if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                            (unsafe {
                                let _new_target: u16 = (unsafe {
                                    FootClass::Greatest_Threat(
                                        &raw const (*((*this).Member).cast_const()),
                                        ThreatType_THREAT_BUILDINGS,
                                    )
                                });
                                TeamClass::Assign_Mission_Target(this, _new_target)
                            });
                            if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                                (*this).IsNextMission = (true as u32);
                            }
                        }
                        (unsafe { TeamClass::Coordinate_Attack(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_ATTACKUNITS as i32) => {
                        if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                            (unsafe {
                                let _new_target: u16 = (unsafe {
                                    FootClass::Greatest_Threat(
                                        &raw const (*((*this).Member).cast_const()),
                                        (unsafe {
                                            operator_bitor_1(
                                                ThreatType_THREAT_VEHICLES,
                                                ThreatType_THREAT_INFANTRY,
                                            )
                                        }),
                                    )
                                });
                                TeamClass::Assign_Mission_Target(this, _new_target)
                            });
                            if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                                (*this).IsNextMission = (true as u32);
                            }
                        }
                        (unsafe { TeamClass::Coordinate_Attack(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_ATTACKCIVILIANS as i32) => {
                        if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                            (unsafe {
                                let _new_target: u16 = (unsafe {
                                    FootClass::Greatest_Threat(
                                        &raw const (*((*this).Member).cast_const()),
                                        ThreatType_THREAT_CIVILIANS,
                                    )
                                });
                                TeamClass::Assign_Mission_Target(this, _new_target)
                            });
                            if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                                (*this).IsNextMission = (true as u32);
                            }
                        }
                        (unsafe { TeamClass::Coordinate_Attack(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_ATTACKTARCOM as i32)
                        || __v == (TeamMissionType_TMISSION_RAMPAGE as i32) =>
                    {
                        if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                            (unsafe {
                                let _new_target: u16 = (unsafe {
                                    FootClass::Greatest_Threat(
                                        &raw const (*((*this).Member).cast_const()),
                                        ThreatType_THREAT_NORMAL,
                                    )
                                });
                                TeamClass::Assign_Mission_Target(this, _new_target)
                            });
                            if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                                (*this).IsNextMission = (true as u32);
                            }
                        }
                        (unsafe { TeamClass::Coordinate_Attack(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_DEFENDBASE as i32) => {
                        (unsafe { TeamClass::Coordinate_Move(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_UNLOAD as i32) => {
                        (unsafe { TeamClass::Coordinate_Unload(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_MOVE as i32) => {
                        (unsafe { TeamClass::Coordinate_Move(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_RETREAT as i32) => {
                        (unsafe { TeamClass::Coordinate_Move(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_GUARD as i32) => {
                        (unsafe { TeamClass::Coordinate_Regroup(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_LOOP as i32) => {
                        (*this).CurrentMission = (((*mission).Argument) - (1));
                        (*this).IsNextMission = (true as u32);
                        break 'switch;
                    }
                    _ => {}
                }
            };
            'switch: {
                match { ((*mission).Mission as i32) } {
                    __v if __v == (TeamMissionType_TMISSION_ATTACKBASE as i32)
                        || __v == (TeamMissionType_TMISSION_ATTACKUNITS as i32)
                        || __v == (TeamMissionType_TMISSION_ATTACKCIVILIANS as i32)
                        || __v == (TeamMissionType_TMISSION_RAMPAGE as i32)
                        || __v == (TeamMissionType_TMISSION_DEFENDBASE as i32)
                        || __v == (TeamMissionType_TMISSION_UNLOAD as i32)
                        || __v == (TeamMissionType_TMISSION_RETREAT as i32)
                        || __v == (TeamMissionType_TMISSION_GUARD as i32) =>
                    {
                        if ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).TimeOut) })
                            != 0)
                        {
                            (*this).IsNextMission = (true as u32);
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        } else {
            if ((*this).IsMoving != 0) {
                (*this).IsReforming = (!(unsafe { TeamClass::Coordinate_Regroup(this) }) as u32);
            } else {
                (unsafe { TeamClass::Coordinate_Move(this) });
            }
        }
    }
}
impl TeamClass {
    pub unsafe fn Add(this: *mut Self, mut obj: *mut FootClass, mut typeindex: i32) -> bool {
        if ((((!(!(obj).is_null())) || (!((*obj).Strength != 0)))
            || (((*obj).IsInLimbo != 0)
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_20)) != 0))))
            || (unsafe { FootClass::In_Radio_Contact(&raw const (*(obj).cast_const())) }))
            || (((*obj).House) != ((*this).House))
        {
            return (false);
        }
        let mut team: *mut TeamClass = (*obj).Team;
        if ((team) == (this)) {
            return (true);
        }
        if ((((((*obj).Mission as i32) == (MissionType_MISSION_STICKY as i32))
            || (((*obj).Mission as i32) == (MissionType_MISSION_SLEEP as i32)))
            || (((*obj).Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
            || (((*obj).Mission as i32) == (MissionType_MISSION_HUNT as i32)))
            || (((*obj).Mission as i32) == (MissionType_MISSION_HARVEST as i32))
        {
            return (false);
        }
        if (!(team).is_null())
            && (((*(*team).Class).RecruitPriority) >= ((*(*this).Class).RecruitPriority))
        {
            return (false);
        }
        if ((typeindex) == (-1_i32)) {
            typeindex = 0;
            'loop_: while ((typeindex) < ((*(*this).Class).ClassCount as i32)) {
                'for_body: {
                    if (((*(*this).Class).Class[(typeindex) as usize])
                        == (unsafe { TechnoClass::Class_Of(&raw const (*obj)) }))
                    {
                        break 'loop_;
                    }
                }
                typeindex.postfix_inc();
            }
        }
        if (((*this).Quantity[(typeindex) as usize] as i32)
            >= ((*(*this).Class).DesiredNum[(typeindex) as usize] as i32))
        {
            return (false);
        }
        if !(team).is_null() {
            (unsafe { TeamClass::Remove(&raw mut (*team), obj, -1_i32) });
        }
        (*this).Quantity[(typeindex) as usize].postfix_inc();
        (*obj).IsInitiated = ((((*this).Member).is_null()) as u32);
        (*obj).Member = (*this).Member;
        (*this).Member = obj;
        (*obj).Team = this;
        (*this).Total.postfix_inc();
        (*this).Risk += (unsafe { FootClass::Risk(&raw const (*(obj).cast_const())) });
        if !((*this).Center != 0) {
            (unsafe {
                let _center: *mut i16 = &mut (*this).Center;
                let _obj_center: *mut i16 = &mut (*this).ObjectiveCenter;
                TeamClass::Calc_Center((this).cast_const(), _center, _obj_center)
            });
        }
        (*this).IsAltered = (true as u32);
        return (true);
    }
}
impl TeamClass {
    pub unsafe fn Remove(this: *mut Self, mut obj: *mut FootClass, mut typeindex: i32) -> bool {
        if (((*obj).Team) != (this)) {
            return (true);
        }
        if ((typeindex) == (-1_i32)) {
            typeindex = 0;
            'loop_: while ((typeindex) < ((*(*this).Class).ClassCount as i32)) {
                'for_body: {
                    if (((*(*this).Class).Class[(typeindex) as usize])
                        == (unsafe { TechnoClass::Class_Of(&raw const (*obj)) }))
                    {
                        break 'loop_;
                    }
                }
                typeindex.postfix_inc();
            }
        }
        if ((typeindex as u32) < ((*(*this).Class).ClassCount as u32)) {
            (*this).Quantity[(typeindex) as usize].postfix_dec();
        }
        let mut initiated: bool = false;
        let mut prev: *mut FootClass = std::ptr::null_mut();
        let mut curr: *mut FootClass = (*this).Member;
        let mut found: bool = false;
        'loop_: while (!(curr).is_null()) && ((!(found)) || (!(initiated))) {
            if ((curr) == (obj)) {
                if !(prev).is_null() {
                    (*prev).Member = (*curr).Member;
                } else {
                    (*this).Member = (*curr).Member;
                }
                let mut temp: *mut FootClass = (*curr).Member;
                (*curr).Member = std::ptr::null_mut();
                (*curr).Team = std::ptr::null_mut();
                curr = temp;
                (*this).Total.postfix_dec();
                found = true;
                (*this).Risk -= (unsafe { FootClass::Risk(&raw const (*(obj).cast_const())) });
                continue 'loop_;
            }
            initiated = ((initiated as i32) | ((*curr).IsInitiated as i32)) != 0;
            prev = curr;
            curr = (*curr).Member;
        }
        if (!(initiated)) && (!((*this).Member).is_null()) {
            (*(*this).Member).IsInitiated = (true as u32);
            (*this).Center = 0_i16;
        }
        (*this).IsAltered = (true as u32);
        return (true);
    }
}
impl TeamClass {
    unsafe fn Recruit(this: *mut Self, mut typeindex: i32) -> i32 {
        let mut added: i32 = 0;
        if (((*(*this).Class).DesiredNum[(typeindex) as usize] as i32)
            > ((*this).Quantity[(typeindex) as usize] as i32))
        {
            if (((unsafe {
                TechnoTypeClass::What_Am_I(
                    &raw const (*(*(*this).Class).Class[(typeindex) as usize]),
                )
            }) as i32)
                == (RTTIType_RTTI_INFANTRYTYPE as i32))
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            CNCList_InfantryClass_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_30,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut infantry: *mut InfantryClass = (unsafe {
                                CNCList_InfantryClass_::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_30,
                                    )),
                                    index,
                                )
                            });
                            if (((*infantry).House) == ((*this).House))
                                && (((*infantry).Class)
                                    == ((*(*this).Class).Class[(typeindex) as usize]))
                            {
                                if (unsafe { TeamClass::Add(this, infantry, typeindex) }) {
                                    added.postfix_inc();
                                }
                            }
                            if (((*this).Quantity[(typeindex) as usize] as i32)
                                >= ((*(*this).Class).DesiredNum[(typeindex) as usize] as i32))
                            {
                                break 'loop_;
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            if (((unsafe {
                TechnoTypeClass::What_Am_I(
                    &raw const (*(*(*this).Class).Class[(typeindex) as usize]),
                )
            }) as i32)
                == (RTTIType_RTTI_UNITTYPE as i32))
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            CNCList_UnitClass_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_31,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut unit: *mut UnitClass = (unsafe {
                                CNCList_UnitClass_::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_31,
                                    )),
                                    index,
                                )
                            });
                            if (((*unit).House) == ((*this).House))
                                && (((*unit).Class)
                                    == ((*(*this).Class).Class[(typeindex) as usize]))
                            {
                                if (unsafe { TeamClass::Add(this, unit, typeindex) }) {
                                    added.postfix_inc();
                                    let mut f: *mut FootClass =
                                        (unsafe { FootClass::Attached_Object(&raw const (*unit)) });
                                    'loop_: while !(f).is_null() {
                                        (unsafe { TeamClass::Add(this, f, -1_i32) });
                                        f = ((*f).Next as *mut FootClass);
                                    }
                                }
                            }
                            if (((*this).Quantity[(typeindex) as usize] as i32)
                                >= ((*(*this).Class).DesiredNum[(typeindex) as usize] as i32))
                            {
                                break 'loop_;
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
        }
        return (added);
    }
}
impl TeamClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut _a1: bool) {
        if (((*this).Target as i32) == (target as i32)) {
            (*this).Target = (0_u16);
        }
        if (((*this).MissionTarget as i32) == (target as i32)) {
            (*this).MissionTarget = (0_u16);
        }
    }
}
impl TeamClass {
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (unsafe {
            Build_Target_2(
                (KindType_KIND_TEAM as i32),
                (unsafe {
                    TeamHeap::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)),
                        this,
                    )
                }),
            )
        });
    }
}
impl TeamClass {
    unsafe fn Calc_Center(this: *const Self, center: *mut i16, obj_center: *mut i16) {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut dist: i32 = 2147483647;
        let mut quantity: i32 = 0;
        let mut unit: *mut FootClass = std::ptr::null_mut();
        (*obj_center) = 0_i16;
        (*center) = 0_i16;
        unit = (*this).Member;
        'loop_: while !(unit).is_null() {
            if ((*unit).IsInitiated != 0) && (!((*unit).IsInLimbo != 0)) {
                let mut c: i16 = (unsafe {
                    Coord_Cell_14((unsafe { ObjectClass::Center_Coord(&raw const (*unit)) }))
                });
                if ((unsafe { ObjectClass::Distance_5(&raw const (*unit), (*this).Target) })
                    < (dist))
                {
                    dist = (unsafe { ObjectClass::Distance_5(&raw const (*unit), (*this).Target) });
                    (*obj_center) = c;
                }
                x += (unsafe { Cell_X_10(c) });
                y += (unsafe { Cell_Y_11(c) });
                quantity.postfix_inc();
            }
            unit = (*unit).Member;
        }
        if (quantity != 0) {
            x /= quantity;
            y /= quantity;
            let mut cell: i16 = (unsafe { XY_Cell_12((x as i32), (y as i32)) });
            (*center) = cell;
        }
    }
}
impl TeamClass {
    pub unsafe fn Took_Damage(
        this: *mut Self,
        mut _a0: *mut FootClass,
        mut result: ResultType,
        mut source: *mut TechnoClass,
    ) {
        if ((result as i32) != (ResultType_RESULT_NONE as i32))
            && (!((*(*this).Class).IsSuicide != 0))
        {
            if !((*this).IsMoving != 0) {
            } else {
                if (((!(source).is_null())
                    && (!(unsafe {
                        TeamClass::Is_A_Member(
                            (this).cast_const(),
                            (source as *const ::libc::c_void),
                        )
                    })))
                    && (!((*this).Member).is_null()))
                    && (((unsafe { AbstractClass::What_Am_I(&raw const (*(*this).Member)) })
                        as i32)
                        != (RTTIType_RTTI_AIRCRAFT as i32))
                {
                    if (((*this).Target as i32)
                        != ((unsafe { AbstractClass::As_Target(&raw const (*source)) }) as i32))
                    {
                        if (unsafe { Target_Legal_35((*this).Target) }) {
                            let mut techno: *mut TechnoClass =
                                (unsafe { As_Techno_38((*this).Target, true) });
                            if (!(techno).is_null())
                                && (((*(unsafe {
                                    TechnoClass::Class_Of(&raw const (*(techno).cast_const()))
                                }))
                                .Primary as i32)
                                    != (WeaponType_WEAPON_NONE as i32))
                            {
                                if (unsafe {
                                    TechnoClass::In_Range(
                                        &raw const (*(techno).cast_const()),
                                        (unsafe { Cell_Coord_13((*this).Center) }),
                                        0,
                                    )
                                }) {
                                    return;
                                }
                            }
                        }
                        (*this).Target =
                            (unsafe { AbstractClass::As_Target(&raw const (*source)) });
                    }
                }
            }
        }
    }
}
impl TeamClass {
    unsafe fn Coordinate_Attack(this: *mut Self) {
        if !(unsafe { Target_Legal_35((*this).Target) }) {
            (*this).Target = (*this).MissionTarget;
        }
        if !(unsafe { Target_Legal_35((*this).Target) }) {
            (*this).IsNextMission = (true as u32);
        } else {
            let mut unit: *mut FootClass = (*this).Member;
            'loop_: while !(unit).is_null() {
                (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
                if ((*unit).IsInitiated != 0) && (!((*unit).IsInLimbo != 0)) {
                    if ((((*unit).Mission as i32) != (MissionType_MISSION_ATTACK as i32))
                        && (((*unit).Mission as i32) != (MissionType_MISSION_ENTER as i32)))
                        && (((*unit).Mission as i32) != (MissionType_MISSION_CAPTURE as i32))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                &raw mut (*unit),
                                MissionType_MISSION_ATTACK,
                            )
                        });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (0_u16)) });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (0_u16)) });
                    }
                    if (((*unit).TarCom as i32) != ((*this).Target as i32)) {
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (*this).Target) });
                    }
                }
                unit = (*unit).Member;
            }
        }
    }
}
impl TeamClass {
    unsafe fn Coordinate_Regroup(this: *mut Self) -> bool {
        let mut unit: *mut FootClass = (*this).Member;
        let mut retval: bool = true;
        'loop_: while !(unit).is_null() {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if ((*unit).IsInitiated != 0) && (!((*unit).IsInLimbo != 0)) {
                if ((unsafe { ObjectClass::Distance_7(&raw const (*unit), (*this).Center) }) > (2))
                    && ((((*unit).Mission as i32) != (MissionType_MISSION_GUARD_AREA as i32))
                        || (!(unsafe { Target_Legal_35((*unit).TarCom) })))
                {
                    if ((((*unit).Mission as i32) != (MissionType_MISSION_MOVE as i32))
                        || (!(unsafe { Target_Legal_35((*unit).NavCom) })))
                        || ((unsafe {
                            Distance_17((unsafe { As_Cell_39((*unit).NavCom) }), (*this).Center)
                        }) > (2))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_MOVE)
                        });
                        (unsafe {
                            FootClass::Assign_Destination(
                                &raw mut (*unit),
                                (unsafe { As_Target_36((*this).Center) }),
                            )
                        });
                    }
                    retval = false;
                } else {
                    (*unit).IsInitiated = (true as u32);
                    if (((*unit).Mission as i32) != (MissionType_MISSION_GUARD_AREA as i32)) {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                &raw mut (*unit),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (0_u16)) });
                    }
                }
            }
            unit = (*unit).Member;
        }
        return (retval);
    }
}
impl TeamClass {
    unsafe fn Coordinate_Move(this: *mut Self) {
        let mut unit: *mut FootClass = (*this).Member;
        let mut finished: bool = true;
        if !(unsafe { Target_Legal_35((*this).Target) }) {
            (*this).Target = (*this).MissionTarget;
        }
        if (unsafe { Target_Legal_35((*this).Target) }) {
            if !(unsafe { TeamClass::Lagging_Units(this) }) {
                'loop_: while !(unit).is_null() {
                    (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
                    if ((*unit).IsInitiated != 0) && (!((*unit).IsInLimbo != 0)) {
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*unit)) }) as i32)
                            != (RTTIType_RTTI_AIRCRAFT as i32))
                            && ((unsafe {
                                ObjectClass::Distance_7(&raw const (*unit), (*this).Center)
                            }) > (2))
                        {
                            (*this).IsLagging = (true as u32);
                            finished = false;
                        } else {
                            if (((unsafe {
                                ObjectClass::Distance_5(&raw const (*unit), (*this).Target)
                            }) / (256))
                                > (2))
                                || (((((unsafe { AbstractClass::What_Am_I(&raw const (*unit)) })
                                    as i32)
                                    == (RTTIType_RTTI_AIRCRAFT as i32))
                                    && (((*(unit as *mut AircraftClass)).Altitude) > (0)))
                                    && (((*(*this).Class).MissionList
                                        [(((*this).CurrentMission) + (1)) as usize]
                                        .Mission as i32)
                                        != (TeamMissionType_TMISSION_MOVE as i32)))
                            {
                                if (((*unit).Mission as i32) != (MissionType_MISSION_MOVE as i32)) {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            &raw mut (*unit),
                                            MissionType_MISSION_MOVE,
                                        )
                                    });
                                }
                                if (((*unit).NavCom as i32) != ((*this).Target as i32)) {
                                    let mut target: u16 = (*this).Target;
                                    if (((unsafe { AbstractClass::What_Am_I(&raw const (*unit)) })
                                        as i32)
                                        == (RTTIType_RTTI_AIRCRAFT as i32))
                                    {
                                        let mut aircraft: *mut AircraftClass =
                                            (unit as *mut AircraftClass);
                                        if (!((*(*aircraft).Class).IsFixedWing))
                                            && (!(unsafe {
                                                AircraftClass::Is_LZ_Clear(
                                                    &raw const (*(aircraft).cast_const()),
                                                    target,
                                                )
                                            }))
                                        {
                                            target = (unsafe {
                                                AircraftClass::New_LZ(
                                                    &raw const (*(aircraft).cast_const()),
                                                    target,
                                                    true,
                                                )
                                            });
                                        }
                                    }
                                    (unsafe {
                                        FootClass::Assign_Destination(&raw mut (*unit), target)
                                    });
                                }
                                finished = false;
                            } else {
                                if (((*unit).Mission as i32) == (MissionType_MISSION_MOVE as i32))
                                    && (!(unsafe { Target_Legal_35((*unit).NavCom) }))
                                {
                                    (unsafe { FootClass::Enter_Idle_Mode(&raw mut (*unit)) });
                                }
                            }
                        }
                    }
                    unit = (*unit).Member;
                }
            } else {
                finished = false;
            }
        }
        if (finished) && ((*this).IsMoving != 0) {
            (*this).IsNextMission = (true as u32);
        }
    }
}
impl TeamClass {
    unsafe fn Lagging_Units(this: *mut Self) -> bool {
        let mut unit: *mut FootClass = (*this).Member;
        let mut lag: bool = false;
        if !((*this).IsLagging != 0) {
            return (false);
        }
        'loop_: while !(unit).is_null() {
            if !((*unit).IsInLimbo != 0) {
                if ((unsafe {
                    ObjectClass::Distance_7(&raw const (*unit), (*this).ObjectiveCenter)
                }) > (2))
                {
                    if ((((*unit).Mission as i32) != (MissionType_MISSION_MOVE as i32))
                        || (!(unsafe { Target_Legal_35((*unit).NavCom) })))
                        || ((unsafe {
                            Distance_17(
                                (unsafe { As_Cell_39((*unit).NavCom) }),
                                (*this).ObjectiveCenter,
                            )
                        }) > (2))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_MOVE)
                        });
                        (unsafe {
                            FootClass::Assign_Destination(
                                &raw mut (*unit),
                                (unsafe { As_Target_36((*this).ObjectiveCenter) }),
                            )
                        });
                    }
                    lag = true;
                } else {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_GUARD)
                    });
                    (unsafe { FootClass::Assign_Destination(&raw mut (*unit), (0_u16)) });
                }
            }
            unit = (*unit).Member;
        }
        (*this).IsLagging = (lag as u32);
        return (lag);
    }
}
impl TeamClass {
    unsafe fn Coordinate_Unload(this: *mut Self) {
        let mut unit: *mut FootClass = (*this).Member;
        let mut finished: bool = true;
        'loop_: while !(unit).is_null() {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if ((*unit).IsInitiated != 0) && (!((*unit).IsInLimbo != 0)) {
                if (unsafe { FootClass::Is_Something_Attached(&raw const (*(unit).cast_const())) })
                {
                    if ((*unit).IsALoaner != 0) {
                        (unsafe { TeamClass::Remove(this, unit, -1_i32) });
                        (unsafe { MissionClass::Commence(&raw mut (*unit)) });
                        (unsafe {
                            MissionClass::Assign_Mission(
                                &raw mut (*unit),
                                MissionType_MISSION_UNLOAD,
                            )
                        });
                        (unsafe {
                            FootClass::Assign_Destination(&raw mut (*unit), (*this).Target)
                        });
                    } else {
                        if (((*unit).Mission as i32) != (MissionType_MISSION_UNLOAD as i32)) {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*unit),
                                    MissionType_MISSION_UNLOAD,
                                )
                            });
                            (unsafe {
                                FootClass::Assign_Destination(&raw mut (*unit), (*this).Target)
                            });
                        }
                    }
                    finished = false;
                }
            }
            unit = (*unit).Member;
        }
        if finished {
            (*this).IsNextMission = (true as u32);
        }
    }
}
impl TeamClass {
    unsafe fn Coordinate_Conscript(this: *mut Self, mut unit: *mut FootClass) {
        if ((!(unit).is_null()) && (!((*unit).IsInitiated != 0))) && (!((*unit).IsInLimbo != 0)) {
            if ((unsafe { ObjectClass::Distance_7(&raw const (*unit), (*this).Center) }) > (2)) {
                if !(unsafe { Target_Legal_35((*unit).NavCom) }) {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_MOVE)
                    });
                    (unsafe { TechnoClass::Assign_Target(&raw mut (*unit), (0_u16)) });
                    (unsafe {
                        FootClass::Assign_Destination(
                            &raw mut (*unit),
                            (unsafe { As_Target_36((*this).Center) }),
                        )
                    });
                }
            } else {
                (*unit).IsInitiated = (true as u32);
            }
        }
    }
}
impl TeamClass {
    unsafe fn Is_A_Member(this: *const Self, mut who: *const ::libc::c_void) -> bool {
        let mut unit: *mut FootClass = (*this).Member;
        'loop_: while !(unit).is_null() {
            if ((unit as *const ::libc::c_void) == (who)) {
                return (true);
            }
            unit = (*unit).Member;
        }
        return (false);
    }
}
impl TeamClass {
    pub unsafe fn Suspend_Teams(mut priority: i32) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)),
                    )
                }))
            {
                'for_body: {
                    let mut team: *mut TeamClass = (unsafe {
                        TeamHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)),
                            index,
                        )
                    });
                    if (!(team).is_null()) && (((*(*team).Class).RecruitPriority) < (priority)) {
                        let mut unit: *mut FootClass = (*team).Member;
                        'loop_: while !((*team).Member).is_null() {
                            (unsafe {
                                let _obj: *mut FootClass = (*team).Member;
                                TeamClass::Remove(&raw mut (*team), _obj, -1_i32)
                            });
                        }
                        (*team).IsAltered = (true as u32);
                        (unsafe {
                            TCountDownTimerClass::operator_assign_11(
                                &raw mut (*team).SuspendTimer,
                                (((15) * (60)) * (2)),
                            )
                        });
                        (*team).Suspended = (true as u32);
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl DefaultConstructibleUnsafe for CNCList_BuildingClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CNCList_BuildingClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CNCList_InfantryClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CNCList_InfantryClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for CNCList_UnitClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CNCList_UnitClass_::default_constructor is never defined")
    }
}
unsafe impl AbstractClass for TeamClass {
    unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_TEAM;
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Number_32);
    std::cell::LazyCell::force(&*&raw const Success_33);
    std::cell::LazyCell::force(&*&raw const VTable_34);
}
