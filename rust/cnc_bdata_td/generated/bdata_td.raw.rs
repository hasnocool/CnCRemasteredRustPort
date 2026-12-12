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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub type BStateType = libc::c_char;
pub const BStateType_BSTATE_NONE: BStateType = -1;
pub const BStateType_BSTATE_CONSTRUCTION: BStateType = 0;
pub const BStateType_BSTATE_IDLE: BStateType = 1;
pub const BStateType_BSTATE_ACTIVE: BStateType = 2;
pub const BStateType_BSTATE_FULL: BStateType = 3;
pub const BStateType_BSTATE_AUX1: BStateType = 4;
pub const BStateType_BSTATE_AUX2: BStateType = 5;
pub const BStateType_BSTATE_COUNT: BStateType = 6;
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
pub const StructType_STRUCT_V01: StructType = 23;
pub const StructType_STRUCT_V02: StructType = 24;
pub const StructType_STRUCT_V03: StructType = 25;
pub const StructType_STRUCT_V04: StructType = 26;
pub const StructType_STRUCT_V05: StructType = 27;
pub const StructType_STRUCT_V06: StructType = 28;
pub const StructType_STRUCT_V07: StructType = 29;
pub const StructType_STRUCT_V08: StructType = 30;
pub const StructType_STRUCT_V09: StructType = 31;
pub const StructType_STRUCT_V10: StructType = 32;
pub const StructType_STRUCT_V11: StructType = 33;
pub const StructType_STRUCT_V12: StructType = 34;
pub const StructType_STRUCT_V13: StructType = 35;
pub const StructType_STRUCT_V14: StructType = 36;
pub const StructType_STRUCT_V15: StructType = 37;
pub const StructType_STRUCT_V16: StructType = 38;
pub const StructType_STRUCT_V17: StructType = 39;
pub const StructType_STRUCT_V18: StructType = 40;
pub const StructType_STRUCT_PUMP: StructType = 41;
pub const StructType_STRUCT_V20: StructType = 42;
pub const StructType_STRUCT_V21: StructType = 43;
pub const StructType_STRUCT_V22: StructType = 44;
pub const StructType_STRUCT_V23: StructType = 45;
pub const StructType_STRUCT_V24: StructType = 46;
pub const StructType_STRUCT_V25: StructType = 47;
pub const StructType_STRUCT_V26: StructType = 48;
pub const StructType_STRUCT_V27: StructType = 49;
pub const StructType_STRUCT_V28: StructType = 50;
pub const StructType_STRUCT_V29: StructType = 51;
pub const StructType_STRUCT_V30: StructType = 52;
pub const StructType_STRUCT_V31: StructType = 53;
pub const StructType_STRUCT_V32: StructType = 54;
pub const StructType_STRUCT_V33: StructType = 55;
pub const StructType_STRUCT_V34: StructType = 56;
pub const StructType_STRUCT_V35: StructType = 57;
pub const StructType_STRUCT_V36: StructType = 58;
pub const StructType_STRUCT_V37: StructType = 59;
pub const StructType_STRUCT_SANDBAG_WALL: StructType = 60;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 61;
pub const StructType_STRUCT_BRICK_WALL: StructType = 62;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 63;
pub const StructType_STRUCT_WOOD_WALL: StructType = 64;
pub const StructType_STRUCT_COUNT: StructType = 65;
pub const StructType_STRUCT_FIRST: StructType = 0;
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
pub type AircraftType = libc::c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type SmudgeType = libc::c_char;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_CRATER1: SmudgeType = 0;
pub const SmudgeType_SMUDGE_CRATER2: SmudgeType = 1;
pub const SmudgeType_SMUDGE_CRATER3: SmudgeType = 2;
pub const SmudgeType_SMUDGE_CRATER4: SmudgeType = 3;
pub const SmudgeType_SMUDGE_CRATER5: SmudgeType = 4;
pub const SmudgeType_SMUDGE_CRATER6: SmudgeType = 5;
pub const SmudgeType_SMUDGE_SCORCH1: SmudgeType = 6;
pub const SmudgeType_SMUDGE_SCORCH2: SmudgeType = 7;
pub const SmudgeType_SMUDGE_SCORCH3: SmudgeType = 8;
pub const SmudgeType_SMUDGE_SCORCH4: SmudgeType = 9;
pub const SmudgeType_SMUDGE_SCORCH5: SmudgeType = 10;
pub const SmudgeType_SMUDGE_SCORCH6: SmudgeType = 11;
pub const SmudgeType_SMUDGE_BIB1: SmudgeType = 12;
pub const SmudgeType_SMUDGE_BIB2: SmudgeType = 13;
pub const SmudgeType_SMUDGE_BIB3: SmudgeType = 14;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 15;
pub const SmudgeType_SMUDGE_FIRST: SmudgeType = 0;
pub type WeaponType = libc::c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_RIFLE: WeaponType = 0;
pub const WeaponType_WEAPON_CHAIN_GUN: WeaponType = 1;
pub const WeaponType_WEAPON_PISTOL: WeaponType = 2;
pub const WeaponType_WEAPON_M16: WeaponType = 3;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 4;
pub const WeaponType_WEAPON_FLAMETHROWER: WeaponType = 5;
pub const WeaponType_WEAPON_FLAME_TONGUE: WeaponType = 6;
pub const WeaponType_WEAPON_CHEMSPRAY: WeaponType = 7;
pub const WeaponType_WEAPON_GRENADE: WeaponType = 8;
pub const WeaponType_WEAPON_75MM: WeaponType = 9;
pub const WeaponType_WEAPON_105MM: WeaponType = 10;
pub const WeaponType_WEAPON_120MM: WeaponType = 11;
pub const WeaponType_WEAPON_TURRET_GUN: WeaponType = 12;
pub const WeaponType_WEAPON_MAMMOTH_TUSK: WeaponType = 13;
pub const WeaponType_WEAPON_MLRS: WeaponType = 14;
pub const WeaponType_WEAPON_155MM: WeaponType = 15;
pub const WeaponType_WEAPON_M60MG: WeaponType = 16;
pub const WeaponType_WEAPON_TOMAHAWK: WeaponType = 17;
pub const WeaponType_WEAPON_TOW_TWO: WeaponType = 18;
pub const WeaponType_WEAPON_NAPALM: WeaponType = 19;
pub const WeaponType_WEAPON_OBELISK_LASER: WeaponType = 20;
pub const WeaponType_WEAPON_NIKE: WeaponType = 21;
pub const WeaponType_WEAPON_HONEST_JOHN: WeaponType = 22;
pub const WeaponType_WEAPON_STEG: WeaponType = 23;
pub const WeaponType_WEAPON_TREX: WeaponType = 24;
pub const WeaponType_WEAPON_COUNT: WeaponType = 25;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type BSizeType = libc::c_char;
pub const BSizeType_BSIZE_NONE: BSizeType = -1;
pub const BSizeType_BSIZE_11: BSizeType = 0;
pub const BSizeType_BSIZE_21: BSizeType = 1;
pub const BSizeType_BSIZE_12: BSizeType = 2;
pub const BSizeType_BSIZE_22: BSizeType = 3;
pub const BSizeType_BSIZE_23: BSizeType = 4;
pub const BSizeType_BSIZE_32: BSizeType = 5;
pub const BSizeType_BSIZE_33: BSizeType = 6;
pub const BSizeType_BSIZE_42: BSizeType = 7;
pub const BSizeType_BSIZE_55: BSizeType = 8;
pub const BSizeType_BSIZE_COUNT: BSizeType = 9;
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_SW_X1: DirType = 152;
pub const DirType_DIR_SW_X2: DirType = 144;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 254;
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
pub type LandType = u8;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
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
pub struct TheaterDataType {
    pub Name: [libc::c_char; 16],
    pub Root: [libc::c_char; 10],
    pub Suffix: [libc::c_char; 4],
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
pub struct MixFileClass {}
impl MixFileClass {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const ::libc::c_void);
    }
}
pub unsafe fn Get_Resolution_Factor_2() -> i32 {
    return (1);
}
pub unsafe fn Get_Build_Frame_Count_3(mut _a0: *const ::libc::c_void) -> u16 {
    return ((0) as u16);
}
pub unsafe fn Cell_Coord_4(mut cell: i16) -> u32 {
    return ((((((cell as i32) & (4032)) << (2)) | (128))
        | ((((((cell as i32) & (63)) << (1)) + (1)) << (7)) << (16))) as u32);
}
pub unsafe fn Bound_5(mut original: i32, mut minval: i32, mut maxval: i32) -> i32 {
    if ((original) < (minval)) {
        return minval;
    }
    if ((original) > (maxval)) {
        return maxval;
    }
    return original;
}
pub unsafe fn Fixed_To_Cardinal_6(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
pub unsafe fn _makepath_7(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_8(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_8(___dest, ext, ___n)
        });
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
pub struct WeaponTypeClass {
    pub Attack: u8,
    pub ROF: u8,
    pub Range: i32,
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
pub struct UnitTypeClass {
    pub Cost: i32,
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
pub struct AircraftTypeClass {
    pub Cost: i32,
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
pub struct SmudgeTypeClass {}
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
pub struct HouseTypeClass {
    pub House: HousesType,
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
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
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
pub struct ObjectClass {}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct BuildingClass {
    pub IsInLimbo: u32,
    pub IsLeader: u32,
    pub Radio: u32,
    pub ActLike: HousesType,
    pub Mission: MissionType,
    pub House: *mut HouseClass,
    pub Class: *const BuildingTypeClass,
}
impl BuildingClass {
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return (((*this).Radio as i32) != (0));
    }
}
pub type anon_11 = u32;
pub const anon_11_BUILDINGS_CAPACITY: anon_11 = 16;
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
pub struct BuildingHeap {
    Storage: [BuildingClass; 16],
    ActiveCount: i32,
}
impl BuildingHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingClass {
        return ((&(*this).Storage[(index) as usize] as *const BuildingClass) as *const BuildingClass
            as *mut BuildingClass);
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
}
impl DefaultConstructibleUnsafe for BuildingHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: BuildingClass = <BuildingClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for BuildingHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingHeap = <BuildingHeap>::zero_init();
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
pub struct SpecialClass {
    pub IsRoad: i32,
    pub IsSeparate: i32,
    pub IsNamed: i32,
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
pub struct CellClass {}
impl CellClass {
    pub unsafe fn Is_Generally_Clear(this: *const Self) -> bool {
        return (true);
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
pub struct MapClass {}
impl MapClass {
    pub unsafe fn In_Radar(this: *const Self, mut _a0: i16) -> bool {
        return (true);
    }
}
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
pub struct AbstractTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(this: *mut Self, mut name: i32, mut ini: *const libc::c_char) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_24(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Name_String(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName).as_ptr();
    }
}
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
pub struct ObjectTypeClass {
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const ::libc::c_void,
    pub RadarIcon: *const ::libc::c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut is_sentient: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut fullname: i32,
        mut name: *const libc::c_char,
        mut armor: ArmorType,
        mut strength: u16,
    ) {
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsFlammable).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).IsSentient = (is_sentient as u32);
        (*this).IsFlammable = (is_flammable as u32);
        (*this).IsCrushable = (is_crushable as u32);
        (*this).IsStealthy = (is_stealthy as u32);
        (*this).IsSelectable = (is_selectable as u32);
        (*this).IsLegalTarget = (is_legal_target as u32);
        (*this).IsInsignificant = (is_insignificant as u32);
        (*this).IsImmune = (is_immune as u32);
        (*this).Armor = armor;
        (*this).MaxStrength = strength;
        (*this).ImageData = std::ptr::null();
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).ImageData;
    }
}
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
pub struct TechnoTypeClass {
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsTwoShooter: u32,
    pub IsRepairable: u32,
    pub IsBuildable: u32,
    pub IsCrew: u32,
    pub IsTransporter: u32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Scenario: u8,
    pub Level: u8,
    pub Pre: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub MaxAmmo: i32,
    pub Ownable: u16,
    pub CameoData: *const ::libc::c_void,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
}
impl TechnoTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut name: i32,
        mut ininame: *const libc::c_char,
        mut level: u8,
        mut pre: i32,
        mut is_leader: bool,
        mut is_scanner: bool,
        mut is_nominal: bool,
        mut is_transporter: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_theater: bool,
        mut is_twoshooter: bool,
        mut is_turret_equipped: bool,
        mut is_repairable: bool,
        mut is_buildable: bool,
        mut is_crew: bool,
        mut ammo: i32,
        mut strength: u16,
        mut maxspeed: MPHType,
        mut sightrange: i32,
        mut cost: i32,
        mut scenario: i32,
        mut risk: i32,
        mut reward: i32,
        mut ownable: i32,
        mut primary: WeaponType,
        mut secondary: WeaponType,
        mut armor: ArmorType,
    ) {
        (&raw mut (*this).IsLeader).write(0_u32);
        (&raw mut (*this).IsScanner).write(0_u32);
        (&raw mut (*this).IsNominal).write(0_u32);
        (&raw mut (*this).IsTheater).write(0_u32);
        (&raw mut (*this).IsTurretEquipped).write(0_u32);
        (&raw mut (*this).IsTwoShooter).write(0_u32);
        (&raw mut (*this).IsRepairable).write(0_u32);
        (&raw mut (*this).IsBuildable).write(0_u32);
        (&raw mut (*this).IsCrew).write(0_u32);
        (&raw mut (*this).IsTransporter).write(0_u32);
        (&raw mut (*this).SightRange).write(0_i32);
        (&raw mut (*this).Cost).write(0_i32);
        (&raw mut (*this).Scenario).write(0_u8);
        (&raw mut (*this).Level).write(0_u8);
        (&raw mut (*this).Pre).write(0_i32);
        (&raw mut (*this).Risk).write(0_i32);
        (&raw mut (*this).Reward).write(0_i32);
        (&raw mut (*this).MaxSpeed).write(0_u8);
        (&raw mut (*this).MaxAmmo).write(0_i32);
        (&raw mut (*this).Ownable).write(0_u16);
        (&raw mut (*this).CameoData).write(std::ptr::null());
        (&raw mut (*this).Primary).write((0 as libc::c_char));
        (&raw mut (*this).Secondary).write((0 as libc::c_char));
        (*this).Level = level;
        (*this).Pre = pre;
        (*this).MaxAmmo = ammo;
        (*this).MaxSpeed = maxspeed;
        (*this).CameoData = std::ptr::null();
        {
            {
                (*this).Primary = primary;
                (*this).Secondary = secondary
            };
            (*this).Cost = cost
        };
        (*this).IsLeader = (is_leader as u32);
        (*this).IsScanner = (is_scanner as u32);
        (*this).IsTransporter = (is_transporter as u32);
        (*this).IsTwoShooter = (is_twoshooter as u32);
        (*this).IsBuildable = (is_buildable as u32);
        (*this).IsCrew = (is_crew as u32);
        (*this).IsTheater = (is_theater as u32);
        (*this).IsRepairable = (is_repairable as u32);
        (*this).IsTurretEquipped = (is_turret_equipped as u32);
        (*this).IsNominal = (is_nominal as u32);
        (*this).Ownable = (ownable as u16);
        (*this).Reward = reward;
        (*this).Scenario = (scenario as u8);
        (*this).SightRange = sightrange;
        (*this).Risk = 0;
    }
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).CameoData;
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return ((*this).Name);
    }
    pub unsafe fn Raw_Cost(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
}
impl TechnoTypeClass {}
pub type BuildingTypeClass_BuildingTypeClassRepairEnums = u32;
pub const BuildingTypeClass_BuildingTypeClassRepairEnums_REPAIR_PERCENT:
    BuildingTypeClass_BuildingTypeClassRepairEnums = 102;
