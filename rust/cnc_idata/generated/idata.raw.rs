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
pub type RemapType = u8;
pub const RemapType_REMAP_NONE: RemapType = 0;
pub const RemapType_REMAP_NORMAL: RemapType = 1;
pub const RemapType_REMAP_ALTERNATE: RemapType = 2;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type MissionType = libc::c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_QMOVE: MissionType = 3;
pub const MissionType_MISSION_RETREAT: MissionType = 4;
pub const MissionType_MISSION_GUARD: MissionType = 5;
pub const MissionType_MISSION_STICKY: MissionType = 6;
pub const MissionType_MISSION_ENTER: MissionType = 7;
pub const MissionType_MISSION_CAPTURE: MissionType = 8;
pub const MissionType_MISSION_HARVEST: MissionType = 9;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 10;
pub const MissionType_MISSION_RETURN: MissionType = 11;
pub const MissionType_MISSION_STOP: MissionType = 12;
pub const MissionType_MISSION_AMBUSH: MissionType = 13;
pub const MissionType_MISSION_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_HARMLESS: MissionType = 22;
pub const MissionType_MISSION_COUNT: MissionType = 23;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub type DirType = u32;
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
pub const DirType_DIR_MAX: DirType = 255;
pub unsafe fn operator_add_0(mut f1: DirType, mut f2: DirType) -> DirType {
    return ((((f1 as i32) + (f2 as i32)) & (255)) as DirType);
}
pub unsafe fn operator_add_1(mut f1: DirType, mut f2: i32) -> DirType {
    return ((((f1 as i32) + (f2)) & (255)) as DirType);
}
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_FBALL_FADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 5;
pub const AnimType_ANIM_ART_EXP1: AnimType = 6;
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
pub type InfantryType = libc::c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_RENOVATOR: InfantryType = 4;
pub const InfantryType_INFANTRY_TANYA: InfantryType = 5;
pub const InfantryType_INFANTRY_SPY: InfantryType = 6;
pub const InfantryType_INFANTRY_THIEF: InfantryType = 7;
pub const InfantryType_INFANTRY_MEDIC: InfantryType = 8;
pub const InfantryType_INFANTRY_GENERAL: InfantryType = 9;
pub const InfantryType_INFANTRY_DOG: InfantryType = 10;
pub const InfantryType_INFANTRY_C1: InfantryType = 11;
pub const InfantryType_INFANTRY_C2: InfantryType = 12;
pub const InfantryType_INFANTRY_C3: InfantryType = 13;
pub const InfantryType_INFANTRY_C4: InfantryType = 14;
pub const InfantryType_INFANTRY_C5: InfantryType = 15;
pub const InfantryType_INFANTRY_C6: InfantryType = 16;
pub const InfantryType_INFANTRY_C7: InfantryType = 17;
pub const InfantryType_INFANTRY_C8: InfantryType = 18;
pub const InfantryType_INFANTRY_C9: InfantryType = 19;
pub const InfantryType_INFANTRY_C10: InfantryType = 20;
pub const InfantryType_INFANTRY_EINSTEIN: InfantryType = 21;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 22;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 23;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 24;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub unsafe fn operator_inc_2(n: *mut InfantryType) -> InfantryType {
    (*n) = ((((*n) as i32) + (1)) as InfantryType);
    return (*n);
}
pub unsafe fn operator_post_inc_3(n: *mut InfantryType, mut _a1: i32) -> InfantryType {
    let mut old: InfantryType = (*n);
    (*n) = ((((*n) as i32) + (1)) as InfantryType);
    return old;
}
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
pub const DoType_DO_GUN_DEATH: DoType = 11;
pub const DoType_DO_EXPLOSION_DEATH: DoType = 12;
pub const DoType_DO_EXPLOSION2_DEATH: DoType = 13;
pub const DoType_DO_GRENADE_DEATH: DoType = 14;
pub const DoType_DO_FIRE_DEATH: DoType = 15;
pub const DoType_DO_GESTURE1: DoType = 16;
pub const DoType_DO_SALUTE1: DoType = 17;
pub const DoType_DO_GESTURE2: DoType = 18;
pub const DoType_DO_SALUTE2: DoType = 19;
pub const DoType_DO_DOG_MAUL: DoType = 20;
pub const DoType_DO_COUNT: DoType = 21;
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
pub type PipEnum = u8;
pub const PipEnum_PIP_EMPTY: PipEnum = 0;
pub const PipEnum_PIP_FULL: PipEnum = 1;
pub const PipEnum_PIP_PRIMARY: PipEnum = 2;
pub const PipEnum_PIP_READY: PipEnum = 3;
pub const PipEnum_PIP_HOLDING: PipEnum = 4;
pub const PipEnum_PIP_ENGINEER: PipEnum = 5;
pub const PipEnum_PIP_CIVILIAN: PipEnum = 6;
pub const PipEnum_PIP_COMMANDO: PipEnum = 7;
pub const PipEnum_PIP_NUMBERS: PipEnum = 8;
pub const PipEnum_PIP_NUMBER1: PipEnum = 9;
pub const PipEnum_PIP_NUMBER2: PipEnum = 10;
pub const PipEnum_PIP_NUMBER3: PipEnum = 11;
pub const PipEnum_PIP_NUMBER4: PipEnum = 12;
pub const PipEnum_PIP_NUMBER5: PipEnum = 13;
pub const PipEnum_PIP_NUMBER6: PipEnum = 14;
pub const PipEnum_PIP_NUMBER7: PipEnum = 15;
pub const PipEnum_PIP_NUMBER8: PipEnum = 16;
pub const PipEnum_PIP_NUMBER9: PipEnum = 17;
pub const PipEnum_PIP_DECOY: PipEnum = 18;
pub const PipEnum_PIP_LETTERF: PipEnum = 19;
pub const PipEnum_PIP_MEDIC: PipEnum = 20;
pub const PipEnum_PIP_PRI: PipEnum = 21;
pub unsafe fn Cell_Coord_4(mut cell: i16) -> u32 {
    let mut x: u32 = ((cell as u32) & (127_u32));
    let mut y: u32 = (((cell as u32) >> (7)) & (127_u32));
    return (((((y) << (8)) | (128_u32)) << (16)) | (((x) << (8)) | (128_u32)));
}
pub unsafe fn _makepath_5(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_6(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_6(___dest, ext, ___n)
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
impl MFCD {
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
        return (coord);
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
)]
pub struct MapClass {
    pub Cells: [CellClass; 16384],
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Cells[(((cell as u16) as i32) % ((128) * (128))) as usize]);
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
pub struct RulesClassStub {
    pub IsNamed: bool,
}
pub type anon_18 = u32;
pub const anon_18_INFANTRY_HEAP_CAPACITY: anon_18 = 32;
pub const anon_18_INFANTRY_HEAP_SLOT: anon_18 = 1024;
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
pub union InfantryHeapStorage {
    pub Bytes: [u8; 32768],
    pub Alignment: *mut ::libc::c_void,
}
impl Default for InfantryHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass {
    Storage: InfantryHeapStorage,
    FreeFlag: [bool; 32],
    ActivePointers: [*mut InfantryTypeClass; 32],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut InfantryTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(<InfantryHeapStorage>::default());
        (&raw mut (*this).FreeFlag).write([false; 32]);
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 32]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_18_INFANTRY_HEAP_CAPACITY as i32)) {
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [libc::c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(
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
            strncpy_32(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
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
)]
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
    pub unsafe fn construct(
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
        (*this).DimensionData = std::ptr::null_mut();
    }
    pub unsafe fn Graphic_Name(this: *const Self) -> *const libc::c_char {
        if (((*this).GraphicName[(0) as usize] as i32) != (('\0' as libc::c_char) as i32)) {
            return ((*this).GraphicName).as_ptr();
        }
        return (unsafe { AbstractTypeClass::Name(this) });
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).ImageData;
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { <ObjectTypeClass>::zero_init() }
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
    pub unsafe fn construct(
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
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).CameoData;
    }
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return ((*this).MaxPassengers);
    }
}
impl TechnoTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, _a0: *mut CCINIClass) -> bool {
        return (true);
    }
}
impl TechnoTypeClass {
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return ((*this).FullName);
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
    Default,
)]
pub struct InfantryTypeClass {
    pub IsFemale: u32,
    pub IsCrawling: u32,
    pub IsCapture: u32,
    pub IsFraidyCat: u32,
    pub IsCivilian: u32,
    pub IsBomber: u32,
    pub IsDog: u32,
    pub IsRemapOverride: u32,
    pub Type: InfantryType,
    pub Pip: PipEnum,
    pub DoControls: *const DoInfoStruct,
    pub DoControlsVirtual: *const DoInfoStruct,
    pub FireLaunch: libc::c_char,
    pub ProneLaunch: libc::c_char,
    pub OverrideRemap: *const u8,
}
impl InfantryTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut type_: InfantryType,
        mut name: i32,
        mut ininame: *const libc::c_char,
        mut verticaloffset: i32,
        mut primaryoffset: i32,
        mut is_female: bool,
        mut is_crawling: bool,
        mut is_civilian: bool,
        mut is_remap_override: bool,
        mut is_nominal: bool,
        mut is_theater: bool,
        mut pip: PipEnum,
        mut control: *const DoInfoStruct,
        mut virtual_control: *const DoInfoStruct,
        mut firelaunch: i32,
        mut pronelaunch: i32,
        mut override_remap: *const u8,
        mut horizontaloffset: i32,
    ) {
        (&raw mut (*this).IsFemale).write((is_female as u32));
        (&raw mut (*this).IsCrawling).write((is_crawling as u32));
        (&raw mut (*this).IsCapture).write((false as u32));
        (&raw mut (*this).IsFraidyCat).write((false as u32));
        (&raw mut (*this).IsCivilian).write((is_civilian as u32));
        (&raw mut (*this).IsBomber).write((false as u32));
        (&raw mut (*this).IsDog).write((false as u32));
        (&raw mut (*this).IsRemapOverride).write((is_remap_override as u32));
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Pip).write(pip);
        (&raw mut (*this).DoControls).write(control);
        (&raw mut (*this).DoControlsVirtual).write(virtual_control);
        (&raw mut (*this).FireLaunch).write((firelaunch as libc::c_char));
        (&raw mut (*this).ProneLaunch).write((pronelaunch as libc::c_char));
        (&raw mut (*this).OverrideRemap).write(override_remap);
        (*this).IsCrushable = (true as u32);
        (*this).IsScanner = (true as u32);
        (*this).IsRepairable = (false as u32);
        (*this).IsCrew = (false as u32);
        (*this).Speed = SpeedType_SPEED_FOOT;
    }
    pub unsafe fn Init(mut _a0: TheaterType) {}
}
impl TFixedIHeapClass {
    pub unsafe fn Alloc(this: *mut Self) -> *mut InfantryTypeClass {
        if (((*this).ActiveCount) < (anon_18_INFANTRY_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_18_INFANTRY_HEAP_CAPACITY as i32)) {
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
                let mut pointer: *mut InfantryTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<InfantryTypeClass>() as i32)) as isize,
                    )) as *mut InfantryTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
}
impl TFixedIHeapClass {
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut InfantryTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<InfantryTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_18_INFANTRY_HEAP_CAPACITY as i32)) {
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
pub static mut DogDoControls_33: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 14_u8,
                Jump: 14_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 14_u8,
                Jump: 14_u8,
            },
            DoInfoStruct {
                Frame: 216,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 216,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 235,
                Count: 7_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 242,
                Count: 9_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 242,
                Count: 9_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 242,
                Count: 9_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 251,
                Count: 14_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 106,
                Count: 12_u8,
                Jump: 14_u8,
            },
        ]
    });
