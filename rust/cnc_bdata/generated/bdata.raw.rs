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
    pub Lepton: u8,
    pub Cell: u8,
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
pub union LEPTON_COMPOSITE {
    pub Raw: u16,
    pub Sub: anon_0,
}
impl Default for LEPTON_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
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
pub struct anon_1 {
    pub X: LEPTON_COMPOSITE,
    pub Y: LEPTON_COMPOSITE,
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
pub union COORD_COMPOSITE {
    pub Coord: u32,
    pub Sub: anon_1,
}
impl Default for COORD_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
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
pub struct anon_2 {
    pub X: u32,
    pub Y: u32,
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
pub union CELL_COMPOSITE {
    pub Cell: i16,
    pub Sub: anon_2,
}
impl Default for CELL_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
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
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type StructType = libc::c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_ADVANCED_TECH: StructType = 0;
pub const StructType_STRUCT_IRON_CURTAIN: StructType = 1;
pub const StructType_STRUCT_WEAP: StructType = 2;
pub const StructType_STRUCT_CHRONOSPHERE: StructType = 3;
pub const StructType_STRUCT_PILLBOX: StructType = 4;
pub const StructType_STRUCT_CAMOPILLBOX: StructType = 5;
pub const StructType_STRUCT_RADAR: StructType = 6;
pub const StructType_STRUCT_GAP: StructType = 7;
pub const StructType_STRUCT_TURRET: StructType = 8;
pub const StructType_STRUCT_AAGUN: StructType = 9;
pub const StructType_STRUCT_FLAME_TURRET: StructType = 10;
pub const StructType_STRUCT_CONST: StructType = 11;
pub const StructType_STRUCT_REFINERY: StructType = 12;
pub const StructType_STRUCT_STORAGE: StructType = 13;
pub const StructType_STRUCT_HELIPAD: StructType = 14;
pub const StructType_STRUCT_SAM: StructType = 15;
pub const StructType_STRUCT_AIRSTRIP: StructType = 16;
pub const StructType_STRUCT_POWER: StructType = 17;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 18;
pub const StructType_STRUCT_SOVIET_TECH: StructType = 19;
pub const StructType_STRUCT_HOSPITAL: StructType = 20;
pub const StructType_STRUCT_BARRACKS: StructType = 21;
pub const StructType_STRUCT_TENT: StructType = 22;
pub const StructType_STRUCT_KENNEL: StructType = 23;
pub const StructType_STRUCT_REPAIR: StructType = 24;
pub const StructType_STRUCT_BIO_LAB: StructType = 25;
pub const StructType_STRUCT_MISSION: StructType = 26;
pub const StructType_STRUCT_SHIP_YARD: StructType = 27;
pub const StructType_STRUCT_SUB_PEN: StructType = 28;
pub const StructType_STRUCT_MSLO: StructType = 29;
pub const StructType_STRUCT_FORWARD_COM: StructType = 30;
pub const StructType_STRUCT_TESLA: StructType = 31;
pub const StructType_STRUCT_FAKEWEAP: StructType = 32;
pub const StructType_STRUCT_FAKECONST: StructType = 33;
pub const StructType_STRUCT_FAKE_YARD: StructType = 34;
pub const StructType_STRUCT_FAKE_PEN: StructType = 35;
pub const StructType_STRUCT_FAKE_RADAR: StructType = 36;
pub const StructType_STRUCT_SANDBAG_WALL: StructType = 37;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 38;
pub const StructType_STRUCT_BRICK_WALL: StructType = 39;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 40;
pub const StructType_STRUCT_WOOD_WALL: StructType = 41;
pub const StructType_STRUCT_FENCE: StructType = 42;
pub const StructType_STRUCT_AVMINE: StructType = 43;
pub const StructType_STRUCT_APMINE: StructType = 44;
pub const StructType_STRUCT_V01: StructType = 45;
pub const StructType_STRUCT_V02: StructType = 46;
pub const StructType_STRUCT_V03: StructType = 47;
pub const StructType_STRUCT_V04: StructType = 48;
pub const StructType_STRUCT_V05: StructType = 49;
pub const StructType_STRUCT_V06: StructType = 50;
pub const StructType_STRUCT_V07: StructType = 51;
pub const StructType_STRUCT_V08: StructType = 52;
pub const StructType_STRUCT_V09: StructType = 53;
pub const StructType_STRUCT_V10: StructType = 54;
pub const StructType_STRUCT_V11: StructType = 55;
pub const StructType_STRUCT_V12: StructType = 56;
pub const StructType_STRUCT_V13: StructType = 57;
pub const StructType_STRUCT_V14: StructType = 58;
pub const StructType_STRUCT_V15: StructType = 59;
pub const StructType_STRUCT_V16: StructType = 60;
pub const StructType_STRUCT_V17: StructType = 61;
pub const StructType_STRUCT_V18: StructType = 62;
pub const StructType_STRUCT_PUMP: StructType = 63;
pub const StructType_STRUCT_V20: StructType = 64;
pub const StructType_STRUCT_V21: StructType = 65;
pub const StructType_STRUCT_V22: StructType = 66;
pub const StructType_STRUCT_V23: StructType = 67;
pub const StructType_STRUCT_V24: StructType = 68;
pub const StructType_STRUCT_V25: StructType = 69;
pub const StructType_STRUCT_V26: StructType = 70;
pub const StructType_STRUCT_V27: StructType = 71;
pub const StructType_STRUCT_V28: StructType = 72;
pub const StructType_STRUCT_V29: StructType = 73;
pub const StructType_STRUCT_V30: StructType = 74;
pub const StructType_STRUCT_V31: StructType = 75;
pub const StructType_STRUCT_V32: StructType = 76;
pub const StructType_STRUCT_V33: StructType = 77;
pub const StructType_STRUCT_V34: StructType = 78;
pub const StructType_STRUCT_V35: StructType = 79;
pub const StructType_STRUCT_V36: StructType = 80;
pub const StructType_STRUCT_V37: StructType = 81;
pub const StructType_STRUCT_BARREL: StructType = 82;
pub const StructType_STRUCT_BARREL3: StructType = 83;
pub const StructType_STRUCT_COUNT: StructType = 84;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type BStateType = libc::c_char;
pub const BStateType_BSTATE_NONE: BStateType = -1;
pub const BStateType_BSTATE_CONSTRUCTION: BStateType = 0;
pub const BStateType_BSTATE_IDLE: BStateType = 1;
pub const BStateType_BSTATE_ACTIVE: BStateType = 2;
pub const BStateType_BSTATE_FULL: BStateType = 3;
pub const BStateType_BSTATE_AUX1: BStateType = 4;
pub const BStateType_BSTATE_AUX2: BStateType = 5;
pub const BStateType_BSTATE_COUNT: BStateType = 6;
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
pub type RemapType = u8;
pub const RemapType_REMAP_NONE: RemapType = 0;
pub const RemapType_REMAP_NORMAL: RemapType = 1;
pub const RemapType_REMAP_ALTERNATE: RemapType = 2;
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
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
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type WeaponType = libc::c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_COLT45: WeaponType = 0;
pub const WeaponType_WEAPON_ACK_ACK: WeaponType = 1;
pub const WeaponType_WEAPON_VULCAN: WeaponType = 2;
pub const WeaponType_WEAPON_MAVERICK: WeaponType = 3;
pub const WeaponType_WEAPON_CAMERA: WeaponType = 4;
pub const WeaponType_WEAPON_FIREBALL: WeaponType = 5;
pub const WeaponType_WEAPON_RIFLE: WeaponType = 6;
pub const WeaponType_WEAPON_CHAIN_GUN: WeaponType = 7;
pub const WeaponType_WEAPON_PISTOL: WeaponType = 8;
pub const WeaponType_WEAPON_M16: WeaponType = 9;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 10;
pub const WeaponType_WEAPON_HELLFIRE: WeaponType = 11;
pub const WeaponType_WEAPON_GRENADE: WeaponType = 12;
pub const WeaponType_WEAPON_75MM: WeaponType = 13;
pub const WeaponType_WEAPON_90MM: WeaponType = 14;
pub const WeaponType_WEAPON_105MM: WeaponType = 15;
pub const WeaponType_WEAPON_120MM: WeaponType = 16;
pub const WeaponType_WEAPON_TURRET_GUN: WeaponType = 17;
pub const WeaponType_WEAPON_MAMMOTH_TUSK: WeaponType = 18;
pub const WeaponType_WEAPON_155MM: WeaponType = 19;
pub const WeaponType_WEAPON_M60MG: WeaponType = 20;
pub const WeaponType_WEAPON_NAPALM: WeaponType = 21;
pub const WeaponType_WEAPON_TESLA_ZAP: WeaponType = 22;
pub const WeaponType_WEAPON_NIKE: WeaponType = 23;
pub const WeaponType_WEAPON_8INCH: WeaponType = 24;
pub const WeaponType_WEAPON_STINGER: WeaponType = 25;
pub const WeaponType_WEAPON_TORPEDO: WeaponType = 26;
pub const WeaponType_WEAPON_2INCH: WeaponType = 27;
pub const WeaponType_WEAPON_DEPTH_CHARGE: WeaponType = 28;
pub const WeaponType_WEAPON_PARA_BOMB: WeaponType = 29;
pub const WeaponType_WEAPON_DOGJAW: WeaponType = 30;
pub const WeaponType_WEAPON_HEAL: WeaponType = 31;
pub const WeaponType_WEAPON_SCUD: WeaponType = 32;
pub const WeaponType_WEAPON_FLAMER: WeaponType = 33;
pub const WeaponType_WEAPON_REDEYE: WeaponType = 34;
pub const WeaponType_WEAPON_COUNT: WeaponType = 35;
pub const WeaponType_WEAPON_FIRST: WeaponType = 0;
pub type AircraftType = libc::c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_BADGER: AircraftType = 1;
pub const AircraftType_AIRCRAFT_U2: AircraftType = 2;
pub const AircraftType_AIRCRAFT_MIG: AircraftType = 3;
pub const AircraftType_AIRCRAFT_YAK: AircraftType = 4;
pub const AircraftType_AIRCRAFT_LONGBOW: AircraftType = 5;
pub const AircraftType_AIRCRAFT_HIND: AircraftType = 6;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 7;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_MTANK2: UnitType = 2;
pub const UnitType_UNIT_LTANK: UnitType = 3;
pub const UnitType_UNIT_APC: UnitType = 4;
pub const UnitType_UNIT_MINELAYER: UnitType = 5;
pub const UnitType_UNIT_JEEP: UnitType = 6;
pub const UnitType_UNIT_HARVESTER: UnitType = 7;
pub const UnitType_UNIT_ARTY: UnitType = 8;
pub const UnitType_UNIT_MRJ: UnitType = 9;
pub const UnitType_UNIT_MGG: UnitType = 10;
pub const UnitType_UNIT_MCV: UnitType = 11;
pub const UnitType_UNIT_V2_LAUNCHER: UnitType = 12;
pub const UnitType_UNIT_TRUCK: UnitType = 13;
pub const UnitType_UNIT_COUNT: UnitType = 14;
pub const UnitType_UNIT_FIRST: UnitType = 0;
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
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 255;
static mut PRECISION_3: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
#[cpp_from(u32, construct_2, value)]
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
    pub unsafe fn construct_3(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        if ((denominator) == (0)) {
            (*this).Raw = 0_u32;
        } else {
            (*this).Raw = ((((numerator as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_3)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn operator_mul(this: *const Self, mut rvalue: i32) -> i32 {
        let mut raw_: u32 = ((*this).Raw).wrapping_mul((rvalue as u32));
        return ((((raw_ as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_3)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_3)) as u64)))
            as i32);
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Raw).write(0_u32);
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
pub unsafe fn cnc_min_4(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { a } else { b };
}
pub unsafe fn cnc_max_5(mut a: i32, mut b: i32) -> i32 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn _Scale_To_256_6(mut val: i32) -> i32 {
    val = (unsafe { cnc_min_4(val, 100) });
    val = (unsafe { cnc_max_5(val, 0) });
    val = (((val) * (256)) / (100));
    val = (unsafe { cnc_min_4(val, 255) });
    return (val);
}
pub unsafe fn Pixel_To_Lepton_7(mut pixel: i32) -> u16 {
    return ((((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((24) - (1)) } else { 0 }))
        / (24)) as u16);
}
pub unsafe fn XY_Coord_8(mut x: u16, mut y: u16) -> u32 {
    return (((y as u32) << (16)) | (x as u32));
}
pub unsafe fn XYP_COORD_9(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: u16 = (unsafe { Pixel_To_Lepton_7(x) });
        let _y: u16 = (unsafe { Pixel_To_Lepton_7(y) });
        XY_Coord_8(_x, _y)
    });
}
pub unsafe fn Cell_Coord_10(mut cell: i16) -> u32 {
    let mut raw_: u32 = ((cell as u16) as u32);
    let mut x: u32 = ((raw_) & (127_u32));
    let mut y: u32 = (((raw_) >> (7)) & (127_u32));
    let mut xword: u32 = (((x) << (8)) | (((256) / (2)) as u32));
    let mut yword: u32 = (((y) << (8)) | (((256) / (2)) as u32));
    return ((((yword) << (16)) | (xword)) as u32);
}
pub unsafe fn Coord_Whole_11(mut coord: u32) -> u32 {
    return ((coord) & (4278255360_u32));
}
pub unsafe fn Bound_12(mut value: i32, mut low: i32, mut high: i32) -> i32 {
    if ((value) < (low)) {
        return low;
    }
    if ((value) > (high)) {
        return high;
    }
    return value;
}
pub unsafe fn _makepath_13(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_14(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_14(___dest, ext, ___n)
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
pub struct MFCD {}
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RulesClass {
    pub BuildupTime: fixed,
    pub IsSeparate: u32,
    pub IsNamed: u32,
}
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        fixed::construct_3(&raw mut (*this).BuildupTime, 1, 10);
        (&raw mut (*this).IsSeparate).write(0_u32);
        (&raw mut (*this).IsNamed).write(0_u32);
    }
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = <RulesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn CNC_Hash_19(mut a: *const libc::c_char, mut b: *const libc::c_char) -> u32 {
    let mut hash: u32 = 2166136261_u32;
    'loop_: while (!(a).is_null()) && ((*a) != 0) {
        hash ^= (((*a.postfix_inc()) as u8) as u32);
        hash = (hash).wrapping_mul((16777619_u32 as u32));
    }
    hash ^= (((':' as libc::c_char) as u8) as u32);
    hash = (hash).wrapping_mul((16777619_u32 as u32));
    'loop_: while (!(b).is_null()) && ((*b) != 0) {
        hash ^= (((*b.postfix_inc()) as u8) as u32);
        hash = (hash).wrapping_mul((16777619_u32 as u32));
    }
    return (hash);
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
impl CCINIClass {
    pub unsafe fn Is_Present(this: *const Self, mut section: *const libc::c_char) -> bool {
        return !((section).is_null());
    }
    pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut _a2: bool,
    ) -> bool {
        return (((unsafe { CNC_Hash_19(section, entry) }) & (1_u32)) != (0_u32));
    }
    pub unsafe fn Get_Int(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut _a2: i32,
    ) -> i32 {
        return (((unsafe { CNC_Hash_19(section, entry) }).wrapping_rem((1000_u32 as u32))) as i32);
    }
    pub unsafe fn Get_Lepton(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut _a2: u16,
    ) -> u16 {
        return (((unsafe { CNC_Hash_19(section, entry) }).wrapping_rem((1000_u32 as u32))) as u16);
    }
    pub unsafe fn Get_ArmorType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut _a2: ArmorType,
    ) -> ArmorType {
        return (((unsafe { CNC_Hash_19(section, entry) })
            .wrapping_rem((ArmorType_ARMOR_COUNT as u32))) as ArmorType);
    }
    pub unsafe fn Get_WeaponType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: WeaponType,
    ) -> WeaponType {
        return defvalue;
    }
    pub unsafe fn Get_Buildings(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut _a2: i32,
    ) -> i32 {
        return (((unsafe { CNC_Hash_19(section, entry) }) & (65535_u32)) as i32);
    }
    pub unsafe fn Get_Owners(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut _a2: i32,
    ) -> i32 {
        return (((unsafe { CNC_Hash_19(section, entry) }) & (65535_u32)) as i32);
    }
    pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut _a2: *const libc::c_char,
        mut buffer: *mut libc::c_char,
        mut size: i32,
    ) -> *const libc::c_char {
        let mut hash: u32 = (unsafe { CNC_Hash_19(section, entry) });
        if ((size) > (0)) {
            (*buffer.offset((0) as isize)) = ('I' as libc::c_char);
            if ((size) > (1)) {
                (*buffer.offset((1) as isize)) = ('M' as libc::c_char);
            }
            if ((size) > (2)) {
                (*buffer.offset((2) as isize)) = ('G' as libc::c_char);
            }
            if ((size) > (3)) {
                (*buffer.offset((3) as isize)) = (((('A' as libc::c_char) as u32)
                    .wrapping_add(((hash).wrapping_rem((26_u32 as u32)))))
                    as libc::c_char);
            }
            (*buffer.offset((if ((size) > (4)) { 4 } else { ((size) - (1)) }) as isize)) =
                ('\0' as libc::c_char);
        }
        return (buffer).cast_const();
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
pub struct WarheadTypeClass {
    pub IsWallDestroyer: i32,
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
    pub ID: WeaponType,
    pub Attack: i32,
    pub WarheadPtr: *mut WarheadTypeClass,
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
impl SmudgeTypeClass {
    pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_SmudgeList_21)).as_ptr();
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
impl HouseClass {
    pub unsafe fn Is_Ally(this: *const Self, mut house: *mut HouseClass) -> bool {
        return true;
    }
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoClass {
    pub House: *mut HouseClass,
}
impl TechnoClass {
    pub unsafe fn Is_Foot(this: *const Self) -> bool {
        return true;
    }
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = <TechnoClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FootClass {
    pub NavCom: i32,
}
impl DefaultConstructibleUnsafe for FootClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NavCom).write(0);
        (*this).House =
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_DefaultHouse_26))
                as *mut HouseClass);
    }
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = <FootClass>::zero_init();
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
pub struct CNC_BDataRecord {
    pub Constructed: i32,
    pub ConstructType: i32,
    pub ConstructHouse: i32,
    pub UnlimboCalls: i32,
    pub UnlimboCoord: u32,
    pub UnlimboDir: i32,
    pub IncomingCalls: i32,
    pub RetrieveCalls: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub Techno: *mut TechnoClass,
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Techno).write(std::ptr::null_mut());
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
    pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        return ((cell as i32) >= (0)) && ((cell as i32) < (128));
    }
    pub unsafe fn operator_index_2(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*this).Cells[(((cell as u16) as i32) % ((128) * (128))) as usize];
    }
    pub unsafe fn operator_index_3(this: *const Self, mut cell: i16) -> *const CellClass {
        return &(*this).Cells[(((cell as u16) as i32) % ((128) * (128))) as usize];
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
            MapClass {
                Cells: [<CellClass>::default(); 16384],
            }
        }
    }
}
pub unsafe fn Target_Legal_30(mut _a0: i32) -> bool {
    return false;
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
pub struct BuildingClass {
    pub Type: StructType,
    pub House: HousesType,
}
impl BuildingClass {}
pub type anon_31 = u32;
pub const anon_31_BUILDING_HEAP_CAPACITY: anon_31 = 128;
pub const anon_31_BUILDING_HEAP_SLOT: anon_31 = 1024;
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
pub union BuildingHeapStorage {
    pub Bytes: [u8; 131072],
    pub Alignment: *mut ::libc::c_void,
}
impl Default for BuildingHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass {
    Storage: BuildingHeapStorage,
    FreeFlag: [bool; 128],
    ActivePointers: [*mut BuildingTypeClass; 128],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Set_Heap(this: *mut Self, mut _a0: i32) {
        (*this).ActiveCount = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_31_BUILDING_HEAP_CAPACITY as i32)) {
                'for_body: {
                    (*this).FreeFlag[(index) as usize] = false;
                    (*this).ActivePointers[(index) as usize] = std::ptr::null_mut();
                }
                index.postfix_inc();
            }
        }
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(<BuildingHeapStorage>::default());
        (&raw mut (*this).FreeFlag).write([false; 128]);
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 128]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_31_BUILDING_HEAP_CAPACITY as i32)) {
                'for_body: {
                    (*this).FreeFlag[(index) as usize] = false;
                    (*this).ActivePointers[(index) as usize] = std::ptr::null_mut();
                }
                index.postfix_inc();
            }
        }
    }
}
impl Default for TFixedIHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass = <TFixedIHeapClass>::zero_init();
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
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [libc::c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const libc::c_char,
    ) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).FullName).write(name);
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 24]>();
            strncpy_35(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).FullName).write(0_i32);
    }
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName).as_ptr();
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return ((*this).FullName);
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
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ObjectTypeClass {
    pub GraphicName: [libc::c_char; 256],
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const ::libc::c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const ::libc::c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).GraphicName).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).IsFootprint).write(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut is_sentient: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_footprint: bool,
        mut fullname: i32,
        mut name: *const libc::c_char,
    ) {
        (&raw mut (*this).GraphicName).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).IsCrushable).write((false as u32));
        (&raw mut (*this).IsStealthy).write((is_stealthy as u32));
        (&raw mut (*this).IsSelectable).write((is_selectable as u32));
        (&raw mut (*this).IsLegalTarget).write((is_legal_target as u32));
        (&raw mut (*this).IsInsignificant).write((is_insignificant as u32));
        (&raw mut (*this).IsImmune).write((is_immune as u32));
        (&raw mut (*this).IsSentient).write((is_sentient as u32));
        (&raw mut (*this).IsFootprint).write((is_footprint as u32));
        (&raw mut (*this).Armor).write(ArmorType_ARMOR_NONE);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
    }
    pub unsafe fn Graphic_Name(this: *const Self) -> *const libc::c_char {
        if (((*this).GraphicName[(0) as usize] as i32) != (('\0' as libc::c_char) as i32)) {
            return ((*this).GraphicName).as_ptr();
        }
        return (unsafe { AbstractTypeClass::Name(this) });
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { <ObjectTypeClass>::zero_init() }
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
pub struct TechnoTypeClass {
    pub Remap: RemapType,
    pub IsDoubleOwned: u32,
    pub IsInvisible: u32,
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsRepairable: u32,
    pub IsCrew: u32,
    pub IsRemappable: u32,
    pub IsCloakable: u32,
    pub IsSelfHealing: u32,
    pub IsExploding: u32,
    pub MZone: MZoneType,
    pub ThreatRange: u16,
    pub MaxPassengers: i32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Level: u32,
    pub Prerequisite: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i32,
    pub CameoData: *const ::libc::c_void,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
}
impl TechnoTypeClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Remap).write(0_u8);
        (&raw mut (*this).IsDoubleOwned).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).IsLeader).write(0_u32);
        (&raw mut (*this).IsScanner).write(0_u32);
        (&raw mut (*this).IsNominal).write(0_u32);
        (&raw mut (*this).IsTheater).write(0_u32);
        (&raw mut (*this).IsTurretEquipped).write(0_u32);
        (&raw mut (*this).IsRepairable).write(0_u32);
        (&raw mut (*this).IsCrew).write(0_u32);
        (&raw mut (*this).IsRemappable).write(0_u32);
        (&raw mut (*this).IsCloakable).write(0_u32);
        (&raw mut (*this).IsSelfHealing).write(0_u32);
        (&raw mut (*this).IsExploding).write(0_u32);
        (&raw mut (*this).MZone).write(0_u8);
        (&raw mut (*this).ThreatRange).write(0_u16);
        (&raw mut (*this).MaxPassengers).write(0_i32);
        (&raw mut (*this).SightRange).write(0_i32);
        (&raw mut (*this).Cost).write(0_i32);
        (&raw mut (*this).Level).write(0_u32);
        (&raw mut (*this).Prerequisite).write(0_i32);
        (&raw mut (*this).Risk).write(0_i32);
        (&raw mut (*this).Reward).write(0_i32);
        (&raw mut (*this).MaxSpeed).write(0_u8);
        (&raw mut (*this).Speed).write((0 as libc::c_char));
        (&raw mut (*this).MaxAmmo).write(0_i32);
        (&raw mut (*this).Ownable).write(0_i32);
        (&raw mut (*this).CameoData).write(std::ptr::null());
        (&raw mut (*this).Rotation).write(0_i32);
        (&raw mut (*this).ROT).write(0_i32);
        (&raw mut (*this).PrimaryWeapon).write(std::ptr::null());
        (&raw mut (*this).SecondaryWeapon).write(std::ptr::null());
        (&raw mut (*this).HorizontalOffset).write(0_i32);
        (&raw mut (*this).VerticalOffset).write(0_i32);
        (&raw mut (*this).PrimaryOffset).write(0_i32);
        (&raw mut (*this).PrimaryLateral).write(0_i32);
        (&raw mut (*this).SecondaryOffset).write(0_i32);
        (&raw mut (*this).SecondaryLateral).write(0_i32);
        (&raw mut (*this).Points).write(0_i32);
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ininame: *const libc::c_char,
        mut remap: RemapType,
        mut verticaloffset: i32,
        mut primaryoffset: i32,
        mut primarylateral: i32,
        mut secondaryoffset: i32,
        mut secondarylateral: i32,
        mut is_nominal: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_theater: bool,
        mut is_turret_equipped: bool,
        mut is_remappable: bool,
        mut is_footprint: bool,
        mut rotation: i32,
        mut speed: SpeedType,
        mut horizontaloffset: i32,
    ) {
        (&raw mut (*this).Remap).write(remap);
        (&raw mut (*this).IsDoubleOwned).write((false as u32));
        (&raw mut (*this).IsInvisible).write((false as u32));
        (&raw mut (*this).IsLeader).write((false as u32));
        (&raw mut (*this).IsScanner).write((false as u32));
        (&raw mut (*this).IsNominal).write((is_nominal as u32));
        (&raw mut (*this).IsTheater).write((is_theater as u32));
        (&raw mut (*this).IsTurretEquipped).write((is_turret_equipped as u32));
        (&raw mut (*this).IsRepairable).write((true as u32));
        (&raw mut (*this).IsCrew).write((false as u32));
        (&raw mut (*this).IsRemappable).write((is_remappable as u32));
        (&raw mut (*this).IsCloakable).write((false as u32));
        (&raw mut (*this).IsSelfHealing).write((false as u32));
        (&raw mut (*this).IsExploding).write((false as u32));
        (&raw mut (*this).MZone).write(MZoneType_MZONE_NORMAL);
        (&raw mut (*this).ThreatRange).write(0_u16);
        (&raw mut (*this).MaxPassengers).write(0);
        (&raw mut (*this).SightRange).write(0);
        (&raw mut (*this).Cost).write(0);
        (&raw mut (*this).Level).write((-1_i32 as u32));
        (&raw mut (*this).Prerequisite).write(0_i32);
        (&raw mut (*this).Risk).write(0);
        (&raw mut (*this).Reward).write(0);
        (&raw mut (*this).MaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).Speed).write(speed);
        (&raw mut (*this).MaxAmmo).write(-1_i32);
        (&raw mut (*this).Ownable).write(0);
        (&raw mut (*this).CameoData).write(std::ptr::null());
        (&raw mut (*this).Rotation).write(rotation);
        (&raw mut (*this).ROT).write(0);
        (&raw mut (*this).PrimaryWeapon).write(std::ptr::null());
        (&raw mut (*this).SecondaryWeapon).write(std::ptr::null());
        (&raw mut (*this).HorizontalOffset).write(horizontaloffset);
        (&raw mut (*this).VerticalOffset).write(verticaloffset);
        (&raw mut (*this).PrimaryOffset).write(primaryoffset);
        (&raw mut (*this).PrimaryLateral).write(primarylateral);
        (&raw mut (*this).SecondaryOffset).write(secondaryoffset);
        (&raw mut (*this).SecondaryLateral).write(secondarylateral);
        (&raw mut (*this).Points).write(0);
    }
    pub unsafe fn Raw_Cost(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (unsafe { AbstractTypeClass::Full_Name((this).cast_const()) });
    }
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present(
                &raw const (*ini),
                (unsafe { AbstractTypeClass::Name(this) }),
            )
        }) {
            (*this).IsDoubleOwned = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsDoubleOwned != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"DoubleOwned".as_ptr(), _arg2)
            }) as u32);
            (*this).ThreatRange = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: u16 = (*this).ThreatRange;
                CCINIClass::Get_Lepton(&raw const (*ini), _section, c"GuardRange".as_ptr(), _arg2)
            });
            (*this).IsExploding = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsExploding != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Explodes".as_ptr(), _arg2)
            }) as u32);
            (*this).PrimaryWeapon = (unsafe {
                WeaponTypeClass::As_Pointer(
                    (unsafe {
                        let _section: *const libc::c_char =
                            (unsafe { AbstractTypeClass::Name(this) });
                        let _defvalue: WeaponType = if !(((*this).PrimaryWeapon).is_null()) {
                            ((*(*this).PrimaryWeapon).ID)
                        } else {
                            WeaponType_WEAPON_NONE
                        };
                        CCINIClass::Get_WeaponType(
                            &raw const (*ini),
                            _section,
                            c"Primary".as_ptr(),
                            _defvalue,
                        )
                    }),
                )
            })
            .cast_const();
            (*this).SecondaryWeapon = (unsafe {
                WeaponTypeClass::As_Pointer(
                    (unsafe {
                        let _section: *const libc::c_char =
                            (unsafe { AbstractTypeClass::Name(this) });
                        let _defvalue: WeaponType = if !(((*this).SecondaryWeapon).is_null()) {
                            ((*(*this).SecondaryWeapon).ID)
                        } else {
                            WeaponType_WEAPON_NONE
                        };
                        CCINIClass::Get_WeaponType(
                            &raw const (*ini),
                            _section,
                            c"Secondary".as_ptr(),
                            _defvalue,
                        )
                    }),
                )
            })
            .cast_const();
            (*this).IsCloakable = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsCloakable != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Cloakable".as_ptr(), _arg2)
            }) as u32);
            (*this).IsCrushable = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsCrushable != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Crushable".as_ptr(), _arg2)
            }) as u32);
            (*this).IsScanner = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsScanner != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Sensors".as_ptr(), _arg2)
            }) as u32);
            (*this).Armor = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: ArmorType = (*this).Armor;
                CCINIClass::Get_ArmorType(&raw const (*ini), _section, c"Armor".as_ptr(), _arg2)
            });
            (*this).Prerequisite = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = (*this).Prerequisite;
                CCINIClass::Get_Buildings(
                    &raw const (*ini),
                    _section,
                    c"Prerequisite".as_ptr(),
                    _arg2,
                )
            });
            (*this).MaxStrength = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = ((*this).MaxStrength as i32);
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Strength".as_ptr(), _arg2)
            }) as u16);
            (*this).SightRange = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = (*this).SightRange;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Sight".as_ptr(), _arg2)
            });
            (*this).Level = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = ((*this).Level as i32);
                CCINIClass::Get_Int(&raw const (*ini), _section, c"TechLevel".as_ptr(), _arg2)
            }) as u32);
            {
                let mut __tmp_0: fixed = <fixed>::zero_init();
                (*this).MaxSpeed = ((unsafe {
                    _Scale_To_256_6(
                        (unsafe {
                            let _section: *const libc::c_char =
                                (unsafe { AbstractTypeClass::Name(this) });
                            let _arg2: i32 = (unsafe {
                                fixed::operator_mul(
                                    &(*{
                                        fixed::construct_3(
                                            &raw mut __tmp_0,
                                            ((*this).MaxSpeed as i32),
                                            256,
                                        );
                                        &mut __tmp_0
                                    }),
                                    100,
                                )
                            });
                            CCINIClass::Get_Int(
                                &raw const (*ini),
                                _section,
                                c"Speed".as_ptr(),
                                _arg2,
                            )
                        }),
                    )
                }) as MPHType)
            };
            (*this).Cost = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = (*this).Cost;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Cost".as_ptr(), _arg2)
            });
            (*this).MaxAmmo = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = (*this).MaxAmmo;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Ammo".as_ptr(), _arg2)
            });
            (*this).Risk = {
                (*this).Reward = {
                    (*this).Points = (unsafe {
                        let _section: *const libc::c_char =
                            (unsafe { AbstractTypeClass::Name(this) });
                        let _arg2: i32 = (*this).Points;
                        CCINIClass::Get_Int(&raw const (*ini), _section, c"Points".as_ptr(), _arg2)
                    });
                    (*this).Points
                };
                (*this).Reward
            };
            (*this).Ownable = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = (*this).Ownable;
                CCINIClass::Get_Owners(&raw const (*ini), _section, c"Owner".as_ptr(), _arg2)
            });
            (*this).IsCrew = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsCrew != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Crewed".as_ptr(), _arg2)
            }) as u32);
            (*this).IsRepairable = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsRepairable != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Repairable".as_ptr(), _arg2)
            }) as u32);
            (*this).IsInvisible = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsInvisible != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Invisible".as_ptr(), _arg2)
            }) as u32);
            (*this).IsSelfHealing = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsSelfHealing != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"SelfHealing".as_ptr(), _arg2)
            }) as u32);
            (*this).ROT = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = (*this).ROT;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"ROT".as_ptr(), _arg2)
            });
            (*this).MaxPassengers = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = (*this).MaxPassengers;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Passengers".as_ptr(), _arg2)
            });
            (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: *const libc::c_char = ((*this).GraphicName.as_mut_ptr()).cast_const();
                let _buffer: *mut libc::c_char = (*this).GraphicName.as_mut_ptr();
                let _size: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
                CCINIClass::Get_String(
                    &raw const (*ini),
                    _section,
                    c"Image".as_ptr(),
                    _arg2,
                    _buffer,
                    _size,
                )
            });
            (*this).IsLeader = (false as u32);
            if (!(((*this).PrimaryWeapon).is_null())) && (((*(*this).PrimaryWeapon).Attack) > (0)) {
                (*this).IsLeader = (true as u32);
            }
            if ((!(((*this).PrimaryWeapon).is_null()))
                && (!(((*(*this).PrimaryWeapon).WarheadPtr).is_null())))
                && ((*(*(*this).PrimaryWeapon).WarheadPtr).IsWallDestroyer != 0)
            {
                (*this).MZone = MZoneType_MZONE_DESTROYER;
            }
            if (((*this).Speed as i32) == (SpeedType_SPEED_FLOAT as i32)) {
                (*this).MZone = MZoneType_MZONE_WATER;
            }
            return (true);
        }
        return (false);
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
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_into(StructType, to_StructType)]
pub struct BuildingTypeClass {
    pub IsBase: u32,
    pub IsFake: u32,
    pub IsBibbed: u32,
    pub IsWall: u32,
    pub IsSimpleDamage: u32,
    pub IsCaptureable: u32,
    pub IsRegulated: u32,
    pub IsPowered: u32,
    pub IsUnsellable: u32,
    pub FoundationFace: FacingType,
    pub Adjacent: i32,
    pub ToBuild: RTTIType,
    pub ExitCoordinate: u32,
    pub ExitList: *const i16,
    pub Type: StructType,
    pub StartFace: DirType,
    pub Capacity: i32,
    pub Power: i32,
    pub Drain: i32,
    pub Size: BSizeType,
    pub Anims: [BuildingTypeClass_AnimControlType; 6],
    pub OccupyList: *const i16,
    pub OverlapList: *const i16,
    pub BuildupData: *const ::libc::c_void,
}
impl BuildingTypeClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsBase).write(0_u32);
        (&raw mut (*this).IsFake).write(0_u32);
        (&raw mut (*this).IsBibbed).write(0_u32);
        (&raw mut (*this).IsWall).write(0_u32);
        (&raw mut (*this).IsSimpleDamage).write(0_u32);
        (&raw mut (*this).IsCaptureable).write(0_u32);
        (&raw mut (*this).IsRegulated).write(0_u32);
        (&raw mut (*this).IsPowered).write(0_u32);
        (&raw mut (*this).IsUnsellable).write(0_u32);
        (&raw mut (*this).FoundationFace).write((0 as libc::c_char));
        (&raw mut (*this).Adjacent).write(0_i32);
        (&raw mut (*this).ToBuild).write(0_u8);
        (&raw mut (*this).ExitCoordinate).write(0_u32);
        (&raw mut (*this).ExitList).write(std::ptr::null());
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).StartFace).write(0_u8);
        (&raw mut (*this).Capacity).write(0_i32);
        (&raw mut (*this).Power).write(0_i32);
        (&raw mut (*this).Drain).write(0_i32);
        (&raw mut (*this).Size).write((0 as libc::c_char));
        (&raw mut (*this).Anims).write([<BuildingTypeClass_AnimControlType>::default(); 6]);
        (&raw mut (*this).OccupyList).write(std::ptr::null());
        (&raw mut (*this).OverlapList).write(std::ptr::null());
        (&raw mut (*this).BuildupData).write(std::ptr::null());
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: StructType,
        mut name: i32,
        mut ininame: *const libc::c_char,
        mut foundation: FacingType,
        mut exitpoint: u32,
        mut remap: RemapType,
        mut verticaloffset: i32,
        mut primaryoffset: i32,
        mut primarylateral: i32,
        mut is_fake: bool,
        mut is_regulated: bool,
        mut is_nominal: bool,
        mut is_wall: bool,
        mut is_simpledamage: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_theater: bool,
        mut is_turret_equipped: bool,
        mut is_remappable: bool,
        mut tobuild: RTTIType,
        mut sframe: DirType,
        mut size: BSizeType,
        mut exitlist: *const i16,
        mut sizelist: *const i16,
        mut overlap: *const i16,
    ) {
        (&raw mut (*this).IsBase).write((true as u32));
        (&raw mut (*this).IsFake).write((is_fake as u32));
        (&raw mut (*this).IsBibbed).write((false as u32));
        (&raw mut (*this).IsWall).write((is_wall as u32));
        (&raw mut (*this).IsSimpleDamage).write((is_simpledamage as u32));
        (&raw mut (*this).IsCaptureable).write((false as u32));
        (&raw mut (*this).IsRegulated).write((is_regulated as u32));
        (&raw mut (*this).IsPowered).write((false as u32));
        (&raw mut (*this).IsUnsellable).write((false as u32));
        (&raw mut (*this).FoundationFace).write(foundation);
        (&raw mut (*this).Adjacent).write(1);
        (&raw mut (*this).ToBuild).write(tobuild);
        (&raw mut (*this).ExitCoordinate).write(exitpoint);
        (&raw mut (*this).ExitList).write(exitlist);
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).StartFace).write(sframe);
        (&raw mut (*this).Capacity).write(0);
        (&raw mut (*this).Power).write(0);
        (&raw mut (*this).Drain).write(0);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).Anims).write([<BuildingTypeClass_AnimControlType>::default(); 6]);
        (&raw mut (*this).OccupyList).write(sizelist);
        (&raw mut (*this).OverlapList).write(overlap);
        (&raw mut (*this).BuildupData).write(std::ptr::null());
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
    pub unsafe fn operator_new_5(
        mut _a0: usize,
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
        return (ptr);
    }
    pub unsafe fn Get_Buildup_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*this).BuildupData);
    }
    pub unsafe fn Is_Factory(this: *const Self) -> bool {
        return (((*this).ToBuild as i32) != (RTTIType_RTTI_NONE as i32));
    }
}
impl TFixedIHeapClass {
    pub unsafe fn Alloc(this: *mut Self) -> *mut BuildingTypeClass {
        if (((*this).ActiveCount) < (anon_31_BUILDING_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_31_BUILDING_HEAP_CAPACITY as i32)) {
                    'for_body: {
                        if !((*this).FreeFlag[(scan) as usize]) {
                            index = scan;
                            break 'loop_;
                        }
                    }
                    scan.postfix_inc();
                }
            }
            if ((index) != (-1_i32)) {
                (*this).ActiveCount.postfix_inc();
                (*this).FreeFlag[(index) as usize] = true;
                let mut pointer: *mut BuildingTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<BuildingTypeClass>() as i32)) as isize,
                    )) as *mut BuildingTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
}
impl TFixedIHeapClass {
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut BuildingTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<BuildingTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_31_BUILDING_HEAP_CAPACITY as i32)) {
                if (*this).FreeFlag[(index) as usize] {
                    let mut oldcount: i32 = (*this).ActiveCount;
                    (*this).ActiveCount.postfix_dec();
                    (*this).FreeFlag[(index) as usize] = false;
                    {
                        let mut slot: i32 = 0;
                        'loop_: while ((slot) < (oldcount)) {
                            'for_body: {
                                if (((*this).ActivePointers[(slot) as usize]) == (pointer)) {
                                    {
                                        let mut shift: i32 = slot;
                                        'loop_: while ((shift) < ((*this).ActiveCount)) {
                                            'for_body: {
                                                (*this).ActivePointers[(shift) as usize] = (*this)
                                                    .ActivePointers
                                                    [((shift) + (1)) as usize];
                                            }
                                            shift.postfix_inc();
                                        }
                                    }
                                    break 'loop_;
                                }
                            }
                            slot.postfix_inc();
                        }
                    }
                }
            }
        }
        return ((false) as i32);
    }
}
pub static mut ExitPyle_37: std::cell::LazyCell<[i16; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        ((((2) * (128)) + (1)) as i16),
        ((((2) * (128)) + (2)) as i16),
        ((((2) * (128)) + (0)) as i16),
        ((((2) * (128)) + (-1_i32)) as i16),
        ((((-1_i32) * (128)) + (-1_i32)) as i16),
        ((((-1_i32) * (128)) + (0)) as i16),
        ((((-1_i32) * (128)) + (1)) as i16),
        ((((-1_i32) * (128)) + (2)) as i16),
        ((((-1_i32) * (128)) + (2)) as i16),
        ((((0) * (128)) + (-1_i32)) as i16),
        ((((0) * (128)) + (2)) as i16),
        ((((1) * (128)) + (2)) as i16),
        ((((1) * (128)) + (-1_i32)) as i16),
        32767_i16,
    ]
});
pub static mut ExitSub_38: std::cell::LazyCell<[i16; 5]> = std::cell::LazyCell::new(|| unsafe {
    [
        ((((2) * (128)) + (0)) as i16),
        ((((2) * (128)) + (2)) as i16),
        ((((2) * (128)) + (-1_i32)) as i16),
        ((((2) * (128)) + (1)) as i16),
        ((((2) * (128)) + (3)) as i16),
    ]
});
pub static mut ExitWeap_39: std::cell::LazyCell<[i16; 7]> = std::cell::LazyCell::new(|| unsafe {
    [
        ((((2) * (128)) + (1)) as i16),
        ((((3) * (128)) + (-1_i32)) as i16),
        ((((3) * (128)) + (0)) as i16),
        ((((3) * (128)) + (1)) as i16),
        ((((3) * (128)) + (-2_i32)) as i16),
        ((((3) * (128)) + (2)) as i16),
        32767_i16,
    ]
});
pub static mut ComList_40: std::cell::LazyCell<[i16; 5]> = std::cell::LazyCell::new(|| unsafe {
    [0_i16, 1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16]
});
pub static mut List000111111_41: std::cell::LazyCell<[i16; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (((128) * (1)) as i16),
            ((((128) * (1)) + (1)) as i16),
            ((((128) * (1)) + (2)) as i16),
            (((128) * (2)) as i16),
            ((((128) * (2)) + (1)) as i16),
            ((((128) * (2)) + (2)) as i16),
            32767_i16,
        ]
    });