pub const BuildingTypeClass_BuildingTypeClassRepairEnums_REPAIR_STEP:
    BuildingTypeClass_BuildingTypeClassRepairEnums = 5;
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
pub struct BuildingTypeClass_AnimControlType {
    pub Start: i32,
    pub Count: i32,
    pub Rate: i32,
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
#[cpp_into(StructType, to_StructType)]
pub struct BuildingTypeClass {
    pub IsBibbed: u32,
    pub IsWall: u32,
    pub IsFactory: u32,
    pub IsSimpleDamage: u32,
    pub IsSturdy: u32,
    pub IsCaptureable: u32,
    pub IsRegulated: u32,
    pub IsUnsellable: u32,
    pub ToBuild: RTTIType,
    pub ExitPoint: u32,
    pub ExitList: *const i16,
    pub Type: StructType,
    pub CanEnter: u32,
    pub StartFace: DirType,
    pub Capacity: u32,
    pub Power: i32,
    pub Drain: i32,
    pub Size: BSizeType,
    pub Anims: [BuildingTypeClass_AnimControlType; 6],
    OccupyList: *const i16,
    OverlapList: *const i16,
    BuildupData: *const ::libc::c_void,
}
impl BuildingTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut type_: StructType,
        mut name: i32,
        mut ininame: *const libc::c_char,
        mut exitpoint: u32,
        mut level: u8,
        mut pre: i32,
        mut is_scanner: bool,
        mut is_regulated: bool,
        mut is_bibbed: bool,
        mut is_nominal: bool,
        mut is_wall: bool,
        mut is_factory: bool,
        mut is_captureable: bool,
        mut is_flammable: bool,
        mut is_simpledamage: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_theater: bool,
        mut is_turret_equipped: bool,
        mut is_twoshooter: bool,
        mut is_repairable: bool,
        mut is_buildable: bool,
        mut is_crew: bool,
        mut is_sturdy: bool,
        mut tobuild: RTTIType,
        mut sframe: DirType,
        mut strength: u16,
        mut sightrange: i32,
        mut cost: i32,
        mut scenario: i32,
        mut risk: i32,
        mut reward: i32,
        mut ownable: i32,
        mut primary: WeaponType,
        mut secondary: WeaponType,
        mut armor: ArmorType,
        mut canenter: u32,
        mut capacity: u32,
        mut power: i32,
        mut drain: i32,
        mut size: BSizeType,
        mut exitlist: *const i16,
        mut sizelist: *const i16,
        mut overlap: *const i16,
        mut is_unsellable: bool,
    ) {
        (&raw mut (*this).IsBibbed).write(0_u32);
        (&raw mut (*this).IsWall).write(0_u32);
        (&raw mut (*this).IsFactory).write(0_u32);
        (&raw mut (*this).IsSimpleDamage).write(0_u32);
        (&raw mut (*this).IsSturdy).write(0_u32);
        (&raw mut (*this).IsCaptureable).write(0_u32);
        (&raw mut (*this).IsRegulated).write(0_u32);
        (&raw mut (*this).IsUnsellable).write(0_u32);
        (&raw mut (*this).ToBuild).write(0_u8);
        (&raw mut (*this).ExitPoint).write(0_u32);
        (&raw mut (*this).ExitList).write(std::ptr::null());
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).CanEnter).write(0_u32);
        (&raw mut (*this).StartFace).write(0_u8);
        (&raw mut (*this).Capacity).write(0_u32);
        (&raw mut (*this).Power).write(0_i32);
        (&raw mut (*this).Drain).write(0_i32);
        (&raw mut (*this).Size).write((0 as libc::c_char));
        (&raw mut (*this).Anims).write([<BuildingTypeClass_AnimControlType>::default(); 6]);
        (&raw mut (*this).OccupyList).write(std::ptr::null());
        (&raw mut (*this).OverlapList).write(std::ptr::null());
        (&raw mut (*this).BuildupData).write(std::ptr::null());
        (*this).CanEnter = canenter;
        (*this).Capacity = capacity;
        (*this).Drain = drain;
        (*this).ExitList = exitlist;
        (*this).ExitPoint = exitpoint;
        (*this).IsBibbed = (is_bibbed as u32);
        (*this).IsCaptureable = (is_captureable as u32);
        (*this).IsFactory = (is_factory as u32);
        (*this).IsRegulated = (is_regulated as u32);
        (*this).IsUnsellable = (is_unsellable as u32);
        (*this).IsSimpleDamage = (is_simpledamage as u32);
        (*this).IsSturdy = (is_sturdy as u32);
        (*this).IsWall = (is_wall as u32);
        (*this).OccupyList = sizelist;
        (*this).OverlapList = overlap;
        (*this).Power = power;
        (*this).Size = size;
        (*this).StartFace = sframe;
        (*this).ToBuild = tobuild;
        (*this).Type = type_;
        (*this).Anims[(BStateType_BSTATE_CONSTRUCTION) as usize].Start = 0;
        (*this).Anims[(BStateType_BSTATE_CONSTRUCTION) as usize].Count = 1;
        (*this).Anims[(BStateType_BSTATE_CONSTRUCTION) as usize].Rate = 0;
        (*this).Anims[(BStateType_BSTATE_IDLE) as usize].Start = 0;
        (*this).Anims[(BStateType_BSTATE_IDLE) as usize].Count = 1;
        (*this).Anims[(BStateType_BSTATE_IDLE) as usize].Rate = 0;
        (*this).Anims[(BStateType_BSTATE_ACTIVE) as usize].Start = 0;
        (*this).Anims[(BStateType_BSTATE_ACTIVE) as usize].Count = 1;
        (*this).Anims[(BStateType_BSTATE_ACTIVE) as usize].Rate = 0;
        (*this).Anims[(BStateType_BSTATE_AUX1) as usize].Start = 0;
        (*this).Anims[(BStateType_BSTATE_AUX1) as usize].Count = 1;
        (*this).Anims[(BStateType_BSTATE_AUX1) as usize].Rate = 0;
        (*this).Anims[(BStateType_BSTATE_AUX2) as usize].Start = 0;
        (*this).Anims[(BStateType_BSTATE_AUX2) as usize].Count = 1;
        (*this).Anims[(BStateType_BSTATE_AUX2) as usize].Rate = 0;
    }
    pub unsafe fn to_StructType(this: *const Self) -> StructType {
        return ((*this).Type);
    }
    pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (((coord as i64) & (4278255360_i64)) as u32);
    }
    pub unsafe fn Get_Buildup_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*this).BuildupData);
    }
}
pub static mut ExitPyle_26: std::cell::LazyCell<[i16; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        ((((2) * (64)) + (1)) as i16),
        ((((2) * (64)) + (2)) as i16),
        ((((2) * (64)) + (0)) as i16),
        ((((2) * (64)) + (-1_i32)) as i16),
        ((((-1_i32) * (64)) + (-1_i32)) as i16),
        ((((-1_i32) * (64)) + (0)) as i16),
        ((((-1_i32) * (64)) + (1)) as i16),
        ((((-1_i32) * (64)) + (2)) as i16),
        ((((-1_i32) * (64)) + (2)) as i16),
        ((((0) * (64)) + (-1_i32)) as i16),
        ((((0) * (64)) + (2)) as i16),
        ((((1) * (64)) + (2)) as i16),
        ((((1) * (64)) + (-1_i32)) as i16),
        32767_i16,
    ]
});
pub static mut ExitHand_27: std::cell::LazyCell<[i16; 13]> = std::cell::LazyCell::new(|| unsafe {
    [
        ((((3) * (64)) + (2)) as i16),
        ((((3) * (64)) + (1)) as i16),
        ((((3) * (64)) + (0)) as i16),
        ((((2) * (64)) + (2)) as i16),
        ((((3) * (64)) + (-1_i32)) as i16),
        ((((2) * (64)) + (-1_i32)) as i16),
        ((((0) * (64)) + (0)) as i16),
        ((((0) * (64)) + (1)) as i16),
        ((((0) * (64)) + (-1_i32)) as i16),
        ((((0) * (64)) + (2)) as i16),
        ((((1) * (64)) + (2)) as i16),
        ((((1) * (64)) + (-1_i32)) as i16),
        32767_i16,
    ]
});
pub static mut ExitWeap_28: std::cell::LazyCell<[i16; 10]> = std::cell::LazyCell::new(|| unsafe {
    [
        ((((3) * (64)) + (-1_i32)) as i16),
        ((((3) * (64)) + (0)) as i16),
        ((((2) * (64)) + (-1_i32)) as i16),
        ((((3) * (64)) + (1)) as i16),
        ((((1) * (64)) + (-1_i32)) as i16),
        ((((1) * (64)) + (3)) as i16),
        ((((2) * (64)) + (3)) as i16),
        ((((3) * (64)) + (3)) as i16),
        ((((3) * (64)) + (2)) as i16),
        32767_i16,
    ]
});
pub static mut ExitAirstrip_29: std::cell::LazyCell<[i16; 17]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            ((((-1_i32) * (64)) + (-1_i32)) as i16),
            ((((0) * (64)) + (-1_i32)) as i16),
            ((((1) * (64)) + (-1_i32)) as i16),
            ((((2) * (64)) + (-1_i32)) as i16),
            ((((-1_i32) * (64)) + (0)) as i16),
            ((((2) * (64)) + (0)) as i16),
            ((((-1_i32) * (64)) + (1)) as i16),
            ((((2) * (64)) + (1)) as i16),
            ((((-1_i32) * (64)) + (2)) as i16),
            ((((2) * (64)) + (2)) as i16),
            ((((-1_i32) * (64)) + (3)) as i16),
            ((((2) * (64)) + (3)) as i16),
            ((((-1_i32) * (64)) + (4)) as i16),
            ((((0) * (64)) + (4)) as i16),
            ((((1) * (64)) + (4)) as i16),
            ((((2) * (64)) + (4)) as i16),
            32767_i16,
        ]
    });
