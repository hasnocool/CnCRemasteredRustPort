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
pub unsafe fn operator_inc_0(n: *mut InfantryType) -> InfantryType {
    (*n) = ((((*n) as i32) + (1)) as InfantryType);
    return (*n);
}
pub unsafe fn operator_post_inc_1(n: *mut InfantryType, mut _a1: i32) -> InfantryType {
    let mut old: InfantryType = (*n);
    (*n) = ((((*n) as i32) + (1)) as InfantryType);
    return old;
}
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
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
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
pub struct WeaponTypeClass {
    pub Attack: u8,
    pub ROF: u8,
    pub Range: i32,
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
pub struct InfantryClass {
    pub Type: InfantryType,
    pub House: HousesType,
}
impl InfantryClass {}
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
    pub unsafe fn Can_Build(
        this: *const Self,
        mut type_: InfantryType,
        mut actlike: StructType,
    ) -> bool {
        return false;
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
pub struct BuildingTypeClass {
    pub ToBuild: RTTIType,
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
    pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut any: bool) -> u32 {
        return coord;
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
    pub IsNamed: u32,
}
pub unsafe fn Get_Resolution_Factor_10() -> i32 {
    return 0;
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
pub struct CCFileClass {}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl DestructibleUnsafe for CCFileClass {
    unsafe fn destroy(this: *mut Self) {}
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
pub unsafe fn _makepath_11(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_12(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_12(___dest, ext, ___n)
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AbstractTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: i32, mut ini: *const libc::c_char) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(name);
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_21(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
    }
}
impl DefaultConstructibleUnsafe for AbstractTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = <AbstractTypeClass>::zero_init();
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
impl ObjectTypeClass {}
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
            (*this).Risk = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_5))
                [(primary) as usize]
                .Attack as i32)
                * (((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_5))
                    [(primary) as usize]
                    .Range)
                    >> (4)))
                / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_5))[(primary) as usize]
                    .ROF as i32));
        }
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
    }
}
impl TechnoTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct InfantryTypeClass {
    pub IsFemale: u32,
    pub IsCrawling: u32,
    pub IsCapture: u32,
    pub IsFraidyCat: u32,
    pub IsCivilian: u32,
    pub IsAvoidingTiberium: u32,
    pub Type: InfantryType,
    pub DoControls: [DoInfoStruct; 34],
    pub FireLaunch: libc::c_char,
    pub ProneLaunch: libc::c_char,
}
impl InfantryTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut type_: InfantryType,
        mut name: i32,
        mut ininame: *const libc::c_char,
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
        (&raw mut (*this).IsFemale).write(0_u32);
        (&raw mut (*this).IsCrawling).write(0_u32);
        (&raw mut (*this).IsCapture).write(0_u32);
        (&raw mut (*this).IsFraidyCat).write(0_u32);
        (&raw mut (*this).IsCivilian).write(0_u32);
        (&raw mut (*this).IsAvoidingTiberium).write(0_u32);
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).DoControls).write([<DoInfoStruct>::default(); 34]);
        (&raw mut (*this).FireLaunch).write((0 as libc::c_char));
        (&raw mut (*this).ProneLaunch).write((0 as libc::c_char));
        (*this).IsFemale = (is_female as u32);
        (*this).IsCrawling = (is_crawling as u32);
        (*this).IsCapture = (is_capture as u32);
        (*this).IsFraidyCat = (is_fraidycat as u32);
        (*this).IsCivilian = (is_civilian as u32);
        (*this).IsAvoidingTiberium = (false as u32);
        (*this).Type = type_;
        (*this).FireLaunch = (firelaunch as libc::c_char);
        (*this).ProneLaunch = (pronelaunch as libc::c_char);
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
        return &(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_22))[(type_) as usize]);
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe { <InfantryTypeClass>::zero_init() }
    }
}
pub static mut MiniGunnerDos_23: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut E1_24: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MiniGunnerDos_23))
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
    });
pub static mut GrenadierDos_25: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut E2_26: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GrenadierDos_25))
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
    });
pub static mut BazookaDos_27: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut E3_28: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BazookaDos_27))[(0) as usize]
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
    });
