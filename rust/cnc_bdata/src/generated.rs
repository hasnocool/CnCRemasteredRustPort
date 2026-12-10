use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_0 {
    pub Lepton: u8,
    pub Cell: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct anon_1 {
    pub X: LEPTON_COMPOSITE,
    pub Y: LEPTON_COMPOSITE,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct anon_2 {
    pub X: u32,
    pub Y: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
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
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type StructType = c_char;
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
pub type BStateType = c_char;
pub const BStateType_BSTATE_NONE: BStateType = -1;
pub const BStateType_BSTATE_CONSTRUCTION: BStateType = 0;
pub const BStateType_BSTATE_IDLE: BStateType = 1;
pub const BStateType_BSTATE_ACTIVE: BStateType = 2;
pub const BStateType_BSTATE_FULL: BStateType = 3;
pub const BStateType_BSTATE_AUX1: BStateType = 4;
pub const BStateType_BSTATE_AUX2: BStateType = 5;
pub const BStateType_BSTATE_COUNT: BStateType = 6;
pub type BSizeType = c_char;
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
pub type FacingType = c_char;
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
pub type SpeedType = c_char;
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
pub type HousesType = c_char;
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
pub type WeaponType = c_char;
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
pub type AircraftType = c_char;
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
pub type UnitType = c_char;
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
pub type SmudgeType = c_char;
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_3_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_3_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_3_SyncCell<T> {}

unsafe fn __static_init_PRECISION_3() -> PRECISION_3_SyncCell<u32> {
    PRECISION_3_SyncCell(unsafe {  (((1) << (16)) as u32) 
    })
}

/// The static, initialised exactly once.
pub static PRECISION_3: std::sync::OnceLock<PRECISION_3_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_3_get() -> &'static u32 {
    &PRECISION_3.get_or_init(|| unsafe { __static_init_PRECISION_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_3_get_mut() -> &'static mut u32 {
    let cell = PRECISION_3.get_or_init(|| unsafe { __static_init_PRECISION_3() });
    &mut (*(cell as *const PRECISION_3_SyncCell<u32> as *mut PRECISION_3_SyncCell<u32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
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
                ((*PRECISION_3_get_mut()) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn operator_mul(this: *const Self, mut rvalue: i32) -> i32 {
        let mut raw_: u32 = ((*this).Raw).wrapping_mul((rvalue as u32));
        return ((((raw_ as u64).wrapping_add(
            (((*PRECISION_3_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_3_get_mut()) as u64)))
            as i32);
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();
                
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
    mut path: *mut c_char,
    mut _a1: *const c_char,
    mut _a2: *const c_char,
    mut name: *const c_char,
    mut ext: *const c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as c_char);
    (unsafe { cnc_strncat(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(cnc_strlen((path).cast_const()))).wrapping_sub(1_usize);
            cnc_strncat(___dest, ext, ___n)
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RulesClass {
    pub BuildupTime: fixed,
    pub IsSeparate: u32,
    pub IsNamed: u32,
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn CNC_Hash_19(mut a: *const c_char, mut b: *const c_char) -> u32 {
    let mut hash: u32 = 2166136261_u32;
    'loop_: while (!(a).is_null()) && ((*a) != 0) {
        hash ^= (((*a.postfix_inc()) as u8) as u32);
        hash = (hash).wrapping_mul((16777619_u32 as u32));
    }
    hash ^= (((':' as c_char) as u8) as u32);
    hash = (hash).wrapping_mul((16777619_u32 as u32));
    'loop_: while (!(b).is_null()) && ((*b) != 0) {
        hash ^= (((*b.postfix_inc()) as u8) as u32);
        hash = (hash).wrapping_mul((16777619_u32 as u32));
    }
    return (hash);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCINIClass {}
impl CCINIClass {
    pub unsafe fn Is_Present(this: *const Self, mut section: *const c_char) -> bool {
        return !((section).is_null());
    }
    pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut _a2: bool,
    ) -> bool {
        return (((unsafe { CNC_Hash_19(section, entry) }) & (1_u32)) != (0_u32));
    }
    pub unsafe fn Get_Int(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut _a2: i32,
    ) -> i32 {
        return (((unsafe { CNC_Hash_19(section, entry) }).wrapping_rem((1000_u32 as u32))) as i32);
    }
    pub unsafe fn Get_Lepton(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut _a2: u16,
    ) -> u16 {
        return (((unsafe { CNC_Hash_19(section, entry) }).wrapping_rem((1000_u32 as u32))) as u16);
    }
    pub unsafe fn Get_ArmorType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut _a2: ArmorType,
    ) -> ArmorType {
        return (((unsafe { CNC_Hash_19(section, entry) })
            .wrapping_rem((ArmorType_ARMOR_COUNT as u32))) as ArmorType);
    }
    pub unsafe fn Get_WeaponType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: WeaponType,
    ) -> WeaponType {
        return defvalue;
    }
    pub unsafe fn Get_Buildings(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut _a2: i64,
    ) -> i64 {
        return (((unsafe { CNC_Hash_19(section, entry) }) & (65535_u32)) as i64);
    }
    pub unsafe fn Get_Owners(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut _a2: i64,
    ) -> i64 {
        return (((unsafe { CNC_Hash_19(section, entry) }) & (65535_u32)) as i64);
    }
    pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut _a2: *const c_char,
        mut buffer: *mut c_char,
        mut size: i32,
    ) -> *const c_char {
        let mut hash: u32 = (unsafe { CNC_Hash_19(section, entry) });
        if ((size) > (0)) {
            (*buffer.offset((0) as isize)) = ('I' as c_char);
            if ((size) > (1)) {
                (*buffer.offset((1) as isize)) = ('M' as c_char);
            }
            if ((size) > (2)) {
                (*buffer.offset((2) as isize)) = ('G' as c_char);
            }
            if ((size) > (3)) {
                (*buffer.offset((3) as isize)) = (((('A' as c_char) as u32)
                    .wrapping_add(((hash).wrapping_rem((26_u32 as u32)))))
                    as c_char);
            }
            (*buffer.offset((if ((size) > (4)) { 4 } else { ((size) - (1)) }) as isize)) =
                ('\0' as c_char);
        }
        return (buffer).cast_const();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WarheadTypeClass {
    pub IsWallDestroyer: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WeaponTypeClass {
    pub ID: WeaponType,
    pub Attack: i32,
    pub WarheadPtr: *mut WarheadTypeClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeTypeClass {}
impl SmudgeTypeClass {
pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        return (*CNC_SmudgeList_21_get_mut()).as_ptr();
    }
pub unsafe fn As_Reference(mut type_: SmudgeType) -> *const SmudgeTypeClass {
        return &(*Stub_22_get_mut());
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {
    pub Cost: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {
    pub Cost: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
}
impl HouseClass {
    pub unsafe fn Is_Ally(this: *const Self, mut house: *mut HouseClass) -> bool {
        return true;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoClass {
    pub House: *mut HouseClass,
}
impl TechnoClass {
    pub unsafe fn Is_Foot(this: *const Self) -> bool {
        return true;
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FootClass {
    // `TechnoClass`'s base field.
    pub House: *mut HouseClass,
    pub NavCom: i32,
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
pub struct CellClass {
    pub Techno: *mut TechnoClass,
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {
    pub Type: StructType,
    pub House: HousesType,
}
pub type anon_31 = u32;
pub const anon_31_BUILDING_HEAP_CAPACITY: anon_31 = 128;
pub const anon_31_BUILDING_HEAP_SLOT: anon_31 = 1024;
#[repr(C)]
#[derive(Copy, Clone)]
pub union BuildingHeapStorage {
    pub Bytes: [u8; 131072],
    pub Alignment: *mut c_void,
}
impl Default for BuildingHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
                                        'loop__2: while ((shift) < ((*this).ActiveCount)) {
                                            'for_body_2: {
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
impl Default for TFixedIHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const c_char,
    ) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(name);
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(0_i32);
    }
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return ((*this).FullName);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    // `TYPE.H:50-110`, the flattened `AbstractTypeClass` prefix.
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub GraphicName: [c_char; 256],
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
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).GraphicName).write([(0 as c_char); 256]);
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
        mut name: *const c_char,
    ) {
        AbstractTypeClass::construct_2(this.cast(), rtti, id, fullname, name);

        (&raw mut (*this).GraphicName).write([(0 as c_char); 256]);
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
    pub unsafe fn Graphic_Name(this: *const Self) -> *const c_char {
        if (((*this).GraphicName[(0) as usize] as i32) != (('\0' as c_char) as i32)) {
            return ((*this).GraphicName).as_ptr();
        }
        return (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    // `TYPE.H:50-314`, the flattened base prefix.
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub GraphicName: [c_char; 256],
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
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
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
    pub Prerequisite: i64,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i64,
    pub CameoData: *const c_void,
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
impl Default for TechnoTypeClass {
    fn default() -> Self { unsafe { std::mem::zeroed() } }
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
        (&raw mut (*this).Prerequisite).write(0_i64);
        (&raw mut (*this).Risk).write(0_i32);
        (&raw mut (*this).Reward).write(0_i32);
        (&raw mut (*this).MaxSpeed).write(0_u8);
        (&raw mut (*this).Speed).write((0 as c_char));
        (&raw mut (*this).MaxAmmo).write(0_i32);
        (&raw mut (*this).Ownable).write(0_i64);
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
        mut ininame: *const c_char,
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
        ObjectTypeClass::construct_2(
            this.cast(),
            rtti,
            id,
            true,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            is_footprint,
            name,
            ininame,
        );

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
        (&raw mut (*this).Prerequisite).write(0_i64);
        (&raw mut (*this).Risk).write(0);
        (&raw mut (*this).Reward).write(0);
        (&raw mut (*this).MaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).Speed).write(speed);
        (&raw mut (*this).MaxAmmo).write(-1_i32);
        (&raw mut (*this).Ownable).write(0_i64);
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
        return (unsafe { AbstractTypeClass::Full_Name(this as *const AbstractTypeClass) });
    }
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present(
                &raw const (*ini),
                (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) }),
            )
        }) {
            (*this).IsDoubleOwned = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsDoubleOwned != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"DoubleOwned".as_ptr(), _arg2)
            }) as u32);
            (*this).ThreatRange = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: u16 = (*this).ThreatRange;
                CCINIClass::Get_Lepton(&raw const (*ini), _section, c"GuardRange".as_ptr(), _arg2)
            });
            (*this).IsExploding = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsExploding != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Explodes".as_ptr(), _arg2)
            }) as u32);
            (*this).PrimaryWeapon = (unsafe {
                WeaponTypeClass::As_Pointer(
                    (unsafe {
                        let _section: *const c_char =
                            (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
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
                        let _section: *const c_char =
                            (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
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
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsCloakable != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Cloakable".as_ptr(), _arg2)
            }) as u32);
            (*this).IsCrushable = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsCrushable != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Crushable".as_ptr(), _arg2)
            }) as u32);
            (*this).IsScanner = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsScanner != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Sensors".as_ptr(), _arg2)
            }) as u32);
            (*this).Armor = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: ArmorType = (*this).Armor;
                CCINIClass::Get_ArmorType(&raw const (*ini), _section, c"Armor".as_ptr(), _arg2)
            });
            (*this).Prerequisite = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: i64 = (*this).Prerequisite;
                CCINIClass::Get_Buildings(
                    &raw const (*ini),
                    _section,
                    c"Prerequisite".as_ptr(),
                    _arg2,
                )
            });
            (*this).MaxStrength = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: i32 = ((*this).MaxStrength as i32);
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Strength".as_ptr(), _arg2)
            }) as u16);
            (*this).SightRange = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: i32 = (*this).SightRange;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Sight".as_ptr(), _arg2)
            });
            (*this).Level = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: i32 = ((*this).Level as i32);
                CCINIClass::Get_Int(&raw const (*ini), _section, c"TechLevel".as_ptr(), _arg2)
            }) as u32);
            {
                let mut __tmp_0: fixed = std::mem::zeroed();
                (*this).MaxSpeed = ((unsafe {
                    _Scale_To_256_6(
                        (unsafe {
                            let _section: *const c_char =
                                (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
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
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: i32 = (*this).Cost;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Cost".as_ptr(), _arg2)
            });
            (*this).MaxAmmo = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: i32 = (*this).MaxAmmo;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Ammo".as_ptr(), _arg2)
            });
            (*this).Risk = {
                (*this).Reward = {
                    (*this).Points = (unsafe {
                        let _section: *const c_char =
                            (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                        let _arg2: i32 = (*this).Points;
                        CCINIClass::Get_Int(&raw const (*ini), _section, c"Points".as_ptr(), _arg2)
                    });
                    (*this).Points
                };
                (*this).Reward
            };
            (*this).Ownable = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: i64 = (*this).Ownable;
                CCINIClass::Get_Owners(&raw const (*ini), _section, c"Owner".as_ptr(), _arg2)
            });
            (*this).IsCrew = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsCrew != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Crewed".as_ptr(), _arg2)
            }) as u32);
            (*this).IsRepairable = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsRepairable != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Repairable".as_ptr(), _arg2)
            }) as u32);
            (*this).IsInvisible = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsInvisible != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Invisible".as_ptr(), _arg2)
            }) as u32);
            (*this).IsSelfHealing = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsSelfHealing != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"SelfHealing".as_ptr(), _arg2)
            }) as u32);
            (*this).ROT = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: i32 = (*this).ROT;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"ROT".as_ptr(), _arg2)
            });
            (*this).MaxPassengers = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: i32 = (*this).MaxPassengers;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Passengers".as_ptr(), _arg2)
            });
            (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: *const c_char = ((*this).GraphicName.as_mut_ptr()).cast_const();
                let _buffer: *mut c_char = (*this).GraphicName.as_mut_ptr();
                let _size: i32 = (::std::mem::size_of::<[c_char; 256]>() as i32);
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
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass_AnimControlType {
    pub Start: i32,
    pub Count: i32,
    pub Rate: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    // `TYPE.H:50-592`, the flattened base prefix.
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub GraphicName: [c_char; 256],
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
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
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
    pub Prerequisite: i64,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i64,
    pub CameoData: *const c_void,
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
    pub BuildupData: *const c_void,
}
impl Default for BuildingTypeClass {
    fn default() -> Self { unsafe { std::mem::zeroed() } }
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
        (&raw mut (*this).FoundationFace).write((0 as c_char));
        (&raw mut (*this).Adjacent).write(0_i32);
        (&raw mut (*this).ToBuild).write(0_u8);
        (&raw mut (*this).ExitCoordinate).write(0_u32);
        (&raw mut (*this).ExitList).write(std::ptr::null());
        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).StartFace).write(0_u8);
        (&raw mut (*this).Capacity).write(0_i32);
        (&raw mut (*this).Power).write(0_i32);
        (&raw mut (*this).Drain).write(0_i32);
        (&raw mut (*this).Size).write((0 as c_char));
        (&raw mut (*this).Anims).write([<BuildingTypeClass_AnimControlType>::default(); 6]);
        (&raw mut (*this).OccupyList).write(std::ptr::null());
        (&raw mut (*this).OverlapList).write(std::ptr::null());
        (&raw mut (*this).BuildupData).write(std::ptr::null());
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: StructType,
        mut name: i32,
        mut ininame: *const c_char,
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
        TechnoTypeClass::construct_2(
            this.cast(),
            RTTIType_RTTI_BUILDINGTYPE,
            type_ as i32,
            name,
            ininame,
            remap,
            verticaloffset,
            primaryoffset,
            primarylateral,
            primaryoffset,
            primarylateral,
            is_nominal,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            false,
            is_theater,
            is_turret_equipped,
            is_remappable,
            true,
            if is_turret_equipped { 32 } else { 1 },
            SpeedType_SPEED_NONE,
            0,
        );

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
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn Get_Buildup_Data(this: *const Self) -> *const c_void {
        return ((*this).BuildupData);
    }
pub unsafe fn Is_Factory(this: *const Self) -> bool {
        return (((*this).ToBuild as i32) != (RTTIType_RTTI_NONE as i32));
    }
pub unsafe fn operator_new_4(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*BuildingTypes_32_get_mut()),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*BuildingTypes_32_get_mut()),
                (ptr as *mut BuildingTypeClass),
            )
        });
    }
pub unsafe fn Init_Heap() {
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassAdvancedTech_79_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassIronCurtain_77_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassWeapon_81_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassChronosphere_80_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassPillbox_84_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassCamoPillbox_85_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassCommand_96_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassGapGenerator_97_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassTurret_87_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassAAGun_88_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassFlameTurret_89_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassConst_90_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassRefinery_93_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassStorage_94_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassHelipad_95_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassSAM_98_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassAirStrip_100_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassPower_101_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassAdvancedPower_102_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassSovietTech_103_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassHospital_104_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassBarracks_106_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassTent_107_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassKennel_108_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassRepair_112_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassBioLab_105_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassMission_150_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassShipYard_82_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassSubPen_83_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassMissileSilo_99_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassForwardCom_78_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassTesla_86_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassFakeWeapon_92_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassFakeConst_91_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassFakeShipYard_109_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassFakeSubPen_110_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassFakeCommand_111_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *Sandbag_151_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *Cyclone_152_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *Brick_153_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *Barbwire_154_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *Wood_155_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *Fence_156_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassAVMine_75_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassAPMine_76_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV01_113_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV02_114_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV03_115_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV04_116_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV05_117_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV06_118_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV07_119_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV08_120_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV09_121_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV10_122_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV11_123_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV12_124_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV13_125_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV14_126_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV15_127_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV16_128_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV17_129_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV18_130_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV19_131_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV20_132_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV21_133_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV22_134_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV23_135_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV24_136_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV25_137_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV26_138_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV27_139_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV28_140_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV29_141_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV30_142_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV31_143_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV32_144_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV33_145_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV34_146_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV35_147_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV36_148_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassV37_149_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassBarrel_73_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*BuildingTypes_32_get_mut())) as *mut BuildingTypeClass;
            if !__p.is_null() {
                *__p = *ClassBarrel3_74_get_mut();
            }
        }
    }
