extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub const HousesType_HOUSE_COUNT: HousesType = 16;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type PlayerColorType = libc::c_char;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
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
pub const StructType_STRUCT_COUNT: StructType = 30;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type NeedType = u8;
pub const NeedType_NEED_NONE: NeedType = 0;
pub const NeedType_NEED_THEME: NeedType = 1;
pub const NeedType_NEED_MOVIE: NeedType = 2;
pub const NeedType_NEED_SOUND: NeedType = 3;
pub const NeedType_NEED_SPEECH: NeedType = 4;
pub const NeedType_NEED_INFANTRY: NeedType = 5;
pub const NeedType_NEED_UNIT: NeedType = 6;
pub const NeedType_NEED_AIRCRAFT: NeedType = 7;
pub const NeedType_NEED_STRUCTURE: NeedType = 8;
pub const NeedType_NEED_WAYPOINT: NeedType = 9;
pub const NeedType_NEED_NUMBER: NeedType = 10;
pub const NeedType_NEED_TRIGGER: NeedType = 11;
pub const NeedType_NEED_TEAM: NeedType = 12;
pub const NeedType_NEED_HOUSE: NeedType = 13;
pub const NeedType_NEED_TIME: NeedType = 14;
pub const NeedType_NEED_QUARRY: NeedType = 15;
pub const NeedType_NEED_FORMATION: NeedType = 16;
pub const NeedType_NEED_BOOL: NeedType = 17;
pub const NeedType_NEED_SPECIAL: NeedType = 18;
pub const NeedType_NEED_MISSION: NeedType = 19;
pub const NeedType_NEED_HEX_NUMBER: NeedType = 20;
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_TEN: GameType = 5;
pub const GameType_GAME_MPATH: GameType = 6;
pub const GameType_GAME_SKIRMISH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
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
pub struct FrameTimerClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(i32, construct_1, value)]
pub struct CDTimerClass_FrameTimerClass_ {
    pub Value_: i32,
    pub Active_: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Value_).write(value);
        (&raw mut (*this).Active_).write(((value) != (0)));
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    pub Items: [*mut TriggerClass; 64],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_TriggerClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).Count_).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_TriggerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                    <DynamicVectorClass_TriggerClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_BuildingClass_ptr_ {
    pub Items: [*mut BuildingClass; 64],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_BuildingClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).Count_).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_BuildingClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_BuildingClass_ptr_ =
                    <DynamicVectorClass_BuildingClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_UnitClass_ptr_ {
    pub Items: [*mut UnitClass; 64],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_UnitClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).Count_).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_UnitClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_UnitClass_ptr_ =
                    <DynamicVectorClass_UnitClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_InfantryClass_ptr_ {
    pub Items: [*mut InfantryClass; 64],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_InfantryClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).Count_).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_InfantryClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_InfantryClass_ptr_ =
                    <DynamicVectorClass_InfantryClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_AircraftClass_ptr_ {
    pub Items: [*mut AircraftClass; 64],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_AircraftClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).Count_).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_AircraftClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_AircraftClass_ptr_ =
                    <DynamicVectorClass_AircraftClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub Name: [libc::c_char; 32],
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 32]);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypeClass {
    pub Name: [libc::c_char; 32],
}
impl DefaultConstructibleUnsafe for TriggerTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 32]);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = <TriggerTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeListClass {
    pub Items: [*mut TeamTypeClass; 16],
    pub Count_: i32,
}
impl TeamTypeListClass {
    pub unsafe fn Logical_ID(this: *const Self, mut ptr: *mut TeamTypeClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (ptr)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut id: i32) -> *mut TeamTypeClass {
        if ((id) < (0)) || ((id) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(id) as usize];
    }
}
impl DefaultConstructibleUnsafe for TeamTypeListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).Count_).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TeamTypeListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeListClass = <TeamTypeListClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypeListClass {
    pub Items: [*mut TriggerTypeClass; 16],
    pub Count_: i32,
}
impl TriggerTypeListClass {
    pub unsafe fn Logical_ID(this: *const Self, mut ptr: *mut TriggerTypeClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (ptr)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut id: i32) -> *mut TriggerTypeClass {
        if ((id) < (0)) || ((id) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(id) as usize];
    }
}
impl DefaultConstructibleUnsafe for TriggerTypeListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).Count_).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TriggerTypeListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeListClass = <TriggerTypeListClass>::zero_init();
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
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
    Default,
)]
pub struct CCPtr_TeamTypeClass_ {
    pub Ptr_: *mut TeamTypeClass,
}
impl CCPtr_TeamTypeClass_ {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
pub struct CCPtr_TriggerTypeClass_ {
    pub Ptr_: *mut TriggerTypeClass,
}
impl CCPtr_TriggerTypeClass_ {}
impl DefaultConstructibleUnsafe for CCPtr_TriggerTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Ptr_).write(std::ptr::null_mut());
    }
}
impl Default for CCPtr_TriggerTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_TriggerTypeClass_ = <CCPtr_TriggerTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl CCPtr_TeamTypeClass_ {
    pub unsafe fn Set_Raw(this: *mut Self, mut id: i32) {
        (*this).Ptr_ = (unsafe {
            TeamTypeListClass::Raw_Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_0)),
                id,
            )
        });
    }
}
impl CCPtr_TriggerTypeClass_ {
    pub unsafe fn Set_Raw(this: *mut Self, mut id: i32) {
        (*this).Ptr_ = (unsafe {
            TriggerTypeListClass::Raw_Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_1)),
                id,
            )
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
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
pub struct SuperWeaponClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub PreferredTarget: i32,
    pub IsBaseBuilding: bool,
    pub IsHuman: bool,
    pub IsVisionary: bool,
    pub State: i32,
    pub IsAlerted: bool,
    pub SuperWeapon: [SuperWeaponClass; 8],
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).PreferredTarget).write(0);
        (&raw mut (*this).IsBaseBuilding).write(false);
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).IsVisionary).write(false);
        (&raw mut (*this).State).write(0);
        (&raw mut (*this).IsAlerted).write(false);
        (&raw mut (*this).SuperWeapon).write([<SuperWeaponClass>::default(); 8]);
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TriggerClass {
    pub Class: CCPtr_TriggerTypeClass_,
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Class);
    }
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = <TriggerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoClass {
    pub Strength: i32,
    pub Trigger: *mut TriggerClass,
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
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
pub struct BuildingClass {
    pub Type: StructType,
}
impl BuildingClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: StructType) -> bool {
        return (((*this).Type as i32) == (type_ as i32));
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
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
pub struct UnitClass {}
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
pub struct InfantryClass {}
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
pub struct AircraftClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub Zones: [i32; 2],
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Zones).write([0_i32; 2]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (2)) {
                'for_body: {
                    (*this).Zones[(i) as usize] = 0;
                }
                i.postfix_inc();
            }
        }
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
pub struct SidebarColumnStub {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub Cells: [CellClass; 16384],
    pub Column: [SidebarColumnStub; 2],
}
impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut (*this).Cells[(cell) as usize];
    }
    pub unsafe fn operator_index_3(this: *const Self, mut cell: i32) -> *const CellClass {
        return &(*this).Cells[(cell) as usize];
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Column).write([<SidebarColumnStub>::default(); 2]);
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Waypoint: [i16; 100],
    pub MissionTimer: CDTimerClass_FrameTimerClass_,
    pub GlobalFlags: [bool; 30],
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Waypoint).write([0_i16; 100]);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).MissionTimer, 0);
        (&raw mut (*this).GlobalFlags).write([false; 30]);
        {
            let mut __tmp_0 = { ((*this).Waypoint.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i16; 100]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RuleClass {
    pub MessageDelay: i32,
    pub GapShroudRadius: i32,
}
impl DefaultConstructibleUnsafe for RuleClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MessageDelay).write(0);
        (&raw mut (*this).GapShroudRadius).write(0);
    }
}
impl Default for RuleClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RuleClass = <RuleClass>::zero_init();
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
pub struct MessageListClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Messages: MessageListClass,
    pub Type: GameType,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Messages).write(<MessageListClass>::default());
        (&raw mut (*this).Type).write(GameType_GAME_NORMAL);
    }
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = <SessionClass>::zero_init();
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
pub struct ThemeClass {}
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
pub struct PaletteClass {}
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
pub struct GraphicBufferClass {}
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
pub struct AnimClass {
    pub Type: i32,
    pub Coord: i64,
}
impl AnimClass {
    pub unsafe fn construct(this: *mut Self, mut type_: i32, mut coord: i64) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Coord).write(coord);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .AnimCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastAnimType = type_;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastAnimCoord = (coord as i64);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub IsActive: bool,
    pub Strength: i32,
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsActive).write(true);
        (&raw mut (*this).Strength).write(0);
    }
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
pub struct RemapControlType {
    pub Shadow: i32,
}
impl DefaultConstructibleUnsafe for RemapControlType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Shadow).write(0);
    }
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = <RemapControlType>::zero_init();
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
pub struct GadgetClass {}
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
pub struct GraphicBufferPage {}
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
pub struct TactionStubRecord {
    pub CreateTeamCalls: i32,
    pub DestroyTeamCalls: i32,
    pub BeginProductionCalls: i32,
    pub DoAllHuntCalls: i32,
    pub FlagWinCalls: i32,
    pub FlagLoseCalls: i32,
    pub SetGlobalCalls: i32,
    pub LastGlobalIndex: i32,
    pub LastGlobalValue: i32,
    pub EncroachCalls: i32,
    pub SightCalls: i32,
    pub LastSightRadius: i32,
    pub MapCellCalls: i32,
    pub RedrawTabCalls: i32,
    pub MapFlagRedrawCalls: i32,
    pub DestroyBridgeCalls: i32,
    pub LastBridgeCell: i32,
    pub MapAddCalls: i32,
    pub ColumnRedrawCalls: i32,
    pub MissionStartCalls: i32,
    pub MissionStopCalls: i32,
    pub PlayMovieCalls: i32,
    pub LastMovie: i32,
    pub SoundCalls: i32,
    pub LastSound: i32,
    pub QueueSongCalls: i32,
    pub LastSong: i32,
    pub SpeakCalls: i32,
    pub LastSpeech: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub SeenClearCalls: i32,
    pub PaletteSetCalls: i32,
    pub AddMessageCalls: i32,
    pub LastMessageId: i32,
    pub LastMessageColor: i32,
    pub LastMessageDelay: i32,
    pub SidebarGlyphxCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub AssignMissionCalls: i32,
    pub AnimCalls: i32,
    pub LastAnimType: i32,
    pub LastAnimCoord: i64,
    pub SpringCalls: i32,
    pub DetachAllCalls: i32,
    pub DoReinforcementsCalls: i32,
    pub DoReinforcementsResult: i32,
    pub SuperEnableCalls: i32,
    pub SuperEnableOneTime: i32,
    pub FillRectCalls: i32,
    pub LastFillColor: i32,
    pub ClipTextCalls: i32,
    pub LastClipText: [libc::c_char; 64],
    pub SchemeShadow: i32,
    pub IsTargetTeamResult: i32,
    pub IsTargetTriggerResult: i32,
}
impl Default for TactionStubRecord {
    fn default() -> Self {
        unsafe {
            TactionStubRecord {
                CreateTeamCalls: 0_i32,
                DestroyTeamCalls: 0_i32,
                BeginProductionCalls: 0_i32,
                DoAllHuntCalls: 0_i32,
                FlagWinCalls: 0_i32,
                FlagLoseCalls: 0_i32,
                SetGlobalCalls: 0_i32,
                LastGlobalIndex: 0_i32,
                LastGlobalValue: 0_i32,
                EncroachCalls: 0_i32,
                SightCalls: 0_i32,
                LastSightRadius: 0_i32,
                MapCellCalls: 0_i32,
                RedrawTabCalls: 0_i32,
                MapFlagRedrawCalls: 0_i32,
                DestroyBridgeCalls: 0_i32,
                LastBridgeCell: 0_i32,
                MapAddCalls: 0_i32,
                ColumnRedrawCalls: 0_i32,
                MissionStartCalls: 0_i32,
                MissionStopCalls: 0_i32,
                PlayMovieCalls: 0_i32,
                LastMovie: 0_i32,
                SoundCalls: 0_i32,
                LastSound: 0_i32,
                QueueSongCalls: 0_i32,
                LastSong: 0_i32,
                SpeakCalls: 0_i32,
                LastSpeech: 0_i32,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                SeenClearCalls: 0_i32,
                PaletteSetCalls: 0_i32,
                AddMessageCalls: 0_i32,
                LastMessageId: 0_i32,
                LastMessageColor: 0_i32,
                LastMessageDelay: 0_i32,
                SidebarGlyphxCalls: 0_i32,
                TakeDamageCalls: 0_i32,
                LastDamage: 0_i32,
                AssignMissionCalls: 0_i32,
                AnimCalls: 0_i32,
                LastAnimType: 0_i32,
                LastAnimCoord: 0_i64,
                SpringCalls: 0_i32,
                DetachAllCalls: 0_i32,
                DoReinforcementsCalls: 0_i32,
                DoReinforcementsResult: 0_i32,
                SuperEnableCalls: 0_i32,
                SuperEnableOneTime: 0_i32,
                FillRectCalls: 0_i32,
                LastFillColor: 0_i32,
                ClipTextCalls: 0_i32,
                LastClipText: [(0 as libc::c_char); 64],
                SchemeShadow: 0_i32,
                IsTargetTeamResult: 0_i32,
                IsTargetTriggerResult: 0_i32,
            }
        }
    }
}
pub static mut record_15: std::cell::LazyCell<TactionStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <TactionStubRecord>::default() });
pub static mut HouseTable_21: std::cell::LazyCell<[HouseClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HouseTypeTable_22: std::cell::LazyCell<[HouseTypeClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut SchemeInstance_23: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TriggerTable_24: std::cell::LazyCell<[TriggerClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: TriggerClass = <TriggerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut LogicPageInstance_25: std::cell::LazyCell<GraphicBufferPage> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferPage>::default() });
pub static mut TeamTypes_0: std::cell::LazyCell<TeamTypeListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TeamTypeListClass = <TeamTypeListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TriggerTypes_1: std::cell::LazyCell<TriggerTypeListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TriggerTypeListClass = <TriggerTypeListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Triggers_3: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                <DynamicVectorClass_TriggerClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Buildings_4: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_BuildingClass_ptr_ =
                <DynamicVectorClass_BuildingClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Units_5: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_UnitClass_ptr_ =
                <DynamicVectorClass_UnitClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Infantry_6: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_InfantryClass_ptr_ =
                <DynamicVectorClass_InfantryClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Aircraft_7: std::cell::LazyCell<DynamicVectorClass_AircraftClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_AircraftClass_ptr_ =
                <DynamicVectorClass_AircraftClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Map_8: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Scen_9: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Rule_10: std::cell::LazyCell<RuleClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RuleClass = <RuleClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Session_11: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SessionClass = <SessionClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Theme_12: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
pub static mut GamePalette_13: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe { <PaletteClass>::default() });
pub static mut SeenPage_14: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut LogicPage_20: std::cell::LazyCell<*mut GraphicBufferPage> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_25))
            as *mut GraphicBufferPage)
    });