pub static mut List0010_42: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [128_i16, 32767_i16] });
pub static mut List0011_43: std::cell::LazyCell<[i16; 3]> = std::cell::LazyCell::new(|| unsafe {
    [
        (((128) * (1)) as i16),
        ((((128) * (1)) + (1)) as i16),
        32767_i16,
    ]
});
pub static mut List010111100_44: std::cell::LazyCell<[i16; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            1_i16,
            (((128) * (1)) as i16),
            ((((128) * (1)) + (1)) as i16),
            ((((128) * (1)) + (2)) as i16),
            (((128) * (2)) as i16),
            32767_i16,
        ]
    });
pub static mut List0111_45: std::cell::LazyCell<[i16; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_i16,
        (((128) * (1)) as i16),
        ((((128) * (1)) + (1)) as i16),
        32767_i16,
    ]
});
pub static mut List1000_46: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
pub static mut List101000011_47: std::cell::LazyCell<[i16; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_i16,
            2_i16,
            ((((128) * (2)) + (1)) as i16),
            ((((128) * (2)) + (2)) as i16),
            32767_i16,
        ]
    });
pub static mut List1100_48: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut List1101_49: std::cell::LazyCell<[i16; 4]> = std::cell::LazyCell::new(|| unsafe {
    [0_i16, 1_i16, ((((128) * (1)) + (1)) as i16), 32767_i16]
});
pub static mut List11_50: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut List12_51: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [128_i16, 32767_i16] });
pub static mut List1_52: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
pub static mut List21_53: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut List22_54: std::cell::LazyCell<[i16; 5]> = std::cell::LazyCell::new(|| unsafe {
    [0_i16, 1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16]
});
pub static mut List22_0011_55: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [128_i16, (((128) + (1)) as i16), 32767_i16] });
pub static mut List22_1100_56: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut List2_57: std::cell::LazyCell<[i16; 5]> = std::cell::LazyCell::new(|| unsafe {
    [0_i16, 1_i16, (((128) + (1)) as i16), 128_i16, 32767_i16]
});
pub static mut List32_58: std::cell::LazyCell<[i16; 7]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        1_i16,
        2_i16,
        128_i16,
        (((128) + (1)) as i16),
        (((128) + (2)) as i16),
        32767_i16,
    ]
});
pub static mut ListFix_59: std::cell::LazyCell<[i16; 6]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_i16,
        128_i16,
        (((128) + (1)) as i16),
        (((128) + (2)) as i16),
        ((((128) + (128)) + (1)) as i16),
        32767_i16,
    ]
});
pub static mut ListWeap_60: std::cell::LazyCell<[i16; 7]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        1_i16,
        2_i16,
        (((128) * (1)) as i16),
        ((((128) * (1)) + (1)) as i16),
        ((((128) * (1)) + (2)) as i16),
        32767_i16,
    ]
});
pub static mut ListWestwood_61: std::cell::LazyCell<[i16; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            1_i16,
            2_i16,
            3_i16,
            (((128) + (1)) as i16),
            (((128) + (2)) as i16),
            (((128) + (3)) as i16),
            32767_i16,
        ]
    });
