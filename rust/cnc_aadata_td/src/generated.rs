use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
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
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type AircraftType = c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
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
pub unsafe fn stricmp_0(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
pub unsafe fn _makepath_2(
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
pub unsafe fn Fixed_To_Cardinal_4(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
pub unsafe fn Get_Resolution_Factor_5() -> i32 {
    return (unsafe { CNC_Resolution_Factor_TD_6() });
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
#[derive(Copy, Clone, Default)]
pub struct ObjectClass {}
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
pub struct AircraftClass {}
impl AircraftClass {
    pub unsafe fn construct(this: *mut Self, mut type_: AircraftType, mut house: HousesType) {
        (unsafe { CNC_Record_Aircraft_TD_9((type_ as i32), (house as i32)) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    pub ToBuild: RTTIType,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingClass {
    pub Class: *const BuildingTypeClass,
    pub IsInLimbo: bool,
    pub House: *mut HouseClass,
    pub Mission: MissionType,
    pub ActLike: HousesType,
    pub IsLeader: u32,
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingHeap {
    pub ActivePointers: [*mut BuildingClass; 64],
    pub ActiveCount: i32,
}
impl BuildingHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingClass {
        return (*this).ActivePointers[(index) as usize];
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
pub struct WeaponTypeClass {
    pub Fires: i32,
    pub Attack: u8,
    pub ROF: u8,
    pub Range: i32,
    pub Sound: i32,
    pub Anim: i32,
}
pub unsafe fn operator_post_inc_12(e: *mut AircraftType, mut _a1: i32) -> AircraftType {
    return {
        (*e) = ((((*e) as i32) + (1)) as AircraftType);
        (*e)
    };
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AbstractTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_2(this: *mut Self, mut name: i32, mut ini: *const c_char) {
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
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).IniName).write([(0 as c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectTypeClass {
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut is_sentient: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut name: i32,
        mut ini: *const c_char,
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
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData;
    }
    pub unsafe fn Get_Radar_Data(this: *const Self) -> *const c_void {
        return (*this).RadarIcon;
    }
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const c_void {
        return std::ptr::null();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoTypeClass {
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
    }
    pub unsafe fn construct_2(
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
        (*this).Name = name;
        (unsafe { let ___dest: *mut c_char = (*this).IniName.as_mut_ptr(); let ___n: usize = ::std::mem::size_of::<[c_char; 9]>(); cnc_strncpy(___dest, ininame, ___n) });
        ((*this).IniName[((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))]) = ('\0' as c_char);

        (*this).IsSentient = (true as u32);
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
            (*this).Risk = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_11))
                [(primary) as usize]
                .Attack as i32)
                * (((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_11))
                    [(primary) as usize]
                    .Range)
                    >> (4)))
                / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_11))[(primary) as usize]
                    .ROF as i32));
        }
    }
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        if ((*this).IsTransporter != 0) {
            return (5);
        }
        return (0);
    }
}
pub type AircraftTypeClass_UnitTypeClassRepairEnums = u32;
pub const AircraftTypeClass_UnitTypeClassRepairEnums_REPAIR_PERCENT:
    AircraftTypeClass_UnitTypeClassRepairEnums = 102;
pub const AircraftTypeClass_UnitTypeClassRepairEnums_REPAIR_STEP:
    AircraftTypeClass_UnitTypeClassRepairEnums = 2;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {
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

    pub IsFixedWing: u32,
    pub IsLandable: u32,
    pub IsRotorEquipped: u32,
    pub IsRotorCustom: u32,
    pub Type: AircraftType,
    pub ROT: u8,
    pub Mission: MissionType,
}
impl AircraftTypeClass {
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsFixedWing).write(0_u32);
        (&raw mut (*this).IsLandable).write(0_u32);
        (&raw mut (*this).IsRotorEquipped).write(0_u32);
        (&raw mut (*this).IsRotorCustom).write(0_u32);
        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).ROT).write(0_u8);
        (&raw mut (*this).Mission).write((0 as c_char));
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut airtype: AircraftType,
        mut name: i32,
        mut ininame: *const c_char,
        mut level: u8,
        mut pre: i32,
        mut is_leader: bool,
        mut is_twoshooter: bool,
        mut is_transporter: bool,
        mut is_fixedwing: bool,
        mut is_rotorequipped: bool,
        mut is_rotorcustom: bool,
        mut is_landable: bool,
        mut is_crushable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_theater: bool,
        mut is_repairable: bool,
        mut is_buildable: bool,
        mut is_crew: bool,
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
        mut maxspeed: MPHType,
        mut rot: i32,
        mut deforder: MissionType,
    ) {
        (*this).Name = name;
        (unsafe { let ___dest: *mut c_char = (*this).IniName.as_mut_ptr(); let ___n: usize = ::std::mem::size_of::<[c_char; 9]>(); cnc_strncpy(___dest, ininame, ___n) });
        ((*this).IniName[((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))]) = ('\0' as c_char);

        (*this).IsSentient = (true as u32);
        (*this).IsFlammable = (false as u32);
        (*this).IsCrushable = (is_crushable as u32);
        (*this).IsStealthy = (is_stealthy as u32);
        (*this).IsSelectable = (is_selectable as u32);
        (*this).IsLegalTarget = (is_legal_target as u32);
        (*this).IsInsignificant = (is_insignificant as u32);
        (*this).IsImmune = (is_immune as u32);
        (*this).Armor = armor;
        (*this).MaxStrength = strength;
        (*this).ImageData = std::ptr::null();

        (*this).Level = level;
        (*this).Pre = pre;
        (*this).MaxAmmo = ammo;
        (*this).MaxSpeed = maxspeed;
        (*this).CameoData = std::ptr::null();
        (*this).Primary = primary;
        (*this).Secondary = secondary;
        (*this).Cost = cost;
        (*this).IsLeader = (is_leader as u32);
        (*this).IsScanner = (false as u32);
        (*this).IsTransporter = (is_transporter as u32);
        (*this).IsTwoShooter = (is_twoshooter as u32);
        (*this).IsBuildable = (is_buildable as u32);
        (*this).IsCrew = (is_crew as u32);
        (*this).IsTheater = (is_theater as u32);
        (*this).IsRepairable = (is_repairable as u32);
        (*this).IsTurretEquipped = (false as u32);
        (*this).IsNominal = (false as u32);
        (*this).Ownable = (ownable as u16);
        (*this).Reward = reward;
        (*this).Scenario = (scenario as u8);
        (*this).SightRange = sightrange;
        (*this).Risk = 0;
        if ((primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
            (*this).Risk = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_11))[(primary) as usize].Attack as i32)
                * (((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_11))[(primary) as usize].Range) >> (4)))
                / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_11))[(primary) as usize].ROF as i32));
        }

        (&raw mut (*this).IsFixedWing).write(0_u32);
        (&raw mut (*this).IsLandable).write(0_u32);
        (&raw mut (*this).IsRotorEquipped).write(0_u32);
        (&raw mut (*this).IsRotorCustom).write(0_u32);
        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).ROT).write(0_u8);
        (&raw mut (*this).Mission).write((0 as c_char));
        (*this).IsRotorEquipped = (is_rotorequipped as u32);
        (*this).IsRotorCustom = (is_rotorcustom as u32);
        (*this).IsLandable = (is_landable as u32);
        (*this).IsFixedWing = (is_fixedwing as u32);
        (*this).Type = airtype;
        (*this).ROT = (rot as u8);
        (*this).Mission = deforder;
    }
