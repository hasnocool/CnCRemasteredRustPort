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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn Cell_Coord_0(mut cell: i16) -> u32 {
    return ((((((((cell as i32) & (4032)) << (2)) | (128)) as i32) << (16))
        | ((((((((cell as i32) & (63)) << (1)) + (1)) << (7)) as i64) & (65535_i64)) as i32))
        as u32);
}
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
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_GRENADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_FRAG2: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 5;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 6;
pub const AnimType_ANIM_ART_EXP1: AnimType = 7;
pub const AnimType_ANIM_NAPALM1: AnimType = 8;
pub const AnimType_ANIM_NAPALM2: AnimType = 9;
pub const AnimType_ANIM_NAPALM3: AnimType = 10;
pub const AnimType_ANIM_SMOKE_PUFF: AnimType = 11;
pub const AnimType_ANIM_PIFF: AnimType = 12;
pub const AnimType_ANIM_PIFFPIFF: AnimType = 13;
pub const AnimType_ANIM_FLAME_N: AnimType = 14;
pub const AnimType_ANIM_FLAME_NE: AnimType = 15;
pub const AnimType_ANIM_FLAME_E: AnimType = 16;
pub const AnimType_ANIM_FLAME_SE: AnimType = 17;
pub const AnimType_ANIM_FLAME_S: AnimType = 18;
pub const AnimType_ANIM_FLAME_SW: AnimType = 19;
pub const AnimType_ANIM_FLAME_W: AnimType = 20;
pub const AnimType_ANIM_FLAME_NW: AnimType = 21;
pub const AnimType_ANIM_CHEM_N: AnimType = 22;
pub const AnimType_ANIM_CHEM_NE: AnimType = 23;
pub const AnimType_ANIM_CHEM_E: AnimType = 24;
pub const AnimType_ANIM_CHEM_SE: AnimType = 25;
pub const AnimType_ANIM_CHEM_S: AnimType = 26;
pub const AnimType_ANIM_CHEM_SW: AnimType = 27;
pub const AnimType_ANIM_CHEM_W: AnimType = 28;
pub const AnimType_ANIM_CHEM_NW: AnimType = 29;
pub const AnimType_ANIM_FIRE_SMALL: AnimType = 30;
pub const AnimType_ANIM_FIRE_MED: AnimType = 31;
pub const AnimType_ANIM_FIRE_MED2: AnimType = 32;
pub const AnimType_ANIM_FIRE_TINY: AnimType = 33;
pub const AnimType_ANIM_MUZZLE_FLASH: AnimType = 34;
pub const AnimType_ANIM_SMOKE_M: AnimType = 35;
pub const AnimType_ANIM_BURN_SMALL: AnimType = 36;
pub const AnimType_ANIM_BURN_MED: AnimType = 37;
pub const AnimType_ANIM_BURN_BIG: AnimType = 38;
pub const AnimType_ANIM_ON_FIRE_SMALL: AnimType = 39;
pub const AnimType_ANIM_ON_FIRE_MED: AnimType = 40;
pub const AnimType_ANIM_ON_FIRE_BIG: AnimType = 41;
pub const AnimType_ANIM_SAM_N: AnimType = 42;
pub const AnimType_ANIM_SAM_NE: AnimType = 43;
pub const AnimType_ANIM_SAM_E: AnimType = 44;
pub const AnimType_ANIM_SAM_SE: AnimType = 45;
pub const AnimType_ANIM_SAM_S: AnimType = 46;
pub const AnimType_ANIM_SAM_SW: AnimType = 47;
pub const AnimType_ANIM_SAM_W: AnimType = 48;
pub const AnimType_ANIM_SAM_NW: AnimType = 49;
pub const AnimType_ANIM_GUN_N: AnimType = 50;
pub const AnimType_ANIM_GUN_NE: AnimType = 51;
pub const AnimType_ANIM_GUN_E: AnimType = 52;
pub const AnimType_ANIM_GUN_SE: AnimType = 53;
pub const AnimType_ANIM_GUN_S: AnimType = 54;
pub const AnimType_ANIM_GUN_SW: AnimType = 55;
pub const AnimType_ANIM_GUN_W: AnimType = 56;
pub const AnimType_ANIM_GUN_NW: AnimType = 57;
pub const AnimType_ANIM_LZ_SMOKE: AnimType = 58;
pub const AnimType_ANIM_ION_CANNON: AnimType = 59;
pub const AnimType_ANIM_ATOM_BLAST: AnimType = 60;
pub const AnimType_ANIM_CRATE_DEVIATOR: AnimType = 61;
pub const AnimType_ANIM_CRATE_DOLLAR: AnimType = 62;
pub const AnimType_ANIM_CRATE_EARTH: AnimType = 63;
pub const AnimType_ANIM_CRATE_EMPULSE: AnimType = 64;
pub const AnimType_ANIM_CRATE_INVUN: AnimType = 65;
pub const AnimType_ANIM_CRATE_MINE: AnimType = 66;
pub const AnimType_ANIM_CRATE_RAPID: AnimType = 67;
pub const AnimType_ANIM_CRATE_STEALTH: AnimType = 68;
pub const AnimType_ANIM_CRATE_MISSILE: AnimType = 69;
pub const AnimType_ANIM_ATOM_DOOR: AnimType = 70;
pub const AnimType_ANIM_MOVE_FLASH: AnimType = 71;
pub const AnimType_ANIM_OILFIELD_BURN: AnimType = 72;
pub const AnimType_ANIM_TRIC_DIE: AnimType = 73;
pub const AnimType_ANIM_TREX_DIE: AnimType = 74;
pub const AnimType_ANIM_STEG_DIE: AnimType = 75;
pub const AnimType_ANIM_RAPT_DIE: AnimType = 76;
pub const AnimType_ANIM_CHEM_BALL: AnimType = 77;
pub const AnimType_ANIM_FLAG: AnimType = 78;
pub const AnimType_ANIM_BEACON: AnimType = 79;
pub const AnimType_ANIM_FIRE_SMALL_VIRTUAL: AnimType = 80;
pub const AnimType_ANIM_FIRE_MED_VIRTUAL: AnimType = 81;
pub const AnimType_ANIM_FIRE_MED2_VIRTUAL: AnimType = 82;
pub const AnimType_ANIM_FIRE_TINY_VIRTUAL: AnimType = 83;
pub const AnimType_ANIM_BEACON_VIRTUAL: AnimType = 84;
pub const AnimType_ANIM_COUNT: AnimType = 85;
pub const AnimType_ANIM_FIRST: AnimType = 0;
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
pub unsafe fn operator_add_1(mut f1: DirType, mut f2: DirType) -> DirType {
    return ((((f1 as i32) + (f2 as i32)) & (255)) as DirType);
}
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_HARVESTER: SpeedType = 2;
pub const SpeedType_SPEED_WHEEL: SpeedType = 3;
pub const SpeedType_SPEED_WINGED: SpeedType = 4;
pub const SpeedType_SPEED_HOVER: SpeedType = 5;
pub const SpeedType_SPEED_FLOAT: SpeedType = 6;
pub const SpeedType_SPEED_COUNT: SpeedType = 7;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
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
pub unsafe fn operator_inc_2(n: *mut UnitType) -> UnitType {
    (*n) = ((((*n) as i32) + (1)) as UnitType);
    return (*n);
}
pub unsafe fn operator_post_inc_3(n: *mut UnitType, mut _a1: i32) -> UnitType {
    let mut old: UnitType = (*n);
    (*n) = ((((*n) as i32) + (1)) as UnitType);
    return old;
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCFileClass {}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn Get_Resolution_Factor_7() -> i32 {
    return (1);
}
pub unsafe fn Get_Build_Frame_Width_8(mut _a0: *const ::libc::c_void) -> u16 {
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Height_9(mut _a0: *const ::libc::c_void) -> u16 {
    return ((0) as u16);
}
pub unsafe fn Fixed_To_Cardinal_10(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
pub unsafe fn Random_Pick_11(mut a: DirType, mut b: DirType) -> DirType {
    return ((((a as i32) + (b as i32)) / (2)) as DirType);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
pub struct UnitClass {
    pub Type: UnitType,
    pub House: HousesType,
}
impl UnitClass {}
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BuildingTypeClass {
    pub ToBuild: RTTIType,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
pub type anon_12 = u32;
pub const anon_12_BUILDINGS_CAPACITY: anon_12 = 16;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
    pub unsafe fn Add(this: *mut Self) -> *mut BuildingClass {
        if (((*this).ActiveCount) < (anon_12_BUILDINGS_CAPACITY as i32)) {
            let mut building: *mut BuildingClass =
                (&mut (*this).Storage[((*this).ActiveCount) as usize] as *mut BuildingClass);
            (*this).ActiveCount.postfix_inc();
            return (building);
        }
        return std::ptr::null_mut();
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
pub unsafe fn _makepath_22(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_23(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_23(___dest, ext, ___n)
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
        risk = risk;
        (*this).Risk = 0;
        if ((primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
            (*this).Risk = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_4))
                [(primary) as usize]
                .Attack as i32)
                * (((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_4))
                    [(primary) as usize]
                    .Range)
                    >> (4)))
                / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_4))[(primary) as usize]
                    .ROF as i32));
        }
    }
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).CameoData;
    }
}
impl TechnoTypeClass {}
impl TechnoTypeClass {
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        if ((*this).IsTransporter != 0) {
            return (5);
        }
        return (0);
    }
}
pub type UnitTypeClass_UnitTypeClassRepairEnums = u32;
pub const UnitTypeClass_UnitTypeClassRepairEnums_TIBERIUM_STEP:
    UnitTypeClass_UnitTypeClassRepairEnums = 25;