pub static mut OListSAM_62: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [(-128_i32 as i16), (-((128) - (1)) as i16), 32767_i16] });
pub static mut ListSPen_63: std::cell::LazyCell<[i16; 10]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        1_i16,
        2_i16,
        128_i16,
        (((128) + (1)) as i16),
        (((128) + (2)) as i16),
        (((128) + (128)) as i16),
        ((((128) + (128)) + (1)) as i16),
        ((((128) + (128)) + (2)) as i16),
        32767_i16,
    ]
});
pub static mut OListSPen_64: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
pub static mut OListWestwood_65: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 128_i16, 32767_i16] });
pub static mut StoreList_66: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
pub static mut ListFactory_67: std::cell::LazyCell<[i16; 10]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_i16,
            1_i16,
            2_i16,
            (((128) * (1)) as i16),
            ((((128) * (1)) + (1)) as i16),
            ((((128) * (1)) + (2)) as i16),
            (((128) * (2)) as i16),
            ((((128) * (2)) + (1)) as i16),
            ((((128) * (2)) + (2)) as i16),
            32767_i16,
        ]
    });
pub static mut OListFix_68: std::cell::LazyCell<[i16; 5]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        2_i16,
        (((128) + (128)) as i16),
        ((((128) + (128)) + (2)) as i16),
        32767_i16,
    ]
});
pub static mut OListWeap_69: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
pub static mut OComList_70: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [1_i16, 32767_i16] });
pub static mut OList12_71: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
pub static mut OListTmpl_72: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 2_i16, 32767_i16] });
pub static mut ClassBarrel_73: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_BARREL,
                457,
                c"BARL".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                false,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassBarrel3_74: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_BARREL3,
                457,
                c"BRL3".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassAVMine_75: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_AVMINE,
                360,
                c"MINV".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_NORMAL,
                0,
                0,
                0,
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
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassAPMine_76: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_APMINE,
                361,
                c"MINP".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_NORMAL,
                0,
                0,
                0,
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
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassIronCurtain_77: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_IRON_CURTAIN,
                424,
                c"IRON".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_0011_55)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_1100_56)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassForwardCom_78: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_FORWARD_COM,
                427,
                c"FCOM".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_0011_55)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_1100_56)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassAdvancedTech_79: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_ADVANCED_TECH,
                425,
                c"ATEK".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_54)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassChronosphere_80: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_CHRONOSPHERE,
                368,
                c"PDOX".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_54)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassWeapon_81: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_WEAP,
                137,
                c"WEAP".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XY_Coord_8((((256) + ((256) / (2))) as u16), 256_u16) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_UNITTYPE,
                DirType_DIR_N,
                BSizeType_BSIZE_32,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ExitWeap_39)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListWeap_60)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListWeap_69)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassShipYard_82: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_SHIP_YARD,
                411,
                c"SYRD".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(((22) + ((24) / (2))), (((24) * (2)) - ((24) / (2)))) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_VESSELTYPE,
                DirType_DIR_N,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListSPen_63)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListSPen_64)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassSubPen_83: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_SUB_PEN,
                412,
                c"SPEN".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(((22) + ((24) / (2))), (((24) * (2)) - ((24) / (2)))) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_VESSELTYPE,
                DirType_DIR_N,
                BSizeType_BSIZE_33,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ExitSub_38)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListSPen_63)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListSPen_64)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassPillbox_84: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_PILLBOX,
                366,
                c"PBOX".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                16,
                64,
                0,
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
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassCamoPillbox_85: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_CAMOPILLBOX,
                367,
                c"HBOX".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                16,
                64,
                0,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassTesla_86: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_TESLA,
                394,
                c"TSLA".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                200,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_12,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List12_51)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OList12_71)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassTurret_87: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_TURRET,
                123,
                c"GUN".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                48,
                128,
                0,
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
                RTTIType_RTTI_NONE,
                ((208) as DirType),
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassAAGun_88: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_AAGUN,
                397,
                c"AGUN".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_NE,
                BSizeType_BSIZE_12,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List12_51)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OList12_71)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassFlameTurret_89: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_FLAME_TURRET,
                396,
                c"FTUR".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassConst_90: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_CONST,
                84,
                c"FACT".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_BUILDINGTYPE,
                DirType_DIR_N,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListFactory_67)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassFakeConst_91: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_FAKECONST,
                430,
                c"FACF".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListFactory_67)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassFakeWeapon_92: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_FAKEWEAP,
                431,
                c"WEAF".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe {
                    XYP_COORD_9(
                        ((10) + ((24) / (2))),
                        ((((24) * (3)) - ((24) / (2))) - (21)),
                    )
                }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_32,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ExitWeap_39)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListWeap_60)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListWeap_69)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassRefinery_93: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_REFINERY,
                85,
                c"PROC".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List010111100_44)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List101000011_47)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassStorage_94: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_STORAGE,
                83,
                c"SILO".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StoreList_66)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassHelipad_95: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_HELIPAD,
                81,
                c"HPAD".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_AIRCRAFTTYPE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List2_57)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassCommand_96: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_RADAR,
                80,
                c"DOME".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ComList_40)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassGapGenerator_97: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_GAP,
                365,
                c"GAP".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_12,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0010_42)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassSAM_98: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_SAM,
                67,
                c"SAM".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                48,
                128,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List21_53)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListSAM_62)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassMissileSilo_99: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_MSLO,
                466,
                c"MSLO".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List21_53)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListSAM_62)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassAirStrip_100: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_AIRSTRIP,
                82,
                c"AFLD".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                false,
                true,
                RTTIType_RTTI_AIRCRAFTTYPE,
                DirType_DIR_N,
                BSizeType_BSIZE_32,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List32_58)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassPower_101: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_POWER,
                126,
                c"POWR".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_54)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_1100_56)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassAdvancedPower_102: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_ADVANCED_POWER,
                127,
                c"APWR".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List000111111_41)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListTmpl_72)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassSovietTech_103: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_SOVIET_TECH,
                399,
                c"STEK".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                false,
                false,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List000111111_41)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListTmpl_72)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassHospital_104: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_HOSPITAL,
                128,
                c"HOSP".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List2_57)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassBioLab_105: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_BIO_LAB,
                139,
                c"BIO".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List2_57)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassBarracks_106: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_BARRACKS,
                129,
                c"BARR".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(18, 47) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                false,
                true,
                RTTIType_RTTI_INFANTRYTYPE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ExitPyle_37)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_54)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassTent_107: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_TENT,
                129,
                c"TENT".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(24, 47) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                false,
                true,
                RTTIType_RTTI_INFANTRYTYPE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ExitPyle_37)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List22_54)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassKennel_108: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_KENNEL,
                398,
                c"KENN".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(8, 16) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                false,
                true,
                RTTIType_RTTI_INFANTRYTYPE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassFakeShipYard_109: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_FAKE_YARD,
                432,
                c"SYRF".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(((22) + ((24) / (2))), (((24) * (2)) - ((24) / (2)))) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_33,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ExitWeap_39)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListSPen_63)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListSPen_64)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassFakeSubPen_110: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_FAKE_PEN,
                433,
                c"SPEF".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(((22) + ((24) / (2))), (((24) * (2)) - ((24) / (2)))) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_33,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ExitSub_38)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListSPen_63)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListSPen_64)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassFakeCommand_111: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_FAKE_RADAR,
                434,
                c"DOMF".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ComList_40)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OComList_70)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassRepair_112: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_REPAIR,
                140,
                c"FIX".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                false,
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListFix_59)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListFix_68)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassV01_113: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V01,
                86,
                c"V01".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0011_43)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1100_48)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassV02_114: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V02,
                87,
                c"V02".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0011_43)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1100_48)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassV03_115: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V03,
                88,
                c"V03".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0111_45)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1000_46)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassV04_116: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V04,
                89,
                c"V04".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0011_43)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1100_48)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassV05_117: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V05,
                90,
                c"V05".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_50)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV06_118: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V06,
                91,
                c"V06".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_50)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV07_119: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V07,
                92,
                c"V07".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_50)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV08_120: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V08,
                93,
                c"V08".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV09_121: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V09,
                94,
                c"V09".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV10_122: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V10,
                95,
                c"V10".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV11_123: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V11,
                96,
                c"V11".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV12_124: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V12,
                97,
                c"V12".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV13_125: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V13,
                98,
                c"V13".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV14_126: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V14,
                99,
                c"V14".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV15_127: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V15,
                100,
                c"V15".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV16_128: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V16,
                101,
                c"V16".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV17_129: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V17,
                102,
                c"V17".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV18_130: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V18,
                103,
                c"V18".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV19_131: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_PUMP,
                130,
                c"V19".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV20_132: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V20,
                104,
                c"V20".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0011_43)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1100_48)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassV21_133: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V21,
                105,
                c"V21".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1101_49)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0010_42)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassV22_134: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V22,
                106,
                c"V22".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_50)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV23_135: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V23,
                107,
                c"V23".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV24_136: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V24,
                108,
                c"V24".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0011_43)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1100_48)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassV25_137: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V25,
                109,
                c"V25".as_ptr(),
                FacingType_FACING_S,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List0111_45)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1000_46)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassV26_138: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V26,
                110,
                c"V26".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_50)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV27_139: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V27,
                111,
                c"V27".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV28_140: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V28,
                112,
                c"V28".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV29_141: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V29,
                113,
                c"V29".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV30_142: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V30,
                114,
                c"V30".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_50)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV31_143: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V31,
                115,
                c"V31".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_50)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV32_144: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V32,
                116,
                c"V32".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_50)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV33_145: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V33,
                117,
                c"V33".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List11_50)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV34_146: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V34,
                118,
                c"V34".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV35_147: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V35,
                119,
                c"V35".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV36_148: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V36,
                120,
                c"V36".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut ClassV37_149: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_V37,
                121,
                c"V37".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                false,
                true,
                true,
                false,
                true,
                false,
                true,
                true,
                false,
                true,
                false,
                false,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_42,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ListWestwood_61)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OListWestwood_65)).as_ptr(),
            );
            __v
        }
    });
