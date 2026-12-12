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
pub unsafe fn XY_Cell_0(mut x: i32, mut y: i32) -> i32 {
    return ((((x) & (255)) | (((y) & (255)) << (8))) as i32);
}
pub unsafe fn Cell_X_1(mut cell: i32) -> i32 {
    return ((cell) & (255));
}
pub unsafe fn Cell_Y_2(mut cell: i32) -> i32 {
    return (((cell) >> (8)) & (255));
}
pub unsafe fn Coord_X_3(mut coord: i32) -> i16 {
    return ((((coord) & (65535)) as i16) as i16);
}
pub unsafe fn Coord_Y_4(mut coord: i32) -> i16 {
    return (((((coord) >> (16)) & (65535)) as i16) as i16);
}
pub unsafe fn Coord_XCell_5(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_X_3(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_YCell_6(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_Y_4(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_Cell_7(mut coord: i32) -> i32 {
    return (unsafe {
        let _x: i32 = (unsafe { Coord_XCell_5(coord) });
        let _y: i32 = (unsafe { Coord_YCell_6(coord) });
        XY_Cell_0(_x, _y)
    });
}
pub unsafe fn XY_Coord_8(mut x: i16, mut y: i16) -> i32 {
    return (((((y as u16) as i32) << (16)) | ((x as u16) as i32)) as i32);
}
pub unsafe fn Cell_Coord_9(mut cell: i32) -> i32 {
    return (unsafe {
        let _x: i16 = ((((unsafe { Cell_X_1(cell) }) << (8)) + (128)) as i16);
        let _y: i16 = ((((unsafe { Cell_Y_2(cell) }) << (8)) + (128)) as i16);
        XY_Coord_8(_x, _y)
    });
}
pub type anon_10 = i32;
pub const anon_10_HOUSE_NONE: anon_10 = -1;
pub const anon_10_HOUSE_GOOD: anon_10 = 0;
pub const anon_10_HOUSE_BAD: anon_10 = 1;
pub const anon_10_HOUSE_NEUTRAL: anon_10 = 2;
pub const anon_10_HOUSE_JP: anon_10 = 3;
pub const anon_10_HOUSE_MULTI1: anon_10 = 4;
pub const anon_10_HOUSE_MULTI2: anon_10 = 5;
pub const anon_10_HOUSE_MULTI3: anon_10 = 6;
pub const anon_10_HOUSE_MULTI4: anon_10 = 7;
pub const anon_10_HOUSE_MULTI5: anon_10 = 8;
pub const anon_10_HOUSE_MULTI6: anon_10 = 9;
pub const anon_10_HOUSE_COUNT: anon_10 = 10;
pub const anon_10_HOUSE_FIRST: anon_10 = 0;
pub type ScenarioPlayerType = libc::c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioDirType = libc::c_char;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub const ScenarioDirType_SCEN_DIR_WEST: ScenarioDirType = 1;
pub const ScenarioDirType_SCEN_DIR_COUNT: ScenarioDirType = 2;
pub const ScenarioDirType_SCEN_DIR_FIRST: ScenarioDirType = 0;
pub type ScenarioVarType = libc::c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub type anon_11 = i32;
pub const anon_11_THEATER_NONE: anon_11 = -1;
pub const anon_11_THEATER_TEMPERATE: anon_11 = 0;
pub const anon_11_THEATER_WINTER: anon_11 = 1;
pub const anon_11_THEATER_DESERT: anon_11 = 2;
pub const anon_11_THEATER_JUNGLE: anon_11 = 3;
pub const anon_11_THEATER_COUNT: anon_11 = 4;
pub const anon_11_THEATER_FIRST: anon_11 = 0;
pub type anon_13 = i32;
pub const anon_13_SOURCE_NONE: anon_13 = -1;
pub const anon_13_SOURCE_NORTH: anon_13 = 0;
pub const anon_13_SOURCE_EAST: anon_13 = 1;
pub const anon_13_SOURCE_SOUTH: anon_13 = 2;
pub const anon_13_SOURCE_WEST: anon_13 = 3;
pub const anon_13_SOURCE_AIR: anon_13 = 4;
pub const anon_13_SOURCE_COUNT: anon_13 = 5;
pub const anon_13_SOURCE_FIRST: anon_13 = 0;
pub type anon_14 = i32;
pub const anon_14_EVENT_NONE: anon_14 = -1;
pub const anon_14_EVENT_FIRST: anon_14 = 0;
pub const anon_14_EVENT_CREDITS: anon_14 = 1;
pub const anon_14_EVENT_TIME: anon_14 = 2;
pub const anon_14_EVENT_UNUSED: anon_14 = 3;
pub const anon_14_EVENT_COUNT: anon_14 = 4;
pub type LandTypeEnum = u32;
pub const LandTypeEnum_LAND_CLEAR: LandTypeEnum = 0;
pub const LandTypeEnum_LAND_WATER: LandTypeEnum = 1;
pub const LandTypeEnum_LAND_TIBERIUM: LandTypeEnum = 2;
pub const LandTypeEnum_LAND_ROCK: LandTypeEnum = 3;
pub const LandTypeEnum_LAND_WALL: LandTypeEnum = 4;
pub const LandTypeEnum_LAND_BEACH: LandTypeEnum = 5;
pub const LandTypeEnum_LAND_ROUGH: LandTypeEnum = 6;
pub const LandTypeEnum_LAND_RIVER: LandTypeEnum = 7;
pub const LandTypeEnum_LAND_COUNT: LandTypeEnum = 8;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GroundInfo {
    pub Color: i32,
}
impl DefaultConstructibleUnsafe for GroundInfo {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Color).write(0);
    }
}
impl Default for GroundInfo {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GroundInfo = <GroundInfo>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub IniName: [libc::c_char; 32],
    pub Suffix: [libc::c_char; 16],
    pub Color: i32,
    pub House: i32,
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Suffix).write([(0 as libc::c_char); 16]);
        (&raw mut (*this).Color).write(0);
        (&raw mut (*this).House).write((anon_10_HOUSE_NONE as i32));
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
        (*this).Suffix[(0) as usize] = ('\0' as libc::c_char);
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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
pub struct HouseClass {
    pub Idx: i32,
    pub Class: *const HouseTypeClass,
    pub IsHuman: bool,
    pub Credits: i32,
    pub Edge: i32,
}
impl HouseClass {
    pub unsafe fn construct_1(this: *mut Self, mut house: i32) {
        (&raw mut (*this).Idx).write((house as i32));
        (&raw mut (*this).Class).write(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))
                [((house) + (1)) as usize] as *mut HouseTypeClass)
                .cast_const(),
        );
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).Edge).write((anon_13_SOURCE_NONE as i32));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .HouseCtorCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastHouseCtorIdx =
            (house as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HousePtrs_21))[((house) + (1)) as usize] =
            this;
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).Edge).write((anon_13_SOURCE_NONE as i32));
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub Idx: i32,
    pub IniName: [libc::c_char; 9],
}
impl TeamTypeClass {
    pub unsafe fn INI_Name() -> *const libc::c_char {
        return c"TeamTypes".as_ptr();
    }
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
pub type TriggerClass_ActionType = libc::c_char;
pub const TriggerClass_ActionType_ACTION_NONE: TriggerClass_ActionType = -1;
pub const TriggerClass_ActionType_ACTION_FIRST: TriggerClass_ActionType = 0;
pub const TriggerClass_ActionType_ACTION_1: TriggerClass_ActionType = 1;
pub const TriggerClass_ActionType_ACTION_2: TriggerClass_ActionType = 2;
pub const TriggerClass_ActionType_ACTION_3: TriggerClass_ActionType = 3;
pub const TriggerClass_ActionType_ACTION_4: TriggerClass_ActionType = 4;
pub const TriggerClass_ActionType_ACTION_COUNT: TriggerClass_ActionType = 5;
pub type TriggerClass_PersistantType = libc::c_char;
pub const TriggerClass_PersistantType_VOLATILE: TriggerClass_PersistantType = 0;
pub const TriggerClass_PersistantType_SEMIPERSISTANT: TriggerClass_PersistantType = 1;
pub const TriggerClass_PersistantType_PERSISTANT: TriggerClass_PersistantType = 2;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub Idx: i32,
    pub IniName: [libc::c_char; 32],
    pub Event: i32,
    pub Action: TriggerClass_ActionType,
    pub Data: i32,
    pub House: i32,
    pub Team: *mut TeamTypeClass,
    pub IsPersistant: TriggerClass_PersistantType,
}
impl TriggerClass {
    pub unsafe fn Get_Name(this: *const Self) -> *const libc::c_char {
        return (*this).IniName.as_ptr();
    }
    pub unsafe fn INI_Name() -> *const libc::c_char {
        return c"Triggers".as_ptr();
    }
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Event).write((anon_14_EVENT_NONE as i32));
        (&raw mut (*this).Action).write(TriggerClass_ActionType_ACTION_NONE);
        (&raw mut (*this).Data).write(0);
        (&raw mut (*this).House).write((anon_10_HOUSE_NONE as i32));
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).IsPersistant).write(TriggerClass_PersistantType_VOLATILE);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
pub struct TriggersClass {
    pub Count_: i32,
    pub Items: [*mut TriggerClass; 16],
}
impl TriggersClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut TriggerClass {
        return (*this).Items[(index) as usize];
    }
}
impl DefaultConstructibleUnsafe for TriggersClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
    }
}
impl Default for TriggersClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggersClass = <TriggersClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    pub Items: [*mut TriggerClass; 16],
    pub Count_: i32,
}
impl DynamicVectorClass_TriggerClass_ptr_ {
    pub unsafe fn Add(this: *mut Self, mut item: *mut TriggerClass) {
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .DynVecClearCalls
            .postfix_inc();
        (*this).Count_ = 0;
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_TriggerClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).Count_).write(0);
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
pub struct DynamicVectorClass_char_ptr_ {
    pub Items: [*mut libc::c_char; 16],
    pub Count_: i32,
}
impl DynamicVectorClass_char_ptr_ {
    pub unsafe fn Add(this: *mut Self, mut item: *mut libc::c_char) {
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .DynVecClearCalls
            .postfix_inc();
        (*this).Count_ = 0;
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_char_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for DynamicVectorClass_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_char_ptr_ =
                    <DynamicVectorClass_char_ptr_>::zero_init();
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
    pub Color: i32,
}
impl DefaultConstructibleUnsafe for RemapControlType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Shadow).write(0);
        (&raw mut (*this).Color).write(0);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub Idx: i32,
    pub OwnerHouse: i32,
}
impl ObjectClass {
    pub unsafe fn Owner(this: *const Self) -> i32 {
        return (*this).OwnerHouse;
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).OwnerHouse).write((anon_10_HOUSE_NONE as i32));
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
pub struct TerrainTypeClass {
    pub Theater: u8,
}
impl DefaultConstructibleUnsafe for TerrainTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Theater).write(0_u8);
    }
}
impl Default for TerrainTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainClass {
    pub Idx: i32,
    pub Class: *mut TerrainTypeClass,
}
impl DefaultConstructibleUnsafe for TerrainClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = <TerrainClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateTypeClass {
    pub Theater: u8,
}
impl DefaultConstructibleUnsafe for TemplateTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Theater).write(0_u8);
    }
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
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
pub struct OverlayTypeClass {}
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
pub struct UnitTypeClass {}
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
pub struct InfantryTypeClass {}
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
pub struct BuildingTypeClass {}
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
pub struct BulletTypeClass {}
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
pub struct AnimTypeClass {}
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
pub struct AircraftTypeClass {}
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub TType: i32,
    pub TIcon: i32,
    pub IsWaypoint: i32,
    pub LandTypeVal: i32,
    pub Occupier: *mut ObjectClass,
    pub Terrain: *mut TerrainClass,
}
impl CellClass {
    pub unsafe fn Cell_Occupier(this: *mut Self) -> *mut ObjectClass {
        return (*this).Occupier;
    }
    pub unsafe fn Land_Type(this: *mut Self) -> i32 {
        return (*this).LandTypeVal;
    }
    pub unsafe fn Cell_Terrain(this: *mut Self) -> *mut TerrainClass {
        return (*this).Terrain;
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TType).write(-1_i32);
        (&raw mut (*this).TIcon).write(0);
        (&raw mut (*this).IsWaypoint).write(0);
        (&raw mut (*this).LandTypeVal).write(0);
        (&raw mut (*this).Occupier).write(std::ptr::null_mut());
        (&raw mut (*this).Terrain).write(std::ptr::null_mut());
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
pub struct CCFileClass {
    pub NameBuf: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NameBuf).write([(0 as libc::c_char); 64]);
        (*this).NameBuf[(0) as usize] = ('\0' as libc::c_char);
    }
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
pub struct SurfacesType {
    pub SurfacesRestored: bool,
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
pub struct TDFileTag {
    pub Dummy: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GadgetClass {
    pub Id: i32,
    pub OnOff: i32,
}
impl GadgetClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {}
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: bool) {}
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).OnOff).write(0);
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = <GadgetClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
}
impl DefaultConstructibleUnsafe for ControlClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
    }
}
impl Default for ControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ControlClass = <ControlClass>::zero_init();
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
pub struct TextButtonClass {
    pub ButtonId: i32,
    pub TextId: i32,
    pub TextHash: i64,
}
impl TextButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut text: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(text);
        (&raw mut (*this).TextHash).write(0_i64);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TextButtonCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: i32,
        mut text: *const libc::c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(-1_i32);
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr_27(text) }));
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TextButtonCtorCalls
            .postfix_inc();
    }
}
pub type EditClass_EditType = u32;
pub const EditClass_EditType_ALPHANUMERIC: EditClass_EditType = 0;
pub const EditClass_EditType_NUMERIC: EditClass_EditType = 1;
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
pub struct EditClass {
    pub ButtonId: i32,
    pub Kind: i32,
    pub Buf: *mut libc::c_char,
}
impl EditClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut buf: *mut libc::c_char,
        mut len: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut kind: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).Kind).write(kind);
        (&raw mut (*this).Buf).write(buf);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .EditCtorCalls
            .postfix_inc();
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
pub struct ListClass {
    pub Items: [*const libc::c_char; 64],
    pub Count_: i32,
    pub SelectedIndex: i32,
    pub Tabs: [i32; 4],
}
impl ListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: i32,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).Items).write([std::ptr::null(); 64]);
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).Tabs).write([0_i32; 4]);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Tabs[(0) as usize] = {
            (*this).Tabs[(1) as usize] = {
                (*this).Tabs[(2) as usize] = {
                    (*this).Tabs[(3) as usize] = 0;
                    (*this).Tabs[(3) as usize]
                };
                (*this).Tabs[(2) as usize]
            };
            (*this).Tabs[(1) as usize]
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .ListCtorCalls
            .postfix_inc();
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
}
impl Default for ListClass {
    fn default() -> Self {
        unsafe { <ListClass>::zero_init() }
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
pub struct CheckListClass {
    pub Items: [*const libc::c_char; 32],
    pub Count_: i32,
    pub SelectedIndex: i32,
    pub CheckedMask: i32,
    pub CheckedMaskOverride: i32,
    pub Tabs: [i32; 4],
}
impl CheckListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: i32,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).Items).write([std::ptr::null(); 32]);
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).CheckedMask).write(0);
        (&raw mut (*this).CheckedMaskOverride).write(0_i32);
        (&raw mut (*this).Tabs).write([0_i32; 4]);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Tabs[(0) as usize] = {
            (*this).Tabs[(1) as usize] = {
                (*this).Tabs[(2) as usize] = {
                    (*this).Tabs[(3) as usize] = 0;
                    (*this).Tabs[(3) as usize]
                };
                (*this).Tabs[(2) as usize]
            };
            (*this).Tabs[(1) as usize]
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .CheckListCtorCalls
            .postfix_inc();
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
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
pub struct GraphicBufferClass {}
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
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
impl DefaultConstructibleUnsafe for KeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MouseQX).write(0);
        (&raw mut (*this).MouseQY).write(0);
    }
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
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
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MouseClass {
    pub TacticalCoord: i32,
    pub Scenario: i32,
    pub ScenPlayer: ScenarioPlayerType,
    pub ScenDir: ScenarioDirType,
    pub ScenVar: ScenarioVarType,
    pub ScenarioName: [libc::c_char; 64],
    pub Waypoint: [i32; 28],
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TacticalCoord).write(0);
        (&raw mut (*this).Scenario).write(0);
        (&raw mut (*this).ScenPlayer).write(ScenarioPlayerType_SCEN_PLAYER_GDI);
        (&raw mut (*this).ScenDir).write(ScenarioDirType_SCEN_DIR_WEST);
        (&raw mut (*this).ScenVar).write(ScenarioVarType_SCEN_VAR_A);
        (&raw mut (*this).ScenarioName).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Waypoint).write([0_i32; 28]);
        (*this).ScenarioName[(0) as usize] = ('\0' as libc::c_char);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (28)) {
                'for_body: {
                    (*this).Waypoint[(i) as usize] = -1_i32;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = <MouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapEditClass {
    pub Changed: i32,
    pub CurTrigger: *mut TriggerClass,
    pub CurTeam: *mut TeamTypeClass,
    pub LastHouse: i32,
}
impl DefaultConstructibleUnsafe for MapEditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Changed).write(0);
        (&raw mut (*this).CurTrigger).write(std::ptr::null_mut());
        (&raw mut (*this).CurTeam).write(std::ptr::null_mut());
        (&raw mut (*this).LastHouse).write((anon_10_HOUSE_GOOD as i32));
    }
}
impl Default for MapEditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapEditClass = <MapEditClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseClass {
    pub House: i32,
}
impl DefaultConstructibleUnsafe for BaseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write((anon_10_HOUSE_NONE as i32));
    }
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = <BaseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PaletteClass {
    pub Dummy: i32,
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Dummy).write(0);
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = <PaletteClass>::zero_init();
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
pub struct CCMessageBoxClass {}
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
pub struct MapeddlgTdStubRecord {
    pub NewTriggerFails: i32,
    pub NewCalls: i32,
    pub DeleteCalls: i32,
    pub RemoveTriggerCalls: i32,
    pub EditTriggerResultUnused: i32,
    pub FillInCalls: i32,
    pub LastFillInNameHash: i64,
    pub FillInHouse: i32,
    pub FillInEvent: i32,
    pub FillInAction: i32,
    pub NameFromEventCalls: i32,
    pub NameFromActionCalls: i32,
    pub EventFromNameCalls: i32,
    pub EventNeedDataMask: i32,
    pub EventNeedHouseMask: i32,
    pub EventNeedObjectMask: i32,
    pub ActionNeedTeamMask: i32,
    pub HouseTriggersAddCalls: i32,
    pub DynVecAddCalls: i32,
    pub DynVecClearCalls: i32,
    pub MessageBoxCalls: i32,
    pub MessageBoxResult: i32,
    pub LastMessage: [libc::c_char; 128],
    pub HouseCtorCalls: i32,
    pub LastHouseCtorIdx: i32,
    pub HouseAsPointerCalls: i32,
    pub LastHouseArg: i32,
    pub ClearScenarioCalls: i32,
    pub InitClearCalls: i32,
    pub FillInDataCalls: i32,
    pub ReadIniCalls: i32,
    pub ReadIniResult: i32,
    pub LastReadIniHash: i64,
    pub WriteIniCalls: i32,
    pub LastWriteIniHash: i64,
    pub SetScenarioNameCalls: i32,
    pub LastSetScenNum: i32,
    pub LastSetScenPlayer: i32,
    pub LastSetScenDir: i32,
    pub LastSetScenVar: i32,
    pub InitTheaterCalls: i32,
    pub LastInitTheater: i32,
    pub TypeInitCalls: i32,
    pub TerrainDeleteCalls: i32,
    pub LastDeletedTerrainIdx: i32,
    pub TemplateAsRefCalls: i32,
    pub LockCalls: i32,
    pub UnlockCalls: i32,
    pub DrawRectCalls: i32,
    pub LastRectX1: i32,
    pub LastRectY1: i32,
    pub LastRectX2: i32,
    pub LastRectY2: i32,
    pub LastRectColor: i32,
    pub FillRectCalls: i32,
    pub LastFillX1: i32,
    pub LastFillY1: i32,
    pub LastFillX2: i32,
    pub LastFillY2: i32,
    pub LastFillColor: i32,
    pub PutPixelCalls: i32,
    pub LastPutPixelX: i32,
    pub LastPutPixelY: i32,
    pub LastPutPixelColor: i32,
    pub DrawLineCalls: i32,
    pub DialogBoxCalls: i32,
    pub LastBoxX: i32,
    pub LastBoxY: i32,
    pub LastBoxW: i32,
    pub LastBoxH: i32,
    pub DrawCaptionCalls: i32,
    pub LastCaptionText: i32,
    pub FancyCalls: i32,
    pub LastFancyTextHash: i64,
    pub LastFancyX: i32,
    pub LastFancyY: i32,
    pub LastFancyFore: i32,
    pub LastFancyBack: i32,
    pub LastFancyFlags: i32,
    pub SetLogicPageCalls: i32,
    pub HidClearCalls: i32,
    pub FlagRedrawCalls: i32,
    pub FlagCellCalls: i32,
    pub LastFlagCell: i32,
    pub RenderCalls: i32,
    pub CallBackCalls: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub InputSeq: [i32; 32],
    pub InputSeqLen: i32,
    pub InputPos: i32,
    pub InputCalls: i32,
    pub TextButtonCtorCalls: i32,
    pub EditCtorCalls: i32,
    pub ListCtorCalls: i32,
    pub CheckListCtorCalls: i32,
    pub AddTailCalls: i32,
    pub AddItemCalls: i32,
    pub LastAddItemHash: i64,
    pub RemoveItemCalls: i32,
    pub GetItemCalls: i32,
    pub CheckItemCalls: i32,
    pub IsCheckedCalls: i32,
    pub CheckedMask: i32,
    pub CheckedMaskOverride: i32,
    pub SetTabsCalls: i32,
    pub LastTabs: [i32; 4],
    pub ZapCalls: i32,
    pub DrawAllCalls: i32,
    pub FlagListRedrawCalls: i32,
    pub TurnOnCalls: i32,
    pub TurnOffCalls: i32,
    pub SetSelectedIndexCalls: i32,
    pub LastSelectedIndex: i32,
    pub ListIndexOverride: i32,
    pub SetTextCalls: i32,
    pub GetTextCalls: i32,
    pub SetHouseButtonsCalls: i32,
    pub LastHouseButtonsHouse: i32,
    pub LastHouseButtonsBase: i32,
    pub HandleTeamsCalls: i32,
    pub FileAvailableResult: i32,
    pub FileReadCalls: i32,
    pub FileCloseCalls: i32,
    pub LastFileNameHash: i64,
    pub IniGetStringCalls: i32,
    pub FopenCalls: i32,
    pub FopenResult: i32,
    pub FcloseCalls: i32,
    pub BuildMPlayerIDCalls: i32,
    pub LastBuildMPlayerArg: i32,
    pub BuildMPlayerIDResult: i32,
    pub SetPaletteCalls: i32,
    pub SetTacticalCalls: i32,
    pub LastTacticalCoord: i64,
    pub SurfacesSet: i32,
}
impl Default for MapeddlgTdStubRecord {
    fn default() -> Self {
        unsafe {
            MapeddlgTdStubRecord {
                NewTriggerFails: 0_i32,
                NewCalls: 0_i32,
                DeleteCalls: 0_i32,
                RemoveTriggerCalls: 0_i32,
                EditTriggerResultUnused: 0_i32,
                FillInCalls: 0_i32,
                LastFillInNameHash: 0_i64,
                FillInHouse: 0_i32,
                FillInEvent: 0_i32,
                FillInAction: 0_i32,
                NameFromEventCalls: 0_i32,
                NameFromActionCalls: 0_i32,
                EventFromNameCalls: 0_i32,
                EventNeedDataMask: 0_i32,
                EventNeedHouseMask: 0_i32,
                EventNeedObjectMask: 0_i32,
                ActionNeedTeamMask: 0_i32,
                HouseTriggersAddCalls: 0_i32,
                DynVecAddCalls: 0_i32,
                DynVecClearCalls: 0_i32,
                MessageBoxCalls: 0_i32,
                MessageBoxResult: 0_i32,
                LastMessage: [(0 as libc::c_char); 128],
                HouseCtorCalls: 0_i32,
                LastHouseCtorIdx: 0_i32,
                HouseAsPointerCalls: 0_i32,
                LastHouseArg: 0_i32,
                ClearScenarioCalls: 0_i32,
                InitClearCalls: 0_i32,
                FillInDataCalls: 0_i32,
                ReadIniCalls: 0_i32,
                ReadIniResult: 0_i32,
                LastReadIniHash: 0_i64,
                WriteIniCalls: 0_i32,
                LastWriteIniHash: 0_i64,
                SetScenarioNameCalls: 0_i32,
                LastSetScenNum: 0_i32,
                LastSetScenPlayer: 0_i32,
                LastSetScenDir: 0_i32,
                LastSetScenVar: 0_i32,
                InitTheaterCalls: 0_i32,
                LastInitTheater: 0_i32,
                TypeInitCalls: 0_i32,
                TerrainDeleteCalls: 0_i32,
                LastDeletedTerrainIdx: 0_i32,
                TemplateAsRefCalls: 0_i32,
                LockCalls: 0_i32,
                UnlockCalls: 0_i32,
                DrawRectCalls: 0_i32,
                LastRectX1: 0_i32,
                LastRectY1: 0_i32,
                LastRectX2: 0_i32,
                LastRectY2: 0_i32,
                LastRectColor: 0_i32,
                FillRectCalls: 0_i32,
                LastFillX1: 0_i32,
                LastFillY1: 0_i32,
                LastFillX2: 0_i32,
                LastFillY2: 0_i32,
                LastFillColor: 0_i32,
                PutPixelCalls: 0_i32,
                LastPutPixelX: 0_i32,
                LastPutPixelY: 0_i32,
                LastPutPixelColor: 0_i32,
                DrawLineCalls: 0_i32,
                DialogBoxCalls: 0_i32,
                LastBoxX: 0_i32,
                LastBoxY: 0_i32,
                LastBoxW: 0_i32,
                LastBoxH: 0_i32,
                DrawCaptionCalls: 0_i32,
                LastCaptionText: 0_i32,
                FancyCalls: 0_i32,
                LastFancyTextHash: 0_i64,
                LastFancyX: 0_i32,
                LastFancyY: 0_i32,
                LastFancyFore: 0_i32,
                LastFancyBack: 0_i32,
                LastFancyFlags: 0_i32,
                SetLogicPageCalls: 0_i32,
                HidClearCalls: 0_i32,
                FlagRedrawCalls: 0_i32,
                FlagCellCalls: 0_i32,
                LastFlagCell: 0_i32,
                RenderCalls: 0_i32,
                CallBackCalls: 0_i32,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                InputSeq: [0_i32; 32],
                InputSeqLen: 0_i32,
                InputPos: 0_i32,
                InputCalls: 0_i32,
                TextButtonCtorCalls: 0_i32,
                EditCtorCalls: 0_i32,
                ListCtorCalls: 0_i32,
                CheckListCtorCalls: 0_i32,
                AddTailCalls: 0_i32,
                AddItemCalls: 0_i32,
                LastAddItemHash: 0_i64,
                RemoveItemCalls: 0_i32,
                GetItemCalls: 0_i32,
                CheckItemCalls: 0_i32,
                IsCheckedCalls: 0_i32,
                CheckedMask: 0_i32,
                CheckedMaskOverride: 0_i32,
                SetTabsCalls: 0_i32,
                LastTabs: [0_i32; 4],
                ZapCalls: 0_i32,
                DrawAllCalls: 0_i32,
                FlagListRedrawCalls: 0_i32,
                TurnOnCalls: 0_i32,
                TurnOffCalls: 0_i32,
                SetSelectedIndexCalls: 0_i32,
                LastSelectedIndex: 0_i32,
                ListIndexOverride: 0_i32,
                SetTextCalls: 0_i32,
                GetTextCalls: 0_i32,
                SetHouseButtonsCalls: 0_i32,
                LastHouseButtonsHouse: 0_i32,
                LastHouseButtonsBase: 0_i32,
                HandleTeamsCalls: 0_i32,
                FileAvailableResult: 0_i32,
                FileReadCalls: 0_i32,
                FileCloseCalls: 0_i32,
                LastFileNameHash: 0_i64,
                IniGetStringCalls: 0_i32,
                FopenCalls: 0_i32,
                FopenResult: 0_i32,
                FcloseCalls: 0_i32,
                BuildMPlayerIDCalls: 0_i32,
                LastBuildMPlayerArg: 0_i32,
                BuildMPlayerIDResult: 0_i32,
                SetPaletteCalls: 0_i32,
                SetTacticalCalls: 0_i32,
                LastTacticalCoord: 0_i64,
                SurfacesSet: 0_i32,
            }
        }
    }
}
pub static mut record_20: std::cell::LazyCell<MapeddlgTdStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <MapeddlgTdStubRecord>::default() });
pub static mut HouseTypeTable_19: std::cell::LazyCell<[HouseTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HousePtrs_21: std::cell::LazyCell<[*mut HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
pub static mut HouseTable_39: std::cell::LazyCell<[HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TriggerTable_40: std::cell::LazyCell<[TriggerClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TriggerClass = <TriggerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TeamTable_41: std::cell::LazyCell<[TeamTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut ObjectTable_42: std::cell::LazyCell<[ObjectClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: ObjectClass = <ObjectClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TerrainTable_43: std::cell::LazyCell<[TerrainClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TerrainClass = <TerrainClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TerrainTypeTable_44: std::cell::LazyCell<[TerrainTypeClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TemplateTable_45: std::cell::LazyCell<[TemplateTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut KeyboardInstance_46: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPageInstance_47: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut messageBox_48: std::cell::LazyCell<CCMessageBoxClass> =
    std::cell::LazyCell::new(|| unsafe { <CCMessageBoxClass>::default() });
pub static mut SeenBuffStorage_49: std::cell::LazyCell<[libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 8] });
pub static mut IniText_50: std::cell::LazyCell<[libc::c_char; 8192]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 8192] });
pub static mut FileInstance_51: std::cell::LazyCell<TDFileTag> =
    std::cell::LazyCell::new(|| unsafe { <TDFileTag>::default() });
pub static mut FancyTextBuf_52: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 64] });
pub static mut PlayerPtr_22: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Triggers_23: std::cell::LazyCell<TriggersClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TriggersClass = <TriggersClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CellTable_25: std::cell::LazyCell<[CellClass; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HouseTriggers_24: std::cell::LazyCell<[DynamicVectorClass_TriggerClass_ptr_; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                <DynamicVectorClass_TriggerClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HiddenPage_28: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut LogicPage_29: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_47))
            as *mut GraphicViewPortClass)
    });