pub static mut E1DoControlsVirtual_34: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 1_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 6_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 382,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 398,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 398,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 406,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 418,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 436,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 460,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 484,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 508,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut E2DoControlsVirtual_35: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 1_u8,
                Jump: 12_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 20_u8,
                Jump: 20_u8,
            },
            DoInfoStruct {
                Frame: 224,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 240,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 8_u8,
                Jump: 12_u8,
            },
            DoInfoStruct {
                Frame: 384,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 400,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 510,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 526,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 526,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 534,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 546,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 564,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 588,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 612,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 636,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut E3DoControlsVirtual_36: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 1_u8,
                Jump: 10_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 10_u8,
                Jump: 10_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 398,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 414,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 414,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 422,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 434,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 452,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 476,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 500,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 524,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut E4DoControlsVirtual_37: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 1_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 16_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 208,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 240,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 16_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 384,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 400,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 510,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 526,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 526,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 534,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 546,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 564,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 588,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 612,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 636,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut E1DoControls_38: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 1_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 6_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((382) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((398) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((398) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((406) - (94)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((418) - (94)),
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((436) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((460) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((484) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((508) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut E2DoControls_39: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 1_u8,
                Jump: 12_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 20_u8,
                Jump: 20_u8,
            },
            DoInfoStruct {
                Frame: 224,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 240,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 8_u8,
                Jump: 12_u8,
            },
            DoInfoStruct {
                Frame: 384,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 400,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((510) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((526) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((526) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((534) - (94)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((546) - (94)),
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((564) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((588) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((612) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((636) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut E3DoControls_40: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 1_u8,
                Jump: 10_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 10_u8,
                Jump: 10_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((398) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((414) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((414) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((422) - (94)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((434) - (94)),
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((452) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((476) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((500) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((524) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut E4DoControls_41: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 1_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 16_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 208,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 240,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 16_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 384,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 400,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((510) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((526) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((526) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((534) - (94)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((546) - (94)),
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((564) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((588) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((612) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((636) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut E6DoControls_42: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 82,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 67,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 82,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 114,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 130,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 130,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 146,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 154,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 162,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 170,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 182,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 200,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 224,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 200,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 224,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut E7DoControls_43: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 7_u8,
                Jump: 7_u8,
            },
            DoInfoStruct {
                Frame: 113,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 161,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 7_u8,
                Jump: 7_u8,
            },
            DoInfoStruct {
                Frame: 232,
                Count: 17_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 249,
                Count: 13_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 262,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 270,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 278,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 286,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 298,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut SpyDoControls_44: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 14_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 270,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 296,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 304,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 312,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 324,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut E9DoControls_45: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 72,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 72,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 108,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 120,
                Count: 19_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 120,
                Count: 19_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 139,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 147,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 155,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 163,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 175,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut MedicDoControls_46: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 130,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 28_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 114,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 130,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 162,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 28_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 178,
                Count: 15_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 178,
                Count: 15_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 193,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 210,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 202,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 217,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 229,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut GeneralDoControls_47: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 88,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 136,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 152,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 184,
                Count: 26_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 184,
                Count: 26_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 210,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 226,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 218,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 234,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 246,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut CivilianDoControls_48: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: ((205) - (85)),
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: ((205) - (85)),
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: ((189) - (85)),
                Count: 10_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((199) - (85)),
                Count: 6_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 152,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 160,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 160,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 168,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 180,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut CivilianDoControlsVirtual_49: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 205,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 205,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 189,
                Count: 10_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 199,
                Count: 6_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 329,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 337,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 337,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 345,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 357,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut EinsteinDoControls_50: std::cell::LazyCell<[DoInfoStruct; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: ((205) - (92)),
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((212) - (92)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((220) - (92)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((228) - (92)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((228) - (92)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((240) - (92)),
                Count: 17_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    });
pub static mut Dog_51: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_DOG,
                416,
                c"DOG".as_ptr(),
                21,
                16,
                false,
                false,
                false,
                false,
                false,
                false,
                PipEnum_PIP_FULL,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut DogDoControls_33)).as_mut_ptr())
                    .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut DogDoControls_33)).as_mut_ptr())
                    .cast_const(),
                1,
                1,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut E1_52: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E1,
                72,
                c"E1".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_FULL,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E1DoControls_38)).as_mut_ptr())
                    .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E1DoControlsVirtual_34))
                    .as_mut_ptr())
                .cast_const(),
                2,
                2,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut E2_53: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E2,
                73,
                c"E2".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_FULL,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E2DoControls_39)).as_mut_ptr())
                    .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E2DoControlsVirtual_35))
                    .as_mut_ptr())
                .cast_const(),
                14,
                6,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut E3_54: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E3,
                74,
                c"E3".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_FULL,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E3DoControls_40)).as_mut_ptr())
                    .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E3DoControlsVirtual_36))
                    .as_mut_ptr())
                .cast_const(),
                3,
                3,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut E4_55: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E4,
                75,
                c"E4".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_FULL,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E4DoControls_41)).as_mut_ptr())
                    .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E4DoControlsVirtual_37))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut E6_56: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_RENOVATOR,
                288,
                c"E6".as_ptr(),
                53,
                16,
                false,
                false,
                false,
                false,
                false,
                false,
                PipEnum_PIP_ENGINEER,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E6DoControls_42)).as_mut_ptr())
                    .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E6DoControls_42)).as_mut_ptr())
                    .cast_const(),
                3,
                3,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut E8_57: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_SPY,
                289,
                c"SPY".as_ptr(),
                53,
                16,
                false,
                false,
                false,
                false,
                false,
                false,
                PipEnum_PIP_ENGINEER,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpyDoControls_44)).as_mut_ptr())
                    .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpyDoControls_44)).as_mut_ptr())
                    .cast_const(),
                3,
                3,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut E9_58: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_THIEF,
                363,
                c"THF".as_ptr(),
                53,
                16,
                false,
                false,
                false,
                false,
                false,
                false,
                PipEnum_PIP_ENGINEER,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E9DoControls_45)).as_mut_ptr())
                    .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E9DoControls_45)).as_mut_ptr())
                    .cast_const(),
                3,
                3,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut E7_59: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_TANYA,
                407,
                c"E7".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_COMMANDO,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E7DoControls_43)).as_mut_ptr())
                    .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut E7DoControls_43)).as_mut_ptr())
                    .cast_const(),
                2,
                2,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut Medic_60: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_MEDIC,
                404,
                c"MEDI".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_ENGINEER,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MedicDoControls_46)).as_mut_ptr())
                    .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MedicDoControls_46)).as_mut_ptr())
                    .cast_const(),
                25,
                25,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut General_61: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_GENERAL,
                406,
                c"GNRL".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_ENGINEER,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralDoControls_47))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralDoControls_47))
                    .as_mut_ptr())
                .cast_const(),
                2,
                2,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut C1_62: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C1,
                161,
                c"C1".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                false,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControls_48))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControlsVirtual_49))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut C2_63: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C2,
                162,
                c"C2".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControls_48))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControlsVirtual_49))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapCiv2_7)).as_ptr(),
                0,
            );
            __v
        }
    });