pub unsafe fn As_Reference(mut a: AircraftType) -> *const AircraftTypeClass {
        return &(*(*Pointers_16_get_mut())[(a) as usize]);
    }
pub unsafe fn From_Name(mut name: *const c_char) -> AircraftType {
        if !(name).is_null() {
            {
                let mut classid: AircraftType = AircraftType_AIRCRAFT_FIRST;
                'loop_: while ((classid as i32) < (AircraftType_AIRCRAFT_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_0(
                                (*(*Pointers_16_get_mut())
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
                        let _e: *mut AircraftType = &mut classid;
                        operator_post_inc_12(_e, 0)
                    });
                }
            }
        }
        return (AircraftType_AIRCRAFT_NONE);
    }
pub unsafe fn One_Time() {
        let mut index: AircraftType = (0 as c_char);
        index = AircraftType_AIRCRAFT_FIRST;
        'loop_: while ((index as i32) < (AircraftType_AIRCRAFT_COUNT as i32)) {
            'for_body: {
                let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                let uclass: *const AircraftTypeClass =
                    (unsafe { AircraftTypeClass::As_Reference(index) });
                let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                if ((unsafe { Get_Resolution_Factor_5() }) != 0) {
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
                    _makepath_2(
                        fullname.as_mut_ptr(),
                        std::ptr::null(),
                        std::ptr::null(),
                        (buffer.as_mut_ptr()).cast_const(),
                        c".SHP".as_ptr(),
                    )
                });
                (*(&raw const (*uclass).CameoData).cast_mut()) =
                    (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                (unsafe {
                    _makepath_2(
                        fullname.as_mut_ptr(),
                        std::ptr::null(),
                        std::ptr::null(),
                        (*uclass).IniName.as_ptr(),
                        c".SHP".as_ptr(),
                    )
                });
                (*(&raw const (*uclass).ImageData).cast_mut()) =
                    (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
            }
            (unsafe {
                let _e: *mut AircraftType = &mut index;
                operator_post_inc_12(_e, 0)
            });
        }
        (*LRotorData_14_get_mut()) =
            (unsafe { MixFileClass::Retrieve(c"LROTOR.SHP".as_ptr()) });
        (*RRotorData_15_get_mut()) =
            (unsafe { MixFileClass::Retrieve(c"RROTOR.SHP".as_ptr()) });
    }
pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut AircraftClass = Box::leak(Box::new(std::mem::zeroed()));
            AircraftClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p as *mut ObjectClass
        });
    }
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        return (*_list_23_get_mut()).as_ptr();
    }
pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        return (*_list_24_get_mut()).as_ptr();
    }
pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut _a0: bool,
        mut legal: bool,
        mut house: HousesType,
    ) -> *mut BuildingClass {
        let mut anybuilding: *mut BuildingClass = std::ptr::null_mut();
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    BuildingHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_10)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        BuildingHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_10,
                            )),
                            index,
                        )
                    });
                    if ((((((!(building).is_null()) && (!((*building).IsInLimbo)))
                        && (((*(*(*building).House).Class).House as i32) == (house as i32)))
                        && (((*building).Mission as i32)
                            != (MissionType_MISSION_DECONSTRUCTION as i32)))
                        && ((((1_i64) << ((*building).ActLike as i32))
                            & ((*this).Ownable as i64))
                            != 0))
                        && ((!(legal))
                            || (unsafe {
                                let _arg1: HousesType = (*building).ActLike;
                                HouseClass::Can_Build(
                                    &raw const (*((*building).House).cast_const()),
                                    (*this).Type,
                                    _arg1,
                                )
                            })))
                        && (((*(*building).Class).ToBuild as i32)
                            == (RTTIType_RTTI_AIRCRAFTTYPE as i32))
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
pub unsafe fn Repair_Cost(this: *const Self) -> i32 {
        return ((unsafe {
            Fixed_To_Cardinal_4(
                ((((*this).Cost)
                    / (((*this).MaxStrength as i32)
                        / (AircraftTypeClass_UnitTypeClassRepairEnums_REPAIR_STEP as i32)))
                    as u32),
                (AircraftTypeClass_UnitTypeClassRepairEnums_REPAIR_PERCENT as u32),
            )
        }) as i32);
    }
pub unsafe fn Repair_Step(this: *const Self) -> i32 {
        return ((AircraftTypeClass_UnitTypeClassRepairEnums_REPAIR_STEP) as i32);
    }
pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        if ((*this).IsTransporter != 0) {
            return (if ((*this).IsTransporter != 0) { 5 } else { 0 });
        } else {
            if (((*this).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
                return (5);
            }
        }
        return (0);
    }
pub unsafe fn Create_And_Place(this: *const Self, mut _a0: i16, mut _a1: HousesType) -> bool {
        return (false);
    }
pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_8)) as i32))
        {
            if ((unsafe { Get_Resolution_Factor_5() }) != 0) {
                let mut index: AircraftType = (0 as c_char);
                let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                let mut cameo_ptr: *const c_void = std::ptr::null();
                index = AircraftType_AIRCRAFT_FIRST;
                'loop_: while ((index as i32) < (AircraftType_AIRCRAFT_COUNT as i32)) {
                    'for_body: {
                        let uclass: *const AircraftTypeClass =
                            (unsafe { AircraftTypeClass::As_Reference(index) });
                        (*(&raw const (*uclass).CameoData).cast_mut()) = std::ptr::null();
                        (unsafe {
                            let __src = (*uclass).IniName.as_ptr();
                            let mut __n = 0usize;
                            while __n < 4 && *__src.add(__n) != 0 { buffer[__n] = *__src.add(__n); __n += 1; }
                            buffer[__n] = b'I' as c_char; buffer[__n+1] = b'C' as c_char; buffer[__n+2] = b'N' as c_char; buffer[__n+3] = b'H' as c_char; buffer[__n+4] = 0;
                        });
                        (unsafe {
                            _makepath_2(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (buffer.as_mut_ptr()).cast_const(),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_7))
                                    [(theater) as usize]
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
                    (unsafe {
                        let _e: *mut AircraftType = &mut index;
                        operator_post_inc_12(_e, 0)
                    });
                }
            }
        }
    }
pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = 21;
        (*height) = 20;
    }
pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return RTTIType_RTTI_AIRCRAFTTYPE;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LRotorData_14_SyncCell<T>(T);
impl<T> std::ops::Deref for LRotorData_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LRotorData_14_SyncCell<T> {}
unsafe impl<T> Send for LRotorData_14_SyncCell<T> {}

unsafe fn __static_init_LRotorData_14() -> LRotorData_14_SyncCell<*const c_void> {
    LRotorData_14_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static LRotorData_14: std::sync::OnceLock<LRotorData_14_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LRotorData_14_get() -> &'static *const c_void {
    &LRotorData_14.get_or_init(|| unsafe { __static_init_LRotorData_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LRotorData_14_get_mut() -> &'static mut *const c_void {
    let cell = LRotorData_14.get_or_init(|| unsafe { __static_init_LRotorData_14() });
    &mut (*(cell as *const LRotorData_14_SyncCell<*const c_void> as *mut LRotorData_14_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RRotorData_15_SyncCell<T>(T);
impl<T> std::ops::Deref for RRotorData_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RRotorData_15_SyncCell<T> {}
unsafe impl<T> Send for RRotorData_15_SyncCell<T> {}

unsafe fn __static_init_RRotorData_15() -> RRotorData_15_SyncCell<*const c_void> {
    RRotorData_15_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static RRotorData_15: std::sync::OnceLock<RRotorData_15_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RRotorData_15_get() -> &'static *const c_void {
    &RRotorData_15.get_or_init(|| unsafe { __static_init_RRotorData_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RRotorData_15_get_mut() -> &'static mut *const c_void {
    let cell = RRotorData_15.get_or_init(|| unsafe { __static_init_RRotorData_15() });
    &mut (*(cell as *const RRotorData_15_SyncCell<*const c_void> as *mut RRotorData_15_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AttackPlane_17_SyncCell<T>(T);
impl<T> std::ops::Deref for AttackPlane_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AttackPlane_17_SyncCell<T> {}
unsafe impl<T> Send for AttackPlane_17_SyncCell<T> {}

unsafe fn __static_init_AttackPlane_17() -> AttackPlane_17_SyncCell<AircraftTypeClass> {
    AttackPlane_17_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_A10,
                96,
                c"A10".as_ptr(),
                99_u8,
                0_i32,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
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
                3,
                60_u16,
                0,
                800,
                0,
                10,
                1,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_NAPALM,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_ALUMINUM,
                MPHType_MPH_FAST,
                5,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static AttackPlane_17: std::sync::OnceLock<AttackPlane_17_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AttackPlane_17_get() -> &'static AircraftTypeClass {
    &AttackPlane_17.get_or_init(|| unsafe { __static_init_AttackPlane_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AttackPlane_17_get_mut() -> &'static mut AircraftTypeClass {
    let cell = AttackPlane_17.get_or_init(|| unsafe { __static_init_AttackPlane_17() });
    &mut (*(cell as *const AttackPlane_17_SyncCell<AircraftTypeClass> as *mut AttackPlane_17_SyncCell<AircraftTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TransportHeli_18_SyncCell<T>(T);
impl<T> std::ops::Deref for TransportHeli_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TransportHeli_18_SyncCell<T> {}
unsafe impl<T> Send for TransportHeli_18_SyncCell<T> {}

unsafe fn __static_init_TransportHeli_18() -> TransportHeli_18_SyncCell<AircraftTypeClass> {
    TransportHeli_18_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_TRANSPORT,
                95,
                c"TRAN".as_ptr(),
                6_u8,
                (((1_i64) << (StructType_STRUCT_HELIPAD as i32)) as i32),
                false,
                false,
                true,
                false,
                true,
                true,
                true,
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
                0,
                90_u16,
                0,
                1500,
                98,
                10,
                80,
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
                MPHType_MPH_MEDIUM_FAST,
                5,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static TransportHeli_18: std::sync::OnceLock<TransportHeli_18_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TransportHeli_18_get() -> &'static AircraftTypeClass {
    &TransportHeli_18.get_or_init(|| unsafe { __static_init_TransportHeli_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TransportHeli_18_get_mut() -> &'static mut AircraftTypeClass {
    let cell = TransportHeli_18.get_or_init(|| unsafe { __static_init_TransportHeli_18() });
    &mut (*(cell as *const TransportHeli_18_SyncCell<AircraftTypeClass> as *mut TransportHeli_18_SyncCell<AircraftTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AttackHeli_19_SyncCell<T>(T);
impl<T> std::ops::Deref for AttackHeli_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AttackHeli_19_SyncCell<T> {}
unsafe impl<T> Send for AttackHeli_19_SyncCell<T> {}

unsafe fn __static_init_AttackHeli_19() -> AttackHeli_19_SyncCell<AircraftTypeClass> {
    AttackHeli_19_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_HELICOPTER,
                108,
                c"HELI".as_ptr(),
                6_u8,
                (((1_i64) << (StructType_STRUCT_HELIPAD as i32)) as i32),
                true,
                true,
                false,
                false,
                true,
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
                true,
                true,
                15,
                125_u16,
                0,
                1200,
                10,
                10,
                80,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_CHAIN_GUN,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                MPHType_MPH_FAST,
                4,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static AttackHeli_19: std::sync::OnceLock<AttackHeli_19_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AttackHeli_19_get() -> &'static AircraftTypeClass {
    &AttackHeli_19.get_or_init(|| unsafe { __static_init_AttackHeli_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AttackHeli_19_get_mut() -> &'static mut AircraftTypeClass {
    let cell = AttackHeli_19.get_or_init(|| unsafe { __static_init_AttackHeli_19() });
    &mut (*(cell as *const AttackHeli_19_SyncCell<AircraftTypeClass> as *mut AttackHeli_19_SyncCell<AircraftTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OrcaHeli_20_SyncCell<T>(T);
impl<T> std::ops::Deref for OrcaHeli_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OrcaHeli_20_SyncCell<T> {}
unsafe impl<T> Send for OrcaHeli_20_SyncCell<T> {}

unsafe fn __static_init_OrcaHeli_20() -> OrcaHeli_20_SyncCell<AircraftTypeClass> {
    OrcaHeli_20_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_ORCA,
                109,
                c"ORCA".as_ptr(),
                6_u8,
                (((1_i64) << (StructType_STRUCT_HELIPAD as i32)) as i32),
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
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                6,
                125_u16,
                0,
                1200,
                10,
                10,
                80,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_DRAGON,
                WeaponType_WEAPON_NONE,
                ArmorType_ARMOR_STEEL,
                MPHType_MPH_FAST,
                4,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static OrcaHeli_20: std::sync::OnceLock<OrcaHeli_20_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OrcaHeli_20_get() -> &'static AircraftTypeClass {
    &OrcaHeli_20.get_or_init(|| unsafe { __static_init_OrcaHeli_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OrcaHeli_20_get_mut() -> &'static mut AircraftTypeClass {
    let cell = OrcaHeli_20.get_or_init(|| unsafe { __static_init_OrcaHeli_20() });
    &mut (*(cell as *const OrcaHeli_20_SyncCell<AircraftTypeClass> as *mut OrcaHeli_20_SyncCell<AircraftTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CargoPlane_21_SyncCell<T>(T);
impl<T> std::ops::Deref for CargoPlane_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CargoPlane_21_SyncCell<T> {}
unsafe impl<T> Send for CargoPlane_21_SyncCell<T> {}

unsafe fn __static_init_CargoPlane_21() -> CargoPlane_21_SyncCell<AircraftTypeClass> {
    CargoPlane_21_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_CARGO,
                97,
                c"C17".as_ptr(),
                99_u8,
                0_i32,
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
                false,
                false,
                false,
                true,
                0,
                25_u16,
                0,
                800,
                0,
                10,
                1,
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
                MPHType_MPH_FAST,
                5,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static CargoPlane_21: std::sync::OnceLock<CargoPlane_21_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CargoPlane_21_get() -> &'static AircraftTypeClass {
    &CargoPlane_21.get_or_init(|| unsafe { __static_init_CargoPlane_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CargoPlane_21_get_mut() -> &'static mut AircraftTypeClass {
    let cell = CargoPlane_21.get_or_init(|| unsafe { __static_init_CargoPlane_21() });
    &mut (*(cell as *const CargoPlane_21_SyncCell<AircraftTypeClass> as *mut CargoPlane_21_SyncCell<AircraftTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pointers_16_SyncCell<T>(T);
impl<T> std::ops::Deref for Pointers_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pointers_16_SyncCell<T> {}
unsafe impl<T> Send for Pointers_16_SyncCell<T> {}

unsafe fn __static_init_Pointers_16() -> Pointers_16_SyncCell<[*const AircraftTypeClass; 5]> {
    Pointers_16_SyncCell(unsafe {
        [
            (&raw const (*TransportHeli_18_get_mut())
                as *const AircraftTypeClass),
            (&raw const (*AttackPlane_17_get_mut())
                as *const AircraftTypeClass),
            (&raw const (*AttackHeli_19_get_mut())
                as *const AircraftTypeClass),
            (&raw const (*CargoPlane_21_get_mut())
                as *const AircraftTypeClass),
            (&raw const (*OrcaHeli_20_get_mut())
                as *const AircraftTypeClass),
        ]

    })
}

/// The static, initialised exactly once.
pub static Pointers_16: std::sync::OnceLock<Pointers_16_SyncCell<[*const AircraftTypeClass; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pointers_16_get() -> &'static [*const AircraftTypeClass; 5] {
    &Pointers_16.get_or_init(|| unsafe { __static_init_Pointers_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pointers_16_get_mut() -> &'static mut [*const AircraftTypeClass; 5] {
    let cell = Pointers_16.get_or_init(|| unsafe { __static_init_Pointers_16() });
    &mut (*(cell as *const Pointers_16_SyncCell<[*const AircraftTypeClass; 5]> as *mut Pointers_16_SyncCell<[*const AircraftTypeClass; 5]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_23_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_23_SyncCell<T> {}
unsafe impl<T> Send for _list_23_SyncCell<T> {}

unsafe fn __static_init__list_23() -> _list_23_SyncCell<[i16; 2]> {
    _list_23_SyncCell(unsafe {  [0_i16, 32767_i16]
    })
}

/// The static, initialised exactly once.
pub static _list_23: std::sync::OnceLock<_list_23_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_23_get() -> &'static [i16; 2] {
    &_list_23.get_or_init(|| unsafe { __static_init__list_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_23_get_mut() -> &'static mut [i16; 2] {
    let cell = _list_23.get_or_init(|| unsafe { __static_init__list_23() });
    &mut (*(cell as *const _list_23_SyncCell<[i16; 2]> as *mut _list_23_SyncCell<[i16; 2]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_24_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_24_SyncCell<T> {}
unsafe impl<T> Send for _list_24_SyncCell<T> {}

unsafe fn __static_init__list_24() -> _list_24_SyncCell<[i16; 9]> {
    _list_24_SyncCell(unsafe {
    [
        (-((128) - (1)) as i16),
        (-128_i32 as i16),
        (-((128) + (1)) as i16),
        (-1_i32 as i16),
        1_i16,
        (((128) - (1)) as i16),
        128_i16,
        (((128) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static _list_24: std::sync::OnceLock<_list_24_SyncCell<[i16; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_24_get() -> &'static [i16; 9] {
    &_list_24.get_or_init(|| unsafe { __static_init__list_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_24_get_mut() -> &'static mut [i16; 9] {
    let cell = _list_24.get_or_init(|| unsafe { __static_init__list_24() });
    &mut (*(cell as *const _list_24_SyncCell<[i16; 9]> as *mut _list_24_SyncCell<[i16; 9]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *LRotorData_14_get();
    *RRotorData_15_get();
    *AttackPlane_17_get();
    *TransportHeli_18_get();
    *AttackHeli_19_get();
    *OrcaHeli_20_get();
    *CargoPlane_21_get();
    *Pointers_16_get();
}

// ---- extern globals reached by the shipped bodies (CONST.CPP / EXTERNS.H) ----
pub static mut Weapons_11: std::cell::LazyCell<[WeaponTypeClass; 25]> = std::cell::LazyCell::new(|| [
    WeaponTypeClass { Fires: 0, Attack: 125, ROF: 40, Range: 0x0580, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 25, ROF: 50, Range: 0x0400, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 1, ROF: 7, Range: 0x01C0, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 15, ROF: 20, Range: 0x0200, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 30, ROF: 60, Range: 0x0400, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 35, ROF: 50, Range: 0x0200, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 50, ROF: 50, Range: 0x0200, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 80, ROF: 70, Range: 0x0200, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 50, ROF: 60, Range: 0x0340, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 25, ROF: 60, Range: 0x0400, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 30, ROF: 50, Range: 0x04C0, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 40, ROF: 80, Range: 0x04C0, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 40, ROF: 60, Range: 0x0600, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 75, ROF: 80, Range: 0x0500, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 75, ROF: 80, Range: 0x0600, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 150, ROF: 65, Range: 0x0600, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 15, ROF: 30, Range: 0x0400, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 60, ROF: 35, Range: 0x0780, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 60, ROF: 40, Range: 0x0680, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 100, ROF: 20, Range: 0x0480, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 200, ROF: 90, Range: 0x0780, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 50, ROF: 50, Range: 0x0780, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 100, ROF: 200, Range: 0x0A00, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 100, ROF: 30, Range: 0x0180, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 155, ROF: 30, Range: 0x0180, Sound: 0, Anim: 0 },
]);
pub static mut Buildings_10: std::cell::LazyCell<BuildingHeap> = std::cell::LazyCell::new(|| BuildingHeap::default());
pub static mut LastTheater_8: std::cell::LazyCell<TheaterType> = std::cell::LazyCell::new(|| TheaterType_THEATER_TEMPERATE);
pub static mut Theaters_7: std::cell::LazyCell<[TheaterDataType; 4]> = std::cell::LazyCell::new(|| [
    TheaterDataType { Name: [b'D' as c_char, b'E' as c_char, b'S' as c_char, b'E' as c_char, b'R' as c_char, b'T' as c_char, 0,0,0,0,0,0,0,0,0,0], Root: [b'D' as c_char, b'E' as c_char, b'S' as c_char, b'E' as c_char, b'R' as c_char, b'T' as c_char, 0,0,0,0], Suffix: [b'D' as c_char, b'E' as c_char, b'S' as c_char, 0] },
    TheaterDataType { Name: [b'J' as c_char, b'U' as c_char, b'N' as c_char, b'G' as c_char, b'L' as c_char, b'E' as c_char, 0,0,0,0,0,0,0,0,0,0], Root: [b'J' as c_char, b'U' as c_char, b'N' as c_char, b'G' as c_char, b'L' as c_char, b'E' as c_char, 0,0,0,0], Suffix: [b'J' as c_char, b'U' as c_char, b'N' as c_char, 0] },
    TheaterDataType { Name: [b'T' as c_char, b'E' as c_char, b'M' as c_char, b'P' as c_char, b'E' as c_char, b'R' as c_char, b'A' as c_char, b'T' as c_char, b'E' as c_char, 0,0,0,0,0,0,0], Root: [b'T' as c_char, b'E' as c_char, b'M' as c_char, b'P' as c_char, b'E' as c_char, b'R' as c_char, b'A' as c_char, b'T' as c_char, 0,0], Suffix: [b'T' as c_char, b'E' as c_char, b'M' as c_char, 0] },
    TheaterDataType { Name: [b'W' as c_char, b'I' as c_char, b'N' as c_char, b'T' as c_char, b'E' as c_char, b'R' as c_char, 0,0,0,0,0,0,0,0,0,0], Root: [b'W' as c_char, b'I' as c_char, b'N' as c_char, b'T' as c_char, b'E' as c_char, b'R' as c_char, 0,0,0,0], Suffix: [b'W' as c_char, b'I' as c_char, b'N' as c_char, 0] },
]);
pub static mut CNC_RES_FACTOR_TD: i32 = 0;
pub static mut CNC_CAN_BUILD_TD: i32 = 0;
pub static mut CNC_REC_TYPE_TD: i32 = -1;
pub static mut CNC_REC_HOUSE_TD: i32 = -1;
pub unsafe fn CNC_Resolution_Factor_TD_6() -> i32 { CNC_RES_FACTOR_TD }
pub unsafe fn CNC_Record_Aircraft_TD_9(type_: i32, house: i32) { CNC_REC_TYPE_TD = type_; CNC_REC_HOUSE_TD = house; }
impl HouseClass {
    pub unsafe fn Can_Build(this: *const Self, _a: AircraftType, _h: HousesType) -> bool { CNC_CAN_BUILD_TD != 0 }
}