pub static mut OListSAM_30: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [(-64_i32 as i16), (-((64) - (1)) as i16), 32767_i16] });
pub static mut List32_31: std::cell::LazyCell<[i16; 7]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        1_i16,
        2_i16,
        64_i16,
        (((64) + (1)) as i16),
        (((64) + (2)) as i16),
        32767_i16,
    ]
});
pub static mut List22_0011_32: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [64_i16, (((64) + (1)) as i16), 32767_i16] });
pub static mut List22_1100_33: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut ListFix_34: std::cell::LazyCell<[i16; 6]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_i16,
        64_i16,
        (((64) + (1)) as i16),
        (((64) + (2)) as i16),
        ((((64) + (64)) + (1)) as i16),
        32767_i16,
    ]
});
pub static mut StoreList_35: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut List2_36: std::cell::LazyCell<[i16; 5]> = std::cell::LazyCell::new(|| unsafe {
    [0_i16, 1_i16, (((64) + (1)) as i16), 64_i16, 32767_i16]
});
pub static mut List42_37: std::cell::LazyCell<[i16; 9]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        1_i16,
        2_i16,
        3_i16,
        64_i16,
        (((64) + (1)) as i16),
        (((64) + (2)) as i16),
        (((64) + (3)) as i16),
        32767_i16,
    ]
});
pub static mut ListWestwood_38: std::cell::LazyCell<[i16; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            1_i16,
            2_i16,
            3_i16,
            (((64) + (1)) as i16),
            (((64) + (2)) as i16),
            (((64) + (3)) as i16),
            32767_i16,
        ]
    });
pub static mut OListWestwood_39: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 64_i16, 32767_i16] });
pub static mut ComList_40: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 64_i16, (((64) + (1)) as i16), 32767_i16] });
pub static mut List21_41: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut ListWeap_42: std::cell::LazyCell<[i16; 7]> = std::cell::LazyCell::new(|| unsafe {
    [
        (((64) * (1)) as i16),
        ((((64) * (1)) + (1)) as i16),
        ((((64) * (1)) + (2)) as i16),
        (((64) * (2)) as i16),
        ((((64) * (2)) + (1)) as i16),
        ((((64) * (2)) + (2)) as i16),
        32767_i16,
    ]
});
pub static mut List12_43: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [64_i16, 32767_i16] });
pub static mut ListHand_44: std::cell::LazyCell<[i16; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        64_i16,
        (((64) + (1)) as i16),
        ((((64) * (2)) + (1)) as i16),
        32767_i16,
    ]
});
pub static mut ListTmpl_45: std::cell::LazyCell<[i16; 7]> = std::cell::LazyCell::new(|| unsafe {
    [
        64_i16,
        (((64) + (1)) as i16),
        (((64) + (2)) as i16),
        (((64) * (2)) as i16),
        ((((64) * (2)) + (1)) as i16),
        ((((64) * (2)) + (2)) as i16),
        32767_i16,
    ]
});
pub static mut List0011_46: std::cell::LazyCell<[i16; 3]> = std::cell::LazyCell::new(|| unsafe {
    [
        (((64) * (1)) as i16),
        ((((64) * (1)) + (1)) as i16),
        32767_i16,
    ]
});
pub static mut List1101_47: std::cell::LazyCell<[i16; 4]> = std::cell::LazyCell::new(|| unsafe {
    [0_i16, 1_i16, ((((64) * (1)) + (1)) as i16), 32767_i16]
});
pub static mut List11_48: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut List1_49: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
pub static mut List1100_50: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut List0010_51: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [64_i16, 32767_i16] });
pub static mut List1000_52: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
pub static mut List0100_53: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [1_i16, 32767_i16] });
pub static mut List0111_54: std::cell::LazyCell<[i16; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_i16,
        (((64) * (1)) as i16),
        ((((64) * (1)) + (1)) as i16),
        32767_i16,
    ]
});
pub static mut List1011_55: std::cell::LazyCell<[i16; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        (((64) * (1)) as i16),
        ((((64) * (1)) + (1)) as i16),
        32767_i16,
    ]
});
pub static mut List010111000_56: std::cell::LazyCell<[i16; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            1_i16,
            (((64) * (1)) as i16),
            ((((64) * (1)) + (1)) as i16),
            ((((64) * (1)) + (2)) as i16),
            32767_i16,
        ]
    });