pub unsafe fn One_Time() {
        {
            let mut sindex: i32 = (StructType_STRUCT_FIRST as i32);
            'loop_: while ((sindex) < (StructType_STRUCT_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                    let building: *const BuildingTypeClass =
                        (unsafe { BuildingTypeClass::As_Reference(((sindex) as StructType)) });
                    if (((*building).Level) != (-1_i32 as u32)) {
                        (unsafe {
                            cnc_sprintf(
                                buffer.as_mut_ptr(),
                                c"%sICON".as_ptr(),
                                Box::new([CrtArg::Str((unsafe { ObjectTypeClass::Graphic_Name(&raw const (*building) as *const ObjectTypeClass) }) as *const c_char)]),
                            )
                        });
                        if ((*building).IsFake != 0) {
                            buffer[(3) as usize] = ('F' as c_char);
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
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"%sMAKE".as_ptr(),
                            Box::new([CrtArg::Str((unsafe { ObjectTypeClass::Graphic_Name(&raw const (*building) as *const ObjectTypeClass) }) as *const c_char)]),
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
                    let mut dataptr: *const c_void = std::ptr::null();
                    dataptr = (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    (*(&raw const (*building).BuildupData).cast_mut()) = dataptr;
                    if !((dataptr).is_null()) {
                        let mut timedelay: i32 = 1;
                        let mut count: i32 = (unsafe { Get_Build_Frame_Count_160(dataptr) });
                        if ((count) > (0)) {
                            timedelay = ((unsafe {
                                fixed::operator_mul(
                                    &raw const (*Rule_18_get_mut())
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
                            (unsafe { ObjectTypeClass::Graphic_Name(&raw const (*building) as *const ObjectTypeClass) }),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*(&raw const (*building).ImageData).cast_mut()) =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                }
                sindex.postfix_inc();
            }
        }
        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
        (unsafe {
            _makepath_13(
                fullname.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                c"WEAP2".as_ptr(),
                c".SHP".as_ptr(),
            )
        });
        (*WarFactoryOverlay_36_get_mut()) =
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
        (*LightningShapes_34_get_mut()) =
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
                            (*_anims_158_get_mut())
                                [(index) as usize]
                                .Stage;
                        let _start: i32 =
                            (*_anims_158_get_mut())
                                [(index) as usize]
                                .Start;
                        let _count: i32 =
                            (*_anims_158_get_mut())
                                [(index) as usize]
                                .Length;
                        let _rate: i32 =
                            (*_anims_158_get_mut())
                                [(index) as usize]
                                .Rate;
                        BuildingTypeClass::Init_Anim(
                            &raw const (*(unsafe {
                                BuildingTypeClass::As_Reference(
                                    (*_anims_158_get_mut())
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
pub unsafe fn From_Name(mut name: *const c_char) -> StructType {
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
pub unsafe fn Create_And_Place(
        this: *const Self,
        mut cell: i16,
        mut house: HousesType,
    ) -> bool {
        let mut ptr: *mut BuildingClass = std::ptr::null_mut();
        ptr = {
            let __p: *mut BuildingClass = Box::leak(Box::new(std::mem::zeroed()));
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
pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        let mut htype: HousesType = HousesType_HOUSE_NEUTRAL;
        if !((house).is_null()) {
            htype = (*(*house).Class).House;
        }
        return ({
            let __p: *mut BuildingClass = Box::leak(Box::new(std::mem::zeroed()));
            BuildingClass::construct(__p, (*this).Type, htype);
            __p as *mut ObjectClass
        });
    }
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
pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*LastTheater_16_get_mut()) as i32))
        {
            let mut fullname: [c_char; 512] = [(0 as c_char); 512];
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
                                        ObjectTypeClass::Graphic_Name(&raw const (*classptr) as *const ObjectTypeClass)
                                    }),
                                    (*Theaters_15_get_mut())
                                        [(theater) as usize]
                                        .Suffix
                                        .as_ptr(),
                                )
                            });
                            (*(&raw const (*classptr).ImageData).cast_mut()) =
                                (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                            (unsafe {
                                cnc_sprintf(
                                    fullname.as_mut_ptr(),
                                    c"%sMAKE.%s".as_ptr(),
                                    Box::new([
                                        CrtArg::Str((unsafe { ObjectTypeClass::Graphic_Name(&raw const (*classptr) as *const ObjectTypeClass) }) as *const c_char),
                                        CrtArg::Str(((*Theaters_15_get_mut())[(theater) as usize].Suffix.as_ptr()) as *const c_char),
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
pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = ((unsafe { BuildingTypeClass::Width(this) }) * (24));
        (*width) -= ((*width) / (5));
        (*height) = ((unsafe { BuildingTypeClass::Height(this, false) }) * (24));
        (*height) -= ((*height) / (5));
    }
pub unsafe fn As_Reference(mut type_: StructType) -> *mut BuildingTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*BuildingTypes_32_get_mut()),
                (type_ as i32),
            )
        }));
    }
pub unsafe fn Occupy_List(this: *const Self, mut placement: bool) -> *const i16 {
        let mut bib: SmudgeType = SmudgeType_SMUDGE_NONE;
        let mut cell: i16 = 0_i16;
        if (placement) && (unsafe { BuildingTypeClass::Bib_And_Offset(this, &mut bib, &mut cell) })
        {
            let smudge: *const SmudgeTypeClass = (unsafe { SmudgeTypeClass::As_Reference(bib) });
            let mut dest: *mut i16 =
                (&mut (*_list_162_get_mut())[(0) as usize]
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
            return (&mut (*_list_162_get_mut())[(0) as usize]
                as *mut i16)
                .cast_const();
        }
        if !(((*this).OccupyList).is_null()) {
            return ((*this).OccupyList);
        };
        return (&(*_templap_163_get_mut())[(0) as usize]
            as *const i16);
    }
pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        if !(((*this).OverlapList).is_null()) {
            return ((*this).OverlapList);
        };
        return (&(*_templap_164_get_mut())[(0) as usize]
            as *const i16);
    }
pub unsafe fn Width(this: *const Self) -> i32 {
        return ((*width_165_get_mut())
            [((*this).Size) as usize]);
    }
pub unsafe fn Height(this: *const Self, mut bib: bool) -> i32 {
        return (((*height_166_get_mut())
            [((*this).Size) as usize])
            + (if ((bib) && ((*this).IsBibbed != 0)) {
                1
            } else {
                0
            }));
    }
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
                    let mut __tmp_1 =
                        (((unsafe { BuildingTypeClass::Height(this, false) }) - (1)) * (128));
                    (*cell) = (((*cell) as i32) + __tmp_1) as i16
                };
            }
        }
        return (((*bib) as i32) != (SmudgeType_SMUDGE_NONE as i32));
    }
pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        let mut maxpips: i32 = (((unsafe { BuildingTypeClass::Width(this) }) * (24)) / (4));
        return (unsafe { Bound_12((((*this).Capacity) / (100)), 0, maxpips) });
    }
pub unsafe fn Raw_Cost(this: *const Self) -> i32 {
        let mut cost: i32 = (unsafe { TechnoTypeClass::Raw_Cost(this as *const TechnoTypeClass) });
        if (((*this).Type as i32) == (StructType_STRUCT_HELIPAD as i32))
            && (!((*Rule_18_get_mut()).IsSeparate != 0))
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
pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        if ((*Rule_18_get_mut()).IsSeparate != 0)
            && (((*this).Type as i32) == (StructType_STRUCT_HELIPAD as i32))
        {
            return (unsafe { BuildingTypeClass::Raw_Cost(this) });
        }
        return (unsafe { TechnoTypeClass::Cost_Of(this as *const TechnoTypeClass) });
    }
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
                        &raw const (*Map_28_get_mut()),
                        newcell,
                    )
                }) {
                    let mut occupier: *mut TechnoClass = (unsafe {
                        CellClass::Cell_Techno(
                            &raw const (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*Map_28_get_mut()),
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
                                            &raw mut (*Map_28_get_mut()),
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
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe { TechnoTypeClass::Read_INI(this as *mut TechnoTypeClass, ini) }) {
            (*this).Speed = if (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = (((*this).Speed as i32) == (SpeedType_SPEED_FLOAT as i32));
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"WaterBound".as_ptr(), _arg2)
            }) {
                SpeedType_SPEED_FLOAT
            } else {
                SpeedType_SPEED_NONE
            };
            (*this).Capacity = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: i32 = (*this).Capacity;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Storage".as_ptr(), _arg2)
            });
            (*this).Adjacent = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: i32 = (*this).Adjacent;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Adjacent".as_ptr(), _arg2)
            });
            (*this).IsCaptureable = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsCaptureable != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Capturable".as_ptr(), _arg2)
            }) as u32);
            (*this).IsPowered = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsPowered != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Powered".as_ptr(), _arg2)
            }) as u32);
            (*this).IsBibbed = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsBibbed != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Bib".as_ptr(), _arg2)
            }) as u32);
            (*this).IsUnsellable = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsUnsellable != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Unsellable".as_ptr(), _arg2)
            }) as u32);
            (*this).IsBase = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
                let _arg2: bool = ((*this).IsBase != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"BaseNormal".as_ptr(), _arg2)
            }) as u32);
            (*this).Power = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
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
pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (unsafe { Coord_Whole_11(coord) });
    }
pub unsafe fn Full_Name(this: *const Self) -> i32 {
        if (((*Debug_Map_33_get_mut())
            || ((*Rule_18_get_mut()).IsNamed != 0))
            || (((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) }) as i32)
                < (StructType_STRUCT_V01 as i32)))
            || (((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) }) as i32)
                > (StructType_STRUCT_V37 as i32))
        {
            return (unsafe { TechnoTypeClass::Full_Name(this as *const TechnoTypeClass) });
        }
        return (305);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExitPyle_37_SyncCell<T>(T);
impl<T> std::ops::Deref for ExitPyle_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExitPyle_37_SyncCell<T> {}
unsafe impl<T> Send for ExitPyle_37_SyncCell<T> {}

unsafe fn __static_init_ExitPyle_37() -> ExitPyle_37_SyncCell<[i16; 14]> {
    ExitPyle_37_SyncCell(unsafe { 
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

    })
}