pub static mut PlayerPtr_2: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ScenarioInit_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut NewINIFormat_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TutorialText_18: std::cell::LazyCell<[*mut libc::c_char; 1024]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 1024] });
pub static mut ColorRemaps_19: std::cell::LazyCell<[RemapControlType; 11]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 11, _>(|_| {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        let mut idx: i32 = (house as i32);
        if ((idx) < (0)) || ((idx) >= (32)) {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_21))[(idx) as usize]
            as *mut HouseClass);
    }
}
impl TeamTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> *mut TeamTypeClass {
        if !(!(name).is_null()) {
            return std::ptr::null_mut();
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_0)).Count_))
            {
                'for_body: {
                    if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_0)).Items
                        [(i) as usize])
                        .is_null())
                        && ((libc::strcmp(
                            ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_0))
                                .Items[(i) as usize])
                                .Name
                                .as_mut_ptr())
                            .cast_const(),
                            name,
                        )) == (0))
                    {
                        return (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_0)).Items
                            [(i) as usize];
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl TeamTypeClass {
    pub unsafe fn Create_One_Of(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .CreateTeamCalls
            .postfix_inc();
    }
}
impl TeamTypeClass {
    pub unsafe fn Destroy_All_Of(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .DestroyTeamCalls
            .postfix_inc();
    }
}
impl HouseClass {
    pub unsafe fn Begin_Production(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .BeginProductionCalls
            .postfix_inc();
    }
}
impl HouseClass {
    pub unsafe fn Do_All_To_Hunt(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .DoAllHuntCalls
            .postfix_inc();
    }
}
impl HouseClass {
    pub unsafe fn Flag_To_Win(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .FlagWinCalls
            .postfix_inc();
    }
}
impl HouseClass {
    pub unsafe fn Flag_To_Lose(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .FlagLoseCalls
            .postfix_inc();
    }
}
impl SuperWeaponClass {
    pub unsafe fn Enable(this: *mut Self, mut one_time: bool, mut forced: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .SuperEnableCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).SuperEnableOneTime =
            if one_time { 1 } else { 0 };
    }
}
impl TriggerClass {
    pub unsafe fn As_Target(this: *const Self) -> i64 {
        return ((this as usize) as i64);
    }
}
impl TriggerClass {
    pub unsafe fn Spring(
        this: *mut Self,
        mut event: i32,
        mut house: i32,
        mut object: i32,
        mut forced: bool,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .SpringCalls
            .postfix_inc();
    }
}
pub unsafe fn Find_Or_Make_26(mut ttype: *mut TriggerTypeClass) -> *mut TriggerClass {
    let mut id: i32 = (unsafe {
        TriggerTypeListClass::Logical_ID(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_1)),
            ttype,
        )
    });
    if ((id) < (0)) {
        id = 0;
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_24))
        [((id) & (63)) as usize] as *mut TriggerClass);
}
pub unsafe fn Detach_This_From_All_27(mut target: i64) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
        .DetachAllCalls
        .postfix_inc();
}
impl TechnoClass {
    pub unsafe fn Take_Damage(
        this: *mut Self,
        mut damage: i32,
        mut distance: i32,
        mut warhead: i32,
        mut attacker: i32,
        mut force: bool,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .TakeDamageCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastDamage = damage;
    }
}
impl ObjectClass {
    pub unsafe fn Take_Damage(
        this: *mut Self,
        mut damage: i32,
        mut distance: i32,
        mut warhead: i32,
        mut attacker: i32,
        mut force: bool,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .TakeDamageCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastDamage = damage;
    }
}
impl BuildingClass {
    pub unsafe fn Assign_Mission(this: *mut Self, mut mission: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .AssignMissionCalls
            .postfix_inc();
    }
}
impl SidebarColumnStub {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .ColumnRedrawCalls
            .postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Encroach_Shadow(this: *mut Self, mut house: *mut HouseClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .EncroachCalls
            .postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Sight_From(
        this: *mut Self,
        mut cell: i16,
        mut radius: i32,
        mut house: *mut HouseClass,
        mut show: bool,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .SightCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastSightRadius = radius;
    }
}
impl MapClass {
    pub unsafe fn Map_Cell(this: *mut Self, mut cell: i16, mut house: *mut HouseClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .MapCellCalls
            .postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Redraw_Tab(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .RedrawTabCalls
            .postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .MapFlagRedrawCalls
            .postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Destroy_Bridge_At(this: *mut Self, mut cell: i16) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .DestroyBridgeCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastBridgeCell = (cell as i32);
    }
}
impl MapClass {
    pub unsafe fn Add(this: *mut Self, mut rtti: i32, mut id: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .MapAddCalls
            .postfix_inc();
    }
}
impl ScenarioClass {
    pub unsafe fn Set_Global_To(this: *mut Self, mut index: i32, mut value: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .SetGlobalCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastGlobalIndex = index;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastGlobalValue =
            if value { 1 } else { 0 };
        if ((index) >= (0)) && ((index) < (30)) {
            (*this).GlobalFlags[(index) as usize] = value;
        }
    }
}
impl MessageListClass {
    pub unsafe fn Add_Message(
        this: *mut Self,
        mut source: *mut ::libc::c_void,
        mut id: i32,
        mut text: *mut libc::c_char,
        mut color: i32,
        mut flags: i32,
        mut delay: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .AddMessageCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastMessageId = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastMessageColor = color;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastMessageDelay = delay;
    }
}
impl ThemeClass {
    pub unsafe fn Queue_Song(this: *mut Self, mut theme: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .QueueSongCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastSong = theme;
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .PaletteSetCalls
            .postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .SeenClearCalls
            .postfix_inc();
    }
}
impl GraphicBufferPage {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            .FillRectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastFillColor = color;
    }
}
impl AnimClass {}
pub unsafe fn Cell_Coord_28(mut cell: i16) -> i64 {
    return ((cell as i64) * (256_i64));
}
pub unsafe fn Do_Reinforcements_29(mut team: *mut TeamTypeClass) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
        .DoReinforcementsCalls
        .postfix_inc();
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).DoReinforcementsResult)
        != (0));
}
pub unsafe fn Is_Target_TeamType_30(mut target: i64) -> bool {
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).IsTargetTeamResult)
        != (0));
}
pub unsafe fn As_TeamType_31(mut target: i64) -> *mut TeamTypeClass {
    let mut idx: i64 = (((target as usize) as i64) % (64_i64));
    if ((idx) < (0_i64)) {
        idx += 64_i64;
    }
    return (unsafe {
        TeamTypeListClass::Raw_Ptr(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_0)),
            (idx as i32),
        )
    });
}
pub unsafe fn Is_Target_TriggerType_32(mut target: i64) -> bool {
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).IsTargetTriggerResult)
        != (0));
}
pub unsafe fn As_TriggerType_33(mut target: i64) -> *mut TriggerTypeClass {
    let mut idx: i64 = (((target as usize) as i64) % (64_i64));
    if ((idx) < (0_i64)) {
        idx += 64_i64;
    }
    return (unsafe {
        TriggerTypeListClass::Raw_Ptr(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_1)),
            (idx as i32),
        )
    });
}
pub unsafe fn Sidebar_Glyphx_Add_34(mut rtti: i32, mut id: i32, mut house: *mut HouseClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
        .SidebarGlyphxCalls
        .postfix_inc();
}
pub unsafe fn Hide_Mouse_35() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_36() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Play_Movie_37(
    mut movie: i32,
    mut theme: i32,
    mut clrscrn: bool,
    mut immediate: bool,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
        .PlayMovieCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastMovie = movie;
}
pub unsafe fn Sound_Effect_38(mut sound: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
        .SoundCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastSound = sound;
}
pub unsafe fn Speak_39(mut speech: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
        .SpeakCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).LastSpeech = speech;
}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_23)).Shadow =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).SchemeShadow;
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_23))
            as *mut RemapControlType);
    }
}
pub unsafe fn Conquer_Clip_Text_Print_40(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut scheme: *mut RemapControlType,
    mut color: i32,
    mut flags: i32,
    mut width: i32,
    mut tabs: *mut i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
        .ClipTextCalls
        .postfix_inc();
    if !(text).is_null() {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
                    .LastClipText
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (text),
            )
        });
    }
}
pub unsafe fn stricmp_41(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    if !(!(a).is_null()) {
        a = c"".as_ptr();
    }
    if !(!(b).is_null()) {
        b = c"".as_ptr();
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (((*a) as u8) as i32);
        let mut cb: i32 = (((*b) as u8) as i32);
        if ((ca) >= (('A' as libc::c_char) as i32)) && ((ca) <= (('Z' as libc::c_char) as i32)) {
            ca += 32;
        }
        if ((cb) >= (('A' as libc::c_char) as i32)) && ((cb) <= (('Z' as libc::c_char) as i32)) {
            cb += 32;
        }
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
}
pub unsafe fn CNC_TACTION_Record_Get_42() -> *mut TactionStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
        as *mut TactionStubRecord);
}
pub unsafe fn CNC_TACTION_Record_Reset_43() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            as *mut TactionStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<TactionStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15))
            as *mut TactionStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_21)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_21)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_21))[(i) as usize]
                    .Class =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_22))
                        [(i) as usize] as *mut HouseTypeClass);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_22))[(i) as usize]
                    .House = ((i) as HousesType);
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
            as *mut ScenarioClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<ScenarioClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9)) as *mut ScenarioClass)
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8))
            as *mut MapClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)) as *mut MapClass)
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_11))
            as *mut SessionClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_11))
            as *mut SessionClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_10))
            as *mut RuleClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<RuleClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_10)) as *mut RuleClass)
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_0)).Count_ = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_0))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut TeamTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_0))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_1)).Count_ = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_1))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut TriggerTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_1))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_3)).Count_ = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_3))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut TriggerClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_3))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_4)).Count_ = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_4))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut BuildingClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_4))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_5)).Count_ = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Units_5))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut UnitClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Units_5))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_6)).Count_ = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_6))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut InfantryClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_6))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_7)).Count_ = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_7))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut AircraftClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_7))
            .Items
            .as_mut_ptr() as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_16)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_17)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_25))
            as *mut GraphicBufferPage);
}
pub unsafe fn CNC_TACTION_Scheme_Set_44(mut shadow: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).SchemeShadow = shadow;
}
pub unsafe fn CNC_TACTION_Reinforcements_Set_45(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).DoReinforcementsResult = result;
}
pub unsafe fn CNC_TACTION_IsTarget_Set_46(mut team_result: i32, mut trigger_result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).IsTargetTeamResult = team_result;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_15)).IsTargetTriggerResult =
        trigger_result;
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut value: i32,
    ) -> *mut CDTimerClass_FrameTimerClass_ {
        (*this).Value_ = value;
        (*this).Active_ = ((value) != (0));
        return &mut (*this);
    }
    pub unsafe fn Is_Active(this: *const Self) -> bool {
        return (*this).Active_;
    }
    pub unsafe fn Start(this: *mut Self) {
        (*this).Active_ = true;
    }
    pub unsafe fn Stop(this: *mut Self) {
        (*this).Active_ = false;
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).Value_;
    }
}
impl DynamicVectorClass_TriggerClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TriggerClass {
        return if (((index) >= (0)) && ((index) < ((*this).Count_))) {
            (*this).Items[(index) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut id: i32) -> *mut TriggerClass {
        return if (((id) >= (0)) && ((id) < ((*this).Count_))) {
            (*this).Items[(id) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl DynamicVectorClass_BuildingClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingClass {
        return if (((index) >= (0)) && ((index) < ((*this).Count_))) {
            (*this).Items[(index) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl DynamicVectorClass_UnitClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut UnitClass {
        return if (((index) >= (0)) && ((index) < ((*this).Count_))) {
            (*this).Items[(index) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl DynamicVectorClass_InfantryClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut InfantryClass {
        return if (((index) >= (0)) && ((index) < ((*this).Count_))) {
            (*this).Items[(index) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl DynamicVectorClass_AircraftClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AircraftClass {
        return if (((index) >= (0)) && ((index) < ((*this).Count_))) {
            (*this).Items[(index) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl CCPtr_TeamTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Ptr_).write(std::ptr::null_mut());
    }
    pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut ptr: *mut TeamTypeClass,
    ) -> *mut CCPtr_TeamTypeClass_ {
        (*this).Ptr_ = ptr;
        return &mut (*this);
    }
    pub unsafe fn to_pmutTeamTypeClass(this: *const Self) -> *mut TeamTypeClass {
        return (*this).Ptr_;
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut TeamTypeClass {
        return (*this).Ptr_;
    }
    pub unsafe fn operator_deref(this: *const Self) -> *mut TeamTypeClass {
        return &mut (*(*this).Ptr_);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return !(((*this).Ptr_).is_null());
    }
    pub unsafe fn operator_eq_12(this: *const Self, mut other: *mut TeamTypeClass) -> bool {
        return (((*this).Ptr_) == (other));
    }
}
impl DefaultConstructibleUnsafe for CCPtr_TeamTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Ptr_).write(std::ptr::null_mut());
    }
}
impl CCPtr_TriggerTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Ptr_).write(std::ptr::null_mut());
    }
    pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut ptr: *mut TriggerTypeClass,
    ) -> *mut CCPtr_TriggerTypeClass_ {
        (*this).Ptr_ = ptr;
        return &mut (*this);
    }
    pub unsafe fn to_pmutTriggerTypeClass(this: *const Self) -> *mut TriggerTypeClass {
        return (*this).Ptr_;
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return !(((*this).Ptr_).is_null());
    }
    pub unsafe fn operator_eq_12(this: *const Self, mut other: *mut TriggerTypeClass) -> bool {
        return (((*this).Ptr_) == (other));
    }
}
pub type TActionType = u8;
pub const TActionType_TACTION_NONE: TActionType = 0;
pub const TActionType_TACTION_WIN: TActionType = 1;
pub const TActionType_TACTION_LOSE: TActionType = 2;
pub const TActionType_TACTION_BEGIN_PRODUCTION: TActionType = 3;
pub const TActionType_TACTION_CREATE_TEAM: TActionType = 4;
pub const TActionType_TACTION_DESTROY_TEAM: TActionType = 5;
pub const TActionType_TACTION_ALL_HUNT: TActionType = 6;
pub const TActionType_TACTION_REINFORCEMENTS: TActionType = 7;
pub const TActionType_TACTION_DZ: TActionType = 8;
pub const TActionType_TACTION_FIRE_SALE: TActionType = 9;
pub const TActionType_TACTION_PLAY_MOVIE: TActionType = 10;
pub const TActionType_TACTION_TEXT_TRIGGER: TActionType = 11;
pub const TActionType_TACTION_DESTROY_TRIGGER: TActionType = 12;
pub const TActionType_TACTION_AUTOCREATE: TActionType = 13;
pub const TActionType_TACTION_WINLOSE: TActionType = 14;
pub const TActionType_TACTION_ALLOWWIN: TActionType = 15;
pub const TActionType_TACTION_REVEAL_ALL: TActionType = 16;
pub const TActionType_TACTION_REVEAL_SOME: TActionType = 17;
pub const TActionType_TACTION_REVEAL_ZONE: TActionType = 18;
pub const TActionType_TACTION_PLAY_SOUND: TActionType = 19;
pub const TActionType_TACTION_PLAY_MUSIC: TActionType = 20;
pub const TActionType_TACTION_PLAY_SPEECH: TActionType = 21;
pub const TActionType_TACTION_FORCE_TRIGGER: TActionType = 22;
pub const TActionType_TACTION_START_TIMER: TActionType = 23;
pub const TActionType_TACTION_STOP_TIMER: TActionType = 24;
pub const TActionType_TACTION_ADD_TIMER: TActionType = 25;
pub const TActionType_TACTION_SUB_TIMER: TActionType = 26;
pub const TActionType_TACTION_SET_TIMER: TActionType = 27;
pub const TActionType_TACTION_SET_GLOBAL: TActionType = 28;
pub const TActionType_TACTION_CLEAR_GLOBAL: TActionType = 29;
pub const TActionType_TACTION_BASE_BUILDING: TActionType = 30;
pub const TActionType_TACTION_CREEP_SHADOW: TActionType = 31;
pub const TActionType_TACTION_DESTROY_OBJECT: TActionType = 32;
pub const TActionType_TACTION_1_SPECIAL: TActionType = 33;
pub const TActionType_TACTION_FULL_SPECIAL: TActionType = 34;
pub const TActionType_TACTION_PREFERRED_TARGET: TActionType = 35;
pub const TActionType_TACTION_LAUNCH_NUKES: TActionType = 36;
pub const TActionType_TACTION_COUNT: TActionType = 37;
pub const TActionType_TACTION_FIRST: TActionType = 0;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct anon_47 {
    pub Theme: i32,
    pub Sound: i32,
    pub Speech: i32,
    pub House: HousesType,
    pub Special: i32,
    pub Quarry: i32,
    pub Movie: i32,
    pub Bool: bool,
    pub Value: i64,
}
impl DefaultConstructibleUnsafe for anon_47 {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Theme).write((-1_i32));
        (&raw mut (*this).Sound).write(0);
        (&raw mut (*this).Speech).write(0);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Special).write(0);
        (&raw mut (*this).Quarry).write(0);
        (&raw mut (*this).Movie).write(0);
        (&raw mut (*this).Bool).write(false);
        (&raw mut (*this).Value).write((-1_i32 as i64));
    }
}
impl Default for anon_47 {
    fn default() -> Self {
        unsafe {
            anon_47 {
                Theme: (-1_i32),
                Sound: 0,
                Speech: 0,
                House: HousesType_HOUSE_NONE,
                Special: 0,
                Quarry: 0,
                Movie: 0,
                Bool: false,
                Value: (-1_i32 as i64),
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
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct TActionClass {
    pub Action: TActionType,
    pub Team: CCPtr_TeamTypeClass_,
    pub Trigger: CCPtr_TriggerTypeClass_,
    pub Data: anon_47,
}
impl TActionClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Action).write(0_u8);
        CCPtr_TeamTypeClass_::construct_1(&raw mut (*this).Team, x);
        CCPtr_TriggerTypeClass_::construct_1(&raw mut (*this).Trigger, x);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Data);
    }
}
impl DefaultConstructibleUnsafe for TActionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Action).write(TActionType_TACTION_NONE);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Team);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Trigger);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Data);
        (*this).Data.Theme = (-1_i32);
        (*this).Data.Value = (-1_i32 as i64);
    }
}
impl Default for TActionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TActionClass = <TActionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(TActionType, construct, value)]
#[cpp_into(TActionType, to_TActionType)]
pub struct ActionChoiceClass {
    pub Action: TActionType,
}
impl ActionChoiceClass {
    pub unsafe fn construct(this: *mut Self, mut event: TActionType) {
        (&raw mut (*this).Action).write(event);
    }
    pub unsafe fn to_TActionType(this: *const Self) -> TActionType {
        return ((*this).Action);
    }
    pub unsafe fn Description(this: *const Self) -> *const libc::c_char {
        return (unsafe { Name_From_Action_48((*this).Action) });
    }
}
impl LessThanComparableUnsafe for ActionChoiceClass {
    unsafe fn less(this: *const Self, rvalue: *const ActionChoiceClass) -> bool {
        return ((unsafe {
            let _a: *const libc::c_char = (unsafe { ActionChoiceClass::Description(this) });
            let _b: *const libc::c_char =
                (unsafe { ActionChoiceClass::Description(&raw const (*rvalue)) });
            stricmp_41(_a, _b)
        }) < (0));
    }
}
impl DefaultConstructibleUnsafe for ActionChoiceClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            ActionChoiceClass::construct(this, TActionType_TACTION_NONE);
        }
    }
}
impl Default for ActionChoiceClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_NONE);
                __v
            }
        }
    }
}
pub unsafe fn operator_inc_50(n: *mut TActionType) -> *mut TActionType {
    (*n) = ((((*n) as i32) + (1)) as TActionType);
    return n;
}
pub unsafe fn operator_post_inc_51(n: *mut TActionType, mut _a1: i32) -> TActionType {
    let mut old: TActionType = (*n);
    (*n) = ((((*n) as i32) + (1)) as TActionType);
    return old;
}
pub static mut ActionText_52: std::cell::LazyCell<[*const libc::c_char; 37]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"-No Action-".as_ptr(),
            c"Winner is...".as_ptr(),
            c"Loser is...".as_ptr(),
            c"Production Begins".as_ptr(),
            c"Create Team...".as_ptr(),
            c"Destroy All Teams".as_ptr(),
            c"All to Hunt...".as_ptr(),
            c"Reinforcement (team)...".as_ptr(),
            c"Drop Zone Flare (waypoint)...".as_ptr(),
            c"Fire Sale...".as_ptr(),
            c"Play Movie...".as_ptr(),
            c"Text Trigger (ID num)...".as_ptr(),
            c"Destroy Trigger...".as_ptr(),
            c"Autocreate Begins...".as_ptr(),
            c"~don\'t use~".as_ptr(),
            c"Allow Win".as_ptr(),
            c"Reveal all map".as_ptr(),
            c"Reveal around waypoint...".as_ptr(),
            c"Reveal zone of waypoint...".as_ptr(),
            c"Play sound effect...".as_ptr(),
            c"Play music theme...".as_ptr(),
            c"Play speech...".as_ptr(),
            c"Force Trigger...".as_ptr(),
            c"Timer Start".as_ptr(),
            c"Timer Stop".as_ptr(),
            c"Timer Extend (1/10th min)...".as_ptr(),
            c"Timer Shorten (1/10th min)...".as_ptr(),
            c"Timer Set (1/10th min)...".as_ptr(),
            c"Global Set...".as_ptr(),
            c"Global Clear...".as_ptr(),
            c"Auto Base Building...".as_ptr(),
            c"Grow shroud one \'step\'".as_ptr(),
            c"Destroy attached building".as_ptr(),
            c"Add 1-time special weapon...".as_ptr(),
            c"Add repeating special weapon...".as_ptr(),
            c"Preferred target...".as_ptr(),
            c"Launch Nukes".as_ptr(),
        ]
    });