pub static mut List101000111_57: std::cell::LazyCell<[i16; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_i16,
            2_i16,
            (((64) * (2)) as i16),
            ((((64) * (2)) + (1)) as i16),
            ((((64) * (2)) + (2)) as i16),
            32767_i16,
        ]
    });
pub static mut OListFix_58: std::cell::LazyCell<[i16; 5]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        2_i16,
        (((64) + (64)) as i16),
        ((((64) + (64)) + (2)) as i16),
        32767_i16,
    ]
});
pub static mut OListWeap_59: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 2_i16, 32767_i16] });
pub static mut OComList_60: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [1_i16, 32767_i16] });
pub static mut OList12_61: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
pub static mut OListHand_62: std::cell::LazyCell<[i16; 5]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        1_i16,
        (((64) * (2)) as i16),
        (((64) * (1)) as i16),
        32767_i16,
    ]
});
pub static mut OListTmpl_63: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 2_i16, 32767_i16] });
pub static mut ClassTemple_64: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_TEMPLE,
                176,
                c"TMPL".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                7_u8,
                (((1_i64) << (StructType_STRUCT_RADAR as i32)) as i32),
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                1000_u16,
                4,
                3000,
                13,
                0,
                20,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                0_u32,
                0_u32,
                0,
                150,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListTmpl_45)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListTmpl_63)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassEye_65: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_EYE,
                91,
                c"EYE".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                7_u8,
                (((1_i64) << (StructType_STRUCT_RADAR as i32)) as i32),
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                ((160) as DirType),
                500_u16,
                10,
                2800,
                13,
                0,
                100,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                200,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ComList_40)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OComList_60)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassWeapon_66: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_WEAP,
                171,
                c"WEAP".as_ptr(),
                ((((((10) + ((24) / (2))) * (256)) / (24))
                    + (((((((24) * (3)) - ((24) / (2))) - (21)) * (256)) / (24)) << (16)))
                    as u32),
                2_u8,
                (((1_i64) << (StructType_STRUCT_REFINERY as i32)) as i32),
                false,
                false,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_UNITTYPE,
                DirType_DIR_N,
                200_u16,
                3,
                2000,
                5,
                0,
                86,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                0_u32,
                0_u32,
                0,
                30,
                BSizeType_BSIZE_33,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ExitWeap_28)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListWeap_42)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListWeap_59)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassGTower_67: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_GTOWER,
                111,
                c"GTWR".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                2_u8,
                (((1_i64) << (StructType_STRUCT_BARRACKS as i32)) as i32),
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                3,
                500,
                7,
                100,
                25,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_CHAIN_GUN,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                10,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassATower_68: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_ATOWER,
                172,
                c"ATWR".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                4_u8,
                (((1_i64) << (StructType_STRUCT_RADAR as i32)) as i32),
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                300_u16,
                4,
                1000,
                13,
                100,
                30,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_TOW_TWO,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                0_u32,
                0_u32,
                0,
                20,
                BSizeType_BSIZE_12,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List12_43)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OList12_61)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassObelisk_69: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_OBELISK,
                173,
                c"OBLI".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                4_u8,
                (((1_i64) << (StructType_STRUCT_RADAR as i32)) as i32),
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                5,
                1500,
                11,
                100,
                35,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_OBELISK_LASER,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                0_u32,
                0_u32,
                0,
                150,
                BSizeType_BSIZE_12,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List12_43)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OList12_61)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassTurret_70: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_TURRET,
                155,
                c"GUN".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                2_u8,
                (((1_i64) << (StructType_STRUCT_BARRACKS as i32)) as i32),
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                ((208) as DirType),
                200_u16,
                5,
                250,
                8,
                300,
                26,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_TURRET_GUN,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                0_u32,
                0_u32,
                0,
                20,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassConst_71: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_CONST,
                116,
                c"FACT".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                false,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                RTTIType_RTTI_BUILDINGTYPE,
                DirType_DIR_N,
                400_u16,
                3,
                5000,
                1,
                0,
                70,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                30,
                15,
                BSizeType_BSIZE_32,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List32_31)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassRefinery_72: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_REFINERY,
                117,
                c"PROC".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                1_u8,
                (((1_i64) << (StructType_STRUCT_POWER as i32)) as i32),
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                450_u16,
                4,
                2000,
                2,
                0,
                55,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                1000_u32,
                10,
                40,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List010111000_56)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List101000111_57)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassStorage_73: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_STORAGE,
                115,
                c"SILO".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                1_u8,
                (((1_i64) << (StructType_STRUCT_REFINERY as i32)) as i32),
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                150_u16,
                2,
                150,
                2,
                0,
                16,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                1500_u32,
                0,
                10,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StoreList_35)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassHelipad_74: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_HELIPAD,
                113,
                c"HPAD".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                6_u8,
                (((1_i64) << (StructType_STRUCT_BARRACKS as i32)) as i32),
                false,
                false,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_AIRCRAFTTYPE,
                DirType_DIR_N,
                400_u16,
                3,
                1500,
                10,
                0,
                65,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                10,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List2_36)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassCommand_75: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_RADAR,
                112,
                c"HQ".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                2_u8,
                (((1_i64) << (StructType_STRUCT_REFINERY as i32)) as i32),
                true,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                ((160) as DirType),
                500_u16,
                10,
                1000,
                3,
                0,
                20,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                40,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ComList_40)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OComList_60)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassSAM_76: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_SAM,
                90,
                c"SAM".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                6_u8,
                (((1_i64) << (StructType_STRUCT_BARRACKS as i32)) as i32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                3,
                750,
                5,
                300,
                40,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NIKE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                0_u32,
                0_u32,
                0,
                20,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List21_41)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListSAM_30)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassAirStrip_77: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_AIRSTRIP,
                114,
                c"AFLD".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                2_u8,
                (((1_i64) << (StructType_STRUCT_REFINERY as i32)) as i32),
                false,
                true,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_UNITTYPE,
                DirType_DIR_N,
                500_u16,
                5,
                2000,
                5,
                300,
                86,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                0_u32,
                0_u32,
                0,
                30,
                BSizeType_BSIZE_42,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ExitAirstrip_29)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List42_37)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassPower_78: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_POWER,
                159,
                c"NUKE".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                0_u8,
                0_i32,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                300,
                1,
                0,
                50,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                100,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1011_55)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0100_53)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassAdvancedPower_79: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_ADVANCED_POWER,
                160,
                c"NUK2".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                5_u8,
                (((1_i64) << (StructType_STRUCT_POWER as i32)) as i32),
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                300_u16,
                2,
                700,
                13,
                0,
                75,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                200,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1011_55)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0100_53)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassHospital_80: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_HOSPITAL,
                161,
                c"HOSP".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                (((1_i64) << (StructType_STRUCT_BARRACKS as i32)) as i32),
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                500,
                99,
                0,
                20,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                100_u32,
                0,
                20,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List2_36)).as_ptr(),
                std::ptr::null(),
                true,
            );
            __v
        }
    });
pub static mut ClassBioLab_81: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_BIO_LAB,
                174,
                c"BIO".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                (((1_i64) << (StructType_STRUCT_HOSPITAL as i32)) as i32),
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                300_u16,
                2,
                500,
                99,
                0,
                1,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                100_u32,
                0,
                40,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List2_36)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassBarracks_82: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_BARRACKS,
                162,
                c"PYLE".as_ptr(),
                (((((30) * (256)) / (24)) + ((((33) * (256)) / (24)) << (16))) as u32),
                0_u8,
                (((1_i64) << (StructType_STRUCT_POWER as i32)) as i32),
                false,
                true,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_INFANTRYTYPE,
                DirType_DIR_N,
                400_u16,
                3,
                300,
                1,
                0,
                60,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                20,
                BSizeType_BSIZE_22,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ExitPyle_26)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_1100_33)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_0011_32)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassHand_83: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_HAND,
                175,
                c"HAND".as_ptr(),
                (((((36) * (256)) / (24)) + ((((63) * (256)) / (24)) << (16))) as u32),
                0_u8,
                (((1_i64) << (StructType_STRUCT_POWER as i32)) as i32),
                false,
                true,
                true,
                false,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_INFANTRYTYPE,
                DirType_DIR_N,
                400_u16,
                3,
                300,
                2,
                0,
                61,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                20,
                BSizeType_BSIZE_23,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ExitHand_27)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListHand_44)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListHand_62)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassTanker_84: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_TANKER,
                165,
                c"ARCO".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                (((1_i64) << (StructType_STRUCT_POWER as i32)) as i32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                100_u16,
                2,
                0,
                0,
                0,
                1,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List21_41)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassRepair_85: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_REPAIR,
                177,
                c"FIX".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                5_u8,
                (((1_i64) << (StructType_STRUCT_POWER as i32)) as i32),
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                400_u16,
                3,
                1200,
                8,
                0,
                46,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                30,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListFix_34)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListFix_58)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassV01_86: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V01,
                118,
                c"V01".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0011_46)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1100_50)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassV02_87: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V02,
                119,
                c"V02".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0011_46)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1100_50)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassV03_88: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V03,
                120,
                c"V03".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0111_54)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1000_52)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassV04_89: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V04,
                121,
                c"V04".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0011_46)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1100_50)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassV05_90: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V05,
                122,
                c"V05".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_48)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV06_91: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V06,
                123,
                c"V06".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_48)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV07_92: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V07,
                124,
                c"V07".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_48)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV08_93: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V08,
                125,
                c"V08".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV09_94: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V09,
                126,
                c"V09".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV10_95: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V10,
                127,
                c"V10".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV11_96: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V11,
                128,
                c"V11".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV12_97: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V12,
                129,
                c"V12".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV13_98: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V13,
                130,
                c"V13".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV14_99: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V14,
                131,
                c"V14".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV15_100: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V15,
                132,
                c"V15".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV16_101: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V16,
                133,
                c"V16".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV17_102: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V17,
                134,
                c"V17".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV18_103: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V18,
                135,
                c"V18".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                1,
                0,
                0,
                0,
                2,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV19_104: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_PUMP,
                164,
                c"V19".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV20_105: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V20,
                136,
                c"V20".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0011_46)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1100_50)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassV21_106: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V21,
                137,
                c"V21".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1101_47)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0010_51)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassV22_107: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V22,
                138,
                c"V22".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_48)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV23_108: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V23,
                139,
                c"V23".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV24_109: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V24,
                140,
                c"V24".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0011_46)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1100_50)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassV25_110: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V25,
                141,
                c"V25".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0111_54)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1000_52)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassV26_111: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V26,
                142,
                c"V26".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_48)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV27_112: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V27,
                143,
                c"V27".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV28_113: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V28,
                144,
                c"V28".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV29_114: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V29,
                145,
                c"V29".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV30_115: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V30,
                146,
                c"V30".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_48)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV31_116: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V31,
                147,
                c"V31".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_48)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV32_117: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V32,
                148,
                c"V32".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_48)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV33_118: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V33,
                149,
                c"V33".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_48)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV34_119: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V34,
                150,
                c"V34".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV35_120: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V35,
                151,
                c"V35".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV36_121: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V36,
                152,
                c"V36".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut ClassV37_122: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V37,
                153,
                c"V37".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                300_u16,
                2,
                0,
                0,
                0,
                2,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_42,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListWestwood_38)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListWestwood_39)).as_ptr(),
                false,
            );
            __v
        }
    });
