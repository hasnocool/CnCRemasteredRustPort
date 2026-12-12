use std::ffi::{c_char, c_void};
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
pub type AnimType = c_char;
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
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
pub type SpeedType = c_char;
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
#[derive(Copy, Clone, Default)]
pub struct WeaponTypeClass {
    pub Attack: u8,
    pub ROF: u8,
    pub Range: i32,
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub unsafe fn Get_Resolution_Factor_7() -> i32 {
    return (1);
}
pub unsafe fn Get_Build_Frame_Width_8(mut _a0: *const c_void) -> u16 {
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Height_9(mut _a0: *const c_void) -> u16 {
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
#[derive(Copy, Clone, Default)]
pub struct UnitClass {
    pub Type: UnitType,
    pub House: HousesType,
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    pub ToBuild: RTTIType,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type anon_12 = u32;
pub const anon_12_BUILDINGS_CAPACITY: anon_12 = 16;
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
pub unsafe fn _makepath_22(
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
    // The flattened shipped base prefix.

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
    // The flattened shipped base prefix.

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
    pub Pre: i32,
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
        (&raw mut (*this).Pre).write(0_i32);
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
        risk = risk;
        (*this).Risk = 0;
        if ((primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
            (*this).Risk = ((((*Weapons_4_get_mut())
                [(primary) as usize]
                .Attack as i32)
                * (((*Weapons_4_get_mut())
                    [(primary) as usize]
                    .Range)
                    >> (4)))
                / ((*Weapons_4_get_mut())[(primary) as usize]
                    .ROF as i32));
        }
    }
pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const c_void {
        return (*this).CameoData;
    }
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
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {
    // The flattened shipped base prefix.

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
    pub Pre: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub MaxAmmo: i32,
    pub Ownable: u16,
    pub CameoData: *const c_void,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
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
        mut ininame: *const c_char,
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
        TechnoTypeClass::construct(
            this.cast(),
            name,
            ininame,
            level,
            pre,
            is_leader,
            false,
            is_nominal,
            is_transporter,
            false,
            is_crushable,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            false,
            is_twoshooter,
            is_turret_equipped,
            is_repairable,
            is_buildable,
            is_crew,
            ammo,
            strength,
            maxSpeed,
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
        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).Speed).write((0 as c_char));
        (&raw mut (*this).ROT).write(0_u8);
        (&raw mut (*this).TurretOffset).write(0_i8);
        (&raw mut (*this).Mission).write((0 as c_char));
        (&raw mut (*this).Explosion).write((0 as c_char));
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
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        if (((*this).Type as i32) == (UnitType_UNIT_GUNBOAT as i32)) {
            return (&(*_gun_50_get_mut())[(0) as usize]
                as *const i16);
        }
        return (&(*_simple_49_get_mut())[(0) as usize]
            as *const i16);
    }
pub unsafe fn From_Name(mut name: *const c_char) -> UnitType {
        if !(name).is_null() {
            {
                let mut classid: UnitType = UnitType_UNIT_FIRST;
                'loop_: while ((classid as i32) < (UnitType_UNIT_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_51(
                                (*(*Pointers_26_get_mut())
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
pub unsafe fn One_Time() {
        {
            let mut index: UnitType = UnitType_UNIT_FIRST;
            'loop_: while ((index as i32) < (UnitType_UNIT_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                    let uclass: *const UnitTypeClass =
                        (unsafe { UnitTypeClass::As_Reference(index) });
                    let mut file: CCFileClass = std::mem::zeroed();
                    let mut largest: i32 = 0_i32;
                    let mut ptr: *const c_void = std::ptr::null();
                    largest = 0;
                    if ((*uclass).IsBuildable != 0) {
                        if ((unsafe { Get_Resolution_Factor_7() }) != 0) {
                            (unsafe {
                                cnc_sprintf(
                                    buffer.as_mut_ptr(),
                                    c"%sICNH".as_ptr(),
                                    Box::new([CrtArg::Str((*uclass).IniName.as_ptr())]),
                                )
                            });
                        } else {
                            (unsafe {
                                cnc_sprintf(
                                    buffer.as_mut_ptr(),
                                    c"%sICON".as_ptr(),
                                    Box::new([CrtArg::Str((*uclass).IniName.as_ptr())]),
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
        if !(!(*WakeShapes_25_get_mut()).is_null()) {
            (*WakeShapes_25_get_mut()) =
                (unsafe { MixFileClass::Retrieve(c"WAKE.SHP".as_ptr()) });
        }
    }
pub unsafe fn Init(mut theater: TheaterType) {
        if ((unsafe { Get_Resolution_Factor_7() }) != 0) {
            if ((theater as i32)
                != ((*LastTheater_6_get_mut()) as i32))
            {
                let mut cameo_ptr: *const c_void = std::ptr::null();
                let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                {
                    let mut index: UnitType = UnitType_UNIT_FIRST;
                    'loop_: while ((index as i32) < (UnitType_UNIT_COUNT as i32)) {
                        'for_body: {
                            let uclass: *const UnitTypeClass =
                                (unsafe { UnitTypeClass::As_Reference(index) });
                            (*(&raw const (*uclass).CameoData).cast_mut()) = std::ptr::null();
                            if ((*uclass).IsBuildable != 0) {
                                (unsafe {
                                    cnc_sprintf(
                                        buffer.as_mut_ptr(),
                                        c"%sICNH".as_ptr(),
                                        Box::new([CrtArg::Str((*uclass).IniName.as_ptr())]),
                                    )
                                });
                                (unsafe {
                                    _makepath_22(
                                        fullname.as_mut_ptr(),
                                        std::ptr::null(),
                                        std::ptr::null(),
                                        (buffer.as_mut_ptr()).cast_const(),
                                        (*Theaters_5_get_mut())[(theater) as usize]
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
pub unsafe fn Create_And_Place(
        this: *const Self,
        mut cell: i16,
        mut house: HousesType,
    ) -> bool {
        let mut unit: *mut UnitClass = {
            let __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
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
pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p as *mut ObjectClass
        });
    }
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
                        &raw const (*Buildings_13_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        BuildingHeap::Ptr(
                            &raw const (*Buildings_13_get_mut()),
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
pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &(*(*Pointers_26_get_mut())[(type_) as usize]);
    }
pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        if (((*this).Type as i32) == (UnitType_UNIT_GUNBOAT as i32)) {
            (*width) = 46;
            (*height) = 18;
        } else {
            (*width) = (((*this).MaxSize) - (((*this).MaxSize) / (4)));
            (*height) = (((*this).MaxSize) - (((*this).MaxSize) / (4)));
        }
    }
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
pub unsafe fn Repair_Step(this: *const Self) -> i32 {
        return ((UnitTypeClass_UnitTypeClassRepairEnums_REPAIR_STEP) as i32);
    }
pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        if (((*this).Type as i32) == (UnitType_UNIT_HARVESTER as i32)) {
            return ((UnitTypeClass_UnitTypeClassRepairEnums_FULL_LOAD_CREDITS as i32) / (100));
        }
        if ((*this).IsTransporter != 0) {
            return (unsafe { TechnoTypeClass::Max_Passengers(this.cast()) });
        }
        return (0);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WakeShapes_25_SyncCell<T>(T);
impl<T> std::ops::Deref for WakeShapes_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WakeShapes_25_SyncCell<T> {}
unsafe impl<T> Send for WakeShapes_25_SyncCell<T> {}

unsafe fn __static_init_WakeShapes_25() -> WakeShapes_25_SyncCell<*const c_void> {
    WakeShapes_25_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static WakeShapes_25: std::sync::OnceLock<WakeShapes_25_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WakeShapes_25_get() -> &'static *const c_void {
    &WakeShapes_25.get_or_init(|| unsafe { __static_init_WakeShapes_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WakeShapes_25_get_mut() -> &'static mut *const c_void {
    let cell = WakeShapes_25.get_or_init(|| unsafe { __static_init_WakeShapes_25() });
    &mut (*(cell as *const WakeShapes_25_SyncCell<*const c_void> as *mut WakeShapes_25_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitVisceroid_27_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitVisceroid_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitVisceroid_27_SyncCell<T> {}
unsafe impl<T> Send for UnitVisceroid_27_SyncCell<T> {}

unsafe fn __static_init_UnitVisceroid_27() -> UnitVisceroid_27_SyncCell<UnitTypeClass> {
    UnitVisceroid_27_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitVisceroid_27: std::sync::OnceLock<UnitVisceroid_27_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitVisceroid_27_get() -> &'static UnitTypeClass {
    &UnitVisceroid_27.get_or_init(|| unsafe { __static_init_UnitVisceroid_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitVisceroid_27_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitVisceroid_27.get_or_init(|| unsafe { __static_init_UnitVisceroid_27() });
    &mut (*(cell as *const UnitVisceroid_27_SyncCell<UnitTypeClass> as *mut UnitVisceroid_27_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitFTank_28_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitFTank_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitFTank_28_SyncCell<T> {}
unsafe impl<T> Send for UnitFTank_28_SyncCell<T> {}

unsafe fn __static_init_UnitFTank_28() -> UnitFTank_28_SyncCell<UnitTypeClass> {
    UnitFTank_28_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitFTank_28: std::sync::OnceLock<UnitFTank_28_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitFTank_28_get() -> &'static UnitTypeClass {
    &UnitFTank_28.get_or_init(|| unsafe { __static_init_UnitFTank_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitFTank_28_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitFTank_28.get_or_init(|| unsafe { __static_init_UnitFTank_28() });
    &mut (*(cell as *const UnitFTank_28_SyncCell<UnitTypeClass> as *mut UnitFTank_28_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitSTank_29_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitSTank_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitSTank_29_SyncCell<T> {}
unsafe impl<T> Send for UnitSTank_29_SyncCell<T> {}

unsafe fn __static_init_UnitSTank_29() -> UnitSTank_29_SyncCell<UnitTypeClass> {
    UnitSTank_29_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitSTank_29: std::sync::OnceLock<UnitSTank_29_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitSTank_29_get() -> &'static UnitTypeClass {
    &UnitSTank_29.get_or_init(|| unsafe { __static_init_UnitSTank_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitSTank_29_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitSTank_29.get_or_init(|| unsafe { __static_init_UnitSTank_29() });
    &mut (*(cell as *const UnitSTank_29_SyncCell<UnitTypeClass> as *mut UnitSTank_29_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitLTank_30_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitLTank_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitLTank_30_SyncCell<T> {}
unsafe impl<T> Send for UnitLTank_30_SyncCell<T> {}

unsafe fn __static_init_UnitLTank_30() -> UnitLTank_30_SyncCell<UnitTypeClass> {
    UnitLTank_30_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitLTank_30: std::sync::OnceLock<UnitLTank_30_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitLTank_30_get() -> &'static UnitTypeClass {
    &UnitLTank_30.get_or_init(|| unsafe { __static_init_UnitLTank_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitLTank_30_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitLTank_30.get_or_init(|| unsafe { __static_init_UnitLTank_30() });
    &mut (*(cell as *const UnitLTank_30_SyncCell<UnitTypeClass> as *mut UnitLTank_30_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitMTank_31_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitMTank_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitMTank_31_SyncCell<T> {}
unsafe impl<T> Send for UnitMTank_31_SyncCell<T> {}

unsafe fn __static_init_UnitMTank_31() -> UnitMTank_31_SyncCell<UnitTypeClass> {
    UnitMTank_31_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitMTank_31: std::sync::OnceLock<UnitMTank_31_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitMTank_31_get() -> &'static UnitTypeClass {
    &UnitMTank_31.get_or_init(|| unsafe { __static_init_UnitMTank_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitMTank_31_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitMTank_31.get_or_init(|| unsafe { __static_init_UnitMTank_31() });
    &mut (*(cell as *const UnitMTank_31_SyncCell<UnitTypeClass> as *mut UnitMTank_31_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitHTank_32_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitHTank_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitHTank_32_SyncCell<T> {}
unsafe impl<T> Send for UnitHTank_32_SyncCell<T> {}

unsafe fn __static_init_UnitHTank_32() -> UnitHTank_32_SyncCell<UnitTypeClass> {
    UnitHTank_32_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitHTank_32: std::sync::OnceLock<UnitHTank_32_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitHTank_32_get() -> &'static UnitTypeClass {
    &UnitHTank_32.get_or_init(|| unsafe { __static_init_UnitHTank_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitHTank_32_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitHTank_32.get_or_init(|| unsafe { __static_init_UnitHTank_32() });
    &mut (*(cell as *const UnitHTank_32_SyncCell<UnitTypeClass> as *mut UnitHTank_32_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitMHQ_33_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitMHQ_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitMHQ_33_SyncCell<T> {}
unsafe impl<T> Send for UnitMHQ_33_SyncCell<T> {}

unsafe fn __static_init_UnitMHQ_33() -> UnitMHQ_33_SyncCell<UnitTypeClass> {
    UnitMHQ_33_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitMHQ_33: std::sync::OnceLock<UnitMHQ_33_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitMHQ_33_get() -> &'static UnitTypeClass {
    &UnitMHQ_33.get_or_init(|| unsafe { __static_init_UnitMHQ_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitMHQ_33_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitMHQ_33.get_or_init(|| unsafe { __static_init_UnitMHQ_33() });
    &mut (*(cell as *const UnitMHQ_33_SyncCell<UnitTypeClass> as *mut UnitMHQ_33_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitHover_34_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitHover_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitHover_34_SyncCell<T> {}
unsafe impl<T> Send for UnitHover_34_SyncCell<T> {}

unsafe fn __static_init_UnitHover_34() -> UnitHover_34_SyncCell<UnitTypeClass> {
    UnitHover_34_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitHover_34: std::sync::OnceLock<UnitHover_34_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitHover_34_get() -> &'static UnitTypeClass {
    &UnitHover_34.get_or_init(|| unsafe { __static_init_UnitHover_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitHover_34_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitHover_34.get_or_init(|| unsafe { __static_init_UnitHover_34() });
    &mut (*(cell as *const UnitHover_34_SyncCell<UnitTypeClass> as *mut UnitHover_34_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitSAM_35_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitSAM_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitSAM_35_SyncCell<T> {}
unsafe impl<T> Send for UnitSAM_35_SyncCell<T> {}

unsafe fn __static_init_UnitSAM_35() -> UnitSAM_35_SyncCell<UnitTypeClass> {
    UnitSAM_35_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitSAM_35: std::sync::OnceLock<UnitSAM_35_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitSAM_35_get() -> &'static UnitTypeClass {
    &UnitSAM_35.get_or_init(|| unsafe { __static_init_UnitSAM_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitSAM_35_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitSAM_35.get_or_init(|| unsafe { __static_init_UnitSAM_35() });
    &mut (*(cell as *const UnitSAM_35_SyncCell<UnitTypeClass> as *mut UnitSAM_35_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitArty_36_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitArty_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitArty_36_SyncCell<T> {}
unsafe impl<T> Send for UnitArty_36_SyncCell<T> {}

unsafe fn __static_init_UnitArty_36() -> UnitArty_36_SyncCell<UnitTypeClass> {
    UnitArty_36_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitArty_36: std::sync::OnceLock<UnitArty_36_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitArty_36_get() -> &'static UnitTypeClass {
    &UnitArty_36.get_or_init(|| unsafe { __static_init_UnitArty_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitArty_36_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitArty_36.get_or_init(|| unsafe { __static_init_UnitArty_36() });
    &mut (*(cell as *const UnitArty_36_SyncCell<UnitTypeClass> as *mut UnitArty_36_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitHarvester_37_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitHarvester_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitHarvester_37_SyncCell<T> {}
unsafe impl<T> Send for UnitHarvester_37_SyncCell<T> {}

unsafe fn __static_init_UnitHarvester_37() -> UnitHarvester_37_SyncCell<UnitTypeClass> {
    UnitHarvester_37_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitHarvester_37: std::sync::OnceLock<UnitHarvester_37_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitHarvester_37_get() -> &'static UnitTypeClass {
    &UnitHarvester_37.get_or_init(|| unsafe { __static_init_UnitHarvester_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitHarvester_37_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitHarvester_37.get_or_init(|| unsafe { __static_init_UnitHarvester_37() });
    &mut (*(cell as *const UnitHarvester_37_SyncCell<UnitTypeClass> as *mut UnitHarvester_37_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitMCV_38_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitMCV_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitMCV_38_SyncCell<T> {}
unsafe impl<T> Send for UnitMCV_38_SyncCell<T> {}

unsafe fn __static_init_UnitMCV_38() -> UnitMCV_38_SyncCell<UnitTypeClass> {
    UnitMCV_38_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitMCV_38: std::sync::OnceLock<UnitMCV_38_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitMCV_38_get() -> &'static UnitTypeClass {
    &UnitMCV_38.get_or_init(|| unsafe { __static_init_UnitMCV_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitMCV_38_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitMCV_38.get_or_init(|| unsafe { __static_init_UnitMCV_38() });
    &mut (*(cell as *const UnitMCV_38_SyncCell<UnitTypeClass> as *mut UnitMCV_38_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitJeep_39_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitJeep_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitJeep_39_SyncCell<T> {}
unsafe impl<T> Send for UnitJeep_39_SyncCell<T> {}

unsafe fn __static_init_UnitJeep_39() -> UnitJeep_39_SyncCell<UnitTypeClass> {
    UnitJeep_39_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitJeep_39: std::sync::OnceLock<UnitJeep_39_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitJeep_39_get() -> &'static UnitTypeClass {
    &UnitJeep_39.get_or_init(|| unsafe { __static_init_UnitJeep_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitJeep_39_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitJeep_39.get_or_init(|| unsafe { __static_init_UnitJeep_39() });
    &mut (*(cell as *const UnitJeep_39_SyncCell<UnitTypeClass> as *mut UnitJeep_39_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitBuggy_40_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitBuggy_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitBuggy_40_SyncCell<T> {}
unsafe impl<T> Send for UnitBuggy_40_SyncCell<T> {}

unsafe fn __static_init_UnitBuggy_40() -> UnitBuggy_40_SyncCell<UnitTypeClass> {
    UnitBuggy_40_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitBuggy_40: std::sync::OnceLock<UnitBuggy_40_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitBuggy_40_get() -> &'static UnitTypeClass {
    &UnitBuggy_40.get_or_init(|| unsafe { __static_init_UnitBuggy_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitBuggy_40_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitBuggy_40.get_or_init(|| unsafe { __static_init_UnitBuggy_40() });
    &mut (*(cell as *const UnitBuggy_40_SyncCell<UnitTypeClass> as *mut UnitBuggy_40_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitBike_41_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitBike_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitBike_41_SyncCell<T> {}
unsafe impl<T> Send for UnitBike_41_SyncCell<T> {}

unsafe fn __static_init_UnitBike_41() -> UnitBike_41_SyncCell<UnitTypeClass> {
    UnitBike_41_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitBike_41: std::sync::OnceLock<UnitBike_41_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitBike_41_get() -> &'static UnitTypeClass {
    &UnitBike_41.get_or_init(|| unsafe { __static_init_UnitBike_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitBike_41_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitBike_41.get_or_init(|| unsafe { __static_init_UnitBike_41() });
    &mut (*(cell as *const UnitBike_41_SyncCell<UnitTypeClass> as *mut UnitBike_41_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitMLRS_42_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitMLRS_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitMLRS_42_SyncCell<T> {}
unsafe impl<T> Send for UnitMLRS_42_SyncCell<T> {}

unsafe fn __static_init_UnitMLRS_42() -> UnitMLRS_42_SyncCell<UnitTypeClass> {
    UnitMLRS_42_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitMLRS_42: std::sync::OnceLock<UnitMLRS_42_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitMLRS_42_get() -> &'static UnitTypeClass {
    &UnitMLRS_42.get_or_init(|| unsafe { __static_init_UnitMLRS_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitMLRS_42_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitMLRS_42.get_or_init(|| unsafe { __static_init_UnitMLRS_42() });
    &mut (*(cell as *const UnitMLRS_42_SyncCell<UnitTypeClass> as *mut UnitMLRS_42_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitAPC_43_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitAPC_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitAPC_43_SyncCell<T> {}
unsafe impl<T> Send for UnitAPC_43_SyncCell<T> {}

unsafe fn __static_init_UnitAPC_43() -> UnitAPC_43_SyncCell<UnitTypeClass> {
    UnitAPC_43_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitAPC_43: std::sync::OnceLock<UnitAPC_43_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitAPC_43_get() -> &'static UnitTypeClass {
    &UnitAPC_43.get_or_init(|| unsafe { __static_init_UnitAPC_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitAPC_43_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitAPC_43.get_or_init(|| unsafe { __static_init_UnitAPC_43() });
    &mut (*(cell as *const UnitAPC_43_SyncCell<UnitTypeClass> as *mut UnitAPC_43_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitGunBoat_44_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitGunBoat_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitGunBoat_44_SyncCell<T> {}
unsafe impl<T> Send for UnitGunBoat_44_SyncCell<T> {}

unsafe fn __static_init_UnitGunBoat_44() -> UnitGunBoat_44_SyncCell<UnitTypeClass> {
    UnitGunBoat_44_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitGunBoat_44: std::sync::OnceLock<UnitGunBoat_44_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitGunBoat_44_get() -> &'static UnitTypeClass {
    &UnitGunBoat_44.get_or_init(|| unsafe { __static_init_UnitGunBoat_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitGunBoat_44_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitGunBoat_44.get_or_init(|| unsafe { __static_init_UnitGunBoat_44() });
    &mut (*(cell as *const UnitGunBoat_44_SyncCell<UnitTypeClass> as *mut UnitGunBoat_44_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitTric_45_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitTric_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitTric_45_SyncCell<T> {}
unsafe impl<T> Send for UnitTric_45_SyncCell<T> {}

unsafe fn __static_init_UnitTric_45() -> UnitTric_45_SyncCell<UnitTypeClass> {
    UnitTric_45_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitTric_45: std::sync::OnceLock<UnitTric_45_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitTric_45_get() -> &'static UnitTypeClass {
    &UnitTric_45.get_or_init(|| unsafe { __static_init_UnitTric_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitTric_45_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitTric_45.get_or_init(|| unsafe { __static_init_UnitTric_45() });
    &mut (*(cell as *const UnitTric_45_SyncCell<UnitTypeClass> as *mut UnitTric_45_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitTrex_46_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitTrex_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitTrex_46_SyncCell<T> {}
unsafe impl<T> Send for UnitTrex_46_SyncCell<T> {}

unsafe fn __static_init_UnitTrex_46() -> UnitTrex_46_SyncCell<UnitTypeClass> {
    UnitTrex_46_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitTrex_46: std::sync::OnceLock<UnitTrex_46_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitTrex_46_get() -> &'static UnitTypeClass {
    &UnitTrex_46.get_or_init(|| unsafe { __static_init_UnitTrex_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitTrex_46_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitTrex_46.get_or_init(|| unsafe { __static_init_UnitTrex_46() });
    &mut (*(cell as *const UnitTrex_46_SyncCell<UnitTypeClass> as *mut UnitTrex_46_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitRapt_47_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitRapt_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitRapt_47_SyncCell<T> {}
unsafe impl<T> Send for UnitRapt_47_SyncCell<T> {}

unsafe fn __static_init_UnitRapt_47() -> UnitRapt_47_SyncCell<UnitTypeClass> {
    UnitRapt_47_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitRapt_47: std::sync::OnceLock<UnitRapt_47_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitRapt_47_get() -> &'static UnitTypeClass {
    &UnitRapt_47.get_or_init(|| unsafe { __static_init_UnitRapt_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitRapt_47_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitRapt_47.get_or_init(|| unsafe { __static_init_UnitRapt_47() });
    &mut (*(cell as *const UnitRapt_47_SyncCell<UnitTypeClass> as *mut UnitRapt_47_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitSteg_48_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitSteg_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitSteg_48_SyncCell<T> {}
unsafe impl<T> Send for UnitSteg_48_SyncCell<T> {}

unsafe fn __static_init_UnitSteg_48() -> UnitSteg_48_SyncCell<UnitTypeClass> {
    UnitSteg_48_SyncCell(unsafe {
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static UnitSteg_48: std::sync::OnceLock<UnitSteg_48_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitSteg_48_get() -> &'static UnitTypeClass {
    &UnitSteg_48.get_or_init(|| unsafe { __static_init_UnitSteg_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitSteg_48_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitSteg_48.get_or_init(|| unsafe { __static_init_UnitSteg_48() });
    &mut (*(cell as *const UnitSteg_48_SyncCell<UnitTypeClass> as *mut UnitSteg_48_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pointers_26_SyncCell<T>(T);
impl<T> std::ops::Deref for Pointers_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pointers_26_SyncCell<T> {}
unsafe impl<T> Send for Pointers_26_SyncCell<T> {}

unsafe fn __static_init_Pointers_26() -> Pointers_26_SyncCell<[*const UnitTypeClass; 22]> {
    Pointers_26_SyncCell(unsafe {
        [
            (&raw const (*UnitHTank_32_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitMTank_31_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitLTank_30_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitSTank_29_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitFTank_28_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitVisceroid_27_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitAPC_43_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitMLRS_42_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitJeep_39_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitBuggy_40_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitHarvester_37_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitArty_36_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitSAM_35_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitHover_34_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitMHQ_33_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitGunBoat_44_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitMCV_38_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitBike_41_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitTric_45_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitTrex_46_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitRapt_47_get_mut())
                as *const UnitTypeClass),
            (&raw const (*UnitSteg_48_get_mut())
                as *const UnitTypeClass),
        ]

    })
}

/// The static, initialised exactly once.
pub static Pointers_26: std::sync::OnceLock<Pointers_26_SyncCell<[*const UnitTypeClass; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pointers_26_get() -> &'static [*const UnitTypeClass; 22] {
    &Pointers_26.get_or_init(|| unsafe { __static_init_Pointers_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pointers_26_get_mut() -> &'static mut [*const UnitTypeClass; 22] {
    let cell = Pointers_26.get_or_init(|| unsafe { __static_init_Pointers_26() });
    &mut (*(cell as *const Pointers_26_SyncCell<[*const UnitTypeClass; 22]> as *mut Pointers_26_SyncCell<[*const UnitTypeClass; 22]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _simple_49_SyncCell<T>(T);
impl<T> std::ops::Deref for _simple_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _simple_49_SyncCell<T> {}
unsafe impl<T> Send for _simple_49_SyncCell<T> {}

unsafe fn __static_init__simple_49() -> _simple_49_SyncCell<[i16; 2]> {
    _simple_49_SyncCell(unsafe {  [0_i16, 32767_i16]
    })
}

/// The static, initialised exactly once.
pub static _simple_49: std::sync::OnceLock<_simple_49_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _simple_49_get() -> &'static [i16; 2] {
    &_simple_49.get_or_init(|| unsafe { __static_init__simple_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _simple_49_get_mut() -> &'static mut [i16; 2] {
    let cell = _simple_49.get_or_init(|| unsafe { __static_init__simple_49() });
    &mut (*(cell as *const _simple_49_SyncCell<[i16; 2]> as *mut _simple_49_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _gun_50_SyncCell<T>(T);
impl<T> std::ops::Deref for _gun_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _gun_50_SyncCell<T> {}
unsafe impl<T> Send for _gun_50_SyncCell<T> {}

unsafe fn __static_init__gun_50() -> _gun_50_SyncCell<[i16; 4]> {
    _gun_50_SyncCell(unsafe {  [0_i16, (-1_i32 as i16), 1_i16, 32767_i16]
    })
}

/// The static, initialised exactly once.
pub static _gun_50: std::sync::OnceLock<_gun_50_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _gun_50_get() -> &'static [i16; 4] {
    &_gun_50.get_or_init(|| unsafe { __static_init__gun_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _gun_50_get_mut() -> &'static mut [i16; 4] {
    let cell = _gun_50.get_or_init(|| unsafe { __static_init__gun_50() });
    &mut (*(cell as *const _gun_50_SyncCell<[i16; 4]> as *mut _gun_50_SyncCell<[i16; 4]>)).0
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
        let mut index: i32 = (*UdataCreateCalls_14_get_mut());
        if ((index) < (32)) {
            (*UdataCreateType_15_get_mut())
                [(index) as usize] = (type_ as i32);
            (*UdataCreateHouse_16_get_mut())
                [(index) as usize] = (house as i32);
        }
        (*UdataCreateCalls_14_get_mut()).postfix_inc();
    }
pub unsafe fn Unlimbo(this: *mut Self, mut pos: u32, mut dir: DirType) -> bool {
        let mut index: i32 = (*UdataUnlimboCalls_17_get_mut());
        if ((index) < (32)) {
            (*UdataUnlimboType_18_get_mut())
                [(index) as usize] = ((*this).Type as i32);
            (*UdataUnlimboCoord_19_get_mut())
                [(index) as usize] = (pos as u32);
            (*UdataUnlimboDir_20_get_mut())
                [(index) as usize] = (dir as i32);
        }
        (*UdataUnlimboCalls_17_get_mut()).postfix_inc();
        return (true);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Weapons_4_SyncCell<T>(T);
impl<T> std::ops::Deref for Weapons_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Weapons_4_SyncCell<T> {}
unsafe impl<T> Send for Weapons_4_SyncCell<T> {}

unsafe fn __static_init_Weapons_4() -> Weapons_4_SyncCell<[WeaponTypeClass; 25]> {
    Weapons_4_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static Weapons_4: std::sync::OnceLock<Weapons_4_SyncCell<[WeaponTypeClass; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Weapons_4_get() -> &'static [WeaponTypeClass; 25] {
    &Weapons_4.get_or_init(|| unsafe { __static_init_Weapons_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Weapons_4_get_mut() -> &'static mut [WeaponTypeClass; 25] {
    let cell = Weapons_4.get_or_init(|| unsafe { __static_init_Weapons_4() });
    &mut (*(cell as *const Weapons_4_SyncCell<[WeaponTypeClass; 25]> as *mut Weapons_4_SyncCell<[WeaponTypeClass; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_5_SyncCell<T> {}
unsafe impl<T> Send for Theaters_5_SyncCell<T> {}

unsafe fn __static_init_Theaters_5() -> Theaters_5_SyncCell<[TheaterDataType; 4]> {
    Theaters_5_SyncCell(unsafe {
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
pub static Theaters_5: std::sync::OnceLock<Theaters_5_SyncCell<[TheaterDataType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_5_get() -> &'static [TheaterDataType; 4] {
    &Theaters_5.get_or_init(|| unsafe { __static_init_Theaters_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_5_get_mut() -> &'static mut [TheaterDataType; 4] {
    let cell = Theaters_5.get_or_init(|| unsafe { __static_init_Theaters_5() });
    &mut (*(cell as *const Theaters_5_SyncCell<[TheaterDataType; 4]> as *mut Theaters_5_SyncCell<[TheaterDataType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_6_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_6_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_6_SyncCell<T> {}

unsafe fn __static_init_LastTheater_6() -> LastTheater_6_SyncCell<TheaterType> {
    LastTheater_6_SyncCell(unsafe {  TheaterType_THEATER_NONE
    })
}

/// The static, initialised exactly once.
pub static LastTheater_6: std::sync::OnceLock<LastTheater_6_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_6_get() -> &'static TheaterType {
    &LastTheater_6.get_or_init(|| unsafe { __static_init_LastTheater_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_6_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_6.get_or_init(|| unsafe { __static_init_LastTheater_6() });
    &mut (*(cell as *const LastTheater_6_SyncCell<TheaterType> as *mut LastTheater_6_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_13_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_13_SyncCell<T> {}
unsafe impl<T> Send for Buildings_13_SyncCell<T> {}

unsafe fn __static_init_Buildings_13() -> Buildings_13_SyncCell<BuildingHeap> {
    Buildings_13_SyncCell(unsafe {
        {
            let mut __v: BuildingHeap = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Buildings_13: std::sync::OnceLock<Buildings_13_SyncCell<BuildingHeap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_13_get() -> &'static BuildingHeap {
    &Buildings_13.get_or_init(|| unsafe { __static_init_Buildings_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_13_get_mut() -> &'static mut BuildingHeap {
    let cell = Buildings_13.get_or_init(|| unsafe { __static_init_Buildings_13() });
    &mut (*(cell as *const Buildings_13_SyncCell<BuildingHeap> as *mut Buildings_13_SyncCell<BuildingHeap>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataCreateCalls_14_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataCreateCalls_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataCreateCalls_14_SyncCell<T> {}
unsafe impl<T> Send for UdataCreateCalls_14_SyncCell<T> {}

unsafe fn __static_init_UdataCreateCalls_14() -> UdataCreateCalls_14_SyncCell<i32> {
    UdataCreateCalls_14_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UdataCreateCalls_14: std::sync::OnceLock<UdataCreateCalls_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateCalls_14_get() -> &'static i32 {
    &UdataCreateCalls_14.get_or_init(|| unsafe { __static_init_UdataCreateCalls_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateCalls_14_get_mut() -> &'static mut i32 {
    let cell = UdataCreateCalls_14.get_or_init(|| unsafe { __static_init_UdataCreateCalls_14() });
    &mut (*(cell as *const UdataCreateCalls_14_SyncCell<i32> as *mut UdataCreateCalls_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataCreateType_15_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataCreateType_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataCreateType_15_SyncCell<T> {}
unsafe impl<T> Send for UdataCreateType_15_SyncCell<T> {}

unsafe fn __static_init_UdataCreateType_15() -> UdataCreateType_15_SyncCell<[i32; 32]> {
    UdataCreateType_15_SyncCell(unsafe {  [0_i32; 32]
    })
}

/// The static, initialised exactly once.
pub static UdataCreateType_15: std::sync::OnceLock<UdataCreateType_15_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateType_15_get() -> &'static [i32; 32] {
    &UdataCreateType_15.get_or_init(|| unsafe { __static_init_UdataCreateType_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateType_15_get_mut() -> &'static mut [i32; 32] {
    let cell = UdataCreateType_15.get_or_init(|| unsafe { __static_init_UdataCreateType_15() });
    &mut (*(cell as *const UdataCreateType_15_SyncCell<[i32; 32]> as *mut UdataCreateType_15_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataCreateHouse_16_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataCreateHouse_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataCreateHouse_16_SyncCell<T> {}
unsafe impl<T> Send for UdataCreateHouse_16_SyncCell<T> {}

unsafe fn __static_init_UdataCreateHouse_16() -> UdataCreateHouse_16_SyncCell<[i32; 32]> {
    UdataCreateHouse_16_SyncCell(unsafe {  [0_i32; 32]
    })
}

/// The static, initialised exactly once.
pub static UdataCreateHouse_16: std::sync::OnceLock<UdataCreateHouse_16_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateHouse_16_get() -> &'static [i32; 32] {
    &UdataCreateHouse_16.get_or_init(|| unsafe { __static_init_UdataCreateHouse_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateHouse_16_get_mut() -> &'static mut [i32; 32] {
    let cell = UdataCreateHouse_16.get_or_init(|| unsafe { __static_init_UdataCreateHouse_16() });
    &mut (*(cell as *const UdataCreateHouse_16_SyncCell<[i32; 32]> as *mut UdataCreateHouse_16_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataUnlimboCalls_17_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataUnlimboCalls_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataUnlimboCalls_17_SyncCell<T> {}
unsafe impl<T> Send for UdataUnlimboCalls_17_SyncCell<T> {}

unsafe fn __static_init_UdataUnlimboCalls_17() -> UdataUnlimboCalls_17_SyncCell<i32> {
    UdataUnlimboCalls_17_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UdataUnlimboCalls_17: std::sync::OnceLock<UdataUnlimboCalls_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboCalls_17_get() -> &'static i32 {
    &UdataUnlimboCalls_17.get_or_init(|| unsafe { __static_init_UdataUnlimboCalls_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboCalls_17_get_mut() -> &'static mut i32 {
    let cell = UdataUnlimboCalls_17.get_or_init(|| unsafe { __static_init_UdataUnlimboCalls_17() });
    &mut (*(cell as *const UdataUnlimboCalls_17_SyncCell<i32> as *mut UdataUnlimboCalls_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataUnlimboType_18_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataUnlimboType_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataUnlimboType_18_SyncCell<T> {}
unsafe impl<T> Send for UdataUnlimboType_18_SyncCell<T> {}

unsafe fn __static_init_UdataUnlimboType_18() -> UdataUnlimboType_18_SyncCell<[i32; 32]> {
    UdataUnlimboType_18_SyncCell(unsafe {  [0_i32; 32]
    })
}

/// The static, initialised exactly once.
pub static UdataUnlimboType_18: std::sync::OnceLock<UdataUnlimboType_18_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboType_18_get() -> &'static [i32; 32] {
    &UdataUnlimboType_18.get_or_init(|| unsafe { __static_init_UdataUnlimboType_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboType_18_get_mut() -> &'static mut [i32; 32] {
    let cell = UdataUnlimboType_18.get_or_init(|| unsafe { __static_init_UdataUnlimboType_18() });
    &mut (*(cell as *const UdataUnlimboType_18_SyncCell<[i32; 32]> as *mut UdataUnlimboType_18_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataUnlimboCoord_19_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataUnlimboCoord_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataUnlimboCoord_19_SyncCell<T> {}
unsafe impl<T> Send for UdataUnlimboCoord_19_SyncCell<T> {}

unsafe fn __static_init_UdataUnlimboCoord_19() -> UdataUnlimboCoord_19_SyncCell<[u32; 32]> {
    UdataUnlimboCoord_19_SyncCell(unsafe {  [0_u32; 32]
    })
}

/// The static, initialised exactly once.
pub static UdataUnlimboCoord_19: std::sync::OnceLock<UdataUnlimboCoord_19_SyncCell<[u32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboCoord_19_get() -> &'static [u32; 32] {
    &UdataUnlimboCoord_19.get_or_init(|| unsafe { __static_init_UdataUnlimboCoord_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboCoord_19_get_mut() -> &'static mut [u32; 32] {
    let cell = UdataUnlimboCoord_19.get_or_init(|| unsafe { __static_init_UdataUnlimboCoord_19() });
    &mut (*(cell as *const UdataUnlimboCoord_19_SyncCell<[u32; 32]> as *mut UdataUnlimboCoord_19_SyncCell<[u32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataUnlimboDir_20_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataUnlimboDir_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataUnlimboDir_20_SyncCell<T> {}
unsafe impl<T> Send for UdataUnlimboDir_20_SyncCell<T> {}

unsafe fn __static_init_UdataUnlimboDir_20() -> UdataUnlimboDir_20_SyncCell<[i32; 32]> {
    UdataUnlimboDir_20_SyncCell(unsafe {  [0_i32; 32]
    })
}

/// The static, initialised exactly once.
pub static UdataUnlimboDir_20: std::sync::OnceLock<UdataUnlimboDir_20_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboDir_20_get() -> &'static [i32; 32] {
    &UdataUnlimboDir_20.get_or_init(|| unsafe { __static_init_UdataUnlimboDir_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboDir_20_get_mut() -> &'static mut [i32; 32] {
    let cell = UdataUnlimboDir_20.get_or_init(|| unsafe { __static_init_UdataUnlimboDir_20() });
    &mut (*(cell as *const UdataUnlimboDir_20_SyncCell<[i32; 32]> as *mut UdataUnlimboDir_20_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataDeleteCalls_21_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataDeleteCalls_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataDeleteCalls_21_SyncCell<T> {}
unsafe impl<T> Send for UdataDeleteCalls_21_SyncCell<T> {}

unsafe fn __static_init_UdataDeleteCalls_21() -> UdataDeleteCalls_21_SyncCell<i32> {
    UdataDeleteCalls_21_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UdataDeleteCalls_21: std::sync::OnceLock<UdataDeleteCalls_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataDeleteCalls_21_get() -> &'static i32 {
    &UdataDeleteCalls_21.get_or_init(|| unsafe { __static_init_UdataDeleteCalls_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataDeleteCalls_21_get_mut() -> &'static mut i32 {
    let cell = UdataDeleteCalls_21.get_or_init(|| unsafe { __static_init_UdataDeleteCalls_21() });
    &mut (*(cell as *const UdataDeleteCalls_21_SyncCell<i32> as *mut UdataDeleteCalls_21_SyncCell<i32>)).0
}

impl HouseClass {
    pub unsafe fn Can_Build(this: *const Self, mut _a0: UnitType, mut _a1: HousesType) -> bool {
        return (true);
    }
}
pub unsafe fn stricmp_51(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
pub unsafe fn __cpp2rust_init_globals() {
    *WakeShapes_25_get();
    *UnitVisceroid_27_get();
    *UnitFTank_28_get();
    *UnitSTank_29_get();
    *UnitLTank_30_get();
    *UnitMTank_31_get();
    *UnitHTank_32_get();
    *UnitMHQ_33_get();
    *UnitHover_34_get();
    *UnitSAM_35_get();
    *UnitArty_36_get();
    *UnitHarvester_37_get();
    *UnitMCV_38_get();
    *UnitJeep_39_get();
    *UnitBuggy_40_get();
    *UnitBike_41_get();
    *UnitMLRS_42_get();
    *UnitAPC_43_get();
    *UnitGunBoat_44_get();
    *UnitTric_45_get();
    *UnitTrex_46_get();
    *UnitRapt_47_get();
    *UnitSteg_48_get();
    *Pointers_26_get();
    *Weapons_4_get();
    *Theaters_5_get();
    *LastTheater_6_get();
    *Buildings_13_get();
    *UdataCreateCalls_14_get();
    *UdataCreateType_15_get();
    *UdataCreateHouse_16_get();
    *UdataUnlimboCalls_17_get();
    *UdataUnlimboType_18_get();
    *UdataUnlimboCoord_19_get();
    *UdataUnlimboDir_20_get();
    *UdataDeleteCalls_21_get();
}
