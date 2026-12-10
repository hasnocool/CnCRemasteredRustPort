use std::ffi::{c_char, c_void};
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
pub type BStateType = c_char;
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
pub type HousesType = c_char;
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
pub type StructType = c_char;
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
pub type UnitType = c_char;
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
pub type AircraftType = c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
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
pub type WeaponType = c_char;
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
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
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
pub type MissionType = c_char;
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
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
impl MixFileClass {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const c_void);
    }
}
pub unsafe fn Get_Resolution_Factor_2() -> i32 {
    return (1);
}
pub unsafe fn Get_Build_Frame_Count_3(mut _a0: *const c_void) -> u16 {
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
pub struct WeaponTypeClass {
    pub Attack: u8,
    pub ROF: u8,
    pub Range: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {
    pub Cost: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {
    pub Cost: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeTypeClass {}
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
#[repr(C)]
#[derive(Clone)]
pub struct ObjectClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
pub unsafe fn construct_1(this: *mut Self, mut type_: StructType, mut house: HousesType) {
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsLeader).write(0_u32);
        (&raw mut (*this).Radio).write(0_u32);
        (&raw mut (*this).ActLike).write(house);
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Class).write((unsafe { BuildingTypeClass::As_Reference(type_) }));
        if ((*BdataCreateCalls_17_get_mut()) < (32)) {
            (*BdataCreateType_18_get_mut())
                [(*BdataCreateCalls_17_get_mut()) as usize] =
                (type_ as i32);
            (*BdataCreateHouse_19_get_mut())
                [(*BdataCreateCalls_17_get_mut()) as usize] =
                (house as i32);
        }
        (*BdataCreateCalls_17_get_mut()).postfix_inc();
    }
pub unsafe fn Unlimbo(this: *mut Self, mut pos: u32, mut dir: DirType) -> bool {
        if ((*BdataUnlimboCalls_20_get_mut()) < (32)) {
            (*BdataUnlimboType_21_get_mut())
                [(*BdataUnlimboCalls_20_get_mut()) as usize] =
                ((*this).ActLike as i32);
            (*BdataUnlimboCoord_22_get_mut())
                [(*BdataUnlimboCalls_20_get_mut()) as usize] =
                (pos as u32);
            (*BdataUnlimboDir_23_get_mut())
                [(*BdataUnlimboCalls_20_get_mut()) as usize] =
                (dir as i32);
        }
        (*BdataUnlimboCalls_20_get_mut()).postfix_inc();
        return true;
    }
}
pub type anon_11 = u32;
pub const anon_11_BUILDINGS_CAPACITY: anon_11 = 16;
#[repr(C)]
#[derive(Copy, Clone)]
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
pub unsafe fn Add(this: *mut Self) -> *mut BuildingClass {
        if (((*this).ActiveCount) < (anon_11_BUILDINGS_CAPACITY as i32)) {
            let mut building: *mut BuildingClass =
                (&mut (*this).Storage[((*this).ActiveCount) as usize] as *mut BuildingClass);
            (*building).Class =
                (unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_CONST) });
            (*building).House =
                (&raw mut (*BdataHouse_9_get_mut())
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
impl Default for BuildingHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub IsRoad: i32,
    pub IsSeparate: i32,
    pub IsNamed: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CellClass {}
impl CellClass {
    pub unsafe fn Is_Generally_Clear(this: *const Self) -> bool {
        return (true);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
impl MapClass {
pub unsafe fn In_Radar(this: *const Self, mut _a0: i16) -> bool {
        return (true);
    }
pub unsafe fn operator_index(this: *const Self, mut _a0: i16) -> *mut CellClass {
        return &mut (*ClearCell_145_get_mut());
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(this: *mut Self, mut name: i32, mut ini: *const c_char) {
        (&raw mut (*this).IniName).write([(0 as c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn Name_String(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectTypeClass {
    // `TYPE.H:232-270`, the flattened `AbstractTypeClass` prefix.
    pub IniName: [c_char; 9],
    pub Name: i32,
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
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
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
        mut name: *const c_char,
        mut armor: ArmorType,
        mut strength: u16,
    ) {
        AbstractTypeClass::construct(this.cast(), fullname, name);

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
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoTypeClass {
    // `TYPE.H:232-365`, the flattened base prefix.
    pub IniName: [c_char; 9],
    pub Name: i32,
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
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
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
    pub Pre: i64,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub MaxAmmo: i32,
    pub Ownable: u16,
    pub CameoData: *const c_void,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
}
impl TechnoTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut name: i32,
        mut ininame: *const c_char,
        mut level: u8,
        mut pre: i64,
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
        ObjectTypeClass::construct(
            this.cast(),
            true,
            is_flammable,
            is_crushable,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            name,
            ininame,
            armor,
            strength,
        );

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
        (&raw mut (*this).Pre).write(0_i64);
        (&raw mut (*this).Risk).write(0_i32);
        (&raw mut (*this).Reward).write(0_i32);
        (&raw mut (*this).MaxSpeed).write(0_u8);
        (&raw mut (*this).MaxAmmo).write(0_i32);
        (&raw mut (*this).Ownable).write(0_u16);
        (&raw mut (*this).CameoData).write(std::ptr::null());
        (&raw mut (*this).Primary).write((0 as c_char));
        (&raw mut (*this).Secondary).write((0 as c_char));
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
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const c_void {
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
pub type BuildingTypeClass_BuildingTypeClassRepairEnums = u32;
pub const BuildingTypeClass_BuildingTypeClassRepairEnums_REPAIR_PERCENT:
    BuildingTypeClass_BuildingTypeClassRepairEnums = 102;
pub const BuildingTypeClass_BuildingTypeClassRepairEnums_REPAIR_STEP:
    BuildingTypeClass_BuildingTypeClassRepairEnums = 5;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass_AnimControlType {
    pub Start: i32,
    pub Count: i32,
    pub Rate: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    // `TYPE.H:232-620`, the flattened base prefix.
    pub IniName: [c_char; 9],
    pub Name: i32,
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
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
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
    pub Pre: i64,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub MaxAmmo: i32,
    pub Ownable: u16,
    pub CameoData: *const c_void,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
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
    pub CanEnter: u64,
    pub StartFace: DirType,
    pub Capacity: u32,
    pub Power: i32,
    pub Drain: i32,
    pub Size: BSizeType,
    pub Anims: [BuildingTypeClass_AnimControlType; 6],
    pub OccupyList: *const i16,
    pub OverlapList: *const i16,
    pub BuildupData: *const c_void,
}
impl BuildingTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut type_: StructType,
        mut name: i32,
        mut ininame: *const c_char,
        mut exitpoint: u32,
        mut level: u8,
        mut pre: i64,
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
        mut canenter: u64,
        mut capacity: u32,
        mut power: i32,
        mut drain: i32,
        mut size: BSizeType,
        mut exitlist: *const i16,
        mut sizelist: *const i16,
        mut overlap: *const i16,
        mut is_unsellable: bool,
    ) {
        TechnoTypeClass::construct(
            this.cast(),
            name,
            ininame,
            level,
            pre,
            false,
            is_scanner,
            is_nominal,
            false,
            is_flammable,
            false,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            is_theater,
            is_twoshooter,
            is_turret_equipped,
            is_repairable,
            is_buildable,
            is_crew,
            -1,
            strength.wrapping_mul(2),
            MPHType_MPH_IMMOBILE,
            sightrange,
            cost,
            scenario,
            risk,
            reward,
            ownable,
            primary,
            secondary,
            armor,
        );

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
        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).CanEnter).write(0_u64);
        (&raw mut (*this).StartFace).write(0_u8);
        (&raw mut (*this).Capacity).write(0_u32);
        (&raw mut (*this).Power).write(0_i32);
        (&raw mut (*this).Drain).write(0_i32);
        (&raw mut (*this).Size).write((0 as c_char));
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
pub unsafe fn Get_Buildup_Data(this: *const Self) -> *const c_void {
        return ((*this).BuildupData);
    }
pub unsafe fn One_Time() {
        {
            let mut sindex: StructType = StructType_STRUCT_FIRST;
            'loop_: while ((sindex as i32) < (StructType_STRUCT_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                    let building: *const BuildingTypeClass =
                        (unsafe { BuildingTypeClass::As_Reference(sindex) });
                    if ((*building).IsBuildable != 0) {
                        if ((unsafe { Get_Resolution_Factor_2() }) != 0) {
                            (unsafe {
                                cnc_sprintf(
                                    buffer.as_mut_ptr(),
                                    c"%sICNH".as_ptr(),
                                    Box::new([CrtArg::Str((*building).IniName.as_ptr() as *const c_char)]),
                                )
                            });
                        } else {
                            (unsafe {
                                cnc_sprintf(
                                    buffer.as_mut_ptr(),
                                    c"%sICON".as_ptr(),
                                    Box::new([CrtArg::Str((*building).IniName.as_ptr() as *const c_char)]),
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
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"%sMAKE".as_ptr(),
                            Box::new([CrtArg::Str((*building).IniName.as_ptr() as *const c_char)]),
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
                    let mut dataptr: *const c_void =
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
        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
        (unsafe {
            _makepath_7(
                fullname.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                c"WEAP2".as_ptr(),
                c".SHP".as_ptr(),
            )
        });
        (*WarFactoryOverlay_129_get_mut()) =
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
                            (*_anims_131_get_mut())
                                [(index) as usize]
                                .Class,
                        )
                    });
                    if !(b).is_null() {
                        (unsafe {
                            let _state: BStateType =
                                (*_anims_131_get_mut())
                                    [(index) as usize]
                                    .Stage;
                            let _start: i32 =
                                (*_anims_131_get_mut())
                                    [(index) as usize]
                                    .Start;
                            let _count: i32 =
                                (*_anims_131_get_mut())
                                    [(index) as usize]
                                    .Length;
                            let _rate: i32 =
                                (*_anims_131_get_mut())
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
pub unsafe fn From_Name(mut name: *const c_char) -> StructType {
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
pub unsafe fn Create_And_Place(
        this: *const Self,
        mut cell: i16,
        mut house: HousesType,
    ) -> bool {
        let mut ptr: *mut BuildingClass = std::ptr::null_mut();
        ptr = {
            let __p: *mut BuildingClass = Box::leak(Box::new(std::mem::zeroed()));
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
pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        let mut htype: HousesType = HousesType_HOUSE_NEUTRAL;
        if !(house).is_null() {
            htype = (*(*house).Class).House;
        }
        return ({
            let __p: *mut BuildingClass = Box::leak(Box::new(std::mem::zeroed()));
            BuildingClass::construct_1(__p, (*this).Type, htype);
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
                    &raw const (*Map_16_get_mut()),
                    cell,
                )
            }) {
                return ((false) as i32);
            }
            if !(unsafe {
                CellClass::Is_Generally_Clear(
                    &raw const (*(unsafe {
                        MapClass::operator_index(
                            &raw const (*Map_16_get_mut()),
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
pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut intheory: bool,
        mut legal: bool,
        mut house: HousesType,
    ) -> *mut BuildingClass {
        {
            let mut index: i32 = ((unsafe {
                BuildingHeap::Count(
                    &raw const (*Buildings_12_get_mut()),
                )
            }) - (1));
            'loop_: while ((index) >= (0)) {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        BuildingHeap::Ptr(
                            &raw const (*Buildings_12_get_mut()),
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
pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*LastTheater_1_get_mut()) as i32))
        {
            let mut fullname: [c_char; 512] = [(0 as c_char); 512];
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
                                    (*Theaters_0_get_mut())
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
                            let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                            let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                            let mut cameo_ptr: *const c_void = std::ptr::null();
                            (*(&raw const (*classptr).CameoData).cast_mut()) = std::ptr::null();
                            (unsafe {
                                cnc_sprintf(
                                    buffer.as_mut_ptr(),
                                    c"%.4sICNH".as_ptr(),
                                    Box::new([CrtArg::Str((*classptr).IniName.as_ptr() as *const c_char)]),
                                )
                            });
                            (unsafe {
                                _makepath_7(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (buffer.as_mut_ptr()).cast_const(),
                                    (*Theaters_0_get_mut())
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
pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = (((*_dimensions_135_get_mut())
            [((*this).Size) as usize]
            .Width)
            * (24));
        (*width) -= ((*width) / (5));
        (*height) = (((*_dimensions_135_get_mut())
            [((*this).Size) as usize]
            .Height)
            * (24));
        (*height) -= ((*height) / (5));
    }
pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &(*(*Pointers_25_get_mut())[(type_) as usize]);
    }
pub unsafe fn Occupy_List(this: *const Self, mut placement: bool) -> *const i16 {
        let mut bib: SmudgeType = SmudgeType_SMUDGE_NONE;
        let mut cell: i16 = 0_i16;
        if ((placement)
            && (unsafe { BuildingTypeClass::Bib_And_Offset(this, &mut bib, &mut cell) }))
            || (((*Special_13_get_mut()).IsRoad != 0)
                && ((((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) }) as i32)
                    == (StructType_STRUCT_BARRACKS as i32))
                    || ((placement)
                        && (((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) })
                            as i32)
                            == (StructType_STRUCT_REFINERY as i32)))))
        {
            if ((*Special_13_get_mut()).IsRoad != 0)
                && (((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) }) as i32)
                    == (StructType_STRUCT_BARRACKS as i32))
            {
                bib = SmudgeType_SMUDGE_BIB3;
                cell = 0_i16;
            }
            if ((*Special_13_get_mut()).IsRoad != 0)
                && (((unsafe { BuildingTypeClass::to_StructType(&raw const (*this)) }) as i32)
                    == (StructType_STRUCT_REFINERY as i32))
            {
                bib = SmudgeType_SMUDGE_BIB2;
                cell = 64_i16;
            }
            let smudge: *const SmudgeTypeClass = (unsafe { SmudgeTypeClass::As_Reference(bib) });
            let mut dest: *mut i16 =
                (&mut (*_list_136_get_mut())[(0) as usize]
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
            return (&mut (*_list_136_get_mut())[(0) as usize]
                as *mut i16)
                .cast_const();
        }
        if !((*this).OccupyList).is_null() {
            return ((*this).OccupyList);
        };
        return (&(*_templap_137_get_mut())[(0) as usize]
            as *const i16);
    }
pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        if !((*this).OverlapList).is_null() {
            return ((*this).OverlapList);
        };
        return (&(*_templap_138_get_mut())[(0) as usize]
            as *const i16);
    }
pub unsafe fn Width(this: *const Self) -> i32 {
        return ((*width_139_get_mut())
            [((*this).Size) as usize]);
    }
pub unsafe fn Height(this: *const Self) -> i32 {
        return ((*height_140_get_mut())
            [((*this).Size) as usize]);
    }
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
pub unsafe fn Repair_Step(this: *const Self) -> i32 {
        return ((BuildingTypeClass_BuildingTypeClassRepairEnums_REPAIR_STEP) as i32);
    }
pub unsafe fn Bib_And_Offset(this: *const Self, mut bib: *mut SmudgeType, mut cell: *mut i16) -> bool {
        (*bib) = SmudgeType_SMUDGE_NONE;
        if ((*this).IsBibbed != 0)
            && (!((*Special_13_get_mut()).IsRoad != 0))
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
                    let mut __tmp_0 = (((unsafe { BuildingTypeClass::Height(this) }) - (1)) * (64));
                    (*cell) = (((*cell) as i32) + __tmp_0) as i16
                };
            }
        }
        return (((*bib) as i32) != (SmudgeType_SMUDGE_NONE as i32));
    }
pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        return (unsafe { Bound_5(((((*this).Capacity).wrapping_div(100_u32)) as i32), 0, 10) });
    }
pub unsafe fn Full_Name(this: *const Self) -> i32 {
        if ((*Scenario_14_get_mut()) == (3))
            && (((*this).Type as i32) == (StructType_STRUCT_MISSION as i32))
        {
            return (698);
        }
        if (((((((!((*this).IsNominal != 0))
            || ((*Special_13_get_mut()).IsNamed != 0))
            || ((*this).IsWall != 0))
            || (*Debug_Map_15_get_mut()))
            || (((*this).Type as i32) == (StructType_STRUCT_V23 as i32)))
            || (((*this).Type as i32) == (StructType_STRUCT_V30 as i32)))
            || (((*this).Type as i32) == (StructType_STRUCT_MISSION as i32)))
            || (((*this).Type as i32) == (StructType_STRUCT_BIO_LAB as i32))
        {
            return (unsafe { TechnoTypeClass::Full_Name(this as *const TechnoTypeClass) });
        }
        return (649);
    }
pub unsafe fn Raw_Cost(this: *const Self) -> i32 {
        let mut cost: i32 = (unsafe { TechnoTypeClass::Raw_Cost(this as *const TechnoTypeClass) });
        if (((*this).Type as i32) == (StructType_STRUCT_HELIPAD as i32)) {
            cost -=
                (*(unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_ORCA) })).Cost;
        }
        if (((*this).Type as i32) == (StructType_STRUCT_REFINERY as i32)) {
            cost -= (*(unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER) })).Cost;
        }
        return (cost);
    }
pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        if ((*Special_13_get_mut()).IsSeparate != 0)
            && (((*this).Type as i32) == (StructType_STRUCT_HELIPAD as i32))
        {
            return (unsafe { BuildingTypeClass::Raw_Cost(this) });
        }
        return (unsafe { TechnoTypeClass::Cost_Of(this as *const TechnoTypeClass) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExitPyle_26_SyncCell<T>(T);
impl<T> std::ops::Deref for ExitPyle_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExitPyle_26_SyncCell<T> {}
unsafe impl<T> Send for ExitPyle_26_SyncCell<T> {}

unsafe fn __static_init_ExitPyle_26() -> ExitPyle_26_SyncCell<[i16; 14]> {
    ExitPyle_26_SyncCell(unsafe { 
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

    })
}

/// The static, initialised exactly once.
pub static ExitPyle_26: std::sync::OnceLock<ExitPyle_26_SyncCell<[i16; 14]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExitPyle_26_get() -> &'static [i16; 14] {
    &ExitPyle_26.get_or_init(|| unsafe { __static_init_ExitPyle_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExitPyle_26_get_mut() -> &'static mut [i16; 14] {
    let cell = ExitPyle_26.get_or_init(|| unsafe { __static_init_ExitPyle_26() });
    &mut (*(cell as *const ExitPyle_26_SyncCell<[i16; 14]> as *mut ExitPyle_26_SyncCell<[i16; 14]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExitHand_27_SyncCell<T>(T);
impl<T> std::ops::Deref for ExitHand_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExitHand_27_SyncCell<T> {}
unsafe impl<T> Send for ExitHand_27_SyncCell<T> {}

unsafe fn __static_init_ExitHand_27() -> ExitHand_27_SyncCell<[i16; 13]> {
    ExitHand_27_SyncCell(unsafe { 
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

    })
}

/// The static, initialised exactly once.
pub static ExitHand_27: std::sync::OnceLock<ExitHand_27_SyncCell<[i16; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExitHand_27_get() -> &'static [i16; 13] {
    &ExitHand_27.get_or_init(|| unsafe { __static_init_ExitHand_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExitHand_27_get_mut() -> &'static mut [i16; 13] {
    let cell = ExitHand_27.get_or_init(|| unsafe { __static_init_ExitHand_27() });
    &mut (*(cell as *const ExitHand_27_SyncCell<[i16; 13]> as *mut ExitHand_27_SyncCell<[i16; 13]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExitWeap_28_SyncCell<T>(T);
impl<T> std::ops::Deref for ExitWeap_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExitWeap_28_SyncCell<T> {}
unsafe impl<T> Send for ExitWeap_28_SyncCell<T> {}

unsafe fn __static_init_ExitWeap_28() -> ExitWeap_28_SyncCell<[i16; 10]> {
    ExitWeap_28_SyncCell(unsafe { 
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

    })
}

/// The static, initialised exactly once.
pub static ExitWeap_28: std::sync::OnceLock<ExitWeap_28_SyncCell<[i16; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExitWeap_28_get() -> &'static [i16; 10] {
    &ExitWeap_28.get_or_init(|| unsafe { __static_init_ExitWeap_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExitWeap_28_get_mut() -> &'static mut [i16; 10] {
    let cell = ExitWeap_28.get_or_init(|| unsafe { __static_init_ExitWeap_28() });
    &mut (*(cell as *const ExitWeap_28_SyncCell<[i16; 10]> as *mut ExitWeap_28_SyncCell<[i16; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExitAirstrip_29_SyncCell<T>(T);
impl<T> std::ops::Deref for ExitAirstrip_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExitAirstrip_29_SyncCell<T> {}
unsafe impl<T> Send for ExitAirstrip_29_SyncCell<T> {}

unsafe fn __static_init_ExitAirstrip_29() -> ExitAirstrip_29_SyncCell<[i16; 17]> {
    ExitAirstrip_29_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static ExitAirstrip_29: std::sync::OnceLock<ExitAirstrip_29_SyncCell<[i16; 17]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExitAirstrip_29_get() -> &'static [i16; 17] {
    &ExitAirstrip_29.get_or_init(|| unsafe { __static_init_ExitAirstrip_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExitAirstrip_29_get_mut() -> &'static mut [i16; 17] {
    let cell = ExitAirstrip_29.get_or_init(|| unsafe { __static_init_ExitAirstrip_29() });
    &mut (*(cell as *const ExitAirstrip_29_SyncCell<[i16; 17]> as *mut ExitAirstrip_29_SyncCell<[i16; 17]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListSAM_30_SyncCell<T>(T);
impl<T> std::ops::Deref for OListSAM_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListSAM_30_SyncCell<T> {}
unsafe impl<T> Send for OListSAM_30_SyncCell<T> {}

unsafe fn __static_init_OListSAM_30() -> OListSAM_30_SyncCell<[i16; 3]> {
    OListSAM_30_SyncCell(unsafe {  [(-64_i32 as i16), (-((64) - (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OListSAM_30: std::sync::OnceLock<OListSAM_30_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListSAM_30_get() -> &'static [i16; 3] {
    &OListSAM_30.get_or_init(|| unsafe { __static_init_OListSAM_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListSAM_30_get_mut() -> &'static mut [i16; 3] {
    let cell = OListSAM_30.get_or_init(|| unsafe { __static_init_OListSAM_30() });
    &mut (*(cell as *const OListSAM_30_SyncCell<[i16; 3]> as *mut OListSAM_30_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List32_31_SyncCell<T>(T);
impl<T> std::ops::Deref for List32_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List32_31_SyncCell<T> {}
unsafe impl<T> Send for List32_31_SyncCell<T> {}

unsafe fn __static_init_List32_31() -> List32_31_SyncCell<[i16; 7]> {
    List32_31_SyncCell(unsafe { 
    [
        0_i16,
        1_i16,
        2_i16,
        64_i16,
        (((64) + (1)) as i16),
        (((64) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static List32_31: std::sync::OnceLock<List32_31_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List32_31_get() -> &'static [i16; 7] {
    &List32_31.get_or_init(|| unsafe { __static_init_List32_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List32_31_get_mut() -> &'static mut [i16; 7] {
    let cell = List32_31.get_or_init(|| unsafe { __static_init_List32_31() });
    &mut (*(cell as *const List32_31_SyncCell<[i16; 7]> as *mut List32_31_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List22_0011_32_SyncCell<T>(T);
impl<T> std::ops::Deref for List22_0011_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List22_0011_32_SyncCell<T> {}
unsafe impl<T> Send for List22_0011_32_SyncCell<T> {}

unsafe fn __static_init_List22_0011_32() -> List22_0011_32_SyncCell<[i16; 3]> {
    List22_0011_32_SyncCell(unsafe {  [64_i16, (((64) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List22_0011_32: std::sync::OnceLock<List22_0011_32_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List22_0011_32_get() -> &'static [i16; 3] {
    &List22_0011_32.get_or_init(|| unsafe { __static_init_List22_0011_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List22_0011_32_get_mut() -> &'static mut [i16; 3] {
    let cell = List22_0011_32.get_or_init(|| unsafe { __static_init_List22_0011_32() });
    &mut (*(cell as *const List22_0011_32_SyncCell<[i16; 3]> as *mut List22_0011_32_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List22_1100_33_SyncCell<T>(T);
impl<T> std::ops::Deref for List22_1100_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List22_1100_33_SyncCell<T> {}
unsafe impl<T> Send for List22_1100_33_SyncCell<T> {}

unsafe fn __static_init_List22_1100_33() -> List22_1100_33_SyncCell<[i16; 3]> {
    List22_1100_33_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List22_1100_33: std::sync::OnceLock<List22_1100_33_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List22_1100_33_get() -> &'static [i16; 3] {
    &List22_1100_33.get_or_init(|| unsafe { __static_init_List22_1100_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List22_1100_33_get_mut() -> &'static mut [i16; 3] {
    let cell = List22_1100_33.get_or_init(|| unsafe { __static_init_List22_1100_33() });
    &mut (*(cell as *const List22_1100_33_SyncCell<[i16; 3]> as *mut List22_1100_33_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListFix_34_SyncCell<T>(T);
impl<T> std::ops::Deref for ListFix_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListFix_34_SyncCell<T> {}
unsafe impl<T> Send for ListFix_34_SyncCell<T> {}

unsafe fn __static_init_ListFix_34() -> ListFix_34_SyncCell<[i16; 6]> {
    ListFix_34_SyncCell(unsafe { 
    [
        1_i16,
        64_i16,
        (((64) + (1)) as i16),
        (((64) + (2)) as i16),
        ((((64) + (64)) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static ListFix_34: std::sync::OnceLock<ListFix_34_SyncCell<[i16; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListFix_34_get() -> &'static [i16; 6] {
    &ListFix_34.get_or_init(|| unsafe { __static_init_ListFix_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListFix_34_get_mut() -> &'static mut [i16; 6] {
    let cell = ListFix_34.get_or_init(|| unsafe { __static_init_ListFix_34() });
    &mut (*(cell as *const ListFix_34_SyncCell<[i16; 6]> as *mut ListFix_34_SyncCell<[i16; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StoreList_35_SyncCell<T>(T);
impl<T> std::ops::Deref for StoreList_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StoreList_35_SyncCell<T> {}
unsafe impl<T> Send for StoreList_35_SyncCell<T> {}

unsafe fn __static_init_StoreList_35() -> StoreList_35_SyncCell<[i16; 3]> {
    StoreList_35_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static StoreList_35: std::sync::OnceLock<StoreList_35_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StoreList_35_get() -> &'static [i16; 3] {
    &StoreList_35.get_or_init(|| unsafe { __static_init_StoreList_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StoreList_35_get_mut() -> &'static mut [i16; 3] {
    let cell = StoreList_35.get_or_init(|| unsafe { __static_init_StoreList_35() });
    &mut (*(cell as *const StoreList_35_SyncCell<[i16; 3]> as *mut StoreList_35_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List2_36_SyncCell<T>(T);
impl<T> std::ops::Deref for List2_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List2_36_SyncCell<T> {}
unsafe impl<T> Send for List2_36_SyncCell<T> {}

unsafe fn __static_init_List2_36() -> List2_36_SyncCell<[i16; 5]> {
    List2_36_SyncCell(unsafe { 
    [0_i16, 1_i16, (((64) + (1)) as i16), 64_i16, 32767_i16]

    })
}

/// The static, initialised exactly once.
pub static List2_36: std::sync::OnceLock<List2_36_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List2_36_get() -> &'static [i16; 5] {
    &List2_36.get_or_init(|| unsafe { __static_init_List2_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List2_36_get_mut() -> &'static mut [i16; 5] {
    let cell = List2_36.get_or_init(|| unsafe { __static_init_List2_36() });
    &mut (*(cell as *const List2_36_SyncCell<[i16; 5]> as *mut List2_36_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List42_37_SyncCell<T>(T);
impl<T> std::ops::Deref for List42_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List42_37_SyncCell<T> {}
unsafe impl<T> Send for List42_37_SyncCell<T> {}

unsafe fn __static_init_List42_37() -> List42_37_SyncCell<[i16; 9]> {
    List42_37_SyncCell(unsafe { 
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

    })
}

/// The static, initialised exactly once.
pub static List42_37: std::sync::OnceLock<List42_37_SyncCell<[i16; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List42_37_get() -> &'static [i16; 9] {
    &List42_37.get_or_init(|| unsafe { __static_init_List42_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List42_37_get_mut() -> &'static mut [i16; 9] {
    let cell = List42_37.get_or_init(|| unsafe { __static_init_List42_37() });
    &mut (*(cell as *const List42_37_SyncCell<[i16; 9]> as *mut List42_37_SyncCell<[i16; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListWestwood_38_SyncCell<T>(T);
impl<T> std::ops::Deref for ListWestwood_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListWestwood_38_SyncCell<T> {}
unsafe impl<T> Send for ListWestwood_38_SyncCell<T> {}

unsafe fn __static_init_ListWestwood_38() -> ListWestwood_38_SyncCell<[i16; 7]> {
    ListWestwood_38_SyncCell(unsafe { 
        [
            1_i16,
            2_i16,
            3_i16,
            (((64) + (1)) as i16),
            (((64) + (2)) as i16),
            (((64) + (3)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ListWestwood_38: std::sync::OnceLock<ListWestwood_38_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListWestwood_38_get() -> &'static [i16; 7] {
    &ListWestwood_38.get_or_init(|| unsafe { __static_init_ListWestwood_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListWestwood_38_get_mut() -> &'static mut [i16; 7] {
    let cell = ListWestwood_38.get_or_init(|| unsafe { __static_init_ListWestwood_38() });
    &mut (*(cell as *const ListWestwood_38_SyncCell<[i16; 7]> as *mut ListWestwood_38_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListWestwood_39_SyncCell<T>(T);
impl<T> std::ops::Deref for OListWestwood_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListWestwood_39_SyncCell<T> {}
unsafe impl<T> Send for OListWestwood_39_SyncCell<T> {}

unsafe fn __static_init_OListWestwood_39() -> OListWestwood_39_SyncCell<[i16; 3]> {
    OListWestwood_39_SyncCell(unsafe {  [0_i16, 64_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OListWestwood_39: std::sync::OnceLock<OListWestwood_39_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListWestwood_39_get() -> &'static [i16; 3] {
    &OListWestwood_39.get_or_init(|| unsafe { __static_init_OListWestwood_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListWestwood_39_get_mut() -> &'static mut [i16; 3] {
    let cell = OListWestwood_39.get_or_init(|| unsafe { __static_init_OListWestwood_39() });
    &mut (*(cell as *const OListWestwood_39_SyncCell<[i16; 3]> as *mut OListWestwood_39_SyncCell<[i16; 3]>)).0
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

unsafe fn __static_init_ComList_40() -> ComList_40_SyncCell<[i16; 4]> {
    ComList_40_SyncCell(unsafe {  [0_i16, 64_i16, (((64) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static ComList_40: std::sync::OnceLock<ComList_40_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ComList_40_get() -> &'static [i16; 4] {
    &ComList_40.get_or_init(|| unsafe { __static_init_ComList_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ComList_40_get_mut() -> &'static mut [i16; 4] {
    let cell = ComList_40.get_or_init(|| unsafe { __static_init_ComList_40() });
    &mut (*(cell as *const ComList_40_SyncCell<[i16; 4]> as *mut ComList_40_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List21_41_SyncCell<T>(T);
impl<T> std::ops::Deref for List21_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List21_41_SyncCell<T> {}
unsafe impl<T> Send for List21_41_SyncCell<T> {}

unsafe fn __static_init_List21_41() -> List21_41_SyncCell<[i16; 3]> {
    List21_41_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List21_41: std::sync::OnceLock<List21_41_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List21_41_get() -> &'static [i16; 3] {
    &List21_41.get_or_init(|| unsafe { __static_init_List21_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List21_41_get_mut() -> &'static mut [i16; 3] {
    let cell = List21_41.get_or_init(|| unsafe { __static_init_List21_41() });
    &mut (*(cell as *const List21_41_SyncCell<[i16; 3]> as *mut List21_41_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListWeap_42_SyncCell<T>(T);
impl<T> std::ops::Deref for ListWeap_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListWeap_42_SyncCell<T> {}
unsafe impl<T> Send for ListWeap_42_SyncCell<T> {}

unsafe fn __static_init_ListWeap_42() -> ListWeap_42_SyncCell<[i16; 7]> {
    ListWeap_42_SyncCell(unsafe { 
    [
        (((64) * (1)) as i16),
        ((((64) * (1)) + (1)) as i16),
        ((((64) * (1)) + (2)) as i16),
        (((64) * (2)) as i16),
        ((((64) * (2)) + (1)) as i16),
        ((((64) * (2)) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static ListWeap_42: std::sync::OnceLock<ListWeap_42_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListWeap_42_get() -> &'static [i16; 7] {
    &ListWeap_42.get_or_init(|| unsafe { __static_init_ListWeap_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListWeap_42_get_mut() -> &'static mut [i16; 7] {
    let cell = ListWeap_42.get_or_init(|| unsafe { __static_init_ListWeap_42() });
    &mut (*(cell as *const ListWeap_42_SyncCell<[i16; 7]> as *mut ListWeap_42_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List12_43_SyncCell<T>(T);
impl<T> std::ops::Deref for List12_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List12_43_SyncCell<T> {}
unsafe impl<T> Send for List12_43_SyncCell<T> {}

unsafe fn __static_init_List12_43() -> List12_43_SyncCell<[i16; 2]> {
    List12_43_SyncCell(unsafe {  [64_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List12_43: std::sync::OnceLock<List12_43_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List12_43_get() -> &'static [i16; 2] {
    &List12_43.get_or_init(|| unsafe { __static_init_List12_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List12_43_get_mut() -> &'static mut [i16; 2] {
    let cell = List12_43.get_or_init(|| unsafe { __static_init_List12_43() });
    &mut (*(cell as *const List12_43_SyncCell<[i16; 2]> as *mut List12_43_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListHand_44_SyncCell<T>(T);
impl<T> std::ops::Deref for ListHand_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListHand_44_SyncCell<T> {}
unsafe impl<T> Send for ListHand_44_SyncCell<T> {}

unsafe fn __static_init_ListHand_44() -> ListHand_44_SyncCell<[i16; 4]> {
    ListHand_44_SyncCell(unsafe { 
    [
        64_i16,
        (((64) + (1)) as i16),
        ((((64) * (2)) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static ListHand_44: std::sync::OnceLock<ListHand_44_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListHand_44_get() -> &'static [i16; 4] {
    &ListHand_44.get_or_init(|| unsafe { __static_init_ListHand_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListHand_44_get_mut() -> &'static mut [i16; 4] {
    let cell = ListHand_44.get_or_init(|| unsafe { __static_init_ListHand_44() });
    &mut (*(cell as *const ListHand_44_SyncCell<[i16; 4]> as *mut ListHand_44_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListTmpl_45_SyncCell<T>(T);
impl<T> std::ops::Deref for ListTmpl_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListTmpl_45_SyncCell<T> {}
unsafe impl<T> Send for ListTmpl_45_SyncCell<T> {}

unsafe fn __static_init_ListTmpl_45() -> ListTmpl_45_SyncCell<[i16; 7]> {
    ListTmpl_45_SyncCell(unsafe { 
    [
        64_i16,
        (((64) + (1)) as i16),
        (((64) + (2)) as i16),
        (((64) * (2)) as i16),
        ((((64) * (2)) + (1)) as i16),
        ((((64) * (2)) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static ListTmpl_45: std::sync::OnceLock<ListTmpl_45_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListTmpl_45_get() -> &'static [i16; 7] {
    &ListTmpl_45.get_or_init(|| unsafe { __static_init_ListTmpl_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListTmpl_45_get_mut() -> &'static mut [i16; 7] {
    let cell = ListTmpl_45.get_or_init(|| unsafe { __static_init_ListTmpl_45() });
    &mut (*(cell as *const ListTmpl_45_SyncCell<[i16; 7]> as *mut ListTmpl_45_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List0011_46_SyncCell<T>(T);
impl<T> std::ops::Deref for List0011_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List0011_46_SyncCell<T> {}
unsafe impl<T> Send for List0011_46_SyncCell<T> {}

unsafe fn __static_init_List0011_46() -> List0011_46_SyncCell<[i16; 3]> {
    List0011_46_SyncCell(unsafe { 
    [
        (((64) * (1)) as i16),
        ((((64) * (1)) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static List0011_46: std::sync::OnceLock<List0011_46_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List0011_46_get() -> &'static [i16; 3] {
    &List0011_46.get_or_init(|| unsafe { __static_init_List0011_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List0011_46_get_mut() -> &'static mut [i16; 3] {
    let cell = List0011_46.get_or_init(|| unsafe { __static_init_List0011_46() });
    &mut (*(cell as *const List0011_46_SyncCell<[i16; 3]> as *mut List0011_46_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List1101_47_SyncCell<T>(T);
impl<T> std::ops::Deref for List1101_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List1101_47_SyncCell<T> {}
unsafe impl<T> Send for List1101_47_SyncCell<T> {}

unsafe fn __static_init_List1101_47() -> List1101_47_SyncCell<[i16; 4]> {
    List1101_47_SyncCell(unsafe { 
    [0_i16, 1_i16, ((((64) * (1)) + (1)) as i16), 32767_i16]

    })
}

/// The static, initialised exactly once.
pub static List1101_47: std::sync::OnceLock<List1101_47_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List1101_47_get() -> &'static [i16; 4] {
    &List1101_47.get_or_init(|| unsafe { __static_init_List1101_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List1101_47_get_mut() -> &'static mut [i16; 4] {
    let cell = List1101_47.get_or_init(|| unsafe { __static_init_List1101_47() });
    &mut (*(cell as *const List1101_47_SyncCell<[i16; 4]> as *mut List1101_47_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List11_48_SyncCell<T>(T);
impl<T> std::ops::Deref for List11_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List11_48_SyncCell<T> {}
unsafe impl<T> Send for List11_48_SyncCell<T> {}

unsafe fn __static_init_List11_48() -> List11_48_SyncCell<[i16; 3]> {
    List11_48_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List11_48: std::sync::OnceLock<List11_48_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List11_48_get() -> &'static [i16; 3] {
    &List11_48.get_or_init(|| unsafe { __static_init_List11_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List11_48_get_mut() -> &'static mut [i16; 3] {
    let cell = List11_48.get_or_init(|| unsafe { __static_init_List11_48() });
    &mut (*(cell as *const List11_48_SyncCell<[i16; 3]> as *mut List11_48_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List1_49_SyncCell<T>(T);
impl<T> std::ops::Deref for List1_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List1_49_SyncCell<T> {}
unsafe impl<T> Send for List1_49_SyncCell<T> {}

unsafe fn __static_init_List1_49() -> List1_49_SyncCell<[i16; 2]> {
    List1_49_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List1_49: std::sync::OnceLock<List1_49_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List1_49_get() -> &'static [i16; 2] {
    &List1_49.get_or_init(|| unsafe { __static_init_List1_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List1_49_get_mut() -> &'static mut [i16; 2] {
    let cell = List1_49.get_or_init(|| unsafe { __static_init_List1_49() });
    &mut (*(cell as *const List1_49_SyncCell<[i16; 2]> as *mut List1_49_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List1100_50_SyncCell<T>(T);
impl<T> std::ops::Deref for List1100_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List1100_50_SyncCell<T> {}
unsafe impl<T> Send for List1100_50_SyncCell<T> {}

unsafe fn __static_init_List1100_50() -> List1100_50_SyncCell<[i16; 3]> {
    List1100_50_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List1100_50: std::sync::OnceLock<List1100_50_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List1100_50_get() -> &'static [i16; 3] {
    &List1100_50.get_or_init(|| unsafe { __static_init_List1100_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List1100_50_get_mut() -> &'static mut [i16; 3] {
    let cell = List1100_50.get_or_init(|| unsafe { __static_init_List1100_50() });
    &mut (*(cell as *const List1100_50_SyncCell<[i16; 3]> as *mut List1100_50_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List0010_51_SyncCell<T>(T);
impl<T> std::ops::Deref for List0010_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List0010_51_SyncCell<T> {}
unsafe impl<T> Send for List0010_51_SyncCell<T> {}

unsafe fn __static_init_List0010_51() -> List0010_51_SyncCell<[i16; 2]> {
    List0010_51_SyncCell(unsafe {  [64_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List0010_51: std::sync::OnceLock<List0010_51_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List0010_51_get() -> &'static [i16; 2] {
    &List0010_51.get_or_init(|| unsafe { __static_init_List0010_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List0010_51_get_mut() -> &'static mut [i16; 2] {
    let cell = List0010_51.get_or_init(|| unsafe { __static_init_List0010_51() });
    &mut (*(cell as *const List0010_51_SyncCell<[i16; 2]> as *mut List0010_51_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List1000_52_SyncCell<T>(T);
impl<T> std::ops::Deref for List1000_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List1000_52_SyncCell<T> {}
unsafe impl<T> Send for List1000_52_SyncCell<T> {}

unsafe fn __static_init_List1000_52() -> List1000_52_SyncCell<[i16; 2]> {
    List1000_52_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List1000_52: std::sync::OnceLock<List1000_52_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List1000_52_get() -> &'static [i16; 2] {
    &List1000_52.get_or_init(|| unsafe { __static_init_List1000_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List1000_52_get_mut() -> &'static mut [i16; 2] {
    let cell = List1000_52.get_or_init(|| unsafe { __static_init_List1000_52() });
    &mut (*(cell as *const List1000_52_SyncCell<[i16; 2]> as *mut List1000_52_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List0100_53_SyncCell<T>(T);
impl<T> std::ops::Deref for List0100_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List0100_53_SyncCell<T> {}
unsafe impl<T> Send for List0100_53_SyncCell<T> {}

unsafe fn __static_init_List0100_53() -> List0100_53_SyncCell<[i16; 2]> {
    List0100_53_SyncCell(unsafe {  [1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static List0100_53: std::sync::OnceLock<List0100_53_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List0100_53_get() -> &'static [i16; 2] {
    &List0100_53.get_or_init(|| unsafe { __static_init_List0100_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List0100_53_get_mut() -> &'static mut [i16; 2] {
    let cell = List0100_53.get_or_init(|| unsafe { __static_init_List0100_53() });
    &mut (*(cell as *const List0100_53_SyncCell<[i16; 2]> as *mut List0100_53_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List0111_54_SyncCell<T>(T);
impl<T> std::ops::Deref for List0111_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List0111_54_SyncCell<T> {}
unsafe impl<T> Send for List0111_54_SyncCell<T> {}

unsafe fn __static_init_List0111_54() -> List0111_54_SyncCell<[i16; 4]> {
    List0111_54_SyncCell(unsafe { 
    [
        1_i16,
        (((64) * (1)) as i16),
        ((((64) * (1)) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static List0111_54: std::sync::OnceLock<List0111_54_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List0111_54_get() -> &'static [i16; 4] {
    &List0111_54.get_or_init(|| unsafe { __static_init_List0111_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List0111_54_get_mut() -> &'static mut [i16; 4] {
    let cell = List0111_54.get_or_init(|| unsafe { __static_init_List0111_54() });
    &mut (*(cell as *const List0111_54_SyncCell<[i16; 4]> as *mut List0111_54_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List1011_55_SyncCell<T>(T);
impl<T> std::ops::Deref for List1011_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List1011_55_SyncCell<T> {}
unsafe impl<T> Send for List1011_55_SyncCell<T> {}

unsafe fn __static_init_List1011_55() -> List1011_55_SyncCell<[i16; 4]> {
    List1011_55_SyncCell(unsafe { 
    [
        0_i16,
        (((64) * (1)) as i16),
        ((((64) * (1)) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static List1011_55: std::sync::OnceLock<List1011_55_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List1011_55_get() -> &'static [i16; 4] {
    &List1011_55.get_or_init(|| unsafe { __static_init_List1011_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List1011_55_get_mut() -> &'static mut [i16; 4] {
    let cell = List1011_55.get_or_init(|| unsafe { __static_init_List1011_55() });
    &mut (*(cell as *const List1011_55_SyncCell<[i16; 4]> as *mut List1011_55_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List010111000_56_SyncCell<T>(T);
impl<T> std::ops::Deref for List010111000_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List010111000_56_SyncCell<T> {}
unsafe impl<T> Send for List010111000_56_SyncCell<T> {}

unsafe fn __static_init_List010111000_56() -> List010111000_56_SyncCell<[i16; 5]> {
    List010111000_56_SyncCell(unsafe { 
        [
            1_i16,
            (((64) * (1)) as i16),
            ((((64) * (1)) + (1)) as i16),
            ((((64) * (1)) + (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static List010111000_56: std::sync::OnceLock<List010111000_56_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List010111000_56_get() -> &'static [i16; 5] {
    &List010111000_56.get_or_init(|| unsafe { __static_init_List010111000_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List010111000_56_get_mut() -> &'static mut [i16; 5] {
    let cell = List010111000_56.get_or_init(|| unsafe { __static_init_List010111000_56() });
    &mut (*(cell as *const List010111000_56_SyncCell<[i16; 5]> as *mut List010111000_56_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct List101000111_57_SyncCell<T>(T);
impl<T> std::ops::Deref for List101000111_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for List101000111_57_SyncCell<T> {}
unsafe impl<T> Send for List101000111_57_SyncCell<T> {}

unsafe fn __static_init_List101000111_57() -> List101000111_57_SyncCell<[i16; 6]> {
    List101000111_57_SyncCell(unsafe { 
        [
            0_i16,
            2_i16,
            (((64) * (2)) as i16),
            ((((64) * (2)) + (1)) as i16),
            ((((64) * (2)) + (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static List101000111_57: std::sync::OnceLock<List101000111_57_SyncCell<[i16; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn List101000111_57_get() -> &'static [i16; 6] {
    &List101000111_57.get_or_init(|| unsafe { __static_init_List101000111_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn List101000111_57_get_mut() -> &'static mut [i16; 6] {
    let cell = List101000111_57.get_or_init(|| unsafe { __static_init_List101000111_57() });
    &mut (*(cell as *const List101000111_57_SyncCell<[i16; 6]> as *mut List101000111_57_SyncCell<[i16; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListFix_58_SyncCell<T>(T);
impl<T> std::ops::Deref for OListFix_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListFix_58_SyncCell<T> {}
unsafe impl<T> Send for OListFix_58_SyncCell<T> {}

unsafe fn __static_init_OListFix_58() -> OListFix_58_SyncCell<[i16; 5]> {
    OListFix_58_SyncCell(unsafe { 
    [
        0_i16,
        2_i16,
        (((64) + (64)) as i16),
        ((((64) + (64)) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static OListFix_58: std::sync::OnceLock<OListFix_58_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListFix_58_get() -> &'static [i16; 5] {
    &OListFix_58.get_or_init(|| unsafe { __static_init_OListFix_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListFix_58_get_mut() -> &'static mut [i16; 5] {
    let cell = OListFix_58.get_or_init(|| unsafe { __static_init_OListFix_58() });
    &mut (*(cell as *const OListFix_58_SyncCell<[i16; 5]> as *mut OListFix_58_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListWeap_59_SyncCell<T>(T);
impl<T> std::ops::Deref for OListWeap_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListWeap_59_SyncCell<T> {}
unsafe impl<T> Send for OListWeap_59_SyncCell<T> {}

unsafe fn __static_init_OListWeap_59() -> OListWeap_59_SyncCell<[i16; 4]> {
    OListWeap_59_SyncCell(unsafe {  [0_i16, 1_i16, 2_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OListWeap_59: std::sync::OnceLock<OListWeap_59_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListWeap_59_get() -> &'static [i16; 4] {
    &OListWeap_59.get_or_init(|| unsafe { __static_init_OListWeap_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListWeap_59_get_mut() -> &'static mut [i16; 4] {
    let cell = OListWeap_59.get_or_init(|| unsafe { __static_init_OListWeap_59() });
    &mut (*(cell as *const OListWeap_59_SyncCell<[i16; 4]> as *mut OListWeap_59_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OComList_60_SyncCell<T>(T);
impl<T> std::ops::Deref for OComList_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OComList_60_SyncCell<T> {}
unsafe impl<T> Send for OComList_60_SyncCell<T> {}

unsafe fn __static_init_OComList_60() -> OComList_60_SyncCell<[i16; 2]> {
    OComList_60_SyncCell(unsafe {  [1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OComList_60: std::sync::OnceLock<OComList_60_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OComList_60_get() -> &'static [i16; 2] {
    &OComList_60.get_or_init(|| unsafe { __static_init_OComList_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OComList_60_get_mut() -> &'static mut [i16; 2] {
    let cell = OComList_60.get_or_init(|| unsafe { __static_init_OComList_60() });
    &mut (*(cell as *const OComList_60_SyncCell<[i16; 2]> as *mut OComList_60_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OList12_61_SyncCell<T>(T);
impl<T> std::ops::Deref for OList12_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OList12_61_SyncCell<T> {}
unsafe impl<T> Send for OList12_61_SyncCell<T> {}

unsafe fn __static_init_OList12_61() -> OList12_61_SyncCell<[i16; 2]> {
    OList12_61_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OList12_61: std::sync::OnceLock<OList12_61_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OList12_61_get() -> &'static [i16; 2] {
    &OList12_61.get_or_init(|| unsafe { __static_init_OList12_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OList12_61_get_mut() -> &'static mut [i16; 2] {
    let cell = OList12_61.get_or_init(|| unsafe { __static_init_OList12_61() });
    &mut (*(cell as *const OList12_61_SyncCell<[i16; 2]> as *mut OList12_61_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListHand_62_SyncCell<T>(T);
impl<T> std::ops::Deref for OListHand_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListHand_62_SyncCell<T> {}
unsafe impl<T> Send for OListHand_62_SyncCell<T> {}

unsafe fn __static_init_OListHand_62() -> OListHand_62_SyncCell<[i16; 5]> {
    OListHand_62_SyncCell(unsafe { 
    [
        0_i16,
        1_i16,
        (((64) * (2)) as i16),
        (((64) * (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static OListHand_62: std::sync::OnceLock<OListHand_62_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListHand_62_get() -> &'static [i16; 5] {
    &OListHand_62.get_or_init(|| unsafe { __static_init_OListHand_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListHand_62_get_mut() -> &'static mut [i16; 5] {
    let cell = OListHand_62.get_or_init(|| unsafe { __static_init_OListHand_62() });
    &mut (*(cell as *const OListHand_62_SyncCell<[i16; 5]> as *mut OListHand_62_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OListTmpl_63_SyncCell<T>(T);
impl<T> std::ops::Deref for OListTmpl_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OListTmpl_63_SyncCell<T> {}
unsafe impl<T> Send for OListTmpl_63_SyncCell<T> {}

unsafe fn __static_init_OListTmpl_63() -> OListTmpl_63_SyncCell<[i16; 4]> {
    OListTmpl_63_SyncCell(unsafe {  [0_i16, 1_i16, 2_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static OListTmpl_63: std::sync::OnceLock<OListTmpl_63_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OListTmpl_63_get() -> &'static [i16; 4] {
    &OListTmpl_63.get_or_init(|| unsafe { __static_init_OListTmpl_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OListTmpl_63_get_mut() -> &'static mut [i16; 4] {
    let cell = OListTmpl_63.get_or_init(|| unsafe { __static_init_OListTmpl_63() });
    &mut (*(cell as *const OListTmpl_63_SyncCell<[i16; 4]> as *mut OListTmpl_63_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassTemple_64_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassTemple_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassTemple_64_SyncCell<T> {}
unsafe impl<T> Send for ClassTemple_64_SyncCell<T> {}

unsafe fn __static_init_ClassTemple_64() -> ClassTemple_64_SyncCell<BuildingTypeClass> {
    ClassTemple_64_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_TEMPLE,
                176,
                c"TMPL".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                7_u8,
                ((1_i64) << (StructType_STRUCT_RADAR as i32)),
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
                0_u64,
                0_u32,
                0,
                150,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*ListTmpl_45_get_mut()).as_ptr(),
                (*OListTmpl_63_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassTemple_64: std::sync::OnceLock<ClassTemple_64_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassTemple_64_get() -> &'static BuildingTypeClass {
    &ClassTemple_64.get_or_init(|| unsafe { __static_init_ClassTemple_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassTemple_64_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassTemple_64.get_or_init(|| unsafe { __static_init_ClassTemple_64() });
    &mut (*(cell as *const ClassTemple_64_SyncCell<BuildingTypeClass> as *mut ClassTemple_64_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassEye_65_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassEye_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassEye_65_SyncCell<T> {}
unsafe impl<T> Send for ClassEye_65_SyncCell<T> {}

unsafe fn __static_init_ClassEye_65() -> ClassEye_65_SyncCell<BuildingTypeClass> {
    ClassEye_65_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_EYE,
                91,
                c"EYE".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                7_u8,
                ((1_i64) << (StructType_STRUCT_RADAR as i32)),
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
                0_u64,
                0_u32,
                0,
                200,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*ComList_40_get_mut()).as_ptr(),
                (*OComList_60_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassEye_65: std::sync::OnceLock<ClassEye_65_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassEye_65_get() -> &'static BuildingTypeClass {
    &ClassEye_65.get_or_init(|| unsafe { __static_init_ClassEye_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassEye_65_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassEye_65.get_or_init(|| unsafe { __static_init_ClassEye_65() });
    &mut (*(cell as *const ClassEye_65_SyncCell<BuildingTypeClass> as *mut ClassEye_65_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassWeapon_66_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassWeapon_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassWeapon_66_SyncCell<T> {}
unsafe impl<T> Send for ClassWeapon_66_SyncCell<T> {}

unsafe fn __static_init_ClassWeapon_66() -> ClassWeapon_66_SyncCell<BuildingTypeClass> {
    ClassWeapon_66_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_WEAP,
                171,
                c"WEAP".as_ptr(),
                (((((((10) + ((24) / (2))) * (256)) / (24))
                    + (((((((24) * (3)) - ((24) / (2))) - (21)) * (256)) / (24)) << (16)))
                    as u64) as u32),
                2_u8,
                ((1_i64) << (StructType_STRUCT_REFINERY as i32)),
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
                0_u64,
                0_u32,
                0,
                30,
                BSizeType_BSIZE_33,
                (*ExitWeap_28_get_mut()).as_ptr(),
                (*ListWeap_42_get_mut()).as_ptr(),
                (*OListWeap_59_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassWeapon_66: std::sync::OnceLock<ClassWeapon_66_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassWeapon_66_get() -> &'static BuildingTypeClass {
    &ClassWeapon_66.get_or_init(|| unsafe { __static_init_ClassWeapon_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassWeapon_66_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassWeapon_66.get_or_init(|| unsafe { __static_init_ClassWeapon_66() });
    &mut (*(cell as *const ClassWeapon_66_SyncCell<BuildingTypeClass> as *mut ClassWeapon_66_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassGTower_67_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassGTower_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassGTower_67_SyncCell<T> {}
unsafe impl<T> Send for ClassGTower_67_SyncCell<T> {}

unsafe fn __static_init_ClassGTower_67() -> ClassGTower_67_SyncCell<BuildingTypeClass> {
    ClassGTower_67_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_GTOWER,
                111,
                c"GTWR".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                2_u8,
                ((1_i64) << (StructType_STRUCT_BARRACKS as i32)),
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
                0_u64,
                0_u32,
                0,
                10,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassGTower_67: std::sync::OnceLock<ClassGTower_67_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassGTower_67_get() -> &'static BuildingTypeClass {
    &ClassGTower_67.get_or_init(|| unsafe { __static_init_ClassGTower_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassGTower_67_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassGTower_67.get_or_init(|| unsafe { __static_init_ClassGTower_67() });
    &mut (*(cell as *const ClassGTower_67_SyncCell<BuildingTypeClass> as *mut ClassGTower_67_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassATower_68_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassATower_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassATower_68_SyncCell<T> {}
unsafe impl<T> Send for ClassATower_68_SyncCell<T> {}

unsafe fn __static_init_ClassATower_68() -> ClassATower_68_SyncCell<BuildingTypeClass> {
    ClassATower_68_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_ATOWER,
                172,
                c"ATWR".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                4_u8,
                ((1_i64) << (StructType_STRUCT_RADAR as i32)),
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
                0_u64,
                0_u32,
                0,
                20,
                BSizeType_BSIZE_12,
                std::ptr::null(),
                (*List12_43_get_mut()).as_ptr(),
                (*OList12_61_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassATower_68: std::sync::OnceLock<ClassATower_68_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassATower_68_get() -> &'static BuildingTypeClass {
    &ClassATower_68.get_or_init(|| unsafe { __static_init_ClassATower_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassATower_68_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassATower_68.get_or_init(|| unsafe { __static_init_ClassATower_68() });
    &mut (*(cell as *const ClassATower_68_SyncCell<BuildingTypeClass> as *mut ClassATower_68_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassObelisk_69_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassObelisk_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassObelisk_69_SyncCell<T> {}
unsafe impl<T> Send for ClassObelisk_69_SyncCell<T> {}

unsafe fn __static_init_ClassObelisk_69() -> ClassObelisk_69_SyncCell<BuildingTypeClass> {
    ClassObelisk_69_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_OBELISK,
                173,
                c"OBLI".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                4_u8,
                ((1_i64) << (StructType_STRUCT_RADAR as i32)),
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
                0_u64,
                0_u32,
                0,
                150,
                BSizeType_BSIZE_12,
                std::ptr::null(),
                (*List12_43_get_mut()).as_ptr(),
                (*OList12_61_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassObelisk_69: std::sync::OnceLock<ClassObelisk_69_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassObelisk_69_get() -> &'static BuildingTypeClass {
    &ClassObelisk_69.get_or_init(|| unsafe { __static_init_ClassObelisk_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassObelisk_69_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassObelisk_69.get_or_init(|| unsafe { __static_init_ClassObelisk_69() });
    &mut (*(cell as *const ClassObelisk_69_SyncCell<BuildingTypeClass> as *mut ClassObelisk_69_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassTurret_70_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassTurret_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassTurret_70_SyncCell<T> {}
unsafe impl<T> Send for ClassTurret_70_SyncCell<T> {}

unsafe fn __static_init_ClassTurret_70() -> ClassTurret_70_SyncCell<BuildingTypeClass> {
    ClassTurret_70_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_TURRET,
                155,
                c"GUN".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                2_u8,
                ((1_i64) << (StructType_STRUCT_BARRACKS as i32)),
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
                0_u64,
                0_u32,
                0,
                20,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassTurret_70: std::sync::OnceLock<ClassTurret_70_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassTurret_70_get() -> &'static BuildingTypeClass {
    &ClassTurret_70.get_or_init(|| unsafe { __static_init_ClassTurret_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassTurret_70_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassTurret_70.get_or_init(|| unsafe { __static_init_ClassTurret_70() });
    &mut (*(cell as *const ClassTurret_70_SyncCell<BuildingTypeClass> as *mut ClassTurret_70_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassConst_71_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassConst_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassConst_71_SyncCell<T> {}
unsafe impl<T> Send for ClassConst_71_SyncCell<T> {}

unsafe fn __static_init_ClassConst_71() -> ClassConst_71_SyncCell<BuildingTypeClass> {
    ClassConst_71_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_CONST,
                116,
                c"FACT".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                30,
                15,
                BSizeType_BSIZE_32,
                std::ptr::null(),
                (*List32_31_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassConst_71: std::sync::OnceLock<ClassConst_71_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassConst_71_get() -> &'static BuildingTypeClass {
    &ClassConst_71.get_or_init(|| unsafe { __static_init_ClassConst_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassConst_71_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassConst_71.get_or_init(|| unsafe { __static_init_ClassConst_71() });
    &mut (*(cell as *const ClassConst_71_SyncCell<BuildingTypeClass> as *mut ClassConst_71_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassRefinery_72_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassRefinery_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassRefinery_72_SyncCell<T> {}
unsafe impl<T> Send for ClassRefinery_72_SyncCell<T> {}

unsafe fn __static_init_ClassRefinery_72() -> ClassRefinery_72_SyncCell<BuildingTypeClass> {
    ClassRefinery_72_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_REFINERY,
                117,
                c"PROC".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                1_u8,
                ((1_i64) << (StructType_STRUCT_POWER as i32)),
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
                0_u64,
                1000_u32,
                10,
                40,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*List010111000_56_get_mut()).as_ptr(),
                (*List101000111_57_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassRefinery_72: std::sync::OnceLock<ClassRefinery_72_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassRefinery_72_get() -> &'static BuildingTypeClass {
    &ClassRefinery_72.get_or_init(|| unsafe { __static_init_ClassRefinery_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassRefinery_72_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassRefinery_72.get_or_init(|| unsafe { __static_init_ClassRefinery_72() });
    &mut (*(cell as *const ClassRefinery_72_SyncCell<BuildingTypeClass> as *mut ClassRefinery_72_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassStorage_73_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassStorage_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassStorage_73_SyncCell<T> {}
unsafe impl<T> Send for ClassStorage_73_SyncCell<T> {}

unsafe fn __static_init_ClassStorage_73() -> ClassStorage_73_SyncCell<BuildingTypeClass> {
    ClassStorage_73_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_STORAGE,
                115,
                c"SILO".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                1_u8,
                ((1_i64) << (StructType_STRUCT_REFINERY as i32)),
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
                0_u64,
                1500_u32,
                0,
                10,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*StoreList_35_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassStorage_73: std::sync::OnceLock<ClassStorage_73_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassStorage_73_get() -> &'static BuildingTypeClass {
    &ClassStorage_73.get_or_init(|| unsafe { __static_init_ClassStorage_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassStorage_73_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassStorage_73.get_or_init(|| unsafe { __static_init_ClassStorage_73() });
    &mut (*(cell as *const ClassStorage_73_SyncCell<BuildingTypeClass> as *mut ClassStorage_73_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassHelipad_74_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassHelipad_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassHelipad_74_SyncCell<T> {}
unsafe impl<T> Send for ClassHelipad_74_SyncCell<T> {}

unsafe fn __static_init_ClassHelipad_74() -> ClassHelipad_74_SyncCell<BuildingTypeClass> {
    ClassHelipad_74_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_HELIPAD,
                113,
                c"HPAD".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                6_u8,
                ((1_i64) << (StructType_STRUCT_BARRACKS as i32)),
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
                0_u64,
                0_u32,
                0,
                10,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List2_36_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassHelipad_74: std::sync::OnceLock<ClassHelipad_74_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassHelipad_74_get() -> &'static BuildingTypeClass {
    &ClassHelipad_74.get_or_init(|| unsafe { __static_init_ClassHelipad_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassHelipad_74_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassHelipad_74.get_or_init(|| unsafe { __static_init_ClassHelipad_74() });
    &mut (*(cell as *const ClassHelipad_74_SyncCell<BuildingTypeClass> as *mut ClassHelipad_74_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassCommand_75_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassCommand_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassCommand_75_SyncCell<T> {}
unsafe impl<T> Send for ClassCommand_75_SyncCell<T> {}

unsafe fn __static_init_ClassCommand_75() -> ClassCommand_75_SyncCell<BuildingTypeClass> {
    ClassCommand_75_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_RADAR,
                112,
                c"HQ".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                2_u8,
                ((1_i64) << (StructType_STRUCT_REFINERY as i32)),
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
                0_u64,
                0_u32,
                0,
                40,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*ComList_40_get_mut()).as_ptr(),
                (*OComList_60_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassCommand_75: std::sync::OnceLock<ClassCommand_75_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassCommand_75_get() -> &'static BuildingTypeClass {
    &ClassCommand_75.get_or_init(|| unsafe { __static_init_ClassCommand_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassCommand_75_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassCommand_75.get_or_init(|| unsafe { __static_init_ClassCommand_75() });
    &mut (*(cell as *const ClassCommand_75_SyncCell<BuildingTypeClass> as *mut ClassCommand_75_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassSAM_76_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassSAM_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassSAM_76_SyncCell<T> {}
unsafe impl<T> Send for ClassSAM_76_SyncCell<T> {}

unsafe fn __static_init_ClassSAM_76() -> ClassSAM_76_SyncCell<BuildingTypeClass> {
    ClassSAM_76_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_SAM,
                90,
                c"SAM".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                6_u8,
                ((1_i64) << (StructType_STRUCT_BARRACKS as i32)),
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
                0_u64,
                0_u32,
                0,
                20,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*List21_41_get_mut()).as_ptr(),
                (*OListSAM_30_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassSAM_76: std::sync::OnceLock<ClassSAM_76_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassSAM_76_get() -> &'static BuildingTypeClass {
    &ClassSAM_76.get_or_init(|| unsafe { __static_init_ClassSAM_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassSAM_76_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassSAM_76.get_or_init(|| unsafe { __static_init_ClassSAM_76() });
    &mut (*(cell as *const ClassSAM_76_SyncCell<BuildingTypeClass> as *mut ClassSAM_76_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassAirStrip_77_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassAirStrip_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassAirStrip_77_SyncCell<T> {}
unsafe impl<T> Send for ClassAirStrip_77_SyncCell<T> {}

unsafe fn __static_init_ClassAirStrip_77() -> ClassAirStrip_77_SyncCell<BuildingTypeClass> {
    ClassAirStrip_77_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_AIRSTRIP,
                114,
                c"AFLD".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                2_u8,
                ((1_i64) << (StructType_STRUCT_REFINERY as i32)),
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
                0_u64,
                0_u32,
                0,
                30,
                BSizeType_BSIZE_42,
                (*ExitAirstrip_29_get_mut()).as_ptr(),
                (*List42_37_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassAirStrip_77: std::sync::OnceLock<ClassAirStrip_77_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassAirStrip_77_get() -> &'static BuildingTypeClass {
    &ClassAirStrip_77.get_or_init(|| unsafe { __static_init_ClassAirStrip_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassAirStrip_77_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassAirStrip_77.get_or_init(|| unsafe { __static_init_ClassAirStrip_77() });
    &mut (*(cell as *const ClassAirStrip_77_SyncCell<BuildingTypeClass> as *mut ClassAirStrip_77_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassPower_78_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassPower_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassPower_78_SyncCell<T> {}
unsafe impl<T> Send for ClassPower_78_SyncCell<T> {}

unsafe fn __static_init_ClassPower_78() -> ClassPower_78_SyncCell<BuildingTypeClass> {
    ClassPower_78_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_POWER,
                159,
                c"NUKE".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                0_u8,
                0_i64,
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
                0_u64,
                0_u32,
                100,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List1011_55_get_mut()).as_ptr(),
                (*List0100_53_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassPower_78: std::sync::OnceLock<ClassPower_78_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassPower_78_get() -> &'static BuildingTypeClass {
    &ClassPower_78.get_or_init(|| unsafe { __static_init_ClassPower_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassPower_78_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassPower_78.get_or_init(|| unsafe { __static_init_ClassPower_78() });
    &mut (*(cell as *const ClassPower_78_SyncCell<BuildingTypeClass> as *mut ClassPower_78_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassAdvancedPower_79_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassAdvancedPower_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassAdvancedPower_79_SyncCell<T> {}
unsafe impl<T> Send for ClassAdvancedPower_79_SyncCell<T> {}

unsafe fn __static_init_ClassAdvancedPower_79() -> ClassAdvancedPower_79_SyncCell<BuildingTypeClass> {
    ClassAdvancedPower_79_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_ADVANCED_POWER,
                160,
                c"NUK2".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                5_u8,
                ((1_i64) << (StructType_STRUCT_POWER as i32)),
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
                0_u64,
                0_u32,
                200,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List1011_55_get_mut()).as_ptr(),
                (*List0100_53_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassAdvancedPower_79: std::sync::OnceLock<ClassAdvancedPower_79_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassAdvancedPower_79_get() -> &'static BuildingTypeClass {
    &ClassAdvancedPower_79.get_or_init(|| unsafe { __static_init_ClassAdvancedPower_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassAdvancedPower_79_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassAdvancedPower_79.get_or_init(|| unsafe { __static_init_ClassAdvancedPower_79() });
    &mut (*(cell as *const ClassAdvancedPower_79_SyncCell<BuildingTypeClass> as *mut ClassAdvancedPower_79_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassHospital_80_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassHospital_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassHospital_80_SyncCell<T> {}
unsafe impl<T> Send for ClassHospital_80_SyncCell<T> {}

unsafe fn __static_init_ClassHospital_80() -> ClassHospital_80_SyncCell<BuildingTypeClass> {
    ClassHospital_80_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_HOSPITAL,
                161,
                c"HOSP".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                ((1_i64) << (StructType_STRUCT_BARRACKS as i32)),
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
                0_u64,
                100_u32,
                0,
                20,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List2_36_get_mut()).as_ptr(),
                std::ptr::null(),
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassHospital_80: std::sync::OnceLock<ClassHospital_80_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassHospital_80_get() -> &'static BuildingTypeClass {
    &ClassHospital_80.get_or_init(|| unsafe { __static_init_ClassHospital_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassHospital_80_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassHospital_80.get_or_init(|| unsafe { __static_init_ClassHospital_80() });
    &mut (*(cell as *const ClassHospital_80_SyncCell<BuildingTypeClass> as *mut ClassHospital_80_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassBioLab_81_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassBioLab_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassBioLab_81_SyncCell<T> {}
unsafe impl<T> Send for ClassBioLab_81_SyncCell<T> {}

unsafe fn __static_init_ClassBioLab_81() -> ClassBioLab_81_SyncCell<BuildingTypeClass> {
    ClassBioLab_81_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_BIO_LAB,
                174,
                c"BIO".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                ((1_i64) << (StructType_STRUCT_HOSPITAL as i32)),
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
                0_u64,
                100_u32,
                0,
                40,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List2_36_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassBioLab_81: std::sync::OnceLock<ClassBioLab_81_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassBioLab_81_get() -> &'static BuildingTypeClass {
    &ClassBioLab_81.get_or_init(|| unsafe { __static_init_ClassBioLab_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassBioLab_81_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassBioLab_81.get_or_init(|| unsafe { __static_init_ClassBioLab_81() });
    &mut (*(cell as *const ClassBioLab_81_SyncCell<BuildingTypeClass> as *mut ClassBioLab_81_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassBarracks_82_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassBarracks_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassBarracks_82_SyncCell<T> {}
unsafe impl<T> Send for ClassBarracks_82_SyncCell<T> {}

unsafe fn __static_init_ClassBarracks_82() -> ClassBarracks_82_SyncCell<BuildingTypeClass> {
    ClassBarracks_82_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_BARRACKS,
                162,
                c"PYLE".as_ptr(),
                ((((((30) * (256)) / (24)) + ((((33) * (256)) / (24)) << (16))) as u64) as u32),
                0_u8,
                ((1_i64) << (StructType_STRUCT_POWER as i32)),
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
                0_u64,
                0_u32,
                0,
                20,
                BSizeType_BSIZE_22,
                (*ExitPyle_26_get_mut()).as_ptr(),
                (*List22_1100_33_get_mut()).as_ptr(),
                (*List22_0011_32_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassBarracks_82: std::sync::OnceLock<ClassBarracks_82_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassBarracks_82_get() -> &'static BuildingTypeClass {
    &ClassBarracks_82.get_or_init(|| unsafe { __static_init_ClassBarracks_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassBarracks_82_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassBarracks_82.get_or_init(|| unsafe { __static_init_ClassBarracks_82() });
    &mut (*(cell as *const ClassBarracks_82_SyncCell<BuildingTypeClass> as *mut ClassBarracks_82_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassHand_83_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassHand_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassHand_83_SyncCell<T> {}
unsafe impl<T> Send for ClassHand_83_SyncCell<T> {}

unsafe fn __static_init_ClassHand_83() -> ClassHand_83_SyncCell<BuildingTypeClass> {
    ClassHand_83_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_HAND,
                175,
                c"HAND".as_ptr(),
                ((((((36) * (256)) / (24)) + ((((63) * (256)) / (24)) << (16))) as u64) as u32),
                0_u8,
                ((1_i64) << (StructType_STRUCT_POWER as i32)),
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
                0_u64,
                0_u32,
                0,
                20,
                BSizeType_BSIZE_23,
                (*ExitHand_27_get_mut()).as_ptr(),
                (*ListHand_44_get_mut()).as_ptr(),
                (*OListHand_62_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassHand_83: std::sync::OnceLock<ClassHand_83_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassHand_83_get() -> &'static BuildingTypeClass {
    &ClassHand_83.get_or_init(|| unsafe { __static_init_ClassHand_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassHand_83_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassHand_83.get_or_init(|| unsafe { __static_init_ClassHand_83() });
    &mut (*(cell as *const ClassHand_83_SyncCell<BuildingTypeClass> as *mut ClassHand_83_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassTanker_84_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassTanker_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassTanker_84_SyncCell<T> {}
unsafe impl<T> Send for ClassTanker_84_SyncCell<T> {}

unsafe fn __static_init_ClassTanker_84() -> ClassTanker_84_SyncCell<BuildingTypeClass> {
    ClassTanker_84_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_TANKER,
                165,
                c"ARCO".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                ((1_i64) << (StructType_STRUCT_POWER as i32)),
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*List21_41_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassTanker_84: std::sync::OnceLock<ClassTanker_84_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassTanker_84_get() -> &'static BuildingTypeClass {
    &ClassTanker_84.get_or_init(|| unsafe { __static_init_ClassTanker_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassTanker_84_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassTanker_84.get_or_init(|| unsafe { __static_init_ClassTanker_84() });
    &mut (*(cell as *const ClassTanker_84_SyncCell<BuildingTypeClass> as *mut ClassTanker_84_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassRepair_85_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassRepair_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassRepair_85_SyncCell<T> {}
unsafe impl<T> Send for ClassRepair_85_SyncCell<T> {}

unsafe fn __static_init_ClassRepair_85() -> ClassRepair_85_SyncCell<BuildingTypeClass> {
    ClassRepair_85_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_REPAIR,
                177,
                c"FIX".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                5_u8,
                ((1_i64) << (StructType_STRUCT_POWER as i32)),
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
                0_u64,
                0_u32,
                0,
                30,
                BSizeType_BSIZE_33,
                std::ptr::null(),
                (*ListFix_34_get_mut()).as_ptr(),
                (*OListFix_58_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassRepair_85: std::sync::OnceLock<ClassRepair_85_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassRepair_85_get() -> &'static BuildingTypeClass {
    &ClassRepair_85.get_or_init(|| unsafe { __static_init_ClassRepair_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassRepair_85_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassRepair_85.get_or_init(|| unsafe { __static_init_ClassRepair_85() });
    &mut (*(cell as *const ClassRepair_85_SyncCell<BuildingTypeClass> as *mut ClassRepair_85_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV01_86_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV01_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV01_86_SyncCell<T> {}
unsafe impl<T> Send for ClassV01_86_SyncCell<T> {}

unsafe fn __static_init_ClassV01_86() -> ClassV01_86_SyncCell<BuildingTypeClass> {
    ClassV01_86_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V01,
                118,
                c"V01".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List0011_46_get_mut()).as_ptr(),
                (*List1100_50_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV01_86: std::sync::OnceLock<ClassV01_86_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV01_86_get() -> &'static BuildingTypeClass {
    &ClassV01_86.get_or_init(|| unsafe { __static_init_ClassV01_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV01_86_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV01_86.get_or_init(|| unsafe { __static_init_ClassV01_86() });
    &mut (*(cell as *const ClassV01_86_SyncCell<BuildingTypeClass> as *mut ClassV01_86_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV02_87_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV02_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV02_87_SyncCell<T> {}
unsafe impl<T> Send for ClassV02_87_SyncCell<T> {}

unsafe fn __static_init_ClassV02_87() -> ClassV02_87_SyncCell<BuildingTypeClass> {
    ClassV02_87_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V02,
                119,
                c"V02".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List0011_46_get_mut()).as_ptr(),
                (*List1100_50_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV02_87: std::sync::OnceLock<ClassV02_87_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV02_87_get() -> &'static BuildingTypeClass {
    &ClassV02_87.get_or_init(|| unsafe { __static_init_ClassV02_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV02_87_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV02_87.get_or_init(|| unsafe { __static_init_ClassV02_87() });
    &mut (*(cell as *const ClassV02_87_SyncCell<BuildingTypeClass> as *mut ClassV02_87_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV03_88_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV03_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV03_88_SyncCell<T> {}
unsafe impl<T> Send for ClassV03_88_SyncCell<T> {}

unsafe fn __static_init_ClassV03_88() -> ClassV03_88_SyncCell<BuildingTypeClass> {
    ClassV03_88_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V03,
                120,
                c"V03".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List0111_54_get_mut()).as_ptr(),
                (*List1000_52_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV03_88: std::sync::OnceLock<ClassV03_88_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV03_88_get() -> &'static BuildingTypeClass {
    &ClassV03_88.get_or_init(|| unsafe { __static_init_ClassV03_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV03_88_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV03_88.get_or_init(|| unsafe { __static_init_ClassV03_88() });
    &mut (*(cell as *const ClassV03_88_SyncCell<BuildingTypeClass> as *mut ClassV03_88_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV04_89_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV04_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV04_89_SyncCell<T> {}
unsafe impl<T> Send for ClassV04_89_SyncCell<T> {}

unsafe fn __static_init_ClassV04_89() -> ClassV04_89_SyncCell<BuildingTypeClass> {
    ClassV04_89_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V04,
                121,
                c"V04".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List0011_46_get_mut()).as_ptr(),
                (*List1100_50_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV04_89: std::sync::OnceLock<ClassV04_89_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV04_89_get() -> &'static BuildingTypeClass {
    &ClassV04_89.get_or_init(|| unsafe { __static_init_ClassV04_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV04_89_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV04_89.get_or_init(|| unsafe { __static_init_ClassV04_89() });
    &mut (*(cell as *const ClassV04_89_SyncCell<BuildingTypeClass> as *mut ClassV04_89_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV05_90_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV05_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV05_90_SyncCell<T> {}
unsafe impl<T> Send for ClassV05_90_SyncCell<T> {}

unsafe fn __static_init_ClassV05_90() -> ClassV05_90_SyncCell<BuildingTypeClass> {
    ClassV05_90_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V05,
                122,
                c"V05".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*List11_48_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV05_90: std::sync::OnceLock<ClassV05_90_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV05_90_get() -> &'static BuildingTypeClass {
    &ClassV05_90.get_or_init(|| unsafe { __static_init_ClassV05_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV05_90_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV05_90.get_or_init(|| unsafe { __static_init_ClassV05_90() });
    &mut (*(cell as *const ClassV05_90_SyncCell<BuildingTypeClass> as *mut ClassV05_90_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV06_91_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV06_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV06_91_SyncCell<T> {}
unsafe impl<T> Send for ClassV06_91_SyncCell<T> {}

unsafe fn __static_init_ClassV06_91() -> ClassV06_91_SyncCell<BuildingTypeClass> {
    ClassV06_91_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V06,
                123,
                c"V06".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*List11_48_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV06_91: std::sync::OnceLock<ClassV06_91_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV06_91_get() -> &'static BuildingTypeClass {
    &ClassV06_91.get_or_init(|| unsafe { __static_init_ClassV06_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV06_91_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV06_91.get_or_init(|| unsafe { __static_init_ClassV06_91() });
    &mut (*(cell as *const ClassV06_91_SyncCell<BuildingTypeClass> as *mut ClassV06_91_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV07_92_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV07_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV07_92_SyncCell<T> {}
unsafe impl<T> Send for ClassV07_92_SyncCell<T> {}

unsafe fn __static_init_ClassV07_92() -> ClassV07_92_SyncCell<BuildingTypeClass> {
    ClassV07_92_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V07,
                124,
                c"V07".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*List11_48_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV07_92: std::sync::OnceLock<ClassV07_92_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV07_92_get() -> &'static BuildingTypeClass {
    &ClassV07_92.get_or_init(|| unsafe { __static_init_ClassV07_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV07_92_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV07_92.get_or_init(|| unsafe { __static_init_ClassV07_92() });
    &mut (*(cell as *const ClassV07_92_SyncCell<BuildingTypeClass> as *mut ClassV07_92_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV08_93_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV08_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV08_93_SyncCell<T> {}
unsafe impl<T> Send for ClassV08_93_SyncCell<T> {}

unsafe fn __static_init_ClassV08_93() -> ClassV08_93_SyncCell<BuildingTypeClass> {
    ClassV08_93_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V08,
                125,
                c"V08".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV08_93: std::sync::OnceLock<ClassV08_93_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV08_93_get() -> &'static BuildingTypeClass {
    &ClassV08_93.get_or_init(|| unsafe { __static_init_ClassV08_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV08_93_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV08_93.get_or_init(|| unsafe { __static_init_ClassV08_93() });
    &mut (*(cell as *const ClassV08_93_SyncCell<BuildingTypeClass> as *mut ClassV08_93_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV09_94_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV09_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV09_94_SyncCell<T> {}
unsafe impl<T> Send for ClassV09_94_SyncCell<T> {}

unsafe fn __static_init_ClassV09_94() -> ClassV09_94_SyncCell<BuildingTypeClass> {
    ClassV09_94_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V09,
                126,
                c"V09".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV09_94: std::sync::OnceLock<ClassV09_94_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV09_94_get() -> &'static BuildingTypeClass {
    &ClassV09_94.get_or_init(|| unsafe { __static_init_ClassV09_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV09_94_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV09_94.get_or_init(|| unsafe { __static_init_ClassV09_94() });
    &mut (*(cell as *const ClassV09_94_SyncCell<BuildingTypeClass> as *mut ClassV09_94_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV10_95_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV10_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV10_95_SyncCell<T> {}
unsafe impl<T> Send for ClassV10_95_SyncCell<T> {}

unsafe fn __static_init_ClassV10_95() -> ClassV10_95_SyncCell<BuildingTypeClass> {
    ClassV10_95_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V10,
                127,
                c"V10".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV10_95: std::sync::OnceLock<ClassV10_95_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV10_95_get() -> &'static BuildingTypeClass {
    &ClassV10_95.get_or_init(|| unsafe { __static_init_ClassV10_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV10_95_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV10_95.get_or_init(|| unsafe { __static_init_ClassV10_95() });
    &mut (*(cell as *const ClassV10_95_SyncCell<BuildingTypeClass> as *mut ClassV10_95_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV11_96_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV11_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV11_96_SyncCell<T> {}
unsafe impl<T> Send for ClassV11_96_SyncCell<T> {}

unsafe fn __static_init_ClassV11_96() -> ClassV11_96_SyncCell<BuildingTypeClass> {
    ClassV11_96_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V11,
                128,
                c"V11".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV11_96: std::sync::OnceLock<ClassV11_96_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV11_96_get() -> &'static BuildingTypeClass {
    &ClassV11_96.get_or_init(|| unsafe { __static_init_ClassV11_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV11_96_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV11_96.get_or_init(|| unsafe { __static_init_ClassV11_96() });
    &mut (*(cell as *const ClassV11_96_SyncCell<BuildingTypeClass> as *mut ClassV11_96_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV12_97_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV12_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV12_97_SyncCell<T> {}
unsafe impl<T> Send for ClassV12_97_SyncCell<T> {}

unsafe fn __static_init_ClassV12_97() -> ClassV12_97_SyncCell<BuildingTypeClass> {
    ClassV12_97_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V12,
                129,
                c"V12".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV12_97: std::sync::OnceLock<ClassV12_97_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV12_97_get() -> &'static BuildingTypeClass {
    &ClassV12_97.get_or_init(|| unsafe { __static_init_ClassV12_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV12_97_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV12_97.get_or_init(|| unsafe { __static_init_ClassV12_97() });
    &mut (*(cell as *const ClassV12_97_SyncCell<BuildingTypeClass> as *mut ClassV12_97_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV13_98_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV13_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV13_98_SyncCell<T> {}
unsafe impl<T> Send for ClassV13_98_SyncCell<T> {}

unsafe fn __static_init_ClassV13_98() -> ClassV13_98_SyncCell<BuildingTypeClass> {
    ClassV13_98_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V13,
                130,
                c"V13".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV13_98: std::sync::OnceLock<ClassV13_98_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV13_98_get() -> &'static BuildingTypeClass {
    &ClassV13_98.get_or_init(|| unsafe { __static_init_ClassV13_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV13_98_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV13_98.get_or_init(|| unsafe { __static_init_ClassV13_98() });
    &mut (*(cell as *const ClassV13_98_SyncCell<BuildingTypeClass> as *mut ClassV13_98_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV14_99_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV14_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV14_99_SyncCell<T> {}
unsafe impl<T> Send for ClassV14_99_SyncCell<T> {}

unsafe fn __static_init_ClassV14_99() -> ClassV14_99_SyncCell<BuildingTypeClass> {
    ClassV14_99_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V14,
                131,
                c"V14".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV14_99: std::sync::OnceLock<ClassV14_99_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV14_99_get() -> &'static BuildingTypeClass {
    &ClassV14_99.get_or_init(|| unsafe { __static_init_ClassV14_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV14_99_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV14_99.get_or_init(|| unsafe { __static_init_ClassV14_99() });
    &mut (*(cell as *const ClassV14_99_SyncCell<BuildingTypeClass> as *mut ClassV14_99_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV15_100_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV15_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV15_100_SyncCell<T> {}
unsafe impl<T> Send for ClassV15_100_SyncCell<T> {}

unsafe fn __static_init_ClassV15_100() -> ClassV15_100_SyncCell<BuildingTypeClass> {
    ClassV15_100_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V15,
                132,
                c"V15".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV15_100: std::sync::OnceLock<ClassV15_100_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV15_100_get() -> &'static BuildingTypeClass {
    &ClassV15_100.get_or_init(|| unsafe { __static_init_ClassV15_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV15_100_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV15_100.get_or_init(|| unsafe { __static_init_ClassV15_100() });
    &mut (*(cell as *const ClassV15_100_SyncCell<BuildingTypeClass> as *mut ClassV15_100_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV16_101_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV16_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV16_101_SyncCell<T> {}
unsafe impl<T> Send for ClassV16_101_SyncCell<T> {}

unsafe fn __static_init_ClassV16_101() -> ClassV16_101_SyncCell<BuildingTypeClass> {
    ClassV16_101_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V16,
                133,
                c"V16".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV16_101: std::sync::OnceLock<ClassV16_101_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV16_101_get() -> &'static BuildingTypeClass {
    &ClassV16_101.get_or_init(|| unsafe { __static_init_ClassV16_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV16_101_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV16_101.get_or_init(|| unsafe { __static_init_ClassV16_101() });
    &mut (*(cell as *const ClassV16_101_SyncCell<BuildingTypeClass> as *mut ClassV16_101_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV17_102_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV17_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV17_102_SyncCell<T> {}
unsafe impl<T> Send for ClassV17_102_SyncCell<T> {}

unsafe fn __static_init_ClassV17_102() -> ClassV17_102_SyncCell<BuildingTypeClass> {
    ClassV17_102_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V17,
                134,
                c"V17".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV17_102: std::sync::OnceLock<ClassV17_102_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV17_102_get() -> &'static BuildingTypeClass {
    &ClassV17_102.get_or_init(|| unsafe { __static_init_ClassV17_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV17_102_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV17_102.get_or_init(|| unsafe { __static_init_ClassV17_102() });
    &mut (*(cell as *const ClassV17_102_SyncCell<BuildingTypeClass> as *mut ClassV17_102_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV18_103_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV18_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV18_103_SyncCell<T> {}
unsafe impl<T> Send for ClassV18_103_SyncCell<T> {}

unsafe fn __static_init_ClassV18_103() -> ClassV18_103_SyncCell<BuildingTypeClass> {
    ClassV18_103_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V18,
                135,
                c"V18".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV18_103: std::sync::OnceLock<ClassV18_103_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV18_103_get() -> &'static BuildingTypeClass {
    &ClassV18_103.get_or_init(|| unsafe { __static_init_ClassV18_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV18_103_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV18_103.get_or_init(|| unsafe { __static_init_ClassV18_103() });
    &mut (*(cell as *const ClassV18_103_SyncCell<BuildingTypeClass> as *mut ClassV18_103_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV19_104_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV19_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV19_104_SyncCell<T> {}
unsafe impl<T> Send for ClassV19_104_SyncCell<T> {}

unsafe fn __static_init_ClassV19_104() -> ClassV19_104_SyncCell<BuildingTypeClass> {
    ClassV19_104_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_PUMP,
                164,
                c"V19".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV19_104: std::sync::OnceLock<ClassV19_104_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV19_104_get() -> &'static BuildingTypeClass {
    &ClassV19_104.get_or_init(|| unsafe { __static_init_ClassV19_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV19_104_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV19_104.get_or_init(|| unsafe { __static_init_ClassV19_104() });
    &mut (*(cell as *const ClassV19_104_SyncCell<BuildingTypeClass> as *mut ClassV19_104_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV20_105_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV20_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV20_105_SyncCell<T> {}
unsafe impl<T> Send for ClassV20_105_SyncCell<T> {}

unsafe fn __static_init_ClassV20_105() -> ClassV20_105_SyncCell<BuildingTypeClass> {
    ClassV20_105_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V20,
                136,
                c"V20".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List0011_46_get_mut()).as_ptr(),
                (*List1100_50_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV20_105: std::sync::OnceLock<ClassV20_105_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV20_105_get() -> &'static BuildingTypeClass {
    &ClassV20_105.get_or_init(|| unsafe { __static_init_ClassV20_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV20_105_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV20_105.get_or_init(|| unsafe { __static_init_ClassV20_105() });
    &mut (*(cell as *const ClassV20_105_SyncCell<BuildingTypeClass> as *mut ClassV20_105_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV21_106_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV21_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV21_106_SyncCell<T> {}
unsafe impl<T> Send for ClassV21_106_SyncCell<T> {}

unsafe fn __static_init_ClassV21_106() -> ClassV21_106_SyncCell<BuildingTypeClass> {
    ClassV21_106_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V21,
                137,
                c"V21".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List1101_47_get_mut()).as_ptr(),
                (*List0010_51_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV21_106: std::sync::OnceLock<ClassV21_106_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV21_106_get() -> &'static BuildingTypeClass {
    &ClassV21_106.get_or_init(|| unsafe { __static_init_ClassV21_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV21_106_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV21_106.get_or_init(|| unsafe { __static_init_ClassV21_106() });
    &mut (*(cell as *const ClassV21_106_SyncCell<BuildingTypeClass> as *mut ClassV21_106_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV22_107_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV22_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV22_107_SyncCell<T> {}
unsafe impl<T> Send for ClassV22_107_SyncCell<T> {}

unsafe fn __static_init_ClassV22_107() -> ClassV22_107_SyncCell<BuildingTypeClass> {
    ClassV22_107_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V22,
                138,
                c"V22".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*List11_48_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV22_107: std::sync::OnceLock<ClassV22_107_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV22_107_get() -> &'static BuildingTypeClass {
    &ClassV22_107.get_or_init(|| unsafe { __static_init_ClassV22_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV22_107_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV22_107.get_or_init(|| unsafe { __static_init_ClassV22_107() });
    &mut (*(cell as *const ClassV22_107_SyncCell<BuildingTypeClass> as *mut ClassV22_107_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV23_108_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV23_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV23_108_SyncCell<T> {}
unsafe impl<T> Send for ClassV23_108_SyncCell<T> {}

unsafe fn __static_init_ClassV23_108() -> ClassV23_108_SyncCell<BuildingTypeClass> {
    ClassV23_108_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V23,
                139,
                c"V23".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV23_108: std::sync::OnceLock<ClassV23_108_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV23_108_get() -> &'static BuildingTypeClass {
    &ClassV23_108.get_or_init(|| unsafe { __static_init_ClassV23_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV23_108_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV23_108.get_or_init(|| unsafe { __static_init_ClassV23_108() });
    &mut (*(cell as *const ClassV23_108_SyncCell<BuildingTypeClass> as *mut ClassV23_108_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV24_109_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV24_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV24_109_SyncCell<T> {}
unsafe impl<T> Send for ClassV24_109_SyncCell<T> {}

unsafe fn __static_init_ClassV24_109() -> ClassV24_109_SyncCell<BuildingTypeClass> {
    ClassV24_109_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V24,
                140,
                c"V24".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List0011_46_get_mut()).as_ptr(),
                (*List1100_50_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV24_109: std::sync::OnceLock<ClassV24_109_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV24_109_get() -> &'static BuildingTypeClass {
    &ClassV24_109.get_or_init(|| unsafe { __static_init_ClassV24_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV24_109_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV24_109.get_or_init(|| unsafe { __static_init_ClassV24_109() });
    &mut (*(cell as *const ClassV24_109_SyncCell<BuildingTypeClass> as *mut ClassV24_109_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV25_110_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV25_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV25_110_SyncCell<T> {}
unsafe impl<T> Send for ClassV25_110_SyncCell<T> {}

unsafe fn __static_init_ClassV25_110() -> ClassV25_110_SyncCell<BuildingTypeClass> {
    ClassV25_110_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V25,
                141,
                c"V25".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_22,
                std::ptr::null(),
                (*List0111_54_get_mut()).as_ptr(),
                (*List1000_52_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV25_110: std::sync::OnceLock<ClassV25_110_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV25_110_get() -> &'static BuildingTypeClass {
    &ClassV25_110.get_or_init(|| unsafe { __static_init_ClassV25_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV25_110_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV25_110.get_or_init(|| unsafe { __static_init_ClassV25_110() });
    &mut (*(cell as *const ClassV25_110_SyncCell<BuildingTypeClass> as *mut ClassV25_110_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV26_111_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV26_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV26_111_SyncCell<T> {}
unsafe impl<T> Send for ClassV26_111_SyncCell<T> {}

unsafe fn __static_init_ClassV26_111() -> ClassV26_111_SyncCell<BuildingTypeClass> {
    ClassV26_111_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V26,
                142,
                c"V26".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*List11_48_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV26_111: std::sync::OnceLock<ClassV26_111_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV26_111_get() -> &'static BuildingTypeClass {
    &ClassV26_111.get_or_init(|| unsafe { __static_init_ClassV26_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV26_111_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV26_111.get_or_init(|| unsafe { __static_init_ClassV26_111() });
    &mut (*(cell as *const ClassV26_111_SyncCell<BuildingTypeClass> as *mut ClassV26_111_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV27_112_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV27_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV27_112_SyncCell<T> {}
unsafe impl<T> Send for ClassV27_112_SyncCell<T> {}

unsafe fn __static_init_ClassV27_112() -> ClassV27_112_SyncCell<BuildingTypeClass> {
    ClassV27_112_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V27,
                143,
                c"V27".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV27_112: std::sync::OnceLock<ClassV27_112_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV27_112_get() -> &'static BuildingTypeClass {
    &ClassV27_112.get_or_init(|| unsafe { __static_init_ClassV27_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV27_112_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV27_112.get_or_init(|| unsafe { __static_init_ClassV27_112() });
    &mut (*(cell as *const ClassV27_112_SyncCell<BuildingTypeClass> as *mut ClassV27_112_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV28_113_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV28_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV28_113_SyncCell<T> {}
unsafe impl<T> Send for ClassV28_113_SyncCell<T> {}

unsafe fn __static_init_ClassV28_113() -> ClassV28_113_SyncCell<BuildingTypeClass> {
    ClassV28_113_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V28,
                144,
                c"V28".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV28_113: std::sync::OnceLock<ClassV28_113_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV28_113_get() -> &'static BuildingTypeClass {
    &ClassV28_113.get_or_init(|| unsafe { __static_init_ClassV28_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV28_113_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV28_113.get_or_init(|| unsafe { __static_init_ClassV28_113() });
    &mut (*(cell as *const ClassV28_113_SyncCell<BuildingTypeClass> as *mut ClassV28_113_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV29_114_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV29_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV29_114_SyncCell<T> {}
unsafe impl<T> Send for ClassV29_114_SyncCell<T> {}

unsafe fn __static_init_ClassV29_114() -> ClassV29_114_SyncCell<BuildingTypeClass> {
    ClassV29_114_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V29,
                145,
                c"V29".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV29_114: std::sync::OnceLock<ClassV29_114_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV29_114_get() -> &'static BuildingTypeClass {
    &ClassV29_114.get_or_init(|| unsafe { __static_init_ClassV29_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV29_114_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV29_114.get_or_init(|| unsafe { __static_init_ClassV29_114() });
    &mut (*(cell as *const ClassV29_114_SyncCell<BuildingTypeClass> as *mut ClassV29_114_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV30_115_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV30_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV30_115_SyncCell<T> {}
unsafe impl<T> Send for ClassV30_115_SyncCell<T> {}

unsafe fn __static_init_ClassV30_115() -> ClassV30_115_SyncCell<BuildingTypeClass> {
    ClassV30_115_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V30,
                146,
                c"V30".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*List11_48_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV30_115: std::sync::OnceLock<ClassV30_115_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV30_115_get() -> &'static BuildingTypeClass {
    &ClassV30_115.get_or_init(|| unsafe { __static_init_ClassV30_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV30_115_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV30_115.get_or_init(|| unsafe { __static_init_ClassV30_115() });
    &mut (*(cell as *const ClassV30_115_SyncCell<BuildingTypeClass> as *mut ClassV30_115_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV31_116_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV31_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV31_116_SyncCell<T> {}
unsafe impl<T> Send for ClassV31_116_SyncCell<T> {}

unsafe fn __static_init_ClassV31_116() -> ClassV31_116_SyncCell<BuildingTypeClass> {
    ClassV31_116_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V31,
                147,
                c"V31".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*List11_48_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV31_116: std::sync::OnceLock<ClassV31_116_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV31_116_get() -> &'static BuildingTypeClass {
    &ClassV31_116.get_or_init(|| unsafe { __static_init_ClassV31_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV31_116_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV31_116.get_or_init(|| unsafe { __static_init_ClassV31_116() });
    &mut (*(cell as *const ClassV31_116_SyncCell<BuildingTypeClass> as *mut ClassV31_116_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV32_117_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV32_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV32_117_SyncCell<T> {}
unsafe impl<T> Send for ClassV32_117_SyncCell<T> {}

unsafe fn __static_init_ClassV32_117() -> ClassV32_117_SyncCell<BuildingTypeClass> {
    ClassV32_117_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V32,
                148,
                c"V32".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*List11_48_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV32_117: std::sync::OnceLock<ClassV32_117_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV32_117_get() -> &'static BuildingTypeClass {
    &ClassV32_117.get_or_init(|| unsafe { __static_init_ClassV32_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV32_117_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV32_117.get_or_init(|| unsafe { __static_init_ClassV32_117() });
    &mut (*(cell as *const ClassV32_117_SyncCell<BuildingTypeClass> as *mut ClassV32_117_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV33_118_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV33_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV33_118_SyncCell<T> {}
unsafe impl<T> Send for ClassV33_118_SyncCell<T> {}

unsafe fn __static_init_ClassV33_118() -> ClassV33_118_SyncCell<BuildingTypeClass> {
    ClassV33_118_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V33,
                149,
                c"V33".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_21,
                std::ptr::null(),
                (*List11_48_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV33_118: std::sync::OnceLock<ClassV33_118_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV33_118_get() -> &'static BuildingTypeClass {
    &ClassV33_118.get_or_init(|| unsafe { __static_init_ClassV33_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV33_118_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV33_118.get_or_init(|| unsafe { __static_init_ClassV33_118() });
    &mut (*(cell as *const ClassV33_118_SyncCell<BuildingTypeClass> as *mut ClassV33_118_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV34_119_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV34_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV34_119_SyncCell<T> {}
unsafe impl<T> Send for ClassV34_119_SyncCell<T> {}

unsafe fn __static_init_ClassV34_119() -> ClassV34_119_SyncCell<BuildingTypeClass> {
    ClassV34_119_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V34,
                150,
                c"V34".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV34_119: std::sync::OnceLock<ClassV34_119_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV34_119_get() -> &'static BuildingTypeClass {
    &ClassV34_119.get_or_init(|| unsafe { __static_init_ClassV34_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV34_119_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV34_119.get_or_init(|| unsafe { __static_init_ClassV34_119() });
    &mut (*(cell as *const ClassV34_119_SyncCell<BuildingTypeClass> as *mut ClassV34_119_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV35_120_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV35_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV35_120_SyncCell<T> {}
unsafe impl<T> Send for ClassV35_120_SyncCell<T> {}

unsafe fn __static_init_ClassV35_120() -> ClassV35_120_SyncCell<BuildingTypeClass> {
    ClassV35_120_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V35,
                151,
                c"V35".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV35_120: std::sync::OnceLock<ClassV35_120_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV35_120_get() -> &'static BuildingTypeClass {
    &ClassV35_120.get_or_init(|| unsafe { __static_init_ClassV35_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV35_120_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV35_120.get_or_init(|| unsafe { __static_init_ClassV35_120() });
    &mut (*(cell as *const ClassV35_120_SyncCell<BuildingTypeClass> as *mut ClassV35_120_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV36_121_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV36_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV36_121_SyncCell<T> {}
unsafe impl<T> Send for ClassV36_121_SyncCell<T> {}

unsafe fn __static_init_ClassV36_121() -> ClassV36_121_SyncCell<BuildingTypeClass> {
    ClassV36_121_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V36,
                152,
                c"V36".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV36_121: std::sync::OnceLock<ClassV36_121_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV36_121_get() -> &'static BuildingTypeClass {
    &ClassV36_121.get_or_init(|| unsafe { __static_init_ClassV36_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV36_121_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV36_121.get_or_init(|| unsafe { __static_init_ClassV36_121() });
    &mut (*(cell as *const ClassV36_121_SyncCell<BuildingTypeClass> as *mut ClassV36_121_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassV37_122_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassV37_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassV37_122_SyncCell<T> {}
unsafe impl<T> Send for ClassV37_122_SyncCell<T> {}

unsafe fn __static_init_ClassV37_122() -> ClassV37_122_SyncCell<BuildingTypeClass> {
    ClassV37_122_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_V37,
                153,
                c"V37".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_42,
                std::ptr::null(),
                (*ListWestwood_38_get_mut()).as_ptr(),
                (*OListWestwood_39_get_mut()).as_ptr(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassV37_122: std::sync::OnceLock<ClassV37_122_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassV37_122_get() -> &'static BuildingTypeClass {
    &ClassV37_122.get_or_init(|| unsafe { __static_init_ClassV37_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassV37_122_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassV37_122.get_or_init(|| unsafe { __static_init_ClassV37_122() });
    &mut (*(cell as *const ClassV37_122_SyncCell<BuildingTypeClass> as *mut ClassV37_122_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassMission_123_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassMission_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassMission_123_SyncCell<T> {}
unsafe impl<T> Send for ClassMission_123_SyncCell<T> {}

unsafe fn __static_init_ClassMission_123() -> ClassMission_123_SyncCell<BuildingTypeClass> {
    ClassMission_123_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_MISSION,
                154,
                c"MISS".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_32,
                std::ptr::null(),
                (*List32_31_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ClassMission_123: std::sync::OnceLock<ClassMission_123_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassMission_123_get() -> &'static BuildingTypeClass {
    &ClassMission_123.get_or_init(|| unsafe { __static_init_ClassMission_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassMission_123_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ClassMission_123.get_or_init(|| unsafe { __static_init_ClassMission_123() });
    &mut (*(cell as *const ClassMission_123_SyncCell<BuildingTypeClass> as *mut ClassMission_123_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Sandbag_124_SyncCell<T>(T);
impl<T> std::ops::Deref for Sandbag_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Sandbag_124_SyncCell<T> {}
unsafe impl<T> Send for Sandbag_124_SyncCell<T> {}

unsafe fn __static_init_Sandbag_124() -> Sandbag_124_SyncCell<BuildingTypeClass> {
    Sandbag_124_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_SANDBAG_WALL,
                166,
                c"SBAG".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                2_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Sandbag_124: std::sync::OnceLock<Sandbag_124_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Sandbag_124_get() -> &'static BuildingTypeClass {
    &Sandbag_124.get_or_init(|| unsafe { __static_init_Sandbag_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Sandbag_124_get_mut() -> &'static mut BuildingTypeClass {
    let cell = Sandbag_124.get_or_init(|| unsafe { __static_init_Sandbag_124() });
    &mut (*(cell as *const Sandbag_124_SyncCell<BuildingTypeClass> as *mut Sandbag_124_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Cyclone_125_SyncCell<T>(T);
impl<T> std::ops::Deref for Cyclone_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Cyclone_125_SyncCell<T> {}
unsafe impl<T> Send for Cyclone_125_SyncCell<T> {}

unsafe fn __static_init_Cyclone_125() -> Cyclone_125_SyncCell<BuildingTypeClass> {
    Cyclone_125_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_CYCLONE_WALL,
                167,
                c"CYCL".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                5_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Cyclone_125: std::sync::OnceLock<Cyclone_125_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Cyclone_125_get() -> &'static BuildingTypeClass {
    &Cyclone_125.get_or_init(|| unsafe { __static_init_Cyclone_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Cyclone_125_get_mut() -> &'static mut BuildingTypeClass {
    let cell = Cyclone_125.get_or_init(|| unsafe { __static_init_Cyclone_125() });
    &mut (*(cell as *const Cyclone_125_SyncCell<BuildingTypeClass> as *mut Cyclone_125_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brick_126_SyncCell<T>(T);
impl<T> std::ops::Deref for Brick_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brick_126_SyncCell<T> {}
unsafe impl<T> Send for Brick_126_SyncCell<T> {}

unsafe fn __static_init_Brick_126() -> Brick_126_SyncCell<BuildingTypeClass> {
    Brick_126_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_BRICK_WALL,
                168,
                c"BRIK".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                7_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Brick_126: std::sync::OnceLock<Brick_126_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brick_126_get() -> &'static BuildingTypeClass {
    &Brick_126.get_or_init(|| unsafe { __static_init_Brick_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brick_126_get_mut() -> &'static mut BuildingTypeClass {
    let cell = Brick_126.get_or_init(|| unsafe { __static_init_Brick_126() });
    &mut (*(cell as *const Brick_126_SyncCell<BuildingTypeClass> as *mut Brick_126_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Barbwire_127_SyncCell<T>(T);
impl<T> std::ops::Deref for Barbwire_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Barbwire_127_SyncCell<T> {}
unsafe impl<T> Send for Barbwire_127_SyncCell<T> {}

unsafe fn __static_init_Barbwire_127() -> Barbwire_127_SyncCell<BuildingTypeClass> {
    Barbwire_127_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_BARBWIRE_WALL,
                169,
                c"BARB".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                98_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Barbwire_127: std::sync::OnceLock<Barbwire_127_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Barbwire_127_get() -> &'static BuildingTypeClass {
    &Barbwire_127.get_or_init(|| unsafe { __static_init_Barbwire_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Barbwire_127_get_mut() -> &'static mut BuildingTypeClass {
    let cell = Barbwire_127.get_or_init(|| unsafe { __static_init_Barbwire_127() });
    &mut (*(cell as *const Barbwire_127_SyncCell<BuildingTypeClass> as *mut Barbwire_127_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Wood_128_SyncCell<T>(T);
impl<T> std::ops::Deref for Wood_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Wood_128_SyncCell<T> {}
unsafe impl<T> Send for Wood_128_SyncCell<T> {}

unsafe fn __static_init_Wood_128() -> Wood_128_SyncCell<BuildingTypeClass> {
    Wood_128_SyncCell(unsafe { 
        {
            let mut __v: BuildingTypeClass = std::mem::zeroed();
            BuildingTypeClass::construct(
                &raw mut __v,
                StructType_STRUCT_WOOD_WALL,
                170,
                c"WOOD".as_ptr(),
                ((((((0) * (256)) / (24)) + ((((0) * (256)) / (24)) << (16))) as u64) as u32),
                99_u8,
                0_i64,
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
                0_u64,
                0_u32,
                0,
                0,
                BSizeType_BSIZE_11,
                std::ptr::null(),
                (*List1_49_get_mut()).as_ptr(),
                std::ptr::null(),
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Wood_128: std::sync::OnceLock<Wood_128_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Wood_128_get() -> &'static BuildingTypeClass {
    &Wood_128.get_or_init(|| unsafe { __static_init_Wood_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Wood_128_get_mut() -> &'static mut BuildingTypeClass {
    let cell = Wood_128.get_or_init(|| unsafe { __static_init_Wood_128() });
    &mut (*(cell as *const Wood_128_SyncCell<BuildingTypeClass> as *mut Wood_128_SyncCell<BuildingTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pointers_25_SyncCell<T>(T);
impl<T> std::ops::Deref for Pointers_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pointers_25_SyncCell<T> {}
unsafe impl<T> Send for Pointers_25_SyncCell<T> {}

unsafe fn __static_init_Pointers_25() -> Pointers_25_SyncCell<[*const BuildingTypeClass; 65]> {
    Pointers_25_SyncCell(unsafe { 
        [
            (&raw const (*ClassWeapon_66_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassGTower_67_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassATower_68_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassObelisk_69_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassCommand_75_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassTurret_70_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassConst_71_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassRefinery_72_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassStorage_73_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassHelipad_74_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassSAM_76_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassAirStrip_77_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassPower_78_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassAdvancedPower_79_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassHospital_80_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassBarracks_82_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassTanker_84_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassRepair_85_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassBioLab_81_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassHand_83_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassTemple_64_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassEye_65_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassMission_123_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV01_86_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV02_87_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV03_88_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV04_89_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV05_90_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV06_91_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV07_92_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV08_93_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV09_94_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV10_95_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV11_96_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV12_97_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV13_98_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV14_99_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV15_100_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV16_101_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV17_102_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV18_103_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV19_104_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV20_105_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV21_106_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV22_107_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV23_108_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV24_109_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV25_110_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV26_111_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV27_112_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV28_113_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV29_114_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV30_115_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV31_116_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV32_117_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV33_118_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV34_119_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV35_120_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV36_121_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*ClassV37_122_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*Sandbag_124_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*Cyclone_125_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*Brick_126_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*Barbwire_127_get_mut())
                as *const BuildingTypeClass),
            (&raw const (*Wood_128_get_mut())
                as *const BuildingTypeClass),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Pointers_25: std::sync::OnceLock<Pointers_25_SyncCell<[*const BuildingTypeClass; 65]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pointers_25_get() -> &'static [*const BuildingTypeClass; 65] {
    &Pointers_25.get_or_init(|| unsafe { __static_init_Pointers_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pointers_25_get_mut() -> &'static mut [*const BuildingTypeClass; 65] {
    let cell = Pointers_25.get_or_init(|| unsafe { __static_init_Pointers_25() });
    &mut (*(cell as *const Pointers_25_SyncCell<[*const BuildingTypeClass; 65]> as *mut Pointers_25_SyncCell<[*const BuildingTypeClass; 65]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WarFactoryOverlay_129_SyncCell<T>(T);
impl<T> std::ops::Deref for WarFactoryOverlay_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WarFactoryOverlay_129_SyncCell<T> {}
unsafe impl<T> Send for WarFactoryOverlay_129_SyncCell<T> {}

unsafe fn __static_init_WarFactoryOverlay_129() -> WarFactoryOverlay_129_SyncCell<*const c_void> {
    WarFactoryOverlay_129_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static WarFactoryOverlay_129: std::sync::OnceLock<WarFactoryOverlay_129_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WarFactoryOverlay_129_get() -> &'static *const c_void {
    &WarFactoryOverlay_129.get_or_init(|| unsafe { __static_init_WarFactoryOverlay_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WarFactoryOverlay_129_get_mut() -> &'static mut *const c_void {
    let cell = WarFactoryOverlay_129.get_or_init(|| unsafe { __static_init_WarFactoryOverlay_129() });
    &mut (*(cell as *const WarFactoryOverlay_129_SyncCell<*const c_void> as *mut WarFactoryOverlay_129_SyncCell<*const c_void>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_130 {
    pub Class: StructType,
    pub Stage: BStateType,
    pub Start: i32,
    pub Length: i32,
    pub Rate: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _anims_131_SyncCell<T>(T);
impl<T> std::ops::Deref for _anims_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _anims_131_SyncCell<T> {}
unsafe impl<T> Send for _anims_131_SyncCell<T> {}

unsafe fn __static_init__anims_131() -> _anims_131_SyncCell<[anon_130; 29]> {
    _anims_131_SyncCell(unsafe { 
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

    })
}

/// The static, initialised exactly once.
pub static _anims_131: std::sync::OnceLock<_anims_131_SyncCell<[anon_130; 29]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _anims_131_get() -> &'static [anon_130; 29] {
    &_anims_131.get_or_init(|| unsafe { __static_init__anims_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _anims_131_get_mut() -> &'static mut [anon_130; 29] {
    let cell = _anims_131.get_or_init(|| unsafe { __static_init__anims_131() });
    &mut (*(cell as *const _anims_131_SyncCell<[anon_130; 29]> as *mut _anims_131_SyncCell<[anon_130; 29]>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_134 {
    pub Width: i32,
    pub Height: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _dimensions_135_SyncCell<T>(T);
impl<T> std::ops::Deref for _dimensions_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _dimensions_135_SyncCell<T> {}
unsafe impl<T> Send for _dimensions_135_SyncCell<T> {}

unsafe fn __static_init__dimensions_135() -> _dimensions_135_SyncCell<[anon_134; 9]> {
    _dimensions_135_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static _dimensions_135: std::sync::OnceLock<_dimensions_135_SyncCell<[anon_134; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _dimensions_135_get() -> &'static [anon_134; 9] {
    &_dimensions_135.get_or_init(|| unsafe { __static_init__dimensions_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _dimensions_135_get_mut() -> &'static mut [anon_134; 9] {
    let cell = _dimensions_135.get_or_init(|| unsafe { __static_init__dimensions_135() });
    &mut (*(cell as *const _dimensions_135_SyncCell<[anon_134; 9]> as *mut _dimensions_135_SyncCell<[anon_134; 9]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_136_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_136_SyncCell<T> {}
unsafe impl<T> Send for _list_136_SyncCell<T> {}

unsafe fn __static_init__list_136() -> _list_136_SyncCell<[i16; 25]> {
    _list_136_SyncCell(unsafe {  [0_i16; 25] 
    })
}

/// The static, initialised exactly once.
pub static _list_136: std::sync::OnceLock<_list_136_SyncCell<[i16; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_136_get() -> &'static [i16; 25] {
    &_list_136.get_or_init(|| unsafe { __static_init__list_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_136_get_mut() -> &'static mut [i16; 25] {
    let cell = _list_136.get_or_init(|| unsafe { __static_init__list_136() });
    &mut (*(cell as *const _list_136_SyncCell<[i16; 25]> as *mut _list_136_SyncCell<[i16; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _templap_137_SyncCell<T>(T);
impl<T> std::ops::Deref for _templap_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _templap_137_SyncCell<T> {}
unsafe impl<T> Send for _templap_137_SyncCell<T> {}

unsafe fn __static_init__templap_137() -> _templap_137_SyncCell<[i16; 1]> {
    _templap_137_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _templap_137: std::sync::OnceLock<_templap_137_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _templap_137_get() -> &'static [i16; 1] {
    &_templap_137.get_or_init(|| unsafe { __static_init__templap_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _templap_137_get_mut() -> &'static mut [i16; 1] {
    let cell = _templap_137.get_or_init(|| unsafe { __static_init__templap_137() });
    &mut (*(cell as *const _templap_137_SyncCell<[i16; 1]> as *mut _templap_137_SyncCell<[i16; 1]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _templap_138_SyncCell<T>(T);
impl<T> std::ops::Deref for _templap_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _templap_138_SyncCell<T> {}
unsafe impl<T> Send for _templap_138_SyncCell<T> {}

unsafe fn __static_init__templap_138() -> _templap_138_SyncCell<[i16; 1]> {
    _templap_138_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _templap_138: std::sync::OnceLock<_templap_138_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _templap_138_get() -> &'static [i16; 1] {
    &_templap_138.get_or_init(|| unsafe { __static_init__templap_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _templap_138_get_mut() -> &'static mut [i16; 1] {
    let cell = _templap_138.get_or_init(|| unsafe { __static_init__templap_138() });
    &mut (*(cell as *const _templap_138_SyncCell<[i16; 1]> as *mut _templap_138_SyncCell<[i16; 1]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct width_139_SyncCell<T>(T);
impl<T> std::ops::Deref for width_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for width_139_SyncCell<T> {}
unsafe impl<T> Send for width_139_SyncCell<T> {}

unsafe fn __static_init_width_139() -> width_139_SyncCell<[i32; 9]> {
    width_139_SyncCell(unsafe {  [1, 2, 1, 2, 2, 3, 3, 4, 5] 
    })
}

/// The static, initialised exactly once.
pub static width_139: std::sync::OnceLock<width_139_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn width_139_get() -> &'static [i32; 9] {
    &width_139.get_or_init(|| unsafe { __static_init_width_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn width_139_get_mut() -> &'static mut [i32; 9] {
    let cell = width_139.get_or_init(|| unsafe { __static_init_width_139() });
    &mut (*(cell as *const width_139_SyncCell<[i32; 9]> as *mut width_139_SyncCell<[i32; 9]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct height_140_SyncCell<T>(T);
impl<T> std::ops::Deref for height_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for height_140_SyncCell<T> {}
unsafe impl<T> Send for height_140_SyncCell<T> {}

unsafe fn __static_init_height_140() -> height_140_SyncCell<[i32; 9]> {
    height_140_SyncCell(unsafe {  [1, 1, 2, 2, 3, 2, 3, 2, 5] 
    })
}

/// The static, initialised exactly once.
pub static height_140: std::sync::OnceLock<height_140_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn height_140_get() -> &'static [i32; 9] {
    &height_140.get_or_init(|| unsafe { __static_init_height_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn height_140_get_mut() -> &'static mut [i32; 9] {
    let cell = height_140.get_or_init(|| unsafe { __static_init_height_140() });
    &mut (*(cell as *const height_140_SyncCell<[i32; 9]> as *mut height_140_SyncCell<[i32; 9]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_0_SyncCell<T> {}
unsafe impl<T> Send for Theaters_0_SyncCell<T> {}

unsafe fn __static_init_Theaters_0() -> Theaters_0_SyncCell<[TheaterDataType; 4]> {
    Theaters_0_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static Theaters_0: std::sync::OnceLock<Theaters_0_SyncCell<[TheaterDataType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_0_get() -> &'static [TheaterDataType; 4] {
    &Theaters_0.get_or_init(|| unsafe { __static_init_Theaters_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_0_get_mut() -> &'static mut [TheaterDataType; 4] {
    let cell = Theaters_0.get_or_init(|| unsafe { __static_init_Theaters_0() });
    &mut (*(cell as *const Theaters_0_SyncCell<[TheaterDataType; 4]> as *mut Theaters_0_SyncCell<[TheaterDataType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_1_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_1_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_1_SyncCell<T> {}

unsafe fn __static_init_LastTheater_1() -> LastTheater_1_SyncCell<TheaterType> {
    LastTheater_1_SyncCell(unsafe {  TheaterType_THEATER_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_1: std::sync::OnceLock<LastTheater_1_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_1_get() -> &'static TheaterType {
    &LastTheater_1.get_or_init(|| unsafe { __static_init_LastTheater_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_1_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_1.get_or_init(|| unsafe { __static_init_LastTheater_1() });
    &mut (*(cell as *const LastTheater_1_SyncCell<TheaterType> as *mut LastTheater_1_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitCosts_141_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitCosts_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitCosts_141_SyncCell<T> {}
unsafe impl<T> Send for UnitCosts_141_SyncCell<T> {}

unsafe fn __static_init_UnitCosts_141() -> UnitCosts_141_SyncCell<UnitTypeClass> {
    UnitCosts_141_SyncCell(unsafe {  UnitTypeClass { Cost: 1400 } 
    })
}

/// The static, initialised exactly once.
pub static UnitCosts_141: std::sync::OnceLock<UnitCosts_141_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitCosts_141_get() -> &'static UnitTypeClass {
    &UnitCosts_141.get_or_init(|| unsafe { __static_init_UnitCosts_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitCosts_141_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitCosts_141.get_or_init(|| unsafe { __static_init_UnitCosts_141() });
    &mut (*(cell as *const UnitCosts_141_SyncCell<UnitTypeClass> as *mut UnitCosts_141_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AircraftCosts_142_SyncCell<T>(T);
impl<T> std::ops::Deref for AircraftCosts_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AircraftCosts_142_SyncCell<T> {}
unsafe impl<T> Send for AircraftCosts_142_SyncCell<T> {}

unsafe fn __static_init_AircraftCosts_142() -> AircraftCosts_142_SyncCell<AircraftTypeClass> {
    AircraftCosts_142_SyncCell(unsafe {  AircraftTypeClass { Cost: 1200 } 
    })
}

/// The static, initialised exactly once.
pub static AircraftCosts_142: std::sync::OnceLock<AircraftCosts_142_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AircraftCosts_142_get() -> &'static AircraftTypeClass {
    &AircraftCosts_142.get_or_init(|| unsafe { __static_init_AircraftCosts_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AircraftCosts_142_get_mut() -> &'static mut AircraftTypeClass {
    let cell = AircraftCosts_142.get_or_init(|| unsafe { __static_init_AircraftCosts_142() });
    &mut (*(cell as *const AircraftCosts_142_SyncCell<AircraftTypeClass> as *mut AircraftCosts_142_SyncCell<AircraftTypeClass>)).0
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut _a0: UnitType) -> *const UnitTypeClass {
        return &(*UnitCosts_141_get_mut());
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut _a0: AircraftType) -> *const AircraftTypeClass {
        return &(*AircraftCosts_142_get_mut());
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BibType_143_SyncCell<T>(T);
impl<T> std::ops::Deref for BibType_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BibType_143_SyncCell<T> {}
unsafe impl<T> Send for BibType_143_SyncCell<T> {}

unsafe fn __static_init_BibType_143() -> BibType_143_SyncCell<SmudgeTypeClass> {
    BibType_143_SyncCell(unsafe {  <SmudgeTypeClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static BibType_143: std::sync::OnceLock<BibType_143_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BibType_143_get() -> &'static SmudgeTypeClass {
    &BibType_143.get_or_init(|| unsafe { __static_init_BibType_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BibType_143_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = BibType_143.get_or_init(|| unsafe { __static_init_BibType_143() });
    &mut (*(cell as *const BibType_143_SyncCell<SmudgeTypeClass> as *mut BibType_143_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BibOccupy_144_SyncCell<T>(T);
impl<T> std::ops::Deref for BibOccupy_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BibOccupy_144_SyncCell<T> {}
unsafe impl<T> Send for BibOccupy_144_SyncCell<T> {}

unsafe fn __static_init_BibOccupy_144() -> BibOccupy_144_SyncCell<[i16; 2]> {
    BibOccupy_144_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static BibOccupy_144: std::sync::OnceLock<BibOccupy_144_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BibOccupy_144_get() -> &'static [i16; 2] {
    &BibOccupy_144.get_or_init(|| unsafe { __static_init_BibOccupy_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BibOccupy_144_get_mut() -> &'static mut [i16; 2] {
    let cell = BibOccupy_144.get_or_init(|| unsafe { __static_init_BibOccupy_144() });
    &mut (*(cell as *const BibOccupy_144_SyncCell<[i16; 2]> as *mut BibOccupy_144_SyncCell<[i16; 2]>)).0
}
impl SmudgeTypeClass {
pub unsafe fn As_Reference(mut _a0: SmudgeType) -> *const SmudgeTypeClass {
        return &(*BibType_143_get_mut());
    }
pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        return (*BibOccupy_144_get_mut()).as_ptr();
    }
}

impl HouseClass {
    pub unsafe fn Can_Build(this: *const Self, mut _a0: StructType, mut _a1: HousesType) -> bool {
        return true;
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_12_SyncCell<T> {}
unsafe impl<T> Send for Buildings_12_SyncCell<T> {}

unsafe fn __static_init_Buildings_12() -> Buildings_12_SyncCell<BuildingHeap> {
    Buildings_12_SyncCell(unsafe { 
        {
            let mut __v: BuildingHeap = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Buildings_12: std::sync::OnceLock<Buildings_12_SyncCell<BuildingHeap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_12_get() -> &'static BuildingHeap {
    &Buildings_12.get_or_init(|| unsafe { __static_init_Buildings_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_12_get_mut() -> &'static mut BuildingHeap {
    let cell = Buildings_12.get_or_init(|| unsafe { __static_init_Buildings_12() });
    &mut (*(cell as *const Buildings_12_SyncCell<BuildingHeap> as *mut Buildings_12_SyncCell<BuildingHeap>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BdataHouseType_10_SyncCell<T>(T);
impl<T> std::ops::Deref for BdataHouseType_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BdataHouseType_10_SyncCell<T> {}
unsafe impl<T> Send for BdataHouseType_10_SyncCell<T> {}

unsafe fn __static_init_BdataHouseType_10() -> BdataHouseType_10_SyncCell<HouseTypeClass> {
    BdataHouseType_10_SyncCell(unsafe { 
        HouseTypeClass {
            House: HousesType_HOUSE_GOOD,
        }
    
    })
}

/// The static, initialised exactly once.
pub static BdataHouseType_10: std::sync::OnceLock<BdataHouseType_10_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BdataHouseType_10_get() -> &'static HouseTypeClass {
    &BdataHouseType_10.get_or_init(|| unsafe { __static_init_BdataHouseType_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BdataHouseType_10_get_mut() -> &'static mut HouseTypeClass {
    let cell = BdataHouseType_10.get_or_init(|| unsafe { __static_init_BdataHouseType_10() });
    &mut (*(cell as *const BdataHouseType_10_SyncCell<HouseTypeClass> as *mut BdataHouseType_10_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BdataHouse_9_SyncCell<T>(T);
impl<T> std::ops::Deref for BdataHouse_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BdataHouse_9_SyncCell<T> {}
unsafe impl<T> Send for BdataHouse_9_SyncCell<T> {}

unsafe fn __static_init_BdataHouse_9() -> BdataHouse_9_SyncCell<HouseClass> {
    BdataHouse_9_SyncCell(unsafe { 
        HouseClass {
            Class: (&raw mut (*BdataHouseType_10_get_mut())
                as *mut HouseTypeClass),
        }
    
    })
}

/// The static, initialised exactly once.
pub static BdataHouse_9: std::sync::OnceLock<BdataHouse_9_SyncCell<HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BdataHouse_9_get() -> &'static HouseClass {
    &BdataHouse_9.get_or_init(|| unsafe { __static_init_BdataHouse_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BdataHouse_9_get_mut() -> &'static mut HouseClass {
    let cell = BdataHouse_9.get_or_init(|| unsafe { __static_init_BdataHouse_9() });
    &mut (*(cell as *const BdataHouse_9_SyncCell<HouseClass> as *mut BdataHouse_9_SyncCell<HouseClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_13_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_13_SyncCell<T> {}
unsafe impl<T> Send for Special_13_SyncCell<T> {}

unsafe fn __static_init_Special_13() -> Special_13_SyncCell<SpecialClass> {
    Special_13_SyncCell(unsafe { 
        SpecialClass {
            IsRoad: 0,
            IsSeparate: 0,
            IsNamed: 0,
        }
    
    })
}

/// The static, initialised exactly once.
pub static Special_13: std::sync::OnceLock<Special_13_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_13_get() -> &'static SpecialClass {
    &Special_13.get_or_init(|| unsafe { __static_init_Special_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_13_get_mut() -> &'static mut SpecialClass {
    let cell = Special_13.get_or_init(|| unsafe { __static_init_Special_13() });
    &mut (*(cell as *const Special_13_SyncCell<SpecialClass> as *mut Special_13_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scenario_14_SyncCell<T>(T);
impl<T> std::ops::Deref for Scenario_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scenario_14_SyncCell<T> {}
unsafe impl<T> Send for Scenario_14_SyncCell<T> {}

unsafe fn __static_init_Scenario_14() -> Scenario_14_SyncCell<i32> {
    Scenario_14_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Scenario_14: std::sync::OnceLock<Scenario_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scenario_14_get() -> &'static i32 {
    &Scenario_14.get_or_init(|| unsafe { __static_init_Scenario_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scenario_14_get_mut() -> &'static mut i32 {
    let cell = Scenario_14.get_or_init(|| unsafe { __static_init_Scenario_14() });
    &mut (*(cell as *const Scenario_14_SyncCell<i32> as *mut Scenario_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_15_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_15_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_15() -> Debug_Map_15_SyncCell<bool> {
    Debug_Map_15_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_15: std::sync::OnceLock<Debug_Map_15_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_15_get() -> &'static bool {
    &Debug_Map_15.get_or_init(|| unsafe { __static_init_Debug_Map_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_15_get_mut() -> &'static mut bool {
    let cell = Debug_Map_15.get_or_init(|| unsafe { __static_init_Debug_Map_15() });
    &mut (*(cell as *const Debug_Map_15_SyncCell<bool> as *mut Debug_Map_15_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClearCell_145_SyncCell<T>(T);
impl<T> std::ops::Deref for ClearCell_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClearCell_145_SyncCell<T> {}
unsafe impl<T> Send for ClearCell_145_SyncCell<T> {}

unsafe fn __static_init_ClearCell_145() -> ClearCell_145_SyncCell<CellClass> {
    ClearCell_145_SyncCell(unsafe {  <CellClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static ClearCell_145: std::sync::OnceLock<ClearCell_145_SyncCell<CellClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClearCell_145_get() -> &'static CellClass {
    &ClearCell_145.get_or_init(|| unsafe { __static_init_ClearCell_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClearCell_145_get_mut() -> &'static mut CellClass {
    let cell = ClearCell_145.get_or_init(|| unsafe { __static_init_ClearCell_145() });
    &mut (*(cell as *const ClearCell_145_SyncCell<CellClass> as *mut ClearCell_145_SyncCell<CellClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_16_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_16_SyncCell<T> {}
unsafe impl<T> Send for Map_16_SyncCell<T> {}

unsafe fn __static_init_Map_16() -> Map_16_SyncCell<MapClass> {
    Map_16_SyncCell(unsafe {  <MapClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Map_16: std::sync::OnceLock<Map_16_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_16_get() -> &'static MapClass {
    &Map_16.get_or_init(|| unsafe { __static_init_Map_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_16_get_mut() -> &'static mut MapClass {
    let cell = Map_16.get_or_init(|| unsafe { __static_init_Map_16() });
    &mut (*(cell as *const Map_16_SyncCell<MapClass> as *mut Map_16_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BdataCreateCalls_17_SyncCell<T>(T);
impl<T> std::ops::Deref for BdataCreateCalls_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BdataCreateCalls_17_SyncCell<T> {}
unsafe impl<T> Send for BdataCreateCalls_17_SyncCell<T> {}

unsafe fn __static_init_BdataCreateCalls_17() -> BdataCreateCalls_17_SyncCell<i32> {
    BdataCreateCalls_17_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static BdataCreateCalls_17: std::sync::OnceLock<BdataCreateCalls_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BdataCreateCalls_17_get() -> &'static i32 {
    &BdataCreateCalls_17.get_or_init(|| unsafe { __static_init_BdataCreateCalls_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BdataCreateCalls_17_get_mut() -> &'static mut i32 {
    let cell = BdataCreateCalls_17.get_or_init(|| unsafe { __static_init_BdataCreateCalls_17() });
    &mut (*(cell as *const BdataCreateCalls_17_SyncCell<i32> as *mut BdataCreateCalls_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BdataCreateType_18_SyncCell<T>(T);
impl<T> std::ops::Deref for BdataCreateType_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BdataCreateType_18_SyncCell<T> {}
unsafe impl<T> Send for BdataCreateType_18_SyncCell<T> {}

unsafe fn __static_init_BdataCreateType_18() -> BdataCreateType_18_SyncCell<[i32; 32]> {
    BdataCreateType_18_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static BdataCreateType_18: std::sync::OnceLock<BdataCreateType_18_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BdataCreateType_18_get() -> &'static [i32; 32] {
    &BdataCreateType_18.get_or_init(|| unsafe { __static_init_BdataCreateType_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BdataCreateType_18_get_mut() -> &'static mut [i32; 32] {
    let cell = BdataCreateType_18.get_or_init(|| unsafe { __static_init_BdataCreateType_18() });
    &mut (*(cell as *const BdataCreateType_18_SyncCell<[i32; 32]> as *mut BdataCreateType_18_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BdataCreateHouse_19_SyncCell<T>(T);
impl<T> std::ops::Deref for BdataCreateHouse_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BdataCreateHouse_19_SyncCell<T> {}
unsafe impl<T> Send for BdataCreateHouse_19_SyncCell<T> {}

unsafe fn __static_init_BdataCreateHouse_19() -> BdataCreateHouse_19_SyncCell<[i32; 32]> {
    BdataCreateHouse_19_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static BdataCreateHouse_19: std::sync::OnceLock<BdataCreateHouse_19_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BdataCreateHouse_19_get() -> &'static [i32; 32] {
    &BdataCreateHouse_19.get_or_init(|| unsafe { __static_init_BdataCreateHouse_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BdataCreateHouse_19_get_mut() -> &'static mut [i32; 32] {
    let cell = BdataCreateHouse_19.get_or_init(|| unsafe { __static_init_BdataCreateHouse_19() });
    &mut (*(cell as *const BdataCreateHouse_19_SyncCell<[i32; 32]> as *mut BdataCreateHouse_19_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BdataUnlimboCalls_20_SyncCell<T>(T);
impl<T> std::ops::Deref for BdataUnlimboCalls_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BdataUnlimboCalls_20_SyncCell<T> {}
unsafe impl<T> Send for BdataUnlimboCalls_20_SyncCell<T> {}

unsafe fn __static_init_BdataUnlimboCalls_20() -> BdataUnlimboCalls_20_SyncCell<i32> {
    BdataUnlimboCalls_20_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static BdataUnlimboCalls_20: std::sync::OnceLock<BdataUnlimboCalls_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BdataUnlimboCalls_20_get() -> &'static i32 {
    &BdataUnlimboCalls_20.get_or_init(|| unsafe { __static_init_BdataUnlimboCalls_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BdataUnlimboCalls_20_get_mut() -> &'static mut i32 {
    let cell = BdataUnlimboCalls_20.get_or_init(|| unsafe { __static_init_BdataUnlimboCalls_20() });
    &mut (*(cell as *const BdataUnlimboCalls_20_SyncCell<i32> as *mut BdataUnlimboCalls_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BdataUnlimboType_21_SyncCell<T>(T);
impl<T> std::ops::Deref for BdataUnlimboType_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BdataUnlimboType_21_SyncCell<T> {}
unsafe impl<T> Send for BdataUnlimboType_21_SyncCell<T> {}

unsafe fn __static_init_BdataUnlimboType_21() -> BdataUnlimboType_21_SyncCell<[i32; 32]> {
    BdataUnlimboType_21_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static BdataUnlimboType_21: std::sync::OnceLock<BdataUnlimboType_21_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BdataUnlimboType_21_get() -> &'static [i32; 32] {
    &BdataUnlimboType_21.get_or_init(|| unsafe { __static_init_BdataUnlimboType_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BdataUnlimboType_21_get_mut() -> &'static mut [i32; 32] {
    let cell = BdataUnlimboType_21.get_or_init(|| unsafe { __static_init_BdataUnlimboType_21() });
    &mut (*(cell as *const BdataUnlimboType_21_SyncCell<[i32; 32]> as *mut BdataUnlimboType_21_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BdataUnlimboCoord_22_SyncCell<T>(T);
impl<T> std::ops::Deref for BdataUnlimboCoord_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BdataUnlimboCoord_22_SyncCell<T> {}
unsafe impl<T> Send for BdataUnlimboCoord_22_SyncCell<T> {}

unsafe fn __static_init_BdataUnlimboCoord_22() -> BdataUnlimboCoord_22_SyncCell<[u32; 32]> {
    BdataUnlimboCoord_22_SyncCell(unsafe {  [0_u32; 32] 
    })
}

/// The static, initialised exactly once.
pub static BdataUnlimboCoord_22: std::sync::OnceLock<BdataUnlimboCoord_22_SyncCell<[u32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BdataUnlimboCoord_22_get() -> &'static [u32; 32] {
    &BdataUnlimboCoord_22.get_or_init(|| unsafe { __static_init_BdataUnlimboCoord_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BdataUnlimboCoord_22_get_mut() -> &'static mut [u32; 32] {
    let cell = BdataUnlimboCoord_22.get_or_init(|| unsafe { __static_init_BdataUnlimboCoord_22() });
    &mut (*(cell as *const BdataUnlimboCoord_22_SyncCell<[u32; 32]> as *mut BdataUnlimboCoord_22_SyncCell<[u32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BdataUnlimboDir_23_SyncCell<T>(T);
impl<T> std::ops::Deref for BdataUnlimboDir_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BdataUnlimboDir_23_SyncCell<T> {}
unsafe impl<T> Send for BdataUnlimboDir_23_SyncCell<T> {}

unsafe fn __static_init_BdataUnlimboDir_23() -> BdataUnlimboDir_23_SyncCell<[i32; 32]> {
    BdataUnlimboDir_23_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static BdataUnlimboDir_23: std::sync::OnceLock<BdataUnlimboDir_23_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BdataUnlimboDir_23_get() -> &'static [i32; 32] {
    &BdataUnlimboDir_23.get_or_init(|| unsafe { __static_init_BdataUnlimboDir_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BdataUnlimboDir_23_get_mut() -> &'static mut [i32; 32] {
    let cell = BdataUnlimboDir_23.get_or_init(|| unsafe { __static_init_BdataUnlimboDir_23() });
    &mut (*(cell as *const BdataUnlimboDir_23_SyncCell<[i32; 32]> as *mut BdataUnlimboDir_23_SyncCell<[i32; 32]>)).0
}
pub unsafe fn stricmp_133(mut a: *const c_char, mut b: *const c_char) -> i32 {
    'loop_: while true {
        let mut ca: u8 = ((*a.postfix_inc()) as u8);
        let mut cb: u8 = ((*b.postfix_inc()) as u8);
        if ((ca as i32) >= (('A' as c_char) as i32))
            && ((ca as i32) <= (('Z' as c_char) as i32))
        {
            ca = (((ca as i32) + ((('a' as c_char) as i32) - (('A' as c_char) as i32)))
                as u8);
        }
        if ((cb as i32) >= (('A' as c_char) as i32))
            && ((cb as i32) <= (('Z' as c_char) as i32))
        {
            cb = (((cb as i32) + ((('a' as c_char) as i32) - (('A' as c_char) as i32)))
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
    let _ = ExitPyle_26_get();
    let _ = ExitHand_27_get();
    let _ = ExitWeap_28_get();
    let _ = ExitAirstrip_29_get();
    let _ = OListSAM_30_get();
    let _ = List32_31_get();
    let _ = List22_0011_32_get();
    let _ = List22_1100_33_get();
    let _ = ListFix_34_get();
    let _ = StoreList_35_get();
    let _ = List2_36_get();
    let _ = List42_37_get();
    let _ = ListWestwood_38_get();
    let _ = OListWestwood_39_get();
    let _ = ComList_40_get();
    let _ = List21_41_get();
    let _ = ListWeap_42_get();
    let _ = List12_43_get();
    let _ = ListHand_44_get();
    let _ = ListTmpl_45_get();
    let _ = List0011_46_get();
    let _ = List1101_47_get();
    let _ = List11_48_get();
    let _ = List1_49_get();
    let _ = List1100_50_get();
    let _ = List0010_51_get();
    let _ = List1000_52_get();
    let _ = List0100_53_get();
    let _ = List0111_54_get();
    let _ = List1011_55_get();
    let _ = List010111000_56_get();
    let _ = List101000111_57_get();
    let _ = OListFix_58_get();
    let _ = OListWeap_59_get();
    let _ = OComList_60_get();
    let _ = OList12_61_get();
    let _ = OListHand_62_get();
    let _ = OListTmpl_63_get();
    let _ = ClassTemple_64_get();
    let _ = ClassEye_65_get();
    let _ = ClassWeapon_66_get();
    let _ = ClassGTower_67_get();
    let _ = ClassATower_68_get();
    let _ = ClassObelisk_69_get();
    let _ = ClassTurret_70_get();
    let _ = ClassConst_71_get();
    let _ = ClassRefinery_72_get();
    let _ = ClassStorage_73_get();
    let _ = ClassHelipad_74_get();
    let _ = ClassCommand_75_get();
    let _ = ClassSAM_76_get();
    let _ = ClassAirStrip_77_get();
    let _ = ClassPower_78_get();
    let _ = ClassAdvancedPower_79_get();
    let _ = ClassHospital_80_get();
    let _ = ClassBioLab_81_get();
    let _ = ClassBarracks_82_get();
    let _ = ClassHand_83_get();
    let _ = ClassTanker_84_get();
    let _ = ClassRepair_85_get();
    let _ = ClassV01_86_get();
    let _ = ClassV02_87_get();
    let _ = ClassV03_88_get();
    let _ = ClassV04_89_get();
    let _ = ClassV05_90_get();
    let _ = ClassV06_91_get();
    let _ = ClassV07_92_get();
    let _ = ClassV08_93_get();
    let _ = ClassV09_94_get();
    let _ = ClassV10_95_get();
    let _ = ClassV11_96_get();
    let _ = ClassV12_97_get();
    let _ = ClassV13_98_get();
    let _ = ClassV14_99_get();
    let _ = ClassV15_100_get();
    let _ = ClassV16_101_get();
    let _ = ClassV17_102_get();
    let _ = ClassV18_103_get();
    let _ = ClassV19_104_get();
    let _ = ClassV20_105_get();
    let _ = ClassV21_106_get();
    let _ = ClassV22_107_get();
    let _ = ClassV23_108_get();
    let _ = ClassV24_109_get();
    let _ = ClassV25_110_get();
    let _ = ClassV26_111_get();
    let _ = ClassV27_112_get();
    let _ = ClassV28_113_get();
    let _ = ClassV29_114_get();
    let _ = ClassV30_115_get();
    let _ = ClassV31_116_get();
    let _ = ClassV32_117_get();
    let _ = ClassV33_118_get();
    let _ = ClassV34_119_get();
    let _ = ClassV35_120_get();
    let _ = ClassV36_121_get();
    let _ = ClassV37_122_get();
    let _ = ClassMission_123_get();
    let _ = Sandbag_124_get();
    let _ = Cyclone_125_get();
    let _ = Brick_126_get();
    let _ = Barbwire_127_get();
    let _ = Wood_128_get();
    let _ = Pointers_25_get();
    let _ = WarFactoryOverlay_129_get();
    let _ = Theaters_0_get();
    let _ = LastTheater_1_get();
    let _ = UnitCosts_141_get();
    let _ = AircraftCosts_142_get();
    let _ = BibType_143_get();
    let _ = BibOccupy_144_get();
    let _ = Buildings_12_get();
    let _ = BdataHouseType_10_get();
    let _ = BdataHouse_9_get();
    let _ = Special_13_get();
    let _ = Scenario_14_get();
    let _ = Debug_Map_15_get();
    let _ = ClearCell_145_get();
    let _ = Map_16_get();
    let _ = BdataCreateCalls_17_get();
    let _ = BdataCreateType_18_get();
    let _ = BdataCreateHouse_19_get();
    let _ = BdataUnlimboCalls_20_get();
    let _ = BdataUnlimboType_21_get();
    let _ = BdataUnlimboCoord_22_get();
    let _ = BdataUnlimboDir_23_get();
}
