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
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type ScenarioPlayerEnum = libc::c_char;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NONE: ScenarioPlayerEnum = -1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_SPAIN: ScenarioPlayerEnum = 0;
pub const ScenarioPlayerEnum_SCEN_PLAYER_GREECE: ScenarioPlayerEnum = 1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_USSR: ScenarioPlayerEnum = 2;
pub const ScenarioPlayerEnum_SCEN_PLAYER_JP: ScenarioPlayerEnum = 3;
pub const ScenarioPlayerEnum_SCEN_PLAYER_2PLAYER: ScenarioPlayerEnum = 4;
pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 5;
pub const ScenarioPlayerEnum_SCEN_PLAYER_COUNT: ScenarioPlayerEnum = 6;
pub const ScenarioPlayerEnum_SCEN_PLAYER_FIRST: ScenarioPlayerEnum = 0;
pub type ScenarioDirEnum = libc::c_char;
pub const ScenarioDirEnum_SCEN_DIR_NONE: ScenarioDirEnum = -1;
pub const ScenarioDirEnum_SCEN_DIR_EAST: ScenarioDirEnum = 0;
pub const ScenarioDirEnum_SCEN_DIR_WEST: ScenarioDirEnum = 1;
pub const ScenarioDirEnum_SCEN_DIR_COUNT: ScenarioDirEnum = 2;
pub const ScenarioDirEnum_SCEN_DIR_FIRST: ScenarioDirEnum = 0;
pub type ScenarioVarEnum = libc::c_char;
pub const ScenarioVarEnum_SCEN_VAR_NONE: ScenarioVarEnum = -1;
pub const ScenarioVarEnum_SCEN_VAR_A: ScenarioVarEnum = 0;
pub const ScenarioVarEnum_SCEN_VAR_B: ScenarioVarEnum = 1;
pub const ScenarioVarEnum_SCEN_VAR_C: ScenarioVarEnum = 2;
pub const ScenarioVarEnum_SCEN_VAR_D: ScenarioVarEnum = 3;
pub const ScenarioVarEnum_SCEN_VAR_COUNT: ScenarioVarEnum = 4;
pub const ScenarioVarEnum_SCEN_VAR_LOSE: ScenarioVarEnum = 5;
pub const ScenarioVarEnum_SCEN_VAR_FIRST: ScenarioVarEnum = 0;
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
pub struct tagSAFEARRAYBOUND {
    pub lLbound: i32,
    pub cElements: u32,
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
pub struct tagSAFEARRAY {
    pub vt: u16,
    pub dims: u32,
    pub cElements: u32,
    pub data: *mut ::libc::c_void,
}
pub type GameStateRequestEnum = u32;
pub const GameStateRequestEnum_GAME_STATE_NONE: GameStateRequestEnum = 0;
pub const GameStateRequestEnum_GAME_STATE_STATIC_MAP: GameStateRequestEnum = 1;
pub const GameStateRequestEnum_GAME_STATE_DYNAMIC_MAP: GameStateRequestEnum = 2;
pub const GameStateRequestEnum_GAME_STATE_LAYERS: GameStateRequestEnum = 3;
pub const GameStateRequestEnum_GAME_STATE_SIDEBAR: GameStateRequestEnum = 4;
pub const GameStateRequestEnum_GAME_STATE_PLACEMENT: GameStateRequestEnum = 5;
pub const GameStateRequestEnum_GAME_STATE_SHROUD: GameStateRequestEnum = 6;
pub const GameStateRequestEnum_GAME_STATE_OCCUPIER: GameStateRequestEnum = 7;
pub const GameStateRequestEnum_GAME_STATE_PLAYER_INFO: GameStateRequestEnum = 8;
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
pub struct CNCStaticCellStruct {
    pub TemplateTypeName: [libc::c_char; 32],
    pub IconNumber: i32,
}
pub type CnCTheaterType = i32;
pub const CnCTheaterType_CNC_THEATER_NONE: CnCTheaterType = -1;
pub const CnCTheaterType_CNC_THEATER_DESERT: CnCTheaterType = 0;
pub const CnCTheaterType_CNC_THEATER_JUNGLE: CnCTheaterType = 1;
pub const CnCTheaterType_CNC_THEATER_TEMPERATE: CnCTheaterType = 2;
pub const CnCTheaterType_CNC_THEATER_WINTER: CnCTheaterType = 3;
pub const CnCTheaterType_CNC_THEATER_COUNT: CnCTheaterType = 4;
pub const CnCTheaterType_CNC_THEATER_FIRST: CnCTheaterType = 0;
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
pub struct CNCMapDataStruct {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub OriginalMapCellX: i32,
    pub OriginalMapCellY: i32,
    pub OriginalMapCellWidth: i32,
    pub OriginalMapCellHeight: i32,
    pub Theater: CnCTheaterType,
    pub ScenarioName: [libc::c_char; 512],
    pub StaticCells: [CNCStaticCellStruct; 16384],
}
impl Default for CNCMapDataStruct {
    fn default() -> Self {
        unsafe {
            CNCMapDataStruct {
                MapCellX: 0_i32,
                MapCellY: 0_i32,
                MapCellWidth: 0_i32,
                MapCellHeight: 0_i32,
                OriginalMapCellX: 0_i32,
                OriginalMapCellY: 0_i32,
                OriginalMapCellWidth: 0_i32,
                OriginalMapCellHeight: 0_i32,
                Theater: 0_i32,
                ScenarioName: [(0 as libc::c_char); 512],
                StaticCells: [<CNCStaticCellStruct>::default(); 16384],
            }
        }
    }
}
pub type DllObjectTypeEnum = u32;
pub const DllObjectTypeEnum_UNKNOWN: DllObjectTypeEnum = 0;
pub const DllObjectTypeEnum_INFANTRY: DllObjectTypeEnum = 1;
pub const DllObjectTypeEnum_UNIT: DllObjectTypeEnum = 2;
pub const DllObjectTypeEnum_AIRCRAFT: DllObjectTypeEnum = 3;
pub const DllObjectTypeEnum_BUILDING: DllObjectTypeEnum = 4;
pub const DllObjectTypeEnum_TERRAIN: DllObjectTypeEnum = 5;
pub const DllObjectTypeEnum_ANIM: DllObjectTypeEnum = 6;
pub const DllObjectTypeEnum_BULLET: DllObjectTypeEnum = 7;
pub const DllObjectTypeEnum_OVERLAY: DllObjectTypeEnum = 8;
pub const DllObjectTypeEnum_SMUDGE: DllObjectTypeEnum = 9;
pub const DllObjectTypeEnum_OBJECT: DllObjectTypeEnum = 10;
pub const DllObjectTypeEnum_SPECIAL: DllObjectTypeEnum = 11;
pub const DllObjectTypeEnum_INFANTRY_TYPE: DllObjectTypeEnum = 12;
pub const DllObjectTypeEnum_UNIT_TYPE: DllObjectTypeEnum = 13;
pub const DllObjectTypeEnum_AIRCRAFT_TYPE: DllObjectTypeEnum = 14;
pub const DllObjectTypeEnum_BUILDING_TYPE: DllObjectTypeEnum = 15;
pub const DllObjectTypeEnum_VESSEL: DllObjectTypeEnum = 16;
pub const DllObjectTypeEnum_VESSEL_TYPE: DllObjectTypeEnum = 17;
pub type DllActionTypeEnum = u8;
pub const DllActionTypeEnum_DAT_NONE: DllActionTypeEnum = 0;
pub const DllActionTypeEnum_DAT_MOVE: DllActionTypeEnum = 1;
pub const DllActionTypeEnum_DAT_NOMOVE: DllActionTypeEnum = 2;
pub const DllActionTypeEnum_DAT_ENTER: DllActionTypeEnum = 3;
pub const DllActionTypeEnum_DAT_SELF: DllActionTypeEnum = 4;
pub const DllActionTypeEnum_DAT_ATTACK: DllActionTypeEnum = 5;
pub const DllActionTypeEnum_DAT_ATTACK_OUT_OF_RANGE: DllActionTypeEnum = 6;
pub const DllActionTypeEnum_DAT_GUARD: DllActionTypeEnum = 7;
pub const DllActionTypeEnum_DAT_SELECT: DllActionTypeEnum = 8;
pub const DllActionTypeEnum_DAT_CAPTURE: DllActionTypeEnum = 9;
pub const DllActionTypeEnum_DAT_SABOTAGE: DllActionTypeEnum = 10;
pub const DllActionTypeEnum_DAT_HEAL: DllActionTypeEnum = 11;
pub const DllActionTypeEnum_DAT_DAMAGE: DllActionTypeEnum = 12;
pub const DllActionTypeEnum_DAT_TOGGLE_PRIMARY: DllActionTypeEnum = 13;
pub const DllActionTypeEnum_DAT_CANT_DEPLOY: DllActionTypeEnum = 14;
pub const DllActionTypeEnum_DAT_REPAIR: DllActionTypeEnum = 15;
pub const DllActionTypeEnum_DAT_CANT_REPAIR: DllActionTypeEnum = 16;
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
pub struct CNCObjectLineStruct {
    pub X: i32,
    pub Y: i32,
    pub X1: i32,
    pub Y1: i32,
    pub Frame: i32,
    pub Color: u8,
}
pub static mut VISIBLE_FLAGS_ALL_0: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 4294967295_u32 });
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
pub struct CNCObjectStruct {
    pub CNCInternalObjectPointer: *mut ::libc::c_void,
    pub TypeName: [libc::c_char; 16],
    pub AssetName: [libc::c_char; 16],
    pub Type: DllObjectTypeEnum,
    pub ID: i32,
    pub BaseObjectID: i32,
    pub BaseObjectType: DllObjectTypeEnum,
    pub PositionX: i32,
    pub PositionY: i32,
    pub Width: i32,
    pub Height: i32,
    pub Altitude: i32,
    pub SortOrder: i32,
    pub Scale: i32,
    pub DrawFlags: i32,
    pub MaxStrength: i16,
    pub Strength: i16,
    pub ShapeIndex: u16,
    pub CellX: u16,
    pub CellY: u16,
    pub CenterCoordX: u16,
    pub CenterCoordY: u16,
    pub SimLeptonX: i16,
    pub SimLeptonY: i16,
    pub DimensionX: u8,
    pub DimensionY: u8,
    pub Rotation: u8,
    pub MaxSpeed: u8,
    pub Owner: libc::c_char,
    pub RemapColor: libc::c_char,
    pub SubObject: libc::c_char,
    pub IsSelectable: bool,
    pub IsSelectedMask: u32,
    pub IsRepairing: bool,
    pub IsDumping: bool,
    pub IsTheaterSpecific: bool,
    pub FlashingFlags: u32,
    pub Cloak: u8,
    pub CanRepair: bool,
    pub CanDemolish: bool,
    pub CanDemolishUnit: bool,
    pub OccupyList: [i16; 36],
    pub OccupyListLength: i32,
    pub Pips: [i32; 18],
    pub NumPips: i32,
    pub MaxPips: i32,
    pub Lines: [CNCObjectLineStruct; 3],
    pub NumLines: i32,
    pub RecentlyCreated: bool,
    pub IsALoaner: bool,
    pub IsFactory: bool,
    pub IsPrimaryFactory: bool,
    pub IsDeployable: bool,
    pub IsAntiGround: bool,
    pub IsAntiAircraft: bool,
    pub IsSubSurface: bool,
    pub IsNominal: bool,
    pub IsDog: bool,
    pub IsIronCurtain: bool,
    pub IsInFormation: bool,
    pub CanMove: [bool; 32],
    pub CanFire: [bool; 32],
    pub CanDeploy: bool,
    pub CanHarvest: bool,
    pub CanPlaceBombs: bool,
    pub IsFixedWingedAircraft: bool,
    pub IsFake: bool,
    pub ControlGroup: u8,
    pub VisibleFlags: u32,
    pub SpiedByFlags: u32,
    pub ProductionAssetName: [libc::c_char; 16],
    pub OverrideDisplayName: *const libc::c_char,
    pub ActionWithSelected: [DllActionTypeEnum; 32],
}
impl Default for CNCObjectStruct {
    fn default() -> Self {
        unsafe {
            CNCObjectStruct {
                CNCInternalObjectPointer: std::ptr::null_mut(),
                TypeName: [(0 as libc::c_char); 16],
                AssetName: [(0 as libc::c_char); 16],
                Type: 0_u32,
                ID: 0_i32,
                BaseObjectID: 0_i32,
                BaseObjectType: 0_u32,
                PositionX: 0_i32,
                PositionY: 0_i32,
                Width: 0_i32,
                Height: 0_i32,
                Altitude: 0_i32,
                SortOrder: 0_i32,
                Scale: 0_i32,
                DrawFlags: 0_i32,
                MaxStrength: 0_i16,
                Strength: 0_i16,
                ShapeIndex: 0_u16,
                CellX: 0_u16,
                CellY: 0_u16,
                CenterCoordX: 0_u16,
                CenterCoordY: 0_u16,
                SimLeptonX: 0_i16,
                SimLeptonY: 0_i16,
                DimensionX: 0_u8,
                DimensionY: 0_u8,
                Rotation: 0_u8,
                MaxSpeed: 0_u8,
                Owner: (0 as libc::c_char),
                RemapColor: (0 as libc::c_char),
                SubObject: (0 as libc::c_char),
                IsSelectable: false,
                IsSelectedMask: 0_u32,
                IsRepairing: false,
                IsDumping: false,
                IsTheaterSpecific: false,
                FlashingFlags: 0_u32,
                Cloak: 0_u8,
                CanRepair: false,
                CanDemolish: false,
                CanDemolishUnit: false,
                OccupyList: [0_i16; 36],
                OccupyListLength: 0_i32,
                Pips: [0_i32; 18],
                NumPips: 0_i32,
                MaxPips: 0_i32,
                Lines: [<CNCObjectLineStruct>::default(); 3],
                NumLines: 0_i32,
                RecentlyCreated: false,
                IsALoaner: false,
                IsFactory: false,
                IsPrimaryFactory: false,
                IsDeployable: false,
                IsAntiGround: false,
                IsAntiAircraft: false,
                IsSubSurface: false,
                IsNominal: false,
                IsDog: false,
                IsIronCurtain: false,
                IsInFormation: false,
                CanMove: [false; 32],
                CanFire: [false; 32],
                CanDeploy: false,
                CanHarvest: false,
                CanPlaceBombs: false,
                IsFixedWingedAircraft: false,
                IsFake: false,
                ControlGroup: 0_u8,
                VisibleFlags: 0_u32,
                SpiedByFlags: 0_u32,
                ProductionAssetName: [(0 as libc::c_char); 16],
                OverrideDisplayName: std::ptr::null(),
                ActionWithSelected: [0_u8; 32],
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
pub struct CNCObjectListStruct {
    pub Count: i32,
    pub Objects: [CNCObjectStruct; 1],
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
pub struct CNCPlacementCellInfoStruct {
    pub PassesProximityCheck: bool,
    pub GenerallyClear: bool,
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
pub struct CNCPlacementInfoStruct {
    pub Count: i32,
    pub CellInfo: [CNCPlacementCellInfoStruct; 1],
}
pub type DllSuperweaponTypeEnum = u32;
pub const DllSuperweaponTypeEnum_SW_NONE: DllSuperweaponTypeEnum = 0;
pub const DllSuperweaponTypeEnum_SW_UNKNOWN: DllSuperweaponTypeEnum = 1;
pub const DllSuperweaponTypeEnum_SW_NUKE: DllSuperweaponTypeEnum = 2;
pub const DllSuperweaponTypeEnum_SW_AIR_STRIKE: DllSuperweaponTypeEnum = 3;
pub const DllSuperweaponTypeEnum_SW_ION_CANNON: DllSuperweaponTypeEnum = 4;
pub const DllSuperweaponTypeEnum_SW_SONAR_PULSE: DllSuperweaponTypeEnum = 5;
pub const DllSuperweaponTypeEnum_SW_CHRONOSPHERE: DllSuperweaponTypeEnum = 6;
pub const DllSuperweaponTypeEnum_SW_PARA_BOMB: DllSuperweaponTypeEnum = 7;
pub const DllSuperweaponTypeEnum_SW_PARA_INFANTRY: DllSuperweaponTypeEnum = 8;
pub const DllSuperweaponTypeEnum_SW_SPY_MISSION: DllSuperweaponTypeEnum = 9;
pub const DllSuperweaponTypeEnum_SW_IRON_CURTAIN: DllSuperweaponTypeEnum = 10;
pub const DllSuperweaponTypeEnum_SW_GPS: DllSuperweaponTypeEnum = 11;
pub const DllSuperweaponTypeEnum_SW_CHRONOSPHERE_DESTINATION: DllSuperweaponTypeEnum = 12;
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
pub struct CNCSidebarEntryStruct {
    pub AssetName: [libc::c_char; 16],
    pub BuildableType: i32,
    pub BuildableID: i32,
    pub Type: DllObjectTypeEnum,
    pub SuperWeaponType: DllSuperweaponTypeEnum,
    pub Cost: i32,
    pub PowerProvided: i32,
    pub BuildTime: i32,
    pub Progress: f32,
    pub PlacementList: [i16; 36],
    pub PlacementListLength: i32,
    pub Completed: bool,
    pub Constructing: bool,
    pub ConstructionOnHold: bool,
    pub Busy: bool,
    pub BuildableViaCapture: bool,
    pub Fake: bool,
}
impl Default for CNCSidebarEntryStruct {
    fn default() -> Self {
        unsafe {
            CNCSidebarEntryStruct {
                AssetName: [(0 as libc::c_char); 16],
                BuildableType: 0_i32,
                BuildableID: 0_i32,
                Type: 0_u32,
                SuperWeaponType: 0_u32,
                Cost: 0_i32,
                PowerProvided: 0_i32,
                BuildTime: 0_i32,
                Progress: 0_f32,
                PlacementList: [0_i16; 36],
                PlacementListLength: 0_i32,
                Completed: false,
                Constructing: false,
                ConstructionOnHold: false,
                Busy: false,
                BuildableViaCapture: false,
                Fake: false,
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
pub struct CNCSidebarStruct {
    pub EntryCount: [i32; 2],
    pub Credits: i32,
    pub CreditsCounter: i32,
    pub Tiberium: i32,
    pub MaxTiberium: i32,
    pub PowerProduced: i32,
    pub PowerDrained: i32,
    pub MissionTimer: i32,
    pub UnitsKilled: u32,
    pub BuildingsKilled: u32,
    pub UnitsLost: u32,
    pub BuildingsLost: u32,
    pub TotalHarvestedCredits: u32,
    pub RepairBtnEnabled: bool,
    pub SellBtnEnabled: bool,
    pub RadarMapActive: bool,
    pub Entries: [CNCSidebarEntryStruct; 1],
}
pub type SidebarRequestEnum = u32;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION: SidebarRequestEnum = 0;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION: SidebarRequestEnum = 1;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION: SidebarRequestEnum = 2;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT: SidebarRequestEnum = 3;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_PLACE: SidebarRequestEnum = 4;
pub const SidebarRequestEnum_SIDEBAR_CANCEL_PLACE: SidebarRequestEnum = 5;
pub const SidebarRequestEnum_SIDEBAR_CLICK_REPAIR: SidebarRequestEnum = 6;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_ENABLE_QUEUE: SidebarRequestEnum = 7;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_DISABLE_QUEUE: SidebarRequestEnum = 8;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION_MULTI: SidebarRequestEnum = 9;
pub const SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION_MULTI: SidebarRequestEnum = 10;
pub type SuperWeaponRequestEnum = u32;
pub const SuperWeaponRequestEnum_SUPERWEAPON_REQUEST_PLACE_SUPER_WEAPON: SuperWeaponRequestEnum = 0;
pub type ControlGroupRequestEnum = u32;
pub const ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_CREATE: ControlGroupRequestEnum = 0;
pub const ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_TOGGLE: ControlGroupRequestEnum = 1;
pub const ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_ADDITIVE_SELECTION:
    ControlGroupRequestEnum = 2;
pub type InputRequestEnum = u32;
pub const InputRequestEnum_INPUT_REQUEST_NONE: InputRequestEnum = 0;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_MOVE: InputRequestEnum = 1;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_LEFT_CLICK: InputRequestEnum = 2;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_RIGHT_DOWN: InputRequestEnum = 3;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_RIGHT_CLICK: InputRequestEnum = 4;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_AREA: InputRequestEnum = 5;
pub const InputRequestEnum_INPUT_REQUEST_MOUSE_AREA_ADDITIVE: InputRequestEnum = 6;
pub const InputRequestEnum_INPUT_REQUEST_SELL_AT_POSITION: InputRequestEnum = 7;
pub const InputRequestEnum_INPUT_REQUEST_SELECT_AT_POSITION: InputRequestEnum = 8;
pub const InputRequestEnum_INPUT_REQUEST_COMMAND_AT_POSITION: InputRequestEnum = 9;
pub const InputRequestEnum_INPUT_REQUEST_SPECIAL_KEYS: InputRequestEnum = 10;
pub const InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_1_AT_POSITION: InputRequestEnum = 11;
pub const InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_2_AT_POSITION: InputRequestEnum = 12;
pub const InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_3_AT_POSITION: InputRequestEnum = 13;
pub const InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_4_AT_POSITION: InputRequestEnum = 14;
pub type StructureRequestEnum = u32;
pub const StructureRequestEnum_INPUT_STRUCTURE_NONE: StructureRequestEnum = 0;
pub const StructureRequestEnum_INPUT_STRUCTURE_REPAIR_START: StructureRequestEnum = 1;
pub const StructureRequestEnum_INPUT_STRUCTURE_REPAIR: StructureRequestEnum = 2;
pub const StructureRequestEnum_INPUT_STRUCTURE_SELL_START: StructureRequestEnum = 3;
pub const StructureRequestEnum_INPUT_STRUCTURE_SELL: StructureRequestEnum = 4;
pub const StructureRequestEnum_INPUT_STRUCTURE_CANCEL: StructureRequestEnum = 5;
pub type UnitRequestEnum = u32;
pub const UnitRequestEnum_INPUT_UNIT_NONE: UnitRequestEnum = 0;
pub const UnitRequestEnum_INPUT_UNIT_SCATTER: UnitRequestEnum = 1;
pub const UnitRequestEnum_INPUT_UNIT_SELECT_NEXT: UnitRequestEnum = 2;
pub const UnitRequestEnum_INPUT_UNIT_SELECT_PREVIOUS: UnitRequestEnum = 3;
pub const UnitRequestEnum_INPUT_UNIT_GUARD_MODE: UnitRequestEnum = 4;
pub const UnitRequestEnum_INPUT_UNIT_STOP: UnitRequestEnum = 5;
pub const UnitRequestEnum_INPUT_UNIT_FORMATION_TOGGLE: UnitRequestEnum = 6;
pub const UnitRequestEnum_INPUT_UNIT_QUEUED_MOVEMENT_ON: UnitRequestEnum = 7;
pub const UnitRequestEnum_INPUT_UNIT_QUEUED_MOVEMENT_OFF: UnitRequestEnum = 8;
pub type GameRequestEnum = u32;
pub const GameRequestEnum_INPUT_GAME_MOVIE_DONE: GameRequestEnum = 0;
pub const GameRequestEnum_INPUT_GAME_LOADING_DONE: GameRequestEnum = 1;
pub type BeaconRequestEnum = u32;
pub const BeaconRequestEnum_INPUT_BEACON_NONE: BeaconRequestEnum = 0;
pub const BeaconRequestEnum_INPUT_BEACON_PLACE: BeaconRequestEnum = 1;
pub type SpecialKeyRequestEnum = u32;
pub const SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_CTRL: SpecialKeyRequestEnum = 1;
pub const SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_ALT: SpecialKeyRequestEnum = 2;
pub const SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_SHIFT: SpecialKeyRequestEnum = 4;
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
pub struct CNCDynamicMapEntryStruct {
    pub AssetName: [libc::c_char; 16],
    pub PositionX: i32,
    pub PositionY: i32,
    pub Width: i32,
    pub Height: i32,
    pub Type: i16,
    pub Owner: libc::c_char,
    pub DrawFlags: i32,
    pub CellX: u8,
    pub CellY: u8,
    pub ShapeIndex: u8,
    pub IsSmudge: bool,
    pub IsOverlay: bool,
    pub IsResource: bool,
    pub IsSellable: bool,
    pub IsTheaterShape: bool,
    pub IsFlag: bool,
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
pub struct CNCDynamicMapStruct {
    pub VortexActive: bool,
    pub VortexX: i32,
    pub VortexY: i32,
    pub VortexWidth: i32,
    pub VortexHeight: i32,
    pub Count: i32,
    pub Entries: [CNCDynamicMapEntryStruct; 1],
}
pub type EventCallbackType = i32;
pub const EventCallbackType_CALLBACK_EVENT_INVALID: EventCallbackType = -1;
pub const EventCallbackType_CALLBACK_EVENT_SOUND_EFFECT: EventCallbackType = 0;
pub const EventCallbackType_CALLBACK_EVENT_SPEECH: EventCallbackType = 1;
pub const EventCallbackType_CALLBACK_EVENT_GAME_OVER: EventCallbackType = 2;
pub const EventCallbackType_CALLBACK_EVENT_DEBUG_PRINT: EventCallbackType = 3;
pub const EventCallbackType_CALLBACK_EVENT_MOVIE: EventCallbackType = 4;
pub const EventCallbackType_CALLBACK_EVENT_MESSAGE: EventCallbackType = 5;
pub const EventCallbackType_CALLBACK_EVENT_UPDATE_MAP_CELL: EventCallbackType = 6;
pub const EventCallbackType_CALLBACK_EVENT_ACHIEVEMENT: EventCallbackType = 7;
pub const EventCallbackType_CALLBACK_EVENT_STORE_CARRYOVER_OBJECTS: EventCallbackType = 8;
pub const EventCallbackType_CALLBACK_EVENT_SPECIAL_WEAPON_TARGETTING: EventCallbackType = 9;
pub const EventCallbackType_CALLBACK_EVENT_BRIEFING_SCREEN: EventCallbackType = 10;
pub const EventCallbackType_CALLBACK_EVENT_CENTER_CAMERA: EventCallbackType = 11;
pub const EventCallbackType_CALLBACK_EVENT_PING: EventCallbackType = 12;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GameOverMultiPlayerStatsStruct {
    pub GlyphXPlayerID: i64,
    pub IsHuman: bool,
    pub WasHuman: bool,
    pub IsWinner: bool,
    pub ResourcesGathered: i32,
    pub TotalUnitsKilled: i32,
    pub TotalStructuresKilled: i32,
    pub Efficiency: i32,
    pub Score: i32,
}
impl DefaultConstructibleUnsafe for GameOverMultiPlayerStatsStruct {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GlyphXPlayerID).write(0_i64);
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).WasHuman).write(false);
        (&raw mut (*this).IsWinner).write(false);
        (&raw mut (*this).ResourcesGathered).write(0);
        (&raw mut (*this).TotalUnitsKilled).write(0);
        (&raw mut (*this).TotalStructuresKilled).write(0);
        (&raw mut (*this).Efficiency).write(0);
        (&raw mut (*this).Score).write(0);
    }
}
impl Default for GameOverMultiPlayerStatsStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOverMultiPlayerStatsStruct =
                    <GameOverMultiPlayerStatsStruct>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type EventCallbackMessageEnum = u32;
pub const EventCallbackMessageEnum_MESSAGE_TYPE_DIRECT: EventCallbackMessageEnum = 0;
pub const EventCallbackMessageEnum_MESSAGE_TYPE_PLAYER_DEFEATED: EventCallbackMessageEnum = 1;
pub const EventCallbackMessageEnum_MESSAGE_TYPE_COMPUTER_TAUNT: EventCallbackMessageEnum = 2;
pub const EventCallbackMessageEnum_MESSAGE_TYPE_PLAYER_DISCONNECTED: EventCallbackMessageEnum = 3;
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
pub struct EventCallbackStruct__anonymous_union__SoundEffectEvent {
    pub SFXIndex: i32,
    pub Variation: i32,
    pub PixelX: i32,
    pub PixelY: i32,
    pub PlayerID: i32,
    pub SoundEffectName: [libc::c_char; 16],
    pub SoundEffectPriority: i32,
    pub SoundEffectContext: i32,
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
pub struct EventCallbackStruct__anonymous_union__SpeechEvent {
    pub SpeechIndex: i32,
    pub PlayerID: i32,
    pub SpeechName: [libc::c_char; 16],
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct EventCallbackStruct__anonymous_union__GameOverEvent {
    pub Multiplayer: bool,
    pub IsHuman: bool,
    pub PlayerWins: bool,
    pub MovieName: *const libc::c_char,
    pub MovieName2: *const libc::c_char,
    pub MovieName3: *const libc::c_char,
    pub MovieName4: *const libc::c_char,
    pub AfterScoreMovieName: *const libc::c_char,
    pub Score: i32,
    pub Leadership: i32,
    pub Efficiency: i32,
    pub CategoryTotal: i32,
    pub NODKilled: i32,
    pub GDIKilled: i32,
    pub CiviliansKilled: i32,
    pub NODBuildingsDestroyed: i32,
    pub GDIBuildingsDestroyed: i32,
    pub CiviliansBuildingsDestroyed: i32,
    pub RemainingCredits: i32,
    pub SabotagedStructureType: i32,
    pub TimerRemaining: i32,
    pub MultiPlayerTotalPlayers: i32,
    pub MultiPlayerPlayersData: [GameOverMultiPlayerStatsStruct; 8],
}
impl DefaultConstructibleUnsafe for EventCallbackStruct__anonymous_union__GameOverEvent {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Multiplayer).write(false);
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).PlayerWins).write(false);
        (&raw mut (*this).MovieName).write(std::ptr::null());
        (&raw mut (*this).MovieName2).write(std::ptr::null());
        (&raw mut (*this).MovieName3).write(std::ptr::null());
        (&raw mut (*this).MovieName4).write(std::ptr::null());
        (&raw mut (*this).AfterScoreMovieName).write(std::ptr::null());
        (&raw mut (*this).Score).write(0_i32);
        (&raw mut (*this).Leadership).write(0_i32);
        (&raw mut (*this).Efficiency).write(0_i32);
        (&raw mut (*this).CategoryTotal).write(0_i32);
        (&raw mut (*this).NODKilled).write(0_i32);
        (&raw mut (*this).GDIKilled).write(0_i32);
        (&raw mut (*this).CiviliansKilled).write(0_i32);
        (&raw mut (*this).NODBuildingsDestroyed).write(0_i32);
        (&raw mut (*this).GDIBuildingsDestroyed).write(0_i32);
        (&raw mut (*this).CiviliansBuildingsDestroyed).write(0_i32);
        (&raw mut (*this).RemainingCredits).write(0_i32);
        (&raw mut (*this).SabotagedStructureType).write(0_i32);
        (&raw mut (*this).TimerRemaining).write(0_i32);
        (&raw mut (*this).MultiPlayerTotalPlayers).write(0_i32);
        (&raw mut (*this).MultiPlayerPlayersData).write(std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: GameOverMultiPlayerStatsStruct =
                <GameOverMultiPlayerStatsStruct>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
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
pub struct EventCallbackStruct__anonymous_union__DebugPrintEvent {
    pub PrintString: *const libc::c_char,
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
pub struct EventCallbackStruct__anonymous_union__MovieEvent {
    pub MovieName: *const libc::c_char,
    pub Theme: i32,
    pub Immediate: bool,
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
pub struct EventCallbackStruct__anonymous_union__MessageEvent {
    pub Message: *const libc::c_char,
    pub TimeoutSeconds: f32,
    pub MessageType: EventCallbackMessageEnum,
    pub MessageParam1: i64,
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
pub struct EventCallbackStruct__anonymous_union__UpdateMapCellEvent {
    pub CellX: i32,
    pub CellY: i32,
    pub TemplateTypeName: [libc::c_char; 32],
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
pub struct EventCallbackStruct__anonymous_union__AchievementEvent {
    pub AchievementType: *const libc::c_char,
    pub AchievementReason: *const libc::c_char,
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
pub struct EventCallbackStruct__anonymous_union__StoreCarryoverObjectsEvent {
    pub CarryoverList: *const CarryoverObjectStruct,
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
pub struct EventCallbackStruct__anonymous_union__SpecialWeaponTargettingEvent {
    pub Type: i32,
    pub ID: i32,
    pub Name: [libc::c_char; 16],
    pub WeaponType: DllSuperweaponTypeEnum,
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
pub struct EventCallbackStruct__anonymous_union__CenterCameraEvent {
    pub CoordX: i32,
    pub CoordY: i32,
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
pub struct EventCallbackStruct__anonymous_union__PingEvent {
    pub CoordX: i32,
    pub CoordY: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_1 {
    pub SoundEffect: EventCallbackStruct__anonymous_union__SoundEffectEvent,
    pub Speech: EventCallbackStruct__anonymous_union__SpeechEvent,
    pub GameOver: EventCallbackStruct__anonymous_union__GameOverEvent,
    pub DebugPrint: EventCallbackStruct__anonymous_union__DebugPrintEvent,
    pub Movie: EventCallbackStruct__anonymous_union__MovieEvent,
    pub Message: EventCallbackStruct__anonymous_union__MessageEvent,
    pub UpdateMapCell: EventCallbackStruct__anonymous_union__UpdateMapCellEvent,
    pub Achievement: EventCallbackStruct__anonymous_union__AchievementEvent,
    pub CarryoverObjects: EventCallbackStruct__anonymous_union__StoreCarryoverObjectsEvent,
    pub SpecialWeaponTargetting: EventCallbackStruct__anonymous_union__SpecialWeaponTargettingEvent,
    pub CenterCamera: EventCallbackStruct__anonymous_union__CenterCameraEvent,
    pub Ping: EventCallbackStruct__anonymous_union__PingEvent,
}
impl Default for anon_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct EventCallbackStruct {
    pub EventType: EventCallbackType,
    pub GlyphXPlayerID: i64,
    pub anon_1: anon_1,
}
impl DefaultConstructibleUnsafe for EventCallbackStruct {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).EventType).write(EventCallbackType_CALLBACK_EVENT_INVALID);
        (&raw mut (*this).GlyphXPlayerID).write(0_i64);
        (&raw mut (*this).anon_1).write(<anon_1>::default());
    }
}
impl Default for EventCallbackStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventCallbackStruct = <EventCallbackStruct>::zero_init();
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
pub struct CNCMultiplayerOptionsStruct {
    pub MPlayerCount: i32,
    pub MPlayerBases: i32,
    pub MPlayerCredits: i32,
    pub MPlayerTiberium: i32,
    pub MPlayerGoodies: i32,
    pub MPlayerGhosts: i32,
    pub MPlayerSolo: i32,
    pub MPlayerUnitCount: i32,
    pub IsMCVDeploy: bool,
    pub SpawnVisceroids: bool,
    pub EnableSuperweapons: bool,
    pub MPlayerShadowRegrow: bool,
    pub MPlayerAftermathUnits: bool,
    pub CaptureTheFlag: bool,
    pub DestroyStructures: bool,
    pub ModernBalance: bool,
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
pub struct CNCSpiedInfoStruct {
    pub Power: i32,
    pub Drain: i32,
    pub Money: i32,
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
pub struct CNCPlayerInfoStruct {
    pub Name: [libc::c_char; 64],
    pub House: u8,
    pub ColorIndex: i32,
    pub GlyphxPlayerID: u64,
    pub Team: i32,
    pub StartLocationIndex: i32,
    pub HomeCellX: u8,
    pub HomeCellY: u8,
    pub IsAI: bool,
    pub AllyFlags: u32,
    pub IsDefeated: bool,
    pub SpiedPowerFlags: u32,
    pub SpiedMoneyFlags: u32,
    pub SpiedInfo: [CNCSpiedInfoStruct; 32],
    pub SelectedID: i32,
    pub SelectedType: DllObjectTypeEnum,
    pub ActionWithSelected: [DllActionTypeEnum; 16384],
    pub ActionWithSelectedCount: u32,
    pub ScreenShake: u32,
    pub IsRadarJammed: bool,
}
impl Default for CNCPlayerInfoStruct {
    fn default() -> Self {
        unsafe {
            CNCPlayerInfoStruct {
                Name: [(0 as libc::c_char); 64],
                House: 0_u8,
                ColorIndex: 0_i32,
                GlyphxPlayerID: 0_u64,
                Team: 0_i32,
                StartLocationIndex: 0_i32,
                HomeCellX: 0_u8,
                HomeCellY: 0_u8,
                IsAI: false,
                AllyFlags: 0_u32,
                IsDefeated: false,
                SpiedPowerFlags: 0_u32,
                SpiedMoneyFlags: 0_u32,
                SpiedInfo: [<CNCSpiedInfoStruct>::default(); 32],
                SelectedID: 0_i32,
                SelectedType: 0_u32,
                ActionWithSelected: [0_u8; 16384],
                ActionWithSelectedCount: 0_u32,
                ScreenShake: 0_u32,
                IsRadarJammed: false,
            }
        }
    }
}
pub type GameRequestType = u32;
pub const GameRequestType_GAME_REQUEST_MOVIE_DONE: GameRequestType = 0;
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
pub struct CNCDifficultyDataStruct {
    pub FirepowerBias: f32,
    pub GroundspeedBias: f32,
    pub AirspeedBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    pub CostBias: f32,
    pub BuildSpeedBias: f32,
    pub RepairDelay: f32,
    pub BuildDelay: f32,
    pub IsBuildSlowdown: bool,
    pub IsWallDestroyer: bool,
    pub IsContentScan: bool,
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
pub struct CNCRulesDataStruct {
    pub Difficulties: [CNCDifficultyDataStruct; 3],
}
pub type DebugRequestEnum = u32;
pub const DebugRequestEnum_DEBUG_REQUEST_SPAWN_OBJECT: DebugRequestEnum = 0;
pub const DebugRequestEnum_DEBUG_REQUEST_END_GAME: DebugRequestEnum = 1;
pub const DebugRequestEnum_DEBUG_REQUEST_UNSHROUD: DebugRequestEnum = 2;
pub const DebugRequestEnum_DEBUG_REQUEST_SUPERWEAPON_RECHARGE: DebugRequestEnum = 3;
pub const DebugRequestEnum_DEBUG_REQUEST_KILL_OBJECT: DebugRequestEnum = 4;
pub const DebugRequestEnum_DEBUG_REQUEST_END_PRODUCTION: DebugRequestEnum = 5;
pub const DebugRequestEnum_DEBUG_REQUEST_ADD_RESOURCES: DebugRequestEnum = 6;
pub const DebugRequestEnum_DEBUG_REQUEST_UNLOCK_BUILDABLES: DebugRequestEnum = 7;
pub const DebugRequestEnum_DEBUG_REQUEST_FORCE_CRASH: DebugRequestEnum = 8;
pub const DebugRequestEnum_DEBUG_REQUEST_SET_GLOBAL_FLAG: DebugRequestEnum = 9;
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
pub struct CNCShroudEntryStruct {
    pub ShadowIndex: libc::c_char,
    pub IsVisible: bool,
    pub IsMapped: bool,
    pub IsJamming: bool,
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
pub struct CNCShroudStruct {
    pub Count: i32,
    pub Entries: [CNCShroudEntryStruct; 1],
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
pub struct CNCOccupierObjectStruct {
    pub Type: DllObjectTypeEnum,
    pub ID: i32,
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
pub struct CNCOccupierEntryHeaderStruct {
    pub Count: i32,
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
pub struct CNCOccupierHeaderStruct {
    pub Count: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CarryoverObjectStruct {
    pub Next: *mut CarryoverObjectStruct,
    pub RTTI: i32,
    pub Type: i32,
    pub Cell: i32,
    pub Strength: i32,
    pub House: i32,
}
impl DefaultConstructibleUnsafe for CarryoverObjectStruct {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).RTTI).write(0_i32);
        (&raw mut (*this).Type).write(0_i32);
        (&raw mut (*this).Cell).write(0_i32);
        (&raw mut (*this).Strength).write(0_i32);
        (&raw mut (*this).House).write(0_i32);
    }
}
impl Default for CarryoverObjectStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CarryoverObjectStruct = <CarryoverObjectStruct>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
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
pub type DiffType = u8;
pub const DiffType_DIFF_EASY: DiffType = 0;
pub const DiffType_DIFF_NORMAL: DiffType = 1;
pub const DiffType_DIFF_HARD: DiffType = 2;
pub const DiffType_DIFF_COUNT: DiffType = 3;
pub const DiffType_DIFF_FIRST: DiffType = 0;
pub type VQType = i32;
pub const VQType_VQ_NONE: VQType = -1;
pub const VQType_VQ_AAGUN: VQType = 0;
pub const VQType_VQ_MIG: VQType = 1;
pub const VQType_VQ_SFROZEN: VQType = 2;
pub const VQType_VQ_AIRFIELD: VQType = 3;
pub const VQType_VQ_BATTLE: VQType = 4;
pub const VQType_VQ_BMAP: VQType = 5;
pub const VQType_VQ_BOMBRUN: VQType = 6;
pub const VQType_VQ_DPTHCHRG: VQType = 7;
pub const VQType_VQ_GRVESTNE: VQType = 8;
pub const VQType_VQ_MONTPASS: VQType = 9;
pub const VQType_VQ_MTNKFACT: VQType = 10;
pub const VQType_VQ_CRONTEST: VQType = 11;
pub const VQType_VQ_OILDRUM: VQType = 12;
pub const VQType_VQ_ALLYEND: VQType = 13;
pub const VQType_VQ_RADRRAID: VQType = 14;
pub const VQType_VQ_SHIPYARD: VQType = 15;
pub const VQType_VQ_SHORBOMB: VQType = 16;
pub const VQType_VQ_SITDUCK: VQType = 17;
pub const VQType_VQ_SLNTSRVC: VQType = 18;
pub const VQType_VQ_SNOWBASE: VQType = 19;
pub const VQType_VQ_EXECUTE: VQType = 20;
pub const VQType_VQ_TITLE: VQType = 21;
pub const VQType_VQ_NUKESTOK: VQType = 22;
pub const VQType_VQ_V2ROCKET: VQType = 23;
pub const VQType_VQ_SEARCH: VQType = 24;
pub const VQType_VQ_BINOC: VQType = 25;
pub const VQType_VQ_ELEVATOR: VQType = 26;
pub const VQType_VQ_FROZEN: VQType = 27;
pub const VQType_VQ_MCV: VQType = 28;
pub const VQType_VQ_SHIPSINK: VQType = 29;
pub const VQType_VQ_SOVMCV: VQType = 30;
pub const VQType_VQ_TRINITY: VQType = 31;
pub const VQType_VQ_ALLYMORF: VQType = 32;
pub const VQType_VQ_APCESCPE: VQType = 33;
pub const VQType_VQ_BRDGTILT: VQType = 34;
pub const VQType_VQ_CRONFAIL: VQType = 35;
pub const VQType_VQ_STRAFE: VQType = 36;
pub const VQType_VQ_DESTROYR: VQType = 37;
pub const VQType_VQ_DOUBLE: VQType = 38;
pub const VQType_VQ_FLARE: VQType = 39;
pub const VQType_VQ_SNSTRAFE: VQType = 40;
pub const VQType_VQ_LANDING: VQType = 41;
pub const VQType_VQ_ONTHPRWL: VQType = 42;
pub const VQType_VQ_OVERRUN: VQType = 43;
pub const VQType_VQ_SNOWBOMB: VQType = 44;
pub const VQType_VQ_SOVCEMET: VQType = 45;
pub const VQType_VQ_TAKE_OFF: VQType = 46;
pub const VQType_VQ_TESLA: VQType = 47;
pub const VQType_VQ_SOVIET8: VQType = 48;
pub const VQType_VQ_SPOTTER: VQType = 49;
pub const VQType_VQ_SCENE1: VQType = 50;
pub const VQType_VQ_SCENE2: VQType = 51;
pub const VQType_VQ_SCENE4: VQType = 52;
pub const VQType_VQ_SOVFINAL: VQType = 53;
pub const VQType_VQ_ASSESS: VQType = 54;
pub const VQType_VQ_SOVIET10: VQType = 55;
pub const VQType_VQ_DUD: VQType = 56;
pub const VQType_VQ_MCV_LAND: VQType = 57;
pub const VQType_VQ_MCVBRDGE: VQType = 58;
pub const VQType_VQ_PERISCOP: VQType = 59;
pub const VQType_VQ_SHORBOM1: VQType = 60;
pub const VQType_VQ_SHORBOM2: VQType = 61;
pub const VQType_VQ_SOVBATL: VQType = 62;
pub const VQType_VQ_SOVTSTAR: VQType = 63;
pub const VQType_VQ_AFTRMATH: VQType = 64;
pub const VQType_VQ_SOVIET11: VQType = 65;
pub const VQType_VQ_MASASSLT: VQType = 66;
pub const VQType_VQ_REDINTRO: VQType = 67;
pub const VQType_VQ_SOVIET1: VQType = 68;
pub const VQType_VQ_SOVIET2: VQType = 69;
pub const VQType_VQ_SOVIET3: VQType = 70;
pub const VQType_VQ_SOVIET4: VQType = 71;
pub const VQType_VQ_SOVIET5: VQType = 72;
pub const VQType_VQ_SOVIET6: VQType = 73;
pub const VQType_VQ_SOVIET7: VQType = 74;
pub const VQType_VQ_INTRO_MOVIE: VQType = 75;
pub const VQType_VQ_AVERTED: VQType = 76;
pub const VQType_VQ_COUNTDWN: VQType = 77;
pub const VQType_VQ_MOVINGIN: VQType = 78;
pub const VQType_VQ_ALLIED10: VQType = 79;
pub const VQType_VQ_ALLIED12: VQType = 80;
pub const VQType_VQ_ALLIED5: VQType = 81;
pub const VQType_VQ_ALLIED6: VQType = 82;
pub const VQType_VQ_ALLIED8: VQType = 83;
pub const VQType_VQ_TANYA1: VQType = 84;
pub const VQType_VQ_TANYA2: VQType = 85;
pub const VQType_VQ_ALLY10B: VQType = 86;
pub const VQType_VQ_ALLY11: VQType = 87;
pub const VQType_VQ_ALLY14: VQType = 88;
pub const VQType_VQ_ALLY9: VQType = 89;
pub const VQType_VQ_SPY: VQType = 90;
pub const VQType_VQ_TOOFAR: VQType = 91;
pub const VQType_VQ_SOVIET12: VQType = 92;
pub const VQType_VQ_SOVIET13: VQType = 93;
pub const VQType_VQ_SOVIET9: VQType = 94;
pub const VQType_VQ_BEACHEAD: VQType = 95;
pub const VQType_VQ_SOVIET14: VQType = 96;
pub const VQType_VQ_SIZZLE: VQType = 97;
pub const VQType_VQ_SIZZLE2: VQType = 98;
pub const VQType_VQ_ANTEND: VQType = 99;
pub const VQType_VQ_ANTINTRO: VQType = 100;
pub const VQType_VQ_RETALIATION_ALLIED1: VQType = 101;
pub const VQType_VQ_RETALIATION_ALLIED2: VQType = 102;
pub const VQType_VQ_RETALIATION_ALLIED3: VQType = 103;
pub const VQType_VQ_RETALIATION_ALLIED4: VQType = 104;
pub const VQType_VQ_RETALIATION_ALLIED5: VQType = 105;
pub const VQType_VQ_RETALIATION_ALLIED6: VQType = 106;
pub const VQType_VQ_RETALIATION_ALLIED7: VQType = 107;
pub const VQType_VQ_RETALIATION_ALLIED8: VQType = 108;
pub const VQType_VQ_RETALIATION_ALLIED9: VQType = 109;
pub const VQType_VQ_RETALIATION_ALLIED10: VQType = 110;
pub const VQType_VQ_RETALIATION_SOVIET1: VQType = 111;
pub const VQType_VQ_RETALIATION_SOVIET2: VQType = 112;
pub const VQType_VQ_RETALIATION_SOVIET3: VQType = 113;
pub const VQType_VQ_RETALIATION_SOVIET4: VQType = 114;
pub const VQType_VQ_RETALIATION_SOVIET5: VQType = 115;
pub const VQType_VQ_RETALIATION_SOVIET6: VQType = 116;
pub const VQType_VQ_RETALIATION_SOVIET7: VQType = 117;
pub const VQType_VQ_RETALIATION_SOVIET8: VQType = 118;
pub const VQType_VQ_RETALIATION_SOVIET9: VQType = 119;
pub const VQType_VQ_RETALIATION_SOVIET10: VQType = 120;
pub const VQType_VQ_RETALIATION_WINA: VQType = 121;
pub const VQType_VQ_RETALIATION_WINS: VQType = 122;
pub const VQType_VQ_RETALIATION_ANTS: VQType = 123;
pub const VQType_VQ_COUNT: VQType = 124;
pub const VQType_VQ_FIRST: VQType = 0;
pub type SpecialWeaponType = libc::c_char;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = -1;
pub const SpecialWeaponType_SPC_SONAR_PULSE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_CHRONOSPHERE: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_PARA_BOMB: SpecialWeaponType = 3;
pub const SpecialWeaponType_SPC_PARA_INFANTRY: SpecialWeaponType = 4;
pub const SpecialWeaponType_SPC_SPY_MISSION: SpecialWeaponType = 5;
pub const SpecialWeaponType_SPC_IRON_CURTAIN: SpecialWeaponType = 6;
pub const SpecialWeaponType_SPC_GPS: SpecialWeaponType = 7;
pub const SpecialWeaponType_SPC_COUNT: SpecialWeaponType = 8;
pub const SpecialWeaponType_SPC_FIRST: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ANY: SpecialWeaponType = 1;
pub type ThemeType = libc::c_char;
pub const ThemeType_THEME_QUIET: ThemeType = -3;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_BIGF: ThemeType = 0;
pub const ThemeType_THEME_CRUS: ThemeType = 1;
pub const ThemeType_THEME_FAC1: ThemeType = 2;
pub const ThemeType_THEME_FAC2: ThemeType = 3;
pub const ThemeType_THEME_HELL: ThemeType = 4;
pub const ThemeType_THEME_RUN1: ThemeType = 5;
pub const ThemeType_THEME_SMSH: ThemeType = 6;
pub const ThemeType_THEME_TREN: ThemeType = 7;
pub const ThemeType_THEME_WORK: ThemeType = 8;
pub const ThemeType_THEME_AWAIT: ThemeType = 9;
pub const ThemeType_THEME_DENSE_R: ThemeType = 10;
pub const ThemeType_THEME_FOGGER1A: ThemeType = 11;
pub const ThemeType_THEME_MUD1A: ThemeType = 12;
pub const ThemeType_THEME_RADIO2: ThemeType = 13;
pub const ThemeType_THEME_ROLLOUT: ThemeType = 14;
pub const ThemeType_THEME_SNAKE: ThemeType = 15;
pub const ThemeType_THEME_TERMINAT: ThemeType = 16;
pub const ThemeType_THEME_TWIN: ThemeType = 17;
pub const ThemeType_THEME_VECTOR1A: ThemeType = 18;
pub const ThemeType_THEME_MAP: ThemeType = 19;
pub const ThemeType_THEME_SCORE: ThemeType = 20;
pub const ThemeType_THEME_INTRO: ThemeType = 21;
pub const ThemeType_THEME_CREDITS: ThemeType = 22;
pub const ThemeType_THEME_2ND_HAND: ThemeType = 23;
pub const ThemeType_THEME_ARAZOID: ThemeType = 24;
pub const ThemeType_THEME_BACKSTAB: ThemeType = 25;
pub const ThemeType_THEME_CHAOS2: ThemeType = 26;
pub const ThemeType_THEME_SHUT_IT: ThemeType = 27;
pub const ThemeType_THEME_TWINMIX1: ThemeType = 28;
pub const ThemeType_THEME_UNDER3: ThemeType = 29;
pub const ThemeType_THEME_VR2: ThemeType = 30;
pub const ThemeType_THEME_COUNT: ThemeType = 31;
pub const ThemeType_THEME_LAST: ThemeType = 30;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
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
pub type BStateType = libc::c_char;
pub const BStateType_BSTATE_NONE: BStateType = -1;
pub const BStateType_BSTATE_CONSTRUCTION: BStateType = 0;
pub const BStateType_BSTATE_IDLE: BStateType = 1;
pub const BStateType_BSTATE_ACTIVE: BStateType = 2;
pub const BStateType_BSTATE_FULL: BStateType = 3;
pub const BStateType_BSTATE_AUX1: BStateType = 4;
pub const BStateType_BSTATE_AUX2: BStateType = 5;
pub const BStateType_BSTATE_COUNT: BStateType = 6;
pub type CloakType = u8;
pub const CloakType_UNCLOAKED: CloakType = 0;
pub const CloakType_CLOAKING: CloakType = 1;
pub const CloakType_CLOAKED: CloakType = 2;
pub const CloakType_UNCLOAKING: CloakType = 3;
pub type ActionType = u8;
pub const ActionType_ACTION_NONE: ActionType = 0;
pub const ActionType_ACTION_MOVE: ActionType = 1;
pub const ActionType_ACTION_NOMOVE: ActionType = 2;
pub const ActionType_ACTION_ENTER: ActionType = 3;
pub const ActionType_ACTION_SELF: ActionType = 4;
pub const ActionType_ACTION_ATTACK: ActionType = 5;
pub const ActionType_ACTION_HARVEST: ActionType = 6;
pub const ActionType_ACTION_SELECT: ActionType = 7;
pub const ActionType_ACTION_TOGGLE_SELECT: ActionType = 8;
pub const ActionType_ACTION_CAPTURE: ActionType = 9;
pub const ActionType_ACTION_REPAIR: ActionType = 10;
pub const ActionType_ACTION_SELL: ActionType = 11;
pub const ActionType_ACTION_SELL_UNIT: ActionType = 12;
pub const ActionType_ACTION_NO_SELL: ActionType = 13;
pub const ActionType_ACTION_NO_REPAIR: ActionType = 14;
pub const ActionType_ACTION_SABOTAGE: ActionType = 15;
pub const ActionType_ACTION_PARA_BOMB: ActionType = 16;
pub const ActionType_ACTION_PARA_INFANTRY: ActionType = 17;
pub const ActionType_ACTION_PARA_SABOTEUR: ActionType = 18;
pub const ActionType_ACTION_NUKE_BOMB: ActionType = 19;
pub const ActionType_ACTION_AIR_STRIKE: ActionType = 20;
pub const ActionType_ACTION_CHRONOSPHERE: ActionType = 21;
pub const ActionType_ACTION_CHRONO2: ActionType = 22;
pub const ActionType_ACTION_IRON_CURTAIN: ActionType = 23;
pub const ActionType_ACTION_SPY_MISSION: ActionType = 24;
pub const ActionType_ACTION_GUARD_AREA: ActionType = 25;
pub const ActionType_ACTION_HEAL: ActionType = 26;
pub const ActionType_ACTION_DAMAGE: ActionType = 27;
pub const ActionType_ACTION_GREPAIR: ActionType = 28;
pub const ActionType_ACTION_NO_DEPLOY: ActionType = 29;
pub const ActionType_ACTION_NO_ENTER: ActionType = 30;
pub const ActionType_ACTION_NO_GREPAIR: ActionType = 31;
pub const ActionType_ACTION_TOGGLE_PRIMARY: ActionType = 32;
pub const ActionType_ACTION_COUNT: ActionType = 33;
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
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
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
pub const StructType_STRUCT_FORWARD_COM: StructType = 30;
pub const StructType_STRUCT_TESLA: StructType = 31;
pub const StructType_STRUCT_FAKEWEAP: StructType = 32;
pub const StructType_STRUCT_FAKECONST: StructType = 33;
pub const StructType_STRUCT_FAKE_YARD: StructType = 34;
pub const StructType_STRUCT_FAKE_PEN: StructType = 35;
pub const StructType_STRUCT_FAKE_RADAR: StructType = 36;
pub const StructType_STRUCT_SANDBAG_WALL: StructType = 37;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 38;
pub const StructType_STRUCT_BRICK_WALL: StructType = 39;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 40;
pub const StructType_STRUCT_WOOD_WALL: StructType = 41;
pub const StructType_STRUCT_FENCE: StructType = 42;
pub const StructType_STRUCT_AVMINE: StructType = 43;
pub const StructType_STRUCT_APMINE: StructType = 44;
pub const StructType_STRUCT_V01: StructType = 45;
pub const StructType_STRUCT_V02: StructType = 46;
pub const StructType_STRUCT_V03: StructType = 47;
pub const StructType_STRUCT_V04: StructType = 48;
pub const StructType_STRUCT_V05: StructType = 49;
pub const StructType_STRUCT_V06: StructType = 50;
pub const StructType_STRUCT_V07: StructType = 51;
pub const StructType_STRUCT_V08: StructType = 52;
pub const StructType_STRUCT_V09: StructType = 53;
pub const StructType_STRUCT_V10: StructType = 54;
pub const StructType_STRUCT_V11: StructType = 55;
pub const StructType_STRUCT_V12: StructType = 56;
pub const StructType_STRUCT_V13: StructType = 57;
pub const StructType_STRUCT_V14: StructType = 58;
pub const StructType_STRUCT_V15: StructType = 59;
pub const StructType_STRUCT_V16: StructType = 60;
pub const StructType_STRUCT_V17: StructType = 61;
pub const StructType_STRUCT_V18: StructType = 62;
pub const StructType_STRUCT_PUMP: StructType = 63;
pub const StructType_STRUCT_V20: StructType = 64;
pub const StructType_STRUCT_V21: StructType = 65;
pub const StructType_STRUCT_V22: StructType = 66;
pub const StructType_STRUCT_V23: StructType = 67;
pub const StructType_STRUCT_V24: StructType = 68;
pub const StructType_STRUCT_V25: StructType = 69;
pub const StructType_STRUCT_V26: StructType = 70;
pub const StructType_STRUCT_V27: StructType = 71;
pub const StructType_STRUCT_V28: StructType = 72;
pub const StructType_STRUCT_V29: StructType = 73;
pub const StructType_STRUCT_V30: StructType = 74;
pub const StructType_STRUCT_V31: StructType = 75;
pub const StructType_STRUCT_V32: StructType = 76;
pub const StructType_STRUCT_V33: StructType = 77;
pub const StructType_STRUCT_V34: StructType = 78;
pub const StructType_STRUCT_V35: StructType = 79;
pub const StructType_STRUCT_V36: StructType = 80;
pub const StructType_STRUCT_V37: StructType = 81;
pub const StructType_STRUCT_BARREL: StructType = 82;
pub const StructType_STRUCT_BARREL3: StructType = 83;
pub const StructType_STRUCT_COUNT: StructType = 84;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type OverlayType = libc::c_char;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 0;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_GOLD1: OverlayType = 5;
pub const OverlayType_OVERLAY_GOLD2: OverlayType = 6;
pub const OverlayType_OVERLAY_GOLD3: OverlayType = 7;
pub const OverlayType_OVERLAY_GOLD4: OverlayType = 8;
pub const OverlayType_OVERLAY_GEMS1: OverlayType = 9;
pub const OverlayType_OVERLAY_GEMS2: OverlayType = 10;
pub const OverlayType_OVERLAY_GEMS3: OverlayType = 11;
pub const OverlayType_OVERLAY_GEMS4: OverlayType = 12;
pub const OverlayType_OVERLAY_V12: OverlayType = 13;
pub const OverlayType_OVERLAY_V13: OverlayType = 14;
pub const OverlayType_OVERLAY_V14: OverlayType = 15;
pub const OverlayType_OVERLAY_V15: OverlayType = 16;
pub const OverlayType_OVERLAY_V16: OverlayType = 17;
pub const OverlayType_OVERLAY_V17: OverlayType = 18;
pub const OverlayType_OVERLAY_V18: OverlayType = 19;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 20;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 21;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 22;
pub const OverlayType_OVERLAY_FENCE: OverlayType = 23;
pub const OverlayType_OVERLAY_WATER_CRATE: OverlayType = 24;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 25;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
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
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_MTANK2: UnitType = 2;
pub const UnitType_UNIT_LTANK: UnitType = 3;
pub const UnitType_UNIT_APC: UnitType = 4;
pub const UnitType_UNIT_MINELAYER: UnitType = 5;
pub const UnitType_UNIT_JEEP: UnitType = 6;
pub const UnitType_UNIT_HARVESTER: UnitType = 7;
pub const UnitType_UNIT_ARTY: UnitType = 8;
pub const UnitType_UNIT_MRJ: UnitType = 9;
pub const UnitType_UNIT_MGG: UnitType = 10;
pub const UnitType_UNIT_MCV: UnitType = 11;
pub const UnitType_UNIT_V2_LAUNCHER: UnitType = 12;
pub const UnitType_UNIT_TRUCK: UnitType = 13;
pub const UnitType_UNIT_COUNT: UnitType = 14;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type VesselType = libc::c_char;
pub const VesselType_VESSEL_NONE: VesselType = -1;
pub const VesselType_VESSEL_SS: VesselType = 0;
pub const VesselType_VESSEL_DD: VesselType = 1;
pub const VesselType_VESSEL_CA: VesselType = 2;
pub const VesselType_VESSEL_TRANSPORT: VesselType = 3;
pub const VesselType_VESSEL_PT: VesselType = 4;
pub const VesselType_VESSEL_COUNT: VesselType = 5;
pub const VesselType_VESSEL_FIRST: VesselType = 0;
pub type AircraftType = libc::c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_BADGER: AircraftType = 1;
pub const AircraftType_AIRCRAFT_U2: AircraftType = 2;
pub const AircraftType_AIRCRAFT_MIG: AircraftType = 3;
pub const AircraftType_AIRCRAFT_YAK: AircraftType = 4;
pub const AircraftType_AIRCRAFT_LONGBOW: AircraftType = 5;
pub const AircraftType_AIRCRAFT_HIND: AircraftType = 6;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 7;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type SmudgeType = libc::c_char;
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
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_FBALL_FADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 5;
pub const AnimType_ANIM_ART_EXP1: AnimType = 6;
pub const AnimType_ANIM_NAPALM1: AnimType = 7;
pub const AnimType_ANIM_NAPALM2: AnimType = 8;
pub const AnimType_ANIM_NAPALM3: AnimType = 9;
pub const AnimType_ANIM_SMOKE_PUFF: AnimType = 10;
pub const AnimType_ANIM_PIFF: AnimType = 11;
pub const AnimType_ANIM_PIFFPIFF: AnimType = 12;
pub const AnimType_ANIM_FIRE_SMALL: AnimType = 13;
pub const AnimType_ANIM_FIRE_MED: AnimType = 14;
pub const AnimType_ANIM_FIRE_MED2: AnimType = 15;
pub const AnimType_ANIM_FIRE_TINY: AnimType = 16;
pub const AnimType_ANIM_MUZZLE_FLASH: AnimType = 17;
pub const AnimType_ANIM_SMOKE_M: AnimType = 18;
pub const AnimType_ANIM_BURN_SMALL: AnimType = 19;
pub const AnimType_ANIM_BURN_MED: AnimType = 20;
pub const AnimType_ANIM_BURN_BIG: AnimType = 21;
pub const AnimType_ANIM_ON_FIRE_SMALL: AnimType = 22;
pub const AnimType_ANIM_ON_FIRE_MED: AnimType = 23;
pub const AnimType_ANIM_ON_FIRE_BIG: AnimType = 24;
pub const AnimType_ANIM_SAM_N: AnimType = 25;
pub const AnimType_ANIM_SAM_NE: AnimType = 26;
pub const AnimType_ANIM_SAM_E: AnimType = 27;
pub const AnimType_ANIM_SAM_SE: AnimType = 28;
pub const AnimType_ANIM_SAM_S: AnimType = 29;
pub const AnimType_ANIM_SAM_SW: AnimType = 30;
pub const AnimType_ANIM_SAM_W: AnimType = 31;
pub const AnimType_ANIM_SAM_NW: AnimType = 32;
pub const AnimType_ANIM_GUN_N: AnimType = 33;
pub const AnimType_ANIM_GUN_NE: AnimType = 34;
pub const AnimType_ANIM_GUN_E: AnimType = 35;
pub const AnimType_ANIM_GUN_SE: AnimType = 36;
pub const AnimType_ANIM_GUN_S: AnimType = 37;
pub const AnimType_ANIM_GUN_SW: AnimType = 38;
pub const AnimType_ANIM_GUN_W: AnimType = 39;
pub const AnimType_ANIM_GUN_NW: AnimType = 40;
pub const AnimType_ANIM_LZ_SMOKE: AnimType = 41;
pub const AnimType_ANIM_CRATE_DEVIATOR: AnimType = 42;
pub const AnimType_ANIM_CRATE_DOLLAR: AnimType = 43;
pub const AnimType_ANIM_CRATE_EARTH: AnimType = 44;
pub const AnimType_ANIM_CRATE_EMPULSE: AnimType = 45;
pub const AnimType_ANIM_CRATE_INVUN: AnimType = 46;
pub const AnimType_ANIM_CRATE_MINE: AnimType = 47;
pub const AnimType_ANIM_CRATE_RAPID: AnimType = 48;
pub const AnimType_ANIM_CRATE_STEALTH: AnimType = 49;
pub const AnimType_ANIM_CRATE_MISSILE: AnimType = 50;
pub const AnimType_ANIM_MOVE_FLASH: AnimType = 51;
pub const AnimType_ANIM_OILFIELD_BURN: AnimType = 52;
pub const AnimType_ANIM_ELECT_DIE: AnimType = 53;
pub const AnimType_ANIM_PARACHUTE: AnimType = 54;
pub const AnimType_ANIM_DOG_ELECT_DIE: AnimType = 55;
pub const AnimType_ANIM_CORPSE1: AnimType = 56;
pub const AnimType_ANIM_CORPSE2: AnimType = 57;
pub const AnimType_ANIM_CORPSE3: AnimType = 58;
pub const AnimType_ANIM_SPUTDOOR: AnimType = 59;
pub const AnimType_ANIM_ATOM_BLAST: AnimType = 60;
pub const AnimType_ANIM_CHRONO_BOX: AnimType = 61;
pub const AnimType_ANIM_GPS_BOX: AnimType = 62;
pub const AnimType_ANIM_INVUL_BOX: AnimType = 63;
pub const AnimType_ANIM_PARA_BOX: AnimType = 64;
pub const AnimType_ANIM_SONAR_BOX: AnimType = 65;
pub const AnimType_ANIM_TWINKLE1: AnimType = 66;
pub const AnimType_ANIM_TWINKLE2: AnimType = 67;
pub const AnimType_ANIM_TWINKLE3: AnimType = 68;
pub const AnimType_ANIM_FLAK: AnimType = 69;
pub const AnimType_ANIM_WATER_EXP1: AnimType = 70;
pub const AnimType_ANIM_WATER_EXP2: AnimType = 71;
pub const AnimType_ANIM_WATER_EXP3: AnimType = 72;
pub const AnimType_ANIM_CRATE_ARMOR: AnimType = 73;
pub const AnimType_ANIM_CRATE_SPEED: AnimType = 74;
pub const AnimType_ANIM_CRATE_FPOWER: AnimType = 75;
pub const AnimType_ANIM_CRATE_TQUAKE: AnimType = 76;
pub const AnimType_ANIM_PARA_BOMB: AnimType = 77;
pub const AnimType_ANIM_MINE_EXP1: AnimType = 78;
pub const AnimType_ANIM_FLAG: AnimType = 79;
pub const AnimType_ANIM_BEACON: AnimType = 80;
pub const AnimType_ANIM_FIRE_SMALL_VIRTUAL: AnimType = 81;
pub const AnimType_ANIM_FIRE_MED_VIRTUAL: AnimType = 82;
pub const AnimType_ANIM_FIRE_MED2_VIRTUAL: AnimType = 83;
pub const AnimType_ANIM_FIRE_TINY_VIRTUAL: AnimType = 84;
pub const AnimType_ANIM_BEACON_VIRTUAL: AnimType = 85;
pub const AnimType_ANIM_COUNT: AnimType = 86;
pub const AnimType_ANIM_FIRST: AnimType = 0;
pub type LandType = libc::c_char;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_ROUGH: LandType = 7;
pub const LandType_LAND_RIVER: LandType = 8;
pub const LandType_LAND_COUNT: LandType = 9;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_FIRST: LandType = 0;
pub type RadarEnum = u8;
pub const RadarEnum_RADAR_NONE: RadarEnum = 0;
pub const RadarEnum_RADAR_OFF: RadarEnum = 1;
pub const RadarEnum_RADAR_ON: RadarEnum = 2;
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_CHANGE_REDRAW: MarkType = 3;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 4;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 5;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_PARTIAL: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 7;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 8;
pub type FacingType = libc::c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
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
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type VocType = i16;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_GIRL_OKAY: VocType = 0;
pub const VocType_VOC_GIRL_YEAH: VocType = 1;
pub const VocType_VOC_GUY_OKAY: VocType = 2;
pub const VocType_VOC_GUY_YEAH: VocType = 3;
pub const VocType_VOC_MINELAY1: VocType = 4;
pub const VocType_VOC_ACKNOWL: VocType = 5;
pub const VocType_VOC_AFFIRM: VocType = 6;
pub const VocType_VOC_AWAIT: VocType = 7;
pub const VocType_VOC_ENG_AFFIRM: VocType = 8;
pub const VocType_VOC_ENG_ENG: VocType = 9;
pub const VocType_VOC_NO_PROB: VocType = 10;
pub const VocType_VOC_READY: VocType = 11;
pub const VocType_VOC_REPORT: VocType = 12;
pub const VocType_VOC_RIGHT_AWAY: VocType = 13;
pub const VocType_VOC_ROGER: VocType = 14;
pub const VocType_VOC_UGOTIT: VocType = 15;
pub const VocType_VOC_VEHIC: VocType = 16;
pub const VocType_VOC_YESSIR: VocType = 17;
pub const VocType_VOC_SCREAM1: VocType = 18;
pub const VocType_VOC_SCREAM3: VocType = 19;
pub const VocType_VOC_SCREAM4: VocType = 20;
pub const VocType_VOC_SCREAM5: VocType = 21;
pub const VocType_VOC_SCREAM6: VocType = 22;
pub const VocType_VOC_SCREAM7: VocType = 23;
pub const VocType_VOC_SCREAM10: VocType = 24;
pub const VocType_VOC_SCREAM11: VocType = 25;
pub const VocType_VOC_YELL1: VocType = 26;
pub const VocType_VOC_CHRONO: VocType = 27;
pub const VocType_VOC_CANNON1: VocType = 28;
pub const VocType_VOC_CANNON2: VocType = 29;
pub const VocType_VOC_IRON1: VocType = 30;
pub const VocType_VOC_ENG_MOVEOUT: VocType = 31;
pub const VocType_VOC_SONAR: VocType = 32;
pub const VocType_VOC_SANDBAG: VocType = 33;
pub const VocType_VOC_MINEBLOW: VocType = 34;
pub const VocType_VOC_CHUTE1: VocType = 35;
pub const VocType_VOC_DOG_BARK: VocType = 36;
pub const VocType_VOC_DOG_WHINE: VocType = 37;
pub const VocType_VOC_DOG_GROWL2: VocType = 38;
pub const VocType_VOC_FIRE_LAUNCH: VocType = 39;
pub const VocType_VOC_FIRE_EXPLODE: VocType = 40;
pub const VocType_VOC_GRENADE_TOSS: VocType = 41;
pub const VocType_VOC_GUN_5: VocType = 42;
pub const VocType_VOC_GUN_7: VocType = 43;
pub const VocType_VOC_ENG_YES: VocType = 44;
pub const VocType_VOC_GUN_RIFLE: VocType = 45;
pub const VocType_VOC_HEAL: VocType = 46;
pub const VocType_VOC_DOOR: VocType = 47;
pub const VocType_VOC_INVULNERABLE: VocType = 48;
pub const VocType_VOC_KABOOM1: VocType = 49;
pub const VocType_VOC_KABOOM12: VocType = 50;
pub const VocType_VOC_KABOOM15: VocType = 51;
pub const VocType_VOC_SPLASH: VocType = 52;
pub const VocType_VOC_KABOOM22: VocType = 53;
pub const VocType_VOC_AACANON3: VocType = 54;
pub const VocType_VOC_TANYA_DIE: VocType = 55;
pub const VocType_VOC_GUN_5F: VocType = 56;
pub const VocType_VOC_MISSILE_1: VocType = 57;
pub const VocType_VOC_MISSILE_2: VocType = 58;
pub const VocType_VOC_MISSILE_3: VocType = 59;
pub const VocType_VOC_x6: VocType = 60;
pub const VocType_VOC_GUN_5R: VocType = 61;
pub const VocType_VOC_BEEP: VocType = 62;
pub const VocType_VOC_CLICK: VocType = 63;
pub const VocType_VOC_SILENCER: VocType = 64;
pub const VocType_VOC_CANNON6: VocType = 65;
pub const VocType_VOC_CANNON7: VocType = 66;
pub const VocType_VOC_TORPEDO: VocType = 67;
pub const VocType_VOC_CANNON8: VocType = 68;
pub const VocType_VOC_TESLA_POWER_UP: VocType = 69;
pub const VocType_VOC_TESLA_ZAP: VocType = 70;
pub const VocType_VOC_SQUISH: VocType = 71;
pub const VocType_VOC_SCOLD: VocType = 72;
pub const VocType_VOC_RADAR_ON: VocType = 73;
pub const VocType_VOC_RADAR_OFF: VocType = 74;
pub const VocType_VOC_PLACE_BUILDING_DOWN: VocType = 75;
pub const VocType_VOC_KABOOM30: VocType = 76;
pub const VocType_VOC_KABOOM25: VocType = 77;
pub const VocType_VOC_x7: VocType = 78;
pub const VocType_VOC_DOG_HURT: VocType = 79;
pub const VocType_VOC_DOG_YES: VocType = 80;
pub const VocType_VOC_CRUMBLE: VocType = 81;
pub const VocType_VOC_MONEY_UP: VocType = 82;
pub const VocType_VOC_MONEY_DOWN: VocType = 83;
pub const VocType_VOC_CONSTRUCTION: VocType = 84;
pub const VocType_VOC_GAME_CLOSED: VocType = 85;
pub const VocType_VOC_INCOMING_MESSAGE: VocType = 86;
pub const VocType_VOC_SYS_ERROR: VocType = 87;
pub const VocType_VOC_OPTIONS_CHANGED: VocType = 88;
pub const VocType_VOC_GAME_FORMING: VocType = 89;
pub const VocType_VOC_PLAYER_LEFT: VocType = 90;
pub const VocType_VOC_PLAYER_JOINED: VocType = 91;
pub const VocType_VOC_DEPTH_CHARGE: VocType = 92;
pub const VocType_VOC_CASHTURN: VocType = 93;
pub const VocType_VOC_TANYA_CHEW: VocType = 94;
pub const VocType_VOC_TANYA_ROCK: VocType = 95;
pub const VocType_VOC_TANYA_LAUGH: VocType = 96;
pub const VocType_VOC_TANYA_SHAKE: VocType = 97;
pub const VocType_VOC_TANYA_CHING: VocType = 98;
pub const VocType_VOC_TANYA_GOT: VocType = 99;
pub const VocType_VOC_TANYA_KISS: VocType = 100;
pub const VocType_VOC_TANYA_THERE: VocType = 101;
pub const VocType_VOC_TANYA_GIVE: VocType = 102;
pub const VocType_VOC_TANYA_YEA: VocType = 103;
pub const VocType_VOC_TANYA_YES: VocType = 104;
pub const VocType_VOC_TANYA_WHATS: VocType = 105;
pub const VocType_VOC_WALLKILL2: VocType = 106;
pub const VocType_VOC_x8: VocType = 107;
pub const VocType_VOC_TRIPLE_SHOT: VocType = 108;
pub const VocType_VOC_SUBSHOW: VocType = 109;
pub const VocType_VOC_E_AH: VocType = 110;
pub const VocType_VOC_E_OK: VocType = 111;
pub const VocType_VOC_E_YES: VocType = 112;
pub const VocType_VOC_TRIP_MINE: VocType = 113;
pub const VocType_VOC_SPY_COMMANDER: VocType = 114;
pub const VocType_VOC_SPY_YESSIR: VocType = 115;
pub const VocType_VOC_SPY_INDEED: VocType = 116;
pub const VocType_VOC_SPY_ONWAY: VocType = 117;
pub const VocType_VOC_SPY_KING: VocType = 118;
pub const VocType_VOC_MED_REPORTING: VocType = 119;
pub const VocType_VOC_MED_YESSIR: VocType = 120;
pub const VocType_VOC_MED_AFFIRM: VocType = 121;
pub const VocType_VOC_MED_MOVEOUT: VocType = 122;
pub const VocType_VOC_BEEP_SELECT: VocType = 123;
pub const VocType_VOC_THIEF_YEA: VocType = 124;
pub const VocType_VOC_x9: VocType = 125;
pub const VocType_VOC_x10: VocType = 126;
pub const VocType_VOC_THIEF_MOVEOUT: VocType = 127;
pub const VocType_VOC_THIEF_OKAY: VocType = 128;
pub const VocType_VOC_x11: VocType = 129;
pub const VocType_VOC_THIEF_WHAT: VocType = 130;
pub const VocType_VOC_THIEF_AFFIRM: VocType = 131;
pub const VocType_VOC_STAVCMDR: VocType = 132;
pub const VocType_VOC_STAVCRSE: VocType = 133;
pub const VocType_VOC_STAVYES: VocType = 134;
pub const VocType_VOC_STAVMOV: VocType = 135;
pub const VocType_VOC_BUZZY1: VocType = 136;
pub const VocType_VOC_RAMBO1: VocType = 137;
pub const VocType_VOC_RAMBO2: VocType = 138;
pub const VocType_VOC_RAMBO3: VocType = 139;
pub const VocType_VOC_BEACON: VocType = 140;
pub const VocType_VOC_COUNT: VocType = 141;
pub const VocType_VOC_FIRST: VocType = 0;
pub type VoxType = libc::c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_ACCOMPLISHED: VoxType = 0;
pub const VoxType_VOX_FAIL: VoxType = 1;
pub const VoxType_VOX_NO_FACTORY: VoxType = 2;
pub const VoxType_VOX_CONSTRUCTION: VoxType = 3;
pub const VoxType_VOX_UNIT_READY: VoxType = 4;
pub const VoxType_VOX_NEW_CONSTRUCT: VoxType = 5;
pub const VoxType_VOX_DEPLOY: VoxType = 6;
pub const VoxType_VOX_STRUCTURE_DESTROYED: VoxType = 7;
pub const VoxType_VOX_INSUFFICIENT_POWER: VoxType = 8;
pub const VoxType_VOX_NO_CASH: VoxType = 9;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 10;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 11;
pub const VoxType_VOX_CANCELED: VoxType = 12;
pub const VoxType_VOX_BUILDING: VoxType = 13;
pub const VoxType_VOX_LOW_POWER: VoxType = 14;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 15;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 16;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 17;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 18;
pub const VoxType_VOX_MADTANK_DEPLOYED: VoxType = 19;
pub const VoxType_VOX_none4: VoxType = 20;
pub const VoxType_VOX_UNIT_LOST: VoxType = 21;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 22;
pub const VoxType_VOX_PREPARE: VoxType = 23;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 24;
pub const VoxType_VOX_SUSPENDED: VoxType = 25;
pub const VoxType_VOX_REPAIRING: VoxType = 26;
pub const VoxType_VOX_none5: VoxType = 27;
pub const VoxType_VOX_none6: VoxType = 28;
pub const VoxType_VOX_AIRCRAFT_LOST: VoxType = 29;
pub const VoxType_VOX_none7: VoxType = 30;
pub const VoxType_VOX_ALLIED_FORCES_APPROACHING: VoxType = 31;
pub const VoxType_VOX_ALLIED_APPROACHING: VoxType = 32;
pub const VoxType_VOX_none8: VoxType = 33;
pub const VoxType_VOX_none9: VoxType = 34;
pub const VoxType_VOX_BUILDING_INFILTRATED: VoxType = 35;
pub const VoxType_VOX_CHRONO_CHARGING: VoxType = 36;
pub const VoxType_VOX_CHRONO_READY: VoxType = 37;
pub const VoxType_VOX_CHRONO_TEST: VoxType = 38;
pub const VoxType_VOX_HQ_UNDER_ATTACK: VoxType = 39;
pub const VoxType_VOX_CENTER_DEACTIVATED: VoxType = 40;
pub const VoxType_VOX_CONVOY_APPROACHING: VoxType = 41;
pub const VoxType_VOX_CONVOY_UNIT_LOST: VoxType = 42;
pub const VoxType_VOX_EXPLOSIVE_PLACED: VoxType = 43;
pub const VoxType_VOX_MONEY_STOLEN: VoxType = 44;
pub const VoxType_VOX_SHIP_LOST: VoxType = 45;
pub const VoxType_VOX_SATALITE_LAUNCHED: VoxType = 46;
pub const VoxType_VOX_SONAR_AVAILABLE: VoxType = 47;
pub const VoxType_VOX_none10: VoxType = 48;
pub const VoxType_VOX_SOVIET_FORCES_APPROACHING: VoxType = 49;
pub const VoxType_VOX_SOVIET_REINFORCEMENTS: VoxType = 50;
pub const VoxType_VOX_TRAINING: VoxType = 51;
pub const VoxType_VOX_ABOMB_READY: VoxType = 52;
pub const VoxType_VOX_ABOMB_LAUNCH: VoxType = 53;
pub const VoxType_VOX_ALLIES_N: VoxType = 54;
pub const VoxType_VOX_ALLIES_S: VoxType = 55;
pub const VoxType_VOX_ALLIES_E: VoxType = 56;
pub const VoxType_VOX_ALLIES_W: VoxType = 57;
pub const VoxType_VOX_OBJECTIVE1: VoxType = 58;
pub const VoxType_VOX_OBJECTIVE2: VoxType = 59;
pub const VoxType_VOX_OBJECTIVE3: VoxType = 60;
pub const VoxType_VOX_IRON_CHARGING: VoxType = 61;
pub const VoxType_VOX_IRON_READY: VoxType = 62;
pub const VoxType_VOX_RESCUED: VoxType = 63;
pub const VoxType_VOX_OBJECTIVE_NOT: VoxType = 64;
pub const VoxType_VOX_SIGNAL_N: VoxType = 65;
pub const VoxType_VOX_SIGNAL_S: VoxType = 66;
pub const VoxType_VOX_SIGNAL_E: VoxType = 67;
pub const VoxType_VOX_SIGNAL_W: VoxType = 68;
pub const VoxType_VOX_SPY_PLANE: VoxType = 69;
pub const VoxType_VOX_FREED: VoxType = 70;
pub const VoxType_VOX_UPGRADE_ARMOR: VoxType = 71;
pub const VoxType_VOX_UPGRADE_FIREPOWER: VoxType = 72;
pub const VoxType_VOX_UPGRADE_SPEED: VoxType = 73;
pub const VoxType_VOX_MISSION_TIMER: VoxType = 74;
pub const VoxType_VOX_UNIT_FULL: VoxType = 75;
pub const VoxType_VOX_UNIT_REPAIRED: VoxType = 76;
pub const VoxType_VOX_TIME_40: VoxType = 77;
pub const VoxType_VOX_TIME_30: VoxType = 78;
pub const VoxType_VOX_TIME_20: VoxType = 79;
pub const VoxType_VOX_TIME_10: VoxType = 80;
pub const VoxType_VOX_TIME_5: VoxType = 81;
pub const VoxType_VOX_TIME_4: VoxType = 82;
pub const VoxType_VOX_TIME_3: VoxType = 83;
pub const VoxType_VOX_TIME_2: VoxType = 84;
pub const VoxType_VOX_TIME_1: VoxType = 85;
pub const VoxType_VOX_TIME_STOP: VoxType = 86;
pub const VoxType_VOX_UNIT_SOLD: VoxType = 87;
pub const VoxType_VOX_TIMER_STARTED: VoxType = 88;
pub const VoxType_VOX_TARGET_RESCUED: VoxType = 89;
pub const VoxType_VOX_TARGET_FREED: VoxType = 90;
pub const VoxType_VOX_TANYA_RESCUED: VoxType = 91;
pub const VoxType_VOX_STRUCTURE_SOLD: VoxType = 92;
pub const VoxType_VOX_SOVIET_FORCES_FALLEN: VoxType = 93;
pub const VoxType_VOX_SOVIET_SELECTED: VoxType = 94;
pub const VoxType_VOX_SOVIET_EMPIRE_FALLEN: VoxType = 95;
pub const VoxType_VOX_OPERATION_TERMINATED: VoxType = 96;
pub const VoxType_VOX_OBJECTIVE_REACHED: VoxType = 97;
pub const VoxType_VOX_OBJECTIVE_NOT_REACHED: VoxType = 98;
pub const VoxType_VOX_OBJECTIVE_MET: VoxType = 99;
pub const VoxType_VOX_MERCENARY_RESCUED: VoxType = 100;
pub const VoxType_VOX_MERCENARY_FREED: VoxType = 101;
pub const VoxType_VOX_KOSOYGEN_FREED: VoxType = 102;
pub const VoxType_VOX_FLARE_DETECTED: VoxType = 103;
pub const VoxType_VOX_COMMANDO_RESCUED: VoxType = 104;
pub const VoxType_VOX_COMMANDO_FREED: VoxType = 105;
pub const VoxType_VOX_BUILDING_IN_PROGRESS: VoxType = 106;
pub const VoxType_VOX_ATOM_PREPPING: VoxType = 107;
pub const VoxType_VOX_ALLIED_SELECTED: VoxType = 108;
pub const VoxType_VOX_ABOMB_PREPPING: VoxType = 109;
pub const VoxType_VOX_ATOM_LAUNCHED: VoxType = 110;
pub const VoxType_VOX_ALLIED_FORCES_FALLEN: VoxType = 111;
pub const VoxType_VOX_ABOMB_AVAILABLE: VoxType = 112;
pub const VoxType_VOX_ALLIED_REINFORCEMENTS: VoxType = 113;
pub const VoxType_VOX_SAVE1: VoxType = 114;
pub const VoxType_VOX_LOAD1: VoxType = 115;
pub const VoxType_VOX_COUNT: VoxType = 116;
pub const VoxType_VOX_FIRST: VoxType = 0;
pub type TemplateType = u16;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_WATER: TemplateType = 1;
pub const TemplateType_TEMPLATE_WATER2: TemplateType = 2;
pub const TemplateType_TEMPLATE_SHORE01: TemplateType = 3;
pub const TemplateType_TEMPLATE_SHORE02: TemplateType = 4;
pub const TemplateType_TEMPLATE_SHORE03: TemplateType = 5;
pub const TemplateType_TEMPLATE_SHORE04: TemplateType = 6;
pub const TemplateType_TEMPLATE_SHORE05: TemplateType = 7;
pub const TemplateType_TEMPLATE_SHORE06: TemplateType = 8;
pub const TemplateType_TEMPLATE_SHORE07: TemplateType = 9;
pub const TemplateType_TEMPLATE_SHORE08: TemplateType = 10;
pub const TemplateType_TEMPLATE_SHORE09: TemplateType = 11;
pub const TemplateType_TEMPLATE_SHORE10: TemplateType = 12;
pub const TemplateType_TEMPLATE_SHORE11: TemplateType = 13;
pub const TemplateType_TEMPLATE_SHORE12: TemplateType = 14;
pub const TemplateType_TEMPLATE_SHORE13: TemplateType = 15;
pub const TemplateType_TEMPLATE_SHORE14: TemplateType = 16;
pub const TemplateType_TEMPLATE_SHORE15: TemplateType = 17;
pub const TemplateType_TEMPLATE_SHORE16: TemplateType = 18;
pub const TemplateType_TEMPLATE_SHORE17: TemplateType = 19;
pub const TemplateType_TEMPLATE_SHORE18: TemplateType = 20;
pub const TemplateType_TEMPLATE_SHORE19: TemplateType = 21;
pub const TemplateType_TEMPLATE_SHORE20: TemplateType = 22;
pub const TemplateType_TEMPLATE_SHORE21: TemplateType = 23;
pub const TemplateType_TEMPLATE_SHORE22: TemplateType = 24;
pub const TemplateType_TEMPLATE_SHORE23: TemplateType = 25;
pub const TemplateType_TEMPLATE_SHORE24: TemplateType = 26;
pub const TemplateType_TEMPLATE_SHORE25: TemplateType = 27;
pub const TemplateType_TEMPLATE_SHORE26: TemplateType = 28;
pub const TemplateType_TEMPLATE_SHORE27: TemplateType = 29;
pub const TemplateType_TEMPLATE_SHORE28: TemplateType = 30;
pub const TemplateType_TEMPLATE_SHORE29: TemplateType = 31;
pub const TemplateType_TEMPLATE_SHORE30: TemplateType = 32;
pub const TemplateType_TEMPLATE_SHORE31: TemplateType = 33;
pub const TemplateType_TEMPLATE_SHORE32: TemplateType = 34;
pub const TemplateType_TEMPLATE_SHORE33: TemplateType = 35;
pub const TemplateType_TEMPLATE_SHORE34: TemplateType = 36;
pub const TemplateType_TEMPLATE_SHORE35: TemplateType = 37;
pub const TemplateType_TEMPLATE_SHORE36: TemplateType = 38;
pub const TemplateType_TEMPLATE_SHORE37: TemplateType = 39;
pub const TemplateType_TEMPLATE_SHORE38: TemplateType = 40;
pub const TemplateType_TEMPLATE_SHORE39: TemplateType = 41;
pub const TemplateType_TEMPLATE_SHORE40: TemplateType = 42;
pub const TemplateType_TEMPLATE_SHORE41: TemplateType = 43;
pub const TemplateType_TEMPLATE_SHORE42: TemplateType = 44;
pub const TemplateType_TEMPLATE_SHORE43: TemplateType = 45;
pub const TemplateType_TEMPLATE_SHORE44: TemplateType = 46;
pub const TemplateType_TEMPLATE_SHORE45: TemplateType = 47;
pub const TemplateType_TEMPLATE_SHORE46: TemplateType = 48;
pub const TemplateType_TEMPLATE_SHORE47: TemplateType = 49;
pub const TemplateType_TEMPLATE_SHORE48: TemplateType = 50;
pub const TemplateType_TEMPLATE_SHORE49: TemplateType = 51;
pub const TemplateType_TEMPLATE_SHORE50: TemplateType = 52;
pub const TemplateType_TEMPLATE_SHORE51: TemplateType = 53;
pub const TemplateType_TEMPLATE_SHORE52: TemplateType = 54;
pub const TemplateType_TEMPLATE_SHORE53: TemplateType = 55;
pub const TemplateType_TEMPLATE_SHORE54: TemplateType = 56;
pub const TemplateType_TEMPLATE_SHORE55: TemplateType = 57;
pub const TemplateType_TEMPLATE_SHORE56: TemplateType = 58;
pub const TemplateType_TEMPLATE_SHORECLIFF01: TemplateType = 59;
pub const TemplateType_TEMPLATE_SHORECLIFF02: TemplateType = 60;
pub const TemplateType_TEMPLATE_SHORECLIFF03: TemplateType = 61;
pub const TemplateType_TEMPLATE_SHORECLIFF04: TemplateType = 62;
pub const TemplateType_TEMPLATE_SHORECLIFF05: TemplateType = 63;
pub const TemplateType_TEMPLATE_SHORECLIFF06: TemplateType = 64;
pub const TemplateType_TEMPLATE_SHORECLIFF07: TemplateType = 65;
pub const TemplateType_TEMPLATE_SHORECLIFF08: TemplateType = 66;
pub const TemplateType_TEMPLATE_SHORECLIFF09: TemplateType = 67;
pub const TemplateType_TEMPLATE_SHORECLIFF10: TemplateType = 68;
pub const TemplateType_TEMPLATE_SHORECLIFF11: TemplateType = 69;
pub const TemplateType_TEMPLATE_SHORECLIFF12: TemplateType = 70;
pub const TemplateType_TEMPLATE_SHORECLIFF13: TemplateType = 71;
pub const TemplateType_TEMPLATE_SHORECLIFF14: TemplateType = 72;
pub const TemplateType_TEMPLATE_SHORECLIFF15: TemplateType = 73;
pub const TemplateType_TEMPLATE_SHORECLIFF16: TemplateType = 74;
pub const TemplateType_TEMPLATE_SHORECLIFF17: TemplateType = 75;
pub const TemplateType_TEMPLATE_SHORECLIFF18: TemplateType = 76;
pub const TemplateType_TEMPLATE_SHORECLIFF19: TemplateType = 77;
pub const TemplateType_TEMPLATE_SHORECLIFF20: TemplateType = 78;
pub const TemplateType_TEMPLATE_SHORECLIFF21: TemplateType = 79;
pub const TemplateType_TEMPLATE_SHORECLIFF22: TemplateType = 80;
pub const TemplateType_TEMPLATE_SHORECLIFF23: TemplateType = 81;
pub const TemplateType_TEMPLATE_SHORECLIFF24: TemplateType = 82;
pub const TemplateType_TEMPLATE_SHORECLIFF25: TemplateType = 83;
pub const TemplateType_TEMPLATE_SHORECLIFF26: TemplateType = 84;
pub const TemplateType_TEMPLATE_SHORECLIFF27: TemplateType = 85;
pub const TemplateType_TEMPLATE_SHORECLIFF28: TemplateType = 86;
pub const TemplateType_TEMPLATE_SHORECLIFF29: TemplateType = 87;
pub const TemplateType_TEMPLATE_SHORECLIFF30: TemplateType = 88;
pub const TemplateType_TEMPLATE_SHORECLIFF31: TemplateType = 89;
pub const TemplateType_TEMPLATE_SHORECLIFF32: TemplateType = 90;
pub const TemplateType_TEMPLATE_SHORECLIFF33: TemplateType = 91;
pub const TemplateType_TEMPLATE_SHORECLIFF34: TemplateType = 92;
pub const TemplateType_TEMPLATE_SHORECLIFF35: TemplateType = 93;
pub const TemplateType_TEMPLATE_SHORECLIFF36: TemplateType = 94;
pub const TemplateType_TEMPLATE_SHORECLIFF37: TemplateType = 95;
pub const TemplateType_TEMPLATE_SHORECLIFF38: TemplateType = 96;
pub const TemplateType_TEMPLATE_BOULDER1: TemplateType = 97;
pub const TemplateType_TEMPLATE_BOULDER2: TemplateType = 98;
pub const TemplateType_TEMPLATE_BOULDER3: TemplateType = 99;
pub const TemplateType_TEMPLATE_BOULDER4: TemplateType = 100;
pub const TemplateType_TEMPLATE_BOULDER5: TemplateType = 101;
pub const TemplateType_TEMPLATE_BOULDER6: TemplateType = 102;
pub const TemplateType_TEMPLATE_PATCH01: TemplateType = 103;
pub const TemplateType_TEMPLATE_PATCH02: TemplateType = 104;
pub const TemplateType_TEMPLATE_PATCH03: TemplateType = 105;
pub const TemplateType_TEMPLATE_PATCH04: TemplateType = 106;
pub const TemplateType_TEMPLATE_PATCH07: TemplateType = 107;
pub const TemplateType_TEMPLATE_PATCH08: TemplateType = 108;
pub const TemplateType_TEMPLATE_PATCH13: TemplateType = 109;
pub const TemplateType_TEMPLATE_PATCH14: TemplateType = 110;
pub const TemplateType_TEMPLATE_PATCH15: TemplateType = 111;
pub const TemplateType_TEMPLATE_RIVER01: TemplateType = 112;
pub const TemplateType_TEMPLATE_RIVER02: TemplateType = 113;
pub const TemplateType_TEMPLATE_RIVER03: TemplateType = 114;
pub const TemplateType_TEMPLATE_RIVER04: TemplateType = 115;
pub const TemplateType_TEMPLATE_RIVER05: TemplateType = 116;
pub const TemplateType_TEMPLATE_RIVER06: TemplateType = 117;
pub const TemplateType_TEMPLATE_RIVER07: TemplateType = 118;
pub const TemplateType_TEMPLATE_RIVER08: TemplateType = 119;
pub const TemplateType_TEMPLATE_RIVER09: TemplateType = 120;
pub const TemplateType_TEMPLATE_RIVER10: TemplateType = 121;
pub const TemplateType_TEMPLATE_RIVER11: TemplateType = 122;
pub const TemplateType_TEMPLATE_RIVER12: TemplateType = 123;
pub const TemplateType_TEMPLATE_RIVER13: TemplateType = 124;
pub const TemplateType_TEMPLATE_FALLS1: TemplateType = 125;
pub const TemplateType_TEMPLATE_FALLS1A: TemplateType = 126;
pub const TemplateType_TEMPLATE_FALLS2: TemplateType = 127;
pub const TemplateType_TEMPLATE_FALLS2A: TemplateType = 128;
pub const TemplateType_TEMPLATE_FORD1: TemplateType = 129;
pub const TemplateType_TEMPLATE_FORD2: TemplateType = 130;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 131;
pub const TemplateType_TEMPLATE_BRIDGE1D: TemplateType = 132;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 133;
pub const TemplateType_TEMPLATE_BRIDGE2D: TemplateType = 134;
pub const TemplateType_TEMPLATE_SLOPE01: TemplateType = 135;
pub const TemplateType_TEMPLATE_SLOPE02: TemplateType = 136;
pub const TemplateType_TEMPLATE_SLOPE03: TemplateType = 137;
pub const TemplateType_TEMPLATE_SLOPE04: TemplateType = 138;
pub const TemplateType_TEMPLATE_SLOPE05: TemplateType = 139;
pub const TemplateType_TEMPLATE_SLOPE06: TemplateType = 140;
pub const TemplateType_TEMPLATE_SLOPE07: TemplateType = 141;
pub const TemplateType_TEMPLATE_SLOPE08: TemplateType = 142;
pub const TemplateType_TEMPLATE_SLOPE09: TemplateType = 143;
pub const TemplateType_TEMPLATE_SLOPE10: TemplateType = 144;
pub const TemplateType_TEMPLATE_SLOPE11: TemplateType = 145;
pub const TemplateType_TEMPLATE_SLOPE12: TemplateType = 146;
pub const TemplateType_TEMPLATE_SLOPE13: TemplateType = 147;
pub const TemplateType_TEMPLATE_SLOPE14: TemplateType = 148;
pub const TemplateType_TEMPLATE_SLOPE15: TemplateType = 149;
pub const TemplateType_TEMPLATE_SLOPE16: TemplateType = 150;
pub const TemplateType_TEMPLATE_SLOPE17: TemplateType = 151;
pub const TemplateType_TEMPLATE_SLOPE18: TemplateType = 152;
pub const TemplateType_TEMPLATE_SLOPE19: TemplateType = 153;
pub const TemplateType_TEMPLATE_SLOPE20: TemplateType = 154;
pub const TemplateType_TEMPLATE_SLOPE21: TemplateType = 155;
pub const TemplateType_TEMPLATE_SLOPE22: TemplateType = 156;
pub const TemplateType_TEMPLATE_SLOPE23: TemplateType = 157;
pub const TemplateType_TEMPLATE_SLOPE24: TemplateType = 158;
pub const TemplateType_TEMPLATE_SLOPE25: TemplateType = 159;
pub const TemplateType_TEMPLATE_SLOPE26: TemplateType = 160;
pub const TemplateType_TEMPLATE_SLOPE27: TemplateType = 161;
pub const TemplateType_TEMPLATE_SLOPE28: TemplateType = 162;
pub const TemplateType_TEMPLATE_SLOPE29: TemplateType = 163;
pub const TemplateType_TEMPLATE_SLOPE30: TemplateType = 164;
pub const TemplateType_TEMPLATE_SLOPE31: TemplateType = 165;
pub const TemplateType_TEMPLATE_SLOPE32: TemplateType = 166;
pub const TemplateType_TEMPLATE_SLOPE33: TemplateType = 167;
pub const TemplateType_TEMPLATE_SLOPE34: TemplateType = 168;
pub const TemplateType_TEMPLATE_SLOPE35: TemplateType = 169;
pub const TemplateType_TEMPLATE_SLOPE36: TemplateType = 170;
pub const TemplateType_TEMPLATE_SLOPE37: TemplateType = 171;
pub const TemplateType_TEMPLATE_SLOPE38: TemplateType = 172;
pub const TemplateType_TEMPLATE_ROAD01: TemplateType = 173;
pub const TemplateType_TEMPLATE_ROAD02: TemplateType = 174;
pub const TemplateType_TEMPLATE_ROAD03: TemplateType = 175;
pub const TemplateType_TEMPLATE_ROAD04: TemplateType = 176;
pub const TemplateType_TEMPLATE_ROAD05: TemplateType = 177;
pub const TemplateType_TEMPLATE_ROAD06: TemplateType = 178;
pub const TemplateType_TEMPLATE_ROAD07: TemplateType = 179;
pub const TemplateType_TEMPLATE_ROAD08: TemplateType = 180;
pub const TemplateType_TEMPLATE_ROAD09: TemplateType = 181;
pub const TemplateType_TEMPLATE_ROAD10: TemplateType = 182;
pub const TemplateType_TEMPLATE_ROAD11: TemplateType = 183;
pub const TemplateType_TEMPLATE_ROAD12: TemplateType = 184;
pub const TemplateType_TEMPLATE_ROAD13: TemplateType = 185;
pub const TemplateType_TEMPLATE_ROAD14: TemplateType = 186;
pub const TemplateType_TEMPLATE_ROAD15: TemplateType = 187;
pub const TemplateType_TEMPLATE_ROAD16: TemplateType = 188;
pub const TemplateType_TEMPLATE_ROAD17: TemplateType = 189;
pub const TemplateType_TEMPLATE_ROAD18: TemplateType = 190;
pub const TemplateType_TEMPLATE_ROAD19: TemplateType = 191;
pub const TemplateType_TEMPLATE_ROAD20: TemplateType = 192;
pub const TemplateType_TEMPLATE_ROAD21: TemplateType = 193;
pub const TemplateType_TEMPLATE_ROAD22: TemplateType = 194;
pub const TemplateType_TEMPLATE_ROAD23: TemplateType = 195;
pub const TemplateType_TEMPLATE_ROAD24: TemplateType = 196;
pub const TemplateType_TEMPLATE_ROAD25: TemplateType = 197;
pub const TemplateType_TEMPLATE_ROAD26: TemplateType = 198;
pub const TemplateType_TEMPLATE_ROAD27: TemplateType = 199;
pub const TemplateType_TEMPLATE_ROAD28: TemplateType = 200;
pub const TemplateType_TEMPLATE_ROAD29: TemplateType = 201;
pub const TemplateType_TEMPLATE_ROAD30: TemplateType = 202;
pub const TemplateType_TEMPLATE_ROAD31: TemplateType = 203;
pub const TemplateType_TEMPLATE_ROAD32: TemplateType = 204;
pub const TemplateType_TEMPLATE_ROAD33: TemplateType = 205;
pub const TemplateType_TEMPLATE_ROAD34: TemplateType = 206;
pub const TemplateType_TEMPLATE_ROAD35: TemplateType = 207;
pub const TemplateType_TEMPLATE_ROAD36: TemplateType = 208;
pub const TemplateType_TEMPLATE_ROAD37: TemplateType = 209;
pub const TemplateType_TEMPLATE_ROAD38: TemplateType = 210;
pub const TemplateType_TEMPLATE_ROAD39: TemplateType = 211;
pub const TemplateType_TEMPLATE_ROAD40: TemplateType = 212;
pub const TemplateType_TEMPLATE_ROAD41: TemplateType = 213;
pub const TemplateType_TEMPLATE_ROAD42: TemplateType = 214;
pub const TemplateType_TEMPLATE_ROAD43: TemplateType = 215;
pub const TemplateType_TEMPLATE_ROUGH01: TemplateType = 216;
pub const TemplateType_TEMPLATE_ROUGH02: TemplateType = 217;
pub const TemplateType_TEMPLATE_ROUGH03: TemplateType = 218;
pub const TemplateType_TEMPLATE_ROUGH04: TemplateType = 219;
pub const TemplateType_TEMPLATE_ROUGH05: TemplateType = 220;
pub const TemplateType_TEMPLATE_ROUGH06: TemplateType = 221;
pub const TemplateType_TEMPLATE_ROUGH07: TemplateType = 222;
pub const TemplateType_TEMPLATE_ROUGH08: TemplateType = 223;
pub const TemplateType_TEMPLATE_ROUGH09: TemplateType = 224;
pub const TemplateType_TEMPLATE_ROUGH10: TemplateType = 225;
pub const TemplateType_TEMPLATE_ROUGH11: TemplateType = 226;
pub const TemplateType_TEMPLATE_ROAD44: TemplateType = 227;
pub const TemplateType_TEMPLATE_ROAD45: TemplateType = 228;
pub const TemplateType_TEMPLATE_RIVER14: TemplateType = 229;
pub const TemplateType_TEMPLATE_RIVER15: TemplateType = 230;
pub const TemplateType_TEMPLATE_RIVERCLIFF01: TemplateType = 231;
pub const TemplateType_TEMPLATE_RIVERCLIFF02: TemplateType = 232;
pub const TemplateType_TEMPLATE_RIVERCLIFF03: TemplateType = 233;
pub const TemplateType_TEMPLATE_RIVERCLIFF04: TemplateType = 234;
pub const TemplateType_TEMPLATE_BRIDGE_1A: TemplateType = 235;
pub const TemplateType_TEMPLATE_BRIDGE_1B: TemplateType = 236;
pub const TemplateType_TEMPLATE_BRIDGE_1C: TemplateType = 237;
pub const TemplateType_TEMPLATE_BRIDGE_2A: TemplateType = 238;
pub const TemplateType_TEMPLATE_BRIDGE_2B: TemplateType = 239;
pub const TemplateType_TEMPLATE_BRIDGE_2C: TemplateType = 240;
pub const TemplateType_TEMPLATE_BRIDGE_3A: TemplateType = 241;
pub const TemplateType_TEMPLATE_BRIDGE_3B: TemplateType = 242;
pub const TemplateType_TEMPLATE_BRIDGE_3C: TemplateType = 243;
pub const TemplateType_TEMPLATE_BRIDGE_3D: TemplateType = 244;
pub const TemplateType_TEMPLATE_BRIDGE_3E: TemplateType = 245;
pub const TemplateType_TEMPLATE_BRIDGE_3F: TemplateType = 246;
pub const TemplateType_TEMPLATE_F01: TemplateType = 247;
pub const TemplateType_TEMPLATE_F02: TemplateType = 248;
pub const TemplateType_TEMPLATE_F03: TemplateType = 249;
pub const TemplateType_TEMPLATE_F04: TemplateType = 250;
pub const TemplateType_TEMPLATE_F05: TemplateType = 251;
pub const TemplateType_TEMPLATE_F06: TemplateType = 252;
pub const TemplateType_TEMPLATE_ARRO0001: TemplateType = 253;
pub const TemplateType_TEMPLATE_ARRO0002: TemplateType = 254;
pub const TemplateType_TEMPLATE_ARRO0003: TemplateType = 255;
pub const TemplateType_TEMPLATE_ARRO0004: TemplateType = 256;
pub const TemplateType_TEMPLATE_ARRO0005: TemplateType = 257;
pub const TemplateType_TEMPLATE_ARRO0006: TemplateType = 258;
pub const TemplateType_TEMPLATE_ARRO0007: TemplateType = 259;
pub const TemplateType_TEMPLATE_ARRO0008: TemplateType = 260;
pub const TemplateType_TEMPLATE_ARRO0009: TemplateType = 261;
pub const TemplateType_TEMPLATE_ARRO0010: TemplateType = 262;
pub const TemplateType_TEMPLATE_ARRO0011: TemplateType = 263;
pub const TemplateType_TEMPLATE_ARRO0012: TemplateType = 264;
pub const TemplateType_TEMPLATE_ARRO0013: TemplateType = 265;
pub const TemplateType_TEMPLATE_ARRO0014: TemplateType = 266;
pub const TemplateType_TEMPLATE_ARRO0015: TemplateType = 267;
pub const TemplateType_TEMPLATE_FLOR0001: TemplateType = 268;
pub const TemplateType_TEMPLATE_FLOR0002: TemplateType = 269;
pub const TemplateType_TEMPLATE_FLOR0003: TemplateType = 270;
pub const TemplateType_TEMPLATE_FLOR0004: TemplateType = 271;
pub const TemplateType_TEMPLATE_FLOR0005: TemplateType = 272;
pub const TemplateType_TEMPLATE_FLOR0006: TemplateType = 273;
pub const TemplateType_TEMPLATE_FLOR0007: TemplateType = 274;
pub const TemplateType_TEMPLATE_GFLR0001: TemplateType = 275;
pub const TemplateType_TEMPLATE_GFLR0002: TemplateType = 276;
pub const TemplateType_TEMPLATE_GFLR0003: TemplateType = 277;
pub const TemplateType_TEMPLATE_GFLR0004: TemplateType = 278;
pub const TemplateType_TEMPLATE_GFLR0005: TemplateType = 279;
pub const TemplateType_TEMPLATE_GSTR0001: TemplateType = 280;
pub const TemplateType_TEMPLATE_GSTR0002: TemplateType = 281;
pub const TemplateType_TEMPLATE_GSTR0003: TemplateType = 282;
pub const TemplateType_TEMPLATE_GSTR0004: TemplateType = 283;
pub const TemplateType_TEMPLATE_GSTR0005: TemplateType = 284;
pub const TemplateType_TEMPLATE_GSTR0006: TemplateType = 285;
pub const TemplateType_TEMPLATE_GSTR0007: TemplateType = 286;
pub const TemplateType_TEMPLATE_GSTR0008: TemplateType = 287;
pub const TemplateType_TEMPLATE_GSTR0009: TemplateType = 288;
pub const TemplateType_TEMPLATE_GSTR0010: TemplateType = 289;
pub const TemplateType_TEMPLATE_GSTR0011: TemplateType = 290;
pub const TemplateType_TEMPLATE_LWAL0001: TemplateType = 291;
pub const TemplateType_TEMPLATE_LWAL0002: TemplateType = 292;
pub const TemplateType_TEMPLATE_LWAL0003: TemplateType = 293;
pub const TemplateType_TEMPLATE_LWAL0004: TemplateType = 294;
pub const TemplateType_TEMPLATE_LWAL0005: TemplateType = 295;
pub const TemplateType_TEMPLATE_LWAL0006: TemplateType = 296;
pub const TemplateType_TEMPLATE_LWAL0007: TemplateType = 297;
pub const TemplateType_TEMPLATE_LWAL0008: TemplateType = 298;
pub const TemplateType_TEMPLATE_LWAL0009: TemplateType = 299;
pub const TemplateType_TEMPLATE_LWAL0010: TemplateType = 300;
pub const TemplateType_TEMPLATE_LWAL0011: TemplateType = 301;
pub const TemplateType_TEMPLATE_LWAL0012: TemplateType = 302;
pub const TemplateType_TEMPLATE_LWAL0013: TemplateType = 303;
pub const TemplateType_TEMPLATE_LWAL0014: TemplateType = 304;
pub const TemplateType_TEMPLATE_LWAL0015: TemplateType = 305;
pub const TemplateType_TEMPLATE_LWAL0016: TemplateType = 306;
pub const TemplateType_TEMPLATE_LWAL0017: TemplateType = 307;
pub const TemplateType_TEMPLATE_LWAL0018: TemplateType = 308;
pub const TemplateType_TEMPLATE_LWAL0019: TemplateType = 309;
pub const TemplateType_TEMPLATE_LWAL0020: TemplateType = 310;
pub const TemplateType_TEMPLATE_LWAL0021: TemplateType = 311;
pub const TemplateType_TEMPLATE_LWAL0022: TemplateType = 312;
pub const TemplateType_TEMPLATE_LWAL0023: TemplateType = 313;
pub const TemplateType_TEMPLATE_LWAL0024: TemplateType = 314;
pub const TemplateType_TEMPLATE_LWAL0025: TemplateType = 315;
pub const TemplateType_TEMPLATE_LWAL0026: TemplateType = 316;
pub const TemplateType_TEMPLATE_LWAL0027: TemplateType = 317;
pub const TemplateType_TEMPLATE_STRP0001: TemplateType = 318;
pub const TemplateType_TEMPLATE_STRP0002: TemplateType = 319;
pub const TemplateType_TEMPLATE_STRP0003: TemplateType = 320;
pub const TemplateType_TEMPLATE_STRP0004: TemplateType = 321;
pub const TemplateType_TEMPLATE_STRP0005: TemplateType = 322;
pub const TemplateType_TEMPLATE_STRP0006: TemplateType = 323;
pub const TemplateType_TEMPLATE_STRP0007: TemplateType = 324;
pub const TemplateType_TEMPLATE_STRP0008: TemplateType = 325;
pub const TemplateType_TEMPLATE_STRP0009: TemplateType = 326;
pub const TemplateType_TEMPLATE_STRP0010: TemplateType = 327;
pub const TemplateType_TEMPLATE_STRP0011: TemplateType = 328;
pub const TemplateType_TEMPLATE_WALL0001: TemplateType = 329;
pub const TemplateType_TEMPLATE_WALL0002: TemplateType = 330;
pub const TemplateType_TEMPLATE_WALL0003: TemplateType = 331;
pub const TemplateType_TEMPLATE_WALL0004: TemplateType = 332;
pub const TemplateType_TEMPLATE_WALL0005: TemplateType = 333;
pub const TemplateType_TEMPLATE_WALL0006: TemplateType = 334;
pub const TemplateType_TEMPLATE_WALL0007: TemplateType = 335;
pub const TemplateType_TEMPLATE_WALL0008: TemplateType = 336;
pub const TemplateType_TEMPLATE_WALL0009: TemplateType = 337;
pub const TemplateType_TEMPLATE_WALL0010: TemplateType = 338;
pub const TemplateType_TEMPLATE_WALL0011: TemplateType = 339;
pub const TemplateType_TEMPLATE_WALL0012: TemplateType = 340;
pub const TemplateType_TEMPLATE_WALL0013: TemplateType = 341;
pub const TemplateType_TEMPLATE_WALL0014: TemplateType = 342;
pub const TemplateType_TEMPLATE_WALL0015: TemplateType = 343;
pub const TemplateType_TEMPLATE_WALL0016: TemplateType = 344;
pub const TemplateType_TEMPLATE_WALL0017: TemplateType = 345;
pub const TemplateType_TEMPLATE_WALL0018: TemplateType = 346;
pub const TemplateType_TEMPLATE_WALL0019: TemplateType = 347;
pub const TemplateType_TEMPLATE_WALL0020: TemplateType = 348;
pub const TemplateType_TEMPLATE_WALL0021: TemplateType = 349;
pub const TemplateType_TEMPLATE_WALL0022: TemplateType = 350;
pub const TemplateType_TEMPLATE_WALL0023: TemplateType = 351;
pub const TemplateType_TEMPLATE_WALL0024: TemplateType = 352;
pub const TemplateType_TEMPLATE_WALL0025: TemplateType = 353;
pub const TemplateType_TEMPLATE_WALL0026: TemplateType = 354;
pub const TemplateType_TEMPLATE_WALL0027: TemplateType = 355;
pub const TemplateType_TEMPLATE_WALL0028: TemplateType = 356;
pub const TemplateType_TEMPLATE_WALL0029: TemplateType = 357;
pub const TemplateType_TEMPLATE_WALL0030: TemplateType = 358;
pub const TemplateType_TEMPLATE_WALL0031: TemplateType = 359;
pub const TemplateType_TEMPLATE_WALL0032: TemplateType = 360;
pub const TemplateType_TEMPLATE_WALL0033: TemplateType = 361;
pub const TemplateType_TEMPLATE_WALL0034: TemplateType = 362;
pub const TemplateType_TEMPLATE_WALL0035: TemplateType = 363;
pub const TemplateType_TEMPLATE_WALL0036: TemplateType = 364;
pub const TemplateType_TEMPLATE_WALL0037: TemplateType = 365;
pub const TemplateType_TEMPLATE_WALL0038: TemplateType = 366;
pub const TemplateType_TEMPLATE_WALL0039: TemplateType = 367;
pub const TemplateType_TEMPLATE_WALL0040: TemplateType = 368;
pub const TemplateType_TEMPLATE_WALL0041: TemplateType = 369;
pub const TemplateType_TEMPLATE_WALL0042: TemplateType = 370;
pub const TemplateType_TEMPLATE_WALL0043: TemplateType = 371;
pub const TemplateType_TEMPLATE_WALL0044: TemplateType = 372;
pub const TemplateType_TEMPLATE_WALL0045: TemplateType = 373;
pub const TemplateType_TEMPLATE_WALL0046: TemplateType = 374;
pub const TemplateType_TEMPLATE_WALL0047: TemplateType = 375;
pub const TemplateType_TEMPLATE_WALL0048: TemplateType = 376;
pub const TemplateType_TEMPLATE_WALL0049: TemplateType = 377;
pub const TemplateType_TEMPLATE_BRIDGE1H: TemplateType = 378;
pub const TemplateType_TEMPLATE_BRIDGE2H: TemplateType = 379;
pub const TemplateType_TEMPLATE_BRIDGE_1AX: TemplateType = 380;
pub const TemplateType_TEMPLATE_BRIDGE_2AX: TemplateType = 381;
pub const TemplateType_TEMPLATE_BRIDGE1X: TemplateType = 382;
pub const TemplateType_TEMPLATE_BRIDGE2X: TemplateType = 383;
pub const TemplateType_TEMPLATE_XTRA0001: TemplateType = 384;
pub const TemplateType_TEMPLATE_XTRA0002: TemplateType = 385;
pub const TemplateType_TEMPLATE_XTRA0003: TemplateType = 386;
pub const TemplateType_TEMPLATE_XTRA0004: TemplateType = 387;
pub const TemplateType_TEMPLATE_XTRA0005: TemplateType = 388;
pub const TemplateType_TEMPLATE_XTRA0006: TemplateType = 389;
pub const TemplateType_TEMPLATE_XTRA0007: TemplateType = 390;
pub const TemplateType_TEMPLATE_XTRA0008: TemplateType = 391;
pub const TemplateType_TEMPLATE_XTRA0009: TemplateType = 392;
pub const TemplateType_TEMPLATE_XTRA0010: TemplateType = 393;
pub const TemplateType_TEMPLATE_XTRA0011: TemplateType = 394;
pub const TemplateType_TEMPLATE_XTRA0012: TemplateType = 395;
pub const TemplateType_TEMPLATE_XTRA0013: TemplateType = 396;
pub const TemplateType_TEMPLATE_XTRA0014: TemplateType = 397;
pub const TemplateType_TEMPLATE_XTRA0015: TemplateType = 398;
pub const TemplateType_TEMPLATE_XTRA0016: TemplateType = 399;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 400;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 65535;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub type WarheadType = libc::c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 4;
pub const WarheadType_WARHEAD_TESLA: WarheadType = 5;
pub const WarheadType_WARHEAD_DOG: WarheadType = 6;
pub const WarheadType_WARHEAD_NUKE: WarheadType = 7;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 8;
pub const WarheadType_WARHEAD_FIRST: WarheadType = 0;
pub type GameEnum = u32;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_SKIRMISH: GameEnum = 5;
pub const GameEnum_GAME_TEN: GameEnum = 6;
pub const GameEnum_GAME_MPATH: GameEnum = 7;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 8;
pub type ContextType = u32;
pub const ContextType_IN_JUV: ContextType = 2;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_LMOUSE: KeyNumType = 1;
pub const KeyNumType_KN_RMOUSE: KeyNumType = 2;
pub const KeyNumType_KN_LCTRL: KeyNumType = 17;
pub const KeyNumType_KN_LALT: KeyNumType = 18;
pub const KeyNumType_KN_LSHIFT: KeyNumType = 16;
pub const KeyNumType_KN_RLSE_BIT: KeyNumType = 2048;
pub type LayerType = i32;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
pub const WindowIndexType_WINDOWFCOL: WindowIndexType = 4;
pub const WindowIndexType_WINDOWBCOL: WindowIndexType = 5;
pub const WindowIndexType_WINDOWCURSORX: WindowIndexType = 6;
pub const WindowIndexType_WINDOWCURSORY: WindowIndexType = 7;
pub const WindowIndexType_WINDOWPADDING: WindowIndexType = 4096;
pub unsafe fn operator_inc_2(v: *mut HousesType) -> *mut HousesType {
    return match (
        { ((((*v) as i32) + (1)) as HousesType) },
        (v as *mut HousesType),
    ) {
        (__tmp_1, __tmp_0) => {
            __tmp_0.write(__tmp_1);
            __tmp_0
        }
    };
}
pub unsafe fn operator_post_inc_3(v: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut old: HousesType = (*v);
    (unsafe {
        let _v: *mut HousesType = v;
        operator_inc_2(_v)
    });
    return old;
}
pub unsafe fn operator_inc_4(v: *mut StructType) -> *mut StructType {
    return match (
        { ((((*v) as i32) + (1)) as StructType) },
        (v as *mut StructType),
    ) {
        (__tmp_3, __tmp_2) => {
            __tmp_2.write(__tmp_3);
            __tmp_2
        }
    };
}
pub unsafe fn operator_post_inc_5(v: *mut StructType, mut _a1: i32) -> StructType {
    let mut old: StructType = (*v);
    (unsafe {
        let _v: *mut StructType = v;
        operator_inc_4(_v)
    });
    return old;
}
pub unsafe fn operator_inc_6(v: *mut UnitType) -> *mut UnitType {
    return match (
        { ((((*v) as i32) + (1)) as UnitType) },
        (v as *mut UnitType),
    ) {
        (__tmp_5, __tmp_4) => {
            __tmp_4.write(__tmp_5);
            __tmp_4
        }
    };
}
pub unsafe fn operator_post_inc_7(v: *mut UnitType, mut _a1: i32) -> UnitType {
    let mut old: UnitType = (*v);
    (unsafe {
        let _v: *mut UnitType = v;
        operator_inc_6(_v)
    });
    return old;
}
pub unsafe fn operator_inc_8(v: *mut InfantryType) -> *mut InfantryType {
    return match (
        { ((((*v) as i32) + (1)) as InfantryType) },
        (v as *mut InfantryType),
    ) {
        (__tmp_7, __tmp_6) => {
            __tmp_6.write(__tmp_7);
            __tmp_6
        }
    };
}
pub unsafe fn operator_post_inc_9(v: *mut InfantryType, mut _a1: i32) -> InfantryType {
    let mut old: InfantryType = (*v);
    (unsafe {
        let _v: *mut InfantryType = v;
        operator_inc_8(_v)
    });
    return old;
}
pub unsafe fn operator_inc_10(v: *mut AircraftType) -> *mut AircraftType {
    return match (
        { ((((*v) as i32) + (1)) as AircraftType) },
        (v as *mut AircraftType),
    ) {
        (__tmp_9, __tmp_8) => {
            __tmp_8.write(__tmp_9);
            __tmp_8
        }
    };
}
pub unsafe fn operator_post_inc_11(v: *mut AircraftType, mut _a1: i32) -> AircraftType {
    let mut old: AircraftType = (*v);
    (unsafe {
        let _v: *mut AircraftType = v;
        operator_inc_10(_v)
    });
    return old;
}
pub unsafe fn operator_inc_12(v: *mut VesselType) -> *mut VesselType {
    return match (
        { ((((*v) as i32) + (1)) as VesselType) },
        (v as *mut VesselType),
    ) {
        (__tmp_11, __tmp_10) => {
            __tmp_10.write(__tmp_11);
            __tmp_10
        }
    };
}
pub unsafe fn operator_post_inc_13(v: *mut VesselType, mut _a1: i32) -> VesselType {
    let mut old: VesselType = (*v);
    (unsafe {
        let _v: *mut VesselType = v;
        operator_inc_12(_v)
    });
    return old;
}
pub unsafe fn operator_inc_14(v: *mut FacingType) -> *mut FacingType {
    return match (
        { ((((*v) as i32) + (1)) as FacingType) },
        (v as *mut FacingType),
    ) {
        (__tmp_13, __tmp_12) => {
            __tmp_12.write(__tmp_13);
            __tmp_12
        }
    };
}
pub unsafe fn operator_post_inc_15(v: *mut FacingType, mut _a1: i32) -> FacingType {
    let mut old: FacingType = (*v);
    (unsafe {
        let _v: *mut FacingType = v;
        operator_inc_14(_v)
    });
    return old;
}
pub type ShapeFlagsStub = u16;
pub const ShapeFlagsStub_SHAPE_NORMAL: ShapeFlagsStub = 0;
pub const ShapeFlagsStub_SHAPE_HORZ_REV: ShapeFlagsStub = 1;
pub const ShapeFlagsStub_SHAPE_VERT_REV: ShapeFlagsStub = 2;
pub const ShapeFlagsStub_SHAPE_SCALING: ShapeFlagsStub = 4;
pub const ShapeFlagsStub_SHAPE_VIEWPORT_REL: ShapeFlagsStub = 16;
pub const ShapeFlagsStub_SHAPE_WIN_REL: ShapeFlagsStub = 16;
pub const ShapeFlagsStub_SHAPE_CENTER: ShapeFlagsStub = 32;
pub const ShapeFlagsStub_SHAPE_BOTTOM: ShapeFlagsStub = 64;
pub const ShapeFlagsStub_SHAPE_FADING: ShapeFlagsStub = 256;
pub const ShapeFlagsStub_SHAPE_PREDATOR: ShapeFlagsStub = 512;
pub const ShapeFlagsStub_SHAPE_COMPACT: ShapeFlagsStub = 1024;
pub const ShapeFlagsStub_SHAPE_PRIORITY: ShapeFlagsStub = 2048;
pub const ShapeFlagsStub_SHAPE_GHOST: ShapeFlagsStub = 4096;
pub const ShapeFlagsStub_SHAPE_SHADOW: ShapeFlagsStub = 8192;
pub const ShapeFlagsStub_SHAPE_PARTIAL: ShapeFlagsStub = 16384;
pub const ShapeFlagsStub_SHAPE_COLOR: ShapeFlagsStub = 32768;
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
pub struct anon_17 {
    pub IsOpen: u8,
    pub LastTime: u32,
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
pub struct anon_18 {
    pub House: HousesType,
    pub Color: PlayerColorType,
    pub ID: HousesType,
    pub ProcessTime: i32,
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
pub struct anon_19 {
    pub LastTime: u32,
    pub LastChance: u8,
    pub Color: PlayerColorType,
}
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
pub union anon_16 {
    pub Game: anon_17,
    pub Player: anon_18,
    pub Chat: anon_19,
}
impl Default for anon_16 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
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
pub struct NodeNameTag {
    pub Name: [libc::c_char; 12],
    pub Address: u32,
    pub anon_16: anon_16,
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
pub struct TeamFormDataStruct {
    pub TeamSpeed: [i32; 20],
    pub TeamMaxSpeed: [i32; 20],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_NodeNameTag_ptr_ {
    count_: i32,
    storage_: *mut NodeNameTag,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_NodeNameTag_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).count_).write(0);
        (&raw mut (*this).storage_).write(std::ptr::null_mut());
    }
}
impl Default for DynamicVectorClass_NodeNameTag_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_NodeNameTag_ptr_ =
                    <DynamicVectorClass_NodeNameTag_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_MultiMission_ptr_ {
    count_: i32,
    storage_: *mut MultiMission,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_MultiMission_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).count_).write(0);
        (&raw mut (*this).storage_).write(std::ptr::null_mut());
    }
}
impl Default for DynamicVectorClass_MultiMission_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_MultiMission_ptr_ =
                    <DynamicVectorClass_MultiMission_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_ObjectClass_ptr_ {
    count_: i32,
    storage_: *mut ObjectClass,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_ObjectClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).count_).write(0);
        (&raw mut (*this).storage_).write(std::ptr::null_mut());
    }
}
impl Default for DynamicVectorClass_ObjectClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                    <DynamicVectorClass_ObjectClass_ptr_>::zero_init();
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
pub struct TFixedIHeapClass_AircraftClass_ {}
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
pub struct TFixedIHeapClass_AnimClass_ {}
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
pub struct TFixedIHeapClass_BuildingClass_ {}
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
pub struct TFixedIHeapClass_BulletClass_ {}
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
pub struct TFixedIHeapClass_FactoryClass_ {}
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
pub struct TFixedIHeapClass_HouseClass_ {}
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
pub struct TFixedIHeapClass_InfantryClass_ {}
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
pub struct TFixedIHeapClass_OverlayClass_ {}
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
pub struct TFixedIHeapClass_SmudgeClass_ {}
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
pub struct TFixedIHeapClass_TerrainClass_ {}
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
pub struct TFixedIHeapClass_UnitClass_ {}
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
pub struct TFixedIHeapClass_VesselClass_ {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
    raw__: DynamicVectorClass_ObjectClass_ptr_,
}
impl DefaultConstructibleUnsafe for DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).raw__);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct QueueClass_EventClass__256_ {
    pub Count: i32,
    storage_: EventClass,
    current_: i32,
}
impl DefaultConstructibleUnsafe for QueueClass_EventClass__256_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Count).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).storage_);
        (&raw mut (*this).current_).write(0);
    }
}
impl Default for QueueClass_EventClass__256_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__256_ =
                    <QueueClass_EventClass__256_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct QueueClass_EventClass__16384_ {
    pub Count: i32,
    storage_: EventClass,
    current_: i32,
}
impl DefaultConstructibleUnsafe for QueueClass_EventClass__16384_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Count).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).storage_);
        (&raw mut (*this).current_).write(0);
    }
}
impl Default for QueueClass_EventClass__16384_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__16384_ =
                    <QueueClass_EventClass__16384_>::zero_init();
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
#[cpp_from(*mut ObjectClass , construct_1, value)]
#[cpp_from(*const ObjectClass , construct_2, value)]
#[cpp_from(i16, construct_3, value)]
#[cpp_into(i32, to_i32)]
pub struct TargetClass {
    value_: i32,
}
impl TargetClass {
    pub unsafe fn construct_1(this: *mut Self, mut object: *mut ObjectClass) {
        (&raw mut (*this).value_).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut object: *const ObjectClass) {
        (&raw mut (*this).value_).write(0);
    }
    pub unsafe fn construct_3(this: *mut Self, mut cell: i16) {
        (&raw mut (*this).value_).write((cell as i32));
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).value_;
    }
}
impl DefaultConstructibleUnsafe for TargetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).value_).write(0);
    }
}
impl Default for TargetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TargetClass = <TargetClass>::zero_init();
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
pub struct TimerClassStub {}
impl TimerClassStub {
    pub unsafe fn Is_Active(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Was_Started(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Value(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Start(this: *mut Self) {}
    pub unsafe fn operator_assign_5(this: *mut Self, mut value: i32) -> *mut TimerClassStub {
        return &mut (*this);
    }
    pub unsafe fn operator_div(this: *const Self, mut divisor: i32) -> i32 {
        return 0;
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
pub struct Straw {}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        return size;
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        return size;
    }
    pub unsafe fn Is_Available(this: *const Self) -> bool {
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
pub struct Pipe {}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        return size;
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const libc::c_char) {}
    pub unsafe fn Get(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        return size;
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        return size;
    }
    pub unsafe fn Is_Available(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Clear_Search_Drives() {}
    pub unsafe fn Reset_Raw_Path() {}
    pub unsafe fn Set_Search_Drives(mut path: *const libc::c_char) {}
}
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
pub struct INIClass {}
impl INIClass {
    pub unsafe fn Load_1(this: *mut Self, mut name: *const libc::c_char) -> bool {
        return false;
    }
    pub unsafe fn Load_2(this: *mut Self, file: *mut CCFileClass) -> bool {
        return false;
    }
    pub unsafe fn Get_String_3(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut def: *const libc::c_char,
    ) -> *const libc::c_char {
        return def;
    }
    pub unsafe fn Get_String_4(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut def: *const libc::c_char,
        mut buffer: *mut libc::c_char,
        mut size: i32,
    ) {
    }
    pub unsafe fn Get_Bool(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut def: bool,
    ) -> bool {
        return def;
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
    pub unsafe fn Retrieve(mut name: *const libc::c_char) -> *const ::libc::c_void {
        return std::ptr::null();
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicBufferClass {
    width_: i32,
    height_: i32,
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut width: i32, mut height: i32) {
        (&raw mut (*this).width_).write(width);
        (&raw mut (*this).height_).write(height);
    }
    pub unsafe fn Clear_3(this: *mut Self, mut color: u8) {}
    pub unsafe fn Clear_4(this: *mut Self) {}
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut u8 {
        return std::ptr::null_mut();
    }
    pub unsafe fn Get_Size(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*this).width_;
    }
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*this).height_;
    }
    pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return this;
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).width_).write(0);
        (&raw mut (*this).height_).write(0);
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {}
impl GraphicViewPortClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut buffer: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
    ) {
    }
    pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Clear_4(this: *mut Self) {}
    pub unsafe fn Clear_5(this: *mut Self, mut color: u8) {}
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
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
)]
pub struct PaletteClass {
    data_: [u8; 768],
}
impl PaletteClass {
    pub unsafe fn Get_Data(this: *mut Self) -> *mut u8 {
        return (*this).data_.as_mut_ptr();
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe { PaletteClass { data_: [0_u8; 768] } }
    }
}
pub type GadgetClass_GadgetEnum = u32;
pub const GadgetClass_GadgetEnum_LEFTPRESS: GadgetClass_GadgetEnum = 1;
pub const GadgetClass_GadgetEnum_LEFTRELEASE: GadgetClass_GadgetEnum = 4;
pub const GadgetClass_GadgetEnum_RIGHTPRESS: GadgetClass_GadgetEnum = 16;
pub const GadgetClass_GadgetEnum_RIGHTRELEASE: GadgetClass_GadgetEnum = 64;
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
impl GadgetClass {
    pub unsafe fn Clicked_On(
        this: *mut Self,
        mut key: KeyNumType,
        mut event: i32,
        mut x: i32,
        mut y: i32,
    ) -> bool {
        return false;
    }
    pub unsafe fn Selection_At_Mouse(this: *mut Self, mut event: i32, mut key: KeyNumType) -> bool {
        return false;
    }
    pub unsafe fn Command_Object(this: *mut Self, mut event: i32, mut key: KeyNumType) -> bool {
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
pub struct DisplayClass {}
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
pub struct SidebarClass {}
impl SidebarClass {
    pub unsafe fn Activate(this: *mut Self, mut active: i32) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SidebarGlyphxClass_BuildType {
    pub BuildableID: i32,
    pub BuildableType: i32,
    pub BuildableViaCapture: bool,
    pub Factory: i32,
}
impl DefaultConstructibleUnsafe for SidebarGlyphxClass_BuildType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).BuildableID).write(0);
        (&raw mut (*this).BuildableType).write(0);
        (&raw mut (*this).BuildableViaCapture).write(false);
        (&raw mut (*this).Factory).write(0);
    }
}
impl Default for SidebarGlyphxClass_BuildType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SidebarGlyphxClass_BuildType =
                    <SidebarGlyphxClass_BuildType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SidebarGlyphxClass_ColumnStruct {
    pub BuildableCount: i32,
    pub Buildables: [SidebarGlyphxClass_BuildType; 75],
}
impl DefaultConstructibleUnsafe for SidebarGlyphxClass_ColumnStruct {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).BuildableCount).write(0);
        (&raw mut (*this).Buildables).write(std::array::from_fn::<_, 75, _>(|_| {
            let mut __v: SidebarGlyphxClass_BuildType = <SidebarGlyphxClass_BuildType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for SidebarGlyphxClass_ColumnStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SidebarGlyphxClass_ColumnStruct =
                    <SidebarGlyphxClass_ColumnStruct>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct SidebarGlyphxClass {
    pub Column: [SidebarGlyphxClass_ColumnStruct; 2],
}
impl SidebarGlyphxClass {
    pub unsafe fn Init_Clear(this: *mut Self, mut house: *mut HouseClass) {}
}
impl DefaultConstructibleUnsafe for SidebarGlyphxClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Column).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: SidebarGlyphxClass_ColumnStruct =
                <SidebarGlyphxClass_ColumnStruct>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
pub type SuperClass_SuperEnum = u32;
pub const SuperClass_SuperEnum_ANIMATION_STAGES: SuperClass_SuperEnum = 54;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SuperClass {
    pub IsExecuted: bool,
    pub Frame: i32,
}
impl SuperClass {
    pub unsafe fn Anim_Stage(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Is_Ready(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Get_Recharge_Time(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Forced_Charge(this: *mut Self, mut player: bool) {}
}
impl DefaultConstructibleUnsafe for SuperClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0);
    }
}
impl Default for SuperClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SuperClass = <SuperClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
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
pub struct ObjectTypeClass {
    pub IniName: [libc::c_char; 32],
    pub Name: [libc::c_char; 64],
    pub Level: i32,
    pub IsNominal: bool,
    pub IsSelectable: bool,
    pub MaxStrength: i32,
    pub ImageData: *const ::libc::c_void,
}
impl ObjectTypeClass {
    pub unsafe fn Full_Name(this: *const Self) -> *const libc::c_char {
        return (*this).Name.as_ptr();
    }
    pub unsafe fn Graphic_Name(this: *const Self) -> *const libc::c_char {
        return (*this).Name.as_ptr();
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).ImageData;
    }
    pub unsafe fn Get_Ownable(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Dimensions(this: *const Self, x: *mut i32, y: *mut i32) {
        (*x) = 0;
        (*y) = 0;
    }
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Level).write(0);
        (&raw mut (*this).IsNominal).write(false);
        (&raw mut (*this).IsSelectable).write(false);
        (&raw mut (*this).MaxStrength).write(0);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (*this).IniName[(0) as usize] = (0 as libc::c_char);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
    }
}
impl DestructibleUnsafe for ObjectTypeClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TechnoTypeClass {
    pub PrimaryWeapon: *mut WeaponTypeClass,
    pub SecondaryWeapon: *mut WeaponTypeClass,
    pub MaxSpeed: i32,
    pub Speed: MPHType,
    pub Cost: i32,
    pub Power: i32,
    pub Drain: i32,
    pub IsFake: bool,
    pub IsGapper: bool,
    pub IsBase: bool,
    pub IsInvisible: bool,
    pub IsWall: bool,
    pub Adjacent: i32,
    pub ToBuild: RTTIType,
}
impl TechnoTypeClass {
    pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Occupy_List_3(this: *const Self) -> *const i16 {
        return std::ptr::null();
    }
    pub unsafe fn Occupy_List_4(this: *const Self, mut a: bool) -> *const i16 {
        return std::ptr::null();
    }
    pub unsafe fn Time_To_Build(this: *const Self, mut house: HousesType) -> i32 {
        return 0;
    }
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).PrimaryWeapon).write(std::ptr::null_mut());
        (&raw mut (*this).SecondaryWeapon).write(std::ptr::null_mut());
        (&raw mut (*this).MaxSpeed).write(0);
        (&raw mut (*this).Speed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).Cost).write(0);
        (&raw mut (*this).Power).write(0);
        (&raw mut (*this).Drain).write(0);
        (&raw mut (*this).IsFake).write(false);
        (&raw mut (*this).IsGapper).write(false);
        (&raw mut (*this).IsBase).write(false);
        (&raw mut (*this).IsInvisible).write(false);
        (&raw mut (*this).IsWall).write(false);
        (&raw mut (*this).Adjacent).write(0);
        (&raw mut (*this).ToBuild).write(RTTIType_RTTI_NONE);
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct FootTypeClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct InfantryTypeClass {
    pub IsDog: bool,
    pub IsBomber: bool,
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *mut InfantryTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut instance_22));
    }
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> InfantryType {
        return InfantryType_INFANTRY_NONE;
    }
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsDog).write(false);
        (&raw mut (*this).IsBomber).write(false);
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut instance_22: std::cell::LazyCell<InfantryTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct UnitTypeClass {
    pub Type: UnitType,
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *mut UnitTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut instance_23));
    }
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> UnitType {
        return UnitType_UNIT_NONE;
    }
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
    }
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut instance_23: std::cell::LazyCell<UnitTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct BuildingTypeClass {
    pub Type: StructType,
}
impl BuildingTypeClass {
    pub unsafe fn Is_Factory(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn As_Reference(mut type_: StructType) -> *mut BuildingTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut instance_24));
    }
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> StructType {
        return StructType_STRUCT_NONE;
    }
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut instance_24: std::cell::LazyCell<BuildingTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct AircraftTypeClass {
    pub IsFixedWing: bool,
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *mut AircraftTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut instance_25));
    }
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> AircraftType {
        return AircraftType_AIRCRAFT_NONE;
    }
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsFixedWing).write(false);
    }
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut instance_25: std::cell::LazyCell<AircraftTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct VesselTypeClass {}
impl VesselTypeClass {
    pub unsafe fn As_Reference(mut type_: VesselType) -> *mut VesselTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut instance_26));
    }
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> VesselType {
        return VesselType_VESSEL_NONE;
    }
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
static mut instance_26: std::cell::LazyCell<VesselTypeClass> =
    std::cell::LazyCell::new(|| unsafe { <VesselTypeClass>::default() });
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct OverlayTypeClass {
    pub IsTheater: bool,
    pub IsWall: bool,
    pub IsTiberium: bool,
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *mut OverlayTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut instance_27));
    }
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> OverlayType {
        return OverlayType_OVERLAY_NONE;
    }
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsTheater).write(false);
        (&raw mut (*this).IsWall).write(false);
        (&raw mut (*this).IsTiberium).write(false);
    }
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut instance_27: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct SmudgeTypeClass {
    pub IsBib: bool,
}
impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut type_: SmudgeType) -> *mut SmudgeTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut instance_28));
    }
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> SmudgeType {
        return SmudgeType_SMUDGE_NONE;
    }
}
impl DefaultConstructibleUnsafe for SmudgeTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsBib).write(false);
    }
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut instance_28: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct AnimTypeClass {
    pub VirtualName: [libc::c_char; 32],
}
impl AnimTypeClass {
    pub unsafe fn As_Reference(mut type_: AnimType) -> *mut AnimTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut instance_29));
    }
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> AnimType {
        return AnimType_ANIM_NONE;
    }
}
impl DefaultConstructibleUnsafe for AnimTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).VirtualName).write([(0 as libc::c_char); 32]);
        (*this).VirtualName[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for AnimTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut instance_29: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct BulletTypeClass {
    pub IsAntiGround: bool,
    pub IsAntiAircraft: bool,
    pub IsSubSurface: bool,
}
impl DefaultConstructibleUnsafe for BulletTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsAntiGround).write(false);
        (&raw mut (*this).IsAntiAircraft).write(false);
        (&raw mut (*this).IsSubSurface).write(false);
    }
}
impl Default for BulletTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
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
pub struct WeaponTypeClass {
    pub Bullet: *mut BulletTypeClass,
}
impl DefaultConstructibleUnsafe for WeaponTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Bullet).write(std::ptr::null_mut());
    }
}
impl Default for WeaponTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WeaponTypeClass = <WeaponTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCPtr_HouseClass_ {
    ptr_: *mut HouseClass,
}
impl CCPtr_HouseClass_ {}
impl DefaultConstructibleUnsafe for CCPtr_HouseClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ptr_).write(std::ptr::null_mut());
    }
}
impl Default for CCPtr_HouseClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_HouseClass_ = <CCPtr_HouseClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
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
pub struct ObjectClass {
    pub House: CCPtr_HouseClass_,
    pub IsInLimbo: bool,
    pub IsDown: bool,
    pub IsRecentlyCreated: bool,
    pub IsTethered: bool,
    pub IsSelectedMask: u32,
    pub Next: *mut ObjectClass,
    pub Strength: i32,
    pub Group: u8,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub IsActive: bool,
    pub Height: i32,
}
impl ObjectClass {
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return HousesType_HOUSE_NONE;
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Render_Coord(this: *const Self) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Is_Selected_By_Player(this: *const Self, mut house: *mut HouseClass) -> bool {
        return false;
    }
    pub unsafe fn Select(this: *mut Self) {}
    pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        return false;
    }
    pub unsafe fn Assign_Mission(this: *mut Self, mut mission: MissionType) {}
    pub unsafe fn Assign_Target(this: *mut Self, mut target: i32) {}
    pub unsafe fn Assign_Destination(this: *mut Self, mut target: i32) {}
    pub unsafe fn Commence(this: *mut Self) {}
    pub unsafe fn Take_Damage_15(
        this: *mut Self,
        mut damage: i32,
        mut distance: i32,
        mut warhead: i32,
    ) -> i32 {
        return 0;
    }
    pub unsafe fn Take_Damage_16(
        this: *mut Self,
        mut damage: i32,
        mut distance: i32,
        mut warhead: i32,
        mut extra: i32,
        mut flag: bool,
    ) -> i32 {
        return 0;
    }
    pub unsafe fn Apply_Temporary_Jamming_Shroud(
        this: *mut Self,
        mut house: *mut HouseClass,
    ) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Unapply_Temporary_Jamming_Shroud_18(
        this: *mut Self,
        mut house: *mut HouseClass,
    ) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Unapply_Temporary_Jamming_Shroud_19(
        this: *mut Self,
        mut house: *mut HouseClass,
        mut bits: u32,
    ) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Is_Foot(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Is_Building(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (0 as i32);
    }
    pub unsafe fn What_Action(this: *const Self, mut cell: i16) -> ActionType {
        return ActionType_ACTION_NONE;
    }
    pub unsafe fn Draw_It(this: *mut Self, mut x: i32, mut y: i32, mut window: i32) {}
    pub unsafe fn Sort_Y(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_Visible_Flags(this: *const Self) -> u32 {
        return 0_u32;
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).House);
        (&raw mut (*this).IsInLimbo).write(false);
        (&raw mut (*this).IsDown).write(false);
        (&raw mut (*this).IsRecentlyCreated).write(false);
        (&raw mut (*this).IsTethered).write(false);
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Group).write(0_u8);
        (&raw mut (*this).XFormOffset).write(0);
        (&raw mut (*this).YFormOffset).write(0);
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).Height).write(0);
    }
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TechnoClass {
    pub IronCurtainCountDown: i32,
    pub IsALoaner: bool,
    pub IsDumping: bool,
    pub Cloak: u8,
}
impl TechnoClass {
    pub unsafe fn Techno_Type_Class(this: *const Self) -> *mut TechnoTypeClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Get_Flashing_Flags(this: *const Self) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Spied_By(this: *const Self) -> u32 {
        return 0_u32;
    }
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Contact_With_Whom(this: *const Self) -> *mut TechnoClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Unlimbo_11(this: *mut Self, mut cell: i16, mut placement: bool) -> bool {
        return false;
    }
    pub unsafe fn Unlimbo_12(this: *mut Self, mut coord: u32) -> bool {
        return false;
    }
    pub unsafe fn Unlimbo_13(this: *mut Self, mut coord: u32, mut dir: DirType) -> bool {
        return false;
    }
    pub unsafe fn Is_Door_Closed(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn In_Range(this: *const Self, mut target: i32, mut extra: i32) -> bool {
        return false;
    }
    pub unsafe fn Enter_Idle_Mode(this: *mut Self) {}
    pub unsafe fn Who_Can_Build_Me(
        this: *mut Self,
        mut a: bool,
        mut b: bool,
    ) -> *mut BuildingClass {
        return std::ptr::null_mut();
    }
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IronCurtainCountDown).write(0);
        (&raw mut (*this).IsALoaner).write(false);
        (&raw mut (*this).IsDumping).write(false);
        (&raw mut (*this).Cloak).write(0_u8);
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
static mut instance_30: std::cell::LazyCell<TechnoTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct FootClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct InfantryClass {
    pub Class: *mut InfantryTypeClass,
}
impl InfantryClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: InfantryType, mut house: HousesType) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = <InfantryClass>::zero_init();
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
pub struct UnitClass {
    pub Class: *mut UnitTypeClass,
}
impl UnitClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: UnitType, mut house: HousesType) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = <UnitClass>::zero_init();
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
pub struct BuildingClass {
    pub Class: *mut BuildingTypeClass,
    pub Factory: *mut FactoryClass,
    pub BState: BStateType,
    pub IsRepairing: bool,
    pub IsLeader: bool,
}
impl BuildingClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        type_: *const BuildingTypeClass,
        mut house: HousesType,
    ) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).Factory).write(std::ptr::null_mut());
        (&raw mut (*this).BState).write(BStateType_BSTATE_NONE);
        (&raw mut (*this).IsRepairing).write(false);
        (&raw mut (*this).IsLeader).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: StructType, mut house: HousesType) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).Factory).write(std::ptr::null_mut());
        (&raw mut (*this).BState).write(BStateType_BSTATE_NONE);
        (&raw mut (*this).IsRepairing).write(false);
        (&raw mut (*this).IsLeader).write(false);
    }
    pub unsafe fn operator_eq(this: *const Self, mut type_: StructType) -> bool {
        return false;
    }
    pub unsafe fn Repair(this: *mut Self, mut amount: i32) {}
    pub unsafe fn Sell_Back(this: *mut Self, mut amount: i32) {}
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).Factory).write(std::ptr::null_mut());
        (&raw mut (*this).BState).write(BStateType_BSTATE_NONE);
        (&raw mut (*this).IsRepairing).write(false);
        (&raw mut (*this).IsLeader).write(false);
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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct AircraftClass {
    pub Class: *mut AircraftTypeClass,
}
impl AircraftClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: AircraftType, mut house: HousesType) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = <AircraftClass>::zero_init();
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
pub struct VesselClass {
    pub Class: *mut VesselTypeClass,
}
impl VesselClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: VesselType, mut house: HousesType) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for VesselClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for VesselClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselClass = <VesselClass>::zero_init();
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
pub struct AnimClass {
    pub OwnerHouse: HousesType,
}
impl AnimClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: AnimType) -> bool {
        return false;
    }
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = <AnimClass>::zero_init();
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct BulletClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct OverlayClass {}
impl OverlayClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: OverlayType, mut cell: i16) {}
}
impl DefaultConstructibleUnsafe for OverlayClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = <OverlayClass>::zero_init();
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct SmudgeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct TerrainClass {}
pub type FactoryClass_StepEnum = u32;
pub const FactoryClass_StepEnum_STEP_COUNT: FactoryClass_StepEnum = 54;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FactoryClass {
    pub IsActive: bool,
}
impl FactoryClass {
    pub unsafe fn Has_Completed(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Is_Building(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Completion(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_Object(this: *const Self) -> *mut TechnoClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Get_Special_Item(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_House(this: *mut Self) -> *mut HouseClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Force_Complete(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for FactoryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsActive).write(false);
    }
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = <FactoryClass>::zero_init();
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
pub struct DestroyedStatsClass {}
impl DestroyedStatsClass {
    pub unsafe fn Get_Unit_Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_Unit_Total(this: *const Self, mut index: i32) -> i32 {
        return 0;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass_VisibleCreditsStruct {
    pub Current: i32,
    pub Credits: i32,
}
impl DefaultConstructibleUnsafe for HouseClass_VisibleCreditsStruct {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Current).write(0);
        (&raw mut (*this).Credits).write(0);
    }
}
impl Default for HouseClass_VisibleCreditsStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass_VisibleCreditsStruct =
                    <HouseClass_VisibleCreditsStruct>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass_ControlStruct {
    pub TechLevel: i32,
    pub InitialCredits: i32,
}
impl DefaultConstructibleUnsafe for HouseClass_ControlStruct {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TechLevel).write(0);
        (&raw mut (*this).InitialCredits).write(0);
    }
}
impl Default for HouseClass_ControlStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass_ControlStruct = <HouseClass_ControlStruct>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub ActLike: HousesType,
    pub IsHuman: bool,
    pub WasHuman: bool,
    pub IsDefeated: bool,
    pub IsPlayerControl: bool,
    pub IsBaseBuilding: bool,
    pub IsStarted: bool,
    pub IsActive: bool,
    pub IQ: i32,
    pub Difficulty: DiffType,
    pub IniName: [libc::c_char; 12],
    pub InitialName: [libc::c_char; 12],
    pub StartLocationOverride: i32,
    pub Credits: i32,
    pub HarvestedCredits: i32,
    pub StolenBuildingsCredits: i32,
    pub VisibleCredits: HouseClass_VisibleCreditsStruct,
    pub Tiberium: i32,
    pub Capacity: i32,
    pub Power: i32,
    pub Drain: i32,
    pub Radar: bool,
    pub BScan: i32,
    pub CostBias: f32,
    pub Control: HouseClass_ControlStruct,
    pub ScreenShakeTime: i32,
    pub IsQueuedMovementToggle: bool,
    pub DebugUnlockBuildables: bool,
    pub UnitsKilled: [u32; 20],
    pub BuildingsKilled: [u32; 20],
    pub UnitsLost: u32,
    pub BuildingsLost: u32,
    pub CurUnits: u32,
    pub CurBuildings: u32,
    pub CurInfantry: u32,
    pub CurVessels: u32,
    pub CurAircraft: u32,
    pub PointTotal: i32,
    pub RemapColor: PlayerColorType,
    pub IsRecalcNeeded: bool,
    pub DestroyedBuildings: *mut DestroyedStatsClass,
    pub DestroyedInfantry: *mut DestroyedStatsClass,
    pub DestroyedUnits: *mut DestroyedStatsClass,
    pub DestroyedAircraft: *mut DestroyedStatsClass,
    pub InfantryFactory: i32,
    pub UnitFactory: i32,
    pub AircraftFactory: i32,
    pub BuildingFactory: i32,
    pub VesselFactory: i32,
    pub SuperWeapon: [SuperClass; 8],
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Available_Money(this: *const Self) -> i32 {
        return (*this).Credits;
    }
    pub unsafe fn Is_Ally_4(this: *const Self, mut house: *const HouseClass) -> bool {
        return false;
    }
    pub unsafe fn Is_Ally_5(this: *const Self, mut house: HousesType) -> bool {
        return false;
    }
    pub unsafe fn Make_Ally_6(this: *mut Self, mut house: *mut HouseClass) {}
    pub unsafe fn Make_Ally_7(this: *mut Self, mut house: HousesType) {}
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return true;
    }
    pub unsafe fn Get_Allies(this: *const Self) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Get_Ally_Flags(this: *const Self) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Fetch_Factory(this: *const Self, mut type_: RTTIType) -> *mut FactoryClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Place_Object(this: *mut Self, mut type_: RTTIType, mut cell: i16) -> bool {
        return false;
    }
    pub unsafe fn Manual_Place(
        this: *mut Self,
        mut builder: *mut BuildingClass,
        mut object: *mut BuildingClass,
    ) -> bool {
        return false;
    }
    pub unsafe fn Flag_To_Die(this: *mut Self) {}
    pub unsafe fn Init_Data(
        this: *mut Self,
        mut color: PlayerColorType,
        mut house: HousesType,
        mut credits: i32,
    ) {
    }
    pub unsafe fn Assign_Handicap(this: *mut Self, mut difficulty: DiffType) {}
    pub unsafe fn Sell_Wall(this: *mut Self, mut cell: i16) {}
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).ActLike).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).WasHuman).write(false);
        (&raw mut (*this).IsDefeated).write(false);
        (&raw mut (*this).IsPlayerControl).write(false);
        (&raw mut (*this).IsBaseBuilding).write(false);
        (&raw mut (*this).IsStarted).write(false);
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).IQ).write(0);
        (&raw mut (*this).Difficulty).write(DiffType_DIFF_NORMAL);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 12]);
        (&raw mut (*this).InitialName).write([(0 as libc::c_char); 12]);
        (&raw mut (*this).StartLocationOverride).write(0);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).HarvestedCredits).write(0);
        (&raw mut (*this).StolenBuildingsCredits).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).VisibleCredits);
        (&raw mut (*this).Tiberium).write(0);
        (&raw mut (*this).Capacity).write(0);
        (&raw mut (*this).Power).write(0);
        (&raw mut (*this).Drain).write(0);
        (&raw mut (*this).Radar).write(false);
        (&raw mut (*this).BScan).write(0);
        (&raw mut (*this).CostBias).write(0_f32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Control);
        (&raw mut (*this).ScreenShakeTime).write(0);
        (&raw mut (*this).IsQueuedMovementToggle).write(false);
        (&raw mut (*this).DebugUnlockBuildables).write(false);
        (&raw mut (*this).UnitsKilled).write([0_u32; 20]);
        (&raw mut (*this).BuildingsKilled).write([0_u32; 20]);
        (&raw mut (*this).UnitsLost).write(0_u32);
        (&raw mut (*this).BuildingsLost).write(0_u32);
        (&raw mut (*this).CurUnits).write(0_u32);
        (&raw mut (*this).CurBuildings).write(0_u32);
        (&raw mut (*this).CurInfantry).write(0_u32);
        (&raw mut (*this).CurVessels).write(0_u32);
        (&raw mut (*this).CurAircraft).write(0_u32);
        (&raw mut (*this).PointTotal).write(0);
        (&raw mut (*this).RemapColor).write(PlayerColorType_PCOLOR_NONE);
        (&raw mut (*this).IsRecalcNeeded).write(false);
        (&raw mut (*this).DestroyedBuildings).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedInfantry).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedUnits).write(std::ptr::null_mut());
        (&raw mut (*this).DestroyedAircraft).write(std::ptr::null_mut());
        (&raw mut (*this).InfantryFactory).write(-1_i32);
        (&raw mut (*this).UnitFactory).write(-1_i32);
        (&raw mut (*this).AircraftFactory).write(-1_i32);
        (&raw mut (*this).BuildingFactory).write(-1_i32);
        (&raw mut (*this).VesselFactory).write(-1_i32);
        (&raw mut (*this).SuperWeapon).write(std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: SuperClass = <SuperClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (*this).IniName[(0) as usize] = (0 as libc::c_char);
        (*this).InitialName[(0) as usize] = (0 as libc::c_char);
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct TemplateTypeClass {}
impl TemplateTypeClass {
    pub unsafe fn Land_Type(this: *const Self) -> i32 {
        return 0;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub TType: TemplateType,
    pub Overlay: OverlayType,
    pub Smudge: SmudgeType,
    pub OverlayData: u8,
    pub SmudgeData: u8,
    pub Owner: HousesType,
    pub IsMapped: bool,
    pub IsFlagged: bool,
    pub IsVisibleFlag: bool,
}
impl CellClass {
    pub unsafe fn Cell_Occupier(this: *const Self) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Cell_Object(this: *const Self) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Cell_Find_Object(this: *const Self, mut type_: RTTIType) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Get_Template_Info_5(this: *const Self) -> *mut TemplateTypeClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut instance_31))
            as *mut TemplateTypeClass);
    }
    pub unsafe fn Get_Template_Info_6(
        this: *const Self,
        mut name: *mut libc::c_char,
        icon: *mut i32,
        image: *mut *mut ::libc::c_void,
    ) -> bool {
        (*icon) = 0;
        (*image) = std::ptr::null_mut();
        return false;
    }
    pub unsafe fn Is_Clear_To_Build(this: *const Self, mut speed: MPHType) -> bool {
        return false;
    }
    pub unsafe fn Is_Visible(this: *const Self, mut house: *mut HouseClass) -> bool {
        return false;
    }
    pub unsafe fn Is_Mapped(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (*this).IsMapped;
    }
    pub unsafe fn Is_Jamming(this: *const Self, mut house: *mut HouseClass) -> bool {
        return false;
    }
    pub unsafe fn Reduce_Tiberium(this: *mut Self, mut amount: i32) {}
    pub unsafe fn Reduce_Wall(this: *mut Self, mut amount: i32) {}
    pub unsafe fn Adjacent_Cell(this: *const Self, mut direction: FacingType) -> *mut CellClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Cell_Number(this: *const Self) -> i16 {
        return 0_i16;
    }
    pub unsafe fn Recalc_Attributes(this: *mut Self) {}
    pub unsafe fn Redraw_Objects(this: *mut Self) {}
    pub unsafe fn Can_Tiberium_Germinate(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Draw_It(this: *mut Self, mut x: i32, mut y: i32, mut window: i32) {}
    pub unsafe fn Land_Type(this: *const Self) -> LandType {
        return LandType_LAND_TIBERIUM;
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TType).write(TemplateType_TEMPLATE_NONE);
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).Smudge).write(SmudgeType_SMUDGE_NONE);
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).SmudgeData).write(0_u8);
        (&raw mut (*this).Owner).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IsMapped).write(false);
        (&raw mut (*this).IsFlagged).write(false);
        (&raw mut (*this).IsVisibleFlag).write(false);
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
static mut instance_31: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe { <TemplateTypeClass>::default() });
pub type EventClass_EventEnum = u32;
pub const EventClass_EventEnum_ABANDON: EventClass_EventEnum = 0;
pub const EventClass_EventEnum_PRODUCE: EventClass_EventEnum = 1;
pub const EventClass_EventEnum_SUSPEND: EventClass_EventEnum = 2;
pub const EventClass_EventEnum_SPECIAL_PLACE: EventClass_EventEnum = 3;
pub const EventClass_EventEnum_SCATTER: EventClass_EventEnum = 4;
pub const EventClass_EventEnum_IDLE: EventClass_EventEnum = 5;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct EventClass {
    pub IsExecuted: bool,
    pub Frame: u32,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0_u32);
        (*this).IsExecuted = false;
        (*this).Frame = 0_u32;
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: i32, mut id: i32, mut cell: i32) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0_u32);
        (*this).IsExecuted = false;
        (*this).Frame = 0_u32;
    }
    pub unsafe fn construct_3(this: *mut Self, mut target: TargetClass, mut mission: MissionType) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0_u32);
        (*this).IsExecuted = false;
        (*this).Frame = 0_u32;
    }
    pub unsafe fn construct_4(this: *mut Self, mut type_: i32, mut target: TargetClass) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0_u32);
        (*this).IsExecuted = false;
        (*this).Frame = 0_u32;
    }
    pub unsafe fn construct_5(
        this: *mut Self,
        mut anim: i32,
        mut house: HousesType,
        mut coord: u32,
        mut allies: u32,
    ) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0_u32);
        (*this).IsExecuted = false;
        (*this).Frame = 0_u32;
    }
    pub unsafe fn Execute(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for EventClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsExecuted).write(false);
        (&raw mut (*this).Frame).write(0_u32);
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = <EventClass>::zero_init();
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
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union CarryoverClass_TypeUnion {
    pub Building: StructType,
    pub Unit: UnitType,
    pub Infantry: InfantryType,
    pub Vessel: VesselType,
    pub Aircraft: AircraftType,
}
impl Default for CarryoverClass_TypeUnion {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*mut BuildingClass , construct_1, value)]
#[cpp_from(*mut UnitClass , construct_2, value)]
#[cpp_from(*mut InfantryClass , construct_3, value)]
#[cpp_from(*mut VesselClass , construct_4, value)]
pub struct CarryoverClass {
    pub RTTI: RTTIType,
    pub Type: CarryoverClass_TypeUnion,
    pub Cell: i16,
    pub House: HousesType,
    pub Strength: i32,
    pub Next: *mut CarryoverClass,
}
impl CarryoverClass {
    pub unsafe fn construct_1(this: *mut Self, mut building: *mut BuildingClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).Type).write(<CarryoverClass_TypeUnion>::default());
        (&raw mut (*this).Cell).write(0_i16);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut unit: *mut UnitClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).Type).write(<CarryoverClass_TypeUnion>::default());
        (&raw mut (*this).Cell).write(0_i16);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_3(this: *mut Self, mut infantry: *mut InfantryClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).Type).write(<CarryoverClass_TypeUnion>::default());
        (&raw mut (*this).Cell).write(0_i16);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_4(this: *mut Self, mut vessel: *mut VesselClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).Type).write(<CarryoverClass_TypeUnion>::default());
        (&raw mut (*this).Cell).write(0_i16);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
    }
    pub unsafe fn Get_Next(this: *mut Self) -> *mut CarryoverClass {
        return (*this).Next;
    }
    pub unsafe fn Add_Tail(this: *mut Self, object: *mut CarryoverClass) {}
}
impl DefaultConstructibleUnsafe for CarryoverClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).Type).write(<CarryoverClass_TypeUnion>::default());
        (&raw mut (*this).Cell).write(0_i16);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
    }
}
impl Default for CarryoverClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CarryoverClass = <CarryoverClass>::zero_init();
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
pub struct ChronalVortexClass {}
impl ChronalVortexClass {
    pub unsafe fn Get_Position(this: *const Self) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Is_Active(this: *const Self) -> bool {
        return false;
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
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GameOptionsClass {
    pub Bases: i32,
    pub Credits: i32,
    pub Tiberium: i32,
    pub Goodies: i32,
    pub Ghosts: i32,
    pub UnitCount: i32,
    pub ScenarioIndex: i32,
}
impl DefaultConstructibleUnsafe for GameOptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Bases).write(0);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).Tiberium).write(0);
        (&raw mut (*this).Goodies).write(0);
        (&raw mut (*this).Ghosts).write(0);
        (&raw mut (*this).UnitCount).write(0);
        (&raw mut (*this).ScenarioIndex).write(0);
    }
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = <GameOptionsClass>::zero_init();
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
pub struct PlayerClass_PlayerStruct {
    pub ID: HousesType,
    pub Color: PlayerColorType,
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PlayerClass {
    pub Name: [libc::c_char; 12],
    pub Player: PlayerClass_PlayerStruct,
}
impl DefaultConstructibleUnsafe for PlayerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 12]);
        (&raw mut (*this).Player).write(<PlayerClass_PlayerStruct>::default());
        (*this).Name[(0) as usize] = (0 as libc::c_char);
        (*this).Player.ID = HousesType_HOUSE_NONE;
        (*this).Player.Color = PlayerColorType_PCOLOR_NONE;
        (*this).Player.House = HousesType_HOUSE_NONE;
    }
}
impl Default for PlayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerClass = <PlayerClass>::zero_init();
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
pub struct MultiMission {}
impl MultiMission {
    pub unsafe fn construct(
        this: *mut Self,
        mut fullname: *const libc::c_char,
        mut name: *mut libc::c_char,
        mut digest: *mut libc::c_char,
        mut official: bool,
        mut extra: bool,
    ) {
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
pub struct SessionMessagesClass {}
impl SessionMessagesClass {
    pub unsafe fn Manage(this: *mut Self) -> bool {
        return false;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: GameEnum,
    pub Players: DynamicVectorClass_NodeNameTag_ptr_,
    pub Scenarios: DynamicVectorClass_MultiMission_ptr_,
    pub Messages: SessionMessagesClass,
    pub Options: GameOptionsClass,
    pub NumPlayers: i32,
    pub Record: bool,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameEnum_GAME_NORMAL);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Players);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Scenarios);
        (&raw mut (*this).Messages).write(<SessionMessagesClass>::default());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Options);
        (&raw mut (*this).NumPlayers).write(0);
        (&raw mut (*this).Record).write(false);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Waypoint: [i32; 100],
    pub Difficulty: DiffType,
    pub Scenario: i32,
    pub ScenarioName: [libc::c_char; 512],
    pub RandomNumber: i32,
    pub MissionTimer: TimerClassStub,
    pub CarryOverTimer: TimerClassStub,
    pub IsSkipScore: bool,
    pub CarryOverMoney: i32,
    pub WinMovie: VQType,
    pub LoseMovie: VQType,
    pub WinMovie2: VQType,
    pub WinMovie3: VQType,
    pub WinMovie4: VQType,
    pub IsEndOfGame: bool,
    pub Theater: CnCTheaterType,
    pub IsToCarryOver: bool,
    pub Views: [i16; 16384],
}
impl ScenarioClass {
    pub unsafe fn Set_Scenario_Name(
        this: *mut Self,
        mut scenario: i32,
        mut player: ScenarioPlayerEnum,
        mut dir: ScenarioDirEnum,
        mut variation: ScenarioVarEnum,
    ) {
    }
    pub unsafe fn Set_Global_To(this: *mut Self, mut name: i32, mut value: bool) {}
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Waypoint).write([0_i32; 100]);
        (&raw mut (*this).Difficulty).write(DiffType_DIFF_NORMAL);
        (&raw mut (*this).Scenario).write(0);
        (&raw mut (*this).ScenarioName).write([(0 as libc::c_char); 512]);
        (&raw mut (*this).RandomNumber).write(0);
        (&raw mut (*this).MissionTimer).write(<TimerClassStub>::default());
        (&raw mut (*this).CarryOverTimer).write(<TimerClassStub>::default());
        (&raw mut (*this).IsSkipScore).write(false);
        (&raw mut (*this).CarryOverMoney).write(0);
        (&raw mut (*this).WinMovie).write(VQType_VQ_NONE);
        (&raw mut (*this).LoseMovie).write(VQType_VQ_NONE);
        (&raw mut (*this).WinMovie2).write(VQType_VQ_NONE);
        (&raw mut (*this).WinMovie3).write(VQType_VQ_NONE);
        (&raw mut (*this).WinMovie4).write(VQType_VQ_NONE);
        (&raw mut (*this).IsEndOfGame).write(false);
        (&raw mut (*this).Theater).write(CnCTheaterType_CNC_THEATER_NONE);
        (&raw mut (*this).IsToCarryOver).write(false);
        (&raw mut (*this).Views).write([0_i16; 16384]);
        (*this).ScenarioName[(0) as usize] = (0 as libc::c_char);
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
pub type RulesClass_eHealthBarDisplayMode = u32;
pub const RulesClass_eHealthBarDisplayMode_HB_HIDDEN: RulesClass_eHealthBarDisplayMode = 0;
pub const RulesClass_eHealthBarDisplayMode_HB_SHOW: RulesClass_eHealthBarDisplayMode = 1;
pub type RulesClass_eResourceBarDisplayMode = u32;
pub const RulesClass_eResourceBarDisplayMode_RB_HIDDEN: RulesClass_eResourceBarDisplayMode = 0;
pub const RulesClass_eResourceBarDisplayMode_RB_SHOW: RulesClass_eResourceBarDisplayMode = 1;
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
pub struct RulesClass_DiffStruct {
    pub FirepowerBias: f32,
    pub GroundspeedBias: f32,
    pub AirspeedBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    pub CostBias: f32,
    pub BuildSpeedBias: f32,
    pub RepairDelay: f32,
    pub BuildDelay: f32,
    pub IsBuildSlowdown: bool,
    pub IsWallDestroyer: bool,
    pub IsContentScan: bool,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RulesClass {
    pub Diff: [RulesClass_DiffStruct; 3],
    pub MaxIQ: i32,
    pub MaxPlayers: i32,
    pub GPSTechLevel: i32,
    pub ParaInfantryTechLevel: i32,
    pub SpyPlaneTechLevel: i32,
    pub ParaBombTechLevel: i32,
    pub ChronoTechLevel: i32,
    pub IsSmartDefense: bool,
    pub HealthBarDisplayMode: RulesClass_eHealthBarDisplayMode,
    pub ResourceBarDisplayMode: RulesClass_eResourceBarDisplayMode,
}
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Diff).write([<RulesClass_DiffStruct>::default(); 3]);
        (&raw mut (*this).MaxIQ).write(0);
        (&raw mut (*this).MaxPlayers).write(0);
        (&raw mut (*this).GPSTechLevel).write(0);
        (&raw mut (*this).ParaInfantryTechLevel).write(0);
        (&raw mut (*this).SpyPlaneTechLevel).write(0);
        (&raw mut (*this).ParaBombTechLevel).write(0);
        (&raw mut (*this).ChronoTechLevel).write(0);
        (&raw mut (*this).IsSmartDefense).write(false);
        (&raw mut (*this).HealthBarDisplayMode).write(RulesClass_eHealthBarDisplayMode_HB_HIDDEN);
        (&raw mut (*this).ResourceBarDisplayMode)
            .write(RulesClass_eResourceBarDisplayMode_RB_HIDDEN);
    }
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = <RulesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialClass {
    pub IsJuvenile: bool,
    pub IsShadowGrow: bool,
    pub IsCaptureTheFlag: bool,
    pub IsTGrowth: bool,
    pub IsTSpread: bool,
    pub IsMCVDeploy: bool,
    pub UseMCVDeploy: bool,
    pub IsEarlyWin: bool,
    pub ModernBalance: bool,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsJuvenile).write(false);
        (&raw mut (*this).IsShadowGrow).write(false);
        (&raw mut (*this).IsCaptureTheFlag).write(false);
        (&raw mut (*this).IsTGrowth).write(false);
        (&raw mut (*this).IsTSpread).write(false);
        (&raw mut (*this).IsMCVDeploy).write(false);
        (&raw mut (*this).UseMCVDeploy).write(false);
        (&raw mut (*this).IsEarlyWin).write(false);
        (&raw mut (*this).ModernBalance).write(false);
    }
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = <SpecialClass>::zero_init();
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
pub struct LogicClass {}
impl LogicClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Clear_Recently_Created_Bits(this: *mut Self) {}
    pub unsafe fn AI(this: *mut Self) {}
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
pub struct MouseClass_LayerStruct {}
impl MouseClass_LayerStruct {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Sort(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MouseClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TacticalCoord: u32,
    pub ShadowShapes: *const ::libc::c_void,
    pub ShadowTrans: [u8; 256],
    pub PendingHouse: HousesType,
    pub PendingObject: *mut ObjectClass,
    pub PendingObjectPtr: *mut TechnoTypeClass,
    pub ZoneOffset: i32,
    pub ZoneCell: i32,
    pub IsTargettingMode: bool,
    pub Layer: [MouseClass_LayerStruct; 4],
}
impl MouseClass {
    pub unsafe fn Pixel_To_Coord(this: *const Self, mut x: i32, mut y: i32) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Coord_To_Pixel_3(this: *const Self, mut coord: u32) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Coord_To_Pixel_4(
        this: *const Self,
        mut coord: u32,
        x: *mut i32,
        y: *mut i32,
    ) -> bool {
        (*x) = 0;
        (*y) = 0;
        return false;
    }
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: u32) {}
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {}
    pub unsafe fn Render(this: *mut Self) {}
    pub unsafe fn Input(this: *mut Self, mut input: KeyNumType, mut x: i32, mut y: i32) {}
    pub unsafe fn Set_Cursor_Pos_9(this: *mut Self, mut cell: i16) {}
    pub unsafe fn Set_Cursor_Pos_10(this: *mut Self, mut x: i32, mut y: i32) {}
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: i32) {}
    pub unsafe fn Select_These_12(this: *mut Self, mut coord: u32) {}
    pub unsafe fn Select_These_13(this: *mut Self, mut a: u32, mut b: u32, mut additive: bool) {}
    pub unsafe fn In_Radar_14(this: *const Self, mut cell: i16) -> bool {
        return false;
    }
    pub unsafe fn In_Radar_15(this: *const Self, mut x: i32, mut y: i32) -> bool {
        return false;
    }
    pub unsafe fn Center_Map_16(this: *mut Self) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Center_Map_17(this: *mut Self, mut coord: u32) {}
    pub unsafe fn Cell_Shadow_18(this: *const Self, mut cell: i16) -> u8 {
        return 0_u8;
    }
    pub unsafe fn Cell_Shadow_19(
        this: *const Self,
        mut cell: i16,
        mut house: *mut HouseClass,
    ) -> u8 {
        return 0_u8;
    }
    pub unsafe fn Get_Jammed_20(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Get_Jammed_21(this: *const Self, mut house: *mut HouseClass) -> bool {
        return false;
    }
    pub unsafe fn Compute_Start_Pos_22(this: *mut Self) {}
    pub unsafe fn Compute_Start_Pos_23(this: *mut Self, x: *mut i32, y: *mut i32) {
        (*x) = 0;
        (*y) = 0;
    }
    pub unsafe fn Compute_Start_Pos_24(this: *mut Self, x: *mut i64, y: *mut i64) {
        let mut cx: i32 = 0;
        let mut cy: i32 = 0;
        (unsafe { MouseClass::Compute_Start_Pos_23(this, &mut cx, &mut cy) });
        (*x) = (cx as i64);
        (*y) = (cy as i64);
    }
    pub unsafe fn Next_Object(this: *mut Self, mut object: *mut ObjectClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Prev_Object(this: *mut Self, mut object: *mut ObjectClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Destroy_Bridge_At(this: *mut Self, mut cell: i16) {}
    pub unsafe fn Help_Text(this: *mut Self, mut text: i32) {}
    pub unsafe fn Redraw_Tab(this: *mut Self) {}
    pub unsafe fn operator_index_30(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut instance_32));
    }
    pub unsafe fn operator_index_31(this: *const Self, mut cell: i16) -> *const CellClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut instance_33));
    }
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(0);
        (&raw mut (*this).MapCellHeight).write(0);
        (&raw mut (*this).TacticalCoord).write(0_u32);
        (&raw mut (*this).ShadowShapes).write(std::ptr::null());
        (&raw mut (*this).ShadowTrans).write([0_u8; 256]);
        (&raw mut (*this).PendingHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).PendingObject).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).ZoneOffset).write(0);
        (&raw mut (*this).ZoneCell).write(0);
        (&raw mut (*this).IsTargettingMode).write(false);
        (&raw mut (*this).Layer).write([<MouseClass_LayerStruct>::default(); 4]);
        (*this).ShadowTrans[(0) as usize] = 0_u8;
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
static mut instance_32: std::cell::LazyCell<CellClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: CellClass = <CellClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
static mut instance_33: std::cell::LazyCell<CellClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: CellClass = <CellClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut PlayerPtr_34: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Map_35: std::cell::LazyCell<MouseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MouseClass = <MouseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Session_36: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SessionClass = <SessionClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Scen_37: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Rule_38: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RulesClass = <RulesClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Keyboard_39: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Special_40: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SpecialClass = <SpecialClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Logic_41: std::cell::LazyCell<LogicClass> =
    std::cell::LazyCell::new(|| unsafe { <LogicClass>::default() });
pub static mut Theme_42: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
pub static mut Options_43: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GameOptionsClass = <GameOptionsClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Aircraft_44: std::cell::LazyCell<TFixedIHeapClass_AircraftClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_AircraftClass_>::default() });
pub static mut Anims_45: std::cell::LazyCell<TFixedIHeapClass_AnimClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_AnimClass_>::default() });
pub static mut Buildings_46: std::cell::LazyCell<TFixedIHeapClass_BuildingClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_BuildingClass_>::default() });
pub static mut Bullets_47: std::cell::LazyCell<TFixedIHeapClass_BulletClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_BulletClass_>::default() });
pub static mut Factories_48: std::cell::LazyCell<TFixedIHeapClass_FactoryClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_FactoryClass_>::default() });
pub static mut Houses_49: std::cell::LazyCell<TFixedIHeapClass_HouseClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_HouseClass_>::default() });
pub static mut Infantry_50: std::cell::LazyCell<TFixedIHeapClass_InfantryClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_InfantryClass_>::default() });
pub static mut Overlays_51: std::cell::LazyCell<TFixedIHeapClass_OverlayClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_OverlayClass_>::default() });
pub static mut Smudges_52: std::cell::LazyCell<TFixedIHeapClass_SmudgeClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_SmudgeClass_>::default() });
pub static mut Terrains_53: std::cell::LazyCell<TFixedIHeapClass_TerrainClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_TerrainClass_>::default() });
pub static mut Units_54: std::cell::LazyCell<TFixedIHeapClass_UnitClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_UnitClass_>::default() });
pub static mut Vessels_55: std::cell::LazyCell<TFixedIHeapClass_VesselClass_> =
    std::cell::LazyCell::new(|| unsafe { <TFixedIHeapClass_VesselClass_>::default() });
pub static mut OutList_56: std::cell::LazyCell<QueueClass_EventClass__256_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: QueueClass_EventClass__256_ = <QueueClass_EventClass__256_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut DoList_57: std::cell::LazyCell<QueueClass_EventClass__16384_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: QueueClass_EventClass__16384_ =
                <QueueClass_EventClass__16384_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CurrentObject_58: std::cell::LazyCell<
    DynamicVectorArrayClass_ObjectClass_ptr__20__0_,
> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: DynamicVectorArrayClass_ObjectClass_ptr__20__0_ =
            <DynamicVectorArrayClass_ObjectClass_ptr__20__0_>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Carryover_59: std::cell::LazyCell<*mut CarryoverClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ChronalVortex_60: std::cell::LazyCell<ChronalVortexClass> =
    std::cell::LazyCell::new(|| unsafe { <ChronalVortexClass>::default() });
pub static mut GamePalette_61: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe { <PaletteClass>::default() });
pub static mut CurrentPaletteStub_62: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe { <PaletteClass>::default() });
pub static mut VisiblePage_63: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HiddenPage_64: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_65: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_66: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut IsTheaterShape_67: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlayerWins_68: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlayerLoses_69: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlayerRestarts_70: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut AllowVoice_71: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut OverrideNewUnitsEnabled_72: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut NewUnitsEnabled_73: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut TimeQuake_74: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut IsTanyaDead_75: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SaveTanya_76: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut bAftermathMultiplayer_77: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut GameActive_78: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Map_79: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Unshroud_80: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Force_Crash_92: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Frame_81: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Seed_82: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Whom_83: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_NONE });
pub static mut BuildLevel_84: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ScenarioInit_85: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut _ShapeBuffer_86: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut _ShapeBufferSize_87: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WindowList_88: std::cell::LazyCell<[[i32; 8]; 9]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 8]; 9] });
pub static mut VQName_89: std::cell::LazyCell<[*const libc::c_char; 124]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
        ]
    });
pub static mut TeamFormData_90: std::cell::LazyCell<[TeamFormDataStruct; 20]> =
    std::cell::LazyCell::new(|| unsafe { [<TeamFormDataStruct>::default(); 20] });
pub static mut CurrentPalette_91: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut _build_tech_93: std::cell::LazyCell<[i32; 11]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 11] });
pub static mut FormationEvent_94: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut dllinterface_rand_state_95: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1_u32 });
pub unsafe fn srand_96(mut seed: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut dllinterface_rand_state_95)) = seed;
}
pub unsafe fn rand_97() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut dllinterface_rand_state_95)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut dllinterface_rand_state_95))
            .wrapping_mul((1103515245_u32 as u32)))
        .wrapping_add((12345_u32 as u32));
    return ((((*std::cell::LazyCell::force_mut(&mut *&raw mut dllinterface_rand_state_95)) >> (16))
        & (32767_u32)) as i32);
}
pub static mut TacButton_20: std::cell::LazyCell<GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { <GadgetClass>::default() });
pub static mut IgnoreViewConstraints_21: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ProgEndCalled_98: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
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
pub struct SoundEffectNameStruct {
    pub Name: *const libc::c_char,
    pub Priority: i32,
    pub Where: ContextType,
}
pub static mut SoundEffectName_99: std::cell::LazyCell<[SoundEffectNameStruct; 141]> =
    std::cell::LazyCell::new(|| unsafe { [<SoundEffectNameStruct>::default(); 141] });
pub static mut Speech_100: std::cell::LazyCell<[*const libc::c_char; 116]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null(); 116] });
pub unsafe fn DLL_Startup_101(mut command_line: *const libc::c_char) -> i32 {
    return 0;
}
pub unsafe fn Reallocate_Big_Shape_Buffer_102() {}
pub unsafe fn Write_PCX_File_103(
    mut name: *mut libc::c_char,
    pic: *mut GraphicViewPortClass,
    mut palette: *mut u8,
) -> i32 {
    return 0;
}
pub unsafe fn Color_Cycle_104() {}
pub unsafe fn SafeArrayCreate_105(
    mut vt: u16,
    mut dims: u32,
    mut bounds: *mut tagSAFEARRAYBOUND,
) -> *mut tagSAFEARRAY {
    let mut psa: *mut tagSAFEARRAY =
        ((libcc2rs::malloc_unsafe(::std::mem::size_of::<tagSAFEARRAY>())) as *mut tagSAFEARRAY);
    if !(psa).is_null() {
        (*psa).vt = vt;
        (*psa).dims = dims;
        (*psa).cElements = 0_u32;
        (*psa).data = std::ptr::null_mut();
    }
    return psa;
}
pub unsafe fn SafeArrayAccessData_106(
    mut psa: *mut tagSAFEARRAY,
    mut ppvData: *mut *mut ::libc::c_void,
) -> i32 {
    if (!(!(psa).is_null())) || (!(!(ppvData).is_null())) {
        return -1_i32;
    }
    (*ppvData) = (*psa).data;
    return 0;
}
pub unsafe fn SafeArrayUnaccessData_107(mut psa: *mut tagSAFEARRAY) -> i32 {
    return 0;
}
pub unsafe fn Coord_Add_108(mut a: u32, mut b: u32) -> u32 {
    return (((((a) & (4294901760_u32)).wrapping_add(((b) & (4294901760_u32))))
        | ((((a) & (65535_u32)).wrapping_add(((b) & (65535_u32)))) & (65535_u32)))
        as u32);
}
pub unsafe fn XY_Coord_109(mut x: i32, mut y: i32) -> u32 {
    return ((((x as u32) << (16)) | ((y as u32) & (65535_u32))) as u32);
}
pub unsafe fn XY_Cell_110(mut x: i32, mut y: i32) -> i16 {
    return (((((x) & (255)) << (8)) | ((y) & (255))) as i16);
}
pub unsafe fn Coord_Cell_111(mut coord: u32) -> i16 {
    return (((((coord) >> (16)) & (65280_u32)) | (((coord) >> (8)) & (255_u32))) as i16);
}
pub unsafe fn Cell_X_112(mut cell: i16) -> i32 {
    return (((cell as i32) >> (8)) & (255));
}
pub unsafe fn Cell_Y_113(mut cell: i16) -> i32 {
    return ((cell as i32) & (255));
}
pub unsafe fn Coord_X_114(mut coord: u32) -> i32 {
    return (((coord) >> (16)) as i32);
}
pub unsafe fn Coord_Y_115(mut coord: u32) -> i32 {
    return (((coord) & (65535_u32)) as i32);
}
pub unsafe fn XYP_Coord_116(mut x: i32, mut y: i32, mut z: i32) -> u32 {
    return (unsafe { XY_Coord_109(x, y) });
}
pub unsafe fn XYP_Coord_117(mut x: i32, mut y: i32) -> u32 {
    return (unsafe { XY_Coord_109(x, y) });
}
pub unsafe fn Cell_Coord_118(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_112(cell) });
        let _y: i32 = (unsafe { Cell_Y_113(cell) });
        XY_Coord_109(_x, _y)
    });
}
pub unsafe fn Pixel_To_Lepton_119(mut pixel: i32) -> i32 {
    return ((pixel) * ((256) / (24)));
}
pub unsafe fn Lepton_To_Pixel_120(mut lepton: i32) -> i32 {
    return ((lepton) / ((256) / (24)));
}
pub unsafe fn stricmp_121(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return -1_i32;
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = if ((((*a) as i32) >= (('A' as libc::c_char) as i32))
            && (((*a) as i32) <= (('Z' as libc::c_char) as i32)))
        {
            (((*a) as i32) + (32))
        } else {
            (((*a) as u8) as i32)
        };
        let mut cb: i32 = if ((((*b) as i32) >= (('A' as libc::c_char) as i32))
            && (((*b) as i32) <= (('Z' as libc::c_char) as i32)))
        {
            (((*b) as i32) + (32))
        } else {
            (((*b) as u8) as i32)
        };
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.prefix_inc();
        b.prefix_inc();
    }
    return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
}
pub unsafe fn IRandom_122(mut min_value: i32, mut max_value: i32) -> i32 {
    return min_value;
}
pub unsafe fn fixed_123(mut numerator: u32, mut denominator: u32) -> i32 {
    if ((denominator) == (0_u32)) {
        return 0;
    }
    return ((((numerator as u64) << (16)).wrapping_div((denominator as u64))) as i32);
}
pub unsafe fn Text_String_124(mut id: i32) -> *const libc::c_char {
    return c"".as_ptr();
}
pub unsafe fn Start_Scenario_125(mut name: *const libc::c_char) -> bool {
    return false;
}
pub unsafe fn Unselect_All_126() {}
pub unsafe fn Handle_Team_127(mut group: i32, mut mode: i32) {}
pub unsafe fn Save_Game_128(mut name: *const libc::c_char, mut type_: *const libc::c_char) -> bool {
    return false;
}
pub unsafe fn Load_Game_129(mut name: *const libc::c_char) -> bool {
    return false;
}
pub unsafe fn Set_Scenario_Difficulty_130(mut difficulty: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).Difficulty =
        ((difficulty) as DiffType);
}
pub unsafe fn Is_Aftermath_Installed_131() -> bool {
    return false;
}
pub unsafe fn Get_Build_Frame_Width_132(mut shape: *const ::libc::c_void) -> i32 {
    return 0;
}
pub unsafe fn Get_Build_Frame_Height_133(mut shape: *const ::libc::c_void) -> i32 {
    return 0;
}
pub unsafe fn Get_Last_Frame_Length_134() -> i32 {
    return 0;
}
pub unsafe fn Build_Frame_135(
    mut shape: *const ::libc::c_void,
    mut frame: i32,
    mut buffer: *mut ::libc::c_void,
) -> *mut ::libc::c_void {
    return buffer;
}
pub unsafe fn Buffer_Frame_To_Page_136(
    mut x: i32,
    mut y: i32,
    mut width: i32,
    mut height: i32,
    mut shape: *mut ::libc::c_void,
    viewport: *mut GraphicViewPortClass,
    mut flags: i32,
    mut ghost: *const ::libc::c_void,
) {
}
pub unsafe fn Set_Logic_Page_137(mut page: *mut GraphicViewPortClass) {}
pub unsafe fn Force_CD_Available_138(mut value: i32) {}
pub unsafe fn itoa_139(
    mut value: i32,
    mut buffer: *mut libc::c_char,
    mut radix: i32,
) -> *mut libc::c_char {
    if !(!(buffer).is_null()) {
        return buffer;
    }
    let mut tmp: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    let mut i: i32 = 0;
    let mut v: u32 = if (((value) < (0)) && ((radix) == (10))) {
        (-value as u32)
    } else {
        (value as u32)
    };
    let mut __do_while = true;
    'loop_: while __do_while || ((v != 0) && ((i) < (31))) {
        __do_while = false;
        let mut digit: u32 = (v).wrapping_rem((radix as u32));
        tmp[(i.postfix_inc()) as usize] = ((if ((digit) < (10_u32)) {
            (('0' as libc::c_char) as u32).wrapping_add(digit)
        } else {
            ((('a' as libc::c_char) as u32).wrapping_add(digit)).wrapping_sub(10_u32)
        }) as libc::c_char);
        v = (v).wrapping_div((radix as u32));
    }
    let mut j: i32 = 0;
    if ((value) < (0)) && ((radix) == (10)) {
        (*buffer.offset((j.postfix_inc()) as isize)) = ('-' as libc::c_char);
    }
    'loop_: while ((i) > (0)) {
        (*buffer.offset((j.postfix_inc()) as isize)) = tmp[(*i.prefix_dec()) as usize];
    }
    (*buffer.offset((j) as isize)) = (0 as libc::c_char);
    return buffer;
}
pub unsafe fn _makepath_140(
    mut path: *mut libc::c_char,
    mut drive: *const libc::c_char,
    mut dir: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) -> *mut libc::c_char {
    if !(!(path).is_null()) {
        return path;
    }
    (*path.offset((0) as isize)) = (0 as libc::c_char);
    if !(drive).is_null() {
        (unsafe { strcat_141(path, drive) });
    }
    if !(dir).is_null() {
        (unsafe { strcat_141(path, dir) });
    }
    if !(name).is_null() {
        (unsafe { strcat_141(path, name) });
    }
    if !(ext).is_null() {
        (unsafe { strcat_141(path, ext) });
    }
    return path;
}
pub unsafe fn timeGetTime_142() -> u32 {
    return 0_u32;
}
pub unsafe fn Fetch_Techno_Type_143(mut type_: RTTIType, mut id: i32) -> *const TechnoTypeClass {
    return std::ptr::null();
}
pub unsafe fn Fetch_Techno_Type_144(mut type_: i32, mut id: i32) -> *const TechnoTypeClass {
    return std::ptr::null();
}
pub unsafe fn Set_Palette_145(mut palette: *mut u8) {}
pub unsafe fn Queue_AI_146() {}
pub unsafe fn Sound_Effect_147(mut sound: i32) {}
pub unsafe fn Target_Legal_148(mut target: i32) -> bool {
    return false;
}
pub unsafe fn Best_Object_Action_149(
    selected: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut object: *const ObjectClass,
) -> ActionType {
    return ActionType_ACTION_NONE;
}
pub unsafe fn Build_Target_150(mut type_: RTTIType, mut id: i32) -> i32 {
    return (0 as i32);
}
pub unsafe fn As_Building_151(mut target: i32) -> *mut BuildingClass {
    return std::ptr::null_mut();
}
pub unsafe fn Random_Pick_152(mut first: OverlayType, mut last: OverlayType) -> OverlayType {
    return first;
}
pub unsafe fn Adjacent_Cell_153(mut cell: i16, mut direction: FacingType) -> i16 {
    return cell;
}
pub unsafe fn As_Target_154(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn Sidebar_Glyphx_AI_155(mut house: *mut HouseClass, mut input: KeyNumType) {}
pub unsafe fn Sidebar_Glyphx_Recalc_156(mut house: *mut HouseClass) {}
pub unsafe fn Sidebar_Glyphx_Save_157(
    pipe: *mut Pipe,
    mut sidebar: *mut SidebarGlyphxClass,
) -> bool {
    return false;
}
pub unsafe fn Sidebar_Glyphx_Load_158(
    file: *mut Straw,
    mut sidebar: *mut SidebarGlyphxClass,
) -> bool {
    return false;
}
pub unsafe fn Sidebar_Glyphx_Code_Pointers_159(mut sidebar: *mut SidebarGlyphxClass) {}
pub unsafe fn Sidebar_Glyphx_Decode_Pointers_160(mut sidebar: *mut SidebarGlyphxClass) {}
pub unsafe fn floor_161(
    mut tp : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000___
{
    return (unsafe { time_point_cast_162(&tp) });
}
pub unsafe fn min_163(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { a } else { (b as i32) };
}
pub unsafe fn min_164(mut a: u64, mut b: i32) -> u64 {
    return if ((a) < (b as u64)) { a } else { (b as u64) };
}
pub unsafe fn min_165(mut a: u8, mut b: u8) -> u8 {
    return if ((a as i32) < (b as i32)) {
        a
    } else {
        (b as u8)
    };
}
pub unsafe fn max_166(mut a: i32, mut b: i32) -> i32 {
    return if ((a) > (b)) { a } else { (b as i32) };
}
pub unsafe fn MIN_167(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { a } else { (b as i32) };
}
impl DynamicVectorClass_NodeNameTag_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).count_;
    }
    pub unsafe fn Add(this: *mut Self, mut value: *mut NodeNameTag) -> bool {
        return true;
    }
    pub unsafe fn Delete(this: *mut Self, mut value: *mut NodeNameTag) -> bool {
        return true;
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut *mut NodeNameTag {
        return &mut (*this).storage_;
    }
}
impl DynamicVectorClass_MultiMission_ptr_ {
    pub unsafe fn Add(this: *mut Self, mut value: *mut MultiMission) -> bool {
        return true;
    }
}
impl DynamicVectorClass_ObjectClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).count_;
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
        return &mut (*this).storage_;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_char_ptr_ {
    count_: i32,
    storage_: *mut libc::c_char,
}
impl DynamicVectorClass_char_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).count_;
    }
    pub unsafe fn Add(this: *mut Self, mut value: *mut libc::c_char) -> bool {
        return true;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).count_ = 0;
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut *mut libc::c_char {
        return &mut (*this).storage_;
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_char_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).count_).write(0);
        (&raw mut (*this).storage_).write(std::ptr::null_mut());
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
impl TFixedIHeapClass_AircraftClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Avail(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut AircraftClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn ID(this: *mut Self, mut object: *mut AircraftClass) -> i32 {
        return 0;
    }
}
impl TFixedIHeapClass_AnimClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut AnimClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn ID(this: *mut Self, mut object: *mut AnimClass) -> i32 {
        return 0;
    }
}
impl TFixedIHeapClass_BuildingClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Avail(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn ID(this: *mut Self, mut object: *mut BuildingClass) -> i32 {
        return 0;
    }
}
impl TFixedIHeapClass_BulletClass_ {
    pub unsafe fn ID(this: *mut Self, mut object: *mut BulletClass) -> i32 {
        return 0;
    }
}
impl TFixedIHeapClass_FactoryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut FactoryClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut FactoryClass {
        return std::ptr::null_mut();
    }
}
impl TFixedIHeapClass_HouseClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut HouseClass {
        return std::ptr::null_mut();
    }
}
impl TFixedIHeapClass_InfantryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Avail(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut InfantryClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn ID(this: *mut Self, mut object: *mut InfantryClass) -> i32 {
        return 0;
    }
}
impl TFixedIHeapClass_SmudgeClass_ {
    pub unsafe fn ID(this: *mut Self, mut object: *mut SmudgeClass) -> i32 {
        return 0;
    }
}
impl TFixedIHeapClass_TerrainClass_ {
    pub unsafe fn ID(this: *mut Self, mut object: *mut TerrainClass) -> i32 {
        return 0;
    }
}
impl TFixedIHeapClass_UnitClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Avail(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut UnitClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn ID(this: *mut Self, mut object: *mut UnitClass) -> i32 {
        return 0;
    }
}
impl TFixedIHeapClass_VesselClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Avail(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut VesselClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn ID(this: *mut Self, mut object: *mut VesselClass) -> i32 {
        return 0;
    }
}
impl DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Raw(this: *mut Self, mut index: i32) -> *mut DynamicVectorClass_ObjectClass_ptr_ {
        return &mut (*this).raw__;
    }
    pub unsafe fn Set_Active_Context(this: *mut Self, mut house: HousesType) {}
    pub unsafe fn Clear_All(this: *mut Self) {}
}
impl QueueClass_EventClass__256_ {
    pub unsafe fn Add(this: *mut Self, value: *const EventClass) -> bool {
        return true;
    }
    pub unsafe fn First(this: *mut Self) -> *mut EventClass {
        return &mut (*this).storage_;
    }
    pub unsafe fn Next(this: *mut Self) {
        (*this).current_.prefix_inc();
    }
}
impl QueueClass_EventClass__16384_ {
    pub unsafe fn Add(this: *mut Self, value: *const EventClass) -> bool {
        return true;
    }
    pub unsafe fn First(this: *mut Self) -> *mut EventClass {
        return &mut (*this).storage_;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut EventClass {
        return &mut (*this).storage_;
    }
    pub unsafe fn Next(this: *mut Self) {
        (*this).current_.prefix_inc();
    }
}
impl CCPtr_HouseClass_ {
    pub unsafe fn operator_arrow(this: *const Self) -> *mut HouseClass {
        return (*this).ptr_;
    }
    pub unsafe fn to_pmutHouseClass(this: *const Self) -> *mut HouseClass {
        return (*this).ptr_;
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return !(((*this).ptr_).is_null());
    }
}
pub unsafe fn ARRAY_SIZE_168(array: *const [FacingType; 4]) -> u32 {
    return 4_u32;
}
pub type anon_169 = u32;
pub const anon_169_IN_NOVAR: anon_169 = 0;
pub const anon_169_IN_VAR: anon_169 = 1;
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
pub struct DLLExportClass {}
impl DLLExportClass {
    pub unsafe fn Set_Event_Callback(
        mut event_callback: Option<unsafe fn(*const EventCallbackStruct)>,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)) = event_callback;
    }
    pub unsafe fn Get_Shadow_Shapes() -> *const ::libc::c_void {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).ShadowShapes;
    }
    pub unsafe fn Get_Shadow_Trans() -> *const u8 {
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).ShadowTrans
            [(0) as usize] as *mut u8)
            .cast_const();
    }
    pub unsafe fn Get_Game_Over() -> bool {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut GameOver_178));
    }
}
static mut CurrentDrawCount_171: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
static mut TotalObjectCount_172: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
static mut SortOrder_173: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut ExportLayer_174: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut ObjectList_175: std::cell::LazyCell<*mut CNCObjectListStruct> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut MultiplayerSidebars_180: std::cell::LazyCell<[SidebarGlyphxClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: SidebarGlyphxClass = <SidebarGlyphxClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut GlyphxPlayerIDs_170: std::cell::LazyCell<[u64; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            4294967295_u64,
            0_u64,
            0_u64,
            0_u64,
            0_u64,
            0_u64,
            0_u64,
            0_u64,
        ]
    });
static mut CurrentLocalPlayerIndex_177: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
static mut MultiplayerStartPositions_181: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 8] });
static mut PlacementType_182: std::cell::LazyCell<[*mut BuildingTypeClass; 8]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 8] });
static mut PlacementDistance_183: std::cell::LazyCell<[[u8; 16384]; 8]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 16384]; 8] });
static mut SpecialKeyFlags_184: std::cell::LazyCell<[u8; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 8] });
static mut ModSearchPaths_185: std::cell::LazyCell<DynamicVectorClass_char_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_char_ptr_ = <DynamicVectorClass_char_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
static mut MessagesSent_179: std::cell::LazyCell<
    std_set_long_long__std_less_long_long___std_allocator_long_long__,
> = std::cell::LazyCell::new(|| unsafe {
    <std_set_long_long__std_less_long_long___std_allocator_long_long__>::default()
});
static mut GameOver_178: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub static mut DLLForceMouseX_186: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DLLForceMouseY_187: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
static mut EventCallback_176: std::cell::LazyCell<Option<unsafe fn(*const EventCallbackStruct)>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub static mut GlyphXClientSidebarWidthInLeptons_188: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MPlayerIsHuman_189: std::cell::LazyCell<[bool; 8]> =
    std::cell::LazyCell::new(|| unsafe { [false; 8] });
pub static mut MPlayerTeamIDs_190: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 8] });
pub static mut MPlayerStartLocations_191: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 8] });
pub static mut MPSuperWeaponDisable_192: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ShareAllyVisibility_193: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut UseGlyphXStartLocations_194: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut SpecialBackup_195: std::cell::LazyCell<*mut SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn GetRandSeed_196() -> i32 {
    let mut time_since_epoch : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ( unsafe { std_chrono_system_clock::now ( ) } ) ;
    let mut microseconds_since_epoch : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000___ = ( unsafe { floor_161 ( time_since_epoch , ) } ) ;
    return ((unsafe { (unsafe { microseconds_since_epoch.time_since_epoch() }).count() }) as i32)
        .abs();
}
pub unsafe fn Play_Movie_GlyphX_197(
    mut movie_name: *const libc::c_char,
    mut theme: ThemeType,
    mut immediate: bool,
) {
    if ((((*movie_name.offset((0) as isize)) as i32) == (('x' as libc::c_char) as i32))
        || (((*movie_name.offset((0) as isize)) as i32) == (('X' as libc::c_char) as i32)))
        && (((*movie_name.offset((1) as isize)) as i32) == (0))
    {
        return;
    }
    (unsafe { DLLExportClass::On_Play_Movie(movie_name, theme, immediate) });
}
pub unsafe fn Display_Briefing_Text_GlyphX_198() {
    (unsafe { DLLExportClass::On_Display_Briefing_Text() });
}
pub unsafe fn On_Sound_Effect_199(
    mut sound_index: i32,
    mut variation: i32,
    mut coord: u32,
    mut house: i32,
) {
    let mut voc: i32 = sound_index;
    if ((voc) == (VocType_VOC_NONE as i32)) {
        return;
    }
    let mut ext: *const libc::c_char = c"".as_ptr();
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectName_99))[(voc) as usize].Where
        as i32)
        == (anon_169_IN_VAR as i32))
    {
        if ((house) == (HousesType_HOUSE_NONE as i32)) {
            house =
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).ActLike as i32);
        }
        if ((((1) << (house))
            & ((((((((1) << (HousesType_HOUSE_ENGLAND as i32))
                | ((1) << (HousesType_HOUSE_SPAIN as i32)))
                | ((1) << (HousesType_HOUSE_GREECE as i32)))
                | ((1) << (HousesType_HOUSE_GERMANY as i32)))
                | ((1) << (HousesType_HOUSE_FRANCE as i32)))
                | ((1) << (HousesType_HOUSE_TURKEY as i32)))
                | ((1) << (HousesType_HOUSE_GOOD as i32))))
            != (0))
        {
            if ((variation) < (0)) {
                if (((if ((variation) < (0)) {
                    -(variation)
                } else {
                    (variation)
                }) % (2))
                    != 0)
                {
                    ext = c".V00".as_ptr();
                } else {
                    ext = c".V02".as_ptr();
                }
            } else {
                if (((variation) % (2)) != 0) {
                    ext = c".V01".as_ptr();
                } else {
                    ext = c".V03".as_ptr();
                }
            }
        } else {
            if ((variation) < (0)) {
                if (((if ((variation) < (0)) {
                    -(variation)
                } else {
                    (variation)
                }) % (2))
                    != 0)
                {
                    ext = c".R00".as_ptr();
                } else {
                    ext = c".R02".as_ptr();
                }
            } else {
                if (((variation) % (2)) != 0) {
                    ext = c".R01".as_ptr();
                } else {
                    ext = c".R03".as_ptr();
                }
            }
        }
    }
    (unsafe {
        DLLExportClass::On_Sound_Effect(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).cast_const(),
            sound_index,
            ext,
            variation,
            coord,
        )
    });
}
pub unsafe fn On_Speech_200(mut speech_index: i32, mut house: *mut HouseClass) {
    if (house).is_null() {
        (unsafe {
            DLLExportClass::On_Speech(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).cast_const(),
                speech_index,
            )
        });
    } else {
        (unsafe { DLLExportClass::On_Speech((house).cast_const(), speech_index) });
    }
}
pub unsafe fn On_Message_201(
    mut message: *const libc::c_char,
    mut timeout_seconds: f32,
    mut id: i64,
) {
    (unsafe {
        DLLExportClass::On_Message(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).cast_const(),
            message,
            timeout_seconds,
            EventCallbackMessageEnum_MESSAGE_TYPE_DIRECT,
            id,
        )
    });
}
pub unsafe fn On_Update_Map_Cell_202(
    mut cell_x: i32,
    mut cell_y: i32,
    mut template_type_name: *const libc::c_char,
) {
    (unsafe { DLLExportClass::On_Update_Map_Cell(cell_x, cell_y, template_type_name) });
}
pub unsafe fn On_Special_Weapon_Targetting_203(
    mut player_ptr: *const HouseClass,
    mut weapon_type: SpecialWeaponType,
) {
    (unsafe { DLLExportClass::On_Special_Weapon_Targetting(player_ptr, weapon_type) });
}
pub unsafe fn On_Ping_204(mut player_ptr: *const HouseClass, mut coord: u32) {
    (unsafe { DLLExportClass::On_Ping(player_ptr, coord) });
}
pub unsafe fn On_Defeated_Message_205(mut message: *const libc::c_char, mut timeout_seconds: f32) {
    (unsafe {
        DLLExportClass::On_Message(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).cast_const(),
            message,
            timeout_seconds,
            EventCallbackMessageEnum_MESSAGE_TYPE_PLAYER_DEFEATED,
            (-1_i32 as i64),
        )
    });
}
pub unsafe fn GlyphX_Debug_Print_206(mut debug_text: *const libc::c_char) {
    (unsafe { DLLExportClass::On_Debug_Output(debug_text) });
}
pub unsafe fn On_Achievement_Event_207(
    mut player_ptr: *const HouseClass,
    mut achievement_type: *const libc::c_char,
    mut achievement_reason: *const libc::c_char,
) {
    (unsafe { DLLExportClass::On_Achievement(player_ptr, achievement_type, achievement_reason) });
}
pub unsafe fn CNC_Version_208(mut version_in: u32) -> u32 {
    version_in;
    return 258_u32;
}
pub unsafe fn CNC_Init_209(
    mut command_line: *const libc::c_char,
    mut event_callback: Option<unsafe fn(*const EventCallbackStruct)>,
) {
    (unsafe { DLLExportClass::Set_Content_Directory(std::ptr::null()) });
    (unsafe { DLL_Startup_101(command_line) });
    (unsafe { DLLExportClass::Set_Event_Callback(event_callback) });
    (unsafe { DLLExportClass::Init() });
}
pub unsafe fn DLL_Shutdown_210() {
    (unsafe { DLLExportClass::Shutdown() });
}
pub unsafe fn CNC_Config_211(rules: *const CNCRulesDataStruct) {
    (unsafe { DLLExportClass::Config(rules) });
}
pub unsafe fn CNC_Add_Mod_Path_212(mut mod_path: *const libc::c_char) {
    (unsafe { DLLExportClass::Add_Mod_Path(mod_path) });
}
pub unsafe fn CNC_Get_Visible_Page_213(
    mut buffer_in: *mut u8,
    width: *mut u32,
    height: *mut u32,
) -> bool {
    if (!(unsafe { DLLExportClass::Legacy_Render_Enabled() })) || ((buffer_in).is_null()) {
        return false;
    }
    let mut gbuffer: *mut GraphicBufferClass = (unsafe {
        GraphicViewPortClass::Get_Graphic_Buffer(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_65)),
        )
    });
    if (gbuffer).is_null() {
        return false;
    }
    let mut view_port_width: i32 =
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth) * (24));
    let mut view_port_height: i32 =
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight) * (24));
    if ((view_port_width) == (0)) || ((view_port_height) == (0)) {
        return false;
    }
    let mut raw_buffer: *mut u8 = (unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*gbuffer)) });
    let mut raw_size: i64 =
        ((unsafe { GraphicBufferClass::Get_Size(&raw const (*(gbuffer).cast_const())) }) as i64);
    if (((raw_buffer).is_null())
        || ((unsafe { GraphicBufferClass::Get_Width(&raw const (*(gbuffer).cast_const())) })
            < (view_port_width)))
        || ((unsafe { GraphicBufferClass::Get_Height(&raw const (*(gbuffer).cast_const())) })
            < (view_port_height))
    {
        return false;
    }
    (*width) = (view_port_width as u32);
    (*height) = (view_port_height as u32);
    let mut pitch: i32 =
        (unsafe { GraphicBufferClass::Get_Width(&raw const (*(gbuffer).cast_const())) });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (view_port_height)) {
            'for_body: {
                {
                    let mut __tmp_0 = { (buffer_in as *mut ::libc::c_void) };
                    let mut __tmp_1 = { (raw_buffer as *const ::libc::c_void) };
                    let mut __tmp_2 = { (view_port_width as usize) };
                    if __tmp_2 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                    }
                    __tmp_0
                };
            }
            {
                {
                    i.prefix_inc();
                    buffer_in = (buffer_in).wrapping_add(view_port_width as usize)
                };
                raw_buffer = (raw_buffer).wrapping_add(pitch as usize)
            };
        }
    }
    return true;
}
pub unsafe fn CNC_Get_Palette_214(palette_in: *mut [[u8; 3]; 256]) -> bool {
    {
        let mut __tmp_3 = { ((*palette_in).as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_4 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_91))
                as *const ::libc::c_void)
        };
        if ::std::mem::size_of::<[[u8; 3]; 256]>() != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_4,
                __tmp_3,
                ::std::mem::size_of::<[[u8; 3]; 256]>(),
            )
        }
        __tmp_3
    };
    return true;
}
pub unsafe fn CNC_Set_Multiplayer_Data_215(
    mut scenario_index: i32,
    game_options: *mut CNCMultiplayerOptionsStruct,
    mut num_players: i32,
    mut player_list: *mut CNCPlayerInfoStruct,
    mut max_players: i32,
) -> bool {
    if ((num_players) <= (0)) {
        return false;
    }
    if ((num_players) > (unsafe { min_163(8, max_players) })) {
        return false;
    }
    (unsafe { DLLExportClass::Init() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
        .Options
        .Bases = (*game_options).MPlayerBases;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
        .Options
        .Credits = (*game_options).MPlayerCredits;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
        .Options
        .Tiberium = (*game_options).MPlayerTiberium;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
        .Options
        .Goodies = (*game_options).MPlayerGoodies;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
        .Options
        .Ghosts = (*game_options).MPlayerGhosts;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
        .Options
        .UnitCount = (*game_options).MPlayerUnitCount;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40)).IsShadowGrow =
        (*game_options).MPlayerShadowRegrow;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40)).IsCaptureTheFlag =
        (*game_options).CaptureTheFlag;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
        .Options
        .Tiberium
        != 0)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40)).IsTGrowth = true;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40)).IsTSpread = true;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40)).IsTGrowth = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40)).IsTSpread = false;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
        .Options
        .ScenarioIndex = scenario_index;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40)).IsMCVDeploy =
        (*game_options).IsMCVDeploy;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40)).UseMCVDeploy = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPSuperWeaponDisable_192)) =
        !((*game_options).EnableSuperweapons);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40)).IsEarlyWin =
        (*game_options).DestroyStructures;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40)).ModernBalance =
        (*game_options).ModernBalance;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideNewUnitsEnabled_72)) =
        (*game_options).MPlayerAftermathUnits;
    'loop_: while ((unsafe {
        DynamicVectorClass_NodeNameTag_ptr_::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
        )
    }) > (0))
    {
        {
            let __p = (*(unsafe {
                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
                    0,
                )
            }));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (unsafe {
            let _value: *mut NodeNameTag = (*(unsafe {
                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
                    0,
                )
            }));
            DynamicVectorClass_NodeNameTag_ptr_::Delete(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
                _value,
            )
        });
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (num_players)) {
            'for_body: {
                let player_info: *mut CNCPlayerInfoStruct =
                    &mut (*player_list.offset((i) as isize));
                let mut who: *mut NodeNameTag =
                    (Box::leak(Box::new(<NodeNameTag>::default())) as *mut NodeNameTag);
                (unsafe {
                    strncpy_216(
                        (*who).Name.as_mut_ptr(),
                        ((*player_info).Name.as_mut_ptr()).cast_const(),
                        12_usize,
                    )
                });
                (*who).Name[((12) - (1)) as usize] = (0 as libc::c_char);
                (*who).anon_16.Player.House = (((*player_info).House) as HousesType);
                (*who).anon_16.Player.Color = (((*player_info).ColorIndex) as PlayerColorType);
                (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Add(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                        who,
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphxPlayerIDs_170))
                    [(i) as usize] = (*player_info).GlyphxPlayerID;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerIsHuman_189))
                    [(i) as usize] = !((*player_info).IsAI);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTeamIDs_190))
                    [(i) as usize] = (*player_info).Team;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerStartLocations_191))
                    [(i) as usize] = (*player_info).StartLocationIndex;
                if (((i) > (0))
                    && (((*std::cell::LazyCell::force_mut(
                        &mut *&raw mut MPlayerStartLocations_191,
                    ))[(i) as usize])
                        == (0)))
                    && (((*std::cell::LazyCell::force_mut(
                        &mut *&raw mut MPlayerStartLocations_191,
                    ))[(0) as usize])
                        == (0))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerStartLocations_191))
                        [(i) as usize] = i;
                }
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).IsSmartDefense = true;
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialBackup_195)).is_null()) {
        {
            let mut __tmp_5 = {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialBackup_195))
                    as *mut ::libc::c_void)
            };
            if ::std::mem::size_of::<SpecialClass>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40))
                        as *mut SpecialClass) as *const ::libc::c_void),
                    __tmp_5,
                    ::std::mem::size_of::<SpecialClass>(),
                )
            }
            __tmp_5
        };
    }
    return true;
}
pub unsafe fn CNC_Clear_Object_Selection_217(mut player_id: u64) -> bool {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return false;
    }
    (unsafe { Unselect_All_126() });
    return true;
}
pub unsafe fn CNC_Select_Object_218(
    mut player_id: u64,
    mut object_type_id: i32,
    mut object_to_select_id: i32,
) -> bool {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return false;
    }
    'switch: {
        match { object_type_id } {
            __v if __v == (DllObjectTypeEnum_INFANTRY as i32) => {
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TFixedIHeapClass_InfantryClass_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_50,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut obj: *mut InfantryClass = (unsafe {
                                    TFixedIHeapClass_InfantryClass_::Ptr(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Infantry_50,
                                        )),
                                        index,
                                    )
                                });
                                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                                    && ((*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const (*obj).House)
                                    }))
                                    .IsPlayerControl))
                                    && ((unsafe {
                                        TFixedIHeapClass_InfantryClass_::ID(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Infantry_50,
                                            )),
                                            obj,
                                        )
                                    }) == (object_to_select_id))
                                {
                                    if !(unsafe {
                                        ObjectClass::Is_Selected_By_Player(
                                            &raw const (*obj),
                                            std::ptr::null_mut(),
                                        )
                                    }) {
                                        (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut AllowVoice_71,
                                        )) = false;
                                    }
                                    return true;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (DllObjectTypeEnum_UNIT as i32) => {
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TFixedIHeapClass_UnitClass_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_54,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut obj: *mut UnitClass = (unsafe {
                                    TFixedIHeapClass_UnitClass_::Ptr(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Units_54,
                                        )),
                                        index,
                                    )
                                });
                                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                                    && ((*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const (*obj).House)
                                    }))
                                    .IsPlayerControl))
                                    && ((unsafe {
                                        TFixedIHeapClass_UnitClass_::ID(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Units_54,
                                            )),
                                            obj,
                                        )
                                    }) == (object_to_select_id))
                                {
                                    if !(unsafe {
                                        ObjectClass::Is_Selected_By_Player(
                                            &raw const (*obj),
                                            std::ptr::null_mut(),
                                        )
                                    }) {
                                        (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut AllowVoice_71,
                                        )) = false;
                                    }
                                    return true;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (DllObjectTypeEnum_AIRCRAFT as i32) => {
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TFixedIHeapClass_AircraftClass_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_44,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut obj: *mut AircraftClass = (unsafe {
                                    TFixedIHeapClass_AircraftClass_::Ptr(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Aircraft_44,
                                        )),
                                        index,
                                    )
                                });
                                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                                    && ((*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const (*obj).House)
                                    }))
                                    .IsPlayerControl))
                                    && ((unsafe {
                                        TFixedIHeapClass_AircraftClass_::ID(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Aircraft_44,
                                            )),
                                            obj,
                                        )
                                    }) == (object_to_select_id))
                                {
                                    if !(unsafe {
                                        ObjectClass::Is_Selected_By_Player(
                                            &raw const (*obj),
                                            std::ptr::null_mut(),
                                        )
                                    }) {
                                        (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut AllowVoice_71,
                                        )) = false;
                                    }
                                    return true;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (DllObjectTypeEnum_BUILDING as i32) => {
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TFixedIHeapClass_BuildingClass_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_46,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut obj: *mut BuildingClass = (unsafe {
                                    TFixedIHeapClass_BuildingClass_::Ptr(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Buildings_46,
                                        )),
                                        index,
                                    )
                                });
                                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                                    && ((*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const (*obj).House)
                                    }))
                                    .IsPlayerControl))
                                    && ((unsafe {
                                        TFixedIHeapClass_BuildingClass_::ID(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Buildings_46,
                                            )),
                                            obj,
                                        )
                                    }) == (object_to_select_id))
                                {
                                    if !(unsafe {
                                        ObjectClass::Is_Selected_By_Player(
                                            &raw const (*obj),
                                            std::ptr::null_mut(),
                                        )
                                    }) {
                                        (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut AllowVoice_71,
                                        )) = false;
                                    }
                                    return true;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (DllObjectTypeEnum_VESSEL as i32) => {
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TFixedIHeapClass_VesselClass_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Vessels_55,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut obj: *mut VesselClass = (unsafe {
                                    TFixedIHeapClass_VesselClass_::Ptr(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Vessels_55,
                                        )),
                                        index,
                                    )
                                });
                                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                                    && ((*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const (*obj).House)
                                    }))
                                    .IsPlayerControl))
                                    && ((unsafe {
                                        TFixedIHeapClass_VesselClass_::ID(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Vessels_55,
                                            )),
                                            obj,
                                        )
                                    }) == (object_to_select_id))
                                {
                                    if !(unsafe {
                                        ObjectClass::Is_Selected_By_Player(
                                            &raw const (*obj),
                                            std::ptr::null_mut(),
                                        )
                                    }) {
                                        (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut AllowVoice_71,
                                        )) = false;
                                    }
                                    return true;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                break 'switch;
            }
            _ => {}
        }
    };
    return false;
}
pub unsafe fn GlyphX_Assign_Houses_219() {
    let mut assigned: [i32; 8] = [0_i32; 8];
    let mut preassigned: bool = false;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut random_start_location: i32 = 0_i32;
    let mut house: HousesType = (0 as libc::c_char);
    let mut house2: HousesType = (0 as libc::c_char);
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    let mut housep2: *mut HouseClass = std::ptr::null_mut();
    let mut lowest_color: i32 = 0_i32;
    let mut index: i32 = 0_i32;
    (unsafe { srand_96((unsafe { timeGetTime_142() })) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UseGlyphXStartLocations_194)) = false;
    let mut random_start_locations: [i32; 26] = [0_i32; 26];
    let mut num_start_locations: i32 = 0;
    let mut num_random_start_locations: i32 = 0;
    i = 0;
    'loop_: while ((i) < (26)) {
        'for_body: {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).Waypoint[(i) as usize])
                != (-1_i32))
            {
                preassigned = false;
                j = 0;
                'loop_: while (!(preassigned))
                    && ((j)
                        < (unsafe {
                            DynamicVectorClass_NodeNameTag_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_36,
                                ))
                                .Players,
                            )
                        }))
                {
                    'for_body: {
                        if (((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut MPlayerStartLocations_191,
                        ))[(j) as usize])
                            == (num_start_locations))
                        {
                            preassigned = true;
                            (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut UseGlyphXStartLocations_194,
                            )) = true;
                        }
                    }
                    j.postfix_inc();
                }
                if (!(preassigned)) && ((i) < (8)) {
                    random_start_locations[(num_random_start_locations) as usize] =
                        num_start_locations;
                    num_random_start_locations.postfix_inc();
                }
                num_start_locations.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    if ((num_random_start_locations) > (1)) {
        i = 0;
        'loop_: while ((i) < ((num_random_start_locations) - (1))) {
            'for_body: {
                j = ((i)
                    + ((unsafe { rand_97() })
                        / (((2147483647) / ((num_random_start_locations) - (i))) + (1))));
                let mut t: i32 = random_start_locations[(j) as usize];
                random_start_locations[(j) as usize] = random_start_locations[(i) as usize];
                random_start_locations[(i) as usize] = t;
            }
            i.postfix_inc();
        }
    }
    i = 0;
    'loop_: while ((i) < (8)) {
        'for_body: {
            assigned[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    random_start_location = 0;
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_NodeNameTag_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
            )
        }))
    {
        'for_body: {
            index = 0;
            lowest_color = 255;
            j = 0;
            'loop_: while ((j)
                < (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    if (assigned[(j) as usize] != 0) {
                        break 'for_body;
                    }
                    if (((*(*(unsafe {
                        DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                                .Players,
                            j,
                        )
                    })))
                    .anon_16
                    .Player
                    .Color as i32)
                        < (lowest_color))
                    {
                        lowest_color = ((*(*(unsafe {
                            DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_36,
                                ))
                                .Players,
                                j,
                            )
                        })))
                        .anon_16
                        .Player
                        .Color as i32);
                        index = j;
                    }
                }
                j.postfix_inc();
            }
            assigned[(index) as usize] = 1;
            house = (((i) + (HousesType_HOUSE_MULTI1 as i32)) as HousesType);
            housep = (unsafe { HouseClass::As_Pointer(house) });
            {
                let mut __tmp_6 = { ((*housep).IniName.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_6 as *mut u8;
                for offset in 0..12_usize {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_6
            };
            (unsafe {
                strncpy_216(
                    (*housep).IniName.as_mut_ptr(),
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                                .Players,
                            index,
                        )
                    })))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    (((12) - (1)) as usize),
                )
            });
            (*housep).IsHuman =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerIsHuman_189))
                    [(index) as usize];
            (*housep).IsPlayerControl = (*housep).IsHuman;
            if !((*housep).IsHuman) {
                (*housep).IsStarted = true;
                (unsafe {
                    strncpy_216(
                        (*housep).IniName.as_mut_ptr(),
                        (unsafe { Text_String_124(294) }),
                        12_usize,
                    )
                });
                (*housep).IQ = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).MaxIQ;
            } else {
                (*housep).IQ = 0;
            }
            (unsafe {
                let _color: PlayerColorType = ((*(*(unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                        index,
                    )
                })))
                .anon_16
                .Player
                .Color);
                let _house: HousesType = (*(*(unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                        index,
                    )
                })))
                .anon_16
                .Player
                .House;
                let _credits: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                    .Options
                    .Credits;
                HouseClass::Init_Data(&raw mut (*housep), _color, _house, _credits)
            });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerStartLocations_191))
                [(index) as usize])
                != (127))
            {
                (*housep).StartLocationOverride =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerStartLocations_191))
                        [(index) as usize];
            } else {
                if ((random_start_location) < (num_random_start_locations)) {
                    (*housep).StartLocationOverride =
                        random_start_locations[(random_start_location.postfix_inc()) as usize];
                } else {
                    (*housep).StartLocationOverride = -1_i32;
                }
            }
            if ((index) == (0)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) = housep;
            }
            (*housep).Control.TechLevel =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _build_tech_93))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_84)) as usize];
            (unsafe {
                HouseClass::Assign_Handicap(
                    &raw mut (*housep),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).Difficulty,
                )
            });
            (*(*(unsafe {
                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
                    index,
                )
            })))
            .anon_16
            .Player
            .ID = house;
        }
        i.postfix_inc();
    }
    i = (unsafe {
        DynamicVectorClass_NodeNameTag_ptr_::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
        )
    });
    'loop_: while ((i) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).MaxPlayers)) {
        'for_body: {
            house = (((i) + (HousesType_HOUSE_MULTI1 as i32)) as HousesType);
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !((housep).is_null()) {
                (*housep).IsDefeated = true;
            }
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_NodeNameTag_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
            )
        }))
    {
        'for_body: {
            house = (*(*(unsafe {
                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
                    i,
                )
            })))
            .anon_16
            .Player
            .ID;
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !(housep).is_null() {
                let mut team: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTeamIDs_190))
                        [(i) as usize];
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j)
                        < (unsafe {
                            DynamicVectorClass_NodeNameTag_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_36,
                                ))
                                .Players,
                            )
                        }))
                    {
                        'for_body: {
                            if ((i) != (j)) {
                                if ((team)
                                    == ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerTeamIDs_190,
                                    ))[(j) as usize]))
                                {
                                    house2 = (*(*(unsafe {
                                        DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Session_36,
                                            ))
                                            .Players,
                                            j,
                                        )
                                    })))
                                    .anon_16
                                    .Player
                                    .ID;
                                    housep2 = (unsafe { HouseClass::As_Pointer(house2) });
                                    if !(housep2).is_null() {
                                        (unsafe {
                                            HouseClass::Make_Ally_7(&raw mut (*housep), house2)
                                        });
                                    }
                                }
                            }
                        }
                        j.postfix_inc();
                    }
                }
            }
        }
        i.postfix_inc();
    }
}
pub unsafe fn CNC_Set_Home_Cell_220(mut x: i32, mut y: i32, mut player_id: u64) {
    (unsafe { DLLExportClass::Set_Home_Cell(x, y, player_id) });
}
pub unsafe fn CNC_Start_Instance_221(
    mut scenario_index: i32,
    mut build_level: i32,
    mut faction: *const libc::c_char,
    mut game_type: *const libc::c_char,
    mut content_directory: *const libc::c_char,
    mut sabotaged_structure: i32,
    mut override_map_name: *const libc::c_char,
) -> bool {
    return (unsafe {
        CNC_Start_Instance_Variation_222(
            scenario_index,
            (ScenarioVarEnum_SCEN_VAR_NONE as i32),
            (ScenarioDirEnum_SCEN_DIR_EAST as i32),
            build_level,
            faction,
            game_type,
            content_directory,
            sabotaged_structure,
            override_map_name,
        )
    });
}
pub unsafe fn CNC_Start_Instance_Variation_222(
    mut scenario_index: i32,
    mut scenario_variation: i32,
    mut scenario_direction: i32,
    mut build_level: i32,
    mut faction: *const libc::c_char,
    mut game_type: *const libc::c_char,
    mut content_directory: *const libc::c_char,
    mut sabotaged_structure: i32,
    mut override_map_name: *const libc::c_char,
) -> bool {
    if (game_type).is_null() {
        return false;
    }
    if (faction).is_null() {
        return false;
    }
    if (content_directory).is_null() {
        return false;
    }
    let mut scen_player: ScenarioPlayerEnum = ScenarioPlayerEnum_SCEN_PLAYER_NONE;
    if ((unsafe { stricmp_121(faction, c"SPAIN".as_ptr()) }) == (0)) {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_SPAIN;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_83)) = HousesType_HOUSE_GOOD;
    }
    if ((unsafe { stricmp_121(faction, c"GREECE".as_ptr()) }) == (0))
        || ((unsafe { stricmp_121(faction, c"ALLY".as_ptr()) }) == (0))
    {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_GREECE;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_83)) = HousesType_HOUSE_GOOD;
    }
    if ((unsafe { stricmp_121(faction, c"USSR".as_ptr()) }) == (0)) {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_USSR;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_83)) = HousesType_HOUSE_BAD;
    }
    (unsafe { DLLExportClass::Set_Content_Directory(content_directory) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_84)) = build_level;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).Scenario = scenario_index;
    let mut scen_dir: ScenarioDirEnum = ((scenario_direction) as ScenarioDirEnum);
    if ((unsafe { stricmp_121(game_type, c"GAME_NORMAL".as_ptr()) }) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type = GameEnum_GAME_NORMAL;
        if ((scen_player as i32) == (ScenarioPlayerEnum_SCEN_PLAYER_NONE as i32)) {
            return false;
        }
    } else {
        if ((unsafe { stricmp_121(game_type, c"GAME_GLYPHX_MULTIPLAYER".as_ptr()) }) == (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type =
                GameEnum_GAME_GLYPHX_MULTIPLAYER;
            scen_player = ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER;
        } else {
            return false;
        }
    }
    (unsafe { Force_CD_Available_138(1000) });
    if (!(override_map_name).is_null()) && (libc::strlen(override_map_name) != 0) {
        (unsafe {
            strcpy_223(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                    .ScenarioName
                    .as_mut_ptr(),
                override_map_name,
            )
        });
    } else {
        (unsafe {
            let _scenario: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).Scenario;
            ScenarioClass::Set_Scenario_Name(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)),
                _scenario,
                scen_player,
                scen_dir,
                ((scenario_variation) as ScenarioVarEnum),
            )
        });
    }
    (unsafe {
        GraphicBufferClass::Clear_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_64)),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_63)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_186)) = 100;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_187)) = 100;
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQX = 100;
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQY = 100;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphXClientSidebarWidthInLeptons_188)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_82)) = (unsafe { GetRandSeed_196() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).RandomNumber =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_82));
    if !(unsafe {
        Start_Scenario_125(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
        )
    }) {
        return (false);
    }
    (unsafe { DLLExportClass::Reset_Sidebars() });
    (unsafe { DLLExportClass::Reset_Player_Context() });
    (unsafe { DLLExportClass::Calculate_Start_Positions() });
    let mut origin_coord: u32 = (unsafe {
        Coord_Add_108(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).TacticalCoord,
            (unsafe { XY_Coord_109(1, 0) }),
        )
    });
    (unsafe {
        MouseClass::Set_Tactical_Position(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
            origin_coord,
        )
    });
    origin_coord = (unsafe {
        Coord_Add_108(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).TacticalCoord,
            (unsafe { XY_Coord_109(-1_i32, 0) }),
        )
    });
    (unsafe {
        MouseClass::Set_Tactical_Position(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
            origin_coord,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
        == (GameEnum_GAME_NORMAL as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPSuperWeaponDisable_192)) = false;
    } else {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut MPSuperWeaponDisable_192)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).GPSTechLevel = 100;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).ParaInfantryTechLevel = 100;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).SpyPlaneTechLevel = 100;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).ParaBombTechLevel = 100;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).ChronoTechLevel = 100;
        }
    }
    (unsafe {
        GraphicBufferClass::Clear_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_64)),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_63)),
        )
    });
    (unsafe { Set_Logic_Page_137((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_66))) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_79)) {
        (unsafe {
            SidebarClass::Activate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                1,
            )
        });
    }
    (unsafe {
        MouseClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
            true,
        )
    });
    (unsafe {
        Set_Palette_145(
            (unsafe {
                PaletteClass::Get_Data(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_61)),
                )
            }),
        )
    });
    (unsafe {
        MouseClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)))
    });
    (unsafe {
        Set_Palette_145(
            (unsafe {
                PaletteClass::Get_Data(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_61)),
                )
            }),
        )
    });
    return true;
}
pub unsafe fn CNC_Read_INI_224(
    mut scenario_index: i32,
    mut scenario_variation: i32,
    mut scenario_direction: i32,
    mut content_directory: *const libc::c_char,
    mut override_map_name: *const libc::c_char,
    mut ini_buffer: *mut libc::c_char,
    mut _ini_buffer_size: i32,
) -> bool {
    if (content_directory).is_null() {
        return false;
    }
    (unsafe { DLLExportClass::Set_Content_Directory(content_directory) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).Scenario = scenario_index;
    let mut scen_dir: ScenarioDirEnum = ((scenario_direction) as ScenarioDirEnum);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type =
        GameEnum_GAME_GLYPHX_MULTIPLAYER;
    let mut scen_player: ScenarioPlayerEnum = ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER;
    (unsafe { Force_CD_Available_138(1000) });
    if (!(override_map_name).is_null()) && (libc::strlen(override_map_name) != 0) {
        (unsafe {
            strcpy_223(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                    .ScenarioName
                    .as_mut_ptr(),
                override_map_name,
            )
        });
    } else {
        (unsafe {
            let _scenario: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).Scenario;
            ScenarioClass::Set_Scenario_Name(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)),
                _scenario,
                scen_player,
                scen_dir,
                ((scenario_variation) as ScenarioVarEnum),
            )
        });
    }
    if ((_ini_buffer_size) < (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_87)))
    {
        (unsafe { GlyphX_Debug_Print_206(c"INI file buffer may be too small".as_ptr()) });
        return false;
    }
    if !(!(ini_buffer).is_null()) {
        (unsafe { GlyphX_Debug_Print_206(c"No INI file buffer".as_ptr()) });
        return false;
    }
    {
        let mut __tmp_7 = { (ini_buffer as *mut ::libc::c_void) };
        let byte_0 = __tmp_7 as *mut u8;
        for offset in 0..0_usize {
            *byte_0.offset(offset as isize) = _ini_buffer_size as u8;
        }
        __tmp_7
    };
    object_unsafe!(
        file,
        CCFileClass::construct_1(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                .ScenarioName
                .as_mut_ptr())
            .cast_const()
        )
    );
    if !(unsafe { CCFileClass::Is_Available(&raw const file) }) {
        (unsafe { GlyphX_Debug_Print_206(c"Failed to find scenario file".as_ptr()) });
        (unsafe {
            GlyphX_Debug_Print_206(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
            )
        });
        return (false);
    } else {
        (unsafe { GlyphX_Debug_Print_206(c"Opened scenario file".as_ptr()) });
        (unsafe {
            GlyphX_Debug_Print_206(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
            )
        });
        let mut bytes_read: i32 = (unsafe {
            CCFileClass::Read(
                &raw mut file,
                (ini_buffer as *mut ::libc::c_void),
                ((_ini_buffer_size) - (1)),
            )
        });
        if ((bytes_read) == ((_ini_buffer_size) - (1))) {
            (unsafe { GlyphX_Debug_Print_206(c"INI file buffer is too small".as_ptr()) });
            return false;
        }
    }
    if (((libc::strlen((ini_buffer).cast_const())) as i32) >= (_ini_buffer_size)) {
        (unsafe { GlyphX_Debug_Print_206(c"INI file buffer overrun".as_ptr()) });
        return false;
    }
    return true;
}
pub unsafe fn CNC_Start_Custom_Instance_225(
    mut content_directory: *const libc::c_char,
    mut directory_path: *const libc::c_char,
    mut scenario_name: *const libc::c_char,
    mut build_level: i32,
    mut multiplayer: bool,
) -> bool {
    (unsafe { DLLExportClass::Set_Content_Directory(content_directory) });
    let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    (unsafe {
        libc::snprintf(
            fullname.as_mut_ptr() as *mut libc::c_char,
            (((256) + (256)) as usize) as usize,
            c"%s%s.mpr".as_ptr() as *const libc::c_char,
            (directory_path),
            (scenario_name),
        )
    });
    let mut name_buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
    let mut digest_buffer: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    object_unsafe!(
        file,
        CCFileClass::construct_1((fullname.as_mut_ptr()).cast_const())
    );
    let mut ini: INIClass = <INIClass>::default();
    (unsafe { INIClass::Load_2(&raw mut ini, &mut file) });
    (unsafe {
        let _buffer: *mut libc::c_char = name_buffer.as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
        INIClass::Get_String_4(
            &raw mut ini,
            c"Basic".as_ptr(),
            c"Name".as_ptr(),
            c"No Name".as_ptr(),
            _buffer,
            _size,
        )
    });
    (unsafe {
        let _buffer: *mut libc::c_char = digest_buffer.as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
        INIClass::Get_String_4(
            &raw mut ini,
            c"Digest".as_ptr(),
            c"1".as_ptr(),
            c"No Digest".as_ptr(),
            _buffer,
            _size,
        )
    });
    (unsafe {
        DynamicVectorClass_MultiMission_ptr_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Scenarios,
            {
                let __p: *mut MultiMission = Box::leak(Box::new(<MultiMission>::zero_init()));
                MultiMission::construct(
                    __p,
                    (fullname.as_mut_ptr()).cast_const(),
                    name_buffer.as_mut_ptr(),
                    digest_buffer.as_mut_ptr(),
                    (unsafe {
                        INIClass::Get_Bool(
                            &raw mut ini,
                            c"Basic".as_ptr(),
                            c"Official".as_ptr(),
                            false,
                        )
                    }),
                    false,
                );
                __p
            },
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_84)) = build_level;
    let mut scen_player: ScenarioPlayerEnum = (0 as libc::c_char);
    (unsafe {
        strncpy_216(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                .ScenarioName
                .as_mut_ptr(),
            (fullname.as_mut_ptr()).cast_const(),
            (((256) + (256)) as usize),
        )
    });
    if multiplayer {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type =
            GameEnum_GAME_GLYPHX_MULTIPLAYER;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type = GameEnum_GAME_NORMAL;
    }
    scen_player = ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER;
    (unsafe {
        GraphicBufferClass::Clear_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_64)),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_63)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_186)) = 100;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_187)) = 100;
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQX = 100;
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQY = 100;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphXClientSidebarWidthInLeptons_188)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_82)) = (unsafe { GetRandSeed_196() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).RandomNumber =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_82));
    if !(unsafe {
        Start_Scenario_125(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
        )
    }) {
        return (false);
    }
    (unsafe { DLLExportClass::Reset_Sidebars() });
    (unsafe { DLLExportClass::Reset_Player_Context() });
    (unsafe { DLLExportClass::Calculate_Start_Positions() });
    let mut origin_coord: u32 = (unsafe {
        Coord_Add_108(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).TacticalCoord,
            (unsafe { XY_Coord_109(1, 0) }),
        )
    });
    (unsafe {
        MouseClass::Set_Tactical_Position(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
            origin_coord,
        )
    });
    origin_coord = (unsafe {
        Coord_Add_108(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).TacticalCoord,
            (unsafe { XY_Coord_109(-1_i32, 0) }),
        )
    });
    (unsafe {
        MouseClass::Set_Tactical_Position(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
            origin_coord,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
        == (GameEnum_GAME_NORMAL as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPSuperWeaponDisable_192)) = false;
    } else {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut MPSuperWeaponDisable_192)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).GPSTechLevel = 100;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).ParaInfantryTechLevel = 100;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).SpyPlaneTechLevel = 100;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).ParaBombTechLevel = 100;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).ChronoTechLevel = 100;
        }
    }
    (unsafe {
        GraphicBufferClass::Clear_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_64)),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_63)),
        )
    });
    (unsafe { Set_Logic_Page_137((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_66))) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_79)) {
        (unsafe {
            SidebarClass::Activate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                1,
            )
        });
    }
    (unsafe {
        MouseClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
            true,
        )
    });
    (unsafe {
        Set_Palette_145(
            (unsafe {
                PaletteClass::Get_Data(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_61)),
                )
            }),
        )
    });
    (unsafe {
        MouseClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)))
    });
    (unsafe {
        Set_Palette_145(
            (unsafe {
                PaletteClass::Get_Data(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_61)),
                )
            }),
        )
    });
    return true;
}
pub unsafe fn Debug_Write_Shape_Type_226(
    mut type_: *const ObjectTypeClass,
    mut shapenum: i32,
) -> bool {
    let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
    object_unsafe!(file, CCFileClass);
    if !(((*type_).ImageData).is_null()) {
        (unsafe {
            sprintf_227(
                buffer.as_mut_ptr(),
                c"%s_%d".as_ptr(),
                Box::new([((*type_).IniName.as_ptr()).into(), (shapenum).into()]),
            )
        });
        (unsafe {
            _makepath_140(
                fullname.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                (buffer.as_mut_ptr()).cast_const(),
                c".PCX".as_ptr(),
            )
        });
        return (unsafe {
            Debug_Write_Shape_228(
                (fullname.as_mut_ptr()).cast_const(),
                (*type_).ImageData,
                shapenum,
                0,
                std::ptr::null(),
            )
        });
    }
    return false;
}
pub unsafe fn Debug_Write_Shape_228(
    mut file_name: *const libc::c_char,
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut flags: i32,
    mut ghostdata: *const ::libc::c_void,
) -> bool {
    let mut shape_pointer: *mut libc::c_char = ((unsafe {
        Build_Frame_135(
            shapefile,
            shapenum,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_86)),
        )
    }) as *mut libc::c_char);
    if (shape_pointer).is_null() {
        return false;
    }
    if ((unsafe { Get_Last_Frame_Length_134() })
        > (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_87)))
    {
        return false;
    }
    let mut width: i32 = (unsafe { Get_Build_Frame_Width_132(shapefile) });
    let mut height: i32 = (unsafe { Get_Build_Frame_Height_133(shapefile) });
    object_unsafe!(temp_gbuffer, GraphicBufferClass::construct_1(width, height));
    object_unsafe!(
        temp_viewport,
        GraphicViewPortClass::construct_1(
            (&mut temp_gbuffer as *mut GraphicBufferClass),
            0,
            0,
            width,
            height
        )
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_88))
        [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowIndexType_WINDOWX) as usize] = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_88))
        [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowIndexType_WINDOWY) as usize] = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_88))
        [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowIndexType_WINDOWWIDTH) as usize] = width;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_88))
        [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowIndexType_WINDOWHEIGHT) as usize] =
        height;
    if ((flags) == (0)) {
        (unsafe {
            Buffer_Frame_To_Page_136(
                0,
                0,
                width,
                height,
                (shape_pointer as *mut ::libc::c_void),
                &mut temp_viewport,
                (((ShapeFlagsStub_SHAPE_NORMAL as i32) | (ShapeFlagsStub_SHAPE_WIN_REL as i32))
                    | ((*std::cell::LazyCell::force_mut(&mut *&raw mut _shape_trans_229)) as i32)),
                std::ptr::null(),
            )
        });
    } else {
        (unsafe {
            Buffer_Frame_To_Page_136(
                0,
                0,
                width,
                height,
                (shape_pointer as *mut ::libc::c_void),
                &mut temp_viewport,
                flags,
                ghostdata,
            )
        });
    }
    (unsafe {
        Write_PCX_File_103(
            (file_name as *mut libc::c_char),
            &mut temp_viewport,
            (unsafe {
                PaletteClass::Get_Data(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_61)),
                )
            }),
        )
    });
    return true;
}
static mut _shape_trans_229: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (64 as libc::c_char) });
pub unsafe fn CNC_Advance_Instance_230(mut player_id: u64) -> bool {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_81)) <= (10)) {
        (unsafe { GlyphX_Debug_Print_206(c"CNC_Advance_Instance - RA".as_ptr()) });
    }
    if ((player_id) != (0_u64)) {
        (unsafe { DLLExportClass::Set_Player_Context(player_id, false) });
    } else {
        (unsafe {
            DLLExportClass::Set_Player_Context(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphxPlayerIDs_170))[(0) as usize],
                false,
            )
        });
    }
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialBackup_195)).is_null()) {
        {
            let mut __tmp_8 = {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialBackup_195))
                    as *const ::libc::c_void)
            };
            if ::std::mem::size_of::<SpecialClass>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_8,
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40))
                        as *mut SpecialClass) as *mut ::libc::c_void),
                    ::std::mem::size_of::<SpecialClass>(),
                )
            }
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40))
                as *mut SpecialClass) as *mut ::libc::c_void)
        };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TimeQuake_74)) = false;
    (unsafe { Reallocate_Big_Shape_Buffer_102() });
    let mut input: KeyNumType = KeyNumType_KN_NONE;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    (unsafe {
        MouseClass::Input(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
            input,
            x,
            y,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
    {
        let mut old_player_ptr: *mut HouseClass =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34));
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    let mut player_ptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (*(*(unsafe {
                                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_36,
                                    ))
                                    .Players,
                                    i,
                                )
                            })))
                            .anon_16
                            .Player
                            .ID,
                        )
                    });
                    (unsafe { DLLExportClass::Logic_Switch_Player_Context_72(player_ptr) });
                    (unsafe { Sidebar_Glyphx_AI_155(player_ptr, input) });
                }
                i.postfix_inc();
            }
        }
        (unsafe { DLLExportClass::Logic_Switch_Player_Context_72(old_player_ptr) });
    }
    (unsafe {
        MouseClass_LayerStruct::Sort(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).Layer
                [(LayerType_LAYER_GROUND) as usize],
        )
    });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut FirstUpdate_231)) {
        let mut old_player_ptr: *mut HouseClass =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34));
        (unsafe {
            LogicClass::Clear_Recently_Created_Bits(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_41)),
            )
        });
        (unsafe {
            LogicClass::AI(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_41)))
        });
        (unsafe { DLLExportClass::Logic_Switch_Player_Context_72(old_player_ptr) });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FirstUpdate_231)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TimeQuake_74)) = false;
    if (unsafe {
        SessionMessagesClass::Manage(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Messages,
        )
    }) {
        (unsafe {
            GraphicBufferClass::Clear_4(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_64)),
            )
        });
        (unsafe {
            MouseClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                true,
            )
        });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
        == (GameEnum_GAME_NORMAL as i32))
    {
        (unsafe { Queue_AI_146() });
    } else {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            (unsafe { DLLExportClass::Glyphx_Queue_AI() });
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        DynamicVectorClass_NodeNameTag_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                                .Players,
                        )
                    }))
                {
                    'for_body: {
                        let mut player_ptr: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (*(*(unsafe {
                                    DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_36,
                                        ))
                                        .Players,
                                        i,
                                    )
                                })))
                                .anon_16
                                .Player
                                .ID,
                            )
                        });
                        (unsafe { Sidebar_Glyphx_Recalc_156(player_ptr) });
                    }
                    i.postfix_inc();
                }
            }
        }
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_68)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_69)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_68)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_70)) = false;
        (unsafe {
            MouseClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                0,
            )
        });
        (unsafe { GlyphX_Debug_Print_206(c"PlayerWins = true".as_ptr()) });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            (unsafe { DLLExportClass::On_Multiplayer_Game_Over() });
        } else {
            (unsafe { DLLExportClass::On_Game_Over(player_id, true) });
        }
        return false;
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_69)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_68)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_69)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_70)) = false;
        (unsafe {
            MouseClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                0,
            )
        });
        (unsafe { GlyphX_Debug_Print_206(c"PlayerLoses = true".as_ptr()) });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            (unsafe { DLLExportClass::On_Multiplayer_Game_Over() });
        } else {
            (unsafe { DLLExportClass::On_Game_Over(player_id, false) });
        }
        return false;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_81)).postfix_inc();
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
        != (GameEnum_GAME_NORMAL as i32))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
            .Options
            .Ghosts
            != 0))
        && ((unsafe { IRandom_122(0, 10000) }) == (1))
    {
        (unsafe { DLLExportClass::Computer_Message(false) });
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut ProgEndCalled_98)) {
        (unsafe { GlyphX_Debug_Print_206(c"ProgEndCalled - GameActive = false".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_78)) = false;
    }
    if (unsafe { DLLExportClass::Legacy_Render_Enabled() }) {
        (unsafe {
            MouseClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)))
        });
    }
    (unsafe { Color_Cycle_104() });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
    {
        return true;
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_78));
}
static mut FirstUpdate_231: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
        != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
});
pub unsafe fn CNC_Save_Load_232(
    mut save: bool,
    mut file_path_and_name: *const libc::c_char,
    mut game_type: *const libc::c_char,
) -> bool {
    let mut result: bool = false;
    if save {
        result = (unsafe { Save_Game_128(file_path_and_name, c"internal".as_ptr()) });
    } else {
        if (game_type).is_null() {
            return false;
        }
        if ((unsafe { stricmp_121(game_type, c"GAME_NORMAL".as_ptr()) }) == (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type =
                GameEnum_GAME_NORMAL;
        } else {
            if ((unsafe { stricmp_121(game_type, c"GAME_GLYPHX_MULTIPLAYER".as_ptr()) }) == (0)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type =
                    GameEnum_GAME_GLYPHX_MULTIPLAYER;
            } else {
                return false;
            }
        }
        'loop_: while ((unsafe {
            DynamicVectorClass_NodeNameTag_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
            )
        }) > (0))
        {
            {
                let __p = (*(unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                        0,
                    )
                }));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (unsafe {
                let _value: *mut NodeNameTag = (*(unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                        0,
                    )
                }));
                DynamicVectorClass_NodeNameTag_ptr_::Delete(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
                    _value,
                )
            });
        }
        result = (unsafe { Load_Game_129(file_path_and_name) });
        if ((result as i32) == (false as i32)) {
            return false;
        }
        (unsafe {
            DLLExportClass::Set_Player_Context(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphxPlayerIDs_170))[(0) as usize],
                true,
            )
        });
        (unsafe {
            DLLExportClass::Cancel_Placement(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphxPlayerIDs_170))[(0) as usize],
                -1_i32,
                -1_i32,
            )
        });
        (unsafe {
            Set_Logic_Page_137((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_66)))
        });
        (unsafe {
            GraphicBufferClass::Clear_4(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_63)),
            )
        });
        (unsafe {
            MouseClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                true,
            )
        });
        if (unsafe { DLLExportClass::Legacy_Render_Enabled() }) {
            (unsafe {
                MouseClass::Render(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                )
            });
        }
        (unsafe {
            Set_Palette_145(
                (unsafe {
                    PaletteClass::Get_Data(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_61)),
                    )
                }),
            )
        });
    }
    return result;
}
pub unsafe fn CNC_Set_Difficulty_233(mut difficulty: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
        == (GameEnum_GAME_NORMAL as i32))
    {
        (unsafe { Set_Scenario_Difficulty_130(difficulty) });
    }
}
pub unsafe fn CNC_Restore_Carryover_Objects_234(mut objects: *const CarryoverObjectStruct) {
    'loop_: while !(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_59)).is_null() {
        let mut cptr: *mut CarryoverClass = ((unsafe {
            CarryoverClass::Get_Next(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_59))),
            )
        }) as *mut CarryoverClass);
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_59));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_59)) = cptr;
    }
    let mut next_object: *const CarryoverObjectStruct = objects;
    'loop_: while !(next_object).is_null() {
        let mut cptr: *mut CarryoverClass = {
            let __p: *mut CarryoverClass = Box::leak(Box::new(<CarryoverClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*cptr).RTTI = (((*next_object).RTTI) as RTTIType);
        (*cptr).Type.Building = (((*next_object).Type) as StructType);
        (*cptr).Cell = ((*next_object).Cell as i16);
        (*cptr).House = (((*next_object).House) as HousesType);
        (*cptr).Strength = (*next_object).Strength;
        next_object = ((*next_object).Next).cast_const();
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_59)).is_null() {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_59)) = cptr;
        } else {
            (unsafe {
                CarryoverClass::Add_Tail(
                    &raw mut (*cptr),
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_59))),
                )
            });
        }
    }
}
pub unsafe fn CNC_Handle_Player_Switch_To_AI_235(mut player_id: u64) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_68))
        || (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_69)))
        || (unsafe { DLLExportClass::Get_Game_Over() })
    {
        return;
    }
    (unsafe { GlyphX_Debug_Print_206(c"CNC_Handle_Player_Switch_To_AI".as_ptr()) });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
        == (GameEnum_GAME_NORMAL as i32))
    {
        return;
    }
    if ((player_id) != (0_u64)) {
        (unsafe { DLLExportClass::Set_Player_Context(player_id, false) });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).is_null() {
            (unsafe {
                HouseClass::Flag_To_Die(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))),
                )
            });
        }
    }
}
pub unsafe fn CNC_Handle_Human_Team_Wins_236(mut quitting_player_id: u64) {
    (unsafe { GlyphX_Debug_Print_206(c"CNC_Handle_Human_Team_Wins".as_ptr()) });
    (unsafe { DLLExportClass::Force_Human_Team_Wins(quitting_player_id) });
}
pub unsafe fn CNC_Start_Mission_Timer_237(mut time: i32) {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_78)) {
        (unsafe {
            TimerClassStub::operator_assign_5(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).MissionTimer,
                time,
            )
        });
        if !(unsafe {
            TimerClassStub::Is_Active(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).MissionTimer,
            )
        }) {
            (unsafe {
                TimerClassStub::Start(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).MissionTimer,
                )
            });
        }
        (unsafe {
            MouseClass::Redraw_Tab(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
            )
        });
    }
}
pub unsafe fn CNC_Get_Start_Game_Info_238(
    mut player_id: u64,
    start_location_waypoint_index: *mut i32,
) -> bool {
    (*start_location_waypoint_index) = 0;
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return false;
    }
    (*start_location_waypoint_index) =
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).StartLocationOverride;
    return true;
}
pub unsafe fn Is_Legacy_Render_Enabled_239() -> bool {
    return (unsafe { DLLExportClass::Legacy_Render_Enabled() });
}
impl DLLExportClass {
    pub unsafe fn Init() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (8)) {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphxPlayerIDs_170))
                        [(i) as usize] = 4294967295_u64;
                }
                i.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177)) = 0;
        (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut MessagesSent_179)).clear() });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialBackup_195)).is_null() {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialBackup_195)) = {
                let __p: *mut SpecialClass = Box::leak(Box::new(<SpecialClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
        }
        {
            let mut __tmp_9 = {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialBackup_195))
                    as *mut ::libc::c_void)
            };
            if ::std::mem::size_of::<SpecialClass>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40))
                        as *mut SpecialClass) as *const ::libc::c_void),
                    __tmp_9,
                    ::std::mem::size_of::<SpecialClass>(),
                )
            }
            __tmp_9
        };
    }
}
impl DLLExportClass {
    pub unsafe fn Shutdown() {
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialBackup_195));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialBackup_195)) = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_char_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut ModSearchPaths_185,
                        )),
                    )
                }))
            {
                'for_body: {
                    {
                        let __p = (*(unsafe {
                            DynamicVectorClass_char_ptr_::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut ModSearchPaths_185,
                                )),
                                i,
                            )
                        }));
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
        }
        (unsafe {
            DynamicVectorClass_char_ptr_::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ModSearchPaths_185)),
            )
        });
    }
}
impl DLLExportClass {
    pub unsafe fn Add_Mod_Path(mut mod_path: *const libc::c_char) {
        let mut copy_path: *mut libc::c_char = libcc2rs::strdup_unsafe(mod_path);
        (unsafe {
            DynamicVectorClass_char_ptr_::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ModSearchPaths_185)),
                copy_path,
            )
        });
    }
}
impl DLLExportClass {
    pub unsafe fn Set_Content_Directory(mut content_directory: *const libc::c_char) {
        (unsafe { CCFileClass::Clear_Search_Drives() });
        (unsafe { CCFileClass::Reset_Raw_Path() });
        if (((content_directory).is_null()) || ((libc::strlen(content_directory)) == (0_usize)))
            && ((unsafe {
                DynamicVectorClass_char_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ModSearchPaths_185)),
                )
            }) == (0))
        {
            return;
        }
        let mut all_paths: *mut libc::c_char = Box::leak(
            (0..(((260) * (100)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        (*all_paths) = (0 as libc::c_char);
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_char_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut ModSearchPaths_185,
                        )),
                    )
                }))
            {
                'for_body: {
                    if ((i) != (0)) {
                        (unsafe { strcat_141(all_paths, c";".as_ptr()) });
                    }
                    (unsafe {
                        strcat_141(
                            all_paths,
                            (*(unsafe {
                                DynamicVectorClass_char_ptr_::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ModSearchPaths_185,
                                    )),
                                    i,
                                )
                            }))
                            .cast_const(),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        if (((unsafe {
            DynamicVectorClass_char_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ModSearchPaths_185)),
            )
        }) != 0)
            && (!(content_directory).is_null()))
            && (libc::strlen(content_directory) != 0)
        {
            (unsafe { strcat_141(all_paths, c";".as_ptr()) });
        }
        if !(content_directory).is_null() {
            (unsafe { strcat_141(all_paths, content_directory) });
        }
        (unsafe { CCFileClass::Set_Search_Drives((all_paths).cast_const()) });
        {
            let __p = all_paths;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    }
}
impl DLLExportClass {
    pub unsafe fn Config(rules: *const CNCRulesDataStruct) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (3)) {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .FirepowerBias = (*rules).Difficulties[(i) as usize].FirepowerBias;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .GroundspeedBias = (*rules).Difficulties[(i) as usize].GroundspeedBias;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .AirspeedBias = (*rules).Difficulties[(i) as usize].AirspeedBias;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .ArmorBias = (*rules).Difficulties[(i) as usize].ArmorBias;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .ROFBias = (*rules).Difficulties[(i) as usize].ROFBias;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .CostBias = (*rules).Difficulties[(i) as usize].CostBias;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .BuildSpeedBias = (*rules).Difficulties[(i) as usize].BuildSpeedBias;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .RepairDelay = (*rules).Difficulties[(i) as usize].RepairDelay;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .BuildDelay = (*rules).Difficulties[(i) as usize].BuildDelay;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .IsBuildSlowdown = (if (*rules).Difficulties[(i) as usize].IsBuildSlowdown {
                        1
                    } else {
                        0
                    } != 0);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .IsWallDestroyer = (if (*rules).Difficulties[(i) as usize].IsWallDestroyer {
                        1
                    } else {
                        0
                    } != 0);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).Diff[(i) as usize]
                        .IsContentScan = (if (*rules).Difficulties[(i) as usize].IsContentScan {
                        1
                    } else {
                        0
                    } != 0);
                }
                i.prefix_inc();
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Set_Home_Cell(mut x: i32, mut y: i32, mut player_id: u64) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MultiplayerStartPositions_181))
                [(0) as usize] = (unsafe { XY_Cell_110(x, y) });
        } else {
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (8)) && ((i) < (4)) {
                    'for_body: {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphxPlayerIDs_170))
                            [(i) as usize])
                            == (player_id))
                        {
                            (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MultiplayerStartPositions_181,
                            ))[(i) as usize] = (unsafe { XY_Cell_110(x, y) });
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn On_Play_Movie(
        mut movie_name: *const libc::c_char,
        mut theme: ThemeType,
        mut immediate: bool,
    ) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_MOVIE;
        new_event.anon_1.Movie.MovieName = movie_name;
        new_event.anon_1.Movie.Theme = (theme as i32);
        new_event.anon_1.Movie.Immediate = immediate;
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    pub unsafe fn On_Display_Briefing_Text() {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_BRIEFING_SCREEN;
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    pub unsafe fn On_Sound_Effect(
        mut player_ptr: *const HouseClass,
        mut sound_effect_index: i32,
        mut extension: *const libc::c_char,
        mut variation: i32,
        mut coord: u32,
    ) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_SOUND_EFFECT;
        new_event.anon_1.SoundEffect.SFXIndex = sound_effect_index;
        new_event.anon_1.SoundEffect.Variation = variation;
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        if ((coord) == (0_u32)) {
            new_event.anon_1.SoundEffect.PixelX = -1_i32;
            new_event.anon_1.SoundEffect.PixelY = -1_i32;
        } else {
            new_event.anon_1.SoundEffect.PixelX =
                (unsafe { Lepton_To_Pixel_120((unsafe { Coord_X_114(coord) })) });
            new_event.anon_1.SoundEffect.PixelY =
                (unsafe { Lepton_To_Pixel_120((unsafe { Coord_Y_115(coord) })) });
        }
        if ((sound_effect_index) >= (VocType_VOC_FIRST as i32))
            && ((sound_effect_index) < (VocType_VOC_COUNT as i32))
        {
            (unsafe {
                strncpy_216(
                    new_event.anon_1.SoundEffect.SoundEffectName.as_mut_ptr(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectName_99))
                        [(sound_effect_index) as usize]
                        .Name,
                    16_usize,
                )
            });
            if !((extension).is_null()) {
                (unsafe {
                    strncat_240(
                        new_event.anon_1.SoundEffect.SoundEffectName.as_mut_ptr(),
                        extension,
                        16_usize,
                    )
                });
            }
            new_event.anon_1.SoundEffect.SoundEffectPriority =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectName_99))
                    [(sound_effect_index) as usize]
                    .Priority;
            new_event.anon_1.SoundEffect.SoundEffectContext =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectName_99))
                    [(sound_effect_index) as usize]
                    .Where as i32);
        } else {
            (unsafe {
                strncpy_216(
                    new_event.anon_1.SoundEffect.SoundEffectName.as_mut_ptr(),
                    c"BADINDEX".as_ptr(),
                    16_usize,
                )
            });
            new_event.anon_1.SoundEffect.SoundEffectPriority = -1_i32;
            new_event.anon_1.SoundEffect.SoundEffectContext = -1_i32;
        }
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    pub unsafe fn On_Speech(mut player_ptr: *const HouseClass, mut speech_index: i32) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_SPEECH;
        new_event.anon_1.Speech.SpeechIndex = speech_index;
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        if ((speech_index) >= (VoxType_VOX_FIRST as i32))
            && ((speech_index) < (VoxType_VOX_COUNT as i32))
        {
            (unsafe {
                strncpy_216(
                    new_event.anon_1.Speech.SpeechName.as_mut_ptr(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Speech_100))
                        [(speech_index) as usize],
                    16_usize,
                )
            });
        } else {
            (unsafe {
                strncpy_216(
                    new_event.anon_1.Speech.SpeechName.as_mut_ptr(),
                    c"BAD_SPEECH_INDEX".as_ptr(),
                    16_usize,
                )
            });
        }
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    unsafe fn RA_Calculate_Leadership(
        mut player_house: HousesType,
        mut units_lost: i32,
        mut buildings_lost: i32,
    ) -> i32 {
        let mut house: i32 = ((((player_house as i32) == (HousesType_HOUSE_USSR as i32))
            || ((player_house as i32) == (HousesType_HOUSE_UKRAINE as i32)))
            as i32);
        let mut leadership: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    LogicClass::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_41)),
                    )
                }))
            {
                'for_body: {
                    let mut object: *mut ObjectClass = (unsafe {
                        LogicClass::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_41)),
                            index,
                        )
                    });
                    let mut owner: HousesType =
                        (unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) });
                    if ((house) != 0)
                        && ((((owner as i32) == (HousesType_HOUSE_USSR as i32))
                            || ((owner as i32) == (HousesType_HOUSE_BAD as i32)))
                            || ((owner as i32) == (HousesType_HOUSE_UKRAINE as i32)))
                    {
                        leadership.postfix_inc();
                    } else {
                        if (!(house != 0))
                            && (((unsafe {
                                ObjectClass::Owner(&raw const (*(object).cast_const()))
                            }) as i32)
                                == (HousesType_HOUSE_GREECE as i32))
                        {
                            leadership.postfix_inc();
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if !(leadership != 0) {
            leadership.postfix_inc();
        }
        leadership = ((100)
            * (unsafe {
                let _numerator: u32 = (leadership as u32);
                let _denominator: u32 = ((((units_lost) + (buildings_lost)) + (leadership)) as u32);
                fixed_123(_numerator, _denominator)
            }));
        leadership = (unsafe { min_163(150, leadership) });
        return leadership;
    }
}
impl DLLExportClass {
    unsafe fn RA_Calculate_Economy(
        mut available_money: i64,
        mut stolen_buildings_credits: i32,
        mut harvested_credits: u32,
        mut initial_credits: i64,
    ) -> i32 {
        let mut economy: i32 = ((100)
            * (unsafe {
                fixed_123(
                    ((available_money as u32).wrapping_add(1_u32))
                        .wrapping_add((stolen_buildings_credits as u32)),
                    ((harvested_credits).wrapping_add((initial_credits as u32)))
                        .wrapping_add(1_u32),
                )
            }));
        economy = (unsafe { min_163(economy, 150) });
        return economy;
    }
}
impl DLLExportClass {
    unsafe fn RA_Calculate_Score(mut uspoints: i32, mut leadership: i32, mut economy: i32) -> i32 {
        let mut score_total: i32 =
            ((((uspoints) * (leadership)) / (100)) + (((uspoints) * (economy)) / (100)));
        if ((score_total) < (-9999_i32)) {
            score_total = -9999_i32;
        }
        score_total = (unsafe { min_163(score_total, 99999) });
        return score_total;
    }
}
impl DLLExportClass {
    unsafe fn Calculate_Single_Player_Score(event: *mut EventCallbackStruct) {
        let mut house: i32 =
            (((((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Class).House
                as i32)
                == (HousesType_HOUSE_USSR as i32))
                || (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Class)
                    .House as i32)
                    == (HousesType_HOUSE_UKRAINE as i32))) as i32);
        let mut good_units_lost: i32 =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) })).UnitsLost as i32);
        let mut bad_units_lost: i32 =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) })).UnitsLost as i32);
        let mut neutral_units_lost: i32 =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_NEUTRAL) })).UnitsLost as i32);
        let mut good_buildings_lost: i32 =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) })).BuildingsLost as i32);
        let mut bad_buildings_lost: i32 =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) })).BuildingsLost as i32);
        let mut neutral_buildings_lost: i32 =
            ((*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_NEUTRAL) })).BuildingsLost as i32);
        let mut good_credits_harvested: i32 =
            (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) })).HarvestedCredits;
        let mut bad_credits_harvested: i32 =
            (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) })).HarvestedCredits;
        let mut uspoints: i32 = 0;
        {
            let mut hous: HousesType = HousesType_HOUSE_SPAIN;
            'loop_: while ((hous as i32) <= (HousesType_HOUSE_BAD as i32)) {
                'for_body: {
                    let mut hows: *mut HouseClass = (unsafe { HouseClass::As_Pointer(hous) });
                    if (((hous as i32) == (HousesType_HOUSE_USSR as i32))
                        || ((hous as i32) == (HousesType_HOUSE_BAD as i32)))
                        || ((hous as i32) == (HousesType_HOUSE_UKRAINE as i32))
                    {
                        bad_units_lost =
                            ((bad_units_lost as u32).wrapping_add((*hows).UnitsLost)) as i32;
                        bad_buildings_lost = ((bad_buildings_lost as u32)
                            .wrapping_add((*hows).BuildingsLost))
                            as i32;
                    } else {
                        good_units_lost =
                            ((good_units_lost as u32).wrapping_add((*hows).UnitsLost)) as i32;
                        good_buildings_lost = ((good_buildings_lost as u32)
                            .wrapping_add((*hows).BuildingsLost))
                            as i32;
                    }
                    if (unsafe {
                        HouseClass::Is_Ally_5(
                            &raw const (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_34,
                            ))
                            .cast_const()),
                            hous,
                        )
                    }) {
                        uspoints += (*hows).PointTotal;
                    }
                }
                (unsafe {
                    let _v: *mut HousesType = &mut hous;
                    operator_post_inc_3(_v, 0)
                });
            }
        }
        'switch: {
            match {
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Difficulty
                    as i32)
            } {
                __v if __v == (DiffType_DIFF_EASY as i32) => {
                    uspoints += 500;
                    break 'switch;
                }
                __v if __v == (DiffType_DIFF_NORMAL as i32) => {
                    uspoints += 1500;
                    break 'switch;
                }
                __v if __v == (DiffType_DIFF_HARD as i32) => {
                    uspoints += 3500;
                    break 'switch;
                }
                _ => {}
            }
        };
        let mut leadership: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    LogicClass::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_41)),
                    )
                }))
            {
                'for_body: {
                    let mut object: *mut ObjectClass = (unsafe {
                        LogicClass::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_41)),
                            index,
                        )
                    });
                    let mut owner: HousesType =
                        (unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) });
                    if ((house) != 0)
                        && ((((owner as i32) == (HousesType_HOUSE_USSR as i32))
                            || ((owner as i32) == (HousesType_HOUSE_BAD as i32)))
                            || ((owner as i32) == (HousesType_HOUSE_UKRAINE as i32)))
                    {
                        leadership.postfix_inc();
                    } else {
                        if (!(house != 0))
                            && (((unsafe {
                                ObjectClass::Owner(&raw const (*(object).cast_const()))
                            }) as i32)
                                == (HousesType_HOUSE_GREECE as i32))
                        {
                            leadership.postfix_inc();
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if !(leadership != 0) {
            leadership.postfix_inc();
        }
        leadership = ((100)
            * (unsafe {
                let _numerator: u32 = (leadership as u32);
                let _denominator: u32 = ((if (house != 0) {
                    (((bad_units_lost) + (bad_buildings_lost)) + (leadership))
                } else {
                    (((good_units_lost) + (good_buildings_lost)) + (leadership))
                }) as u32);
                fixed_123(_numerator, _denominator)
            }));
        leadership = (unsafe { min_163(150, leadership) });
        let mut economy: i32 = ((100)
            * (unsafe {
                let _numerator: u32 = (((unsafe {
                    HouseClass::Available_Money(
                        &raw const (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut PlayerPtr_34,
                        ))
                        .cast_const()),
                    )
                }) as u32)
                    .wrapping_add(1_u32))
                .wrapping_add(
                    ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                        .StolenBuildingsCredits as u32),
                );
                let _denominator: u32 =
                    (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                        .HarvestedCredits as u32)
                        .wrapping_add(
                            ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                                .Control
                                .InitialCredits as u32),
                        ))
                    .wrapping_add(1_u32);
                fixed_123(_numerator, _denominator)
            }));
        economy = (unsafe { min_163(economy, 150) });
        let mut score_total: i32 =
            ((((uspoints) * (leadership)) / (100)) + (((uspoints) * (economy)) / (100)));
        if ((score_total) < (-9999_i32)) {
            score_total = -9999_i32;
        }
        score_total = (unsafe { min_163(score_total, 99999) });
        (*event).anon_1.GameOver.Leadership = leadership;
        (*event).anon_1.GameOver.Efficiency = economy;
        (*event).anon_1.GameOver.Score = score_total;
        (*event).anon_1.GameOver.CategoryTotal = uspoints;
        (*event).anon_1.GameOver.NODKilled = bad_units_lost;
        (*event).anon_1.GameOver.GDIKilled = good_units_lost;
        (*event).anon_1.GameOver.CiviliansKilled = neutral_units_lost;
        (*event).anon_1.GameOver.NODBuildingsDestroyed = bad_buildings_lost;
        (*event).anon_1.GameOver.GDIBuildingsDestroyed = good_buildings_lost;
        (*event).anon_1.GameOver.CiviliansBuildingsDestroyed = neutral_buildings_lost;
        (*event).anon_1.GameOver.RemainingCredits = (unsafe {
            HouseClass::Available_Money(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))
                    .cast_const()),
            )
        });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).IsSkipScore {
            (*event).anon_1.GameOver.Score = -1_i32;
        }
    }
}
impl DLLExportClass {
    pub unsafe fn On_Message(
        mut player_ptr: *const HouseClass,
        mut message: *const libc::c_char,
        mut timeout_seconds: f32,
        mut message_type: EventCallbackMessageEnum,
        mut message_id: i64,
    ) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        let mut p_msg: *const libc::c_char = message;
        let mut localized_text_name: Vec<libc::c_char> = vec![0];
        if ((message_id) != (-1_i32 as i64)) {
            if ((message_id) == (555_i64)) {
                localized_text_name = c"TEXT_INSUFFICIENT_FUNDS_MESSAGE".as_ptr();
            } else if ((message_id) == (515_i64)) {
                localized_text_name = c"TEXT_LOW_POWER_MESSAGE_001".as_ptr();
            } else if ((message_id) == (514_i64)) {
                localized_text_name = c"TEXT_LOW_POWER_MESSAGE_002".as_ptr();
            } else if ((message_id) == (513_i64)) {
                localized_text_name = c"TEXT_LOW_POWER_MESSAGE_003".as_ptr();
            } else {
                if WeaklyEqualityComparableWithUnsafe::not_equal(
                    &(unsafe {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MessagesSent_179))
                            .find_46(&message_id)
                    }),
                    &(unsafe {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MessagesSent_179)).end()
                    }),
                ) {
                    return;
                }
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MessagesSent_179))
                        .insert_34(&message_id)
                });
                localized_text_name = c"TEXT_RA_TUTORIAL_MESSAGE_".as_ptr();
                (unsafe {
                    let mut ___str: Vec<libc::c_char> = message_id
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as libc::c_char)
                        .chain([0])
                        .collect::<Vec<_>>();
                    localized_text_name.append_89(&mut ___str)
                });
            }
            p_msg = localized_text_name.as_ptr();
            (unsafe { Sound_Effect_147((VocType_VOC_INCOMING_MESSAGE as i32)) });
        }
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_MESSAGE;
        new_event.anon_1.Message.Message = p_msg;
        new_event.anon_1.Message.TimeoutSeconds = timeout_seconds;
        new_event.anon_1.Message.MessageType = message_type;
        new_event.anon_1.Message.MessageParam1 = message_id;
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    pub unsafe fn On_Update_Map_Cell(
        mut cell_x: i32,
        mut cell_y: i32,
        mut template_type_name: *const libc::c_char,
    ) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_UPDATE_MAP_CELL;
        new_event.anon_1.UpdateMapCell.CellX = cell_x;
        new_event.anon_1.UpdateMapCell.CellY = cell_y;
        (unsafe {
            strncpy_216(
                new_event.anon_1.UpdateMapCell.TemplateTypeName.as_mut_ptr(),
                template_type_name,
                32_usize,
            )
        });
        new_event.anon_1.UpdateMapCell.TemplateTypeName[(31) as usize] = ('\0' as libc::c_char);
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    pub unsafe fn On_Special_Weapon_Targetting(
        mut player_ptr: *const HouseClass,
        mut weapon_type: SpecialWeaponType,
    ) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_SPECIAL_WEAPON_TARGETTING;
        new_event.anon_1.SpecialWeaponTargetting.Type = (RTTIType_RTTI_SPECIAL as i32);
        new_event.anon_1.SpecialWeaponTargetting.ID = (weapon_type as i32);
        (unsafe {
            let _dll_weapon_type: *mut DllSuperweaponTypeEnum =
                &mut new_event.anon_1.SpecialWeaponTargetting.WeaponType;
            let _weapon_name: *mut libc::c_char =
                new_event.anon_1.SpecialWeaponTargetting.Name.as_mut_ptr();
            DLLExportClass::Convert_Special_Weapon_Type(weapon_type, _dll_weapon_type, _weapon_name)
        });
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    pub unsafe fn On_Ping(mut player_ptr: *const HouseClass, mut coord: u32) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_PING;
        new_event.anon_1.Ping.CoordX = (unsafe { Coord_X_114(coord) });
        new_event.anon_1.Ping.CoordY = (unsafe { Coord_Y_115(coord) });
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    pub unsafe fn On_Game_Over(mut glyphx_Player_id: u64, mut player_wins: bool) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameOver_178)) = true;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SaveTanya_76)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTanyaDead_75));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).CarryOverTimer =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).MissionTimer;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).CarryOverMoney =
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Credits;
        (unsafe { DLLExportClass::Store_Carryover_Objects() });
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_GAME_OVER;
        new_event.GlyphXPlayerID = (glyphx_Player_id as i64);
        new_event.anon_1.GameOver.PlayerWins = player_wins;
        new_event.anon_1.GameOver.AfterScoreMovieName = c"".as_ptr();
        new_event.anon_1.GameOver.Multiplayer = false;
        new_event.anon_1.GameOver.MultiPlayerTotalPlayers = 0;
        (unsafe { DLLExportClass::Calculate_Single_Player_Score(&mut new_event) });
        let mut movie: VQType = if player_wins {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).WinMovie
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).LoseMovie
        };
        if ((movie as i32) > (VQType_VQ_NONE as i32)) && ((movie as i32) < (VQType_VQ_COUNT as i32))
        {
            new_event.anon_1.GameOver.MovieName =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_89))[(movie) as usize];
        } else {
            new_event.anon_1.GameOver.MovieName = c"".as_ptr();
        }
        movie = if player_wins {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).WinMovie2
        } else {
            VQType_VQ_NONE
        };
        if ((movie as i32) > (VQType_VQ_NONE as i32)) && ((movie as i32) < (VQType_VQ_COUNT as i32))
        {
            new_event.anon_1.GameOver.MovieName2 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_89))[(movie) as usize];
        } else {
            new_event.anon_1.GameOver.MovieName2 = c"".as_ptr();
        }
        movie = if player_wins {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).WinMovie3
        } else {
            VQType_VQ_NONE
        };
        if ((movie as i32) > (VQType_VQ_NONE as i32)) && ((movie as i32) < (VQType_VQ_COUNT as i32))
        {
            new_event.anon_1.GameOver.MovieName3 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_89))[(movie) as usize];
        } else {
            new_event.anon_1.GameOver.MovieName3 = c"".as_ptr();
        }
        movie = if player_wins {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).WinMovie4
        } else {
            VQType_VQ_NONE
        };
        if ((movie as i32) > (VQType_VQ_NONE as i32)) && ((movie as i32) < (VQType_VQ_COUNT as i32))
        {
            new_event.anon_1.GameOver.MovieName4 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_89))[(movie) as usize];
        } else {
            new_event.anon_1.GameOver.MovieName4 = c"".as_ptr();
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).IsEndOfGame {
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).ActLike as i32)
                == (HousesType_HOUSE_USSR as i32))
            {
                new_event.anon_1.GameOver.AfterScoreMovieName =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_89))
                        [(VQType_VQ_SOVFINAL) as usize];
            } else {
                new_event.anon_1.GameOver.AfterScoreMovieName =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_89))
                        [(VQType_VQ_ALLYEND) as usize];
            }
        }
        new_event.anon_1.GameOver.SabotagedStructureType = -1_i32;
        new_event.anon_1.GameOver.TimerRemaining = if (unsafe {
            TimerClassStub::Was_Started(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).MissionTimer,
            )
        }) {
            (unsafe {
                TimerClassStub::Value(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                        .MissionTimer,
                )
            })
        } else {
            -1_i32
        };
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    pub unsafe fn On_Multiplayer_Game_Over() {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameOver_178)) = true;
        object_unsafe!(event, EventCallbackStruct);
        event.EventType = EventCallbackType_CALLBACK_EVENT_GAME_OVER;
        let mut player_count: i32 = (unsafe {
            DynamicVectorClass_NodeNameTag_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
            )
        });
        event.anon_1.GameOver.Multiplayer = true;
        event.anon_1.GameOver.MultiPlayerTotalPlayers = player_count;
        {
            let mut player_index: i32 = 0;
            'loop_: while ((player_index) < (player_count)) {
                'for_body: {
                    let mut player_ptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (*(*(unsafe {
                                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_36,
                                    ))
                                    .Players,
                                    player_index,
                                )
                            })))
                            .anon_16
                            .Player
                            .ID,
                        )
                    });
                    if !((player_ptr).is_null()) {
                        let mut player_house: HousesType =
                            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                                .Class)
                                .House;
                        let mut uspoints: i32 = 0;
                        {
                            let mut hous: HousesType = HousesType_HOUSE_SPAIN;
                            'loop_: while ((hous as i32) <= (HousesType_HOUSE_BAD as i32)) {
                                'for_body: {
                                    let mut hows: *mut HouseClass =
                                        (unsafe { HouseClass::As_Pointer(hous) });
                                    if (unsafe {
                                        HouseClass::Is_Ally_5(
                                            &raw const (*(player_ptr).cast_const()),
                                            hous,
                                        )
                                    }) {
                                        uspoints += (*hows).PointTotal;
                                    }
                                }
                                (unsafe {
                                    let _v: *mut HousesType = &mut hous;
                                    operator_post_inc_3(_v, 0)
                                });
                            }
                        }
                        let mut leadership: i32 = (unsafe {
                            let _player_house: HousesType = (*(*player_ptr).Class).House;
                            let _units_lost: i32 = ((*player_ptr).UnitsLost as i32);
                            let _buildings_lost: i32 = ((*player_ptr).BuildingsLost as i32);
                            DLLExportClass::RA_Calculate_Leadership(
                                _player_house,
                                _units_lost,
                                _buildings_lost,
                            )
                        });
                        let mut economy: i32 = (unsafe {
                            let _available_money: i64 = ((unsafe {
                                HouseClass::Available_Money(&raw const (*(player_ptr).cast_const()))
                            }) as i64);
                            let _stolen_buildings_credits: i32 =
                                (*player_ptr).StolenBuildingsCredits;
                            let _harvested_credits: u32 = ((*player_ptr).HarvestedCredits as u32);
                            let _initial_credits: i64 =
                                ((*player_ptr).Control.InitialCredits as i64);
                            DLLExportClass::RA_Calculate_Economy(
                                _available_money,
                                _stolen_buildings_credits,
                                _harvested_credits,
                                _initial_credits,
                            )
                        });
                        let mut total_score: i32 = (unsafe {
                            DLLExportClass::RA_Calculate_Score(uspoints, leadership, economy)
                        });
                        let mut units_killed: i32 = 0;
                        let mut structures_killed: i32 = 0;
                        {
                            let mut house_index: u32 = 0_u32;
                            'loop_: while ((house_index) < (HousesType_HOUSE_COUNT as u32)) {
                                'for_body: {
                                    units_killed = ((units_killed as u32).wrapping_add(
                                        (*player_ptr).UnitsKilled[(house_index) as usize],
                                    )) as i32;
                                    structures_killed = ((structures_killed as u32).wrapping_add(
                                        (*player_ptr).BuildingsKilled[(house_index) as usize],
                                    ))
                                        as i32;
                                }
                                house_index.postfix_inc();
                            }
                        }
                        object_unsafe!(multi_player_data, GameOverMultiPlayerStatsStruct);
                        multi_player_data.GlyphXPlayerID = (unsafe {
                            DLLExportClass::Get_GlyphX_Player_ID((player_ptr).cast_const())
                        });
                        multi_player_data.IsHuman =
                            (((*player_ptr).IsHuman) || ((*player_ptr).WasHuman));
                        multi_player_data.WasHuman = (*player_ptr).WasHuman;
                        multi_player_data.IsWinner = !((*player_ptr).IsDefeated);
                        multi_player_data.Efficiency = economy;
                        multi_player_data.Score = total_score;
                        multi_player_data.ResourcesGathered = (*player_ptr).HarvestedCredits;
                        multi_player_data.TotalUnitsKilled = units_killed;
                        multi_player_data.TotalStructuresKilled = structures_killed;
                        if ((player_index) < (8)) {
                            event.anon_1.GameOver.MultiPlayerPlayersData[(player_index) as usize] =
                                multi_player_data;
                        }
                    }
                }
                player_index.postfix_inc();
            }
        }
        {
            let mut player_index: i32 = player_count;
            'loop_: while ((player_index) < (8)) {
                'for_body: {
                    {
                        let mut __tmp_10 = {
                            ((&mut event.anon_1.GameOver.MultiPlayerPlayersData
                                [(player_index) as usize]
                                as *mut GameOverMultiPlayerStatsStruct)
                                as *mut ::libc::c_void)
                        };
                        let byte_0 = __tmp_10 as *mut u8;
                        for offset in 0..::std::mem::size_of::<GameOverMultiPlayerStatsStruct>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        __tmp_10
                    };
                }
                player_index.postfix_inc();
            }
        }
        event.anon_1.GameOver.MovieName = c"".as_ptr();
        event.anon_1.GameOver.MovieName2 = c"".as_ptr();
        event.anon_1.GameOver.MovieName3 = c"".as_ptr();
        event.anon_1.GameOver.MovieName4 = c"".as_ptr();
        event.anon_1.GameOver.AfterScoreMovieName = c"".as_ptr();
        event.anon_1.GameOver.Leadership = 0;
        event.anon_1.GameOver.Efficiency = 0;
        event.anon_1.GameOver.Score = 0;
        event.anon_1.GameOver.NODKilled = 0;
        event.anon_1.GameOver.GDIKilled = 0;
        event.anon_1.GameOver.CiviliansKilled = 0;
        event.anon_1.GameOver.NODBuildingsDestroyed = 0;
        event.anon_1.GameOver.GDIBuildingsDestroyed = 0;
        event.anon_1.GameOver.CiviliansBuildingsDestroyed = 0;
        event.anon_1.GameOver.RemainingCredits = 0;
        event.anon_1.GameOver.SabotagedStructureType = 0;
        event.anon_1.GameOver.TimerRemaining = -1_i32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (player_count)) {
                'for_body: {
                    let mut player_ptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (*(*(unsafe {
                                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_36,
                                    ))
                                    .Players,
                                    i,
                                )
                            })))
                            .anon_16
                            .Player
                            .ID,
                        )
                    });
                    if !((*player_ptr).IsDefeated) {
                        event.GlyphXPlayerID = (unsafe {
                            DLLExportClass::Get_GlyphX_Player_ID((player_ptr).cast_const())
                        });
                        event.anon_1.GameOver.IsHuman = (*player_ptr).IsHuman;
                        event.anon_1.GameOver.PlayerWins = true;
                        event.anon_1.GameOver.RemainingCredits = (unsafe {
                            HouseClass::Available_Money(&raw const (*(player_ptr).cast_const()))
                        });
                        (unsafe {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176))
                                .unwrap()(&event)
                        });
                    }
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (player_count)) {
                'for_body: {
                    let mut player_ptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (*(*(unsafe {
                                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_36,
                                    ))
                                    .Players,
                                    i,
                                )
                            })))
                            .anon_16
                            .Player
                            .ID,
                        )
                    });
                    if ((*player_ptr).IsHuman) && ((*player_ptr).IsDefeated) {
                        event.GlyphXPlayerID = (unsafe {
                            DLLExportClass::Get_GlyphX_Player_ID((player_ptr).cast_const())
                        });
                        event.anon_1.GameOver.IsHuman = true;
                        event.anon_1.GameOver.PlayerWins = false;
                        event.anon_1.GameOver.RemainingCredits = (unsafe {
                            HouseClass::Available_Money(&raw const (*(player_ptr).cast_const()))
                        });
                        (unsafe {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176))
                                .unwrap()(&event)
                        });
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn On_Achievement(
        mut player_ptr: *const HouseClass,
        mut achievement_type: *const libc::c_char,
        mut achievement_reason: *const libc::c_char,
    ) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_ACHIEVEMENT;
        new_event.anon_1.Achievement.AchievementType = achievement_type;
        new_event.anon_1.Achievement.AchievementReason = achievement_reason;
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    pub unsafe fn On_Center_Camera(
        mut player_ptr: *const HouseClass,
        mut coord_x: i32,
        mut coord_y: i32,
    ) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_CENTER_CAMERA;
        new_event.anon_1.CenterCamera.CoordX = coord_x;
        new_event.anon_1.CenterCamera.CoordY = coord_y;
        new_event.GlyphXPlayerID = 0_i64;
        if !((player_ptr).is_null()) {
            new_event.GlyphXPlayerID =
                (unsafe { DLLExportClass::Get_GlyphX_Player_ID(player_ptr) });
        }
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    pub unsafe fn On_Debug_Output(mut debug_text: *const libc::c_char) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none() {
            return;
        }
        object_unsafe!(new_event, EventCallbackStruct);
        new_event.EventType = EventCallbackType_CALLBACK_EVENT_DEBUG_PRINT;
        new_event.anon_1.DebugPrint.PrintString = debug_text;
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&new_event)
        });
    }
}
impl DLLExportClass {
    pub unsafe fn Force_Human_Team_Wins(mut quitting_player_id: u64) {
        let mut winning_team: i32 = -1_i32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphxPlayerIDs_170))
                        [(i) as usize])
                        != (quitting_player_id))
                    {
                        let mut house_type: HousesType = (*(*(unsafe {
                            DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_36,
                                ))
                                .Players,
                                i,
                            )
                        })))
                        .anon_16
                        .Player
                        .ID;
                        let mut house_class: *mut HouseClass =
                            (unsafe { HouseClass::As_Pointer(house_type) });
                        if ((!(house_class).is_null()) && ((*house_class).IsHuman))
                            && (!((*house_class).IsDefeated))
                        {
                            winning_team = (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerTeamIDs_190,
                            ))[(i) as usize];
                            break 'loop_;
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    let mut house_type: HousesType = (*(*(unsafe {
                        DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                                .Players,
                            i,
                        )
                    })))
                    .anon_16
                    .Player
                    .ID;
                    let mut house_class: *mut HouseClass =
                        (unsafe { HouseClass::As_Pointer(house_type) });
                    if !(house_class).is_null() {
                        (*house_class).IsDefeated = (((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut MPlayerTeamIDs_190,
                        ))[(i) as usize])
                            != (winning_team));
                    }
                }
                i.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_68)) = true;
    }
}
pub unsafe fn CNC_Get_Game_State_241(
    mut state_type: GameStateRequestEnum,
    mut player_id: u64,
    mut buffer_in: *mut u8,
    mut buffer_size: u32,
) -> bool {
    let mut got_state: bool = false;
    'switch: {
        match { (state_type as i32) } {
            __v if __v == (GameStateRequestEnum_GAME_STATE_LAYERS as i32) => {
                got_state =
                    (unsafe { DLLExportClass::Get_Layer_State(player_id, buffer_in, buffer_size) });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_SIDEBAR as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Sidebar_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_PLACEMENT as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Placement_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_DYNAMIC_MAP as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Dynamic_Map_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_SHROUD as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Shroud_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_OCCUPIER as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Occupier_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_PLAYER_INFO as i32) => {
                got_state = (unsafe {
                    DLLExportClass::Get_Player_Info_State(player_id, buffer_in, buffer_size)
                });
                break 'switch;
            }
            __v if __v == (GameStateRequestEnum_GAME_STATE_STATIC_MAP as i32) => {
                if ((buffer_size as usize) < (::std::mem::size_of::<CNCMapDataStruct>())) {
                    got_state = false;
                    break 'switch;
                }
                let mut map_cell_x: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX;
                let mut map_cell_y: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY;
                let mut map_cell_width: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth;
                let mut map_cell_height: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight;
                let mut map_data: *mut CNCMapDataStruct = (buffer_in as *mut CNCMapDataStruct);
                (*map_data).OriginalMapCellX = map_cell_x;
                (*map_data).OriginalMapCellY = map_cell_y;
                (*map_data).OriginalMapCellWidth = map_cell_width;
                (*map_data).OriginalMapCellHeight = map_cell_height;
                if ((map_cell_x) > (0)) {
                    map_cell_x.postfix_dec();
                    map_cell_width.postfix_inc();
                }
                if ((map_cell_width) < (128)) {
                    map_cell_width.postfix_inc();
                }
                if ((map_cell_y) > (0)) {
                    map_cell_y.postfix_dec();
                    map_cell_height.postfix_inc();
                }
                if ((map_cell_height) < (128)) {
                    map_cell_height.postfix_inc();
                }
                (*map_data).MapCellX = map_cell_x;
                (*map_data).MapCellY = map_cell_y;
                (*map_data).MapCellWidth = map_cell_width;
                (*map_data).MapCellHeight = map_cell_height;
                (*map_data).Theater =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).Theater;
                let mut dot_ptr: *mut libc::c_char = (unsafe {
                    strchr_242(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                            .ScenarioName
                            .as_mut_ptr(),
                        (('.' as libc::c_char) as i32),
                    )
                });
                let count: i32 = (if (!((dot_ptr).is_null())) {
                    ((((dot_ptr as usize
                        - (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                            .ScenarioName
                            .as_mut_ptr() as usize)
                        / ::std::mem::size_of::<libc::c_char>()) as i64)
                        as usize)
                } else {
                    ::std::mem::size_of::<[libc::c_char; 512]>()
                } as i32);
                {
                    let mut __tmp_11 =
                        { ((*map_data).ScenarioName.as_mut_ptr() as *mut ::libc::c_void) };
                    let byte_0 = __tmp_11 as *mut u8;
                    for offset in 0..::std::mem::size_of::<[libc::c_char; 512]>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_11
                };
                (unsafe {
                    let ___dest: *mut libc::c_char = (*map_data).ScenarioName.as_mut_ptr();
                    let ___n: usize = ((unsafe {
                        min_164(
                            ((::std::mem::size_of::<[libc::c_char; 512]>() as usize)
                                .wrapping_sub(1_usize) as u64),
                            count,
                        )
                    }) as usize);
                    strncpy_216(
                        ___dest,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                            .ScenarioName
                            .as_mut_ptr())
                        .cast_const(),
                        ___n,
                    )
                });
                let mut cell_index: i32 = 0;
                let mut cell_name: [libc::c_char; 260] = [(0 as libc::c_char); 260];
                let mut icon_number: [libc::c_char; 32] = [(0 as libc::c_char); 32];
                {
                    let mut y: i32 = 0;
                    'loop_: while ((y) < (map_cell_height)) {
                        'for_body: {
                            {
                                let mut x: i32 = 0;
                                'loop_: while ((x) < (map_cell_width)) {
                                    'for_body: {
                                        let mut cell: i16 = (unsafe {
                                            XY_Cell_110(((map_cell_x) + (x)), ((map_cell_y) + (y)))
                                        });
                                        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                            MouseClass::operator_index_30(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_35,
                                                )),
                                                cell,
                                            )
                                        }))
                                            as *mut CellClass);
                                        cell_name[(0) as usize] = (0 as libc::c_char);
                                        let mut icon: i32 = 0;
                                        let mut image_data: *mut ::libc::c_void =
                                            std::ptr::null_mut();
                                        if (unsafe {
                                            CellClass::Get_Template_Info_6(
                                                &raw const (*(cellptr).cast_const()),
                                                cell_name.as_mut_ptr(),
                                                &mut icon,
                                                &mut image_data,
                                            )
                                        }) {
                                            (unsafe {
                                                itoa_139(icon, icon_number.as_mut_ptr(), 10)
                                            });
                                            (unsafe {
                                                strncat_240(
                                                    cell_name.as_mut_ptr(),
                                                    c"_i".as_ptr(),
                                                    32_usize,
                                                )
                                            });
                                            (unsafe {
                                                strncat_240(
                                                    cell_name.as_mut_ptr(),
                                                    (icon_number.as_mut_ptr()).cast_const(),
                                                    32_usize,
                                                )
                                            });
                                            (unsafe {
                                                strncat_240(
                                                    cell_name.as_mut_ptr(),
                                                    c".tga".as_ptr(),
                                                    32_usize,
                                                )
                                            });
                                            let cell_info: *mut CNCStaticCellStruct =
                                                &mut (*map_data).StaticCells
                                                    [(cell_index.postfix_inc()) as usize];
                                            (unsafe {
                                                strncpy_216(
                                                    (*cell_info).TemplateTypeName.as_mut_ptr(),
                                                    (cell_name.as_mut_ptr()).cast_const(),
                                                    32_usize,
                                                )
                                            });
                                            (*cell_info).IconNumber = icon;
                                        }
                                    }
                                    x.postfix_inc();
                                }
                            }
                        }
                        y.postfix_inc();
                    }
                }
                got_state = true;
                break 'switch;
            }
            _ => {
                got_state = false;
                break 'switch;
            }
        }
    };
    return got_state;
}
pub unsafe fn CNC_Handle_Game_Request_243(mut request_type: GameRequestEnum) {
    'switch: {
        match { (request_type as i32) } {
            __v if __v == (GameRequestEnum_INPUT_GAME_MOVIE_DONE as i32) => {
                break 'switch;
            }
            _ => {}
        }
    };
}
pub unsafe fn CNC_Handle_Game_Settings_Request_244(
    mut health_bar_display_mode: i32,
    mut resource_bar_display_mode: i32,
) {
    if !(unsafe { DLLExportClass::Legacy_Render_Enabled() }) {
        return;
    }
    let mut new_hb_mode: RulesClass_eHealthBarDisplayMode =
        ((health_bar_display_mode) as RulesClass_eHealthBarDisplayMode);
    if ((new_hb_mode as i32)
        != ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).HealthBarDisplayMode as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).HealthBarDisplayMode =
            new_hb_mode;
        (unsafe {
            MouseClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                true,
            )
        });
    }
    let mut new_rb_mode: RulesClass_eResourceBarDisplayMode =
        ((resource_bar_display_mode) as RulesClass_eResourceBarDisplayMode);
    if ((new_rb_mode as i32)
        != ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).ResourceBarDisplayMode
            as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_38)).ResourceBarDisplayMode =
            new_rb_mode;
        (unsafe {
            MouseClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                true,
            )
        });
    }
}
pub unsafe fn DLL_Draw_Intercept_245(
    mut shape_number: i32,
    mut x: i32,
    mut y: i32,
    mut width: i32,
    mut height: i32,
    mut flags: i32,
    mut object: *const ObjectClass,
    mut rotation: DirType,
    mut scale: i64,
    mut shape_file_name: *const libc::c_char,
    mut override_owner: libc::c_char,
) {
    (unsafe {
        DLLExportClass::DLL_Draw_Intercept(
            shape_number,
            x,
            y,
            width,
            height,
            flags,
            object,
            rotation,
            scale,
            shape_file_name,
            override_owner,
        )
    });
}
pub unsafe fn DLL_Draw_Pip_Intercept_246(mut object: *const ObjectClass, mut pip: i32) {
    (unsafe { DLLExportClass::DLL_Draw_Pip_Intercept(object, pip) });
}
impl DLLExportClass {
    pub unsafe fn DLL_Draw_Intercept(
        mut shape_number: i32,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        mut flags: i32,
        mut object: *const ObjectClass,
        mut rotation: DirType,
        mut scale: i64,
        mut shape_file_name: *const libc::c_char,
        mut override_owner: libc::c_char,
    ) {
        let new_object: *mut CNCObjectStruct =
            &mut (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)))
                .Objects
                .as_mut_ptr()
                .add(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut TotalObjectCount_172))
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentDrawCount_171)))
                        as usize,
                ));
        {
            let mut __tmp_12 = { ((new_object) as *mut ::libc::c_void) };
            let byte_0 = __tmp_12 as *mut u8;
            for offset in 0..::std::mem::size_of::<CNCObjectStruct>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_12
        };
        (unsafe { DLLExportClass::Convert_Type(object, new_object) });
        if (((*new_object).Type as i32) == (DllObjectTypeEnum_UNKNOWN as i32)) {
            return;
        }
        let mut base_object: *mut CNCObjectStruct = std::ptr::null_mut();
        let mut sub_object: libc::c_char = (0 as libc::c_char);
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentDrawCount_171)))
            {
                'for_body: {
                    let draw_object: *mut CNCObjectStruct =
                        &mut (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)))
                            .Objects
                            .as_mut_ptr()
                            .add(
                                ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TotalObjectCount_172,
                                )) + (i)) as usize,
                            ));
                    if ((((*draw_object).CNCInternalObjectPointer).cast_const())
                        == (object as *const ::libc::c_void))
                    {
                        if (base_object).is_null() {
                            base_object = (draw_object);
                        }
                        sub_object.postfix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        (*new_object).CNCInternalObjectPointer = (object as *mut ::libc::c_void);
        (*new_object).OccupyListLength = 0;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentDrawCount_171)) == (0)) {
            (*new_object).SortOrder =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut ExportLayer_174)) << (29))
                    + ((unsafe { ObjectClass::Sort_Y(&raw const (*object)) }) >> (3)));
        } else {
            (*new_object).SortOrder =
                (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)))
                    .Objects
                    .as_mut_ptr()
                    .add(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalObjectCount_172))
                            as usize,
                    ))
                .SortOrder)
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentDrawCount_171)));
        }
        (unsafe {
            strncpy_216(
                (*new_object).TypeName.as_mut_ptr(),
                ((*(unsafe { (*object).Class_Of() })).IniName.as_mut_ptr()).cast_const(),
                16_usize,
            )
        });
        if !((shape_file_name).is_null()) {
            (unsafe {
                strncpy_216(
                    (*new_object).AssetName.as_mut_ptr(),
                    shape_file_name,
                    16_usize,
                )
            });
        } else {
            (unsafe {
                strncpy_216(
                    (*new_object).AssetName.as_mut_ptr(),
                    (unsafe {
                        ObjectTypeClass::Graphic_Name(
                            &raw const (*(unsafe { (*object).Class_Of() })),
                        )
                    }),
                    16_usize,
                )
            });
        }
        (*new_object).Owner = if (!((base_object).is_null())) {
            (if ((override_owner as i32) != (HousesType_HOUSE_NONE as i32)) {
                override_owner
            } else {
                (*base_object).Owner
            })
        } else {
            ((unsafe { ObjectClass::Owner(&raw const (*object)) }) as libc::c_char)
        };
        let mut owner_house: *mut HouseClass = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    TFixedIHeapClass_HouseClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_49)),
                    )
                }))
            {
                'for_body: {
                    let mut hptr: *mut HouseClass = (unsafe {
                        TFixedIHeapClass_HouseClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_49)),
                            i,
                        )
                    });
                    if (!((hptr).is_null()))
                        && (((*(*hptr).Class).House as i32) == ((*new_object).Owner as i32))
                    {
                        owner_house = hptr;
                        break 'loop_;
                    }
                }
                i.prefix_inc();
            }
        }
        (*new_object).RemapColor = (if (!((owner_house).is_null())) {
            ((*owner_house).RemapColor as i32)
        } else {
            -1_i32
        } as libc::c_char);
        if (base_object).is_null() {
            let root_object: *mut CNCObjectStruct =
                &mut (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)))
                    .Objects
                    .as_mut_ptr()
                    .add(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalObjectCount_172))
                            as usize,
                    ));
            if (((*new_object).Type as i32) == (DllObjectTypeEnum_BUILDING as i32)) {
                let mut building: *mut BuildingClass = (object as *mut BuildingClass);
                if (((*building).BState as i32) == (BStateType_BSTATE_CONSTRUCTION as i32)) {
                    (unsafe {
                        strncat_240(
                            (*new_object).AssetName.as_mut_ptr(),
                            c"MAKE".as_ptr(),
                            16_usize,
                        )
                    });
                }
                let mut building_type: *const BuildingTypeClass = ((*building).Class).cast_const();
                let mut occupy_list: *const i16 =
                    (unsafe { TechnoTypeClass::Occupy_List_3(&raw const (*building_type)) });
                if !(occupy_list).is_null() {
                    'loop_: while (((*occupy_list) as i32) != (32767))
                        && (((*new_object).OccupyListLength) < (36))
                    {
                        (*new_object).OccupyList[((*new_object).OccupyListLength) as usize] =
                            (*occupy_list);
                        (*new_object).OccupyListLength.postfix_inc();
                        occupy_list.postfix_inc();
                    }
                }
            }
            let mut coord: u32 = (unsafe { ObjectClass::Render_Coord(&raw const (*object)) });
            let mut cell: i16 = (unsafe { Coord_Cell_111(coord) });
            let mut dimx: i32 = 0_i32;
            let mut dimy: i32 = 0_i32;
            (unsafe {
                ObjectTypeClass::Dimensions(
                    &raw const (*(unsafe { (*object).Class_Of() })),
                    &mut dimx,
                    &mut dimy,
                )
            });
            (*new_object).PositionX = x;
            (*new_object).PositionY = y;
            (*new_object).Width = width;
            (*new_object).Height = height;
            (*new_object).Altitude = (*object).Height;
            (*new_object).DrawFlags = flags;
            (*new_object).SubObject = (0 as libc::c_char);
            (*new_object).ShapeIndex = (shape_number as u16);
            (*new_object).IsTheaterSpecific =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_67));
            (*new_object).Rotation = (rotation as u8);
            (*new_object).Scale = (scale as i32);
            (*new_object).FlashingFlags = 0_u32;
            (*new_object).Cloak = (if ((*std::cell::LazyCell::force_mut(
                &mut *&raw mut CurrentDrawCount_171,
            )) > (0))
            {
                ((*root_object).Cloak as i32)
            } else {
                (CloakType_UNCLOAKED as i32)
            } as u8);
            (*new_object).VisibleFlags =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut VISIBLE_FLAGS_ALL_0));
            (*new_object).SpiedByFlags = 0_u32;
            (*new_object).IsSelectable = (*(unsafe { (*object).Class_Of() })).IsSelectable;
            (*new_object).IsSelectedMask = (*object).IsSelectedMask;
            (*new_object).MaxStrength = ((*(unsafe { (*object).Class_Of() })).MaxStrength as i16);
            (*new_object).Strength = ((*object).Strength as i16);
            (*new_object).CellX = (if ((*std::cell::LazyCell::force_mut(
                &mut *&raw mut CurrentDrawCount_171,
            )) > (0))
            {
                ((*root_object).CellX as i32)
            } else {
                (unsafe { Cell_X_112(cell) })
            } as u16);
            (*new_object).CellY = (if ((*std::cell::LazyCell::force_mut(
                &mut *&raw mut CurrentDrawCount_171,
            )) > (0))
            {
                ((*root_object).CellY as i32)
            } else {
                (unsafe { Cell_Y_113(cell) })
            } as u16);
            (*new_object).CenterCoordX = ((unsafe {
                Coord_X_114((unsafe { ObjectClass::Center_Coord(&raw const (*object)) }))
            }) as u16);
            (*new_object).CenterCoordY = ((unsafe {
                Coord_Y_115((unsafe { ObjectClass::Center_Coord(&raw const (*object)) }))
            }) as u16);
            (*new_object).DimensionX = (dimx as u8);
            (*new_object).DimensionY = (dimy as u8);
            (*new_object).SimLeptonX = (if ((*std::cell::LazyCell::force_mut(
                &mut *&raw mut CurrentDrawCount_171,
            )) > (0))
            {
                ((*root_object).SimLeptonX as i32)
            } else {
                0
            } as i16);
            (*new_object).SimLeptonY = (if ((*std::cell::LazyCell::force_mut(
                &mut *&raw mut CurrentDrawCount_171,
            )) > (0))
            {
                ((*root_object).SimLeptonY as i32)
            } else {
                0
            } as i16);
            (*new_object).BaseObjectID =
                if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentDrawCount_171))
                    > (0))
                    && (((*root_object).Type as i32) != (DllObjectTypeEnum_BUILDING as i32)))
                    && (((*root_object).Type as i32) != (DllObjectTypeEnum_VESSEL as i32)))
                {
                    (*root_object).ID
                } else {
                    0
                };
            (*new_object).BaseObjectType =
                if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentDrawCount_171))
                    > (0))
                    && (((*root_object).Type as i32) != (DllObjectTypeEnum_BUILDING as i32)))
                    && (((*root_object).Type as i32) != (DllObjectTypeEnum_VESSEL as i32)))
                {
                    (*root_object).Type
                } else {
                    DllObjectTypeEnum_UNKNOWN
                };
            (*new_object).NumLines = 0;
            (*new_object).RecentlyCreated = (*object).IsRecentlyCreated;
            (*new_object).NumPips = 0;
            (*new_object).MaxPips = 0;
            (*new_object).CanDemolish = (unsafe { (*object).Can_Demolish() });
            (*new_object).CanDemolishUnit = (unsafe { (*object).Can_Demolish_Unit() });
            (*new_object).CanRepair = (unsafe { (*object).Can_Repair() });
            {
                let mut __tmp_13 = { ((*new_object).CanMove.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_13 as *mut u8;
                for offset in 0..::std::mem::size_of::<[bool; 32]>() {
                    *byte_0.offset(offset as isize) = (false as i32) as u8;
                }
                __tmp_13
            };
            {
                let mut __tmp_14 = { ((*new_object).CanFire.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_14 as *mut u8;
                for offset in 0..::std::mem::size_of::<[bool; 32]>() {
                    *byte_0.offset(offset as isize) = (false as i32) as u8;
                }
                __tmp_14
            };
            {
                let mut __tmp_15 =
                    { ((*new_object).ActionWithSelected.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_15 as *mut u8;
                for offset in 0..::std::mem::size_of::<[DllActionTypeEnum; 32]>() {
                    *byte_0.offset(offset as isize) = (DllActionTypeEnum_DAT_NONE as i32) as u8;
                }
                __tmp_15
            };
            let mut old_player_ptr: *mut HouseClass =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34));
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TFixedIHeapClass_HouseClass_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_49)),
                        )
                    }))
                {
                    'for_body: {
                        let mut hptr: *mut HouseClass = (unsafe {
                            TFixedIHeapClass_HouseClass_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Houses_49,
                                )),
                                i,
                            )
                        });
                        if ((!((hptr).is_null())) && ((*hptr).IsActive)) && ((*hptr).IsHuman) {
                            let mut house: HousesType = (*(*hptr).Class).House;
                            let selected_objects: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Raw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_58,
                                    )),
                                    (house as i32),
                                )
                            });
                            if ((unsafe {
                                DynamicVectorClass_ObjectClass_ptr_::Count(
                                    &raw const (*selected_objects),
                                )
                            }) > (0))
                            {
                                (unsafe { DLLExportClass::Logic_Switch_Player_Context_72(hptr) });
                                (unsafe {
                                    let _type_: ActionType = (unsafe {
                                        Best_Object_Action_149(selected_objects, object)
                                    });
                                    let _object: *mut ObjectClass = if ((unsafe {
                                        DynamicVectorClass_ObjectClass_ptr_::Count(
                                            &raw const (*selected_objects),
                                        )
                                    }) == (1))
                                    {
                                        (*(unsafe {
                                            DynamicVectorClass_ObjectClass_ptr_::operator_index_6(
                                                &raw mut (*selected_objects),
                                                0,
                                            )
                                        }))
                                    } else {
                                        std::ptr::null_mut()
                                    };
                                    let _target: i32 =
                                        (unsafe { ObjectClass::As_Target(&raw const (*object)) });
                                    DLLExportClass::Convert_Action_Type(
                                        _type_,
                                        _object,
                                        _target,
                                        &mut (*new_object).ActionWithSelected[(house) as usize],
                                    )
                                });
                            }
                        }
                    }
                    i.prefix_inc();
                }
            }
            (unsafe { DLLExportClass::Logic_Switch_Player_Context_72(old_player_ptr) });
            let mut what_is_object: RTTIType =
                (unsafe { ObjectClass::What_Am_I(&raw const (*object)) });
            (*new_object).IsRepairing = false;
            (*new_object).IsDumping = false;
            (*new_object).IsALoaner = false;
            (*new_object).IsFactory = false;
            (*new_object).IsPrimaryFactory = false;
            (*new_object).IsNominal = false;
            (*new_object).IsDog = false;
            (*new_object).IsIronCurtain = false;
            (*new_object).IsAntiGround = false;
            (*new_object).IsAntiAircraft = false;
            (*new_object).IsSubSurface = false;
            (*new_object).IsFake = false;
            (*new_object).ProductionAssetName[(0) as usize] = ('\0' as libc::c_char);
            (*new_object).OverrideDisplayName =
                (&[(0 as libc::c_char), (0 as libc::c_char)]).as_ptr();
            let mut is_building: bool =
                ((what_is_object as i32) == (RTTIType_RTTI_BUILDING as i32));
            if is_building {
                let mut building: *const BuildingClass = (object as *const BuildingClass);
                (*new_object).IsRepairing = (*building).IsRepairing;
                (*new_object).IsFactory = (unsafe {
                    BuildingTypeClass::Is_Factory(&raw const (*((*building).Class).cast_const()))
                });
                (*new_object).IsPrimaryFactory = (*building).IsLeader;
                (*new_object).IsFake = (*(*building).Class).IsFake;
            }
            if (unsafe { ObjectClass::Is_Techno(&raw const (*object)) }) {
                let mut techno_object: *const TechnoClass = (object as *const TechnoClass);
                let mut ttype: *const TechnoTypeClass =
                    (unsafe { TechnoClass::Techno_Type_Class(&raw const (*techno_object)) })
                        .cast_const();
                (*new_object).MaxSpeed = ((*ttype).MaxSpeed as u8);
                (*new_object).IsALoaner = (*techno_object).IsALoaner;
                (*new_object).IsNominal = (*ttype).IsNominal;
                (*new_object).MaxPips = (unsafe { TechnoTypeClass::Max_Pips(&raw const (*ttype)) });
                (*new_object).IsAntiGround = ((!(((*ttype).PrimaryWeapon).is_null()))
                    && (!(((*(*ttype).PrimaryWeapon).Bullet).is_null())))
                    && ((*(*(*ttype).PrimaryWeapon).Bullet).IsAntiGround);
                (*new_object).IsAntiAircraft = ((!(((*ttype).PrimaryWeapon).is_null()))
                    && (!(((*(*ttype).PrimaryWeapon).Bullet).is_null())))
                    && ((*(*(*ttype).PrimaryWeapon).Bullet).IsAntiAircraft);
                (*new_object).IsSubSurface = ((!(((*ttype).PrimaryWeapon).is_null()))
                    && (!(((*(*ttype).PrimaryWeapon).Bullet).is_null())))
                    && ((*(*(*ttype).PrimaryWeapon).Bullet).IsSubSurface);
                (*new_object).IsIronCurtain = (((*techno_object).IronCurtainCountDown) > (0));
                let mut full_name: i32 =
                    (unsafe { TechnoClass::Full_Name(&raw const (*techno_object)) });
                if ((full_name) < (0)) {
                    (*new_object).OverrideDisplayName = (unsafe { Text_String_124(full_name) });
                }
                let mut old_player_ptr: *mut HouseClass =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34));
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i)
                        < (unsafe {
                            TFixedIHeapClass_HouseClass_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Houses_49,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut hptr: *mut HouseClass = (unsafe {
                                TFixedIHeapClass_HouseClass_::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_49,
                                    )),
                                    i,
                                )
                            });
                            if ((!((hptr).is_null())) && ((*hptr).IsActive)) && ((*hptr).IsHuman) {
                                (unsafe { DLLExportClass::Logic_Switch_Player_Context_72(hptr) });
                                let mut house: HousesType = (*(*hptr).Class).House;
                                (*new_object).CanMove[(house) as usize] =
                                    (unsafe { (*techno_object).Can_Player_Move() });
                                (*new_object).CanFire[(house) as usize] =
                                    (unsafe { (*techno_object).Can_Player_Fire() });
                            }
                        }
                        i.prefix_inc();
                    }
                }
                (unsafe { DLLExportClass::Logic_Switch_Player_Context_72(old_player_ptr) });
            }
            (*new_object).ControlGroup = ((-1_i32) as u8);
            (*new_object).IsInFormation = false;
            (*new_object).CanPlaceBombs = false;
            if (unsafe { ObjectClass::Is_Foot(&raw const (*object)) }) {
                let mut foot: *const FootClass = (object as *const FootClass);
                (*new_object).ControlGroup = (*foot).Group;
                (*new_object).IsInFormation = (((*foot).XFormOffset as u64) != (2147483648_u64));
            }
            let mut is_infantry: bool =
                ((what_is_object as i32) == (RTTIType_RTTI_INFANTRY as i32));
            if is_infantry {
                let mut infantry: *const InfantryClass = (object as *const InfantryClass);
                (*new_object).IsDog = (*(*infantry).Class).IsDog;
                (*new_object).CanPlaceBombs = (*(*infantry).Class).IsBomber;
            }
            (*new_object).CanHarvest = false;
            let mut is_unit: bool = ((what_is_object as i32) == (RTTIType_RTTI_UNIT as i32));
            if is_unit {
                let mut unit: *const UnitClass = (object as *const UnitClass);
                if (((*(*unit).Class).Type as i32) == (UnitType_UNIT_HARVESTER as i32)) {
                    (*new_object).CanHarvest = true;
                }
                (*new_object).IsDumping = (*unit).IsDumping;
            }
            (*new_object).IsFixedWingedAircraft = false;
            let mut is_aircraft: bool =
                ((what_is_object as i32) == (RTTIType_RTTI_AIRCRAFT as i32));
            if is_aircraft {
                let mut aircraft: *const AircraftClass = (object as *const AircraftClass);
                (*new_object).IsFixedWingedAircraft = (*(*aircraft).Class).IsFixedWing;
            }
            'switch: {
                match { (what_is_object as i32) } {
                    __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                        || __v == (RTTIType_RTTI_INFANTRYTYPE as i32)
                        || __v == (RTTIType_RTTI_UNIT as i32)
                        || __v == (RTTIType_RTTI_UNITTYPE as i32)
                        || __v == (RTTIType_RTTI_AIRCRAFT as i32)
                        || __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32)
                        || __v == (RTTIType_RTTI_BUILDING as i32)
                        || __v == (RTTIType_RTTI_BUILDINGTYPE as i32)
                        || __v == (RTTIType_RTTI_VESSEL as i32)
                        || __v == (RTTIType_RTTI_VESSELTYPE as i32) =>
                    {
                        {
                            let mut techno_object: *const TechnoClass =
                                (object as *const TechnoClass);
                            (*new_object).FlashingFlags = (unsafe {
                                TechnoClass::Get_Flashing_Flags(&raw const (*techno_object))
                            });
                            (*new_object).Cloak = (*techno_object).Cloak;
                            (*new_object).SpiedByFlags =
                                (unsafe { TechnoClass::Spied_By(&raw const (*techno_object)) });
                            if (*(unsafe {
                                TechnoClass::Techno_Type_Class(&raw const (*techno_object))
                            }))
                            .IsInvisible
                            {
                                let mut owner: *mut HouseClass = (unsafe {
                                    HouseClass::As_Pointer(
                                        (unsafe { ObjectClass::Owner(&raw const (*object)) }),
                                    )
                                });
                                if !((owner).is_null()) {
                                    {
                                        let mut i: i32 = 0;
                                        'loop_: while ((i)
                                            < (unsafe {
                                                TFixedIHeapClass_HouseClass_::Count(
                                                    &raw const (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Houses_49,
                                                    )),
                                                )
                                            }))
                                        {
                                            'for_body: {
                                                let mut hptr: *mut HouseClass = (unsafe {
                                                    TFixedIHeapClass_HouseClass_::Ptr(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Houses_49,
                                                        )),
                                                        i,
                                                    )
                                                });
                                                if ((!((hptr).is_null())) && ((*hptr).IsActive))
                                                    && (!(unsafe {
                                                        HouseClass::Is_Ally_4(
                                                            &raw const (*(owner).cast_const()),
                                                            (hptr).cast_const(),
                                                        )
                                                    }))
                                                {
                                                    (*new_object).VisibleFlags &= (!((1)
                                                        << ((*(*hptr).Class).House as i32))
                                                        as u32);
                                                }
                                            }
                                            i.prefix_inc();
                                        }
                                    }
                                }
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_ANIM as i32)
                        || __v == (RTTIType_RTTI_ANIMTYPE as i32) =>
                    {
                        {
                            let mut anim_object: *const AnimClass = (object as *const AnimClass);
                            (*new_object).Owner = ((*anim_object).OwnerHouse as libc::c_char);
                            (*new_object).RemapColor = (-1_i32 as libc::c_char);
                            (*new_object).VisibleFlags = (unsafe {
                                ObjectClass::Get_Visible_Flags(&raw const (*anim_object))
                            });
                            let anim_type: *const AnimTypeClass =
                                (unsafe { (*anim_object).Class_Of() });
                            if !(((*anim_type).VirtualName.as_ptr()).is_null()) {
                                (unsafe {
                                    strncpy_216(
                                        (*new_object).AssetName.as_mut_ptr(),
                                        (*anim_type).VirtualName.as_ptr(),
                                        16_usize,
                                    )
                                });
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_TERRAIN as i32)
                        || __v == (RTTIType_RTTI_TERRAINTYPE as i32) =>
                    {
                        {
                            if ((libc::strncmp(
                                ((*new_object).AssetName.as_mut_ptr()).cast_const(),
                                c"MINE".as_ptr(),
                                16_usize,
                            )) == (0))
                            {
                                (unsafe {
                                    strncpy_216(
                                        (*new_object).AssetName.as_mut_ptr(),
                                        c"OREMINE".as_ptr(),
                                        16_usize,
                                    )
                                });
                            }
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        } else {
            (*new_object).MaxStrength = 0_i16;
            (*new_object).MaxSpeed = 0_u8;
            (*new_object).Strength = 0_i16;
            (*new_object).CellX = (*base_object).CellX;
            (*new_object).CellY = (*base_object).CellY;
            (*new_object).CenterCoordX = (*base_object).CenterCoordX;
            (*new_object).CenterCoordY = (*base_object).CenterCoordY;
            (*new_object).DimensionX = (*base_object).DimensionX;
            (*new_object).DimensionY = (*base_object).DimensionY;
            (*new_object).IsSelectable = false;
            (*new_object).IsSelectedMask = 0_u32;
            (*new_object).SimLeptonX = (*base_object).SimLeptonX;
            (*new_object).SimLeptonY = (*base_object).SimLeptonY;
            (*new_object).PositionX = x;
            (*new_object).PositionY = y;
            (*new_object).Width = width;
            (*new_object).Height = height;
            (*new_object).Altitude = (*base_object).Altitude;
            (*new_object).DrawFlags = flags;
            (*new_object).ShapeIndex = (shape_number as u16);
            (*new_object).IsTheaterSpecific =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_67));
            (*new_object).Rotation = (rotation as u8);
            (*new_object).Scale = (scale as i32);
            (*new_object).SubObject = sub_object;
            (*new_object).BaseObjectID = (*base_object).ID;
            (*new_object).BaseObjectType = (*base_object).Type;
            (*new_object).FlashingFlags = (*base_object).FlashingFlags;
            (*new_object).Cloak = (*base_object).Cloak;
            (*new_object).OccupyListLength = 0;
            (*new_object).NumPips = 0;
            (*new_object).MaxPips = 0;
            (*new_object).NumLines = 0;
            (*new_object).IsRepairing = false;
            (*new_object).IsDumping = false;
            (*new_object).IsALoaner = (*base_object).IsALoaner;
            (*new_object).CanDemolish = (*base_object).CanDemolish;
            (*new_object).CanDemolishUnit = (*base_object).CanDemolishUnit;
            (*new_object).CanRepair = (*base_object).CanRepair;
            (*new_object).RecentlyCreated = (*base_object).RecentlyCreated;
            (*new_object).IsFactory = (*base_object).IsFactory;
            (*new_object).IsPrimaryFactory = (*base_object).IsPrimaryFactory;
            (*new_object).IsAntiGround = (*base_object).IsAntiGround;
            (*new_object).IsAntiAircraft = (*base_object).IsAntiAircraft;
            (*new_object).IsSubSurface = (*base_object).IsSubSurface;
            (*new_object).IsNominal = (*base_object).IsNominal;
            (*new_object).IsDog = (*base_object).IsDog;
            (*new_object).IsIronCurtain = (*base_object).IsIronCurtain;
            (*new_object).IsInFormation = false;
            (*new_object).CanHarvest = (*base_object).CanHarvest;
            (*new_object).CanPlaceBombs = (*base_object).CanPlaceBombs;
            (*new_object).ControlGroup = (*base_object).ControlGroup;
            (*new_object).VisibleFlags = (*base_object).VisibleFlags;
            (*new_object).SpiedByFlags = (*base_object).SpiedByFlags;
            (*new_object).IsFixedWingedAircraft = (*base_object).IsFixedWingedAircraft;
            (*new_object).IsFake = (*base_object).IsFake;
            (*new_object).ProductionAssetName[(0) as usize] = ('\0' as libc::c_char);
            (*new_object).OverrideDisplayName =
                (&[(0 as libc::c_char), (0 as libc::c_char)]).as_ptr();
            {
                let mut __tmp_16 = { ((*new_object).CanMove.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_16 as *mut u8;
                for offset in 0..::std::mem::size_of::<[bool; 32]>() {
                    *byte_0.offset(offset as isize) = (false as i32) as u8;
                }
                __tmp_16
            };
            {
                let mut __tmp_17 = { ((*new_object).CanFire.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_17 as *mut u8;
                for offset in 0..::std::mem::size_of::<[bool; 32]>() {
                    *byte_0.offset(offset as isize) = (false as i32) as u8;
                }
                __tmp_17
            };
            {
                let mut __tmp_18 =
                    { ((*new_object).ActionWithSelected.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_18 as *mut u8;
                for offset in 0..::std::mem::size_of::<[DllActionTypeEnum; 32]>() {
                    *byte_0.offset(offset as isize) = (DllActionTypeEnum_DAT_NONE as i32) as u8;
                }
                __tmp_18
            };
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentDrawCount_171)).postfix_inc();
    }
}
impl DLLExportClass {
    pub unsafe fn DLL_Draw_Pip_Intercept(mut object: *const ObjectClass, mut pip: i32) {
        let mut base_object: *mut CNCObjectStruct = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentDrawCount_171)))
            {
                'for_body: {
                    let draw_object: *mut CNCObjectStruct =
                        &mut (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)))
                            .Objects
                            .as_mut_ptr()
                            .add(
                                ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TotalObjectCount_172,
                                )) + (i)) as usize,
                            ));
                    if ((((*draw_object).CNCInternalObjectPointer).cast_const())
                        == (object as *const ::libc::c_void))
                    {
                        base_object = (draw_object);
                        break 'loop_;
                    }
                }
                i.prefix_inc();
            }
        }
        if (!((base_object).is_null())) && (((*base_object).NumPips) < (18)) {
            (*base_object).Pips[((*base_object).NumPips) as usize] = pip;
            (*base_object).NumPips.postfix_inc();
            (*base_object).MaxPips = (unsafe {
                let _a: i32 = (*base_object).MaxPips;
                let _b: i32 = (*base_object).NumPips;
                max_166(_a, _b)
            });
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Get_Layer_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        player_id;
        let mut got_state: bool = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)) =
            (buffer_in as *mut CNCObjectListStruct);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalObjectCount_172)) = 0;
        let mut map_cell_x: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX;
        let mut map_cell_y: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SortOrder_173)) = 0;
        {
            let mut layer: i32 = 0;
            'loop_: while ((layer) < (4)) {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExportLayer_174)) = layer;
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                MouseClass_LayerStruct::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_35,
                                    ))
                                    .Layer[(layer) as usize],
                                )
                            }))
                        {
                            'for_body: {
                                let mut object: *mut ObjectClass = (unsafe {
                                    MouseClass_LayerStruct::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        ))
                                        .Layer[(layer) as usize],
                                        index,
                                    )
                                });
                                if (*object).IsActive {
                                    let mut memory_needed: u32 =
                                        (::std::mem::size_of::<CNCObjectListStruct>() as u32);
                                    memory_needed = ((memory_needed as usize).wrapping_add(
                                        (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut TotalObjectCount_172,
                                        )) + (10))
                                            as usize)
                                            .wrapping_mul(
                                                (::std::mem::size_of::<CNCObjectStruct>() as usize),
                                            ),
                                    )) as u32;
                                    if ((memory_needed) >= (buffer_size)) {
                                        return false;
                                    }
                                    if (unsafe {
                                        ObjectClass::Is_Techno(&raw const (*(object).cast_const()))
                                    }) {
                                        let mut techno_object: *mut TechnoClass =
                                            (object as *mut TechnoClass);
                                        let mut contact_object: *mut TechnoClass = if (unsafe {
                                            TechnoClass::In_Radio_Contact(
                                                &raw const (*(techno_object).cast_const()),
                                            )
                                        }) {
                                            (unsafe {
                                                TechnoClass::Contact_With_Whom(
                                                    &raw const (*(techno_object).cast_const()),
                                                )
                                            })
                                        } else {
                                            std::ptr::null_mut()
                                        };
                                        if ((((((unsafe {
                                            ObjectClass::What_Am_I(
                                                &raw const (*(object).cast_const()),
                                            )
                                        })
                                            as i32)
                                            != (RTTIType_RTTI_BUILDING as i32))
                                            && (!((contact_object).is_null())))
                                            && (((unsafe {
                                                ObjectClass::What_Am_I(&raw const (*contact_object))
                                            })
                                                as i32)
                                                == (RTTIType_RTTI_BUILDING as i32)))
                                            && ((*contact_object).IsTethered))
                                            && (unsafe {
                                                BuildingClass::operator_eq(
                                                    &raw const (*(contact_object
                                                        as *mut BuildingClass)),
                                                    StructType_STRUCT_WEAP,
                                                )
                                            })
                                        {
                                            break 'for_body;
                                        }
                                        if ((((!((contact_object).is_null()))
                                            && (((unsafe {
                                                ObjectClass::What_Am_I(&raw const (*contact_object))
                                            })
                                                as i32)
                                                == (RTTIType_RTTI_VESSEL as i32)))
                                            && (!(unsafe {
                                                TechnoClass::Is_Door_Closed(
                                                    &raw const (*(contact_object).cast_const()),
                                                )
                                            })))
                                            && ((*contact_object).IsTethered))
                                            && (!((*techno_object).IsInLimbo))
                                        {
                                            break 'for_body;
                                        }
                                    }
                                    if ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Debug_Map_79,
                                    )) || (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Debug_Unshroud_80,
                                    ))) || (((*object).IsDown) && (!((*object).IsInLimbo)))
                                    {
                                        let mut x: i32 = 0_i32;
                                        let mut y: i32 = 0_i32;
                                        (unsafe {
                                            MouseClass::Coord_To_Pixel_4(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_35,
                                                )),
                                                (unsafe {
                                                    ObjectClass::Render_Coord(
                                                        &raw const (*(object).cast_const()),
                                                    )
                                                }),
                                                &mut x,
                                                &mut y,
                                            )
                                        });
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentDrawCount_171,
                                        )) = 0;
                                        (unsafe {
                                            ObjectClass::Draw_It(
                                                &raw mut (*object),
                                                x,
                                                y,
                                                (WindowNumberType_WINDOW_VIRTUAL as i32),
                                            )
                                        });
                                        if (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_36,
                                        ))
                                        .Type as i32)
                                            != (GameEnum_GAME_NORMAL as i32))
                                            && ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentDrawCount_171,
                                            )) > (0))
                                        {
                                            let root_object: *mut CNCObjectStruct =
                                                &mut (*(*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut ObjectList_175,
                                                )))
                                                .Objects
                                                .as_mut_ptr()
                                                .add(
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut TotalObjectCount_172,
                                                    ))
                                                        as usize,
                                                ));
                                            if (*root_object).IsFactory {
                                                let mut building: *mut BuildingClass =
                                                    ((*root_object).CNCInternalObjectPointer
                                                        as *mut BuildingClass);
                                                let mut factory: *mut FactoryClass = if (*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const (*building).House,
                                                    )
                                                }))
                                                .IsHuman
                                                {
                                                    (unsafe {
                                                        let _type_: RTTIType =
                                                            (*(*building).Class).ToBuild;
                                                        HouseClass::Fetch_Factory(
                                                            &raw const (*(unsafe {
                                                                CCPtr_HouseClass_::operator_arrow(
                                                                    &raw const (*building).House,
                                                                )
                                                            })
                                                            .cast_const()),
                                                            _type_,
                                                        )
                                                    })
                                                } else {
                                                    (*building).Factory
                                                };
                                                if !((factory).is_null()) {
                                                    {
                                                        let mut i: i32 =
                                                            ((*std::cell::LazyCell::force_mut(
                                                                &mut *&raw mut CurrentDrawCount_171,
                                                            )) - (1));
                                                        'loop_: while ((i) > (0)) {
                                                            'for_body: {
                                                                let base_object : *mut CNCObjectStruct = & mut ( * ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)) ) . Objects .as_mut_ptr() .add ( ( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalObjectCount_172)) ) + ( i ) ) ) as usize ) ) ;
                                                                if ((*base_object).SubObject != 0) {
                                                                    break 'for_body;
                                                                }
                                                                (unsafe {
                                                                    strncpy_216(
                                                                        (*root_object)
                                                                            .ProductionAssetName
                                                                            .as_mut_ptr(),
                                                                        ((*base_object)
                                                                            .TypeName
                                                                            .as_mut_ptr())
                                                                        .cast_const(),
                                                                        16_usize,
                                                                    )
                                                                });
                                                                let mut production_object : *mut ::libc::c_void = ( * base_object ) . CNCInternalObjectPointer ;
                                                                let mut new_draw_count: i32 = i;
                                                                {
                                                                    let mut j: i32 = ((i) + (1));
                                                                    'loop_: while ( ( j ) < ( (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentDrawCount_171)) ) ) { 'for_body: { let cnc_object : *mut CNCObjectStruct = & mut ( * ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)) ) . Objects .as_mut_ptr() .add ( ( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalObjectCount_172)) ) + ( j ) ) ) as usize ) ) ;
;
;
if ( ( ( * cnc_object ) . CNCInternalObjectPointer ) != ( production_object ) ) { { let mut __tmp_19 = { ( ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)) ) . Objects .as_mut_ptr() . offset ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalObjectCount_172)) ) as isize ) . offset ( ( new_draw_count ) as isize ) as *mut ::libc::c_void )  };let mut __tmp_20 = { ( ( cnc_object ) as *const ::libc::c_void )  }; if ::std::mem::size_of::<CNCObjectStruct>()  != 0 {
        ::std::ptr::copy_nonoverlapping(__tmp_20 , __tmp_19 , ::std::mem::size_of::<CNCObjectStruct>() )
    }
    __tmp_19  } ;
new_draw_count .postfix_inc() ;
} } j .prefix_inc() ;
}
                                                                }
                                                                {
                                                                    let mut __tmp_21 = {
                                                                        ( ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)) ) . Objects .as_mut_ptr() . offset ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalObjectCount_172)) ) as isize ) . offset ( ( new_draw_count ) as isize ) as *mut ::libc::c_void )
                                                                    };
                                                                    let byte_0 =
                                                                        __tmp_21 as *mut u8;
                                                                    for offset in 0..( ( ( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentDrawCount_171)) ) - ( new_draw_count ) ) ) as usize ) ) . wrapping_mul ( ( ::std::mem::size_of::<CNCObjectStruct>() as usize ) )  {
        *byte_0.offset(offset as isize) = 0  as u8;
    }
                                                                    __tmp_21
                                                                };
                                                                (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentDrawCount_171)) = new_draw_count ;
                                                                break 'loop_;
                                                            }
                                                            i.prefix_dec();
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        {
                                            let mut i: i32 = 1;
                                            'loop_: while ((i)
                                                < (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentDrawCount_171,
                                                )))
                                            {
                                                'for_body: {
                                                    let sub_object : *mut CNCObjectStruct = & mut ( * ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)) ) . Objects .as_mut_ptr() .add ( ( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalObjectCount_172)) ) + ( i ) ) ) as usize ) ) ;
                                                    if !((*sub_object).SubObject != 0) {
                                                        break 'for_body;
                                                    };
                                                    if ((((*sub_object).DrawFlags)
                                                        & (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut shadow_flags_248,
                                                        )))
                                                        == (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut shadow_flags_248,
                                                        )))
                                                        || ((libc::strncmp(
                                                            ((*sub_object).AssetName.as_mut_ptr())
                                                                .cast_const(),
                                                            c"WAKE".as_ptr(),
                                                            16_usize,
                                                        )) == (0))
                                                    {
                                                        if ((libc::strncmp(
                                                            ((*sub_object).AssetName.as_mut_ptr())
                                                                .cast_const(),
                                                            c"RROTOR".as_ptr(),
                                                            16_usize,
                                                        )) != (0))
                                                            && ((libc::strncmp(
                                                                ((*sub_object)
                                                                    .AssetName
                                                                    .as_mut_ptr())
                                                                .cast_const(),
                                                                c"LROTOR".as_ptr(),
                                                                16_usize,
                                                            )) != (0))
                                                        {
                                                            {
                                                                let mut j: i32 = ((i) - (1));
                                                                'loop_: while ((j) >= (0)) {
                                                                    'for_body: {
                                                                        let base_object : *mut CNCObjectStruct = & mut ( * ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175)) ) . Objects .as_mut_ptr() .add ( ( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalObjectCount_172)) ) + ( j ) ) ) as usize ) ) ;
                                                                        if ( ! ( ( ( * base_object ) . SubObject != 0 ) ) ) && ( ( ( ( ( * base_object ) . CNCInternalObjectPointer ) == ( ( * sub_object ) . CNCInternalObjectPointer ) ) ) ) { let mut sort_order : i32 = ( * base_object ) . SortOrder ;
;
;
( * base_object ) . SortOrder = ( * sub_object ) . SortOrder ;
( * sub_object ) . SortOrder = sort_order ;
break 'loop_ ;
}
                                                                    }
                                                                    j.prefix_dec();
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                i.prefix_inc();
                                            }
                                        }
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut TotalObjectCount_172,
                                        )) += (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentDrawCount_171,
                                        ));
                                    }
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                layer.postfix_inc();
            }
        }
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175))).Count =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalObjectCount_172));
        if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectList_175))).Count != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _export_count_247)).postfix_inc();
            return true;
        }
        return false;
    }
}
static mut _export_count_247: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut shadow_flags_248: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    ((ShapeFlagsStub_SHAPE_PREDATOR as i32) | (ShapeFlagsStub_SHAPE_FADING as i32))
});
impl DLLExportClass {
    pub unsafe fn Convert_Type(mut object: *const ObjectClass, object_out: *mut CNCObjectStruct) {
        (*object_out).Type = DllObjectTypeEnum_UNKNOWN;
        (*object_out).ID = -1_i32;
        if (object).is_null() {
            return;
        }
        let mut type_: RTTIType = (unsafe { ObjectClass::What_Am_I(&raw const (*object)) });
        'switch: {
            match { (type_ as i32) } {
                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_VESSEL;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_VesselClass_::ID(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_55)),
                            (object as *mut VesselClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_INFANTRY;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_InfantryClass_::ID(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_50)),
                            (object as *mut InfantryClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_UNIT;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_UnitClass_::ID(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                            (object as *mut UnitClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_AIRCRAFT;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_AircraftClass_::ID(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_44)),
                            (object as *mut AircraftClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_BUILDING;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_BuildingClass_::ID(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_46)),
                            (object as *mut BuildingClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BULLET as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_BULLET;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_BulletClass_::ID(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_47)),
                            (object as *mut BulletClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_ANIM;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_AnimClass_::ID(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_45)),
                            (object as *mut AnimClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_SMUDGE as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_SMUDGE;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_SmudgeClass_::ID(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_52)),
                            (object as *mut SmudgeClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                    (*object_out).Type = DllObjectTypeEnum_TERRAIN;
                    (*object_out).ID = (unsafe {
                        TFixedIHeapClass_TerrainClass_::ID(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_53)),
                            (object as *mut TerrainClass),
                        )
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
}
pub unsafe fn CNC_Handle_Input_249(
    mut input_event: InputRequestEnum,
    mut special_key_flags: u8,
    mut player_id: u64,
    mut x1: i32,
    mut y1: i32,
    mut x2: i32,
    mut y2: i32,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (input_event as i32) } {
            __v if __v == (InputRequestEnum_INPUT_REQUEST_SPECIAL_KEYS as i32) => {
                (unsafe { DLLExportClass::Set_Special_Key_Flags(special_key_flags) });
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_MOVE as i32) => {
                if !(unsafe { DLLExportClass::Legacy_Render_Enabled() }) {
                    break 'switch;
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_186)) = x1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_187)) = y1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQX = x1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQY = y1;
                let mut coord: u32 = (unsafe {
                    MouseClass::Pixel_To_Coord(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        x1,
                        y1,
                    )
                });
                let mut cell: i16 = (unsafe { Coord_Cell_111(coord) });
                if (coord != 0) {
                    if ((cell as i32)
                        != ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).ZoneCell))
                    {
                        (unsafe {
                            MouseClass::Set_Cursor_Pos_9(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                                cell,
                            )
                        });
                    }
                }
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_LEFT_CLICK as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_186)) = x1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_187)) = y1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQX = x1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQY = y1;
                let mut key: KeyNumType = (((KeyNumType_KN_LMOUSE as i32)
                    | (KeyNumType_KN_RLSE_BIT as i32))
                    as KeyNumType);
                if ((unsafe {
                    MouseClass::Pixel_To_Coord(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        x1,
                        y1,
                    )
                }) != 0)
                {
                    (unsafe {
                        GadgetClass::Clicked_On(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TacButton_20)),
                            key,
                            (GadgetClass_GadgetEnum_LEFTRELEASE as i32),
                            100,
                            100,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_RIGHT_CLICK as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_186)) = x1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_187)) = y1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQX = x1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQY = y1;
                let mut key: KeyNumType = (((KeyNumType_KN_RMOUSE as i32)
                    | (KeyNumType_KN_RLSE_BIT as i32))
                    as KeyNumType);
                if ((unsafe {
                    MouseClass::Pixel_To_Coord(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        x1,
                        y1,
                    )
                }) != 0)
                {
                    (unsafe {
                        GadgetClass::Clicked_On(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TacButton_20)),
                            key,
                            (GadgetClass_GadgetEnum_RIGHTRELEASE as i32),
                            100,
                            100,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_RIGHT_DOWN as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_186)) = x1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_187)) = y1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQX = x1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQY = y1;
                let mut key: KeyNumType = ((KeyNumType_KN_RMOUSE) as KeyNumType);
                if ((unsafe {
                    MouseClass::Pixel_To_Coord(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        x1,
                        y1,
                    )
                }) != 0)
                {
                    (unsafe {
                        GadgetClass::Clicked_On(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TacButton_20)),
                            key,
                            (GadgetClass_GadgetEnum_RIGHTPRESS as i32),
                            100,
                            100,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_AREA as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (unsafe {
                    let _a: u32 = (unsafe { XYP_Coord_117(x1, y1) });
                    let _b: u32 = (unsafe { XYP_Coord_117(x2, y2) });
                    MouseClass::Select_These_13(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        _a,
                        _b,
                        false,
                    )
                });
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_MOUSE_AREA_ADDITIVE as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (unsafe {
                    let _a: u32 = (unsafe { XYP_Coord_117(x1, y1) });
                    let _b: u32 = (unsafe { XYP_Coord_117(x2, y2) });
                    MouseClass::Select_These_13(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        _a,
                        _b,
                        true,
                    )
                });
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_SELL_AT_POSITION as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_186)) = x1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_187)) = y1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQX = x1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQY = y1;
                let mut coord: u32 = (unsafe {
                    MouseClass::Pixel_To_Coord(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        x1,
                        y1,
                    )
                });
                let mut cell: i16 = (unsafe { Coord_Cell_111(coord) });
                (unsafe {
                    HouseClass::Sell_Wall(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))),
                        cell,
                    )
                });
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_SELECT_AT_POSITION as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_186)) = x1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_187)) = y1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQX = x1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQY = y1;
                let mut coord: u32 = (unsafe {
                    MouseClass::Pixel_To_Coord(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        x1,
                        y1,
                    )
                });
                let mut cell: i16 = (unsafe { Coord_Cell_111(coord) });
                if ((unsafe {
                    MouseClass::Pixel_To_Coord(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        x1,
                        y1,
                    )
                }) != 0)
                {
                    let mut key: KeyNumType = (((KeyNumType_KN_LMOUSE as i32)
                        | (KeyNumType_KN_RLSE_BIT as i32))
                        as KeyNumType);
                    (unsafe {
                        GadgetClass::Selection_At_Mouse(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TacButton_20)),
                            (GadgetClass_GadgetEnum_LEFTRELEASE as i32),
                            key,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == (InputRequestEnum_INPUT_REQUEST_COMMAND_AT_POSITION as i32) => {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_186)) = x1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_187)) = y1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQX = x1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQY = y1;
                let mut coord: u32 = (unsafe {
                    MouseClass::Pixel_To_Coord(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        x1,
                        y1,
                    )
                });
                let mut cell: i16 = (unsafe { Coord_Cell_111(coord) });
                if ((unsafe {
                    MouseClass::Pixel_To_Coord(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        x1,
                        y1,
                    )
                }) != 0)
                {
                    let mut key: KeyNumType = (((KeyNumType_KN_LMOUSE as i32)
                        | (KeyNumType_KN_RLSE_BIT as i32))
                        as KeyNumType);
                    (unsafe {
                        GadgetClass::Command_Object(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TacButton_20)),
                            (GadgetClass_GadgetEnum_LEFTRELEASE as i32),
                            key,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v
                == (InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_1_AT_POSITION as i32)
                || __v
                    == (InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_2_AT_POSITION as i32)
                || __v
                    == (InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_3_AT_POSITION as i32)
                || __v
                    == (InputRequestEnum_INPUT_REQUEST_MOD_GAME_COMMAND_4_AT_POSITION as i32) =>
            {
                (unsafe { DLLExportClass::Adjust_Internal_View(false) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_186)) = x1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_187)) = y1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQX = x1;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_39))).MouseQY = y1;
                let mut coord: u32 = (unsafe {
                    MouseClass::Pixel_To_Coord(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        x1,
                        y1,
                    )
                });
                let mut cell: i16 = (unsafe { Coord_Cell_111(coord) });
                if ((unsafe {
                    MouseClass::Pixel_To_Coord(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        x1,
                        y1,
                    )
                }) != 0)
                {}
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_Handle_Structure_Request_250(
    mut request_type: StructureRequestEnum,
    mut player_id: u64,
    mut object_id: i32,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (request_type as i32) } {
            __v if __v == (StructureRequestEnum_INPUT_STRUCTURE_REPAIR_START as i32) => {
                (unsafe { DLLExportClass::Repair_Mode(player_id) });
                break 'switch;
            }
            __v if __v == (StructureRequestEnum_INPUT_STRUCTURE_REPAIR as i32) => {
                (unsafe { DLLExportClass::Repair(player_id, object_id) });
                break 'switch;
            }
            __v if __v == (StructureRequestEnum_INPUT_STRUCTURE_SELL_START as i32) => {
                (unsafe { DLLExportClass::Sell_Mode(player_id) });
                break 'switch;
            }
            __v if __v == (StructureRequestEnum_INPUT_STRUCTURE_SELL as i32) => {
                (unsafe { DLLExportClass::Sell(player_id, object_id) });
                break 'switch;
            }
            __v if __v == (StructureRequestEnum_INPUT_STRUCTURE_CANCEL as i32) => {
                (unsafe { DLLExportClass::Repair_Sell_Cancel(player_id) });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_Handle_Unit_Request_251(mut request_type: UnitRequestEnum, mut player_id: u64) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (request_type as i32) } {
            __v if __v == (UnitRequestEnum_INPUT_UNIT_SCATTER as i32) => {
                (unsafe { DLLExportClass::Scatter_Selected(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_SELECT_NEXT as i32) => {
                (unsafe { DLLExportClass::Select_Next_Unit(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_SELECT_PREVIOUS as i32) => {
                (unsafe { DLLExportClass::Select_Previous_Unit(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_GUARD_MODE as i32) => {
                (unsafe { DLLExportClass::Selected_Guard_Mode(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_STOP as i32) => {
                (unsafe { DLLExportClass::Selected_Stop(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_FORMATION_TOGGLE as i32) => {
                (unsafe { DLLExportClass::Team_Units_Formation_Toggle_On(player_id) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_QUEUED_MOVEMENT_ON as i32) => {
                (unsafe { DLLExportClass::Units_Queued_Movement_Toggle(player_id, true) });
                break 'switch;
            }
            __v if __v == (UnitRequestEnum_INPUT_UNIT_QUEUED_MOVEMENT_OFF as i32) => {
                (unsafe { DLLExportClass::Units_Queued_Movement_Toggle(player_id, false) });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_Handle_Sidebar_Request_252(
    mut request_type: SidebarRequestEnum,
    mut player_id: u64,
    mut buildable_type: i32,
    mut buildable_id: i32,
    mut cell_x: i16,
    mut cell_y: i16,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (request_type as i32) } {
            __v if __v == (SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION_MULTI as i32)
                || __v == (SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION as i32) =>
            {
                (unsafe {
                    DLLExportClass::Start_Construction(player_id, buildable_type, buildable_id)
                });
                break 'switch;
            }
            __v if __v == (SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION as i32) => {
                (unsafe {
                    DLLExportClass::Hold_Construction(player_id, buildable_type, buildable_id)
                });
                break 'switch;
            }
            __v if __v == (SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION as i32) => {
                (unsafe {
                    DLLExportClass::Cancel_Construction(player_id, buildable_type, buildable_id)
                });
                break 'switch;
            }
            __v if __v == (SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT as i32) => {
                (unsafe {
                    DLLExportClass::Start_Placement(player_id, buildable_type, buildable_id)
                });
                break 'switch;
            }
            __v if __v == (SidebarRequestEnum_SIDEBAR_REQUEST_PLACE as i32) => {
                (unsafe {
                    DLLExportClass::Place(player_id, buildable_type, buildable_id, cell_x, cell_y)
                });
                break 'switch;
            }
            __v if __v == (SidebarRequestEnum_SIDEBAR_CANCEL_PLACE as i32) => {
                (unsafe {
                    DLLExportClass::Cancel_Placement(player_id, buildable_type, buildable_id)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_Handle_SuperWeapon_Request_253(
    mut request_type: SuperWeaponRequestEnum,
    mut player_id: u64,
    mut buildable_type: i32,
    mut buildable_id: i32,
    mut x1: i32,
    mut y1: i32,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (request_type as i32) } {
            __v if __v
                == (SuperWeaponRequestEnum_SUPERWEAPON_REQUEST_PLACE_SUPER_WEAPON as i32) =>
            {
                (unsafe {
                    DLLExportClass::Place_Super_Weapon(
                        player_id,
                        buildable_type,
                        buildable_id,
                        x1,
                        y1,
                    )
                });
                break 'switch;
            }
            _ => {}
        }
    };
}
pub unsafe fn CNC_Handle_ControlGroup_Request_254(
    mut request_type: ControlGroupRequestEnum,
    mut player_id: u64,
    mut control_group_index: u8,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (request_type as i32) } {
            __v if __v == (ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_CREATE as i32) => {
                (unsafe { DLLExportClass::Create_Control_Group(control_group_index) });
                break 'switch;
            }
            __v if __v == (ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_TOGGLE as i32) => {
                (unsafe { DLLExportClass::Toggle_Control_Group_Selection(control_group_index) });
                break 'switch;
            }
            __v if __v
                == (ControlGroupRequestEnum_CONTROL_GROUP_REQUEST_ADDITIVE_SELECTION as i32) =>
            {
                (unsafe { DLLExportClass::Add_To_Control_Group(control_group_index) });
                break 'switch;
            }
            _ => {}
        }
    };
}
impl DLLExportClass {
    pub unsafe fn Get_Sidebar_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        let mut sidebar: *mut CNCSidebarStruct = (buffer_in as *mut CNCSidebarStruct);
        let mut memory_needed: u32 = (::std::mem::size_of::<CNCSidebarStruct>() as u32);
        let mut entry_index: i32 = 0;
        (*sidebar).Credits = 0;
        (*sidebar).CreditsCounter = 0;
        (*sidebar).Tiberium = 0;
        (*sidebar).MaxTiberium = 0;
        (*sidebar).PowerProduced = 0;
        (*sidebar).PowerDrained = 0;
        (*sidebar).RepairBtnEnabled = false;
        (*sidebar).SellBtnEnabled = false;
        (*sidebar).RadarMapActive = false;
        (*sidebar).MissionTimer = if (unsafe {
            TimerClassStub::Is_Active(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).MissionTimer,
            )
        }) {
            (unsafe {
                TimerClassStub::operator_div(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37))
                        .MissionTimer,
                    15,
                )
            })
        } else {
            -1_i32
        };
        (*sidebar).UnitsKilled = 0_u32;
        (*sidebar).BuildingsKilled = 0_u32;
        (*sidebar).UnitsLost = 0_u32;
        (*sidebar).BuildingsLost = 0_u32;
        (*sidebar).TotalHarvestedCredits = 0_u32;
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).is_null() {
            (*sidebar).Credits =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Credits;
            (*sidebar).CreditsCounter =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                    .VisibleCredits
                    .Current;
            (*sidebar).Tiberium =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Tiberium;
            (*sidebar).MaxTiberium =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Capacity;
            (*sidebar).PowerProduced =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Power;
            (*sidebar).PowerDrained =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Drain;
            (*sidebar).RepairBtnEnabled =
                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).BScan) > (0));
            (*sidebar).SellBtnEnabled =
                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).BScan) > (0));
            (*sidebar).RadarMapActive =
                (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Radar as i32)
                    == (RadarEnum_RADAR_ON as i32));
            if !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                .DestroyedBuildings)
                .is_null()
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DestroyedStatsClass::Get_Unit_Count(
                                &raw const (*((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_34,
                                )))
                                .DestroyedBuildings)
                                    .cast_const()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut count: u32 = ((unsafe {
                                DestroyedStatsClass::Get_Unit_Total(
                                    &raw const (*((*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_34,
                                    )))
                                    .DestroyedBuildings)
                                        .cast_const()),
                                    index,
                                )
                            }) as u32);
                            (*sidebar).BuildingsKilled =
                                ((*sidebar).BuildingsKilled).wrapping_add(count);
                        }
                        index.postfix_inc();
                    }
                }
            }
            if !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                .DestroyedInfantry)
                .is_null()
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DestroyedStatsClass::Get_Unit_Count(
                                &raw const (*((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_34,
                                )))
                                .DestroyedInfantry)
                                    .cast_const()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut count: u32 = ((unsafe {
                                DestroyedStatsClass::Get_Unit_Total(
                                    &raw const (*((*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_34,
                                    )))
                                    .DestroyedInfantry)
                                        .cast_const()),
                                    index,
                                )
                            }) as u32);
                            (*sidebar).UnitsKilled = ((*sidebar).UnitsKilled).wrapping_add(count);
                        }
                        index.postfix_inc();
                    }
                }
            }
            if !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).DestroyedUnits)
                .is_null()
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DestroyedStatsClass::Get_Unit_Count(
                                &raw const (*((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_34,
                                )))
                                .DestroyedUnits)
                                    .cast_const()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut count: u32 = ((unsafe {
                                DestroyedStatsClass::Get_Unit_Total(
                                    &raw const (*((*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_34,
                                    )))
                                    .DestroyedUnits)
                                        .cast_const()),
                                    index,
                                )
                            }) as u32);
                            (*sidebar).UnitsKilled = ((*sidebar).UnitsKilled).wrapping_add(count);
                        }
                        index.postfix_inc();
                    }
                }
            }
            if !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                .DestroyedAircraft)
                .is_null()
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DestroyedStatsClass::Get_Unit_Count(
                                &raw const (*((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_34,
                                )))
                                .DestroyedAircraft)
                                    .cast_const()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut count: u32 = ((unsafe {
                                DestroyedStatsClass::Get_Unit_Total(
                                    &raw const (*((*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_34,
                                    )))
                                    .DestroyedAircraft)
                                        .cast_const()),
                                    index,
                                )
                            }) as u32);
                            (*sidebar).UnitsKilled = ((*sidebar).UnitsKilled).wrapping_add(count);
                        }
                        index.postfix_inc();
                    }
                }
            }
            if (((*sidebar).BuildingsKilled) == (0_u32)) {
                {
                    let mut house_index: u32 = 0_u32;
                    'loop_: while ((house_index) < (HousesType_HOUSE_COUNT as u32)) {
                        'for_body: {
                            (*sidebar).BuildingsKilled = ((*sidebar).BuildingsKilled).wrapping_add(
                                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                                    .BuildingsKilled[(house_index) as usize],
                            );
                        }
                        house_index.postfix_inc();
                    }
                }
            }
            if (((*sidebar).UnitsKilled) == (0_u32)) {
                {
                    let mut house_index: u32 = 0_u32;
                    'loop_: while ((house_index) < (HousesType_HOUSE_COUNT as u32)) {
                        'for_body: {
                            (*sidebar).UnitsKilled = ((*sidebar).UnitsKilled).wrapping_add(
                                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                                    .UnitsKilled[(house_index) as usize],
                            );
                        }
                        house_index.postfix_inc();
                    }
                }
            }
            (*sidebar).UnitsLost =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).UnitsLost;
            (*sidebar).BuildingsLost =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).BuildingsLost;
            (*sidebar).TotalHarvestedCredits =
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).HarvestedCredits
                    as u32);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            {
                let mut c: i32 = 0;
                'loop_: while ((c) < (2)) {
                    'for_body: {
                        (*sidebar).EntryCount[(c) as usize] =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).Column
                                [(c) as usize]
                                .BuildableCount;
                        {
                            let mut b: i32 = 0;
                            'loop_: while ((b)
                                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).Column
                                    [(c) as usize]
                                    .BuildableCount))
                            {
                                'for_body: {
                                    let sidebar_entry: *mut CNCSidebarEntryStruct =
                                        &mut (*(*sidebar)
                                            .Entries
                                            .as_mut_ptr()
                                            .add((entry_index.postfix_inc()) as usize));
                                    if ((((((entry_index) + (1)) as usize).wrapping_mul(
                                        (::std::mem::size_of::<CNCSidebarEntryStruct>() as usize),
                                    ))
                                    .wrapping_add((memory_needed as usize)))
                                        > (buffer_size as usize))
                                    {
                                        return false;
                                    }
                                    {
                                        let mut __tmp_22 =
                                            { ((sidebar_entry) as *mut ::libc::c_void) };
                                        let byte_0 = __tmp_22 as *mut u8;
                                        for offset in
                                            0..::std::mem::size_of::<CNCSidebarEntryStruct>()
                                        {
                                            *byte_0.offset(offset as isize) = 0 as u8;
                                        }
                                        __tmp_22
                                    };
                                    (*sidebar_entry).AssetName[(0) as usize] = (0 as libc::c_char);
                                    (*sidebar_entry).Type = DllObjectTypeEnum_UNKNOWN;
                                    (*sidebar_entry).BuildableID =
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35))
                                            .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableID;
                                    (*sidebar_entry).BuildableType =
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35))
                                            .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableType;
                                    (*sidebar_entry).BuildableViaCapture =
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35))
                                            .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableViaCapture;
                                    (*sidebar_entry).Fake = false;
                                    let mut tech: *const TechnoTypeClass = (unsafe {
                                        let _type_: i32 = (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        ))
                                        .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableType;
                                        let _id: i32 = (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        ))
                                        .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableID;
                                        Fetch_Techno_Type_144(_type_, _id)
                                    });
                                    (*sidebar_entry).SuperWeaponType =
                                        DllSuperweaponTypeEnum_SW_NONE;
                                    if !(tech).is_null() {
                                        (*sidebar_entry).Cost = ((((*tech).Cost as f32)
                                            * ((*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_34,
                                            )))
                                            .CostBias))
                                            as i32);
                                        (*sidebar_entry).PowerProvided = 0;
                                        (*sidebar_entry).BuildTime = (unsafe {
                                            TechnoTypeClass::Time_To_Build(
                                                &raw const (*tech),
                                                (*(*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_34,
                                                )))
                                                .Class)
                                                    .House,
                                            )
                                        });
                                        (unsafe {
                                            strncpy_216(
                                                (*sidebar_entry).AssetName.as_mut_ptr(),
                                                (*tech).IniName.as_ptr(),
                                                16_usize,
                                            )
                                        });
                                    } else {
                                        (*sidebar_entry).Cost = 0;
                                        (*sidebar_entry).AssetName[(0) as usize] =
                                            (0 as libc::c_char);
                                    }
                                    let mut super_weapon: *mut SuperClass = std::ptr::null_mut();
                                    let mut isbusy: bool = false;
                                    'switch: {
                                        match {
                                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35))
                                                .Column
                                                [(c) as usize]
                                                .Buildables
                                                [(b) as usize]
                                                .BuildableType
                                        } {
                                            __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                                                (*sidebar_entry).Type =
                                                    DllObjectTypeEnum_INFANTRY_TYPE;
                                                isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_34,
                                                )))
                                                .InfantryFactory)
                                                    != (-1_i32));
                                                isbusy = ((isbusy as i32)
                                                    | (((unsafe {
                                                        TFixedIHeapClass_InfantryClass_ :: Avail ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_50)) , )
                                                    }) <= (0))
                                                        as i32))
                                                    != 0;
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                                                isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_34,
                                                )))
                                                .UnitFactory)
                                                    != (-1_i32));
                                                isbusy = ((isbusy as i32)
                                                    | (((unsafe {
                                                        TFixedIHeapClass_UnitClass_ :: Avail ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)) , )
                                                    }) <= (0))
                                                        as i32))
                                                    != 0;
                                                (*sidebar_entry).Type = DllObjectTypeEnum_UNIT_TYPE;
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                                                isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_34,
                                                )))
                                                .AircraftFactory)
                                                    != (-1_i32));
                                                isbusy = ((isbusy as i32)
                                                    | (((unsafe {
                                                        TFixedIHeapClass_AircraftClass_ :: Avail ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_44)) , )
                                                    }) <= (0))
                                                        as i32))
                                                    != 0;
                                                (*sidebar_entry).Type =
                                                    DllObjectTypeEnum_AIRCRAFT_TYPE;
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                                                {
                                                    isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_34,
                                                    )))
                                                    .BuildingFactory)
                                                        != (-1_i32));
                                                    isbusy = ((isbusy as i32)
                                                        | (((unsafe {
                                                            TFixedIHeapClass_BuildingClass_ :: Avail ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_46)) , )
                                                        }) <= (0))
                                                            as i32))
                                                        != 0;
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_BUILDING_TYPE;
                                                    let mut build_type: *const BuildingTypeClass =
                                                        (tech as *const BuildingTypeClass);
                                                    (*sidebar_entry).PowerProvided =
                                                        (((*build_type).Power)
                                                            - ((*build_type).Drain));
                                                    (*sidebar_entry).Fake = (*build_type).IsFake;
                                                }
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_VESSELTYPE as i32) => {
                                                (*sidebar_entry).Type =
                                                    DllObjectTypeEnum_VESSEL_TYPE;
                                                isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_34,
                                                )))
                                                .VesselFactory)
                                                    != (-1_i32));
                                                isbusy = ((isbusy as i32)
                                                    | (((unsafe {
                                                        TFixedIHeapClass_VesselClass_ :: Avail ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_55)) , )
                                                    }) <= (0))
                                                        as i32))
                                                    != 0;
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_SPECIAL as i32) => {
                                                (unsafe {
                                                    DLLExportClass::Fill_Sidebar_Entry_From_Special_Weapon ( sidebar_entry , & mut super_weapon , ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)) . Column [ ( c ) as usize ] . Buildables [ ( b ) as usize ] . BuildableID ) as SpecialWeaponType ) , )
                                                });
                                                break 'switch;
                                            }
                                            _ => {
                                                (*sidebar_entry).Type = DllObjectTypeEnum_UNKNOWN;
                                                break 'switch;
                                            }
                                        }
                                    };
                                    if !((super_weapon).is_null()) {
                                        (*sidebar_entry).Progress = (((unsafe {
                                            SuperClass::Anim_Stage(
                                                &raw const (*(super_weapon).cast_const()),
                                            )
                                        })
                                            as f32)
                                            / (SuperClass_SuperEnum_ANIMATION_STAGES as f32));
                                        (*sidebar_entry).Completed = (unsafe {
                                            SuperClass::Is_Ready(
                                                &raw const (*(super_weapon).cast_const()),
                                            )
                                        });
                                        (*sidebar_entry).Constructing = ((unsafe {
                                            SuperClass::Anim_Stage(
                                                &raw const (*(super_weapon).cast_const()),
                                            )
                                        })
                                            != (SuperClass_SuperEnum_ANIMATION_STAGES as i32));
                                        (*sidebar_entry).ConstructionOnHold = false;
                                        (*sidebar_entry).PlacementListLength = 0;
                                        (*sidebar_entry).PowerProvided = 0;
                                        (*sidebar_entry).BuildTime = (unsafe {
                                            SuperClass::Get_Recharge_Time(
                                                &raw const (*(super_weapon).cast_const()),
                                            )
                                        });
                                    } else {
                                        let mut fnumber: i32 = (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        ))
                                        .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .Factory;
                                        let mut factory: *mut FactoryClass = std::ptr::null_mut();
                                        if (!(tech).is_null()) && ((fnumber) != (-1_i32)) {
                                            factory = (unsafe {
                                                TFixedIHeapClass_FactoryClass_::Raw_Ptr(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Factories_48,
                                                    )),
                                                    fnumber,
                                                )
                                            });
                                        }
                                        (*sidebar_entry).Completed = false;
                                        (*sidebar_entry).Constructing = false;
                                        (*sidebar_entry).ConstructionOnHold = false;
                                        (*sidebar_entry).Progress = 0_f32;
                                        (*sidebar_entry).Busy = isbusy;
                                        (*sidebar_entry).PlacementListLength = 0;
                                        if !(factory).is_null() {
                                            if (unsafe {
                                                FactoryClass::Is_Building(
                                                    &raw const (*(factory).cast_const()),
                                                )
                                            }) {
                                                (*sidebar_entry).Constructing = true;
                                                (*sidebar_entry).Progress = (((unsafe {
                                                    FactoryClass::Completion(
                                                        &raw const (*(factory).cast_const()),
                                                    )
                                                })
                                                    as f32)
                                                    / (FactoryClass_StepEnum_STEP_COUNT as f32));
                                                (*sidebar_entry).Completed = (unsafe {
                                                    FactoryClass::Has_Completed(
                                                        &raw const (*(factory).cast_const()),
                                                    )
                                                });
                                            } else {
                                                (*sidebar_entry).Completed = (unsafe {
                                                    FactoryClass::Has_Completed(
                                                        &raw const (*(factory).cast_const()),
                                                    )
                                                });
                                                if !((*sidebar_entry).Completed) {
                                                    (*sidebar_entry).ConstructionOnHold = true;
                                                    (*sidebar_entry).Progress = (((unsafe {
                                                        FactoryClass::Completion(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    })
                                                        as f32)
                                                        / (FactoryClass_StepEnum_STEP_COUNT
                                                            as f32));
                                                }
                                                if ((*sidebar_entry).Completed)
                                                    && (((*sidebar_entry).Type as i32)
                                                        == (DllObjectTypeEnum_BUILDING_TYPE as i32))
                                                {
                                                    if !(tech).is_null() {
                                                        let mut building_type : *mut BuildingTypeClass = ( tech as *mut BuildingTypeClass ) ;
                                                        let mut occupy_list: *const i16 = (unsafe {
                                                            TechnoTypeClass::Occupy_List_4(
                                                                &raw const (*building_type),
                                                                true,
                                                            )
                                                        });
                                                        if !(occupy_list).is_null() {
                                                            'loop_: while (((*occupy_list) as i32)
                                                                != (32767))
                                                                && (((*sidebar_entry)
                                                                    .PlacementListLength)
                                                                    < (36))
                                                            {
                                                                (*sidebar_entry).PlacementList
                                                                    [((*sidebar_entry)
                                                                        .PlacementListLength)
                                                                        as usize] = (*occupy_list);
                                                                (*sidebar_entry)
                                                                    .PlacementListLength
                                                                    .postfix_inc();
                                                                occupy_list.postfix_inc();
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                b.postfix_inc();
                            }
                        }
                    }
                    c.postfix_inc();
                }
            }
        } else {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                let mut context_sidebar: *mut SidebarGlyphxClass =
                    (unsafe { DLLExportClass::Get_Current_Context_Sidebar(std::ptr::null_mut()) });
                {
                    let mut c: i32 = 0;
                    'loop_: while ((c) < (2)) {
                        'for_body: {
                            (*sidebar).EntryCount[(c) as usize] =
                                (*context_sidebar).Column[(c) as usize].BuildableCount;
                            {
                                let mut b: i32 = 0;
                                'loop_: while ((b)
                                    < ((*context_sidebar).Column[(c) as usize].BuildableCount))
                                {
                                    'for_body: {
                                        let sidebar_entry: *mut CNCSidebarEntryStruct =
                                            &mut (*(*sidebar)
                                                .Entries
                                                .as_mut_ptr()
                                                .add((entry_index.postfix_inc()) as usize));
                                        if ((((((entry_index) + (1)) as usize).wrapping_mul(
                                            (::std::mem::size_of::<CNCSidebarEntryStruct>()
                                                as usize),
                                        ))
                                        .wrapping_add((memory_needed as usize)))
                                            > (buffer_size as usize))
                                        {
                                            return false;
                                        }
                                        {
                                            let mut __tmp_23 =
                                                { ((sidebar_entry) as *mut ::libc::c_void) };
                                            let byte_0 = __tmp_23 as *mut u8;
                                            for offset in
                                                0..::std::mem::size_of::<CNCSidebarEntryStruct>()
                                            {
                                                *byte_0.offset(offset as isize) = 0 as u8;
                                            }
                                            __tmp_23
                                        };
                                        (*sidebar_entry).AssetName[(0) as usize] =
                                            (0 as libc::c_char);
                                        (*sidebar_entry).Type = DllObjectTypeEnum_UNKNOWN;
                                        (*sidebar_entry).BuildableID = (*context_sidebar).Column
                                            [(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableID;
                                        (*sidebar_entry).BuildableType = (*context_sidebar).Column
                                            [(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableType;
                                        (*sidebar_entry).BuildableViaCapture = (*context_sidebar)
                                            .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableViaCapture;
                                        (*sidebar_entry).Fake = false;
                                        let mut tech: *const TechnoTypeClass = (unsafe {
                                            let _type_: i32 =
                                                (*context_sidebar).Column[(c) as usize].Buildables
                                                    [(b) as usize]
                                                    .BuildableType;
                                            let _id: i32 = (*context_sidebar).Column[(c) as usize]
                                                .Buildables
                                                [(b) as usize]
                                                .BuildableID;
                                            Fetch_Techno_Type_144(_type_, _id)
                                        });
                                        (*sidebar_entry).SuperWeaponType =
                                            DllSuperweaponTypeEnum_SW_NONE;
                                        if !(tech).is_null() {
                                            (*sidebar_entry).Cost = ((((*tech).Cost as f32)
                                                * ((*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_34,
                                                )))
                                                .CostBias))
                                                as i32);
                                            (*sidebar_entry).PowerProvided = 0;
                                            (*sidebar_entry).BuildTime = (unsafe {
                                                TechnoTypeClass::Time_To_Build(
                                                    &raw const (*tech),
                                                    (*(*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_34,
                                                    )))
                                                    .Class)
                                                        .House,
                                                )
                                            });
                                            (unsafe {
                                                strncpy_216(
                                                    (*sidebar_entry).AssetName.as_mut_ptr(),
                                                    (*tech).IniName.as_ptr(),
                                                    16_usize,
                                                )
                                            });
                                        } else {
                                            (*sidebar_entry).Cost = 0;
                                            (*sidebar_entry).AssetName[(0) as usize] =
                                                (0 as libc::c_char);
                                        }
                                        let mut super_weapon: *mut SuperClass =
                                            std::ptr::null_mut();
                                        let mut isbusy: bool = false;
                                        'switch: {
                                            match {
                                                (*context_sidebar).Column[(c) as usize].Buildables
                                                    [(b) as usize]
                                                    .BuildableType
                                            } {
                                                __v if __v
                                                    == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                                                {
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_INFANTRY_TYPE;
                                                    isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_34,
                                                    )))
                                                    .InfantryFactory)
                                                        != (-1_i32));
                                                    isbusy = ((isbusy as i32)
                                                        | (((unsafe {
                                                            TFixedIHeapClass_InfantryClass_ :: Avail ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_50)) , )
                                                        }) <= (0))
                                                            as i32))
                                                        != 0;
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                                                    isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_34,
                                                    )))
                                                    .UnitFactory)
                                                        != (-1_i32));
                                                    isbusy = ((isbusy as i32)
                                                        | (((unsafe {
                                                            TFixedIHeapClass_UnitClass_ :: Avail ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)) , )
                                                        }) <= (0))
                                                            as i32))
                                                        != 0;
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_UNIT_TYPE;
                                                    break 'switch;
                                                }
                                                __v if __v
                                                    == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                                                {
                                                    isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_34,
                                                    )))
                                                    .AircraftFactory)
                                                        != (-1_i32));
                                                    isbusy = ((isbusy as i32)
                                                        | (((unsafe {
                                                            TFixedIHeapClass_AircraftClass_ :: Avail ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_44)) , )
                                                        }) <= (0))
                                                            as i32))
                                                        != 0;
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_AIRCRAFT_TYPE;
                                                    break 'switch;
                                                }
                                                __v if __v
                                                    == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                                                {
                                                    isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_34,
                                                    )))
                                                    .BuildingFactory)
                                                        != (-1_i32));
                                                    isbusy = ((isbusy as i32)
                                                        | (((unsafe {
                                                            TFixedIHeapClass_BuildingClass_ :: Avail ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_46)) , )
                                                        }) <= (0))
                                                            as i32))
                                                        != 0;
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_BUILDING_TYPE;
                                                    let mut build_type: *const BuildingTypeClass =
                                                        (tech as *const BuildingTypeClass);
                                                    (*sidebar_entry).PowerProvided =
                                                        (((*build_type).Power)
                                                            - ((*build_type).Drain));
                                                    (*sidebar_entry).Fake = (*build_type).IsFake;
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_VESSELTYPE as i32) => {
                                                    isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_34,
                                                    )))
                                                    .VesselFactory)
                                                        != (-1_i32));
                                                    isbusy = ((isbusy as i32)
                                                        | (((unsafe {
                                                            TFixedIHeapClass_VesselClass_ :: Avail ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_55)) , )
                                                        }) <= (0))
                                                            as i32))
                                                        != 0;
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_VESSEL_TYPE;
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_SPECIAL as i32) => {
                                                    (unsafe {
                                                        let _sidebar_entry_out: *mut CNCSidebarEntryStruct  = sidebar_entry ;
                                                        let _weapon_type: SpecialWeaponType =
                                                            (((*sidebar_entry).BuildableID)
                                                                as SpecialWeaponType);
                                                        DLLExportClass::Fill_Sidebar_Entry_From_Special_Weapon ( _sidebar_entry_out , & mut super_weapon , _weapon_type , )
                                                    });
                                                    break 'switch;
                                                }
                                                _ => {
                                                    (*sidebar_entry).Type =
                                                        DllObjectTypeEnum_UNKNOWN;
                                                    break 'switch;
                                                }
                                            }
                                        };
                                        if !((super_weapon).is_null()) {
                                            (*sidebar_entry).Progress = (((unsafe {
                                                SuperClass::Anim_Stage(
                                                    &raw const (*(super_weapon).cast_const()),
                                                )
                                            })
                                                as f32)
                                                / (SuperClass_SuperEnum_ANIMATION_STAGES as f32));
                                            (*sidebar_entry).Completed = (unsafe {
                                                SuperClass::Is_Ready(
                                                    &raw const (*(super_weapon).cast_const()),
                                                )
                                            });
                                            (*sidebar_entry).Constructing = ((unsafe {
                                                SuperClass::Anim_Stage(
                                                    &raw const (*(super_weapon).cast_const()),
                                                )
                                            })
                                                != (SuperClass_SuperEnum_ANIMATION_STAGES as i32));
                                            (*sidebar_entry).ConstructionOnHold = false;
                                            (*sidebar_entry).PlacementListLength = 0;
                                            (*sidebar_entry).PowerProvided = 0;
                                            (*sidebar_entry).BuildTime = (unsafe {
                                                SuperClass::Get_Recharge_Time(
                                                    &raw const (*(super_weapon).cast_const()),
                                                )
                                            });
                                        } else {
                                            let mut fnumber: i32 =
                                                (*context_sidebar).Column[(c) as usize].Buildables
                                                    [(b) as usize]
                                                    .Factory;
                                            let mut factory: *mut FactoryClass =
                                                std::ptr::null_mut();
                                            if (!(tech).is_null()) && ((fnumber) != (-1_i32)) {
                                                factory = (unsafe {
                                                    TFixedIHeapClass_FactoryClass_::Raw_Ptr(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Factories_48,
                                                        )),
                                                        fnumber,
                                                    )
                                                });
                                            }
                                            (*sidebar_entry).Completed = false;
                                            (*sidebar_entry).Constructing = false;
                                            (*sidebar_entry).ConstructionOnHold = false;
                                            (*sidebar_entry).Progress = 0_f32;
                                            (*sidebar_entry).Busy = isbusy;
                                            (*sidebar_entry).PlacementListLength = 0;
                                            if !(factory).is_null() {
                                                if (unsafe {
                                                    FactoryClass::Is_Building(
                                                        &raw const (*(factory).cast_const()),
                                                    )
                                                }) {
                                                    (*sidebar_entry).Constructing = true;
                                                    (*sidebar_entry).Progress = (((unsafe {
                                                        FactoryClass::Completion(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    })
                                                        as f32)
                                                        / (FactoryClass_StepEnum_STEP_COUNT
                                                            as f32));
                                                    (*sidebar_entry).Completed = (unsafe {
                                                        FactoryClass::Has_Completed(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    });
                                                } else {
                                                    (*sidebar_entry).Completed = (unsafe {
                                                        FactoryClass::Has_Completed(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    });
                                                    if !((*sidebar_entry).Completed) {
                                                        (*sidebar_entry).ConstructionOnHold = true;
                                                        (*sidebar_entry).Progress = (((unsafe {
                                                            FactoryClass::Completion(
                                                                &raw const (*(factory)
                                                                    .cast_const()),
                                                            )
                                                        })
                                                            as f32)
                                                            / (FactoryClass_StepEnum_STEP_COUNT
                                                                as f32));
                                                    }
                                                    if ((*sidebar_entry).Completed)
                                                        && (((*sidebar_entry).Type as i32)
                                                            == (DllObjectTypeEnum_BUILDING_TYPE
                                                                as i32))
                                                    {
                                                        if !(tech).is_null() {
                                                            let mut building_type : *mut BuildingTypeClass = ( tech as *mut BuildingTypeClass ) ;
                                                            let mut occupy_list: *const i16 = (unsafe {
                                                                TechnoTypeClass::Occupy_List_4(
                                                                    &raw const (*building_type),
                                                                    true,
                                                                )
                                                            });
                                                            if !(occupy_list).is_null() {
                                                                'loop_: while (((*occupy_list)
                                                                    as i32)
                                                                    != (32767))
                                                                    && (((*sidebar_entry)
                                                                        .PlacementListLength)
                                                                        < (36))
                                                                {
                                                                    (*sidebar_entry)
                                                                        .PlacementList
                                                                        [((*sidebar_entry)
                                                                            .PlacementListLength)
                                                                            as usize] =
                                                                        (*occupy_list);
                                                                    (*sidebar_entry)
                                                                        .PlacementListLength
                                                                        .postfix_inc();
                                                                    occupy_list.postfix_inc();
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    b.postfix_inc();
                                }
                            }
                        }
                        c.postfix_inc();
                    }
                }
            }
        }
        return true;
    }
}
impl DLLExportClass {
    unsafe fn Convert_Action_Type(
        mut type_: ActionType,
        mut object: *mut ObjectClass,
        mut target: i32,
        dll_type: *mut DllActionTypeEnum,
    ) {
        'switch: {
            match { (type_ as i32) } {
                __v if __v == (ActionType_ACTION_MOVE as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_MOVE;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_NOMOVE as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_NOMOVE;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_ENTER as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_ENTER;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_SELF as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_SELF;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_ATTACK as i32) => {
                    if (((unsafe { Target_Legal_148(target) }) && (!((object).is_null())))
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) }))
                        && (unsafe {
                            TechnoClass::In_Range(
                                &raw const (*(object as *mut TechnoClass).cast_const()),
                                target,
                                0,
                            )
                        })
                    {
                        (*dll_type) = DllActionTypeEnum_DAT_ATTACK;
                    } else {
                        (*dll_type) = DllActionTypeEnum_DAT_ATTACK_OUT_OF_RANGE;
                    }
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_GUARD_AREA as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_GUARD;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_HARVEST as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_ATTACK;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_SELECT as i32)
                    || __v == (ActionType_ACTION_TOGGLE_SELECT as i32) =>
                {
                    (*dll_type) = DllActionTypeEnum_DAT_SELECT;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_CAPTURE as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_CAPTURE;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_DAMAGE as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_DAMAGE;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_SABOTAGE as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_SABOTAGE;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_HEAL as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_HEAL;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_TOGGLE_PRIMARY as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_TOGGLE_PRIMARY;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_NO_DEPLOY as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_CANT_DEPLOY;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_GREPAIR as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_REPAIR;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_NO_GREPAIR as i32) => {
                    (*dll_type) = DllActionTypeEnum_DAT_CANT_REPAIR;
                    break 'switch;
                }
                _ => {
                    (*dll_type) = DllActionTypeEnum_DAT_NONE;
                    break 'switch;
                }
            }
        };
    }
}
impl DLLExportClass {
    unsafe fn Convert_Special_Weapon_Type(
        mut weapon_type: SpecialWeaponType,
        dll_weapon_type: *mut DllSuperweaponTypeEnum,
        mut weapon_name: *mut libc::c_char,
    ) {
        'switch: {
            match { (weapon_type as i32) } {
                __v if __v == (SpecialWeaponType_SPC_SONAR_PULSE as i32) => {
                    (*dll_weapon_type) = DllSuperweaponTypeEnum_SW_SONAR_PULSE;
                    if !((weapon_name).is_null()) {
                        (unsafe { strncpy_216(weapon_name, c"SW_SonarPulse".as_ptr(), 16_usize) });
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) => {
                    (*dll_weapon_type) = DllSuperweaponTypeEnum_SW_NUKE;
                    if !((weapon_name).is_null()) {
                        (unsafe { strncpy_216(weapon_name, c"SW_Nuke".as_ptr(), 16_usize) });
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_CHRONOSPHERE as i32) => {
                    (*dll_weapon_type) = DllSuperweaponTypeEnum_SW_CHRONOSPHERE;
                    if !((weapon_name).is_null()) {
                        (unsafe { strncpy_216(weapon_name, c"SW_Chrono".as_ptr(), 16_usize) });
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_PARA_BOMB as i32) => {
                    (*dll_weapon_type) = DllSuperweaponTypeEnum_SW_PARA_BOMB;
                    if !((weapon_name).is_null()) {
                        (unsafe { strncpy_216(weapon_name, c"SW_ParaBomb".as_ptr(), 16_usize) });
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_PARA_INFANTRY as i32) => {
                    (*dll_weapon_type) = DllSuperweaponTypeEnum_SW_PARA_INFANTRY;
                    if !((weapon_name).is_null()) {
                        (unsafe {
                            strncpy_216(weapon_name, c"SW_ParaInfantry".as_ptr(), 16_usize)
                        });
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_SPY_MISSION as i32) => {
                    (*dll_weapon_type) = DllSuperweaponTypeEnum_SW_SPY_MISSION;
                    if !((weapon_name).is_null()) {
                        (unsafe { strncpy_216(weapon_name, c"SW_SpyMission".as_ptr(), 16_usize) });
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_IRON_CURTAIN as i32) => {
                    (*dll_weapon_type) = DllSuperweaponTypeEnum_SW_IRON_CURTAIN;
                    if !((weapon_name).is_null()) {
                        (unsafe { strncpy_216(weapon_name, c"SW_IronCurtain".as_ptr(), 16_usize) });
                    }
                    break 'switch;
                }
                __v if __v == (SpecialWeaponType_SPC_GPS as i32) => {
                    (*dll_weapon_type) = DllSuperweaponTypeEnum_SW_GPS;
                    if !((weapon_name).is_null()) {
                        (unsafe { strncpy_216(weapon_name, c"SW_GPS".as_ptr(), 16_usize) });
                    }
                    break 'switch;
                }
                __v if __v == ((SpecialWeaponType_SPC_COUNT) as i32) => {
                    (*dll_weapon_type) = DllSuperweaponTypeEnum_SW_CHRONOSPHERE_DESTINATION;
                    if !((weapon_name).is_null()) {
                        (unsafe { strncpy_216(weapon_name, c"SW_Chrono2".as_ptr(), 16_usize) });
                    }
                    break 'switch;
                }
                _ => {
                    (*dll_weapon_type) = DllSuperweaponTypeEnum_SW_UNKNOWN;
                    if !((weapon_name).is_null()) {
                        (*weapon_name.offset((0) as isize)) = ('\0' as libc::c_char);
                    }
                    break 'switch;
                }
            }
        };
    }
}
impl DLLExportClass {
    unsafe fn Fill_Sidebar_Entry_From_Special_Weapon(
        sidebar_entry_out: *mut CNCSidebarEntryStruct,
        super_weapon_out: *mut *mut SuperClass,
        mut weapon_type: SpecialWeaponType,
    ) {
        (*sidebar_entry_out).Type = DllObjectTypeEnum_SPECIAL;
        'switch: {
            match { (weapon_type as i32) } {
                __v if __v == (SpecialWeaponType_SPC_SONAR_PULSE as i32)
                    || __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32)
                    || __v == (SpecialWeaponType_SPC_CHRONOSPHERE as i32)
                    || __v == (SpecialWeaponType_SPC_PARA_BOMB as i32)
                    || __v == (SpecialWeaponType_SPC_PARA_INFANTRY as i32)
                    || __v == (SpecialWeaponType_SPC_SPY_MISSION as i32)
                    || __v == (SpecialWeaponType_SPC_IRON_CURTAIN as i32)
                    || __v == (SpecialWeaponType_SPC_GPS as i32)
                    || __v == ((SpecialWeaponType_SPC_COUNT) as i32) =>
                {
                    (unsafe {
                        let _dll_weapon_type: *mut DllSuperweaponTypeEnum =
                            &mut (*sidebar_entry_out).SuperWeaponType;
                        let _weapon_name: *mut libc::c_char =
                            (*sidebar_entry_out).AssetName.as_mut_ptr();
                        DLLExportClass::Convert_Special_Weapon_Type(
                            weapon_type,
                            _dll_weapon_type,
                            _weapon_name,
                        )
                    });
                    break 'switch;
                }
                _ => {
                    (*sidebar_entry_out).SuperWeaponType = DllSuperweaponTypeEnum_SW_UNKNOWN;
                    (*sidebar_entry_out).Type = DllObjectTypeEnum_UNKNOWN;
                    (*super_weapon_out) = std::ptr::null_mut();
                    return;
                }
            }
        };
        (*super_weapon_out) =
            (&mut ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).SuperWeapon
                [(weapon_type) as usize]) as *mut SuperClass);
    }
}
pub static mut _map_width_shift_bits_255: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 7 });
impl DLLExportClass {
    unsafe fn Calculate_Placement_Distances(
        mut placement_type: *mut BuildingTypeClass,
        mut placement_distance: *mut u8,
    ) {
        let mut map_cell_x: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX;
        let mut map_cell_y: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY;
        let mut map_cell_width: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth;
        let mut map_cell_height: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
            map_cell_width.postfix_inc();
        }
        if ((map_cell_width) < (128)) {
            map_cell_width.postfix_inc();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
            map_cell_height.postfix_inc();
        }
        if ((map_cell_height) < (128)) {
            map_cell_height.postfix_inc();
        };
        {
            let mut __tmp_24 = { (placement_distance as *mut ::libc::c_void) };
            let byte_0 = __tmp_24 as *mut u8;
            for offset in 0..(((128) * (128)) as usize) {
                *byte_0.offset(offset as isize) = 255_i32 as u8;
            }
            __tmp_24
        };
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (map_cell_height)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop_: while ((x) < (map_cell_width)) {
                            'for_body: {
                                let mut cell: i16 = (((((map_cell_x as i16) as i32) + (x))
                                    + (((map_cell_y) + (y))
                                        << (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _map_width_shift_bits_255,
                                        ))))
                                    as i16);
                                let mut base: *mut BuildingClass = ((unsafe {
                                    CellClass::Cell_Find_Object(
                                        &raw const (*(unsafe {
                                            MouseClass::operator_index_30(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_35,
                                                )),
                                                cell,
                                            )
                                        })),
                                        RTTIType_RTTI_BUILDING,
                                    )
                                })
                                    as *mut BuildingClass);
                                if (((!(base).is_null())
                                    && (((*(*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const (*base).House)
                                    }))
                                    .Class)
                                        .House as i32)
                                        == ((*(*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_34,
                                        )))
                                        .Class)
                                            .House
                                            as i32)))
                                    && ((*(*base).Class).IsBase))
                                    || ((((*placement_type).IsWall) || ((((*(unsafe {
                                        MouseClass::operator_index_30(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_35,
                                            )),
                                            cell,
                                        )
                                    }))
                                    .Smudge
                                        as i32)
                                        != (SmudgeType_SMUDGE_NONE as i32))
                                        && ((*(unsafe {
                                            SmudgeTypeClass::As_Reference(
                                                (*(unsafe {
                                                    MouseClass::operator_index_30(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_35,
                                                        )),
                                                        cell,
                                                    )
                                                }))
                                                .Smudge,
                                            )
                                        }))
                                        .IsBib)))
                                        && (((*(unsafe {
                                            MouseClass::operator_index_30(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_35,
                                                )),
                                                cell,
                                            )
                                        }))
                                        .Owner
                                            as i32)
                                            == ((*(*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_34,
                                            )))
                                            .Class)
                                                .House
                                                as i32)))
                                {
                                    (*placement_distance.offset((cell) as isize)) = 0_u8;
                                    let mut startcell: i16 = cell;
                                    {
                                        let mut distance: u8 = 1_u8;
                                        'loop_: while ((distance as u32)
                                            <= (((*placement_type).Adjacent as u32)
                                                .wrapping_add((1_u32 as u32))))
                                        {
                                            'for_body: {
                                                startcell = (unsafe {
                                                    Adjacent_Cell_153(
                                                        startcell,
                                                        FacingType_FACING_NW,
                                                    )
                                                });
                                                let mut scancell: i16 = startcell;
                                                {
                                                    let mut i: i32 = 0;
                                                    'loop_: while ((i as u32)
                                                        < (unsafe {
                                                            ARRAY_SIZE_168 ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut _scan_facings_256)) , )
                                                        }))
                                                    {
                                                        'for_body: {
                                                            let mut nextcell: i16 = scancell;
                                                            {
                                                                let mut scan: u8 = 0_u8;
                                                                'loop_: while ((scan as u32)
                                                                    <= ((distance as u32)
                                                                        .wrapping_mul(
                                                                            (2_u32 as u32),
                                                                        )))
                                                                {
                                                                    'for_body: {
                                                                        scancell = nextcell;
                                                                        if (unsafe {
                                                                            MouseClass :: In_Radar_14 ( &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)) , scancell , )
                                                                        }) {
                                                                            (*placement_distance
                                                                                .offset(
                                                                                    (scancell)
                                                                                        as isize,
                                                                                )) = (unsafe {
                                                                                min_165 ( ( * placement_distance . offset ( ( scancell ) as isize ) ) , distance , )
                                                                            });
                                                                        }
                                                                        nextcell = (unsafe {
                                                                            Adjacent_Cell_153 ( scancell , (*std::cell::LazyCell::force_mut(&mut *&raw mut _scan_facings_256)) [ ( i ) as usize ] , )
                                                                        });
                                                                    }
                                                                    scan.postfix_inc();
                                                                }
                                                            }
                                                        }
                                                        i.postfix_inc();
                                                    }
                                                }
                                            }
                                            distance.postfix_inc();
                                        }
                                    }
                                }
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
    }
}
static mut _scan_facings_256: std::cell::LazyCell<[FacingType; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            FacingType_FACING_E,
            FacingType_FACING_S,
            FacingType_FACING_W,
            FacingType_FACING_N,
        ]
    });
pub unsafe fn Recalculate_Placement_Distances_257() {
    (unsafe { DLLExportClass::Recalculate_Placement_Distances() });
}
impl DLLExportClass {
    pub unsafe fn Recalculate_Placement_Distances() {
        if !(((*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177))
                as usize])
            .is_null())
        {
            (unsafe {
                let _placement_type: *mut BuildingTypeClass =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
                        [(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentLocalPlayerIndex_177,
                        )) as usize];
                let _placement_distance: *mut u8 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementDistance_183))
                        [(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentLocalPlayerIndex_177,
                        )) as usize]
                        .as_mut_ptr();
                DLLExportClass::Calculate_Placement_Distances(_placement_type, _placement_distance)
            });
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Get_Placement_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177))
                as usize])
            .is_null()
        {
            return false;
        }
        let mut placement_info: *mut CNCPlacementInfoStruct =
            (buffer_in as *mut CNCPlacementInfoStruct);
        let mut memory_needed: u32 = (::std::mem::size_of::<CNCPlacementInfoStruct>() as u32);
        let mut map_cell_x: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX;
        let mut map_cell_y: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY;
        let mut map_cell_width: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth;
        let mut map_cell_height: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
            map_cell_width.postfix_inc();
        }
        if ((map_cell_width) < (128)) {
            map_cell_width.postfix_inc();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
            map_cell_height.postfix_inc();
        }
        if ((map_cell_height) < (128)) {
            map_cell_height.postfix_inc();
        }
        memory_needed = ((memory_needed as usize).wrapping_add(
            (((map_cell_width) * (map_cell_height)) as usize)
                .wrapping_mul((::std::mem::size_of::<CNCPlacementCellInfoStruct>() as usize)),
        )) as u32;
        if (((memory_needed).wrapping_add(128_u32)) >= (buffer_size)) {
            return false;
        }
        (*placement_info).Count = ((map_cell_width) * (map_cell_height));
        let mut index: i32 = 0;
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (map_cell_height)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop_: while ((x) < (map_cell_width)) {
                            'for_body: {
                                let mut cell: i16 = (((((map_cell_x as i16) as i32) + (x))
                                    + (((map_cell_y) + (y))
                                        << (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _map_width_shift_bits_255,
                                        ))))
                                    as i16);
                                let mut pass: bool = (unsafe {
                                    let _placement_type: *mut BuildingTypeClass =
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlacementType_182,
                                        ))
                                            [(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentLocalPlayerIndex_177,
                                            ))
                                                as usize];
                                    let _placement_distance: *mut u8 =
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlacementDistance_183,
                                        ))
                                            [(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentLocalPlayerIndex_177,
                                            ))
                                                as usize]
                                            .as_mut_ptr();
                                    DLLExportClass::Passes_Proximity_Check(
                                        cell,
                                        _placement_type,
                                        _placement_distance,
                                    )
                                });
                                let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                    MouseClass::operator_index_30(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        )),
                                        cell,
                                    )
                                }))
                                    as *mut CellClass);
                                let mut clear: bool = (unsafe {
                                    CellClass::Is_Clear_To_Build(
                                        &raw const (*(cellptr).cast_const()),
                                        (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlacementType_182,
                                        ))
                                            [(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentLocalPlayerIndex_177,
                                            ))
                                                as usize])
                                            .Speed,
                                    )
                                });
                                let placement_cell_info: *mut CNCPlacementCellInfoStruct =
                                    &mut (*(*placement_info)
                                        .CellInfo
                                        .as_mut_ptr()
                                        .add((index.postfix_inc()) as usize));
                                (*placement_cell_info).PassesProximityCheck = pass;
                                (*placement_cell_info).GenerallyClear = clear;
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).ZoneOffset = 0;
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Passes_Proximity_Check(
        mut cell_in: i16,
        mut placement_type: *mut BuildingTypeClass,
        mut placement_distance: *mut u8,
    ) -> bool {
        let mut occupy_list: *const i16 =
            (unsafe { TechnoTypeClass::Occupy_List_4(&raw const (*placement_type), true) });
        'loop_: while (((*occupy_list) as i32) != (32767)) {
            let mut center_cell: i16 =
                (((cell_in as i32) + ((*occupy_list.postfix_inc()) as i32)) as i16);
            if !(unsafe {
                MouseClass::In_Radar_14(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                    center_cell,
                )
            }) {
                return false;
            }
            if (((*placement_distance.offset((center_cell) as isize)) as i32)
                <= (((*placement_type).Adjacent) + (1)))
            {
                return true;
            }
        }
        return false;
    }
}
impl DLLExportClass {
    pub unsafe fn Start_Construction(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            return (unsafe {
                DLLExportClass::Construction_Action(
                    SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION,
                    player_id,
                    buildable_type,
                    buildable_id,
                )
            });
        }
        return (unsafe {
            DLLExportClass::MP_Construction_Action(
                SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION,
                player_id,
                buildable_type,
                buildable_id,
            )
        });
    }
}
impl DLLExportClass {
    pub unsafe fn Hold_Construction(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            return (unsafe {
                DLLExportClass::Construction_Action(
                    SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION,
                    player_id,
                    buildable_type,
                    buildable_id,
                )
            });
        }
        return (unsafe {
            DLLExportClass::MP_Construction_Action(
                SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION,
                player_id,
                buildable_type,
                buildable_id,
            )
        });
    }
}
impl DLLExportClass {
    pub unsafe fn Cancel_Construction(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        return (unsafe {
            DLLExportClass::Cancel_Placement(player_id, buildable_type, buildable_id)
        }) && (if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type
            as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (unsafe {
                DLLExportClass::Construction_Action(
                    SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION,
                    player_id,
                    buildable_type,
                    buildable_id,
                )
            })
        } else {
            (unsafe {
                DLLExportClass::MP_Construction_Action(
                    SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION,
                    player_id,
                    buildable_type,
                    buildable_id,
                )
            })
        });
    }
}
impl DLLExportClass {
    pub unsafe fn Construction_Action(
        mut construction_action: SidebarRequestEnum,
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        {
            let mut c: i32 = 0;
            'loop_: while ((c) < (2)) {
                'for_body: {
                    {
                        let mut b: i32 = 0;
                        'loop_: while ((b)
                            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).Column
                                [(c) as usize]
                                .BuildableCount))
                        {
                            'for_body: {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35))
                                    .Column[(c) as usize]
                                    .Buildables[(b) as usize]
                                    .BuildableID)
                                    == (buildable_id))
                                {
                                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35))
                                        .Column[(c) as usize]
                                        .Buildables[(b) as usize]
                                        .BuildableType)
                                        == (buildable_type))
                                    {
                                        let mut fnumber: i32 = (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        ))
                                        .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .Factory;
                                        let mut spc: i32 = 0;
                                        let mut choice: *const ObjectTypeClass = std::ptr::null();
                                        if ((buildable_type) != (RTTIType_RTTI_SPECIAL as i32)) {
                                            choice = (unsafe {
                                                Fetch_Techno_Type_143(
                                                    ((buildable_type) as RTTIType),
                                                    buildable_id,
                                                )
                                            });
                                        } else {
                                            spc = buildable_id;
                                        }
                                        let mut factory: *mut FactoryClass = (unsafe {
                                            HouseClass::Fetch_Factory(
                                                &raw const (*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_34,
                                                ))
                                                .cast_const()),
                                                ((buildable_type) as RTTIType),
                                            )
                                        });
                                        if ((fnumber) != (-1_i32)) {
                                            factory = (unsafe {
                                                TFixedIHeapClass_FactoryClass_::Raw_Ptr(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Factories_48,
                                                    )),
                                                    fnumber,
                                                )
                                            });
                                        }
                                        if ((spc) == (0)) && (!(choice).is_null()) {
                                            if ((fnumber) == (-1_i32)) && (!((factory).is_null())) {
                                                return (false);
                                            }
                                            if !(factory).is_null() {
                                                switch! ( match ( construction_action as i32 ) { __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION as i32 )  => { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_CANCELED as i32 ) , ) } ) ;
( unsafe { let mut _value: EventClass = <EventClass>::zero_init();EventClass::construct_1(&raw mut _value, ( EventClass_EventEnum_ABANDON as i32 ) , ( ( buildable_type ) as RTTIType ) , buildable_id ) ; QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , ) } ) ;
break ;
}, __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION as i32 )  => { if ( unsafe { FactoryClass :: Is_Building ( &raw const ( * ( factory ) .cast_const() ) , ) } ) { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_SUSPENDED as i32 ) , ) } ) ;
( unsafe { let mut _value: EventClass = <EventClass>::zero_init();EventClass::construct_1(&raw mut _value, ( EventClass_EventEnum_SUSPEND as i32 ) , ( ( buildable_type ) as RTTIType ) , buildable_id ) ; QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , ) } ) ;
} break ;
}, _ => { if ( unsafe { FactoryClass :: Is_Building ( &raw const ( * ( factory ) .cast_const() ) , ) } ) { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , ) } ) ;
return false ;
} else { if ( unsafe { FactoryClass :: Has_Completed ( &raw const ( * ( factory ) .cast_const() ) , ) } ) { let mut pending : *mut TechnoClass = ( unsafe { FactoryClass :: Get_Object ( &raw const ( * ( factory ) .cast_const() ) , ) } ) ;
;
;
if ( ! ( ! ( pending ).is_null() ) ) && ( ( ( unsafe { FactoryClass :: Get_Special_Item ( &raw const ( * ( factory ) .cast_const() ) , ) } ) != 0 ) ) { } else { let mut builder : *mut BuildingClass = ( unsafe { TechnoClass :: Who_Can_Build_Me ( &raw mut ( * pending ) , false , false , ) } ) ;
;
;
if ! ( ! ( builder ).is_null() ) { ( unsafe { let mut _value: EventClass = <EventClass>::zero_init();EventClass::construct_1(&raw mut _value, ( EventClass_EventEnum_ABANDON as i32 ) , ( ( buildable_type ) as RTTIType ) , buildable_id ) ; QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , ) } ) ;
( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , ) } ) ;
} else { if ( ( ( ( unsafe { ObjectClass :: What_Am_I ( &raw const ( * pending ) , ) } ) as i32 ) ) == ( ( RTTIType_RTTI_BUILDING as i32 ) ) ) { if ( ( ( construction_action as i32 ) ) == ( ( SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT as i32 ) ) ) { ( unsafe { HouseClass :: Manual_Place ( &raw mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) , builder , ( pending as *mut BuildingClass ) , ) } ) ;
} } else { } } } } else { if ( ( ( construction_action as i32 ) ) == ( ( SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION as i32 ) ) ) { if ( ( ( ( ( buildable_type ) as RTTIType ) as i32 ) ) == ( ( RTTIType_RTTI_INFANTRYTYPE as i32 ) ) ) { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_TRAINING as i32 ) , ) } ) ;
} else { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_BUILDING as i32 ) , ) } ) ;
} ( unsafe { let mut _value: EventClass = <EventClass>::zero_init();EventClass::construct_1(&raw mut _value, ( EventClass_EventEnum_PRODUCE as i32 ) , ( ( buildable_type ) as RTTIType ) , buildable_id ) ; QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , ) } ) ;
return true ;
} } } }, } );
                                            } else {
                                                'switch: {
                                                    match { ( construction_action as i32 )  } { __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION as i32 ) || __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION as i32 )  => { break 'switch ;
}, _ => { if ( ( ( ( ( buildable_type ) as RTTIType ) as i32 ) ) == ( ( RTTIType_RTTI_INFANTRYTYPE as i32 ) ) ) { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_TRAINING as i32 ) , ) } ) ;
} else { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_BUILDING as i32 ) , ) } ) ;
} ( unsafe { let mut _value: EventClass = <EventClass>::zero_init();EventClass::construct_1(&raw mut _value, ( EventClass_EventEnum_PRODUCE as i32 ) , ( ( buildable_type ) as RTTIType ) , buildable_id ) ; QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , ) } ) ;
( unsafe { Queue_AI_146 ( ) } ) ;
return true ;
}, }
                                                };
                                            }
                                        }
                                    }
                                }
                            }
                            b.postfix_inc();
                        }
                    }
                }
                c.postfix_inc();
            }
        }
        return false;
    }
}
impl DLLExportClass {
    pub unsafe fn MP_Construction_Action(
        mut construction_action: SidebarRequestEnum,
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        let mut context_sidebar: *mut SidebarGlyphxClass =
            (unsafe { DLLExportClass::Get_Current_Context_Sidebar(std::ptr::null_mut()) });
        {
            let mut c: i32 = 0;
            'loop_: while ((c) < (2)) {
                'for_body: {
                    {
                        let mut b: i32 = 0;
                        'loop_: while ((b)
                            < ((*context_sidebar).Column[(c) as usize].BuildableCount))
                        {
                            'for_body: {
                                if (((*context_sidebar).Column[(c) as usize].Buildables
                                    [(b) as usize]
                                    .BuildableID)
                                    == (buildable_id))
                                {
                                    if (((*context_sidebar).Column[(c) as usize].Buildables
                                        [(b) as usize]
                                        .BuildableType)
                                        == (buildable_type))
                                    {
                                        let mut genfactory: i32 = -1_i32;
                                        'switch: {
                                            match { buildable_type } {
                                                __v if __v
                                                    == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                                                {
                                                    genfactory =
                                                        (*(*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut PlayerPtr_34,
                                                        )))
                                                        .InfantryFactory;
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                                                    genfactory =
                                                        (*(*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut PlayerPtr_34,
                                                        )))
                                                        .UnitFactory;
                                                    break 'switch;
                                                }
                                                __v if __v
                                                    == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                                                {
                                                    genfactory =
                                                        (*(*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut PlayerPtr_34,
                                                        )))
                                                        .AircraftFactory;
                                                    break 'switch;
                                                }
                                                __v if __v
                                                    == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                                                {
                                                    genfactory =
                                                        (*(*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut PlayerPtr_34,
                                                        )))
                                                        .BuildingFactory;
                                                    break 'switch;
                                                }
                                                _ => {
                                                    genfactory = -1_i32;
                                                    break 'switch;
                                                }
                                            }
                                        };
                                        let mut fnumber: i32 = (*context_sidebar).Column
                                            [(c) as usize]
                                            .Buildables[(b) as usize]
                                            .Factory;
                                        let mut spc: i32 = 0;
                                        let mut choice: *const ObjectTypeClass = std::ptr::null();
                                        if ((buildable_type) != (RTTIType_RTTI_SPECIAL as i32)) {
                                            choice = (unsafe {
                                                Fetch_Techno_Type_143(
                                                    ((buildable_type) as RTTIType),
                                                    buildable_id,
                                                )
                                            });
                                        } else {
                                            spc = buildable_id;
                                        }
                                        let mut factory: *mut FactoryClass = std::ptr::null_mut();
                                        if ((fnumber) != (-1_i32)) {
                                            factory = (unsafe {
                                                TFixedIHeapClass_FactoryClass_::Raw_Ptr(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Factories_48,
                                                    )),
                                                    fnumber,
                                                )
                                            });
                                        }
                                        if ((spc) == (0)) && (!(choice).is_null()) {
                                            if ((fnumber) == (-1_i32)) && ((genfactory) != (-1_i32))
                                            {
                                                (unsafe {
                                                    DLLExportClass::On_Speech(
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut PlayerPtr_34,
                                                        ))
                                                        .cast_const(),
                                                        (VoxType_VOX_NO_FACTORY as i32),
                                                    )
                                                });
                                                return (false);
                                            }
                                            if !(factory).is_null() {
                                                'switch: {
                                                    match { ( construction_action as i32 )  } { __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION as i32 )  => { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_CANCELED as i32 ) , ) } ) ;
( unsafe { let mut _value: EventClass = <EventClass>::zero_init();EventClass::construct_1(&raw mut _value, ( EventClass_EventEnum_ABANDON as i32 ) , ( ( buildable_type ) as RTTIType ) , buildable_id ) ; QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , ) } ) ;
break 'switch ;
}, __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION as i32 )  => { if ( unsafe { FactoryClass :: Is_Building ( &raw const ( * ( factory ) .cast_const() ) , ) } ) { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_SUSPENDED as i32 ) , ) } ) ;
( unsafe { let mut _value: EventClass = <EventClass>::zero_init();EventClass::construct_1(&raw mut _value, ( EventClass_EventEnum_SUSPEND as i32 ) , ( ( buildable_type ) as RTTIType ) , buildable_id ) ; QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , ) } ) ;
} break 'switch ;
}, _ => { if ( unsafe { FactoryClass :: Is_Building ( &raw const ( * ( factory ) .cast_const() ) , ) } ) { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , ) } ) ;
return false ;
} else { if ( unsafe { FactoryClass :: Has_Completed ( &raw const ( * ( factory ) .cast_const() ) , ) } ) { let mut pending : *mut TechnoClass = ( unsafe { FactoryClass :: Get_Object ( &raw const ( * ( factory ) .cast_const() ) , ) } ) ;
;
;
if ( ! ( ! ( pending ).is_null() ) ) && ( ( ( unsafe { FactoryClass :: Get_Special_Item ( &raw const ( * ( factory ) .cast_const() ) , ) } ) != 0 ) ) { } else { let mut builder : *mut BuildingClass = ( unsafe { TechnoClass :: Who_Can_Build_Me ( &raw mut ( * pending ) , false , false , ) } ) ;
;
;
if ! ( ! ( builder ).is_null() ) { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , ) } ) ;
( unsafe { let mut _value: EventClass = <EventClass>::zero_init();EventClass::construct_1(&raw mut _value, ( EventClass_EventEnum_ABANDON as i32 ) , ( ( buildable_type ) as RTTIType ) , buildable_id ) ; QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , ) } ) ;
} else { if ( ( ( ( unsafe { ObjectClass :: What_Am_I ( &raw const ( * pending ) , ) } ) as i32 ) ) == ( ( RTTIType_RTTI_BUILDING as i32 ) ) ) { if ( ( ( construction_action as i32 ) ) == ( ( SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT as i32 ) ) ) { if ( unsafe { DLLExportClass::Legacy_Render_Enabled ( ) } ) { ( unsafe { HouseClass :: Manual_Place ( &raw mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) , builder , ( pending as *mut BuildingClass ) , ) } ) ;
} else { ( unsafe { Unselect_All_126 ( ) } ) ;
} } } else { } } } } else { if ( ( ( construction_action as i32 ) ) == ( ( SidebarRequestEnum_SIDEBAR_REQUEST_START_CONSTRUCTION as i32 ) ) ) { if ( ( ( ( ( buildable_type ) as RTTIType ) as i32 ) ) == ( ( RTTIType_RTTI_INFANTRYTYPE as i32 ) ) ) { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_TRAINING as i32 ) , ) } ) ;
} else { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_BUILDING as i32 ) , ) } ) ;
} ( unsafe { let mut _value: EventClass = <EventClass>::zero_init();EventClass::construct_1(&raw mut _value, ( EventClass_EventEnum_PRODUCE as i32 ) , ( ( buildable_type ) as RTTIType ) , buildable_id ) ; QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , ) } ) ;
return true ;
} } } break 'switch ;
}, }
                                                };
                                            } else {
                                                'switch: {
                                                    match { ( construction_action as i32 )  } { __v if __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_CANCEL_CONSTRUCTION as i32 ) || __v == ( SidebarRequestEnum_SIDEBAR_REQUEST_HOLD_CONSTRUCTION as i32 )  => { break 'switch ;
}, _ => { if ( ( ( ( ( buildable_type ) as RTTIType ) as i32 ) ) == ( ( RTTIType_RTTI_INFANTRYTYPE as i32 ) ) ) { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_TRAINING as i32 ) , ) } ) ;
} else { ( unsafe { DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_BUILDING as i32 ) , ) } ) ;
} ( unsafe { let mut _value: EventClass = <EventClass>::zero_init();EventClass::construct_1(&raw mut _value, ( EventClass_EventEnum_PRODUCE as i32 ) , ( ( buildable_type ) as RTTIType ) , buildable_id ) ; QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , ) } ) ;
( unsafe { DLLExportClass::Glyphx_Queue_AI ( ) } ) ;
return true ;
}, }
                                                };
                                            }
                                        }
                                    }
                                }
                            }
                            b.postfix_inc();
                        }
                    }
                }
                c.postfix_inc();
            }
        }
        return false;
    }
}
impl DLLExportClass {
    pub unsafe fn Start_Placement(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        let mut building: *mut BuildingClass = (unsafe {
            DLLExportClass::Get_Pending_Placement_Object(player_id, buildable_type, buildable_id)
        });
        if !(building).is_null() {
            let mut tech: *const TechnoTypeClass =
                (unsafe { Fetch_Techno_Type_143(((buildable_type) as RTTIType), buildable_id) });
            if !(tech).is_null() {
                let mut building_type: *mut BuildingTypeClass = (tech as *mut BuildingTypeClass);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177))
                        as usize] = building_type;
                (unsafe { DLLExportClass::Recalculate_Placement_Distances() });
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
                    == (GameEnum_GAME_NORMAL as i32))
                {
                    return (unsafe {
                        DLLExportClass::Construction_Action(
                            SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT,
                            player_id,
                            buildable_type,
                            buildable_id,
                        )
                    });
                }
                return (unsafe {
                    DLLExportClass::MP_Construction_Action(
                        SidebarRequestEnum_SIDEBAR_REQUEST_START_PLACEMENT,
                        player_id,
                        buildable_type,
                        buildable_id,
                    )
                });
            }
        }
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Cancel_Placement(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177))
                as usize] = std::ptr::null_mut();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).PendingObjectPtr =
            std::ptr::null_mut();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).PendingObject =
            std::ptr::null_mut();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).PendingHouse =
            HousesType_HOUSE_NONE;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).IsTargettingMode =
            (SpecialWeaponType_SPC_NONE != 0);
        (unsafe {
            MouseClass::Set_Cursor_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                0,
            )
        });
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Place(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
        mut cell_x: i16,
        mut cell_y: i16,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        };
        let mut building: *mut BuildingClass = (unsafe {
            DLLExportClass::Get_Pending_Placement_Object(player_id, buildable_type, buildable_id)
        });
        if !(building).is_null() {
            let mut tech: *const TechnoTypeClass =
                (unsafe { Fetch_Techno_Type_143(((buildable_type) as RTTIType), buildable_id) });
            if !(tech).is_null() {
                let mut building_type: *mut BuildingTypeClass = (tech as *mut BuildingTypeClass);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177))
                        as usize] = building_type;
                let mut map_cell_x: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX;
                let mut map_cell_y: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY;
                let mut map_cell_width: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth;
                let mut map_cell_height: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight;
                if ((map_cell_x) > (0)) {
                    map_cell_x.postfix_dec();
                    map_cell_width.postfix_inc();
                }
                if ((map_cell_y) > (0)) {
                    map_cell_y.postfix_dec();
                    map_cell_height.postfix_inc();
                }
                let mut cell: i16 = ((((((map_cell_x) + (cell_x as i32)) as i16) as i32)
                    + (((map_cell_y) + (cell_y as i32))
                        << (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut _map_width_shift_bits_258,
                        )))) as i16);
                if (unsafe {
                    HouseClass::Place_Object(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))),
                        (unsafe { ObjectClass::What_Am_I(&raw const (*building)) }),
                        (((cell as i32)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).ZoneOffset))
                            as i16),
                    )
                }) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
                        [(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentLocalPlayerIndex_177,
                        )) as usize] = std::ptr::null_mut();
                }
            }
        }
        return true;
    }
}
static mut _map_width_shift_bits_258: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 7 });
impl DLLExportClass {
    pub unsafe fn Get_Pending_Placement_Object(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
    ) -> *mut BuildingClass {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            {
                let mut c: i32 = 0;
                'loop_: while ((c) < (2)) {
                    'for_body: {
                        {
                            let mut b: i32 = 0;
                            'loop_: while ((b)
                                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).Column
                                    [(c) as usize]
                                    .BuildableCount))
                            {
                                'for_body: {
                                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35))
                                        .Column[(c) as usize]
                                        .Buildables[(b) as usize]
                                        .BuildableID)
                                        == (buildable_id))
                                    {
                                        if (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        ))
                                        .Column[(c) as usize]
                                            .Buildables[(b) as usize]
                                            .BuildableType)
                                            == (buildable_type))
                                        {
                                            let mut genfactory: i32 = -1_i32;
                                            'switch: {
                                                match { buildable_type } {
                                                    __v if __v
                                                        == (RTTIType_RTTI_INFANTRYTYPE as i32) =>
                                                    {
                                                        genfactory =
                                                            (*(*std::cell::LazyCell::force_mut(
                                                                &mut *&raw mut PlayerPtr_34,
                                                            )))
                                                            .InfantryFactory;
                                                        break 'switch;
                                                    }
                                                    __v if __v
                                                        == (RTTIType_RTTI_UNITTYPE as i32) =>
                                                    {
                                                        genfactory =
                                                            (*(*std::cell::LazyCell::force_mut(
                                                                &mut *&raw mut PlayerPtr_34,
                                                            )))
                                                            .UnitFactory;
                                                        break 'switch;
                                                    }
                                                    __v if __v
                                                        == (RTTIType_RTTI_AIRCRAFTTYPE as i32) =>
                                                    {
                                                        genfactory =
                                                            (*(*std::cell::LazyCell::force_mut(
                                                                &mut *&raw mut PlayerPtr_34,
                                                            )))
                                                            .AircraftFactory;
                                                        break 'switch;
                                                    }
                                                    __v if __v
                                                        == (RTTIType_RTTI_BUILDINGTYPE as i32) =>
                                                    {
                                                        genfactory =
                                                            (*(*std::cell::LazyCell::force_mut(
                                                                &mut *&raw mut PlayerPtr_34,
                                                            )))
                                                            .BuildingFactory;
                                                        break 'switch;
                                                    }
                                                    _ => {
                                                        genfactory = -1_i32;
                                                        break 'switch;
                                                    }
                                                }
                                            };
                                            let mut fnumber: i32 =
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_35,
                                                ))
                                                .Column
                                                    [(c) as usize]
                                                    .Buildables
                                                    [(b) as usize]
                                                    .Factory;
                                            let mut spc: i32 = 0;
                                            let mut choice: *const ObjectTypeClass =
                                                std::ptr::null();
                                            if ((buildable_type) != (RTTIType_RTTI_SPECIAL as i32))
                                            {
                                                choice = (unsafe {
                                                    Fetch_Techno_Type_143(
                                                        ((buildable_type) as RTTIType),
                                                        buildable_id,
                                                    )
                                                });
                                            } else {
                                                spc = buildable_id;
                                            }
                                            let mut factory: *mut FactoryClass =
                                                std::ptr::null_mut();
                                            if ((fnumber) != (-1_i32)) {
                                                factory = (unsafe {
                                                    TFixedIHeapClass_FactoryClass_::Raw_Ptr(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Factories_48,
                                                        )),
                                                        fnumber,
                                                    )
                                                });
                                            }
                                            if ((spc) == (0)) && (!(choice).is_null()) {
                                                if ((fnumber) == (-1_i32))
                                                    && ((genfactory) != (-1_i32))
                                                {
                                                    return std::ptr::null_mut();
                                                }
                                                if !(factory).is_null() {
                                                    if (unsafe {
                                                        FactoryClass::Has_Completed(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    }) {
                                                        let mut pending: *mut TechnoClass = (unsafe {
                                                            FactoryClass::Get_Object(
                                                                &raw const (*(factory)
                                                                    .cast_const()),
                                                            )
                                                        });
                                                        if (!(!(pending).is_null()))
                                                            && ((unsafe {
                                                                FactoryClass::Get_Special_Item(
                                                                    &raw const (*(factory)
                                                                        .cast_const()),
                                                                )
                                                            }) != 0)
                                                        {
                                                        } else {
                                                            let mut builder: *mut BuildingClass =
                                                                (unsafe {
                                                                    TechnoClass::Who_Can_Build_Me(
                                                                        &raw mut (*pending),
                                                                        false,
                                                                        false,
                                                                    )
                                                                });
                                                            if !(!(builder).is_null()) {
                                                                (unsafe {
                                                                    let mut _value: EventClass =
                                                                        <EventClass>::zero_init();
                                                                    EventClass::construct_2(&raw mut _value, ( EventClass_EventEnum_ABANDON as i32 ) , buildable_type , buildable_id ) ;
                                                                    QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , )
                                                                });
                                                                (unsafe {
                                                                    DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , )
                                                                });
                                                            } else {
                                                                if (((unsafe {
                                                                    ObjectClass::What_Am_I(
                                                                        &raw const (*pending),
                                                                    )
                                                                })
                                                                    as i32)
                                                                    == (RTTIType_RTTI_BUILDING
                                                                        as i32))
                                                                {
                                                                    return (pending
                                                                        as *mut BuildingClass);
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                b.postfix_inc();
                            }
                        }
                    }
                    c.postfix_inc();
                }
            }
        } else {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                let mut context_sidebar: *mut SidebarGlyphxClass =
                    (unsafe { DLLExportClass::Get_Current_Context_Sidebar(std::ptr::null_mut()) });
                {
                    let mut c: i32 = 0;
                    'loop_: while ((c) < (2)) {
                        'for_body: {
                            {
                                let mut b: i32 = 0;
                                'loop_: while ((b)
                                    < ((*context_sidebar).Column[(c) as usize].BuildableCount))
                                {
                                    'for_body: {
                                        if (((*context_sidebar).Column[(c) as usize].Buildables
                                            [(b) as usize]
                                            .BuildableID)
                                            == (buildable_id))
                                        {
                                            if (((*context_sidebar).Column[(c) as usize]
                                                .Buildables
                                                [(b) as usize]
                                                .BuildableType)
                                                == (buildable_type))
                                            {
                                                let mut genfactory: i32 = -1_i32;
                                                'switch: {
                                                    match { buildable_type } {
                                                        __v if __v
                                                            == (RTTIType_RTTI_INFANTRYTYPE
                                                                as i32) =>
                                                        {
                                                            genfactory = ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) . InfantryFactory ;
                                                            break 'switch;
                                                        }
                                                        __v if __v
                                                            == (RTTIType_RTTI_UNITTYPE as i32) =>
                                                        {
                                                            genfactory = ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) . UnitFactory ;
                                                            break 'switch;
                                                        }
                                                        __v if __v
                                                            == (RTTIType_RTTI_AIRCRAFTTYPE
                                                                as i32) =>
                                                        {
                                                            genfactory = ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) . AircraftFactory ;
                                                            break 'switch;
                                                        }
                                                        __v if __v
                                                            == (RTTIType_RTTI_BUILDINGTYPE
                                                                as i32) =>
                                                        {
                                                            genfactory = ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) . BuildingFactory ;
                                                            break 'switch;
                                                        }
                                                        _ => {
                                                            genfactory = -1_i32;
                                                            break 'switch;
                                                        }
                                                    }
                                                };
                                                let mut fnumber: i32 = (*context_sidebar).Column
                                                    [(c) as usize]
                                                    .Buildables
                                                    [(b) as usize]
                                                    .Factory;
                                                let mut spc: i32 = 0;
                                                let mut choice: *const ObjectTypeClass =
                                                    std::ptr::null();
                                                if ((buildable_type)
                                                    != (RTTIType_RTTI_SPECIAL as i32))
                                                {
                                                    choice = (unsafe {
                                                        Fetch_Techno_Type_143(
                                                            ((buildable_type) as RTTIType),
                                                            buildable_id,
                                                        )
                                                    });
                                                } else {
                                                    spc = buildable_id;
                                                }
                                                let mut factory: *mut FactoryClass =
                                                    std::ptr::null_mut();
                                                if ((fnumber) != (-1_i32)) {
                                                    factory = (unsafe {
                                                        TFixedIHeapClass_FactoryClass_ :: Raw_Ptr ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_48)) , fnumber , )
                                                    });
                                                }
                                                if ((spc) == (0)) && (!(choice).is_null()) {
                                                    if ((fnumber) == (-1_i32))
                                                        && ((genfactory) != (-1_i32))
                                                    {
                                                        return std::ptr::null_mut();
                                                    }
                                                    if !(factory).is_null() {
                                                        if (unsafe {
                                                            FactoryClass::Has_Completed(
                                                                &raw const (*(factory)
                                                                    .cast_const()),
                                                            )
                                                        }) {
                                                            let mut pending: *mut TechnoClass = (unsafe {
                                                                FactoryClass::Get_Object(
                                                                    &raw const (*(factory)
                                                                        .cast_const()),
                                                                )
                                                            });
                                                            if (!(!(pending).is_null()))
                                                                && ((unsafe {
                                                                    FactoryClass::Get_Special_Item(
                                                                        &raw const (*(factory)
                                                                            .cast_const()),
                                                                    )
                                                                }) != 0)
                                                            {
                                                            } else {
                                                                let mut builder : *mut BuildingClass = ( unsafe { TechnoClass :: Who_Can_Build_Me ( &raw mut ( * pending ) , false , false , ) } ) ;
                                                                if !(!(builder).is_null()) {
                                                                    (unsafe {
                                                                        let mut _value: EventClass =
                                                                            <EventClass>::zero_init(
                                                                            );
                                                                        EventClass::construct_2(&raw mut _value, ( EventClass_EventEnum_ABANDON as i32 ) , buildable_type , buildable_id ) ;
                                                                        QueueClass_EventClass__256_ :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)) , & mut _value , )
                                                                    });
                                                                    (unsafe {
                                                                        DLLExportClass::On_Speech ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) ) .cast_const() , ( VoxType_VOX_NO_FACTORY as i32 ) , )
                                                                    });
                                                                } else {
                                                                    if (((unsafe {
                                                                        ObjectClass::What_Am_I(
                                                                            &raw const (*pending),
                                                                        )
                                                                    })
                                                                        as i32)
                                                                        == (RTTIType_RTTI_BUILDING
                                                                            as i32))
                                                                    {
                                                                        return (pending
                                                                            as *mut BuildingClass);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    b.postfix_inc();
                                }
                            }
                        }
                        c.postfix_inc();
                    }
                }
            }
        }
        return std::ptr::null_mut();
    }
}
impl DLLExportClass {
    pub unsafe fn Place_Super_Weapon(
        mut player_id: u64,
        mut buildable_type: i32,
        mut buildable_id: i32,
        mut x: i32,
        mut y: i32,
    ) -> bool {
        if ((buildable_type) != (RTTIType_RTTI_SPECIAL as i32)) {
            return false;
        }
        let mut coord: u32 = (unsafe {
            MouseClass::Pixel_To_Coord(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_111(coord) });
        let mut weapon_type: SpecialWeaponType = ((buildable_id) as SpecialWeaponType);
        (unsafe {
            let mut _value: EventClass = <EventClass>::zero_init();
            EventClass::construct_2(
                &raw mut _value,
                (EventClass_EventEnum_SPECIAL_PLACE as i32),
                (weapon_type as i32),
                (cell as i32),
            );
            QueueClass_EventClass__256_::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)),
                &mut _value,
            )
        });
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Create_Control_Group(mut control_group_index: u8) -> bool {
        (unsafe { Handle_Team_127((control_group_index as i32), 2) });
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Add_To_Control_Group(mut control_group_index: u8) -> bool {
        (unsafe { Handle_Team_127((control_group_index as i32), 1) });
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Toggle_Control_Group_Selection(mut control_group_index: u8) -> bool {
        (unsafe { Handle_Team_127((control_group_index as i32), 0) });
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Get_Shroud_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        };
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        TFixedIHeapClass_UnitClass_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            TFixedIHeapClass_UnitClass_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                                index,
                            )
                        });
                        if (((*(*obj).Class).IsGapper) && ((*obj).IsActive))
                            && ((*obj).Strength != 0)
                        {
                            if !(unsafe {
                                HouseClass::Is_Ally_4(
                                    &raw const (*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const (*obj).House)
                                    })
                                    .cast_const()),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))
                                        .cast_const(),
                                )
                            }) {
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut _shroud_bits_259,
                                ))[(index) as usize] = (unsafe {
                                    ObjectClass::Apply_Temporary_Jamming_Shroud(
                                        &raw mut (*obj),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_34,
                                        )),
                                    )
                                });
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        let mut shroud: *mut CNCShroudStruct = (buffer_in as *mut CNCShroudStruct);
        let mut memory_needed: u32 =
            (((::std::mem::size_of::<CNCShroudStruct>() as usize).wrapping_add(256_usize)) as u32);
        let mut entry_index: i32 = 0;
        let mut map_cell_x: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX;
        let mut map_cell_y: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY;
        let mut map_cell_width: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth;
        let mut map_cell_height: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
            map_cell_width.postfix_inc();
        }
        if ((map_cell_width) < (128)) {
            map_cell_width.postfix_inc();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
            map_cell_height.postfix_inc();
        }
        if ((map_cell_height) < (128)) {
            map_cell_height.postfix_inc();
        }
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (map_cell_height)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop_: while ((x) < (map_cell_width)) {
                            'for_body: {
                                let mut cell: i16 = (unsafe {
                                    XY_Cell_110(((map_cell_x) + (x)), ((map_cell_y) + (y)))
                                });
                                let mut coord: u32 = ((((unsafe { Cell_Coord_118(cell) }) as i64)
                                    & (4278255360_i64))
                                    as u32);
                                memory_needed = ((memory_needed as usize).wrapping_add(
                                    (::std::mem::size_of::<CNCShroudEntryStruct>() as usize),
                                )) as u32;
                                if ((memory_needed) >= (buffer_size)) {
                                    return false;
                                }
                                let mut xpixel: i32 = 0_i32;
                                let mut ypixel: i32 = 0_i32;
                                (unsafe {
                                    MouseClass::Coord_To_Pixel_4(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        )),
                                        coord,
                                        &mut xpixel,
                                        &mut ypixel,
                                    )
                                });
                                let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                    MouseClass::operator_index_30(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        )),
                                        (unsafe { Coord_Cell_111(coord) }),
                                    )
                                }))
                                    as *mut CellClass);
                                let shroud_entry: *mut CNCShroudEntryStruct = &mut (*(*shroud)
                                    .Entries
                                    .as_mut_ptr()
                                    .add((entry_index) as usize));
                                (*shroud_entry).IsVisible = (unsafe {
                                    CellClass::Is_Visible(
                                        &raw const (*(cellptr).cast_const()),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_34,
                                        )),
                                    )
                                });
                                (*shroud_entry).IsMapped = (unsafe {
                                    CellClass::Is_Mapped(
                                        &raw const (*(cellptr).cast_const()),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_34,
                                        )),
                                    )
                                });
                                (*shroud_entry).IsJamming = (unsafe {
                                    CellClass::Is_Jamming(
                                        &raw const (*(cellptr).cast_const()),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_34,
                                        )),
                                    )
                                });
                                (*shroud_entry).ShadowIndex = (-1_i32 as libc::c_char);
                                if (*shroud_entry).IsMapped {
                                    if !((*shroud_entry).IsVisible) {
                                        (*shroud_entry).ShadowIndex = ((unsafe {
                                            MouseClass::Cell_Shadow_19(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_35,
                                                )),
                                                cell,
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_34,
                                                )),
                                            )
                                        })
                                            as libc::c_char);
                                    }
                                }
                                entry_index.postfix_inc();
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
        (*shroud).Count = entry_index;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        TFixedIHeapClass_UnitClass_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            TFixedIHeapClass_UnitClass_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                                index,
                            )
                        });
                        if (((*(*obj).Class).IsGapper) && ((*obj).IsActive))
                            && ((*obj).Strength != 0)
                        {
                            if !(unsafe {
                                HouseClass::Is_Ally_4(
                                    &raw const (*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const (*obj).House)
                                    })
                                    .cast_const()),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))
                                        .cast_const(),
                                )
                            }) {
                                (unsafe {
                                    ObjectClass::Unapply_Temporary_Jamming_Shroud_19(
                                        &raw mut (*obj),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_34,
                                        )),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut _shroud_bits_259,
                                        ))[(index) as usize],
                                    )
                                });
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return true;
    }
}
static mut _shroud_bits_259: std::cell::LazyCell<[u32; 500]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32; 500] });
impl DLLExportClass {
    pub unsafe fn Get_Occupier_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        ();
        let mut occupiers: *mut CNCOccupierHeaderStruct =
            (buffer_in as *mut CNCOccupierHeaderStruct);
        let mut entry: *mut CNCOccupierEntryHeaderStruct =
            (occupiers.offset((1_u32) as isize) as *mut CNCOccupierEntryHeaderStruct);
        (*occupiers).Count = 0;
        let mut memory_needed: u32 = (::std::mem::size_of::<CNCOccupierHeaderStruct>() as u32);
        let mut map_cell_x: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX;
        let mut map_cell_y: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY;
        let mut map_cell_width: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth;
        let mut map_cell_height: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
            map_cell_width.postfix_inc();
        }
        if ((map_cell_width) < (128)) {
            map_cell_width.postfix_inc();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
            map_cell_height.postfix_inc();
        }
        if ((map_cell_height) < (128)) {
            map_cell_height.postfix_inc();
        }
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (map_cell_height)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop_: while ((x) < (map_cell_width)) {
                            'for_body: {
                                let mut cell: i16 = (unsafe {
                                    XY_Cell_110(((map_cell_x) + (x)), ((map_cell_y) + (y)))
                                });
                                let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                    MouseClass::operator_index_30(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        )),
                                        cell,
                                    )
                                }))
                                    as *mut CellClass);
                                let mut occupier_count: i32 = 0;
                                let mut optr: *mut ObjectClass = (unsafe {
                                    CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const()))
                                });
                                'loop_: while !((optr).is_null()) {
                                    occupier_count.postfix_inc();
                                    optr = (*optr).Next;
                                }
                                memory_needed = ((memory_needed as usize).wrapping_add(
                                    (::std::mem::size_of::<CNCOccupierEntryHeaderStruct>()
                                        as usize)
                                        .wrapping_add(
                                            ((::std::mem::size_of::<CNCOccupierObjectStruct>()
                                                as usize)
                                                .wrapping_mul((occupier_count as usize))),
                                        ),
                                )) as u32;
                                if ((memory_needed) >= (buffer_size)) {
                                    return false;
                                }
                                let mut occupier: *mut CNCOccupierObjectStruct = (entry
                                    .offset((1_u32) as isize)
                                    as *mut CNCOccupierObjectStruct);
                                (*entry).Count = 0;
                                optr = (unsafe {
                                    CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const()))
                                });
                                {
                                    let mut i: i32 = 0;
                                    'loop_: while ((i) < (occupier_count)) {
                                        'for_body: {
                                            let mut object: CNCObjectStruct =
                                                <CNCObjectStruct>::default();
                                            (unsafe {
                                                DLLExportClass::Convert_Type(
                                                    (optr).cast_const(),
                                                    &mut object,
                                                )
                                            });
                                            (*occupier).Type = object.Type;
                                            (*occupier).ID = object.ID;
                                            optr = (*optr).Next;
                                        }
                                        {
                                            {
                                                i.postfix_inc();
                                                occupier.postfix_inc()
                                            };
                                            (*entry).Count.postfix_inc()
                                        };
                                    }
                                }
                                entry = (occupier.offset((1_u32) as isize)
                                    as *mut CNCOccupierEntryHeaderStruct);
                            }
                            {
                                x.postfix_inc();
                                (*occupiers).Count.postfix_inc()
                            };
                        }
                    }
                }
                y.postfix_inc();
            }
        }
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Get_Player_Info_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return false;
        }
        let mut player_info: *mut CNCPlayerInfoStruct = (buffer_in as *mut CNCPlayerInfoStruct);
        let mut memory_needed: u32 = (((::std::mem::size_of::<CNCPlayerInfoStruct>() as usize)
            .wrapping_add(32_usize)) as u32);
        if ((memory_needed) >= (buffer_size)) {
            return false;
        }
        (*player_info).GlyphxPlayerID = 0_u64;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).is_null() {
            return false;
        }
        if ((unsafe {
            DynamicVectorClass_NodeNameTag_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
            )
        }) > (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177)))
        {
            (unsafe {
                strncpy_216(
                    (&mut (*player_info).Name[(0) as usize] as *mut libc::c_char),
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                                .Players,
                            (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentLocalPlayerIndex_177,
                            )),
                        )
                    })))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    12_usize,
                )
            });
        }
        (*player_info).Name[((12) - (1)) as usize] = (0 as libc::c_char);
        (*player_info).House = ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
            .Class)
            .House as u8);
        (*player_info).AllyFlags = (unsafe {
            HouseClass::Get_Ally_Flags(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))
                    .cast_const()),
            )
        });
        if ((unsafe {
            DynamicVectorClass_NodeNameTag_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
            )
        }) > (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177)))
        {
            (*player_info).ColorIndex = ((*(*(unsafe {
                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Players,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177)),
                )
            })))
            .anon_16
            .Player
            .Color as i32);
        } else {
            (*player_info).ColorIndex =
                if (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Class)
                    .House as i32)
                    == (HousesType_HOUSE_USSR as i32))
                {
                    2
                } else {
                    1
                };
        }
        (*player_info).GlyphxPlayerID = player_id;
        (*player_info).HomeCellX = ((unsafe {
            Cell_X_112(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MultiplayerStartPositions_181))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177))
                        as usize],
            )
        }) as u8);
        (*player_info).HomeCellY = ((unsafe {
            Cell_Y_113(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MultiplayerStartPositions_181))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177))
                        as usize],
            )
        }) as u8);
        (*player_info).IsDefeated =
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).IsDefeated;
        (*player_info).SpiedPowerFlags = 0_u32;
        (*player_info).SpiedMoneyFlags = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    TFixedIHeapClass_HouseClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_49)),
                    )
                }))
            {
                'for_body: {
                    let mut house: *mut HouseClass = (unsafe {
                        TFixedIHeapClass_HouseClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_49)),
                            i,
                        )
                    });
                    if (((!((house).is_null())) && ((*house).IsActive))
                        && ((house)
                            != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))))
                        && (unsafe {
                            HouseClass::Is_Ally_4(
                                &raw const (*(house).cast_const()),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))
                                    .cast_const(),
                            )
                        })
                    {
                        (*player_info).SpiedPowerFlags |=
                            ((1_u32) << ((*(*house).Class).House as i32));
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    TFixedIHeapClass_BuildingClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_46)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        TFixedIHeapClass_BuildingClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_46)),
                            i,
                        )
                    });
                    if ((!((building).is_null())) && ((*building).IsActive))
                        && (((unsafe { TechnoClass::Spied_By(&raw const (*building)) })
                            & ((1_u32)
                                << ((*(*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_34,
                                )))
                                .Class)
                                    .House as i32)))
                            != 0)
                    {
                        if (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_POWER,
                            )
                        }) || (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_ADVANCED_POWER,
                            )
                        }) {
                            (*player_info).SpiedPowerFlags |= ((1_u32)
                                << ((*(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*building).House)
                                }))
                                .Class)
                                    .House as i32));
                        } else if (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_REFINERY,
                            )
                        }) || (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_STORAGE,
                            )
                        }) {
                            (*player_info).SpiedMoneyFlags |= ((1_u32)
                                << ((*(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*building).House)
                                }))
                                .Class)
                                    .House as i32));
                        }
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut house: libc::c_char = (0 as libc::c_char);
            'loop_: while ((house as i32) < (32)) {
                'for_body: {
                    let mut hptr: *mut HouseClass =
                        (unsafe { HouseClass::As_Pointer(((house) as HousesType)) });
                    if (!((hptr).is_null())) && ((*hptr).IsActive) {
                        if ((((*player_info).SpiedPowerFlags) & ((1_u32) << (house as i32))) != 0) {
                            (*player_info).SpiedInfo[(house) as usize].Power = (*hptr).Power;
                            (*player_info).SpiedInfo[(house) as usize].Drain = (*hptr).Drain;
                        }
                        if ((((*player_info).SpiedMoneyFlags) & ((1_u32) << (house as i32))) != 0) {
                            (*player_info).SpiedInfo[(house) as usize].Money = (unsafe {
                                HouseClass::Available_Money(&raw const (*(hptr).cast_const()))
                            });
                        }
                    }
                }
                house.prefix_inc();
            }
        }
        if ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_58)),
            )
        }) > (0))
        {
            let mut object: CNCObjectStruct = <CNCObjectStruct>::default();
            (unsafe {
                DLLExportClass::Convert_Type(
                    (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_58,
                            )),
                            0,
                        )
                    })
                    .cast_const(),
                    &mut object,
                )
            });
            (*player_info).SelectedID = object.ID;
            (*player_info).SelectedType = object.Type;
            let left: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX;
            let right: i32 = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35))
                .MapCellX)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth))
                - (1));
            let top: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY;
            let bottom: i32 = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35))
                .MapCellY)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight))
                - (1));
            let mut action_object: *mut ObjectClass = std::ptr::null_mut();
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_58,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut object: *mut ObjectClass = (unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_58,
                                )),
                                i,
                            )
                        });
                        if (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) })
                        {
                            let mut techno: *mut TechnoClass = (object as *mut TechnoClass);
                            if (!(((*(unsafe {
                                TechnoClass::Techno_Type_Class(&raw const (*(techno).cast_const()))
                            }))
                            .PrimaryWeapon)
                                .is_null()))
                                || (!(((*(unsafe {
                                    TechnoClass::Techno_Type_Class(
                                        &raw const (*(techno).cast_const()),
                                    )
                                }))
                                .SecondaryWeapon)
                                    .is_null()))
                            {
                                action_object = object;
                                break 'loop_;
                            }
                        }
                    }
                    i.prefix_inc();
                }
            }
            if (action_object).is_null() {
                action_object = (unsafe {
                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_58)),
                        0,
                    )
                });
            }
            let mut index: i32 = 0;
            {
                let mut y: i32 = top;
                'loop_: while ((y) <= (bottom)) {
                    'for_body: {
                        {
                            let mut x: i32 = left;
                            'loop_: while ((x) <= (right)) {
                                'for_body: {
                                    (unsafe {
                                        let _type_: ActionType = (unsafe {
                                            ObjectClass::What_Action(
                                                &raw const (*(action_object).cast_const()),
                                                (unsafe { XY_Cell_110(x, y) }),
                                            )
                                        });
                                        let _object: *mut ObjectClass = if ((unsafe {
                                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_58,
                                                )),
                                            )
                                        }) == (1))
                                        {
                                            action_object
                                        } else {
                                            std::ptr::null_mut()
                                        };
                                        let _target: i32 = (unsafe {
                                            As_Target_154((unsafe { XY_Cell_110(x, y) }))
                                        });
                                        DLLExportClass::Convert_Action_Type(
                                            _type_,
                                            _object,
                                            _target,
                                            &mut (*player_info).ActionWithSelected
                                                [(index) as usize],
                                        )
                                    });
                                }
                                {
                                    x.prefix_inc();
                                    index.prefix_inc()
                                };
                            }
                        }
                    }
                    y.prefix_inc();
                }
            }
            (*player_info).ActionWithSelectedCount =
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth)
                    * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight))
                    as u32);
        } else {
            (*player_info).SelectedID = -1_i32;
            (*player_info).SelectedType = DllObjectTypeEnum_UNKNOWN;
            (*player_info).ActionWithSelectedCount = 0_u32;
        }
        (*player_info).ScreenShake =
            ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).ScreenShakeTime
                as u32);
        (*player_info).IsRadarJammed = (unsafe {
            MouseClass::Get_Jammed_21(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)),
            )
        });
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Get_Dynamic_Map_State(
        mut player_id: u64,
        mut buffer_in: *mut u8,
        mut buffer_size: u32,
    ) -> bool {
        player_id;
        let mut dynamic_map: *mut CNCDynamicMapStruct = (buffer_in as *mut CNCDynamicMapStruct);
        let mut memory_needed: u32 = (((::std::mem::size_of::<CNCDynamicMapStruct>() as usize)
            .wrapping_add(256_usize)) as u32);
        let mut entry_index: i32 = 0;
        let mut map_cell_x: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX;
        let mut map_cell_y: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY;
        let mut map_cell_width: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth;
        let mut map_cell_height: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight;
        if ((map_cell_x) > (0)) {
            map_cell_x.postfix_dec();
            map_cell_width.postfix_inc();
        }
        if ((map_cell_width) < (128)) {
            map_cell_width.postfix_inc();
        }
        if ((map_cell_y) > (0)) {
            map_cell_y.postfix_dec();
            map_cell_height.postfix_inc();
        }
        if ((map_cell_height) < (128)) {
            map_cell_height.postfix_inc();
        }
        let mut cell_index: i32 = 0;
        let mut debug_output: bool = false;
        (unsafe { DLLExportClass::Adjust_Internal_View(true) });
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (map_cell_height)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop_: while ((x) < (map_cell_width)) {
                            'for_body: {
                                let mut cell: i16 = (unsafe {
                                    XY_Cell_110(((map_cell_x) + (x)), ((map_cell_y) + (y)))
                                });
                                let mut coord: u32 = ((((unsafe { Cell_Coord_118(cell) }) as i64)
                                    & (4278255360_i64))
                                    as u32);
                                memory_needed = ((memory_needed as usize).wrapping_add(
                                    ((::std::mem::size_of::<CNCDynamicMapEntryStruct>() as usize)
                                        .wrapping_mul(2_usize)
                                        as usize),
                                )) as u32;
                                if ((memory_needed) >= (buffer_size)) {
                                    return false;
                                }
                                let mut xpixel: i32 = 0_i32;
                                let mut ypixel: i32 = 0_i32;
                                if (unsafe {
                                    MouseClass::Coord_To_Pixel_4(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        )),
                                        coord,
                                        &mut xpixel,
                                        &mut ypixel,
                                    )
                                }) {
                                    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                        MouseClass::operator_index_30(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_35,
                                            )),
                                            (unsafe { Coord_Cell_111(coord) }),
                                        )
                                    }))
                                        as *mut CellClass);
                                    if ((((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_36,
                                    ))
                                    .Type as i32)
                                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                        || ((*cellptr).IsMapped))
                                        || (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Debug_Unshroud_80,
                                        ))
                                    {
                                        (unsafe {
                                            DLLExportClass::Cell_Class_Draw_It(
                                                dynamic_map,
                                                &mut entry_index,
                                                cellptr,
                                                xpixel,
                                                ypixel,
                                                debug_output,
                                            )
                                        });
                                    }
                                }
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
        if (entry_index != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _call_count_260)).postfix_inc();
        }
        (*dynamic_map).Count = entry_index;
        (*dynamic_map).VortexActive = (unsafe {
            ChronalVortexClass::Is_Active(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_60)),
            )
        });
        (*dynamic_map).VortexX = (unsafe {
            Coord_X_114(
                (unsafe {
                    ChronalVortexClass::Get_Position(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut ChronalVortex_60,
                        )),
                    )
                }),
            )
        });
        (*dynamic_map).VortexY = (unsafe {
            Coord_Y_115(
                (unsafe {
                    ChronalVortexClass::Get_Position(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut ChronalVortex_60,
                        )),
                    )
                }),
            )
        });
        (*dynamic_map).VortexWidth = (unsafe { Pixel_To_Lepton_119(64) });
        (*dynamic_map).VortexHeight = (unsafe { Pixel_To_Lepton_119(64) });
        return true;
    }
}
static mut _call_count_260: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
impl DLLExportClass {
    pub unsafe fn Cell_Class_Draw_It(
        mut dynamic_map: *mut CNCDynamicMapStruct,
        entry_index: *mut i32,
        mut cell_ptr: *mut CellClass,
        mut xpixel: i32,
        mut ypixel: i32,
        mut debug_output: bool,
    ) {
        let mut cell: i16 =
            (unsafe { CellClass::Cell_Number(&raw const (*(cell_ptr).cast_const())) });
        if (((*cell_ptr).Smudge as i32) != (SmudgeType_SMUDGE_NONE as i32)) {
            let smudge_type: *const SmudgeTypeClass =
                (unsafe { SmudgeTypeClass::As_Reference((*cell_ptr).Smudge) });
            if !((unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*smudge_type)) }).is_null())
            {
                if debug_output {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_67)) = true;
                    (unsafe { Debug_Write_Shape_Type_226((smudge_type), 0) });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_67)) = false;
                }
                let smudge_entry: *mut CNCDynamicMapEntryStruct = &mut (*(*dynamic_map)
                    .Entries
                    .as_mut_ptr()
                    .add(((*entry_index).postfix_inc()) as usize));
                (unsafe {
                    strncpy_216(
                        (*smudge_entry).AssetName.as_mut_ptr(),
                        (*smudge_type).IniName.as_ptr(),
                        16_usize,
                    )
                });
                (*smudge_entry).Type = ((*cell_ptr).Smudge as i16);
                (*smudge_entry).Owner = ((*cell_ptr).Owner as libc::c_char);
                (*smudge_entry).DrawFlags = (ShapeFlagsStub_SHAPE_WIN_REL as i32);
                (*smudge_entry).PositionX = xpixel;
                (*smudge_entry).PositionY = ypixel;
                (*smudge_entry).Width = (unsafe {
                    Get_Build_Frame_Width_132(
                        (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*smudge_type)) }),
                    )
                });
                (*smudge_entry).Height = (unsafe {
                    Get_Build_Frame_Height_133(
                        (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*smudge_type)) }),
                    )
                });
                (*smudge_entry).CellX = ((unsafe { Cell_X_112(cell) }) as u8);
                (*smudge_entry).CellY = ((unsafe { Cell_Y_113(cell) }) as u8);
                (*smudge_entry).ShapeIndex = (*cell_ptr).SmudgeData;
                (*smudge_entry).IsSmudge = true;
                (*smudge_entry).IsOverlay = false;
                (*smudge_entry).IsResource = false;
                (*smudge_entry).IsSellable = false;
                (*smudge_entry).IsTheaterShape = true;
                (*smudge_entry).IsFlag = false;
            }
        }
        if (((*cell_ptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let overlay_type: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*cell_ptr).Overlay) });
            if !((unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*overlay_type)) }).is_null())
            {
                let overlay_entry: *mut CNCDynamicMapEntryStruct = &mut (*(*dynamic_map)
                    .Entries
                    .as_mut_ptr()
                    .add(((*entry_index).postfix_inc()) as usize));
                if debug_output {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_67)) =
                        (*overlay_type).IsTheater;
                    (unsafe { Debug_Write_Shape_Type_226((overlay_type), 0) });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_67)) = false;
                }
                (unsafe {
                    strncpy_216(
                        (*overlay_entry).AssetName.as_mut_ptr(),
                        (*overlay_type).IniName.as_ptr(),
                        16_usize,
                    )
                });
                (*overlay_entry).Type = ((*cell_ptr).Overlay as i16);
                (*overlay_entry).Owner = ((*cell_ptr).Owner as libc::c_char);
                (*overlay_entry).DrawFlags = (((ShapeFlagsStub_SHAPE_CENTER as i32)
                    | (ShapeFlagsStub_SHAPE_WIN_REL as i32))
                    | (ShapeFlagsStub_SHAPE_GHOST as i32));
                (*overlay_entry).PositionX = ((xpixel) + ((24) >> (1)));
                (*overlay_entry).PositionY = ((ypixel) + ((24) >> (1)));
                (*overlay_entry).Width = (unsafe {
                    Get_Build_Frame_Width_132(
                        (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*overlay_type)) }),
                    )
                });
                (*overlay_entry).Height = (unsafe {
                    Get_Build_Frame_Height_133(
                        (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*overlay_type)) }),
                    )
                });
                (*overlay_entry).CellX = ((unsafe { Cell_X_112(cell) }) as u8);
                (*overlay_entry).CellY = ((unsafe { Cell_Y_113(cell) }) as u8);
                (*overlay_entry).ShapeIndex = (*cell_ptr).OverlayData;
                (*overlay_entry).IsSmudge = false;
                (*overlay_entry).IsOverlay = true;
                (*overlay_entry).IsResource = (((*overlay_entry).Type as i32)
                    >= (OverlayType_OVERLAY_GOLD1 as i32))
                    && (((*overlay_entry).Type as i32) <= (OverlayType_OVERLAY_GEMS4 as i32));
                (*overlay_entry).IsSellable = ((((*overlay_entry).Type as i32)
                    >= (OverlayType_OVERLAY_SANDBAG_WALL as i32))
                    && (((*overlay_entry).Type as i32) <= (OverlayType_OVERLAY_WOOD_WALL as i32)))
                    || (((*overlay_entry).Type as i32) == (OverlayType_OVERLAY_FENCE as i32));
                (*overlay_entry).IsTheaterShape = (*overlay_type).IsTheater;
                (*overlay_entry).IsFlag = false;
            }
        }
        if (*cell_ptr).IsFlagged {
            let mut image_data: *const ::libc::c_void =
                (unsafe { MFCD::Retrieve(c"FLAGFLY.SHP".as_ptr()) });
            if !((image_data).is_null()) {
                let flag_entry: *mut CNCDynamicMapEntryStruct = &mut (*(*dynamic_map)
                    .Entries
                    .as_mut_ptr()
                    .add(((*entry_index).postfix_inc()) as usize));
                (unsafe {
                    strncpy_216(
                        (*flag_entry).AssetName.as_mut_ptr(),
                        c"FLAGFLY".as_ptr(),
                        16_usize,
                    )
                });
                (*flag_entry).AssetName[((16) - (1)) as usize] = (0 as libc::c_char);
                (*flag_entry).Type = (-1_i32 as i16);
                (*flag_entry).Owner = ((*cell_ptr).Owner as libc::c_char);
                (*flag_entry).DrawFlags = (((ShapeFlagsStub_SHAPE_CENTER as i32)
                    | (ShapeFlagsStub_SHAPE_GHOST as i32))
                    | (ShapeFlagsStub_SHAPE_FADING as i32));
                (*flag_entry).PositionX = ((xpixel) + ((24) / (2)));
                (*flag_entry).PositionY = ((ypixel) + ((24) / (2)));
                (*flag_entry).Width = (unsafe { Get_Build_Frame_Width_132(image_data) });
                (*flag_entry).Height = (unsafe { Get_Build_Frame_Height_133(image_data) });
                (*flag_entry).CellX = ((unsafe { Cell_X_112(cell) }) as u8);
                (*flag_entry).CellY = ((unsafe { Cell_Y_113(cell) }) as u8);
                (*flag_entry).ShapeIndex =
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_81)) % (14)) as u8);
                (*flag_entry).IsSmudge = false;
                (*flag_entry).IsOverlay = false;
                (*flag_entry).IsResource = false;
                (*flag_entry).IsSellable = false;
                (*flag_entry).IsTheaterShape = false;
                (*flag_entry).IsFlag = true;
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Glyphx_Queue_AI() {
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)).Count != 0) {
            (*(unsafe {
                QueueClass_EventClass__256_::First(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)),
                )
            }))
            .IsExecuted = false;
            if !(unsafe {
                QueueClass_EventClass__16384_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_57)),
                    (unsafe {
                        QueueClass_EventClass__256_::First(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)),
                        )
                    }),
                )
            }) {}
            (unsafe {
                QueueClass_EventClass__256_::Next(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)),
                )
            });
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    let mut house: HousesType = (0 as libc::c_char);
                    let mut housep: *mut HouseClass = std::ptr::null_mut();
                    house = (*(*(unsafe {
                        DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                                .Players,
                            i,
                        )
                    })))
                    .anon_16
                    .Player
                    .ID;
                    housep = (unsafe { HouseClass::As_Pointer(house) });
                    if !(!(housep).is_null()) {
                        break 'for_body;
                    }
                    if !((*housep).IsHuman) {
                        break 'for_body;
                    }
                    {
                        let mut j: i32 = 0;
                        'loop_: while ((j)
                            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_57)).Count))
                        {
                            'for_body: {
                                if (!((*(unsafe {
                                    QueueClass_EventClass__16384_::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut DoList_57,
                                        )),
                                        j,
                                    )
                                }))
                                .IsExecuted))
                                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_81))
                                        as u32)
                                        >= ((*(unsafe {
                                            QueueClass_EventClass__16384_::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut DoList_57,
                                                )),
                                                j,
                                            )
                                        }))
                                        .Frame))
                                {
                                    (unsafe {
                                        EventClass::Execute(
                                            &raw mut (*(unsafe {
                                                QueueClass_EventClass__16384_::operator_index(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut DoList_57,
                                                    )),
                                                    j,
                                                )
                                            })),
                                        )
                                    });
                                    (*(unsafe {
                                        QueueClass_EventClass__16384_::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut DoList_57,
                                            )),
                                            j,
                                        )
                                    }))
                                    .IsExecuted = true;
                                }
                            }
                            j.postfix_inc();
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_57)).Count != 0) {
            if ((*(unsafe {
                QueueClass_EventClass__16384_::First(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_57)),
                )
            }))
            .IsExecuted)
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_81)) as u32)
                    > ((*(unsafe {
                        QueueClass_EventClass__16384_::First(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_57)),
                        )
                    }))
                    .Frame))
            {
                (unsafe {
                    QueueClass_EventClass__16384_::Next(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_57)),
                    )
                });
            } else {
                break;
            }
        }
    }
}
pub unsafe fn Test_CC_261(mut cptr: *mut CarryoverObjectStruct) -> CarryoverClass {
    object_unsafe!(cc, CarryoverClass);
    cc.RTTI = (((*cptr).RTTI) as RTTIType);
    cc.Type.Building = (((*cptr).Type) as StructType);
    cc.Cell = ((*cptr).Cell as i16);
    cc.House = (((*cptr).House) as HousesType);
    cc.Strength = (*cptr).Strength;
    return cc;
}
impl DLLExportClass {
    pub unsafe fn Store_Carryover_Objects() {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).is_none())
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).IsToCarryOver as i32)
                == (false as i32))
        {
            return;
        }
        let mut carryover_list: *mut CarryoverObjectStruct = std::ptr::null_mut();
        let mut carryover_list_tail: *mut CarryoverObjectStruct = std::ptr::null_mut();
        {
            let mut building_index: i32 = 0;
            'loop_: while ((building_index)
                < (unsafe {
                    TFixedIHeapClass_BuildingClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_46)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        TFixedIHeapClass_BuildingClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_46)),
                            building_index,
                        )
                    });
                    if ((!(building).is_null()) && (!((*building).IsInLimbo)))
                        && (((*building).Strength) > (0))
                    {
                        let mut carryover: CarryoverClass = {
                            let mut __v: CarryoverClass = <CarryoverClass>::zero_init();
                            CarryoverClass::construct_1(&raw mut __v, building);
                            __v
                        };
                        let mut cptr: *mut CarryoverObjectStruct = {
                            let __p: *mut CarryoverObjectStruct =
                                Box::leak(Box::new(<CarryoverObjectStruct>::zero_init()));
                            DefaultConstructibleUnsafe::default_constructor(__p);
                            __p
                        };
                        if !(cptr).is_null() {
                            (*cptr).RTTI = (carryover.RTTI as i32);
                            (*cptr).Type = (carryover.Type.Building as i32);
                            (*cptr).House = (carryover.House as i32);
                            (*cptr).Cell = (carryover.Cell as i32);
                            (*cptr).Strength = carryover.Strength;
                            let mut cc: CarryoverClass = (unsafe { Test_CC_261(cptr) });
                            cc;
                            if !(!(carryover_list_tail).is_null()) {
                                carryover_list = cptr;
                                carryover_list_tail = cptr;
                            } else {
                                (*carryover_list_tail).Next = cptr;
                                carryover_list_tail = cptr;
                            }
                        }
                    }
                }
                building_index.postfix_inc();
            }
        }
        {
            let mut unit_index: i32 = 0;
            'loop_: while ((unit_index)
                < (unsafe {
                    TFixedIHeapClass_UnitClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                    )
                }))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (unsafe {
                        TFixedIHeapClass_UnitClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                            unit_index,
                        )
                    });
                    if ((!(unit).is_null()) && (!((*unit).IsInLimbo))) && (((*unit).Strength) > (0))
                    {
                        let mut carryover: CarryoverClass = {
                            let mut __v: CarryoverClass = <CarryoverClass>::zero_init();
                            CarryoverClass::construct_2(&raw mut __v, unit);
                            __v
                        };
                        let mut cptr: *mut CarryoverObjectStruct = {
                            let __p: *mut CarryoverObjectStruct =
                                Box::leak(Box::new(<CarryoverObjectStruct>::zero_init()));
                            DefaultConstructibleUnsafe::default_constructor(__p);
                            __p
                        };
                        if !(cptr).is_null() {
                            (*cptr).RTTI = (carryover.RTTI as i32);
                            (*cptr).Type = (carryover.Type.Unit as i32);
                            (*cptr).House = (carryover.House as i32);
                            (*cptr).Cell = (carryover.Cell as i32);
                            (*cptr).Strength = carryover.Strength;
                            let mut cc: CarryoverClass = (unsafe { Test_CC_261(cptr) });
                            cc;
                            if !(!(carryover_list_tail).is_null()) {
                                carryover_list = cptr;
                                carryover_list_tail = cptr;
                            } else {
                                (*carryover_list_tail).Next = cptr;
                                carryover_list_tail = cptr;
                            }
                        }
                    }
                }
                unit_index.postfix_inc();
            }
        }
        {
            let mut infantry_index: i32 = 0;
            'loop_: while ((infantry_index)
                < (unsafe {
                    TFixedIHeapClass_InfantryClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_50)),
                    )
                }))
            {
                'for_body: {
                    let mut infantry: *mut InfantryClass = (unsafe {
                        TFixedIHeapClass_InfantryClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_50)),
                            infantry_index,
                        )
                    });
                    if ((!(infantry).is_null()) && (!((*infantry).IsInLimbo)))
                        && (((*infantry).Strength) > (0))
                    {
                        let mut carryover: CarryoverClass = {
                            let mut __v: CarryoverClass = <CarryoverClass>::zero_init();
                            CarryoverClass::construct_3(&raw mut __v, infantry);
                            __v
                        };
                        let mut cptr: *mut CarryoverObjectStruct = {
                            let __p: *mut CarryoverObjectStruct =
                                Box::leak(Box::new(<CarryoverObjectStruct>::zero_init()));
                            DefaultConstructibleUnsafe::default_constructor(__p);
                            __p
                        };
                        if !(cptr).is_null() {
                            (*cptr).RTTI = (carryover.RTTI as i32);
                            (*cptr).Type = (carryover.Type.Building as i32);
                            (*cptr).House = (carryover.House as i32);
                            (*cptr).Cell = (carryover.Cell as i32);
                            (*cptr).Strength = carryover.Strength;
                            let mut cc: CarryoverClass = (unsafe { Test_CC_261(cptr) });
                            cc;
                            if !(!(carryover_list_tail).is_null()) {
                                carryover_list = cptr;
                                carryover_list_tail = cptr;
                            } else {
                                (*carryover_list_tail).Next = cptr;
                                carryover_list_tail = cptr;
                            }
                        }
                    }
                }
                infantry_index.postfix_inc();
            }
        }
        {
            let mut vessel_index: i32 = 0;
            'loop_: while ((vessel_index)
                < (unsafe {
                    TFixedIHeapClass_VesselClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_55)),
                    )
                }))
            {
                'for_body: {
                    let mut vessel: *mut VesselClass = (unsafe {
                        TFixedIHeapClass_VesselClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_55)),
                            vessel_index,
                        )
                    });
                    if ((!(vessel).is_null()) && (!((*vessel).IsInLimbo)))
                        && (((*vessel).Strength) > (0))
                    {
                        let mut carryover: CarryoverClass = {
                            let mut __v: CarryoverClass = <CarryoverClass>::zero_init();
                            CarryoverClass::construct_4(&raw mut __v, vessel);
                            __v
                        };
                        let mut cptr: *mut CarryoverObjectStruct = {
                            let __p: *mut CarryoverObjectStruct =
                                Box::leak(Box::new(<CarryoverObjectStruct>::zero_init()));
                            DefaultConstructibleUnsafe::default_constructor(__p);
                            __p
                        };
                        if !(cptr).is_null() {
                            (*cptr).RTTI = (carryover.RTTI as i32);
                            (*cptr).Type = (carryover.Type.Building as i32);
                            (*cptr).House = (carryover.House as i32);
                            (*cptr).Cell = (carryover.Cell as i32);
                            (*cptr).Strength = carryover.Strength;
                            let mut cc: CarryoverClass = (unsafe { Test_CC_261(cptr) });
                            cc;
                            if !(!(carryover_list_tail).is_null()) {
                                carryover_list = cptr;
                                carryover_list_tail = cptr;
                            } else {
                                (*carryover_list_tail).Next = cptr;
                                carryover_list_tail = cptr;
                            }
                        }
                    }
                }
                vessel_index.postfix_inc();
            }
        }
        object_unsafe!(event, EventCallbackStruct);
        event.EventType = EventCallbackType_CALLBACK_EVENT_STORE_CARRYOVER_OBJECTS;
        event.anon_1.CarryoverObjects.CarryoverList = (carryover_list).cast_const();
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EventCallback_176)).unwrap()(&event)
        });
        'loop_: while !(carryover_list).is_null() {
            let mut cptr: *mut CarryoverObjectStruct =
                ((*carryover_list).Next as *mut CarryoverObjectStruct);
            {
                let __p = carryover_list;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            carryover_list = cptr;
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Reset_Sidebars() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    if ((i)
                        >= (unsafe {
                            DynamicVectorClass_NodeNameTag_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_36,
                                ))
                                .Players,
                            )
                        }))
                    {
                        break 'for_body;
                    }
                    if (*(unsafe {
                        DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                                .Players,
                            i,
                        )
                    }))
                    .is_null()
                    {
                        break 'for_body;
                    }
                    let mut player_ptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (*(*(unsafe {
                                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_36,
                                    ))
                                    .Players,
                                    i,
                                )
                            })))
                            .anon_16
                            .Player
                            .ID,
                        )
                    });
                    (unsafe {
                        SidebarGlyphxClass::Init_Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MultiplayerSidebars_180,
                            ))[(i) as usize],
                            player_ptr,
                        )
                    });
                }
                i.postfix_inc();
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Set_Player_Context(mut glyphx_player_id: u64, mut force: bool) -> bool {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).is_null() {
                (unsafe {
                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Set_Active_Context(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_58)),
                        (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Class)
                            .House,
                    )
                });
            }
            return true;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphxPlayerIDs_170))
                        [(i) as usize])
                        == (glyphx_player_id))
                    {
                        if (!(force))
                            && ((i)
                                == (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentLocalPlayerIndex_177,
                                )))
                        {
                            return true;
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) = (unsafe {
                            HouseClass::As_Pointer(
                                (*(*(unsafe {
                                    DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_36,
                                        ))
                                        .Players,
                                        i,
                                    )
                                })))
                                .anon_16
                                .Player
                                .ID,
                            )
                        });
                        (unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Set_Active_Context(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_58,
                                )),
                                (*(*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_34,
                                )))
                                .Class)
                                    .House,
                            )
                        });
                        (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentLocalPlayerIndex_177,
                        )) = i;
                        (unsafe { DLLExportClass::Refresh_Player_Control_Flags() });
                        return true;
                    }
                }
                i.postfix_inc();
            }
        }
        return false;
    }
}
impl DLLExportClass {
    pub unsafe fn Reset_Player_Context() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177)) = 0;
        (unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Clear_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_58)),
            )
        });
    }
}
impl DLLExportClass {
    pub unsafe fn Refresh_Player_Control_Flags() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    let mut player_ptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (*(*(unsafe {
                                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_36,
                                    ))
                                    .Players,
                                    i,
                                )
                            })))
                            .anon_16
                            .Player
                            .ID,
                        )
                    });
                    if !(player_ptr).is_null() {
                        if ((i)
                            == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentLocalPlayerIndex_177,
                            )))
                            && ((*player_ptr).IsHuman)
                        {
                            (*player_ptr).IsPlayerControl = true;
                        } else {
                            (*player_ptr).IsPlayerControl = false;
                        }
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn Logic_Switch_Player_Context_262(mut object: *mut ObjectClass) {
    (unsafe { DLLExportClass::Logic_Switch_Player_Context_71(object) });
}
impl DLLExportClass {
    pub unsafe fn Logic_Switch_Player_Context_71(mut object: *mut ObjectClass) {
        if (object).is_null() {
            return;
        }
        if !(unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) }) {
            return;
        }
        let mut tech: *mut TechnoClass = (object as *mut TechnoClass);
        (unsafe {
            DLLExportClass::Logic_Switch_Player_Context_72(
                (unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*tech).House) }),
            )
        });
    }
}
pub unsafe fn Logic_Switch_Player_Context_263(mut object: *mut HouseClass) {
    (unsafe { DLLExportClass::Logic_Switch_Player_Context_72(object) });
}
impl DLLExportClass {
    pub unsafe fn Logic_Switch_Player_Context_72(mut house: *mut HouseClass) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Set_Active_Context(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_58)),
                    (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Class)
                        .House,
                )
            });
            return;
        }
        if (house).is_null() {
            return;
        }
        let mut house_type: HousesType = (*(*house).Class).House;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    if ((house_type as i32)
                        == ((*(*(unsafe {
                            DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_36,
                                ))
                                .Players,
                                i,
                            )
                        })))
                        .anon_16
                        .Player
                        .ID as i32))
                    {
                        if ((i)
                            == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentLocalPlayerIndex_177,
                            )))
                        {
                            return;
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) = (unsafe {
                            HouseClass::As_Pointer(
                                (*(*(unsafe {
                                    DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_36,
                                        ))
                                        .Players,
                                        i,
                                    )
                                })))
                                .anon_16
                                .Player
                                .ID,
                            )
                        });
                        (unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Set_Active_Context(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_58,
                                )),
                                (*(*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_34,
                                )))
                                .Class)
                                    .House,
                            )
                        });
                        (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentLocalPlayerIndex_177,
                        )) = i;
                        (unsafe { DLLExportClass::Refresh_Player_Control_Flags() });
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Calculate_Start_Positions() {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MultiplayerStartPositions_181))
                [(0) as usize] =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)).Views[(0) as usize];
            return;
        }
        let mut player_ptr: *mut HouseClass =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_85)).postfix_inc();
        let mut old_tac: u32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).TacticalCoord;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) = (unsafe {
                        HouseClass::As_Pointer(
                            (*(*(unsafe {
                                DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_36,
                                    ))
                                    .Players,
                                    i,
                                )
                            })))
                            .anon_16
                            .Player
                            .ID,
                        )
                    });
                    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).is_null() {
                        let mut x: i64 = 0_i64;
                        let mut y: i64 = 0_i64;
                        (unsafe {
                            MouseClass::Compute_Start_Pos_24(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                                &mut x,
                                &mut y,
                            )
                        });
                        (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut MultiplayerStartPositions_181,
                        ))[(i) as usize] = (unsafe { XY_Cell_110((x as i32), (y as i32)) });
                    }
                }
                i.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).TacticalCoord = old_tac;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_85)).postfix_dec();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)) = player_ptr;
    }
}
impl DLLExportClass {
    pub unsafe fn Get_GlyphX_Player_ID(mut house: *const HouseClass) -> i64 {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            return 0_i64;
        }
        if (house).is_null() {
            return 0_i64;
        }
        let mut house_type: HousesType = (*(*house).Class).House;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    if ((house_type as i32)
                        == ((*(*(unsafe {
                            DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_36,
                                ))
                                .Players,
                                i,
                            )
                        })))
                        .anon_16
                        .Player
                        .ID as i32))
                    {
                        return ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut GlyphxPlayerIDs_170,
                        ))[(i) as usize] as i64);
                    }
                }
                i.postfix_inc();
            }
        }
        return 0_i64;
    }
}
impl DLLExportClass {
    pub unsafe fn Adjust_Internal_View(mut force_ignore_view_constraints: bool) {
        if (!(force_ignore_view_constraints))
            && (unsafe { DLLExportClass::Legacy_Render_Enabled() })
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IgnoreViewConstraints_21)) = false;
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IgnoreViewConstraints_21)) = true;
    }
}
impl DLLExportClass {
    pub unsafe fn Get_Current_Context_Sidebar(
        mut player_ptr: *mut HouseClass,
    ) -> *mut SidebarGlyphxClass {
        if !(player_ptr).is_null() {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        DynamicVectorClass_NodeNameTag_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                                .Players,
                        )
                    }))
                {
                    'for_body: {
                        if ((player_ptr)
                            == (unsafe {
                                HouseClass::As_Pointer(
                                    (*(*(unsafe {
                                        DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Session_36,
                                            ))
                                            .Players,
                                            i,
                                        )
                                    })))
                                    .anon_16
                                    .Player
                                    .ID,
                                )
                            }))
                        {
                            return (&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MultiplayerSidebars_180,
                            ))[(i) as usize]
                                as *mut SidebarGlyphxClass);
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MultiplayerSidebars_180))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177)) as usize]
            as *mut SidebarGlyphxClass);
    }
}
pub unsafe fn Get_Current_Context_Sidebar_264(
    mut player_ptr: *mut HouseClass,
) -> *mut SidebarGlyphxClass {
    return (unsafe { DLLExportClass::Get_Current_Context_Sidebar(player_ptr) });
}
impl DLLExportClass {
    pub unsafe fn Repair_Mode(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        (unsafe { Unselect_All_126() });
    }
}
impl DLLExportClass {
    pub unsafe fn Repair(mut player_id: u64, mut object_id: i32) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        let mut target: i32 = (unsafe { Build_Target_150(RTTIType_RTTI_BUILDING, object_id) });
        if ((target) != (0 as i32)) {
            let mut building: *mut BuildingClass = (unsafe { As_Building_151(target) });
            if !(building).is_null() {
                if !((*building).IsActive) {
                    (unsafe {
                        GlyphX_Debug_Print_206(
                            c"DLLExportClass::Repair -- trying to repair a non-active building"
                                .as_ptr(),
                        )
                    });
                } else {
                    if ((unsafe { (*building).Can_Repair() })
                        && (unsafe { CCPtr_HouseClass_::Is_Valid(&raw const (*building).House) }))
                        && (((*(*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*building).House)
                        }))
                        .Class)
                            .House as i32)
                            == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                                .Class)
                                .House as i32))
                    {
                        (unsafe { BuildingClass::Repair(&raw mut (*building), -1_i32) });
                    }
                }
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Sell_Mode(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        (unsafe { Unselect_All_126() });
    }
}
impl DLLExportClass {
    pub unsafe fn Sell(mut player_id: u64, mut object_id: i32) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        let mut target: i32 = (unsafe { Build_Target_150(RTTIType_RTTI_BUILDING, object_id) });
        if ((target) != (0 as i32)) {
            let mut building: *mut BuildingClass = (unsafe { As_Building_151(target) });
            if !(building).is_null() {
                if !((*building).IsActive) {
                    (unsafe {
                        GlyphX_Debug_Print_206(
                            c"DLLExportClass::Sell -- trying to sell a non-active building"
                                .as_ptr(),
                        )
                    });
                } else {
                    if ((unsafe { (*building).Can_Demolish() })
                        && (unsafe { CCPtr_HouseClass_::Is_Valid(&raw const (*building).House) }))
                        && (((*(*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*building).House)
                        }))
                        .Class)
                            .House as i32)
                            == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                                .Class)
                                .House as i32))
                    {
                        (unsafe { BuildingClass::Sell_Back(&raw mut (*building), 1) });
                    }
                }
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Repair_Sell_Cancel(mut player_id: u64) {}
}
impl DLLExportClass {
    pub unsafe fn Scatter_Selected(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        if ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_58)),
            )
        }) != 0)
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_58,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut tech: *const ObjectClass = (unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_58,
                                )),
                                index,
                            )
                        })
                        .cast_const();
                        if (!((tech).is_null())) && (unsafe { (*tech).Can_Player_Move() }) {
                            (unsafe {
                                let mut _value: EventClass = <EventClass>::zero_init();
                                EventClass::construct_4(
                                    &raw mut _value,
                                    (EventClass_EventEnum_SCATTER as i32),
                                    {
                                        let mut __v: TargetClass = <TargetClass>::zero_init();
                                        TargetClass::construct_2(&raw mut __v, tech);
                                        __v
                                    },
                                );
                                QueueClass_EventClass__256_::Add(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_56,
                                    )),
                                    &mut _value,
                                )
                            });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Select_Next_Unit(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        let mut obj: *mut ObjectClass = (unsafe {
            MouseClass::Next_Object(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                if ((unsafe {
                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_58,
                        )),
                    )
                }) != 0)
                {
                    (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_58,
                            )),
                            0,
                        )
                    })
                } else {
                    std::ptr::null_mut()
                },
            )
        });
        if !(obj).is_null() {
            (unsafe { Unselect_All_126() });
            (unsafe { ObjectClass::Select(&raw mut (*obj)) });
            let mut center: u32 = (unsafe {
                MouseClass::Center_Map_16(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                )
            });
            (unsafe {
                MouseClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                    true,
                )
            });
            if (center != 0) {
                (unsafe {
                    let _coord_x: i32 = (unsafe { Coord_X_114(center) });
                    let _coord_y: i32 = (unsafe { Coord_Y_115(center) });
                    DLLExportClass::On_Center_Camera(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).cast_const(),
                        _coord_x,
                        _coord_y,
                    )
                });
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Select_Previous_Unit(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        let mut obj: *mut ObjectClass = (unsafe {
            MouseClass::Prev_Object(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                if ((unsafe {
                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_58,
                        )),
                    )
                }) != 0)
                {
                    (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_58,
                            )),
                            0,
                        )
                    })
                } else {
                    std::ptr::null_mut()
                },
            )
        });
        if !(obj).is_null() {
            (unsafe { Unselect_All_126() });
            (unsafe { ObjectClass::Select(&raw mut (*obj)) });
            let mut center: u32 = (unsafe {
                MouseClass::Center_Map_16(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                )
            });
            (unsafe {
                MouseClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                    true,
                )
            });
            if (center != 0) {
                (unsafe {
                    let _coord_x: i32 = (unsafe { Coord_X_114(center) });
                    let _coord_y: i32 = (unsafe { Coord_Y_115(center) });
                    DLLExportClass::On_Center_Camera(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).cast_const(),
                        _coord_x,
                        _coord_y,
                    )
                });
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Selected_Guard_Mode(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        if ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_58)),
            )
        }) != 0)
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_58,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut tech: *const ObjectClass = (unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_58,
                                )),
                                index,
                            )
                        })
                        .cast_const();
                        if (!((tech).is_null())) && (unsafe { (*tech).Can_Player_Fire() }) {
                            if (unsafe { (*tech).Can_Player_Move() }) {
                                (unsafe {
                                    let mut _value: EventClass = <EventClass>::zero_init();
                                    EventClass::construct_3(
                                        &raw mut _value,
                                        {
                                            let mut __v: TargetClass = <TargetClass>::zero_init();
                                            TargetClass::construct_2(&raw mut __v, tech);
                                            __v
                                        },
                                        MissionType_MISSION_GUARD_AREA,
                                    );
                                    QueueClass_EventClass__256_::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_56,
                                        )),
                                        &mut _value,
                                    )
                                });
                            } else {
                                (unsafe {
                                    let mut _value: EventClass = <EventClass>::zero_init();
                                    EventClass::construct_3(
                                        &raw mut _value,
                                        {
                                            let mut __v: TargetClass = <TargetClass>::zero_init();
                                            TargetClass::construct_2(&raw mut __v, tech);
                                            __v
                                        },
                                        MissionType_MISSION_GUARD,
                                    );
                                    QueueClass_EventClass__256_::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_56,
                                        )),
                                        &mut _value,
                                    )
                                });
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Selected_Stop(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        if ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_58)),
            )
        }) != 0)
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_58,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut tech: *const ObjectClass = (unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_58,
                                )),
                                index,
                            )
                        })
                        .cast_const();
                        if (!((tech).is_null()))
                            && ((unsafe { (*tech).Can_Player_Move() })
                                || ((unsafe { (*tech).Can_Player_Fire() })
                                    && (((unsafe { ObjectClass::What_Am_I(&raw const (*tech)) })
                                        as i32)
                                        != (RTTIType_RTTI_BUILDING as i32))))
                        {
                            (unsafe {
                                let mut _value: EventClass = <EventClass>::zero_init();
                                EventClass::construct_4(
                                    &raw mut _value,
                                    (EventClass_EventEnum_IDLE as i32),
                                    {
                                        let mut __v: TargetClass = <TargetClass>::zero_init();
                                        TargetClass::construct_2(&raw mut __v, tech);
                                        __v
                                    },
                                );
                                QueueClass_EventClass__256_::Add(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_56,
                                    )),
                                    &mut _value,
                                )
                            });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Units_Queued_Movement_Toggle(mut player_id: u64, mut toggle: bool) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)).is_null()) {
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                .IsQueuedMovementToggle = toggle;
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Team_Units_Formation_Toggle_On(mut player_id: u64) {
        if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
            return;
        }
        let mut team: i32 = 10;
        let mut minx: i64 = 2147483647_i64;
        let mut miny: i64 = 2147483647_i64;
        let mut maxx: i64 = 0_i64;
        let mut maxy: i64 = 0_i64;
        let mut index: i32 = 0_i32;
        let mut setform: bool = false;
        let team_form_data: *mut TeamFormDataStruct =
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamFormData_90))
                [((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Class).House)
                    as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Record {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FormationEvent_94)) =
                (1 as libc::c_char);
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_UnitClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                )
            }))
        {
            'for_body: {
                let mut obj: *mut UnitClass = (unsafe {
                    TFixedIHeapClass_UnitClass_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                        index,
                    )
                });
                if !(obj).is_null() {
                    if ((unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*obj).House) })
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                    {
                        if !((*obj).IsInLimbo) {
                            if (unsafe {
                                ObjectClass::Is_Selected_By_Player(
                                    &raw const (*obj),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)),
                                )
                            }) {
                                team = ((*obj).Group as i32);
                                if ((team) < (10)) {
                                    setform = (((*obj).XFormOffset) == (-2147483648_i32));
                                    (*team_form_data).TeamSpeed[(team) as usize] =
                                        (SpeedType_SPEED_WHEEL as i32);
                                    (*team_form_data).TeamMaxSpeed[(team) as usize] =
                                        (MPHType_MPH_LIGHT_SPEED as i32);
                                    break 'loop_;
                                }
                            }
                        }
                    }
                }
            }
            index.postfix_inc();
        }
        if ((team) >= (10)) {
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    TFixedIHeapClass_InfantryClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_50)),
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut InfantryClass = (unsafe {
                        TFixedIHeapClass_InfantryClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_50)),
                            index,
                        )
                    });
                    if !(obj).is_null() {
                        if ((unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*obj).House)
                        }) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                        {
                            if !((*obj).IsInLimbo) {
                                if (unsafe {
                                    ObjectClass::Is_Selected_By_Player(
                                        &raw const (*obj),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_34,
                                        )),
                                    )
                                }) {
                                    team = ((*obj).Group as i32);
                                    if ((team) < (10)) {
                                        setform = (((*obj).XFormOffset) == (-2147483648_i32));
                                        (*team_form_data).TeamSpeed[(team) as usize] =
                                            (SpeedType_SPEED_WHEEL as i32);
                                        (*team_form_data).TeamMaxSpeed[(team) as usize] =
                                            (MPHType_MPH_LIGHT_SPEED as i32);
                                        break 'loop_;
                                    }
                                }
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if ((team) >= (10)) {
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    TFixedIHeapClass_VesselClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_55)),
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut VesselClass = (unsafe {
                        TFixedIHeapClass_VesselClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_55)),
                            index,
                        )
                    });
                    if !(obj).is_null() {
                        if ((unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*obj).House)
                        }) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                        {
                            if !((*obj).IsInLimbo) {
                                if (unsafe {
                                    ObjectClass::Is_Selected_By_Player(
                                        &raw const (*obj),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_34,
                                        )),
                                    )
                                }) {
                                    team = ((*obj).Group as i32);
                                    if ((team) < (10)) {
                                        setform = (((*obj).XFormOffset as u64) == (2147483648_u64));
                                        (*team_form_data).TeamSpeed[(team) as usize] =
                                            (SpeedType_SPEED_WHEEL as i32);
                                        (*team_form_data).TeamMaxSpeed[(team) as usize] =
                                            (MPHType_MPH_LIGHT_SPEED as i32);
                                        break 'loop_;
                                    }
                                }
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if ((team) >= (10)) {
            return;
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_UnitClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                )
            }))
        {
            'for_body: {
                let mut obj: *mut UnitClass = (unsafe {
                    TFixedIHeapClass_UnitClass_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                        index,
                    )
                });
                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                    && ((unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*obj).House) })
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))))
                    && (((*obj).Group as i32) == (team))
                {
                    (unsafe { ObjectClass::Mark(&raw mut (*obj), MarkType_MARK_CHANGE) });
                    if setform {
                        let mut xc: i64 = ((unsafe {
                            Cell_X_112(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        let mut yc: i64 = ((unsafe {
                            Cell_Y_113(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        if ((xc) < (minx)) {
                            minx = xc;
                        }
                        if ((xc) > (maxx)) {
                            maxx = xc;
                        }
                        if ((yc) < (miny)) {
                            miny = yc;
                        }
                        if ((yc) > (maxy)) {
                            maxy = yc;
                        }
                        if (((*(*obj).Class).MaxSpeed)
                            < ((*team_form_data).TeamMaxSpeed[(team) as usize]))
                        {
                            (*team_form_data).TeamMaxSpeed[(team) as usize] =
                                (*(*obj).Class).MaxSpeed;
                            (*team_form_data).TeamSpeed[(team) as usize] =
                                ((*(*obj).Class).Speed as i32);
                        }
                    } else {
                        (*obj).XFormOffset = {
                            (*obj).YFormOffset = -2147483648_i32;
                            (*obj).YFormOffset
                        };
                    }
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_InfantryClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_50)),
                )
            }))
        {
            'for_body: {
                let mut obj: *mut InfantryClass = (unsafe {
                    TFixedIHeapClass_InfantryClass_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_50)),
                        index,
                    )
                });
                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                    && ((unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*obj).House) })
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))))
                    && (((*obj).Group as i32) == (team))
                {
                    (unsafe { ObjectClass::Mark(&raw mut (*obj), MarkType_MARK_CHANGE) });
                    if setform {
                        let mut xc: i64 = ((unsafe {
                            Cell_X_112(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        let mut yc: i64 = ((unsafe {
                            Cell_Y_113(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        if ((xc) < (minx)) {
                            minx = xc;
                        }
                        if ((xc) > (maxx)) {
                            maxx = xc;
                        }
                        if ((yc) < (miny)) {
                            miny = yc;
                        }
                        if ((yc) > (maxy)) {
                            maxy = yc;
                        }
                        if (((*(*obj).Class).MaxSpeed)
                            < ((*team_form_data).TeamMaxSpeed[(team) as usize]))
                        {
                            (*team_form_data).TeamMaxSpeed[(team) as usize] =
                                (*(*obj).Class).MaxSpeed;
                        }
                    } else {
                        (*obj).XFormOffset = {
                            (*obj).YFormOffset = -2147483648_i32;
                            (*obj).YFormOffset
                        };
                    }
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_VesselClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_55)),
                )
            }))
        {
            'for_body: {
                let mut obj: *mut VesselClass = (unsafe {
                    TFixedIHeapClass_VesselClass_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_55)),
                        index,
                    )
                });
                if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                    && ((unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*obj).House) })
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))))
                    && (((*obj).Group as i32) == (team))
                {
                    (unsafe { ObjectClass::Mark(&raw mut (*obj), MarkType_MARK_CHANGE) });
                    if setform {
                        let mut xc: i64 = ((unsafe {
                            Cell_X_112(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        let mut yc: i64 = ((unsafe {
                            Cell_Y_113(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        if ((xc) < (minx)) {
                            minx = xc;
                        }
                        if ((xc) > (maxx)) {
                            maxx = xc;
                        }
                        if ((yc) < (miny)) {
                            miny = yc;
                        }
                        if ((yc) > (maxy)) {
                            maxy = yc;
                        }
                        if (((*(*obj).Class).MaxSpeed)
                            < ((*team_form_data).TeamMaxSpeed[(team) as usize]))
                        {
                            (*team_form_data).TeamMaxSpeed[(team) as usize] =
                                (*(*obj).Class).MaxSpeed;
                        }
                    } else {
                        (*obj).XFormOffset = {
                            (*obj).YFormOffset = -2147483648_i32;
                            (*obj).YFormOffset
                        };
                    }
                }
            }
            index.postfix_inc();
        }
        if setform {
            let mut centerx: i32 =
                (((((((maxx) - (minx)) / (2_i64)) as i32) as i64) + (minx)) as i32);
            let mut centery: i32 =
                (((((((maxy) - (miny)) / (2_i64)) as i32) as i64) + (miny)) as i32);
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    TFixedIHeapClass_UnitClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut UnitClass = (unsafe {
                        TFixedIHeapClass_UnitClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_54)),
                            index,
                        )
                    });
                    if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                        && ((unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*obj).House)
                        }) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))))
                        && (((*obj).Group as i32) == (team))
                    {
                        let mut xc: i64 = ((unsafe {
                            Cell_X_112(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        let mut yc: i64 = ((unsafe {
                            Cell_Y_113(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        (*obj).XFormOffset = (((xc) - (centerx as i64)) as i32);
                        (*obj).YFormOffset = (((yc) - (centery as i64)) as i32);
                    }
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    TFixedIHeapClass_InfantryClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_50)),
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut InfantryClass = (unsafe {
                        TFixedIHeapClass_InfantryClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_50)),
                            index,
                        )
                    });
                    if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                        && ((unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*obj).House)
                        }) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))))
                        && (((*obj).Group as i32) == (team))
                    {
                        let mut xc: i64 = ((unsafe {
                            Cell_X_112(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        let mut yc: i64 = ((unsafe {
                            Cell_Y_113(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        (*obj).XFormOffset = (((xc) - (centerx as i64)) as i32);
                        (*obj).YFormOffset = (((yc) - (centery as i64)) as i32);
                    }
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    TFixedIHeapClass_VesselClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_55)),
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut VesselClass = (unsafe {
                        TFixedIHeapClass_VesselClass_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_55)),
                            index,
                        )
                    });
                    if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                        && ((unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*obj).House)
                        }) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))))
                        && (((*obj).Group as i32) == (team))
                    {
                        let mut xc: i64 = ((unsafe {
                            Cell_X_112(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        let mut yc: i64 = ((unsafe {
                            Cell_Y_113(
                                (unsafe {
                                    Coord_Cell_111(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
                                    )
                                }),
                            )
                        }) as i64);
                        (*obj).XFormOffset = (((xc) - (centerx as i64)) as i32);
                        (*obj).YFormOffset = (((yc) - (centery as i64)) as i32);
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
pub unsafe fn CNC_Handle_Debug_Request_265(
    mut debug_request_type: DebugRequestEnum,
    mut player_id: u64,
    mut object_name: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut unshroud: bool,
    mut enemy: bool,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    'switch: {
        match { (debug_request_type as i32) } {
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_SPAWN_OBJECT as i32) => {
                (unsafe { DLLExportClass::Debug_Spawn_Unit(object_name, x, y, enemy) });
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_FORCE_CRASH as i32) => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Force_Crash_92)) = true;
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_KILL_OBJECT as i32) => {
                if ((libc::strcmp(object_name, c"HEAL".as_ptr())) == (0)) {
                    (unsafe { DLLExportClass::Debug_Heal_Unit(x, y) });
                } else {
                    (unsafe { DLLExportClass::Debug_Kill_Unit(x, y) });
                }
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_END_GAME as i32) => {
                {
                    let mut win: bool = true;
                    let lose: [libc::c_char; 5] = std::mem::transmute(*b"LOSE\0");
                    if ((libc::strcmp(lose.as_ptr(), object_name)) == (0)) {
                        win = false;
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_68)) = win;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_69)) = !(win);
                }
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_UNSHROUD as i32) => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_80)) = unshroud;
                (unsafe {
                    MouseClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                        true,
                    )
                });
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_SUPERWEAPON_RECHARGE as i32) => {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (SpecialWeaponType_SPC_COUNT as i32)) {
                        'for_body: {
                            (unsafe {
                                SuperClass::Forced_Charge(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_34,
                                    )))
                                    .SuperWeapon[(i) as usize],
                                    true,
                                )
                            });
                        }
                        i.prefix_inc();
                    }
                }
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_END_PRODUCTION as i32) => {
                {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TFixedIHeapClass_FactoryClass_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Factories_48,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut factory: *mut FactoryClass = (unsafe {
                                    TFixedIHeapClass_FactoryClass_::Ptr(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Factories_48,
                                        )),
                                        index,
                                    )
                                });
                                if (*(unsafe { FactoryClass::Get_House(&raw mut (*factory)) }))
                                    .IsHuman
                                {
                                    (unsafe {
                                        FactoryClass::Force_Complete(
                                            &raw mut (*(unsafe {
                                                TFixedIHeapClass_FactoryClass_::Ptr(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Factories_48,
                                                    )),
                                                    index,
                                                )
                                            })),
                                        )
                                    });
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_ADD_RESOURCES as i32) => {
                {
                    if !(object_name).is_null() {
                        let mut amount: i32 = (unsafe { atoi_266(object_name) });
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                            .Credits += amount;
                        if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                            .Credits)
                            < (0))
                        {
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                                .Credits = 0;
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_UNLOCK_BUILDABLES as i32) => {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                    .DebugUnlockBuildables =
                    !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                        .DebugUnlockBuildables);
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).IsRecalcNeeded =
                    true;
                break 'switch;
            }
            __v if __v == (DebugRequestEnum_DEBUG_REQUEST_SET_GLOBAL_FLAG as i32) => {
                (unsafe {
                    ScenarioClass::Set_Global_To(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_37)),
                        x,
                        true,
                    )
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_Handle_Beacon_Request_267(
    mut beacon_request_type: BeaconRequestEnum,
    mut player_id: u64,
    mut pixel_x: i32,
    mut pixel_y: i32,
) {
    if !(unsafe { DLLExportClass::Set_Player_Context(player_id, false) }) {
        return;
    }
    if (unsafe { DLLExportClass::Legacy_Render_Enabled() }) {
        return;
    }
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_AnimClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_45)),
                )
            }))
        {
            'for_body: {
                let mut anim: *mut AnimClass = (unsafe {
                    TFixedIHeapClass_AnimClass_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_45)),
                        index,
                    )
                });
                if ((!((anim).is_null()))
                    && ((unsafe {
                        AnimClass::operator_eq(&raw const (*anim), AnimType_ANIM_BEACON)
                    }) || (unsafe {
                        AnimClass::operator_eq(&raw const (*anim), AnimType_ANIM_BEACON_VIRTUAL)
                    })))
                    && (((*anim).OwnerHouse as i32)
                        == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)))
                            .Class)
                            .House as i32))
                {
                    {
                        let __p = anim;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
            }
            index.prefix_inc();
        }
    }
    (unsafe {
        let mut _value: EventClass = <EventClass>::zero_init();
        EventClass::construct_5(
            &raw mut _value,
            (AnimType_ANIM_BEACON as i32),
            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Class).House,
            (unsafe {
                MouseClass::Pixel_To_Coord(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                    pixel_x,
                    pixel_y,
                )
            }),
            (unsafe {
                HouseClass::Get_Allies(
                    &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))
                        .cast_const()),
                )
            }),
        );
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_56)),
            &mut _value,
        )
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (unsafe {
                TFixedIHeapClass_HouseClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_49)),
                )
            }))
        {
            'for_body: {
                let mut hptr: *mut HouseClass = (unsafe {
                    TFixedIHeapClass_HouseClass_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_49)),
                        index,
                    )
                });
                if (((!((hptr).is_null())) && ((*hptr).IsActive)) && ((*hptr).IsHuman))
                    && (unsafe {
                        HouseClass::Is_Ally_4(
                            &raw const (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_34,
                            ))
                            .cast_const()),
                            (hptr).cast_const(),
                        )
                    })
                {
                    (unsafe {
                        DLLExportClass::On_Sound_Effect(
                            (hptr).cast_const(),
                            (VocType_VOC_BEACON as i32),
                            c"".as_ptr(),
                            0,
                            0_u32,
                        )
                    });
                }
            }
            index.prefix_inc();
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Try_Debug_Spawn_Unlimbo(
        mut techno: *mut TechnoClass,
        cell_x: *mut i32,
        cell_y: *mut i32,
    ) -> bool {
        if !(techno).is_null() {
            let mut map_cell_x: i32 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX;
            let mut map_cell_y: i32 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY;
            let mut map_cell_right: i32 = ((map_cell_x)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellWidth));
            let mut map_cell_bottom: i32 = ((map_cell_y)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight));
            map_cell_right = (unsafe { min_163(map_cell_right, ((*cell_x) + (26))) });
            let mut try_x: i32 = (*cell_x);
            let mut try_y: i32 = (*cell_y);
            'loop_: while ((try_y) < (map_cell_bottom)) {
                let mut cell: i16 = (unsafe { XY_Cell_110(try_x, try_y) });
                if (unsafe {
                    TechnoClass::Unlimbo_12(&raw mut (*techno), (unsafe { Cell_Coord_118(cell) }))
                }) {
                    try_x.postfix_inc();
                    if ((try_x) > ((map_cell_right) - (2))) {
                        try_x = (*cell_x);
                        try_y.postfix_inc();
                    }
                    (*cell_x) = try_x;
                    (*cell_y) = try_y;
                    return true;
                }
                try_x.postfix_inc();
                if ((try_x) > ((map_cell_right) - (2))) {
                    try_x = (*cell_x);
                    try_y.postfix_inc();
                }
            }
            (*cell_x) = try_x;
            (*cell_y) = try_y;
        }
        return false;
    }
}
impl DLLExportClass {
    pub unsafe fn Debug_Spawn_All(mut x: i32, mut y: i32) {
        let mut map_cell_x: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellX;
        let mut map_cell_y: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellY;
        let mut map_cell_bottom: i32 = ((map_cell_y)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)).MapCellHeight));
        let mut origin_x: i32 = ((map_cell_x) + (2));
        let mut origin_y: i32 = ((map_cell_y) + (2));
        if ((x) != (0)) || ((y) != (0)) {
            let mut screen_cell: i16 = (unsafe {
                Coord_Cell_111(
                    (unsafe {
                        MouseClass::Pixel_To_Coord(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                            x,
                            y,
                        )
                    }),
                )
            });
            origin_x = (unsafe { Cell_X_112(screen_cell) });
            origin_y = (unsafe { Cell_Y_113(screen_cell) });
        }
        let mut try_x: i32 = origin_x;
        let mut try_y: i32 = origin_y;
        let mut house: HousesType =
            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Class).House;
        {
            let mut sindex: StructType = StructType_STRUCT_FIRST;
            'loop_: while ((sindex as i32) < (StructType_STRUCT_COUNT as i32)) {
                'for_body: {
                    let building_type: *const BuildingTypeClass =
                        (unsafe { BuildingTypeClass::As_Reference(sindex) });
                    if ((unsafe { ObjectTypeClass::Get_Ownable(&raw const (*building_type)) }) != 0)
                        && (((*building_type).Level) != (-1_i32))
                    {
                        let mut building: *mut BuildingClass = {
                            let __p: *mut BuildingClass =
                                Box::leak(Box::new(<BuildingClass>::zero_init()));
                            BuildingClass::construct_1(__p, building_type, house);
                            __p
                        };
                        if !(building).is_null() {
                            try_x = origin_x;
                            try_y = origin_y;
                            'loop_: while ((try_y) < (map_cell_bottom)) {
                                if (unsafe {
                                    DLLExportClass::Try_Debug_Spawn_Unlimbo(
                                        building, &mut try_x, &mut try_y,
                                    )
                                }) {
                                    break;
                                }
                            }
                        }
                    }
                }
                (unsafe {
                    let _v: *mut StructType = &mut sindex;
                    operator_post_inc_5(_v, 0)
                });
            }
        }
        {
            let mut index: UnitType = UnitType_UNIT_FIRST;
            'loop_: while ((index as i32) < (UnitType_UNIT_COUNT as i32)) {
                'for_body: {
                    let unit_type: *const UnitTypeClass =
                        (unsafe { UnitTypeClass::As_Reference(index) });
                    if ((unsafe { ObjectTypeClass::Get_Ownable(&raw const (*unit_type)) }) != 0)
                        && (((*unit_type).Level) != (-1_i32))
                    {
                        let mut unit: *mut UnitClass = ((unsafe {
                            UnitTypeClass::Create_One_Of(
                                &raw const (*unit_type),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)),
                            )
                        })
                            as *mut UnitClass);
                        if !(unit).is_null() {
                            try_x = origin_x;
                            try_y = origin_y;
                            'loop_: while ((try_y) < (map_cell_bottom)) {
                                if (unsafe {
                                    DLLExportClass::Try_Debug_Spawn_Unlimbo(
                                        unit, &mut try_x, &mut try_y,
                                    )
                                }) {
                                    break;
                                }
                            }
                        }
                    }
                }
                (unsafe {
                    let _v: *mut UnitType = &mut index;
                    operator_post_inc_7(_v, 0)
                });
            }
        }
        {
            let mut index: InfantryType = InfantryType_INFANTRY_FIRST;
            'loop_: while ((index as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                'for_body: {
                    let infantry_type: *const InfantryTypeClass =
                        (unsafe { InfantryTypeClass::As_Reference(index) });
                    if ((unsafe { ObjectTypeClass::Get_Ownable(&raw const (*infantry_type)) }) != 0)
                        && (((*infantry_type).Level) != (-1_i32))
                    {
                        let mut inf: *mut InfantryClass = ((unsafe {
                            InfantryTypeClass::Create_One_Of(
                                &raw const (*infantry_type),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)),
                            )
                        })
                            as *mut InfantryClass);
                        if !(inf).is_null() {
                            try_x = origin_x;
                            try_y = origin_y;
                            'loop_: while ((try_y) < (map_cell_bottom)) {
                                if (unsafe {
                                    DLLExportClass::Try_Debug_Spawn_Unlimbo(
                                        inf, &mut try_x, &mut try_y,
                                    )
                                }) {
                                    break;
                                }
                            }
                        }
                    }
                }
                (unsafe {
                    let _v: *mut InfantryType = &mut index;
                    operator_post_inc_9(_v, 0)
                });
            }
        }
        {
            let mut index: AircraftType = AircraftType_AIRCRAFT_FIRST;
            'loop_: while ((index as i32) < (AircraftType_AIRCRAFT_COUNT as i32)) {
                'for_body: {
                    let aircraft_type: *const AircraftTypeClass =
                        (unsafe { AircraftTypeClass::As_Reference(index) });
                    if ((unsafe { ObjectTypeClass::Get_Ownable(&raw const (*aircraft_type)) }) != 0)
                        && (((*aircraft_type).Level) != (-1_i32))
                    {
                        let mut air: *mut AircraftClass = ((unsafe {
                            AircraftTypeClass::Create_One_Of(
                                &raw const (*aircraft_type),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)),
                            )
                        })
                            as *mut AircraftClass);
                        if !(air).is_null() {
                            try_x = origin_x;
                            try_y = origin_y;
                            'loop_: while ((try_y) < (map_cell_bottom)) {
                                if (unsafe {
                                    DLLExportClass::Try_Debug_Spawn_Unlimbo(
                                        air, &mut try_x, &mut try_y,
                                    )
                                }) {
                                    break;
                                }
                            }
                        }
                    }
                }
                (unsafe {
                    let _v: *mut AircraftType = &mut index;
                    operator_post_inc_11(_v, 0)
                });
            }
        }
        {
            let mut index: VesselType = VesselType_VESSEL_FIRST;
            'loop_: while ((index as i32) < (VesselType_VESSEL_COUNT as i32)) {
                'for_body: {
                    let vessel_type: *const VesselTypeClass =
                        (unsafe { VesselTypeClass::As_Reference(index) });
                    if ((unsafe { ObjectTypeClass::Get_Ownable(&raw const (*vessel_type)) }) != 0)
                        && (((*vessel_type).Level) != (-1_i32))
                    {
                        let mut boat: *mut VesselClass = ((unsafe {
                            VesselTypeClass::Create_One_Of(
                                &raw const (*vessel_type),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34)),
                            )
                        })
                            as *mut VesselClass);
                        if !(boat).is_null() {
                            try_x = origin_x;
                            try_y = origin_y;
                            'loop_: while ((try_y) < (map_cell_bottom)) {
                                if (unsafe {
                                    DLLExportClass::Try_Debug_Spawn_Unlimbo(
                                        boat, &mut try_x, &mut try_y,
                                    )
                                }) {
                                    break;
                                }
                            }
                        }
                    }
                }
                (unsafe {
                    let _v: *mut VesselType = &mut index;
                    operator_post_inc_13(_v, 0)
                });
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Debug_Spawn_Unit(
        mut object_name: *const libc::c_char,
        mut x: i32,
        mut y: i32,
        mut enemy: bool,
    ) {
        if (object_name).is_null() {
            return;
        }
        if ((libc::strlen(object_name)) == (0_usize)) {
            return;
        }
        let mut coord: u32 = (unsafe {
            MouseClass::Pixel_To_Coord(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_111(coord) });
        let mut house: HousesType =
            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_34))).Class).House;
        if ((unsafe { stricmp_121(object_name, c"ALLOBJECTS".as_ptr()) }) == (0)) {
            (unsafe { DLLExportClass::Debug_Spawn_All(x, y) });
            return;
        }
        if enemy {
            let mut max_count: u32 = 0_u32;
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TFixedIHeapClass_HouseClass_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_49)),
                        )
                    }))
                {
                    'for_body: {
                        let mut player: *const HouseClass = (unsafe {
                            TFixedIHeapClass_HouseClass_::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Houses_49,
                                )),
                                i,
                            )
                        })
                        .cast_const();
                        let count: u32 = (((((*player).CurUnits)
                            .wrapping_add((*player).CurBuildings))
                        .wrapping_add((*player).CurInfantry))
                        .wrapping_add((*player).CurVessels))
                        .wrapping_add((*player).CurAircraft);
                        if (!(unsafe {
                            HouseClass::Is_Ally_4(
                                &raw const (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_34,
                                ))
                                .cast_const()),
                                player,
                            )
                        })) && ((count) >= (max_count))
                        {
                            house = (*(*player).Class).House;
                            max_count = count;
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        let mut structure_type: StructType = (unsafe { BuildingTypeClass::From_Name(object_name) });
        if ((structure_type as i32) != (StructType_STRUCT_NONE as i32)) {
            let mut building: *mut BuildingClass = {
                let __p: *mut BuildingClass = Box::leak(Box::new(<BuildingClass>::zero_init()));
                BuildingClass::construct_2(__p, structure_type, house);
                __p
            };
            if !(building).is_null() {
                if !(unsafe {
                    TechnoClass::Unlimbo_12(&raw mut (*building), (unsafe { Cell_Coord_118(cell) }))
                }) {
                    {
                        let __p = building;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
            };
            return;
        }
        let mut unit_type: UnitType = (unsafe { UnitTypeClass::From_Name(object_name) });
        if ((unit_type as i32) != (UnitType_UNIT_NONE as i32)) {
            let mut unit: *mut UnitClass = {
                let __p: *mut UnitClass = Box::leak(Box::new(<UnitClass>::zero_init()));
                UnitClass::construct_1(__p, unit_type, house);
                __p
            };
            if !(unit).is_null() {
                (unsafe {
                    TechnoClass::Unlimbo_13(
                        &raw mut (*unit),
                        (unsafe {
                            MouseClass::Pixel_To_Coord(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                                x,
                                y,
                            )
                        }),
                        DirType_DIR_N,
                    )
                });
            };
            return;
        }
        let mut infantry_type: InfantryType =
            (unsafe { InfantryTypeClass::From_Name(object_name) });
        if ((infantry_type as i32) != (InfantryType_INFANTRY_NONE as i32)) {
            let mut inf: *mut InfantryClass = {
                let __p: *mut InfantryClass = Box::leak(Box::new(<InfantryClass>::zero_init()));
                InfantryClass::construct_1(__p, infantry_type, house);
                __p
            };
            if !(inf).is_null() {
                (unsafe {
                    TechnoClass::Unlimbo_13(
                        &raw mut (*inf),
                        (unsafe {
                            MouseClass::Pixel_To_Coord(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                                x,
                                y,
                            )
                        }),
                        DirType_DIR_N,
                    )
                });
            };
            return;
        }
        let mut aircraft_type: AircraftType =
            (unsafe { AircraftTypeClass::From_Name(object_name) });
        if ((aircraft_type as i32) != (AircraftType_AIRCRAFT_NONE as i32)) {
            let mut air: *mut AircraftClass = {
                let __p: *mut AircraftClass = Box::leak(Box::new(<AircraftClass>::zero_init()));
                AircraftClass::construct_1(__p, aircraft_type, house);
                __p
            };
            if !(air).is_null() {
                (unsafe {
                    TechnoClass::Unlimbo_13(
                        &raw mut (*air),
                        (unsafe {
                            MouseClass::Pixel_To_Coord(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                                x,
                                y,
                            )
                        }),
                        DirType_DIR_N,
                    )
                });
            };
            return;
        }
        let mut vessel_type: VesselType = (unsafe { VesselTypeClass::From_Name(object_name) });
        if ((vessel_type as i32) != (VesselType_VESSEL_NONE as i32)) {
            let mut boat: *mut VesselClass = {
                let __p: *mut VesselClass = Box::leak(Box::new(<VesselClass>::zero_init()));
                VesselClass::construct_1(__p, vessel_type, house);
                __p
            };
            if !((boat).is_null()) {
                if (unsafe {
                    TechnoClass::Unlimbo_13(
                        &raw mut (*boat),
                        (unsafe {
                            MouseClass::Pixel_To_Coord(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                                x,
                                y,
                            )
                        }),
                        DirType_DIR_N,
                    )
                }) {
                    (unsafe { TechnoClass::Enter_Idle_Mode(&raw mut (*boat)) });
                } else {
                    {
                        let __p = boat;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
            }
        }
        let mut overlay_type: OverlayType = (unsafe { OverlayTypeClass::From_Name(object_name) });
        if ((overlay_type as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            {
                let __p: *mut OverlayClass = Box::leak(Box::new(<OverlayClass>::zero_init()));
                OverlayClass::construct_1(__p, overlay_type, cell);
                __p
            };
            return;
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Debug_Kill_Unit(mut x: i32, mut y: i32) {
        let mut coord: u32 = (unsafe {
            MouseClass::Pixel_To_Coord(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_111(coord) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MouseClass::operator_index_30(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                cell,
            )
        })) as *mut CellClass);
        if !(cellptr).is_null() {
            let mut obj: *mut ObjectClass =
                (unsafe { CellClass::Cell_Object(&raw const (*(cellptr).cast_const())) });
            if !(obj).is_null() {
                let mut damage: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut debug_damage_268));
                (unsafe {
                    ObjectClass::Take_Damage_16(
                        &raw mut (*obj),
                        damage,
                        0,
                        (WarheadType_WARHEAD_HE as i32),
                        0,
                        true,
                    )
                });
            } else {
                if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
                    let mut optr: *const OverlayTypeClass =
                        (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) })
                            .cast_const();
                    if (*optr).IsTiberium {
                        (unsafe { CellClass::Reduce_Tiberium(&raw mut (*cellptr), 1) });
                    }
                    if (*optr).IsWall {
                        (unsafe {
                            CellClass::Reduce_Wall(
                                &raw mut (*(unsafe {
                                    MouseClass::operator_index_30(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_35,
                                        )),
                                        cell,
                                    )
                                })),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut debug_damage_268)),
                            )
                        });
                    }
                }
                if (((((((((((*cellptr).TType as i32)
                    == (TemplateType_TEMPLATE_BRIDGE1 as i32))
                    || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE2 as i32)))
                    || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE1H as i32)))
                    || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE2H as i32)))
                    || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_1A as i32)))
                    || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_1B as i32)))
                    || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_2A as i32)))
                    || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_2B as i32)))
                    || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_3A as i32)))
                    || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_3B as i32))
                {
                    (unsafe {
                        MouseClass::Destroy_Bridge_At(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                            cell,
                        )
                    });
                }
            }
        }
    }
}
static mut debug_damage_268: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 100 });
impl DLLExportClass {
    pub unsafe fn Debug_Heal_Unit(mut x: i32, mut y: i32) {
        let mut coord: u32 = (unsafe {
            MouseClass::Pixel_To_Coord(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_111(coord) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MouseClass::operator_index_30(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_35)),
                cell,
            )
        })) as *mut CellClass);
        if !(cellptr).is_null() {
            let mut obj: *mut ObjectClass =
                (unsafe { CellClass::Cell_Object(&raw const (*(cellptr).cast_const())) });
            if !(obj).is_null() {
                (*obj).Strength = (*(unsafe { (*(obj).cast_const()).Class_Of() })).MaxStrength;
            } else {
                if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
                    let mut optr: *const OverlayTypeClass =
                        (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) })
                            .cast_const();
                    if (*optr).IsTiberium {
                        let cellcount: i32 = ((FacingType_FACING_COUNT as i32) + (1));
                        let mut cells: [*mut CellClass; 9] = [std::ptr::null_mut(); 9];
                        cells[(0) as usize] = cellptr;
                        {
                            let mut index: FacingType = FacingType_FACING_N;
                            'loop_: while ((index as i32) < (FacingType_FACING_COUNT as i32)) {
                                'for_body: {
                                    cells[((index as i32) + (1)) as usize] = (unsafe {
                                        CellClass::Adjacent_Cell(
                                            &raw const (*(cellptr).cast_const()),
                                            index,
                                        )
                                    });
                                }
                                (unsafe {
                                    let _v: *mut FacingType = &mut index;
                                    operator_post_inc_15(_v, 0)
                                });
                            }
                        }
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index) < (cellcount)) {
                                'for_body: {
                                    let mut newcell: *mut CellClass = cells[(index) as usize];
                                    if !((newcell).is_null()) {
                                        if (unsafe {
                                            CellClass::Can_Tiberium_Germinate(
                                                &raw const (*(newcell).cast_const()),
                                            )
                                        }) {
                                            'switch: {
                                                match { ((*cellptr).Overlay as i32) } {
                                                    __v if __v
                                                        == (OverlayType_OVERLAY_GOLD1 as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GOLD2
                                                                as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GOLD3
                                                                as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GOLD4
                                                                as i32) =>
                                                    {
                                                        {
                                                            let __p: *mut OverlayClass =
                                                                Box::leak(Box::new(
                                                                    <OverlayClass>::zero_init(),
                                                                ));
                                                            OverlayClass::construct_1(
                                                                __p,
                                                                (unsafe {
                                                                    Random_Pick_152(
                                                                        OverlayType_OVERLAY_GOLD1,
                                                                        OverlayType_OVERLAY_GOLD4,
                                                                    )
                                                                }),
                                                                (unsafe {
                                                                    CellClass::Cell_Number(
                                                                        &raw const (*(newcell)
                                                                            .cast_const()),
                                                                    )
                                                                }),
                                                            );
                                                            __p
                                                        };
                                                        (*newcell).OverlayData = 0_u8;
                                                        break 'switch;
                                                    }
                                                    __v if __v
                                                        == (OverlayType_OVERLAY_GEMS1 as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GEMS2
                                                                as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GEMS3
                                                                as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GEMS4
                                                                as i32) =>
                                                    {
                                                        {
                                                            let __p: *mut OverlayClass =
                                                                Box::leak(Box::new(
                                                                    <OverlayClass>::zero_init(),
                                                                ));
                                                            OverlayClass::construct_1(
                                                                __p,
                                                                (unsafe {
                                                                    Random_Pick_152(
                                                                        OverlayType_OVERLAY_GEMS1,
                                                                        OverlayType_OVERLAY_GEMS4,
                                                                    )
                                                                }),
                                                                (unsafe {
                                                                    CellClass::Cell_Number(
                                                                        &raw const (*(newcell)
                                                                            .cast_const()),
                                                                    )
                                                                }),
                                                            );
                                                            __p
                                                        };
                                                        (*newcell).OverlayData = 0_u8;
                                                        break 'switch;
                                                    }
                                                    _ => {
                                                        break 'switch;
                                                    }
                                                }
                                            };
                                        } else if (((unsafe {
                                            CellClass::Land_Type(
                                                &raw const (*(newcell).cast_const()),
                                            )
                                        })
                                            as i32)
                                            == (LandType_LAND_TIBERIUM as i32))
                                        {
                                            'switch: {
                                                match { ((*newcell).Overlay as i32) } {
                                                    __v if __v
                                                        == (OverlayType_OVERLAY_GOLD1 as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GOLD2
                                                                as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GOLD3
                                                                as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GOLD4
                                                                as i32) =>
                                                    {
                                                        (*newcell).OverlayData = ((unsafe {
                                                            MIN_167(
                                                                (((*newcell).OverlayData as i32)
                                                                    + (1)),
                                                                11,
                                                            )
                                                        })
                                                            as u8);
                                                        (unsafe {
                                                            CellClass::Recalc_Attributes(
                                                                &raw mut (*newcell),
                                                            )
                                                        });
                                                        (unsafe {
                                                            CellClass::Redraw_Objects(
                                                                &raw mut (*newcell),
                                                            )
                                                        });
                                                        break 'switch;
                                                    }
                                                    __v if __v
                                                        == (OverlayType_OVERLAY_GEMS1 as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GEMS2
                                                                as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GEMS3
                                                                as i32)
                                                        || __v
                                                            == (OverlayType_OVERLAY_GEMS4
                                                                as i32) =>
                                                    {
                                                        (*newcell).OverlayData = ((unsafe {
                                                            MIN_167(
                                                                (((*newcell).OverlayData as i32)
                                                                    + (1)),
                                                                2,
                                                            )
                                                        })
                                                            as u8);
                                                        (unsafe {
                                                            CellClass::Recalc_Attributes(
                                                                &raw mut (*newcell),
                                                            )
                                                        });
                                                        (unsafe {
                                                            CellClass::Redraw_Objects(
                                                                &raw mut (*newcell),
                                                            )
                                                        });
                                                        break 'switch;
                                                    }
                                                    _ => {
                                                        break 'switch;
                                                    }
                                                }
                                            };
                                        }
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                    }
                }
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Legacy_Render_Enabled() -> bool {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            let mut num_humans: u32 = 0_u32;
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        DynamicVectorClass_NodeNameTag_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                                .Players,
                        )
                    }))
                {
                    'for_body: {
                        let mut player_ptr: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (*(*(unsafe {
                                    DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_36,
                                        ))
                                        .Players,
                                        i,
                                    )
                                })))
                                .anon_16
                                .Player
                                .ID,
                            )
                        });
                        if (!(player_ptr).is_null()) && ((*player_ptr).IsHuman) {
                            if ((*num_humans.prefix_inc()) > (1_u32)) {
                                break 'loop_;
                            }
                        }
                    }
                    i.prefix_inc();
                }
            }
            return ((num_humans) < (2_u32));
        }
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Computer_Message(mut last_player_taunt: bool) {
        let mut house: HousesType = (0 as libc::c_char);
        let mut ptr: *mut HouseClass = std::ptr::null_mut();
        let mut ai_players: [*mut HouseClass; 8] = [std::ptr::null_mut(); 8];
        let mut ai_player_count: i32 = 0;
        house = HousesType_HOUSE_MULTI1;
        'loop_: while ((house as i32)
            < ((HousesType_HOUSE_MULTI1 as i32)
                + (unsafe {
                    DynamicVectorClass_NodeNameTag_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .Players,
                    )
                })))
        {
            'for_body: {
                ptr = (unsafe { HouseClass::As_Pointer(house) });
                if ((!(!(ptr).is_null())) || ((*ptr).IsHuman)) || ((*ptr).IsDefeated) {
                    break 'for_body;
                }
                ai_players[(ai_player_count.postfix_inc()) as usize] = ptr;
            }
            (unsafe {
                let _v: *mut HousesType = &mut house;
                operator_post_inc_3(_v, 0)
            });
        }
        if (ai_player_count != 0) {
            let mut ai_player_index: i32 = 0;
            if ((ai_player_count) > (1)) {
                ai_player_index = (unsafe { IRandom_122(0, ((ai_player_count) - (1))) });
            }
            let mut taunt_index: i32 = 0_i32;
            if last_player_taunt {
                taunt_index = 13;
            } else {
                taunt_index = (unsafe { IRandom_122(0, 12) });
            }
            (unsafe {
                DLLExportClass::On_Message(
                    (ai_players[(ai_player_index) as usize]).cast_const(),
                    c"".as_ptr(),
                    15_f32,
                    EventCallbackMessageEnum_MESSAGE_TYPE_COMPUTER_TAUNT,
                    (taunt_index as i64),
                )
            });
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Set_Special_Key_Flags(mut special_key_flags: u8) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialKeyFlags_184))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177))
                as usize] = special_key_flags;
    }
}
impl DLLExportClass {
    pub unsafe fn Clear_Special_Key_Flags() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialKeyFlags_184))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentLocalPlayerIndex_177))
                as usize] = 0_u8;
    }
}
impl DLLExportClass {
    pub unsafe fn Get_Input_Key_State(mut key: KeyNumType) -> bool {
        'switch: {
            match { (key as i32) } {
                __v if __v == (KeyNumType_KN_LCTRL as i32) => {
                    return ((((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialKeyFlags_184))
                        [(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentLocalPlayerIndex_177,
                        )) as usize] as i32)
                        & (SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_CTRL as i32))
                        != (0));
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_LSHIFT as i32) => {
                    return ((((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialKeyFlags_184))
                        [(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentLocalPlayerIndex_177,
                        )) as usize] as i32)
                        & (SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_SHIFT as i32))
                        != (0));
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_LALT as i32) => {
                    return ((((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialKeyFlags_184))
                        [(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentLocalPlayerIndex_177,
                        )) as usize] as i32)
                        & (SpecialKeyRequestEnum_INPUT_SPECIAL_KEY_ALT as i32))
                        != (0));
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return false;
    }
}
pub unsafe fn DLL_Export_Get_Input_Key_State_269(mut key: KeyNumType) -> bool {
    return (unsafe { DLLExportClass::Get_Input_Key_State(key) });
}
pub unsafe fn DLLSave_270(file: *mut Pipe) -> bool {
    return (unsafe { DLLExportClass::Save(file) });
}
pub unsafe fn DLLLoad_271(file: *mut Straw) -> bool {
    return (unsafe { DLLExportClass::Load(file) });
}
impl DLLExportClass {
    pub unsafe fn Save(pipe: *mut Pipe) -> bool {
        let mut version: u32 = 258_u32;
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((&mut version as *mut u32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            Pipe::Put(&raw mut (*pipe), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MultiplayerStartPositions_181))
                    .as_mut_ptr() as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[i16; 8]>() as i32);
            Pipe::Put(&raw mut (*pipe), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphxPlayerIDs_170)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[u64; 8]>() as i32);
            Pipe::Put(&raw mut (*pipe), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const ::libc::c_void = ((&raw mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut GlyphXClientSidebarWidthInLeptons_188,
            )) as *mut i32)
                as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*pipe), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerIsHuman_189)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[bool; 8]>() as i32);
            Pipe::Put(&raw mut (*pipe), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MultiplayerStartPositions_181))
                    .as_mut_ptr() as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[i16; 8]>() as i32);
            Pipe::Put(&raw mut (*pipe), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[*mut BuildingTypeClass; 8]>() as i32);
            Pipe::Put(&raw mut (*pipe), _buffer, _size)
        });
        (unsafe {
            let _buffer: *const ::libc::c_void = ((&raw mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut OverrideNewUnitsEnabled_72,
            )) as *mut bool)
                as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<bool>() as i32);
            Pipe::Put(&raw mut (*pipe), _buffer, _size)
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (8)) {
                'for_body: {
                    (unsafe {
                        Sidebar_Glyphx_Save_157(
                            pipe,
                            (&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MultiplayerSidebars_180,
                            ))[(i) as usize]
                                as *mut SidebarGlyphxClass),
                        )
                    });
                    let mut has_player: i32 = (false as i32);
                    if ((i)
                        < (unsafe {
                            DynamicVectorClass_NodeNameTag_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_36,
                                ))
                                .Players,
                            )
                        }))
                        && (!(*(unsafe {
                            DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_36,
                                ))
                                .Players,
                                i,
                            )
                        }))
                        .is_null())
                    {
                        has_player = (true as i32);
                        (unsafe {
                            let _buffer: *const ::libc::c_void =
                                ((&mut has_player as *mut i32) as *const ::libc::c_void);
                            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                            Pipe::Put(&raw mut (*pipe), _buffer, _size)
                        });
                        (unsafe {
                            Pipe::Put(
                                &raw mut (*pipe),
                                ((*(unsafe {
                                    DynamicVectorClass_NodeNameTag_ptr_::operator_index_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_36,
                                        ))
                                        .Players,
                                        i,
                                    )
                                })) as *const ::libc::c_void),
                                (::std::mem::size_of::<NodeNameTag>() as i32),
                            )
                        });
                    } else {
                        (unsafe {
                            let _buffer: *const ::libc::c_void =
                                ((&mut has_player as *mut i32) as *const ::libc::c_void);
                            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                            Pipe::Put(&raw mut (*pipe), _buffer, _size)
                        });
                    }
                }
                i.postfix_inc();
            }
        }
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40))
                    as *mut SpecialClass) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<SpecialClass>() as i32);
            Pipe::Put(&raw mut (*pipe), _buffer, _size)
        });
        let mut not_allow_super_weapons: bool =
            !(*std::cell::LazyCell::force_mut(&mut *&raw mut MPSuperWeaponDisable_192));
        (unsafe {
            let _buffer: *const ::libc::c_void =
                ((&mut not_allow_super_weapons as *mut bool) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<bool>() as i32);
            Pipe::Put(&raw mut (*pipe), _buffer, _size)
        });
        let mut padding: [u8; 4095] = [0_u8; 4095];
        {
            let mut __tmp_25 = { (padding.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_25 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 4095]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_25
        };
        (unsafe {
            let _buffer: *const ::libc::c_void = (padding.as_mut_ptr() as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[u8; 4095]>() as i32);
            Pipe::Put(&raw mut (*pipe), _buffer, _size)
        });
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Load(file: *mut Straw) -> bool {
        let mut version: u32 = 0_u32;
        if (((unsafe {
            let _buffer: *mut ::libc::c_void = ((&mut version as *mut u32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            Straw::Get(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<u32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MultiplayerStartPositions_181))
                    .as_mut_ptr() as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[i16; 8]>() as i32);
            Straw::Get(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[i16; 8]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphxPlayerIDs_170)).as_mut_ptr()
                    as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[u64; 8]>() as i32);
            Straw::Get(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[u64; 8]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut ::libc::c_void = ((&raw mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut GlyphXClientSidebarWidthInLeptons_188,
            )) as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerIsHuman_189)).as_mut_ptr()
                    as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[bool; 8]>() as i32);
            Straw::Get(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[bool; 8]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MultiplayerStartPositions_181))
                    .as_mut_ptr() as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[i16; 8]>() as i32);
            Straw::Get(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[i16; 8]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182)).as_mut_ptr()
                    as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[*mut BuildingTypeClass; 8]>() as i32);
            Straw::Get(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[*mut BuildingTypeClass; 8]>()))
        {
            return false;
        }
        if (((unsafe {
            let _buffer: *mut ::libc::c_void = ((&raw mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut OverrideNewUnitsEnabled_72,
            )) as *mut bool)
                as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<bool>() as i32);
            Straw::Get(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<bool>()))
        {
            return false;
        }
        if (unsafe { Is_Aftermath_Installed_131() }) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
                == (GameEnum_GAME_SKIRMISH as i32))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).Type as i32)
                    == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut bAftermathMultiplayer_77)) = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut NewUnitsEnabled_73)) =
                        (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut OverrideNewUnitsEnabled_72,
                        ));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut NewUnitsEnabled_73))
                };
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36)).NumPlayers = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (8)) {
                'for_body: {
                    (unsafe {
                        Sidebar_Glyphx_Load_158(
                            file,
                            (&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MultiplayerSidebars_180,
                            ))[(i) as usize]
                                as *mut SidebarGlyphxClass),
                        )
                    });
                    let mut has_player: i32 = (false as i32);
                    (unsafe {
                        let _buffer: *mut ::libc::c_void =
                            ((&mut has_player as *mut i32) as *mut ::libc::c_void);
                        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                        Straw::Get(&raw mut (*file), _buffer, _size)
                    });
                    if (has_player != 0) {
                        let mut who: *mut NodeNameTag =
                            (Box::leak(Box::new(<NodeNameTag>::default())) as *mut NodeNameTag);
                        (unsafe {
                            Straw::Get(
                                &raw mut (*file),
                                (who as *mut ::libc::c_void),
                                (::std::mem::size_of::<NodeNameTag>() as i32),
                            )
                        });
                        (unsafe {
                            DynamicVectorClass_NodeNameTag_ptr_::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_36,
                                ))
                                .Players,
                                who,
                            )
                        });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_36))
                            .NumPlayers
                            .postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40))
                    as *mut SpecialClass) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<SpecialClass>() as i32);
            Straw::Get(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<SpecialClass>()))
        {
            return false;
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialBackup_195)).is_null()) {
            {
                let mut __tmp_26 = {
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialBackup_195))
                        as *mut ::libc::c_void)
                };
                if ::std::mem::size_of::<SpecialClass>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_40))
                            as *mut SpecialClass)
                            as *const ::libc::c_void),
                        __tmp_26,
                        ::std::mem::size_of::<SpecialClass>(),
                    )
                }
                __tmp_26
            };
        }
        let mut not_allow_super_weapons: bool = false;
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((&mut not_allow_super_weapons as *mut bool) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<bool>() as i32);
            Straw::Get(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<bool>()))
        {
            return false;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPSuperWeaponDisable_192)) =
            !(not_allow_super_weapons);
        let mut padding: [u8; 4095] = [0_u8; 4095];
        if (((unsafe {
            let _buffer: *mut ::libc::c_void = (padding.as_mut_ptr() as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[u8; 4095]>() as i32);
            Straw::Get(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<[u8; 4095]>()))
        {
            return false;
        }
        return true;
    }
}
impl DLLExportClass {
    pub unsafe fn Code_Pointers() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (8)) {
                'for_body: {
                    (unsafe {
                        Sidebar_Glyphx_Code_Pointers_159(
                            (&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MultiplayerSidebars_180,
                            ))[(i) as usize]
                                as *mut SidebarGlyphxClass),
                        )
                    });
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
                        [(i) as usize])
                        .is_null()
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
                            [(i) as usize] =
                            ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
                                [(i) as usize])
                                .Type as *mut BuildingTypeClass);
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl DLLExportClass {
    pub unsafe fn Decode_Pointers() {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (8)) {
                'for_body: {
                    (unsafe {
                        Sidebar_Glyphx_Decode_Pointers_160(
                            (&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MultiplayerSidebars_180,
                            ))[(i) as usize]
                                as *mut SidebarGlyphxClass),
                        )
                    });
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
                        [(i) as usize])
                        .is_null()
                    {
                        let mut type_: StructType =
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
                                [(i) as usize] as u32) as StructType);
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlacementType_182))
                            [(i) as usize] = std::ptr::null_mut();
                        if ((type_ as i32) >= (StructType_STRUCT_FIRST as i32))
                            && ((type_ as i32) < (StructType_STRUCT_COUNT as i32))
                        {
                            let mut tech: *const TechnoTypeClass = (unsafe {
                                Fetch_Techno_Type_143(RTTIType_RTTI_BUILDINGTYPE, (type_ as i32))
                            });
                            if !(tech).is_null() {
                                let mut build_type: *mut BuildingTypeClass =
                                    ((tech) as *mut BuildingTypeClass);
                                if !(build_type).is_null() {
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlacementType_182,
                                    ))[(i) as usize] = build_type;
                                }
                            }
                        }
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn DLL_Code_Pointers_272() {
    (unsafe { DLLExportClass::Code_Pointers() });
}
pub unsafe fn DLL_Decode_Pointers_273() {
    (unsafe { DLLExportClass::Decode_Pointers() });
}
unsafe impl ObjectClass for TechnoClass {
    unsafe fn Class_Of(&self) -> *mut TechnoTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut instance_30));
    }
    unsafe fn Can_Player_Move(&self) -> bool {
        return false;
    }
    unsafe fn Can_Player_Fire(&self) -> bool {
        return false;
    }
    unsafe fn Can_Demolish(&self) -> bool {
        return false;
    }
    unsafe fn Can_Repair(&self) -> bool {
        return false;
    }
    unsafe fn Can_Demolish_Unit(&self) -> bool {
        return false;
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const VISIBLE_FLAGS_ALL_0);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_34);
    std::cell::LazyCell::force(&*&raw const Map_35);
    std::cell::LazyCell::force(&*&raw const Session_36);
    std::cell::LazyCell::force(&*&raw const Scen_37);
    std::cell::LazyCell::force(&*&raw const Rule_38);
    std::cell::LazyCell::force(&*&raw const Keyboard_39);
    std::cell::LazyCell::force(&*&raw const Special_40);
    std::cell::LazyCell::force(&*&raw const Logic_41);
    std::cell::LazyCell::force(&*&raw const Theme_42);
    std::cell::LazyCell::force(&*&raw const Options_43);
    std::cell::LazyCell::force(&*&raw const Aircraft_44);
    std::cell::LazyCell::force(&*&raw const Anims_45);
    std::cell::LazyCell::force(&*&raw const Buildings_46);
    std::cell::LazyCell::force(&*&raw const Bullets_47);
    std::cell::LazyCell::force(&*&raw const Factories_48);
    std::cell::LazyCell::force(&*&raw const Houses_49);
    std::cell::LazyCell::force(&*&raw const Infantry_50);
    std::cell::LazyCell::force(&*&raw const Overlays_51);
    std::cell::LazyCell::force(&*&raw const Smudges_52);
    std::cell::LazyCell::force(&*&raw const Terrains_53);
    std::cell::LazyCell::force(&*&raw const Units_54);
    std::cell::LazyCell::force(&*&raw const Vessels_55);
    std::cell::LazyCell::force(&*&raw const OutList_56);
    std::cell::LazyCell::force(&*&raw const DoList_57);
    std::cell::LazyCell::force(&*&raw const CurrentObject_58);
    std::cell::LazyCell::force(&*&raw const Carryover_59);
    std::cell::LazyCell::force(&*&raw const ChronalVortex_60);
    std::cell::LazyCell::force(&*&raw const GamePalette_61);
    std::cell::LazyCell::force(&*&raw const CurrentPaletteStub_62);
    std::cell::LazyCell::force(&*&raw const VisiblePage_63);
    std::cell::LazyCell::force(&*&raw const HiddenPage_64);
    std::cell::LazyCell::force(&*&raw const HidPage_65);
    std::cell::LazyCell::force(&*&raw const SeenBuff_66);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_67);
    std::cell::LazyCell::force(&*&raw const PlayerWins_68);
    std::cell::LazyCell::force(&*&raw const PlayerLoses_69);
    std::cell::LazyCell::force(&*&raw const PlayerRestarts_70);
    std::cell::LazyCell::force(&*&raw const AllowVoice_71);
    std::cell::LazyCell::force(&*&raw const OverrideNewUnitsEnabled_72);
    std::cell::LazyCell::force(&*&raw const NewUnitsEnabled_73);
    std::cell::LazyCell::force(&*&raw const TimeQuake_74);
    std::cell::LazyCell::force(&*&raw const IsTanyaDead_75);
    std::cell::LazyCell::force(&*&raw const SaveTanya_76);
    std::cell::LazyCell::force(&*&raw const bAftermathMultiplayer_77);
    std::cell::LazyCell::force(&*&raw const GameActive_78);
    std::cell::LazyCell::force(&*&raw const Debug_Map_79);
    std::cell::LazyCell::force(&*&raw const Debug_Unshroud_80);
    std::cell::LazyCell::force(&*&raw const Debug_Force_Crash_92);
    std::cell::LazyCell::force(&*&raw const Frame_81);
    std::cell::LazyCell::force(&*&raw const Seed_82);
    std::cell::LazyCell::force(&*&raw const Whom_83);
    std::cell::LazyCell::force(&*&raw const BuildLevel_84);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_85);
    std::cell::LazyCell::force(&*&raw const _ShapeBuffer_86);
    std::cell::LazyCell::force(&*&raw const _ShapeBufferSize_87);
    std::cell::LazyCell::force(&*&raw const WindowList_88);
    std::cell::LazyCell::force(&*&raw const VQName_89);
    std::cell::LazyCell::force(&*&raw const TeamFormData_90);
    std::cell::LazyCell::force(&*&raw const CurrentPalette_91);
    std::cell::LazyCell::force(&*&raw const _build_tech_93);
    std::cell::LazyCell::force(&*&raw const FormationEvent_94);
    std::cell::LazyCell::force(&*&raw const dllinterface_rand_state_95);
    std::cell::LazyCell::force(&*&raw const TacButton_20);
    std::cell::LazyCell::force(&*&raw const IgnoreViewConstraints_21);
    std::cell::LazyCell::force(&*&raw const ProgEndCalled_98);
    std::cell::LazyCell::force(&*&raw const SoundEffectName_99);
    std::cell::LazyCell::force(&*&raw const Speech_100);
    std::cell::LazyCell::force(&*&raw const CurrentDrawCount_171);
    std::cell::LazyCell::force(&*&raw const TotalObjectCount_172);
    std::cell::LazyCell::force(&*&raw const SortOrder_173);
    std::cell::LazyCell::force(&*&raw const ExportLayer_174);
    std::cell::LazyCell::force(&*&raw const ObjectList_175);
    std::cell::LazyCell::force(&*&raw const MultiplayerSidebars_180);
    std::cell::LazyCell::force(&*&raw const GlyphxPlayerIDs_170);
    std::cell::LazyCell::force(&*&raw const CurrentLocalPlayerIndex_177);
    std::cell::LazyCell::force(&*&raw const MultiplayerStartPositions_181);
    std::cell::LazyCell::force(&*&raw const PlacementType_182);
    std::cell::LazyCell::force(&*&raw const PlacementDistance_183);
    std::cell::LazyCell::force(&*&raw const SpecialKeyFlags_184);
    std::cell::LazyCell::force(&*&raw const ModSearchPaths_185);
    std::cell::LazyCell::force(&*&raw const MessagesSent_179);
    std::cell::LazyCell::force(&*&raw const GameOver_178);
    std::cell::LazyCell::force(&*&raw const DLLForceMouseX_186);
    std::cell::LazyCell::force(&*&raw const DLLForceMouseY_187);
    std::cell::LazyCell::force(&*&raw const EventCallback_176);
    std::cell::LazyCell::force(&*&raw const GlyphXClientSidebarWidthInLeptons_188);
    std::cell::LazyCell::force(&*&raw const MPlayerIsHuman_189);
    std::cell::LazyCell::force(&*&raw const MPlayerTeamIDs_190);
    std::cell::LazyCell::force(&*&raw const MPlayerStartLocations_191);
    std::cell::LazyCell::force(&*&raw const MPSuperWeaponDisable_192);
    std::cell::LazyCell::force(&*&raw const ShareAllyVisibility_193);
    std::cell::LazyCell::force(&*&raw const UseGlyphXStartLocations_194);
    std::cell::LazyCell::force(&*&raw const SpecialBackup_195);
    std::cell::LazyCell::force(&*&raw const _map_width_shift_bits_255);
}