pub static mut ActionChoices_49: std::cell::LazyCell<[ActionChoiceClass; 37]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_NONE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_WIN);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_LOSE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_BEGIN_PRODUCTION);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_CREATE_TEAM);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_DESTROY_TEAM);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_ALL_HUNT);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_REINFORCEMENTS);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_DZ);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_FIRE_SALE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_PLAY_MOVIE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_TEXT_TRIGGER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_DESTROY_TRIGGER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_AUTOCREATE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_WINLOSE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_ALLOWWIN);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_REVEAL_ALL);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_REVEAL_SOME);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_REVEAL_ZONE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_PLAY_SOUND);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_PLAY_MUSIC);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_PLAY_SPEECH);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_FORCE_TRIGGER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_START_TIMER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_STOP_TIMER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_ADD_TIMER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_SUB_TIMER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_SET_TIMER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_SET_GLOBAL);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_CLEAR_GLOBAL);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_BASE_BUILDING);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_CREEP_SHADOW);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_DESTROY_OBJECT);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_1_SPECIAL);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_FULL_SPECIAL);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_PREFERRED_TARGET);
                __v
            },
            {
                let mut __v: ActionChoiceClass = <ActionChoiceClass>::zero_init();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_LAUNCH_NUKES);
                __v
            },
        ]
    });