pub const UnitTypeClass_UnitTypeClassRepairEnums_STEP_COUNT:
    UnitTypeClass_UnitTypeClassRepairEnums = 28;
pub const UnitTypeClass_UnitTypeClassRepairEnums_FULL_LOAD_CREDITS:
    UnitTypeClass_UnitTypeClassRepairEnums = 700;
pub const UnitTypeClass_UnitTypeClassRepairEnums_REPAIR_PERCENT:
    UnitTypeClass_UnitTypeClassRepairEnums = 102;
pub const UnitTypeClass_UnitTypeClassRepairEnums_REPAIR_STEP:
    UnitTypeClass_UnitTypeClassRepairEnums = 4;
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
pub struct UnitTypeClass {
    pub IsCrateGoodie: u32,
    pub IsPieceOfEight: u32,
    pub IsCrusher: u32,
    pub IsToHarvest: u32,
    pub IsChunkyShape: u32,
    pub IsRadarEquipped: u32,
    pub IsFireAnim: u32,
    pub IsLockTurret: u32,
    pub IsTracked: u32,
    pub IsGigundo: u32,
    pub IsCloakable: u32,
    pub IsAnimating: u32,
    pub Type: UnitType,
    pub Speed: SpeedType,
    pub ROT: u8,
    pub TurretOffset: i8,
    pub Mission: MissionType,
    pub Explosion: AnimType,
    pub MaxSize: i32,
}
impl UnitTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut type_: UnitType,
        mut name: i32,
        mut ininame: *const libc::c_char,
        mut exp: AnimType,
        mut level: u8,
        mut pre: i32,
        mut is_goodie: bool,
        mut is_leader: bool,
        mut is_eight: bool,
        mut is_nominal: bool,
        mut is_transporter: bool,
        mut is_crushable: bool,
        mut is_crusher: bool,
        mut is_harvest: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_turret_equipped: bool,
        mut is_twoshooter: bool,
        mut is_repairable: bool,
        mut is_buildable: bool,
        mut is_crew: bool,
        mut is_radar_equipped: bool,
        mut is_fire_anim: bool,
        mut is_lock_turret: bool,
        mut is_tracked: bool,
        mut is_gigundo: bool,
        mut is_chunky: bool,
        mut is_cloakable: bool,
        mut is_animating: bool,
        mut ammo: i32,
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
        mut speed: SpeedType,
        mut maxSpeed: MPHType,
        mut rot: u32,
        mut toffset: i32,
        mut order: MissionType,
    ) {
        (&raw mut (*this).IsCrateGoodie).write(0_u32);
        (&raw mut (*this).IsPieceOfEight).write(0_u32);
        (&raw mut (*this).IsCrusher).write(0_u32);
        (&raw mut (*this).IsToHarvest).write(0_u32);
        (&raw mut (*this).IsChunkyShape).write(0_u32);
        (&raw mut (*this).IsRadarEquipped).write(0_u32);
        (&raw mut (*this).IsFireAnim).write(0_u32);
        (&raw mut (*this).IsLockTurret).write(0_u32);
        (&raw mut (*this).IsTracked).write(0_u32);
        (&raw mut (*this).IsGigundo).write(0_u32);
        (&raw mut (*this).IsCloakable).write(0_u32);
        (&raw mut (*this).IsAnimating).write(0_u32);
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).Speed).write((0 as libc::c_char));
        (&raw mut (*this).ROT).write(0_u8);
        (&raw mut (*this).TurretOffset).write(0_i8);
        (&raw mut (*this).Mission).write((0 as libc::c_char));
        (&raw mut (*this).Explosion).write((0 as libc::c_char));
        (&raw mut (*this).MaxSize).write(0_i32);
        (*this).Explosion = exp;
        (*this).IsCrateGoodie = (is_goodie as u32);
        (*this).IsPieceOfEight = (is_eight as u32);
        (*this).IsCloakable = (is_cloakable as u32);
        (*this).IsChunkyShape = (is_chunky as u32);
        (*this).IsCrusher = (is_crusher as u32);
        (*this).IsFireAnim = (is_fire_anim as u32);
        (*this).IsGigundo = (is_gigundo as u32);
        (*this).IsLockTurret = (is_lock_turret as u32);
        (*this).IsRadarEquipped = (is_radar_equipped as u32);
        (*this).IsToHarvest = (is_harvest as u32);
        (*this).IsTracked = (is_tracked as u32);
        (*this).IsAnimating = (is_animating as u32);
        (*this).Mission = order;
        (*this).ROT = (rot as u8);
        (*this).Speed = speed;
        (*this).TurretOffset = (toffset as i8);
        (*this).Type = type_;
    }
}
pub static mut WakeShapes_25: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut UnitVisceroid_27: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_VICE,
                651,
                c"VICE".as_ptr(),
                AnimType_ANIM_NAPALM2,
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                false,
                false,
                true,
                false,
                true,
                true,
                true,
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
                false,
                false,
                false,
                false,
                true,
                -1_i32,
                150_u16,
                4,
                800,
                1,
                80,
                20,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32))),
                WeaponType_WEAPON_CHEMSPRAY,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM,
                5_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitFTank_28: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_FTANK,
                84,
                c"FTNK".as_ptr(),
                AnimType_ANIM_NAPALM3,
                4_u8,
                (((1_i64) << (StructType_STRUCT_RADAR as i32)) as i32),
                true,
                true,
                false,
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
                true,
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
                false,
                -1_i32,
                300_u16,
                4,
                800,
                9,
                80,
                66,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_FLAME_TONGUE,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM,
                5_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitSTank_29: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_STANK,
                85,
                c"STNK".as_ptr(),
                AnimType_ANIM_FRAG2,
                5_u8,
                (((1_i64) << (StructType_STRUCT_RADAR as i32)) as i32),
                true,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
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
                false,
                true,
                false,
                false,
                true,
                false,
                -1_i32,
                110_u16,
                4,
                900,
                12,
                80,
                81,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_DRAGON,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM_FAST,
                5_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitLTank_30: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_LTANK,
                86,
                c"LTNK".as_ptr(),
                AnimType_ANIM_FRAG1,
                3_u8,
                0_i32,
                true,
                true,
                false,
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
                false,
                -1_i32,
                300_u16,
                3,
                600,
                5,
                80,
                56,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_75MM,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM,
                5_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitMTank_31: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_MTANK,
                87,
                c"MTNK".as_ptr(),
                AnimType_ANIM_FRAG2,
                3_u8,
                0_i32,
                true,
                true,
                false,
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
                true,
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
                -1_i32,
                400_u16,
                3,
                800,
                7,
                80,
                62,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_105MM,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM,
                5_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitHTank_32: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_HTANK,
                88,
                c"HTNK".as_ptr(),
                AnimType_ANIM_ART_EXP1,
                5_u8,
                (((1_i64) << (StructType_STRUCT_REPAIR as i32)) as i32),
                true,
                true,
                false,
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
                true,
                true,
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
                -1_i32,
                600_u16,
                4,
                1500,
                13,
                80,
                80,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_120MM,
                WeaponType_WEAPON_MAMMOTH_TUSK,
                ArmorType_ARMOR_STEEL,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM_SLOW,
                5_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitMHQ_33: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_MHQ,
                93,
                c"MHQ".as_ptr(),
                AnimType_ANIM_FRAG2,
                99_u8,
                0_i32,
                false,
                false,
                false,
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
                true,
                true,
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                -1_i32,
                110_u16,
                5,
                600,
                99,
                80,
                100,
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
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM,
                5_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitHover_34: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_HOVER,
                107,
                c"LST".as_ptr(),
                AnimType_ANIM_FBALL1,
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
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                -1_i32,
                400_u16,
                3,
                300,
                99,
                80,
                40,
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
                SpeedType_SPEED_HOVER,
                MPHType_MPH_MEDIUM_FAST,
                127_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitSAM_35: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_MSAM,
                100,
                c"MLRS".as_ptr(),
                AnimType_ANIM_FRAG2,
                7_u8,
                (((1_i64) << (StructType_STRUCT_ATOWER as i32)) as i32),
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
                true,
                false,
                true,
                true,
                true,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                2,
                120_u16,
                4,
                750,
                98,
                80,
                30,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_HONEST_JOHN,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM,
                5_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitArty_36: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_ARTY,
                99,
                c"ARTY".as_ptr(),
                AnimType_ANIM_ART_EXP1,
                6_u8,
                0_i32,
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
                false,
                -1_i32,
                75_u16,
                4,
                450,
                9,
                80,
                73,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_155MM,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM_SLOW,
                2_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitHarvester_37: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_HARVESTER,
                98,
                c"HARV".as_ptr(),
                AnimType_ANIM_FBALL1,
                2_u8,
                (((1_i64) << (StructType_STRUCT_REFINERY as i32)) as i32),
                true,
                false,
                false,
                true,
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
                true,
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
                -1_i32,
                600_u16,
                2,
                1400,
                7,
                80,
                85,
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
                SpeedType_SPEED_WHEEL,
                MPHType_MPH_MEDIUM_SLOW,
                5_u32,
                0,
                MissionType_MISSION_HARVEST,
            );
            __v
        }
    });
