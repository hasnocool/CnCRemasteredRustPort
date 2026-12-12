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
pub const anon_10_HOUSE_SPAIN: anon_10 = 0;
pub const anon_10_HOUSE_GREECE: anon_10 = 1;
pub const anon_10_HOUSE_USSR: anon_10 = 2;
pub const anon_10_HOUSE_ENGLAND: anon_10 = 3;
pub const anon_10_HOUSE_UKRAINE: anon_10 = 4;
pub const anon_10_HOUSE_GERMANY: anon_10 = 5;
pub const anon_10_HOUSE_FRANCE: anon_10 = 6;
pub const anon_10_HOUSE_TURKEY: anon_10 = 7;
pub const anon_10_HOUSE_GOOD: anon_10 = 8;
pub const anon_10_HOUSE_BAD: anon_10 = 9;
pub const anon_10_HOUSE_NEUTRAL: anon_10 = 10;
pub const anon_10_HOUSE_JP: anon_10 = 11;
pub const anon_10_HOUSE_MULTI1: anon_10 = 12;
pub const anon_10_HOUSE_MULTI2: anon_10 = 13;
pub const anon_10_HOUSE_COUNT: anon_10 = 14;
pub const anon_10_HOUSE_FIRST: anon_10 = 0;
pub type ScenarioPlayerType = libc::c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_SPAIN: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_GREECE: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_USSR: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 6;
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
pub const anon_11_THEATER_SNOW: anon_11 = 1;
pub const anon_11_THEATER_INTERIOR: anon_11 = 2;
pub const anon_11_THEATER_COUNT: anon_11 = 3;
pub const anon_11_THEATER_FIRST: anon_11 = 0;
pub type anon_13 = u32;
pub const anon_13_VQ_FIRST: anon_13 = 0;
pub const anon_13_VQ_COUNT: anon_13 = 3;
pub type anon_15 = i32;
pub const anon_15_THEME_NONE: anon_15 = -1;
pub const anon_15_THEME_FIRST: anon_15 = 0;
pub const anon_15_THEME_1: anon_15 = 1;
pub const anon_15_THEME_2: anon_15 = 2;
pub const anon_15_THEME_COUNT: anon_15 = 3;
pub type anon_16 = u32;
pub const anon_16_SOURCE_FIRST: anon_16 = 0;
pub const anon_16_SOURCE_NORTH: anon_16 = 1;
pub const anon_16_SOURCE_SOUTH: anon_16 = 2;
pub const anon_16_SOURCE_WEST: anon_16 = 3;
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
pub struct TheaterInfo {
    pub Name: [libc::c_char; 32],
}
impl DefaultConstructibleUnsafe for TheaterInfo {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 32]);
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for TheaterInfo {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TheaterInfo = <TheaterInfo>::zero_init();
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
pub struct RulesInfo {
    pub MaxIQ: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub IniName: [libc::c_char; 32],
    pub House: i32,
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).House).write((anon_10_HOUSE_NONE as i32));
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseStaticClass {
    pub InitialCredits: i32,
    pub TechLevel: i32,
    pub Edge: i32,
    pub MaxUnit: i32,
    pub MaxInfantry: i32,
    pub IQ: i32,
    pub Allies: i32,
}
impl DefaultConstructibleUnsafe for HouseStaticClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).InitialCredits).write(0);
        (&raw mut (*this).TechLevel).write(0);
        (&raw mut (*this).Edge).write(0);
        (&raw mut (*this).MaxUnit).write(0);
        (&raw mut (*this).MaxInfantry).write(0);
        (&raw mut (*this).IQ).write(0);
        (&raw mut (*this).Allies).write(0);
    }
}
impl Default for HouseStaticClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseStaticClass = <HouseStaticClass>::zero_init();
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
    pub IsPlayerControl: bool,
    pub Allies: i32,
    pub RemapColor: i32,
    pub Control: HouseStaticClass,
}
impl HouseClass {
    pub unsafe fn construct_1(this: *mut Self, mut house: i32) {
        (&raw mut (*this).Idx).write((house as i32));
        (&raw mut (*this).Class).write(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_22))
                [((house) + (1)) as usize] as *mut HouseTypeClass)
                .cast_const(),
        );
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).IsPlayerControl).write(false);
        (&raw mut (*this).Allies).write(0);
        (&raw mut (*this).RemapColor).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Control);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .HouseCtorCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastHouseCtorIdx =
            (house as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HousePtrs_24))[((house) + (1)) as usize] =
            this;
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).IsPlayerControl).write(false);
        (&raw mut (*this).Allies).write(0);
        (&raw mut (*this).RemapColor).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Control);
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
pub struct TriggerTypeClass {
    pub Idx: i32,
    pub IniName: [libc::c_char; 32],
}
impl DefaultConstructibleUnsafe for TriggerTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*mut TriggerTypeClass , construct_1, value)]
pub struct CCPtr_TriggerTypeClass_ {
    pub Ptr: *mut TriggerTypeClass,
}
impl CCPtr_TriggerTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut p: *mut TriggerTypeClass) {
        (&raw mut (*this).Ptr).write(p);
    }
}
impl DefaultConstructibleUnsafe for CCPtr_TriggerTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypesClass {
    pub Count_: i32,
    pub Items: [*mut TriggerTypeClass; 16],
}
impl TriggerTypesClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> CCPtr_TriggerTypeClass_ {
        return {
            let mut __v: CCPtr_TriggerTypeClass_ = <CCPtr_TriggerTypeClass_>::zero_init();
            CCPtr_TriggerTypeClass_::construct_1(&raw mut __v, (*this).Items[(index) as usize]);
            __v
        };
    }
}
impl DefaultConstructibleUnsafe for TriggerTypesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
    }
}
impl Default for TriggerTypesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypesClass = <TriggerTypesClass>::zero_init();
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
pub struct VesselTypeClass {}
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
pub struct ScenarioClass {
    pub ScenarioName: [libc::c_char; 64],
    pub Scenario: i32,
    pub Theater: i32,
    pub Description: [libc::c_char; 44],
    pub IntroMovie: i32,
    pub BriefMovie: i32,
    pub ActionMovie: i32,
    pub WinMovie: i32,
    pub LoseMovie: i32,
    pub IsToInherit: bool,
    pub IsToCarryOver: bool,
    pub IsTanyaEvac: bool,
    pub IsEndOfGame: bool,
    pub IsInheritTimer: bool,
    pub IsNoSpyPlane: bool,
    pub IsSkipScore: bool,
    pub IsNoMapSel: bool,
    pub IsOneTimeOnly: bool,
    pub IsTruckCrate: bool,
    pub IsMoneyTiberium: bool,
    pub TransitTheme: i32,
    pub Waypoint: [i32; 100],
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ScenarioName).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Scenario).write(0);
        (&raw mut (*this).Theater).write((anon_11_THEATER_TEMPERATE as i32));
        (&raw mut (*this).Description).write([(0 as libc::c_char); 44]);
        (&raw mut (*this).IntroMovie).write(0);
        (&raw mut (*this).BriefMovie).write(0);
        (&raw mut (*this).ActionMovie).write(0);
        (&raw mut (*this).WinMovie).write(0);
        (&raw mut (*this).LoseMovie).write(0);
        (&raw mut (*this).IsToInherit).write(false);
        (&raw mut (*this).IsToCarryOver).write(false);
        (&raw mut (*this).IsTanyaEvac).write(false);
        (&raw mut (*this).IsEndOfGame).write(false);
        (&raw mut (*this).IsInheritTimer).write(false);
        (&raw mut (*this).IsNoSpyPlane).write(false);
        (&raw mut (*this).IsSkipScore).write(false);
        (&raw mut (*this).IsNoMapSel).write(false);
        (&raw mut (*this).IsOneTimeOnly).write(false);
        (&raw mut (*this).IsTruckCrate).write(false);
        (&raw mut (*this).IsMoneyTiberium).write(false);
        (&raw mut (*this).TransitTheme).write((anon_15_THEME_NONE as i32));
        (&raw mut (*this).Waypoint).write([0_i32; 100]);
        (*this).ScenarioName[(0) as usize] = ('\0' as libc::c_char);
        (*this).Description[(0) as usize] = ('\0' as libc::c_char);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (100)) {
                'for_body: {
                    (*this).Waypoint[(i) as usize] = -1_i32;
                }
                i.postfix_inc();
            }
        }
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
pub struct NodeNameType_PlayerInfo {
    pub House: i32,
    pub Color: i32,
}
impl DefaultConstructibleUnsafe for NodeNameType_PlayerInfo {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write((anon_10_HOUSE_NONE as i32));
        (&raw mut (*this).Color).write(0);
    }
}
impl Default for NodeNameType_PlayerInfo {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NodeNameType_PlayerInfo = <NodeNameType_PlayerInfo>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct NodeNameType {
    pub Name: [libc::c_char; 32],
    pub Player: NodeNameType_PlayerInfo,
}
impl DefaultConstructibleUnsafe for NodeNameType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 32]);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Player);
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for NodeNameType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NodeNameType = <NodeNameType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PlayerListClass {
    pub Items: [*mut NodeNameType; 8],
    pub Count_: i32,
}
impl PlayerListClass {
    pub unsafe fn Add(this: *mut Self, mut node: *mut NodeNameType) {
        if (((*this).Count_) < (8)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = node;
        }
    }
}
impl DefaultConstructibleUnsafe for PlayerListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 8]);
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for PlayerListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerListClass = <PlayerListClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Players: PlayerListClass,
    pub NumPlayers: i32,
    pub Handle: [libc::c_char; 32],
    pub House: i32,
    pub ColorIdx: i32,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Players);
        (&raw mut (*this).NumPlayers).write(0);
        (&raw mut (*this).Handle).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).House).write((anon_10_HOUSE_NONE as i32));
        (&raw mut (*this).ColorIdx).write(0);
        (*this).Handle[(0) as usize] = ('\0' as libc::c_char);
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
pub struct PaletteClass {}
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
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
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr_33(text) }));
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TextButtonCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_3(
        this: *mut Self,
        mut id: i32,
        mut text: *const libc::c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(-1_i32);
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr_33(text) }));
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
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
    pub unsafe fn construct_1(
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .EditCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: i32,
        mut buf: *mut libc::c_char,
        mut len: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).Kind).write(0);
        (&raw mut (*this).Buf).write(buf);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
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
    Default,
)]
pub struct ListClass {
    pub Items: [*const libc::c_char; 32],
    pub Count_: i32,
    pub SelectedIndex: i32,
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
        (&raw mut (*this).Items).write([std::ptr::null(); 32]);
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .ListCtorCalls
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct DropListClass {
    pub Items: [*const libc::c_char; 64],
    pub Count_: i32,
    pub SelectedIndex: i32,
}
impl DropListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut textbuf: *mut libc::c_char,
        mut maxlen: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).Items).write([std::ptr::null(); 64]);
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .DropListCtorCalls
            .postfix_inc();
    }
}
impl Default for DropListClass {
    fn default() -> Self {
        unsafe { <DropListClass>::zero_init() }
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
pub struct CheckBoxClass {
    pub IsOn: bool,
}
impl CheckBoxClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32, mut x: i32, mut y: i32) {
        (&raw mut (*this).IsOn).write(false);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .CheckBoxCtorCalls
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
    Default,
)]
pub struct CheckListClass {
    pub Items: [*const libc::c_char; 16],
    pub Count_: i32,
    pub SelectedIndex: i32,
    pub CheckedMask: i32,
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
        (&raw mut (*this).Items).write([std::ptr::null(); 16]);
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).CheckedMask).write(0);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .CheckListCtorCalls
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
    Default,
)]
pub struct SliderClass {
    pub Value: i32,
    pub Maximum: i32,
}
impl SliderClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).Value).write(0);
        (&raw mut (*this).Maximum).write(0);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .SliderCtorCalls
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
    Default,
)]
pub struct StaticButtonClass {}
impl StaticButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *const libc::c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
    ) {
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .StaticButtonCtorCalls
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
    Default,
)]
pub struct TListClass_CCPtr_TriggerTypeClass__ {
    pub Items: [CCPtr_TriggerTypeClass_; 16],
    pub Count_: i32,
    pub SelectedIndex: i32,
}
impl TListClass_CCPtr_TriggerTypeClass__ {
    pub unsafe fn Add_Item(this: *mut Self, mut item: CCPtr_TriggerTypeClass_) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .AddItemCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastAddItemHash =
            if !(item.Ptr).is_null() {
                (unsafe { hash_cstr_33(((*item.Ptr).IniName.as_mut_ptr()).cast_const()) })
            } else {
                0_i64
            };
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut CCPtr_TriggerTypeClass_ {
        return &mut (*this).Items[(index) as usize];
    }
    pub unsafe fn Set_Selected_Index_5(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .SetSelectedIndexCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastSelectedIndex = index;
    }
    pub unsafe fn Set_Selected_Index_6(this: *mut Self, mut trigger: *mut TriggerTypeClass) {
        (*this).SelectedIndex = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize].Ptr) == (trigger)) {
                        (*this).SelectedIndex = i;
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .SetSelectedIndexCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastSelectedIndex =
            (*this).SelectedIndex;
    }
    pub unsafe fn Current_Item(this: *mut Self) -> *mut CCPtr_TriggerTypeClass_ {
        if (((*this).SelectedIndex) < (0)) || (((*this).SelectedIndex) >= ((*this).Count_)) {
            (*this).SelectedIndex = 0;
        }
        return &mut (*this).Items[((*this).SelectedIndex) as usize];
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
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MouseClass {
    pub TacticalCoord: i32,
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TacticalCoord).write(0);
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
    pub CurTrigger: *mut TriggerTypeClass,
    pub LastHouse: i32,
}
impl DefaultConstructibleUnsafe for MapEditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Changed).write(0);
        (&raw mut (*this).CurTrigger).write(std::ptr::null_mut());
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
pub struct WWMessageBoxClass {}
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
pub struct MapeddlgStubRecord {
    pub NewTriggerFails: i32,
    pub NewCalls: i32,
    pub DeleteCalls: i32,
    pub EditTriggerCalls: i32,
    pub LastEditTriggerIdx: i32,
    pub EditTriggerResult: i32,
    pub AttachesResult: i32,
    pub DetachAllCalls: i32,
    pub LastDetachTarget: i64,
    pub MessageBoxCalls: i32,
    pub LastMessage: [libc::c_char; 128],
    pub HouseCtorCalls: i32,
    pub LastHouseCtorIdx: i32,
    pub HouseAsPointerCalls: i32,
    pub LastHouseArg: i32,
    pub ClearScenarioCalls: i32,
    pub FillInDataCalls: i32,
    pub ReadScenarioINICalls: i32,
    pub ReadScenarioResult: i32,
    pub LastReadScenarioHash: i64,
    pub WriteScenarioINICalls: i32,
    pub LastWriteScenarioHash: i64,
    pub ClearVectorCalls: i32,
    pub GamePaletteSetCalls: i32,
    pub SetScenarioNameCalls: i32,
    pub LastSetScenNum: i32,
    pub LastSetScenPlayer: i32,
    pub LastSetScenDir: i32,
    pub LastSetScenVar: i32,
    pub DisectCalls: i32,
    pub InitTheaterCalls: i32,
    pub LastInitTheater: i32,
    pub ResetTheaterShapesCalls: i32,
    pub TypeInitCalls: i32,
    pub TerrainDeleteCalls: i32,
    pub LastDeletedTerrainIdx: i32,
    pub TemplateAsRefCalls: i32,
    pub LockCalls: i32,
    pub LogicLockResult: i32,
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
    pub LastCaptionHash: i64,
    pub FancyCalls: i32,
    pub LastFancyTextHash: i64,
    pub LastFancyX: i32,
    pub LastFancyY: i32,
    pub LastFancyBack: i32,
    pub LastFancyFlags: i32,
    pub LastFancyQuant: i32,
    pub PlainTextCalls: i32,
    pub LastPlainTextHash: i64,
    pub LastPlainX: i32,
    pub LastPlainY: i32,
    pub LastPlainFore: i32,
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
    pub DropListCtorCalls: i32,
    pub CheckBoxCtorCalls: i32,
    pub CheckListCtorCalls: i32,
    pub SliderCtorCalls: i32,
    pub StaticButtonCtorCalls: i32,
    pub TListCtorCalls: i32,
    pub AddTailCalls: i32,
    pub AddItemCalls: i32,
    pub LastAddItemHash: i64,
    pub CheckItemCalls: i32,
    pub IsCheckedCalls: i32,
    pub SliderSetValueCalls: i32,
    pub LastSliderValue: i32,
    pub SliderSetMaximumCalls: i32,
    pub LastSliderMaximum: i32,
    pub CollapseCalls: i32,
    pub MFCDCalls: i32,
    pub LastMFCDHash: i64,
    pub SetTextCalls: i32,
    pub GetTextCalls: i32,
    pub DrawMeCalls: i32,
    pub DrawAllCalls: i32,
    pub FlagListRedrawCalls: i32,
    pub TurnOnCalls: i32,
    pub TurnOffCalls: i32,
    pub SetSelectedIndexCalls: i32,
    pub LastSelectedIndex: i32,
    pub ListIndexOverride: i32,
    pub SortCalls: i32,
    pub SetTacticalCalls: i32,
    pub LastTacticalCoord: i64,
}
impl Default for MapeddlgStubRecord {
    fn default() -> Self {
        unsafe {
            MapeddlgStubRecord {
                NewTriggerFails: 0_i32,
                NewCalls: 0_i32,
                DeleteCalls: 0_i32,
                EditTriggerCalls: 0_i32,
                LastEditTriggerIdx: 0_i32,
                EditTriggerResult: 0_i32,
                AttachesResult: 0_i32,
                DetachAllCalls: 0_i32,
                LastDetachTarget: 0_i64,
                MessageBoxCalls: 0_i32,
                LastMessage: [(0 as libc::c_char); 128],
                HouseCtorCalls: 0_i32,
                LastHouseCtorIdx: 0_i32,
                HouseAsPointerCalls: 0_i32,
                LastHouseArg: 0_i32,
                ClearScenarioCalls: 0_i32,
                FillInDataCalls: 0_i32,
                ReadScenarioINICalls: 0_i32,
                ReadScenarioResult: 0_i32,
                LastReadScenarioHash: 0_i64,
                WriteScenarioINICalls: 0_i32,
                LastWriteScenarioHash: 0_i64,
                ClearVectorCalls: 0_i32,
                GamePaletteSetCalls: 0_i32,
                SetScenarioNameCalls: 0_i32,
                LastSetScenNum: 0_i32,
                LastSetScenPlayer: 0_i32,
                LastSetScenDir: 0_i32,
                LastSetScenVar: 0_i32,
                DisectCalls: 0_i32,
                InitTheaterCalls: 0_i32,
                LastInitTheater: 0_i32,
                ResetTheaterShapesCalls: 0_i32,
                TypeInitCalls: 0_i32,
                TerrainDeleteCalls: 0_i32,
                LastDeletedTerrainIdx: 0_i32,
                TemplateAsRefCalls: 0_i32,
                LockCalls: 0_i32,
                LogicLockResult: 0_i32,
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
                LastCaptionHash: 0_i64,
                FancyCalls: 0_i32,
                LastFancyTextHash: 0_i64,
                LastFancyX: 0_i32,
                LastFancyY: 0_i32,
                LastFancyBack: 0_i32,
                LastFancyFlags: 0_i32,
                LastFancyQuant: 0_i32,
                PlainTextCalls: 0_i32,
                LastPlainTextHash: 0_i64,
                LastPlainX: 0_i32,
                LastPlainY: 0_i32,
                LastPlainFore: 0_i32,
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
                DropListCtorCalls: 0_i32,
                CheckBoxCtorCalls: 0_i32,
                CheckListCtorCalls: 0_i32,
                SliderCtorCalls: 0_i32,
                StaticButtonCtorCalls: 0_i32,
                TListCtorCalls: 0_i32,
                AddTailCalls: 0_i32,
                AddItemCalls: 0_i32,
                LastAddItemHash: 0_i64,
                CheckItemCalls: 0_i32,
                IsCheckedCalls: 0_i32,
                SliderSetValueCalls: 0_i32,
                LastSliderValue: 0_i32,
                SliderSetMaximumCalls: 0_i32,
                LastSliderMaximum: 0_i32,
                CollapseCalls: 0_i32,
                MFCDCalls: 0_i32,
                LastMFCDHash: 0_i64,
                SetTextCalls: 0_i32,
                GetTextCalls: 0_i32,
                DrawMeCalls: 0_i32,
                DrawAllCalls: 0_i32,
                FlagListRedrawCalls: 0_i32,
                TurnOnCalls: 0_i32,
                TurnOffCalls: 0_i32,
                SetSelectedIndexCalls: 0_i32,
                LastSelectedIndex: 0_i32,
                ListIndexOverride: 0_i32,
                SortCalls: 0_i32,
                SetTacticalCalls: 0_i32,
                LastTacticalCoord: 0_i64,
            }
        }
    }
}
pub static mut record_23: std::cell::LazyCell<MapeddlgStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <MapeddlgStubRecord>::default() });
pub static mut HouseTypeTable_22: std::cell::LazyCell<[HouseTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HousePtrs_24: std::cell::LazyCell<[*mut HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
pub static mut HouseTable_45: std::cell::LazyCell<[HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TriggerTable_46: std::cell::LazyCell<[TriggerTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TriggerTypeClass = <TriggerTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut ObjectTable_47: std::cell::LazyCell<[ObjectClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: ObjectClass = <ObjectClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TerrainTable_48: std::cell::LazyCell<[TerrainClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TerrainClass = <TerrainClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TemplateTable_49: std::cell::LazyCell<[TemplateTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TerrainTypeTable_50: std::cell::LazyCell<[TerrainTypeClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut KeyboardInstance_51: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPageInstance_52: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut messageBox_53: std::cell::LazyCell<WWMessageBoxClass> =
    std::cell::LazyCell::new(|| unsafe { <WWMessageBoxClass>::default() });
pub static mut SchemeInstance_54: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuffStorage_55: std::cell::LazyCell<[libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 8] });
pub static mut ThemeNameBuf_56: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
pub static mut PlayerPtr_25: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut TriggerTypes_26: std::cell::LazyCell<TriggerTypesClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TriggerTypesClass = <TriggerTypesClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CellTable_28: std::cell::LazyCell<[CellClass; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut Scen_29: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Session_30: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SessionClass = <SessionClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut GamePalette_31: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe { <PaletteClass>::default() });
pub static mut Base_32: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BaseClass = <BaseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut HidPage_34: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut LogicPage_35: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_52))
            as *mut GraphicViewPortClass)
    });
pub static mut SeenBuff_36: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuffStorage_55)).as_mut_ptr()
            as *mut ::libc::c_void)
    });
