use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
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
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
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
pub type InfantryType = c_char;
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
pub unsafe fn operator_inc_0(n: *mut InfantryType) -> InfantryType {
    (*n) = ((((*n) as i32) + (1)) as InfantryType);
    return (*n);
}
pub unsafe fn operator_post_inc_1(n: *mut InfantryType, mut _a1: i32) -> InfantryType {
    let mut old: InfantryType = (*n);
    (*n) = ((((*n) as i32) + (1)) as InfantryType);
    return old;
}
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
pub type DoType = c_char;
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
pub const DoType_DO_PUNCH_DEATH: DoType = 17;
pub const DoType_DO_KICK_HIT1: DoType = 18;
pub const DoType_DO_KICK_HIT2: DoType = 19;
pub const DoType_DO_KICK_DEATH: DoType = 20;
pub const DoType_DO_READY_WEAPON: DoType = 21;
pub const DoType_DO_GUN_DEATH: DoType = 22;
pub const DoType_DO_EXPLOSION_DEATH: DoType = 23;
pub const DoType_DO_EXPLOSION2_DEATH: DoType = 24;
pub const DoType_DO_GRENADE_DEATH: DoType = 25;
pub const DoType_DO_FIRE_DEATH: DoType = 26;
pub const DoType_DO_GESTURE1: DoType = 27;
pub const DoType_DO_SALUTE1: DoType = 28;
pub const DoType_DO_GESTURE2: DoType = 29;
pub const DoType_DO_SALUTE2: DoType = 30;
pub const DoType_DO_PULL_GUN: DoType = 31;
pub const DoType_DO_PLEAD: DoType = 32;
pub const DoType_DO_PLEAD_DEATH: DoType = 33;
pub const DoType_DO_COUNT: DoType = 34;
pub const DoType_DO_FIRST: DoType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DoInfoStruct {
    pub Frame: i32,
    pub Count: u8,
    pub Jump: u8,
}
pub unsafe fn Cell_Coord_2(mut cell: i16) -> u32 {
    let mut x: u32 = ((cell as u32) & (127_u32));
    let mut y: u32 = (((cell as u32) >> (7)) & (127_u32));
    return (((((y) << (8)) | (128_u32)) << (16)) | (((x) << (8)) | (128_u32)));
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WeaponTypeClass {
    pub Attack: u8,
    pub ROF: u8,
    pub Range: i32,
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
pub struct InfantryClass {
    pub Type: InfantryType,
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
impl HouseClass {
    pub unsafe fn Can_Build(
        this: *const Self,
        mut type_: InfantryType,
        mut actlike: StructType,
    ) -> bool {
        return false;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    pub ToBuild: RTTIType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {
    pub IsInLimbo: bool,
    pub House: *mut HouseClass,
    pub Mission: MissionType,
    pub Class: *mut BuildingTypeClass,
    pub ActLike: StructType,
    pub IsLeader: bool,
}
impl BuildingClass {
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return false;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingList {}
impl BuildingList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Ptr(this: *const Self, mut _a0: i32) -> *mut BuildingClass {
        return std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CellClass {}
impl CellClass {
    pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut any: bool) -> u32 {
        return coord;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub IsNamed: u32,
}
pub unsafe fn Get_Resolution_Factor_10() -> i32 {
    return 0;
}
#[repr(C)]
#[derive(Clone)]
pub struct CCFileClass {}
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
pub unsafe fn _makepath_11(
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
#[derive(Copy, Clone)]
pub struct AbstractTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: i32, mut ini: *const c_char) {
        (&raw mut (*this).IniName).write([(0 as c_char); 9]);
        (&raw mut (*this).Name).write(name);
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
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
        AbstractTypeClass::construct_1(this.cast(), fullname, name);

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
            false,
            true,
            true,
            true,
            true,
            false,
            false,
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
        (*this).Primary = primary;
        (*this).Secondary = secondary;
        (*this).Cost = cost;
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
            (*this).Risk = ((((*Weapons_5_get_mut())
                [(primary) as usize]
                .Attack as i32)
                * (((*Weapons_5_get_mut())
                    [(primary) as usize]
                    .Range)
                    >> (4)))
                / ((*Weapons_5_get_mut())[(primary) as usize]
                    .ROF as i32));
        }
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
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
    pub IsFemale: u32,
    pub IsCrawling: u32,
    pub IsCapture: u32,
    pub IsFraidyCat: u32,
    pub IsCivilian: u32,
    pub IsAvoidingTiberium: u32,
    pub Type: InfantryType,
    pub DoControls: [DoInfoStruct; 34],
    pub FireLaunch: c_char,
    pub ProneLaunch: c_char,
}
impl InfantryTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut type_: InfantryType,
        mut name: i32,
        mut ininame: *const c_char,
        mut level: u8,
        mut pre: i32,
        mut is_female: bool,
        mut is_leader: bool,
        mut is_crawling: bool,
        mut is_civilian: bool,
        mut is_nominal: bool,
        mut is_fraidycat: bool,
        mut is_capture: bool,
        mut is_theater: bool,
        mut ammo: i32,
        mut do_table: *mut i32,
        mut firelaunch: i32,
        mut pronelaunch: i32,
        mut strength: u16,
        mut sightrange: i32,
        mut cost: i32,
        mut scenario: i32,
        mut risk: i32,
        mut reward: i32,
        mut ownable: i32,
        mut primary: WeaponType,
        mut secondary: WeaponType,
        mut maxspeed: MPHType,
    ) {
        TechnoTypeClass::construct(
            this.cast(),
            name,
            ininame,
            level,
            pre,
            is_leader,
            true,
            is_nominal,
            false,
            false,
            true,
            true,
            true,
            true,
            false,
            false,
            is_theater,
            false,
            false,
            false,
            true,
            false,
            ammo,
            strength,
            maxspeed,
            sightrange,
            cost,
            scenario,
            risk,
            reward,
            ownable,
            primary,
            secondary,
            ArmorType_ARMOR_NONE,
        );

        (&raw mut (*this).IsFemale).write(0_u32);
        (&raw mut (*this).IsCrawling).write(0_u32);
        (&raw mut (*this).IsCapture).write(0_u32);
        (&raw mut (*this).IsFraidyCat).write(0_u32);
        (&raw mut (*this).IsCivilian).write(0_u32);
        (&raw mut (*this).IsAvoidingTiberium).write(0_u32);
        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).DoControls).write([<DoInfoStruct>::default(); 34]);
        (&raw mut (*this).FireLaunch).write((0 as c_char));
        (&raw mut (*this).ProneLaunch).write((0 as c_char));
        (*this).IsFemale = (is_female as u32);
        (*this).IsCrawling = (is_crawling as u32);
        (*this).IsCapture = (is_capture as u32);
        (*this).IsFraidyCat = (is_fraidycat as u32);
        (*this).IsCivilian = (is_civilian as u32);
        (*this).IsAvoidingTiberium = (false as u32);
        (*this).Type = type_;
        (*this).FireLaunch = (firelaunch as c_char);
        (*this).ProneLaunch = (pronelaunch as c_char);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (DoType_DO_COUNT as i32)) {
                'for_body: {
                    (*this).DoControls[(i) as usize].Frame = (*do_table.postfix_inc());
                    (*this).DoControls[(i) as usize].Count = ((*do_table.postfix_inc()) as u8);
                    (*this).DoControls[(i) as usize].Jump = ((*do_table.postfix_inc()) as u8);
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &(*(*Pointers_22_get_mut())[(type_) as usize]);
    }
pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let mut __p: *mut InfantryClass = Box::leak(Box::new(std::mem::zeroed()));
            InfantryClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p as *mut ObjectClass
        });
    }