impl ActionChoiceClass {
    pub unsafe fn Draw_It(
        this: *const Self,
        mut _a0: i32,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        mut selected: bool,
        mut flags: i32,
    ) {
        let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        if (((flags) & (15)) == (6)) || (((flags) & (15)) == (9)) {
            if selected {
                flags = ((flags) | (8192));
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = (((x) + (width)) - (1));
                    let _y2: i32 = (((y) + (height)) - (1));
                    GraphicBufferPage::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20))),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*scheme).Shadow,
                    )
                });
            } else {
                if !(((flags) & (16384)) != 0) {
                    flags = ((flags) | (4096));
                }
            }
            (unsafe {
                Conquer_Clip_Text_Print_40(
                    (unsafe { ActionChoiceClass::Description(this) }),
                    x,
                    y,
                    scheme,
                    0,
                    flags,
                    width,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _tabs_53)).as_mut_ptr(),
                )
            });
        } else {
            (unsafe {
                Conquer_Clip_Text_Print_40(
                    (unsafe { ActionChoiceClass::Description(this) }),
                    x,
                    y,
                    (if selected {
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_19))
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType)
                    } else {
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_19))
                            [(PlayerColorType_PCOLOR_GREY) as usize]
                            as *mut RemapControlType)
                    }),
                    0,
                    flags,
                    width,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _tabs_53)).as_mut_ptr(),
                )
            });
        }
    }
}
static mut _tabs_53: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [13, 40] });
impl TActionClass {
    pub unsafe fn Detach(this: *mut Self, mut target: i64) {
        if (unsafe { Is_Target_TeamType_30(target) })
            && (unsafe {
                CCPtr_TeamTypeClass_::operator_eq_12(
                    &raw const (*this).Team,
                    (unsafe { As_TeamType_31(target) }),
                )
            })
        {
            (unsafe {
                CCPtr_TeamTypeClass_::operator_assign_4(&raw mut (*this).Team, std::ptr::null_mut())
            });
        }
        if (unsafe { Is_Target_TriggerType_32(target) })
            && (unsafe {
                CCPtr_TriggerTypeClass_::operator_eq_12(
                    &raw const (*this).Trigger,
                    (unsafe { As_TriggerType_33(target) }),
                )
            })
        {
            (unsafe {
                CCPtr_TriggerTypeClass_::operator_assign_4(
                    &raw mut (*this).Trigger,
                    std::ptr::null_mut(),
                )
            });
        }
    }
}
impl TActionClass {
    pub unsafe fn Build_INI_Entry(this: *const Self, mut ptr: *mut libc::c_char) {
        (unsafe {
            sprintf_54(
                ptr,
                c"%d,%d,%d,%d".as_ptr(),
                Box::new([
                    ((*this).Action as i32).into(),
                    (unsafe {
                        TeamTypeListClass::Logical_ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_0,
                            )),
                            (unsafe {
                                CCPtr_TeamTypeClass_::to_pmutTeamTypeClass(&raw const (*this).Team)
                            }),
                        )
                    })
                    .into(),
                    (unsafe {
                        TriggerTypeListClass::Logical_ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TriggerTypes_1,
                            )),
                            (unsafe {
                                CCPtr_TriggerTypeClass_::to_pmutTriggerTypeClass(
                                    &raw const (*this).Trigger,
                                )
                            }),
                        )
                    })
                    .into(),
                    ((*this).Data.Value).into(),
                ]),
            )
        });
    }
}
impl TActionClass {
    pub unsafe fn Read_INI(this: *mut Self) {
        'switch: {
            match { (*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_17)) } {
                __v if __v == 1 || __v == 0 => {
                    (*this).Action = ((unsafe {
                        atoi_55(
                            (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as TActionType);
                    let mut ptr: *const libc::c_char =
                        (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) }).cast_const();
                    (unsafe {
                        CCPtr_TeamTypeClass_::operator_assign_4(
                            &raw mut (*this).Team,
                            (unsafe { TeamTypeClass::From_Name(ptr) }),
                        )
                    });
                    (&((((unsafe { Action_Needs_57((*this).Action) }) as i32)
                        != (NeedType_NEED_TEAM as i32))
                        || (unsafe { CCPtr_TeamTypeClass_::Is_Valid(&raw const (*this).Team) })));
                    (unsafe {
                        CCPtr_TriggerTypeClass_::Set_Raw(
                            &raw mut (*this).Trigger,
                            (((libcc2rs::strdup_unsafe(
                                (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                    .cast_const(),
                            )) as i64) as i32),
                        )
                    });
                    (*this).Data.Value = ((unsafe {
                        atoi_55(
                            (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as i64);
                    break 'switch;
                }
                _ => {
                    (*this).Action = ((unsafe {
                        atoi_55(
                            (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as TActionType);
                    (unsafe {
                        CCPtr_TeamTypeClass_::Set_Raw(
                            &raw mut (*this).Team,
                            (unsafe {
                                atoi_55(
                                    (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }),
                        )
                    });
                    (unsafe {
                        CCPtr_TriggerTypeClass_::Set_Raw(
                            &raw mut (*this).Trigger,
                            (unsafe {
                                atoi_55(
                                    (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }),
                        )
                    });
                    (*this).Data.Value = ((unsafe {
                        atoi_55(
                            (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as i64);
                    break 'switch;
                }
            }
        };
    }
}
impl TActionClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {}
}
impl TActionClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
impl TActionClass {
    pub unsafe fn operator_call(
        this: *mut Self,
        mut house: HousesType,
        mut object: *mut ObjectClass,
        mut id: i32,
        mut cell: i16,
    ) -> bool {
        let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
        let mut trig: *mut TriggerClass = std::ptr::null_mut();
        if ((id) != (-1_i32)) {
            trig = (unsafe {
                DynamicVectorClass_TriggerClass_ptr_::Raw_Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_3)),
                    id,
                )
            });
        }
        let mut success: bool = true;
        if (!(object).is_null()) && (!((*object).IsActive)) {
            object = std::ptr::null_mut();
        }
        'switch: {
            match { ((*this).Action as i32) } {
                __v if __v == (TActionType_TACTION_TEXT_TRIGGER as i32) => {
                    (unsafe {
                        let _id: i32 = ((*this).Data.Value as i32);
                        let _text: *mut libc::c_char =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TutorialText_18))
                                [((*this).Data.Value) as usize];
                        MessageListClass::Add_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_11))
                                .Messages,
                            std::ptr::null_mut(),
                            _id,
                            _text,
                            (PlayerColorType_PCOLOR_GREEN as i32),
                            (((6) | (16384)) | (64)),
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_10))
                                .MessageDelay)
                                * (900)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_LAUNCH_NUKES as i32) => {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                DynamicVectorClass_BuildingClass_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_4,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut bldg: *mut BuildingClass = (unsafe {
                                    DynamicVectorClass_BuildingClass_ptr_::Ptr(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Buildings_4,
                                        )),
                                        index,
                                    )
                                });
                                if (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*bldg),
                                        StructType_STRUCT_MSLO,
                                    )
                                }) {
                                    (unsafe {
                                        BuildingClass::Assign_Mission(&raw mut (*bldg), 42)
                                    });
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_PREFERRED_TARGET as i32) => {
                    if !(hptr).is_null() {
                        (*hptr).PreferredTarget = (*this).Data.Quarry;
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_BASE_BUILDING as i32) => {
                    if (*this).Data.Bool {
                        (*hptr).IsBaseBuilding = true;
                    } else {
                        (*hptr).IsBaseBuilding = false;
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_CREEP_SHADOW as i32) => {
                    (unsafe {
                        MapClass::Encroach_Shadow(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_SET_GLOBAL as i32) => {
                    (unsafe {
                        ScenarioClass::Set_Global_To(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9)),
                            ((*this).Data.Value as i32),
                            true,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_CLEAR_GLOBAL as i32) => {
                    (unsafe {
                        ScenarioClass::Set_Global_To(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9)),
                            ((*this).Data.Value as i32),
                            false,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_REVEAL_SOME as i32) => {
                    if !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2)))
                        .IsVisionary)
                    {
                        (unsafe {
                            MapClass::Sight_From(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9)).Waypoint
                                    [((*this).Data.Value) as usize],
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_10))
                                    .GapShroudRadius,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2)),
                                false,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_REVEAL_ZONE as i32) => {
                    if !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2)))
                        .IsVisionary)
                    {
                        let mut zone: i32 = (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9)).Waypoint
                                    [((*this).Data.Value) as usize]
                                    as i32),
                            )
                        }))
                        .Zones[(1) as usize];
                        {
                            let mut cell: i16 = 0_i16;
                            'loop_: while ((cell as i32) < ((128) * (128))) {
                                'for_body: {
                                    if (((*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_8,
                                            )),
                                            (cell as i32),
                                        )
                                    }))
                                    .Zones[(1) as usize])
                                        == (zone))
                                    {
                                        (unsafe {
                                            MapClass::Map_Cell(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_8,
                                                )),
                                                cell,
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_2,
                                                )),
                                            )
                                        });
                                    }
                                }
                                cell.postfix_inc();
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_REVEAL_ALL as i32) => {
                    if !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2)))
                        .IsVisionary)
                    {
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2)))
                            .IsVisionary = true;
                        {
                            let mut cell: i16 = 0_i16;
                            'loop_: while ((cell as i32) < ((128) * (128))) {
                                'for_body: {
                                    (unsafe {
                                        MapClass::Map_Cell(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_8,
                                            )),
                                            cell,
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_2,
                                            )),
                                        )
                                    });
                                }
                                cell.postfix_inc();
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_START_TIMER as i32) => {
                    if !(unsafe {
                        CDTimerClass_FrameTimerClass_::Is_Active(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                .MissionTimer,
                        )
                    }) {
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::Start(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                    .MissionTimer,
                            )
                        });
                        (unsafe {
                            MapClass::Redraw_Tab(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_STOP_TIMER as i32) => {
                    if (unsafe {
                        CDTimerClass_FrameTimerClass_::Is_Active(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                .MissionTimer,
                        )
                    }) {
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::Stop(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                    .MissionTimer,
                            )
                        });
                        (unsafe {
                            MapClass::Redraw_Tab(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_ADD_TIMER as i32) => {
                    (unsafe {
                        let _value: i32 = ((((unsafe {
                            CDTimerClass_FrameTimerClass_::to_i32(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                    .MissionTimer,
                            )
                        }) as i64)
                            + (((*this).Data.Value) * (((900) / (10)) as i64)))
                            as i32);
                        CDTimerClass_FrameTimerClass_::operator_assign_4(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                .MissionTimer,
                            _value,
                        )
                    });
                    (unsafe {
                        MapClass::Redraw_Tab(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_SUB_TIMER as i32) => {
                    if (((unsafe {
                        CDTimerClass_FrameTimerClass_::to_i32(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                .MissionTimer,
                        )
                    }) as i64)
                        <= (((*this).Data.Value) * (((900) / (10)) as i64)))
                    {
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::operator_assign_4(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                    .MissionTimer,
                                0,
                            )
                        });
                    } else {
                        (unsafe {
                            let _value: i32 = ((((unsafe {
                                CDTimerClass_FrameTimerClass_::to_i32(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Scen_9,
                                    ))
                                    .MissionTimer,
                                )
                            }) as i64)
                                - (((*this).Data.Value) * (((900) / (10)) as i64)))
                                as i32);
                            CDTimerClass_FrameTimerClass_::operator_assign_4(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                    .MissionTimer,
                                _value,
                            )
                        });
                    }
                    (unsafe {
                        MapClass::Redraw_Tab(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_SET_TIMER as i32) => {
                    (unsafe {
                        CDTimerClass_FrameTimerClass_::operator_assign_4(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                .MissionTimer,
                            ((((*this).Data.Value) * (((900) / (10)) as i64)) as i32),
                        )
                    });
                    (unsafe {
                        CDTimerClass_FrameTimerClass_::Start(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                .MissionTimer,
                        )
                    });
                    (unsafe {
                        MapClass::Redraw_Tab(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_PLAY_MOVIE as i32) => {
                    (unsafe { Hide_Mouse_35() });
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_14)),
                        )
                    });
                    (unsafe {
                        Play_Movie_37(
                            (((*this).Data.Movie as libc::c_char) as i32),
                            (-1_i32),
                            true,
                            true,
                        )
                    });
                    (unsafe {
                        PaletteClass::Set(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut GamePalette_13,
                            )),
                        )
                    });
                    (unsafe {
                        MapClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                            true,
                        )
                    });
                    (unsafe { Show_Mouse_36() });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_PLAY_SOUND as i32) => {
                    (unsafe { Sound_Effect_38((*this).Data.Sound) });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_PLAY_MUSIC as i32) => {
                    (unsafe {
                        ThemeClass::Queue_Song(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_12)),
                            (*this).Data.Theme,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_PLAY_SPEECH as i32) => {
                    (unsafe { Speak_39((*this).Data.Speech) });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_1_SPECIAL as i32)
                    || __v == (TActionType_TACTION_FULL_SPECIAL as i32) =>
                {
                    (unsafe {
                        let _one_time: bool =
                            (((*this).Action as i32) == (TActionType_TACTION_1_SPECIAL as i32));
                        SuperWeaponClass::Enable(
                            &raw mut (*hptr).SuperWeapon[((*this).Data.Special) as usize],
                            _one_time,
                            false,
                        )
                    });
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_11)).Type as i32)
                        == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
                    {
                        if (*hptr).IsHuman {
                            (unsafe { Sidebar_Glyphx_Add_34(20, (*this).Data.Special, hptr) });
                        }
                    } else {
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2)) == (hptr))
                        {
                            (unsafe {
                                MapClass::Add(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_8,
                                    )),
                                    20,
                                    (*this).Data.Special,
                                )
                            });
                            (unsafe {
                                SidebarColumnStub::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_8,
                                    ))
                                    .Column[(1) as usize],
                                )
                            });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_DESTROY_TRIGGER as i32) => {
                    if (unsafe { CCPtr_TriggerTypeClass_::Is_Valid(&raw const (*this).Trigger) }) {
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    DynamicVectorClass_TriggerClass_ptr_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Triggers_3,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    if (unsafe {
                                        WeaklyEqualityComparableWithUnsafe::equal(
                                            &raw const (*(unsafe {
                                                DynamicVectorClass_TriggerClass_ptr_::Ptr(
                                                    &raw const (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Triggers_3,
                                                    )),
                                                    index,
                                                )
                                            }))
                                            .Class,
                                            &(*this).Trigger,
                                        )
                                    }) {
                                        (unsafe {
                                            Detach_This_From_All_27(
                                                (unsafe {
                                                    TriggerClass :: As_Target ( &raw const ( * ( ( unsafe { DynamicVectorClass_TriggerClass_ptr_ :: Ptr ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_3)) , index , ) } ) ) .cast_const() ) , )
                                                }),
                                            )
                                        });
                                        {
                                            let __p = (unsafe {
                                                DynamicVectorClass_TriggerClass_ptr_::Ptr(
                                                    &raw const (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Triggers_3,
                                                    )),
                                                    index,
                                                )
                                            });
                                            if !__p.is_null() {
                                                ::std::mem::drop(Box::from_raw(__p))
                                            }
                                        };
                                        index.postfix_dec();
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_FORCE_TRIGGER as i32) => {
                    if (unsafe { CCPtr_TriggerTypeClass_::Is_Valid(&raw const (*this).Trigger) }) {
                        (unsafe {
                            TriggerClass::Spring(
                                &raw mut (*(unsafe {
                                    Find_Or_Make_26(
                                        (unsafe {
                                            CCPtr_TriggerTypeClass_::to_pmutTriggerTypeClass(
                                                &raw const (*this).Trigger,
                                            )
                                        }),
                                    )
                                })),
                                8,
                                0,
                                0,
                                true,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_DZ as i32) => {
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct(
                            __p,
                            9,
                            (unsafe {
                                Cell_Coord_28(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9))
                                        .Waypoint
                                        [((*this).Data.Value) as usize],
                                )
                            }),
                        );
                        __p
                    };
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_WIN as i32) => {
                    if (((*this).Data.House as i32)
                        == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2)))
                            .Class)
                            .House as i32))
                    {
                        (unsafe {
                            HouseClass::Flag_To_Win(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_2,
                                ))),
                            )
                        });
                    } else {
                        (unsafe {
                            HouseClass::Flag_To_Lose(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_2,
                                ))),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_LOSE as i32) => {
                    if (((*this).Data.House as i32)
                        != ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_2)))
                            .Class)
                            .House as i32))
                    {
                        (unsafe {
                            HouseClass::Flag_To_Win(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_2,
                                ))),
                            )
                        });
                    } else {
                        (unsafe {
                            HouseClass::Flag_To_Lose(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_2,
                                ))),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_BEGIN_PRODUCTION as i32) => {
                    if (((*this).Data.House as i32) != (HousesType_HOUSE_NONE as i32)) {
                        let mut specified_house: *mut HouseClass =
                            (unsafe { HouseClass::As_Pointer((*this).Data.House) });
                        (unsafe { HouseClass::Begin_Production(&raw mut (*specified_house)) });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_FIRE_SALE as i32) => {
                    if (((*this).Data.House as i32) != (HousesType_HOUSE_NONE as i32)) {
                        let mut specified_house: *mut HouseClass =
                            (unsafe { HouseClass::As_Pointer((*this).Data.House) });
                        (*specified_house).State = 7;
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_AUTOCREATE as i32) => {
                    if (((*this).Data.House as i32) != (HousesType_HOUSE_NONE as i32)) {
                        let mut specified_house: *mut HouseClass =
                            (unsafe { HouseClass::As_Pointer((*this).Data.House) });
                        (*specified_house).IsAlerted = true;
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_CREATE_TEAM as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_16)).postfix_inc();
                    (unsafe {
                        TeamTypeClass::Create_One_Of(
                            &raw mut (*(unsafe {
                                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Team)
                            })),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_16)).postfix_dec();
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_DESTROY_TEAM as i32) => {
                    (unsafe {
                        TeamTypeClass::Destroy_All_Of(
                            &raw mut (*(unsafe {
                                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Team)
                            })),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_REINFORCEMENTS as i32) => {
                    success = (unsafe {
                        Do_Reinforcements_29(
                            (&mut (*(unsafe {
                                CCPtr_TeamTypeClass_::operator_deref(&raw const (*this).Team)
                            })) as *mut TeamTypeClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_ALL_HUNT as i32) => {
                    (unsafe {
                        HouseClass::Do_All_To_Hunt(
                            &raw mut (*(unsafe { HouseClass::As_Pointer((*this).Data.House) })),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_DESTROY_OBJECT as i32) => {
                    if !(object).is_null() {
                        let mut damage: i32 = (*object).Strength;
                        (unsafe {
                            ObjectClass::Take_Damage(&raw mut (*object), damage, 0, 1, 0, true)
                        });
                    } else {
                        success = false;
                    }
                    if ((cell as i32) != (0)) {
                        (unsafe {
                            MapClass::Destroy_Bridge_At(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                                cell,
                            )
                        });
                    }
                    if !(trig).is_null() {
                        {
                            let mut u_index: i32 = 0;
                            'loop_: while ((u_index)
                                < (unsafe {
                                    DynamicVectorClass_UnitClass_ptr_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Units_5,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut unit: *mut UnitClass = (unsafe {
                                        DynamicVectorClass_UnitClass_ptr_::Ptr(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Units_5,
                                            )),
                                            u_index,
                                        )
                                    });
                                    if (!(unit).is_null()) && (((*unit).Trigger) == (trig)) {
                                        (*unit).Trigger = std::ptr::null_mut();
                                        let mut damage: i32 = (*unit).Strength;
                                        (unsafe {
                                            TechnoClass::Take_Damage(
                                                &raw mut (*unit),
                                                damage,
                                                0,
                                                1,
                                                0,
                                                true,
                                            )
                                        });
                                    }
                                }
                                u_index.postfix_inc();
                            }
                        }
                        {
                            let mut i_index: i32 = 0;
                            'loop_: while ((i_index)
                                < (unsafe {
                                    DynamicVectorClass_InfantryClass_ptr_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Infantry_6,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut infantry: *mut InfantryClass = (unsafe {
                                        DynamicVectorClass_InfantryClass_ptr_::Ptr(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Infantry_6,
                                            )),
                                            i_index,
                                        )
                                    });
                                    if (!(infantry).is_null()) && (((*infantry).Trigger) == (trig))
                                    {
                                        (*infantry).Trigger = std::ptr::null_mut();
                                        let mut damage: i32 = (*infantry).Strength;
                                        (unsafe {
                                            TechnoClass::Take_Damage(
                                                &raw mut (*infantry),
                                                damage,
                                                0,
                                                1,
                                                0,
                                                true,
                                            )
                                        });
                                    }
                                }
                                i_index.postfix_inc();
                            }
                        }
                        {
                            let mut a_index: i32 = 0;
                            'loop_: while ((a_index)
                                < (unsafe {
                                    DynamicVectorClass_AircraftClass_ptr_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Aircraft_7,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut aircraft: *mut AircraftClass = (unsafe {
                                        DynamicVectorClass_AircraftClass_ptr_::Ptr(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Aircraft_7,
                                            )),
                                            a_index,
                                        )
                                    });
                                    if (!(aircraft).is_null()) && (((*aircraft).Trigger) == (trig))
                                    {
                                        (*aircraft).Trigger = std::ptr::null_mut();
                                        let mut damage: i32 = (*aircraft).Strength;
                                        (unsafe {
                                            TechnoClass::Take_Damage(
                                                &raw mut (*aircraft),
                                                damage,
                                                0,
                                                1,
                                                0,
                                                true,
                                            )
                                        });
                                    }
                                }
                                a_index.postfix_inc();
                            }
                        }
                        {
                            let mut b_index: i32 = 0;
                            'loop_: while ((b_index)
                                < (unsafe {
                                    DynamicVectorClass_BuildingClass_ptr_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Buildings_4,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut building: *mut BuildingClass = (unsafe {
                                        DynamicVectorClass_BuildingClass_ptr_::Ptr(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Buildings_4,
                                            )),
                                            b_index,
                                        )
                                    });
                                    if (!(building).is_null()) && (((*building).Trigger) == (trig))
                                    {
                                        (*building).Trigger = std::ptr::null_mut();
                                        let mut damage: i32 = (*building).Strength;
                                        (unsafe {
                                            TechnoClass::Take_Damage(
                                                &raw mut (*building),
                                                damage,
                                                0,
                                                1,
                                                0,
                                                true,
                                            )
                                        });
                                    }
                                }
                                b_index.postfix_inc();
                            }
                        }
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (success);
    }
}
pub unsafe fn Action_From_Name_58(mut name: *const libc::c_char) -> TActionType {
    if (name).is_null() {
        return (TActionType_TACTION_NONE);
    }
    {
        let mut i: TActionType = TActionType_TACTION_NONE;
        'loop_: while ((i as i32) < (TActionType_TACTION_COUNT as i32)) {
            'for_body: {
                if !((unsafe {
                    stricmp_41(
                        name,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ActionText_52))
                            [(i) as usize],
                    )
                }) != 0)
                {
                    return (i);
                }
            }
            (unsafe {
                let _n: *mut TActionType = &mut i;
                operator_post_inc_51(_n, 0)
            });
        }
    }
    return (TActionType_TACTION_NONE);
}
pub unsafe fn Name_From_Action_48(mut action: TActionType) -> *const libc::c_char {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut ActionText_52))[(action) as usize]);
}
pub unsafe fn Action_Needs_57(mut action: TActionType) -> NeedType {
    'switch: {
        match { (action as i32) } {
            __v if __v == (TActionType_TACTION_1_SPECIAL as i32)
                || __v == (TActionType_TACTION_FULL_SPECIAL as i32) =>
            {
                return (NeedType_NEED_SPECIAL);
            }
            __v if __v == (TActionType_TACTION_FIRE_SALE as i32)
                || __v == (TActionType_TACTION_WIN as i32)
                || __v == (TActionType_TACTION_LOSE as i32)
                || __v == (TActionType_TACTION_ALL_HUNT as i32)
                || __v == (TActionType_TACTION_BEGIN_PRODUCTION as i32)
                || __v == (TActionType_TACTION_AUTOCREATE as i32) =>
            {
                return (NeedType_NEED_HOUSE);
            }
            __v if __v == (TActionType_TACTION_BASE_BUILDING as i32) => {
                return (NeedType_NEED_BOOL);
            }
            __v if __v == (TActionType_TACTION_CREATE_TEAM as i32)
                || __v == (TActionType_TACTION_DESTROY_TEAM as i32)
                || __v == (TActionType_TACTION_REINFORCEMENTS as i32) =>
            {
                return (NeedType_NEED_TEAM);
            }
            __v if __v == (TActionType_TACTION_FORCE_TRIGGER as i32)
                || __v == (TActionType_TACTION_DESTROY_TRIGGER as i32) =>
            {
                return (NeedType_NEED_TRIGGER);
            }
            __v if __v == (TActionType_TACTION_DZ as i32) => {
                return (NeedType_NEED_WAYPOINT);
            }
            __v if __v == (TActionType_TACTION_REVEAL_SOME as i32)
                || __v == (TActionType_TACTION_REVEAL_ZONE as i32) =>
            {
                return (NeedType_NEED_WAYPOINT);
            }
            __v if __v == (TActionType_TACTION_PLAY_MUSIC as i32) => {
                return (NeedType_NEED_THEME);
            }
            __v if __v == (TActionType_TACTION_PLAY_MOVIE as i32) => {
                return (NeedType_NEED_MOVIE);
            }
            __v if __v == (TActionType_TACTION_PLAY_SOUND as i32) => {
                return (NeedType_NEED_SOUND);
            }
            __v if __v == (TActionType_TACTION_PLAY_SPEECH as i32) => {
                return (NeedType_NEED_SPEECH);
            }
            __v if __v == (TActionType_TACTION_TEXT_TRIGGER as i32)
                || __v == (TActionType_TACTION_ADD_TIMER as i32)
                || __v == (TActionType_TACTION_SUB_TIMER as i32)
                || __v == (TActionType_TACTION_SET_TIMER as i32)
                || __v == (TActionType_TACTION_SET_GLOBAL as i32)
                || __v == (TActionType_TACTION_CLEAR_GLOBAL as i32) =>
            {
                return (NeedType_NEED_NUMBER);
            }
            __v if __v == (TActionType_TACTION_PREFERRED_TARGET as i32) => {
                return (NeedType_NEED_QUARRY);
            }
            _ => {
                break 'switch;
            }
        }
    };
    return (NeedType_NEED_NONE);
}
impl CopyAssignableUnsafe for CCPtr_TeamTypeClass_ {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("CCPtr_TeamTypeClass_::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for CCPtr_TriggerTypeClass_ {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("CCPtr_TriggerTypeClass_::copy_assign is never defined")
    }
}
impl DefaultConstructibleUnsafe for CDTimerClass_FrameTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CDTimerClass_FrameTimerClass_::default_constructor is never defined")
    }
}
impl PartiallyOrderedWithUnsafe for ActionChoiceClass {
    unsafe fn greater(this: *const Self, rvalue: *const ActionChoiceClass) -> bool {
        return ((unsafe {
            let _a: *const libc::c_char = (unsafe { ActionChoiceClass::Description(this) });
            let _b: *const libc::c_char =
                (unsafe { ActionChoiceClass::Description(&raw const (*rvalue)) });
            stricmp_41(_a, _b)
        }) > (0));
    }
    unsafe fn less_equal(this: *const Self, rvalue: *const ActionChoiceClass) -> bool {
        return ((((*this).Action as i32) == ((*rvalue).Action as i32))
            || ((unsafe {
                let _a: *const libc::c_char = (unsafe { ActionChoiceClass::Description(this) });
                let _b: *const libc::c_char =
                    (unsafe { ActionChoiceClass::Description(&raw const (*rvalue)) });
                stricmp_41(_a, _b)
            }) < (0)));
    }
    unsafe fn greater_equal(this: *const Self, rvalue: *const ActionChoiceClass) -> bool {
        return ((((*this).Action as i32) == ((*rvalue).Action as i32))
            || ((unsafe {
                let _a: *const libc::c_char = (unsafe { ActionChoiceClass::Description(this) });
                let _b: *const libc::c_char =
                    (unsafe { ActionChoiceClass::Description(&raw const (*rvalue)) });
                stricmp_41(_a, _b)
            }) > (0)));
    }
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
}
impl WeaklyEqualityComparableWithUnsafe for ActionChoiceClass {
    unsafe fn equal(this: *const Self, rvalue: *const ActionChoiceClass) -> bool {
        return (((*this).Action as i32) == ((*rvalue).Action as i32));
    }
    unsafe fn not_equal(this: *const Self, rvalue: *const ActionChoiceClass) -> bool {
        return (((*this).Action as i32) != ((*rvalue).Action as i32));
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr_TeamTypeClass_ {
    unsafe fn equal(this: *const Self, _: *const Self) -> bool {
        unreachable!("CCPtr_TeamTypeClass_::equal is never defined")
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr_TriggerTypeClass_ {
    unsafe fn equal(this: *const Self, other: *const CCPtr_TriggerTypeClass_) -> bool {
        return (((*this).Ptr_) == ((*other).Ptr_));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_15);
    std::cell::LazyCell::force(&*&raw const HouseTable_21);
    std::cell::LazyCell::force(&*&raw const HouseTypeTable_22);
    std::cell::LazyCell::force(&*&raw const SchemeInstance_23);
    std::cell::LazyCell::force(&*&raw const TriggerTable_24);
    std::cell::LazyCell::force(&*&raw const LogicPageInstance_25);
    std::cell::LazyCell::force(&*&raw const TeamTypes_0);
    std::cell::LazyCell::force(&*&raw const TriggerTypes_1);
    std::cell::LazyCell::force(&*&raw const Triggers_3);
    std::cell::LazyCell::force(&*&raw const Buildings_4);
    std::cell::LazyCell::force(&*&raw const Units_5);
    std::cell::LazyCell::force(&*&raw const Infantry_6);
    std::cell::LazyCell::force(&*&raw const Aircraft_7);
    std::cell::LazyCell::force(&*&raw const Map_8);
    std::cell::LazyCell::force(&*&raw const Scen_9);
    std::cell::LazyCell::force(&*&raw const Rule_10);
    std::cell::LazyCell::force(&*&raw const Session_11);
    std::cell::LazyCell::force(&*&raw const Theme_12);
    std::cell::LazyCell::force(&*&raw const GamePalette_13);
    std::cell::LazyCell::force(&*&raw const SeenPage_14);
    std::cell::LazyCell::force(&*&raw const LogicPage_20);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_2);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_16);
    std::cell::LazyCell::force(&*&raw const NewINIFormat_17);
    std::cell::LazyCell::force(&*&raw const TutorialText_18);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_19);
    std::cell::LazyCell::force(&*&raw const ActionText_52);
    std::cell::LazyCell::force(&*&raw const ActionChoices_49);
}
