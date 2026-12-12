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
pub unsafe fn XY_Coord_0(mut x: i16, mut y: i16) -> i32 {
    return (((((y as u16) as i32) << (16)) | ((x as u16) as i32)) as i32);
}
pub unsafe fn Coord_X_1(mut coord: i32) -> i16 {
    return ((((coord) & (65535)) as i16) as i16);
}
pub unsafe fn Coord_Y_2(mut coord: i32) -> i16 {
    return (((((coord) >> (16)) & (65535)) as i16) as i16);
}
pub unsafe fn XY_Cell_3(mut x: i32, mut y: i32) -> i32 {
    return ((((x) & (255)) | (((y) & (255)) << (8))) as i32);
}
pub unsafe fn Cell_X_4(mut cell: i32) -> i32 {
    return ((cell) & (255));
}
pub unsafe fn Cell_Y_5(mut cell: i32) -> i32 {
    return (((cell) >> (8)) & (255));
}
pub unsafe fn Cell_To_Lepton_6(mut cell_distance: i32) -> i16 {
    return ((((cell_distance) & (255)) << (8)) as i16);
}
pub unsafe fn Lepton_To_Cell_7(mut lepton_distance: i16) -> i32 {
    let mut cell: i32 = (((lepton_distance as i32) >> (8)) & (255));
    if (((lepton_distance as i32) & (255)) >= ((256) / (2))) {
        cell.postfix_inc();
    }
    return cell;
}
pub unsafe fn Coord_XCell_8(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_X_1(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_YCell_9(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_Y_2(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_Cell_10(mut coord: i32) -> i32 {
    return (unsafe {
        let _x: i32 = (unsafe { Coord_XCell_8(coord) });
        let _y: i32 = (unsafe { Coord_YCell_9(coord) });
        XY_Cell_3(_x, _y)
    });
}
pub unsafe fn Cell_Coord_11(mut cell: i32) -> i32 {
    return (unsafe {
        let _x: i16 = ((((unsafe { Cell_X_4(cell) }) << (8)) + ((256) / (2))) as i16);
        let _y: i16 = ((((unsafe { Cell_Y_5(cell) }) << (8)) + ((256) / (2))) as i16);
        XY_Coord_0(_x, _y)
    });
}
pub unsafe fn Coord_Whole_12(mut coord: i32) -> i32 {
    return (((coord as i64) & (4278255360_i64)) as i32);
}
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
pub type ScenarioPlayerType = libc::c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type anon_14 = u32;
pub const anon_14_POPUP_GDI: anon_14 = 500;
pub const anon_14_POPUP_NOD: anon_14 = 501;
pub const anon_14_POPUP_NEUTRAL: anon_14 = 502;
pub const anon_14_POPUP_MULTI1: anon_14 = 503;
pub const anon_14_POPUP_MULTI2: anon_14 = 504;
pub const anon_14_POPUP_MULTI3: anon_14 = 505;
pub const anon_14_POPUP_MULTI4: anon_14 = 506;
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
pub type anon_15 = i32;
pub const anon_15_RTTI_NONE_STUB: anon_15 = -1;
pub const anon_15_RTTI_UNIT: anon_15 = 10;
pub const anon_15_RTTI_UNITTYPE: anon_15 = 11;
pub const anon_15_RTTI_INFANTRY: anon_15 = 20;
pub const anon_15_RTTI_INFANTRYTYPE: anon_15 = 21;
pub const anon_15_RTTI_VESSEL: anon_15 = 30;
pub const anon_15_RTTI_VESSELTYPE: anon_15 = 31;
pub const anon_15_RTTI_AIRCRAFT: anon_15 = 40;
pub const anon_15_RTTI_AIRCRAFTTYPE: anon_15 = 41;
pub const anon_15_RTTI_BUILDING: anon_15 = 50;
pub const anon_15_RTTI_BUILDINGTYPE: anon_15 = 51;
pub const anon_15_RTTI_TERRAIN: anon_15 = 60;
pub const anon_15_RTTI_TERRAINTYPE: anon_15 = 61;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Idx: i32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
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
pub struct ObjectTypeClass {
    pub RTTI: i32,
    pub IsTurretEquipped: bool,
}
impl ObjectTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> i32 {
        return (*this).RTTI;
    }
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RTTI).write(0);
        (&raw mut (*this).IsTurretEquipped).write(false);
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = <ObjectTypeClass>::zero_init();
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
pub struct TechnoTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub Idx: i32,
    pub IsTechnoFlag: bool,
    pub IsInfantryFlag: bool,
    pub RTTI: i32,
    pub Coord: i32,
    pub Strength: i32,
    pub Mission: i32,
    pub HealthRatio: i32,
    pub OwnerHouse: HousesType,
    pub TypePtr: *mut TechnoTypeClass,
}
impl ObjectClass {
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (*this).IsTechnoFlag;
    }
    pub unsafe fn Is_Infantry(this: *const Self) -> bool {
        return (*this).IsInfantryFlag;
    }
    pub unsafe fn What_Am_I(this: *const Self) -> i32 {
        return (*this).RTTI;
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return (*this).OwnerHouse;
    }
    pub unsafe fn Get_Mission(this: *const Self) -> i32 {
        return (*this).Mission;
    }
    pub unsafe fn Health_Ratio(this: *const Self) -> i32 {
        return (*this).HealthRatio;
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).IsTechnoFlag).write(false);
        (&raw mut (*this).IsInfantryFlag).write(false);
        (&raw mut (*this).RTTI).write(0);
        (&raw mut (*this).Coord).write(0);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).HealthRatio).write(0);
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).TypePtr).write(std::ptr::null_mut());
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
pub struct TechnoClass {
    pub PrimaryFacing: i32,
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).PrimaryFacing).write(0);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).IsOwnedByPlayer).write(false);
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
    pub IsAllowedToSell: bool,
    pub IsToRebuild: bool,
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsAllowedToSell).write(false);
        (&raw mut (*this).IsToRebuild).write(false);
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
pub struct InfantryClass {}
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
pub struct BaseNode {
    pub Building: *mut BuildingClass,
    pub Coord: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseClass {
    pub Nodes: [BaseNode; 4],
    pub NodeCount: i32,
}
impl DefaultConstructibleUnsafe for BaseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Nodes).write([<BaseNode>::default(); 4]);
        (&raw mut (*this).NodeCount).write(0);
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
pub struct SelectedObjectsType {
    pub Items: [*mut ObjectClass; 16],
    pub Count_: i32,
}
impl SelectedObjectsType {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
        return &mut (*this).Items[(index) as usize];
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Count_ = 0;
    }
    pub unsafe fn Add(this: *mut Self, mut obj: *mut ObjectClass) {
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = obj;
        }
    }
}
impl DefaultConstructibleUnsafe for SelectedObjectsType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for SelectedObjectsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelectedObjectsType = <SelectedObjectsType>::zero_init();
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
    pub SelectedIndex: i32,
    pub Value: i32,
    pub Direction: i32,
    pub OnOff: i32,
}
impl GadgetClass {
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
    }
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) {
        (*this).Value = value;
    }
    pub unsafe fn Set_Direction(this: *mut Self, mut dir: i32) {
        (*this).Direction = dir;
    }
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
    }
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
    }
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).Value).write(0);
        (&raw mut (*this).Direction).write(0);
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
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MouseClass {
    pub TacticalCoord: i32,
    pub ZoneCell: i32,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i16,
    pub TacLeptonHeight: i16,
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TacticalCoord).write(0);
        (&raw mut (*this).ZoneCell).write(0);
        (&raw mut (*this).TacPixelX).write(0);
        (&raw mut (*this).TacPixelY).write(0);
        (&raw mut (*this).TacLeptonWidth).write(0_i16);
        (&raw mut (*this).TacLeptonHeight).write(0_i16);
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
    pub GrabbedObject: *mut ObjectClass,
    pub GrabOffset: i32,
    pub GDIButton: *mut GadgetClass,
    pub NODButton: *mut GadgetClass,
    pub NeutralButton: *mut GadgetClass,
    pub Multi1Button: *mut GadgetClass,
    pub Multi2Button: *mut GadgetClass,
    pub Multi3Button: *mut GadgetClass,
    pub Multi4Button: *mut GadgetClass,
    pub MissionList: *mut GadgetClass,
    pub HealthGauge: *mut GadgetClass,
    pub FacingDial: *mut GadgetClass,
    pub MapArea: *mut GadgetClass,
    pub HealthText: *mut GadgetClass,
    pub BaseGauge: *mut GadgetClass,
    pub BaseLabel: *mut GadgetClass,
}
impl DefaultConstructibleUnsafe for MapEditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GrabbedObject).write(std::ptr::null_mut());
        (&raw mut (*this).GrabOffset).write(0);
        (&raw mut (*this).GDIButton).write(std::ptr::null_mut());
        (&raw mut (*this).NODButton).write(std::ptr::null_mut());
        (&raw mut (*this).NeutralButton).write(std::ptr::null_mut());
        (&raw mut (*this).Multi1Button).write(std::ptr::null_mut());
        (&raw mut (*this).Multi2Button).write(std::ptr::null_mut());
        (&raw mut (*this).Multi3Button).write(std::ptr::null_mut());
        (&raw mut (*this).Multi4Button).write(std::ptr::null_mut());
        (&raw mut (*this).MissionList).write(std::ptr::null_mut());
        (&raw mut (*this).HealthGauge).write(std::ptr::null_mut());
        (&raw mut (*this).FacingDial).write(std::ptr::null_mut());
        (&raw mut (*this).MapArea).write(std::ptr::null_mut());
        (&raw mut (*this).HealthText).write(std::ptr::null_mut());
        (&raw mut (*this).BaseGauge).write(std::ptr::null_mut());
        (&raw mut (*this).BaseLabel).write(std::ptr::null_mut());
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
pub struct MapedselTdStubRecord {
    pub SelectCalls: i32,
    pub LastSelectedIdx: i32,
    pub UnselectCalls: i32,
    pub SetTacticalCalls: i32,
    pub LastTacticalCoord: i64,
    pub ScenarioInitAtTactical: i32,
    pub DefaultMouseCalls: i32,
    pub LastDefaultMouse: i32,
    pub OverrideMouseCalls: i32,
    pub LastOverrideMouse: i32,
    pub HidClearCalls: i32,
    pub FlagRedrawCalls: i32,
    pub LastFlagRedraw: i32,
    pub ClickCellCalcCalls: i32,
    pub LastClickX: i32,
    pub LastClickY: i32,
    pub CellObjectCalls: i32,
    pub NextObjectCalls: i32,
    pub AddButtonCalls: i32,
    pub AddSeq: [i32; 32],
    pub AddSeqLen: i32,
    pub RemoveButtonCalls: i32,
    pub RemoveSeq: [i32; 32],
    pub RemoveSeqLen: i32,
    pub MarkCalls: i32,
    pub LastMark: i32,
    pub LastMarkIdx: i32,
    pub CanEnterCalls: i32,
    pub LastCanEnterCell: i32,
    pub SpotFreeCalls: i32,
    pub ClosestCalls: i32,
    pub ClearOccupyCalls: i32,
    pub LastClearOccupyCoord: i64,
    pub SetOccupyCalls: i32,
    pub LastSetOccupyCoord: i64,
    pub PlayerHouseIdx: i32,
    pub HouseNullLast: i32,
    pub BaseIsNodeCalls: i32,
    pub BaseGetNodeCalls: i32,
    pub VerifyHouseCalls: i32,
    pub LastVerifyHouse: i32,
    pub VerifyHouseResult: i32,
    pub SetHouseButtonsCalls: i32,
    pub LastSetHouseButtonsHouse: i32,
    pub LastSetHouseButtonsBase: i32,
    pub ScenPlayerVal: i32,
    pub ButtonsNull: i32,
    pub ClickCell: i32,
    pub CellObjectIdx: i32,
    pub NextObjectIdx: i32,
    pub SpotFreeResult: i32,
    pub ClosestSpot: i64,
    pub PixelCoord: i64,
    pub CanEnterResult: i32,
    pub HouseNull: i32,
}
pub static mut record_26: std::cell::LazyCell<MapedselTdStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <MapedselTdStubRecord>::default() });
pub static mut ObjectTable_27: std::cell::LazyCell<[BuildingClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: BuildingClass = <BuildingClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TypeTable_28: std::cell::LazyCell<[TechnoTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe { [<TechnoTypeClass>::default(); 16] });
pub static mut HouseTable_29: std::cell::LazyCell<[HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut KeyboardInstance_30: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut PlayerPtr_16: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Base_17: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BaseClass = <BaseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut CurrentObject_18: std::cell::LazyCell<SelectedObjectsType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SelectedObjectsType = <SelectedObjectsType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut _Kbd_19: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_30))
            as *mut KeyboardClass)
    });