/// The static, initialised exactly once.
pub static ExitPyle_37: std::sync::OnceLock<ExitPyle_37_SyncCell<[i16; 14]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExitPyle_37_get() -> &'static [i16; 14] {
    &ExitPyle_37.get_or_init(|| unsafe { __static_init_ExitPyle_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExitPyle_37_get_mut() -> &'static mut [i16; 14] {
    let cell = ExitPyle_37.get_or_init(|| unsafe { __static_init_ExitPyle_37() });
    &mut (*(cell as *const ExitPyle_37_SyncCell<[i16; 14]> as *mut ExitPyle_37_SyncCell<[i16; 14]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExitSub_38_SyncCell<T>(T);
impl<T> std::ops::Deref for ExitSub_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExitSub_38_SyncCell<T> {}
unsafe impl<T> Send for ExitSub_38_SyncCell<T> {}

unsafe fn __static_init_ExitSub_38() -> ExitSub_38_SyncCell<[i16; 5]> {
    ExitSub_38_SyncCell(unsafe { 
    [
        ((((2) * (128)) + (0)) as i16),
        ((((2) * (128)) + (2)) as i16),
        ((((2) * (128)) + (-1_i32)) as i16),
        ((((2) * (128)) + (1)) as i16),
        ((((2) * (128)) + (3)) as i16),
    ]

    })
}

/// The static, initialised exactly once.
pub static ExitSub_38: std::sync::OnceLock<ExitSub_38_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExitSub_38_get() -> &'static [i16; 5] {
    &ExitSub_38.get_or_init(|| unsafe { __static_init_ExitSub_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExitSub_38_get_mut() -> &'static mut [i16; 5] {
    let cell = ExitSub_38.get_or_init(|| unsafe { __static_init_ExitSub_38() });
    &mut (*(cell as *const ExitSub_38_SyncCell<[i16; 5]> as *mut ExitSub_38_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExitWeap_39_SyncCell<T>(T);
impl<T> std::ops::Deref for ExitWeap_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExitWeap_39_SyncCell<T> {}
unsafe impl<T> Send for ExitWeap_39_SyncCell<T> {}

unsafe fn __static_init_ExitWeap_39() -> ExitWeap_39_SyncCell<[i16; 7]> {
    ExitWeap_39_SyncCell(unsafe { 
    [
        ((((2) * (128)) + (1)) as i16),
        ((((3) * (128)) + (-1_i32)) as i16),
        ((((3) * (128)) + (0)) as i16),
        ((((3) * (128)) + (1)) as i16),
        ((((3) * (128)) + (-2_i32)) as i16),
        ((((3) * (128)) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static ExitWeap_39: std::sync::OnceLock<ExitWeap_39_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExitWeap_39_get() -> &'static [i16; 7] {
    &ExitWeap_39.get_or_init(|| unsafe { __static_init_ExitWeap_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExitWeap_39_get_mut() -> &'static mut [i16; 7] {
    let cell = ExitWeap_39.get_or_init(|| unsafe { __static_init_ExitWeap_39() });
    &mut (*(cell as *const ExitWeap_39_SyncCell<[i16; 7]> as *mut ExitWeap_39_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ComList_40_SyncCell<T>(T);
impl<T> std::ops::Deref for ComList_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ComList_40_SyncCell<T> {}
unsafe impl<T> Send for ComList_40_SyncCell<T> {}

unsafe fn __static_init_ComList_40() -> ComList_40_SyncCell<[i16; 5]> {
    ComList_40_SyncCell(unsafe { 
    [0_i16, 1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16]

    })
}

/// The static, initialised exactly once.
pub static ComList_40: std::sync::OnceLock<ComList_40_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ComList_40_get() -> &'static [i16; 5] {
    &ComList_40.get_or_init(|| unsafe { __static_init_ComList_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ComList_40_get_mut() -> &'static mut [i16; 5] {
    let cell = ComList_40.get_or_init(|| unsafe { __static_init_ComList_40() });
    &mut (*(cell as *const ComList_40_SyncCell<[i16; 5]> as *mut ComList_40_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List000111111_41_SyncCell<T>(T);
impl<T> std::ops::Deref for List000111111_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List000111111_41_SyncCell<T> {}
unsafe impl<T> Send for List000111111_41_SyncCell<T> {}

unsafe fn __static_init_List000111111_41() -> List000111111_41_SyncCell<[i16; 7]> {
    List000111111_41_SyncCell(unsafe { 
        [
            (((128) * (1)) as i16),
            ((((128) * (1)) + (1)) as i16),
            ((((128) * (1)) + (2)) as i16),
            (((128) * (2)) as i16),
            ((((128) * (2)) + (1)) as i16),
            ((((128) * (2)) + (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static List000111111_41: std::sync::OnceLock<List000111111_41_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List000111111_41_get() -> &'static [i16; 7] {
    &List000111111_41.get_or_init(|| unsafe { __static_init_List000111111_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List000111111_41_get_mut() -> &'static mut [i16; 7] {
    let cell = List000111111_41.get_or_init(|| unsafe { __static_init_List000111111_41() });
    &mut (*(cell as *const List000111111_41_SyncCell<[i16; 7]> as *mut List000111111_41_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List0010_42_SyncCell<T>(T);
impl<T> std::ops::Deref for List0010_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List0010_42_SyncCell<T> {}
unsafe impl<T> Send for List0010_42_SyncCell<T> {}

unsafe fn __static_init_List0010_42() -> List0010_42_SyncCell<[i16; 2]> {
    List0010_42_SyncCell(unsafe {  [128_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List0010_42: std::sync::OnceLock<List0010_42_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List0010_42_get() -> &'static [i16; 2] {
    &List0010_42.get_or_init(|| unsafe { __static_init_List0010_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List0010_42_get_mut() -> &'static mut [i16; 2] {
    let cell = List0010_42.get_or_init(|| unsafe { __static_init_List0010_42() });
    &mut (*(cell as *const List0010_42_SyncCell<[i16; 2]> as *mut List0010_42_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List0011_43_SyncCell<T>(T);
impl<T> std::ops::Deref for List0011_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List0011_43_SyncCell<T> {}
unsafe impl<T> Send for List0011_43_SyncCell<T> {}

unsafe fn __static_init_List0011_43() -> List0011_43_SyncCell<[i16; 3]> {
    List0011_43_SyncCell(unsafe { 
    [
        (((128) * (1)) as i16),
        ((((128) * (1)) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static List0011_43: std::sync::OnceLock<List0011_43_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List0011_43_get() -> &'static [i16; 3] {
    &List0011_43.get_or_init(|| unsafe { __static_init_List0011_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List0011_43_get_mut() -> &'static mut [i16; 3] {
    let cell = List0011_43.get_or_init(|| unsafe { __static_init_List0011_43() });
    &mut (*(cell as *const List0011_43_SyncCell<[i16; 3]> as *mut List0011_43_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List010111100_44_SyncCell<T>(T);
impl<T> std::ops::Deref for List010111100_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List010111100_44_SyncCell<T> {}
unsafe impl<T> Send for List010111100_44_SyncCell<T> {}

unsafe fn __static_init_List010111100_44() -> List010111100_44_SyncCell<[i16; 6]> {
    List010111100_44_SyncCell(unsafe { 
        [
            1_i16,
            (((128) * (1)) as i16),
            ((((128) * (1)) + (1)) as i16),
            ((((128) * (1)) + (2)) as i16),
            (((128) * (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static List010111100_44: std::sync::OnceLock<List010111100_44_SyncCell<[i16; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List010111100_44_get() -> &'static [i16; 6] {
    &List010111100_44.get_or_init(|| unsafe { __static_init_List010111100_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List010111100_44_get_mut() -> &'static mut [i16; 6] {
    let cell = List010111100_44.get_or_init(|| unsafe { __static_init_List010111100_44() });
    &mut (*(cell as *const List010111100_44_SyncCell<[i16; 6]> as *mut List010111100_44_SyncCell<[i16; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List0111_45_SyncCell<T>(T);
impl<T> std::ops::Deref for List0111_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List0111_45_SyncCell<T> {}
unsafe impl<T> Send for List0111_45_SyncCell<T> {}

unsafe fn __static_init_List0111_45() -> List0111_45_SyncCell<[i16; 4]> {
    List0111_45_SyncCell(unsafe { 
    [
        1_i16,
        (((128) * (1)) as i16),
        ((((128) * (1)) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static List0111_45: std::sync::OnceLock<List0111_45_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List0111_45_get() -> &'static [i16; 4] {
    &List0111_45.get_or_init(|| unsafe { __static_init_List0111_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List0111_45_get_mut() -> &'static mut [i16; 4] {
    let cell = List0111_45.get_or_init(|| unsafe { __static_init_List0111_45() });
    &mut (*(cell as *const List0111_45_SyncCell<[i16; 4]> as *mut List0111_45_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List1000_46_SyncCell<T>(T);
impl<T> std::ops::Deref for List1000_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List1000_46_SyncCell<T> {}
unsafe impl<T> Send for List1000_46_SyncCell<T> {}

unsafe fn __static_init_List1000_46() -> List1000_46_SyncCell<[i16; 2]> {
    List1000_46_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List1000_46: std::sync::OnceLock<List1000_46_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List1000_46_get() -> &'static [i16; 2] {
    &List1000_46.get_or_init(|| unsafe { __static_init_List1000_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List1000_46_get_mut() -> &'static mut [i16; 2] {
    let cell = List1000_46.get_or_init(|| unsafe { __static_init_List1000_46() });
    &mut (*(cell as *const List1000_46_SyncCell<[i16; 2]> as *mut List1000_46_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List101000011_47_SyncCell<T>(T);
impl<T> std::ops::Deref for List101000011_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List101000011_47_SyncCell<T> {}
unsafe impl<T> Send for List101000011_47_SyncCell<T> {}

unsafe fn __static_init_List101000011_47() -> List101000011_47_SyncCell<[i16; 5]> {
    List101000011_47_SyncCell(unsafe { 
        [
            0_i16,
            2_i16,
            ((((128) * (2)) + (1)) as i16),
            ((((128) * (2)) + (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static List101000011_47: std::sync::OnceLock<List101000011_47_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List101000011_47_get() -> &'static [i16; 5] {
    &List101000011_47.get_or_init(|| unsafe { __static_init_List101000011_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List101000011_47_get_mut() -> &'static mut [i16; 5] {
    let cell = List101000011_47.get_or_init(|| unsafe { __static_init_List101000011_47() });
    &mut (*(cell as *const List101000011_47_SyncCell<[i16; 5]> as *mut List101000011_47_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List1100_48_SyncCell<T>(T);
impl<T> std::ops::Deref for List1100_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List1100_48_SyncCell<T> {}
unsafe impl<T> Send for List1100_48_SyncCell<T> {}

unsafe fn __static_init_List1100_48() -> List1100_48_SyncCell<[i16; 3]> {
    List1100_48_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List1100_48: std::sync::OnceLock<List1100_48_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List1100_48_get() -> &'static [i16; 3] {
    &List1100_48.get_or_init(|| unsafe { __static_init_List1100_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List1100_48_get_mut() -> &'static mut [i16; 3] {
    let cell = List1100_48.get_or_init(|| unsafe { __static_init_List1100_48() });
    &mut (*(cell as *const List1100_48_SyncCell<[i16; 3]> as *mut List1100_48_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List1101_49_SyncCell<T>(T);
impl<T> std::ops::Deref for List1101_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List1101_49_SyncCell<T> {}
unsafe impl<T> Send for List1101_49_SyncCell<T> {}

unsafe fn __static_init_List1101_49() -> List1101_49_SyncCell<[i16; 4]> {
    List1101_49_SyncCell(unsafe { 
    [0_i16, 1_i16, ((((128) * (1)) + (1)) as i16), 32767_i16]

    })
}

/// The static, initialised exactly once.
pub static List1101_49: std::sync::OnceLock<List1101_49_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List1101_49_get() -> &'static [i16; 4] {
    &List1101_49.get_or_init(|| unsafe { __static_init_List1101_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List1101_49_get_mut() -> &'static mut [i16; 4] {
    let cell = List1101_49.get_or_init(|| unsafe { __static_init_List1101_49() });
    &mut (*(cell as *const List1101_49_SyncCell<[i16; 4]> as *mut List1101_49_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List11_50_SyncCell<T>(T);
impl<T> std::ops::Deref for List11_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List11_50_SyncCell<T> {}
unsafe impl<T> Send for List11_50_SyncCell<T> {}

unsafe fn __static_init_List11_50() -> List11_50_SyncCell<[i16; 3]> {
    List11_50_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List11_50: std::sync::OnceLock<List11_50_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List11_50_get() -> &'static [i16; 3] {
    &List11_50.get_or_init(|| unsafe { __static_init_List11_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List11_50_get_mut() -> &'static mut [i16; 3] {
    let cell = List11_50.get_or_init(|| unsafe { __static_init_List11_50() });
    &mut (*(cell as *const List11_50_SyncCell<[i16; 3]> as *mut List11_50_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List12_51_SyncCell<T>(T);
impl<T> std::ops::Deref for List12_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List12_51_SyncCell<T> {}
unsafe impl<T> Send for List12_51_SyncCell<T> {}

unsafe fn __static_init_List12_51() -> List12_51_SyncCell<[i16; 2]> {
    List12_51_SyncCell(unsafe {  [128_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List12_51: std::sync::OnceLock<List12_51_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List12_51_get() -> &'static [i16; 2] {
    &List12_51.get_or_init(|| unsafe { __static_init_List12_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List12_51_get_mut() -> &'static mut [i16; 2] {
    let cell = List12_51.get_or_init(|| unsafe { __static_init_List12_51() });
    &mut (*(cell as *const List12_51_SyncCell<[i16; 2]> as *mut List12_51_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List1_52_SyncCell<T>(T);
impl<T> std::ops::Deref for List1_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List1_52_SyncCell<T> {}
unsafe impl<T> Send for List1_52_SyncCell<T> {}

unsafe fn __static_init_List1_52() -> List1_52_SyncCell<[i16; 2]> {
    List1_52_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List1_52: std::sync::OnceLock<List1_52_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List1_52_get() -> &'static [i16; 2] {
    &List1_52.get_or_init(|| unsafe { __static_init_List1_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List1_52_get_mut() -> &'static mut [i16; 2] {
    let cell = List1_52.get_or_init(|| unsafe { __static_init_List1_52() });
    &mut (*(cell as *const List1_52_SyncCell<[i16; 2]> as *mut List1_52_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List21_53_SyncCell<T>(T);
impl<T> std::ops::Deref for List21_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List21_53_SyncCell<T> {}
unsafe impl<T> Send for List21_53_SyncCell<T> {}

unsafe fn __static_init_List21_53() -> List21_53_SyncCell<[i16; 3]> {
    List21_53_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List21_53: std::sync::OnceLock<List21_53_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List21_53_get() -> &'static [i16; 3] {
    &List21_53.get_or_init(|| unsafe { __static_init_List21_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List21_53_get_mut() -> &'static mut [i16; 3] {
    let cell = List21_53.get_or_init(|| unsafe { __static_init_List21_53() });
    &mut (*(cell as *const List21_53_SyncCell<[i16; 3]> as *mut List21_53_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List22_54_SyncCell<T>(T);
impl<T> std::ops::Deref for List22_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List22_54_SyncCell<T> {}
unsafe impl<T> Send for List22_54_SyncCell<T> {}

unsafe fn __static_init_List22_54() -> List22_54_SyncCell<[i16; 5]> {
    List22_54_SyncCell(unsafe { 
    [0_i16, 1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16]

    })
}

/// The static, initialised exactly once.
pub static List22_54: std::sync::OnceLock<List22_54_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List22_54_get() -> &'static [i16; 5] {
    &List22_54.get_or_init(|| unsafe { __static_init_List22_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List22_54_get_mut() -> &'static mut [i16; 5] {
    let cell = List22_54.get_or_init(|| unsafe { __static_init_List22_54() });
    &mut (*(cell as *const List22_54_SyncCell<[i16; 5]> as *mut List22_54_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List22_0011_55_SyncCell<T>(T);
impl<T> std::ops::Deref for List22_0011_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List22_0011_55_SyncCell<T> {}
unsafe impl<T> Send for List22_0011_55_SyncCell<T> {}

unsafe fn __static_init_List22_0011_55() -> List22_0011_55_SyncCell<[i16; 3]> {
    List22_0011_55_SyncCell(unsafe {  [128_i16, (((128) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List22_0011_55: std::sync::OnceLock<List22_0011_55_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List22_0011_55_get() -> &'static [i16; 3] {
    &List22_0011_55.get_or_init(|| unsafe { __static_init_List22_0011_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List22_0011_55_get_mut() -> &'static mut [i16; 3] {
    let cell = List22_0011_55.get_or_init(|| unsafe { __static_init_List22_0011_55() });
    &mut (*(cell as *const List22_0011_55_SyncCell<[i16; 3]> as *mut List22_0011_55_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List22_1100_56_SyncCell<T>(T);
impl<T> std::ops::Deref for List22_1100_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List22_1100_56_SyncCell<T> {}
unsafe impl<T> Send for List22_1100_56_SyncCell<T> {}

unsafe fn __static_init_List22_1100_56() -> List22_1100_56_SyncCell<[i16; 3]> {
    List22_1100_56_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List22_1100_56: std::sync::OnceLock<List22_1100_56_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List22_1100_56_get() -> &'static [i16; 3] {
    &List22_1100_56.get_or_init(|| unsafe { __static_init_List22_1100_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List22_1100_56_get_mut() -> &'static mut [i16; 3] {
    let cell = List22_1100_56.get_or_init(|| unsafe { __static_init_List22_1100_56() });
    &mut (*(cell as *const List22_1100_56_SyncCell<[i16; 3]> as *mut List22_1100_56_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List2_57_SyncCell<T>(T);
impl<T> std::ops::Deref for List2_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List2_57_SyncCell<T> {}
unsafe impl<T> Send for List2_57_SyncCell<T> {}

unsafe fn __static_init_List2_57() -> List2_57_SyncCell<[i16; 5]> {
    List2_57_SyncCell(unsafe { 
    [0_i16, 1_i16, (((128) + (1)) as i16), 128_i16, 32767_i16]

    })
}

/// The static, initialised exactly once.
pub static List2_57: std::sync::OnceLock<List2_57_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List2_57_get() -> &'static [i16; 5] {
    &List2_57.get_or_init(|| unsafe { __static_init_List2_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List2_57_get_mut() -> &'static mut [i16; 5] {
    let cell = List2_57.get_or_init(|| unsafe { __static_init_List2_57() });
    &mut (*(cell as *const List2_57_SyncCell<[i16; 5]> as *mut List2_57_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List32_58_SyncCell<T>(T);
impl<T> std::ops::Deref for List32_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List32_58_SyncCell<T> {}
unsafe impl<T> Send for List32_58_SyncCell<T> {}

unsafe fn __static_init_List32_58() -> List32_58_SyncCell<[i16; 7]> {
    List32_58_SyncCell(unsafe { 
    [
        0_i16,
        1_i16,
        2_i16,
        128_i16,
        (((128) + (1)) as i16),
        (((128) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static List32_58: std::sync::OnceLock<List32_58_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List32_58_get() -> &'static [i16; 7] {
    &List32_58.get_or_init(|| unsafe { __static_init_List32_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List32_58_get_mut() -> &'static mut [i16; 7] {
    let cell = List32_58.get_or_init(|| unsafe { __static_init_List32_58() });
    &mut (*(cell as *const List32_58_SyncCell<[i16; 7]> as *mut List32_58_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListFix_59_SyncCell<T>(T);
impl<T> std::ops::Deref for ListFix_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListFix_59_SyncCell<T> {}
unsafe impl<T> Send for ListFix_59_SyncCell<T> {}

unsafe fn __static_init_ListFix_59() -> ListFix_59_SyncCell<[i16; 6]> {
    ListFix_59_SyncCell(unsafe { 
    [
        1_i16,
        128_i16,
        (((128) + (1)) as i16),
        (((128) + (2)) as i16),
        ((((128) + (128)) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static ListFix_59: std::sync::OnceLock<ListFix_59_SyncCell<[i16; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListFix_59_get() -> &'static [i16; 6] {
    &ListFix_59.get_or_init(|| unsafe { __static_init_ListFix_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListFix_59_get_mut() -> &'static mut [i16; 6] {
    let cell = ListFix_59.get_or_init(|| unsafe { __static_init_ListFix_59() });
    &mut (*(cell as *const ListFix_59_SyncCell<[i16; 6]> as *mut ListFix_59_SyncCell<[i16; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListWeap_60_SyncCell<T>(T);
impl<T> std::ops::Deref for ListWeap_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListWeap_60_SyncCell<T> {}
unsafe impl<T> Send for ListWeap_60_SyncCell<T> {}

unsafe fn __static_init_ListWeap_60() -> ListWeap_60_SyncCell<[i16; 7]> {
    ListWeap_60_SyncCell(unsafe { 
    [
        0_i16,
        1_i16,
        2_i16,
        (((128) * (1)) as i16),
        ((((128) * (1)) + (1)) as i16),
        ((((128) * (1)) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static ListWeap_60: std::sync::OnceLock<ListWeap_60_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListWeap_60_get() -> &'static [i16; 7] {
    &ListWeap_60.get_or_init(|| unsafe { __static_init_ListWeap_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListWeap_60_get_mut() -> &'static mut [i16; 7] {
    let cell = ListWeap_60.get_or_init(|| unsafe { __static_init_ListWeap_60() });
    &mut (*(cell as *const ListWeap_60_SyncCell<[i16; 7]> as *mut ListWeap_60_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListWestwood_61_SyncCell<T>(T);
impl<T> std::ops::Deref for ListWestwood_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListWestwood_61_SyncCell<T> {}
unsafe impl<T> Send for ListWestwood_61_SyncCell<T> {}

unsafe fn __static_init_ListWestwood_61() -> ListWestwood_61_SyncCell<[i16; 7]> {
    ListWestwood_61_SyncCell(unsafe { 
        [
            1_i16,
            2_i16,
            3_i16,
            (((128) + (1)) as i16),
            (((128) + (2)) as i16),
            (((128) + (3)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ListWestwood_61: std::sync::OnceLock<ListWestwood_61_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListWestwood_61_get() -> &'static [i16; 7] {
    &ListWestwood_61.get_or_init(|| unsafe { __static_init_ListWestwood_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListWestwood_61_get_mut() -> &'static mut [i16; 7] {
    let cell = ListWestwood_61.get_or_init(|| unsafe { __static_init_ListWestwood_61() });
    &mut (*(cell as *const ListWestwood_61_SyncCell<[i16; 7]> as *mut ListWestwood_61_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListSAM_62_SyncCell<T>(T);
impl<T> std::ops::Deref for OListSAM_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListSAM_62_SyncCell<T> {}
unsafe impl<T> Send for OListSAM_62_SyncCell<T> {}

unsafe fn __static_init_OListSAM_62() -> OListSAM_62_SyncCell<[i16; 3]> {
    OListSAM_62_SyncCell(unsafe {  [(-128_i32 as i16), (-((128) - (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OListSAM_62: std::sync::OnceLock<OListSAM_62_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListSAM_62_get() -> &'static [i16; 3] {
    &OListSAM_62.get_or_init(|| unsafe { __static_init_OListSAM_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListSAM_62_get_mut() -> &'static mut [i16; 3] {
    let cell = OListSAM_62.get_or_init(|| unsafe { __static_init_OListSAM_62() });
    &mut (*(cell as *const OListSAM_62_SyncCell<[i16; 3]> as *mut OListSAM_62_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListSPen_63_SyncCell<T>(T);
impl<T> std::ops::Deref for ListSPen_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListSPen_63_SyncCell<T> {}
unsafe impl<T> Send for ListSPen_63_SyncCell<T> {}

unsafe fn __static_init_ListSPen_63() -> ListSPen_63_SyncCell<[i16; 10]> {
    ListSPen_63_SyncCell(unsafe { 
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

    })
}

/// The static, initialised exactly once.
pub static ListSPen_63: std::sync::OnceLock<ListSPen_63_SyncCell<[i16; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListSPen_63_get() -> &'static [i16; 10] {
    &ListSPen_63.get_or_init(|| unsafe { __static_init_ListSPen_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListSPen_63_get_mut() -> &'static mut [i16; 10] {
    let cell = ListSPen_63.get_or_init(|| unsafe { __static_init_ListSPen_63() });
    &mut (*(cell as *const ListSPen_63_SyncCell<[i16; 10]> as *mut ListSPen_63_SyncCell<[i16; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListSPen_64_SyncCell<T>(T);
impl<T> std::ops::Deref for OListSPen_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListSPen_64_SyncCell<T> {}
unsafe impl<T> Send for OListSPen_64_SyncCell<T> {}

unsafe fn __static_init_OListSPen_64() -> OListSPen_64_SyncCell<[i16; 1]> {
    OListSPen_64_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OListSPen_64: std::sync::OnceLock<OListSPen_64_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListSPen_64_get() -> &'static [i16; 1] {
    &OListSPen_64.get_or_init(|| unsafe { __static_init_OListSPen_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListSPen_64_get_mut() -> &'static mut [i16; 1] {
    let cell = OListSPen_64.get_or_init(|| unsafe { __static_init_OListSPen_64() });
    &mut (*(cell as *const OListSPen_64_SyncCell<[i16; 1]> as *mut OListSPen_64_SyncCell<[i16; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListWestwood_65_SyncCell<T>(T);
impl<T> std::ops::Deref for OListWestwood_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListWestwood_65_SyncCell<T> {}
unsafe impl<T> Send for OListWestwood_65_SyncCell<T> {}

unsafe fn __static_init_OListWestwood_65() -> OListWestwood_65_SyncCell<[i16; 3]> {
    OListWestwood_65_SyncCell(unsafe {  [0_i16, 128_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OListWestwood_65: std::sync::OnceLock<OListWestwood_65_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListWestwood_65_get() -> &'static [i16; 3] {
    &OListWestwood_65.get_or_init(|| unsafe { __static_init_OListWestwood_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListWestwood_65_get_mut() -> &'static mut [i16; 3] {
    let cell = OListWestwood_65.get_or_init(|| unsafe { __static_init_OListWestwood_65() });
    &mut (*(cell as *const OListWestwood_65_SyncCell<[i16; 3]> as *mut OListWestwood_65_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StoreList_66_SyncCell<T>(T);
impl<T> std::ops::Deref for StoreList_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StoreList_66_SyncCell<T> {}
unsafe impl<T> Send for StoreList_66_SyncCell<T> {}

unsafe fn __static_init_StoreList_66() -> StoreList_66_SyncCell<[i16; 2]> {
    StoreList_66_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static StoreList_66: std::sync::OnceLock<StoreList_66_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StoreList_66_get() -> &'static [i16; 2] {
    &StoreList_66.get_or_init(|| unsafe { __static_init_StoreList_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StoreList_66_get_mut() -> &'static mut [i16; 2] {
    let cell = StoreList_66.get_or_init(|| unsafe { __static_init_StoreList_66() });
    &mut (*(cell as *const StoreList_66_SyncCell<[i16; 2]> as *mut StoreList_66_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListFactory_67_SyncCell<T>(T);
impl<T> std::ops::Deref for ListFactory_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListFactory_67_SyncCell<T> {}
unsafe impl<T> Send for ListFactory_67_SyncCell<T> {}

unsafe fn __static_init_ListFactory_67() -> ListFactory_67_SyncCell<[i16; 10]> {
    ListFactory_67_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static ListFactory_67: std::sync::OnceLock<ListFactory_67_SyncCell<[i16; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListFactory_67_get() -> &'static [i16; 10] {
    &ListFactory_67.get_or_init(|| unsafe { __static_init_ListFactory_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListFactory_67_get_mut() -> &'static mut [i16; 10] {
    let cell = ListFactory_67.get_or_init(|| unsafe { __static_init_ListFactory_67() });
    &mut (*(cell as *const ListFactory_67_SyncCell<[i16; 10]> as *mut ListFactory_67_SyncCell<[i16; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListFix_68_SyncCell<T>(T);
impl<T> std::ops::Deref for OListFix_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListFix_68_SyncCell<T> {}
unsafe impl<T> Send for OListFix_68_SyncCell<T> {}

unsafe fn __static_init_OListFix_68() -> OListFix_68_SyncCell<[i16; 5]> {
    OListFix_68_SyncCell(unsafe { 
    [
        0_i16,
        2_i16,
        (((128) + (128)) as i16),
        ((((128) + (128)) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static OListFix_68: std::sync::OnceLock<OListFix_68_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListFix_68_get() -> &'static [i16; 5] {
    &OListFix_68.get_or_init(|| unsafe { __static_init_OListFix_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListFix_68_get_mut() -> &'static mut [i16; 5] {
    let cell = OListFix_68.get_or_init(|| unsafe { __static_init_OListFix_68() });
    &mut (*(cell as *const OListFix_68_SyncCell<[i16; 5]> as *mut OListFix_68_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListWeap_69_SyncCell<T>(T);
impl<T> std::ops::Deref for OListWeap_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListWeap_69_SyncCell<T> {}
unsafe impl<T> Send for OListWeap_69_SyncCell<T> {}

unsafe fn __static_init_OListWeap_69() -> OListWeap_69_SyncCell<[i16; 1]> {
    OListWeap_69_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OListWeap_69: std::sync::OnceLock<OListWeap_69_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListWeap_69_get() -> &'static [i16; 1] {
    &OListWeap_69.get_or_init(|| unsafe { __static_init_OListWeap_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListWeap_69_get_mut() -> &'static mut [i16; 1] {
    let cell = OListWeap_69.get_or_init(|| unsafe { __static_init_OListWeap_69() });
    &mut (*(cell as *const OListWeap_69_SyncCell<[i16; 1]> as *mut OListWeap_69_SyncCell<[i16; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OComList_70_SyncCell<T>(T);
impl<T> std::ops::Deref for OComList_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OComList_70_SyncCell<T> {}
unsafe impl<T> Send for OComList_70_SyncCell<T> {}

unsafe fn __static_init_OComList_70() -> OComList_70_SyncCell<[i16; 2]> {
    OComList_70_SyncCell(unsafe {  [1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OComList_70: std::sync::OnceLock<OComList_70_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OComList_70_get() -> &'static [i16; 2] {
    &OComList_70.get_or_init(|| unsafe { __static_init_OComList_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OComList_70_get_mut() -> &'static mut [i16; 2] {
    let cell = OComList_70.get_or_init(|| unsafe { __static_init_OComList_70() });
    &mut (*(cell as *const OComList_70_SyncCell<[i16; 2]> as *mut OComList_70_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OList12_71_SyncCell<T>(T);
impl<T> std::ops::Deref for OList12_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OList12_71_SyncCell<T> {}
unsafe impl<T> Send for OList12_71_SyncCell<T> {}

unsafe fn __static_init_OList12_71() -> OList12_71_SyncCell<[i16; 2]> {
    OList12_71_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OList12_71: std::sync::OnceLock<OList12_71_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OList12_71_get() -> &'static [i16; 2] {
    &OList12_71.get_or_init(|| unsafe { __static_init_OList12_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OList12_71_get_mut() -> &'static mut [i16; 2] {
    let cell = OList12_71.get_or_init(|| unsafe { __static_init_OList12_71() });
    &mut (*(cell as *const OList12_71_SyncCell<[i16; 2]> as *mut OList12_71_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListTmpl_72_SyncCell<T>(T);
impl<T> std::ops::Deref for OListTmpl_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListTmpl_72_SyncCell<T> {}
unsafe impl<T> Send for OListTmpl_72_SyncCell<T> {}

unsafe fn __static_init_OListTmpl_72() -> OListTmpl_72_SyncCell<[i16; 4]> {
    OListTmpl_72_SyncCell(unsafe {  [0_i16, 1_i16, 2_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OListTmpl_72: std::sync::OnceLock<OListTmpl_72_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListTmpl_72_get() -> &'static [i16; 4] {
    &OListTmpl_72.get_or_init(|| unsafe { __static_init_OListTmpl_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListTmpl_72_get_mut() -> &'static mut [i16; 4] {
    let cell = OListTmpl_72.get_or_init(|| unsafe { __static_init_OListTmpl_72() });
    &mut (*(cell as *const OListTmpl_72_SyncCell<[i16; 4]> as *mut OListTmpl_72_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassBarrel_73_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassBarrel_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassBarrel_73_SyncCell<T> {}
unsafe impl<T> Send for ClassBarrel_73_SyncCell<T> {}

unsafe fn __static_init_ClassBarrel_73() -> ClassBarrel_73_SyncCell<BuildingTypeClass> {
    ClassBarrel_73_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassBarrel_73: std::sync::OnceLock<ClassBarrel_73_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassBarrel_73_get() -> &'static BuildingTypeClass {
    &ClassBarrel_73.get_or_init(|| unsafe { __static_init_ClassBarrel_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassBarrel_73_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassBarrel_73.get_or_init(|| unsafe { __static_init_ClassBarrel_73() });
    &mut (*(cell as *const ClassBarrel_73_SyncCell<BuildingTypeClass> as *mut ClassBarrel_73_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassBarrel3_74_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassBarrel3_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassBarrel3_74_SyncCell<T> {}
unsafe impl<T> Send for ClassBarrel3_74_SyncCell<T> {}

unsafe fn __static_init_ClassBarrel3_74() -> ClassBarrel3_74_SyncCell<BuildingTypeClass> {
    ClassBarrel3_74_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassBarrel3_74: std::sync::OnceLock<ClassBarrel3_74_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassBarrel3_74_get() -> &'static BuildingTypeClass {
    &ClassBarrel3_74.get_or_init(|| unsafe { __static_init_ClassBarrel3_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassBarrel3_74_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassBarrel3_74.get_or_init(|| unsafe { __static_init_ClassBarrel3_74() });
    &mut (*(cell as *const ClassBarrel3_74_SyncCell<BuildingTypeClass> as *mut ClassBarrel3_74_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassAVMine_75_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassAVMine_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassAVMine_75_SyncCell<T> {}
unsafe impl<T> Send for ClassAVMine_75_SyncCell<T> {}

unsafe fn __static_init_ClassAVMine_75() -> ClassAVMine_75_SyncCell<BuildingTypeClass> {
    ClassAVMine_75_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassAVMine_75: std::sync::OnceLock<ClassAVMine_75_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassAVMine_75_get() -> &'static BuildingTypeClass {
    &ClassAVMine_75.get_or_init(|| unsafe { __static_init_ClassAVMine_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassAVMine_75_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassAVMine_75.get_or_init(|| unsafe { __static_init_ClassAVMine_75() });
    &mut (*(cell as *const ClassAVMine_75_SyncCell<BuildingTypeClass> as *mut ClassAVMine_75_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassAPMine_76_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassAPMine_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassAPMine_76_SyncCell<T> {}
unsafe impl<T> Send for ClassAPMine_76_SyncCell<T> {}

unsafe fn __static_init_ClassAPMine_76() -> ClassAPMine_76_SyncCell<BuildingTypeClass> {
    ClassAPMine_76_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassAPMine_76: std::sync::OnceLock<ClassAPMine_76_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassAPMine_76_get() -> &'static BuildingTypeClass {
    &ClassAPMine_76.get_or_init(|| unsafe { __static_init_ClassAPMine_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassAPMine_76_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassAPMine_76.get_or_init(|| unsafe { __static_init_ClassAPMine_76() });
    &mut (*(cell as *const ClassAPMine_76_SyncCell<BuildingTypeClass> as *mut ClassAPMine_76_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassIronCurtain_77_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassIronCurtain_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassIronCurtain_77_SyncCell<T> {}
unsafe impl<T> Send for ClassIronCurtain_77_SyncCell<T> {}

unsafe fn __static_init_ClassIronCurtain_77() -> ClassIronCurtain_77_SyncCell<BuildingTypeClass> {
    ClassIronCurtain_77_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List22_0011_55_get_mut()).as_ptr(),
                (*List22_1100_56_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassIronCurtain_77: std::sync::OnceLock<ClassIronCurtain_77_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassIronCurtain_77_get() -> &'static BuildingTypeClass {
    &ClassIronCurtain_77.get_or_init(|| unsafe { __static_init_ClassIronCurtain_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassIronCurtain_77_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassIronCurtain_77.get_or_init(|| unsafe { __static_init_ClassIronCurtain_77() });
    &mut (*(cell as *const ClassIronCurtain_77_SyncCell<BuildingTypeClass> as *mut ClassIronCurtain_77_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassForwardCom_78_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassForwardCom_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassForwardCom_78_SyncCell<T> {}
unsafe impl<T> Send for ClassForwardCom_78_SyncCell<T> {}

unsafe fn __static_init_ClassForwardCom_78() -> ClassForwardCom_78_SyncCell<BuildingTypeClass> {
    ClassForwardCom_78_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List22_0011_55_get_mut()).as_ptr(),
                (*List22_1100_56_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassForwardCom_78: std::sync::OnceLock<ClassForwardCom_78_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassForwardCom_78_get() -> &'static BuildingTypeClass {
    &ClassForwardCom_78.get_or_init(|| unsafe { __static_init_ClassForwardCom_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassForwardCom_78_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassForwardCom_78.get_or_init(|| unsafe { __static_init_ClassForwardCom_78() });
    &mut (*(cell as *const ClassForwardCom_78_SyncCell<BuildingTypeClass> as *mut ClassForwardCom_78_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassAdvancedTech_79_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassAdvancedTech_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassAdvancedTech_79_SyncCell<T> {}
unsafe impl<T> Send for ClassAdvancedTech_79_SyncCell<T> {}

unsafe fn __static_init_ClassAdvancedTech_79() -> ClassAdvancedTech_79_SyncCell<BuildingTypeClass> {
    ClassAdvancedTech_79_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List22_54_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassAdvancedTech_79: std::sync::OnceLock<ClassAdvancedTech_79_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassAdvancedTech_79_get() -> &'static BuildingTypeClass {
    &ClassAdvancedTech_79.get_or_init(|| unsafe { __static_init_ClassAdvancedTech_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassAdvancedTech_79_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassAdvancedTech_79.get_or_init(|| unsafe { __static_init_ClassAdvancedTech_79() });
    &mut (*(cell as *const ClassAdvancedTech_79_SyncCell<BuildingTypeClass> as *mut ClassAdvancedTech_79_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassChronosphere_80_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassChronosphere_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassChronosphere_80_SyncCell<T> {}
unsafe impl<T> Send for ClassChronosphere_80_SyncCell<T> {}

unsafe fn __static_init_ClassChronosphere_80() -> ClassChronosphere_80_SyncCell<BuildingTypeClass> {
    ClassChronosphere_80_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List22_54_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassChronosphere_80: std::sync::OnceLock<ClassChronosphere_80_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassChronosphere_80_get() -> &'static BuildingTypeClass {
    &ClassChronosphere_80.get_or_init(|| unsafe { __static_init_ClassChronosphere_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassChronosphere_80_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassChronosphere_80.get_or_init(|| unsafe { __static_init_ClassChronosphere_80() });
    &mut (*(cell as *const ClassChronosphere_80_SyncCell<BuildingTypeClass> as *mut ClassChronosphere_80_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassWeapon_81_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassWeapon_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassWeapon_81_SyncCell<T> {}
unsafe impl<T> Send for ClassWeapon_81_SyncCell<T> {}

unsafe fn __static_init_ClassWeapon_81() -> ClassWeapon_81_SyncCell<BuildingTypeClass> {
    ClassWeapon_81_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ExitWeap_39_get_mut()).as_ptr(),
                (*ListWeap_60_get_mut()).as_ptr(),
                (*OListWeap_69_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassWeapon_81: std::sync::OnceLock<ClassWeapon_81_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassWeapon_81_get() -> &'static BuildingTypeClass {
    &ClassWeapon_81.get_or_init(|| unsafe { __static_init_ClassWeapon_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassWeapon_81_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassWeapon_81.get_or_init(|| unsafe { __static_init_ClassWeapon_81() });
    &mut (*(cell as *const ClassWeapon_81_SyncCell<BuildingTypeClass> as *mut ClassWeapon_81_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassShipYard_82_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassShipYard_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassShipYard_82_SyncCell<T> {}
unsafe impl<T> Send for ClassShipYard_82_SyncCell<T> {}

unsafe fn __static_init_ClassShipYard_82() -> ClassShipYard_82_SyncCell<BuildingTypeClass> {
    ClassShipYard_82_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ListSPen_63_get_mut()).as_ptr(),
                (*OListSPen_64_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassShipYard_82: std::sync::OnceLock<ClassShipYard_82_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassShipYard_82_get() -> &'static BuildingTypeClass {
    &ClassShipYard_82.get_or_init(|| unsafe { __static_init_ClassShipYard_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassShipYard_82_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassShipYard_82.get_or_init(|| unsafe { __static_init_ClassShipYard_82() });
    &mut (*(cell as *const ClassShipYard_82_SyncCell<BuildingTypeClass> as *mut ClassShipYard_82_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassSubPen_83_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassSubPen_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassSubPen_83_SyncCell<T> {}
unsafe impl<T> Send for ClassSubPen_83_SyncCell<T> {}

unsafe fn __static_init_ClassSubPen_83() -> ClassSubPen_83_SyncCell<BuildingTypeClass> {
    ClassSubPen_83_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ExitSub_38_get_mut()).as_ptr(),
                (*ListSPen_63_get_mut()).as_ptr(),
                (*OListSPen_64_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassSubPen_83: std::sync::OnceLock<ClassSubPen_83_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassSubPen_83_get() -> &'static BuildingTypeClass {
    &ClassSubPen_83.get_or_init(|| unsafe { __static_init_ClassSubPen_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassSubPen_83_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassSubPen_83.get_or_init(|| unsafe { __static_init_ClassSubPen_83() });
    &mut (*(cell as *const ClassSubPen_83_SyncCell<BuildingTypeClass> as *mut ClassSubPen_83_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassPillbox_84_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassPillbox_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassPillbox_84_SyncCell<T> {}
unsafe impl<T> Send for ClassPillbox_84_SyncCell<T> {}

unsafe fn __static_init_ClassPillbox_84() -> ClassPillbox_84_SyncCell<BuildingTypeClass> {
    ClassPillbox_84_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassPillbox_84: std::sync::OnceLock<ClassPillbox_84_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassPillbox_84_get() -> &'static BuildingTypeClass {
    &ClassPillbox_84.get_or_init(|| unsafe { __static_init_ClassPillbox_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassPillbox_84_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassPillbox_84.get_or_init(|| unsafe { __static_init_ClassPillbox_84() });
    &mut (*(cell as *const ClassPillbox_84_SyncCell<BuildingTypeClass> as *mut ClassPillbox_84_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassCamoPillbox_85_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassCamoPillbox_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassCamoPillbox_85_SyncCell<T> {}
unsafe impl<T> Send for ClassCamoPillbox_85_SyncCell<T> {}

unsafe fn __static_init_ClassCamoPillbox_85() -> ClassCamoPillbox_85_SyncCell<BuildingTypeClass> {
    ClassCamoPillbox_85_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassCamoPillbox_85: std::sync::OnceLock<ClassCamoPillbox_85_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassCamoPillbox_85_get() -> &'static BuildingTypeClass {
    &ClassCamoPillbox_85.get_or_init(|| unsafe { __static_init_ClassCamoPillbox_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassCamoPillbox_85_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassCamoPillbox_85.get_or_init(|| unsafe { __static_init_ClassCamoPillbox_85() });
    &mut (*(cell as *const ClassCamoPillbox_85_SyncCell<BuildingTypeClass> as *mut ClassCamoPillbox_85_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassTesla_86_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassTesla_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassTesla_86_SyncCell<T> {}
unsafe impl<T> Send for ClassTesla_86_SyncCell<T> {}

unsafe fn __static_init_ClassTesla_86() -> ClassTesla_86_SyncCell<BuildingTypeClass> {
    ClassTesla_86_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List12_51_get_mut()).as_ptr(),
                (*OList12_71_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassTesla_86: std::sync::OnceLock<ClassTesla_86_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassTesla_86_get() -> &'static BuildingTypeClass {
    &ClassTesla_86.get_or_init(|| unsafe { __static_init_ClassTesla_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassTesla_86_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassTesla_86.get_or_init(|| unsafe { __static_init_ClassTesla_86() });
    &mut (*(cell as *const ClassTesla_86_SyncCell<BuildingTypeClass> as *mut ClassTesla_86_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassTurret_87_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassTurret_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassTurret_87_SyncCell<T> {}
unsafe impl<T> Send for ClassTurret_87_SyncCell<T> {}

unsafe fn __static_init_ClassTurret_87() -> ClassTurret_87_SyncCell<BuildingTypeClass> {
    ClassTurret_87_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassTurret_87: std::sync::OnceLock<ClassTurret_87_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassTurret_87_get() -> &'static BuildingTypeClass {
    &ClassTurret_87.get_or_init(|| unsafe { __static_init_ClassTurret_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassTurret_87_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassTurret_87.get_or_init(|| unsafe { __static_init_ClassTurret_87() });
    &mut (*(cell as *const ClassTurret_87_SyncCell<BuildingTypeClass> as *mut ClassTurret_87_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassAAGun_88_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassAAGun_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassAAGun_88_SyncCell<T> {}
unsafe impl<T> Send for ClassAAGun_88_SyncCell<T> {}

unsafe fn __static_init_ClassAAGun_88() -> ClassAAGun_88_SyncCell<BuildingTypeClass> {
    ClassAAGun_88_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List12_51_get_mut()).as_ptr(),
                (*OList12_71_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassAAGun_88: std::sync::OnceLock<ClassAAGun_88_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassAAGun_88_get() -> &'static BuildingTypeClass {
    &ClassAAGun_88.get_or_init(|| unsafe { __static_init_ClassAAGun_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassAAGun_88_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassAAGun_88.get_or_init(|| unsafe { __static_init_ClassAAGun_88() });
    &mut (*(cell as *const ClassAAGun_88_SyncCell<BuildingTypeClass> as *mut ClassAAGun_88_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassFlameTurret_89_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassFlameTurret_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassFlameTurret_89_SyncCell<T> {}
unsafe impl<T> Send for ClassFlameTurret_89_SyncCell<T> {}

unsafe fn __static_init_ClassFlameTurret_89() -> ClassFlameTurret_89_SyncCell<BuildingTypeClass> {
    ClassFlameTurret_89_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassFlameTurret_89: std::sync::OnceLock<ClassFlameTurret_89_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassFlameTurret_89_get() -> &'static BuildingTypeClass {
    &ClassFlameTurret_89.get_or_init(|| unsafe { __static_init_ClassFlameTurret_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassFlameTurret_89_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassFlameTurret_89.get_or_init(|| unsafe { __static_init_ClassFlameTurret_89() });
    &mut (*(cell as *const ClassFlameTurret_89_SyncCell<BuildingTypeClass> as *mut ClassFlameTurret_89_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassConst_90_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassConst_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassConst_90_SyncCell<T> {}
unsafe impl<T> Send for ClassConst_90_SyncCell<T> {}

unsafe fn __static_init_ClassConst_90() -> ClassConst_90_SyncCell<BuildingTypeClass> {
    ClassConst_90_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ListFactory_67_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassConst_90: std::sync::OnceLock<ClassConst_90_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassConst_90_get() -> &'static BuildingTypeClass {
    &ClassConst_90.get_or_init(|| unsafe { __static_init_ClassConst_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassConst_90_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassConst_90.get_or_init(|| unsafe { __static_init_ClassConst_90() });
    &mut (*(cell as *const ClassConst_90_SyncCell<BuildingTypeClass> as *mut ClassConst_90_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassFakeConst_91_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassFakeConst_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassFakeConst_91_SyncCell<T> {}
unsafe impl<T> Send for ClassFakeConst_91_SyncCell<T> {}

unsafe fn __static_init_ClassFakeConst_91() -> ClassFakeConst_91_SyncCell<BuildingTypeClass> {
    ClassFakeConst_91_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ListFactory_67_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassFakeConst_91: std::sync::OnceLock<ClassFakeConst_91_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassFakeConst_91_get() -> &'static BuildingTypeClass {
    &ClassFakeConst_91.get_or_init(|| unsafe { __static_init_ClassFakeConst_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassFakeConst_91_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassFakeConst_91.get_or_init(|| unsafe { __static_init_ClassFakeConst_91() });
    &mut (*(cell as *const ClassFakeConst_91_SyncCell<BuildingTypeClass> as *mut ClassFakeConst_91_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassFakeWeapon_92_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassFakeWeapon_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassFakeWeapon_92_SyncCell<T> {}
unsafe impl<T> Send for ClassFakeWeapon_92_SyncCell<T> {}

unsafe fn __static_init_ClassFakeWeapon_92() -> ClassFakeWeapon_92_SyncCell<BuildingTypeClass> {
    ClassFakeWeapon_92_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ExitWeap_39_get_mut()).as_ptr(),
                (*ListWeap_60_get_mut()).as_ptr(),
                (*OListWeap_69_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassFakeWeapon_92: std::sync::OnceLock<ClassFakeWeapon_92_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassFakeWeapon_92_get() -> &'static BuildingTypeClass {
    &ClassFakeWeapon_92.get_or_init(|| unsafe { __static_init_ClassFakeWeapon_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassFakeWeapon_92_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassFakeWeapon_92.get_or_init(|| unsafe { __static_init_ClassFakeWeapon_92() });
    &mut (*(cell as *const ClassFakeWeapon_92_SyncCell<BuildingTypeClass> as *mut ClassFakeWeapon_92_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassRefinery_93_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassRefinery_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassRefinery_93_SyncCell<T> {}
unsafe impl<T> Send for ClassRefinery_93_SyncCell<T> {}

unsafe fn __static_init_ClassRefinery_93() -> ClassRefinery_93_SyncCell<BuildingTypeClass> {
    ClassRefinery_93_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List010111100_44_get_mut()).as_ptr(),
                (*List101000011_47_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassRefinery_93: std::sync::OnceLock<ClassRefinery_93_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassRefinery_93_get() -> &'static BuildingTypeClass {
    &ClassRefinery_93.get_or_init(|| unsafe { __static_init_ClassRefinery_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassRefinery_93_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassRefinery_93.get_or_init(|| unsafe { __static_init_ClassRefinery_93() });
    &mut (*(cell as *const ClassRefinery_93_SyncCell<BuildingTypeClass> as *mut ClassRefinery_93_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassStorage_94_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassStorage_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassStorage_94_SyncCell<T> {}
unsafe impl<T> Send for ClassStorage_94_SyncCell<T> {}

unsafe fn __static_init_ClassStorage_94() -> ClassStorage_94_SyncCell<BuildingTypeClass> {
    ClassStorage_94_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*StoreList_66_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassStorage_94: std::sync::OnceLock<ClassStorage_94_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassStorage_94_get() -> &'static BuildingTypeClass {
    &ClassStorage_94.get_or_init(|| unsafe { __static_init_ClassStorage_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassStorage_94_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassStorage_94.get_or_init(|| unsafe { __static_init_ClassStorage_94() });
    &mut (*(cell as *const ClassStorage_94_SyncCell<BuildingTypeClass> as *mut ClassStorage_94_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassHelipad_95_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassHelipad_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassHelipad_95_SyncCell<T> {}
unsafe impl<T> Send for ClassHelipad_95_SyncCell<T> {}

unsafe fn __static_init_ClassHelipad_95() -> ClassHelipad_95_SyncCell<BuildingTypeClass> {
    ClassHelipad_95_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List2_57_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassHelipad_95: std::sync::OnceLock<ClassHelipad_95_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassHelipad_95_get() -> &'static BuildingTypeClass {
    &ClassHelipad_95.get_or_init(|| unsafe { __static_init_ClassHelipad_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassHelipad_95_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassHelipad_95.get_or_init(|| unsafe { __static_init_ClassHelipad_95() });
    &mut (*(cell as *const ClassHelipad_95_SyncCell<BuildingTypeClass> as *mut ClassHelipad_95_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassCommand_96_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassCommand_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassCommand_96_SyncCell<T> {}
unsafe impl<T> Send for ClassCommand_96_SyncCell<T> {}

unsafe fn __static_init_ClassCommand_96() -> ClassCommand_96_SyncCell<BuildingTypeClass> {
    ClassCommand_96_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ComList_40_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassCommand_96: std::sync::OnceLock<ClassCommand_96_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassCommand_96_get() -> &'static BuildingTypeClass {
    &ClassCommand_96.get_or_init(|| unsafe { __static_init_ClassCommand_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassCommand_96_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassCommand_96.get_or_init(|| unsafe { __static_init_ClassCommand_96() });
    &mut (*(cell as *const ClassCommand_96_SyncCell<BuildingTypeClass> as *mut ClassCommand_96_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassGapGenerator_97_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassGapGenerator_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassGapGenerator_97_SyncCell<T> {}
unsafe impl<T> Send for ClassGapGenerator_97_SyncCell<T> {}

unsafe fn __static_init_ClassGapGenerator_97() -> ClassGapGenerator_97_SyncCell<BuildingTypeClass> {
    ClassGapGenerator_97_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List0010_42_get_mut()).as_ptr(),
                (*List1_52_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassGapGenerator_97: std::sync::OnceLock<ClassGapGenerator_97_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassGapGenerator_97_get() -> &'static BuildingTypeClass {
    &ClassGapGenerator_97.get_or_init(|| unsafe { __static_init_ClassGapGenerator_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassGapGenerator_97_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassGapGenerator_97.get_or_init(|| unsafe { __static_init_ClassGapGenerator_97() });
    &mut (*(cell as *const ClassGapGenerator_97_SyncCell<BuildingTypeClass> as *mut ClassGapGenerator_97_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassSAM_98_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassSAM_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassSAM_98_SyncCell<T> {}
unsafe impl<T> Send for ClassSAM_98_SyncCell<T> {}

unsafe fn __static_init_ClassSAM_98() -> ClassSAM_98_SyncCell<BuildingTypeClass> {
    ClassSAM_98_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List21_53_get_mut()).as_ptr(),
                (*OListSAM_62_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassSAM_98: std::sync::OnceLock<ClassSAM_98_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassSAM_98_get() -> &'static BuildingTypeClass {
    &ClassSAM_98.get_or_init(|| unsafe { __static_init_ClassSAM_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassSAM_98_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassSAM_98.get_or_init(|| unsafe { __static_init_ClassSAM_98() });
    &mut (*(cell as *const ClassSAM_98_SyncCell<BuildingTypeClass> as *mut ClassSAM_98_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassMissileSilo_99_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassMissileSilo_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassMissileSilo_99_SyncCell<T> {}
unsafe impl<T> Send for ClassMissileSilo_99_SyncCell<T> {}

unsafe fn __static_init_ClassMissileSilo_99() -> ClassMissileSilo_99_SyncCell<BuildingTypeClass> {
    ClassMissileSilo_99_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List21_53_get_mut()).as_ptr(),
                (*OListSAM_62_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassMissileSilo_99: std::sync::OnceLock<ClassMissileSilo_99_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassMissileSilo_99_get() -> &'static BuildingTypeClass {
    &ClassMissileSilo_99.get_or_init(|| unsafe { __static_init_ClassMissileSilo_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassMissileSilo_99_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassMissileSilo_99.get_or_init(|| unsafe { __static_init_ClassMissileSilo_99() });
    &mut (*(cell as *const ClassMissileSilo_99_SyncCell<BuildingTypeClass> as *mut ClassMissileSilo_99_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassAirStrip_100_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassAirStrip_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassAirStrip_100_SyncCell<T> {}
unsafe impl<T> Send for ClassAirStrip_100_SyncCell<T> {}

unsafe fn __static_init_ClassAirStrip_100() -> ClassAirStrip_100_SyncCell<BuildingTypeClass> {
    ClassAirStrip_100_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List32_58_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassAirStrip_100: std::sync::OnceLock<ClassAirStrip_100_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassAirStrip_100_get() -> &'static BuildingTypeClass {
    &ClassAirStrip_100.get_or_init(|| unsafe { __static_init_ClassAirStrip_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassAirStrip_100_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassAirStrip_100.get_or_init(|| unsafe { __static_init_ClassAirStrip_100() });
    &mut (*(cell as *const ClassAirStrip_100_SyncCell<BuildingTypeClass> as *mut ClassAirStrip_100_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassPower_101_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassPower_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassPower_101_SyncCell<T> {}
unsafe impl<T> Send for ClassPower_101_SyncCell<T> {}

unsafe fn __static_init_ClassPower_101() -> ClassPower_101_SyncCell<BuildingTypeClass> {
    ClassPower_101_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List22_54_get_mut()).as_ptr(),
                (*List22_1100_56_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassPower_101: std::sync::OnceLock<ClassPower_101_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassPower_101_get() -> &'static BuildingTypeClass {
    &ClassPower_101.get_or_init(|| unsafe { __static_init_ClassPower_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassPower_101_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassPower_101.get_or_init(|| unsafe { __static_init_ClassPower_101() });
    &mut (*(cell as *const ClassPower_101_SyncCell<BuildingTypeClass> as *mut ClassPower_101_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassAdvancedPower_102_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassAdvancedPower_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassAdvancedPower_102_SyncCell<T> {}
unsafe impl<T> Send for ClassAdvancedPower_102_SyncCell<T> {}

unsafe fn __static_init_ClassAdvancedPower_102() -> ClassAdvancedPower_102_SyncCell<BuildingTypeClass> {
    ClassAdvancedPower_102_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List000111111_41_get_mut()).as_ptr(),
                (*OListTmpl_72_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassAdvancedPower_102: std::sync::OnceLock<ClassAdvancedPower_102_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassAdvancedPower_102_get() -> &'static BuildingTypeClass {
    &ClassAdvancedPower_102.get_or_init(|| unsafe { __static_init_ClassAdvancedPower_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassAdvancedPower_102_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassAdvancedPower_102.get_or_init(|| unsafe { __static_init_ClassAdvancedPower_102() });
    &mut (*(cell as *const ClassAdvancedPower_102_SyncCell<BuildingTypeClass> as *mut ClassAdvancedPower_102_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassSovietTech_103_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassSovietTech_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassSovietTech_103_SyncCell<T> {}
unsafe impl<T> Send for ClassSovietTech_103_SyncCell<T> {}

unsafe fn __static_init_ClassSovietTech_103() -> ClassSovietTech_103_SyncCell<BuildingTypeClass> {
    ClassSovietTech_103_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List000111111_41_get_mut()).as_ptr(),
                (*OListTmpl_72_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassSovietTech_103: std::sync::OnceLock<ClassSovietTech_103_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassSovietTech_103_get() -> &'static BuildingTypeClass {
    &ClassSovietTech_103.get_or_init(|| unsafe { __static_init_ClassSovietTech_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassSovietTech_103_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassSovietTech_103.get_or_init(|| unsafe { __static_init_ClassSovietTech_103() });
    &mut (*(cell as *const ClassSovietTech_103_SyncCell<BuildingTypeClass> as *mut ClassSovietTech_103_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassHospital_104_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassHospital_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassHospital_104_SyncCell<T> {}
unsafe impl<T> Send for ClassHospital_104_SyncCell<T> {}

unsafe fn __static_init_ClassHospital_104() -> ClassHospital_104_SyncCell<BuildingTypeClass> {
    ClassHospital_104_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List2_57_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassHospital_104: std::sync::OnceLock<ClassHospital_104_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassHospital_104_get() -> &'static BuildingTypeClass {
    &ClassHospital_104.get_or_init(|| unsafe { __static_init_ClassHospital_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassHospital_104_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassHospital_104.get_or_init(|| unsafe { __static_init_ClassHospital_104() });
    &mut (*(cell as *const ClassHospital_104_SyncCell<BuildingTypeClass> as *mut ClassHospital_104_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassBioLab_105_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassBioLab_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassBioLab_105_SyncCell<T> {}
unsafe impl<T> Send for ClassBioLab_105_SyncCell<T> {}

unsafe fn __static_init_ClassBioLab_105() -> ClassBioLab_105_SyncCell<BuildingTypeClass> {
    ClassBioLab_105_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List2_57_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassBioLab_105: std::sync::OnceLock<ClassBioLab_105_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassBioLab_105_get() -> &'static BuildingTypeClass {
    &ClassBioLab_105.get_or_init(|| unsafe { __static_init_ClassBioLab_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassBioLab_105_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassBioLab_105.get_or_init(|| unsafe { __static_init_ClassBioLab_105() });
    &mut (*(cell as *const ClassBioLab_105_SyncCell<BuildingTypeClass> as *mut ClassBioLab_105_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassBarracks_106_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassBarracks_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassBarracks_106_SyncCell<T> {}
unsafe impl<T> Send for ClassBarracks_106_SyncCell<T> {}

unsafe fn __static_init_ClassBarracks_106() -> ClassBarracks_106_SyncCell<BuildingTypeClass> {
    ClassBarracks_106_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ExitPyle_37_get_mut()).as_ptr(),
                (*List22_54_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassBarracks_106: std::sync::OnceLock<ClassBarracks_106_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassBarracks_106_get() -> &'static BuildingTypeClass {
    &ClassBarracks_106.get_or_init(|| unsafe { __static_init_ClassBarracks_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassBarracks_106_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassBarracks_106.get_or_init(|| unsafe { __static_init_ClassBarracks_106() });
    &mut (*(cell as *const ClassBarracks_106_SyncCell<BuildingTypeClass> as *mut ClassBarracks_106_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassTent_107_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassTent_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassTent_107_SyncCell<T> {}
unsafe impl<T> Send for ClassTent_107_SyncCell<T> {}

unsafe fn __static_init_ClassTent_107() -> ClassTent_107_SyncCell<BuildingTypeClass> {
    ClassTent_107_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ExitPyle_37_get_mut()).as_ptr(),
                (*List22_54_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassTent_107: std::sync::OnceLock<ClassTent_107_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassTent_107_get() -> &'static BuildingTypeClass {
    &ClassTent_107.get_or_init(|| unsafe { __static_init_ClassTent_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassTent_107_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassTent_107.get_or_init(|| unsafe { __static_init_ClassTent_107() });
    &mut (*(cell as *const ClassTent_107_SyncCell<BuildingTypeClass> as *mut ClassTent_107_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassKennel_108_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassKennel_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassKennel_108_SyncCell<T> {}
unsafe impl<T> Send for ClassKennel_108_SyncCell<T> {}

unsafe fn __static_init_ClassKennel_108() -> ClassKennel_108_SyncCell<BuildingTypeClass> {
    ClassKennel_108_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassKennel_108: std::sync::OnceLock<ClassKennel_108_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassKennel_108_get() -> &'static BuildingTypeClass {
    &ClassKennel_108.get_or_init(|| unsafe { __static_init_ClassKennel_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassKennel_108_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassKennel_108.get_or_init(|| unsafe { __static_init_ClassKennel_108() });
    &mut (*(cell as *const ClassKennel_108_SyncCell<BuildingTypeClass> as *mut ClassKennel_108_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassFakeShipYard_109_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassFakeShipYard_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassFakeShipYard_109_SyncCell<T> {}
unsafe impl<T> Send for ClassFakeShipYard_109_SyncCell<T> {}

unsafe fn __static_init_ClassFakeShipYard_109() -> ClassFakeShipYard_109_SyncCell<BuildingTypeClass> {
    ClassFakeShipYard_109_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ExitWeap_39_get_mut()).as_ptr(),
                (*ListSPen_63_get_mut()).as_ptr(),
                (*OListSPen_64_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassFakeShipYard_109: std::sync::OnceLock<ClassFakeShipYard_109_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassFakeShipYard_109_get() -> &'static BuildingTypeClass {
    &ClassFakeShipYard_109.get_or_init(|| unsafe { __static_init_ClassFakeShipYard_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassFakeShipYard_109_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassFakeShipYard_109.get_or_init(|| unsafe { __static_init_ClassFakeShipYard_109() });
    &mut (*(cell as *const ClassFakeShipYard_109_SyncCell<BuildingTypeClass> as *mut ClassFakeShipYard_109_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassFakeSubPen_110_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassFakeSubPen_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassFakeSubPen_110_SyncCell<T> {}
unsafe impl<T> Send for ClassFakeSubPen_110_SyncCell<T> {}

unsafe fn __static_init_ClassFakeSubPen_110() -> ClassFakeSubPen_110_SyncCell<BuildingTypeClass> {
    ClassFakeSubPen_110_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ExitSub_38_get_mut()).as_ptr(),
                (*ListSPen_63_get_mut()).as_ptr(),
                (*OListSPen_64_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassFakeSubPen_110: std::sync::OnceLock<ClassFakeSubPen_110_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassFakeSubPen_110_get() -> &'static BuildingTypeClass {
    &ClassFakeSubPen_110.get_or_init(|| unsafe { __static_init_ClassFakeSubPen_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassFakeSubPen_110_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassFakeSubPen_110.get_or_init(|| unsafe { __static_init_ClassFakeSubPen_110() });
    &mut (*(cell as *const ClassFakeSubPen_110_SyncCell<BuildingTypeClass> as *mut ClassFakeSubPen_110_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassFakeCommand_111_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassFakeCommand_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassFakeCommand_111_SyncCell<T> {}
unsafe impl<T> Send for ClassFakeCommand_111_SyncCell<T> {}

unsafe fn __static_init_ClassFakeCommand_111() -> ClassFakeCommand_111_SyncCell<BuildingTypeClass> {
    ClassFakeCommand_111_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ComList_40_get_mut()).as_ptr(),
                (*OComList_70_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassFakeCommand_111: std::sync::OnceLock<ClassFakeCommand_111_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassFakeCommand_111_get() -> &'static BuildingTypeClass {
    &ClassFakeCommand_111.get_or_init(|| unsafe { __static_init_ClassFakeCommand_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassFakeCommand_111_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassFakeCommand_111.get_or_init(|| unsafe { __static_init_ClassFakeCommand_111() });
    &mut (*(cell as *const ClassFakeCommand_111_SyncCell<BuildingTypeClass> as *mut ClassFakeCommand_111_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassRepair_112_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassRepair_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassRepair_112_SyncCell<T> {}
unsafe impl<T> Send for ClassRepair_112_SyncCell<T> {}

unsafe fn __static_init_ClassRepair_112() -> ClassRepair_112_SyncCell<BuildingTypeClass> {
    ClassRepair_112_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ListFix_59_get_mut()).as_ptr(),
                (*OListFix_68_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassRepair_112: std::sync::OnceLock<ClassRepair_112_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassRepair_112_get() -> &'static BuildingTypeClass {
    &ClassRepair_112.get_or_init(|| unsafe { __static_init_ClassRepair_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassRepair_112_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassRepair_112.get_or_init(|| unsafe { __static_init_ClassRepair_112() });
    &mut (*(cell as *const ClassRepair_112_SyncCell<BuildingTypeClass> as *mut ClassRepair_112_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV01_113_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV01_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV01_113_SyncCell<T> {}
unsafe impl<T> Send for ClassV01_113_SyncCell<T> {}

unsafe fn __static_init_ClassV01_113() -> ClassV01_113_SyncCell<BuildingTypeClass> {
    ClassV01_113_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List0011_43_get_mut()).as_ptr(),
                (*List1100_48_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV01_113: std::sync::OnceLock<ClassV01_113_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV01_113_get() -> &'static BuildingTypeClass {
    &ClassV01_113.get_or_init(|| unsafe { __static_init_ClassV01_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV01_113_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV01_113.get_or_init(|| unsafe { __static_init_ClassV01_113() });
    &mut (*(cell as *const ClassV01_113_SyncCell<BuildingTypeClass> as *mut ClassV01_113_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV02_114_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV02_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV02_114_SyncCell<T> {}
unsafe impl<T> Send for ClassV02_114_SyncCell<T> {}

unsafe fn __static_init_ClassV02_114() -> ClassV02_114_SyncCell<BuildingTypeClass> {
    ClassV02_114_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List0011_43_get_mut()).as_ptr(),
                (*List1100_48_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV02_114: std::sync::OnceLock<ClassV02_114_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV02_114_get() -> &'static BuildingTypeClass {
    &ClassV02_114.get_or_init(|| unsafe { __static_init_ClassV02_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV02_114_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV02_114.get_or_init(|| unsafe { __static_init_ClassV02_114() });
    &mut (*(cell as *const ClassV02_114_SyncCell<BuildingTypeClass> as *mut ClassV02_114_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV03_115_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV03_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV03_115_SyncCell<T> {}
unsafe impl<T> Send for ClassV03_115_SyncCell<T> {}

unsafe fn __static_init_ClassV03_115() -> ClassV03_115_SyncCell<BuildingTypeClass> {
    ClassV03_115_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List0111_45_get_mut()).as_ptr(),
                (*List1000_46_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV03_115: std::sync::OnceLock<ClassV03_115_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV03_115_get() -> &'static BuildingTypeClass {
    &ClassV03_115.get_or_init(|| unsafe { __static_init_ClassV03_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV03_115_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV03_115.get_or_init(|| unsafe { __static_init_ClassV03_115() });
    &mut (*(cell as *const ClassV03_115_SyncCell<BuildingTypeClass> as *mut ClassV03_115_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV04_116_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV04_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV04_116_SyncCell<T> {}
unsafe impl<T> Send for ClassV04_116_SyncCell<T> {}

unsafe fn __static_init_ClassV04_116() -> ClassV04_116_SyncCell<BuildingTypeClass> {
    ClassV04_116_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List0011_43_get_mut()).as_ptr(),
                (*List1100_48_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV04_116: std::sync::OnceLock<ClassV04_116_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV04_116_get() -> &'static BuildingTypeClass {
    &ClassV04_116.get_or_init(|| unsafe { __static_init_ClassV04_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV04_116_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV04_116.get_or_init(|| unsafe { __static_init_ClassV04_116() });
    &mut (*(cell as *const ClassV04_116_SyncCell<BuildingTypeClass> as *mut ClassV04_116_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV05_117_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV05_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV05_117_SyncCell<T> {}
unsafe impl<T> Send for ClassV05_117_SyncCell<T> {}

unsafe fn __static_init_ClassV05_117() -> ClassV05_117_SyncCell<BuildingTypeClass> {
    ClassV05_117_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List11_50_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV05_117: std::sync::OnceLock<ClassV05_117_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV05_117_get() -> &'static BuildingTypeClass {
    &ClassV05_117.get_or_init(|| unsafe { __static_init_ClassV05_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV05_117_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV05_117.get_or_init(|| unsafe { __static_init_ClassV05_117() });
    &mut (*(cell as *const ClassV05_117_SyncCell<BuildingTypeClass> as *mut ClassV05_117_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV06_118_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV06_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV06_118_SyncCell<T> {}
unsafe impl<T> Send for ClassV06_118_SyncCell<T> {}

unsafe fn __static_init_ClassV06_118() -> ClassV06_118_SyncCell<BuildingTypeClass> {
    ClassV06_118_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List11_50_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV06_118: std::sync::OnceLock<ClassV06_118_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV06_118_get() -> &'static BuildingTypeClass {
    &ClassV06_118.get_or_init(|| unsafe { __static_init_ClassV06_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV06_118_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV06_118.get_or_init(|| unsafe { __static_init_ClassV06_118() });
    &mut (*(cell as *const ClassV06_118_SyncCell<BuildingTypeClass> as *mut ClassV06_118_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV07_119_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV07_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV07_119_SyncCell<T> {}
unsafe impl<T> Send for ClassV07_119_SyncCell<T> {}

unsafe fn __static_init_ClassV07_119() -> ClassV07_119_SyncCell<BuildingTypeClass> {
    ClassV07_119_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List11_50_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV07_119: std::sync::OnceLock<ClassV07_119_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV07_119_get() -> &'static BuildingTypeClass {
    &ClassV07_119.get_or_init(|| unsafe { __static_init_ClassV07_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV07_119_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV07_119.get_or_init(|| unsafe { __static_init_ClassV07_119() });
    &mut (*(cell as *const ClassV07_119_SyncCell<BuildingTypeClass> as *mut ClassV07_119_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV08_120_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV08_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV08_120_SyncCell<T> {}
unsafe impl<T> Send for ClassV08_120_SyncCell<T> {}

unsafe fn __static_init_ClassV08_120() -> ClassV08_120_SyncCell<BuildingTypeClass> {
    ClassV08_120_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV08_120: std::sync::OnceLock<ClassV08_120_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV08_120_get() -> &'static BuildingTypeClass {
    &ClassV08_120.get_or_init(|| unsafe { __static_init_ClassV08_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV08_120_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV08_120.get_or_init(|| unsafe { __static_init_ClassV08_120() });
    &mut (*(cell as *const ClassV08_120_SyncCell<BuildingTypeClass> as *mut ClassV08_120_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV09_121_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV09_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV09_121_SyncCell<T> {}
unsafe impl<T> Send for ClassV09_121_SyncCell<T> {}

unsafe fn __static_init_ClassV09_121() -> ClassV09_121_SyncCell<BuildingTypeClass> {
    ClassV09_121_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV09_121: std::sync::OnceLock<ClassV09_121_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV09_121_get() -> &'static BuildingTypeClass {
    &ClassV09_121.get_or_init(|| unsafe { __static_init_ClassV09_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV09_121_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV09_121.get_or_init(|| unsafe { __static_init_ClassV09_121() });
    &mut (*(cell as *const ClassV09_121_SyncCell<BuildingTypeClass> as *mut ClassV09_121_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV10_122_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV10_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV10_122_SyncCell<T> {}
unsafe impl<T> Send for ClassV10_122_SyncCell<T> {}

unsafe fn __static_init_ClassV10_122() -> ClassV10_122_SyncCell<BuildingTypeClass> {
    ClassV10_122_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV10_122: std::sync::OnceLock<ClassV10_122_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV10_122_get() -> &'static BuildingTypeClass {
    &ClassV10_122.get_or_init(|| unsafe { __static_init_ClassV10_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV10_122_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV10_122.get_or_init(|| unsafe { __static_init_ClassV10_122() });
    &mut (*(cell as *const ClassV10_122_SyncCell<BuildingTypeClass> as *mut ClassV10_122_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV11_123_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV11_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV11_123_SyncCell<T> {}
unsafe impl<T> Send for ClassV11_123_SyncCell<T> {}

unsafe fn __static_init_ClassV11_123() -> ClassV11_123_SyncCell<BuildingTypeClass> {
    ClassV11_123_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV11_123: std::sync::OnceLock<ClassV11_123_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV11_123_get() -> &'static BuildingTypeClass {
    &ClassV11_123.get_or_init(|| unsafe { __static_init_ClassV11_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV11_123_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV11_123.get_or_init(|| unsafe { __static_init_ClassV11_123() });
    &mut (*(cell as *const ClassV11_123_SyncCell<BuildingTypeClass> as *mut ClassV11_123_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV12_124_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV12_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV12_124_SyncCell<T> {}
unsafe impl<T> Send for ClassV12_124_SyncCell<T> {}

unsafe fn __static_init_ClassV12_124() -> ClassV12_124_SyncCell<BuildingTypeClass> {
    ClassV12_124_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV12_124: std::sync::OnceLock<ClassV12_124_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV12_124_get() -> &'static BuildingTypeClass {
    &ClassV12_124.get_or_init(|| unsafe { __static_init_ClassV12_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV12_124_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV12_124.get_or_init(|| unsafe { __static_init_ClassV12_124() });
    &mut (*(cell as *const ClassV12_124_SyncCell<BuildingTypeClass> as *mut ClassV12_124_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV13_125_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV13_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV13_125_SyncCell<T> {}
unsafe impl<T> Send for ClassV13_125_SyncCell<T> {}

unsafe fn __static_init_ClassV13_125() -> ClassV13_125_SyncCell<BuildingTypeClass> {
    ClassV13_125_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV13_125: std::sync::OnceLock<ClassV13_125_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV13_125_get() -> &'static BuildingTypeClass {
    &ClassV13_125.get_or_init(|| unsafe { __static_init_ClassV13_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV13_125_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV13_125.get_or_init(|| unsafe { __static_init_ClassV13_125() });
    &mut (*(cell as *const ClassV13_125_SyncCell<BuildingTypeClass> as *mut ClassV13_125_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV14_126_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV14_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV14_126_SyncCell<T> {}
unsafe impl<T> Send for ClassV14_126_SyncCell<T> {}

unsafe fn __static_init_ClassV14_126() -> ClassV14_126_SyncCell<BuildingTypeClass> {
    ClassV14_126_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV14_126: std::sync::OnceLock<ClassV14_126_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV14_126_get() -> &'static BuildingTypeClass {
    &ClassV14_126.get_or_init(|| unsafe { __static_init_ClassV14_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV14_126_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV14_126.get_or_init(|| unsafe { __static_init_ClassV14_126() });
    &mut (*(cell as *const ClassV14_126_SyncCell<BuildingTypeClass> as *mut ClassV14_126_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV15_127_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV15_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV15_127_SyncCell<T> {}
unsafe impl<T> Send for ClassV15_127_SyncCell<T> {}

unsafe fn __static_init_ClassV15_127() -> ClassV15_127_SyncCell<BuildingTypeClass> {
    ClassV15_127_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV15_127: std::sync::OnceLock<ClassV15_127_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV15_127_get() -> &'static BuildingTypeClass {
    &ClassV15_127.get_or_init(|| unsafe { __static_init_ClassV15_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV15_127_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV15_127.get_or_init(|| unsafe { __static_init_ClassV15_127() });
    &mut (*(cell as *const ClassV15_127_SyncCell<BuildingTypeClass> as *mut ClassV15_127_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV16_128_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV16_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV16_128_SyncCell<T> {}
unsafe impl<T> Send for ClassV16_128_SyncCell<T> {}

unsafe fn __static_init_ClassV16_128() -> ClassV16_128_SyncCell<BuildingTypeClass> {
    ClassV16_128_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV16_128: std::sync::OnceLock<ClassV16_128_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV16_128_get() -> &'static BuildingTypeClass {
    &ClassV16_128.get_or_init(|| unsafe { __static_init_ClassV16_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV16_128_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV16_128.get_or_init(|| unsafe { __static_init_ClassV16_128() });
    &mut (*(cell as *const ClassV16_128_SyncCell<BuildingTypeClass> as *mut ClassV16_128_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV17_129_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV17_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV17_129_SyncCell<T> {}
unsafe impl<T> Send for ClassV17_129_SyncCell<T> {}

unsafe fn __static_init_ClassV17_129() -> ClassV17_129_SyncCell<BuildingTypeClass> {
    ClassV17_129_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV17_129: std::sync::OnceLock<ClassV17_129_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV17_129_get() -> &'static BuildingTypeClass {
    &ClassV17_129.get_or_init(|| unsafe { __static_init_ClassV17_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV17_129_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV17_129.get_or_init(|| unsafe { __static_init_ClassV17_129() });
    &mut (*(cell as *const ClassV17_129_SyncCell<BuildingTypeClass> as *mut ClassV17_129_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV18_130_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV18_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV18_130_SyncCell<T> {}
unsafe impl<T> Send for ClassV18_130_SyncCell<T> {}

unsafe fn __static_init_ClassV18_130() -> ClassV18_130_SyncCell<BuildingTypeClass> {
    ClassV18_130_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV18_130: std::sync::OnceLock<ClassV18_130_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV18_130_get() -> &'static BuildingTypeClass {
    &ClassV18_130.get_or_init(|| unsafe { __static_init_ClassV18_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV18_130_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV18_130.get_or_init(|| unsafe { __static_init_ClassV18_130() });
    &mut (*(cell as *const ClassV18_130_SyncCell<BuildingTypeClass> as *mut ClassV18_130_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV19_131_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV19_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV19_131_SyncCell<T> {}
unsafe impl<T> Send for ClassV19_131_SyncCell<T> {}

unsafe fn __static_init_ClassV19_131() -> ClassV19_131_SyncCell<BuildingTypeClass> {
    ClassV19_131_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV19_131: std::sync::OnceLock<ClassV19_131_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV19_131_get() -> &'static BuildingTypeClass {
    &ClassV19_131.get_or_init(|| unsafe { __static_init_ClassV19_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV19_131_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV19_131.get_or_init(|| unsafe { __static_init_ClassV19_131() });
    &mut (*(cell as *const ClassV19_131_SyncCell<BuildingTypeClass> as *mut ClassV19_131_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV20_132_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV20_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV20_132_SyncCell<T> {}
unsafe impl<T> Send for ClassV20_132_SyncCell<T> {}

unsafe fn __static_init_ClassV20_132() -> ClassV20_132_SyncCell<BuildingTypeClass> {
    ClassV20_132_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List0011_43_get_mut()).as_ptr(),
                (*List1100_48_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV20_132: std::sync::OnceLock<ClassV20_132_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV20_132_get() -> &'static BuildingTypeClass {
    &ClassV20_132.get_or_init(|| unsafe { __static_init_ClassV20_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV20_132_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV20_132.get_or_init(|| unsafe { __static_init_ClassV20_132() });
    &mut (*(cell as *const ClassV20_132_SyncCell<BuildingTypeClass> as *mut ClassV20_132_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV21_133_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV21_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV21_133_SyncCell<T> {}
unsafe impl<T> Send for ClassV21_133_SyncCell<T> {}

unsafe fn __static_init_ClassV21_133() -> ClassV21_133_SyncCell<BuildingTypeClass> {
    ClassV21_133_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1101_49_get_mut()).as_ptr(),
                (*List0010_42_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV21_133: std::sync::OnceLock<ClassV21_133_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV21_133_get() -> &'static BuildingTypeClass {
    &ClassV21_133.get_or_init(|| unsafe { __static_init_ClassV21_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV21_133_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV21_133.get_or_init(|| unsafe { __static_init_ClassV21_133() });
    &mut (*(cell as *const ClassV21_133_SyncCell<BuildingTypeClass> as *mut ClassV21_133_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV22_134_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV22_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV22_134_SyncCell<T> {}
unsafe impl<T> Send for ClassV22_134_SyncCell<T> {}

unsafe fn __static_init_ClassV22_134() -> ClassV22_134_SyncCell<BuildingTypeClass> {
    ClassV22_134_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List11_50_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV22_134: std::sync::OnceLock<ClassV22_134_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV22_134_get() -> &'static BuildingTypeClass {
    &ClassV22_134.get_or_init(|| unsafe { __static_init_ClassV22_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV22_134_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV22_134.get_or_init(|| unsafe { __static_init_ClassV22_134() });
    &mut (*(cell as *const ClassV22_134_SyncCell<BuildingTypeClass> as *mut ClassV22_134_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV23_135_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV23_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV23_135_SyncCell<T> {}
unsafe impl<T> Send for ClassV23_135_SyncCell<T> {}

unsafe fn __static_init_ClassV23_135() -> ClassV23_135_SyncCell<BuildingTypeClass> {
    ClassV23_135_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV23_135: std::sync::OnceLock<ClassV23_135_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV23_135_get() -> &'static BuildingTypeClass {
    &ClassV23_135.get_or_init(|| unsafe { __static_init_ClassV23_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV23_135_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV23_135.get_or_init(|| unsafe { __static_init_ClassV23_135() });
    &mut (*(cell as *const ClassV23_135_SyncCell<BuildingTypeClass> as *mut ClassV23_135_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV24_136_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV24_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV24_136_SyncCell<T> {}
unsafe impl<T> Send for ClassV24_136_SyncCell<T> {}

unsafe fn __static_init_ClassV24_136() -> ClassV24_136_SyncCell<BuildingTypeClass> {
    ClassV24_136_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List0011_43_get_mut()).as_ptr(),
                (*List1100_48_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV24_136: std::sync::OnceLock<ClassV24_136_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV24_136_get() -> &'static BuildingTypeClass {
    &ClassV24_136.get_or_init(|| unsafe { __static_init_ClassV24_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV24_136_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV24_136.get_or_init(|| unsafe { __static_init_ClassV24_136() });
    &mut (*(cell as *const ClassV24_136_SyncCell<BuildingTypeClass> as *mut ClassV24_136_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV25_137_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV25_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV25_137_SyncCell<T> {}
unsafe impl<T> Send for ClassV25_137_SyncCell<T> {}

unsafe fn __static_init_ClassV25_137() -> ClassV25_137_SyncCell<BuildingTypeClass> {
    ClassV25_137_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List0111_45_get_mut()).as_ptr(),
                (*List1000_46_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV25_137: std::sync::OnceLock<ClassV25_137_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV25_137_get() -> &'static BuildingTypeClass {
    &ClassV25_137.get_or_init(|| unsafe { __static_init_ClassV25_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV25_137_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV25_137.get_or_init(|| unsafe { __static_init_ClassV25_137() });
    &mut (*(cell as *const ClassV25_137_SyncCell<BuildingTypeClass> as *mut ClassV25_137_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV26_138_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV26_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV26_138_SyncCell<T> {}
unsafe impl<T> Send for ClassV26_138_SyncCell<T> {}

unsafe fn __static_init_ClassV26_138() -> ClassV26_138_SyncCell<BuildingTypeClass> {
    ClassV26_138_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List11_50_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV26_138: std::sync::OnceLock<ClassV26_138_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV26_138_get() -> &'static BuildingTypeClass {
    &ClassV26_138.get_or_init(|| unsafe { __static_init_ClassV26_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV26_138_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV26_138.get_or_init(|| unsafe { __static_init_ClassV26_138() });
    &mut (*(cell as *const ClassV26_138_SyncCell<BuildingTypeClass> as *mut ClassV26_138_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV27_139_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV27_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV27_139_SyncCell<T> {}
unsafe impl<T> Send for ClassV27_139_SyncCell<T> {}

unsafe fn __static_init_ClassV27_139() -> ClassV27_139_SyncCell<BuildingTypeClass> {
    ClassV27_139_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV27_139: std::sync::OnceLock<ClassV27_139_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV27_139_get() -> &'static BuildingTypeClass {
    &ClassV27_139.get_or_init(|| unsafe { __static_init_ClassV27_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV27_139_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV27_139.get_or_init(|| unsafe { __static_init_ClassV27_139() });
    &mut (*(cell as *const ClassV27_139_SyncCell<BuildingTypeClass> as *mut ClassV27_139_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV28_140_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV28_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV28_140_SyncCell<T> {}
unsafe impl<T> Send for ClassV28_140_SyncCell<T> {}

unsafe fn __static_init_ClassV28_140() -> ClassV28_140_SyncCell<BuildingTypeClass> {
    ClassV28_140_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV28_140: std::sync::OnceLock<ClassV28_140_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV28_140_get() -> &'static BuildingTypeClass {
    &ClassV28_140.get_or_init(|| unsafe { __static_init_ClassV28_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV28_140_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV28_140.get_or_init(|| unsafe { __static_init_ClassV28_140() });
    &mut (*(cell as *const ClassV28_140_SyncCell<BuildingTypeClass> as *mut ClassV28_140_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV29_141_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV29_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV29_141_SyncCell<T> {}
unsafe impl<T> Send for ClassV29_141_SyncCell<T> {}

unsafe fn __static_init_ClassV29_141() -> ClassV29_141_SyncCell<BuildingTypeClass> {
    ClassV29_141_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV29_141: std::sync::OnceLock<ClassV29_141_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV29_141_get() -> &'static BuildingTypeClass {
    &ClassV29_141.get_or_init(|| unsafe { __static_init_ClassV29_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV29_141_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV29_141.get_or_init(|| unsafe { __static_init_ClassV29_141() });
    &mut (*(cell as *const ClassV29_141_SyncCell<BuildingTypeClass> as *mut ClassV29_141_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV30_142_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV30_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV30_142_SyncCell<T> {}
unsafe impl<T> Send for ClassV30_142_SyncCell<T> {}

unsafe fn __static_init_ClassV30_142() -> ClassV30_142_SyncCell<BuildingTypeClass> {
    ClassV30_142_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List11_50_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV30_142: std::sync::OnceLock<ClassV30_142_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV30_142_get() -> &'static BuildingTypeClass {
    &ClassV30_142.get_or_init(|| unsafe { __static_init_ClassV30_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV30_142_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV30_142.get_or_init(|| unsafe { __static_init_ClassV30_142() });
    &mut (*(cell as *const ClassV30_142_SyncCell<BuildingTypeClass> as *mut ClassV30_142_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV31_143_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV31_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV31_143_SyncCell<T> {}
unsafe impl<T> Send for ClassV31_143_SyncCell<T> {}

unsafe fn __static_init_ClassV31_143() -> ClassV31_143_SyncCell<BuildingTypeClass> {
    ClassV31_143_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List11_50_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV31_143: std::sync::OnceLock<ClassV31_143_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV31_143_get() -> &'static BuildingTypeClass {
    &ClassV31_143.get_or_init(|| unsafe { __static_init_ClassV31_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV31_143_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV31_143.get_or_init(|| unsafe { __static_init_ClassV31_143() });
    &mut (*(cell as *const ClassV31_143_SyncCell<BuildingTypeClass> as *mut ClassV31_143_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV32_144_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV32_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV32_144_SyncCell<T> {}
unsafe impl<T> Send for ClassV32_144_SyncCell<T> {}

unsafe fn __static_init_ClassV32_144() -> ClassV32_144_SyncCell<BuildingTypeClass> {
    ClassV32_144_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List11_50_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV32_144: std::sync::OnceLock<ClassV32_144_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV32_144_get() -> &'static BuildingTypeClass {
    &ClassV32_144.get_or_init(|| unsafe { __static_init_ClassV32_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV32_144_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV32_144.get_or_init(|| unsafe { __static_init_ClassV32_144() });
    &mut (*(cell as *const ClassV32_144_SyncCell<BuildingTypeClass> as *mut ClassV32_144_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV33_145_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV33_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV33_145_SyncCell<T> {}
unsafe impl<T> Send for ClassV33_145_SyncCell<T> {}

unsafe fn __static_init_ClassV33_145() -> ClassV33_145_SyncCell<BuildingTypeClass> {
    ClassV33_145_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List11_50_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV33_145: std::sync::OnceLock<ClassV33_145_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV33_145_get() -> &'static BuildingTypeClass {
    &ClassV33_145.get_or_init(|| unsafe { __static_init_ClassV33_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV33_145_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV33_145.get_or_init(|| unsafe { __static_init_ClassV33_145() });
    &mut (*(cell as *const ClassV33_145_SyncCell<BuildingTypeClass> as *mut ClassV33_145_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV34_146_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV34_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV34_146_SyncCell<T> {}
unsafe impl<T> Send for ClassV34_146_SyncCell<T> {}

unsafe fn __static_init_ClassV34_146() -> ClassV34_146_SyncCell<BuildingTypeClass> {
    ClassV34_146_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV34_146: std::sync::OnceLock<ClassV34_146_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV34_146_get() -> &'static BuildingTypeClass {
    &ClassV34_146.get_or_init(|| unsafe { __static_init_ClassV34_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV34_146_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV34_146.get_or_init(|| unsafe { __static_init_ClassV34_146() });
    &mut (*(cell as *const ClassV34_146_SyncCell<BuildingTypeClass> as *mut ClassV34_146_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV35_147_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV35_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV35_147_SyncCell<T> {}
unsafe impl<T> Send for ClassV35_147_SyncCell<T> {}

unsafe fn __static_init_ClassV35_147() -> ClassV35_147_SyncCell<BuildingTypeClass> {
    ClassV35_147_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV35_147: std::sync::OnceLock<ClassV35_147_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV35_147_get() -> &'static BuildingTypeClass {
    &ClassV35_147.get_or_init(|| unsafe { __static_init_ClassV35_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV35_147_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV35_147.get_or_init(|| unsafe { __static_init_ClassV35_147() });
    &mut (*(cell as *const ClassV35_147_SyncCell<BuildingTypeClass> as *mut ClassV35_147_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV36_148_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV36_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV36_148_SyncCell<T> {}
unsafe impl<T> Send for ClassV36_148_SyncCell<T> {}

unsafe fn __static_init_ClassV36_148() -> ClassV36_148_SyncCell<BuildingTypeClass> {
    ClassV36_148_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV36_148: std::sync::OnceLock<ClassV36_148_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV36_148_get() -> &'static BuildingTypeClass {
    &ClassV36_148.get_or_init(|| unsafe { __static_init_ClassV36_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV36_148_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV36_148.get_or_init(|| unsafe { __static_init_ClassV36_148() });
    &mut (*(cell as *const ClassV36_148_SyncCell<BuildingTypeClass> as *mut ClassV36_148_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV37_149_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV37_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV37_149_SyncCell<T> {}
unsafe impl<T> Send for ClassV37_149_SyncCell<T> {}

unsafe fn __static_init_ClassV37_149() -> ClassV37_149_SyncCell<BuildingTypeClass> {
    ClassV37_149_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*ListWestwood_61_get_mut()).as_ptr(),
                (*OListWestwood_65_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV37_149: std::sync::OnceLock<ClassV37_149_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV37_149_get() -> &'static BuildingTypeClass {
    &ClassV37_149.get_or_init(|| unsafe { __static_init_ClassV37_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV37_149_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV37_149.get_or_init(|| unsafe { __static_init_ClassV37_149() });
    &mut (*(cell as *const ClassV37_149_SyncCell<BuildingTypeClass> as *mut ClassV37_149_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassMission_150_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassMission_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassMission_150_SyncCell<T> {}
unsafe impl<T> Send for ClassMission_150_SyncCell<T> {}

unsafe fn __static_init_ClassMission_150() -> ClassMission_150_SyncCell<BuildingTypeClass> {
    ClassMission_150_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List32_58_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassMission_150: std::sync::OnceLock<ClassMission_150_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassMission_150_get() -> &'static BuildingTypeClass {
    &ClassMission_150.get_or_init(|| unsafe { __static_init_ClassMission_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassMission_150_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassMission_150.get_or_init(|| unsafe { __static_init_ClassMission_150() });
    &mut (*(cell as *const ClassMission_150_SyncCell<BuildingTypeClass> as *mut ClassMission_150_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Sandbag_151_SyncCell<T>(T);
impl<T> std::ops::Deref for Sandbag_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Sandbag_151_SyncCell<T> {}
unsafe impl<T> Send for Sandbag_151_SyncCell<T> {}

unsafe fn __static_init_Sandbag_151() -> Sandbag_151_SyncCell<BuildingTypeClass> {
    Sandbag_151_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Sandbag_151: std::sync::OnceLock<Sandbag_151_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Sandbag_151_get() -> &'static BuildingTypeClass {
    &Sandbag_151.get_or_init(|| unsafe { __static_init_Sandbag_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Sandbag_151_get_mut() -> &'static mut BuildingTypeClass {
    let cell = Sandbag_151.get_or_init(|| unsafe { __static_init_Sandbag_151() });
    &mut (*(cell as *const Sandbag_151_SyncCell<BuildingTypeClass> as *mut Sandbag_151_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Cyclone_152_SyncCell<T>(T);
impl<T> std::ops::Deref for Cyclone_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Cyclone_152_SyncCell<T> {}
unsafe impl<T> Send for Cyclone_152_SyncCell<T> {}

unsafe fn __static_init_Cyclone_152() -> Cyclone_152_SyncCell<BuildingTypeClass> {
    Cyclone_152_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Cyclone_152: std::sync::OnceLock<Cyclone_152_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Cyclone_152_get() -> &'static BuildingTypeClass {
    &Cyclone_152.get_or_init(|| unsafe { __static_init_Cyclone_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Cyclone_152_get_mut() -> &'static mut BuildingTypeClass {
    let cell = Cyclone_152.get_or_init(|| unsafe { __static_init_Cyclone_152() });
    &mut (*(cell as *const Cyclone_152_SyncCell<BuildingTypeClass> as *mut Cyclone_152_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brick_153_SyncCell<T>(T);
impl<T> std::ops::Deref for Brick_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brick_153_SyncCell<T> {}
unsafe impl<T> Send for Brick_153_SyncCell<T> {}

unsafe fn __static_init_Brick_153() -> Brick_153_SyncCell<BuildingTypeClass> {
    Brick_153_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Brick_153: std::sync::OnceLock<Brick_153_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brick_153_get() -> &'static BuildingTypeClass {
    &Brick_153.get_or_init(|| unsafe { __static_init_Brick_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brick_153_get_mut() -> &'static mut BuildingTypeClass {
    let cell = Brick_153.get_or_init(|| unsafe { __static_init_Brick_153() });
    &mut (*(cell as *const Brick_153_SyncCell<BuildingTypeClass> as *mut Brick_153_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Barbwire_154_SyncCell<T>(T);
impl<T> std::ops::Deref for Barbwire_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Barbwire_154_SyncCell<T> {}
unsafe impl<T> Send for Barbwire_154_SyncCell<T> {}

unsafe fn __static_init_Barbwire_154() -> Barbwire_154_SyncCell<BuildingTypeClass> {
    Barbwire_154_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Barbwire_154: std::sync::OnceLock<Barbwire_154_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Barbwire_154_get() -> &'static BuildingTypeClass {
    &Barbwire_154.get_or_init(|| unsafe { __static_init_Barbwire_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Barbwire_154_get_mut() -> &'static mut BuildingTypeClass {
    let cell = Barbwire_154.get_or_init(|| unsafe { __static_init_Barbwire_154() });
    &mut (*(cell as *const Barbwire_154_SyncCell<BuildingTypeClass> as *mut Barbwire_154_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Wood_155_SyncCell<T>(T);
impl<T> std::ops::Deref for Wood_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Wood_155_SyncCell<T> {}
unsafe impl<T> Send for Wood_155_SyncCell<T> {}

unsafe fn __static_init_Wood_155() -> Wood_155_SyncCell<BuildingTypeClass> {
    Wood_155_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Wood_155: std::sync::OnceLock<Wood_155_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Wood_155_get() -> &'static BuildingTypeClass {
    &Wood_155.get_or_init(|| unsafe { __static_init_Wood_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Wood_155_get_mut() -> &'static mut BuildingTypeClass {
    let cell = Wood_155.get_or_init(|| unsafe { __static_init_Wood_155() });
    &mut (*(cell as *const Wood_155_SyncCell<BuildingTypeClass> as *mut Wood_155_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fence_156_SyncCell<T>(T);
impl<T> std::ops::Deref for Fence_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fence_156_SyncCell<T> {}
unsafe impl<T> Send for Fence_156_SyncCell<T> {}

unsafe fn __static_init_Fence_156() -> Fence_156_SyncCell<BuildingTypeClass> {
    Fence_156_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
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
                (*List1_52_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Fence_156: std::sync::OnceLock<Fence_156_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fence_156_get() -> &'static BuildingTypeClass {
    &Fence_156.get_or_init(|| unsafe { __static_init_Fence_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fence_156_get_mut() -> &'static mut BuildingTypeClass {
    let cell = Fence_156.get_or_init(|| unsafe { __static_init_Fence_156() });
    &mut (*(cell as *const Fence_156_SyncCell<BuildingTypeClass> as *mut Fence_156_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WarFactoryOverlay_36_SyncCell<T>(T);
impl<T> std::ops::Deref for WarFactoryOverlay_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WarFactoryOverlay_36_SyncCell<T> {}
unsafe impl<T> Send for WarFactoryOverlay_36_SyncCell<T> {}

unsafe fn __static_init_WarFactoryOverlay_36() -> WarFactoryOverlay_36_SyncCell<*const c_void> {
    WarFactoryOverlay_36_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static WarFactoryOverlay_36: std::sync::OnceLock<WarFactoryOverlay_36_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WarFactoryOverlay_36_get() -> &'static *const c_void {
    &WarFactoryOverlay_36.get_or_init(|| unsafe { __static_init_WarFactoryOverlay_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WarFactoryOverlay_36_get_mut() -> &'static mut *const c_void {
    let cell = WarFactoryOverlay_36.get_or_init(|| unsafe { __static_init_WarFactoryOverlay_36() });
    &mut (*(cell as *const WarFactoryOverlay_36_SyncCell<*const c_void> as *mut WarFactoryOverlay_36_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LightningShapes_34_SyncCell<T>(T);
impl<T> std::ops::Deref for LightningShapes_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LightningShapes_34_SyncCell<T> {}
unsafe impl<T> Send for LightningShapes_34_SyncCell<T> {}

unsafe fn __static_init_LightningShapes_34() -> LightningShapes_34_SyncCell<*const c_void> {
    LightningShapes_34_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static LightningShapes_34: std::sync::OnceLock<LightningShapes_34_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LightningShapes_34_get() -> &'static *const c_void {
    &LightningShapes_34.get_or_init(|| unsafe { __static_init_LightningShapes_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LightningShapes_34_get_mut() -> &'static mut *const c_void {
    let cell = LightningShapes_34.get_or_init(|| unsafe { __static_init_LightningShapes_34() });
    &mut (*(cell as *const LightningShapes_34_SyncCell<*const c_void> as *mut LightningShapes_34_SyncCell<*const c_void>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_157 {
    pub Class: StructType,
    pub Stage: BStateType,
    pub Start: i32,
    pub Length: i32,
    pub Rate: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _anims_158_SyncCell<T>(T);
impl<T> std::ops::Deref for _anims_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _anims_158_SyncCell<T> {}
unsafe impl<T> Send for _anims_158_SyncCell<T> {}

unsafe fn __static_init__anims_158() -> _anims_158_SyncCell<[anon_157; 33]> {
    _anims_158_SyncCell(unsafe { 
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

    })
}

/// The static, initialised exactly once.
pub static _anims_158: std::sync::OnceLock<_anims_158_SyncCell<[anon_157; 33]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _anims_158_get() -> &'static [anon_157; 33] {
    &_anims_158.get_or_init(|| unsafe { __static_init__anims_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _anims_158_get_mut() -> &'static mut [anon_157; 33] {
    let cell = _anims_158.get_or_init(|| unsafe { __static_init__anims_158() });
    &mut (*(cell as *const _anims_158_SyncCell<[anon_157; 33]> as *mut _anims_158_SyncCell<[anon_157; 33]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_162_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_162_SyncCell<T> {}
unsafe impl<T> Send for _list_162_SyncCell<T> {}

unsafe fn __static_init__list_162() -> _list_162_SyncCell<[i16; 25]> {
    _list_162_SyncCell(unsafe {  [0_i16; 25] 
    })
}

/// The static, initialised exactly once.
pub static _list_162: std::sync::OnceLock<_list_162_SyncCell<[i16; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_162_get() -> &'static [i16; 25] {
    &_list_162.get_or_init(|| unsafe { __static_init__list_162() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_162_get_mut() -> &'static mut [i16; 25] {
    let cell = _list_162.get_or_init(|| unsafe { __static_init__list_162() });
    &mut (*(cell as *const _list_162_SyncCell<[i16; 25]> as *mut _list_162_SyncCell<[i16; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _templap_163_SyncCell<T>(T);
impl<T> std::ops::Deref for _templap_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _templap_163_SyncCell<T> {}
unsafe impl<T> Send for _templap_163_SyncCell<T> {}

unsafe fn __static_init__templap_163() -> _templap_163_SyncCell<[i16; 1]> {
    _templap_163_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _templap_163: std::sync::OnceLock<_templap_163_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _templap_163_get() -> &'static [i16; 1] {
    &_templap_163.get_or_init(|| unsafe { __static_init__templap_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _templap_163_get_mut() -> &'static mut [i16; 1] {
    let cell = _templap_163.get_or_init(|| unsafe { __static_init__templap_163() });
    &mut (*(cell as *const _templap_163_SyncCell<[i16; 1]> as *mut _templap_163_SyncCell<[i16; 1]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _templap_164_SyncCell<T>(T);
impl<T> std::ops::Deref for _templap_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _templap_164_SyncCell<T> {}
unsafe impl<T> Send for _templap_164_SyncCell<T> {}

unsafe fn __static_init__templap_164() -> _templap_164_SyncCell<[i16; 1]> {
    _templap_164_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _templap_164: std::sync::OnceLock<_templap_164_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _templap_164_get() -> &'static [i16; 1] {
    &_templap_164.get_or_init(|| unsafe { __static_init__templap_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _templap_164_get_mut() -> &'static mut [i16; 1] {
    let cell = _templap_164.get_or_init(|| unsafe { __static_init__templap_164() });
    &mut (*(cell as *const _templap_164_SyncCell<[i16; 1]> as *mut _templap_164_SyncCell<[i16; 1]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct width_165_SyncCell<T>(T);
impl<T> std::ops::Deref for width_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for width_165_SyncCell<T> {}
unsafe impl<T> Send for width_165_SyncCell<T> {}

unsafe fn __static_init_width_165() -> width_165_SyncCell<[i32; 9]> {
    width_165_SyncCell(unsafe {  [1, 2, 1, 2, 2, 3, 3, 4, 5] 
    })
}

/// The static, initialised exactly once.
pub static width_165: std::sync::OnceLock<width_165_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn width_165_get() -> &'static [i32; 9] {
    &width_165.get_or_init(|| unsafe { __static_init_width_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn width_165_get_mut() -> &'static mut [i32; 9] {
    let cell = width_165.get_or_init(|| unsafe { __static_init_width_165() });
    &mut (*(cell as *const width_165_SyncCell<[i32; 9]> as *mut width_165_SyncCell<[i32; 9]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct height_166_SyncCell<T>(T);
impl<T> std::ops::Deref for height_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for height_166_SyncCell<T> {}
unsafe impl<T> Send for height_166_SyncCell<T> {}

unsafe fn __static_init_height_166() -> height_166_SyncCell<[i32; 9]> {
    height_166_SyncCell(unsafe {  [1, 1, 2, 2, 3, 2, 3, 2, 5] 
    })
}

/// The static, initialised exactly once.
pub static height_166: std::sync::OnceLock<height_166_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn height_166_get() -> &'static [i32; 9] {
    &height_166.get_or_init(|| unsafe { __static_init_height_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn height_166_get_mut() -> &'static mut [i32; 9] {
    let cell = height_166.get_or_init(|| unsafe { __static_init_height_166() });
    &mut (*(cell as *const height_166_SyncCell<[i32; 9]> as *mut height_166_SyncCell<[i32; 9]>)).0
}

impl BuildingClass {
pub unsafe fn construct(this: *mut Self, mut type_: StructType, mut house: HousesType) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).House).write(house);
        (*CNC_BData_Record_27_get_mut())
            .Constructed
            .postfix_inc();
        (*CNC_BData_Record_27_get_mut()).ConstructType =
            (type_ as i32);
        (*CNC_BData_Record_27_get_mut()).ConstructHouse =
            (house as i32);
    }
pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut dir: DirType) -> bool {
        (*CNC_BData_Record_27_get_mut())
            .UnlimboCalls
            .postfix_inc();
        (*CNC_BData_Record_27_get_mut()).UnlimboCoord = coord;
        (*CNC_BData_Record_27_get_mut()).UnlimboDir =
            (dir as i32);
        return (true);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_BData_Record_27_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_BData_Record_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_BData_Record_27_SyncCell<T> {}
unsafe impl<T> Send for CNC_BData_Record_27_SyncCell<T> {}

unsafe fn __static_init_CNC_BData_Record_27() -> CNC_BData_Record_27_SyncCell<CNC_BDataRecord> {
    CNC_BData_Record_27_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static CNC_BData_Record_27: std::sync::OnceLock<CNC_BData_Record_27_SyncCell<CNC_BDataRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_BData_Record_27_get() -> &'static CNC_BDataRecord {
    &CNC_BData_Record_27.get_or_init(|| unsafe { __static_init_CNC_BData_Record_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_BData_Record_27_get_mut() -> &'static mut CNC_BDataRecord {
    let cell = CNC_BData_Record_27.get_or_init(|| unsafe { __static_init_CNC_BData_Record_27() });
    &mut (*(cell as *const CNC_BData_Record_27_SyncCell<CNC_BDataRecord> as *mut CNC_BData_Record_27_SyncCell<CNC_BDataRecord>)).0
}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        (*CNC_BData_Record_27_get_mut())
            .RetrieveCalls
            .postfix_inc();
        let mut hash: u32 = 2166136261_u32;
        'loop_: while (!(filename).is_null()) && ((*filename) != 0) {
            hash ^= (((*filename.postfix_inc()) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
        }
        return ((((hash) | (1_u32)) as usize) as *const c_void);
    }
}
pub unsafe fn Get_Build_Frame_Count_160(mut shape: *const c_void) -> i32 {
    return (5);
}
pub unsafe fn stricmp_161(mut a: *const c_char, mut b: *const c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { cnc_tolower((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { cnc_tolower((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { cnc_tolower((((*a) as u8) as i32)) })
        - (unsafe { cnc_tolower((((*b) as u8) as i32)) }));
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_15_SyncCell<T> {}
unsafe impl<T> Send for Theaters_15_SyncCell<T> {}

unsafe fn __static_init_Theaters_15() -> Theaters_15_SyncCell<[TheaterDataType; 3]> {
    Theaters_15_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static Theaters_15: std::sync::OnceLock<Theaters_15_SyncCell<[TheaterDataType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_15_get() -> &'static [TheaterDataType; 3] {
    &Theaters_15.get_or_init(|| unsafe { __static_init_Theaters_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_15_get_mut() -> &'static mut [TheaterDataType; 3] {
    let cell = Theaters_15.get_or_init(|| unsafe { __static_init_Theaters_15() });
    &mut (*(cell as *const Theaters_15_SyncCell<[TheaterDataType; 3]> as *mut Theaters_15_SyncCell<[TheaterDataType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_16_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_16_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_16_SyncCell<T> {}

unsafe fn __static_init_LastTheater_16() -> LastTheater_16_SyncCell<TheaterType> {
    LastTheater_16_SyncCell(unsafe {  TheaterType_THEATER_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_16: std::sync::OnceLock<LastTheater_16_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_16_get() -> &'static TheaterType {
    &LastTheater_16.get_or_init(|| unsafe { __static_init_LastTheater_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_16_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_16.get_or_init(|| unsafe { __static_init_LastTheater_16() });
    &mut (*(cell as *const LastTheater_16_SyncCell<TheaterType> as *mut LastTheater_16_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTheaterShape_17_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_17_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_17_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_17() -> IsTheaterShape_17_SyncCell<bool> {
    IsTheaterShape_17_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_17: std::sync::OnceLock<IsTheaterShape_17_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_17_get() -> &'static bool {
    &IsTheaterShape_17.get_or_init(|| unsafe { __static_init_IsTheaterShape_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_17_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_17.get_or_init(|| unsafe { __static_init_IsTheaterShape_17() });
    &mut (*(cell as *const IsTheaterShape_17_SyncCell<bool> as *mut IsTheaterShape_17_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_33_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_33_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_33() -> Debug_Map_33_SyncCell<bool> {
    Debug_Map_33_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_33: std::sync::OnceLock<Debug_Map_33_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_33_get() -> &'static bool {
    &Debug_Map_33.get_or_init(|| unsafe { __static_init_Debug_Map_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_33_get_mut() -> &'static mut bool {
    let cell = Debug_Map_33.get_or_init(|| unsafe { __static_init_Debug_Map_33() });
    &mut (*(cell as *const Debug_Map_33_SyncCell<bool> as *mut Debug_Map_33_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_18_SyncCell<T> {}
unsafe impl<T> Send for Rule_18_SyncCell<T> {}

unsafe fn __static_init_Rule_18() -> Rule_18_SyncCell<RulesClass> {
    Rule_18_SyncCell(unsafe { 
    {
        let mut __v: RulesClass = std::mem::zeroed();
        
        __v.BuildupTime.Raw = 6553;__v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_18: std::sync::OnceLock<Rule_18_SyncCell<RulesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_18_get() -> &'static RulesClass {
    &Rule_18.get_or_init(|| unsafe { __static_init_Rule_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_18_get_mut() -> &'static mut RulesClass {
    let cell = Rule_18.get_or_init(|| unsafe { __static_init_Rule_18() });
    &mut (*(cell as *const Rule_18_SyncCell<RulesClass> as *mut Rule_18_SyncCell<RulesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_20_SyncCell<T> {}
unsafe impl<T> Send for Stub_20_SyncCell<T> {}

unsafe fn __static_init_Stub_20() -> Stub_20_SyncCell<WeaponTypeClass> {
    Stub_20_SyncCell(unsafe { 
        WeaponTypeClass {
            ID: WeaponType_WEAPON_NONE,
            Attack: 0,
            WarheadPtr: std::ptr::null_mut(),
        }
    
    })
}

/// The static, initialised exactly once.
pub static Stub_20: std::sync::OnceLock<Stub_20_SyncCell<WeaponTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_20_get() -> &'static WeaponTypeClass {
    &Stub_20.get_or_init(|| unsafe { __static_init_Stub_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_20_get_mut() -> &'static mut WeaponTypeClass {
    let cell = Stub_20.get_or_init(|| unsafe { __static_init_Stub_20() });
    &mut (*(cell as *const Stub_20_SyncCell<WeaponTypeClass> as *mut Stub_20_SyncCell<WeaponTypeClass>)).0
}
impl WeaponTypeClass {
    pub unsafe fn As_Pointer(mut type_: WeaponType) -> *mut WeaponTypeClass {
        return if ((type_ as i32) == (WeaponType_WEAPON_NONE as i32)) {
            std::ptr::null_mut()
        } else {
            (&raw mut (*Stub_20_get_mut())
                as *mut WeaponTypeClass)
        };
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_SmudgeList_21_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_SmudgeList_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_SmudgeList_21_SyncCell<T> {}
unsafe impl<T> Send for CNC_SmudgeList_21_SyncCell<T> {}

unsafe fn __static_init_CNC_SmudgeList_21() -> CNC_SmudgeList_21_SyncCell<[i16; 2]> {
    CNC_SmudgeList_21_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static CNC_SmudgeList_21: std::sync::OnceLock<CNC_SmudgeList_21_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_SmudgeList_21_get() -> &'static [i16; 2] {
    &CNC_SmudgeList_21.get_or_init(|| unsafe { __static_init_CNC_SmudgeList_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_SmudgeList_21_get_mut() -> &'static mut [i16; 2] {
    let cell = CNC_SmudgeList_21.get_or_init(|| unsafe { __static_init_CNC_SmudgeList_21() });
    &mut (*(cell as *const CNC_SmudgeList_21_SyncCell<[i16; 2]> as *mut CNC_SmudgeList_21_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_22_SyncCell<T> {}
unsafe impl<T> Send for Stub_22_SyncCell<T> {}

unsafe fn __static_init_Stub_22() -> Stub_22_SyncCell<SmudgeTypeClass> {
    Stub_22_SyncCell(unsafe {  <SmudgeTypeClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Stub_22: std::sync::OnceLock<Stub_22_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_22_get() -> &'static SmudgeTypeClass {
    &Stub_22.get_or_init(|| unsafe { __static_init_Stub_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_22_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Stub_22.get_or_init(|| unsafe { __static_init_Stub_22() });
    &mut (*(cell as *const Stub_22_SyncCell<SmudgeTypeClass> as *mut Stub_22_SyncCell<SmudgeTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_23_SyncCell<T> {}
unsafe impl<T> Send for Stub_23_SyncCell<T> {}

unsafe fn __static_init_Stub_23() -> Stub_23_SyncCell<AircraftTypeClass> {
    Stub_23_SyncCell(unsafe {  AircraftTypeClass { Cost: 2000 } 
    })
}

/// The static, initialised exactly once.
pub static Stub_23: std::sync::OnceLock<Stub_23_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_23_get() -> &'static AircraftTypeClass {
    &Stub_23.get_or_init(|| unsafe { __static_init_Stub_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_23_get_mut() -> &'static mut AircraftTypeClass {
    let cell = Stub_23.get_or_init(|| unsafe { __static_init_Stub_23() });
    &mut (*(cell as *const Stub_23_SyncCell<AircraftTypeClass> as *mut Stub_23_SyncCell<AircraftTypeClass>)).0
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &(*Stub_23_get_mut());
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_24_SyncCell<T> {}
unsafe impl<T> Send for Stub_24_SyncCell<T> {}

unsafe fn __static_init_Stub_24() -> Stub_24_SyncCell<UnitTypeClass> {
    Stub_24_SyncCell(unsafe {  UnitTypeClass { Cost: 1400 } 
    })
}

/// The static, initialised exactly once.
pub static Stub_24: std::sync::OnceLock<Stub_24_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_24_get() -> &'static UnitTypeClass {
    &Stub_24.get_or_init(|| unsafe { __static_init_Stub_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_24_get_mut() -> &'static mut UnitTypeClass {
    let cell = Stub_24.get_or_init(|| unsafe { __static_init_Stub_24() });
    &mut (*(cell as *const Stub_24_SyncCell<UnitTypeClass> as *mut Stub_24_SyncCell<UnitTypeClass>)).0
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &(*Stub_24_get_mut());
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_DefaultHouseType_25_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_DefaultHouseType_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_DefaultHouseType_25_SyncCell<T> {}
unsafe impl<T> Send for CNC_DefaultHouseType_25_SyncCell<T> {}

unsafe fn __static_init_CNC_DefaultHouseType_25() -> CNC_DefaultHouseType_25_SyncCell<HouseTypeClass> {
    CNC_DefaultHouseType_25_SyncCell(unsafe { 
        HouseTypeClass {
            House: HousesType_HOUSE_NEUTRAL,
        }
    
    })
}

/// The static, initialised exactly once.
pub static CNC_DefaultHouseType_25: std::sync::OnceLock<CNC_DefaultHouseType_25_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_DefaultHouseType_25_get() -> &'static HouseTypeClass {
    &CNC_DefaultHouseType_25.get_or_init(|| unsafe { __static_init_CNC_DefaultHouseType_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_DefaultHouseType_25_get_mut() -> &'static mut HouseTypeClass {
    let cell = CNC_DefaultHouseType_25.get_or_init(|| unsafe { __static_init_CNC_DefaultHouseType_25() });
    &mut (*(cell as *const CNC_DefaultHouseType_25_SyncCell<HouseTypeClass> as *mut CNC_DefaultHouseType_25_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_DefaultHouse_26_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_DefaultHouse_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_DefaultHouse_26_SyncCell<T> {}
unsafe impl<T> Send for CNC_DefaultHouse_26_SyncCell<T> {}

unsafe fn __static_init_CNC_DefaultHouse_26() -> CNC_DefaultHouse_26_SyncCell<HouseClass> {
    CNC_DefaultHouse_26_SyncCell(unsafe { 
        HouseClass {
            Class: (&raw mut (*CNC_DefaultHouseType_25_get_mut()) as *mut HouseTypeClass),
        }
    
    })
}

/// The static, initialised exactly once.
pub static CNC_DefaultHouse_26: std::sync::OnceLock<CNC_DefaultHouse_26_SyncCell<HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_DefaultHouse_26_get() -> &'static HouseClass {
    &CNC_DefaultHouse_26.get_or_init(|| unsafe { __static_init_CNC_DefaultHouse_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_DefaultHouse_26_get_mut() -> &'static mut HouseClass {
    let cell = CNC_DefaultHouse_26.get_or_init(|| unsafe { __static_init_CNC_DefaultHouse_26() });
    &mut (*(cell as *const CNC_DefaultHouse_26_SyncCell<HouseClass> as *mut CNC_DefaultHouse_26_SyncCell<HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Occupier_29_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Occupier_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Occupier_29_SyncCell<T> {}
unsafe impl<T> Send for CNC_Occupier_29_SyncCell<T> {}

unsafe fn __static_init_CNC_Occupier_29() -> CNC_Occupier_29_SyncCell<FootClass> {
    CNC_Occupier_29_SyncCell(unsafe { 
        {
            let mut __v: FootClass = std::mem::zeroed();
            
            __v.House = (&raw mut (*CNC_DefaultHouse_26_get_mut())) as *mut HouseClass;__v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CNC_Occupier_29: std::sync::OnceLock<CNC_Occupier_29_SyncCell<FootClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Occupier_29_get() -> &'static FootClass {
    &CNC_Occupier_29.get_or_init(|| unsafe { __static_init_CNC_Occupier_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Occupier_29_get_mut() -> &'static mut FootClass {
    let cell = CNC_Occupier_29.get_or_init(|| unsafe { __static_init_CNC_Occupier_29() });
    &mut (*(cell as *const CNC_Occupier_29_SyncCell<FootClass> as *mut CNC_Occupier_29_SyncCell<FootClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_28_SyncCell<T> {}
unsafe impl<T> Send for Map_28_SyncCell<T> {}

unsafe fn __static_init_Map_28() -> Map_28_SyncCell<MapClass> {
    Map_28_SyncCell(unsafe { 
    {
        let mut __v: MapClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_28: std::sync::OnceLock<Map_28_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_28_get() -> &'static MapClass {
    &Map_28.get_or_init(|| unsafe { __static_init_Map_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_28_get_mut() -> &'static mut MapClass {
    let cell = Map_28.get_or_init(|| unsafe { __static_init_Map_28() });
    &mut (*(cell as *const Map_28_SyncCell<MapClass> as *mut Map_28_SyncCell<MapClass>)).0
}
impl CellClass {
pub unsafe fn Cell_Techno(this: *const Self) -> *mut TechnoClass {
        return ((&raw mut (*CNC_Occupier_29_get_mut())) as *mut TechnoClass);
    }
pub unsafe fn Incoming(this: *const Self, mut _a0: *mut TechnoClass, mut _a1: bool) {
        (*CNC_BData_Record_27_get_mut())
            .IncomingCalls
            .postfix_inc();
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildingTypes_32_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildingTypes_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildingTypes_32_SyncCell<T> {}
unsafe impl<T> Send for BuildingTypes_32_SyncCell<T> {}

unsafe fn __static_init_BuildingTypes_32() -> BuildingTypes_32_SyncCell<TFixedIHeapClass> {
    BuildingTypes_32_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BuildingTypes_32: std::sync::OnceLock<BuildingTypes_32_SyncCell<TFixedIHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypes_32_get() -> &'static TFixedIHeapClass {
    &BuildingTypes_32.get_or_init(|| unsafe { __static_init_BuildingTypes_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypes_32_get_mut() -> &'static mut TFixedIHeapClass {
    let cell = BuildingTypes_32.get_or_init(|| unsafe { __static_init_BuildingTypes_32() });
    &mut (*(cell as *const BuildingTypes_32_SyncCell<TFixedIHeapClass> as *mut BuildingTypes_32_SyncCell<TFixedIHeapClass>)).0
}
#[derive(Clone, Copy, Default)]
pub struct Rect;
pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_3_get();
    *ExitPyle_37_get();
    *ExitSub_38_get();
    *ExitWeap_39_get();
    *ComList_40_get();
    *List000111111_41_get();
    *List0010_42_get();
    *List0011_43_get();
    *List010111100_44_get();
    *List0111_45_get();
    *List1000_46_get();
    *List101000011_47_get();
    *List1100_48_get();
    *List1101_49_get();
    *List11_50_get();
    *List12_51_get();
    *List1_52_get();
    *List21_53_get();
    *List22_54_get();
    *List22_0011_55_get();
    *List22_1100_56_get();
    *List2_57_get();
    *List32_58_get();
    *ListFix_59_get();
    *ListWeap_60_get();
    *ListWestwood_61_get();
    *OListSAM_62_get();
    *ListSPen_63_get();
    *OListSPen_64_get();
    *OListWestwood_65_get();
    *StoreList_66_get();
    *ListFactory_67_get();
    *OListFix_68_get();
    *OListWeap_69_get();
    *OComList_70_get();
    *OList12_71_get();
    *OListTmpl_72_get();
    *ClassBarrel_73_get();
    *ClassBarrel3_74_get();
    *ClassAVMine_75_get();
    *ClassAPMine_76_get();
    *ClassIronCurtain_77_get();
    *ClassForwardCom_78_get();
    *ClassAdvancedTech_79_get();
    *ClassChronosphere_80_get();
    *ClassWeapon_81_get();
    *ClassShipYard_82_get();
    *ClassSubPen_83_get();
    *ClassPillbox_84_get();
    *ClassCamoPillbox_85_get();
    *ClassTesla_86_get();
    *ClassTurret_87_get();
    *ClassAAGun_88_get();
    *ClassFlameTurret_89_get();
    *ClassConst_90_get();
    *ClassFakeConst_91_get();
    *ClassFakeWeapon_92_get();
    *ClassRefinery_93_get();
    *ClassStorage_94_get();
    *ClassHelipad_95_get();
    *ClassCommand_96_get();
    *ClassGapGenerator_97_get();
    *ClassSAM_98_get();
    *ClassMissileSilo_99_get();
    *ClassAirStrip_100_get();
    *ClassPower_101_get();
    *ClassAdvancedPower_102_get();
    *ClassSovietTech_103_get();
    *ClassHospital_104_get();
    *ClassBioLab_105_get();
    *ClassBarracks_106_get();
    *ClassTent_107_get();
    *ClassKennel_108_get();
    *ClassFakeShipYard_109_get();
    *ClassFakeSubPen_110_get();
    *ClassFakeCommand_111_get();
    *ClassRepair_112_get();
    *ClassV01_113_get();
    *ClassV02_114_get();
    *ClassV03_115_get();
    *ClassV04_116_get();
    *ClassV05_117_get();
    *ClassV06_118_get();
    *ClassV07_119_get();
    *ClassV08_120_get();
    *ClassV09_121_get();
    *ClassV10_122_get();
    *ClassV11_123_get();
    *ClassV12_124_get();
    *ClassV13_125_get();
    *ClassV14_126_get();
    *ClassV15_127_get();
    *ClassV16_128_get();
    *ClassV17_129_get();
    *ClassV18_130_get();
    *ClassV19_131_get();
    *ClassV20_132_get();
    *ClassV21_133_get();
    *ClassV22_134_get();
    *ClassV23_135_get();
    *ClassV24_136_get();
    *ClassV25_137_get();
    *ClassV26_138_get();
    *ClassV27_139_get();
    *ClassV28_140_get();
    *ClassV29_141_get();
    *ClassV30_142_get();
    *ClassV31_143_get();
    *ClassV32_144_get();
    *ClassV33_145_get();
    *ClassV34_146_get();
    *ClassV35_147_get();
    *ClassV36_148_get();
    *ClassV37_149_get();
    *ClassMission_150_get();
    *Sandbag_151_get();
    *Cyclone_152_get();
    *Brick_153_get();
    *Barbwire_154_get();
    *Wood_155_get();
    *Fence_156_get();
    *WarFactoryOverlay_36_get();
    *LightningShapes_34_get();
    *CNC_BData_Record_27_get();
    *Theaters_15_get();
    *LastTheater_16_get();
    *IsTheaterShape_17_get();
    *Debug_Map_33_get();
    *Rule_18_get();
    *Stub_20_get();
    *CNC_SmudgeList_21_get();
    *Stub_22_get();
    *Stub_23_get();
    *Stub_24_get();
    *CNC_DefaultHouseType_25_get();
    *CNC_DefaultHouse_26_get();
    *CNC_Occupier_29_get();
    *Map_28_get();
    *BuildingTypes_32_get();
}