pub static mut FlamethrowerDos_29: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut E4_30: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FlamethrowerDos_29))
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
    });
pub static mut ChemwarriorDos_31: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut E5_32: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChemwarriorDos_31))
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
    });
pub static mut EngineerDos_33: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut E7_34: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut EngineerDos_33))[(0) as usize]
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
    });
pub static mut CommandoDos_35: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut Commando_36: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CommandoDos_35))[(0) as usize]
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
    });
pub static mut CivilianDos1_37: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut C1_38: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDos1_37))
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
    });
pub static mut CivilianDos2_39: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut C2_40: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDos2_39))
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
    });
pub static mut CivilianDos3_41: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut C3_42: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDos3_41))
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
    });
pub static mut CivilianDos4_43: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut C4_44: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDos4_43))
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
    });
pub static mut CivilianDos5_45: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut C5_46: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDos5_45))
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
    });
pub static mut CivilianDos6_47: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut C6_48: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDos6_47))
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
    });
pub static mut CivilianDos7_49: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut C7_50: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDos7_49))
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
    });
pub static mut CivilianDos8_51: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut C8_52: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDos8_51))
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
    });
pub static mut CivilianDos9_53: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut C9_54: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDos9_53))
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
    });
pub static mut NikoombaDos_55: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut C10_56: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut NikoombaDos_55))[(0) as usize]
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
    });
pub static mut MoebiusDos_57: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut Moebius_58: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MoebiusDos_57))[(0) as usize]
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
    });
pub static mut DelphiDos_59: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut Delphi_60: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DelphiDos_59))[(0) as usize]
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
    });
pub static mut DrChanDos_61: std::cell::LazyCell<[[i32; 3]; 34]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut DrChan_62: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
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
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DrChanDos_61))[(0) as usize]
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
    });
static mut Pointers_22: std::cell::LazyCell<[*const InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut E1_24))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut E2_26))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut E3_28))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut E4_30))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut E5_32))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut E7_34))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Commando_36))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut C1_38))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut C2_40))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut C3_42))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut C4_44))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut C5_46))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut C6_48))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut C7_50))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut C8_52))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut C9_54))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut C10_56))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Moebius_58))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Delphi_60))
                as *const InfantryTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut DrChan_62))
                as *const InfantryTypeClass),
        ]
    });