pub static mut ClassMission_150: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_MISSION,
                122,
                c"MISS".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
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
                true,
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_32,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List32_58)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Sandbag_151: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_SANDBAG_WALL,
                132,
                c"SBAG".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_NONE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Cyclone_152: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_CYCLONE_WALL,
                133,
                c"CYCL".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_NONE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Brick_153: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_BRICK_WALL,
                134,
                c"BRIK".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_NONE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Barbwire_154: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_BARBWIRE_WALL,
                135,
                c"BARB".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_NONE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Wood_155: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_WOOD_WALL,
                136,
                c"WOOD".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_NONE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Fence_156: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            BuildingTypeClass::construct_2(
                &raw mut __v,
                StructType_STRUCT_FENCE,
                403,
                c"FENC".as_ptr(),
                FacingType_FACING_NONE,
                (unsafe { XYP_COORD_9(0, 0) }),
                RemapType_REMAP_NONE,
                0,
                0,
                0,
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
                RTTIType_RTTI_NONE,
                DirType_DIR_N,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut List1_52)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut WarFactoryOverlay_36: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut LightningShapes_34: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
impl BuildingTypeClass {}
impl BuildingTypeClass {
    pub unsafe fn operator_new_4(mut _a0: usize) -> *mut ::libc::c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_32)),
            )
        }) as *mut ::libc::c_void);
    }
}
impl BuildingTypeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_32)),
                (ptr as *mut BuildingTypeClass),
            )
        });
    }
}
impl BuildingTypeClass {
    pub unsafe fn Init_Heap() {
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassAdvancedTech_79)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassIronCurtain_77)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassWeapon_81)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassChronosphere_80)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassPillbox_84)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassCamoPillbox_85)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassCommand_96)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassGapGenerator_97)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassTurret_87)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassAAGun_88)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassFlameTurret_89)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassConst_90)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassRefinery_93)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassStorage_94)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassHelipad_95)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassSAM_98)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassAirStrip_100)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassPower_101)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassAdvancedPower_102)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassSovietTech_103)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassHospital_104)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassBarracks_106)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassTent_107)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassKennel_108)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassRepair_112)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassBioLab_105)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassMission_150)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassShipYard_82)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassSubPen_83)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassMissileSilo_99)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassForwardCom_78)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassTesla_86)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassFakeWeapon_92)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassFakeConst_91)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassFakeShipYard_109)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassFakeSubPen_110)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassFakeCommand_111)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Sandbag_151)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Cyclone_152)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Brick_153)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Barbwire_154)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Wood_155)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Fence_156)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassAVMine_75)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassAPMine_76)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV01_113)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV02_114)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV03_115)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV04_116)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV05_117)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV06_118)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV07_119)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV08_120)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV09_121)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV10_122)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV11_123)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV12_124)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV13_125)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV14_126)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV15_127)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV16_128)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV17_129)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV18_130)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV19_131)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV20_132)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV21_133)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV22_134)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV23_135)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV24_136)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV25_137)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV26_138)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV27_139)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV28_140)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV29_141)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV30_142)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV31_143)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV32_144)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV33_145)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV34_146)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV35_147)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV36_148)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassV37_149)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassBarrel_73)),
        )) as *mut BuildingTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassBarrel3_74)),
        )) as *mut BuildingTypeClass);
    }
}
impl BuildingTypeClass {
    pub unsafe fn One_Time() {
        {
            let mut sindex: i32 = (StructType_STRUCT_FIRST as i32);
            'loop_: while ((sindex) < (StructType_STRUCT_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                    let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                    let building: *const BuildingTypeClass =
                        (unsafe { BuildingTypeClass::As_Reference(((sindex) as StructType)) });
                    if (((*building).Level) != (-1_i32 as u32)) {
                        (unsafe {
                            sprintf_159(
                                buffer.as_mut_ptr(),
                                c"%sICON".as_ptr(),
                                Box::new([(unsafe {
                                    ObjectTypeClass::Graphic_Name(&raw const (*building))
                                })
                                .into()]),
                            )
                        });
                        if ((*building).IsFake != 0) {
                            buffer[(3) as usize] = ('F' as libc::c_char);
                        }
                        (unsafe {
                            _makepath_13(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (buffer.as_mut_ptr()).cast_const(),
                                c".SHP".as_ptr(),
                            )
                        });
                        (*(&raw const (*building).CameoData).cast_mut()) =
                            (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    }
                    (unsafe {
                        sprintf_159(
                            buffer.as_mut_ptr(),
                            c"%sMAKE".as_ptr(),
                            Box::new([(unsafe {
                                ObjectTypeClass::Graphic_Name(&raw const (*building))
                            })
                            .into()]),
                        )
                    });
                    (unsafe {
                        _makepath_13(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            c".SHP".as_ptr(),
                        )
                    });
                    let mut dataptr: *const ::libc::c_void = std::ptr::null();
                    dataptr = (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    (*(&raw const (*building).BuildupData).cast_mut()) = dataptr;
                    if !((dataptr).is_null()) {
                        let mut timedelay: i32 = 1;
                        let mut count: i32 = (unsafe { Get_Build_Frame_Count_160(dataptr) });
                        if ((count) > (0)) {
                            timedelay = ((unsafe {
                                fixed::operator_mul(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Rule_18,
                                    ))
                                    .BuildupTime,
                                    ((15) * (60)),
                                )
                            }) / (count));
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
                        _makepath_13(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (unsafe { ObjectTypeClass::Graphic_Name(&raw const (*building)) }),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*(&raw const (*building).ImageData).cast_mut()) =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                }
                sindex.postfix_inc();
            }
        }
        let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        (unsafe {
            _makepath_13(
                fullname.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                c"WEAP2".as_ptr(),
                c".SHP".as_ptr(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WarFactoryOverlay_36)) =
            (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
        (unsafe {
            _makepath_13(
                fullname.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                c"LITNING".as_ptr(),
                c".SHP".as_ptr(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LightningShapes_34)) =
            (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
        {
            let mut index: u32 = 0_u32;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[anon_157; 33]>() as usize)
                    .wrapping_div((::std::mem::size_of::<anon_157>() as usize))))
            {
                'for_body: {
                    (unsafe {
                        let _state: BStateType =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _anims_158))
                                [(index) as usize]
                                .Stage;
                        let _start: i32 =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _anims_158))
                                [(index) as usize]
                                .Start;
                        let _count: i32 =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _anims_158))
                                [(index) as usize]
                                .Length;
                        let _rate: i32 =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut _anims_158))
                                [(index) as usize]
                                .Rate;
                        BuildingTypeClass::Init_Anim(
                            &raw const (*(unsafe {
                                BuildingTypeClass::As_Reference(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _anims_158))
                                        [(index) as usize]
                                        .Class,
                                )
                            })),
                            _state,
                            _start,
                            _count,
                            _rate,
                        )
                    });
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
pub struct anon_157 {
    pub Class: StructType,
    pub Stage: BStateType,
    pub Start: i32,
    pub Length: i32,
    pub Rate: i32,
}
static mut _anims_158: std::cell::LazyCell<[anon_157; 33]> = std::cell::LazyCell::new(|| unsafe {
    [
        anon_157 {
            Class: StructType_STRUCT_CHRONOSPHERE,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 4,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_CHRONOSPHERE,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 4,
            Length: 16,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_MSLO,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 0,
            Rate: 0,
        },
        anon_157 {
            Class: StructType_STRUCT_MSLO,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 5,
            Rate: 2,
        },
        anon_157 {
            Class: StructType_STRUCT_MSLO,
            Stage: BStateType_BSTATE_AUX1,
            Start: 4,
            Length: 1,
            Rate: 0,
        },
        anon_157 {
            Class: StructType_STRUCT_MSLO,
            Stage: BStateType_BSTATE_AUX2,
            Start: 5,
            Length: 3,
            Rate: 2,
        },
        anon_157 {
            Class: StructType_STRUCT_CAMOPILLBOX,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 2,
            Rate: 1,
        },
        anon_157 {
            Class: StructType_STRUCT_GAP,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 32,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_AIRSTRIP,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 0,
            Rate: 0,
        },
        anon_157 {
            Class: StructType_STRUCT_AIRSTRIP,
            Stage: BStateType_BSTATE_AUX1,
            Start: 0,
            Length: 8,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_BARRACKS,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 10,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_BARRACKS,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 10,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_TENT,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 10,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_TENT,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 10,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_CONST,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 26,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_FAKECONST,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 26,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_HELIPAD,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 7,
            Rate: 4,
        },
        anon_157 {
            Class: StructType_STRUCT_HELIPAD,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 0,
            Rate: 0,
        },
        anon_157 {
            Class: StructType_STRUCT_HOSPITAL,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 4,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_PUMP,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 14,
            Rate: 4,
        },
        anon_157 {
            Class: StructType_STRUCT_REPAIR,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 7,
            Rate: 2,
        },
        anon_157 {
            Class: StructType_STRUCT_REPAIR,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 1,
            Rate: 0,
        },
        anon_157 {
            Class: StructType_STRUCT_V20,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 3,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_V21,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 3,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_V22,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 3,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_V23,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 3,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_WEAP,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 1,
            Rate: 0,
        },
        anon_157 {
            Class: StructType_STRUCT_WEAP,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 1,
            Rate: 0,
        },
        anon_157 {
            Class: StructType_STRUCT_FAKEWEAP,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 1,
            Rate: 0,
        },
        anon_157 {
            Class: StructType_STRUCT_FAKEWEAP,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 1,
            Rate: 0,
        },
        anon_157 {
            Class: StructType_STRUCT_IRON_CURTAIN,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 11,
            Rate: 3,
        },
        anon_157 {
            Class: StructType_STRUCT_TESLA,
            Stage: BStateType_BSTATE_ACTIVE,
            Start: 0,
            Length: 10,
            Rate: 2,
        },
        anon_157 {
            Class: StructType_STRUCT_AIRSTRIP,
            Stage: BStateType_BSTATE_IDLE,
            Start: 0,
            Length: 8,
            Rate: 3,
        },
    ]
});
impl BuildingTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> StructType {
        if !((name).is_null()) {
            {
                let mut classid: i32 = (StructType_STRUCT_FIRST as i32);
                'loop_: while ((classid) < (StructType_STRUCT_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_161(
                                ((*(unsafe {
                                    BuildingTypeClass::As_Reference(((classid) as StructType))
                                }))
                                .IniName
                                .as_mut_ptr())
                                .cast_const(),
                                name,
                            )
                        }) == (0))
                        {
                            return ((classid) as StructType);
                        }
                    }
                    classid.postfix_inc();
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
            BuildingClass::construct(__p, (*this).Type, house);
            __p
        };
        if !((ptr).is_null()) {
            return (unsafe {
                BuildingClass::Unlimbo(
                    &raw mut (*ptr),
                    (unsafe { Cell_Coord_10(cell) }),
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
        if !((house).is_null()) {
            htype = (*(*house).Class).House;
        }
        return ({
            let __p: *mut BuildingClass = Box::leak(Box::new(<BuildingClass>::zero_init()));
            BuildingClass::construct(__p, (*this).Type, htype);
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
    pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_16)) as i32))
        {
            let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
            {
                let mut sindex: i32 = (StructType_STRUCT_FIRST as i32);
                'loop_: while ((sindex) < (StructType_STRUCT_COUNT as i32)) {
                    'for_body: {
                        let mut classptr: *const BuildingTypeClass =
                            (unsafe { BuildingTypeClass::As_Reference(((sindex) as StructType)) })
                                .cast_const();
                        if ((*classptr).IsTheater != 0) {
                            (unsafe {
                                _makepath_13(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (unsafe {
                                        ObjectTypeClass::Graphic_Name(&raw const (*classptr))
                                    }),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_15))
                                        [(theater) as usize]
                                        .Suffix
                                        .as_ptr(),
                                )
                            });
                            (*(&raw const (*classptr).ImageData).cast_mut()) =
                                (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                            (unsafe {
                                sprintf_159(
                                    fullname.as_mut_ptr(),
                                    c"%sMAKE.%s".as_ptr(),
                                    Box::new([
                                        (unsafe {
                                            ObjectTypeClass::Graphic_Name(&raw const (*classptr))
                                        })
                                        .into(),
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Theaters_15,
                                        ))[(theater) as usize]
                                            .Suffix
                                            .as_ptr())
                                        .into(),
                                    ]),
                                )
                            });
                            (*(&raw const (*classptr).BuildupData).cast_mut()) =
                                (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                            if !((*classptr).BuildupData).is_null() {
                                let mut timedelay: i32 = 1;
                                let mut count: i32 =
                                    (unsafe { Get_Build_Frame_Count_160((*classptr).BuildupData) });
                                if ((count) != (0)) {
                                    timedelay = (((5) * (15)) / (count));
                                }
                                (unsafe {
                                    BuildingTypeClass::Init_Anim(
                                        &raw const (*classptr),
                                        BStateType_BSTATE_CONSTRUCTION,
                                        0,
                                        count,
                                        timedelay,
                                    )
                                });
                            }
                        }
                    }
                    sindex.postfix_inc();
                }
            }
        }
    }
}
impl BuildingTypeClass {
    pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = ((unsafe { BuildingTypeClass::Width(this) }) * (24));
        (*width) -= ((*width) / (5));
        (*height) = ((unsafe { BuildingTypeClass::Height(this, false) }) * (24));
        (*height) -= ((*height) / (5));
    }
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *mut BuildingTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_32)),
                (type_ as i32),
            )
        }));
    }
}
impl BuildingTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, mut placement: bool) -> *const i16 {
        let mut bib: SmudgeType = SmudgeType_SMUDGE_NONE;
        let mut cell: i16 = 0_i16;
        if (placement) && (unsafe { BuildingTypeClass::Bib_And_Offset(this, &mut bib, &mut cell) })
        {
            let smudge: *const SmudgeTypeClass = (unsafe { SmudgeTypeClass::As_Reference(bib) });
            let mut dest: *mut i16 =
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_162))[(0) as usize]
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
            return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_162))[(0) as usize]
                as *mut i16)
                .cast_const();
        }
        if !(((*this).OccupyList).is_null()) {
            return ((*this).OccupyList);
        };
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _templap_163))[(0) as usize]
            as *const i16);
    }
}
static mut _list_162: std::cell::LazyCell<[i16; 25]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 25] });
static mut _templap_163: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
impl BuildingTypeClass {
    pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        if !(((*this).OverlapList).is_null()) {
            return ((*this).OverlapList);
        };
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _templap_164))[(0) as usize]
            as *const i16);
    }
}
static mut _templap_164: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
impl BuildingTypeClass {
    pub unsafe fn Width(this: *const Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut width_165))
            [((*this).Size) as usize]);
    }
}
static mut width_165: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 1, 2, 2, 3, 3, 4, 5] });
impl BuildingTypeClass {
    pub unsafe fn Height(this: *const Self, mut bib: bool) -> i32 {
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut height_166))
            [((*this).Size) as usize])
            + (if ((bib) && ((*this).IsBibbed != 0)) {
                1
            } else {
                0
            }));
    }
}
static mut height_166: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [1, 1, 2, 2, 3, 2, 3, 2, 5] });
impl BuildingTypeClass {
    pub unsafe fn Bib_And_Offset(this: *const Self, bib: *mut SmudgeType, cell: *mut i16) -> bool {
        (*bib) = SmudgeType_SMUDGE_NONE;
        if ((*this).IsBibbed != 0) {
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
                    _ => {
                        (*bib) = SmudgeType_SMUDGE_NONE;
                        break 'switch;
                    }
                }
            };
            if (((*bib) as i32) != (SmudgeType_SMUDGE_NONE as i32)) {
                {
                    let __tmp_1 =
                        (((unsafe { BuildingTypeClass::Height(this, false) }) - (1)) * (128));
                    (*cell) = (((*cell) as i32) + __tmp_1) as i16
                };
            }
        }
        return (((*bib) as i32) != (SmudgeType_SMUDGE_NONE as i32));
    }
}
impl BuildingTypeClass {
    pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        let mut maxpips: i32 = (((unsafe { BuildingTypeClass::Width(this) }) * (24)) / (4));
        return (unsafe { Bound_12((((*this).Capacity) / (100)), 0, maxpips) });
    }
}
impl BuildingTypeClass {
    pub unsafe fn Raw_Cost(this: *const Self) -> i32 {
        let mut cost: i32 = (unsafe { TechnoTypeClass::Raw_Cost((this).cast_const()) });
        if (((*this).Type as i32) == (StructType_STRUCT_HELIPAD as i32))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_18)).IsSeparate != 0))
        {
            cost -=
                ((((*(unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_HIND) }))
                    .Cost)
                    + ((*(unsafe {
                        AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_HIND)
                    }))
                    .Cost))
                    / (2));
        }
        if (((*this).Type as i32) == (StructType_STRUCT_REFINERY as i32)) {
            cost -= (*(unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER) })).Cost;
        }
        return (cost);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_18)).IsSeparate != 0)
            && (((*this).Type as i32) == (StructType_STRUCT_HELIPAD as i32))
        {
            return (unsafe { BuildingTypeClass::Raw_Cost(this) });
        }
        return (unsafe { TechnoTypeClass::Cost_Of((this).cast_const()) });
    }
}
impl BuildingTypeClass {
    pub unsafe fn Flush_For_Placement(
        this: *const Self,
        mut cell: i16,
        mut house: *mut HouseClass,
    ) -> bool {
        let mut again: bool = false;
        if ((cell as i32) > (0)) {
            let mut list: *const i16 = (unsafe { BuildingTypeClass::Occupy_List(this, true) });
            'loop_: while (((*list) as i32) != (32767)) {
                let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
                if (unsafe {
                    MapClass::In_Radar(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_28)),
                        newcell,
                    )
                }) {
                    let mut occupier: *mut TechnoClass = (unsafe {
                        CellClass::Cell_Techno(
                            &raw const (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_28,
                                    )),
                                    newcell,
                                )
                            })),
                        )
                    });
                    if !((occupier).is_null()) {
                        again = true;
                        if ((unsafe {
                            HouseClass::Is_Ally(
                                &raw const (*((*occupier).House).cast_const()),
                                house,
                            )
                        }) && (unsafe {
                            TechnoClass::Is_Foot(&raw const (*(occupier).cast_const()))
                        })) && (!(unsafe {
                            Target_Legal_30((*(occupier as *mut FootClass)).NavCom)
                        })) {
                            (unsafe {
                                CellClass::Incoming(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_28,
                                            )),
                                            newcell,
                                        )
                                    })),
                                    std::ptr::null_mut(),
                                    true,
                                )
                            });
                        } else {
                        }
                    }
                }
            }
        }
        return (again);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe { TechnoTypeClass::Read_INI(this, ini) }) {
            (*this).Speed = if (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = (((*this).Speed as i32) == (SpeedType_SPEED_FLOAT as i32));
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"WaterBound".as_ptr(), _arg2)
            }) {
                SpeedType_SPEED_FLOAT
            } else {
                SpeedType_SPEED_NONE
            };
            (*this).Capacity = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = (*this).Capacity;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Storage".as_ptr(), _arg2)
            });
            (*this).Adjacent = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = (*this).Adjacent;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Adjacent".as_ptr(), _arg2)
            });
            (*this).IsCaptureable = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsCaptureable != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Capturable".as_ptr(), _arg2)
            }) as u32);
            (*this).IsPowered = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsPowered != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Powered".as_ptr(), _arg2)
            }) as u32);
            (*this).IsBibbed = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsBibbed != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Bib".as_ptr(), _arg2)
            }) as u32);
            (*this).IsUnsellable = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsUnsellable != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Unsellable".as_ptr(), _arg2)
            }) as u32);
            (*this).IsBase = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: bool = ((*this).IsBase != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"BaseNormal".as_ptr(), _arg2)
            }) as u32);
            (*this).Power = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _arg2: i32 = if (((*this).Power) > (0)) {
                    (*this).Power
                } else {
                    -(*this).Drain
                };
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Power".as_ptr(), _arg2)
            });
            if (((*this).Power) < (0)) {
                (*this).Drain = -(*this).Power;
                (*this).Power = 0;
            }
            return (true);
        }
        return (false);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (unsafe { Coord_Whole_11(coord) });
    }
}
impl BuildingTypeClass {
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_33))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_18)).IsNamed != 0))
            || (((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) }) as i32)
                < (StructType_STRUCT_V01 as i32)))
            || (((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) }) as i32)
                > (StructType_STRUCT_V37 as i32))
        {
            return (unsafe { TechnoTypeClass::Full_Name((this).cast_const()) });
        }
        return (305);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl BuildingClass {
    pub unsafe fn construct(this: *mut Self, mut type_: StructType, mut house: HousesType) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).House).write(house);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BData_Record_27))
            .Constructed
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BData_Record_27)).ConstructType =
            (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BData_Record_27)).ConstructHouse =
            (house as i32);
    }
}
pub static mut CNC_BData_Record_27: std::cell::LazyCell<CNC_BDataRecord> =
    std::cell::LazyCell::new(|| unsafe {
        CNC_BDataRecord {
            Constructed: 0,
            ConstructType: 0,
            ConstructHouse: 0,
            UnlimboCalls: 0,
            UnlimboCoord: 0_u32,
            UnlimboDir: 0,
            IncomingCalls: 0,
            RetrieveCalls: 0,
        }
    });
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BData_Record_27))
            .RetrieveCalls
            .postfix_inc();
        let mut hash: u32 = 2166136261_u32;
        'loop_: while (!(filename).is_null()) && ((*filename) != 0) {
            hash ^= (((*filename.postfix_inc()) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
        }
        return ((((hash) | (1_u32)) as usize) as *const ::libc::c_void);
    }
}
pub unsafe fn Get_Build_Frame_Count_160(mut shape: *const ::libc::c_void) -> i32 {
    return (5);
}
pub unsafe fn stricmp_161(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_167((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_167((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_167((((*a) as u8) as i32)) })
        - (unsafe { tolower_167((((*b) as u8) as i32)) }));
}
pub static mut Theaters_15: std::cell::LazyCell<[TheaterDataType; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERAT\0\0"),
                Suffix: std::mem::transmute(*b"TEM\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"SNOW\0\0\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"SNOW\0\0\0\0\0\0"),
                Suffix: std::mem::transmute(*b"SNO\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"INTERIOR\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"INTERIOR\0\0"),
                Suffix: std::mem::transmute(*b"INT\0"),
            },
        ]
    });