pub static mut ClassMission_123: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_MISSION,
                154,
                c"MISS".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                true,
                true,
                true,
                true,
                false,
                false,
                true,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                200_u16,
                2,
                1000,
                0,
                0,
                2,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_32,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List32_31)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut Sandbag_124: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_SANDBAG_WALL,
                166,
                c"SBAG".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                2_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                1_u16,
                0,
                50,
                5,
                0,
                0,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut Cyclone_125: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_CYCLONE_WALL,
                167,
                c"CYCL".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                5_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                1_u16,
                0,
                75,
                9,
                0,
                0,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut Brick_126: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_BRICK_WALL,
                168,
                c"BRIK".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                7_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                1_u16,
                0,
                100,
                13,
                0,
                0,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut Barbwire_127: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_BARBWIRE_WALL,
                169,
                c"BARB".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                98_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                1_u16,
                0,
                25,
                98,
                0,
                0,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
pub static mut Wood_128: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_WOOD_WALL,
                170,
                c"WOOD".as_ptr(),
                (((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u32),
                99_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                1_u16,
                0,
                25,
                98,
                0,
                0,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                0_u32,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_49)).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    });
static mut Pointers_25: std::cell::LazyCell<[*const BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassWeapon_66))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassGTower_67))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassATower_68))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassObelisk_69))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassCommand_75))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassTurret_70))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassConst_71))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassRefinery_72))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassStorage_73))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassHelipad_74))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassSAM_76))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassAirStrip_77))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassPower_78))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassAdvancedPower_79))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassHospital_80))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassBarracks_82))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassTanker_84))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassRepair_85))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassBioLab_81))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassHand_83))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassTemple_64))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassEye_65))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassMission_123))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV01_86))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV02_87))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV03_88))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV04_89))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV05_90))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV06_91))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV07_92))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV08_93))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV09_94))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV10_95))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV11_96))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV12_97))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV13_98))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV14_99))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV15_100))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV16_101))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV17_102))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV18_103))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV19_104))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV20_105))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV21_106))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV22_107))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV23_108))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV24_109))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV25_110))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV26_111))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV27_112))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV28_113))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV29_114))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV30_115))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV31_116))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV32_117))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV33_118))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV34_119))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV35_120))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV36_121))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV37_122))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Sandbag_124))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Cyclone_125))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brick_126))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Barbwire_127))
                as *const BuildingTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Wood_128))
                as *const BuildingTypeClass),
        ]
    });