pub static mut UnitMCV_38: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_MCV,
                157,
                c"MCV".as_ptr(),
                AnimType_ANIM_FBALL1,
                7_u8,
                (((1_i64) << (StructType_STRUCT_EYE as i32)) as i32),
                true,
                false,
                false,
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
                -1_i32,
                600_u16,
                2,
                5000,
                15,
                80,
                86,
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
                SpeedType_SPEED_WHEEL,
                MPHType_MPH_MEDIUM_SLOW,
                5_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitJeep_39: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_JEEP,
                94,
                c"JEEP".as_ptr(),
                AnimType_ANIM_FRAG1,
                2_u8,
                0_i32,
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
                true,
                false,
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
                false,
                -1_i32,
                150_u16,
                2,
                400,
                5,
                80,
                41,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_M60MG,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                SpeedType_SPEED_WHEEL,
                MPHType_MPH_MEDIUM_FAST,
                10_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitBuggy_40: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_BUGGY,
                89,
                c"BGGY".as_ptr(),
                AnimType_ANIM_FRAG1,
                4_u8,
                0_i32,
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
                true,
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
                false,
                false,
                -1_i32,
                140_u16,
                2,
                300,
                5,
                80,
                42,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_M60MG,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                SpeedType_SPEED_WHEEL,
                MPHType_MPH_MEDIUM_FAST,
                10_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitBike_41: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_BIKE,
                158,
                c"BIKE".as_ptr(),
                AnimType_ANIM_FRAG1,
                2_u8,
                0_i32,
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
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                -1_i32,
                160_u16,
                2,
                500,
                5,
                80,
                45,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_DRAGON,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_WOOD,
                SpeedType_SPEED_WHEEL,
                MPHType_MPH_FAST,
                10_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitMLRS_42: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_MLRS,
                92,
                c"MSAM".as_ptr(),
                AnimType_ANIM_ART_EXP1,
                7_u8,
                (((1_i64) << (StructType_STRUCT_EYE as i32)) as i32),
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
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                -1_i32,
                100_u16,
                4,
                800,
                11,
                80,
                72,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_MLRS,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM,
                5_u32,
                0,
                MissionType_MISSION_GUARD,
            );
            __v
        }
    });