pub static mut LastTheater_16: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut IsTheaterShape_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Map_33: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Rule_18: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RulesClass = <RulesClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Stub_20: std::cell::LazyCell<WeaponTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        WeaponTypeClass {
            ID: WeaponType_WEAPON_NONE,
            Attack: 0,
            WarheadPtr: std::ptr::null_mut(),
        }
    });
impl WeaponTypeClass {
    pub unsafe fn As_Pointer(mut type_: WeaponType) -> *mut WeaponTypeClass {
        return if ((type_ as i32) == (WeaponType_WEAPON_NONE as i32)) {
            std::ptr::null_mut()
        } else {
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_20))
                as *mut WeaponTypeClass)
        };
    }
}
pub static mut CNC_SmudgeList_21: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
pub static mut Stub_22: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe { <SmudgeTypeClass>::default() });
impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut type_: SmudgeType) -> *const SmudgeTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_22));
    }
}
pub static mut Stub_23: std::cell::LazyCell<AircraftTypeClass> =
    std::cell::LazyCell::new(|| unsafe { AircraftTypeClass { Cost: 2000 } });
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_23));
    }
}
pub static mut Stub_24: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe { UnitTypeClass { Cost: 1400 } });
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_24));
    }
}
pub static mut CNC_DefaultHouseType_25: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        HouseTypeClass {
            House: HousesType_HOUSE_NEUTRAL,
        }
    });