pub static mut C3_64: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C3,
                163,
                c"C3".as_ptr(),
                53,
                16,
                true,
                false,
                true,
                false,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControls_48))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControlsVirtual_49))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut C4_65: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C4,
                164,
                c"C4".as_ptr(),
                53,
                16,
                true,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControls_48))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControlsVirtual_49))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapCiv4_8)).as_ptr(),
                0,
            );
            __v
        }
    });
pub static mut C5_66: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C5,
                165,
                c"C5".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControls_48))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControlsVirtual_49))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapCiv5_9)).as_ptr(),
                0,
            );
            __v
        }
    });
pub static mut C6_67: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C6,
                166,
                c"C6".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControls_48))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControlsVirtual_49))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapCiv6_10)).as_ptr(),
                0,
            );
            __v
        }
    });
pub static mut C7_68: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C7,
                167,
                c"C7".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControls_48))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControlsVirtual_49))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapCiv7_11)).as_ptr(),
                0,
            );
            __v
        }
    });
pub static mut C8_69: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C8,
                168,
                c"C8".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControls_48))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControlsVirtual_49))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapCiv8_12)).as_ptr(),
                0,
            );
            __v
        }
    });
pub static mut C9_70: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C9,
                169,
                c"C9".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControls_48))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControlsVirtual_49))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapCiv9_13)).as_ptr(),
                0,
            );
            __v
        }
    });