pub static mut WarFactoryOverlay_129: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
impl BuildingTypeClass {}
impl BuildingTypeClass {
    pub unsafe fn One_Time() {
        {
            let mut sindex: StructType = StructType_STRUCT_FIRST;
            'loop_: while ((sindex as i32) < (StructType_STRUCT_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                    let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                    let building: *const BuildingTypeClass =
                        (unsafe { BuildingTypeClass::As_Reference(sindex) });
                    if ((*building).IsBuildable != 0) {
                        if ((unsafe { Get_Resolution_Factor_2() }) != 0) {
                            (unsafe {
                                sprintf_132(
                                    buffer.as_mut_ptr(),
                                    c"%sICNH".as_ptr(),
                                    Box::new([((*building).IniName.as_ptr()).into()]),
                                )
                            });
                        } else {
                            (unsafe {
                                sprintf_132(
                                    buffer.as_mut_ptr(),
                                    c"%sICON".as_ptr(),
                                    Box::new([((*building).IniName.as_ptr()).into()]),
                                )
                            });
                        }
                        (unsafe {
                            _makepath_7(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (buffer.as_mut_ptr()).cast_const(),
                                c".SHP".as_ptr(),
                            )
                        });
                        (*(&raw const (*building).CameoData).cast_mut()) = (unsafe {
                            MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                        });
                    }
                    (unsafe {
                        sprintf_132(
                            buffer.as_mut_ptr(),
                            c"%sMAKE".as_ptr(),
                            Box::new([((*building).IniName.as_ptr()).into()]),
                        )
                    });
                    (unsafe {
                        _makepath_7(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            c".SHP".as_ptr(),
                        )
                    });
                    let mut dataptr: *const ::libc::c_void =
                        (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    (*(&raw const (*building).BuildupData).cast_mut()) = dataptr;
                    if !(dataptr).is_null() {
                        let mut timedelay: i32 = 1;
                        let mut count: i32 = ((unsafe { Get_Build_Frame_Count_3(dataptr) }) as i32);
                        if (count != 0) {
                            timedelay = (((5) * (15)) / (count));
                        }
                        (unsafe {
                            BuildingTypeClass::Init_Anim(
                                &raw const (*building),
                                BStateType_BSTATE_CONSTRUCTION,
                                0,
                                count,
                                timedelay,
                            )
                        });
                    }
                    (unsafe {
                        _makepath_7(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (*building).IniName.as_ptr(),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*(&raw const (*building).ImageData).cast_mut()) =
                        (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                }
                sindex = (((sindex as i32) + (1)) as StructType);
            }
        }
        let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        (unsafe {
            _makepath_7(
                fullname.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                c"WEAP2".as_ptr(),
                c".SHP".as_ptr(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WarFactoryOverlay_129)) =
            (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
        {
            let mut index: u32 = 0_u32;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[anon_130; 29]>() as usize)
                    .wrapping_div((::std::mem::size_of::<anon_130>() as usize))))
            {
                'for_body: {
                    let mut b: *const BuildingTypeClass = (unsafe {
                        BuildingTypeClass::As_Reference(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _anims_131))
                                [(index) as usize]
                                .Class,
                        )
                    });
                    if !(b).is_null() {
                        (unsafe {
                            let _state: BStateType =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _anims_131))
                                    [(index) as usize]
                                    .Stage;
                            let _start: i32 =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _anims_131))
                                    [(index) as usize]
                                    .Start;
                            let _count: i32 =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _anims_131))
                                    [(index) as usize]
                                    .Length;
                            let _rate: i32 =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut _anims_131))
                                    [(index) as usize]
                                    .Rate;
                            BuildingTypeClass::Init_Anim(
                                &raw const (*b),
                                _state,
                                _start,
                                _count,
                                _rate,
                            )
                        });
                    }
                }
                index.postfix_inc();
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
pub struct anon_130 {
    pub Class: StructType,
    pub Stage: BStateType,
    pub Start: i32,
    pub Length: i32,
    pub Rate: i32,
}
static mut _anims_131: std::cell::LazyCell<[anon_130; 29]> = std::cell::LazyCell::new(|| unsafe {
    [
        anon_130 {
            Class: StructType_STRUCT_OBELISK,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 4,
            Rate: 15,
        },
        anon_130 {
            Class: StructType_STRUCT_ADVANCED_POWER,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 4,
            Rate: 15,
        },
        anon_130 {
            Class: StructType_STRUCT_AIRSTRIP,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 16,
            Rate: 3,
        },
        anon_130 {
            Class: StructType_STRUCT_BARRACKS,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 10,
            Rate: 3,
        },
        anon_130 {
            Class: StructType_STRUCT_BARRACKS,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 10,
            Rate: 3,
        },
        anon_130 {
            Class: StructType_STRUCT_CONST,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 4,
            Length: 20,
            Rate: 3,
        },
        anon_130 {
            Class: StructType_STRUCT_CONST,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 4,
            Rate: 3,
        },
        anon_130 {
            Class: StructType_STRUCT_EYE,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 16,
            Rate: 4,
        },
        anon_130 {
            Class: StructType_STRUCT_HELIPAD,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 7,
            Rate: 4,
        },
        anon_130 {
            Class: StructType_STRUCT_HELIPAD,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 0,
            Rate: 0,
        },
        anon_130 {
            Class: StructType_STRUCT_HOSPITAL,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 4,
            Rate: 3,
        },
        anon_130 {
            Class: StructType_STRUCT_POWER,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 4,
            Rate: 15,
        },
        anon_130 {
            Class: StructType_STRUCT_PUMP,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 14,
            Rate: 4,
        },
        anon_130 {
            Class: StructType_STRUCT_RADAR,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 16,
            Rate: 4,
        },
        anon_130 {
            Class: StructType_STRUCT_REFINERY,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 12,
            Length: 7,
            Rate: 4,
        },
        anon_130 {
            Class: StructType_STRUCT_REFINERY,
            Stage: BStateType_BSTATE_AUX1,
            Start: 19,
            Length: 5,
            Rate: 4,
        },
        anon_130 {
            Class: StructType_STRUCT_REFINERY,
            Stage: BStateType_BSTATE_AUX2,
            Start: 24,
            Length: 6,
            Rate: 4,
        },
        anon_130 {
            Class: StructType_STRUCT_REFINERY,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 6,
            Rate: 4,
        },
        anon_130 {
            Class: StructType_STRUCT_REFINERY,
            Stage: BStateType_BSTATE_FULL,
            Start: 6,
            Length: 6,
            Rate: 4,
        },
        anon_130 {
            Class: StructType_STRUCT_REPAIR,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 7,
            Rate: 2,
        },
        anon_130 {
            Class: StructType_STRUCT_REPAIR,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 1,
            Rate: 0,
        },
        anon_130 {
            Class: StructType_STRUCT_TEMPLE,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 1,
            Rate: 0,
        },
        anon_130 {
            Class: StructType_STRUCT_V20,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 3,
            Rate: 3,
        },
        anon_130 {
            Class: StructType_STRUCT_V21,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 3,
            Rate: 3,
        },
        anon_130 {
            Class: StructType_STRUCT_V22,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 3,
            Rate: 3,
        },
        anon_130 {
            Class: StructType_STRUCT_V23,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 3,
            Rate: 3,
        },
        anon_130 {
            Class: StructType_STRUCT_WEAP,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 1,
            Rate: 0,
        },
        anon_130 {
            Class: StructType_STRUCT_WEAP,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 1,
            Rate: 0,
        },
        anon_130 {
            Class: StructType_STRUCT_TEMPLE,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 5,
            Rate: 1,
        },
    ]
});
impl BuildingTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> StructType {
        if !(name).is_null() {
            {
                let mut classid: StructType = StructType_STRUCT_FIRST;
                'loop_: while ((classid as i32) < (StructType_STRUCT_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_133(
                                (*(unsafe { BuildingTypeClass::As_Reference(classid) }))
                                    .IniName
                                    .as_ptr(),
                                name,
                            )
                        }) == (0))
                        {
                            return (classid);
                        }
                    }
                    classid = (((classid as i32) + (1)) as StructType);
                }
            }
        }
        return (StructType_STRUCT_NONE);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Create_And_Place(
        this: *const Self,
        mut cell: i16,
        mut house: HousesType,
    ) -> bool {
        let mut ptr: *mut BuildingClass = std::ptr::null_mut();
        ptr = {
            let __p: *mut BuildingClass = Box::leak(Box::new(<BuildingClass>::zero_init()));
            BuildingClass::construct_1(__p, (*this).Type, house);
            __p
        };
        if !(ptr).is_null() {
            return (unsafe {
                BuildingClass::Unlimbo(
                    &raw mut (*ptr),
                    (unsafe { Cell_Coord_4(cell) }),
                    DirType_DIR_N,
                )
            });
        }
        return (false);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        let mut htype: HousesType = HousesType_HOUSE_NEUTRAL;
        if !(house).is_null() {
            htype = (*(*house).Class).House;
        }
        return ({
            let __p: *mut BuildingClass = Box::leak(Box::new(<BuildingClass>::zero_init()));
            BuildingClass::construct_1(__p, (*this).Type, htype);
            __p
        });
    }
}
impl BuildingTypeClass {
    unsafe fn Init_Anim(
        this: *const Self,
        mut state: BStateType,
        mut start: i32,
        mut count: i32,
        mut rate: i32,
    ) {
        (*(&raw const (*this).Anims[(state) as usize].Start).cast_mut()) = start;
        (*(&raw const (*this).Anims[(state) as usize].Count).cast_mut()) = count;
        (*(&raw const (*this).Anims[(state) as usize].Rate).cast_mut()) = rate;
    }
}
impl BuildingTypeClass {
    pub unsafe fn Legal_Placement(this: *const Self, mut pos: i16) -> i32 {
        let mut offset: *const i16 = std::ptr::null();
        if ((pos as i32) == (-1_i32)) {
            return ((false) as i32);
        }
        offset = (unsafe { BuildingTypeClass::Occupy_List(this, true) });
        'loop_: while (((*offset) as i32) != (32767)) {
            let mut cell: i16 = (((pos as i32) + ((*offset.postfix_inc()) as i32)) as i16);
            if !(unsafe {
                MapClass::In_Radar(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_16)),
                    cell,
                )
            }) {
                return ((false) as i32);
            }
            if !(unsafe {
                CellClass::Is_Generally_Clear(
                    &raw const (*(unsafe {
                        MapClass::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_16)),
                            cell,
                        )
                    })),
                )
            }) {
                return ((false) as i32);
            }
        }
        return ((true) as i32);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut intheory: bool,
        mut legal: bool,
        mut house: HousesType,
    ) -> *mut BuildingClass {
        {
            let mut index: i32 = ((unsafe {
                BuildingHeap::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_12)),
                )
            }) - (1));
            'loop_: while ((index) >= (0)) {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        BuildingHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_12,
                            )),
                            index,
                        )
                    });
                    if (((((((!(building).is_null()) && (!((*building).IsInLimbo != 0)))
                        && (((*(*(*building).House).Class).House as i32) == (house as i32)))
                        && (((*(*building).Class).ToBuild as i32)
                            == (RTTIType_RTTI_BUILDINGTYPE as i32)))
                        && (((*building).Mission as i32)
                            != (MissionType_MISSION_DECONSTRUCTION as i32)))
                        && ((((1_i64) << ((*building).ActLike as i32))
                            & ((*this).Ownable as i64))
                            != 0))
                        && ((!(legal))
                            || (unsafe {
                                let _house: HousesType = (*building).ActLike;
                                HouseClass::Can_Build(
                                    &raw const (*((*building).House).cast_const()),
                                    (*this).Type,
                                    _house,
                                )
                            })))
                        && ((intheory)
                            || (!(unsafe {
                                BuildingClass::In_Radio_Contact(
                                    &raw const (*(building).cast_const()),
                                )
                            })))
                    {
                        return (building);
                    }
                }
                index.postfix_dec();
            }
        }
        return std::ptr::null_mut();
    }
}
impl BuildingTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_1)) as i32))
        {
            let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
            {
                let mut sindex: StructType = StructType_STRUCT_FIRST;
                'loop_: while ((sindex as i32) < (StructType_STRUCT_COUNT as i32)) {
                    'for_body: {
                        let mut classptr: *const BuildingTypeClass =
                            (unsafe { BuildingTypeClass::As_Reference(sindex) });
                        if ((*classptr).IsTheater != 0) {
                            (unsafe {
                                _makepath_7(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (*classptr).IniName.as_ptr(),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_0))
                                        [(theater) as usize]
                                        .Suffix
                                        .as_ptr(),
                                )
                            });
                            (*(&raw const (*classptr).ImageData).cast_mut()) = (unsafe {
                                MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                            });
                        }
                        if ((unsafe { Get_Resolution_Factor_2() }) != 0) {
                            let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                            let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                            let mut cameo_ptr: *const ::libc::c_void = std::ptr::null();
                            (*(&raw const (*classptr).CameoData).cast_mut()) = std::ptr::null();
                            (unsafe {
                                sprintf_132(
                                    buffer.as_mut_ptr(),
                                    c"%.4sICNH".as_ptr(),
                                    Box::new([((*classptr).IniName.as_ptr()).into()]),
                                )
                            });
                            (unsafe {
                                _makepath_7(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (buffer.as_mut_ptr()).cast_const(),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_0))
                                        [(theater) as usize]
                                        .Suffix
                                        .as_ptr(),
                                )
                            });
                            cameo_ptr = (unsafe {
                                MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                            });
                            if !(cameo_ptr).is_null() {
                                (*(&raw const (*classptr).CameoData).cast_mut()) = cameo_ptr;
                            }
                        }
                    }
                    sindex = (((sindex as i32) + (1)) as StructType);
                }
            }
        }
    }
}
impl BuildingTypeClass {
    pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _dimensions_135))
            [((*this).Size) as usize]
            .Width)
            * (24));
        (*width) -= ((*width) / (5));
        (*height) = (((*std::cell::LazyCell::force_mut(&mut *&raw mut _dimensions_135))
            [((*this).Size) as usize]
            .Height)
            * (24));
        (*height) -= ((*height) / (5));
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
pub struct anon_134 {
    pub Width: i32,
    pub Height: i32,
}
static mut _dimensions_135: std::cell::LazyCell<[anon_134; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            anon_134 {
                Width: 1,
                Height: 1,
            },
            anon_134 {
                Width: 2,
                Height: 1,
            },
            anon_134 {
                Width: 1,
                Height: 2,
            },
            anon_134 {
                Width: 2,
                Height: 2,
            },
            anon_134 {
                Width: 2,
                Height: 3,
            },
            anon_134 {
                Width: 3,
                Height: 2,
            },
            anon_134 {
                Width: 3,
                Height: 3,
            },
            anon_134 {
                Width: 4,
                Height: 2,
            },
            anon_134 {
                Width: 5,
                Height: 5,
            },
        ]
    });
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_25))[(type_) as usize]);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, mut placement: bool) -> *const i16 {
        let mut bib: SmudgeType = SmudgeType_SMUDGE_NONE;
        let mut cell: i16 = 0_i16;
        if ((placement)
            && (unsafe { BuildingTypeClass::Bib_And_Offset(this, &mut bib, &mut cell) }))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_13)).IsRoad != 0)
                && ((((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) }) as i32)
                    == (StructType_STRUCT_BARRACKS as i32))
                    || ((placement)
                        && (((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) })
                            as i32)
                            == (StructType_STRUCT_REFINERY as i32)))))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_13)).IsRoad != 0)
                && (((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) }) as i32)
                    == (StructType_STRUCT_BARRACKS as i32))
            {
                bib = SmudgeType_SMUDGE_BIB3;
                cell = 0_i16;
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_13)).IsRoad != 0)
                && (((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) }) as i32)
                    == (StructType_STRUCT_REFINERY as i32))
            {
                bib = SmudgeType_SMUDGE_BIB2;
                cell = 64_i16;
            }
            let smudge: *const SmudgeTypeClass = (unsafe { SmudgeTypeClass::As_Reference(bib) });
            let mut dest: *mut i16 =
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_136))[(0) as usize]
                    as *mut i16);
            let mut src: *const i16 =
                (unsafe { SmudgeTypeClass::Occupy_List(&raw const (*smudge)) });
            'loop_: while (((*src) as i32) != (32767)) {
                (*dest.postfix_inc()) = ((((*src.postfix_inc()) as i32) + (cell as i32)) as i16);
            }
            src = (*this).OccupyList;
            'loop_: while (!(src).is_null()) && (((*src) as i32) != (32767)) {
                (*dest.postfix_inc()) = (*src.postfix_inc());
            }
            (*dest) = 32767_i16;
            return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_136))[(0) as usize]
                as *mut i16)
                .cast_const();
        }
        if !((*this).OccupyList).is_null() {
            return ((*this).OccupyList);
        };
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _templap_137))[(0) as usize]
            as *const i16);
    }
}
static mut _list_136: std::cell::LazyCell<[i16; 25]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 25] });
static mut _templap_137: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
impl BuildingTypeClass {
    pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        if !((*this).OverlapList).is_null() {
            return ((*this).OverlapList);
        };
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _templap_138))[(0) as usize]
            as *const i16);
    }
}
static mut _templap_138: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
impl BuildingTypeClass {
    pub unsafe fn Width(this: *const Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut width_139))
            [((*this).Size) as usize]);
    }
}
static mut width_139: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 1, 2, 2, 3, 3, 4, 5] });
impl BuildingTypeClass {
    pub unsafe fn Height(this: *const Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut height_140))
            [((*this).Size) as usize]);
    }
}
static mut height_140: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [1, 1, 2, 2, 3, 2, 3, 2, 5] });
impl BuildingTypeClass {
    pub unsafe fn Repair_Cost(this: *const Self) -> i32 {
        let mut cost: i32 = (((unsafe { BuildingTypeClass::Raw_Cost(this) })
            * (BuildingTypeClass_BuildingTypeClassRepairEnums_REPAIR_STEP as i32))
            / ((*this).MaxStrength as i32));
        cost /= 2;
        cost = (if ((cost) > (1)) { (cost) } else { (1) });
        cost = ((unsafe {
            Fixed_To_Cardinal_6(
                (cost as u32),
                (BuildingTypeClass_BuildingTypeClassRepairEnums_REPAIR_PERCENT as u32),
            )
        }) as i32);
        return (if ((cost) > (1)) { (cost) } else { (1) });
    }
}
impl BuildingTypeClass {
    pub unsafe fn Repair_Step(this: *const Self) -> i32 {
        return ((BuildingTypeClass_BuildingTypeClassRepairEnums_REPAIR_STEP) as i32);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Bib_And_Offset(this: *const Self, bib: *mut SmudgeType, cell: *mut i16) -> bool {
        (*bib) = SmudgeType_SMUDGE_NONE;
        if ((*this).IsBibbed != 0)
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_13)).IsRoad != 0))
        {
            'switch: {
                match { (unsafe { BuildingTypeClass::Width(this) }) } {
                    __v if __v == 2 => {
                        (*bib) = SmudgeType_SMUDGE_BIB3;
                        break 'switch;
                    }
                    __v if __v == 3 => {
                        (*bib) = SmudgeType_SMUDGE_BIB2;
                        break 'switch;
                    }
                    __v if __v == 4 => {
                        (*bib) = SmudgeType_SMUDGE_BIB1;
                        break 'switch;
                    }
                    _ => {}
                }
            };
            if (((*bib) as i32) != (SmudgeType_SMUDGE_NONE as i32)) {
                {
                    let __tmp_0 = (((unsafe { BuildingTypeClass::Height(this) }) - (1)) * (64));
                    (*cell) = (((*cell) as i32) + __tmp_0) as i16
                };
            }
        }
        return (((*bib) as i32) != (SmudgeType_SMUDGE_NONE as i32));
    }
}
impl BuildingTypeClass {
    pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        return (unsafe { Bound_5(((((*this).Capacity).wrapping_div(100_u32)) as i32), 0, 10) });
    }
}
impl BuildingTypeClass {
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_14)) == (3))
            && (((*this).Type as i32) == (StructType_STRUCT_MISSION as i32))
        {
            return (698);
        }
        if (((((((!((*this).IsNominal != 0))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_13)).IsNamed != 0))
            || ((*this).IsWall != 0))
            || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_15)))
            || (((*this).Type as i32) == (StructType_STRUCT_V23 as i32)))
            || (((*this).Type as i32) == (StructType_STRUCT_V30 as i32)))
            || (((*this).Type as i32) == (StructType_STRUCT_MISSION as i32)))
            || (((*this).Type as i32) == (StructType_STRUCT_BIO_LAB as i32))
        {
            return (unsafe { TechnoTypeClass::Full_Name((this).cast_const()) });
        }
        return (649);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Raw_Cost(this: *const Self) -> i32 {
        let mut cost: i32 = (unsafe { TechnoTypeClass::Raw_Cost((this).cast_const()) });
        if (((*this).Type as i32) == (StructType_STRUCT_HELIPAD as i32)) {
            cost -=
                (*(unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_ORCA) })).Cost;
        }
        if (((*this).Type as i32) == (StructType_STRUCT_REFINERY as i32)) {
            cost -= (*(unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER) })).Cost;
        }
        return (cost);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_13)).IsSeparate != 0)
            && (((*this).Type as i32) == (StructType_STRUCT_HELIPAD as i32))
        {
            return (unsafe { BuildingTypeClass::Raw_Cost(this) });
        }
        return (unsafe { TechnoTypeClass::Cost_Of((this).cast_const()) });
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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl BuildingClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: StructType, mut house: HousesType) {
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsLeader).write(0_u32);
        (&raw mut (*this).Radio).write(0_u32);
        (&raw mut (*this).ActLike).write(house);
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Class).write((unsafe { BuildingTypeClass::As_Reference(type_) }));
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BdataCreateCalls_17)) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BdataCreateType_18))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut BdataCreateCalls_17)) as usize] =
                (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BdataCreateHouse_19))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut BdataCreateCalls_17)) as usize] =
                (house as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BdataCreateCalls_17)).postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsLeader).write(0_u32);
        (&raw mut (*this).Radio).write(0_u32);
        (&raw mut (*this).ActLike).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Class).write(std::ptr::null());
    }
}
pub static mut Theaters_0: std::cell::LazyCell<[TheaterDataType; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"DESERT\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"DESERT\0\0\0\0"),
                Suffix: std::mem::transmute(*b"DES\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"JUNGLE\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"JUNGLE\0\0\0\0"),
                Suffix: std::mem::transmute(*b"JUN\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERAT\0\0"),
                Suffix: std::mem::transmute(*b"TEM\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"WINTER\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"WINTER\0\0\0\0"),
                Suffix: std::mem::transmute(*b"WIN\0"),
            },
        ]
    });