pub static mut SeenBuff_30: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuffStorage_49)).as_mut_ptr()
            as *mut ::libc::c_void)
    });
pub static mut _Kbd_31: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_46))
            as *mut KeyboardClass)
    });
pub static mut ColorRemaps_53: std::cell::LazyCell<[RemapControlType; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut Ground_15: std::cell::LazyCell<[GroundInfo; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: GroundInfo = <GroundInfo>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut GamePalette_38: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Base_37: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BaseClass = <BaseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Theater_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (anon_11_THEATER_TEMPERATE as i32) });
pub static mut BuildLevel_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MPlayerLocalID_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MPlayerCount_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut AllSurfaces_26: std::cell::LazyCell<SurfacesType> =
    std::cell::LazyCell::new(|| unsafe { <SurfacesType>::default() });
pub static mut ScenarioInit_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellX_33: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellY_34: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellWidth_35: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut MapCellHeight_36: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub unsafe fn hash_cstr_27(mut s: *const libc::c_char) -> i64 {
    let mut h: u64 = 5381_u64;
    if !(s).is_null() {
        {
            let mut p: *const u8 = (s as *const u8);
            'loop_: while ((*p) != 0) {
                'for_body: {
                    h = ((h).wrapping_mul(33_u64)).wrapping_add(((*p) as u64));
                }
                p.postfix_inc();
            }
        }
    }
    return (h as i64);
}
impl HouseClass {}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .HouseAsPointerCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastHouseArg = (house as i32);
        if ((house) < (anon_10_HOUSE_FIRST as i32)) || ((house) >= (anon_10_HOUSE_COUNT as i32)) {
            return std::ptr::null_mut();
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut HousePtrs_21))
            [((house) + (1)) as usize];
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: i32) -> *const HouseTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))
            [((house) + (1)) as usize];
    }
}
impl HouseTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> i32 {
        if !(!(name).is_null()) {
            return (anon_10_HOUSE_NONE as i32);
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))
                        [(i) as usize]
                        .Suffix[(0) as usize]
                        != 0)
                        && ((libc::strcmp(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))
                                [(i) as usize]
                                .Suffix
                                .as_mut_ptr())
                            .cast_const(),
                            name,
                        )) == (0))
                    {
                        return (((i) - (1)) as i32);
                    }
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))
                        [(i) as usize]
                        .IniName[(0) as usize]
                        != 0)
                        && ((libc::strcmp(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))
                                [(i) as usize]
                                .IniName
                                .as_mut_ptr())
                            .cast_const(),
                            name,
                        )) == (0))
                    {
                        return (((i) - (1)) as i32);
                    }
                }
                i.postfix_inc();
            }
        }
        return (anon_10_HOUSE_NONE as i32);
    }
}
impl TriggerClass {
    pub unsafe fn operator_new(mut size: usize) -> *mut ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .NewCalls
            .postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).NewTriggerFails != 0) {
            return std::ptr::null_mut();
        }
        let mut ptr: *mut ::libc::c_void = libcc2rs::malloc_unsafe(size);
        if !(ptr).is_null() {
            {
                let byte_0 = ptr as *mut u8;
                for offset in 0..size {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ptr
            };
        }
        return ptr;
    }
}
impl TriggerClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .DeleteCalls
            .postfix_inc();
        if !(!(ptr).is_null()) {
            return;
        }
        let mut off: i64 = ((((ptr as *const libc::c_char) as usize
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_40)).as_mut_ptr()
                as *const libc::c_char) as usize)
            / ::std::mem::size_of::<libc::c_char>()) as i64);
        let mut sz: i64 = (::std::mem::size_of::<TriggerClass>() as i64);
        if (((off) >= (0_i64)) && ((off) < ((16_i64) * (sz)))) && (((off) % (sz)) == (0_i64)) {
            return;
        }
        libcc2rs::free_unsafe(ptr);
    }
}
impl TriggerClass {
    pub unsafe fn Set_Name(this: *mut Self, mut name: *const libc::c_char) {
        (unsafe {
            libc::snprintf(
                (*this).IniName.as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(name).is_null() {
                    name
                } else {
                    c"".as_ptr()
                }),
            )
        });
    }
}
impl TriggerClass {
    pub unsafe fn Remove(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .RemoveTriggerCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)).Count_))
            {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)).Items
                        [(i) as usize])
                        == (this))
                    {
                        {
                            let mut j: i32 = i;
                            'loop_: while (((j) + (1))
                                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23))
                                    .Count_))
                            {
                                'for_body: {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23))
                                        .Items[(j) as usize] = (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Triggers_23,
                                    ))
                                    .Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23))
                            .Count_
                            .postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl TriggerClass {
    pub unsafe fn Fill_In(
        this: *mut Self,
        mut name: *mut libc::c_char,
        mut entry: *mut libc::c_char,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .FillInCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFillInNameHash =
            (unsafe { hash_cstr_27((name).cast_const()) });
        if !(name).is_null() {
            (unsafe {
                libc::snprintf(
                    (*this).IniName.as_mut_ptr() as *mut libc::c_char,
                    ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
                    c"%s".as_ptr() as *const libc::c_char,
                    (name),
                )
            });
        }
        (*this).House =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).FillInHouse as i32);
        (*this).Event =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).FillInEvent as i32);
        (*this).Action = (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).FillInAction)
            as TriggerClass_ActionType);
    }
}
pub static mut EventNames_54: std::cell::LazyCell<[*const libc::c_char; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"Event0".as_ptr(),
            c"Credits".as_ptr(),
            c"Time".as_ptr(),
            c"Unused".as_ptr(),
        ]
    });
pub static mut ActionNames_55: std::cell::LazyCell<[*const libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"Action0".as_ptr(),
            c"Action1".as_ptr(),
            c"Action2".as_ptr(),
            c"Action3".as_ptr(),
            c"Action4".as_ptr(),
        ]
    });