pub static mut UnitAPC_43: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_APC,
                110,
                c"APC".as_ptr(),
                AnimType_ANIM_FRAG2,
                4_u8,
                (((1_i64) << (StructType_STRUCT_BARRACKS as i32)) as i32),
                true,
                true,
                false,
                false,
                true,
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
                true,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                -1_i32,
                200_u16,
                4,
                700,
                5,
                80,
                15,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_M60MG,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM_FASTER,
                5_u32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    });
pub static mut UnitGunBoat_44: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_GUNBOAT,
                156,
                c"BOAT".as_ptr(),
                AnimType_ANIM_FBALL1,
                99_u8,
                0_i32,
                false,
                true,
                false,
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
                true,
                false,
                false,
                -1_i32,
                700_u16,
                5,
                300,
                99,
                80,
                40,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_TOMAHAWK,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                SpeedType_SPEED_FLOAT,
                MPHType_MPH_SLOW,
                1_u32,
                14,
                MissionType_MISSION_GUARD,
            );
            __v
        }
    });
pub static mut UnitTric_45: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_TRIC,
                235,
                c"TRIC".as_ptr(),
                AnimType_ANIM_TRIC_DIE,
                99_u8,
                0_i32,
                false,
                true,
                true,
                true,
                false,
                false,
                true,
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
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                -1_i32,
                700_u16,
                5,
                0,
                99,
                50,
                50,
                ((1) << (HousesType_HOUSE_JP as i32)),
                WeaponType_WEAPON_STEG,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_SLOW,
                5_u32,
                0,
                MissionType_MISSION_GUARD,
            );
            __v
        }
    });