impl InfantryTypeClass {}
impl InfantryTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut InfantryClass = Box::leak(Box::new(<InfantryClass>::zero_init()));
            InfantryClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p
        });
    }
}
impl InfantryTypeClass {
    pub unsafe fn Create_And_Place(
        this: *const Self,
        mut cell: i16,
        mut house: HousesType,
    ) -> bool {
        let mut i: *mut InfantryClass = {
            let __p: *mut InfantryClass = Box::leak(Box::new(<InfantryClass>::zero_init()));
            InfantryClass::construct(__p, (*this).Type, house);
            __p
        };
        if !(i).is_null() {
            let mut coord: u32 = (unsafe {
                let _coord: u32 = (unsafe { Cell_Coord_2(cell) });
                CellClass::Closest_Free_Spot(
                    &raw const (*(unsafe {
                        MapClass::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_7)),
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
                    let __p = i;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
        }
        return (false);
    }
}
impl InfantryTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _list_63))[(0) as usize]
            as *const i16);
    }
}
static mut _list_63: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
impl InfantryTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> InfantryType {
        if !(name).is_null() {
            {
                let mut classid: InfantryType = InfantryType_INFANTRY_FIRST;
                'loop_: while ((classid as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_64(
                                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_22))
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
}
impl InfantryTypeClass {
    pub unsafe fn One_Time() {
        let mut index: InfantryType = (0 as libc::c_char);
        index = InfantryType_INFANTRY_FIRST;
        'loop_: while ((index as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
            'for_body: {
                let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                let mut uclass: *const InfantryTypeClass = std::ptr::null();
                object_unsafe!(file, CCFileClass);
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
                let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                if ((unsafe { Get_Resolution_Factor_10() }) != 0) {
                    (unsafe {
                        sprintf_65(
                            buffer.as_mut_ptr(),
                            c"%.4sICNH".as_ptr(),
                            Box::new([((*uclass).IniName.as_ptr()).into()]),
                        )
                    });
                } else {
                    (unsafe {
                        sprintf_65(
                            buffer.as_mut_ptr(),
                            c"%.4sICON".as_ptr(),
                            Box::new([((*uclass).IniName.as_ptr()).into()]),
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
}
impl InfantryTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        if ((unsafe { Get_Resolution_Factor_10() }) != 0) {
            if ((theater as i32)
                != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_4)) as i32))
            {
                let mut index: InfantryType = (0 as libc::c_char);
                let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                let mut cameo_ptr: *const ::libc::c_void = std::ptr::null();
                index = InfantryType_INFANTRY_FIRST;
                'loop_: while ((index as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                    'for_body: {
                        let mut uclass: *const InfantryTypeClass = std::ptr::null();
                        object_unsafe!(file, CCFileClass);
                        uclass = (unsafe { InfantryTypeClass::As_Reference(index) });
                        (*(&raw const (*uclass).CameoData).cast_mut()) = std::ptr::null();
                        (unsafe {
                            sprintf_65(
                                buffer.as_mut_ptr(),
                                c"%.4sICNH".as_ptr(),
                                Box::new([((*uclass).IniName.as_ptr()).into()]),
                            )
                        });
                        (unsafe {
                            _makepath_11(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (buffer.as_mut_ptr()).cast_const(),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_3))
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
}
impl InfantryTypeClass {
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_6)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        BuildingList::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_6,
                            )),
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
}
impl InfantryTypeClass {
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        if (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_8))
            || (!((*this).IsNominal != 0)))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_9)).IsNamed != 0))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_C10 as i32)))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_DELPHI as i32)))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_MOEBIUS as i32))
        {
            return (unsafe { TechnoTypeClass::Full_Name((this).cast_const()) });
        }
        return (35);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl InfantryClass {
    pub unsafe fn construct(this: *mut Self, mut type_: InfantryType, mut house: HousesType) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).House).write(house);
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataCreateCalls_13));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataCreateType_14))
                [(index) as usize] = (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataCreateHouse_15))
                [(index) as usize] = (house as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataCreateCalls_13)).postfix_inc();
    }
}
pub static mut Weapons_5: std::cell::LazyCell<[WeaponTypeClass; 25]> =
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
pub static mut Theaters_3: std::cell::LazyCell<[TheaterDataType; 4]> =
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
pub static mut LastTheater_4: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut Debug_Map_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Special_9: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { <SpecialClass>::default() });
pub static mut Buildings_6: std::cell::LazyCell<BuildingList> =
    std::cell::LazyCell::new(|| unsafe { <BuildingList>::default() });
pub static mut IdataCreateCalls_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut IdataCreateType_14: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut IdataCreateHouse_15: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut IdataUnlimboCalls_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut IdataUnlimboType_17: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut IdataUnlimboCoord_18: std::cell::LazyCell<[u32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32; 32] });
pub static mut IdataUnlimboDir_19: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut IdataCell_66: std::cell::LazyCell<CellClass> =
    std::cell::LazyCell::new(|| unsafe { <CellClass>::default() });