pub static mut CNC_DefaultHouse_26: std::cell::LazyCell<HouseClass> =
    std::cell::LazyCell::new(|| unsafe {
        HouseClass {
            Class: (&raw mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut CNC_DefaultHouseType_25,
            )) as *mut HouseTypeClass),
        }
    });
pub static mut CNC_Occupier_29: std::cell::LazyCell<FootClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: FootClass = <FootClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Map_28: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl CellClass {
    pub unsafe fn Cell_Techno(this: *const Self) -> *mut TechnoClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Occupier_29))
            as *mut FootClass);
    }
}
impl CellClass {
    pub unsafe fn Incoming(this: *const Self, mut _a0: *mut TechnoClass, mut _a1: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BData_Record_27))
            .IncomingCalls
            .postfix_inc();
    }
}
impl BuildingClass {}
impl BuildingClass {
    pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut dir: DirType) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BData_Record_27))
            .UnlimboCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BData_Record_27)).UnlimboCoord = coord;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BData_Record_27)).UnlimboDir =
            (dir as i32);
        return (true);
    }
}
pub static mut BuildingTypes_32: std::cell::LazyCell<TFixedIHeapClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass = <TFixedIHeapClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct Rect;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_3);
    std::cell::LazyCell::force(&*&raw const ExitPyle_37);
    std::cell::LazyCell::force(&*&raw const ExitSub_38);
    std::cell::LazyCell::force(&*&raw const ExitWeap_39);
    std::cell::LazyCell::force(&*&raw const ComList_40);
    std::cell::LazyCell::force(&*&raw const List000111111_41);
    std::cell::LazyCell::force(&*&raw const List0010_42);
    std::cell::LazyCell::force(&*&raw const List0011_43);
    std::cell::LazyCell::force(&*&raw const List010111100_44);
    std::cell::LazyCell::force(&*&raw const List0111_45);
    std::cell::LazyCell::force(&*&raw const List1000_46);
    std::cell::LazyCell::force(&*&raw const List101000011_47);
    std::cell::LazyCell::force(&*&raw const List1100_48);
    std::cell::LazyCell::force(&*&raw const List1101_49);
    std::cell::LazyCell::force(&*&raw const List11_50);
    std::cell::LazyCell::force(&*&raw const List12_51);
    std::cell::LazyCell::force(&*&raw const List1_52);
    std::cell::LazyCell::force(&*&raw const List21_53);
    std::cell::LazyCell::force(&*&raw const List22_54);
    std::cell::LazyCell::force(&*&raw const List22_0011_55);
    std::cell::LazyCell::force(&*&raw const List22_1100_56);
    std::cell::LazyCell::force(&*&raw const List2_57);
    std::cell::LazyCell::force(&*&raw const List32_58);
    std::cell::LazyCell::force(&*&raw const ListFix_59);
    std::cell::LazyCell::force(&*&raw const ListWeap_60);
    std::cell::LazyCell::force(&*&raw const ListWestwood_61);
    std::cell::LazyCell::force(&*&raw const OListSAM_62);
    std::cell::LazyCell::force(&*&raw const ListSPen_63);
    std::cell::LazyCell::force(&*&raw const OListSPen_64);
    std::cell::LazyCell::force(&*&raw const OListWestwood_65);
    std::cell::LazyCell::force(&*&raw const StoreList_66);
    std::cell::LazyCell::force(&*&raw const ListFactory_67);
    std::cell::LazyCell::force(&*&raw const OListFix_68);
    std::cell::LazyCell::force(&*&raw const OListWeap_69);
    std::cell::LazyCell::force(&*&raw const OComList_70);
    std::cell::LazyCell::force(&*&raw const OList12_71);
    std::cell::LazyCell::force(&*&raw const OListTmpl_72);
    std::cell::LazyCell::force(&*&raw const ClassBarrel_73);
    std::cell::LazyCell::force(&*&raw const ClassBarrel3_74);
    std::cell::LazyCell::force(&*&raw const ClassAVMine_75);
    std::cell::LazyCell::force(&*&raw const ClassAPMine_76);
    std::cell::LazyCell::force(&*&raw const ClassIronCurtain_77);
    std::cell::LazyCell::force(&*&raw const ClassForwardCom_78);
    std::cell::LazyCell::force(&*&raw const ClassAdvancedTech_79);
    std::cell::LazyCell::force(&*&raw const ClassChronosphere_80);
    std::cell::LazyCell::force(&*&raw const ClassWeapon_81);
    std::cell::LazyCell::force(&*&raw const ClassShipYard_82);
    std::cell::LazyCell::force(&*&raw const ClassSubPen_83);
    std::cell::LazyCell::force(&*&raw const ClassPillbox_84);
    std::cell::LazyCell::force(&*&raw const ClassCamoPillbox_85);
    std::cell::LazyCell::force(&*&raw const ClassTesla_86);
    std::cell::LazyCell::force(&*&raw const ClassTurret_87);
    std::cell::LazyCell::force(&*&raw const ClassAAGun_88);
    std::cell::LazyCell::force(&*&raw const ClassFlameTurret_89);
    std::cell::LazyCell::force(&*&raw const ClassConst_90);
    std::cell::LazyCell::force(&*&raw const ClassFakeConst_91);
    std::cell::LazyCell::force(&*&raw const ClassFakeWeapon_92);
    std::cell::LazyCell::force(&*&raw const ClassRefinery_93);
    std::cell::LazyCell::force(&*&raw const ClassStorage_94);
    std::cell::LazyCell::force(&*&raw const ClassHelipad_95);
    std::cell::LazyCell::force(&*&raw const ClassCommand_96);
    std::cell::LazyCell::force(&*&raw const ClassGapGenerator_97);
    std::cell::LazyCell::force(&*&raw const ClassSAM_98);
    std::cell::LazyCell::force(&*&raw const ClassMissileSilo_99);
    std::cell::LazyCell::force(&*&raw const ClassAirStrip_100);
    std::cell::LazyCell::force(&*&raw const ClassPower_101);
    std::cell::LazyCell::force(&*&raw const ClassAdvancedPower_102);
    std::cell::LazyCell::force(&*&raw const ClassSovietTech_103);
    std::cell::LazyCell::force(&*&raw const ClassHospital_104);
    std::cell::LazyCell::force(&*&raw const ClassBioLab_105);
    std::cell::LazyCell::force(&*&raw const ClassBarracks_106);
    std::cell::LazyCell::force(&*&raw const ClassTent_107);
    std::cell::LazyCell::force(&*&raw const ClassKennel_108);
    std::cell::LazyCell::force(&*&raw const ClassFakeShipYard_109);
    std::cell::LazyCell::force(&*&raw const ClassFakeSubPen_110);
    std::cell::LazyCell::force(&*&raw const ClassFakeCommand_111);
    std::cell::LazyCell::force(&*&raw const ClassRepair_112);
    std::cell::LazyCell::force(&*&raw const ClassV01_113);
    std::cell::LazyCell::force(&*&raw const ClassV02_114);
    std::cell::LazyCell::force(&*&raw const ClassV03_115);
    std::cell::LazyCell::force(&*&raw const ClassV04_116);
    std::cell::LazyCell::force(&*&raw const ClassV05_117);
    std::cell::LazyCell::force(&*&raw const ClassV06_118);
    std::cell::LazyCell::force(&*&raw const ClassV07_119);
    std::cell::LazyCell::force(&*&raw const ClassV08_120);
    std::cell::LazyCell::force(&*&raw const ClassV09_121);
    std::cell::LazyCell::force(&*&raw const ClassV10_122);
    std::cell::LazyCell::force(&*&raw const ClassV11_123);
    std::cell::LazyCell::force(&*&raw const ClassV12_124);
    std::cell::LazyCell::force(&*&raw const ClassV13_125);
    std::cell::LazyCell::force(&*&raw const ClassV14_126);
    std::cell::LazyCell::force(&*&raw const ClassV15_127);
    std::cell::LazyCell::force(&*&raw const ClassV16_128);
    std::cell::LazyCell::force(&*&raw const ClassV17_129);
    std::cell::LazyCell::force(&*&raw const ClassV18_130);
    std::cell::LazyCell::force(&*&raw const ClassV19_131);
    std::cell::LazyCell::force(&*&raw const ClassV20_132);
    std::cell::LazyCell::force(&*&raw const ClassV21_133);
    std::cell::LazyCell::force(&*&raw const ClassV22_134);
    std::cell::LazyCell::force(&*&raw const ClassV23_135);
    std::cell::LazyCell::force(&*&raw const ClassV24_136);
    std::cell::LazyCell::force(&*&raw const ClassV25_137);
    std::cell::LazyCell::force(&*&raw const ClassV26_138);
    std::cell::LazyCell::force(&*&raw const ClassV27_139);
    std::cell::LazyCell::force(&*&raw const ClassV28_140);
    std::cell::LazyCell::force(&*&raw const ClassV29_141);
    std::cell::LazyCell::force(&*&raw const ClassV30_142);
    std::cell::LazyCell::force(&*&raw const ClassV31_143);
    std::cell::LazyCell::force(&*&raw const ClassV32_144);
    std::cell::LazyCell::force(&*&raw const ClassV33_145);
    std::cell::LazyCell::force(&*&raw const ClassV34_146);
    std::cell::LazyCell::force(&*&raw const ClassV35_147);
    std::cell::LazyCell::force(&*&raw const ClassV36_148);
    std::cell::LazyCell::force(&*&raw const ClassV37_149);
    std::cell::LazyCell::force(&*&raw const ClassMission_150);
    std::cell::LazyCell::force(&*&raw const Sandbag_151);
    std::cell::LazyCell::force(&*&raw const Cyclone_152);
    std::cell::LazyCell::force(&*&raw const Brick_153);
    std::cell::LazyCell::force(&*&raw const Barbwire_154);
    std::cell::LazyCell::force(&*&raw const Wood_155);
    std::cell::LazyCell::force(&*&raw const Fence_156);
    std::cell::LazyCell::force(&*&raw const WarFactoryOverlay_36);
    std::cell::LazyCell::force(&*&raw const LightningShapes_34);
    std::cell::LazyCell::force(&*&raw const CNC_BData_Record_27);
    std::cell::LazyCell::force(&*&raw const Theaters_15);
    std::cell::LazyCell::force(&*&raw const LastTheater_16);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_17);
    std::cell::LazyCell::force(&*&raw const Debug_Map_33);
    std::cell::LazyCell::force(&*&raw const Rule_18);
    std::cell::LazyCell::force(&*&raw const Stub_20);
    std::cell::LazyCell::force(&*&raw const CNC_SmudgeList_21);
    std::cell::LazyCell::force(&*&raw const Stub_22);
    std::cell::LazyCell::force(&*&raw const Stub_23);
    std::cell::LazyCell::force(&*&raw const Stub_24);
    std::cell::LazyCell::force(&*&raw const CNC_DefaultHouseType_25);
    std::cell::LazyCell::force(&*&raw const CNC_DefaultHouse_26);
    std::cell::LazyCell::force(&*&raw const CNC_Occupier_29);
    std::cell::LazyCell::force(&*&raw const Map_28);
    std::cell::LazyCell::force(&*&raw const BuildingTypes_32);
}