pub static mut UnitTrex_46: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_TREX,
                234,
                c"TREX".as_ptr(),
                AnimType_ANIM_TREX_DIE,
                99_u8,
                0_i32,
                false,
                true,
                true,
                true,
                false,
                false,
                true,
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
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                -1_i32,
                750_u16,
                5,
                0,
                99,
                50,
                50,
                ((1) << (HousesType_HOUSE_JP as i32)),
                WeaponType_WEAPON_TREX,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_MEDIUM,
                5_u32,
                0,
                MissionType_MISSION_GUARD,
            );
            __v
        }
    });
pub static mut UnitRapt_47: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_RAPT,
                236,
                c"RAPT".as_ptr(),
                AnimType_ANIM_RAPT_DIE,
                99_u8,
                0_i32,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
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
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                -1_i32,
                180_u16,
                5,
                0,
                99,
                50,
                50,
                ((1) << (HousesType_HOUSE_JP as i32)),
                WeaponType_WEAPON_TREX,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_FAST,
                5_u32,
                0,
                MissionType_MISSION_GUARD,
            );
            __v
        }
    });
pub static mut UnitSteg_48: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_STEG,
                237,
                c"STEG".as_ptr(),
                AnimType_ANIM_STEG_DIE,
                99_u8,
                0_i32,
                false,
                true,
                true,
                true,
                false,
                false,
                true,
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
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                -1_i32,
                600_u16,
                5,
                0,
                99,
                50,
                50,
                ((1) << (HousesType_HOUSE_JP as i32)),
                WeaponType_WEAPON_STEG,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                SpeedType_SPEED_TRACK,
                MPHType_MPH_SLOW,
                5_u32,
                0,
                MissionType_MISSION_GUARD,
            );
            __v
        }
    });
static mut Pointers_26: std::cell::LazyCell<[*const UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitHTank_32))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitMTank_31))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitLTank_30))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitSTank_29))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitFTank_28))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitVisceroid_27))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitAPC_43))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitMLRS_42))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitJeep_39))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitBuggy_40))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitHarvester_37))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitArty_36))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitSAM_35))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitHover_34))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitMHQ_33))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitGunBoat_44))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitMCV_38))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitBike_41))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTric_45))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTrex_46))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitRapt_47))
                as *const UnitTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitSteg_48))
                as *const UnitTypeClass),
        ]
    });