pub static mut HiddenPage_20: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut ScenPlayer_13: std::cell::LazyCell<ScenarioPlayerType> =
    std::cell::LazyCell::new(|| unsafe { ScenarioPlayerType_SCEN_PLAYER_GDI });
pub static mut Buttons_21: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ButtonsInstance_31: std::cell::LazyCell<GadgetClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GadgetClass = <GadgetClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Map_24: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { <MapClass>::default() });
pub static mut ScenarioInit_25: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HealthBuf_22: std::cell::LazyCell<[libc::c_char; 20]> =
    std::cell::LazyCell::new(|| unsafe { [0 as libc::c_char; 20] });
pub static mut MapEditMissions_23: std::cell::LazyCell<[MissionType; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            MissionType_MISSION_GUARD,
            MissionType_MISSION_STICKY,
            MissionType_MISSION_HARMLESS,
            MissionType_MISSION_HARVEST,
            MissionType_MISSION_GUARD_AREA,
            MissionType_MISSION_RETURN,
            MissionType_MISSION_AMBUSH,
            MissionType_MISSION_HUNT,
            MissionType_MISSION_SLEEP,
        ]
    });
impl ObjectClass {
    pub unsafe fn Select(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .SelectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastSelectedIdx = (*this).Idx;
        (unsafe {
            SelectedObjectsType::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                this,
            )
        });
    }
}
impl ObjectClass {
    pub unsafe fn Class_Of(this: *mut Self) -> *mut TechnoTypeClass {
        return &mut (*(*this).TypePtr);
    }
}
impl ObjectClass {
    pub unsafe fn Mark(this: *mut Self, mut mark: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .MarkCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastMark = mark;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastMarkIdx = (*this).Idx;
        return 0;
    }
}
impl ObjectClass {
    pub unsafe fn Can_Enter_Cell(this: *mut Self, mut cell: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .CanEnterCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastCanEnterCell = cell;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).CanEnterResult;
    }
}
impl InfantryClass {
    pub unsafe fn Clear_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .ClearOccupyCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastClearOccupyCoord =
            (coord as i64);
    }
}
impl InfantryClass {
    pub unsafe fn Set_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .SetOccupyCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastSetOccupyCoord =
            (coord as i64);
    }
}
impl BaseClass {
    pub unsafe fn Is_Node(this: *mut Self, mut building: *mut BuildingClass) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .BaseIsNodeCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).NodeCount)) {
                'for_body: {
                    if (((*this).Nodes[(i) as usize].Building) == (building)) {
                        return true;
                    }
                }
                i.postfix_inc();
            }
        }
        return false;
    }
}
impl BaseClass {
    pub unsafe fn Get_Node(this: *mut Self, mut building: *mut BuildingClass) -> *mut BaseNode {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .BaseGetNodeCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).NodeCount)) {
                'for_body: {
                    if (((*this).Nodes[(i) as usize].Building) == (building)) {
                        return (&mut (*this).Nodes[(i) as usize] as *mut BaseNode);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).PlayerHouseIdx = house;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).HouseNull != 0)
            || ((house) < (0)))
            || ((house) >= (16))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).HouseNullLast = 1;
            return std::ptr::null_mut();
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).HouseNullLast = 0;
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_29))
            [(house) as usize] as *mut HouseClass);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .HidClearCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Unselect_All(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .UnselectCalls
            .postfix_inc();
        (unsafe {
            SelectedObjectsType::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
            )
        });
    }
}
impl MouseClass {
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .SetTacticalCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastTacticalCoord =
            (coord as i64);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).ScenarioInitAtTactical =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_25));
        (*this).TacticalCoord = coord;
    }
}
impl MapClass {
    pub unsafe fn Next_Object(this: *mut Self, mut obj: *mut ObjectClass) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .NextObjectCalls
            .postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).NextObjectIdx) < (0))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).NextObjectIdx) >= (16))
        {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_27))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).NextObjectIdx) as usize]
            as *mut BuildingClass);
    }
}
pub unsafe fn Click_Cell_Calc_32(mut x: i32, mut y: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
        .ClickCellCalcCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastClickX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastClickY = y;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).ClickCell;
}
pub unsafe fn Cell_Object_33(mut cell: i32, mut x: i32, mut y: i32) -> *mut ObjectClass {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
        .CellObjectCalls
        .postfix_inc();
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).CellObjectIdx) < (0))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).CellObjectIdx) >= (16))
    {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_27))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).CellObjectIdx) as usize]
        as *mut BuildingClass);
}
pub unsafe fn Pixel_To_Coord_34(mut x: i32, mut y: i32) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).PixelCoord as i32);
}
pub unsafe fn Get_Mouse_X_35() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_19))).MouseQX;
}
pub unsafe fn Get_Mouse_Y_36() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_19))).MouseQY;
}
pub unsafe fn Is_Spot_Free_37(mut coord: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
        .SpotFreeCalls
        .postfix_inc();
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).SpotFreeResult) != (0));
}
pub unsafe fn Closest_Free_Spot_38(mut coord: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
        .ClosestCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).ClosestSpot as i32);
}
pub unsafe fn Set_Default_Mouse_39(mut shape: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
        .DefaultMouseCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastDefaultMouse = shape;
}
pub unsafe fn Override_Mouse_Shape_40(mut shape: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
        .OverrideMouseCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastOverrideMouse = shape;
}
pub unsafe fn Flag_To_Redraw_41(mut redraw: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
        .FlagRedrawCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastFlagRedraw =
        if redraw { 1 } else { 0 };
}
pub unsafe fn Add_A_Button_42(gadget: *mut GadgetClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
        .AddButtonCalls
        .postfix_inc();
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).AddSeqLen) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).AddSeq
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
                .AddSeqLen
                .postfix_inc()) as usize] = (*gadget).Id;
    }
}
pub unsafe fn Remove_A_Button_43(gadget: *mut GadgetClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
        .RemoveButtonCalls
        .postfix_inc();
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).RemoveSeqLen) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).RemoveSeq
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
                .RemoveSeqLen
                .postfix_inc()) as usize] = (*gadget).Id;
    }
}
impl MapEditClass {
    pub unsafe fn Verify_House(
        this: *mut Self,
        mut house: HousesType,
        mut objtype: *const ObjectTypeClass,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .VerifyHouseCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastVerifyHouse =
            (house as i32);
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).VerifyHouseResult)
            != (0));
    }
}
impl MapEditClass {
    pub unsafe fn Set_House_Buttons(
        this: *mut Self,
        mut house: HousesType,
        mut btnlist: *mut GadgetClass,
        mut base_id: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            .SetHouseButtonsCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastSetHouseButtonsHouse =
            (house as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).LastSetHouseButtonsBase =
            base_id;
    }
}
pub unsafe fn CNC_MAPEDSEL_TD_Record_Get_44() -> *mut MapedselTdStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
        as *mut MapedselTdStubRecord);
}
pub unsafe fn CNC_MAPEDSEL_TD_Record_Reset_45() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            as *mut MapedselTdStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapedselTdStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26))
            as *mut MapedselTdStubRecord) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).CellObjectIdx = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).NextObjectIdx = -1_i32;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_27)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BuildingClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_27)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_28)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TechnoTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_28)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_29)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_29)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_27))[(i) as usize]
                    .Idx = i;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_27))[(i) as usize]
                    .TypePtr = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_28))
                    [(i) as usize] as *mut TechnoTypeClass);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_28))[(i) as usize].RTTI =
                    0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_28))[(i) as usize]
                    .IsTurretEquipped = false;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_29))[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18))
            as *mut SelectedObjectsType) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SelectedObjectsType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18))
            as *mut SelectedObjectsType) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17))
            as *mut BaseClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<BaseClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)) as *mut BaseClass)
            as *mut ::libc::c_void)
    };
    {
        let byte_0 =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_30))
                as *mut KeyboardClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_30))
            as *mut KeyboardClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_22)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 20]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_22)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_25)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_16)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_13)) =
        ScenarioPlayerType_SCEN_PLAYER_GDI;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_21)) = std::ptr::null_mut();
}
pub unsafe fn CNC_MAPEDSEL_TD_Mouse_Set_46(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_30)).MouseQX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_30)).MouseQY = y;
}
pub unsafe fn CNC_MAPEDSEL_TD_ClickCell_Set_47(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).ClickCell = cell;
}
pub unsafe fn CNC_MAPEDSEL_TD_CellObject_Set_48(mut idx: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).CellObjectIdx = idx;
}
pub unsafe fn CNC_MAPEDSEL_TD_NextObject_Set_49(mut idx: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).NextObjectIdx = idx;
}
pub unsafe fn CNC_MAPEDSEL_TD_SpotFree_Set_50(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).SpotFreeResult = result;
}
pub unsafe fn CNC_MAPEDSEL_TD_ClosestSpot_Set_51(mut coord: i64) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).ClosestSpot = coord;
}
pub unsafe fn CNC_MAPEDSEL_TD_PixelCoord_Set_52(mut coord: i64) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).PixelCoord = coord;
}
pub unsafe fn CNC_MAPEDSEL_TD_CanEnter_Set_53(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).CanEnterResult = result;
}
pub unsafe fn CNC_MAPEDSEL_TD_HouseNull_Set_54(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).HouseNull = value;
}
pub unsafe fn CNC_MAPEDSEL_TD_ScenarioInit_Set_55(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_25)) = value;
}
pub unsafe fn CNC_MAPEDSEL_TD_Object_Set_56(mut idx: i32, mut field: i32, mut value: i64) {
    let mut o: *mut BuildingClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_27))[(idx) as usize]
            as *mut BuildingClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*o).Coord = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*o).Strength = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*o).RTTI = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*o).IsTechnoFlag = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 4 => {
                (*o).IsInfantryFlag = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 5 => {
                (*o).Mission = (value as i32);
                break 'switch;
            }
            __v if __v == 6 => {
                (*o).HealthRatio = (value as i32);
                break 'switch;
            }
            __v if __v == 7 => {
                (*o).OwnerHouse = ((value) as HousesType);
                break 'switch;
            }
            __v if __v == 8 => {
                (*o).PrimaryFacing = (value as i32);
                break 'switch;
            }
            __v if __v == 9 => {
                (*o).IsAllowedToSell = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 10 => {
                (*o).IsToRebuild = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 11 => {
                (*(*o).TypePtr).RTTI = (value as i32);
                break 'switch;
            }
            __v if __v == 12 => {
                (*(*o).TypePtr).IsTurretEquipped = ((value) != (0_i64));
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDSEL_TD_Object_Get_57(mut idx: i32, mut field: i32) -> i64 {
    let mut o: *mut BuildingClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_27))[(idx) as usize]
            as *mut BuildingClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                return ((*o).Coord as i64);
            }
            __v if __v == 1 => {
                return ((*o).Strength as i64);
            }
            __v if __v == 2 => {
                return ((*o).RTTI as i64);
            }
            __v if __v == 3 => {
                return (if (*o).IsTechnoFlag { 1 } else { 0 } as i64);
            }
            __v if __v == 4 => {
                return (if (*o).IsInfantryFlag { 1 } else { 0 } as i64);
            }
            __v if __v == 5 => {
                return ((*o).Mission as i64);
            }
            __v if __v == 6 => {
                return ((*o).HealthRatio as i64);
            }
            __v if __v == 7 => {
                return ((*o).OwnerHouse as i64);
            }
            __v if __v == 8 => {
                return ((*o).PrimaryFacing as i64);
            }
            __v if __v == 9 => {
                return (if (*o).IsAllowedToSell { 1 } else { 0 } as i64);
            }
            __v if __v == 10 => {
                return (if (*o).IsToRebuild { 1 } else { 0 } as i64);
            }
            __v if __v == 11 => {
                return ((*(*o).TypePtr).RTTI as i64);
            }
            __v if __v == 12 => {
                return (if (*(*o).TypePtr).IsTurretEquipped {
                    1
                } else {
                    0
                } as i64);
            }
            __v if __v == 13 => {
                return if !((*o).House).is_null() {
                    ((((*o).House as usize
                        - (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_29))
                            .as_mut_ptr() as usize)
                        / ::std::mem::size_of::<HouseClass>()) as i64)
                } else {
                    (-1_i32 as i64)
                };
            }
            __v if __v == 14 => {
                return (if (*o).IsOwnedByPlayer { 1 } else { 0 } as i64);
            }
            _ => {
                return 0_i64;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn CNC_MAPEDSEL_TD_Current_Add_58(mut idx: i32) {
    (unsafe {
        SelectedObjectsType::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_27))[(idx) as usize]
                as *mut BuildingClass),
        )
    });
}
pub unsafe fn CNC_MAPEDSEL_TD_Base_Add_Node_59(mut obj_idx: i32, mut cell: i64) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)).NodeCount) < (4)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)).Nodes
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)).NodeCount) as usize]
            .Building = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_27))
            [(obj_idx) as usize] as *mut BuildingClass);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)).Nodes
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)).NodeCount) as usize]
            .Coord = (cell as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17))
            .NodeCount
            .postfix_inc();
    }
}
pub unsafe fn CNC_MAPEDSEL_TD_VerifyHouse_Set_60(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_26)).VerifyHouseResult = result;
}
pub unsafe fn CNC_MAPEDSEL_TD_ScenPlayer_Set_61(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_13)) =
        ((value) as ScenarioPlayerType);
}
pub unsafe fn CNC_MAPEDSEL_TD_Buttons_Set_62(mut is_null: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_21)) = if (is_null != 0) {
        std::ptr::null_mut()
    } else {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ButtonsInstance_31))
            as *mut GadgetClass)
    };
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl MapEditClass {
    pub unsafe fn Select_Object(this: *mut Self) -> i32 {
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        let mut rc: i32 = 0;
        x = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_19))).MouseQX;
        y = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_19))).MouseQY;
        cell = (unsafe { Click_Cell_Calc_32(x, y) });
        x = (((x) - ((*this).TacPixelX)) % (24));
        y = (((y) - ((*this).TacPixelY)) % (24));
        object = (unsafe { Cell_Object_33(cell, x, y) });
        if !(!(object).is_null()) {
            if ((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                )
            }) != 0)
            {
                (unsafe { MouseClass::Unselect_All(this) });
                (unsafe { MapEditClass::Popup_Controls(this) });
            }
            rc = -1_i32;
        } else {
            if (!((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                )
            }) != 0))
                || (((unsafe {
                    SelectedObjectsType::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_18,
                        )),
                    )
                }) != 0)
                    && ((object)
                        != (*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_18,
                                )),
                                0,
                            )
                        }))))
            {
                (unsafe { MouseClass::Unselect_All(this) });
                (unsafe { ObjectClass::Select(&raw mut (*object)) });
                (unsafe { Set_Default_Mouse_39(0) });
                (unsafe { Override_Mouse_Shape_40(0) });
                (unsafe { MapEditClass::Popup_Controls(this) });
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_20)),
            )
        });
        (unsafe { Flag_To_Redraw_41(true) });
        return (rc);
    }
}
impl MapEditClass {
    pub unsafe fn Select_Next(this: *mut Self) {
        let mut obj: *mut ObjectClass = std::ptr::null_mut();
        let mut obj_cell: i32 = 0_i32;
        let mut smap_w: i32 = 0_i32;
        let mut smap_h: i32 = 0_i32;
        let mut cell_x: i32 = 0_i32;
        let mut cell_y: i32 = 0_i32;
        let mut tcell_x: i32 = 0_i32;
        let mut tcell_y: i32 = 0_i32;
        obj = (unsafe {
            MapClass::Next_Object(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_24)),
                (*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                        0,
                    )
                })),
            )
        });
        if !(obj).is_null() {
            (unsafe { MouseClass::Unselect_All(this) });
            (unsafe { ObjectClass::Select(&raw mut (*obj)) });
        }
        (unsafe { Set_Default_Mouse_39(0) });
        (unsafe { Override_Mouse_Shape_40(0) });
        (unsafe { MapEditClass::Popup_Controls(this) });
        smap_w = (unsafe { Lepton_To_Cell_7((*this).TacLeptonWidth) });
        smap_h = (unsafe { Lepton_To_Cell_7((*this).TacLeptonHeight) });
        obj_cell = (unsafe {
            Coord_Cell_10(
                (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                        0,
                    )
                })))
                .Coord,
            )
        });
        cell_x = (unsafe { Cell_X_4(obj_cell) });
        cell_y = (unsafe { Cell_Y_5(obj_cell) });
        tcell_x = (unsafe { Coord_XCell_8((*this).TacticalCoord) });
        tcell_y = (unsafe { Coord_YCell_9((*this).TacticalCoord) });
        if ((cell_x) < (tcell_x)) {
            tcell_x = cell_x;
        } else {
            if ((cell_x) >= ((tcell_x) + (smap_w))) {
                tcell_x = (((cell_x) - (smap_w)) + (1));
            }
        }
        if ((cell_y) < (tcell_y)) {
            tcell_y = cell_y;
        } else {
            if ((cell_y) >= ((tcell_y) + (smap_h))) {
                tcell_y = (((cell_y) - (smap_h)) + (1));
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_25)).postfix_inc();
        (unsafe {
            MouseClass::Set_Tactical_Position(
                this,
                (unsafe {
                    let _x: i16 = (unsafe { Cell_To_Lepton_6(tcell_x) });
                    let _y: i16 = (unsafe { Cell_To_Lepton_6(tcell_y) });
                    XY_Coord_0(_x, _y)
                }),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_25)).postfix_dec();
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_20)),
            )
        });
        (unsafe { Flag_To_Redraw_41(true) });
    }
}
impl MapEditClass {
    pub unsafe fn Popup_Controls(this: *mut Self) {
        let mut objtype: *const TechnoTypeClass = std::ptr::null();
        let mut owner: HousesType = (0 as libc::c_char);
        let mut mission_index: i32 = 0_i32;
        let mut strength: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        (unsafe { Remove_A_Button_43(&mut (*(*this).GDIButton)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).NODButton)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).NeutralButton)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).Multi1Button)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).Multi2Button)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).Multi3Button)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).Multi4Button)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).MissionList)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).HealthGauge)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).HealthText)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).FacingDial)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).BaseGauge)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).BaseLabel)) });
        (unsafe { Remove_A_Button_43(&mut (*(*this).MapArea)) });
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
            )
        }) != 0)
        {
            (unsafe { Add_A_Button_42(&mut (*(*this).BaseGauge)) });
            (unsafe { Add_A_Button_42(&mut (*(*this).BaseLabel)) });
            (unsafe { Add_A_Button_42(&mut (*(*this).MapArea)) });
            return;
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) {
            (unsafe { Add_A_Button_42(&mut (*(*this).BaseGauge)) });
            (unsafe { Add_A_Button_42(&mut (*(*this).BaseLabel)) });
            (unsafe { Add_A_Button_42(&mut (*(*this).MapArea)) });
            return;
        }
        objtype = ((unsafe {
            ObjectClass::Class_Of(
                &raw mut (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                        0,
                    )
                }))),
            )
        }) as *const TechnoTypeClass);
        owner = (unsafe {
            ObjectClass::Owner(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                        0,
                    )
                }))
                .cast_const()),
            )
        });
        mission_index = 0;
        i = 0;
        'loop_: while ((i) < (9)) {
            'for_body: {
                if ((unsafe {
                    ObjectClass::Get_Mission(
                        &raw const (*(*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_18,
                                )),
                                0,
                            )
                        }))
                        .cast_const()),
                    )
                }) == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapEditMissions_23))
                    [(i) as usize] as i32))
                {
                    mission_index = i;
                }
            }
            i.postfix_inc();
        }
        strength = (unsafe {
            ObjectClass::Health_Ratio(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                        0,
                    )
                }))
                .cast_const()),
            )
        });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_13)) as i32)
            == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32))
        {
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    HousesType_HOUSE_NEUTRAL,
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_18,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_42(&mut (*(*this).NeutralButton)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    HousesType_HOUSE_MULTI1,
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_18,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_42(&mut (*(*this).Multi1Button)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    HousesType_HOUSE_MULTI2,
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_18,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_42(&mut (*(*this).Multi2Button)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    HousesType_HOUSE_MULTI3,
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_18,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_42(&mut (*(*this).Multi3Button)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    HousesType_HOUSE_MULTI4,
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_18,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_42(&mut (*(*this).Multi4Button)) });
            }
        } else {
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    HousesType_HOUSE_NEUTRAL,
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_18,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_42(&mut (*(*this).NeutralButton)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    HousesType_HOUSE_BAD,
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_18,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_42(&mut (*(*this).NODButton)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    HousesType_HOUSE_GOOD,
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_18,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_42(&mut (*(*this).GDIButton)) });
            }
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_21)).is_null() {
            (unsafe {
                MapEditClass::Set_House_Buttons(
                    this,
                    owner,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_21)),
                    (anon_14_POPUP_GDI as i32),
                )
            });
        }
        'switch: {
            match { (unsafe { ObjectTypeClass::What_Am_I(&raw const (*objtype)) }) } {
                __v if __v == (anon_15_RTTI_UNITTYPE as i32)
                    || __v == (anon_15_RTTI_INFANTRYTYPE as i32)
                    || __v == (anon_15_RTTI_AIRCRAFTTYPE as i32) =>
                {
                    (unsafe {
                        GadgetClass::Set_Selected_Index(
                            &raw mut (*(*this).MissionList),
                            mission_index,
                        )
                    });
                    (unsafe { GadgetClass::Set_Value(&raw mut (*(*this).HealthGauge), strength) });
                    (unsafe {
                        sprintf_63(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_22))
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_18,
                                    )),
                                    0,
                                )
                            })))
                            .Strength)
                                .into()]),
                        )
                    });
                    (unsafe {
                        GadgetClass::Set_Direction(
                            &raw mut (*(*this).FacingDial),
                            (*((*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_18,
                                    )),
                                    0,
                                )
                            })) as *mut TechnoClass))
                                .PrimaryFacing,
                        )
                    });
                    (unsafe { Add_A_Button_42(&mut (*(*this).MissionList)) });
                    (unsafe { Add_A_Button_42(&mut (*(*this).HealthGauge)) });
                    (unsafe { Add_A_Button_42(&mut (*(*this).HealthText)) });
                    (unsafe { Add_A_Button_42(&mut (*(*this).FacingDial)) });
                    break 'switch;
                }
                __v if __v == (anon_15_RTTI_BUILDINGTYPE as i32) => {
                    (unsafe { GadgetClass::Set_Value(&raw mut (*(*this).HealthGauge), strength) });
                    (unsafe {
                        sprintf_63(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_22))
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_18,
                                    )),
                                    0,
                                )
                            })))
                            .Strength)
                                .into()]),
                        )
                    });
                    (unsafe { Add_A_Button_42(&mut (*(*this).HealthGauge)) });
                    (unsafe { Add_A_Button_42(&mut (*(*this).HealthText)) });
                    if (*objtype).IsTurretEquipped {
                        (unsafe {
                            GadgetClass::Set_Direction(
                                &raw mut (*(*this).FacingDial),
                                (*((*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_18,
                                        )),
                                        0,
                                    )
                                })) as *mut TechnoClass))
                                    .PrimaryFacing,
                            )
                        });
                        (unsafe { Add_A_Button_42(&mut (*(*this).FacingDial)) });
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        (unsafe { Add_A_Button_42(&mut (*(*this).BaseGauge)) });
        (unsafe { Add_A_Button_42(&mut (*(*this).BaseLabel)) });
        (unsafe { Add_A_Button_42(&mut (*(*this).MapArea)) });
    }
}
impl MapEditClass {
    pub unsafe fn Grab_Object(this: *mut Self) {
        let mut cell: i32 = 0_i32;
        if ((unsafe {
            SelectedObjectsType::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
            )
        }) != 0)
        {
            (*this).GrabbedObject = (*(unsafe {
                SelectedObjectsType::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                    0,
                )
            }));
            cell = (unsafe { Coord_Cell_10((*(*this).GrabbedObject).Coord) });
            (*this).GrabOffset = ((cell) - ((*this).ZoneCell));
        }
    }
}
impl MapEditClass {
    pub unsafe fn Move_Grabbed_Object(this: *mut Self) -> i32 {
        let mut new_coord: i32 = 0;
        let mut retval: i32 = -1_i32;
        (unsafe { ObjectClass::Mark(&raw mut (*(*this).GrabbedObject), 1) });
        if (unsafe { ObjectClass::Is_Infantry(&raw const (*((*this).GrabbedObject).cast_const())) })
        {
            if (unsafe {
                Is_Spot_Free_37(
                    (unsafe {
                        Pixel_To_Coord_34(
                            (unsafe { Get_Mouse_X_35() }),
                            (unsafe { Get_Mouse_Y_36() }),
                        )
                    }),
                )
            }) {
                new_coord = (unsafe {
                    Closest_Free_Spot_38(
                        (unsafe {
                            Pixel_To_Coord_34(
                                (unsafe { Get_Mouse_X_35() }),
                                (unsafe { Get_Mouse_Y_36() }),
                            )
                        }),
                    )
                });
                (unsafe {
                    let _coord: i32 = (*(*this).GrabbedObject).Coord;
                    InfantryClass::Clear_Occupy_Bit(
                        &raw mut (*((*this).GrabbedObject as *mut InfantryClass)),
                        _coord,
                    )
                });
            } else {
                new_coord = (Default::default() as i32);
            }
        } else {
            new_coord = (unsafe { Cell_Coord_11((((*this).ZoneCell) + ((*this).GrabOffset))) });
            if ((unsafe {
                ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
            }) == (anon_15_RTTI_BUILDING as i32))
                || ((unsafe {
                    ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
                }) == (anon_15_RTTI_TERRAIN as i32))
            {
                new_coord = ((new_coord as i64) & 4278255360_i64) as i32;
            }
            if ((unsafe {
                ObjectClass::Can_Enter_Cell(
                    &raw mut (*(*this).GrabbedObject),
                    (unsafe { Coord_Cell_10(new_coord) }),
                )
            }) != (0))
            {
                new_coord = (Default::default() as i32);
            }
        }
        if !((new_coord as i64).is_null()) {
            if ((unsafe {
                ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
            }) == (anon_15_RTTI_BUILDING as i32))
                && (!(unsafe {
                    BaseClass::Get_Node(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)),
                        ((*this).GrabbedObject as *mut BuildingClass),
                    )
                })
                .is_null())
            {
                (*(unsafe {
                    BaseClass::Get_Node(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)),
                        ((*this).GrabbedObject as *mut BuildingClass),
                    )
                }))
                .Coord = new_coord;
            }
            (*(*this).GrabbedObject).Coord = new_coord;
            retval = 0;
        }
        (unsafe { ObjectClass::Mark(&raw mut (*(*this).GrabbedObject), 2) });
        if (unsafe { ObjectClass::Is_Infantry(&raw const (*((*this).GrabbedObject).cast_const())) })
        {
            (unsafe {
                InfantryClass::Set_Occupy_Bit(
                    &raw mut (*((*this).GrabbedObject as *mut InfantryClass)),
                    new_coord,
                )
            });
        }
        (unsafe { Set_Default_Mouse_39(0) });
        (unsafe { Override_Mouse_Shape_40(0) });
        (unsafe { Flag_To_Redraw_41(true) });
        return (retval);
    }
}
impl MapEditClass {
    pub unsafe fn Change_House(this: *mut Self, mut newhouse: HousesType) -> bool {
        let mut tp: *mut TechnoClass = std::ptr::null_mut();
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
            )
        }) != 0)
        {
            return (false);
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) {
            return (false);
        }
        if ((unsafe {
            ObjectClass::What_Am_I(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) == (anon_15_RTTI_BUILDING as i32))
            && (unsafe {
                BaseClass::Is_Node(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)),
                    ((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_18,
                            )),
                            0,
                        )
                    })) as *mut BuildingClass),
                )
            })
        {
            return (false);
        }
        if (unsafe { HouseClass::As_Pointer((newhouse as i32)) }).is_null() {
            return (false);
        }
        if !(unsafe {
            MapEditClass::Verify_House(
                this,
                newhouse,
                (unsafe {
                    ObjectClass::Class_Of(
                        &raw mut (*(*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_18,
                                )),
                                0,
                            )
                        }))),
                    )
                }),
            )
        }) {
            return (false);
        }
        tp = ((*(unsafe {
            SelectedObjectsType::operator_index(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_18)),
                0,
            )
        })) as *mut TechnoClass);
        (*tp).House = (unsafe { HouseClass::As_Pointer((newhouse as i32)) });
        return (true);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_26);
    std::cell::LazyCell::force(&*&raw const ObjectTable_27);
    std::cell::LazyCell::force(&*&raw const TypeTable_28);
    std::cell::LazyCell::force(&*&raw const HouseTable_29);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_30);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_16);
    std::cell::LazyCell::force(&*&raw const Base_17);
    std::cell::LazyCell::force(&*&raw const CurrentObject_18);
    std::cell::LazyCell::force(&*&raw const _Kbd_19);
    std::cell::LazyCell::force(&*&raw const HiddenPage_20);
    std::cell::LazyCell::force(&*&raw const ScenPlayer_13);
    std::cell::LazyCell::force(&*&raw const Buttons_21);
    std::cell::LazyCell::force(&*&raw const ButtonsInstance_31);
    std::cell::LazyCell::force(&*&raw const Map_24);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_25);
    std::cell::LazyCell::force(&*&raw const HealthBuf_22);
    std::cell::LazyCell::force(&*&raw const MapEditMissions_23);
}