pub static mut LastTheater_1: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut UnitCosts_141: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe { UnitTypeClass { Cost: 1400 } });
pub static mut AircraftCosts_142: std::cell::LazyCell<AircraftTypeClass> =
    std::cell::LazyCell::new(|| unsafe { AircraftTypeClass { Cost: 1200 } });
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut _a0: UnitType) -> *const UnitTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut UnitCosts_141));
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut _a0: AircraftType) -> *const AircraftTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftCosts_142));
    }
}
pub static mut BibType_143: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe { <SmudgeTypeClass>::default() });
pub static mut BibOccupy_144: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut _a0: SmudgeType) -> *const SmudgeTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut BibType_143));
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut BibOccupy_144)).as_ptr();
    }
}
impl HouseClass {
    pub unsafe fn Can_Build(this: *const Self, mut _a0: StructType, mut _a1: HousesType) -> bool {
        return true;
    }
}
impl BuildingClass {}
impl BuildingClass {
    pub unsafe fn Unlimbo(this: *mut Self, mut pos: u32, mut dir: DirType) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BdataUnlimboCalls_20)) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BdataUnlimboType_21))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut BdataUnlimboCalls_20)) as usize] =
                ((*this).ActLike as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BdataUnlimboCoord_22))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut BdataUnlimboCalls_20)) as usize] =
                (pos as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BdataUnlimboDir_23))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut BdataUnlimboCalls_20)) as usize] =
                (dir as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BdataUnlimboCalls_20)).postfix_inc();
        return true;
    }
}
pub static mut Buildings_12: std::cell::LazyCell<BuildingHeap> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingHeap = <BuildingHeap>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut BdataHouseType_10: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        HouseTypeClass {
            House: HousesType_HOUSE_GOOD,
        }
    });
pub static mut BdataHouse_9: std::cell::LazyCell<HouseClass> =
    std::cell::LazyCell::new(|| unsafe {
        HouseClass {
            Class: (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BdataHouseType_10))
                as *mut HouseTypeClass),
        }
    });
impl BuildingHeap {
    pub unsafe fn Add(this: *mut Self) -> *mut BuildingClass {
        if (((*this).ActiveCount) < (anon_11_BUILDINGS_CAPACITY as i32)) {
            let mut building: *mut BuildingClass =
                (&mut (*this).Storage[((*this).ActiveCount) as usize] as *mut BuildingClass);
            (*building).Class =
                (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_CONST) });
            (*building).House =
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BdataHouse_9))
                    as *mut HouseClass);
            (*building).ActLike = HousesType_HOUSE_GOOD;
            (*building).Mission = MissionType_MISSION_NONE;
            (*building).IsInLimbo = 0_u32;
            (*building).Radio = 0_u32;
            (*this).ActiveCount.postfix_inc();
            return (building);
        }
        return std::ptr::null_mut();
    }
}
pub static mut Special_13: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe {
        SpecialClass {
            IsRoad: 0,
            IsSeparate: 0,
            IsNamed: 0,
        }
    });
pub static mut Scenario_14: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Debug_Map_15: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ClearCell_145: std::cell::LazyCell<CellClass> =
    std::cell::LazyCell::new(|| unsafe { <CellClass>::default() });