impl TriggerClass {
    pub unsafe fn Name_From_Event(mut event: i32) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .NameFromEventCalls
            .postfix_inc();
        if ((event) < (0)) || ((event) >= (anon_14_EVENT_COUNT as i32)) {
            return c"".as_ptr();
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EventNames_54))[(event) as usize];
    }
}
impl TriggerClass {
    pub unsafe fn Name_From_Action(mut action: TriggerClass_ActionType) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .NameFromActionCalls
            .postfix_inc();
        if ((action as i32) < (0))
            || ((action as i32) >= (TriggerClass_ActionType_ACTION_COUNT as i32))
        {
            return c"".as_ptr();
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ActionNames_55))[(action) as usize];
    }
}
impl TriggerClass {
    pub unsafe fn Event_From_Name(mut name: *const libc::c_char) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .EventFromNameCalls
            .postfix_inc();
        if !(!(name).is_null()) {
            return (anon_14_EVENT_NONE as i32);
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (anon_14_EVENT_COUNT as i32)) {
                'for_body: {
                    if ((libc::strcmp(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut EventNames_54))
                            [(i) as usize],
                        name,
                    )) == (0))
                    {
                        return (i as i32);
                    }
                }
                i.postfix_inc();
            }
        }
        return (anon_14_EVENT_NONE as i32);
    }
}
impl TriggerClass {
    pub unsafe fn Event_Need_Data(mut event: i32) -> bool {
        if ((event) < (0)) || ((event) >= (31)) {
            return false;
        }
        return ((((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).EventNeedDataMask)
            & ((1) << (event)))
            != (0));
    }
}
impl TriggerClass {
    pub unsafe fn Event_Need_House(mut event: i32) -> bool {
        if ((event) < (0)) || ((event) >= (31)) {
            return false;
        }
        return ((((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .EventNeedHouseMask)
            & ((1) << (event)))
            != (0));
    }
}
impl TriggerClass {
    pub unsafe fn Event_Need_Object(mut event: i32) -> bool {
        if ((event) < (0)) || ((event) >= (31)) {
            return false;
        }
        return ((((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .EventNeedObjectMask)
            & ((1) << (event)))
            != (0));
    }
}
impl TriggerClass {
    pub unsafe fn Action_Need_Team(mut action: TriggerClass_ActionType) -> bool {
        if ((action as i32) < (0)) || ((action as i32) >= (31)) {
            return false;
        }
        return ((((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .ActionNeedTeamMask)
            & ((1) << (action as i32)))
            != (0));
    }
}
impl TeamTypeClass {
    pub unsafe fn Fill_In(
        this: *mut Self,
        mut name: *mut libc::c_char,
        mut entry: *mut libc::c_char,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .FillInCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFillInNameHash =
            (unsafe { hash_cstr_27((name).cast_const()) });
        if !(name).is_null() {
            (unsafe {
                libc::snprintf(
                    (*this).IniName.as_mut_ptr() as *mut libc::c_char,
                    ::std::mem::size_of::<[libc::c_char; 9]>() as usize,
                    c"%s".as_ptr() as *const libc::c_char,
                    (name),
                )
            });
        }
    }
}
impl TerrainClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TerrainDeleteCalls
            .postfix_inc();
        if !(ptr).is_null() {
            let mut off: i64 = ((((ptr as *const libc::c_char) as usize
                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_43)).as_mut_ptr()
                    as *const libc::c_char) as usize)
                / ::std::mem::size_of::<libc::c_char>()) as i64);
            let mut sz: i64 = (::std::mem::size_of::<TerrainClass>() as i64);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastDeletedTerrainIdx =
                if ((((off) >= (0_i64)) && ((off) < ((8_i64) * (sz))))
                    && (((off) % (sz)) == (0_i64)))
                {
                    (((off) / (sz)) as i32)
                } else {
                    -2_i32
                };
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastDeletedTerrainIdx =
                -1_i32;
        }
    }
}
impl TemplateTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TemplateTypeClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TemplateAsRefCalls
            .postfix_inc();
        if ((id) < (0)) || ((id) >= (16)) {
            id = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTable_45))[(id) as usize];
    }
}
pub unsafe fn Init_Theater_56(mut theater: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .InitTheaterCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastInitTheater = (theater as i32);
}
impl TerrainTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl TemplateTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl OverlayTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl UnitTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl InfantryTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl BuildingTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl BulletTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl AnimTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl AircraftTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        if ((cell) < (0)) || ((cell) >= (256)) {
            cell = 0;
        }
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_25))
            [(cell) as usize];
    }
}
impl GadgetClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TurnOnCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .TurnOffCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Zap(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .ZapCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .FlagListRedrawCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .DrawAllCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .InputCalls
            .postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).InputPos)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).InputSeqLen))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).InputSeq
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
                    .InputPos
                    .postfix_inc()) as usize];
        }
        return 27;
    }
}
impl GadgetClass {
    pub unsafe fn Add_Tail(this: *mut Self, gadget: *mut GadgetClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .AddTailCalls
            .postfix_inc();
    }
}
impl TextButtonClass {}
impl TextButtonClass {}
impl EditClass {}
impl EditClass {
    pub unsafe fn Set_Text(this: *mut Self, mut text: *const libc::c_char, mut maxlen: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .SetTextCalls
            .postfix_inc();
        if ((!((*this).Buf).is_null()) && (!(text).is_null()))
            && ((((*this).Buf).cast_const()) != (text))
        {
            (unsafe {
                libc::snprintf(
                    (*this).Buf as *mut libc::c_char,
                    64_usize as usize,
                    c"%s".as_ptr() as *const libc::c_char,
                    (text),
                )
            });
        }
    }
}
impl EditClass {
    pub unsafe fn Get_Text(this: *mut Self) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .GetTextCalls
            .postfix_inc();
        return if !((*this).Buf).is_null() {
            ((*this).Buf).cast_const()
        } else {
            c"".as_ptr()
        };
    }
}
impl ListClass {}
impl ListClass {
    pub unsafe fn Add_Item(this: *mut Self, mut item: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .AddItemCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastAddItemHash =
            (unsafe { hash_cstr_27(item) });
        if (((*this).Count_) < (64)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
}
impl ListClass {
    pub unsafe fn Remove_Item(this: *mut Self, mut item: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .RemoveItemCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        {
                            let mut j: i32 = i;
                            'loop_: while (((j) + (1)) < ((*this).Count_)) {
                                'for_body: {
                                    (*this).Items[(j) as usize] =
                                        (*this).Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).Count_.postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl ListClass {
    pub unsafe fn Get_Item(this: *mut Self, mut index: i32) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .GetItemCalls
            .postfix_inc();
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return c"".as_ptr();
        }
        return (*this).Items[(index) as usize];
    }
}
impl ListClass {
    pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).ListIndexOverride) >= (0))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).ListIndexOverride;
        }
        return (*this).SelectedIndex;
    }
}
impl ListClass {
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .SetSelectedIndexCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastSelectedIndex = index;
    }
}
impl ListClass {
    pub unsafe fn Set_Tabs(this: *mut Self, mut tabs: *mut i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .SetTabsCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (2)) {
                'for_body: {
                    (*this).Tabs[(i) as usize] = (*tabs.offset((i) as isize));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastTabs
                        [(i) as usize] = (*tabs.offset((i) as isize));
                }
                i.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastTabs[(2) as usize] = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastTabs[(3) as usize] = 0;
    }
}
impl CheckListClass {}
impl CheckListClass {
    pub unsafe fn Add_Item(this: *mut Self, mut item: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .AddItemCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastAddItemHash =
            (unsafe { hash_cstr_27(item) });
        if (((*this).Count_) < (32)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
}
impl CheckListClass {
    pub unsafe fn Remove_Item(this: *mut Self, mut item: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .RemoveItemCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        {
                            let mut j: i32 = i;
                            'loop_: while (((j) + (1)) < ((*this).Count_)) {
                                'for_body: {
                                    (*this).Items[(j) as usize] =
                                        (*this).Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).Count_.postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl CheckListClass {
    pub unsafe fn Get_Item(this: *mut Self, mut index: i32) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .GetItemCalls
            .postfix_inc();
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return c"".as_ptr();
        }
        return (*this).Items[(index) as usize];
    }
}
impl CheckListClass {
    pub unsafe fn Check_Item(this: *mut Self, mut index: i32, mut check: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .CheckItemCalls
            .postfix_inc();
        if check {
            (*this).CheckedMask |= ((1) << (index));
        } else {
            (*this).CheckedMask &= !((1) << (index));
        }
    }
}
impl CheckListClass {
    pub unsafe fn Is_Checked(this: *mut Self, mut index: i32) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .IsCheckedCalls
            .postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).CheckedMaskOverride)
            >= (0))
        {
            return ((((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
                .CheckedMaskOverride)
                & ((1) << (index)))
                != (0));
        }
        return ((((*this).CheckedMask) & ((1) << (index))) != (0));
    }
}
impl CheckListClass {
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .SetSelectedIndexCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastSelectedIndex = index;
    }
}
impl CheckListClass {
    pub unsafe fn Set_Tabs(this: *mut Self, mut tabs: *mut i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .SetTabsCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (2)) {
                'for_body: {
                    (*this).Tabs[(i) as usize] = (*tabs.offset((i) as isize));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastTabs
                        [(i) as usize] = (*tabs.offset((i) as isize));
                }
                i.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastTabs[(2) as usize] = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastTabs[(3) as usize] = 0;
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .HidClearCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Render(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .RenderCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .SetTacticalCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastTacticalCoord =
            (coord as i64);
        (*this).TacticalCoord = coord;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Lock(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .LockCalls
            .postfix_inc();
        return true;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Unlock(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .UnlockCalls
            .postfix_inc();
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .FillRectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFillX1 = x1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFillY1 = y1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFillX2 = x2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFillY2 = y2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFillColor = color;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Draw_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .DrawRectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastRectX1 = x1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastRectY1 = y1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastRectX2 = x2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastRectY2 = y2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastRectColor = color;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Put_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut color: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .PutPixelCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastPutPixelX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastPutPixelY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastPutPixelColor = color;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .DrawLineCalls
            .postfix_inc();
    }
}
pub unsafe fn Get_Mouse_X_57() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31))).MouseQX;
}
pub unsafe fn Get_Mouse_Y_58() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31))).MouseQY;
}
pub unsafe fn Set_Logic_Page_59(mut page: *mut ::libc::c_void) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .SetLogicPageCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_30));
}
pub unsafe fn Fancy_Text_Print_60(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .FancyCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFancyTextHash =
        (unsafe { hash_cstr_27(text) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFancyX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFancyY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFancyFore = fore;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFancyBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFancyFlags = flags;
}
pub unsafe fn Dialog_Box_61(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .DialogBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastBoxX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastBoxY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastBoxW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastBoxH = h;
}
pub unsafe fn Draw_Caption_62(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .DrawCaptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastCaptionText = text;
}
pub unsafe fn Hide_Mouse_63() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_64() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_65() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Flag_To_Redraw_66(mut redraw: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .FlagRedrawCalls
        .postfix_inc();
}
pub unsafe fn Flag_Cell_67(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .FlagCellCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFlagCell = cell;
}
pub unsafe fn Clear_Scenario_68() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .ClearScenarioCalls
        .postfix_inc();
}
pub unsafe fn Init_Clear_69() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .InitClearCalls
        .postfix_inc();
}
pub unsafe fn Fill_In_Data_70() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .FillInDataCalls
        .postfix_inc();
}
pub unsafe fn Set_Palette_71(palette: *mut PaletteClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .SetPaletteCalls
        .postfix_inc();
}
pub unsafe fn Read_Scenario_Ini_72(mut name: *const libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .ReadIniCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastReadIniHash =
        (unsafe { hash_cstr_27(name) });
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).ReadIniResult;
}
pub unsafe fn Write_Scenario_Ini_73(mut name: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .WriteIniCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastWriteIniHash =
        (unsafe { hash_cstr_27(name) });
}
pub unsafe fn player_letter_74(mut player: ScenarioPlayerType) -> libc::c_char {
    'switch: {
        match { (player as i32) } {
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32) => {
                return ('G' as libc::c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32) => {
                return ('N' as libc::c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_JP as i32) => {
                return ('J' as libc::c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32) => {
                return ('M' as libc::c_char);
            }
            _ => {
                return ('G' as libc::c_char);
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Set_Scenario_Name_75(
    mut buffer: *mut libc::c_char,
    mut scen_num: i32,
    mut player: ScenarioPlayerType,
    mut dir: ScenarioDirType,
    mut var: ScenarioVarType,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .SetScenarioNameCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastSetScenNum = scen_num;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastSetScenPlayer = (player as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastSetScenDir = (dir as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastSetScenVar = (var as i32);
    if !(buffer).is_null() {
        (unsafe {
            libc::snprintf(
                buffer as *mut libc::c_char,
                64_usize as usize,
                c"SC%c%02d%c%c.INI".as_ptr() as *const libc::c_char,
                ((unsafe { player_letter_74(player) }) as i32),
                (scen_num),
                (if ((var as i32) >= (0)) && ((var as i32) < (26)) {
                    ((('A' as libc::c_char) as i32) + ((var as libc::c_char) as i32))
                } else {
                    (('A' as libc::c_char) as i32)
                }),
                (if ((dir as i32) == (ScenarioDirType_SCEN_DIR_EAST as i32)) {
                    ('E' as libc::c_char)
                } else {
                    ('W' as libc::c_char)
                } as i32),
            )
        });
    }
}
pub unsafe fn Hires_Retrieve_76(mut filename: *const libc::c_char) -> *const ::libc::c_void {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuffStorage_49)).as_mut_ptr()
        as *const ::libc::c_void);
}
impl CCMessageBoxClass {
    pub unsafe fn Process_1(this: *mut Self, mut message: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
                    .LastMessage
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 128]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(message).is_null() {
                    message
                } else {
                    c"".as_ptr()
                }),
            )
        });
    }
}
impl CCMessageBoxClass {
    pub unsafe fn Process_2(
        this: *mut Self,
        mut message: *const libc::c_char,
        mut yes: i32,
        mut no: i32,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
                    .LastMessage
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 128]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(message).is_null() {
                    message
                } else {
                    c"".as_ptr()
                }),
            )
        });
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).MessageBoxResult;
    }
}
pub unsafe fn CCMessageBox_77() -> *mut CCMessageBoxClass {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut messageBox_48));
}
pub unsafe fn Build_MPlayerID_78(mut count: i32, mut house: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .BuildMPlayerIDCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastBuildMPlayerArg = count;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).BuildMPlayerIDResult;
}
impl MapEditClass {
    pub unsafe fn Handle_Teams(this: *mut Self, mut caption: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .HandleTeamsCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Set_House_Buttons(
        this: *mut Self,
        mut house: i32,
        mut btnlist: *mut GadgetClass,
        mut base_id: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .SetHouseButtonsCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastHouseButtonsHouse =
            (house as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastHouseButtonsBase = base_id;
    }
}
impl CCFileClass {
    pub unsafe fn Set_Name(this: *mut Self, mut name: *const libc::c_char) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFileNameHash =
            (unsafe { hash_cstr_27(name) });
        (unsafe {
            libc::snprintf(
                (*this).NameBuf.as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(name).is_null() {
                    name
                } else {
                    c"".as_ptr()
                }),
            )
        });
        return ((*this).NameBuf.as_mut_ptr()).cast_const();
    }
}
impl CCFileClass {
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).FileAvailableResult)
            != (0));
    }
}
impl CCFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .FileReadCalls
            .postfix_inc();
        if (!(!(buffer).is_null())) || ((size) <= (0)) {
            return 0;
        }
        (unsafe {
            libc::snprintf(
                (buffer as *mut libc::c_char) as *mut libc::c_char,
                (size as usize) as usize,
                c"%s".as_ptr() as *const libc::c_char,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniText_50)).as_mut_ptr()),
            )
        });
        return ((libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniText_50)).as_mut_ptr())
                .cast_const(),
        )) as i32);
    }
}
impl CCFileClass {
    pub unsafe fn Close(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            .FileCloseCalls
            .postfix_inc();
    }
}
pub unsafe fn td_fopen_79(
    mut name: *const libc::c_char,
    mut mode: *const libc::c_char,
) -> *mut ::libc::FILE {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .FopenCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).LastFileNameHash =
        (unsafe { hash_cstr_27(name) });
    return if ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).FopenResult != 0) {
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FileInstance_51))
            as *mut TDFileTag) as *mut ::libc::FILE)
    } else {
        std::ptr::null_mut()
    };
}
pub unsafe fn td_fclose_80(mut fp: *mut ::libc::FILE) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .FcloseCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn WWGetPrivateProfileString_81(
    mut section: *const libc::c_char,
    mut key: *const libc::c_char,
    mut def: *const libc::c_char,
    mut out: *mut libc::c_char,
    mut size: i32,
    mut inibuf: *const libc::c_char,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        .IniGetStringCalls
        .postfix_inc();
    if ((!(!(out).is_null())) || ((size) <= (0))) || (!(!(inibuf).is_null())) {
        return 0;
    }
    (*out.offset((0) as isize)) = ('\0' as libc::c_char);
    if !(!(section).is_null()) {
        section = c"".as_ptr();
    }
    let mut p: *const libc::c_char = inibuf;
    let mut secbuf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
    (unsafe {
        libc::snprintf(
            secbuf.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 128]>() as usize,
            c"[%s]".as_ptr() as *const libc::c_char,
            (section),
        )
    });
    let mut sec: *const libc::c_char =
        (libc::strstr(p, (secbuf.as_mut_ptr()).cast_const()) as *const libc::c_char);
    if !(!(sec).is_null()) {
        if !(def).is_null() {
            (unsafe {
                libc::snprintf(
                    out as *mut libc::c_char,
                    (size as usize) as usize,
                    c"%s".as_ptr() as *const libc::c_char,
                    (def),
                )
            });
        }
        return ((libc::strlen((out).cast_const())) as i32);
    }
    p = sec.offset((libc::strlen((secbuf.as_mut_ptr()).cast_const())) as isize);
    if !(!(key).is_null()) {
        let mut written: i32 = 0;
        'loop_: while ((*p) != 0) {
            let mut line_end: *const libc::c_char =
                (libc::strchr(p, (('\n' as libc::c_char) as i32)) as *const libc::c_char);
            if !(!(line_end).is_null()) {
                line_end = p.offset((libc::strlen(p)) as isize);
            }
            let mut eq: *const libc::c_char = std::ptr::null();
            {
                let mut q: *const libc::c_char = p;
                'loop_: while ((q) < (line_end)) {
                    'for_body: {
                        if (((*q) as i32) == (('=' as libc::c_char) as i32)) {
                            eq = q;
                            break 'loop_;
                        }
                    }
                    q.postfix_inc();
                }
            }
            if !(eq).is_null() {
                let mut ks: *const libc::c_char = p;
                'loop_: while ((ks) < (eq))
                    && (((((*ks) as i32) == ((' ' as libc::c_char) as i32))
                        || (((*ks) as i32) == (('\t' as libc::c_char) as i32)))
                        || (((*ks) as i32) == (('\r' as libc::c_char) as i32)))
                {
                    ks.postfix_inc();
                }
                let mut ke: *const libc::c_char = eq;
                'loop_: while ((ke) > (ks))
                    && (((((*ke.offset((-1_i32) as isize)) as i32)
                        == ((' ' as libc::c_char) as i32))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\t' as libc::c_char) as i32)))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\r' as libc::c_char) as i32)))
                {
                    ke.postfix_dec();
                }
                let mut klen: i32 = ((((ke as usize - ks as usize)
                    / ::std::mem::size_of::<libc::c_char>())
                    as i64) as i32);
                if ((((written) + (klen)) + (1)) < (size)) {
                    {
                        let mut __tmp_0 =
                            { (out.offset((written) as isize) as *mut ::libc::c_void) };
                        let mut __tmp_1 = { (ks as *const ::libc::c_void) };
                        let mut __tmp_2 = { (klen as usize) };
                        if __tmp_2 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                        }
                        __tmp_0
                    };
                    written += klen;
                    (*out.offset((written.postfix_inc()) as isize)) = ('\0' as libc::c_char);
                }
            }
            if (((*line_end) as i32) == (('\n' as libc::c_char) as i32)) {
                p = line_end.offset((1) as isize);
                if (((*p) as i32) == (('[' as libc::c_char) as i32)) {
                    break;
                }
            } else {
                break;
            }
        }
        if ((written) < (size)) {
            (*out.offset((written) as isize)) = ('\0' as libc::c_char);
        }
        return written;
    }
    'loop_: while ((*p) != 0) {
        let mut line_end: *const libc::c_char =
            (libc::strchr(p, (('\n' as libc::c_char) as i32)) as *const libc::c_char);
        if !(!(line_end).is_null()) {
            line_end = p.offset((libc::strlen(p)) as isize);
        }
        if ((p) < (line_end)) && (((*p) as i32) == (('[' as libc::c_char) as i32)) {
            break;
        }
        let mut eq: *const libc::c_char = std::ptr::null();
        {
            let mut q: *const libc::c_char = p;
            'loop_: while ((q) < (line_end)) {
                'for_body: {
                    if (((*q) as i32) == (('=' as libc::c_char) as i32)) {
                        eq = q;
                        break 'loop_;
                    }
                }
                q.postfix_inc();
            }
        }
        if !(eq).is_null() {
            let mut ks: *const libc::c_char = p;
            'loop_: while ((ks) < (eq))
                && (((((*ks) as i32) == ((' ' as libc::c_char) as i32))
                    || (((*ks) as i32) == (('\t' as libc::c_char) as i32)))
                    || (((*ks) as i32) == (('\r' as libc::c_char) as i32)))
            {
                ks.postfix_inc();
            }
            let mut ke: *const libc::c_char = eq;
            'loop_: while ((ke) > (ks))
                && (((((*ke.offset((-1_i32) as isize)) as i32) == ((' ' as libc::c_char) as i32))
                    || (((*ke.offset((-1_i32) as isize)) as i32)
                        == (('\t' as libc::c_char) as i32)))
                    || (((*ke.offset((-1_i32) as isize)) as i32)
                        == (('\r' as libc::c_char) as i32)))
            {
                ke.postfix_dec();
            }
            let mut klen: i32 = ((((ke as usize - ks as usize)
                / ::std::mem::size_of::<libc::c_char>()) as i64)
                as i32);
            if (((libc::strlen(key)) as i32) == (klen))
                && ((libc::strncmp(ks, key, (klen as usize))) == (0))
            {
                let mut vs: *const libc::c_char = eq.offset((1) as isize);
                'loop_: while ((vs) < (line_end))
                    && ((((*vs) as i32) == ((' ' as libc::c_char) as i32))
                        || (((*vs) as i32) == (('\t' as libc::c_char) as i32)))
                {
                    vs.postfix_inc();
                }
                let mut ve: *const libc::c_char = line_end;
                'loop_: while ((ve) > (vs))
                    && (((((*ve.offset((-1_i32) as isize)) as i32)
                        == ((' ' as libc::c_char) as i32))
                        || (((*ve.offset((-1_i32) as isize)) as i32)
                            == (('\t' as libc::c_char) as i32)))
                        || (((*ve.offset((-1_i32) as isize)) as i32)
                            == (('\r' as libc::c_char) as i32)))
                {
                    ve.postfix_dec();
                }
                let mut vlen: i32 = ((((ve as usize - vs as usize)
                    / ::std::mem::size_of::<libc::c_char>())
                    as i64) as i32);
                if ((vlen) >= (size)) {
                    vlen = ((size) - (1));
                }
                {
                    let mut __tmp_3 = { (out as *mut ::libc::c_void) };
                    let mut __tmp_4 = { (vs as *const ::libc::c_void) };
                    let mut __tmp_5 = { (vlen as usize) };
                    if __tmp_5 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
                    }
                    __tmp_3
                };
                (*out.offset((vlen) as isize)) = ('\0' as libc::c_char);
                return vlen;
            }
        }
        if (((*line_end) as i32) == (('\n' as libc::c_char) as i32)) {
            p = line_end.offset((1) as isize);
        } else {
            break;
        }
    }
    if !(def).is_null() {
        (unsafe {
            libc::snprintf(
                out as *mut libc::c_char,
                (size as usize) as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (def),
            )
        });
    }
    return ((libc::strlen((out).cast_const())) as i32);
}
pub unsafe fn CNC_MAPEDDLG_TD_Record_Get_82() -> *mut MapeddlgTdStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
        as *mut MapeddlgTdStubRecord);
}
pub unsafe fn CNC_MAPEDDLG_TD_Record_Reset_83() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            as *mut MapeddlgTdStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapeddlgTdStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20))
            as *mut MapeddlgTdStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HousePtrs_21)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HousePtrs_21)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_39)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_39)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_40)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TriggerClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_40)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_41)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TeamTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_41)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_42)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[ObjectClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_42)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_43)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TerrainClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_43)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypeTable_44))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TerrainTypeClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypeTable_44)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTable_45))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TemplateTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTable_45)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_25)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[CellClass; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_25)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_46))
                as *mut KeyboardClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_46))
            as *mut KeyboardClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_24))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[DynamicVectorClass_TriggerClass_ptr_; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_24)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniText_50)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 8192]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut IniText_50)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_39))[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))[(i) as usize]
                    .House = (((i) - (1)) as i32);
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_40))[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_41))[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_42))[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_43))[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (256)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_25))[(i) as usize]
                    .TType = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_25))[(i) as usize]
                    .TIcon = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_25))[(i) as usize]
                    .IsWaypoint = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_25))[(i) as usize]
                    .LandTypeVal = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_25))[(i) as usize]
                    .Occupier = std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_25))[(i) as usize]
                    .Terrain = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (LandTypeEnum_LAND_COUNT as i32)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_15))[(i) as usize].Color =
                    ((10) + (i));
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)).Count_ = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)).Items[(i) as usize] =
                    std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Theater_12)) =
        (anon_11_THEATER_TEMPERATE as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_16)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_17)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_18)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_32)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_33)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_34)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_35)) = 32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_36)) = 32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_37)).House = (anon_10_HOUSE_NONE as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).ReadIniResult = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).FileAvailableResult = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).ListIndexOverride = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).CheckedMaskOverride = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).EventNeedObjectMask = 2147483647;
}
pub unsafe fn CNC_MAPEDDLG_TD_NewTriggerFails_Set_84(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).NewTriggerFails = value;
}
pub unsafe fn CNC_MAPEDDLG_TD_FillIn_Set_85(mut house: i32, mut event: i32, mut action: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).FillInHouse = house;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).FillInEvent = event;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).FillInAction = action;
}
pub unsafe fn CNC_MAPEDDLG_TD_NeedMask_Set_86(mut which: i32, mut mask: i32) {
    if ((which) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).EventNeedDataMask = mask;
    } else if ((which) == (1)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).EventNeedHouseMask = mask;
    } else if ((which) == (2)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).EventNeedObjectMask = mask;
    } else if ((which) == (3)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).ActionNeedTeamMask = mask;
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Input_Set_87(mut index: i32, mut keynum: i32) {
    if ((index) >= (0)) && ((index) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).InputSeq[(index) as usize] =
            keynum;
        if (((index) + (1))
            > ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).InputSeqLen))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).InputSeqLen =
                ((index) + (1));
        }
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Input_Clear_88() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).InputSeqLen = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).InputPos = 0;
}
pub unsafe fn CNC_MAPEDDLG_TD_Mouse_Set_89(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_46)).MouseQX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_46)).MouseQY = y;
}
pub unsafe fn CNC_MAPEDDLG_TD_MessageBox_Set_90(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).MessageBoxResult = result;
}
pub unsafe fn CNC_MAPEDDLG_TD_ReadIni_Set_91(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).ReadIniResult = result;
}
pub unsafe fn CNC_MAPEDDLG_TD_ListIndex_Set_92(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).ListIndexOverride = value;
}
pub unsafe fn CNC_MAPEDDLG_TD_Scen_Set_93(mut field: i32, mut value: i64) {}
pub unsafe fn CNC_MAPEDDLG_TD_ScenName_Set_94(mut name: *const libc::c_char) {}
pub unsafe fn CNC_MAPEDDLG_TD_House_Set_95(mut idx: i32, mut field: i32, mut value: i64) {
    let mut h: *mut HouseClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_39))[(idx) as usize]
            as *mut HouseClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*h).Class =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))
                        [((value) + (1_i64)) as usize] as *mut HouseTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 1 => {
                (*h).IsHuman = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 2 => {
                (*h).Credits = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*h).Edge = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HousePtrs_21))[(idx) as usize] = h;
}
pub unsafe fn CNC_MAPEDDLG_TD_HouseName_Set_96(mut idx: i32, mut name: *const libc::c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (16)) {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (name),
            )
        });
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Trigger_Set_97(mut idx: i32, mut field: i32, mut value: i64) {
    let mut t: *mut TriggerClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_40))[(idx) as usize]
            as *mut TriggerClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*t).Event = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*t).Action = ((value) as TriggerClass_ActionType);
                break 'switch;
            }
            __v if __v == 2 => {
                (*t).Data = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*t).House = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*t).Team = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_41))
                        [(value) as usize] as *mut TeamTypeClass)
                };
                break 'switch;
            }
            __v if __v == 5 => {
                (*t).IsPersistant = ((value) as TriggerClass_PersistantType);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    if (((idx) + (1)) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)).Count_)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)).Count_ = ((idx) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)).Items[(idx) as usize] = t;
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_TriggerName_Set_98(mut idx: i32, mut name: *const libc::c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (16)) {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_40))[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (name),
            )
        });
    }
    if (((idx) + (1)) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)).Count_)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)).Count_ = ((idx) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)).Items[(idx) as usize] =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_40))[(idx) as usize]
                as *mut TriggerClass);
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Cell_Set_99(mut cell: i32, mut field: i32, mut value: i64) {
    let mut c: *mut CellClass = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_25))
        [(cell) as usize] as *mut CellClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*c).TType = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*c).TIcon = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*c).IsWaypoint = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*c).LandTypeVal = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*c).Occupier = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_42))
                        [(value) as usize] as *mut ObjectClass)
                };
                break 'switch;
            }
            __v if __v == 5 => {
                (*c).Terrain = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_43))
                        [(value) as usize] as *mut TerrainClass)
                };
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDDLG_TD_Object_Set_100(mut idx: i32, mut field: i32, mut value: i64) {
    if ((field) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_42))[(idx) as usize]
            .OwnerHouse = (value as i32);
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Terrain_Set_101(mut idx: i32, mut field: i32, mut value: i64) {
    if ((field) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_43))[(idx) as usize].Class =
            if ((value) < (0_i64)) {
                std::ptr::null_mut()
            } else {
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypeTable_44))
                    [(value) as usize] as *mut TerrainTypeClass)
            };
    } else if ((field) == (1)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypeTable_44))[(idx) as usize]
            .Theater = (value as u8);
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Template_Set_102(mut idx: i32, mut theater_mask: i32) {
    if ((idx) >= (0)) && ((idx) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTable_45))[(idx) as usize]
            .Theater = (theater_mask as u8);
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_FileAvailable_Set_103(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).FileAvailableResult = result;
}
pub unsafe fn CNC_MAPEDDLG_TD_Fopen_Set_104(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).FopenResult = result;
}
pub unsafe fn CNC_MAPEDDLG_TD_Ini_Set_105(mut text: *const libc::c_char) {
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IniText_50)).as_mut_ptr()
                as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 8192]>() as usize,
            c"%s".as_ptr() as *const libc::c_char,
            (if !(text).is_null() {
                text
            } else {
                c"".as_ptr()
            }),
        )
    });
}
pub unsafe fn CNC_MAPEDDLG_TD_BuildMPlayerID_Set_106(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).BuildMPlayerIDResult = result;
}
pub unsafe fn CNC_MAPEDDLG_TD_CheckedMask_Set_107(mut mask: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).CheckedMaskOverride = mask;
}
pub unsafe fn CNC_MAPEDDLG_TD_Surfaces_Set_108(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored =
        ((value) != (0));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_20)).SurfacesSet = value;
}
pub unsafe fn CNC_MAPEDDLG_TD_SetCurTeam_109(mut idx: i32) {}
pub unsafe fn CNC_MAPEDDLG_TD_SetPlayerPtr_110(mut idx: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)) = if ((idx) < (0)) {
        std::ptr::null_mut()
    } else {
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_39))[(idx) as usize]
            as *mut HouseClass)
    };
}
pub unsafe fn CNC_MAPEDDLG_TD_Trigger_Ptr_111(mut idx: i32) -> *mut TriggerClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_40))[(idx) as usize]
        as *mut TriggerClass);
}
pub unsafe fn CNC_MAPEDDLG_TD_Team_Ptr_112(mut idx: i32) -> *mut TeamTypeClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_41))[(idx) as usize]
        as *mut TeamTypeClass);
}
pub unsafe fn CNC_MAPEDDLG_TD_Object_Ptr_113(mut idx: i32) -> *mut ObjectClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_42))[(idx) as usize]
        as *mut ObjectClass);
}
pub unsafe fn CNC_MAPEDDLG_TD_House_Ptr_114(mut idx: i32) -> *mut HouseClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_39))[(idx) as usize]
        as *mut HouseClass);
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl MapEditClass {
    pub unsafe fn New_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = (*this).Scenario;
        let mut player: ScenarioPlayerType = (*this).ScenPlayer;
        let mut dir: ScenarioDirType = (*this).ScenDir;
        let mut var: ScenarioVarType = (*this).ScenVar;
        let mut rc: i32 = 0_i32;
        let mut house: i32 = 0_i32;
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"New Scenario".as_ptr(),
                (&mut scen_num as *mut i32),
                (&mut player as *mut ScenarioPlayerType),
                (&mut dir as *mut ScenarioDirType),
                (&mut var as *mut ScenarioVarType),
                1,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (unsafe { Clear_Scenario_68() });
        (*this).Scenario = scen_num;
        (*this).ScenPlayer = player;
        (*this).ScenDir = dir;
        (*this).ScenVar = var;
        (unsafe {
            Set_Scenario_Name_75(
                (*this).ScenarioName.as_mut_ptr(),
                scen_num,
                player,
                dir,
                var,
            )
        });
        house = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((house) < (anon_10_HOUSE_COUNT as i32)) {
            'for_body: {
                {
                    let __p: *mut HouseClass = Box::leak(Box::new(<HouseClass>::zero_init()));
                    HouseClass::construct_1(__p, house);
                    __p
                };
            }
            house.postfix_inc();
        }
        if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)) =
                (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_MULTI1 as i32)) });
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).IsHuman = true;
            (*this).LastHouse = (anon_10_HOUSE_MULTI1 as i32);
        } else {
            if ((player as i32) == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)) =
                    (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) });
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).IsHuman = true;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_37)).House =
                    (anon_10_HOUSE_BAD as i32);
            } else {
                if ((player as i32) == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) });
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).IsHuman =
                        true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_37)).House =
                        (anon_10_HOUSE_GOOD as i32);
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_MULTI4 as i32)) });
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).IsHuman =
                        true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_37)).House =
                        (anon_10_HOUSE_MULTI4 as i32);
                }
            }
            (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
        }
        (unsafe { Init_Clear_69() });
        (unsafe { Fill_In_Data_70() });
        (unsafe { MapEditClass::Size_Map(this, -1_i32, -1_i32, 20, 20) });
        (*this).Waypoint[(27) as usize] = (unsafe {
            XY_Cell_0(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_33))
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_35)) / (2))),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_34))
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_36)) / (2))),
            )
        });
        (*this).Waypoint[(26) as usize] = (unsafe {
            XY_Cell_0(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_33))
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_35)) / (2))),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_34))
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_36)) / (2))),
            )
        });
        (*(unsafe {
            let _cell: i32 = (unsafe { Coord_Cell_7((*this).TacticalCoord) });
            MapClass::operator_index(&raw mut (*this), _cell)
        }))
        .IsWaypoint = 1;
        (unsafe { Flag_Cell_67((unsafe { Coord_Cell_7((*this).TacticalCoord) })) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_32)).postfix_inc();
        (unsafe {
            let _coord: i32 = (unsafe { Cell_Coord_9((*this).Waypoint[(26) as usize]) });
            MouseClass::Set_Tactical_Position(this, _coord)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_32)).postfix_dec();
        return (0);
    }
}
impl MapEditClass {
    pub unsafe fn Load_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = (*this).Scenario;
        let mut player: ScenarioPlayerType = (*this).ScenPlayer;
        let mut dir: ScenarioDirType = (*this).ScenDir;
        let mut var: ScenarioVarType = (*this).ScenVar;
        let mut rc: i32 = 0_i32;
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"Load Scenario".as_ptr(),
                (&mut scen_num as *mut i32),
                (&mut player as *mut ScenarioPlayerType),
                (&mut dir as *mut ScenarioDirType),
                (&mut var as *mut ScenarioVarType),
                1,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (*this).Scenario = scen_num;
        (*this).ScenPlayer = player;
        (*this).ScenDir = dir;
        (*this).ScenVar = var;
        (unsafe {
            Set_Scenario_Name_75(
                (*this).ScenarioName.as_mut_ptr(),
                scen_num,
                player,
                dir,
                var,
            )
        });
        if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_17)) =
                (unsafe { Build_MPlayerID_78(2, (anon_10_HOUSE_GOOD as i32)) });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_18)) = 1;
            (*this).LastHouse = (anon_10_HOUSE_MULTI1 as i32);
        } else if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_JP as i32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)) =
                (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_MULTI4 as i32)) });
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).IsHuman = true;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_37)).House =
                (anon_10_HOUSE_MULTI4 as i32);
        } else {
            (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
        }
        (unsafe { Clear_Scenario_68() });
        if ((unsafe { Read_Scenario_Ini_72(((*this).ScenarioName.as_mut_ptr()).cast_const()) })
            == (0))
        {
            (unsafe {
                CCMessageBoxClass::Process_1(
                    &raw mut (*(unsafe { CCMessageBox_77() })),
                    c"Unable to read scenario!".as_ptr(),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_28)),
                )
            });
            (unsafe { Flag_To_Redraw_66(true) });
            (unsafe { MouseClass::Render(this) });
        } else {
            (unsafe { Fill_In_Data_70() });
            (unsafe {
                Set_Palette_71(
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_38)),
                )
            });
        }
        return (0);
    }
}
impl MapEditClass {
    pub unsafe fn Save_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = (*this).Scenario;
        let mut player: ScenarioPlayerType = (*this).ScenPlayer;
        let mut dir: ScenarioDirType = (*this).ScenDir;
        let mut var: ScenarioVarType = (*this).ScenVar;
        let mut rc: i32 = 0_i32;
        let mut fp: *mut ::libc::FILE = std::ptr::null_mut();
        let mut fname: [libc::c_char; 13] = [(0 as libc::c_char); 13];
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"Save Scenario".as_ptr(),
                (&mut scen_num as *mut i32),
                (&mut player as *mut ScenarioPlayerType),
                (&mut dir as *mut ScenarioDirType),
                (&mut var as *mut ScenarioVarType),
                0,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (unsafe { Set_Scenario_Name_75(fname.as_mut_ptr(), scen_num, player, dir, var) });
        fp = (unsafe { td_fopen_79((fname.as_mut_ptr()).cast_const(), c"rb".as_ptr()) });
        if !(fp).is_null() {
            (unsafe { td_fclose_80(fp) });
            rc = (unsafe {
                CCMessageBoxClass::Process_2(
                    &raw mut (*(unsafe { CCMessageBox_77() })),
                    c"File exists. Replace?".as_ptr(),
                    106,
                    107,
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_28)),
                )
            });
            (unsafe { Flag_To_Redraw_66(true) });
            (unsafe { MouseClass::Render(this) });
            if ((rc) == (1)) {
                return (-1_i32);
            }
        }
        (*this).Scenario = scen_num;
        (*this).ScenPlayer = player;
        (*this).ScenDir = dir;
        (*this).ScenVar = var;
        (unsafe {
            Set_Scenario_Name_75(
                (*this).ScenarioName.as_mut_ptr(),
                scen_num,
                player,
                dir,
                var,
            )
        });
        if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32))
            || (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32))
        {
            if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)) =
                    (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) });
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).IsHuman = true;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_37)).House =
                    (anon_10_HOUSE_BAD as i32);
            } else {
                if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) });
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).IsHuman =
                        true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_37)).House =
                        (anon_10_HOUSE_GOOD as i32);
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_MULTI4 as i32)) });
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).IsHuman =
                        true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_37)).House =
                        (anon_10_HOUSE_MULTI4 as i32);
                }
            }
            (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
        }
        (unsafe { Write_Scenario_Ini_73(((*this).ScenarioName.as_mut_ptr()).cast_const()) });
        return (0);
    }
}
impl MapEditClass {
    pub unsafe fn Pick_Scenario(
        this: *mut Self,
        mut caption: *const libc::c_char,
        mut scen_nump: *mut i32,
        mut playerp: *mut ScenarioPlayerType,
        mut dirp: *mut ScenarioDirType,
        mut varp: *mut ScenarioVarType,
        mut multi: i32,
    ) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        let mut scen_buf: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            editbtn,
            EditClass(
                (anon_116_BUTTON_SCENARIO as i32),
                scen_buf.as_mut_ptr(),
                5,
                (((8) | (16)) | (32)),
                (anon_115_D_SCEN_X as i32),
                (anon_115_D_SCEN_Y as i32),
                (anon_115_D_SCEN_W as i32),
                (anon_115_D_SCEN_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            )
        );
        object_unsafe!(
            varabtn,
            TextButtonClass::construct_2(
                (anon_116_BUTTON_VAR_A as i32),
                c"A".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_VARA_X as i32),
                (anon_115_D_VARA_Y as i32),
                (anon_115_D_VARA_W as i32),
                (anon_115_D_VARA_H as i32)
            )
        );
        object_unsafe!(
            varbbtn,
            TextButtonClass::construct_2(
                (anon_116_BUTTON_VAR_B as i32),
                c"B".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_VARB_X as i32),
                (anon_115_D_VARB_Y as i32),
                (anon_115_D_VARB_W as i32),
                (anon_115_D_VARB_H as i32)
            )
        );
        object_unsafe!(
            varcbtn,
            TextButtonClass::construct_2(
                (anon_116_BUTTON_VAR_C as i32),
                c"C".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_VARC_X as i32),
                (anon_115_D_VARC_Y as i32),
                (anon_115_D_VARC_W as i32),
                (anon_115_D_VARC_H as i32)
            )
        );
        object_unsafe!(
            vardbtn,
            TextButtonClass::construct_2(
                (anon_116_BUTTON_VAR_D as i32),
                c"D".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_VARD_X as i32),
                (anon_115_D_VARD_Y as i32),
                (anon_115_D_VARD_W as i32),
                (anon_115_D_VARD_H as i32)
            )
        );
        object_unsafe!(
            varlbtn,
            TextButtonClass::construct_2(
                (anon_116_BUTTON_VAR_L as i32),
                c"L".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_VARLOSE_X as i32),
                (anon_115_D_VARLOSE_Y as i32),
                (anon_115_D_VARLOSE_W as i32),
                (anon_115_D_VARLOSE_H as i32)
            )
        );
        object_unsafe!(
            gdibtn,
            TextButtonClass::construct_2(
                (anon_116_BUTTON_GDI as i32),
                c"GDI".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_GDI_X as i32),
                (anon_115_D_GDI_Y as i32),
                (anon_115_D_GDI_W as i32),
                (anon_115_D_GDI_H as i32)
            )
        );
        object_unsafe!(
            nodbtn,
            TextButtonClass::construct_2(
                (anon_116_BUTTON_NOD as i32),
                c"NOD".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_NOD_X as i32),
                (anon_115_D_NOD_Y as i32),
                (anon_115_D_NOD_W as i32),
                (anon_115_D_NOD_H as i32)
            )
        );
        object_unsafe!(
            playermbtn,
            TextButtonClass::construct_2(
                (anon_116_BUTTON_MPLAYER as i32),
                c"Multi Player".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_MPLAYER_X as i32),
                (anon_115_D_MPLAYER_Y as i32),
                (anon_115_D_MPLAYER_W as i32),
                (anon_115_D_MPLAYER_H as i32)
            )
        );
        object_unsafe!(
            eastbtn,
            TextButtonClass::construct_2(
                (anon_116_BUTTON_EAST as i32),
                c"East".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_EAST_X as i32),
                (anon_115_D_EAST_Y as i32),
                (anon_115_D_EAST_W as i32),
                (anon_115_D_EAST_H as i32)
            )
        );
        object_unsafe!(
            westbtn,
            TextButtonClass::construct_2(
                (anon_116_BUTTON_WEST as i32),
                c"West".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_WEST_X as i32),
                (anon_115_D_WEST_Y as i32),
                (anon_115_D_WEST_W as i32),
                (anon_115_D_WEST_H as i32)
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_116_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_OK_X as i32),
                (anon_115_D_OK_Y as i32),
                (anon_115_D_OK_W as i32),
                (anon_115_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_116_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_CANCEL_X as i32),
                (anon_115_D_CANCEL_Y as i32),
                (anon_115_D_CANCEL_W as i32),
                (anon_115_D_CANCEL_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_59((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_30)))
        });
        (unsafe {
            sprintf_117(
                scen_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([(*scen_nump).into()]),
            )
        });
        (unsafe { EditClass::Set_Text(&raw mut editbtn, (scen_buf.as_mut_ptr()).cast_const(), 5) });
        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn) });
        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn) });
        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn) });
        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn) });
        (unsafe { GadgetClass::Turn_Off(&raw mut varlbtn) });
        'switch: {
            match { ((*varp) as i32) } {
                __v if __v == (ScenarioVarType_SCEN_VAR_A as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut varabtn) });
                    break 'switch;
                }
                __v if __v == (ScenarioVarType_SCEN_VAR_B as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut varbbtn) });
                    break 'switch;
                }
                __v if __v == (ScenarioVarType_SCEN_VAR_C as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut varcbtn) });
                    break 'switch;
                }
                __v if __v == (ScenarioVarType_SCEN_VAR_D as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut vardbtn) });
                    break 'switch;
                }
                __v if __v == (ScenarioVarType_SCEN_VAR_LOSE as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut varlbtn) });
                    break 'switch;
                }
                _ => {}
            }
        };
        commands = (&mut editbtn as *mut EditClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut varabtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut varbbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut varcbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut vardbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut varlbtn, &mut (*commands)) });
        if (multi != 0) {
            (unsafe { GadgetClass::Add_Tail(&raw mut gdibtn, &mut (*commands)) });
            (unsafe { GadgetClass::Add_Tail(&raw mut nodbtn, &mut (*commands)) });
            (unsafe { GadgetClass::Add_Tail(&raw mut playermbtn, &mut (*commands)) });
        } else {
            if (((*playerp) as i32) == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
                (unsafe { GadgetClass::Add_Tail(&raw mut playermbtn, &mut (*commands)) });
            } else {
                (unsafe { GadgetClass::Add_Tail(&raw mut gdibtn, &mut (*commands)) });
                (unsafe { GadgetClass::Add_Tail(&raw mut nodbtn, &mut (*commands)) });
            }
        }
        (unsafe { GadgetClass::Add_Tail(&raw mut eastbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut westbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        if (((*playerp) as i32) == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut gdibtn) });
            (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn) });
            (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn) });
        } else {
            if (((*playerp) as i32) == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32)) {
                (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn) });
                (unsafe { GadgetClass::Turn_On(&raw mut nodbtn) });
                (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn) });
            } else {
                (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn) });
                (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn) });
                (unsafe { GadgetClass::Turn_On(&raw mut playermbtn) });
            }
        }
        if (((*dirp) as i32) == (ScenarioDirType_SCEN_DIR_EAST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut eastbtn) });
            (unsafe { GadgetClass::Turn_Off(&raw mut westbtn) });
        } else {
            (unsafe { GadgetClass::Turn_Off(&raw mut eastbtn) });
            (unsafe { GadgetClass::Turn_On(&raw mut westbtn) });
        }
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_65() });
            if (display != 0) {
                (unsafe { Hide_Mouse_63() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_61(
                            (anon_115_D_DIALOG_X as i32),
                            (anon_115_D_DIALOG_Y as i32),
                            (anon_115_D_DIALOG_W as i32),
                            (anon_115_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_62(
                            0,
                            (anon_115_D_DIALOG_X as i32),
                            (anon_115_D_DIALOG_Y as i32),
                            (anon_115_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            caption,
                            (anon_115_D_DIALOG_CX as i32),
                            ((anon_115_D_DIALOG_Y as i32) + (anon_115_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Scenario".as_ptr(),
                            ((anon_115_D_DIALOG_CX as i32) - (5)),
                            (anon_115_D_SCEN_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Draw_All(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_64() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_116_BUTTON_VAR_A as i32) | (32768)) => {
                        (*varp) = ScenarioVarType_SCEN_VAR_A;
                        (unsafe { GadgetClass::Turn_On(&raw mut varabtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varlbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_VAR_B as i32) | (32768)) => {
                        (*varp) = ScenarioVarType_SCEN_VAR_B;
                        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut varbbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varlbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_VAR_C as i32) | (32768)) => {
                        (*varp) = ScenarioVarType_SCEN_VAR_C;
                        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut varcbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varlbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_VAR_D as i32) | (32768)) => {
                        (*varp) = ScenarioVarType_SCEN_VAR_D;
                        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut vardbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varlbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_VAR_L as i32) | (32768)) => {
                        (*varp) = ScenarioVarType_SCEN_VAR_LOSE;
                        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut varlbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_EAST as i32) | (32768)) => {
                        (*dirp) = ScenarioDirType_SCEN_DIR_EAST;
                        (unsafe { GadgetClass::Turn_On(&raw mut eastbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut westbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_WEST as i32) | (32768)) => {
                        (*dirp) = ScenarioDirType_SCEN_DIR_WEST;
                        (unsafe { GadgetClass::Turn_Off(&raw mut eastbtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut westbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_GDI as i32) | (32768)) => {
                        (*playerp) = ScenarioPlayerType_SCEN_PLAYER_GDI;
                        (unsafe { GadgetClass::Turn_On(&raw mut gdibtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_NOD as i32) | (32768)) => {
                        (*playerp) = ScenarioPlayerType_SCEN_PLAYER_NOD;
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut nodbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_MPLAYER as i32) | (32768)) => {
                        (*playerp) = ScenarioPlayerType_SCEN_PLAYER_MPLAYER;
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut playermbtn) });
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_116_BUTTON_OK as i32) | (32768)) => {
                        cancel = false;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_116_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_SCENARIO as i32) | (32768)) => {
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_28)),
            )
        });
        (unsafe { Flag_To_Redraw_66(true) });
        (unsafe { MouseClass::Render(this) });
        if cancel {
            return (-1_i32);
        }
        (*scen_nump) = (unsafe { atoi_118((scen_buf.as_mut_ptr()).cast_const()) });
        return (0);
    }
}
pub type anon_115 = u32;
pub const anon_115_D_DIALOG_W: anon_115 = 400;
pub const anon_115_D_DIALOG_H: anon_115 = 328;
pub const anon_115_D_DIALOG_X: anon_115 = 120;
pub const anon_115_D_DIALOG_Y: anon_115 = 36;
pub const anon_115_D_DIALOG_CX: anon_115 = 320;
pub const anon_115_D_TXT8_H: anon_115 = 22;
pub const anon_115_D_MARGIN: anon_115 = 14;
pub const anon_115_D_SCEN_W: anon_115 = 90;
pub const anon_115_D_SCEN_H: anon_115 = 18;
pub const anon_115_D_SCEN_X: anon_115 = 325;
pub const anon_115_D_SCEN_Y: anon_115 = 86;
pub const anon_115_D_VARA_W: anon_115 = 26;
pub const anon_115_D_VARA_H: anon_115 = 18;
pub const anon_115_D_VARA_X: anon_115 = 255;
pub const anon_115_D_VARA_Y: anon_115 = 118;
pub const anon_115_D_VARB_W: anon_115 = 26;
pub const anon_115_D_VARB_H: anon_115 = 18;
pub const anon_115_D_VARB_X: anon_115 = 281;
pub const anon_115_D_VARB_Y: anon_115 = 118;
pub const anon_115_D_VARC_W: anon_115 = 26;
pub const anon_115_D_VARC_H: anon_115 = 18;
pub const anon_115_D_VARC_X: anon_115 = 307;
pub const anon_115_D_VARC_Y: anon_115 = 118;
pub const anon_115_D_VARD_W: anon_115 = 26;
pub const anon_115_D_VARD_H: anon_115 = 18;
pub const anon_115_D_VARD_X: anon_115 = 333;
pub const anon_115_D_VARD_Y: anon_115 = 118;
pub const anon_115_D_VARLOSE_W: anon_115 = 26;
pub const anon_115_D_VARLOSE_H: anon_115 = 18;
pub const anon_115_D_VARLOSE_X: anon_115 = 359;
pub const anon_115_D_VARLOSE_Y: anon_115 = 118;
pub const anon_115_D_EAST_W: anon_115 = 100;
pub const anon_115_D_EAST_H: anon_115 = 18;
pub const anon_115_D_EAST_X: anon_115 = 215;
pub const anon_115_D_EAST_Y: anon_115 = 150;
pub const anon_115_D_WEST_W: anon_115 = 100;
pub const anon_115_D_WEST_H: anon_115 = 18;
pub const anon_115_D_WEST_X: anon_115 = 325;
pub const anon_115_D_WEST_Y: anon_115 = 150;
pub const anon_115_D_GDI_W: anon_115 = 140;
pub const anon_115_D_GDI_H: anon_115 = 18;
pub const anon_115_D_GDI_X: anon_115 = 250;
pub const anon_115_D_GDI_Y: anon_115 = 182;
pub const anon_115_D_NOD_W: anon_115 = 140;
pub const anon_115_D_NOD_H: anon_115 = 18;
pub const anon_115_D_NOD_X: anon_115 = 250;
pub const anon_115_D_NOD_Y: anon_115 = 200;
pub const anon_115_D_NEU_W: anon_115 = 140;
pub const anon_115_D_NEU_H: anon_115 = 18;
pub const anon_115_D_NEU_X: anon_115 = 250;
pub const anon_115_D_NEU_Y: anon_115 = 218;
pub const anon_115_D_MPLAYER_W: anon_115 = 140;
pub const anon_115_D_MPLAYER_H: anon_115 = 18;
pub const anon_115_D_MPLAYER_X: anon_115 = 250;
pub const anon_115_D_MPLAYER_Y: anon_115 = 236;
pub const anon_115_D_OK_W: anon_115 = 90;
pub const anon_115_D_OK_H: anon_115 = 18;
pub const anon_115_D_OK_X: anon_115 = 225;
pub const anon_115_D_OK_Y: anon_115 = 332;
pub const anon_115_D_CANCEL_W: anon_115 = 90;
pub const anon_115_D_CANCEL_H: anon_115 = 18;
pub const anon_115_D_CANCEL_X: anon_115 = 325;
pub const anon_115_D_CANCEL_Y: anon_115 = 332;
pub type anon_116 = u32;
pub const anon_116_BUTTON_GDI: anon_116 = 100;
pub const anon_116_BUTTON_NOD: anon_116 = 101;
pub const anon_116_BUTTON_NEUTRAL: anon_116 = 102;
pub const anon_116_BUTTON_MPLAYER: anon_116 = 103;
pub const anon_116_BUTTON_EAST: anon_116 = 104;
pub const anon_116_BUTTON_WEST: anon_116 = 105;
pub const anon_116_BUTTON_OK: anon_116 = 106;
pub const anon_116_BUTTON_CANCEL: anon_116 = 107;
pub const anon_116_BUTTON_SCENARIO: anon_116 = 108;
pub const anon_116_BUTTON_VAR_A: anon_116 = 109;
pub const anon_116_BUTTON_VAR_B: anon_116 = 110;
pub const anon_116_BUTTON_VAR_C: anon_116 = 111;
pub const anon_116_BUTTON_VAR_D: anon_116 = 112;
pub const anon_116_BUTTON_VAR_L: anon_116 = 113;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
impl MapEditClass {
    pub unsafe fn Size_Map(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> i32 {
        let mut process: bool = false;
        let mut display: RedrawType = 0_u32;
        let mut cancel: bool = false;
        let mut input: i32 = 0_i32;
        let mut grabbed: i32 = 0;
        let mut map_x1: i32 = 0_i32;
        let mut map_x2: i32 = 0_i32;
        let mut map_y1: i32 = 0_i32;
        let mut map_y2: i32 = 0_i32;
        let mut delta1: i32 = 0_i32;
        let mut delta2: i32 = 0_i32;
        let mut mx: i32 = 0_i32;
        let mut my: i32 = 0_i32;
        let mut txt: [libc::c_char; 40] = [(0 as libc::c_char); 40];
        let mut txt_x: i32 = 0_i32;
        let mut txt_y: i32 = 0_i32;
        let mut index: u32 = 0_u32;
        let mut cell: i32 = 0_i32;
        let mut color: i32 = 0_i32;
        let mut occupier: *mut ObjectClass = std::ptr::null_mut();
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_120_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_119_D_OK_X as i32),
                (anon_119_D_OK_Y as i32),
                (anon_119_D_OK_W as i32),
                (anon_119_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_120_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_119_D_CANCEL_X as i32),
                (anon_119_D_CANCEL_Y as i32),
                (anon_119_D_CANCEL_W as i32),
                (anon_119_D_CANCEL_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_59((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_30)))
        });
        if ((x) == (-1_i32)) {
            map_x1 = (((anon_119_D_BORD_X1 as i32) + (((96) - (w)) / (2))) + (1));
        } else {
            map_x1 = (((anon_119_D_BORD_X1 as i32) + (x)) + (1));
        }
        if ((y) == (-1_i32)) {
            map_y1 = (((anon_119_D_BORD_Y1 as i32) + (((96) - (h)) / (2))) + (1));
        } else {
            map_y1 = (((anon_119_D_BORD_Y1 as i32) + (y)) + (1));
        }
        map_x2 = (((map_x1) + (w)) - (1));
        map_y2 = (((map_y1) + (h)) - (1));
        commands = (&mut okbtn as *mut TextButtonClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_65() });
            if (display != 0) {
                (unsafe { Hide_Mouse_63() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_61(
                            (anon_119_D_DIALOG_X as i32),
                            (anon_119_D_DIALOG_Y as i32),
                            (anon_119_D_DIALOG_W as i32),
                            (anon_119_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_62(
                            0,
                            (anon_119_D_DIALOG_X as i32),
                            (anon_119_D_DIALOG_Y as i32),
                            (anon_119_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Lock(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_29,
                            ))),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Draw_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_29,
                            ))),
                            (anon_119_D_BORD_X1 as i32),
                            (anon_119_D_BORD_Y1 as i32),
                            (anon_119_D_BORD_X2 as i32),
                            (anon_119_D_BORD_Y2 as i32),
                            5,
                        )
                    });
                    index = (anon_119_D_BORD_X1 as u32);
                    'loop_: while ((index) < (anon_119_D_BORD_X2 as u32)) {
                        'for_body: {
                            (unsafe {
                                GraphicViewPortClass::Put_Pixel(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicPage_29,
                                    ))),
                                    (index as i32),
                                    ((anon_119_D_BORD_Y1 as i32) - (1)),
                                    5,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Put_Pixel(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicPage_29,
                                    ))),
                                    (index as i32),
                                    ((anon_119_D_BORD_Y2 as i32) + (1)),
                                    5,
                                )
                            });
                        }
                        index = (index).wrapping_add((((320) / (24)) as u32));
                    }
                    index = (anon_119_D_BORD_Y1 as u32);
                    'loop_: while ((index) < (((anon_119_D_BORD_Y2 as i32) - (8)) as u32)) {
                        'for_body: {
                            (unsafe {
                                GraphicViewPortClass::Put_Pixel(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicPage_29,
                                    ))),
                                    ((anon_119_D_BORD_X1 as i32) - (1)),
                                    (index as i32),
                                    5,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Put_Pixel(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicPage_29,
                                    ))),
                                    ((anon_119_D_BORD_X2 as i32) + (1)),
                                    (index as i32),
                                    5,
                                )
                            });
                        }
                        index = (index).wrapping_add((((200) / (24)) as u32));
                    }
                    txt_x = (anon_119_D_DIALOG_CX as i32);
                    txt_y = ((anon_119_D_DIALOG_Y as i32) + (8));
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Clear Terrain".as_ptr(),
                            txt_x,
                            txt_y,
                            7,
                            0,
                            ((64) | (4)),
                        )
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print_60(c"Water".as_ptr(), txt_x, txt_y, 12, 0, ((64) | (4)))
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print_60(c"Tiberium".as_ptr(), txt_x, txt_y, 8, 0, ((64) | (4)))
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Rock/Wall/Road".as_ptr(),
                            txt_x,
                            txt_y,
                            6,
                            0,
                            ((64) | (4)),
                        )
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print_60(c"GDI Unit".as_ptr(), txt_x, txt_y, 13, 0, ((64) | (4)))
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print_60(c"Nod Unit".as_ptr(), txt_x, txt_y, 11, 0, ((64) | (4)))
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Neutral Unit".as_ptr(),
                            txt_x,
                            txt_y,
                            14,
                            0,
                            ((64) | (4)),
                        )
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Terrain Object".as_ptr(),
                            txt_x,
                            txt_y,
                            9,
                            0,
                            ((64) | (4)),
                        )
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Starting Cell".as_ptr(),
                            txt_x,
                            txt_y,
                            15,
                            0,
                            ((64) | (4)),
                        )
                    });
                    txt_x = ((anon_119_D_DIALOG_X as i32) + ((anon_119_D_DIALOG_W as i32) / (8)));
                    txt_y = (((((anon_119_D_DIALOG_Y as i32) + (anon_119_D_DIALOG_H as i32))
                        - (anon_119_D_OK_H as i32))
                        - (10))
                        - (33));
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"X".as_ptr(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Y".as_ptr(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Width".as_ptr(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Height".as_ptr(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Unlock(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_29,
                            ))),
                        )
                    });
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*commands)) });
                }
                if ((display as i32) >= (RedrawType_REDRAW_MAP as i32)) {
                    (unsafe {
                        GraphicViewPortClass::Lock(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_29,
                            ))),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_29,
                            ))),
                            ((anon_119_D_BORD_X1 as i32) + (1)),
                            ((anon_119_D_BORD_Y1 as i32) + (1)),
                            ((anon_119_D_BORD_X2 as i32) - (1)),
                            ((anon_119_D_BORD_Y2 as i32) - (1)),
                            0,
                        )
                    });
                    cell = 0;
                    'loop_: while ((cell) < (256)) {
                        'for_body: {
                            occupier = (unsafe {
                                CellClass::Cell_Occupier(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index(&raw mut (*this), cell)
                                    })),
                                )
                            });
                            if (occupier).is_null() {
                                color = (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_15))
                                    [(unsafe {
                                        CellClass::Land_Type(
                                            &raw mut (*(unsafe {
                                                MapClass::operator_index(&raw mut (*this), cell)
                                            })),
                                        )
                                    }) as usize]
                                    .Color;
                                (unsafe {
                                    let _x: i32 = (((anon_119_D_BORD_X1 as i32)
                                        + (unsafe { Cell_X_1(cell) }))
                                        + (1));
                                    let _y: i32 = (((anon_119_D_BORD_Y1 as i32)
                                        + (unsafe { Cell_Y_2(cell) }))
                                        + (1));
                                    GraphicViewPortClass::Put_Pixel(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_29,
                                        ))),
                                        _x,
                                        _y,
                                        color,
                                    )
                                });
                            }
                        }
                        cell.postfix_inc();
                    }
                    (unsafe {
                        GraphicViewPortClass::Unlock(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_29,
                            ))),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Draw_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_29,
                            ))),
                            map_x1,
                            map_y1,
                            map_x2,
                            map_y2,
                            15,
                        )
                    });
                    'switch: {
                        match { grabbed } {
                            __v if __v == 1 => {
                                (unsafe {
                                    let _x1: i32 = map_x1;
                                    let _y1: i32 = map_y1;
                                    let _x2: i32 = ((map_x1) + (5));
                                    let _y2: i32 = map_y1;
                                    GraphicViewPortClass::Draw_Line(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_29,
                                        ))),
                                        _x1,
                                        _y1,
                                        _x2,
                                        _y2,
                                        12,
                                    )
                                });
                                (unsafe {
                                    let _x1: i32 = map_x1;
                                    let _y1: i32 = map_y1;
                                    let _x2: i32 = map_x1;
                                    let _y2: i32 = ((map_y1) + (5));
                                    GraphicViewPortClass::Draw_Line(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_29,
                                        ))),
                                        _x1,
                                        _y1,
                                        _x2,
                                        _y2,
                                        12,
                                    )
                                });
                                break 'switch;
                            }
                            __v if __v == 2 => {
                                (unsafe {
                                    let _x1: i32 = map_x2;
                                    let _y1: i32 = map_y1;
                                    let _x2: i32 = ((map_x2) - (5));
                                    let _y2: i32 = map_y1;
                                    GraphicViewPortClass::Draw_Line(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_29,
                                        ))),
                                        _x1,
                                        _y1,
                                        _x2,
                                        _y2,
                                        12,
                                    )
                                });
                                (unsafe {
                                    let _x1: i32 = map_x2;
                                    let _y1: i32 = map_y1;
                                    let _x2: i32 = map_x2;
                                    let _y2: i32 = ((map_y1) + (5));
                                    GraphicViewPortClass::Draw_Line(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_29,
                                        ))),
                                        _x1,
                                        _y1,
                                        _x2,
                                        _y2,
                                        12,
                                    )
                                });
                                break 'switch;
                            }
                            __v if __v == 3 => {
                                (unsafe {
                                    let _x1: i32 = map_x2;
                                    let _y1: i32 = map_y2;
                                    let _x2: i32 = ((map_x2) - (5));
                                    let _y2: i32 = map_y2;
                                    GraphicViewPortClass::Draw_Line(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_29,
                                        ))),
                                        _x1,
                                        _y1,
                                        _x2,
                                        _y2,
                                        12,
                                    )
                                });
                                (unsafe {
                                    let _x1: i32 = map_x2;
                                    let _y1: i32 = map_y2;
                                    let _x2: i32 = map_x2;
                                    let _y2: i32 = ((map_y2) - (5));
                                    GraphicViewPortClass::Draw_Line(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_29,
                                        ))),
                                        _x1,
                                        _y1,
                                        _x2,
                                        _y2,
                                        12,
                                    )
                                });
                                break 'switch;
                            }
                            __v if __v == 4 => {
                                (unsafe {
                                    let _x1: i32 = map_x1;
                                    let _y1: i32 = map_y2;
                                    let _x2: i32 = ((map_x1) + (5));
                                    let _y2: i32 = map_y2;
                                    GraphicViewPortClass::Draw_Line(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_29,
                                        ))),
                                        _x1,
                                        _y1,
                                        _x2,
                                        _y2,
                                        12,
                                    )
                                });
                                (unsafe {
                                    let _x1: i32 = map_x1;
                                    let _y1: i32 = map_y2;
                                    let _x2: i32 = map_x1;
                                    let _y2: i32 = ((map_y2) - (5));
                                    GraphicViewPortClass::Draw_Line(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_29,
                                        ))),
                                        _x1,
                                        _y1,
                                        _x2,
                                        _y2,
                                        12,
                                    )
                                });
                                break 'switch;
                            }
                            __v if __v == 5 => {
                                (unsafe {
                                    GraphicViewPortClass::Draw_Rect(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_29,
                                        ))),
                                        map_x1,
                                        map_y1,
                                        map_x2,
                                        map_y2,
                                        12,
                                    )
                                });
                                break 'switch;
                            }
                            _ => {
                                break 'switch;
                            }
                        }
                    };
                    cell = 0;
                    'loop_: while ((cell) < (256)) {
                        'for_body: {
                            occupier = (unsafe {
                                CellClass::Cell_Occupier(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index(&raw mut (*this), cell)
                                    })),
                                )
                            });
                            if !(occupier).is_null() {
                                color = 9;
                                if (!(occupier).is_null())
                                    && ((unsafe {
                                        ObjectClass::Owner(&raw const (*(occupier).cast_const()))
                                    }) != (anon_10_HOUSE_NONE as i32))
                                {
                                    color = (*(*(unsafe {
                                        HouseClass::As_Pointer(
                                            (unsafe {
                                                ObjectClass::Owner(
                                                    &raw const (*(occupier).cast_const()),
                                                )
                                            }),
                                        )
                                    }))
                                    .Class)
                                        .Color;
                                }
                                (unsafe {
                                    let _x: i32 = (((anon_119_D_BORD_X1 as i32)
                                        + (unsafe { Cell_X_1(cell) }))
                                        + (1));
                                    let _y: i32 = (((anon_119_D_BORD_Y1 as i32)
                                        + (unsafe { Cell_Y_2(cell) }))
                                        + (1));
                                    GraphicViewPortClass::Put_Pixel(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_29,
                                        ))),
                                        _x,
                                        _y,
                                        color,
                                    )
                                });
                            }
                        }
                        cell.postfix_inc();
                    }
                    (unsafe {
                        let _x: i32 = (((anon_119_D_BORD_X1 as i32)
                            + (unsafe { Cell_X_1((*this).Waypoint[(26) as usize]) }))
                            + (1));
                        let _y: i32 = (((anon_119_D_BORD_Y1 as i32)
                            + (unsafe { Cell_Y_2((*this).Waypoint[(26) as usize]) }))
                            + (1));
                        GraphicViewPortClass::Put_Pixel(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_29,
                            ))),
                            _x,
                            _y,
                            15,
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_29,
                            ))),
                            ((anon_119_D_DIALOG_X as i32) + (7)),
                            (((((anon_119_D_DIALOG_Y as i32) + (anon_119_D_DIALOG_H as i32))
                                - (anon_119_D_OK_H as i32))
                                - (10))
                                - (22)),
                            (((anon_119_D_DIALOG_X as i32) + (anon_119_D_DIALOG_W as i32)) - (7)),
                            ((((((anon_119_D_DIALOG_Y as i32) + (anon_119_D_DIALOG_H as i32))
                                - (anon_119_D_OK_H as i32))
                                - (10))
                                - (22))
                                + (10)),
                            0,
                        )
                    });
                    txt_x = ((anon_119_D_DIALOG_X as i32) + ((anon_119_D_DIALOG_W as i32) / (8)));
                    txt_y = (((((anon_119_D_DIALOG_Y as i32) + (anon_119_D_DIALOG_H as i32))
                        - (anon_119_D_OK_H as i32))
                        - (10))
                        - (22));
                    (unsafe {
                        sprintf_117(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(((map_x1) - (anon_119_D_BORD_X1 as i32)) - (1)).into()]),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            (txt.as_mut_ptr()).cast_const(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        sprintf_117(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(((map_y1) - (anon_119_D_BORD_Y1 as i32)) - (1)).into()]),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            (txt.as_mut_ptr()).cast_const(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        sprintf_117(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(((map_x2) - (map_x1)) + (1)).into()]),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            (txt.as_mut_ptr()).cast_const(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        sprintf_117(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(((map_y2) - (map_y1)) + (1)).into()]),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            (txt.as_mut_ptr()).cast_const(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                }
                (unsafe { Show_Mouse_64() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            if ((grabbed) == (0)) {
                'switch: {
                    match { input } {
                        __v if __v == (13) || __v == ((anon_120_BUTTON_OK as i32) | (32768)) => {
                            cancel = false;
                            process = false;
                            break 'switch;
                        }
                        __v if __v == (27)
                            || __v == ((anon_120_BUTTON_CANCEL as i32) | (32768)) =>
                        {
                            cancel = true;
                            process = false;
                            break 'switch;
                        }
                        __v if __v == 513 => {
                            delta1 =
                                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQX)
                                    - (map_x1))
                                    .abs();
                            delta2 =
                                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQY)
                                    - (map_y1))
                                    .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 1;
                                mx = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQX;
                                my = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 =
                                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQX)
                                    - (map_x2))
                                    .abs();
                            delta2 =
                                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQY)
                                    - (map_y1))
                                    .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 2;
                                mx = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQX;
                                my = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 =
                                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQX)
                                    - (map_x2))
                                    .abs();
                            delta2 =
                                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQY)
                                    - (map_y2))
                                    .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 3;
                                mx = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQX;
                                my = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 =
                                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQX)
                                    - (map_x1))
                                    .abs();
                            delta2 =
                                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQY)
                                    - (map_y2))
                                    .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 4;
                                mx = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQX;
                                my = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 =
                                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQX)
                                    - (((map_x1) + (map_x2)) / (2)))
                                    .abs();
                            delta2 =
                                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQY)
                                    - (((map_y1) + (map_y2)) / (2)))
                                    .abs();
                            if ((delta1) < (((map_x2) - (map_x1)) / (4)))
                                && ((delta2) < (((map_y2) - (map_y1)) / (4)))
                            {
                                grabbed = 5;
                                mx = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQX;
                                my = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31)))
                                    .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                            }
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
            } else {
                'switch: {
                    match { input } {
                        __v if __v == ((513) | (16384)) => {
                            grabbed = 0;
                            display = RedrawType_REDRAW_MAP;
                            break 'switch;
                        }
                        _ => {
                            delta1 = ((unsafe { Get_Mouse_X_57() }) - (mx));
                            delta2 = ((unsafe { Get_Mouse_Y_58() }) - (my));
                            if ((delta1) == (0)) && ((delta2) == (0)) {
                                break 'switch;
                            }
                            if ((grabbed) == (1)) {
                                map_x1 += delta1;
                                if ((map_x1) > ((map_x2) - (2))) {
                                    map_x1 = ((map_x2) - (2));
                                } else {
                                    if ((map_x1) < ((anon_119_D_BORD_X1 as i32) + (2))) {
                                        map_x1 = ((anon_119_D_BORD_X1 as i32) + (2));
                                    }
                                }
                                map_y1 += delta2;
                                if ((map_y1) > ((map_y2) - (2))) {
                                    map_y1 = ((map_y2) - (2));
                                } else {
                                    if ((map_y1) < ((anon_119_D_BORD_Y1 as i32) + (2))) {
                                        map_y1 = ((anon_119_D_BORD_Y1 as i32) + (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X_57() });
                                my = (unsafe { Get_Mouse_Y_58() });
                            }
                            if ((grabbed) == (2)) {
                                map_x2 += delta1;
                                if ((map_x2) < ((map_x1) + (2))) {
                                    map_x2 = ((map_x1) + (2));
                                } else {
                                    if ((map_x2) > ((anon_119_D_BORD_X2 as i32) - (2))) {
                                        map_x2 = ((anon_119_D_BORD_X2 as i32) - (2));
                                    }
                                }
                                map_y1 += delta2;
                                if ((map_y1) > ((map_y2) - (2))) {
                                    map_y1 = ((map_y2) - (2));
                                } else {
                                    if ((map_y1) < ((anon_119_D_BORD_Y1 as i32) + (2))) {
                                        map_y1 = ((anon_119_D_BORD_Y1 as i32) + (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X_57() });
                                my = (unsafe { Get_Mouse_Y_58() });
                            }
                            if ((grabbed) == (3)) {
                                map_x2 += delta1;
                                if ((map_x2) < ((map_x1) + (2))) {
                                    map_x2 = ((map_x1) + (2));
                                } else {
                                    if ((map_x2) > ((anon_119_D_BORD_X2 as i32) - (2))) {
                                        map_x2 = ((anon_119_D_BORD_X2 as i32) - (2));
                                    }
                                }
                                map_y2 += delta2;
                                if ((map_y2) < ((map_y1) + (2))) {
                                    map_y2 = ((map_y1) + (2));
                                } else {
                                    if ((map_y2) > ((anon_119_D_BORD_Y2 as i32) - (2))) {
                                        map_y2 = ((anon_119_D_BORD_Y2 as i32) - (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X_57() });
                                my = (unsafe { Get_Mouse_Y_58() });
                            }
                            if ((grabbed) == (4)) {
                                map_x1 += delta1;
                                if ((map_x1) > ((map_x2) - (2))) {
                                    map_x1 = ((map_x2) - (2));
                                } else {
                                    if ((map_x1) < ((anon_119_D_BORD_X1 as i32) + (2))) {
                                        map_x1 = ((anon_119_D_BORD_X1 as i32) + (2));
                                    }
                                }
                                map_y2 += delta2;
                                if ((map_y2) < ((map_y1) + (2))) {
                                    map_y2 = ((map_y1) + (2));
                                } else {
                                    if ((map_y2) > ((anon_119_D_BORD_Y2 as i32) - (2))) {
                                        map_y2 = ((anon_119_D_BORD_Y2 as i32) - (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X_57() });
                                my = (unsafe { Get_Mouse_Y_58() });
                            }
                            if ((grabbed) == (5)) {
                                if (((map_x1) + (delta1)) > ((anon_119_D_BORD_X1 as i32) + (1)))
                                    && (((map_x2) + (delta1)) < ((anon_119_D_BORD_X2 as i32) - (1)))
                                {
                                    map_x1 += delta1;
                                    map_x2 += delta1;
                                }
                                if (((map_y1) + (delta2)) > ((anon_119_D_BORD_Y1 as i32) + (1)))
                                    && (((map_y2) + (delta2)) < ((anon_119_D_BORD_Y2 as i32) - (1)))
                                {
                                    map_y1 += delta2;
                                    map_y2 += delta2;
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X_57() });
                                my = (unsafe { Get_Mouse_Y_58() });
                            }
                            break 'switch;
                        }
                    }
                };
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_28)),
            )
        });
        (unsafe { Flag_To_Redraw_66(true) });
        (unsafe { MouseClass::Render(this) });
        if cancel {
            return (-1_i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_33)) =
            (((map_x1) - (anon_119_D_BORD_X1 as i32)) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_34)) =
            (((map_y1) - (anon_119_D_BORD_Y1 as i32)) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_35)) =
            (((map_x2) - (map_x1)) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_36)) =
            (((map_y2) - (map_y1)) + (1));
        if ((unsafe { Cell_X_1((*this).Waypoint[(26) as usize]) })
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_33)))
        {
            (*this).Waypoint[(26) as usize] = (unsafe {
                XY_Cell_0(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_33)),
                    (unsafe { Cell_Y_2((*this).Waypoint[(26) as usize]) }),
                )
            });
        }
        if ((unsafe { Cell_X_1((*this).Waypoint[(26) as usize]) })
            > (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_33))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_35)))
                - (1)))
        {
            (*this).Waypoint[(26) as usize] = (unsafe {
                XY_Cell_0(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_33))
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_35)))
                        - (1)),
                    (unsafe { Cell_Y_2((*this).Waypoint[(26) as usize]) }),
                )
            });
        }
        if ((unsafe { Cell_Y_2((*this).Waypoint[(26) as usize]) })
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_34)))
        {
            (*this).Waypoint[(26) as usize] = (unsafe {
                XY_Cell_0(
                    (unsafe { Cell_X_1((*this).Waypoint[(26) as usize]) }),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_34)),
                )
            });
        }
        if ((unsafe { Cell_Y_2((*this).Waypoint[(26) as usize]) })
            > (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_34))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_36)))
                - (1)))
        {
            (*this).Waypoint[(26) as usize] = (unsafe {
                XY_Cell_0(
                    (unsafe { Cell_X_1((*this).Waypoint[(26) as usize]) }),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_34))
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_36)))
                        - (1)),
                )
            });
        }
        return (0);
    }
}
pub type anon_119 = u32;
pub const anon_119_D_DIALOG_W: anon_119 = 480;
pub const anon_119_D_DIALOG_H: anon_119 = 280;
pub const anon_119_D_DIALOG_X: anon_119 = 80;
pub const anon_119_D_DIALOG_Y: anon_119 = 60;
pub const anon_119_D_DIALOG_CX: anon_119 = 320;
pub const anon_119_D_TXT8_H: anon_119 = 22;
pub const anon_119_D_MARGIN: anon_119 = 14;
pub const anon_119_D_BORD_X1: anon_119 = 152;
pub const anon_119_D_BORD_Y1: anon_119 = 70;
pub const anon_119_D_BORD_X2: anon_119 = 249;
pub const anon_119_D_BORD_Y2: anon_119 = 167;
pub const anon_119_D_OK_W: anon_119 = 90;
pub const anon_119_D_OK_H: anon_119 = 18;
pub const anon_119_D_OK_X: anon_119 = 225;
pub const anon_119_D_OK_Y: anon_119 = 308;
pub const anon_119_D_CANCEL_W: anon_119 = 90;
pub const anon_119_D_CANCEL_H: anon_119 = 18;
pub const anon_119_D_CANCEL_X: anon_119 = 325;
pub const anon_119_D_CANCEL_Y: anon_119 = 308;
pub type anon_120 = u32;
pub const anon_120_BUTTON_OK: anon_120 = 100;
pub const anon_120_BUTTON_CANCEL: anon_120 = 101;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_MAP: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
impl MapEditClass {
    pub unsafe fn Scenario_Dialog(this: *mut Self) -> i32 {
        let mut input: i32 = 0_i32;
        let mut process: bool = false;
        let mut display: RedrawType = 0_u32;
        let mut cancel: bool = false;
        let mut theater: i32 = 0_i32;
        let mut orig_theater: i32 = 0_i32;
        let mut gdi_credits: i32 = 0_i32;
        let mut nod_credits: i32 = 0_i32;
        let mut neut_credits: i32 = 0_i32;
        let mut gdi_edge: i32 = 0_i32;
        let mut nod_edge: i32 = 0_i32;
        let mut level_buf: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut gdicred_buf: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut nodcred_buf: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut neutcred_buf: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut theater_mask: u8 = 0_u8;
        let mut terrain: *mut TerrainClass = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            theaterbtn,
            ListClass(
                (anon_122_LIST_THEATER as i32),
                (anon_121_D_THEATER_X as i32),
                (anon_121_D_THEATER_Y as i32),
                (anon_121_D_THEATER_W as i32),
                (anon_121_D_THEATER_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve_76(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve_76(c"BTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            leveledt,
            EditClass(
                (anon_122_TEDIT_GDICRED as i32),
                level_buf.as_mut_ptr(),
                4,
                (((8) | (16)) | (32)),
                (anon_121_D_LEVEL_X as i32),
                (anon_121_D_LEVEL_Y as i32),
                (anon_121_D_LEVEL_W as i32),
                (anon_121_D_LEVEL_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            )
        );
        object_unsafe!(
            gdicred,
            EditClass(
                (anon_122_TEDIT_GDICRED as i32),
                gdicred_buf.as_mut_ptr(),
                8,
                (((8) | (16)) | (32)),
                (anon_121_D_GDICRED_X as i32),
                (anon_121_D_GDICRED_Y as i32),
                (anon_121_D_GDICRED_W as i32),
                (anon_121_D_GDICRED_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            )
        );
        object_unsafe!(
            nodcred,
            EditClass(
                (anon_122_TEDIT_NODCRED as i32),
                nodcred_buf.as_mut_ptr(),
                8,
                (((8) | (16)) | (32)),
                (anon_121_D_NODCRED_X as i32),
                (anon_121_D_NODCRED_Y as i32),
                (anon_121_D_NODCRED_W as i32),
                (anon_121_D_NODCRED_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            )
        );
        object_unsafe!(
            neutcred,
            EditClass(
                (anon_122_TEDIT_NEUTCRED as i32),
                neutcred_buf.as_mut_ptr(),
                8,
                (((8) | (16)) | (32)),
                (anon_121_D_NEUTCRED_X as i32),
                (anon_121_D_NEUTCRED_Y as i32),
                (anon_121_D_NEUTCRED_W as i32),
                (anon_121_D_NEUTCRED_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            )
        );
        object_unsafe!(
            gdinbtn,
            TextButtonClass::construct_1(
                (anon_122_BUTTON_GDI_N as i32),
                102,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_GDIN_X as i32),
                (anon_121_D_GDIN_Y as i32),
                (anon_121_D_GDIN_W as i32),
                (anon_121_D_GDIN_H as i32)
            )
        );
        object_unsafe!(
            gdiebtn,
            TextButtonClass::construct_1(
                (anon_122_BUTTON_GDI_E as i32),
                105,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_GDIE_X as i32),
                (anon_121_D_GDIE_Y as i32),
                (anon_121_D_GDIE_W as i32),
                (anon_121_D_GDIE_H as i32)
            )
        );
        object_unsafe!(
            gdisbtn,
            TextButtonClass::construct_1(
                (anon_122_BUTTON_GDI_S as i32),
                103,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_GDIS_X as i32),
                (anon_121_D_GDIS_Y as i32),
                (anon_121_D_GDIS_W as i32),
                (anon_121_D_GDIS_H as i32)
            )
        );
        object_unsafe!(
            gdiwbtn,
            TextButtonClass::construct_1(
                (anon_122_BUTTON_GDI_W as i32),
                104,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_GDIW_X as i32),
                (anon_121_D_GDIW_Y as i32),
                (anon_121_D_GDIW_W as i32),
                (anon_121_D_GDIW_H as i32)
            )
        );
        object_unsafe!(
            nodnbtn,
            TextButtonClass::construct_1(
                (anon_122_BUTTON_NOD_N as i32),
                102,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_NODN_X as i32),
                (anon_121_D_NODN_Y as i32),
                (anon_121_D_NODN_W as i32),
                (anon_121_D_NODN_H as i32)
            )
        );
        object_unsafe!(
            nodebtn,
            TextButtonClass::construct_1(
                (anon_122_BUTTON_NOD_E as i32),
                105,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_NODE_X as i32),
                (anon_121_D_NODE_Y as i32),
                (anon_121_D_NODE_W as i32),
                (anon_121_D_NODE_H as i32)
            )
        );
        object_unsafe!(
            nodsbtn,
            TextButtonClass::construct_1(
                (anon_122_BUTTON_NOD_S as i32),
                103,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_NODS_X as i32),
                (anon_121_D_NODS_Y as i32),
                (anon_121_D_NODS_W as i32),
                (anon_121_D_NODS_H as i32)
            )
        );
        object_unsafe!(
            nodwbtn,
            TextButtonClass::construct_1(
                (anon_122_BUTTON_NOD_W as i32),
                104,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_NODW_X as i32),
                (anon_121_D_NODW_Y as i32),
                (anon_121_D_NODW_W as i32),
                (anon_121_D_NODW_H as i32)
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_122_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_OK_X as i32),
                (anon_121_D_OK_Y as i32),
                (anon_121_D_OK_W as i32),
                (anon_121_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_122_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_CANCEL_X as i32),
                (anon_121_D_CANCEL_Y as i32),
                (anon_121_D_CANCEL_W as i32),
                (anon_121_D_CANCEL_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_59((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_30)))
        });
        (unsafe { ListClass::Add_Item(&raw mut theaterbtn, c"Desert".as_ptr()) });
        (unsafe { ListClass::Add_Item(&raw mut theaterbtn, c"Jungle".as_ptr()) });
        (unsafe { ListClass::Add_Item(&raw mut theaterbtn, c"Temperate".as_ptr()) });
        (unsafe { ListClass::Add_Item(&raw mut theaterbtn, c"Winter".as_ptr()) });
        orig_theater = {
            theater = (*std::cell::LazyCell::force_mut(&mut *&raw mut Theater_12));
            theater
        };
        if (((*this).ScenPlayer as i32) != (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            gdi_credits = ((((*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) }))
                .Credits as i64)
                / (1000_i64)) as i32);
            nod_credits = ((((*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) }))
                .Credits as i64)
                / (1000_i64)) as i32);
            neut_credits = ((((*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_NEUTRAL as i32)) }))
                .Credits as i64)
                / (1000_i64)) as i32);
            gdi_edge = (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) })).Edge;
            nod_edge = (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) })).Edge;
        } else {
            gdi_credits = 0;
            nod_credits = 0;
            neut_credits = 0;
            gdi_edge = (anon_13_SOURCE_NONE as i32);
            nod_edge = (anon_13_SOURCE_NONE as i32);
        }
        commands = (&mut theaterbtn as *mut ListClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut leveledt, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdicred, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodcred, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut neutcred, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdinbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdiebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdisbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdiwbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodnbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodsbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodwbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        if ((gdi_edge) == (anon_13_SOURCE_NORTH as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut gdinbtn) });
        }
        if ((gdi_edge) == (anon_13_SOURCE_EAST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut gdiebtn) });
        }
        if ((gdi_edge) == (anon_13_SOURCE_SOUTH as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut gdisbtn) });
        }
        if ((gdi_edge) == (anon_13_SOURCE_WEST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut gdiwbtn) });
        }
        if ((nod_edge) == (anon_13_SOURCE_NORTH as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut nodnbtn) });
        }
        if ((nod_edge) == (anon_13_SOURCE_EAST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut nodebtn) });
        }
        if ((nod_edge) == (anon_13_SOURCE_SOUTH as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut nodsbtn) });
        }
        if ((nod_edge) == (anon_13_SOURCE_WEST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut nodwbtn) });
        }
        (unsafe {
            sprintf_117(
                level_buf.as_mut_ptr(),
                c"%ld".as_ptr(),
                Box::new([(*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_16)).into()]),
            )
        });
        (unsafe {
            EditClass::Set_Text(&raw mut leveledt, (level_buf.as_mut_ptr()).cast_const(), 4)
        });
        (unsafe {
            sprintf_117(
                gdicred_buf.as_mut_ptr(),
                c"%ld".as_ptr(),
                Box::new([(gdi_credits).into()]),
            )
        });
        (unsafe {
            EditClass::Set_Text(&raw mut gdicred, (gdicred_buf.as_mut_ptr()).cast_const(), 8)
        });
        (unsafe {
            sprintf_117(
                nodcred_buf.as_mut_ptr(),
                c"%ld".as_ptr(),
                Box::new([(nod_credits).into()]),
            )
        });
        (unsafe {
            EditClass::Set_Text(&raw mut nodcred, (nodcred_buf.as_mut_ptr()).cast_const(), 8)
        });
        (unsafe {
            sprintf_117(
                neutcred_buf.as_mut_ptr(),
                c"%ld".as_ptr(),
                Box::new([(neut_credits).into()]),
            )
        });
        (unsafe {
            EditClass::Set_Text(
                &raw mut neutcred,
                (neutcred_buf.as_mut_ptr()).cast_const(),
                8,
            )
        });
        (unsafe {
            ListClass::Set_Selected_Index(
                &raw mut theaterbtn,
                (((orig_theater) - (anon_11_THEATER_NONE as i32)) - (1)),
            )
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_65() });
            if (display != 0) {
                (unsafe { Hide_Mouse_63() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_61(
                            (anon_121_D_DIALOG_X as i32),
                            (anon_121_D_DIALOG_Y as i32),
                            (anon_121_D_DIALOG_W as i32),
                            (anon_121_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_62(
                            0,
                            (anon_121_D_DIALOG_X as i32),
                            (anon_121_D_DIALOG_Y as i32),
                            (anon_121_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Theater".as_ptr(),
                            ((anon_121_D_THEATER_X as i32) + ((anon_121_D_THEATER_W as i32) / (2))),
                            ((anon_121_D_THEATER_Y as i32) - (anon_121_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Build Level".as_ptr(),
                            (anon_121_D_LEVEL_X as i32),
                            (anon_121_D_LEVEL_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Credits/1000".as_ptr(),
                            ((anon_121_D_GDICRED_X as i32) + ((anon_121_D_GDICRED_W as i32) / (2))),
                            ((anon_121_D_GDICRED_Y as i32) - (anon_121_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"GDI".as_ptr(),
                            ((anon_121_D_GDICRED_X as i32) - (5)),
                            (anon_121_D_GDICRED_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"NOD".as_ptr(),
                            ((anon_121_D_NODCRED_X as i32) - (5)),
                            (anon_121_D_NODCRED_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Neutral".as_ptr(),
                            ((anon_121_D_NEUTCRED_X as i32) - (5)),
                            (anon_121_D_NEUTCRED_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Reinforcements".as_ptr(),
                            (anon_121_D_DIALOG_CX as i32),
                            (((anon_121_D_LEVEL_Y as i32) + (anon_121_D_LEVEL_H as i32))
                                + (anon_121_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"GDI".as_ptr(),
                            ((anon_121_D_GDIN_X as i32) + ((anon_121_D_GDIN_W as i32) / (2))),
                            ((anon_121_D_GDIN_Y as i32) - (anon_121_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"NOD".as_ptr(),
                            ((anon_121_D_NODN_X as i32) + ((anon_121_D_NODN_W as i32) / (2))),
                            ((anon_121_D_NODN_Y as i32) - (anon_121_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                }
                (unsafe { Show_Mouse_64() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_122_TEDIT_GDICRED as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_122_TEDIT_NODCRED as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_122_TEDIT_NEUTCRED as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_GDI_N as i32) | (32768)) => {
                        gdi_edge = (anon_13_SOURCE_NORTH as i32);
                        (unsafe { GadgetClass::Turn_On(&raw mut gdinbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiebtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdisbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiwbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_GDI_E as i32) | (32768)) => {
                        gdi_edge = (anon_13_SOURCE_EAST as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdinbtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut gdiebtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdisbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiwbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_GDI_S as i32) | (32768)) => {
                        gdi_edge = (anon_13_SOURCE_SOUTH as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdinbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiebtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut gdisbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiwbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_GDI_W as i32) | (32768)) => {
                        gdi_edge = (anon_13_SOURCE_WEST as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdinbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiebtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdisbtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut gdiwbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_NOD_N as i32) | (32768)) => {
                        nod_edge = (anon_13_SOURCE_NORTH as i32);
                        (unsafe { GadgetClass::Turn_On(&raw mut nodnbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodebtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodsbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodwbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_NOD_E as i32) | (32768)) => {
                        nod_edge = (anon_13_SOURCE_EAST as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodnbtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut nodebtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodsbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodwbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_NOD_S as i32) | (32768)) => {
                        nod_edge = (anon_13_SOURCE_SOUTH as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodnbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodebtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut nodsbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodwbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_NOD_W as i32) | (32768)) => {
                        nod_edge = (anon_13_SOURCE_WEST as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodnbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodebtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodsbtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut nodwbtn) });
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_122_BUTTON_OK as i32) | (32768)) => {
                        cancel = false;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_122_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_28)),
            )
        });
        (unsafe { Flag_To_Redraw_66(true) });
        (unsafe { MouseClass::Render(this) });
        if cancel {
            return (-1_i32);
        }
        if (((*this).ScenPlayer as i32) != (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            gdi_credits = ((unsafe { atol_123((gdicred_buf.as_mut_ptr()).cast_const()) }) as i32);
            nod_credits = ((unsafe { atol_123((nodcred_buf.as_mut_ptr()).cast_const()) }) as i32);
            neut_credits = ((unsafe { atol_123((neutcred_buf.as_mut_ptr()).cast_const()) }) as i32);
            (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) })).Credits =
                (((gdi_credits as i64) * (1000_i64)) as i32);
            (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) })).Credits =
                (((nod_credits as i64) * (1000_i64)) as i32);
            (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_NEUTRAL as i32)) })).Credits =
                (((neut_credits as i64) * (1000_i64)) as i32);
            (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) })).Edge = gdi_edge;
            (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) })).Edge = nod_edge;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_16)) =
            (unsafe { atoi_118((level_buf.as_mut_ptr()).cast_const()) });
        theater = ((((anon_11_THEATER_NONE as i32) + (1))
            + (unsafe { ListClass::Current_Index(&raw mut theaterbtn) }))
            as i32);
        if ((theater) != (orig_theater)) {
            i = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    if (((*(unsafe { MapClass::operator_index(&raw mut (*this), i) })).TType)
                        != (-1_i32))
                    {
                        theater_mask = (*(unsafe {
                            TemplateTypeClass::As_Reference(
                                (*(unsafe { MapClass::operator_index(&raw mut (*this), i) })).TType,
                            )
                        }))
                        .Theater;
                        if (((theater_mask as i32) & ((1) << (theater))) == (0)) {
                            (*(unsafe { MapClass::operator_index(&raw mut (*this), i) })).TType =
                                -1_i32;
                            (*(unsafe { MapClass::operator_index(&raw mut (*this), i) })).TIcon = 0;
                        }
                    }
                    terrain = (unsafe {
                        CellClass::Cell_Terrain(
                            &raw mut (*(unsafe { MapClass::operator_index(&raw mut (*this), i) })),
                        )
                    });
                    if !(terrain).is_null() {
                        theater_mask = (*(*terrain).Class).Theater;
                        if (((theater_mask as i32) & ((1) << (theater))) == (0)) {
                            {
                                let __p = terrain;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    }
                }
                i.postfix_inc();
            }
            (unsafe { Init_Theater_56(theater) });
            (unsafe { TerrainTypeClass::Init(theater) });
            (unsafe { TemplateTypeClass::Init(theater) });
            (unsafe { OverlayTypeClass::Init(theater) });
            (unsafe { UnitTypeClass::Init(theater) });
            (unsafe { InfantryTypeClass::Init(theater) });
            (unsafe { BuildingTypeClass::Init(theater) });
            (unsafe { BulletTypeClass::Init(theater) });
            (unsafe { AnimTypeClass::Init(theater) });
            (unsafe { AircraftTypeClass::Init(theater) });
            (unsafe { SmudgeTypeClass::Init(theater) });
        }
        return (0);
    }
}
pub type anon_121 = u32;
pub const anon_121_D_DIALOG_W: anon_121 = 544;
pub const anon_121_D_DIALOG_H: anon_121 = 320;
pub const anon_121_D_DIALOG_X: anon_121 = 48;
pub const anon_121_D_DIALOG_Y: anon_121 = 40;
pub const anon_121_D_DIALOG_CX: anon_121 = 320;
pub const anon_121_D_TXT8_H: anon_121 = 22;
pub const anon_121_D_MARGIN: anon_121 = 14;
pub const anon_121_D_THEATER_W: anon_121 = 200;
pub const anon_121_D_THEATER_H: anon_121 = 68;
pub const anon_121_D_THEATER_X: anon_121 = 62;
pub const anon_121_D_THEATER_Y: anon_121 = 76;
pub const anon_121_D_LEVEL_W: anon_121 = 80;
pub const anon_121_D_LEVEL_H: anon_121 = 18;
pub const anon_121_D_LEVEL_X: anon_121 = 182;
pub const anon_121_D_LEVEL_Y: anon_121 = 158;
pub const anon_121_D_GDICRED_W: anon_121 = 120;
pub const anon_121_D_GDICRED_H: anon_121 = 18;
pub const anon_121_D_GDICRED_X: anon_121 = 458;
pub const anon_121_D_GDICRED_Y: anon_121 = 76;
pub const anon_121_D_NODCRED_W: anon_121 = 120;
pub const anon_121_D_NODCRED_H: anon_121 = 18;
pub const anon_121_D_NODCRED_X: anon_121 = 458;
pub const anon_121_D_NODCRED_Y: anon_121 = 94;
pub const anon_121_D_NEUTCRED_W: anon_121 = 120;
pub const anon_121_D_NEUTCRED_H: anon_121 = 18;
pub const anon_121_D_NEUTCRED_X: anon_121 = 458;
pub const anon_121_D_NEUTCRED_Y: anon_121 = 112;
pub const anon_121_D_GDIN_W: anon_121 = 26;
pub const anon_121_D_GDIN_H: anon_121 = 18;
pub const anon_121_D_GDIN_X: anon_121 = 263;
pub const anon_121_D_GDIN_Y: anon_121 = 248;
pub const anon_121_D_GDIS_W: anon_121 = 26;
pub const anon_121_D_GDIS_H: anon_121 = 18;
pub const anon_121_D_GDIS_X: anon_121 = 263;
pub const anon_121_D_GDIS_Y: anon_121 = 284;
pub const anon_121_D_GDIW_W: anon_121 = 26;
pub const anon_121_D_GDIW_H: anon_121 = 18;
pub const anon_121_D_GDIW_X: anon_121 = 237;
pub const anon_121_D_GDIW_Y: anon_121 = 266;
pub const anon_121_D_GDIE_W: anon_121 = 26;
pub const anon_121_D_GDIE_H: anon_121 = 18;
pub const anon_121_D_GDIE_X: anon_121 = 289;
pub const anon_121_D_GDIE_Y: anon_121 = 266;
pub const anon_121_D_NODN_W: anon_121 = 26;
pub const anon_121_D_NODN_H: anon_121 = 18;
pub const anon_121_D_NODN_X: anon_121 = 351;
pub const anon_121_D_NODN_Y: anon_121 = 248;
pub const anon_121_D_NODS_W: anon_121 = 26;
pub const anon_121_D_NODS_H: anon_121 = 18;
pub const anon_121_D_NODS_X: anon_121 = 351;
pub const anon_121_D_NODS_Y: anon_121 = 284;
pub const anon_121_D_NODW_W: anon_121 = 26;
pub const anon_121_D_NODW_H: anon_121 = 18;
pub const anon_121_D_NODW_X: anon_121 = 325;
pub const anon_121_D_NODW_Y: anon_121 = 266;
pub const anon_121_D_NODE_W: anon_121 = 26;
pub const anon_121_D_NODE_H: anon_121 = 18;
pub const anon_121_D_NODE_X: anon_121 = 377;
pub const anon_121_D_NODE_Y: anon_121 = 266;
pub const anon_121_D_OK_W: anon_121 = 90;
pub const anon_121_D_OK_H: anon_121 = 18;
pub const anon_121_D_OK_X: anon_121 = 225;
pub const anon_121_D_OK_Y: anon_121 = 328;
pub const anon_121_D_CANCEL_W: anon_121 = 90;
pub const anon_121_D_CANCEL_H: anon_121 = 18;
pub const anon_121_D_CANCEL_X: anon_121 = 325;
pub const anon_121_D_CANCEL_Y: anon_121 = 328;
pub type anon_122 = u32;
pub const anon_122_LIST_THEATER: anon_122 = 100;
pub const anon_122_TEDIT_LEVEL: anon_122 = 101;
pub const anon_122_TEDIT_GDICRED: anon_122 = 102;
pub const anon_122_TEDIT_NODCRED: anon_122 = 103;
pub const anon_122_TEDIT_NEUTCRED: anon_122 = 104;
pub const anon_122_BUTTON_GDI_N: anon_122 = 105;
pub const anon_122_BUTTON_GDI_E: anon_122 = 106;
pub const anon_122_BUTTON_GDI_S: anon_122 = 107;
pub const anon_122_BUTTON_GDI_W: anon_122 = 108;
pub const anon_122_BUTTON_NOD_N: anon_122 = 109;
pub const anon_122_BUTTON_NOD_E: anon_122 = 110;
pub const anon_122_BUTTON_NOD_S: anon_122 = 111;
pub const anon_122_BUTTON_NOD_W: anon_122 = 112;
pub const anon_122_BUTTON_OK: anon_122 = 113;
pub const anon_122_BUTTON_CANCEL: anon_122 = 114;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
impl MapEditClass {
    pub unsafe fn Handle_Triggers(this: *mut Self) {
        let mut rc: i32 = 0_i32;
        'loop_: while true {
            rc = (unsafe { MapEditClass::Select_Trigger(this) });
            if ((rc) == (0)) {
                break;
            }
            if ((rc) == (1)) && (!((*this).CurTrigger).is_null()) {
                if ((unsafe { MapEditClass::Edit_Trigger(this) }) == (0)) {
                    (*this).Changed = 1;
                }
            }
            if ((rc) == (2)) {
                (*this).CurTrigger = {
                    let __p: *mut TriggerClass = Box::leak(Box::new(<TriggerClass>::zero_init()));
                    DefaultConstructibleUnsafe::default_constructor(__p);
                    __p
                };
                if !((*this).CurTrigger).is_null() {
                    if ((unsafe { MapEditClass::Edit_Trigger(this) }) == (-1_i32)) {
                        {
                            let __p = (*this).CurTrigger;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        (*this).CurTrigger = std::ptr::null_mut();
                    } else {
                        (*this).Changed = 1;
                    }
                } else {
                    (unsafe {
                        CCMessageBoxClass::Process_1(
                            &raw mut (*(unsafe { CCMessageBox_77() })),
                            c"No more triggers available.".as_ptr(),
                        )
                    });
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut HiddenPage_28,
                            )),
                        )
                    });
                    (unsafe { Flag_To_Redraw_66(true) });
                    (unsafe { MouseClass::Render(this) });
                }
            }
            if ((rc) == (3)) {
                if !((*this).CurTrigger).is_null() {
                    (unsafe { TriggerClass::Remove(&raw mut (*(*this).CurTrigger)) });
                    (*this).CurTrigger = std::ptr::null_mut();
                    (*this).Changed = 1;
                }
            }
        }
        if !((*this).CurTrigger).is_null() {
            if !(unsafe { TriggerClass::Event_Need_Object((*(*this).CurTrigger).Event) }) {
                (*this).CurTrigger = std::ptr::null_mut();
            }
        }
    }
}
impl MapEditClass {
    pub unsafe fn Select_Trigger(this: *mut Self) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut trigtext: [*mut libc::c_char; 61] = [std::ptr::null_mut(); 61];
        let mut input: i32 = 0_i32;
        let mut edit_trig: bool = false;
        let mut new_trig: bool = false;
        let mut del_trig: bool = false;
        let mut i: i32 = 0_i32;
        let mut def_idx: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            triggerlist,
            ListClass(
                (anon_125_TRIGGER_LIST as i32),
                (anon_124_D_LIST_X as i32),
                (anon_124_D_LIST_Y as i32),
                (anon_124_D_LIST_W as i32),
                (anon_124_D_LIST_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve_76(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve_76(c"BTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            editbtn,
            TextButtonClass::construct_2(
                (anon_125_BUTTON_EDIT as i32),
                c"Edit".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_124_D_EDIT_X as i32),
                (anon_124_D_EDIT_Y as i32),
                (anon_124_D_EDIT_W as i32),
                (anon_124_D_EDIT_H as i32)
            )
        );
        object_unsafe!(
            newbtn,
            TextButtonClass::construct_2(
                (anon_125_BUTTON_NEW as i32),
                c"New".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_124_D_NEW_X as i32),
                (anon_124_D_NEW_Y as i32),
                (anon_124_D_NEW_W as i32),
                (anon_124_D_NEW_H as i32)
            )
        );
        object_unsafe!(
            deletebtn,
            TextButtonClass::construct_2(
                (anon_125_BUTTON_DELETE as i32),
                c"Delete".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_124_D_DELETE_X as i32),
                (anon_124_D_DELETE_Y as i32),
                (anon_124_D_DELETE_W as i32),
                (anon_124_D_DELETE_H as i32)
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_125_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_124_D_OK_X as i32),
                (anon_124_D_OK_Y as i32),
                (anon_124_D_OK_W as i32),
                (anon_124_D_OK_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_59((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_30)))
        });
        def_idx = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TriggersClass::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)),
                )
            }))
        {
            'for_body: {
                trigtext[(i) as usize] = Box::leak(
                    (0..255_usize)
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                );
                (unsafe {
                    sprintf_117(
                        trigtext[(i) as usize],
                        c"%s\t%s\t%s\t".as_ptr(),
                        Box::new([
                            (unsafe {
                                TriggerClass::Get_Name(
                                    &raw const (*(unsafe {
                                        TriggersClass::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Triggers_23,
                                            )),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            })
                            .into(),
                            (unsafe {
                                TriggerClass::Name_From_Event(
                                    (*(unsafe {
                                        TriggersClass::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Triggers_23,
                                            )),
                                            i,
                                        )
                                    }))
                                    .Event,
                                )
                            })
                            .into(),
                            (unsafe {
                                TriggerClass::Name_From_Action(
                                    (*(unsafe {
                                        TriggersClass::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Triggers_23,
                                            )),
                                            i,
                                        )
                                    }))
                                    .Action,
                                )
                            })
                            .into(),
                        ]),
                    )
                });
                if (unsafe {
                    TriggerClass::Event_Need_House(
                        (*(unsafe {
                            TriggersClass::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Triggers_23,
                                )),
                                i,
                            )
                        }))
                        .Event,
                    )
                }) {
                    if (((*(unsafe {
                        TriggersClass::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)),
                            i,
                        )
                    }))
                    .House)
                        != (anon_10_HOUSE_NONE as i32))
                    {
                        (unsafe {
                            let ___dest: *mut libc::c_char = trigtext[(i) as usize];
                            let ___src: *const libc::c_char = (*(unsafe {
                                HouseTypeClass::As_Reference(
                                    (*(unsafe {
                                        TriggersClass::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Triggers_23,
                                            )),
                                            i,
                                        )
                                    }))
                                    .House,
                                )
                            }))
                            .Suffix
                            .as_ptr();
                            strcat_127(___dest, ___src)
                        });
                    } else {
                        (unsafe { strcat_127(trigtext[(i) as usize], c"!!!".as_ptr()) });
                    }
                } else {
                    (unsafe { strcat_127(trigtext[(i) as usize], c"   ".as_ptr()) });
                }
                (unsafe { strcat_127(trigtext[(i) as usize], c"\t".as_ptr()) });
                if (unsafe {
                    TriggerClass::Action_Need_Team(
                        (*(unsafe {
                            TriggersClass::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Triggers_23,
                                )),
                                i,
                            )
                        }))
                        .Action,
                    )
                }) {
                    if !((*(unsafe {
                        TriggersClass::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)),
                            i,
                        )
                    }))
                    .Team)
                        .is_null()
                    {
                        (unsafe {
                            let ___dest: *mut libc::c_char = trigtext[(i) as usize];
                            let ___src: *const libc::c_char = ((*(*(unsafe {
                                TriggersClass::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Triggers_23,
                                    )),
                                    i,
                                )
                            }))
                            .Team)
                                .IniName
                                .as_mut_ptr())
                            .cast_const();
                            strcat_127(___dest, ___src)
                        });
                    } else {
                        (unsafe { strcat_127(trigtext[(i) as usize], c"!!!".as_ptr()) });
                    }
                }
                if ((unsafe {
                    TriggersClass::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)),
                        i,
                    )
                }) == ((*this).CurTrigger))
                {
                    def_idx = i;
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TriggersClass::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    ListClass::Add_Item(&raw mut triggerlist, (trigtext[(i) as usize]).cast_const())
                });
            }
            i.postfix_inc();
        }
        (unsafe { ListClass::Set_Selected_Index(&raw mut triggerlist, def_idx) });
        if ((unsafe {
            TriggersClass::Count(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)),
            )
        }) == (0))
        {
            (*this).CurTrigger = std::ptr::null_mut();
        } else {
            if !(!((*this).CurTrigger).is_null()) {
                (*this).CurTrigger = (unsafe {
                    TriggersClass::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)),
                        def_idx,
                    )
                });
            }
        }
        commands = (&mut triggerlist as *mut ListClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut editbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut newbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut deletebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn, &mut (*commands)) });
        (unsafe {
            ListClass::Set_Tabs(
                &raw mut triggerlist,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut tabs_126)).as_mut_ptr(),
            )
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_65() });
            if (display != 0) {
                (unsafe { Hide_Mouse_63() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_61(
                            (anon_124_D_DIALOG_X as i32),
                            (anon_124_D_DIALOG_Y as i32),
                            (anon_124_D_DIALOG_W as i32),
                            (anon_124_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_62(
                            0,
                            (anon_124_D_DIALOG_X as i32),
                            (anon_124_D_DIALOG_Y as i32),
                            (anon_124_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Triggers".as_ptr(),
                            (anon_124_D_DIALOG_CX as i32),
                            ((anon_124_D_DIALOG_Y as i32) + (anon_124_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Draw_All(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_64() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_125_TRIGGER_LIST as i32) | (32768)) => {
                        def_idx = (unsafe { ListClass::Current_Index(&raw mut triggerlist) });
                        if ((def_idx)
                            < (unsafe {
                                TriggersClass::Count(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Triggers_23,
                                    )),
                                )
                            }))
                        {
                            (*this).CurTrigger = (unsafe {
                                TriggersClass::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Triggers_23,
                                    )),
                                    def_idx,
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_125_BUTTON_EDIT as i32) | (32768)) => {
                        if !((*this).CurTrigger).is_null() {
                            process = false;
                            edit_trig = true;
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_125_BUTTON_NEW as i32) | (32768)) => {
                        process = false;
                        new_trig = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_125_BUTTON_DELETE as i32) | (32768)) => {
                        process = false;
                        del_trig = true;
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_125_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_28)),
            )
        });
        (unsafe { Flag_To_Redraw_66(true) });
        (unsafe { MouseClass::Render(this) });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TriggersClass::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_23)),
                )
            }))
        {
            'for_body: {
                {
                    let __p = trigtext[(i) as usize];
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
                        )))
                    }
                };
            }
            i.postfix_inc();
        }
        if edit_trig {
            return (1);
        }
        if new_trig {
            return (2);
        }
        if del_trig {
            return (3);
        }
        return (0);
    }
}
pub type anon_124 = u32;
pub const anon_124_D_DIALOG_W: anon_124 = 640;
pub const anon_124_D_DIALOG_H: anon_124 = 290;
pub const anon_124_D_DIALOG_X: anon_124 = 0;
pub const anon_124_D_DIALOG_Y: anon_124 = 55;
pub const anon_124_D_DIALOG_CX: anon_124 = 320;
pub const anon_124_D_TXT8_H: anon_124 = 22;
pub const anon_124_D_MARGIN: anon_124 = 14;
pub const anon_124_D_LIST_W: anon_124 = 612;
pub const anon_124_D_LIST_H: anon_124 = 208;
pub const anon_124_D_LIST_X: anon_124 = 14;
pub const anon_124_D_LIST_Y: anon_124 = 91;
pub const anon_124_D_EDIT_W: anon_124 = 90;
pub const anon_124_D_EDIT_H: anon_124 = 18;
pub const anon_124_D_EDIT_X: anon_124 = 35;
pub const anon_124_D_EDIT_Y: anon_124 = 313;
pub const anon_124_D_NEW_W: anon_124 = 90;
pub const anon_124_D_NEW_H: anon_124 = 18;
pub const anon_124_D_NEW_X: anon_124 = 195;
pub const anon_124_D_NEW_Y: anon_124 = 313;
pub const anon_124_D_DELETE_W: anon_124 = 90;
pub const anon_124_D_DELETE_H: anon_124 = 18;
pub const anon_124_D_DELETE_X: anon_124 = 355;
pub const anon_124_D_DELETE_Y: anon_124 = 313;
pub const anon_124_D_OK_W: anon_124 = 90;
pub const anon_124_D_OK_H: anon_124 = 18;
pub const anon_124_D_OK_X: anon_124 = 515;
pub const anon_124_D_OK_Y: anon_124 = 313;
pub type anon_125 = u32;
pub const anon_125_TRIGGER_LIST: anon_125 = 100;
pub const anon_125_BUTTON_EDIT: anon_125 = 101;
pub const anon_125_BUTTON_NEW: anon_125 = 102;
pub const anon_125_BUTTON_DELETE: anon_125 = 103;
pub const anon_125_BUTTON_OK: anon_125 = 104;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
static mut tabs_126: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [70, 240, 390, 440] });
impl MapEditClass {
    pub unsafe fn Edit_Trigger(this: *mut Self) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        let mut i: i32 = 0_i32;
        let mut event_idx: i32 = 0_i32;
        let mut action_idx: TriggerClass_ActionType = (0 as libc::c_char);
        let mut namebuf: [libc::c_char; 5] = [(0 as libc::c_char); 5];
        let mut databuf: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut house: i32 = 0_i32;
        let mut eventnames: [*const libc::c_char; 5] = [std::ptr::null(); 5];
        let mut actionnames: [*const libc::c_char; 6] = [std::ptr::null(); 6];
        let mut persistant: TriggerClass_PersistantType = (0 as libc::c_char);
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            eventlist,
            ListClass(
                (anon_129_EVENT_LIST as i32),
                (anon_128_D_EVENT_X as i32),
                (anon_128_D_EVENT_Y as i32),
                (anon_128_D_EVENT_W as i32),
                (anon_128_D_EVENT_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve_76(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve_76(c"BTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            actionlist,
            ListClass(
                (anon_129_ACTION_LIST as i32),
                (anon_128_D_ACTION_X as i32),
                (anon_128_D_ACTION_Y as i32),
                (anon_128_D_ACTION_W as i32),
                (anon_128_D_ACTION_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve_76(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve_76(c"BTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            name_edt,
            EditClass(
                (anon_129_NAME_EDIT as i32),
                namebuf.as_mut_ptr(),
                5,
                (((8) | (16)) | (32)),
                (anon_128_D_NAME_X as i32),
                (anon_128_D_NAME_Y as i32),
                (anon_128_D_NAME_W as i32),
                (anon_128_D_NAME_H as i32),
                (EditClass_EditType_ALPHANUMERIC as i32)
            )
        );
        object_unsafe!(
            data_edt,
            EditClass(
                (anon_129_DATA_EDIT as i32),
                databuf.as_mut_ptr(),
                8,
                (((8) | (16)) | (32)),
                (anon_128_D_DATA_X as i32),
                (anon_128_D_DATA_Y as i32),
                (anon_128_D_DATA_W as i32),
                (anon_128_D_DATA_H as i32),
                (EditClass_EditType_ALPHANUMERIC as i32)
            )
        );
        object_unsafe!(
            teambtn,
            TextButtonClass::construct_2(
                (anon_129_BUTTON_TEAM as i32),
                c"Team".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_TEAM_X as i32),
                (anon_128_D_TEAM_Y as i32),
                (anon_128_D_TEAM_W as i32),
                (anon_128_D_TEAM_H as i32)
            )
        );
        object_unsafe!(
            gdibtn,
            TextButtonClass::construct_2(
                (anon_129_BUTTON_GDI as i32),
                c"GDI".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_GDI_X as i32),
                (anon_128_D_GDI_Y as i32),
                (anon_128_D_GDI_W as i32),
                (anon_128_D_GDI_H as i32)
            )
        );
        object_unsafe!(
            nodbtn,
            TextButtonClass::construct_2(
                (anon_129_BUTTON_NOD as i32),
                c"NOD".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_NOD_X as i32),
                (anon_128_D_NOD_Y as i32),
                (anon_128_D_NOD_W as i32),
                (anon_128_D_NOD_H as i32)
            )
        );
        object_unsafe!(
            neutralbtn,
            TextButtonClass::construct_2(
                (anon_129_BUTTON_NEUTRAL as i32),
                c"Neutral".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_NEU_X as i32),
                (anon_128_D_NEU_Y as i32),
                (anon_128_D_NEU_W as i32),
                (anon_128_D_NEU_H as i32)
            )
        );
        object_unsafe!(
            multi1btn,
            TextButtonClass::construct_2(
                (anon_129_BUTTON_MULTI1 as i32),
                c"M1".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_MULTI1_X as i32),
                (anon_128_D_MULTI1_Y as i32),
                (anon_128_D_MULTI1_W as i32),
                (anon_128_D_MULTI1_H as i32)
            )
        );
        object_unsafe!(
            multi2btn,
            TextButtonClass::construct_2(
                (anon_129_BUTTON_MULTI2 as i32),
                c"M2".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_MULTI2_X as i32),
                (anon_128_D_MULTI2_Y as i32),
                (anon_128_D_MULTI2_W as i32),
                (anon_128_D_MULTI2_H as i32)
            )
        );
        object_unsafe!(
            multi3btn,
            TextButtonClass::construct_2(
                (anon_129_BUTTON_MULTI3 as i32),
                c"M3".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_MULTI3_X as i32),
                (anon_128_D_MULTI3_Y as i32),
                (anon_128_D_MULTI3_W as i32),
                (anon_128_D_MULTI3_H as i32)
            )
        );
        object_unsafe!(
            multi4btn,
            TextButtonClass::construct_2(
                (anon_129_BUTTON_MULTI4 as i32),
                c"M4".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_MULTI4_X as i32),
                (anon_128_D_MULTI4_Y as i32),
                (anon_128_D_MULTI4_W as i32),
                (anon_128_D_MULTI4_H as i32)
            )
        );
        object_unsafe!(
            volatilebtn,
            TextButtonClass::construct_2(
                (anon_129_BUTTON_VOLATILE as i32),
                c"Volatile".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_VOLATILE_X as i32),
                (anon_128_D_VOLATILE_Y as i32),
                (anon_128_D_VOLATILE_W as i32),
                (anon_128_D_VOLATILE_H as i32)
            )
        );
        object_unsafe!(
            persistbtn,
            TextButtonClass::construct_2(
                (anon_129_BUTTON_PERSIST as i32),
                c"Persistant".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_PERSIST_X as i32),
                (anon_128_D_PERSIST_Y as i32),
                (anon_128_D_PERSIST_W as i32),
                (anon_128_D_PERSIST_H as i32)
            )
        );
        object_unsafe!(
            semipersistbtn,
            TextButtonClass::construct_2(
                (anon_129_BUTTON_SEMIPERSIST as i32),
                c"SemiPersistant".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_SEMIPERSIST_X as i32),
                (anon_128_D_SEMIPERSIST_Y as i32),
                (anon_128_D_SEMIPERSIST_W as i32),
                (anon_128_D_SEMIPERSIST_H as i32)
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_129_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_OK_X as i32),
                (anon_128_D_OK_Y as i32),
                (anon_128_D_OK_W as i32),
                (anon_128_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_129_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_CANCEL_X as i32),
                (anon_128_D_CANCEL_Y as i32),
                (anon_128_D_CANCEL_W as i32),
                (anon_128_D_CANCEL_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_59((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_30)))
        });
        event_idx = (*(*this).CurTrigger).Event;
        if ((event_idx) == (anon_14_EVENT_NONE as i32)) {
            event_idx = (anon_14_EVENT_FIRST as i32);
        }
        action_idx = (*(*this).CurTrigger).Action;
        if ((action_idx as i32) == (TriggerClass_ActionType_ACTION_NONE as i32)) {
            action_idx = TriggerClass_ActionType_ACTION_FIRST;
        }
        (unsafe {
            strcpy_130(
                namebuf.as_mut_ptr(),
                (unsafe {
                    TriggerClass::Get_Name(&raw const (*((*this).CurTrigger).cast_const()))
                }),
            )
        });
        (unsafe { EditClass::Set_Text(&raw mut name_edt, (namebuf.as_mut_ptr()).cast_const(), 5) });
        if (unsafe { TriggerClass::Event_Need_Data(event_idx) }) {
            (unsafe {
                sprintf_117(
                    databuf.as_mut_ptr(),
                    c"%ld".as_ptr(),
                    Box::new([((*(*this).CurTrigger).Data).into()]),
                )
            });
            (unsafe {
                EditClass::Set_Text(&raw mut data_edt, (databuf.as_mut_ptr()).cast_const(), 8)
            });
        }
        house = (*(*this).CurTrigger).House;
        persistant = (*(*this).CurTrigger).IsPersistant;
        (unsafe { GadgetClass::Turn_Off(&raw mut volatilebtn) });
        (unsafe { GadgetClass::Turn_Off(&raw mut persistbtn) });
        (unsafe { GadgetClass::Turn_Off(&raw mut semipersistbtn) });
        'switch: {
            match { ((*(*this).CurTrigger).IsPersistant as i32) } {
                __v if __v == (TriggerClass_PersistantType_VOLATILE as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut volatilebtn) });
                    break 'switch;
                }
                __v if __v == (TriggerClass_PersistantType_SEMIPERSISTANT as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut semipersistbtn) });
                    break 'switch;
                }
                __v if __v == (TriggerClass_PersistantType_PERSISTANT as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut persistbtn) });
                    break 'switch;
                }
                _ => {}
            }
        };
        i = 0;
        'loop_: while ((i) < (anon_14_EVENT_COUNT as i32)) {
            'for_body: {
                eventnames[(i) as usize] = (unsafe { TriggerClass::Name_From_Event((i as i32)) });
                (unsafe { ListClass::Add_Item(&raw mut eventlist, eventnames[(i) as usize]) });
            }
            i.postfix_inc();
        }
        (unsafe { ListClass::Set_Selected_Index(&raw mut eventlist, event_idx) });
        i = 0;
        'loop_: while ((i) < (TriggerClass_ActionType_ACTION_COUNT as i32)) {
            'for_body: {
                actionnames[(i) as usize] =
                    (unsafe { TriggerClass::Name_From_Action(((i) as TriggerClass_ActionType)) });
                (unsafe { ListClass::Add_Item(&raw mut actionlist, actionnames[(i) as usize]) });
            }
            i.postfix_inc();
        }
        (unsafe { ListClass::Set_Selected_Index(&raw mut actionlist, (action_idx as i32)) });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_65() });
            if (display != 0) {
                (unsafe { Hide_Mouse_63() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_61(
                            (anon_128_D_DIALOG_X as i32),
                            (anon_128_D_DIALOG_Y as i32),
                            (anon_128_D_DIALOG_W as i32),
                            (anon_128_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_62(
                            0,
                            (anon_128_D_DIALOG_X as i32),
                            (anon_128_D_DIALOG_Y as i32),
                            (anon_128_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Trigger Editor".as_ptr(),
                            (anon_128_D_DIALOG_CX as i32),
                            ((anon_128_D_DIALOG_Y as i32) + (anon_128_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Events".as_ptr(),
                            ((anon_128_D_EVENT_X as i32) + ((anon_128_D_EVENT_W as i32) / (2))),
                            ((anon_128_D_EVENT_Y as i32) - (anon_128_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Actions".as_ptr(),
                            ((anon_128_D_ACTION_X as i32) + ((anon_128_D_ACTION_W as i32) / (2))),
                            ((anon_128_D_ACTION_Y as i32) - (anon_128_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Name".as_ptr(),
                            ((anon_128_D_NAME_X as i32) - (5)),
                            (anon_128_D_NAME_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                    if ((event_idx) == (anon_14_EVENT_CREDITS as i32)) {
                        (unsafe {
                            Fancy_Text_Print_60(
                                c"Credits".as_ptr(),
                                ((anon_128_D_DATA_X as i32) - (5)),
                                (anon_128_D_DATA_Y as i32),
                                21,
                                0,
                                ((((2) | (8)) | (16)) | (32)),
                            )
                        });
                    } else {
                        if ((event_idx) == (anon_14_EVENT_TIME as i32)) {
                            (unsafe {
                                Fancy_Text_Print_60(
                                    c"1/10 Min".as_ptr(),
                                    ((anon_128_D_DATA_X as i32) - (5)),
                                    (anon_128_D_DATA_Y as i32),
                                    21,
                                    0,
                                    ((((2) | (8)) | (16)) | (32)),
                                )
                            });
                        }
                    }
                    if (unsafe { TriggerClass::Action_Need_Team(action_idx) }) {
                        if !((*(*this).CurTrigger).Team).is_null() {
                            (unsafe {
                                Fancy_Text_Print_60(
                                    ((*(*(*this).CurTrigger).Team).IniName.as_mut_ptr())
                                        .cast_const(),
                                    (((anon_128_D_TEAM_X as i32) + (anon_128_D_TEAM_W as i32))
                                        + (5)),
                                    (anon_128_D_TEAM_Y as i32),
                                    21,
                                    0,
                                    (((8) | (16)) | (32)),
                                )
                            });
                        } else {
                            (unsafe {
                                Fancy_Text_Print_60(
                                    c"!!!".as_ptr(),
                                    (((anon_128_D_TEAM_X as i32) + (anon_128_D_TEAM_W as i32))
                                        + (5)),
                                    (anon_128_D_TEAM_Y as i32),
                                    21,
                                    0,
                                    (((8) | (16)) | (32)),
                                )
                            });
                        }
                    }
                }
                (unsafe { GadgetClass::Zap(&raw mut eventlist) });
                (unsafe { GadgetClass::Zap(&raw mut actionlist) });
                (unsafe { GadgetClass::Zap(&raw mut name_edt) });
                (unsafe { GadgetClass::Zap(&raw mut data_edt) });
                (unsafe { GadgetClass::Zap(&raw mut teambtn) });
                (unsafe { GadgetClass::Zap(&raw mut gdibtn) });
                (unsafe { GadgetClass::Zap(&raw mut nodbtn) });
                (unsafe { GadgetClass::Zap(&raw mut neutralbtn) });
                (unsafe { GadgetClass::Zap(&raw mut volatilebtn) });
                (unsafe { GadgetClass::Zap(&raw mut persistbtn) });
                (unsafe { GadgetClass::Zap(&raw mut semipersistbtn) });
                (unsafe { GadgetClass::Zap(&raw mut okbtn) });
                (unsafe { GadgetClass::Zap(&raw mut cancelbtn) });
                commands = (&mut okbtn as *mut TextButtonClass);
                (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
                (unsafe { GadgetClass::Add_Tail(&raw mut eventlist, &mut (*commands)) });
                (unsafe { GadgetClass::Add_Tail(&raw mut actionlist, &mut (*commands)) });
                (unsafe { GadgetClass::Add_Tail(&raw mut name_edt, &mut (*commands)) });
                (unsafe { GadgetClass::Add_Tail(&raw mut volatilebtn, &mut (*commands)) });
                (unsafe { GadgetClass::Add_Tail(&raw mut persistbtn, &mut (*commands)) });
                (unsafe { GadgetClass::Add_Tail(&raw mut semipersistbtn, &mut (*commands)) });
                if (unsafe { TriggerClass::Event_Need_Data(event_idx) }) {
                    (unsafe { GadgetClass::Add_Tail(&raw mut data_edt, &mut (*commands)) });
                    (unsafe {
                        sprintf_117(
                            databuf.as_mut_ptr(),
                            c"%ld".as_ptr(),
                            Box::new([((*(*this).CurTrigger).Data).into()]),
                        )
                    });
                    (unsafe {
                        EditClass::Set_Text(
                            &raw mut data_edt,
                            (databuf.as_mut_ptr()).cast_const(),
                            8,
                        )
                    });
                }
                if (unsafe { TriggerClass::Event_Need_House(event_idx) }) {
                    (unsafe { GadgetClass::Add_Tail(&raw mut gdibtn, &mut (*commands)) });
                    (unsafe { GadgetClass::Add_Tail(&raw mut nodbtn, &mut (*commands)) });
                    (unsafe { GadgetClass::Add_Tail(&raw mut neutralbtn, &mut (*commands)) });
                    (unsafe {
                        MapEditClass::Set_House_Buttons(
                            this,
                            house,
                            commands,
                            (anon_129_BUTTON_GDI as i32),
                        )
                    });
                }
                if (unsafe { TriggerClass::Action_Need_Team(action_idx) }) {
                    (unsafe { GadgetClass::Add_Tail(&raw mut teambtn, &mut (*commands)) });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_64() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_129_EVENT_LIST as i32) | (32768)) => {
                        if ((unsafe { ListClass::Current_Index(&raw mut eventlist) })
                            != (event_idx))
                        {
                            event_idx = (unsafe { ListClass::Current_Index(&raw mut eventlist) });
                            databuf[(0) as usize] = (0 as libc::c_char);
                            (*(*this).CurTrigger).Data = 0;
                            if !(unsafe { TriggerClass::Event_Need_House(event_idx) }) {
                                (*(*this).CurTrigger).House = (anon_10_HOUSE_NONE as i32);
                            }
                            display = RedrawType_REDRAW_ALL;
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_129_ACTION_LIST as i32) | (32768)) => {
                        if ((unsafe { ListClass::Current_Index(&raw mut actionlist) })
                            != (action_idx as i32))
                        {
                            action_idx = ((unsafe { ListClass::Current_Index(&raw mut actionlist) })
                                as TriggerClass_ActionType);
                            display = RedrawType_REDRAW_ALL;
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_129_NAME_EDIT as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_129_DATA_EDIT as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_129_BUTTON_GDI as i32) | (32768))
                        || __v == ((anon_129_BUTTON_NOD as i32) | (32768))
                        || __v == ((anon_129_BUTTON_NEUTRAL as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI1 as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI2 as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI3 as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI4 as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI5 as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI6 as i32) | (32768)) =>
                    {
                        house = ((((input) & (!32768)) - (anon_129_BUTTON_GDI as i32)) as i32);
                        (unsafe {
                            MapEditClass::Set_House_Buttons(
                                this,
                                house,
                                commands,
                                (anon_129_BUTTON_GDI as i32),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == ((anon_129_BUTTON_TEAM as i32) | (32768)) => {
                        (unsafe { MapEditClass::Handle_Teams(this, c"Select a Team".as_ptr()) });
                        if !((*this).CurTeam).is_null() {
                            (*(*this).CurTrigger).Team = (*this).CurTeam;
                        }
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HiddenPage_28,
                                )),
                            )
                        });
                        (unsafe { Flag_To_Redraw_66(true) });
                        (unsafe { MouseClass::Render(this) });
                        display = RedrawType_REDRAW_ALL;
                        break 'switch;
                    }
                    __v if __v == ((anon_129_BUTTON_VOLATILE as i32) | (32768)) => {
                        persistant = TriggerClass_PersistantType_VOLATILE;
                        (unsafe { GadgetClass::Turn_On(&raw mut volatilebtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut persistbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut semipersistbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_129_BUTTON_PERSIST as i32) | (32768)) => {
                        persistant = TriggerClass_PersistantType_PERSISTANT;
                        (unsafe { GadgetClass::Turn_Off(&raw mut volatilebtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut persistbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut semipersistbtn) });
                        break 'switch;
                    }
                    __v if __v == ((anon_129_BUTTON_SEMIPERSIST as i32) | (32768)) => {
                        persistant = TriggerClass_PersistantType_SEMIPERSISTANT;
                        (unsafe { GadgetClass::Turn_Off(&raw mut volatilebtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut persistbtn) });
                        (unsafe { GadgetClass::Turn_On(&raw mut semipersistbtn) });
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_129_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_129_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        if !(cancel) {
            event_idx = (unsafe { ListClass::Current_Index(&raw mut eventlist) });
            action_idx = ((unsafe { ListClass::Current_Index(&raw mut actionlist) })
                as TriggerClass_ActionType);
            (*(*this).CurTrigger).Event = event_idx;
            (*(*this).CurTrigger).Action = action_idx;
            if ((libc::strlen((namebuf.as_mut_ptr()).cast_const())) == (0_usize)) {
                (unsafe {
                    TriggerClass::Set_Name(&raw mut (*(*this).CurTrigger), c"____".as_ptr())
                });
            } else {
                (unsafe {
                    TriggerClass::Set_Name(
                        &raw mut (*(*this).CurTrigger),
                        (namebuf.as_mut_ptr()).cast_const(),
                    )
                });
            }
            if (unsafe { TriggerClass::Event_Need_Data(event_idx) }) {
                (*(*this).CurTrigger).Data =
                    ((unsafe { atol_123((databuf.as_mut_ptr()).cast_const()) }) as i32);
            }
            if (unsafe { TriggerClass::Event_Need_House(event_idx) }) {
                (*(*this).CurTrigger).House = house;
            } else {
                (*(*this).CurTrigger).House = (anon_10_HOUSE_NONE as i32);
            }
            (*(*this).CurTrigger).IsPersistant = persistant;
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_28)),
            )
        });
        (unsafe { Flag_To_Redraw_66(true) });
        (unsafe { MouseClass::Render(this) });
        if cancel {
            return (-1_i32);
        } else {
            return (0);
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub type anon_128 = u32;
pub const anon_128_D_DIALOG_W: anon_128 = 528;
pub const anon_128_D_DIALOG_H: anon_128 = 376;
pub const anon_128_D_DIALOG_X: anon_128 = 56;
pub const anon_128_D_DIALOG_Y: anon_128 = 12;
pub const anon_128_D_DIALOG_CX: anon_128 = 320;
pub const anon_128_D_TXT8_H: anon_128 = 22;
pub const anon_128_D_MARGIN: anon_128 = 14;
pub const anon_128_D_EVENT_W: anon_128 = 240;
pub const anon_128_D_EVENT_H: anon_128 = 88;
pub const anon_128_D_EVENT_X: anon_128 = 70;
pub const anon_128_D_EVENT_Y: anon_128 = 84;
pub const anon_128_D_ACTION_W: anon_128 = 240;
pub const anon_128_D_ACTION_H: anon_128 = 88;
pub const anon_128_D_ACTION_X: anon_128 = 330;
pub const anon_128_D_ACTION_Y: anon_128 = 84;
pub const anon_128_D_NAME_W: anon_128 = 80;
pub const anon_128_D_NAME_H: anon_128 = 18;
pub const anon_128_D_NAME_X: anon_128 = 180;
pub const anon_128_D_NAME_Y: anon_128 = 186;
pub const anon_128_D_DATA_W: anon_128 = 80;
pub const anon_128_D_DATA_H: anon_128 = 18;
pub const anon_128_D_DATA_X: anon_128 = 180;
pub const anon_128_D_DATA_Y: anon_128 = 218;
pub const anon_128_D_TEAM_W: anon_128 = 80;
pub const anon_128_D_TEAM_H: anon_128 = 18;
pub const anon_128_D_TEAM_X: anon_128 = 95;
pub const anon_128_D_TEAM_Y: anon_128 = 250;
pub const anon_128_D_GDI_W: anon_128 = 90;
pub const anon_128_D_GDI_H: anon_128 = 18;
pub const anon_128_D_GDI_X: anon_128 = 275;
pub const anon_128_D_GDI_Y: anon_128 = 186;
pub const anon_128_D_NOD_W: anon_128 = 90;
pub const anon_128_D_NOD_H: anon_128 = 18;
pub const anon_128_D_NOD_X: anon_128 = 275;
pub const anon_128_D_NOD_Y: anon_128 = 204;
pub const anon_128_D_NEU_W: anon_128 = 90;
pub const anon_128_D_NEU_H: anon_128 = 18;
pub const anon_128_D_NEU_X: anon_128 = 275;
pub const anon_128_D_NEU_Y: anon_128 = 222;
pub const anon_128_D_MULTI1_W: anon_128 = 44;
pub const anon_128_D_MULTI1_H: anon_128 = 18;
pub const anon_128_D_MULTI1_X: anon_128 = 275;
pub const anon_128_D_MULTI1_Y: anon_128 = 186;
pub const anon_128_D_MULTI2_W: anon_128 = 44;
pub const anon_128_D_MULTI2_H: anon_128 = 18;
pub const anon_128_D_MULTI2_X: anon_128 = 319;
pub const anon_128_D_MULTI2_Y: anon_128 = 186;
pub const anon_128_D_MULTI3_W: anon_128 = 44;
pub const anon_128_D_MULTI3_H: anon_128 = 18;
pub const anon_128_D_MULTI3_X: anon_128 = 275;
pub const anon_128_D_MULTI3_Y: anon_128 = 204;
pub const anon_128_D_MULTI4_W: anon_128 = 44;
pub const anon_128_D_MULTI4_H: anon_128 = 18;
pub const anon_128_D_MULTI4_X: anon_128 = 319;
pub const anon_128_D_MULTI4_Y: anon_128 = 204;
pub const anon_128_D_VOLATILE_W: anon_128 = 100;
pub const anon_128_D_VOLATILE_H: anon_128 = 18;
pub const anon_128_D_VOLATILE_X: anon_128 = 410;
pub const anon_128_D_VOLATILE_Y: anon_128 = 186;
pub const anon_128_D_PERSIST_W: anon_128 = 100;
pub const anon_128_D_PERSIST_H: anon_128 = 18;
pub const anon_128_D_PERSIST_X: anon_128 = 410;
pub const anon_128_D_PERSIST_Y: anon_128 = 204;
pub const anon_128_D_SEMIPERSIST_W: anon_128 = 100;
pub const anon_128_D_SEMIPERSIST_H: anon_128 = 18;
pub const anon_128_D_SEMIPERSIST_X: anon_128 = 410;
pub const anon_128_D_SEMIPERSIST_Y: anon_128 = 222;
pub const anon_128_D_OK_W: anon_128 = 90;
pub const anon_128_D_OK_H: anon_128 = 18;
pub const anon_128_D_OK_X: anon_128 = 225;
pub const anon_128_D_OK_Y: anon_128 = 356;
pub const anon_128_D_CANCEL_W: anon_128 = 90;
pub const anon_128_D_CANCEL_H: anon_128 = 18;
pub const anon_128_D_CANCEL_X: anon_128 = 325;
pub const anon_128_D_CANCEL_Y: anon_128 = 356;
pub type anon_129 = u32;
pub const anon_129_EVENT_LIST: anon_129 = 100;
pub const anon_129_ACTION_LIST: anon_129 = 101;
pub const anon_129_NAME_EDIT: anon_129 = 102;
pub const anon_129_DATA_EDIT: anon_129 = 103;
pub const anon_129_BUTTON_TEAM: anon_129 = 104;
pub const anon_129_BUTTON_GDI: anon_129 = 105;
pub const anon_129_BUTTON_NOD: anon_129 = 106;
pub const anon_129_BUTTON_NEUTRAL: anon_129 = 107;
pub const anon_129_BUTTON_JP: anon_129 = 108;
pub const anon_129_BUTTON_MULTI1: anon_129 = 109;
pub const anon_129_BUTTON_MULTI2: anon_129 = 110;
pub const anon_129_BUTTON_MULTI3: anon_129 = 111;
pub const anon_129_BUTTON_MULTI4: anon_129 = 112;
pub const anon_129_BUTTON_MULTI5: anon_129 = 113;
pub const anon_129_BUTTON_MULTI6: anon_129 = 114;
pub const anon_129_BUTTON_VOLATILE: anon_129 = 115;
pub const anon_129_BUTTON_PERSIST: anon_129 = 116;
pub const anon_129_BUTTON_SEMIPERSIST: anon_129 = 117;
pub const anon_129_BUTTON_OK: anon_129 = 118;
pub const anon_129_BUTTON_CANCEL: anon_129 = 119;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
impl MapEditClass {
    pub unsafe fn Import_Triggers(this: *mut Self) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        object_unsafe!(trignames, DynamicVectorClass_char_ptr_);
        let mut inibuf: *mut libc::c_char = std::ptr::null_mut();
        object_unsafe!(file, CCFileClass);
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut trigger: *mut TriggerClass = std::ptr::null_mut();
        let mut item: *mut libc::c_char = std::ptr::null_mut();
        let mut eventptr: *mut libc::c_char = std::ptr::null_mut();
        let mut actionptr: *mut libc::c_char = std::ptr::null_mut();
        let mut houseptr: *mut libc::c_char = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            triggerlist,
            CheckListClass(
                (anon_132_TRIGGER_LIST as i32),
                (anon_131_D_LIST_X as i32),
                (anon_131_D_LIST_Y as i32),
                (anon_131_D_LIST_W as i32),
                (anon_131_D_LIST_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve_76(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve_76(c"BTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_132_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_131_D_OK_X as i32),
                (anon_131_D_OK_Y as i32),
                (anon_131_D_OK_W as i32),
                (anon_131_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_132_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_131_D_CANCEL_X as i32),
                (anon_131_D_CANCEL_Y as i32),
                (anon_131_D_CANCEL_W as i32),
                (anon_131_D_CANCEL_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_59((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_30)))
        });
        inibuf = Box::leak(
            (0..30000_usize)
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
        {
            let mut __tmp_0 = { (inibuf as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..30000_usize {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_0
        };
        (unsafe { CCFileClass::Set_Name(&raw mut file, c"MASTER.INI".as_ptr()) });
        if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
            (unsafe { CCFileClass::Close(&raw mut file) });
            {
                let __p = inibuf;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
            return (-1_i32);
        } else {
            (unsafe {
                CCFileClass::Read(
                    &raw mut file,
                    (inibuf as *mut ::libc::c_void),
                    ((30000) - (1)),
                )
            });
        }
        (unsafe { CCFileClass::Close(&raw mut file) });
        len = (((libc::strlen((inibuf).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = inibuf.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_81(
                (unsafe { TriggerClass::INI_Name() }),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((30000) - (len)),
                (inibuf).cast_const(),
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            (unsafe {
                let _out: *mut libc::c_char = buf.as_mut_ptr();
                let _size: i32 = (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_81(
                    (unsafe { TriggerClass::INI_Name() }),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _out,
                    _size,
                    (inibuf).cast_const(),
                )
            });
            item = Box::leak(
                (0..60_usize)
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            );
            eventptr = (unsafe { strtok_134(buf.as_mut_ptr(), c",".as_ptr()) });
            actionptr = (unsafe { strtok_134(std::ptr::null_mut(), c",".as_ptr()) });
            (unsafe { strtok_134(std::ptr::null_mut(), c",".as_ptr()) });
            houseptr = (unsafe { strtok_134(std::ptr::null_mut(), c",".as_ptr()) });
            (unsafe {
                sprintf_117(
                    item,
                    c" %s\t%s\t%s\t".as_ptr(),
                    Box::new([(tbuffer).into(), (eventptr).into(), (actionptr).into()]),
                )
            });
            if (unsafe {
                TriggerClass::Event_Need_House(
                    (unsafe { TriggerClass::Event_From_Name((eventptr).cast_const()) }),
                )
            }) {
                let mut house: i32 =
                    (unsafe { HouseTypeClass::From_Name((houseptr).cast_const()) });
                if ((house) != (anon_10_HOUSE_NONE as i32)) {
                    (unsafe {
                        strcat_127(
                            item,
                            (*(unsafe { HouseTypeClass::As_Reference(house) }))
                                .Suffix
                                .as_ptr(),
                        )
                    });
                } else {
                    (unsafe { strcat_127(item, c"!!!".as_ptr()) });
                }
            } else {
                (unsafe { strcat_127(item, c"   ".as_ptr()) });
            }
            (unsafe { CheckListClass::Add_Item(&raw mut triggerlist, (item).cast_const()) });
            (unsafe { DynamicVectorClass_char_ptr_::Add(&raw mut trignames, tbuffer) });
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        commands = (&mut triggerlist as *mut CheckListClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        (unsafe {
            CheckListClass::Set_Tabs(
                &raw mut triggerlist,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut tabs_133)).as_mut_ptr(),
            )
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_65() });
            if (display != 0) {
                (unsafe { Hide_Mouse_63() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_61(
                            (anon_131_D_DIALOG_X as i32),
                            (anon_131_D_DIALOG_Y as i32),
                            (anon_131_D_DIALOG_W as i32),
                            (anon_131_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_62(
                            0,
                            (anon_131_D_DIALOG_X as i32),
                            (anon_131_D_DIALOG_Y as i32),
                            (anon_131_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Import Triggers".as_ptr(),
                            (anon_131_D_DIALOG_CX as i32),
                            ((anon_131_D_DIALOG_Y as i32) + (anon_131_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_64() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_132_TRIGGER_LIST as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_132_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_132_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_28)),
            )
        });
        (unsafe { Flag_To_Redraw_66(true) });
        (unsafe { MouseClass::Render(this) });
        if !(cancel) {
            tbuffer = inibuf.offset((len) as isize);
            i = 0;
            'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
                if (unsafe { CheckListClass::Is_Checked(&raw mut triggerlist, i) }) {
                    (unsafe {
                        let _out: *mut libc::c_char = buf.as_mut_ptr();
                        let _size: i32 = (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                            .wrapping_sub(1_usize))
                            as i32);
                        WWGetPrivateProfileString_81(
                            (unsafe { TriggerClass::INI_Name() }),
                            (tbuffer).cast_const(),
                            std::ptr::null(),
                            _out,
                            _size,
                            (inibuf).cast_const(),
                        )
                    });
                    trigger = {
                        let __p: *mut TriggerClass =
                            Box::leak(Box::new(<TriggerClass>::zero_init()));
                        DefaultConstructibleUnsafe::default_constructor(__p);
                        __p
                    };
                    (unsafe {
                        TriggerClass::Fill_In(&raw mut (*trigger), tbuffer, buf.as_mut_ptr())
                    });
                    if (((*trigger).House) != (anon_10_HOUSE_NONE as i32)) {
                        (unsafe {
                            let _item: *mut TriggerClass = trigger;
                            DynamicVectorClass_TriggerClass_ptr_::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HouseTriggers_24,
                                ))[((*trigger).House) as usize],
                                _item,
                            )
                        });
                    }
                }
                tbuffer = (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
                i.postfix_inc();
            }
        }
        (unsafe { DynamicVectorClass_char_ptr_::Clear(&raw mut trignames) });
        'loop_: while ((unsafe { CheckListClass::Count(&raw mut triggerlist) }) != 0) {
            item = ((unsafe { CheckListClass::Get_Item(&raw mut triggerlist, 0) })
                as *mut libc::c_char);
            (unsafe { CheckListClass::Remove_Item(&raw mut triggerlist, (item).cast_const()) });
            {
                let __p = item;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
        }
        {
            let __p = inibuf;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
        if cancel {
            return (-1_i32);
        } else {
            return (0);
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub type anon_131 = u32;
pub const anon_131_D_DIALOG_W: anon_131 = 480;
pub const anon_131_D_DIALOG_H: anon_131 = 290;
pub const anon_131_D_DIALOG_X: anon_131 = 80;
pub const anon_131_D_DIALOG_Y: anon_131 = 55;
pub const anon_131_D_DIALOG_CX: anon_131 = 320;
pub const anon_131_D_TXT8_H: anon_131 = 22;
pub const anon_131_D_MARGIN: anon_131 = 14;
pub const anon_131_D_LIST_W: anon_131 = 452;
pub const anon_131_D_LIST_H: anon_131 = 208;
pub const anon_131_D_LIST_X: anon_131 = 94;
pub const anon_131_D_LIST_Y: anon_131 = 91;
pub const anon_131_D_OK_W: anon_131 = 90;
pub const anon_131_D_OK_H: anon_131 = 18;
pub const anon_131_D_OK_X: anon_131 = 225;
pub const anon_131_D_OK_Y: anon_131 = 313;
pub const anon_131_D_CANCEL_W: anon_131 = 90;
pub const anon_131_D_CANCEL_H: anon_131 = 18;
pub const anon_131_D_CANCEL_X: anon_131 = 325;
pub const anon_131_D_CANCEL_Y: anon_131 = 313;
pub type anon_132 = u32;
pub const anon_132_TRIGGER_LIST: anon_132 = 100;
pub const anon_132_BUTTON_OK: anon_132 = 101;
pub const anon_132_BUTTON_CANCEL: anon_132 = 102;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
static mut tabs_133: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [70, 220, 370, 420] });
impl MapEditClass {
    pub unsafe fn Import_Teams(this: *mut Self) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        object_unsafe!(teamnames, DynamicVectorClass_char_ptr_);
        let mut inibuf: *mut libc::c_char = std::ptr::null_mut();
        object_unsafe!(file, CCFileClass);
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut team: *mut TeamTypeClass = std::ptr::null_mut();
        let mut item: *mut libc::c_char = std::ptr::null_mut();
        let mut houseptr: *mut libc::c_char = std::ptr::null_mut();
        let mut classptr: *mut libc::c_char = std::ptr::null_mut();
        let mut numclasses: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            teamlist,
            CheckListClass(
                (anon_136_TEAM_LIST as i32),
                (anon_135_D_LIST_X as i32),
                (anon_135_D_LIST_Y as i32),
                (anon_135_D_LIST_W as i32),
                (anon_135_D_LIST_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve_76(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve_76(c"BTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_136_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_135_D_OK_X as i32),
                (anon_135_D_OK_Y as i32),
                (anon_135_D_OK_W as i32),
                (anon_135_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_136_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_135_D_CANCEL_X as i32),
                (anon_135_D_CANCEL_Y as i32),
                (anon_135_D_CANCEL_W as i32),
                (anon_135_D_CANCEL_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_59((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_30)))
        });
        inibuf = Box::leak(
            (0..30000_usize)
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
        {
            let mut __tmp_1 = { (inibuf as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..30000_usize {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_1
        };
        (unsafe { CCFileClass::Set_Name(&raw mut file, c"MASTER.INI".as_ptr()) });
        if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
            (unsafe { CCFileClass::Close(&raw mut file) });
            {
                let __p = inibuf;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
            return (-1_i32);
        } else {
            (unsafe {
                CCFileClass::Read(
                    &raw mut file,
                    (inibuf as *mut ::libc::c_void),
                    ((30000) - (1)),
                )
            });
        }
        (unsafe { CCFileClass::Close(&raw mut file) });
        len = (((libc::strlen((inibuf).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = inibuf.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_81(
                (unsafe { TeamTypeClass::INI_Name() }),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((30000) - (len)),
                (inibuf).cast_const(),
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            (unsafe {
                let _out: *mut libc::c_char = buf.as_mut_ptr();
                let _size: i32 = (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_81(
                    (unsafe { TeamTypeClass::INI_Name() }),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _out,
                    _size,
                    (inibuf).cast_const(),
                )
            });
            item = Box::leak(
                (0..60_usize)
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            );
            houseptr = (unsafe { strtok_134(buf.as_mut_ptr(), c",".as_ptr()) });
            i = 0;
            'loop_: while ((i) < (9)) {
                'for_body: {
                    (unsafe { strtok_134(std::ptr::null_mut(), c",".as_ptr()) });
                }
                i.postfix_inc();
            }
            numclasses = (unsafe {
                atoi_118((unsafe { strtok_134(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            });
            (unsafe { sprintf_117(item, c" %s\t".as_ptr(), Box::new([(tbuffer).into()])) });
            let mut house: i32 = (unsafe { HouseTypeClass::From_Name((houseptr).cast_const()) });
            if ((house) != (anon_10_HOUSE_NONE as i32)) {
                (unsafe {
                    strcat_127(
                        item,
                        (*(unsafe { HouseTypeClass::As_Reference(house) }))
                            .Suffix
                            .as_ptr(),
                    )
                });
            } else {
                (unsafe { strcat_127(item, c"!!!".as_ptr()) });
            }
            (unsafe { strcat_127(item, c"\t".as_ptr()) });
            classptr = (unsafe { strtok_134(std::ptr::null_mut(), c",".as_ptr()) });
            i = 0;
            'loop_: while ((i) < (numclasses)) {
                'for_body: {
                    if (((libc::strlen((item).cast_const()))
                        .wrapping_add(libc::strlen((classptr).cast_const())))
                        < (60_usize))
                    {
                        (unsafe { strcat_127(item, (classptr).cast_const()) });
                        classptr = (unsafe { strtok_134(std::ptr::null_mut(), c",".as_ptr()) });
                    } else {
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
            (unsafe { CheckListClass::Add_Item(&raw mut teamlist, (item).cast_const()) });
            (unsafe { DynamicVectorClass_char_ptr_::Add(&raw mut teamnames, tbuffer) });
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        commands = (&mut teamlist as *mut CheckListClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        (unsafe {
            CheckListClass::Set_Tabs(
                &raw mut teamlist,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut tabs_137)).as_mut_ptr(),
            )
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_26)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_65() });
            if (display != 0) {
                (unsafe { Hide_Mouse_63() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_61(
                            (anon_135_D_DIALOG_X as i32),
                            (anon_135_D_DIALOG_Y as i32),
                            (anon_135_D_DIALOG_W as i32),
                            (anon_135_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_62(
                            0,
                            (anon_135_D_DIALOG_X as i32),
                            (anon_135_D_DIALOG_Y as i32),
                            (anon_135_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            c"Import Teams".as_ptr(),
                            (anon_135_D_DIALOG_CX as i32),
                            ((anon_135_D_DIALOG_Y as i32) + (anon_135_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_64() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_136_TEAM_LIST as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_136_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_136_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_28)),
            )
        });
        (unsafe { Flag_To_Redraw_66(true) });
        (unsafe { MouseClass::Render(this) });
        if !(cancel) {
            tbuffer = inibuf.offset((len) as isize);
            i = 0;
            'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
                if (unsafe { CheckListClass::Is_Checked(&raw mut teamlist, i) }) {
                    (unsafe {
                        let _out: *mut libc::c_char = buf.as_mut_ptr();
                        let _size: i32 = (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                            .wrapping_sub(1_usize))
                            as i32);
                        WWGetPrivateProfileString_81(
                            (unsafe { TeamTypeClass::INI_Name() }),
                            (tbuffer).cast_const(),
                            std::ptr::null(),
                            _out,
                            _size,
                            (inibuf).cast_const(),
                        )
                    });
                    team = {
                        let __p: *mut TeamTypeClass =
                            Box::leak(Box::new(<TeamTypeClass>::zero_init()));
                        DefaultConstructibleUnsafe::default_constructor(__p);
                        __p
                    };
                    (unsafe {
                        TeamTypeClass::Fill_In(&raw mut (*team), tbuffer, buf.as_mut_ptr())
                    });
                }
                tbuffer = (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
                i.postfix_inc();
            }
        }
        (unsafe { DynamicVectorClass_char_ptr_::Clear(&raw mut teamnames) });
        'loop_: while ((unsafe { CheckListClass::Count(&raw mut teamlist) }) != 0) {
            item =
                ((unsafe { CheckListClass::Get_Item(&raw mut teamlist, 0) }) as *mut libc::c_char);
            (unsafe { CheckListClass::Remove_Item(&raw mut teamlist, (item).cast_const()) });
            {
                let __p = item;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
        }
        {
            let __p = inibuf;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
        if cancel {
            return (-1_i32);
        } else {
            return (0);
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub type anon_135 = u32;
pub const anon_135_D_DIALOG_W: anon_135 = 528;
pub const anon_135_D_DIALOG_H: anon_135 = 290;
pub const anon_135_D_DIALOG_X: anon_135 = 56;
pub const anon_135_D_DIALOG_Y: anon_135 = 55;
pub const anon_135_D_DIALOG_CX: anon_135 = 320;
pub const anon_135_D_TXT8_H: anon_135 = 22;
pub const anon_135_D_MARGIN: anon_135 = 14;
pub const anon_135_D_LIST_W: anon_135 = 500;
pub const anon_135_D_LIST_H: anon_135 = 208;
pub const anon_135_D_LIST_X: anon_135 = 70;
pub const anon_135_D_LIST_Y: anon_135 = 91;
pub const anon_135_D_OK_W: anon_135 = 90;
pub const anon_135_D_OK_H: anon_135 = 18;
pub const anon_135_D_OK_X: anon_135 = 225;
pub const anon_135_D_OK_Y: anon_135 = 313;
pub const anon_135_D_CANCEL_W: anon_135 = 90;
pub const anon_135_D_CANCEL_H: anon_135 = 18;
pub const anon_135_D_CANCEL_X: anon_135 = 325;
pub const anon_135_D_CANCEL_Y: anon_135 = 313;
pub const anon_135_TEAMTXT_LEN: anon_135 = 43;
pub type anon_136 = u32;
pub const anon_136_TEAM_LIST: anon_136 = 100;
pub const anon_136_BUTTON_OK: anon_136 = 101;
pub const anon_136_BUTTON_CANCEL: anon_136 = 102;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
static mut tabs_137: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [120, 180] });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_20);
    std::cell::LazyCell::force(&*&raw const HouseTypeTable_19);
    std::cell::LazyCell::force(&*&raw const HousePtrs_21);
    std::cell::LazyCell::force(&*&raw const HouseTable_39);
    std::cell::LazyCell::force(&*&raw const TriggerTable_40);
    std::cell::LazyCell::force(&*&raw const TeamTable_41);
    std::cell::LazyCell::force(&*&raw const ObjectTable_42);
    std::cell::LazyCell::force(&*&raw const TerrainTable_43);
    std::cell::LazyCell::force(&*&raw const TerrainTypeTable_44);
    std::cell::LazyCell::force(&*&raw const TemplateTable_45);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_46);
    std::cell::LazyCell::force(&*&raw const LogicPageInstance_47);
    std::cell::LazyCell::force(&*&raw const messageBox_48);
    std::cell::LazyCell::force(&*&raw const SeenBuffStorage_49);
    std::cell::LazyCell::force(&*&raw const IniText_50);
    std::cell::LazyCell::force(&*&raw const FileInstance_51);
    std::cell::LazyCell::force(&*&raw const FancyTextBuf_52);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_22);
    std::cell::LazyCell::force(&*&raw const Triggers_23);
    std::cell::LazyCell::force(&*&raw const CellTable_25);
    std::cell::LazyCell::force(&*&raw const HouseTriggers_24);
    std::cell::LazyCell::force(&*&raw const HiddenPage_28);
    std::cell::LazyCell::force(&*&raw const LogicPage_29);
    std::cell::LazyCell::force(&*&raw const SeenBuff_30);
    std::cell::LazyCell::force(&*&raw const _Kbd_31);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_53);
    std::cell::LazyCell::force(&*&raw const Ground_15);
    std::cell::LazyCell::force(&*&raw const GamePalette_38);
    std::cell::LazyCell::force(&*&raw const Base_37);
    std::cell::LazyCell::force(&*&raw const Theater_12);
    std::cell::LazyCell::force(&*&raw const BuildLevel_16);
    std::cell::LazyCell::force(&*&raw const MPlayerLocalID_17);
    std::cell::LazyCell::force(&*&raw const MPlayerCount_18);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_26);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_32);
    std::cell::LazyCell::force(&*&raw const MapCellX_33);
    std::cell::LazyCell::force(&*&raw const MapCellY_34);
    std::cell::LazyCell::force(&*&raw const MapCellWidth_35);
    std::cell::LazyCell::force(&*&raw const MapCellHeight_36);
    std::cell::LazyCell::force(&*&raw const EventNames_54);
    std::cell::LazyCell::force(&*&raw const ActionNames_55);
}