impl MapClass {
    pub unsafe fn operator_index(this: *const Self, mut _a0: i16) -> *mut CellClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataCell_66));
    }
}
pub static mut Map_7: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { <MapClass>::default() });
impl InfantryClass {}
impl InfantryClass {
    pub unsafe fn Unlimbo(this: *mut Self, mut pos: u32, mut dir: DirType) -> bool {
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataUnlimboCalls_16));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataUnlimboType_17))
                [(index) as usize] = ((*this).Type as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataUnlimboCoord_18))
                [(index) as usize] = (pos as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataUnlimboDir_19))
                [(index) as usize] = (dir as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataUnlimboCalls_16)).postfix_inc();
        return (true);
    }
}
pub unsafe fn stricmp_64(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_67((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_67((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_67((((*a) as u8) as i32)) })
        - (unsafe { tolower_67((((*b) as u8) as i32)) }));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const MiniGunnerDos_23);
    std::cell::LazyCell::force(&*&raw const E1_24);
    std::cell::LazyCell::force(&*&raw const GrenadierDos_25);
    std::cell::LazyCell::force(&*&raw const E2_26);
    std::cell::LazyCell::force(&*&raw const BazookaDos_27);
    std::cell::LazyCell::force(&*&raw const E3_28);
    std::cell::LazyCell::force(&*&raw const FlamethrowerDos_29);
    std::cell::LazyCell::force(&*&raw const E4_30);
    std::cell::LazyCell::force(&*&raw const ChemwarriorDos_31);
    std::cell::LazyCell::force(&*&raw const E5_32);
    std::cell::LazyCell::force(&*&raw const EngineerDos_33);
    std::cell::LazyCell::force(&*&raw const E7_34);
    std::cell::LazyCell::force(&*&raw const CommandoDos_35);
    std::cell::LazyCell::force(&*&raw const Commando_36);
    std::cell::LazyCell::force(&*&raw const CivilianDos1_37);
    std::cell::LazyCell::force(&*&raw const C1_38);
    std::cell::LazyCell::force(&*&raw const CivilianDos2_39);
    std::cell::LazyCell::force(&*&raw const C2_40);
    std::cell::LazyCell::force(&*&raw const CivilianDos3_41);
    std::cell::LazyCell::force(&*&raw const C3_42);
    std::cell::LazyCell::force(&*&raw const CivilianDos4_43);
    std::cell::LazyCell::force(&*&raw const C4_44);
    std::cell::LazyCell::force(&*&raw const CivilianDos5_45);
    std::cell::LazyCell::force(&*&raw const C5_46);
    std::cell::LazyCell::force(&*&raw const CivilianDos6_47);
    std::cell::LazyCell::force(&*&raw const C6_48);
    std::cell::LazyCell::force(&*&raw const CivilianDos7_49);
    std::cell::LazyCell::force(&*&raw const C7_50);
    std::cell::LazyCell::force(&*&raw const CivilianDos8_51);
    std::cell::LazyCell::force(&*&raw const C8_52);
    std::cell::LazyCell::force(&*&raw const CivilianDos9_53);
    std::cell::LazyCell::force(&*&raw const C9_54);
    std::cell::LazyCell::force(&*&raw const NikoombaDos_55);
    std::cell::LazyCell::force(&*&raw const C10_56);
    std::cell::LazyCell::force(&*&raw const MoebiusDos_57);
    std::cell::LazyCell::force(&*&raw const Moebius_58);
    std::cell::LazyCell::force(&*&raw const DelphiDos_59);
    std::cell::LazyCell::force(&*&raw const Delphi_60);
    std::cell::LazyCell::force(&*&raw const DrChanDos_61);
    std::cell::LazyCell::force(&*&raw const DrChan_62);
    std::cell::LazyCell::force(&*&raw const Pointers_22);
    std::cell::LazyCell::force(&*&raw const Weapons_5);
    std::cell::LazyCell::force(&*&raw const Theaters_3);
    std::cell::LazyCell::force(&*&raw const LastTheater_4);
    std::cell::LazyCell::force(&*&raw const Debug_Map_8);
    std::cell::LazyCell::force(&*&raw const Special_9);
    std::cell::LazyCell::force(&*&raw const Buildings_6);
    std::cell::LazyCell::force(&*&raw const IdataCreateCalls_13);
    std::cell::LazyCell::force(&*&raw const IdataCreateType_14);
    std::cell::LazyCell::force(&*&raw const IdataCreateHouse_15);
    std::cell::LazyCell::force(&*&raw const IdataUnlimboCalls_16);
    std::cell::LazyCell::force(&*&raw const IdataUnlimboType_17);
    std::cell::LazyCell::force(&*&raw const IdataUnlimboCoord_18);
    std::cell::LazyCell::force(&*&raw const IdataUnlimboDir_19);
    std::cell::LazyCell::force(&*&raw const IdataCell_66);
    std::cell::LazyCell::force(&*&raw const Map_7);
}