pub static mut C10_71: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C10,
                300,
                c"C10".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_ENGINEER,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControls_48))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControlsVirtual_49))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapCiv10_14)).as_ptr(),
                0,
            );
            __v
        }
    });
pub static mut Einstein_72: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_EINSTEIN,
                170,
                c"EINSTEIN".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                false,
                true,
                false,
                PipEnum_PIP_ENGINEER,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut EinsteinDoControls_50))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut EinsteinDoControls_50))
                    .as_mut_ptr())
                .cast_const(),
                0,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut Delphi_73: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_DELPHI,
                308,
                c"DELPHI".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                false,
                true,
                false,
                PipEnum_PIP_ENGINEER,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControls_48))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CivilianDoControlsVirtual_49))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
pub static mut DrChan_74: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_CHAN,
                323,
                c"CHAN".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                false,
                true,
                false,
                PipEnum_PIP_ENGINEER,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut EinsteinDoControls_50))
                    .as_mut_ptr())
                .cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut EinsteinDoControls_50))
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    });
impl InfantryTypeClass {}
impl InfantryTypeClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_19)),
            )
        }) as *mut ::libc::c_void);
    }
}
impl InfantryTypeClass {
    pub unsafe fn operator_delete(mut pointer: *mut ::libc::c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_19)),
                (pointer as *mut InfantryTypeClass),
            )
        });
    }
}
impl InfantryTypeClass {
    pub unsafe fn Init_Heap() {
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut E1_52)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut E2_53)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut E3_54)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut E4_55)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut E6_56)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut E7_59)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut E8_57)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut E9_58)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Medic_60)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut General_61)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Dog_51)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut C1_62)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut C2_63)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut C3_64)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut C4_65)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut C5_66)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut C6_67)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut C7_68)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut C8_69)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut C9_70)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut C10_71)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Einstein_72)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Delphi_73)),
        )) as *mut InfantryTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DrChan_74)),
        )) as *mut InfantryTypeClass);
    }
}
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
        if !((i).is_null()) {
            let mut coord: u32 = (unsafe {
                let _coord: u32 = (unsafe { Cell_Coord_4(cell) });
                CellClass::Closest_Free_Spot(
                    &raw const (*(unsafe {
                        MapClass::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)),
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
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _list_75))[(0) as usize]
            as *const i16);
    }
}
static mut _list_75: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
impl InfantryTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> InfantryType {
        if !((name).is_null()) {
            {
                let mut classid: InfantryType = InfantryType_INFANTRY_FIRST;
                'loop_: while ((classid as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_76(
                                ((*(unsafe { InfantryTypeClass::As_Reference(classid) }))
                                    .IniName
                                    .as_mut_ptr())
                                .cast_const(),
                                name,
                            )
                        }) == (0))
                        {
                            return (classid);
                        }
                    }
                    (unsafe {
                        let _n: *mut InfantryType = &mut classid;
                        operator_post_inc_3(_n, 0)
                    });
                }
            }
        }
        return (InfantryType_INFANTRY_NONE);
    }
}
impl InfantryTypeClass {
    pub unsafe fn One_Time() {
        {
            let mut index: InfantryType = InfantryType_INFANTRY_FIRST;
            'loop_: while ((index as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                    let mut uclass: *const InfantryTypeClass = std::ptr::null();
                    object_unsafe!(file, CCFileClass);
                    uclass = (unsafe { InfantryTypeClass::As_Reference(index) }).cast_const();
                    (unsafe {
                        _makepath_5(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (unsafe { ObjectTypeClass::Graphic_Name(&raw const (*uclass)) }),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*(&raw const (*uclass).ImageData).cast_mut()) =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                    (unsafe {
                        sprintf_77(
                            buffer.as_mut_ptr(),
                            c"%.4sICON".as_ptr(),
                            Box::new([(unsafe {
                                ObjectTypeClass::Graphic_Name(&raw const (*uclass))
                            })
                            .into()]),
                        )
                    });
                    (unsafe {
                        _makepath_5(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*(&raw const (*uclass).CameoData).cast_mut()) =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                }
                (unsafe {
                    let _n: *mut InfantryType = &mut index;
                    operator_post_inc_3(_n, 0)
                });
            }
        }
    }
}
impl InfantryTypeClass {
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        if (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_16))
            || (!((*this).IsNominal != 0)))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_17)).IsNamed))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_C10 as i32)))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_DELPHI as i32)))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_EINSTEIN as i32))
        {
            return (unsafe { TechnoTypeClass::Full_Name((this).cast_const()) });
        }
        return (21);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *mut InfantryTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_19)),
                (type_ as i32),
            )
        }));
    }
}
impl InfantryTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe { TechnoTypeClass::Read_INI(this, ini) }) {
            (*this).IsFraidyCat = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsFraidyCat != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"Fraidycat".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsCapture = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsCapture != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"Infiltrate".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsBomber = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsBomber != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"C4".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsDog = ((unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsDog != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"IsCanine".as_ptr(), _defvalue)
            }) as u32);
            if ((*this).IsBomber != 0) {
                (*this).IsCapture = (true as u32);
            }
            if ((*this).IsDog != 0) {
                (*this).IsLeader = (false as u32);
            }
            return (true);
        }
        return (false);
    }
}
impl InfantryTypeClass {
    pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = 14;
        (*height) = 20;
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
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataCreateCalls_20));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataCreateType_21))
                [(index) as usize] = (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataCreateHouse_22))
                [(index) as usize] = (house as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataCreateCalls_20)).postfix_inc();
    }
}
pub static mut InfantryTypes_19: std::cell::LazyCell<TFixedIHeapClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass = <TFixedIHeapClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut RemapCiv2_7: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut RemapCiv4_8: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut RemapCiv5_9: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut RemapCiv6_10: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut RemapCiv7_11: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut RemapCiv8_12: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut RemapCiv9_13: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut RemapCiv10_14: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut Map_15: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { <MapClass>::default() });
pub static mut Debug_Map_16: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Rule_17: std::cell::LazyCell<RulesClassStub> =
    std::cell::LazyCell::new(|| unsafe { RulesClassStub { IsNamed: false } });