impl UnitTypeClass {}
impl UnitTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        if (((*this).Type as i32) == (UnitType_UNIT_GUNBOAT as i32)) {
            return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _gun_50))[(0) as usize]
                as *const i16);
        }
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _simple_49))[(0) as usize]
            as *const i16);
    }
}
static mut _simple_49: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
static mut _gun_50: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, (-1_i32 as i16), 1_i16, 32767_i16] });
impl UnitTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> UnitType {
        if !(name).is_null() {
            {
                let mut classid: UnitType = UnitType_UNIT_FIRST;
                'loop_: while ((classid as i32) < (UnitType_UNIT_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_51(
                                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_26))
                                    [(classid) as usize])
                                    .IniName
                                    .as_ptr(),
                                name,
                            )
                        }) == (0))
                        {
                            return (classid);
                        }
                    }
                    (unsafe {
                        let _n: *mut UnitType = &mut classid;
                        operator_post_inc_3(_n, 0)
                    });
                }
            }
        }
        return (UnitType_UNIT_NONE);
    }
}
impl UnitTypeClass {
    pub unsafe fn One_Time() {
        {
            let mut index: UnitType = UnitType_UNIT_FIRST;
            'loop_: while ((index as i32) < (UnitType_UNIT_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                    let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                    let uclass: *const UnitTypeClass =
                        (unsafe { UnitTypeClass::As_Reference(index) });
                    object_unsafe!(file, CCFileClass);
                    let mut largest: i32 = 0_i32;
                    let mut ptr: *const ::libc::c_void = std::ptr::null();
                    largest = 0;
                    if ((*uclass).IsBuildable != 0) {
                        if ((unsafe { Get_Resolution_Factor_7() }) != 0) {
                            (unsafe {
                                sprintf_52(
                                    buffer.as_mut_ptr(),
                                    c"%sICNH".as_ptr(),
                                    Box::new([((*uclass).IniName.as_ptr()).into()]),
                                )
                            });
                        } else {
                            (unsafe {
                                sprintf_52(
                                    buffer.as_mut_ptr(),
                                    c"%sICON".as_ptr(),
                                    Box::new([((*uclass).IniName.as_ptr()).into()]),
                                )
                            });
                        }
                        (unsafe {
                            _makepath_22(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (buffer.as_mut_ptr()).cast_const(),
                                c".SHP".as_ptr(),
                            )
                        });
                        (*(&raw const (*uclass).CameoData).cast_mut()) = (unsafe {
                            MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                        });
                    }
                    (unsafe {
                        _makepath_22(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (*uclass).IniName.as_ptr(),
                            c".SHP".as_ptr(),
                        )
                    });
                    ptr = (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    (*(&raw const (*uclass).ImageData).cast_mut()) = ptr;
                    if !(ptr).is_null() {
                        if ((index as i32) == (UnitType_UNIT_MLRS as i32))
                            || ((index as i32) == (UnitType_UNIT_MSAM as i32))
                        {
                            largest = 26;
                        } else {
                            largest = (if ((largest)
                                > ((unsafe { Get_Build_Frame_Width_8(ptr) }) as i32))
                            {
                                (largest)
                            } else {
                                ((unsafe { Get_Build_Frame_Width_8(ptr) }) as i32)
                            });
                            largest = (if ((largest)
                                > ((unsafe { Get_Build_Frame_Height_9(ptr) }) as i32))
                            {
                                (largest)
                            } else {
                                ((unsafe { Get_Build_Frame_Height_9(ptr) }) as i32)
                            });
                        }
                    }
                    (*(&raw const (*uclass).MaxSize).cast_mut()) =
                        (if ((largest) > (8)) { (largest) } else { (8) });
                }
                (unsafe {
                    let _n: *mut UnitType = &mut index;
                    operator_post_inc_3(_n, 0)
                });
            }
        }
        if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut WakeShapes_25)).is_null()) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WakeShapes_25)) =
                (unsafe { MixFileClass::Retrieve(c"WAKE.SHP".as_ptr()) });
        }
    }
}
impl UnitTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        if ((unsafe { Get_Resolution_Factor_7() }) != 0) {
            if ((theater as i32)
                != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_6)) as i32))
            {
                let mut cameo_ptr: *const ::libc::c_void = std::ptr::null();
                let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                {
                    let mut index: UnitType = UnitType_UNIT_FIRST;
                    'loop_: while ((index as i32) < (UnitType_UNIT_COUNT as i32)) {
                        'for_body: {
                            let uclass: *const UnitTypeClass =
                                (unsafe { UnitTypeClass::As_Reference(index) });
                            (*(&raw const (*uclass).CameoData).cast_mut()) = std::ptr::null();
                            if ((*uclass).IsBuildable != 0) {
                                (unsafe {
                                    sprintf_52(
                                        buffer.as_mut_ptr(),
                                        c"%sICNH".as_ptr(),
                                        Box::new([((*uclass).IniName.as_ptr()).into()]),
                                    )
                                });
                                (unsafe {
                                    _makepath_22(
                                        fullname.as_mut_ptr(),
                                        std::ptr::null(),
                                        std::ptr::null(),
                                        (buffer.as_mut_ptr()).cast_const(),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Theaters_5,
                                        ))[(theater) as usize]
                                            .Suffix
                                            .as_ptr(),
                                    )
                                });
                                cameo_ptr = (unsafe {
                                    MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                                });
                                if !(cameo_ptr).is_null() {
                                    (*(&raw const (*uclass).CameoData).cast_mut()) = cameo_ptr;
                                }
                            }
                        }
                        (unsafe {
                            let _n: *mut UnitType = &mut index;
                            operator_post_inc_3(_n, 0)
                        });
                    }
                }
            }
        }
    }
}
impl UnitTypeClass {
    pub unsafe fn Create_And_Place(
        this: *const Self,
        mut cell: i16,
        mut house: HousesType,
    ) -> bool {
        let mut unit: *mut UnitClass = {
            let __p: *mut UnitClass = Box::leak(Box::new(<UnitClass>::zero_init()));
            UnitClass::construct(__p, (*this).Type, house);
            __p
        };
        if !(unit).is_null() {
            return (unsafe {
                UnitClass::Unlimbo(
                    &raw mut (*unit),
                    (unsafe { Cell_Coord_0(cell) }),
                    (unsafe { Random_Pick_11(DirType_DIR_N, DirType_DIR_MAX) }),
                )
            });
        }
        return (false);
    }
}
impl UnitTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut UnitClass = Box::leak(Box::new(<UnitClass>::zero_init()));
            UnitClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p
        });
    }
}
impl UnitTypeClass {
    pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut intheory: bool,
        mut legal: bool,
        mut house: HousesType,
    ) -> *mut BuildingClass {
        let mut anybuilding: *mut BuildingClass = std::ptr::null_mut();
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    BuildingHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_13)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        BuildingHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_13,
                            )),
                            index,
                        )
                    });
                    if (((((((!(building).is_null()) && (!((*building).IsInLimbo != 0)))
                        && (((*(*(*building).House).Class).House as i32) == (house as i32)))
                        && (((*(*building).Class).ToBuild as i32)
                            == (RTTIType_RTTI_UNITTYPE as i32)))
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
                        if ((*building).IsLeader != 0) {
                            return (building);
                        }
                        anybuilding = building;
                    }
                }
                index.postfix_inc();
            }
        }
        return (anybuilding);
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_26))[(type_) as usize]);
    }
}
impl UnitTypeClass {
    pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        if (((*this).Type as i32) == (UnitType_UNIT_GUNBOAT as i32)) {
            (*width) = 46;
            (*height) = 18;
        } else {
            (*width) = (((*this).MaxSize) - (((*this).MaxSize) / (4)));
            (*height) = (((*this).MaxSize) - (((*this).MaxSize) / (4)));
        }
    }
}
impl UnitTypeClass {
    pub unsafe fn Repair_Cost(this: *const Self) -> i32 {
        return ((unsafe {
            Fixed_To_Cardinal_10(
                ((((*this).Cost)
                    / (((*this).MaxStrength as i32)
                        / (UnitTypeClass_UnitTypeClassRepairEnums_REPAIR_STEP as i32)))
                    as u32),
                (UnitTypeClass_UnitTypeClassRepairEnums_REPAIR_PERCENT as u32),
            )
        }) as i32);
    }
}
impl UnitTypeClass {
    pub unsafe fn Repair_Step(this: *const Self) -> i32 {
        return ((UnitTypeClass_UnitTypeClassRepairEnums_REPAIR_STEP) as i32);
    }
}
impl UnitTypeClass {
    pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        if (((*this).Type as i32) == (UnitType_UNIT_HARVESTER as i32)) {
            return ((UnitTypeClass_UnitTypeClassRepairEnums_FULL_LOAD_CREDITS as i32) / (100));
        }
        if ((*this).IsTransporter != 0) {
            return (unsafe { TechnoTypeClass::Max_Passengers(this) });
        }
        return (0);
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
impl UnitClass {
    pub unsafe fn construct(this: *mut Self, mut type_: UnitType, mut house: HousesType) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).House).write(house);
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataCreateCalls_14));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataCreateType_15))
                [(index) as usize] = (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataCreateHouse_16))
                [(index) as usize] = (house as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataCreateCalls_14)).postfix_inc();
    }
}
pub static mut Weapons_4: std::cell::LazyCell<[WeaponTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            WeaponTypeClass {
                Attack: 125_u8,
                ROF: 40_u8,
                Range: 1408,
            },
            WeaponTypeClass {
                Attack: 25_u8,
                ROF: 50_u8,
                Range: 1024,
            },
            WeaponTypeClass {
                Attack: 1_u8,
                ROF: 7_u8,
                Range: 448,
            },
            WeaponTypeClass {
                Attack: 15_u8,
                ROF: 20_u8,
                Range: 512,
            },
            WeaponTypeClass {
                Attack: 30_u8,
                ROF: 60_u8,
                Range: 1024,
            },
            WeaponTypeClass {
                Attack: 35_u8,
                ROF: 50_u8,
                Range: 512,
            },
            WeaponTypeClass {
                Attack: 50_u8,
                ROF: 50_u8,
                Range: 512,
            },
            WeaponTypeClass {
                Attack: 80_u8,
                ROF: 70_u8,
                Range: 512,
            },
            WeaponTypeClass {
                Attack: 50_u8,
                ROF: 60_u8,
                Range: 832,
            },
            WeaponTypeClass {
                Attack: 25_u8,
                ROF: 60_u8,
                Range: 1024,
            },
            WeaponTypeClass {
                Attack: 30_u8,
                ROF: 50_u8,
                Range: 1216,
            },
            WeaponTypeClass {
                Attack: 40_u8,
                ROF: 80_u8,
                Range: 1216,
            },
            WeaponTypeClass {
                Attack: 40_u8,
                ROF: 60_u8,
                Range: 1536,
            },
            WeaponTypeClass {
                Attack: 75_u8,
                ROF: 80_u8,
                Range: 1280,
            },
            WeaponTypeClass {
                Attack: 75_u8,
                ROF: 80_u8,
                Range: 1536,
            },
            WeaponTypeClass {
                Attack: 150_u8,
                ROF: 65_u8,
                Range: 1536,
            },
            WeaponTypeClass {
                Attack: 15_u8,
                ROF: 30_u8,
                Range: 1024,
            },
            WeaponTypeClass {
                Attack: 60_u8,
                ROF: 35_u8,
                Range: 1920,
            },
            WeaponTypeClass {
                Attack: 60_u8,
                ROF: 40_u8,
                Range: 1664,
            },
            WeaponTypeClass {
                Attack: 100_u8,
                ROF: 20_u8,
                Range: 1152,
            },
            WeaponTypeClass {
                Attack: 200_u8,
                ROF: 90_u8,
                Range: 1920,
            },
            WeaponTypeClass {
                Attack: 50_u8,
                ROF: 50_u8,
                Range: 1920,
            },
            WeaponTypeClass {
                Attack: 100_u8,
                ROF: 200_u8,
                Range: 2560,
            },
            WeaponTypeClass {
                Attack: 100_u8,
                ROF: 30_u8,
                Range: 384,
            },
            WeaponTypeClass {
                Attack: 155_u8,
                ROF: 30_u8,
                Range: 384,
            },
        ]
    });