pub unsafe fn Create_And_Place(
        this: *const Self,
        mut cell: i16,
        mut house: HousesType,
    ) -> bool {
        let mut i: *mut InfantryClass = {
            let mut __p: *mut InfantryClass = Box::leak(Box::new(std::mem::zeroed()));
            InfantryClass::construct(__p, (*this).Type, house);
            __p
        };
        if !(i).is_null() {
            let mut coord: u32 = (unsafe {
                let _coord: u32 = (unsafe { Cell_Coord_2(cell) });
                CellClass::Closest_Free_Spot(
                    &raw const (*(unsafe {
                        MapClass::operator_index(
                            &raw const (*Map_7_get_mut()),
                            cell,
                        )
                    })),
                    _coord,
                    false,
                )
            });
            if (coord != 0) {
                return (unsafe { InfantryClass::Unlimbo(&raw mut (*i), coord, DirType_DIR_E) });
            } else {
                {
                    let mut __p = i;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
        }
        return (false);
    }
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        return (&(*_list_63_get_mut())[(0) as usize]
            as *const i16);
    }
pub unsafe fn From_Name(mut name: *const c_char) -> InfantryType {
        if !(name).is_null() {
            {
                let mut classid: InfantryType = InfantryType_INFANTRY_FIRST;
                'loop_: while ((classid as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_64(
                                (*(*Pointers_22_get_mut())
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
                        let _n: *mut InfantryType = &mut classid;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
        return (InfantryType_INFANTRY_NONE);
    }
pub unsafe fn One_Time() {
        let mut index: InfantryType = (0 as c_char);
        index = InfantryType_INFANTRY_FIRST;
        'loop_: while ((index as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
            'for_body: {
                let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                let mut uclass: *const InfantryTypeClass = std::ptr::null();
                let mut file: CCFileClass = std::mem::zeroed();
                uclass = (unsafe { InfantryTypeClass::As_Reference(index) });
                (unsafe {
                    _makepath_11(
                        fullname.as_mut_ptr(),
                        std::ptr::null(),
                        std::ptr::null(),
                        (*uclass).IniName.as_ptr(),
                        c".SHP".as_ptr(),
                    )
                });
                (*(&raw const (*uclass).ImageData).cast_mut()) =
                    (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                if ((unsafe { Get_Resolution_Factor_10() }) != 0) {
                    (unsafe {
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"%.4sICNH".as_ptr(),
                            Box::new([CrtArg::Str((*uclass).IniName.as_ptr())]),
                        )
                    });
                } else {
                    (unsafe {
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"%.4sICON".as_ptr(),
                            Box::new([CrtArg::Str((*uclass).IniName.as_ptr())]),
                        )
                    });
                }
                (unsafe {
                    _makepath_11(
                        fullname.as_mut_ptr(),
                        std::ptr::null(),
                        std::ptr::null(),
                        (buffer.as_mut_ptr()).cast_const(),
                        c".SHP".as_ptr(),
                    )
                });
                (*(&raw const (*uclass).CameoData).cast_mut()) =
                    (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
            }
            (unsafe {
                let _n: *mut InfantryType = &mut index;
                operator_post_inc_1(_n, 0)
            });
        }
    }
pub unsafe fn Init(mut theater: TheaterType) {
        if ((unsafe { Get_Resolution_Factor_10() }) != 0) {
            if ((theater as i32)
                != ((*LastTheater_4_get_mut()) as i32))
            {
                let mut index: InfantryType = (0 as c_char);
                let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                let mut cameo_ptr: *const c_void = std::ptr::null();
                index = InfantryType_INFANTRY_FIRST;
                'loop_: while ((index as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                    'for_body: {
                        let mut uclass: *const InfantryTypeClass = std::ptr::null();
                        let mut file: CCFileClass = std::mem::zeroed();
                        uclass = (unsafe { InfantryTypeClass::As_Reference(index) });
                        (*(&raw const (*uclass).CameoData).cast_mut()) = std::ptr::null();
                        (unsafe {
                            cnc_sprintf(
                                buffer.as_mut_ptr(),
                                c"%.4sICNH".as_ptr(),
                                Box::new([CrtArg::Str((*uclass).IniName.as_ptr())]),
                            )
                        });
                        (unsafe {
                            _makepath_11(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (buffer.as_mut_ptr()).cast_const(),
                                (*Theaters_3_get_mut())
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
                        let _n: *mut InfantryType = &mut index;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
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
                    BuildingList::Count(
                        &raw const (*Buildings_6_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        BuildingList::Ptr(
                            &raw const (*Buildings_6_get_mut()),
                            index,
                        )
                    });
                    if (((((((!(building).is_null()) && (!((*building).IsInLimbo)))
                        && (((*(*(*building).House).Class).House as i32) == (house as i32)))
                        && (((*building).Mission as i32)
                            != (MissionType_MISSION_DECONSTRUCTION as i32)))
                        && (((*(*building).Class).ToBuild as i32)
                            == (RTTIType_RTTI_INFANTRYTYPE as i32)))
                        && ((((1_i64) << ((*building).ActLike as i32))
                            & ((*this).Ownable as i64))
                            != 0))
                        && ((!(legal))
                            || (unsafe {
                                let _actlike: StructType = (*building).ActLike;
                                HouseClass::Can_Build(
                                    &raw const (*((*building).House).cast_const()),
                                    (*this).Type,
                                    _actlike,
                                )
                            })))
                        && ((intheory)
                            || (!(unsafe {
                                BuildingClass::In_Radio_Contact(
                                    &raw const (*(building).cast_const()),
                                )
                            })))
                    {
                        anybuilding = building;
                        if (*building).IsLeader {
                            return (building);
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        return (anybuilding);
    }
pub unsafe fn Full_Name(this: *const Self) -> i32 {
        if (((((*Debug_Map_8_get_mut())
            || (!((*this).IsNominal != 0)))
            || ((*Special_9_get_mut()).IsNamed != 0))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_C10 as i32)))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_DELPHI as i32)))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_MOEBIUS as i32))
        {
            return (unsafe { TechnoTypeClass::Full_Name(this.cast()) });
        }
        return (35);
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MiniGunnerDos_23_SyncCell<T>(T);
impl<T> std::ops::Deref for MiniGunnerDos_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MiniGunnerDos_23_SyncCell<T> {}
unsafe impl<T> Send for MiniGunnerDos_23_SyncCell<T> {}

unsafe fn __static_init_MiniGunnerDos_23() -> MiniGunnerDos_23_SyncCell<[[i32; 3]; 34]> {
    MiniGunnerDos_23_SyncCell(unsafe {
        [
            [0, 1, 1],
            [8, 1, 1],
            [192, 1, 8],
            [16, 6, 6],
            [64, 8, 8],
            [128, 2, 2],
            [144, 4, 4],
            [176, 2, 2],
            [192, 6, 8],
            [256, 16, 0],
            [272, 16, 0],
            [288, 13, 0],
            [292, 10, 0],
            [301, 2, 0],
            [303, 6, 0],
            [309, 2, 0],
            [311, 4, 0],
            [315, 5, 0],
            [319, 2, 0],
            [321, 4, 0],
            [325, 5, 0],
            [330, 5, 0],
            [382, 8, 0],
            [398, 8, 0],
            [398, 8, 0],
            [406, 12, 0],
            [418, 18, 0],
            [436, 3, 3],
            [460, 3, 3],
            [484, 3, 3],
            [508, 3, 3],
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
        ]

    })
}

/// The static, initialised exactly once.
pub static MiniGunnerDos_23: std::sync::OnceLock<MiniGunnerDos_23_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MiniGunnerDos_23_get() -> &'static [[i32; 3]; 34] {
    &MiniGunnerDos_23.get_or_init(|| unsafe { __static_init_MiniGunnerDos_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MiniGunnerDos_23_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = MiniGunnerDos_23.get_or_init(|| unsafe { __static_init_MiniGunnerDos_23() });
    &mut (*(cell as *const MiniGunnerDos_23_SyncCell<[[i32; 3]; 34]> as *mut MiniGunnerDos_23_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E1_24_SyncCell<T>(T);
impl<T> std::ops::Deref for E1_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E1_24_SyncCell<T> {}
unsafe impl<T> Send for E1_24_SyncCell<T> {}

unsafe fn __static_init_E1_24() -> E1_24_SyncCell<InfantryTypeClass> {
    E1_24_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E1,
                101,
                c"E1".as_ptr(),
                1_u8,
                0_i32,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                -1_i32,
                (&mut (*MiniGunnerDos_23_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                2,
                50_u16,
                1,
                100,
                1,
                80,
                10,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_M16,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static E1_24: std::sync::OnceLock<E1_24_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E1_24_get() -> &'static InfantryTypeClass {
    &E1_24.get_or_init(|| unsafe { __static_init_E1_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E1_24_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E1_24.get_or_init(|| unsafe { __static_init_E1_24() });
    &mut (*(cell as *const E1_24_SyncCell<InfantryTypeClass> as *mut E1_24_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GrenadierDos_25_SyncCell<T>(T);
impl<T> std::ops::Deref for GrenadierDos_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GrenadierDos_25_SyncCell<T> {}
unsafe impl<T> Send for GrenadierDos_25_SyncCell<T> {}

unsafe fn __static_init_GrenadierDos_25() -> GrenadierDos_25_SyncCell<[[i32; 3]; 34]> {
    GrenadierDos_25_SyncCell(unsafe {
        [
            [0, 1, 1],
            [8, 1, 1],
            [288, 1, 12],
            [16, 6, 6],
            [64, 20, 20],
            [224, 2, 2],
            [240, 4, 4],
            [272, 2, 2],
            [288, 8, 12],
            [384, 16, 0],
            [400, 16, 0],
            [416, 13, 0],
            [420, 10, 0],
            [429, 2, 0],
            [431, 6, 0],
            [437, 2, 0],
            [439, 4, 0],
            [443, 4, 0],
            [447, 2, 0],
            [449, 4, 0],
            [453, 5, 0],
            [458, 5, 0],
            [510, 8, 0],
            [526, 8, 0],
            [526, 8, 0],
            [534, 12, 0],
            [546, 18, 0],
            [564, 3, 3],
            [588, 3, 3],
            [612, 3, 3],
            [636, 3, 3],
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
        ]

    })
}

/// The static, initialised exactly once.
pub static GrenadierDos_25: std::sync::OnceLock<GrenadierDos_25_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GrenadierDos_25_get() -> &'static [[i32; 3]; 34] {
    &GrenadierDos_25.get_or_init(|| unsafe { __static_init_GrenadierDos_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GrenadierDos_25_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = GrenadierDos_25.get_or_init(|| unsafe { __static_init_GrenadierDos_25() });
    &mut (*(cell as *const GrenadierDos_25_SyncCell<[[i32; 3]; 34]> as *mut GrenadierDos_25_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E2_26_SyncCell<T>(T);
impl<T> std::ops::Deref for E2_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E2_26_SyncCell<T> {}
unsafe impl<T> Send for E2_26_SyncCell<T> {}

unsafe fn __static_init_E2_26() -> E2_26_SyncCell<InfantryTypeClass> {
    E2_26_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E2,
                102,
                c"E2".as_ptr(),
                1_u8,
                0_i32,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                -1_i32,
                (&mut (*GrenadierDos_25_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                14,
                6,
                50_u16,
                1,
                160,
                3,
                80,
                10,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32))),
                WeaponType_WEAPON_GRENADE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static E2_26: std::sync::OnceLock<E2_26_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E2_26_get() -> &'static InfantryTypeClass {
    &E2_26.get_or_init(|| unsafe { __static_init_E2_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E2_26_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E2_26.get_or_init(|| unsafe { __static_init_E2_26() });
    &mut (*(cell as *const E2_26_SyncCell<InfantryTypeClass> as *mut E2_26_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BazookaDos_27_SyncCell<T>(T);
impl<T> std::ops::Deref for BazookaDos_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BazookaDos_27_SyncCell<T> {}
unsafe impl<T> Send for BazookaDos_27_SyncCell<T> {}

unsafe fn __static_init_BazookaDos_27() -> BazookaDos_27_SyncCell<[[i32; 3]; 34]> {
    BazookaDos_27_SyncCell(unsafe {
        [
            [0, 1, 1],
            [8, 1, 1],
            [192, 1, 10],
            [16, 6, 6],
            [64, 8, 8],
            [128, 2, 2],
            [144, 4, 4],
            [176, 2, 2],
            [192, 10, 10],
            [272, 16, 0],
            [288, 16, 0],
            [304, 13, 0],
            [308, 10, 0],
            [307, 2, 0],
            [319, 6, 0],
            [325, 2, 0],
            [327, 4, 0],
            [331, 4, 0],
            [335, 2, 0],
            [337, 4, 0],
            [341, 5, 0],
            [346, 5, 0],
            [398, 8, 0],
            [414, 8, 0],
            [414, 8, 0],
            [422, 12, 0],
            [434, 18, 0],
            [452, 3, 3],
            [476, 3, 3],
            [500, 3, 3],
            [524, 3, 3],
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
        ]

    })
}

/// The static, initialised exactly once.
pub static BazookaDos_27: std::sync::OnceLock<BazookaDos_27_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BazookaDos_27_get() -> &'static [[i32; 3]; 34] {
    &BazookaDos_27.get_or_init(|| unsafe { __static_init_BazookaDos_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BazookaDos_27_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = BazookaDos_27.get_or_init(|| unsafe { __static_init_BazookaDos_27() });
    &mut (*(cell as *const BazookaDos_27_SyncCell<[[i32; 3]; 34]> as *mut BazookaDos_27_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E3_28_SyncCell<T>(T);
impl<T> std::ops::Deref for E3_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E3_28_SyncCell<T> {}
unsafe impl<T> Send for E3_28_SyncCell<T> {}

unsafe fn __static_init_E3_28() -> E3_28_SyncCell<InfantryTypeClass> {
    E3_28_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E3,
                103,
                c"E3".as_ptr(),
                2_u8,
                0_i32,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                -1_i32,
                (&mut (*BazookaDos_27_get_mut())[(0) as usize]
                    [(0) as usize] as *mut i32),
                3,
                3,
                25_u16,
                2,
                300,
                3,
                80,
                10,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_DRAGON,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_KINDA_SLOW,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static E3_28: std::sync::OnceLock<E3_28_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E3_28_get() -> &'static InfantryTypeClass {
    &E3_28.get_or_init(|| unsafe { __static_init_E3_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E3_28_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E3_28.get_or_init(|| unsafe { __static_init_E3_28() });
    &mut (*(cell as *const E3_28_SyncCell<InfantryTypeClass> as *mut E3_28_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlamethrowerDos_29_SyncCell<T>(T);
impl<T> std::ops::Deref for FlamethrowerDos_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlamethrowerDos_29_SyncCell<T> {}
unsafe impl<T> Send for FlamethrowerDos_29_SyncCell<T> {}

unsafe fn __static_init_FlamethrowerDos_29() -> FlamethrowerDos_29_SyncCell<[[i32; 3]; 34]> {
    FlamethrowerDos_29_SyncCell(unsafe {
        [
            [0, 1, 1],
            [8, 1, 1],
            [256, 1, 16],
            [16, 6, 6],
            [64, 16, 16],
            [192, 2, 2],
            [208, 4, 4],
            [240, 2, 2],
            [256, 16, 16],
            [384, 16, 0],
            [400, 16, 0],
            [416, 13, 0],
            [420, 10, 0],
            [429, 2, 0],
            [431, 6, 0],
            [437, 2, 0],
            [439, 4, 0],
            [443, 4, 0],
            [447, 2, 0],
            [449, 4, 0],
            [453, 5, 0],
            [458, 5, 0],
            [510, 8, 0],
            [526, 8, 0],
            [526, 8, 0],
            [534, 12, 0],
            [546, 18, 0],
            [564, 3, 3],
            [588, 3, 3],
            [612, 3, 3],
            [636, 3, 3],
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
        ]

    })
}

/// The static, initialised exactly once.
pub static FlamethrowerDos_29: std::sync::OnceLock<FlamethrowerDos_29_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlamethrowerDos_29_get() -> &'static [[i32; 3]; 34] {
    &FlamethrowerDos_29.get_or_init(|| unsafe { __static_init_FlamethrowerDos_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlamethrowerDos_29_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = FlamethrowerDos_29.get_or_init(|| unsafe { __static_init_FlamethrowerDos_29() });
    &mut (*(cell as *const FlamethrowerDos_29_SyncCell<[[i32; 3]; 34]> as *mut FlamethrowerDos_29_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E4_30_SyncCell<T>(T);
impl<T> std::ops::Deref for E4_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E4_30_SyncCell<T> {}
unsafe impl<T> Send for E4_30_SyncCell<T> {}

unsafe fn __static_init_E4_30() -> E4_30_SyncCell<InfantryTypeClass> {
    E4_30_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E4,
                104,
                c"E4".as_ptr(),
                1_u8,
                0_i32,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                -1_i32,
                (&mut (*FlamethrowerDos_29_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                0,
                70_u16,
                1,
                200,
                5,
                80,
                10,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_FLAMETHROWER,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static E4_30: std::sync::OnceLock<E4_30_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E4_30_get() -> &'static InfantryTypeClass {
    &E4_30.get_or_init(|| unsafe { __static_init_E4_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E4_30_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E4_30.get_or_init(|| unsafe { __static_init_E4_30() });
    &mut (*(cell as *const E4_30_SyncCell<InfantryTypeClass> as *mut E4_30_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChemwarriorDos_31_SyncCell<T>(T);
impl<T> std::ops::Deref for ChemwarriorDos_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChemwarriorDos_31_SyncCell<T> {}
unsafe impl<T> Send for ChemwarriorDos_31_SyncCell<T> {}

unsafe fn __static_init_ChemwarriorDos_31() -> ChemwarriorDos_31_SyncCell<[[i32; 3]; 34]> {
    ChemwarriorDos_31_SyncCell(unsafe {
        [
            [0, 1, 1],
            [8, 1, 1],
            [256, 1, 16],
            [16, 6, 6],
            [64, 16, 16],
            [192, 2, 2],
            [208, 4, 4],
            [240, 2, 2],
            [256, 16, 16],
            [384, 16, 0],
            [400, 16, 0],
            [416, 13, 0],
            [420, 10, 0],
            [429, 2, 0],
            [431, 6, 0],
            [437, 2, 0],
            [439, 4, 0],
            [443, 4, 0],
            [447, 2, 0],
            [449, 4, 0],
            [453, 5, 0],
            [458, 5, 0],
            [510, 8, 0],
            [526, 8, 0],
            [526, 8, 0],
            [534, 12, 0],
            [546, 18, 0],
            [564, 3, 3],
            [588, 3, 3],
            [612, 3, 3],
            [636, 3, 3],
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
        ]

    })
}

/// The static, initialised exactly once.
pub static ChemwarriorDos_31: std::sync::OnceLock<ChemwarriorDos_31_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChemwarriorDos_31_get() -> &'static [[i32; 3]; 34] {
    &ChemwarriorDos_31.get_or_init(|| unsafe { __static_init_ChemwarriorDos_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChemwarriorDos_31_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = ChemwarriorDos_31.get_or_init(|| unsafe { __static_init_ChemwarriorDos_31() });
    &mut (*(cell as *const ChemwarriorDos_31_SyncCell<[[i32; 3]; 34]> as *mut ChemwarriorDos_31_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E5_32_SyncCell<T>(T);
impl<T> std::ops::Deref for E5_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E5_32_SyncCell<T> {}
unsafe impl<T> Send for E5_32_SyncCell<T> {}

unsafe fn __static_init_E5_32() -> E5_32_SyncCell<InfantryTypeClass> {
    E5_32_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E5,
                105,
                c"E5".as_ptr(),
                7_u8,
                (((1_i64) << (StructType_STRUCT_EYE as i32)) as i32),
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                -1_i32,
                (&mut (*ChemwarriorDos_31_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                0,
                70_u16,
                1,
                300,
                98,
                80,
                10,
                (((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_CHEMSPRAY,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static E5_32: std::sync::OnceLock<E5_32_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E5_32_get() -> &'static InfantryTypeClass {
    &E5_32.get_or_init(|| unsafe { __static_init_E5_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E5_32_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E5_32.get_or_init(|| unsafe { __static_init_E5_32() });
    &mut (*(cell as *const E5_32_SyncCell<InfantryTypeClass> as *mut E5_32_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EngineerDos_33_SyncCell<T>(T);
impl<T> std::ops::Deref for EngineerDos_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EngineerDos_33_SyncCell<T> {}
unsafe impl<T> Send for EngineerDos_33_SyncCell<T> {}

unsafe fn __static_init_EngineerDos_33() -> EngineerDos_33_SyncCell<[[i32; 3]; 34]> {
    EngineerDos_33_SyncCell(unsafe {
        [
            [0, 1, 1],
            [8, 1, 1],
            [82, 1, 4],
            [16, 6, 6],
            [0, 0, 0],
            [67, 2, 2],
            [82, 4, 4],
            [114, 2, 2],
            [0, 0, 0],
            [130, 16, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [146, 8, 0],
            [154, 8, 0],
            [162, 8, 0],
            [170, 12, 0],
            [182, 18, 0],
            [200, 3, 3],
            [224, 3, 3],
            [200, 3, 3],
            [224, 3, 3],
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
        ]

    })
}

/// The static, initialised exactly once.
pub static EngineerDos_33: std::sync::OnceLock<EngineerDos_33_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EngineerDos_33_get() -> &'static [[i32; 3]; 34] {
    &EngineerDos_33.get_or_init(|| unsafe { __static_init_EngineerDos_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EngineerDos_33_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = EngineerDos_33.get_or_init(|| unsafe { __static_init_EngineerDos_33() });
    &mut (*(cell as *const EngineerDos_33_SyncCell<[[i32; 3]; 34]> as *mut EngineerDos_33_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E7_34_SyncCell<T>(T);
impl<T> std::ops::Deref for E7_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E7_34_SyncCell<T> {}
unsafe impl<T> Send for E7_34_SyncCell<T> {}

unsafe fn __static_init_E7_34() -> E7_34_SyncCell<InfantryTypeClass> {
    E7_34_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E7,
                599,
                c"E6".as_ptr(),
                3_u8,
                0_i32,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                -1_i32,
                (&mut (*EngineerDos_33_get_mut())[(0) as usize]
                    [(0) as usize] as *mut i32),
                3,
                3,
                25_u16,
                2,
                500,
                2,
                80,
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
                MPHType_MPH_SLOW,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static E7_34: std::sync::OnceLock<E7_34_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E7_34_get() -> &'static InfantryTypeClass {
    &E7_34.get_or_init(|| unsafe { __static_init_E7_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E7_34_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E7_34.get_or_init(|| unsafe { __static_init_E7_34() });
    &mut (*(cell as *const E7_34_SyncCell<InfantryTypeClass> as *mut E7_34_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CommandoDos_35_SyncCell<T>(T);
impl<T> std::ops::Deref for CommandoDos_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CommandoDos_35_SyncCell<T> {}
unsafe impl<T> Send for CommandoDos_35_SyncCell<T> {}

unsafe fn __static_init_CommandoDos_35() -> CommandoDos_35_SyncCell<[[i32; 3]; 34]> {
    CommandoDos_35_SyncCell(unsafe {
        [
            [0, 1, 1],
            [8, 1, 1],
            [160, 1, 4],
            [16, 6, 6],
            [64, 4, 4],
            [96, 2, 2],
            [112, 4, 4],
            [144, 2, 2],
            [160, 4, 4],
            [192, 16, 0],
            [208, 16, 0],
            [224, 13, 0],
            [228, 9, 0],
            [237, 2, 0],
            [239, 6, 0],
            [245, 2, 0],
            [247, 4, 0],
            [251, 4, 0],
            [255, 2, 0],
            [257, 4, 0],
            [261, 5, 0],
            [266, 5, 0],
            [318, 8, 0],
            [334, 8, 0],
            [334, 8, 0],
            [342, 12, 0],
            [354, 18, 0],
            [372, 3, 3],
            [396, 3, 3],
            [420, 3, 3],
            [444, 3, 3],
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
        ]

    })
}

/// The static, initialised exactly once.
pub static CommandoDos_35: std::sync::OnceLock<CommandoDos_35_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CommandoDos_35_get() -> &'static [[i32; 3]; 34] {
    &CommandoDos_35.get_or_init(|| unsafe { __static_init_CommandoDos_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CommandoDos_35_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = CommandoDos_35.get_or_init(|| unsafe { __static_init_CommandoDos_35() });
    &mut (*(cell as *const CommandoDos_35_SyncCell<[[i32; 3]; 34]> as *mut CommandoDos_35_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Commando_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Commando_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Commando_36_SyncCell<T> {}
unsafe impl<T> Send for Commando_36_SyncCell<T> {}

unsafe fn __static_init_Commando_36() -> Commando_36_SyncCell<InfantryTypeClass> {
    Commando_36_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_RAMBO,
                106,
                c"RMBO".as_ptr(),
                7_u8,
                (((1_i64) << (StructType_STRUCT_EYE as i32)) as i32),
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                -1_i32,
                (&mut (*CommandoDos_35_get_mut())[(0) as usize]
                    [(0) as usize] as *mut i32),
                2,
                2,
                80_u16,
                5,
                1000,
                98,
                80,
                75,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32))),
                WeaponType_WEAPON_RIFLE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Commando_36: std::sync::OnceLock<Commando_36_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Commando_36_get() -> &'static InfantryTypeClass {
    &Commando_36.get_or_init(|| unsafe { __static_init_Commando_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Commando_36_get_mut() -> &'static mut InfantryTypeClass {
    let cell = Commando_36.get_or_init(|| unsafe { __static_init_Commando_36() });
    &mut (*(cell as *const Commando_36_SyncCell<InfantryTypeClass> as *mut Commando_36_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CivilianDos1_37_SyncCell<T>(T);
impl<T> std::ops::Deref for CivilianDos1_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CivilianDos1_37_SyncCell<T> {}
unsafe impl<T> Send for CivilianDos1_37_SyncCell<T> {}

unsafe fn __static_init_CivilianDos1_37() -> CivilianDos1_37_SyncCell<[[i32; 3]; 34]> {
    CivilianDos1_37_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [205, 4, 4],
            [189, 10, 0],
            [199, 6, 0],
            [104, 3, 0],
            [107, 7, 0],
            [114, 2, 0],
            [116, 6, 0],
            [122, 2, 0],
            [124, 4, 0],
            [128, 4, 0],
            [133, 2, 0],
            [135, 4, 0],
            [139, 5, 0],
            [144, 3, 0],
            [329, 8, 0],
            [337, 8, 0],
            [337, 8, 0],
            [345, 12, 0],
            [357, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [199, 6, 0],
            [237, 40, 0],
            [277, 6, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static CivilianDos1_37: std::sync::OnceLock<CivilianDos1_37_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos1_37_get() -> &'static [[i32; 3]; 34] {
    &CivilianDos1_37.get_or_init(|| unsafe { __static_init_CivilianDos1_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos1_37_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = CivilianDos1_37.get_or_init(|| unsafe { __static_init_CivilianDos1_37() });
    &mut (*(cell as *const CivilianDos1_37_SyncCell<[[i32; 3]; 34]> as *mut CivilianDos1_37_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C1_38_SyncCell<T>(T);
impl<T> std::ops::Deref for C1_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C1_38_SyncCell<T> {}
unsafe impl<T> Send for C1_38_SyncCell<T> {}

unsafe fn __static_init_C1_38() -> C1_38_SyncCell<InfantryTypeClass> {
    C1_38_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C1,
                218,
                c"C1".as_ptr(),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                true,
                true,
                false,
                false,
                10,
                (&mut (*CivilianDos1_37_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                0,
                25_u16,
                0,
                10,
                99,
                0,
                1,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_PISTOL,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static C1_38: std::sync::OnceLock<C1_38_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C1_38_get() -> &'static InfantryTypeClass {
    &C1_38.get_or_init(|| unsafe { __static_init_C1_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C1_38_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C1_38.get_or_init(|| unsafe { __static_init_C1_38() });
    &mut (*(cell as *const C1_38_SyncCell<InfantryTypeClass> as *mut C1_38_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CivilianDos2_39_SyncCell<T>(T);
impl<T> std::ops::Deref for CivilianDos2_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CivilianDos2_39_SyncCell<T> {}
unsafe impl<T> Send for CivilianDos2_39_SyncCell<T> {}

unsafe fn __static_init_CivilianDos2_39() -> CivilianDos2_39_SyncCell<[[i32; 3]; 34]> {
    CivilianDos2_39_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [205, 4, 4],
            [189, 10, 0],
            [199, 6, 0],
            [104, 3, 0],
            [107, 7, 0],
            [114, 2, 0],
            [116, 6, 0],
            [122, 2, 0],
            [124, 4, 0],
            [128, 4, 0],
            [133, 2, 0],
            [135, 4, 0],
            [139, 5, 0],
            [144, 3, 0],
            [329, 8, 0],
            [337, 8, 0],
            [337, 8, 0],
            [345, 12, 0],
            [357, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [199, 6, 0],
            [237, 40, 0],
            [277, 6, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static CivilianDos2_39: std::sync::OnceLock<CivilianDos2_39_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos2_39_get() -> &'static [[i32; 3]; 34] {
    &CivilianDos2_39.get_or_init(|| unsafe { __static_init_CivilianDos2_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos2_39_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = CivilianDos2_39.get_or_init(|| unsafe { __static_init_CivilianDos2_39() });
    &mut (*(cell as *const CivilianDos2_39_SyncCell<[[i32; 3]; 34]> as *mut CivilianDos2_39_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C2_40_SyncCell<T>(T);
impl<T> std::ops::Deref for C2_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C2_40_SyncCell<T> {}
unsafe impl<T> Send for C2_40_SyncCell<T> {}

unsafe fn __static_init_C2_40() -> C2_40_SyncCell<InfantryTypeClass> {
    C2_40_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C2,
                219,
                c"C2".as_ptr(),
                99_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                0,
                (&mut (*CivilianDos2_39_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                0,
                5_u16,
                0,
                10,
                99,
                0,
                1,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static C2_40: std::sync::OnceLock<C2_40_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C2_40_get() -> &'static InfantryTypeClass {
    &C2_40.get_or_init(|| unsafe { __static_init_C2_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C2_40_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C2_40.get_or_init(|| unsafe { __static_init_C2_40() });
    &mut (*(cell as *const C2_40_SyncCell<InfantryTypeClass> as *mut C2_40_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CivilianDos3_41_SyncCell<T>(T);
impl<T> std::ops::Deref for CivilianDos3_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CivilianDos3_41_SyncCell<T> {}
unsafe impl<T> Send for CivilianDos3_41_SyncCell<T> {}

unsafe fn __static_init_CivilianDos3_41() -> CivilianDos3_41_SyncCell<[[i32; 3]; 34]> {
    CivilianDos3_41_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [205, 4, 4],
            [189, 10, 0],
            [199, 6, 0],
            [104, 3, 0],
            [107, 7, 0],
            [114, 2, 0],
            [116, 6, 0],
            [122, 2, 0],
            [124, 4, 0],
            [128, 4, 0],
            [133, 2, 0],
            [135, 4, 0],
            [139, 5, 0],
            [144, 3, 0],
            [329, 8, 0],
            [337, 8, 0],
            [337, 8, 0],
            [345, 12, 0],
            [357, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [199, 6, 0],
            [237, 40, 0],
            [277, 6, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static CivilianDos3_41: std::sync::OnceLock<CivilianDos3_41_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos3_41_get() -> &'static [[i32; 3]; 34] {
    &CivilianDos3_41.get_or_init(|| unsafe { __static_init_CivilianDos3_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos3_41_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = CivilianDos3_41.get_or_init(|| unsafe { __static_init_CivilianDos3_41() });
    &mut (*(cell as *const CivilianDos3_41_SyncCell<[[i32; 3]; 34]> as *mut CivilianDos3_41_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C3_42_SyncCell<T>(T);
impl<T> std::ops::Deref for C3_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C3_42_SyncCell<T> {}
unsafe impl<T> Send for C3_42_SyncCell<T> {}

unsafe fn __static_init_C3_42() -> C3_42_SyncCell<InfantryTypeClass> {
    C3_42_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C3,
                220,
                c"C3".as_ptr(),
                99_u8,
                0_i32,
                true,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                0,
                (&mut (*CivilianDos3_41_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                0,
                5_u16,
                0,
                10,
                99,
                0,
                1,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static C3_42: std::sync::OnceLock<C3_42_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C3_42_get() -> &'static InfantryTypeClass {
    &C3_42.get_or_init(|| unsafe { __static_init_C3_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C3_42_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C3_42.get_or_init(|| unsafe { __static_init_C3_42() });
    &mut (*(cell as *const C3_42_SyncCell<InfantryTypeClass> as *mut C3_42_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CivilianDos4_43_SyncCell<T>(T);
impl<T> std::ops::Deref for CivilianDos4_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CivilianDos4_43_SyncCell<T> {}
unsafe impl<T> Send for CivilianDos4_43_SyncCell<T> {}

unsafe fn __static_init_CivilianDos4_43() -> CivilianDos4_43_SyncCell<[[i32; 3]; 34]> {
    CivilianDos4_43_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [205, 4, 4],
            [189, 10, 0],
            [199, 6, 0],
            [104, 3, 0],
            [107, 7, 0],
            [114, 2, 0],
            [116, 6, 0],
            [122, 2, 0],
            [124, 4, 0],
            [128, 4, 0],
            [133, 2, 0],
            [135, 4, 0],
            [139, 5, 0],
            [144, 3, 0],
            [329, 8, 0],
            [337, 8, 0],
            [337, 8, 0],
            [345, 12, 0],
            [357, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [199, 6, 0],
            [237, 40, 0],
            [277, 6, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static CivilianDos4_43: std::sync::OnceLock<CivilianDos4_43_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos4_43_get() -> &'static [[i32; 3]; 34] {
    &CivilianDos4_43.get_or_init(|| unsafe { __static_init_CivilianDos4_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos4_43_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = CivilianDos4_43.get_or_init(|| unsafe { __static_init_CivilianDos4_43() });
    &mut (*(cell as *const CivilianDos4_43_SyncCell<[[i32; 3]; 34]> as *mut CivilianDos4_43_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C4_44_SyncCell<T>(T);
impl<T> std::ops::Deref for C4_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C4_44_SyncCell<T> {}
unsafe impl<T> Send for C4_44_SyncCell<T> {}

unsafe fn __static_init_C4_44() -> C4_44_SyncCell<InfantryTypeClass> {
    C4_44_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C4,
                221,
                c"C4".as_ptr(),
                99_u8,
                0_i32,
                true,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                0,
                (&mut (*CivilianDos4_43_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                0,
                5_u16,
                0,
                10,
                99,
                0,
                1,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static C4_44: std::sync::OnceLock<C4_44_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C4_44_get() -> &'static InfantryTypeClass {
    &C4_44.get_or_init(|| unsafe { __static_init_C4_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C4_44_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C4_44.get_or_init(|| unsafe { __static_init_C4_44() });
    &mut (*(cell as *const C4_44_SyncCell<InfantryTypeClass> as *mut C4_44_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CivilianDos5_45_SyncCell<T>(T);
impl<T> std::ops::Deref for CivilianDos5_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CivilianDos5_45_SyncCell<T> {}
unsafe impl<T> Send for CivilianDos5_45_SyncCell<T> {}

unsafe fn __static_init_CivilianDos5_45() -> CivilianDos5_45_SyncCell<[[i32; 3]; 34]> {
    CivilianDos5_45_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [205, 4, 4],
            [189, 10, 0],
            [199, 6, 0],
            [104, 3, 0],
            [107, 7, 0],
            [114, 2, 0],
            [116, 6, 0],
            [122, 2, 0],
            [124, 4, 0],
            [128, 4, 0],
            [133, 2, 0],
            [135, 4, 0],
            [139, 5, 0],
            [144, 3, 0],
            [329, 8, 0],
            [337, 8, 0],
            [337, 8, 0],
            [345, 12, 0],
            [357, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [199, 6, 0],
            [237, 40, 0],
            [277, 6, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static CivilianDos5_45: std::sync::OnceLock<CivilianDos5_45_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos5_45_get() -> &'static [[i32; 3]; 34] {
    &CivilianDos5_45.get_or_init(|| unsafe { __static_init_CivilianDos5_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos5_45_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = CivilianDos5_45.get_or_init(|| unsafe { __static_init_CivilianDos5_45() });
    &mut (*(cell as *const CivilianDos5_45_SyncCell<[[i32; 3]; 34]> as *mut CivilianDos5_45_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C5_46_SyncCell<T>(T);
impl<T> std::ops::Deref for C5_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C5_46_SyncCell<T> {}
unsafe impl<T> Send for C5_46_SyncCell<T> {}

unsafe fn __static_init_C5_46() -> C5_46_SyncCell<InfantryTypeClass> {
    C5_46_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C5,
                222,
                c"C5".as_ptr(),
                99_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                0,
                (&mut (*CivilianDos5_45_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                0,
                5_u16,
                0,
                10,
                99,
                0,
                1,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static C5_46: std::sync::OnceLock<C5_46_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C5_46_get() -> &'static InfantryTypeClass {
    &C5_46.get_or_init(|| unsafe { __static_init_C5_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C5_46_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C5_46.get_or_init(|| unsafe { __static_init_C5_46() });
    &mut (*(cell as *const C5_46_SyncCell<InfantryTypeClass> as *mut C5_46_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CivilianDos6_47_SyncCell<T>(T);
impl<T> std::ops::Deref for CivilianDos6_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CivilianDos6_47_SyncCell<T> {}
unsafe impl<T> Send for CivilianDos6_47_SyncCell<T> {}

unsafe fn __static_init_CivilianDos6_47() -> CivilianDos6_47_SyncCell<[[i32; 3]; 34]> {
    CivilianDos6_47_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [205, 4, 4],
            [189, 10, 0],
            [199, 6, 0],
            [104, 3, 0],
            [107, 7, 0],
            [114, 2, 0],
            [116, 6, 0],
            [122, 2, 0],
            [124, 4, 0],
            [128, 4, 0],
            [133, 2, 0],
            [135, 4, 0],
            [139, 5, 0],
            [144, 3, 0],
            [329, 8, 0],
            [337, 8, 0],
            [337, 8, 0],
            [345, 12, 0],
            [357, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [199, 6, 0],
            [237, 40, 0],
            [277, 6, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static CivilianDos6_47: std::sync::OnceLock<CivilianDos6_47_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos6_47_get() -> &'static [[i32; 3]; 34] {
    &CivilianDos6_47.get_or_init(|| unsafe { __static_init_CivilianDos6_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos6_47_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = CivilianDos6_47.get_or_init(|| unsafe { __static_init_CivilianDos6_47() });
    &mut (*(cell as *const CivilianDos6_47_SyncCell<[[i32; 3]; 34]> as *mut CivilianDos6_47_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C6_48_SyncCell<T>(T);
impl<T> std::ops::Deref for C6_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C6_48_SyncCell<T> {}
unsafe impl<T> Send for C6_48_SyncCell<T> {}

unsafe fn __static_init_C6_48() -> C6_48_SyncCell<InfantryTypeClass> {
    C6_48_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C6,
                223,
                c"C6".as_ptr(),
                99_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                0,
                (&mut (*CivilianDos6_47_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                0,
                5_u16,
                0,
                10,
                99,
                0,
                1,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static C6_48: std::sync::OnceLock<C6_48_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C6_48_get() -> &'static InfantryTypeClass {
    &C6_48.get_or_init(|| unsafe { __static_init_C6_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C6_48_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C6_48.get_or_init(|| unsafe { __static_init_C6_48() });
    &mut (*(cell as *const C6_48_SyncCell<InfantryTypeClass> as *mut C6_48_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CivilianDos7_49_SyncCell<T>(T);
impl<T> std::ops::Deref for CivilianDos7_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CivilianDos7_49_SyncCell<T> {}
unsafe impl<T> Send for CivilianDos7_49_SyncCell<T> {}

unsafe fn __static_init_CivilianDos7_49() -> CivilianDos7_49_SyncCell<[[i32; 3]; 34]> {
    CivilianDos7_49_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [205, 4, 4],
            [189, 10, 0],
            [199, 6, 0],
            [104, 3, 0],
            [107, 7, 0],
            [114, 2, 0],
            [116, 6, 0],
            [122, 2, 0],
            [124, 4, 0],
            [128, 4, 0],
            [133, 2, 0],
            [135, 4, 0],
            [139, 5, 0],
            [144, 3, 0],
            [329, 8, 0],
            [337, 8, 0],
            [337, 8, 0],
            [345, 12, 0],
            [357, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [199, 6, 0],
            [237, 40, 0],
            [277, 6, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static CivilianDos7_49: std::sync::OnceLock<CivilianDos7_49_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos7_49_get() -> &'static [[i32; 3]; 34] {
    &CivilianDos7_49.get_or_init(|| unsafe { __static_init_CivilianDos7_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos7_49_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = CivilianDos7_49.get_or_init(|| unsafe { __static_init_CivilianDos7_49() });
    &mut (*(cell as *const CivilianDos7_49_SyncCell<[[i32; 3]; 34]> as *mut CivilianDos7_49_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C7_50_SyncCell<T>(T);
impl<T> std::ops::Deref for C7_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C7_50_SyncCell<T> {}
unsafe impl<T> Send for C7_50_SyncCell<T> {}

unsafe fn __static_init_C7_50() -> C7_50_SyncCell<InfantryTypeClass> {
    C7_50_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C7,
                224,
                c"C7".as_ptr(),
                99_u8,
                0_i32,
                false,
                true,
                false,
                true,
                true,
                true,
                false,
                false,
                10,
                (&mut (*CivilianDos7_49_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                0,
                5_u16,
                0,
                10,
                99,
                0,
                1,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_PISTOL,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static C7_50: std::sync::OnceLock<C7_50_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C7_50_get() -> &'static InfantryTypeClass {
    &C7_50.get_or_init(|| unsafe { __static_init_C7_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C7_50_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C7_50.get_or_init(|| unsafe { __static_init_C7_50() });
    &mut (*(cell as *const C7_50_SyncCell<InfantryTypeClass> as *mut C7_50_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CivilianDos8_51_SyncCell<T>(T);
impl<T> std::ops::Deref for CivilianDos8_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CivilianDos8_51_SyncCell<T> {}
unsafe impl<T> Send for CivilianDos8_51_SyncCell<T> {}

unsafe fn __static_init_CivilianDos8_51() -> CivilianDos8_51_SyncCell<[[i32; 3]; 34]> {
    CivilianDos8_51_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [205, 4, 4],
            [189, 10, 0],
            [199, 6, 0],
            [104, 3, 0],
            [107, 7, 0],
            [114, 2, 0],
            [116, 6, 0],
            [122, 2, 0],
            [124, 4, 0],
            [128, 4, 0],
            [133, 2, 0],
            [135, 4, 0],
            [139, 5, 0],
            [144, 3, 0],
            [329, 8, 0],
            [337, 8, 0],
            [337, 8, 0],
            [345, 12, 0],
            [357, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [199, 6, 0],
            [237, 40, 0],
            [277, 6, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static CivilianDos8_51: std::sync::OnceLock<CivilianDos8_51_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos8_51_get() -> &'static [[i32; 3]; 34] {
    &CivilianDos8_51.get_or_init(|| unsafe { __static_init_CivilianDos8_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos8_51_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = CivilianDos8_51.get_or_init(|| unsafe { __static_init_CivilianDos8_51() });
    &mut (*(cell as *const CivilianDos8_51_SyncCell<[[i32; 3]; 34]> as *mut CivilianDos8_51_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C8_52_SyncCell<T>(T);
impl<T> std::ops::Deref for C8_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C8_52_SyncCell<T> {}
unsafe impl<T> Send for C8_52_SyncCell<T> {}

unsafe fn __static_init_C8_52() -> C8_52_SyncCell<InfantryTypeClass> {
    C8_52_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C8,
                225,
                c"C8".as_ptr(),
                99_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                0,
                (&mut (*CivilianDos8_51_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                0,
                5_u16,
                0,
                10,
                99,
                0,
                1,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static C8_52: std::sync::OnceLock<C8_52_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C8_52_get() -> &'static InfantryTypeClass {
    &C8_52.get_or_init(|| unsafe { __static_init_C8_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C8_52_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C8_52.get_or_init(|| unsafe { __static_init_C8_52() });
    &mut (*(cell as *const C8_52_SyncCell<InfantryTypeClass> as *mut C8_52_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CivilianDos9_53_SyncCell<T>(T);
impl<T> std::ops::Deref for CivilianDos9_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CivilianDos9_53_SyncCell<T> {}
unsafe impl<T> Send for CivilianDos9_53_SyncCell<T> {}

unsafe fn __static_init_CivilianDos9_53() -> CivilianDos9_53_SyncCell<[[i32; 3]; 34]> {
    CivilianDos9_53_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [205, 4, 4],
            [189, 10, 0],
            [199, 6, 0],
            [104, 3, 0],
            [107, 7, 0],
            [114, 2, 0],
            [116, 6, 0],
            [122, 2, 0],
            [124, 4, 0],
            [128, 4, 0],
            [133, 2, 0],
            [135, 4, 0],
            [139, 5, 0],
            [144, 3, 0],
            [329, 8, 0],
            [337, 8, 0],
            [337, 8, 0],
            [345, 12, 0],
            [357, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [199, 6, 0],
            [237, 40, 0],
            [277, 6, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static CivilianDos9_53: std::sync::OnceLock<CivilianDos9_53_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos9_53_get() -> &'static [[i32; 3]; 34] {
    &CivilianDos9_53.get_or_init(|| unsafe { __static_init_CivilianDos9_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CivilianDos9_53_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = CivilianDos9_53.get_or_init(|| unsafe { __static_init_CivilianDos9_53() });
    &mut (*(cell as *const CivilianDos9_53_SyncCell<[[i32; 3]; 34]> as *mut CivilianDos9_53_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C9_54_SyncCell<T>(T);
impl<T> std::ops::Deref for C9_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C9_54_SyncCell<T> {}
unsafe impl<T> Send for C9_54_SyncCell<T> {}

unsafe fn __static_init_C9_54() -> C9_54_SyncCell<InfantryTypeClass> {
    C9_54_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C9,
                226,
                c"C9".as_ptr(),
                99_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                0,
                (&mut (*CivilianDos9_53_get_mut())
                    [(0) as usize][(0) as usize] as *mut i32),
                2,
                0,
                5_u16,
                0,
                10,
                99,
                0,
                1,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static C9_54: std::sync::OnceLock<C9_54_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C9_54_get() -> &'static InfantryTypeClass {
    &C9_54.get_or_init(|| unsafe { __static_init_C9_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C9_54_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C9_54.get_or_init(|| unsafe { __static_init_C9_54() });
    &mut (*(cell as *const C9_54_SyncCell<InfantryTypeClass> as *mut C9_54_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NikoombaDos_55_SyncCell<T>(T);
impl<T> std::ops::Deref for NikoombaDos_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NikoombaDos_55_SyncCell<T> {}
unsafe impl<T> Send for NikoombaDos_55_SyncCell<T> {}

unsafe fn __static_init_NikoombaDos_55() -> NikoombaDos_55_SyncCell<[[i32; 3]; 34]> {
    NikoombaDos_55_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [205, 4, 4],
            [189, 10, 0],
            [199, 6, 0],
            [104, 3, 0],
            [107, 7, 0],
            [114, 2, 0],
            [116, 6, 0],
            [122, 2, 0],
            [124, 4, 0],
            [128, 4, 0],
            [133, 2, 0],
            [135, 4, 0],
            [139, 5, 0],
            [144, 3, 0],
            [329, 8, 0],
            [337, 8, 0],
            [337, 8, 0],
            [345, 12, 0],
            [357, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [199, 6, 0],
            [237, 40, 0],
            [277, 6, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static NikoombaDos_55: std::sync::OnceLock<NikoombaDos_55_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NikoombaDos_55_get() -> &'static [[i32; 3]; 34] {
    &NikoombaDos_55.get_or_init(|| unsafe { __static_init_NikoombaDos_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NikoombaDos_55_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = NikoombaDos_55.get_or_init(|| unsafe { __static_init_NikoombaDos_55() });
    &mut (*(cell as *const NikoombaDos_55_SyncCell<[[i32; 3]; 34]> as *mut NikoombaDos_55_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C10_56_SyncCell<T>(T);
impl<T> std::ops::Deref for C10_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C10_56_SyncCell<T> {}
unsafe impl<T> Send for C10_56_SyncCell<T> {}

unsafe fn __static_init_C10_56() -> C10_56_SyncCell<InfantryTypeClass> {
    C10_56_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C10,
                643,
                c"C10".as_ptr(),
                99_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                0,
                (&mut (*NikoombaDos_55_get_mut())[(0) as usize]
                    [(0) as usize] as *mut i32),
                2,
                0,
                50_u16,
                0,
                10,
                99,
                0,
                1,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static C10_56: std::sync::OnceLock<C10_56_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C10_56_get() -> &'static InfantryTypeClass {
    &C10_56.get_or_init(|| unsafe { __static_init_C10_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C10_56_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C10_56.get_or_init(|| unsafe { __static_init_C10_56() });
    &mut (*(cell as *const C10_56_SyncCell<InfantryTypeClass> as *mut C10_56_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MoebiusDos_57_SyncCell<T>(T);
impl<T> std::ops::Deref for MoebiusDos_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MoebiusDos_57_SyncCell<T> {}
unsafe impl<T> Send for MoebiusDos_57_SyncCell<T> {}

unsafe fn __static_init_MoebiusDos_57() -> MoebiusDos_57_SyncCell<[[i32; 3]; 34]> {
    MoebiusDos_57_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [0, 0, 0],
            [104, 16, 0],
            [120, 20, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [212, 8, 0],
            [220, 8, 0],
            [228, 12, 0],
            [228, 12, 0],
            [240, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [120, 31, 0],
            [151, 14, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static MoebiusDos_57: std::sync::OnceLock<MoebiusDos_57_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MoebiusDos_57_get() -> &'static [[i32; 3]; 34] {
    &MoebiusDos_57.get_or_init(|| unsafe { __static_init_MoebiusDos_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MoebiusDos_57_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = MoebiusDos_57.get_or_init(|| unsafe { __static_init_MoebiusDos_57() });
    &mut (*(cell as *const MoebiusDos_57_SyncCell<[[i32; 3]; 34]> as *mut MoebiusDos_57_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Moebius_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Moebius_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Moebius_58_SyncCell<T> {}
unsafe impl<T> Send for Moebius_58_SyncCell<T> {}

unsafe fn __static_init_Moebius_58() -> Moebius_58_SyncCell<InfantryTypeClass> {
    Moebius_58_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_MOEBIUS,
                227,
                c"MOEBIUS".as_ptr(),
                99_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                0,
                (&mut (*MoebiusDos_57_get_mut())[(0) as usize]
                    [(0) as usize] as *mut i32),
                0,
                0,
                50_u16,
                0,
                10,
                99,
                0,
                10,
                (((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_BAD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Moebius_58: std::sync::OnceLock<Moebius_58_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Moebius_58_get() -> &'static InfantryTypeClass {
    &Moebius_58.get_or_init(|| unsafe { __static_init_Moebius_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Moebius_58_get_mut() -> &'static mut InfantryTypeClass {
    let cell = Moebius_58.get_or_init(|| unsafe { __static_init_Moebius_58() });
    &mut (*(cell as *const Moebius_58_SyncCell<InfantryTypeClass> as *mut Moebius_58_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DelphiDos_59_SyncCell<T>(T);
impl<T> std::ops::Deref for DelphiDos_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DelphiDos_59_SyncCell<T> {}
unsafe impl<T> Send for DelphiDos_59_SyncCell<T> {}

unsafe fn __static_init_DelphiDos_59() -> DelphiDos_59_SyncCell<[[i32; 3]; 34]> {
    DelphiDos_59_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [205, 4, 4],
            [189, 10, 0],
            [199, 6, 0],
            [104, 3, 0],
            [107, 7, 0],
            [114, 2, 0],
            [116, 6, 0],
            [122, 2, 0],
            [124, 4, 0],
            [128, 4, 0],
            [133, 2, 0],
            [135, 4, 0],
            [139, 5, 0],
            [144, 3, 0],
            [329, 8, 0],
            [337, 8, 0],
            [337, 8, 0],
            [345, 12, 0],
            [357, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [199, 6, 0],
            [237, 40, 0],
            [277, 6, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static DelphiDos_59: std::sync::OnceLock<DelphiDos_59_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DelphiDos_59_get() -> &'static [[i32; 3]; 34] {
    &DelphiDos_59.get_or_init(|| unsafe { __static_init_DelphiDos_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DelphiDos_59_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = DelphiDos_59.get_or_init(|| unsafe { __static_init_DelphiDos_59() });
    &mut (*(cell as *const DelphiDos_59_SyncCell<[[i32; 3]; 34]> as *mut DelphiDos_59_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Delphi_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Delphi_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Delphi_60_SyncCell<T> {}
unsafe impl<T> Send for Delphi_60_SyncCell<T> {}

unsafe fn __static_init_Delphi_60() -> Delphi_60_SyncCell<InfantryTypeClass> {
    Delphi_60_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_DELPHI,
                655,
                c"DELPHI".as_ptr(),
                99_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                10,
                (&mut (*DelphiDos_59_get_mut())[(0) as usize]
                    [(0) as usize] as *mut i32),
                2,
                0,
                25_u16,
                0,
                10,
                99,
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
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_PISTOL,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Delphi_60: std::sync::OnceLock<Delphi_60_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Delphi_60_get() -> &'static InfantryTypeClass {
    &Delphi_60.get_or_init(|| unsafe { __static_init_Delphi_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Delphi_60_get_mut() -> &'static mut InfantryTypeClass {
    let cell = Delphi_60.get_or_init(|| unsafe { __static_init_Delphi_60() });
    &mut (*(cell as *const Delphi_60_SyncCell<InfantryTypeClass> as *mut Delphi_60_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrChanDos_61_SyncCell<T>(T);
impl<T> std::ops::Deref for DrChanDos_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrChanDos_61_SyncCell<T> {}
unsafe impl<T> Send for DrChanDos_61_SyncCell<T> {}

unsafe fn __static_init_DrChanDos_61() -> DrChanDos_61_SyncCell<[[i32; 3]; 34]> {
    DrChanDos_61_SyncCell(unsafe {
        [
            [0, 1, 1],
            [0, 1, 1],
            [0, 1, 1],
            [56, 6, 6],
            [205, 4, 4],
            [0, 1, 1],
            [8, 6, 6],
            [0, 1, 1],
            [0, 0, 0],
            [104, 16, 0],
            [120, 20, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [212, 8, 0],
            [220, 8, 0],
            [228, 12, 0],
            [228, 12, 0],
            [240, 18, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [0, 0, 0],
            [120, 31, 0],
            [151, 14, 0],
        ]

    })
}

/// The static, initialised exactly once.
pub static DrChanDos_61: std::sync::OnceLock<DrChanDos_61_SyncCell<[[i32; 3]; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrChanDos_61_get() -> &'static [[i32; 3]; 34] {
    &DrChanDos_61.get_or_init(|| unsafe { __static_init_DrChanDos_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrChanDos_61_get_mut() -> &'static mut [[i32; 3]; 34] {
    let cell = DrChanDos_61.get_or_init(|| unsafe { __static_init_DrChanDos_61() });
    &mut (*(cell as *const DrChanDos_61_SyncCell<[[i32; 3]; 34]> as *mut DrChanDos_61_SyncCell<[[i32; 3]; 34]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrChan_62_SyncCell<T>(T);
impl<T> std::ops::Deref for DrChan_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrChan_62_SyncCell<T> {}
unsafe impl<T> Send for DrChan_62_SyncCell<T> {}

unsafe fn __static_init_DrChan_62() -> DrChan_62_SyncCell<InfantryTypeClass> {
    DrChan_62_SyncCell(unsafe {
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_CHAN,
                672,
                c"CHAN".as_ptr(),
                99_u8,
                0_i32,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                10,
                (&mut (*DrChanDos_61_get_mut())[(0) as usize]
                    [(0) as usize] as *mut i32),
                2,
                0,
                25_u16,
                0,
                10,
                99,
                0,
                1,
                ((((((((((1) << (HousesType_HOUSE_MULTI1 as i32))
                    | ((1) << (HousesType_HOUSE_MULTI2 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI3 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI4 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI5 as i32)))
                    | ((1) << (HousesType_HOUSE_MULTI6 as i32)))
                    | ((1) << (HousesType_HOUSE_JP as i32)))
                    | ((1) << (HousesType_HOUSE_GOOD as i32)))
                    | ((1) << (HousesType_HOUSE_NEUTRAL as i32))),
                WeaponType_WEAPON_NONE,
                WeaponType_WEAPON_NONE,
                MPHType_MPH_SLOW_ISH,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static DrChan_62: std::sync::OnceLock<DrChan_62_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrChan_62_get() -> &'static InfantryTypeClass {
    &DrChan_62.get_or_init(|| unsafe { __static_init_DrChan_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrChan_62_get_mut() -> &'static mut InfantryTypeClass {
    let cell = DrChan_62.get_or_init(|| unsafe { __static_init_DrChan_62() });
    &mut (*(cell as *const DrChan_62_SyncCell<InfantryTypeClass> as *mut DrChan_62_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pointers_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Pointers_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pointers_22_SyncCell<T> {}
unsafe impl<T> Send for Pointers_22_SyncCell<T> {}

unsafe fn __static_init_Pointers_22() -> Pointers_22_SyncCell<[*const InfantryTypeClass; 20]> {
    Pointers_22_SyncCell(unsafe {
        [
            (&raw const (*E1_24_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*E2_26_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*E3_28_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*E4_30_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*E5_32_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*E7_34_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*Commando_36_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*C1_38_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*C2_40_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*C3_42_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*C4_44_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*C5_46_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*C6_48_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*C7_50_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*C8_52_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*C9_54_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*C10_56_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*Moebius_58_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*Delphi_60_get_mut())
                as *const InfantryTypeClass),
            (&raw const (*DrChan_62_get_mut())
                as *const InfantryTypeClass),
        ]

    })
}

/// The static, initialised exactly once.
pub static Pointers_22: std::sync::OnceLock<Pointers_22_SyncCell<[*const InfantryTypeClass; 20]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pointers_22_get() -> &'static [*const InfantryTypeClass; 20] {
    &Pointers_22.get_or_init(|| unsafe { __static_init_Pointers_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pointers_22_get_mut() -> &'static mut [*const InfantryTypeClass; 20] {
    let cell = Pointers_22.get_or_init(|| unsafe { __static_init_Pointers_22() });
    &mut (*(cell as *const Pointers_22_SyncCell<[*const InfantryTypeClass; 20]> as *mut Pointers_22_SyncCell<[*const InfantryTypeClass; 20]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_63_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_63_SyncCell<T> {}
unsafe impl<T> Send for _list_63_SyncCell<T> {}

unsafe fn __static_init__list_63() -> _list_63_SyncCell<[i16; 2]> {
    _list_63_SyncCell(unsafe {  [0_i16, 32767_i16]
    })
}

/// The static, initialised exactly once.
pub static _list_63: std::sync::OnceLock<_list_63_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_63_get() -> &'static [i16; 2] {
    &_list_63.get_or_init(|| unsafe { __static_init__list_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_63_get_mut() -> &'static mut [i16; 2] {
    let cell = _list_63.get_or_init(|| unsafe { __static_init__list_63() });
    &mut (*(cell as *const _list_63_SyncCell<[i16; 2]> as *mut _list_63_SyncCell<[i16; 2]>)).0
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl InfantryClass {
pub unsafe fn construct(this: *mut Self, mut type_: InfantryType, mut house: HousesType) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).House).write(house);
        let mut index: i32 = (*IdataCreateCalls_13_get_mut());
        if ((index) < (32)) {
            (*IdataCreateType_14_get_mut())
                [(index) as usize] = (type_ as i32);
            (*IdataCreateHouse_15_get_mut())
                [(index) as usize] = (house as i32);
        }
        (*IdataCreateCalls_13_get_mut()).postfix_inc();
    }
pub unsafe fn Unlimbo(this: *mut Self, mut pos: u32, mut dir: DirType) -> bool {
        let mut index: i32 = (*IdataUnlimboCalls_16_get_mut());
        if ((index) < (32)) {
            (*IdataUnlimboType_17_get_mut())
                [(index) as usize] = ((*this).Type as i32);
            (*IdataUnlimboCoord_18_get_mut())
                [(index) as usize] = (pos as u32);
            (*IdataUnlimboDir_19_get_mut())
                [(index) as usize] = (dir as i32);
        }
        (*IdataUnlimboCalls_16_get_mut()).postfix_inc();
        return (true);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Weapons_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Weapons_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Weapons_5_SyncCell<T> {}
unsafe impl<T> Send for Weapons_5_SyncCell<T> {}

unsafe fn __static_init_Weapons_5() -> Weapons_5_SyncCell<[WeaponTypeClass; 25]> {
    Weapons_5_SyncCell(unsafe {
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
pub static Weapons_5: std::sync::OnceLock<Weapons_5_SyncCell<[WeaponTypeClass; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Weapons_5_get() -> &'static [WeaponTypeClass; 25] {
    &Weapons_5.get_or_init(|| unsafe { __static_init_Weapons_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Weapons_5_get_mut() -> &'static mut [WeaponTypeClass; 25] {
    let cell = Weapons_5.get_or_init(|| unsafe { __static_init_Weapons_5() });
    &mut (*(cell as *const Weapons_5_SyncCell<[WeaponTypeClass; 25]> as *mut Weapons_5_SyncCell<[WeaponTypeClass; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_3_SyncCell<T> {}
unsafe impl<T> Send for Theaters_3_SyncCell<T> {}

unsafe fn __static_init_Theaters_3() -> Theaters_3_SyncCell<[TheaterDataType; 4]> {
    Theaters_3_SyncCell(unsafe {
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
pub static Theaters_3: std::sync::OnceLock<Theaters_3_SyncCell<[TheaterDataType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_3_get() -> &'static [TheaterDataType; 4] {
    &Theaters_3.get_or_init(|| unsafe { __static_init_Theaters_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_3_get_mut() -> &'static mut [TheaterDataType; 4] {
    let cell = Theaters_3.get_or_init(|| unsafe { __static_init_Theaters_3() });
    &mut (*(cell as *const Theaters_3_SyncCell<[TheaterDataType; 4]> as *mut Theaters_3_SyncCell<[TheaterDataType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_4_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_4_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_4_SyncCell<T> {}

unsafe fn __static_init_LastTheater_4() -> LastTheater_4_SyncCell<TheaterType> {
    LastTheater_4_SyncCell(unsafe {  TheaterType_THEATER_NONE
    })
}

/// The static, initialised exactly once.
pub static LastTheater_4: std::sync::OnceLock<LastTheater_4_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_4_get() -> &'static TheaterType {
    &LastTheater_4.get_or_init(|| unsafe { __static_init_LastTheater_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_4_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_4.get_or_init(|| unsafe { __static_init_LastTheater_4() });
    &mut (*(cell as *const LastTheater_4_SyncCell<TheaterType> as *mut LastTheater_4_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_8_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_8_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_8() -> Debug_Map_8_SyncCell<bool> {
    Debug_Map_8_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_8: std::sync::OnceLock<Debug_Map_8_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_8_get() -> &'static bool {
    &Debug_Map_8.get_or_init(|| unsafe { __static_init_Debug_Map_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_8_get_mut() -> &'static mut bool {
    let cell = Debug_Map_8.get_or_init(|| unsafe { __static_init_Debug_Map_8() });
    &mut (*(cell as *const Debug_Map_8_SyncCell<bool> as *mut Debug_Map_8_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_9_SyncCell<T> {}
unsafe impl<T> Send for Special_9_SyncCell<T> {}

unsafe fn __static_init_Special_9() -> Special_9_SyncCell<SpecialClass> {
    Special_9_SyncCell(unsafe {  <SpecialClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Special_9: std::sync::OnceLock<Special_9_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_9_get() -> &'static SpecialClass {
    &Special_9.get_or_init(|| unsafe { __static_init_Special_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_9_get_mut() -> &'static mut SpecialClass {
    let cell = Special_9.get_or_init(|| unsafe { __static_init_Special_9() });
    &mut (*(cell as *const Special_9_SyncCell<SpecialClass> as *mut Special_9_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_6_SyncCell<T> {}
unsafe impl<T> Send for Buildings_6_SyncCell<T> {}

unsafe fn __static_init_Buildings_6() -> Buildings_6_SyncCell<BuildingList> {
    Buildings_6_SyncCell(unsafe {  <BuildingList>::default()
    })
}

/// The static, initialised exactly once.
pub static Buildings_6: std::sync::OnceLock<Buildings_6_SyncCell<BuildingList>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_6_get() -> &'static BuildingList {
    &Buildings_6.get_or_init(|| unsafe { __static_init_Buildings_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_6_get_mut() -> &'static mut BuildingList {
    let cell = Buildings_6.get_or_init(|| unsafe { __static_init_Buildings_6() });
    &mut (*(cell as *const Buildings_6_SyncCell<BuildingList> as *mut Buildings_6_SyncCell<BuildingList>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataCreateCalls_13_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataCreateCalls_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataCreateCalls_13_SyncCell<T> {}
unsafe impl<T> Send for IdataCreateCalls_13_SyncCell<T> {}

unsafe fn __static_init_IdataCreateCalls_13() -> IdataCreateCalls_13_SyncCell<i32> {
    IdataCreateCalls_13_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static IdataCreateCalls_13: std::sync::OnceLock<IdataCreateCalls_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateCalls_13_get() -> &'static i32 {
    &IdataCreateCalls_13.get_or_init(|| unsafe { __static_init_IdataCreateCalls_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateCalls_13_get_mut() -> &'static mut i32 {
    let cell = IdataCreateCalls_13.get_or_init(|| unsafe { __static_init_IdataCreateCalls_13() });
    &mut (*(cell as *const IdataCreateCalls_13_SyncCell<i32> as *mut IdataCreateCalls_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataCreateType_14_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataCreateType_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataCreateType_14_SyncCell<T> {}
unsafe impl<T> Send for IdataCreateType_14_SyncCell<T> {}

unsafe fn __static_init_IdataCreateType_14() -> IdataCreateType_14_SyncCell<[i32; 32]> {
    IdataCreateType_14_SyncCell(unsafe {  [0_i32; 32]
    })
}

/// The static, initialised exactly once.
pub static IdataCreateType_14: std::sync::OnceLock<IdataCreateType_14_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateType_14_get() -> &'static [i32; 32] {
    &IdataCreateType_14.get_or_init(|| unsafe { __static_init_IdataCreateType_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateType_14_get_mut() -> &'static mut [i32; 32] {
    let cell = IdataCreateType_14.get_or_init(|| unsafe { __static_init_IdataCreateType_14() });
    &mut (*(cell as *const IdataCreateType_14_SyncCell<[i32; 32]> as *mut IdataCreateType_14_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataCreateHouse_15_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataCreateHouse_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataCreateHouse_15_SyncCell<T> {}
unsafe impl<T> Send for IdataCreateHouse_15_SyncCell<T> {}

unsafe fn __static_init_IdataCreateHouse_15() -> IdataCreateHouse_15_SyncCell<[i32; 32]> {
    IdataCreateHouse_15_SyncCell(unsafe {  [0_i32; 32]
    })
}

/// The static, initialised exactly once.
pub static IdataCreateHouse_15: std::sync::OnceLock<IdataCreateHouse_15_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateHouse_15_get() -> &'static [i32; 32] {
    &IdataCreateHouse_15.get_or_init(|| unsafe { __static_init_IdataCreateHouse_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateHouse_15_get_mut() -> &'static mut [i32; 32] {
    let cell = IdataCreateHouse_15.get_or_init(|| unsafe { __static_init_IdataCreateHouse_15() });
    &mut (*(cell as *const IdataCreateHouse_15_SyncCell<[i32; 32]> as *mut IdataCreateHouse_15_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataUnlimboCalls_16_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataUnlimboCalls_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataUnlimboCalls_16_SyncCell<T> {}
unsafe impl<T> Send for IdataUnlimboCalls_16_SyncCell<T> {}

unsafe fn __static_init_IdataUnlimboCalls_16() -> IdataUnlimboCalls_16_SyncCell<i32> {
    IdataUnlimboCalls_16_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static IdataUnlimboCalls_16: std::sync::OnceLock<IdataUnlimboCalls_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboCalls_16_get() -> &'static i32 {
    &IdataUnlimboCalls_16.get_or_init(|| unsafe { __static_init_IdataUnlimboCalls_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboCalls_16_get_mut() -> &'static mut i32 {
    let cell = IdataUnlimboCalls_16.get_or_init(|| unsafe { __static_init_IdataUnlimboCalls_16() });
    &mut (*(cell as *const IdataUnlimboCalls_16_SyncCell<i32> as *mut IdataUnlimboCalls_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataUnlimboType_17_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataUnlimboType_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataUnlimboType_17_SyncCell<T> {}
unsafe impl<T> Send for IdataUnlimboType_17_SyncCell<T> {}

unsafe fn __static_init_IdataUnlimboType_17() -> IdataUnlimboType_17_SyncCell<[i32; 32]> {
    IdataUnlimboType_17_SyncCell(unsafe {  [0_i32; 32]
    })
}

/// The static, initialised exactly once.
pub static IdataUnlimboType_17: std::sync::OnceLock<IdataUnlimboType_17_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboType_17_get() -> &'static [i32; 32] {
    &IdataUnlimboType_17.get_or_init(|| unsafe { __static_init_IdataUnlimboType_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboType_17_get_mut() -> &'static mut [i32; 32] {
    let cell = IdataUnlimboType_17.get_or_init(|| unsafe { __static_init_IdataUnlimboType_17() });
    &mut (*(cell as *const IdataUnlimboType_17_SyncCell<[i32; 32]> as *mut IdataUnlimboType_17_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataUnlimboCoord_18_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataUnlimboCoord_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataUnlimboCoord_18_SyncCell<T> {}
unsafe impl<T> Send for IdataUnlimboCoord_18_SyncCell<T> {}

unsafe fn __static_init_IdataUnlimboCoord_18() -> IdataUnlimboCoord_18_SyncCell<[u32; 32]> {
    IdataUnlimboCoord_18_SyncCell(unsafe {  [0_u32; 32]
    })
}

/// The static, initialised exactly once.
pub static IdataUnlimboCoord_18: std::sync::OnceLock<IdataUnlimboCoord_18_SyncCell<[u32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboCoord_18_get() -> &'static [u32; 32] {
    &IdataUnlimboCoord_18.get_or_init(|| unsafe { __static_init_IdataUnlimboCoord_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboCoord_18_get_mut() -> &'static mut [u32; 32] {
    let cell = IdataUnlimboCoord_18.get_or_init(|| unsafe { __static_init_IdataUnlimboCoord_18() });
    &mut (*(cell as *const IdataUnlimboCoord_18_SyncCell<[u32; 32]> as *mut IdataUnlimboCoord_18_SyncCell<[u32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataUnlimboDir_19_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataUnlimboDir_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataUnlimboDir_19_SyncCell<T> {}
unsafe impl<T> Send for IdataUnlimboDir_19_SyncCell<T> {}

unsafe fn __static_init_IdataUnlimboDir_19() -> IdataUnlimboDir_19_SyncCell<[i32; 32]> {
    IdataUnlimboDir_19_SyncCell(unsafe {  [0_i32; 32]
    })
}

/// The static, initialised exactly once.
pub static IdataUnlimboDir_19: std::sync::OnceLock<IdataUnlimboDir_19_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboDir_19_get() -> &'static [i32; 32] {
    &IdataUnlimboDir_19.get_or_init(|| unsafe { __static_init_IdataUnlimboDir_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboDir_19_get_mut() -> &'static mut [i32; 32] {
    let cell = IdataUnlimboDir_19.get_or_init(|| unsafe { __static_init_IdataUnlimboDir_19() });
    &mut (*(cell as *const IdataUnlimboDir_19_SyncCell<[i32; 32]> as *mut IdataUnlimboDir_19_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataCell_66_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataCell_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataCell_66_SyncCell<T> {}
unsafe impl<T> Send for IdataCell_66_SyncCell<T> {}

unsafe fn __static_init_IdataCell_66() -> IdataCell_66_SyncCell<CellClass> {
    IdataCell_66_SyncCell(unsafe {  <CellClass>::default()
    })
}

/// The static, initialised exactly once.
pub static IdataCell_66: std::sync::OnceLock<IdataCell_66_SyncCell<CellClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataCell_66_get() -> &'static CellClass {
    &IdataCell_66.get_or_init(|| unsafe { __static_init_IdataCell_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataCell_66_get_mut() -> &'static mut CellClass {
    let cell = IdataCell_66.get_or_init(|| unsafe { __static_init_IdataCell_66() });
    &mut (*(cell as *const IdataCell_66_SyncCell<CellClass> as *mut IdataCell_66_SyncCell<CellClass>)).0
}
impl MapClass {
    pub unsafe fn operator_index(this: *const Self, mut _a0: i16) -> *mut CellClass {
        return &mut (*IdataCell_66_get_mut());
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_7_SyncCell<T> {}
unsafe impl<T> Send for Map_7_SyncCell<T> {}

unsafe fn __static_init_Map_7() -> Map_7_SyncCell<MapClass> {
    Map_7_SyncCell(unsafe {  <MapClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Map_7: std::sync::OnceLock<Map_7_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_7_get() -> &'static MapClass {
    &Map_7.get_or_init(|| unsafe { __static_init_Map_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_7_get_mut() -> &'static mut MapClass {
    let cell = Map_7.get_or_init(|| unsafe { __static_init_Map_7() });
    &mut (*(cell as *const Map_7_SyncCell<MapClass> as *mut Map_7_SyncCell<MapClass>)).0
}

pub unsafe fn stricmp_64(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
    *MiniGunnerDos_23_get();
    *E1_24_get();
    *GrenadierDos_25_get();
    *E2_26_get();
    *BazookaDos_27_get();
    *E3_28_get();
    *FlamethrowerDos_29_get();
    *E4_30_get();
    *ChemwarriorDos_31_get();
    *E5_32_get();
    *EngineerDos_33_get();
    *E7_34_get();
    *CommandoDos_35_get();
    *Commando_36_get();
    *CivilianDos1_37_get();
    *C1_38_get();
    *CivilianDos2_39_get();
    *C2_40_get();
    *CivilianDos3_41_get();
    *C3_42_get();
    *CivilianDos4_43_get();
    *C4_44_get();
    *CivilianDos5_45_get();
    *C5_46_get();
    *CivilianDos6_47_get();
    *C6_48_get();
    *CivilianDos7_49_get();
    *C7_50_get();
    *CivilianDos8_51_get();
    *C8_52_get();
    *CivilianDos9_53_get();
    *C9_54_get();
    *NikoombaDos_55_get();
    *C10_56_get();
    *MoebiusDos_57_get();
    *Moebius_58_get();
    *DelphiDos_59_get();
    *Delphi_60_get();
    *DrChanDos_61_get();
    *DrChan_62_get();
    *Pointers_22_get();
    *Weapons_5_get();
    *Theaters_3_get();
    *LastTheater_4_get();
    *Debug_Map_8_get();
    *Special_9_get();
    *Buildings_6_get();
    *IdataCreateCalls_13_get();
    *IdataCreateType_14_get();
    *IdataCreateHouse_15_get();
    *IdataUnlimboCalls_16_get();
    *IdataUnlimboType_17_get();
    *IdataUnlimboCoord_18_get();
    *IdataUnlimboDir_19_get();
    *IdataCell_66_get();
    *Map_7_get();
}