pub static mut IdataCreateCalls_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut IdataCreateType_21: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut IdataCreateHouse_22: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut IdataUnlimboCalls_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut IdataUnlimboType_24: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut IdataUnlimboCoord_25: std::cell::LazyCell<[u32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32; 32] });
pub static mut IdataUnlimboDir_26: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut IdataDeleteCalls_27: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut IdataIniCalls_28: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut IdataIniSection_29: std::cell::LazyCell<[[libc::c_char; 32]; 8]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 32]; 8] });
pub static mut IdataIniEntry_30: std::cell::LazyCell<[[libc::c_char; 32]; 8]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 32]; 8] });
pub static mut IdataIniDefault_31: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 8] });
impl InfantryClass {}
impl InfantryClass {
    pub unsafe fn Unlimbo(this: *mut Self, mut pos: u32, mut dir: DirType) -> bool {
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataUnlimboCalls_23));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataUnlimboType_24))
                [(index) as usize] = ((*this).Type as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataUnlimboCoord_25))
                [(index) as usize] = (pos as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataUnlimboDir_26))
                [(index) as usize] = (dir as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataUnlimboCalls_23)).postfix_inc();
        return (true);
    }
}
impl CCINIClass {
    pub unsafe fn Get_Bool(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: bool,
    ) -> bool {
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataIniCalls_28));
        if ((index) < (8)) {
            (unsafe {
                strncpy_32(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataIniSection_29))
                        [(index) as usize]
                        .as_mut_ptr(),
                    if !(section).is_null() {
                        section
                    } else {
                        c"".as_ptr()
                    },
                    31_usize,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataIniSection_29))
                [(index) as usize][(31) as usize] = ('\0' as libc::c_char);
            (unsafe {
                strncpy_32(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataIniEntry_30))
                        [(index) as usize]
                        .as_mut_ptr(),
                    if !(entry).is_null() {
                        entry
                    } else {
                        c"".as_ptr()
                    },
                    31_usize,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataIniEntry_30))[(index) as usize]
                [(31) as usize] = ('\0' as libc::c_char);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataIniDefault_31))
                [(index) as usize] = if defvalue { 1 } else { 0 };
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IdataIniCalls_28)).postfix_inc();
        return (defvalue);
    }
}
pub unsafe fn stricmp_76(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_78((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_78((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_78((((*a) as u8) as i32)) })
        - (unsafe { tolower_78((((*b) as u8) as i32)) }));
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct Rect;
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct WeaponTypeClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const DogDoControls_33);
    std::cell::LazyCell::force(&*&raw const E1DoControlsVirtual_34);
    std::cell::LazyCell::force(&*&raw const E2DoControlsVirtual_35);
    std::cell::LazyCell::force(&*&raw const E3DoControlsVirtual_36);
    std::cell::LazyCell::force(&*&raw const E4DoControlsVirtual_37);
    std::cell::LazyCell::force(&*&raw const E1DoControls_38);
    std::cell::LazyCell::force(&*&raw const E2DoControls_39);
    std::cell::LazyCell::force(&*&raw const E3DoControls_40);
    std::cell::LazyCell::force(&*&raw const E4DoControls_41);
    std::cell::LazyCell::force(&*&raw const E6DoControls_42);
    std::cell::LazyCell::force(&*&raw const E7DoControls_43);
    std::cell::LazyCell::force(&*&raw const SpyDoControls_44);
    std::cell::LazyCell::force(&*&raw const E9DoControls_45);
    std::cell::LazyCell::force(&*&raw const MedicDoControls_46);
    std::cell::LazyCell::force(&*&raw const GeneralDoControls_47);
    std::cell::LazyCell::force(&*&raw const CivilianDoControls_48);
    std::cell::LazyCell::force(&*&raw const CivilianDoControlsVirtual_49);
    std::cell::LazyCell::force(&*&raw const EinsteinDoControls_50);
    std::cell::LazyCell::force(&*&raw const Dog_51);
    std::cell::LazyCell::force(&*&raw const E1_52);
    std::cell::LazyCell::force(&*&raw const E2_53);
    std::cell::LazyCell::force(&*&raw const E3_54);
    std::cell::LazyCell::force(&*&raw const E4_55);
    std::cell::LazyCell::force(&*&raw const E6_56);
    std::cell::LazyCell::force(&*&raw const E8_57);
    std::cell::LazyCell::force(&*&raw const E9_58);
    std::cell::LazyCell::force(&*&raw const E7_59);
    std::cell::LazyCell::force(&*&raw const Medic_60);
    std::cell::LazyCell::force(&*&raw const General_61);
    std::cell::LazyCell::force(&*&raw const C1_62);
    std::cell::LazyCell::force(&*&raw const C2_63);
    std::cell::LazyCell::force(&*&raw const C3_64);
    std::cell::LazyCell::force(&*&raw const C4_65);
    std::cell::LazyCell::force(&*&raw const C5_66);
    std::cell::LazyCell::force(&*&raw const C6_67);
    std::cell::LazyCell::force(&*&raw const C7_68);
    std::cell::LazyCell::force(&*&raw const C8_69);
    std::cell::LazyCell::force(&*&raw const C9_70);
    std::cell::LazyCell::force(&*&raw const C10_71);
    std::cell::LazyCell::force(&*&raw const Einstein_72);
    std::cell::LazyCell::force(&*&raw const Delphi_73);
    std::cell::LazyCell::force(&*&raw const DrChan_74);
    std::cell::LazyCell::force(&*&raw const InfantryTypes_19);
    std::cell::LazyCell::force(&*&raw const RemapCiv2_7);
    std::cell::LazyCell::force(&*&raw const RemapCiv4_8);
    std::cell::LazyCell::force(&*&raw const RemapCiv5_9);
    std::cell::LazyCell::force(&*&raw const RemapCiv6_10);
    std::cell::LazyCell::force(&*&raw const RemapCiv7_11);
    std::cell::LazyCell::force(&*&raw const RemapCiv8_12);
    std::cell::LazyCell::force(&*&raw const RemapCiv9_13);
    std::cell::LazyCell::force(&*&raw const RemapCiv10_14);
    std::cell::LazyCell::force(&*&raw const Map_15);
    std::cell::LazyCell::force(&*&raw const Debug_Map_16);
    std::cell::LazyCell::force(&*&raw const Rule_17);
    std::cell::LazyCell::force(&*&raw const IdataCreateCalls_20);
    std::cell::LazyCell::force(&*&raw const IdataCreateType_21);
    std::cell::LazyCell::force(&*&raw const IdataCreateHouse_22);
    std::cell::LazyCell::force(&*&raw const IdataUnlimboCalls_23);
    std::cell::LazyCell::force(&*&raw const IdataUnlimboType_24);
    std::cell::LazyCell::force(&*&raw const IdataUnlimboCoord_25);
    std::cell::LazyCell::force(&*&raw const IdataUnlimboDir_26);
    std::cell::LazyCell::force(&*&raw const IdataDeleteCalls_27);
    std::cell::LazyCell::force(&*&raw const IdataIniCalls_28);
    std::cell::LazyCell::force(&*&raw const IdataIniSection_29);
    std::cell::LazyCell::force(&*&raw const IdataIniEntry_30);
    std::cell::LazyCell::force(&*&raw const IdataIniDefault_31);
}