pub static mut Keyboard_37: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_51))
            as *mut KeyboardClass)
    });
pub static mut ColorRemaps_27: std::cell::LazyCell<[RemapControlType; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut LastTheater_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (anon_11_THEATER_NONE as i32) });
pub static mut Theaters_19: std::cell::LazyCell<[TheaterInfo; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 3, _>(|_| {
            let mut __v: TheaterInfo = <TheaterInfo>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut Theme_20: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
pub static mut Rule_21: std::cell::LazyCell<RulesInfo> =
    std::cell::LazyCell::new(|| unsafe { <RulesInfo>::default() });
pub static mut GroundColor_18: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [10, 11, 12, 13, 14, 15, 16, 17] });
pub static mut VQName_14: std::cell::LazyCell<[*const libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe { [c"vqa0".as_ptr(), c"vqa1".as_ptr(), c"vqa2".as_ptr()] });
pub static mut SourceName_17: std::cell::LazyCell<[*const libc::c_char; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"North".as_ptr(),
            c"East".as_ptr(),
            c"South".as_ptr(),
            c"West".as_ptr(),
        ]
    });
pub static mut v_38: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut h_39: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ScenarioInit_40: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellX_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellY_42: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellWidth_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut MapCellHeight_44: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub unsafe fn hash_cstr_33(mut s: *const libc::c_char) -> i64 {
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .HouseAsPointerCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastHouseArg = (house as i32);
        if ((house) < (anon_10_HOUSE_FIRST as i32)) || ((house) >= (anon_10_HOUSE_COUNT as i32)) {
            return std::ptr::null_mut();
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut HousePtrs_24))
            [((house) + (1)) as usize];
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: i32) -> *const HouseTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_22))
            [((house) + (1)) as usize];
    }
}
impl TriggerTypeClass {
    pub unsafe fn operator_new(mut size: usize) -> *mut ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .NewCalls
            .postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).NewTriggerFails != 0) {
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
impl TriggerTypeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .DeleteCalls
            .postfix_inc();
        if !(!(ptr).is_null()) {
            return;
        }
        let mut off: i64 = ((((ptr as *const libc::c_char) as usize
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_46)).as_mut_ptr()
                as *const libc::c_char) as usize)
            / ::std::mem::size_of::<libc::c_char>()) as i64);
        let mut sz: i64 = (::std::mem::size_of::<TriggerTypeClass>() as i64);
        if (((off) >= (0_i64)) && ((off) < ((16_i64) * (sz)))) && (((off) % (sz)) == (0_i64)) {
            return;
        }
        libcc2rs::free_unsafe(ptr);
    }
}
impl TriggerTypeClass {
    pub unsafe fn Edit(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .EditTriggerCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastEditTriggerIdx =
            (*this).Idx;
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).EditTriggerResult)
            != (0));
    }
}
impl TriggerTypeClass {
    pub unsafe fn As_Target(this: *mut Self) -> i32 {
        return ((2000) + ((*this).Idx));
    }
}
impl TriggerTypeClass {
    pub unsafe fn Attaches_To(this: *mut Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).AttachesResult;
    }
}
impl TerrainClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TerrainDeleteCalls
            .postfix_inc();
        if !(ptr).is_null() {
            let mut off: i64 = ((((ptr as *const libc::c_char) as usize
                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_48)).as_mut_ptr()
                    as *const libc::c_char) as usize)
                / ::std::mem::size_of::<libc::c_char>()) as i64);
            let mut sz: i64 = (::std::mem::size_of::<TerrainClass>() as i64);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastDeletedTerrainIdx =
                if ((((off) >= (0_i64)) && ((off) < ((8_i64) * (sz))))
                    && (((off) % (sz)) == (0_i64)))
                {
                    (((off) / (sz)) as i32)
                } else {
                    -2_i32
                };
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastDeletedTerrainIdx =
                -1_i32;
        }
    }
}
impl TemplateTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TemplateTypeClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TemplateAsRefCalls
            .postfix_inc();
        if ((id) < (0)) || ((id) >= (16)) {
            id = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTable_49))[(id) as usize];
    }
}
impl ThemeClass {
    pub unsafe fn Full_Name(this: *mut Self, mut theme: i32) -> *const libc::c_char {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ThemeNameBuf_56)).as_mut_ptr()
                    as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
                c"Theme%d".as_ptr() as *const libc::c_char,
                (theme as i32),
            )
        });
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut ThemeNameBuf_56)).as_mut_ptr())
            .cast_const();
    }
}
pub unsafe fn Init_Theater_57(mut theater: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .InitTheaterCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastInitTheater = (theater as i32);
}
pub unsafe fn Reset_Theater_Shapes_58() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .ResetTheaterShapesCalls
        .postfix_inc();
}
impl TerrainTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl TemplateTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl OverlayTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl UnitTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl InfantryTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl BuildingTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl BulletTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl AnimTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl AircraftTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl VesselTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TypeInitCalls
            .postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        if ((cell) < (0)) || ((cell) >= (256)) {
            cell = 0;
        }
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_28))
            [(cell) as usize];
    }
}
pub unsafe fn player_letter_59(mut player: ScenarioPlayerType) -> libc::c_char {
    'switch: {
        match { (player as i32) } {
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_SPAIN as i32) => {
                return ('G' as libc::c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GREECE as i32) => {
                return ('G' as libc::c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_USSR as i32) => {
                return ('U' as libc::c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32) => {
                return ('M' as libc::c_char);
            }
            _ => {
                return ('U' as libc::c_char);
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
impl ScenarioClass {
    pub unsafe fn Set_Scenario_Name(
        this: *mut Self,
        mut scen_num: i32,
        mut player: ScenarioPlayerType,
        mut dir: ScenarioDirType,
        mut var: ScenarioVarType,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .SetScenarioNameCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastSetScenNum = scen_num;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastSetScenPlayer =
            (player as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastSetScenDir = (dir as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastSetScenVar = (var as i32);
        (*this).Scenario = scen_num;
        (unsafe {
            libc::snprintf(
                (*this).ScenarioName.as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"SC%c%02d%c%c.INI".as_ptr() as *const libc::c_char,
                ((unsafe { player_letter_59(player) }) as i32),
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
pub unsafe fn Disect_Scenario_Name_60(
    mut name: *const libc::c_char,
    scen_num: *mut i32,
    player: *mut ScenarioPlayerType,
    dir: *mut ScenarioDirType,
    var: *mut ScenarioVarType,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .DisectCalls
        .postfix_inc();
    (*scen_num) = 0;
    (*player) = ScenarioPlayerType_SCEN_PLAYER_USSR;
    (*dir) = ScenarioDirType_SCEN_DIR_WEST;
    (*var) = ScenarioVarType_SCEN_VAR_A;
    if !(!(name).is_null()) {
        return;
    }
    if (((*name.offset((2) as isize)) as i32) == (('G' as libc::c_char) as i32)) {
        (*player) = ScenarioPlayerType_SCEN_PLAYER_GREECE;
    } else if (((*name.offset((2) as isize)) as i32) == (('S' as libc::c_char) as i32)) {
        (*player) = ScenarioPlayerType_SCEN_PLAYER_SPAIN;
    } else if (((*name.offset((2) as isize)) as i32) == (('M' as libc::c_char) as i32)) {
        (*player) = ScenarioPlayerType_SCEN_PLAYER_MPLAYER;
    } else if (((*name.offset((2) as isize)) as i32) == (('U' as libc::c_char) as i32)) {
        (*player) = ScenarioPlayerType_SCEN_PLAYER_USSR;
    }
    (*scen_num) = (unsafe { atoi_61(name.offset((3) as isize)) });
    if (((*name.offset((5) as isize)) as i32) >= (('A' as libc::c_char) as i32))
        && (((*name.offset((5) as isize)) as i32) <= (('D' as libc::c_char) as i32))
    {
        (*var) = ((((*name.offset((5) as isize)) as i32) - (('A' as libc::c_char) as i32))
            as ScenarioVarType);
    }
    if (((*name.offset((6) as isize)) as i32) == (('E' as libc::c_char) as i32)) {
        (*dir) = ScenarioDirType_SCEN_DIR_EAST;
    }
}
pub unsafe fn Clear_Vector_62(mut list: *mut PlayerListClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .ClearVectorCalls
        .postfix_inc();
    if !(list).is_null() {
        (*list).Count_ = 0;
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .GamePaletteSetCalls
            .postfix_inc();
    }
}
pub unsafe fn Clear_Scenario_63() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .ClearScenarioCalls
        .postfix_inc();
}
pub unsafe fn Fill_In_Data_64() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .FillInDataCalls
        .postfix_inc();
}
pub unsafe fn Read_Scenario_INI_65(mut name: *const libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .ReadScenarioINICalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastReadScenarioHash =
        (unsafe { hash_cstr_33(name) });
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).ReadScenarioResult;
}
pub unsafe fn Write_Scenario_INI_66(mut name: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .WriteScenarioINICalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastWriteScenarioHash =
        (unsafe { hash_cstr_33(name) });
}
impl GadgetClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TurnOnCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TurnOffCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .FlagListRedrawCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All_7(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .DrawAllCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All_8(this: *mut Self, mut forced: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .DrawAllCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .InputCalls
            .postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).InputPos)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).InputSeqLen))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).InputSeq
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
                    .InputPos
                    .postfix_inc()) as usize];
        }
        return 27;
    }
}
impl GadgetClass {
    pub unsafe fn Add_Tail(this: *mut Self, gadget: *mut GadgetClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .AddTailCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_54))
            as *mut RemapControlType);
    }
}
impl TextButtonClass {}
impl TextButtonClass {}
impl TextButtonClass {}
impl EditClass {}
impl EditClass {}
impl EditClass {
    pub unsafe fn Set_Text(this: *mut Self, mut text: *const libc::c_char, mut maxlen: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .AddItemCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastAddItemHash =
            (unsafe { hash_cstr_33(item) });
        if (((*this).Count_) < (32)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
}
impl ListClass {
    pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).ListIndexOverride) >= (0))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).ListIndexOverride;
        }
        return (*this).SelectedIndex;
    }
}
impl ListClass {
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .SetSelectedIndexCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastSelectedIndex = index;
    }
}
impl DropListClass {}
impl DropListClass {
    pub unsafe fn Add_Item(this: *mut Self, mut item: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .AddItemCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastAddItemHash =
            (unsafe { hash_cstr_33(item) });
        if (((*this).Count_) < (64)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
}
impl DropListClass {
    pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).ListIndexOverride) >= (0))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).ListIndexOverride;
        }
        return (*this).SelectedIndex;
    }
}
impl DropListClass {
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .SetSelectedIndexCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastSelectedIndex = index;
    }
}
impl DropListClass {
    pub unsafe fn Collapse(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .CollapseCalls
            .postfix_inc();
    }
}
impl CheckBoxClass {}
impl CheckBoxClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = true;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TurnOnCalls
            .postfix_inc();
    }
}
impl CheckBoxClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .TurnOffCalls
            .postfix_inc();
    }
}
impl CheckListClass {}
impl CheckListClass {
    pub unsafe fn Add_Item(this: *mut Self, mut item: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .AddItemCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastAddItemHash =
            (unsafe { hash_cstr_33(item) });
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
}
impl CheckListClass {
    pub unsafe fn Check_Item(this: *mut Self, mut index: i32, mut check: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .IsCheckedCalls
            .postfix_inc();
        return ((((*this).CheckedMask) & ((1) << (index))) != (0));
    }
}
impl CheckListClass {
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .SetSelectedIndexCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastSelectedIndex = index;
    }
}
impl SliderClass {}
impl SliderClass {
    pub unsafe fn Set_Maximum(this: *mut Self, mut maximum: i32) {
        (*this).Maximum = maximum;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .SliderSetMaximumCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastSliderMaximum = maximum;
    }
}
impl SliderClass {
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) {
        (*this).Value = value;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .SliderSetValueCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastSliderValue = value;
    }
}
impl SliderClass {
    pub unsafe fn Get_Value(this: *mut Self) -> i32 {
        return (*this).Value;
    }
}
impl StaticButtonClass {}
impl StaticButtonClass {
    pub unsafe fn Set_Text(this: *mut Self, mut text: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .SetTextCalls
            .postfix_inc();
    }
}
impl StaticButtonClass {
    pub unsafe fn Draw_Me(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .DrawMeCalls
            .postfix_inc();
    }
}
pub unsafe fn PNBubble_Sort_67(mut arr: *mut CCPtr_TriggerTypeClass_, mut count: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .SortCalls
        .postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (((j) + (1)) < ((count) - (i))) {
                        'for_body: {
                            let mut a: *const libc::c_char =
                                if !((*arr.offset((j) as isize)).Ptr).is_null() {
                                    ((*(*arr.offset((j) as isize)).Ptr).IniName.as_mut_ptr())
                                        .cast_const()
                                } else {
                                    c"".as_ptr()
                                };
                            let mut b: *const libc::c_char =
                                if !((*arr.offset(((j) + (1)) as isize)).Ptr).is_null() {
                                    ((*(*arr.offset(((j) + (1)) as isize)).Ptr)
                                        .IniName
                                        .as_mut_ptr())
                                    .cast_const()
                                } else {
                                    c"".as_ptr()
                                };
                            if ((libc::strcmp(a, b)) > (0)) {
                                let mut tmp: CCPtr_TriggerTypeClass_ = (*arr.offset((j) as isize));
                                (*arr.offset((j) as isize)) = (*arr.offset(((j) + (1)) as isize));
                                (*arr.offset(((j) + (1)) as isize)) = tmp;
                            }
                        }
                        j.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .HidClearCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Render(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .RenderCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .SetTacticalCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastTacticalCoord =
            (coord as i64);
        (*this).TacticalCoord = coord;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Lock(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .LockCalls
            .postfix_inc();
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LogicLockResult)
            != (0));
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Unlock(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .FillRectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFillX1 = x1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFillY1 = y1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFillX2 = x2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFillY2 = y2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFillColor = color;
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .DrawRectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastRectX1 = x1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastRectY1 = y1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastRectX2 = x2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastRectY2 = y2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastRectColor = color;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Put_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut color: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .PutPixelCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastPutPixelX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastPutPixelY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastPutPixelColor = color;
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .DrawLineCalls
            .postfix_inc();
    }
}
pub unsafe fn Get_Mouse_X_68() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_37))).MouseQX;
}
pub unsafe fn Get_Mouse_Y_69() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_37))).MouseQY;
}
pub unsafe fn Set_Logic_Page_70(mut page: *mut ::libc::c_void) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .SetLogicPageCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_36));
}
pub unsafe fn fancy_record_71(
    mut text_hash: i64,
    mut x: i32,
    mut y: i32,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .FancyCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFancyTextHash = text_hash;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFancyX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFancyY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFancyBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFancyFlags = flags;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFancyQuant = quant;
}
pub unsafe fn Fancy_Text_Print_72(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
) {
    (unsafe { fancy_record_71((unsafe { hash_cstr_33(text) }), x, y, back, flags, 0) });
}
pub unsafe fn Fancy_Text_Print_73(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (unsafe { fancy_record_71((unsafe { hash_cstr_33(text) }), x, y, back, flags, quant) });
}
pub unsafe fn Plain_Text_Print_74(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .PlainTextCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastPlainTextHash =
        (unsafe { hash_cstr_33(text) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastPlainX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastPlainY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastPlainFore = fore;
}
pub unsafe fn Dialog_Box_75(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .DialogBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastBoxX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastBoxY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastBoxW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastBoxH = h;
}
pub unsafe fn Draw_Caption_76(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .DrawCaptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastCaptionHash = (text as i64);
}
pub unsafe fn Draw_Caption_77(mut text: *const libc::c_char, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .DrawCaptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastCaptionHash =
        (unsafe { hash_cstr_33(text) });
}
pub unsafe fn Hide_Mouse_78() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_79() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_80() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Flag_To_Redraw_81(mut redraw: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .FlagRedrawCalls
        .postfix_inc();
}
pub unsafe fn Flag_Cell_82(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .FlagCellCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastFlagCell = cell;
}
pub unsafe fn Detach_This_From_All_83(mut target: i32, mut all: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        .DetachAllCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastDetachTarget = (target as i64);
}
impl WWMessageBoxClass {
    pub unsafe fn Process(this: *mut Self, mut message: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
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
pub unsafe fn WWMessageBox_84() -> *mut WWMessageBoxClass {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut messageBox_53));
}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            .MFCDCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LastMFCDHash =
            (unsafe { hash_cstr_33(filename) });
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuffStorage_55)).as_mut_ptr()
            as *const ::libc::c_void);
    }
}
pub unsafe fn CNC_MAPEDDLG_Record_Get_85() -> *mut MapeddlgStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
        as *mut MapeddlgStubRecord);
}
pub unsafe fn CNC_MAPEDDLG_Record_Reset_86() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            as *mut MapeddlgStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapeddlgStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23))
            as *mut MapeddlgStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_22))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_22)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HousePtrs_24)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HousePtrs_24)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_45)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_45)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_46)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TriggerTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_46)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_47)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[ObjectClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_47)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_48)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TerrainClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_48)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTable_49))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TemplateTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTable_49)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_28)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[CellClass; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_28)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_51))
                as *mut KeyboardClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_51))
            as *mut KeyboardClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
            as *mut ScenarioClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<ScenarioClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)) as *mut ScenarioClass)
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30))
            as *mut SessionClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30))
            as *mut SessionClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_19)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TheaterInfo; 3]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_19)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_45))[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_22))[(i) as usize]
                    .House = (((i) - (1)) as i32);
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_46))[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_47))[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_48))[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (256)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_28))[(i) as usize]
                    .TType = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_28))[(i) as usize]
                    .TIcon = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_28))[(i) as usize]
                    .IsWaypoint = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_28))[(i) as usize]
                    .LandTypeVal = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_28))[(i) as usize]
                    .Occupier = std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_28))[(i) as usize]
                    .Terrain = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_26)).Count_ = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_26)).Items
                    [(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Theater =
        (anon_11_THEATER_TEMPERATE as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).TransitTheme =
        (anon_15_THEME_NONE as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(i) as usize] =
                    -1_i32;
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_32)).House = (anon_10_HOUSE_NONE as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_12)) =
        (anon_11_THEATER_NONE as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_40)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_41)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_42)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_43)) = 32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_44)) = 32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_21)).MaxIQ = 4;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LogicLockResult = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).ReadScenarioResult = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).AttachesResult = 3;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).ListIndexOverride = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).EditTriggerResult = 1;
}
pub unsafe fn CNC_MAPEDDLG_NewTriggerFails_Set_87(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).NewTriggerFails = value;
}
pub unsafe fn CNC_MAPEDDLG_EditTrigger_Set_88(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).EditTriggerResult = result;
}
pub unsafe fn CNC_MAPEDDLG_Attaches_Set_89(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).AttachesResult = result;
}
pub unsafe fn CNC_MAPEDDLG_Input_Set_90(mut index: i32, mut keynum: i32) {
    if ((index) >= (0)) && ((index) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).InputSeq[(index) as usize] =
            keynum;
        if (((index) + (1))
            > ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).InputSeqLen))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).InputSeqLen =
                ((index) + (1));
        }
    }
}
pub unsafe fn CNC_MAPEDDLG_Input_Clear_91() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).InputSeqLen = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).InputPos = 0;
}
pub unsafe fn CNC_MAPEDDLG_Mouse_Set_92(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_51)).MouseQX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_51)).MouseQY = y;
}
pub unsafe fn CNC_MAPEDDLG_LogicLock_Set_93(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).LogicLockResult = result;
}
pub unsafe fn CNC_MAPEDDLG_ReadScenario_Set_94(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).ReadScenarioResult = result;
}
pub unsafe fn CNC_MAPEDDLG_ListIndex_Set_95(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_23)).ListIndexOverride = value;
}
pub unsafe fn CNC_MAPEDDLG_Scen_Set_96(mut field: i32, mut value: i64) {
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Scenario = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Theater = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IntroMovie =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).BriefMovie =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).ActionMovie =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 5 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).WinMovie = (value as i32);
                break 'switch;
            }
            __v if __v == 6 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).LoseMovie =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 7 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).TransitTheme =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 8 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(98) as usize] =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 9 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(99) as usize] =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 10 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsToInherit =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 11 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsToCarryOver =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 12 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsTanyaEvac =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 13 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsEndOfGame =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 14 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsInheritTimer =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 15 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsNoSpyPlane =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 16 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsSkipScore =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 17 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsNoMapSel =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 18 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsOneTimeOnly =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 19 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsTruckCrate =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 20 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsMoneyTiberium =
                    ((value) != (0_i64));
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDDLG_ScenName_Set_97(mut name: *const libc::c_char) {
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
                .ScenarioName
                .as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            c"%s".as_ptr() as *const libc::c_char,
            (if !(name).is_null() {
                name
            } else {
                c"".as_ptr()
            }),
        )
    });
}
pub unsafe fn CNC_MAPEDDLG_ScenDescription_Set_98(mut text: *const libc::c_char) {
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
                .Description
                .as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 44]>() as usize,
            c"%s".as_ptr() as *const libc::c_char,
            (if !(text).is_null() {
                text
            } else {
                c"".as_ptr()
            }),
        )
    });
}
pub unsafe fn CNC_MAPEDDLG_House_Set_99(mut idx: i32, mut field: i32, mut value: i64) {
    let mut h: *mut HouseClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_45))[(idx) as usize]
            as *mut HouseClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*h).Class =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_22))
                        [((value) + (1_i64)) as usize] as *mut HouseTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 1 => {
                (*h).IsHuman = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 2 => {
                (*h).IsPlayerControl = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 3 => {
                (*h).Allies = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*h).RemapColor = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HousePtrs_24))[(idx) as usize] = h;
}
pub unsafe fn CNC_MAPEDDLG_HouseControl_Set_100(mut idx: i32, mut field: i32, mut value: i64) {
    let mut c: *mut HouseStaticClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_45))[(idx) as usize]
            .Control as *mut HouseStaticClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*c).InitialCredits = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*c).TechLevel = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*c).Edge = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*c).MaxUnit = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*c).MaxInfantry = (value as i32);
                break 'switch;
            }
            __v if __v == 5 => {
                (*c).IQ = (value as i32);
                break 'switch;
            }
            __v if __v == 6 => {
                (*c).Allies = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDDLG_HouseName_Set_101(mut idx: i32, mut name: *const libc::c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (16)) {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_22))[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (name),
            )
        });
    }
}
pub unsafe fn CNC_MAPEDDLG_Trigger_Set_102(mut idx: i32, mut field: i32, mut value: i64) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_46))[(idx) as usize].Idx = idx;
    if (((idx) + (1)) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_26)).Count_))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_26)).Count_ = ((idx) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_26)).Items[(idx) as usize] =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_46))[(idx) as usize]
                as *mut TriggerTypeClass);
    }
}
pub unsafe fn CNC_MAPEDDLG_TriggerName_Set_103(mut idx: i32, mut name: *const libc::c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (16)) {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_46))[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (name),
            )
        });
    }
    if (((idx) + (1)) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_26)).Count_))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_26)).Count_ = ((idx) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_26)).Items[(idx) as usize] =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_46))[(idx) as usize]
                as *mut TriggerTypeClass);
    }
}
pub unsafe fn CNC_MAPEDDLG_TheaterName_Set_104(mut idx: i32, mut name: *const libc::c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (anon_11_THEATER_COUNT as i32)) {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_19))[(idx) as usize]
                    .Name
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (name),
            )
        });
    }
}
pub unsafe fn CNC_MAPEDDLG_Cell_Set_105(mut cell: i32, mut field: i32, mut value: i64) {
    let mut c: *mut CellClass = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_28))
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
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_47))
                        [(value) as usize] as *mut ObjectClass)
                };
                break 'switch;
            }
            __v if __v == 5 => {
                (*c).Terrain = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_48))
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
pub unsafe fn CNC_MAPEDDLG_Object_Set_106(mut idx: i32, mut field: i32, mut value: i64) {
    if ((field) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_47))[(idx) as usize]
            .OwnerHouse = (value as i32);
    }
}
pub unsafe fn CNC_MAPEDDLG_Template_Set_107(mut idx: i32, mut theater_mask: i32) {
    if ((idx) >= (0)) && ((idx) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTable_49))[(idx) as usize]
            .Theater = (theater_mask as u8);
    }
}
pub unsafe fn CNC_MAPEDDLG_Terrain_Set_108(mut idx: i32, mut field: i32, mut value: i64) {
    if ((field) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTable_48))[(idx) as usize].Class =
            if ((value) < (0_i64)) {
                std::ptr::null_mut()
            } else {
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypeTable_50))
                    [(value) as usize] as *mut TerrainTypeClass)
            };
    } else if ((field) == (1)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypeTable_50))[(idx) as usize]
            .Theater = (value as u8);
    }
}
pub unsafe fn CNC_MAPEDDLG_Session_Set_109(mut field: i32, mut value: i64) {
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30)).NumPlayers =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30)).House = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30)).ColorIdx =
                    (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDDLG_SessionHandle_Set_110(mut name: *const libc::c_char) {
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30))
                .Handle
                .as_mut_ptr() as *mut libc::c_char,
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
pub unsafe fn CNC_MAPEDDLG_Rule_Set_111(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_21)).MaxIQ = value;
}
pub unsafe fn CNC_MAPEDDLG_LastTheater_Set_112(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_12)) = (value as i32);
}
pub unsafe fn CNC_MAPEDDLG_Trigger_Ptr_113(mut idx: i32) -> *mut TriggerTypeClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_46))[(idx) as usize]
        as *mut TriggerTypeClass);
}
pub unsafe fn CNC_MAPEDDLG_Object_Ptr_114(mut idx: i32) -> *mut ObjectClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_47))[(idx) as usize]
        as *mut ObjectClass);
}
pub unsafe fn CNC_MAPEDDLG_House_Ptr_115(mut idx: i32) -> *mut HouseClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_45))[(idx) as usize]
        as *mut HouseClass);
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl CCPtr_TriggerTypeClass_ {
    pub unsafe fn operator_deref(this: *const Self) -> *mut TriggerTypeClass {
        return &mut (*(*this).Ptr);
    }
    pub unsafe fn to_pmutTriggerTypeClass(this: *const Self) -> *mut TriggerTypeClass {
        return (*this).Ptr;
    }
}
impl MapEditClass {
    pub unsafe fn New_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = 0_i32;
        let mut player: ScenarioPlayerType = (0 as libc::c_char);
        let mut dir: ScenarioDirType = (0 as libc::c_char);
        let mut var: ScenarioVarType = (0 as libc::c_char);
        (unsafe {
            Disect_Scenario_Name_60(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        let mut rc: i32 = 0_i32;
        let mut house: i32 = 0_i32;
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25)).is_null() {
            'switch: {
                match {
                    (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).Class).House
                } {
                    __v if __v == (anon_10_HOUSE_SPAIN as i32) => {
                        player = ScenarioPlayerType_SCEN_PLAYER_SPAIN;
                        break 'switch;
                    }
                    __v if __v == (anon_10_HOUSE_GREECE as i32) => {
                        player = ScenarioPlayerType_SCEN_PLAYER_GREECE;
                        break 'switch;
                    }
                    _ => {
                        player = ScenarioPlayerType_SCEN_PLAYER_USSR;
                        break 'switch;
                    }
                }
            };
        }
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"New Scenario".as_ptr(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_40)).postfix_inc();
        (unsafe { Clear_Scenario_63() });
        (unsafe {
            ScenarioClass::Set_Scenario_Name(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)),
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
        'switch: {
            match { (player as i32) } {
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25)) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_MULTI1 as i32)) });
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).IsHuman =
                        true;
                    (*this).LastHouse = (anon_10_HOUSE_MULTI1 as i32);
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_USSR as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25)) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_USSR as i32)) });
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).IsHuman =
                        true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_32)).House =
                        (anon_10_HOUSE_SPAIN as i32);
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_SPAIN as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25)) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_SPAIN as i32)) });
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).IsHuman =
                        true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_32)).House =
                        (anon_10_HOUSE_USSR as i32);
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GREECE as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25)) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GREECE as i32)) });
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).IsHuman =
                        true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_32)).House =
                        (anon_10_HOUSE_USSR as i32);
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                _ => {}
            }
        };
        (unsafe { Fill_In_Data_64() });
        (unsafe { MapEditClass::Size_Map(this, -1_i32, -1_i32, 30, 30) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(99) as usize] = (unsafe {
            XY_Cell_0(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_41))
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_43)) / (2))),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_42))
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_44)) / (2))),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(98) as usize] = (unsafe {
            XY_Cell_0(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_41))
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_43)) / (2))),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_42))
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_44)) / (2))),
            )
        });
        (*(unsafe {
            let _cell: i32 = (*this).TacticalCoord;
            MapClass::operator_index(&raw mut (*this), _cell)
        }))
        .IsWaypoint = 1;
        (unsafe { Flag_Cell_82((unsafe { Coord_Cell_7((*this).TacticalCoord) })) });
        (unsafe {
            MouseClass::Set_Tactical_Position(
                this,
                (unsafe {
                    Cell_Coord_9(
                        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint
                            [(98) as usize])
                            - (((128) * (4)) * (1)))
                            - ((5) * (1))),
                    )
                }),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_40)).postfix_dec();
        return (0);
    }
}
impl MapEditClass {
    pub unsafe fn Load_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = 0_i32;
        let mut player: ScenarioPlayerType = (0 as libc::c_char);
        let mut dir: ScenarioDirType = (0 as libc::c_char);
        let mut var: ScenarioVarType = (0 as libc::c_char);
        (unsafe {
            Disect_Scenario_Name_60(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        let mut rc: i32 = 0_i32;
        let mut who: *mut NodeNameType = std::ptr::null_mut();
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"Load Scenario".as_ptr(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (unsafe {
            ScenarioClass::Set_Scenario_Name(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)),
                scen_num,
                player,
                dir,
                var,
            )
        });
        if ((player as i32) == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            (unsafe {
                Clear_Vector_62(
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30)).Players
                        as *mut PlayerListClass),
                )
            });
            who = {
                let __p: *mut NodeNameType = Box::leak(Box::new(<NodeNameType>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe {
                strcpy_116(
                    (*who).Name.as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30))
                        .Handle
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*who).Player.House =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30)).House;
            (*who).Player.Color =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30)).ColorIdx;
            (unsafe {
                PlayerListClass::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30)).Players,
                    who,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_30)).NumPlayers = 1;
            (*this).LastHouse = (anon_10_HOUSE_MULTI1 as i32);
        } else {
            (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
        }
        (unsafe { Clear_Scenario_63() });
        if ((unsafe {
            Read_Scenario_INI_65(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
            )
        }) == (0))
        {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Scenario) < (20))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).ScenarioName
                    [(2) as usize] as i32)
                    == (('G' as libc::c_char) as i32))
            {
                (unsafe {
                    WWMessageBoxClass::Process(
                        &raw mut (*(unsafe { WWMessageBox_84() })),
                        c"Please insert Red Alert CD1".as_ptr(),
                    )
                });
            } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Scenario) < (20))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).ScenarioName
                    [(2) as usize] as i32)
                    == (('U' as libc::c_char) as i32))
            {
                (unsafe {
                    WWMessageBoxClass::Process(
                        &raw mut (*(unsafe { WWMessageBox_84() })),
                        c"Please insert Red Alert CD2".as_ptr(),
                    )
                });
            } else {
                (unsafe {
                    WWMessageBoxClass::Process(
                        &raw mut (*(unsafe { WWMessageBox_84() })),
                        c"Unable to read scenario!".as_ptr(),
                    )
                });
            }
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_34)),
                )
            });
            (unsafe { Flag_To_Redraw_81(true) });
            (unsafe { MouseClass::Render(this) });
        } else {
            (unsafe { Fill_In_Data_64() });
            (unsafe {
                PaletteClass::Set(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_31)),
                )
            });
        }
        return (0);
    }
}
impl MapEditClass {
    pub unsafe fn Save_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = 0_i32;
        let mut player: ScenarioPlayerType = (0 as libc::c_char);
        let mut dir: ScenarioDirType = (0 as libc::c_char);
        let mut var: ScenarioVarType = (0 as libc::c_char);
        (unsafe {
            Disect_Scenario_Name_60(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        let mut rc: i32 = 0_i32;
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"Save Scenario".as_ptr(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (unsafe {
            ScenarioClass::Set_Scenario_Name(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)),
                scen_num,
                player,
                dir,
                var,
            )
        });
        'switch: {
            match { (player as i32) } {
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_USSR as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25)) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_USSR as i32)) });
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).IsHuman =
                        true;
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_SPAIN as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25)) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_SPAIN as i32)) });
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).IsHuman =
                        true;
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GREECE as i32) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25)) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GREECE as i32)) });
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).IsHuman =
                        true;
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                _ => {}
            }
        };
        (unsafe {
            Write_Scenario_INI_66(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
            )
        });
        return (0);
    }
}
impl MapEditClass {
    pub unsafe fn Pick_Scenario(
        this: *mut Self,
        mut caption: *const libc::c_char,
        scen_nump: *mut i32,
        playerp: *mut ScenarioPlayerType,
        dirp: *mut ScenarioDirType,
        varp: *mut ScenarioVarType,
    ) -> i32 {
        let mut cancel: bool = false;
        let mut scen_buf: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            editbtn,
            EditClass::construct_1(
                (anon_118_BUTTON_SCENARIO as i32),
                scen_buf.as_mut_ptr(),
                5,
                ((16) | (64)),
                (anon_117_D_SCEN_X as i32),
                (anon_117_D_SCEN_Y as i32),
                (anon_117_D_SCEN_W as i32),
                (anon_117_D_SCEN_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            )
        );
        object_unsafe!(
            varabtn,
            TextButtonClass::construct_2(
                (anon_118_BUTTON_VAR_A as i32),
                c"A".as_ptr(),
                32,
                (anon_117_D_VARA_X as i32),
                (anon_117_D_VARA_Y as i32),
                (anon_117_D_VARA_W as i32),
                (anon_117_D_VARA_H as i32)
            )
        );
        object_unsafe!(
            varbbtn,
            TextButtonClass::construct_2(
                (anon_118_BUTTON_VAR_B as i32),
                c"B".as_ptr(),
                32,
                (anon_117_D_VARB_X as i32),
                (anon_117_D_VARB_Y as i32),
                (anon_117_D_VARB_W as i32),
                (anon_117_D_VARB_H as i32)
            )
        );
        object_unsafe!(
            varcbtn,
            TextButtonClass::construct_2(
                (anon_118_BUTTON_VAR_C as i32),
                c"C".as_ptr(),
                32,
                (anon_117_D_VARC_X as i32),
                (anon_117_D_VARC_Y as i32),
                (anon_117_D_VARC_W as i32),
                (anon_117_D_VARC_H as i32)
            )
        );
        object_unsafe!(
            vardbtn,
            TextButtonClass::construct_2(
                (anon_118_BUTTON_VAR_D as i32),
                c"D".as_ptr(),
                32,
                (anon_117_D_VARD_X as i32),
                (anon_117_D_VARD_Y as i32),
                (anon_117_D_VARD_W as i32),
                (anon_117_D_VARD_H as i32)
            )
        );
        object_unsafe!(
            gdibtn,
            TextButtonClass::construct_2(
                (anon_118_BUTTON_GDI as i32),
                c"North (Spain)".as_ptr(),
                32,
                (anon_117_D_GDI_X as i32),
                (anon_117_D_GDI_Y as i32),
                (anon_117_D_GDI_W as i32),
                (anon_117_D_GDI_H as i32)
            )
        );
        object_unsafe!(
            nodbtn,
            TextButtonClass::construct_2(
                (anon_118_BUTTON_NOD as i32),
                c"South (Greece)".as_ptr(),
                32,
                (anon_117_D_NOD_X as i32),
                (anon_117_D_NOD_Y as i32),
                (anon_117_D_NOD_W as i32),
                (anon_117_D_NOD_H as i32)
            )
        );
        object_unsafe!(
            neubtn,
            TextButtonClass::construct_2(
                (anon_118_BUTTON_NEUTRAL as i32),
                (*(unsafe { HouseTypeClass::As_Reference((anon_10_HOUSE_USSR as i32),) }))
                    .IniName
                    .as_ptr(),
                32,
                (anon_117_D_NEU_X as i32),
                (anon_117_D_NEU_Y as i32),
                (anon_117_D_NEU_W as i32),
                (anon_117_D_NEU_H as i32)
            )
        );
        object_unsafe!(
            playermbtn,
            TextButtonClass::construct_2(
                (anon_118_BUTTON_MPLAYER as i32),
                c"Multiplayer".as_ptr(),
                32,
                (anon_117_D_MPLAYER_X as i32),
                (anon_117_D_MPLAYER_Y as i32),
                (anon_117_D_MPLAYER_W as i32),
                (anon_117_D_MPLAYER_H as i32)
            )
        );
        object_unsafe!(
            eastbtn,
            TextButtonClass::construct_2(
                (anon_118_BUTTON_EAST as i32),
                c"East".as_ptr(),
                32,
                (anon_117_D_EAST_X as i32),
                (anon_117_D_EAST_Y as i32),
                (anon_117_D_EAST_W as i32),
                (anon_117_D_EAST_H as i32)
            )
        );
        object_unsafe!(
            westbtn,
            TextButtonClass::construct_2(
                (anon_118_BUTTON_WEST as i32),
                c"West".as_ptr(),
                32,
                (anon_117_D_WEST_X as i32),
                (anon_117_D_WEST_Y as i32),
                (anon_117_D_WEST_W as i32),
                (anon_117_D_WEST_H as i32)
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_118_BUTTON_OK as i32),
                100,
                32,
                (anon_117_D_OK_X as i32),
                (anon_117_D_OK_Y as i32),
                (anon_117_D_OK_W as i32),
                (anon_117_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_118_BUTTON_CANCEL as i32),
                101,
                32,
                (anon_117_D_CANCEL_X as i32),
                (anon_117_D_CANCEL_Y as i32),
                (anon_117_D_CANCEL_W as i32),
                (anon_117_D_CANCEL_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_70((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_36)))
        });
        (unsafe {
            sprintf_119(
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
                _ => {}
            }
        };
        commands = (&mut editbtn as *mut EditClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut varabtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut varbbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut varcbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut vardbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdibtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut neubtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut playermbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut eastbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut westbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn) });
        (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn) });
        (unsafe { GadgetClass::Turn_Off(&raw mut neubtn) });
        (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn) });
        if (((*playerp) as i32) == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut playermbtn) });
        } else {
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25)).is_null() {
                'switch: {
                    match {
                        (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).Class)
                            .House
                    } {
                        __v if __v == (anon_10_HOUSE_SPAIN as i32) => {
                            (unsafe { GadgetClass::Turn_On(&raw mut gdibtn) });
                            break 'switch;
                        }
                        __v if __v == (anon_10_HOUSE_GREECE as i32) => {
                            (unsafe { GadgetClass::Turn_On(&raw mut nodbtn) });
                            break 'switch;
                        }
                        __v if __v == (anon_10_HOUSE_USSR as i32) => {
                            (unsafe { GadgetClass::Turn_On(&raw mut neubtn) });
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
        }
        (unsafe { GadgetClass::Turn_Off(&raw mut eastbtn) });
        (unsafe { GadgetClass::Turn_Off(&raw mut westbtn) });
        if (((*dirp) as i32) == (ScenarioDirType_SCEN_DIR_EAST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut eastbtn) });
        } else {
            (unsafe { GadgetClass::Turn_On(&raw mut westbtn) });
        }
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            (unsafe { Call_Back_80() });
            if display {
                (unsafe { Hide_Mouse_78() });
                (unsafe {
                    Dialog_Box_75(
                        (anon_117_D_DIALOG_X as i32),
                        (anon_117_D_DIALOG_Y as i32),
                        (anon_117_D_DIALOG_W as i32),
                        (anon_117_D_DIALOG_H as i32),
                    )
                });
                (unsafe {
                    Draw_Caption_77(
                        caption,
                        (anon_117_D_DIALOG_X as i32),
                        (anon_117_D_DIALOG_Y as i32),
                        (anon_117_D_DIALOG_W as i32),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_72(
                        c"Scenario".as_ptr(),
                        ((anon_117_D_DIALOG_CX as i32) - (5)),
                        (anon_117_D_SCEN_Y as i32),
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        (((2) | (16)) | (64)),
                    )
                });
                (unsafe { GadgetClass::Draw_All_7(&raw mut (*commands)) });
                (unsafe { Show_Mouse_79() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_118_BUTTON_VAR_A as i32) | (32768))
                        || __v == ((anon_118_BUTTON_VAR_B as i32) | (32768))
                        || __v == ((anon_118_BUTTON_VAR_C as i32) | (32768))
                        || __v == ((anon_118_BUTTON_VAR_D as i32) | (32768)) =>
                    {
                        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn) });
                        'switch: {
                            match { input } {
                                __v if __v == ((anon_118_BUTTON_VAR_A as i32) | (32768)) => {
                                    (*varp) = ScenarioVarType_SCEN_VAR_A;
                                    (unsafe { GadgetClass::Turn_On(&raw mut varabtn) });
                                    break 'switch;
                                }
                                __v if __v == ((anon_118_BUTTON_VAR_B as i32) | (32768)) => {
                                    (*varp) = ScenarioVarType_SCEN_VAR_B;
                                    (unsafe { GadgetClass::Turn_On(&raw mut varbbtn) });
                                    break 'switch;
                                }
                                __v if __v == ((anon_118_BUTTON_VAR_C as i32) | (32768)) => {
                                    (*varp) = ScenarioVarType_SCEN_VAR_C;
                                    (unsafe { GadgetClass::Turn_On(&raw mut varcbtn) });
                                    break 'switch;
                                }
                                __v if __v == ((anon_118_BUTTON_VAR_D as i32) | (32768)) => {
                                    (*varp) = ScenarioVarType_SCEN_VAR_D;
                                    (unsafe { GadgetClass::Turn_On(&raw mut vardbtn) });
                                    break 'switch;
                                }
                                _ => {}
                            }
                        };
                        break 'switch;
                    }
                    __v if __v == ((anon_118_BUTTON_EAST as i32) | (32768))
                        || __v == ((anon_118_BUTTON_WEST as i32) | (32768)) =>
                    {
                        (unsafe { GadgetClass::Turn_Off(&raw mut westbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut eastbtn) });
                        'switch: {
                            match { input } {
                                __v if __v == ((anon_118_BUTTON_EAST as i32) | (32768)) => {
                                    (*dirp) = ScenarioDirType_SCEN_DIR_EAST;
                                    (unsafe { GadgetClass::Turn_On(&raw mut eastbtn) });
                                    break 'switch;
                                }
                                __v if __v == ((anon_118_BUTTON_WEST as i32) | (32768)) => {
                                    (*dirp) = ScenarioDirType_SCEN_DIR_WEST;
                                    (unsafe { GadgetClass::Turn_On(&raw mut westbtn) });
                                    break 'switch;
                                }
                                _ => {}
                            }
                        };
                        break 'switch;
                    }
                    __v if __v == ((anon_118_BUTTON_GDI as i32) | (32768))
                        || __v == ((anon_118_BUTTON_NOD as i32) | (32768))
                        || __v == ((anon_118_BUTTON_NEUTRAL as i32) | (32768))
                        || __v == ((anon_118_BUTTON_MPLAYER as i32) | (32768)) =>
                    {
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut neubtn) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn) });
                        'switch: {
                            match { input } {
                                __v if __v == ((anon_118_BUTTON_GDI as i32) | (32768)) => {
                                    (*playerp) = ScenarioPlayerType_SCEN_PLAYER_SPAIN;
                                    (unsafe { GadgetClass::Turn_On(&raw mut gdibtn) });
                                    break 'switch;
                                }
                                __v if __v == ((anon_118_BUTTON_NOD as i32) | (32768)) => {
                                    (*playerp) = ScenarioPlayerType_SCEN_PLAYER_GREECE;
                                    (unsafe { GadgetClass::Turn_On(&raw mut nodbtn) });
                                    break 'switch;
                                }
                                __v if __v == ((anon_118_BUTTON_NEUTRAL as i32) | (32768)) => {
                                    (*playerp) = ScenarioPlayerType_SCEN_PLAYER_USSR;
                                    (unsafe { GadgetClass::Turn_On(&raw mut neubtn) });
                                    break 'switch;
                                }
                                __v if __v == ((anon_118_BUTTON_MPLAYER as i32) | (32768)) => {
                                    (*playerp) = ScenarioPlayerType_SCEN_PLAYER_MPLAYER;
                                    (unsafe { GadgetClass::Turn_On(&raw mut playermbtn) });
                                    break 'switch;
                                }
                                _ => {}
                            }
                        };
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_118_BUTTON_OK as i32) | (32768)) => {
                        cancel = false;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_118_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == ((anon_118_BUTTON_SCENARIO as i32) | (32768)) => {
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_34)),
            )
        });
        (unsafe { Flag_To_Redraw_81(true) });
        (unsafe { MouseClass::Render(this) });
        if cancel {
            return (-1_i32);
        }
        (*scen_nump) = (unsafe { atoi_61((scen_buf.as_mut_ptr()).cast_const()) });
        return (0);
    }
}
pub type anon_117 = u32;
pub const anon_117_D_DIALOG_W: anon_117 = 200;
pub const anon_117_D_DIALOG_H: anon_117 = 164;
pub const anon_117_D_DIALOG_X: anon_117 = 60;
pub const anon_117_D_DIALOG_Y: anon_117 = 18;
pub const anon_117_D_DIALOG_CX: anon_117 = 160;
pub const anon_117_D_TXT8_H: anon_117 = 11;
pub const anon_117_D_MARGIN: anon_117 = 7;
pub const anon_117_D_SCEN_W: anon_117 = 45;
pub const anon_117_D_SCEN_H: anon_117 = 9;
pub const anon_117_D_SCEN_X: anon_117 = 165;
pub const anon_117_D_SCEN_Y: anon_117 = 43;
pub const anon_117_D_VARA_W: anon_117 = 13;
pub const anon_117_D_VARA_H: anon_117 = 9;
pub const anon_117_D_VARA_X: anon_117 = 128;
pub const anon_117_D_VARA_Y: anon_117 = 59;
pub const anon_117_D_VARB_W: anon_117 = 13;
pub const anon_117_D_VARB_H: anon_117 = 9;
pub const anon_117_D_VARB_X: anon_117 = 141;
pub const anon_117_D_VARB_Y: anon_117 = 59;
pub const anon_117_D_VARC_W: anon_117 = 13;
pub const anon_117_D_VARC_H: anon_117 = 9;
pub const anon_117_D_VARC_X: anon_117 = 154;
pub const anon_117_D_VARC_Y: anon_117 = 59;
pub const anon_117_D_VARD_W: anon_117 = 13;
pub const anon_117_D_VARD_H: anon_117 = 9;
pub const anon_117_D_VARD_X: anon_117 = 167;
pub const anon_117_D_VARD_Y: anon_117 = 59;
pub const anon_117_D_VARLOSE_W: anon_117 = 13;
pub const anon_117_D_VARLOSE_H: anon_117 = 9;
pub const anon_117_D_VARLOSE_X: anon_117 = 180;
pub const anon_117_D_VARLOSE_Y: anon_117 = 59;
pub const anon_117_D_EAST_W: anon_117 = 50;
pub const anon_117_D_EAST_H: anon_117 = 9;
pub const anon_117_D_EAST_X: anon_117 = 105;
pub const anon_117_D_EAST_Y: anon_117 = 75;
pub const anon_117_D_WEST_W: anon_117 = 50;
pub const anon_117_D_WEST_H: anon_117 = 9;
pub const anon_117_D_WEST_X: anon_117 = 165;
pub const anon_117_D_WEST_Y: anon_117 = 75;
pub const anon_117_D_GDI_W: anon_117 = 90;
pub const anon_117_D_GDI_H: anon_117 = 9;
pub const anon_117_D_GDI_X: anon_117 = 115;
pub const anon_117_D_GDI_Y: anon_117 = 91;
pub const anon_117_D_NOD_W: anon_117 = 90;
pub const anon_117_D_NOD_H: anon_117 = 9;
pub const anon_117_D_NOD_X: anon_117 = 115;
pub const anon_117_D_NOD_Y: anon_117 = 100;
pub const anon_117_D_NEU_W: anon_117 = 90;
pub const anon_117_D_NEU_H: anon_117 = 9;
pub const anon_117_D_NEU_X: anon_117 = 115;
pub const anon_117_D_NEU_Y: anon_117 = 109;
pub const anon_117_D_MPLAYER_W: anon_117 = 90;
pub const anon_117_D_MPLAYER_H: anon_117 = 9;
pub const anon_117_D_MPLAYER_X: anon_117 = 115;
pub const anon_117_D_MPLAYER_Y: anon_117 = 118;
pub const anon_117_D_OK_W: anon_117 = 45;
pub const anon_117_D_OK_H: anon_117 = 9;
pub const anon_117_D_OK_X: anon_117 = 110;
pub const anon_117_D_OK_Y: anon_117 = 151;
pub const anon_117_D_CANCEL_W: anon_117 = 45;
pub const anon_117_D_CANCEL_H: anon_117 = 9;
pub const anon_117_D_CANCEL_X: anon_117 = 165;
pub const anon_117_D_CANCEL_Y: anon_117 = 151;
pub type anon_118 = u32;
pub const anon_118_BUTTON_GDI: anon_118 = 100;
pub const anon_118_BUTTON_NOD: anon_118 = 101;
pub const anon_118_BUTTON_NEUTRAL: anon_118 = 102;
pub const anon_118_BUTTON_MPLAYER: anon_118 = 103;
pub const anon_118_BUTTON_EAST: anon_118 = 104;
pub const anon_118_BUTTON_WEST: anon_118 = 105;
pub const anon_118_BUTTON_OK: anon_118 = 106;
pub const anon_118_BUTTON_CANCEL: anon_118 = 107;
pub const anon_118_BUTTON_SCENARIO: anon_118 = 108;
pub const anon_118_BUTTON_VAR_A: anon_118 = 109;
pub const anon_118_BUTTON_VAR_B: anon_118 = 110;
pub const anon_118_BUTTON_VAR_C: anon_118 = 111;
pub const anon_118_BUTTON_VAR_D: anon_118 = 112;
impl MapEditClass {
    pub unsafe fn Size_Map(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> i32 {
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
        let mut txt_x: i32 = 0_i32;
        let mut txt_y: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        let mut color: i32 = 0_i32;
        let mut occupier: *mut ObjectClass = std::ptr::null_mut();
        let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_121_BUTTON_OK as i32),
                100,
                32,
                (anon_120_D_OK_X as i32),
                (anon_120_D_OK_Y as i32),
                (anon_120_D_OK_W as i32),
                (anon_120_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_121_BUTTON_CANCEL as i32),
                101,
                32,
                (anon_120_D_CANCEL_X as i32),
                (anon_120_D_CANCEL_Y as i32),
                (anon_120_D_CANCEL_W as i32),
                (anon_120_D_CANCEL_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_70((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_36)))
        });
        if ((x) == (-1_i32)) {
            map_x1 = (((anon_120_D_BORD_X1 as i32) + (((128) - (w)) / (2))) + (1));
        } else {
            map_x1 = (((anon_120_D_BORD_X1 as i32) + (x)) + (1));
        }
        if ((y) == (-1_i32)) {
            map_y1 = (((anon_120_D_BORD_Y1 as i32) + (((128) - (h)) / (2))) + (1));
        } else {
            map_y1 = (((anon_120_D_BORD_Y1 as i32) + (y)) + (1));
        }
        map_x2 = (((map_x1) + (w)) - (1));
        map_y2 = (((map_y1) + (h)) - (1));
        commands = (&mut okbtn as *mut TextButtonClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        display = RedrawType_REDRAW_ALL;
        let mut process: bool = true;
        'loop_: while process {
            (unsafe { Call_Back_80() });
            if (display != 0) {
                (unsafe { Hide_Mouse_78() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_75(
                            (anon_120_D_DIALOG_X as i32),
                            (anon_120_D_DIALOG_Y as i32),
                            (anon_120_D_DIALOG_W as i32),
                            (anon_120_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_76(
                            102,
                            (anon_120_D_DIALOG_X as i32),
                            (anon_120_D_DIALOG_Y as i32),
                            (anon_120_D_DIALOG_W as i32),
                        )
                    });
                    if (unsafe {
                        GraphicViewPortClass::Lock(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_35,
                            ))),
                        )
                    }) {
                        (unsafe {
                            GraphicViewPortClass::Draw_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_35,
                                ))),
                                (anon_120_D_BORD_X1 as i32),
                                (anon_120_D_BORD_Y1 as i32),
                                (anon_120_D_BORD_X2 as i32),
                                (anon_120_D_BORD_Y2 as i32),
                                (*scheme).Shadow,
                            )
                        });
                        txt_x = ((anon_120_D_BORD_X2 as i32) + (15));
                        txt_y = (anon_120_D_BORD_Y1 as i32);
                        (unsafe {
                            Plain_Text_Print_74(
                                c"Clear Terrain".as_ptr(),
                                txt_x,
                                txt_y,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GroundColor_18))
                                    [(LandTypeEnum_LAND_CLEAR) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print_74(
                                c"Water".as_ptr(),
                                txt_x,
                                txt_y,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GroundColor_18))
                                    [(LandTypeEnum_LAND_WATER) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print_74(
                                c"Tiberium".as_ptr(),
                                txt_x,
                                txt_y,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GroundColor_18))
                                    [(LandTypeEnum_LAND_TIBERIUM) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print_74(
                                c"Rock".as_ptr(),
                                txt_x,
                                txt_y,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GroundColor_18))
                                    [(LandTypeEnum_LAND_ROCK) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print_74(
                                c"Wall".as_ptr(),
                                txt_x,
                                txt_y,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GroundColor_18))
                                    [(LandTypeEnum_LAND_WALL) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print_74(
                                c"Beach".as_ptr(),
                                txt_x,
                                txt_y,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GroundColor_18))
                                    [(LandTypeEnum_LAND_BEACH) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print_74(
                                c"Rough".as_ptr(),
                                txt_x,
                                txt_y,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GroundColor_18))
                                    [(LandTypeEnum_LAND_ROUGH) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print_74(
                                c"River".as_ptr(),
                                txt_x,
                                txt_y,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GroundColor_18))
                                    [(LandTypeEnum_LAND_RIVER) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print_74(
                                c"Terrain Object".as_ptr(),
                                txt_x,
                                txt_y,
                                9,
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print_74(
                                c"Starting Cell".as_ptr(),
                                txt_x,
                                txt_y,
                                15,
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_x =
                            ((anon_120_D_DIALOG_X as i32) + ((anon_120_D_DIALOG_W as i32) / (8)));
                        txt_y = ((((anon_120_D_DIALOG_Y as i32) + (anon_120_D_DIALOG_H as i32))
                            - (anon_120_D_OK_H as i32))
                            - (43));
                        (unsafe {
                            Fancy_Text_Print_72(
                                c"  X".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_72(
                                c"  Y".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_72(
                                c" Width".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_72(
                                c" Height".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                            )
                        });
                        (unsafe {
                            GraphicViewPortClass::Unlock(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_35,
                                ))),
                            )
                        });
                    }
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*commands)) });
                }
                if ((display as i32) >= (RedrawType_REDRAW_MAP as i32)) {
                    if (unsafe {
                        GraphicViewPortClass::Lock(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_35,
                            ))),
                        )
                    }) {
                        (unsafe {
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_35,
                                ))),
                                ((anon_120_D_BORD_X1 as i32) + (1)),
                                ((anon_120_D_BORD_Y1 as i32) + (1)),
                                ((anon_120_D_BORD_X2 as i32) - (1)),
                                ((anon_120_D_BORD_Y2 as i32) - (1)),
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
                                    color = (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GroundColor_18,
                                    ))[(unsafe {
                                        CellClass::Land_Type(
                                            &raw mut (*(unsafe {
                                                MapClass::operator_index(&raw mut (*this), cell)
                                            })),
                                        )
                                    }) as usize];
                                    (unsafe {
                                        let _x: i32 = (((anon_120_D_BORD_X1 as i32)
                                            + (unsafe { Cell_X_1(cell) }))
                                            + (1));
                                        let _y: i32 = (((anon_120_D_BORD_Y1 as i32)
                                            + (unsafe { Cell_Y_2(cell) }))
                                            + (1));
                                        GraphicViewPortClass::Put_Pixel(
                                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut LogicPage_35,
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
                            GraphicViewPortClass::Draw_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_35,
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
                                                &mut *&raw mut LogicPage_35,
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
                                                &mut *&raw mut LogicPage_35,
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
                                                &mut *&raw mut LogicPage_35,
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
                                                &mut *&raw mut LogicPage_35,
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
                                                &mut *&raw mut LogicPage_35,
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
                                                &mut *&raw mut LogicPage_35,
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
                                                &mut *&raw mut LogicPage_35,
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
                                                &mut *&raw mut LogicPage_35,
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
                                                &mut *&raw mut LogicPage_35,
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
                                            ObjectClass::Owner(
                                                &raw const (*(occupier).cast_const()),
                                            )
                                        }) != (anon_10_HOUSE_NONE as i32))
                                    {
                                        color = (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ColorRemaps_27,
                                        ))[((*(unsafe {
                                            HouseClass::As_Pointer(
                                                (unsafe {
                                                    ObjectClass::Owner(
                                                        &raw const (*(occupier).cast_const()),
                                                    )
                                                }),
                                            )
                                        }))
                                        .RemapColor)
                                            as usize]
                                            .Color;
                                    }
                                    (unsafe {
                                        let _x: i32 = (((anon_120_D_BORD_X1 as i32)
                                            + (unsafe { Cell_X_1(cell) }))
                                            + (1));
                                        let _y: i32 = (((anon_120_D_BORD_Y1 as i32)
                                            + (unsafe { Cell_Y_2(cell) }))
                                            + (1));
                                        GraphicViewPortClass::Put_Pixel(
                                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut LogicPage_35,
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
                            let _x: i32 = (((anon_120_D_BORD_X1 as i32)
                                + (unsafe {
                                    Cell_X_1(
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
                                            .Waypoint[(98) as usize],
                                    )
                                }))
                                + (1));
                            let _y: i32 = (((anon_120_D_BORD_Y1 as i32)
                                + (unsafe {
                                    Cell_Y_2(
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
                                            .Waypoint[(98) as usize],
                                    )
                                }))
                                + (1));
                            GraphicViewPortClass::Put_Pixel(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_35,
                                ))),
                                _x,
                                _y,
                                15,
                            )
                        });
                        txt_x =
                            ((anon_120_D_DIALOG_X as i32) + ((anon_120_D_DIALOG_W as i32) / (8)));
                        txt_y = ((((anon_120_D_DIALOG_Y as i32) + (anon_120_D_DIALOG_H as i32))
                            - (anon_120_D_OK_H as i32))
                            - (32));
                        (unsafe {
                            Fancy_Text_Print_73(
                                c"%5d".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                                (((map_x1) - (anon_120_D_BORD_X1 as i32)) - (1)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_73(
                                c"%5d".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                                (((map_y1) - (anon_120_D_BORD_Y1 as i32)) - (1)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_73(
                                c"%5d".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                                (((map_x2) - (map_x1)) + (1)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_73(
                                c"%5d".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                                (((map_y2) - (map_y1)) + (1)),
                            )
                        });
                        (unsafe {
                            GraphicViewPortClass::Unlock(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_35,
                                ))),
                            )
                        });
                    }
                }
                (unsafe { Show_Mouse_79() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            if ((grabbed) == (0)) {
                'switch: {
                    match { input } {
                        __v if __v == (13) || __v == ((anon_121_BUTTON_OK as i32) | (32768)) => {
                            cancel = false;
                            process = false;
                            break 'switch;
                        }
                        __v if __v == (27)
                            || __v == ((anon_121_BUTTON_CANCEL as i32) | (32768)) =>
                        {
                            cancel = true;
                            process = false;
                            break 'switch;
                        }
                        __v if __v == 513 => {
                            delta1 = (((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_37,
                            )))
                            .MouseQX)
                                - (map_x1))
                                .abs();
                            delta2 = (((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_37,
                            )))
                            .MouseQY)
                                - (map_y1))
                                .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 1;
                                mx = (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_37,
                                )))
                                .MouseQX;
                                my = (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_37,
                                )))
                                .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 = (((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_37,
                            )))
                            .MouseQX)
                                - (map_x2))
                                .abs();
                            delta2 = (((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_37,
                            )))
                            .MouseQY)
                                - (map_y1))
                                .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 2;
                                mx = (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_37,
                                )))
                                .MouseQX;
                                my = (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_37,
                                )))
                                .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 = (((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_37,
                            )))
                            .MouseQX)
                                - (map_x2))
                                .abs();
                            delta2 = (((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_37,
                            )))
                            .MouseQY)
                                - (map_y2))
                                .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 3;
                                mx = (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_37,
                                )))
                                .MouseQX;
                                my = (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_37,
                                )))
                                .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 = (((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_37,
                            )))
                            .MouseQX)
                                - (map_x1))
                                .abs();
                            delta2 = (((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_37,
                            )))
                            .MouseQY)
                                - (map_y2))
                                .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 4;
                                mx = (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_37,
                                )))
                                .MouseQX;
                                my = (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_37,
                                )))
                                .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 = (((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_37,
                            )))
                            .MouseQX)
                                - (((map_x1) + (map_x2)) / (2)))
                                .abs();
                            delta2 = (((*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_37,
                            )))
                            .MouseQY)
                                - (((map_y1) + (map_y2)) / (2)))
                                .abs();
                            if ((delta1) < (((map_x2) - (map_x1)) / (4)))
                                && ((delta2) < (((map_y2) - (map_y1)) / (4)))
                            {
                                grabbed = 5;
                                mx = (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_37,
                                )))
                                .MouseQX;
                                my = (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Keyboard_37,
                                )))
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
                            delta1 = ((unsafe { Get_Mouse_X_68() }) - (mx));
                            delta2 = ((unsafe { Get_Mouse_Y_69() }) - (my));
                            if ((delta1) == (0)) && ((delta2) == (0)) {
                                break 'switch;
                            }
                            if ((grabbed) == (1)) {
                                map_x1 += delta1;
                                if ((map_x1) > ((map_x2) - (2))) {
                                    map_x1 = ((map_x2) - (2));
                                } else {
                                    if ((map_x1) < ((anon_120_D_BORD_X1 as i32) + (2))) {
                                        map_x1 = ((anon_120_D_BORD_X1 as i32) + (2));
                                    }
                                }
                                map_y1 += delta2;
                                if ((map_y1) > ((map_y2) - (2))) {
                                    map_y1 = ((map_y2) - (2));
                                } else {
                                    if ((map_y1) < ((anon_120_D_BORD_Y1 as i32) + (2))) {
                                        map_y1 = ((anon_120_D_BORD_Y1 as i32) + (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X_68() });
                                my = (unsafe { Get_Mouse_Y_69() });
                            }
                            if ((grabbed) == (2)) {
                                map_x2 += delta1;
                                if ((map_x2) < ((map_x1) + (2))) {
                                    map_x2 = ((map_x1) + (2));
                                } else {
                                    if ((map_x2) > ((anon_120_D_BORD_X2 as i32) - (2))) {
                                        map_x2 = ((anon_120_D_BORD_X2 as i32) - (2));
                                    }
                                }
                                map_y1 += delta2;
                                if ((map_y1) > ((map_y2) - (2))) {
                                    map_y1 = ((map_y2) - (2));
                                } else {
                                    if ((map_y1) < ((anon_120_D_BORD_Y1 as i32) + (2))) {
                                        map_y1 = ((anon_120_D_BORD_Y1 as i32) + (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X_68() });
                                my = (unsafe { Get_Mouse_Y_69() });
                            }
                            if ((grabbed) == (3)) {
                                map_x2 += delta1;
                                if ((map_x2) < ((map_x1) + (2))) {
                                    map_x2 = ((map_x1) + (2));
                                } else {
                                    if ((map_x2) > ((anon_120_D_BORD_X2 as i32) - (2))) {
                                        map_x2 = ((anon_120_D_BORD_X2 as i32) - (2));
                                    }
                                }
                                map_y2 += delta2;
                                if ((map_y2) < ((map_y1) + (2))) {
                                    map_y2 = ((map_y1) + (2));
                                } else {
                                    if ((map_y2) > ((anon_120_D_BORD_Y2 as i32) - (2))) {
                                        map_y2 = ((anon_120_D_BORD_Y2 as i32) - (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X_68() });
                                my = (unsafe { Get_Mouse_Y_69() });
                            }
                            if ((grabbed) == (4)) {
                                map_x1 += delta1;
                                if ((map_x1) > ((map_x2) - (2))) {
                                    map_x1 = ((map_x2) - (2));
                                } else {
                                    if ((map_x1) < ((anon_120_D_BORD_X1 as i32) + (2))) {
                                        map_x1 = ((anon_120_D_BORD_X1 as i32) + (2));
                                    }
                                }
                                map_y2 += delta2;
                                if ((map_y2) < ((map_y1) + (2))) {
                                    map_y2 = ((map_y1) + (2));
                                } else {
                                    if ((map_y2) > ((anon_120_D_BORD_Y2 as i32) - (2))) {
                                        map_y2 = ((anon_120_D_BORD_Y2 as i32) - (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X_68() });
                                my = (unsafe { Get_Mouse_Y_69() });
                            }
                            if ((grabbed) == (5)) {
                                if (((map_x1) + (delta1)) > ((anon_120_D_BORD_X1 as i32) + (1)))
                                    && (((map_x2) + (delta1)) < ((anon_120_D_BORD_X2 as i32) - (1)))
                                {
                                    map_x1 += delta1;
                                    map_x2 += delta1;
                                }
                                if (((map_y1) + (delta2)) > ((anon_120_D_BORD_Y1 as i32) + (1)))
                                    && (((map_y2) + (delta2)) < ((anon_120_D_BORD_Y2 as i32) - (1)))
                                {
                                    map_y1 += delta2;
                                    map_y2 += delta2;
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X_68() });
                                my = (unsafe { Get_Mouse_Y_69() });
                            }
                            break 'switch;
                        }
                    }
                };
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_34)),
            )
        });
        (unsafe { Flag_To_Redraw_81(true) });
        (unsafe { MouseClass::Render(this) });
        if cancel {
            return (-1_i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_41)) =
            (((map_x1) - (anon_120_D_BORD_X1 as i32)) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_42)) =
            (((map_y1) - (anon_120_D_BORD_Y1 as i32)) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_43)) =
            (((map_x2) - (map_x1)) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_44)) =
            (((map_y2) - (map_y1)) + (1));
        if ((unsafe {
            Cell_X_1(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(98) as usize],
            )
        }) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_41)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(98) as usize] = (unsafe {
                XY_Cell_0(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_41)),
                    (unsafe {
                        Cell_Y_2(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint
                                [(98) as usize],
                        )
                    }),
                )
            });
        }
        if ((unsafe {
            Cell_X_1(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(98) as usize],
            )
        }) > (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_41))
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_43)))
            - (1)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(98) as usize] = (unsafe {
                XY_Cell_0(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_41))
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_43)))
                        - (1)),
                    (unsafe {
                        Cell_Y_2(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint
                                [(98) as usize],
                        )
                    }),
                )
            });
        }
        if ((unsafe {
            Cell_Y_2(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(98) as usize],
            )
        }) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_42)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(98) as usize] = (unsafe {
                XY_Cell_0(
                    (unsafe {
                        Cell_X_1(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint
                                [(98) as usize],
                        )
                    }),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_42)),
                )
            });
        }
        if ((unsafe {
            Cell_Y_2(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(98) as usize],
            )
        }) > (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_42))
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_44)))
            - (1)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint[(98) as usize] = (unsafe {
                XY_Cell_0(
                    (unsafe {
                        Cell_X_1(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Waypoint
                                [(98) as usize],
                        )
                    }),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_42))
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_44)))
                        - (1)),
                )
            });
        }
        return (0);
    }
}
pub type anon_120 = u32;
pub const anon_120_D_DIALOG_W: anon_120 = 350;
pub const anon_120_D_DIALOG_H: anon_120 = 225;
pub const anon_120_D_DIALOG_X: anon_120 = 0;
pub const anon_120_D_DIALOG_Y: anon_120 = 0;
pub const anon_120_D_TXT8_H: anon_120 = 11;
pub const anon_120_D_MARGIN: anon_120 = 7;
pub const anon_120_D_BORD_X1: anon_120 = 45;
pub const anon_120_D_BORD_Y1: anon_120 = 25;
pub const anon_120_D_BORD_X2: anon_120 = 174;
pub const anon_120_D_BORD_Y2: anon_120 = 154;
pub const anon_120_D_OK_W: anon_120 = 45;
pub const anon_120_D_OK_H: anon_120 = 9;
pub const anon_120_D_OK_X: anon_120 = 45;
pub const anon_120_D_OK_Y: anon_120 = 199;
pub const anon_120_D_CANCEL_W: anon_120 = 45;
pub const anon_120_D_CANCEL_H: anon_120 = 9;
pub const anon_120_D_CANCEL_X: anon_120 = 270;
pub const anon_120_D_CANCEL_Y: anon_120 = 199;
pub type anon_121 = u32;
pub const anon_121_BUTTON_OK: anon_121 = 100;
pub const anon_121_BUTTON_CANCEL: anon_121 = 101;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_MAP: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
impl MapEditClass {
    pub unsafe fn Scenario_Dialog(this: *mut Self) -> i32 {
        let mut orig_theater: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Theater;
        let mut house: i32 =
            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).Class).House;
        let mut newhouse: i32 = house;
        let mut hdata: [HouseStaticClass; 14] = std::array::from_fn::<_, 14, _>(|_| {
            let mut __v: HouseStaticClass = <HouseStaticClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        });
        {
            let mut h: i32 = (anon_10_HOUSE_FIRST as i32);
            'loop_: while ((h) < (anon_10_HOUSE_COUNT as i32)) {
                'for_body: {
                    let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(h) });
                    if !(hptr).is_null() {
                        hdata[(h) as usize] = (*hptr).Control;
                    }
                }
                h.postfix_inc();
            }
        };
        (unsafe {
            Set_Logic_Page_70((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_36)))
        });
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut theatertext: [libc::c_char; 45] = [0 as libc::c_char; 45];
        object_unsafe!(
            theaterbtn,
            DropListClass(
                (anon_123_LIST_THEATER as i32),
                theatertext.as_mut_ptr(),
                (((::std::mem::size_of::<[libc::c_char; 45]>() as usize).wrapping_sub(1_usize))
                    as i32),
                ((16) | (64)),
                ((anon_122_D_DIALOG_X as i32) + ((15) * (1))),
                ((anon_122_D_DIALOG_Y as i32) + (30)),
                65,
                ((8) * (5)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        {
            let mut t: i32 = (anon_11_THEATER_FIRST as i32);
            'loop_: while ((t) < (anon_11_THEATER_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        DropListClass::Add_Item(
                            &raw mut theaterbtn,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_19))
                                [(t) as usize]
                                .Name
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                }
                t.postfix_inc();
            }
        }
        (unsafe { DropListClass::Set_Selected_Index(&raw mut theaterbtn, orig_theater) });
        let mut description: [libc::c_char; 44] = [0 as libc::c_char; 44];
        (unsafe {
            strcpy_116(
                description.as_mut_ptr(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
                    .Description
                    .as_mut_ptr())
                .cast_const(),
            )
        });
        object_unsafe!(
            desc,
            EditClass::construct_2(
                (anon_123_BUTTON_DESCRIPTION as i32),
                description.as_mut_ptr(),
                (::std::mem::size_of::<[libc::c_char; 44]>() as i32),
                ((16) | (64)),
                (((theaterbtn.X) + (theaterbtn.Width)) + (15)),
                theaterbtn.Y,
                160
            )
        );
        object_unsafe!(
            inherit,
            CheckBoxClass(
                (anon_123_BUTTON_INHERIT as i32),
                ((((theaterbtn.X) + (theaterbtn.Width)) + (15)) + (250)),
                theaterbtn.Y
            )
        );
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsToInherit {
            (unsafe { CheckBoxClass::Turn_On(&raw mut inherit) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut inherit) });
        }
        object_unsafe!(
            record,
            CheckBoxClass(
                (anon_123_BUTTON_RECORD as i32),
                inherit.X,
                ((inherit.Y) + (8))
            )
        );
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsToCarryOver {
            (unsafe { CheckBoxClass::Turn_On(&raw mut record) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut record) });
        }
        object_unsafe!(
            tanya,
            CheckBoxClass((anon_123_BUTTON_EVAC as i32), record.X, ((record.Y) + (8)))
        );
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsTanyaEvac {
            (unsafe { CheckBoxClass::Turn_On(&raw mut tanya) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut tanya) });
        }
        object_unsafe!(
            endofgame,
            CheckBoxClass(
                (anon_123_BUTTON_ENDOFGAME as i32),
                tanya.X,
                ((tanya.Y) + (8))
            )
        );
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsEndOfGame {
            (unsafe { CheckBoxClass::Turn_On(&raw mut endofgame) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut endofgame) });
        }
        object_unsafe!(
            timercarry,
            CheckBoxClass(
                (anon_123_BUTTON_TIMER as i32),
                endofgame.X,
                ((endofgame.Y) + (8))
            )
        );
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsInheritTimer {
            (unsafe { CheckBoxClass::Turn_On(&raw mut timercarry) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut timercarry) });
        }
        object_unsafe!(
            nospyplane,
            CheckBoxClass(
                (anon_123_BUTTON_NOSPYPLANE as i32),
                timercarry.X,
                ((timercarry.Y) + (8))
            )
        );
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsNoSpyPlane {
            (unsafe { CheckBoxClass::Turn_On(&raw mut nospyplane) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut nospyplane) });
        }
        object_unsafe!(
            skipscore,
            CheckBoxClass(
                (anon_123_BUTTON_SKIPSCORE as i32),
                nospyplane.X,
                ((nospyplane.Y) + (8))
            )
        );
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsSkipScore {
            (unsafe { CheckBoxClass::Turn_On(&raw mut skipscore) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut skipscore) });
        }
        object_unsafe!(
            nomapsel,
            CheckBoxClass(
                (anon_123_BUTTON_NOMAPSEL as i32),
                skipscore.X,
                ((skipscore.Y) + (8))
            )
        );
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsNoMapSel {
            (unsafe { CheckBoxClass::Turn_On(&raw mut nomapsel) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut nomapsel) });
        }
        object_unsafe!(
            onetime,
            CheckBoxClass(
                (anon_123_BUTTON_ONETIME as i32),
                nomapsel.X,
                ((nomapsel.Y) + (8))
            )
        );
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsOneTimeOnly {
            (unsafe { CheckBoxClass::Turn_On(&raw mut onetime) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut onetime) });
        }
        object_unsafe!(
            truckcrate,
            CheckBoxClass(
                (anon_123_BUTTON_TRUCKCRATE as i32),
                onetime.X,
                ((onetime.Y) + (8))
            )
        );
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsTruckCrate {
            (unsafe { CheckBoxClass::Turn_On(&raw mut truckcrate) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut truckcrate) });
        }
        object_unsafe!(
            moneytib,
            CheckBoxClass(
                (anon_123_BUTTON_MONEYTIB as i32),
                truckcrate.X,
                ((truckcrate.Y) + (8))
            )
        );
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsMoneyTiberium {
            (unsafe { CheckBoxClass::Turn_On(&raw mut moneytib) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut moneytib) });
        }
        let mut introtext: [libc::c_char; 17] = [(0 as libc::c_char); 17];
        object_unsafe!(
            intro,
            DropListClass(
                (anon_123_BUTTON_INTRO as i32),
                introtext.as_mut_ptr(),
                (::std::mem::size_of::<[libc::c_char; 17]>() as i32),
                ((16) | (64)),
                theaterbtn.X,
                (((theaterbtn.Y) + (theaterbtn.Height)) + (24)),
                50,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        (unsafe { DropListClass::Add_Item(&raw mut intro, c"<none>".as_ptr()) });
        {
            let mut v: i32 = (anon_13_VQ_FIRST as i32);
            'loop_: while ((v) < (anon_13_VQ_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        DropListClass::Add_Item(
                            &raw mut intro,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_14))
                                [(v) as usize],
                        )
                    });
                }
                v.postfix_inc();
            }
        }
        (unsafe {
            DropListClass::Set_Selected_Index(
                &raw mut intro,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IntroMovie as i32)
                    + (1)),
            )
        });
        let mut brieftext: [libc::c_char; 17] = [(0 as libc::c_char); 17];
        object_unsafe!(
            briefing,
            DropListClass(
                (anon_123_BUTTON_BRIEFING as i32),
                brieftext.as_mut_ptr(),
                (::std::mem::size_of::<[libc::c_char; 17]>() as i32),
                ((16) | (64)),
                (((intro.X) + (intro.Width)) + (10)),
                intro.Y,
                50,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        (unsafe { DropListClass::Add_Item(&raw mut briefing, c"<none>".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)) = (anon_13_VQ_FIRST as i32);
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut v_38))
            < (anon_13_VQ_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    DropListClass::Add_Item(
                        &raw mut briefing,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_14))
                            [(*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)) as usize],
                    )
                });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)).postfix_inc();
        }
        (unsafe {
            DropListClass::Set_Selected_Index(
                &raw mut briefing,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).BriefMovie as i32)
                    + (1)),
            )
        });
        let mut actiontext: [libc::c_char; 17] = [(0 as libc::c_char); 17];
        object_unsafe!(
            action,
            DropListClass(
                (anon_123_BUTTON_ACTION as i32),
                actiontext.as_mut_ptr(),
                (::std::mem::size_of::<[libc::c_char; 17]>() as i32),
                ((16) | (64)),
                (((briefing.X) + (briefing.Width)) + (10)),
                briefing.Y,
                50,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        (unsafe { DropListClass::Add_Item(&raw mut action, c"<none>".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)) = (anon_13_VQ_FIRST as i32);
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut v_38))
            < (anon_13_VQ_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    DropListClass::Add_Item(
                        &raw mut action,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_14))
                            [(*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)) as usize],
                    )
                });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)).postfix_inc();
        }
        (unsafe {
            DropListClass::Set_Selected_Index(
                &raw mut action,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).ActionMovie as i32)
                    + (1)),
            )
        });
        let mut wintext: [libc::c_char; 17] = [(0 as libc::c_char); 17];
        object_unsafe!(
            win,
            DropListClass(
                (anon_123_BUTTON_WIN as i32),
                wintext.as_mut_ptr(),
                (::std::mem::size_of::<[libc::c_char; 17]>() as i32),
                ((16) | (64)),
                (((action.X) + (action.Width)) + (10)),
                action.Y,
                50,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        (unsafe { DropListClass::Add_Item(&raw mut win, c"<none>".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)) = (anon_13_VQ_FIRST as i32);
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut v_38))
            < (anon_13_VQ_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    DropListClass::Add_Item(
                        &raw mut win,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_14))
                            [(*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)) as usize],
                    )
                });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)).postfix_inc();
        }
        (unsafe {
            DropListClass::Set_Selected_Index(
                &raw mut win,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).WinMovie as i32) + (1)),
            )
        });
        let mut losetext: [libc::c_char; 17] = [(0 as libc::c_char); 17];
        object_unsafe!(
            lose,
            DropListClass(
                (anon_123_BUTTON_LOSE as i32),
                losetext.as_mut_ptr(),
                (::std::mem::size_of::<[libc::c_char; 17]>() as i32),
                ((16) | (64)),
                (((win.X) + (win.Width)) + (10)),
                win.Y,
                50,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        (unsafe { DropListClass::Add_Item(&raw mut lose, c"<none>".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)) = (anon_13_VQ_FIRST as i32);
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut v_38))
            < (anon_13_VQ_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    DropListClass::Add_Item(
                        &raw mut lose,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_14))
                            [(*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)) as usize],
                    )
                });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v_38)).postfix_inc();
        }
        (unsafe {
            DropListClass::Set_Selected_Index(
                &raw mut lose,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).LoseMovie as i32)
                    + (1)),
            )
        });
        object_unsafe!(
            housebtn,
            ListClass(
                (anon_123_BUTTON_HOUSE as i32),
                ((anon_122_D_DIALOG_X as i32) + ((15) * (1))),
                ((anon_122_D_DIALOG_Y as i32) + (105)),
                55,
                ((7) * (10)),
                ((16) | (64)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)) = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut h_39))
            < (anon_10_HOUSE_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    ListClass::Add_Item(
                        &raw mut housebtn,
                        (*(unsafe {
                            HouseTypeClass::As_Reference(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)),
                            )
                        }))
                        .IniName
                        .as_ptr(),
                    )
                });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)).postfix_inc();
        }
        (unsafe {
            ListClass::Set_Selected_Index(
                &raw mut housebtn,
                (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).Class).House,
            )
        });
        let mut basetext: [libc::c_char; 35] = [(0 as libc::c_char); 35];
        object_unsafe!(
            basebtn,
            DropListClass(
                (anon_123_BUTTON_BASE as i32),
                basetext.as_mut_ptr(),
                (::std::mem::size_of::<[libc::c_char; 35]>() as i32),
                ((16) | (64)),
                ((anon_122_D_DIALOG_X as i32) + ((15) * (1))),
                ((anon_122_D_DIALOG_Y as i32) + (80)),
                65,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)) = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut h_39))
            < (anon_10_HOUSE_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    DropListClass::Add_Item(
                        &raw mut basebtn,
                        (*(unsafe {
                            HouseTypeClass::As_Reference(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)),
                            )
                        }))
                        .IniName
                        .as_ptr(),
                    )
                });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)).postfix_inc();
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Base_32)).House)
            != (anon_10_HOUSE_NONE as i32))
        {
            (unsafe {
                DropListClass::Set_Selected_Index(
                    &raw mut basebtn,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_32)).House,
                )
            });
        }
        let mut themetext: [libc::c_char; 65] = [(0 as libc::c_char); 65];
        object_unsafe!(
            themebtn,
            DropListClass(
                (anon_123_BUTTON_THEME as i32),
                themetext.as_mut_ptr(),
                (::std::mem::size_of::<[libc::c_char; 65]>() as i32),
                ((16) | (64)),
                (((basebtn.X) + (basebtn.Width)) + ((15) * (1))),
                basebtn.Y,
                85,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        (unsafe { DropListClass::Add_Item(&raw mut themebtn, c"<none>".as_ptr()) });
        {
            let mut th: i32 = (anon_15_THEME_FIRST as i32);
            'loop_: while ((th) < (anon_15_THEME_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        DropListClass::Add_Item(
                            &raw mut themebtn,
                            (unsafe {
                                ThemeClass::Full_Name(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Theme_20,
                                    )),
                                    th,
                                )
                            }),
                        )
                    });
                }
                th.postfix_inc();
            }
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).TransitTheme)
            != (anon_15_THEME_NONE as i32))
        {
            (unsafe {
                DropListClass::Set_Selected_Index(
                    &raw mut themebtn,
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).TransitTheme)
                        + (1)),
                )
            });
        } else {
            (unsafe { DropListClass::Set_Selected_Index(&raw mut themebtn, 0) });
        }
        object_unsafe!(
            techlevel,
            SliderClass(
                (anon_123_BUTTON_TECH as i32),
                (((housebtn.X) + (housebtn.Width)) + (15)),
                housebtn.Y,
                100,
                8
            )
        );
        (unsafe { SliderClass::Set_Maximum(&raw mut techlevel, 16) });
        let mut statictechbuff: [libc::c_char; 15] = [(0 as libc::c_char); 15];
        object_unsafe!(
            techstatic,
            StaticButtonClass(
                0,
                c"999".as_ptr(),
                ((16) | (64)),
                (((techlevel.X) + (techlevel.Width)) - (20)),
                ((techlevel.Y) - (7))
            )
        );
        object_unsafe!(
            creditbtn,
            SliderClass(
                (anon_123_BUTTON_CREDITS as i32),
                (((housebtn.X) + (housebtn.Width)) + (15)),
                ((techlevel.Y) + (20)),
                100,
                8
            )
        );
        (unsafe { SliderClass::Set_Maximum(&raw mut creditbtn, 201) });
        let mut staticcreditbuff: [libc::c_char; 15] = [(0 as libc::c_char); 15];
        object_unsafe!(
            creditstatic,
            StaticButtonClass(
                0,
                c"999999999".as_ptr(),
                ((16) | (64)),
                (((creditbtn.X) + (creditbtn.Width)) - (50)),
                ((creditbtn.Y) - (7))
            )
        );
        object_unsafe!(
            maxunit,
            SliderClass(
                (anon_123_BUTTON_MAXUNIT as i32),
                (((housebtn.X) + (housebtn.Width)) + (15)),
                ((creditbtn.Y) + (20)),
                100,
                8
            )
        );
        (unsafe { SliderClass::Set_Maximum(&raw mut maxunit, 501) });
        let mut staticmaxunitbuff: [libc::c_char; 15] = [(0 as libc::c_char); 15];
        object_unsafe!(
            maxunitstatic,
            StaticButtonClass(
                0,
                c"999999".as_ptr(),
                ((16) | (64)),
                (((maxunit.X) + (maxunit.Width)) - (30)),
                ((maxunit.Y) - (7))
            )
        );
        let mut sourcetext: [libc::c_char; 25] = [0 as libc::c_char; 25];
        object_unsafe!(
            sourcebtn,
            ListClass(
                (anon_123_BUTTON_SOURCE as i32),
                (((housebtn.X) + (housebtn.Width)) + (15)),
                ((maxunit.Y) + (20)),
                100,
                ((7) * (4)),
                ((16) | (64)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        {
            let mut source: i32 = (anon_16_SOURCE_FIRST as i32);
            'loop_: while ((source) <= (anon_16_SOURCE_WEST as i32)) {
                'for_body: {
                    (unsafe {
                        ListClass::Add_Item(
                            &raw mut sourcebtn,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SourceName_17))
                                [(source) as usize],
                        )
                    });
                }
                source.postfix_inc();
            }
        }
        object_unsafe!(
            smarties,
            SliderClass(
                (anon_123_BUTTON_SMARTIES as i32),
                sourcebtn.X,
                (((sourcebtn.Y) + (sourcebtn.Height)) + (15)),
                35,
                8
            )
        );
        (unsafe {
            SliderClass::Set_Maximum(
                &raw mut smarties,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_21)).MaxIQ) + (1)),
            )
        });
        let mut staticsmartiesbuff: [libc::c_char; 15] = [(0 as libc::c_char); 15];
        object_unsafe!(
            smartiesstatic,
            StaticButtonClass(
                0,
                c"9999".as_ptr(),
                ((16) | (64)),
                (((smarties.X) + (smarties.Width)) - (20)),
                ((smarties.Y) - (7))
            )
        );
        object_unsafe!(
            allies,
            CheckListClass(
                (anon_123_BUTTON_ALLIES as i32),
                (((techlevel.X) + (techlevel.Width)) + (5)),
                housebtn.Y,
                65,
                ((7) * (10)),
                ((16) | (64)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)) = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut h_39))
            < (anon_10_HOUSE_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    CheckListClass::Add_Item(
                        &raw mut allies,
                        (*(unsafe {
                            HouseTypeClass::As_Reference(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)),
                            )
                        }))
                        .IniName
                        .as_ptr(),
                    )
                });
                if (((hdata[(house) as usize].Allies as i64)
                    & ((1_i64) << (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39))))
                    != 0)
                {
                    (unsafe {
                        CheckListClass::Check_Item(
                            &raw mut allies,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)),
                            true,
                        )
                    });
                }
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)).postfix_inc();
        }
        (unsafe { CheckListClass::Set_Selected_Index(&raw mut allies, 0) });
        object_unsafe!(
            control,
            CheckListClass(
                (anon_123_BUTTON_CONTROL as i32),
                (((allies.X) + (allies.Width)) + (10)),
                housebtn.Y,
                65,
                ((7) * (10)),
                ((16) | (64)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)) = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut h_39))
            < (anon_10_HOUSE_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    CheckListClass::Add_Item(
                        &raw mut control,
                        (*(unsafe {
                            HouseTypeClass::As_Reference(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)),
                            )
                        }))
                        .IniName
                        .as_ptr(),
                    )
                });
                if (*(unsafe {
                    HouseClass::As_Pointer((*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)))
                }))
                .IsPlayerControl
                {
                    (unsafe {
                        CheckListClass::Check_Item(
                            &raw mut control,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)),
                            true,
                        )
                    });
                }
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)).postfix_inc();
        }
        (unsafe { CheckListClass::Set_Selected_Index(&raw mut control, 0) });
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_123_BUTTON_OK as i32),
                100,
                32,
                (anon_122_D_OK_X as i32),
                (anon_122_D_OK_Y as i32),
                (anon_122_D_OK_W as i32),
                (anon_122_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_123_BUTTON_CANCEL as i32),
                101,
                32,
                (anon_122_D_CANCEL_X as i32),
                (anon_122_D_CANCEL_Y as i32),
                (anon_122_D_CANCEL_W as i32),
                (anon_122_D_CANCEL_H as i32)
            )
        );
        commands = (&mut okbtn as *mut TextButtonClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut theaterbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut themebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut housebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut techlevel, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut techstatic, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut sourcebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut creditbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut creditstatic, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut maxunitstatic, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut moneytib, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut smartiesstatic, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut allies, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut control, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut maxunit, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nospyplane, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut skipscore, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nomapsel, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut onetime, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut inherit, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut timercarry, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut tanya, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut record, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut truckcrate, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut endofgame, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut briefing, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut intro, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut action, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut win, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut lose, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut basebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut smarties, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut desc, &mut (*commands)) });
        let mut housechange: bool = true;
        let mut display: bool = true;
        let mut process: bool = true;
        let mut cancel: bool = false;
        let mut dotext: bool = true;
        let mut fetch: bool = false;
        'loop_: while process {
            (unsafe { Call_Back_80() });
            if housechange {
                let mut hstatic: *mut HouseStaticClass =
                    (&mut hdata[(newhouse) as usize] as *mut HouseStaticClass);
                (unsafe {
                    SliderClass::Set_Value(
                        &raw mut creditbtn,
                        (((*hstatic).InitialCredits) / (100)),
                    )
                });
                (unsafe { SliderClass::Set_Value(&raw mut techlevel, (*hstatic).TechLevel) });
                (unsafe { ListClass::Set_Selected_Index(&raw mut sourcebtn, (*hstatic).Edge) });
                (unsafe {
                    SliderClass::Set_Value(
                        &raw mut maxunit,
                        (((*hstatic).MaxUnit) + ((*hstatic).MaxInfantry)),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)) =
                    (anon_10_HOUSE_FIRST as i32);
                'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut h_39))
                    < (anon_10_HOUSE_COUNT as i32))
                {
                    'for_body: {
                        (unsafe {
                            let _index: i32 =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39));
                            let _check: bool = ((((*hstatic).Allies as i64)
                                & ((1_i64)
                                    << (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39))))
                                != 0);
                            CheckListClass::Check_Item(&raw mut allies, _index, _check)
                        });
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)).postfix_inc();
                }
                (unsafe { SliderClass::Set_Value(&raw mut smarties, (*hstatic).IQ) });
                house = newhouse;
                housechange = false;
                display = true;
            }
            if display {
                (unsafe { Hide_Mouse_78() });
                (unsafe {
                    Dialog_Box_75(
                        (anon_122_D_DIALOG_X as i32),
                        (anon_122_D_DIALOG_Y as i32),
                        (anon_122_D_DIALOG_W as i32),
                        (anon_122_D_DIALOG_H as i32),
                    )
                });
                (unsafe {
                    Draw_Caption_76(
                        103,
                        (anon_122_D_DIALOG_X as i32),
                        (anon_122_D_DIALOG_Y as i32),
                        (anon_122_D_DIALOG_W as i32),
                    )
                });
                (unsafe {
                    let _x: i32 = techlevel.X;
                    let _y: i32 = ((techlevel.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Tech Level =".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = creditbtn.X;
                    let _y: i32 = ((creditbtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Credits =".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = maxunit.X;
                    let _y: i32 = ((maxunit.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Unit Max =".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = smarties.X;
                    let _y: i32 = ((smarties.Y) - (7));
                    Fancy_Text_Print_72(
                        c"IQ =".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = basebtn.X;
                    let _y: i32 = ((basebtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Prebuild Base:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = theaterbtn.X;
                    let _y: i32 = ((theaterbtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Theater:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = desc.X;
                    let _y: i32 = ((desc.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Scenario Name:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = housebtn.X;
                    let _y: i32 = ((housebtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Country:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = sourcebtn.X;
                    let _y: i32 = ((sourcebtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Home Edge:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = allies.X;
                    let _y: i32 = ((allies.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Allies:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = control.X;
                    let _y: i32 = ((control.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Plyr Control:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = themebtn.X;
                    let _y: i32 = ((themebtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Theme:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = intro.X;
                    let _y: i32 = ((intro.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Intro:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = briefing.X;
                    let _y: i32 = ((briefing.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Briefing:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = action.X;
                    let _y: i32 = ((action.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Action:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = win.X;
                    let _y: i32 = ((win.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Win:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = lose.X;
                    let _y: i32 = ((lose.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Lose:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((record.X) + (10));
                    let _y: i32 = record.Y;
                    Fancy_Text_Print_72(
                        c"Store scenario?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((inherit.X) + (10));
                    let _y: i32 = inherit.Y;
                    Fancy_Text_Print_72(
                        c"Inherit stored scenario?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((tanya.X) + (10));
                    let _y: i32 = tanya.Y;
                    Fancy_Text_Print_72(
                        c"Auto evac. Tanya (civilian)?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((endofgame.X) + (10));
                    let _y: i32 = endofgame.Y;
                    Fancy_Text_Print_72(
                        c"Last mission of game?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((timercarry.X) + (10));
                    let _y: i32 = timercarry.Y;
                    Fancy_Text_Print_72(
                        c"Inherit mission timer from last scenario?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((nospyplane.X) + (10));
                    let _y: i32 = nospyplane.Y;
                    Fancy_Text_Print_72(
                        c"Disable spy plane?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((skipscore.X) + (10));
                    let _y: i32 = skipscore.Y;
                    Fancy_Text_Print_72(
                        c"Skip the score screen?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((nomapsel.X) + (10));
                    let _y: i32 = nomapsel.Y;
                    Fancy_Text_Print_72(
                        c"No map selection (force var \'B\')?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((onetime.X) + (10));
                    let _y: i32 = onetime.Y;
                    Fancy_Text_Print_72(
                        c"Return to main menu after scenario finishes?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((truckcrate.X) + (10));
                    let _y: i32 = truckcrate.Y;
                    Fancy_Text_Print_72(
                        c"Truck carries wood crate?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((moneytib.X) + (10));
                    let _y: i32 = moneytib.Y;
                    Fancy_Text_Print_72(
                        c"Initial money is transferred to silos?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe { DropListClass::Collapse(&raw mut theaterbtn) });
                (unsafe { DropListClass::Collapse(&raw mut themebtn) });
                (unsafe { DropListClass::Collapse(&raw mut intro) });
                (unsafe { DropListClass::Collapse(&raw mut briefing) });
                (unsafe { DropListClass::Collapse(&raw mut action) });
                (unsafe { DropListClass::Collapse(&raw mut win) });
                (unsafe { DropListClass::Collapse(&raw mut lose) });
                (unsafe { DropListClass::Collapse(&raw mut basebtn) });
                (unsafe { GadgetClass::Draw_All_8(&raw mut (*commands), true) });
                (unsafe { Show_Mouse_79() });
                display = false;
                dotext = true;
            }
            if dotext {
                dotext = false;
                (unsafe { Hide_Mouse_78() });
                (unsafe {
                    sprintf_119(
                        statictechbuff.as_mut_ptr(),
                        c"%2d".as_ptr(),
                        Box::new([(unsafe { SliderClass::Get_Value(&raw mut techlevel) }).into()]),
                    )
                });
                (unsafe {
                    StaticButtonClass::Set_Text(
                        &raw mut techstatic,
                        (statictechbuff.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { StaticButtonClass::Draw_Me(&raw mut techstatic) });
                (unsafe {
                    sprintf_119(
                        staticcreditbuff.as_mut_ptr(),
                        c"$%-7d".as_ptr(),
                        Box::new([((unsafe { SliderClass::Get_Value(&raw mut creditbtn) })
                            * (100))
                            .into()]),
                    )
                });
                (unsafe {
                    StaticButtonClass::Set_Text(
                        &raw mut creditstatic,
                        (staticcreditbuff.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { StaticButtonClass::Draw_Me(&raw mut creditstatic) });
                (unsafe {
                    sprintf_119(
                        staticmaxunitbuff.as_mut_ptr(),
                        c"%4d".as_ptr(),
                        Box::new([(unsafe { SliderClass::Get_Value(&raw mut maxunit) }).into()]),
                    )
                });
                (unsafe {
                    StaticButtonClass::Set_Text(
                        &raw mut maxunitstatic,
                        (staticmaxunitbuff.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { StaticButtonClass::Draw_Me(&raw mut maxunitstatic) });
                (unsafe {
                    sprintf_119(
                        staticsmartiesbuff.as_mut_ptr(),
                        c"%2d".as_ptr(),
                        Box::new([(unsafe { SliderClass::Get_Value(&raw mut smarties) }).into()]),
                    )
                });
                (unsafe {
                    StaticButtonClass::Set_Text(
                        &raw mut smartiesstatic,
                        (staticsmartiesbuff.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { StaticButtonClass::Draw_Me(&raw mut smartiesstatic) });
                (unsafe { Show_Mouse_79() });
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_123_BUTTON_ALLIES as i32) | (32768)) => {
                        (unsafe { CheckListClass::Check_Item(&raw mut allies, house, true) });
                        break 'switch;
                    }
                    __v if __v == ((anon_123_BUTTON_CONTROL as i32) | (32768)) => {
                        (unsafe { CheckListClass::Check_Item(&raw mut control, house, true) });
                        break 'switch;
                    }
                    __v if __v == ((anon_123_BUTTON_THEME as i32) | (32768))
                        || __v == ((anon_123_BUTTON_INTRO as i32) | (32768))
                        || __v == ((anon_123_BUTTON_BRIEFING as i32) | (32768))
                        || __v == ((anon_123_BUTTON_ACTION as i32) | (32768))
                        || __v == ((anon_123_BUTTON_WIN as i32) | (32768))
                        || __v == ((anon_123_BUTTON_LOSE as i32) | (32768))
                        || __v == ((anon_123_BUTTON_BASE as i32) | (32768))
                        || __v == ((anon_123_LIST_THEATER as i32) | (32768)) =>
                    {
                        (unsafe { DropListClass::Collapse(&raw mut briefing) });
                        (unsafe { DropListClass::Collapse(&raw mut action) });
                        (unsafe { DropListClass::Collapse(&raw mut win) });
                        (unsafe { DropListClass::Collapse(&raw mut themebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut intro) });
                        (unsafe { DropListClass::Collapse(&raw mut lose) });
                        (unsafe { DropListClass::Collapse(&raw mut basebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut theaterbtn) });
                        display = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_123_BUTTON_SMARTIES as i32) | (32768))
                        || __v == ((anon_123_BUTTON_MAXUNIT as i32) | (32768))
                        || __v == ((anon_123_BUTTON_CREDITS as i32) | (32768))
                        || __v == ((anon_123_BUTTON_TECH as i32) | (32768)) =>
                    {
                        (unsafe { DropListClass::Collapse(&raw mut briefing) });
                        (unsafe { DropListClass::Collapse(&raw mut action) });
                        (unsafe { DropListClass::Collapse(&raw mut win) });
                        (unsafe { DropListClass::Collapse(&raw mut lose) });
                        (unsafe { DropListClass::Collapse(&raw mut basebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut themebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut theaterbtn) });
                        dotext = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_123_BUTTON_HOUSE as i32) | (32768)) => {
                        newhouse = (unsafe { ListClass::Current_Index(&raw mut housebtn) });
                        housechange = true;
                        (unsafe { DropListClass::Collapse(&raw mut briefing) });
                        (unsafe { DropListClass::Collapse(&raw mut action) });
                        (unsafe { DropListClass::Collapse(&raw mut themebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut win) });
                        (unsafe { DropListClass::Collapse(&raw mut intro) });
                        (unsafe { DropListClass::Collapse(&raw mut lose) });
                        (unsafe { DropListClass::Collapse(&raw mut basebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut theaterbtn) });
                        fetch = true;
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_123_BUTTON_OK as i32) | (32768)) => {
                        cancel = false;
                        process = false;
                        fetch = true;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_123_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if fetch {
                fetch = false;
                let mut hstatic: *mut HouseStaticClass =
                    (&mut hdata[(house) as usize] as *mut HouseStaticClass);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_32)).House =
                    (unsafe { DropListClass::Current_Index(&raw mut basebtn) });
                (*hstatic).InitialCredits =
                    ((unsafe { SliderClass::Get_Value(&raw mut creditbtn) }) * (100));
                (*hstatic).Edge = (unsafe { ListClass::Current_Index(&raw mut sourcebtn) });
                (*hstatic).TechLevel = (unsafe { SliderClass::Get_Value(&raw mut techlevel) });
                (*hstatic).MaxUnit = ((unsafe { SliderClass::Get_Value(&raw mut maxunit) }) / (2));
                (*hstatic).MaxInfantry =
                    ((unsafe { SliderClass::Get_Value(&raw mut maxunit) }) / (2));
                (*hstatic).IQ = (unsafe { SliderClass::Get_Value(&raw mut smarties) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)) =
                    (anon_10_HOUSE_FIRST as i32);
                'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut h_39))
                    < (anon_10_HOUSE_COUNT as i32))
                {
                    'for_body: {
                        if (unsafe {
                            CheckListClass::Is_Checked(
                                &raw mut allies,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)),
                            )
                        }) {
                            (*hstatic).Allies = (((*hstatic).Allies as i64)
                                | ((1_i64)
                                    << (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39))))
                                as i32;
                        } else {
                            (*hstatic).Allies = (((*hstatic).Allies as i64)
                                & !((1_i64)
                                    << (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39))))
                                as i32;
                        }
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)).postfix_inc();
                }
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_34)),
            )
        });
        (unsafe { Flag_To_Redraw_81(true) });
        (unsafe { MouseClass::Render(this) });
        if cancel {
            return (-1_i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)) = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut h_39))
            < (anon_10_HOUSE_COUNT as i32))
        {
            'for_body: {
                let mut hptr: *mut HouseClass = (unsafe {
                    HouseClass::As_Pointer((*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)))
                });
                if !((hptr).is_null()) {
                    (*hptr).Control =
                        hdata[(*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)) as usize];
                    (*hptr).Allies = hdata
                        [(*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)) as usize]
                        .Allies;
                    if (unsafe {
                        CheckListClass::Is_Checked(
                            &raw mut control,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)),
                        )
                    }) {
                        (*hptr).IsPlayerControl = true;
                    } else {
                        (*hptr).IsPlayerControl = false;
                    }
                }
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut h_39)).postfix_inc();
        }
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_25))).IsPlayerControl = true;
        (unsafe {
            let ___dest: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29))
                    .Description
                    .as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 44]>();
            strncpy_124(
                ___dest,
                (unsafe { EditClass::Get_Text(&raw mut desc) }),
                ___n,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).Description
            [((::std::mem::size_of::<[libc::c_char; 44]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IntroMovie =
            ((unsafe { DropListClass::Current_Index(&raw mut intro) }) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).BriefMovie =
            ((unsafe { DropListClass::Current_Index(&raw mut briefing) }) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).ActionMovie =
            ((unsafe { DropListClass::Current_Index(&raw mut action) }) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).WinMovie =
            ((unsafe { DropListClass::Current_Index(&raw mut win) }) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).LoseMovie =
            ((unsafe { DropListClass::Current_Index(&raw mut lose) }) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsToInherit = inherit.IsOn;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsToCarryOver = record.IsOn;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsTanyaEvac = tanya.IsOn;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsEndOfGame = endofgame.IsOn;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsInheritTimer = timercarry.IsOn;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsNoSpyPlane = nospyplane.IsOn;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsSkipScore = skipscore.IsOn;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsNoMapSel = nomapsel.IsOn;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsOneTimeOnly = onetime.IsOn;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsTruckCrate = truckcrate.IsOn;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).IsMoneyTiberium = moneytib.IsOn;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_29)).TransitTheme =
            ((unsafe { DropListClass::Current_Index(&raw mut themebtn) }) - (1));
        let mut theater: i32 = (unsafe { DropListClass::Current_Index(&raw mut theaterbtn) });
        if ((theater) != (orig_theater)) {
            let mut theater_mask: u8 = 0_u8;
            let mut terrain: *mut TerrainClass = std::ptr::null_mut();
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (256)) {
                    'for_body: {
                        if (((*(unsafe { MapClass::operator_index(&raw mut (*this), i) })).TType)
                            != (-1_i32))
                        {
                            theater_mask = (*(unsafe {
                                TemplateTypeClass::As_Reference(
                                    (*(unsafe { MapClass::operator_index(&raw mut (*this), i) }))
                                        .TType,
                                )
                            }))
                            .Theater;
                            if (((theater_mask as i32) & ((1) << (theater))) == (0)) {
                                (*(unsafe { MapClass::operator_index(&raw mut (*this), i) }))
                                    .TType = -1_i32;
                                (*(unsafe { MapClass::operator_index(&raw mut (*this), i) }))
                                    .TIcon = 0;
                            }
                        }
                        terrain = (unsafe {
                            CellClass::Cell_Terrain(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index(&raw mut (*this), i)
                                })),
                            )
                        });
                        if !((terrain).is_null()) {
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
            }
            (unsafe { Reset_Theater_Shapes_58() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_12)) =
                (anon_11_THEATER_NONE as i32);
            (unsafe { Init_Theater_57(theater) });
            (unsafe { TerrainTypeClass::Init(theater) });
            (unsafe { TemplateTypeClass::Init(theater) });
            (unsafe { OverlayTypeClass::Init(theater) });
            (unsafe { UnitTypeClass::Init(theater) });
            (unsafe { InfantryTypeClass::Init(theater) });
            (unsafe { BuildingTypeClass::Init(theater) });
            (unsafe { BulletTypeClass::Init(theater) });
            (unsafe { AnimTypeClass::Init(theater) });
            (unsafe { AircraftTypeClass::Init(theater) });
            (unsafe { VesselTypeClass::Init(theater) });
            (unsafe { SmudgeTypeClass::Init(theater) });
        }
        return (0);
    }
}
pub type anon_122 = u32;
pub const anon_122_D_DIALOG_W: anon_122 = 320;
pub const anon_122_D_DIALOG_H: anon_122 = 200;
pub const anon_122_D_DIALOG_X: anon_122 = 0;
pub const anon_122_D_DIALOG_Y: anon_122 = 0;
pub const anon_122_D_OK_W: anon_122 = 45;
pub const anon_122_D_OK_H: anon_122 = 9;
pub const anon_122_D_OK_X: anon_122 = 15;
pub const anon_122_D_OK_Y: anon_122 = 185;
pub const anon_122_D_CANCEL_W: anon_122 = 45;
pub const anon_122_D_CANCEL_H: anon_122 = 9;
pub const anon_122_D_CANCEL_X: anon_122 = 260;
pub const anon_122_D_CANCEL_Y: anon_122 = 185;
pub type anon_123 = u32;
pub const anon_123_LIST_THEATER: anon_123 = 100;
pub const anon_123_BUTTON_DESCRIPTION: anon_123 = 101;
pub const anon_123_BUTTON_ALLIES: anon_123 = 102;
pub const anon_123_BUTTON_CONTROL: anon_123 = 103;
pub const anon_123_BUTTON_SMARTIES: anon_123 = 104;
pub const anon_123_BUTTON_BASE: anon_123 = 105;
pub const anon_123_BUTTON_NOSPYPLANE: anon_123 = 106;
pub const anon_123_BUTTON_INHERIT: anon_123 = 107;
pub const anon_123_BUTTON_TIMER: anon_123 = 108;
pub const anon_123_BUTTON_THEME: anon_123 = 109;
pub const anon_123_BUTTON_RECORD: anon_123 = 110;
pub const anon_123_BUTTON_EVAC: anon_123 = 111;
pub const anon_123_BUTTON_MONEYTIB: anon_123 = 112;
pub const anon_123_BUTTON_TECH: anon_123 = 113;
pub const anon_123_BUTTON_TRUCKCRATE: anon_123 = 114;
pub const anon_123_BUTTON_ENDOFGAME: anon_123 = 115;
pub const anon_123_BUTTON_SKIPSCORE: anon_123 = 116;
pub const anon_123_BUTTON_ONETIME: anon_123 = 117;
pub const anon_123_BUTTON_NOMAPSEL: anon_123 = 118;
pub const anon_123_BUTTON_HOUSE: anon_123 = 119;
pub const anon_123_BUTTON_CREDITS: anon_123 = 120;
pub const anon_123_BUTTON_SOURCE: anon_123 = 121;
pub const anon_123_BUTTON_MAXUNIT: anon_123 = 122;
pub const anon_123_BUTTON_INTRO: anon_123 = 123;
pub const anon_123_BUTTON_BRIEFING: anon_123 = 124;
pub const anon_123_BUTTON_ACTION: anon_123 = 125;
pub const anon_123_BUTTON_WIN: anon_123 = 126;
pub const anon_123_BUTTON_LOSE: anon_123 = 127;
pub const anon_123_BUTTON_OK: anon_123 = 128;
pub const anon_123_BUTTON_CANCEL: anon_123 = 129;
impl MapEditClass {
    pub unsafe fn Handle_Triggers(this: *mut Self) {
        let mut rc: i32 = 0_i32;
        'loop_: while true {
            rc = (unsafe { MapEditClass::Select_Trigger(this) });
            if ((rc) == (0)) {
                break;
            }
            if ((rc) == (1)) && (!((*this).CurTrigger).is_null()) {
                if (unsafe { TriggerTypeClass::Edit(&raw mut (*(*this).CurTrigger)) }) {
                    (*this).Changed = 1;
                }
                (unsafe {
                    GraphicBufferClass::Clear(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_34)),
                    )
                });
                (unsafe { Flag_To_Redraw_81(true) });
                (unsafe { MouseClass::Render(this) });
            }
            if ((rc) == (2)) {
                (*this).CurTrigger = {
                    let __p: *mut TriggerTypeClass =
                        Box::leak(Box::new(<TriggerTypeClass>::zero_init()));
                    DefaultConstructibleUnsafe::default_constructor(__p);
                    __p
                };
                if !((*this).CurTrigger).is_null() {
                    if !(unsafe { TriggerTypeClass::Edit(&raw mut (*(*this).CurTrigger)) }) {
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
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_34)),
                        )
                    });
                    (unsafe { Flag_To_Redraw_81(true) });
                    (unsafe { MouseClass::Render(this) });
                } else {
                    (unsafe {
                        WWMessageBoxClass::Process(
                            &raw mut (*(unsafe { WWMessageBox_84() })),
                            c"No more triggers available.".as_ptr(),
                        )
                    });
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_34)),
                        )
                    });
                    (unsafe { Flag_To_Redraw_81(true) });
                    (unsafe { MouseClass::Render(this) });
                }
            }
            if ((rc) == (3)) {
                if !((*this).CurTrigger).is_null() {
                    (unsafe {
                        Detach_This_From_All_83(
                            (unsafe {
                                TriggerTypeClass::As_Target(&raw mut (*(*this).CurTrigger))
                            }),
                            true,
                        )
                    });
                    {
                        let __p = (*this).CurTrigger;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    (*this).CurTrigger = std::ptr::null_mut();
                    (*this).Changed = 1;
                }
            }
        }
        if (!((*this).CurTrigger).is_null())
            && (!(((unsafe { TriggerTypeClass::Attaches_To(&raw mut (*(*this).CurTrigger)) })
                & ((1) | (2)))
                != 0))
        {
            (*this).CurTrigger = std::ptr::null_mut();
        }
    }
}
impl MapEditClass {
    pub unsafe fn Select_Trigger(this: *mut Self) -> i32 {
        let mut edit_trig: bool = false;
        let mut new_trig: bool = false;
        let mut del_trig: bool = false;
        let mut i: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            triggerlist,
            TListClass_CCPtr_TriggerTypeClass__(
                (anon_126_TRIGGER_LIST as i32),
                (anon_125_D_LIST_X as i32),
                (anon_125_D_LIST_Y as i32),
                (anon_125_D_LIST_W as i32),
                (anon_125_D_LIST_H as i32),
                ((16) | (64)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            editbtn,
            TextButtonClass::construct_2(
                (anon_126_BUTTON_EDIT as i32),
                c"Edit".as_ptr(),
                32,
                (anon_125_D_EDIT_X as i32),
                (anon_125_D_EDIT_Y as i32),
                (anon_125_D_EDIT_W as i32),
                (anon_125_D_EDIT_H as i32)
            )
        );
        object_unsafe!(
            newbtn,
            TextButtonClass::construct_2(
                (anon_126_BUTTON_NEW as i32),
                c"New".as_ptr(),
                32,
                (anon_125_D_NEW_X as i32),
                (anon_125_D_NEW_Y as i32),
                (anon_125_D_NEW_W as i32),
                (anon_125_D_NEW_H as i32)
            )
        );
        object_unsafe!(
            deletebtn,
            TextButtonClass::construct_2(
                (anon_126_BUTTON_DELETE as i32),
                c"Delete".as_ptr(),
                32,
                (anon_125_D_DELETE_X as i32),
                (anon_125_D_DELETE_Y as i32),
                (anon_125_D_DELETE_W as i32),
                (anon_125_D_DELETE_H as i32)
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_126_BUTTON_OK as i32),
                100,
                32,
                (anon_125_D_OK_X as i32),
                (anon_125_D_OK_Y as i32),
                (anon_125_D_OK_W as i32),
                (anon_125_D_OK_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_70((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_36)))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TriggerTypesClass::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_26)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TListClass_CCPtr_TriggerTypeClass__::Add_Item(
                        &raw mut triggerlist,
                        (unsafe {
                            TriggerTypesClass::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TriggerTypes_26,
                                )),
                                i,
                            )
                        }),
                    )
                });
            }
            i.postfix_inc();
        }
        (unsafe {
            let _arr: *mut CCPtr_TriggerTypeClass_ = (&mut (*(unsafe {
                TListClass_CCPtr_TriggerTypeClass__::operator_index(&raw mut triggerlist, 0)
            }))
                as *mut CCPtr_TriggerTypeClass_);
            let _count: i32 =
                (unsafe { TListClass_CCPtr_TriggerTypeClass__::Count(&raw mut triggerlist) });
            PNBubble_Sort_67(_arr, _count)
        });
        if !((*this).CurTrigger).is_null() {
            (unsafe {
                TListClass_CCPtr_TriggerTypeClass__::Set_Selected_Index_6(
                    &raw mut triggerlist,
                    (*this).CurTrigger,
                )
            });
        } else {
            (unsafe {
                TListClass_CCPtr_TriggerTypeClass__::Set_Selected_Index_5(&raw mut triggerlist, 0)
            });
        }
        if ((unsafe {
            TriggerTypesClass::Count(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_26)),
            )
        }) == (0))
        {
            (*this).CurTrigger = std::ptr::null_mut();
        } else {
            (*this).CurTrigger = (unsafe {
                CCPtr_TriggerTypeClass_::to_pmutTriggerTypeClass(
                    &raw const (*(unsafe {
                        TListClass_CCPtr_TriggerTypeClass__::Current_Item(&raw mut triggerlist)
                    })),
                )
            });
        }
        commands = (&mut triggerlist as *mut TListClass_CCPtr_TriggerTypeClass__);
        (unsafe { GadgetClass::Add_Tail(&raw mut editbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut newbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut deletebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn, &mut (*commands)) });
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            (unsafe { Call_Back_80() });
            if display {
                (unsafe { Hide_Mouse_78() });
                (unsafe {
                    Dialog_Box_75(
                        (anon_125_D_DIALOG_X as i32),
                        (anon_125_D_DIALOG_Y as i32),
                        (anon_125_D_DIALOG_W as i32),
                        (anon_125_D_DIALOG_H as i32),
                    )
                });
                (unsafe {
                    Draw_Caption_76(
                        104,
                        (anon_125_D_DIALOG_X as i32),
                        (anon_125_D_DIALOG_Y as i32),
                        (anon_125_D_DIALOG_W as i32),
                    )
                });
                (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*commands)) });
                (unsafe { GadgetClass::Draw_All_7(&raw mut (*commands)) });
                (unsafe { Show_Mouse_79() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_126_TRIGGER_LIST as i32) | (32768)) => {
                        (*this).CurTrigger = (&mut (*(unsafe {
                            CCPtr_TriggerTypeClass_::operator_deref(
                                &raw const (*(unsafe {
                                    TListClass_CCPtr_TriggerTypeClass__::Current_Item(
                                        &raw mut triggerlist,
                                    )
                                })),
                            )
                        })) as *mut TriggerTypeClass);
                        break 'switch;
                    }
                    __v if __v == ((anon_126_BUTTON_EDIT as i32) | (32768)) => {
                        if !((*this).CurTrigger).is_null() {
                            process = false;
                            edit_trig = true;
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_126_BUTTON_NEW as i32) | (32768)) => {
                        process = false;
                        new_trig = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_126_BUTTON_DELETE as i32) | (32768)) => {
                        process = false;
                        del_trig = true;
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_126_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_34)),
            )
        });
        (unsafe { Flag_To_Redraw_81(true) });
        (unsafe { MouseClass::Render(this) });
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
pub type anon_125 = u32;
pub const anon_125_D_DIALOG_W: anon_125 = 400;
pub const anon_125_D_DIALOG_H: anon_125 = 250;
pub const anon_125_D_DIALOG_X: anon_125 = 0;
pub const anon_125_D_DIALOG_Y: anon_125 = 0;
pub const anon_125_D_TXT8_H: anon_125 = 11;
pub const anon_125_D_MARGIN: anon_125 = 35;
pub const anon_125_D_LIST_W: anon_125 = 320;
pub const anon_125_D_LIST_H: anon_125 = 180;
pub const anon_125_D_LIST_X: anon_125 = 40;
pub const anon_125_D_LIST_Y: anon_125 = 25;
pub const anon_125_BUTTON_W: anon_125 = 45;
pub const anon_125_BUTTON_H: anon_125 = 9;
pub const anon_125_D_EDIT_W: anon_125 = 45;
pub const anon_125_D_EDIT_H: anon_125 = 9;
pub const anon_125_D_EDIT_X: anon_125 = 155;
pub const anon_125_D_EDIT_Y: anon_125 = 221;
pub const anon_125_D_NEW_W: anon_125 = 45;
pub const anon_125_D_NEW_H: anon_125 = 9;
pub const anon_125_D_NEW_X: anon_125 = 210;
pub const anon_125_D_NEW_Y: anon_125 = 221;
pub const anon_125_D_DELETE_W: anon_125 = 45;
pub const anon_125_D_DELETE_H: anon_125 = 9;
pub const anon_125_D_DELETE_X: anon_125 = 265;
pub const anon_125_D_DELETE_Y: anon_125 = 221;
pub const anon_125_D_OK_W: anon_125 = 45;
pub const anon_125_D_OK_H: anon_125 = 9;
pub const anon_125_D_OK_X: anon_125 = 320;
pub const anon_125_D_OK_Y: anon_125 = 221;
pub type anon_126 = u32;
pub const anon_126_TRIGGER_LIST: anon_126 = 100;
pub const anon_126_BUTTON_EDIT: anon_126 = 101;
pub const anon_126_BUTTON_NEW: anon_126 = 102;
pub const anon_126_BUTTON_DELETE: anon_126 = 103;
pub const anon_126_BUTTON_OK: anon_126 = 104;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_23);
    std::cell::LazyCell::force(&*&raw const HouseTypeTable_22);
    std::cell::LazyCell::force(&*&raw const HousePtrs_24);
    std::cell::LazyCell::force(&*&raw const HouseTable_45);
    std::cell::LazyCell::force(&*&raw const TriggerTable_46);
    std::cell::LazyCell::force(&*&raw const ObjectTable_47);
    std::cell::LazyCell::force(&*&raw const TerrainTable_48);
    std::cell::LazyCell::force(&*&raw const TemplateTable_49);
    std::cell::LazyCell::force(&*&raw const TerrainTypeTable_50);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_51);
    std::cell::LazyCell::force(&*&raw const LogicPageInstance_52);
    std::cell::LazyCell::force(&*&raw const messageBox_53);
    std::cell::LazyCell::force(&*&raw const SchemeInstance_54);
    std::cell::LazyCell::force(&*&raw const SeenBuffStorage_55);
    std::cell::LazyCell::force(&*&raw const ThemeNameBuf_56);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_25);
    std::cell::LazyCell::force(&*&raw const TriggerTypes_26);
    std::cell::LazyCell::force(&*&raw const CellTable_28);
    std::cell::LazyCell::force(&*&raw const Scen_29);
    std::cell::LazyCell::force(&*&raw const Session_30);
    std::cell::LazyCell::force(&*&raw const GamePalette_31);
    std::cell::LazyCell::force(&*&raw const Base_32);
    std::cell::LazyCell::force(&*&raw const HidPage_34);
    std::cell::LazyCell::force(&*&raw const LogicPage_35);
    std::cell::LazyCell::force(&*&raw const SeenBuff_36);
    std::cell::LazyCell::force(&*&raw const Keyboard_37);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_27);
    std::cell::LazyCell::force(&*&raw const LastTheater_12);
    std::cell::LazyCell::force(&*&raw const Theaters_19);
    std::cell::LazyCell::force(&*&raw const Theme_20);
    std::cell::LazyCell::force(&*&raw const Rule_21);
    std::cell::LazyCell::force(&*&raw const GroundColor_18);
    std::cell::LazyCell::force(&*&raw const VQName_14);
    std::cell::LazyCell::force(&*&raw const SourceName_17);
    std::cell::LazyCell::force(&*&raw const v_38);
    std::cell::LazyCell::force(&*&raw const h_39);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_40);
    std::cell::LazyCell::force(&*&raw const MapCellX_41);
    std::cell::LazyCell::force(&*&raw const MapCellY_42);
    std::cell::LazyCell::force(&*&raw const MapCellWidth_43);
    std::cell::LazyCell::force(&*&raw const MapCellHeight_44);
}