pub static mut Theaters_5: std::cell::LazyCell<[TheaterDataType; 4]> =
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
pub static mut LastTheater_6: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut Buildings_13: std::cell::LazyCell<BuildingHeap> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingHeap = <BuildingHeap>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut UdataCreateCalls_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UdataCreateType_15: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut UdataCreateHouse_16: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut UdataUnlimboCalls_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UdataUnlimboType_18: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut UdataUnlimboCoord_19: std::cell::LazyCell<[u32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32; 32] });
pub static mut UdataUnlimboDir_20: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut UdataDeleteCalls_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl UnitClass {}
impl UnitClass {
    pub unsafe fn Unlimbo(this: *mut Self, mut pos: u32, mut dir: DirType) -> bool {
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataUnlimboCalls_17));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataUnlimboType_18))
                [(index) as usize] = ((*this).Type as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataUnlimboCoord_19))
                [(index) as usize] = (pos as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataUnlimboDir_20))
                [(index) as usize] = (dir as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataUnlimboCalls_17)).postfix_inc();
        return (true);
    }
}
impl HouseClass {
    pub unsafe fn Can_Build(this: *const Self, mut _a0: UnitType, mut _a1: HousesType) -> bool {
        return (true);
    }
}
pub unsafe fn stricmp_51(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_53((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_53((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_53((((*a) as u8) as i32)) })
        - (unsafe { tolower_53((((*b) as u8) as i32)) }));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const WakeShapes_25);
    std::cell::LazyCell::force(&*&raw const UnitVisceroid_27);
    std::cell::LazyCell::force(&*&raw const UnitFTank_28);
    std::cell::LazyCell::force(&*&raw const UnitSTank_29);
    std::cell::LazyCell::force(&*&raw const UnitLTank_30);
    std::cell::LazyCell::force(&*&raw const UnitMTank_31);
    std::cell::LazyCell::force(&*&raw const UnitHTank_32);
    std::cell::LazyCell::force(&*&raw const UnitMHQ_33);
    std::cell::LazyCell::force(&*&raw const UnitHover_34);
    std::cell::LazyCell::force(&*&raw const UnitSAM_35);
    std::cell::LazyCell::force(&*&raw const UnitArty_36);
    std::cell::LazyCell::force(&*&raw const UnitHarvester_37);
    std::cell::LazyCell::force(&*&raw const UnitMCV_38);
    std::cell::LazyCell::force(&*&raw const UnitJeep_39);
    std::cell::LazyCell::force(&*&raw const UnitBuggy_40);
    std::cell::LazyCell::force(&*&raw const UnitBike_41);
    std::cell::LazyCell::force(&*&raw const UnitMLRS_42);
    std::cell::LazyCell::force(&*&raw const UnitAPC_43);
    std::cell::LazyCell::force(&*&raw const UnitGunBoat_44);
    std::cell::LazyCell::force(&*&raw const UnitTric_45);
    std::cell::LazyCell::force(&*&raw const UnitTrex_46);
    std::cell::LazyCell::force(&*&raw const UnitRapt_47);
    std::cell::LazyCell::force(&*&raw const UnitSteg_48);
    std::cell::LazyCell::force(&*&raw const Pointers_26);
    std::cell::LazyCell::force(&*&raw const Weapons_4);
    std::cell::LazyCell::force(&*&raw const Theaters_5);
    std::cell::LazyCell::force(&*&raw const LastTheater_6);
    std::cell::LazyCell::force(&*&raw const Buildings_13);
    std::cell::LazyCell::force(&*&raw const UdataCreateCalls_14);
    std::cell::LazyCell::force(&*&raw const UdataCreateType_15);
    std::cell::LazyCell::force(&*&raw const UdataCreateHouse_16);
    std::cell::LazyCell::force(&*&raw const UdataUnlimboCalls_17);
    std::cell::LazyCell::force(&*&raw const UdataUnlimboType_18);
    std::cell::LazyCell::force(&*&raw const UdataUnlimboCoord_19);
    std::cell::LazyCell::force(&*&raw const UdataUnlimboDir_20);
    std::cell::LazyCell::force(&*&raw const UdataDeleteCalls_21);
}