impl MapClass {
    pub unsafe fn operator_index(this: *const Self, mut _a0: i16) -> *mut CellClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ClearCell_145));
    }
}
pub static mut Map_16: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { <MapClass>::default() });
pub static mut BdataCreateCalls_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BdataCreateType_18: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut BdataCreateHouse_19: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut BdataUnlimboCalls_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BdataUnlimboType_21: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut BdataUnlimboCoord_22: std::cell::LazyCell<[u32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32; 32] });
pub static mut BdataUnlimboDir_23: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub unsafe fn stricmp_133(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while true {
        let mut ca: u8 = ((*a.postfix_inc()) as u8);
        let mut cb: u8 = ((*b.postfix_inc()) as u8);
        if ((ca as i32) >= (('A' as libc::c_char) as i32))
            && ((ca as i32) <= (('Z' as libc::c_char) as i32))
        {
            ca = (((ca as i32) + ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32)))
                as u8);
        }
        if ((cb as i32) >= (('A' as libc::c_char) as i32))
            && ((cb as i32) <= (('Z' as libc::c_char) as i32))
        {
            cb = (((cb as i32) + ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32)))
                as u8);
        }
        if ((ca as i32) != (cb as i32)) {
            return ((ca as i32) - (cb as i32));
        }
        if ((ca as i32) == (0)) {
            return 0;
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ExitPyle_26);
    std::cell::LazyCell::force(&*&raw const ExitHand_27);
    std::cell::LazyCell::force(&*&raw const ExitWeap_28);
    std::cell::LazyCell::force(&*&raw const ExitAirstrip_29);
    std::cell::LazyCell::force(&*&raw const OListSAM_30);
    std::cell::LazyCell::force(&*&raw const List32_31);
    std::cell::LazyCell::force(&*&raw const List22_0011_32);
    std::cell::LazyCell::force(&*&raw const List22_1100_33);
    std::cell::LazyCell::force(&*&raw const ListFix_34);
    std::cell::LazyCell::force(&*&raw const StoreList_35);
    std::cell::LazyCell::force(&*&raw const List2_36);
    std::cell::LazyCell::force(&*&raw const List42_37);
    std::cell::LazyCell::force(&*&raw const ListWestwood_38);
    std::cell::LazyCell::force(&*&raw const OListWestwood_39);
    std::cell::LazyCell::force(&*&raw const ComList_40);
    std::cell::LazyCell::force(&*&raw const List21_41);
    std::cell::LazyCell::force(&*&raw const ListWeap_42);
    std::cell::LazyCell::force(&*&raw const List12_43);
    std::cell::LazyCell::force(&*&raw const ListHand_44);
    std::cell::LazyCell::force(&*&raw const ListTmpl_45);
    std::cell::LazyCell::force(&*&raw const List0011_46);
    std::cell::LazyCell::force(&*&raw const List1101_47);
    std::cell::LazyCell::force(&*&raw const List11_48);
    std::cell::LazyCell::force(&*&raw const List1_49);
    std::cell::LazyCell::force(&*&raw const List1100_50);
    std::cell::LazyCell::force(&*&raw const List0010_51);
    std::cell::LazyCell::force(&*&raw const List1000_52);
    std::cell::LazyCell::force(&*&raw const List0100_53);
    std::cell::LazyCell::force(&*&raw const List0111_54);
    std::cell::LazyCell::force(&*&raw const List1011_55);
    std::cell::LazyCell::force(&*&raw const List010111000_56);
    std::cell::LazyCell::force(&*&raw const List101000111_57);
    std::cell::LazyCell::force(&*&raw const OListFix_58);
    std::cell::LazyCell::force(&*&raw const OListWeap_59);
    std::cell::LazyCell::force(&*&raw const OComList_60);
    std::cell::LazyCell::force(&*&raw const OList12_61);
    std::cell::LazyCell::force(&*&raw const OListHand_62);
    std::cell::LazyCell::force(&*&raw const OListTmpl_63);
    std::cell::LazyCell::force(&*&raw const ClassTemple_64);
    std::cell::LazyCell::force(&*&raw const ClassEye_65);
    std::cell::LazyCell::force(&*&raw const ClassWeapon_66);
    std::cell::LazyCell::force(&*&raw const ClassGTower_67);
    std::cell::LazyCell::force(&*&raw const ClassATower_68);
    std::cell::LazyCell::force(&*&raw const ClassObelisk_69);
    std::cell::LazyCell::force(&*&raw const ClassTurret_70);
    std::cell::LazyCell::force(&*&raw const ClassConst_71);
    std::cell::LazyCell::force(&*&raw const ClassRefinery_72);
    std::cell::LazyCell::force(&*&raw const ClassStorage_73);
    std::cell::LazyCell::force(&*&raw const ClassHelipad_74);
    std::cell::LazyCell::force(&*&raw const ClassCommand_75);
    std::cell::LazyCell::force(&*&raw const ClassSAM_76);
    std::cell::LazyCell::force(&*&raw const ClassAirStrip_77);
    std::cell::LazyCell::force(&*&raw const ClassPower_78);
    std::cell::LazyCell::force(&*&raw const ClassAdvancedPower_79);
    std::cell::LazyCell::force(&*&raw const ClassHospital_80);
    std::cell::LazyCell::force(&*&raw const ClassBioLab_81);
    std::cell::LazyCell::force(&*&raw const ClassBarracks_82);
    std::cell::LazyCell::force(&*&raw const ClassHand_83);
    std::cell::LazyCell::force(&*&raw const ClassTanker_84);
    std::cell::LazyCell::force(&*&raw const ClassRepair_85);
    std::cell::LazyCell::force(&*&raw const ClassV01_86);
    std::cell::LazyCell::force(&*&raw const ClassV02_87);
    std::cell::LazyCell::force(&*&raw const ClassV03_88);
    std::cell::LazyCell::force(&*&raw const ClassV04_89);
    std::cell::LazyCell::force(&*&raw const ClassV05_90);
    std::cell::LazyCell::force(&*&raw const ClassV06_91);
    std::cell::LazyCell::force(&*&raw const ClassV07_92);
    std::cell::LazyCell::force(&*&raw const ClassV08_93);
    std::cell::LazyCell::force(&*&raw const ClassV09_94);
    std::cell::LazyCell::force(&*&raw const ClassV10_95);
    std::cell::LazyCell::force(&*&raw const ClassV11_96);
    std::cell::LazyCell::force(&*&raw const ClassV12_97);
    std::cell::LazyCell::force(&*&raw const ClassV13_98);
    std::cell::LazyCell::force(&*&raw const ClassV14_99);
    std::cell::LazyCell::force(&*&raw const ClassV15_100);
    std::cell::LazyCell::force(&*&raw const ClassV16_101);
    std::cell::LazyCell::force(&*&raw const ClassV17_102);
    std::cell::LazyCell::force(&*&raw const ClassV18_103);
    std::cell::LazyCell::force(&*&raw const ClassV19_104);
    std::cell::LazyCell::force(&*&raw const ClassV20_105);
    std::cell::LazyCell::force(&*&raw const ClassV21_106);
    std::cell::LazyCell::force(&*&raw const ClassV22_107);
    std::cell::LazyCell::force(&*&raw const ClassV23_108);
    std::cell::LazyCell::force(&*&raw const ClassV24_109);
    std::cell::LazyCell::force(&*&raw const ClassV25_110);
    std::cell::LazyCell::force(&*&raw const ClassV26_111);
    std::cell::LazyCell::force(&*&raw const ClassV27_112);
    std::cell::LazyCell::force(&*&raw const ClassV28_113);
    std::cell::LazyCell::force(&*&raw const ClassV29_114);
    std::cell::LazyCell::force(&*&raw const ClassV30_115);
    std::cell::LazyCell::force(&*&raw const ClassV31_116);
    std::cell::LazyCell::force(&*&raw const ClassV32_117);
    std::cell::LazyCell::force(&*&raw const ClassV33_118);
    std::cell::LazyCell::force(&*&raw const ClassV34_119);
    std::cell::LazyCell::force(&*&raw const ClassV35_120);
    std::cell::LazyCell::force(&*&raw const ClassV36_121);
    std::cell::LazyCell::force(&*&raw const ClassV37_122);
    std::cell::LazyCell::force(&*&raw const ClassMission_123);
    std::cell::LazyCell::force(&*&raw const Sandbag_124);
    std::cell::LazyCell::force(&*&raw const Cyclone_125);
    std::cell::LazyCell::force(&*&raw const Brick_126);
    std::cell::LazyCell::force(&*&raw const Barbwire_127);
    std::cell::LazyCell::force(&*&raw const Wood_128);
    std::cell::LazyCell::force(&*&raw const Pointers_25);
    std::cell::LazyCell::force(&*&raw const WarFactoryOverlay_129);
    std::cell::LazyCell::force(&*&raw const Theaters_0);
    std::cell::LazyCell::force(&*&raw const LastTheater_1);
    std::cell::LazyCell::force(&*&raw const UnitCosts_141);
    std::cell::LazyCell::force(&*&raw const AircraftCosts_142);
    std::cell::LazyCell::force(&*&raw const BibType_143);
    std::cell::LazyCell::force(&*&raw const BibOccupy_144);
    std::cell::LazyCell::force(&*&raw const Buildings_12);
    std::cell::LazyCell::force(&*&raw const BdataHouseType_10);
    std::cell::LazyCell::force(&*&raw const BdataHouse_9);
    std::cell::LazyCell::force(&*&raw const Special_13);
    std::cell::LazyCell::force(&*&raw const Scenario_14);
    std::cell::LazyCell::force(&*&raw const Debug_Map_15);
    std::cell::LazyCell::force(&*&raw const ClearCell_145);
    std::cell::LazyCell::force(&*&raw const Map_16);
    std::cell::LazyCell::force(&*&raw const BdataCreateCalls_17);
    std::cell::LazyCell::force(&*&raw const BdataCreateType_18);
    std::cell::LazyCell::force(&*&raw const BdataCreateHouse_19);
    std::cell::LazyCell::force(&*&raw const BdataUnlimboCalls_20);
    std::cell::LazyCell::force(&*&raw const BdataUnlimboType_21);
    std::cell::LazyCell::force(&*&raw const BdataUnlimboCoord_22);
    std::cell::LazyCell::force(&*&raw const BdataUnlimboDir_23);
}
