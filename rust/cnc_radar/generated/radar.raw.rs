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
pub type ColorType = u32;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_PURPLE: ColorType = 1;
pub const ColorType_CYAN: ColorType = 2;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_LTGREEN: ColorType = 4;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
pub const ColorType_BROWN: ColorType = 7;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_LTCYAN: ColorType = 9;
pub const ColorType_LTBLUE: ColorType = 10;
pub const ColorType_BLUE: ColorType = 11;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
pub type RTTIType = u32;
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
pub type ActionType = u32;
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
pub const ActionType_ACTION_COUNT: ActionType = 18;
pub type MouseType = u32;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub const MouseType_MOUSE_N: MouseType = 1;
pub const MouseType_MOUSE_NE: MouseType = 2;
pub const MouseType_MOUSE_E: MouseType = 3;
pub const MouseType_MOUSE_SE: MouseType = 4;
pub const MouseType_MOUSE_S: MouseType = 5;
pub const MouseType_MOUSE_SW: MouseType = 6;
pub const MouseType_MOUSE_W: MouseType = 7;
pub const MouseType_MOUSE_NW: MouseType = 8;
pub const MouseType_MOUSE_NO_N: MouseType = 9;
pub const MouseType_MOUSE_NO_NE: MouseType = 10;
pub const MouseType_MOUSE_NO_E: MouseType = 11;
pub const MouseType_MOUSE_NO_SE: MouseType = 12;
pub const MouseType_MOUSE_NO_S: MouseType = 13;
pub const MouseType_MOUSE_NO_SW: MouseType = 14;
pub const MouseType_MOUSE_NO_W: MouseType = 15;
pub const MouseType_MOUSE_NO_NW: MouseType = 16;
pub const MouseType_MOUSE_NO_MOVE: MouseType = 17;
pub const MouseType_MOUSE_CAN_MOVE: MouseType = 18;
pub const MouseType_MOUSE_ENTER: MouseType = 19;
pub const MouseType_MOUSE_DEPLOY: MouseType = 20;
pub const MouseType_MOUSE_CAN_SELECT: MouseType = 21;
pub const MouseType_MOUSE_CAN_ATTACK: MouseType = 22;
pub const MouseType_MOUSE_SELL_BACK: MouseType = 23;
pub const MouseType_MOUSE_SELL_UNIT: MouseType = 24;
pub const MouseType_MOUSE_REPAIR: MouseType = 25;
pub const MouseType_MOUSE_NO_REPAIR: MouseType = 26;
pub const MouseType_MOUSE_NO_SELL_BACK: MouseType = 27;
pub const MouseType_MOUSE_RADAR_CURSOR: MouseType = 28;
pub const MouseType_MOUSE_COUNT: MouseType = 29;
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
pub const GameType_GAME_COUNT: GameType = 9;
pub type InfantryType = i32;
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
pub const InfantryType_INFANTRY_COUNT: InfantryType = 11;
pub type TemplateType = u32;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_WATER: TemplateType = 1;
pub const TemplateType_TEMPLATE_WATER2: TemplateType = 2;
pub const TemplateType_TEMPLATE_SHORE01: TemplateType = 3;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 65535;
pub type OverlayType = i32;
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
pub type GBC_Enum = u32;
pub const GBC_Enum_GBC_NONE: GBC_Enum = 0;
pub const GBC_Enum_GBC_VIDEOMEM: GBC_Enum = 1;
pub type CNC_Radar_EventCode = u32;
pub const CNC_Radar_EventCode_EV_DisplayOneTime: CNC_Radar_EventCode = 1;
pub const CNC_Radar_EventCode_EV_DisplayInitClear: CNC_Radar_EventCode = 2;
pub const CNC_Radar_EventCode_EV_DisplayDrawIt: CNC_Radar_EventCode = 3;
pub const CNC_Radar_EventCode_EV_DisplayMapCell: CNC_Radar_EventCode = 4;
pub const CNC_Radar_EventCode_EV_DisplayAI: CNC_Radar_EventCode = 5;
pub const CNC_Radar_EventCode_EV_DisplayRefreshCells: CNC_Radar_EventCode = 6;
pub const CNC_Radar_EventCode_EV_DisplaySetMapDims: CNC_Radar_EventCode = 7;
pub const CNC_Radar_EventCode_EV_DisplaySetTacPos: CNC_Radar_EventCode = 8;
pub const CNC_Radar_EventCode_EV_DisplayFlagCell: CNC_Radar_EventCode = 9;
pub const CNC_Radar_EventCode_EV_FlagToRedraw: CNC_Radar_EventCode = 10;
pub const CNC_Radar_EventCode_EV_ShroudCell: CNC_Radar_EventCode = 11;
pub const CNC_Radar_EventCode_EV_CellRedrawObjects: CNC_Radar_EventCode = 12;
pub const CNC_Radar_EventCode_EV_FancyText: CNC_Radar_EventCode = 13;
pub const CNC_Radar_EventCode_EV_FancyTextId: CNC_Radar_EventCode = 14;
pub const CNC_Radar_EventCode_EV_CCDrawShape: CNC_Radar_EventCode = 15;
pub const CNC_Radar_EventCode_EV_SetLogicPage: CNC_Radar_EventCode = 16;
pub const CNC_Radar_EventCode_EV_GadgetAction: CNC_Radar_EventCode = 17;
pub const CNC_Radar_EventCode_EV_GadgetDrawMe: CNC_Radar_EventCode = 18;
pub const CNC_Radar_EventCode_EV_GadgetDisable: CNC_Radar_EventCode = 19;
pub const CNC_Radar_EventCode_EV_GadgetEnable: CNC_Radar_EventCode = 20;
pub const CNC_Radar_EventCode_EV_MouseOverride: CNC_Radar_EventCode = 21;
pub const CNC_Radar_EventCode_EV_HelpText: CNC_Radar_EventCode = 22;
pub const CNC_Radar_EventCode_EV_MouseRightPress: CNC_Radar_EventCode = 23;
pub const CNC_Radar_EventCode_EV_MouseLeftUp: CNC_Radar_EventCode = 24;
pub const CNC_Radar_EventCode_EV_MouseLeftRelease: CNC_Radar_EventCode = 25;
pub const CNC_Radar_EventCode_EV_SetDefaultMouse: CNC_Radar_EventCode = 26;
pub const CNC_Radar_EventCode_EV_CellObject: CNC_Radar_EventCode = 27;
pub const CNC_Radar_EventCode_EV_NewBuffer: CNC_Radar_EventCode = 28;
pub const CNC_Radar_EventCode_EV_DeleteBuffer: CNC_Radar_EventCode = 29;
pub const CNC_Radar_EventCode_EV_Clear: CNC_Radar_EventCode = 30;
pub const CNC_Radar_EventCode_EV_FillRect: CNC_Radar_EventCode = 31;
pub const CNC_Radar_EventCode_EV_PutPixel: CNC_Radar_EventCode = 32;
pub const CNC_Radar_EventCode_EV_DrawLine: CNC_Radar_EventCode = 33;
pub const CNC_Radar_EventCode_EV_DrawRect: CNC_Radar_EventCode = 34;
pub const CNC_Radar_EventCode_EV_Blit: CNC_Radar_EventCode = 35;
pub const CNC_Radar_EventCode_EV_BlitWhole: CNC_Radar_EventCode = 36;
pub const CNC_Radar_EventCode_EV_Scale: CNC_Radar_EventCode = 37;
pub const CNC_Radar_EventCode_EV_BufferToPage: CNC_Radar_EventCode = 38;
pub const CNC_Radar_EventCode_EV_SidebarZoom: CNC_Radar_EventCode = 39;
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
pub struct CNC_Radar_Event {
    pub Code: i32,
    pub A: i32,
    pub B: i32,
    pub C: i32,
    pub D: i32,
    pub E: i32,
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
pub struct CNC_Radar_Record {
    pub MouseStateCalls: i32,
    pub Overflow: i32,
    pub DelayCalls: i32,
    pub DelayTotal: i32,
    pub CallbackCalls: i32,
    pub EventsCount: i32,
    pub Events: [CNC_Radar_Event; 8192],
}
impl Default for CNC_Radar_Record {
    fn default() -> Self {
        unsafe {
            CNC_Radar_Record {
                MouseStateCalls: 0_i32,
                Overflow: 0_i32,
                DelayCalls: 0_i32,
                DelayTotal: 0_i32,
                CallbackCalls: 0_i32,
                EventsCount: 0_i32,
                Events: [<CNC_Radar_Event>::default(); 8192],
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
    pub Pixels: *mut u8,
    pub CNC_ID: i32,
    pub XPos: i32,
    pub YPos: i32,
    pub BackWidth: i32,
}
impl GraphicViewPortClass {}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct GraphicBufferClass {}
impl GraphicBufferClass {}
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
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct ObjectClass {
    pub Next: *mut ObjectClass,
    pub Coord: u32,
    pub RTTIKind: i32,
    pub SelectedByPlayer: bool,
    pub ActionResult: ActionType,
    pub CNC_ID: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct TerrainClass {
    pub SortY: i32,
    pub IconId: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct TechnoClass {
    pub VisibleOnRadar: bool,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct InfantryClass {
    pub Type: InfantryType,
    pub House: *mut HouseClass,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct CellClass {
    pub IsMapped: bool,
    pub IsPlot: bool,
    pub IsRadarCursor: bool,
    pub Jammed: i32,
    pub Overlay: OverlayType,
    pub OverlayData: i32,
    pub TType: i32,
    pub TIcon: i32,
    pub ClearIconVal: i32,
    pub ColorTrue: i32,
    pub ColorFalse: i32,
    pub Occupier: *mut ObjectClass,
    pub Overlapper: [*mut ObjectClass; 10],
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct DisplayClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TacticalCoord: u32,
    pub DesiredTacticalCoord: u32,
    pub TacLeptonWidth: i32,
    pub TacLeptonHeight: i32,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub IsToRedraw: u32,
    pub IsToUpdate: u32,
    pub Cells: *mut CellClass,
}
impl DisplayClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub CNC_ID: i32,
}
impl GadgetClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct HouseTypeClass {
    pub House: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub ActLike: i32,
    pub IsActive: bool,
    pub IsHuman: bool,
    pub IsDefeated: bool,
    pub IsGPSActive: bool,
    pub RadarSpied: i32,
    pub RemapColor: i32,
    pub IniName: [libc::c_char; 32],
    pub CurBuildings: i32,
    pub CurUnits: i32,
    pub CurInfantry: i32,
    pub UnitsKilled: [i32; 20],
    pub BuildingsKilled: [i32; 20],
    pub AllyMask: i32,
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
pub struct SessionPlayerEntry_PlayerRec {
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
pub struct SessionPlayerEntry {
    pub Player: SessionPlayerEntry_PlayerRec,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct SessionPlayerList {
    pub Items: [*mut SessionPlayerEntry; 16],
    pub Num: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct SessionClass {
    pub Type: GameType,
    pub MaxPlayers: i32,
    pub Players: SessionPlayerList,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct HouseListClass {
    pub Items: [*mut HouseClass; 16],
    pub Num: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct SelectedListClass {
    pub Items: [*mut ObjectClass; 8],
    pub Num: i32,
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
pub struct SidebarClass {}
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
pub struct RemapControlType {
    pub Bar: i32,
    pub BrightColor: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct OverlayTypeClass {
    pub IsRadarVisible: bool,
    pub IsTiberium: bool,
    pub IconId: i32,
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
pub struct IconsetClass {
    pub IconBuf: *const u8,
    pub MapTable: [u8; 256],
}
impl Default for IconsetClass {
    fn default() -> Self {
        unsafe {
            IconsetClass {
                IconBuf: std::ptr::null(),
                MapTable: [0_u8; 256],
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct TemplateTypeClass {
    pub IconId: i32,
}
pub type RadarClass_RadarClassEnums = u32;
pub const RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME: RadarClass_RadarClassEnums = 22;
pub const RadarClass_RadarClassEnums_MAX_RADAR_FRAMES: RadarClass_RadarClassEnums = 41;
pub type RadarClass_PixelStackEnums = u32;
pub const RadarClass_PixelStackEnums_PIXELSTACK: RadarClass_PixelStackEnums = 400;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
struct RadarClass_RTacticalClass {}
impl DefaultConstructibleUnsafe for RadarClass_RTacticalClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for RadarClass_RTacticalClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadarClass_RTacticalClass = <RadarClass_RTacticalClass>::zero_init();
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
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct RadarClass {
    pub RadX: i32,
    pub RadOffX: i32,
    pub RadY: i32,
    pub RadOffY: i32,
    pub RadWidth: i32,
    pub RadHeight: i32,
    pub RadIWidth: i32,
    pub RadIHeight: i32,
    pub RadPWidth: i32,
    pub RadPHeight: i32,
    IsToRedraw: u32,
    RadarCursorRedraw: u32,
    DoesRadarExist: u32,
    IsRadarActive: u32,
    IsRadarActivating: u32,
    IsRadarDeactivating: u32,
    IsRadarJammedByPlayerMask: u32,
    IsPulseActive: u32,
    RadarPulseFrame: i32,
    SpecialRadarFrame: i32,
    RadarAnimFrame: i32,
    RadarX: u32,
    RadarY: u32,
    RadarCellWidth: u32,
    RadarCellHeight: u32,
    RadarCell: u32,
    BaseX: u32,
    BaseY: u32,
    RadarWidth: u32,
    RadarHeight: u32,
    IsZoomed: u32,
    IsPlayerNames: u32,
    IsHouseSpy: u32,
    ZoomFactor: i32,
    SpyingOn: i32,
    PixelPtr: u32,
    PixelStack: [i32; 400],
}
impl RadarClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).RadX).write(0_i32);
        (&raw mut (*this).RadOffX).write(0_i32);
        (&raw mut (*this).RadY).write(0_i32);
        (&raw mut (*this).RadOffY).write(0_i32);
        (&raw mut (*this).RadWidth).write(0_i32);
        (&raw mut (*this).RadHeight).write(0_i32);
        (&raw mut (*this).RadIWidth).write(0_i32);
        (&raw mut (*this).RadIHeight).write(0_i32);
        (&raw mut (*this).RadPWidth).write(0_i32);
        (&raw mut (*this).RadPHeight).write(0_i32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).RadarCursorRedraw).write(0_u32);
        (&raw mut (*this).DoesRadarExist).write(0_u32);
        (&raw mut (*this).IsRadarActive).write(0_u32);
        (&raw mut (*this).IsRadarActivating).write(0_u32);
        (&raw mut (*this).IsRadarDeactivating).write(0_u32);
        (&raw mut (*this).IsRadarJammedByPlayerMask).write(0_u32);
        (&raw mut (*this).IsPulseActive).write(0_u32);
        (&raw mut (*this).RadarPulseFrame).write(0_i32);
        (&raw mut (*this).SpecialRadarFrame).write(0_i32);
        (&raw mut (*this).RadarAnimFrame).write(0_i32);
        (&raw mut (*this).RadarX).write(0_u32);
        (&raw mut (*this).RadarY).write(0_u32);
        (&raw mut (*this).RadarCellWidth).write(0_u32);
        (&raw mut (*this).RadarCellHeight).write(0_u32);
        (&raw mut (*this).RadarCell).write(0_u32);
        (&raw mut (*this).BaseX).write(0_u32);
        (&raw mut (*this).BaseY).write(0_u32);
        (&raw mut (*this).RadarWidth).write(0_u32);
        (&raw mut (*this).RadarHeight).write(0_u32);
        (&raw mut (*this).IsZoomed).write(0_u32);
        (&raw mut (*this).IsPlayerNames).write(0_u32);
        (&raw mut (*this).IsHouseSpy).write(0_u32);
        (&raw mut (*this).ZoomFactor).write(0_i32);
        (&raw mut (*this).SpyingOn).write(0_i32);
        (&raw mut (*this).PixelPtr).write(0_u32);
        (&raw mut (*this).PixelStack).write([0_i32; 400]);
    }
    pub unsafe fn Is_Player_Names(this: *mut Self) -> i32 {
        return ((*this).IsPlayerNames as i32);
    }
    pub unsafe fn Spying_On_House(this: *mut Self) -> bool {
        return ((*this).IsHouseSpy != 0);
    }
    pub unsafe fn Is_Zoomed(this: *mut Self) -> i32 {
        return ((*this).IsZoomed as i32);
    }
}
impl DefaultConstructibleUnsafe for RadarClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RadX).write(0_i32);
        (&raw mut (*this).RadOffX).write(0_i32);
        (&raw mut (*this).RadY).write(0_i32);
        (&raw mut (*this).RadOffY).write(0_i32);
        (&raw mut (*this).RadWidth).write(0_i32);
        (&raw mut (*this).RadHeight).write(0_i32);
        (&raw mut (*this).RadIWidth).write(0_i32);
        (&raw mut (*this).RadIHeight).write(0_i32);
        (&raw mut (*this).RadPWidth).write(0_i32);
        (&raw mut (*this).RadPHeight).write(0_i32);
        (&raw mut (*this).IsToRedraw).write((false as u32));
        (&raw mut (*this).RadarCursorRedraw).write((false as u32));
        (&raw mut (*this).DoesRadarExist).write((false as u32));
        (&raw mut (*this).IsRadarActive).write((false as u32));
        (&raw mut (*this).IsRadarActivating).write((false as u32));
        (&raw mut (*this).IsRadarDeactivating).write((false as u32));
        (&raw mut (*this).IsRadarJammedByPlayerMask).write(0_u32);
        (&raw mut (*this).IsPulseActive).write((false as u32));
        (&raw mut (*this).RadarPulseFrame).write(0);
        (&raw mut (*this).SpecialRadarFrame).write(0);
        (&raw mut (*this).RadarAnimFrame).write(0);
        (&raw mut (*this).RadarX).write(0_u32);
        (&raw mut (*this).RadarY).write(0_u32);
        (&raw mut (*this).RadarCellWidth).write(0_u32);
        (&raw mut (*this).RadarCellHeight).write(0_u32);
        (&raw mut (*this).RadarCell).write(0_u32);
        (&raw mut (*this).BaseX).write(0_u32);
        (&raw mut (*this).BaseY).write(0_u32);
        (&raw mut (*this).RadarWidth).write(0_u32);
        (&raw mut (*this).RadarHeight).write(0_u32);
        (&raw mut (*this).IsZoomed).write((true as u32));
        (&raw mut (*this).IsPlayerNames).write((false as u32));
        (&raw mut (*this).IsHouseSpy).write((false as u32));
        (&raw mut (*this).ZoomFactor).write(0);
        (&raw mut (*this).SpyingOn).write(0);
        (&raw mut (*this).PixelPtr).write(0_u32);
        (&raw mut (*this).PixelStack).write([0_i32; 400]);
    }
}
impl Default for RadarClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadarClass = <RadarClass>::zero_init();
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
    CopyableUnsafe,
    Default,
)]
pub struct MapClass {
    pub IsSidebarActive: bool,
    pub Repair: GadgetClass,
    pub Upgrade: GadgetClass,
    pub Zoom: GadgetClass,
}
static mut RadarButton_19: std::cell::LazyCell<RadarClass_RTacticalClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RadarClass_RTacticalClass = <RadarClass_RTacticalClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
static mut RadarAnim_16: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
static mut RadarPulse_17: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
static mut RadarFrame_18: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut FullRedraw_29: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _IconStage_30: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                GraphicBufferClass::construct_1(&raw mut __v, 3, 3);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut _IconStage_30,
                ))
            });
            __static
        }
    });
pub static mut _TileStage_31: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                GraphicBufferClass::construct_1(&raw mut __v, 24, 24);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut _TileStage_31,
                ))
            });
            __static
        }
    });
impl RadarClass {
    unsafe fn One_Time(&mut self) {
        self.RadWidth = ((80) * (2));
        self.RadHeight = ((70) * (2));
        self.RadX = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            )
        }) - (self.RadWidth));
        self.RadY = ((7) * (2));
        self.RadPWidth = ((64) * (2));
        self.RadPHeight = ((64) * (2));
        self.RadOffX = 6;
        self.RadOffY = 7;
        self.RadIWidth = ((128) + (18));
        self.RadIHeight = ((128) + (2));
        (unsafe { DisplayClass::One_Time((self as *mut RadarClass)) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_19)).X = self.RadX;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_19)).Y = self.RadY;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_19)).Width = self.RadWidth;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_19)).Height = self.RadHeight;
    }
}
impl RadarClass {
    unsafe fn Init_Clear(&mut self) {
        (unsafe { DisplayClass::Init_Clear((self as *mut RadarClass)) });
        self.IsRadarActive = (false as u32);
        self.IsToRedraw = (true as u32);
        self.RadarCursorRedraw = (true as u32);
        self.IsRadarActivating = (false as u32);
        self.IsRadarDeactivating = (false as u32);
        self.DoesRadarExist = (false as u32);
        self.PixelPtr = 0_u32;
        self.IsPlayerNames = (false as u32);
        if (self.MapCellWidth != 0) || (self.MapCellHeight != 0) {
            self.IsZoomed = (false as u32);
            (unsafe {
                RadarClass::Zoom_Mode(
                    (self as *mut RadarClass),
                    (unsafe {
                        Coord_Cell_28(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).TacticalCoord,
                        )
                    }),
                )
            });
        }
    }
}
impl RadarClass {
    pub unsafe fn Radar_Activate(this: *mut Self, mut control: i32) -> bool {
        let mut old: bool = ((*this).IsRadarActive != 0);
        'switch: {
            match { control } {
                __v if __v == -1_i32 => {
                    {
                        let mut temp: i32 =
                            ((((*this).IsRadarActive as i32) == (false as i32)) as i32);
                        if (temp != 0) {
                            (unsafe { RadarClass::Radar_Activate(this, 1) });
                        } else {
                            (unsafe { RadarClass::Radar_Activate(this, 0) });
                        }
                    }
                    break 'switch;
                }
                __v if __v == 0 => {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive {
                        if ((*this).IsRadarActive != 0) && (!((*this).IsRadarDeactivating != 0)) {
                            (*this).IsRadarDeactivating = (true as u32);
                            (*this).IsRadarActive = (false as u32);
                            if (((*this).IsRadarActivating as i32) == (true as i32)) {
                                (*this).IsRadarActivating = (false as u32);
                            } else {
                                (*this).RadarAnimFrame =
                                    (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32);
                            }
                        }
                    } else {
                        (unsafe { RadarClass::Radar_Activate(this, 2) });
                    }
                    return (old);
                }
                __v if __v == 1 => {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive {
                        if (!((*this).IsRadarActivating != 0)) && (!((*this).IsRadarActive != 0)) {
                            (*this).IsRadarActivating = (true as u32);
                            if (((*this).IsRadarDeactivating as i32) == (true as i32)) {
                                (*this).IsRadarDeactivating = (false as u32);
                            } else {
                                if ((*this).DoesRadarExist != 0) {
                                    (*this).RadarAnimFrame =
                                        (RadarClass_RadarClassEnums_MAX_RADAR_FRAMES as i32);
                                } else {
                                    (*this).RadarAnimFrame = 0;
                                }
                            }
                        }
                    } else {
                        (unsafe { RadarClass::Radar_Activate(this, 3) });
                    }
                    return (old);
                }
                __v if __v == 2 => {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8)).Type as i32)
                        == (GameType_GAME_NORMAL as i32))
                    {
                        (unsafe {
                            GadgetClass::Disable(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_11)),
                            )
                        });
                    } else {
                        (unsafe {
                            GadgetClass::Enable(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_11)),
                            )
                        });
                    }
                    (*this).IsRadarActive = (false as u32);
                    (*this).IsRadarActivating = (false as u32);
                    (*this).IsRadarDeactivating = (false as u32);
                    break 'switch;
                }
                __v if __v == 3 => {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8)).Type as i32)
                        == (GameType_GAME_NORMAL as i32))
                        && (unsafe { RadarClass::Is_Zoomable((this).cast_const()) })
                    {
                        (unsafe {
                            GadgetClass::Enable(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_11)),
                            )
                        });
                    }
                    (*this).IsRadarActive = (true as u32);
                    (*this).IsRadarActivating = (false as u32);
                    (*this).IsRadarDeactivating = (false as u32);
                    break 'switch;
                }
                __v if __v == 4 => {
                    (*this).IsRadarActive = (false as u32);
                    (*this).IsRadarActivating = (false as u32);
                    (*this).IsRadarDeactivating = (false as u32);
                    (*this).DoesRadarExist = (false as u32);
                    (unsafe { DisplayClass::Flag_To_Redraw(this, false) });
                    (*this).IsToRedraw = (true as u32);
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if (((*this).IsRadarActive as i32) != (old as i32)) {
            (*this).IsToRedraw = (true as u32);
            (unsafe { DisplayClass::Flag_To_Redraw(this, false) });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FullRedraw_29)) =
            ((*this).IsRadarActive != 0);
        return (old);
    }
}
impl RadarClass {
    unsafe fn Draw_It(&mut self, forced: bool) {
        (unsafe { DisplayClass::Draw_It((self as *mut RadarClass), forced) });
    }
}
impl RadarClass {
    pub unsafe fn Render_Terrain(
        this: *mut Self,
        mut cell: i32,
        mut x: i32,
        mut y: i32,
        mut size: i32,
    ) {
        let mut list: [*mut TerrainClass; 4] = [
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        ];
        let mut listidx: i32 = 0;
        let mut lp: i32 = 0_i32;
        let mut lp2: i32 = 0_i32;
        let mut obj: *mut ObjectClass = (unsafe {
            CellClass::Cell_Occupier(
                &raw mut (*(unsafe {
                    DisplayClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                        cell,
                    )
                })),
            )
        });
        if (!(obj).is_null())
            && ((unsafe { ObjectClass::What_Am_I(&raw mut (*obj)) })
                == (RTTIType_RTTI_TERRAIN as i32))
        {
            list[(listidx.postfix_inc()) as usize] = (obj as *mut TerrainClass);
        }
        lp = 0;
        'loop_: while ((lp as usize)
            < ((::std::mem::size_of::<[*mut ObjectClass; 10]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize))))
        {
            'for_body: {
                obj = (*(unsafe {
                    DisplayClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                        cell,
                    )
                }))
                .Overlapper[(lp) as usize];
                if (!(obj).is_null())
                    && ((unsafe { ObjectClass::What_Am_I(&raw mut (*obj)) })
                        == (RTTIType_RTTI_TERRAIN as i32))
                {
                    list[(listidx.postfix_inc()) as usize] = (obj as *mut TerrainClass);
                }
            }
            lp.postfix_inc();
        }
        if !(listidx != 0) {
            return;
        }
        if ((size) == (1)) {
            (unsafe {
                GraphicViewPortClass::Put_Pixel(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                    x,
                    y,
                    21,
                )
            });
            return;
        }
        lp = 0;
        'loop_: while ((lp) < ((listidx) - (1))) {
            'for_body: {
                lp2 = ((lp) + (1));
                'loop_: while ((lp2) < (listidx)) {
                    'for_body: {
                        if ((unsafe { TerrainClass::Sort_Y(&raw mut (*list[(lp) as usize])) })
                            > (unsafe { TerrainClass::Sort_Y(&raw mut (*list[(lp2) as usize])) }))
                        {
                            let mut terrain: *mut TerrainClass = list[(lp) as usize];
                            list[(lp) as usize] = list[(lp2) as usize];
                            list[(lp2) as usize] = terrain;
                        }
                    }
                    lp2.postfix_inc();
                }
            }
            lp.postfix_inc();
        }
        lp = 0;
        'loop_: while ((lp) < (listidx)) {
            'for_body: {
                let mut icon: *mut u8 =
                    (unsafe { TerrainClass::Radar_Icon(&raw mut (*list[(lp) as usize]), cell) });
                if !(!(icon).is_null()) {
                    break 'for_body;
                }
                (unsafe {
                    Buffer_To_Page_32(
                        0,
                        0,
                        3,
                        3,
                        (icon).cast_const(),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _IconStage_30)),
                    )
                });
                (unsafe {
                    let _scalex: i32 = (*this).ZoomFactor;
                    let _scaley: i32 = (*this).ZoomFactor;
                    GraphicViewPortClass::Scale_18(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _IconStage_30)),
                        &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                        0,
                        0,
                        x,
                        y,
                        3,
                        3,
                        _scalex,
                        _scaley,
                        1,
                        ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingBrighten_3))
                            [(0) as usize] as *mut u8) as *mut u8
                            as *mut libc::c_char),
                    )
                });
            }
            lp.postfix_inc();
        }
    }
}
impl RadarClass {
    pub unsafe fn Render_Infantry(
        this: *mut Self,
        mut cell: i32,
        mut x: i32,
        mut y: i32,
        mut size: i32,
    ) {
        let mut obj: *mut ObjectClass = std::ptr::null_mut();
        obj = (unsafe {
            CellClass::Cell_Occupier(
                &raw mut (*(unsafe {
                    DisplayClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                        cell,
                    )
                })),
            )
        });
        'loop_: while !(obj).is_null() {
            if (unsafe { ObjectClass::Is_Techno(&raw mut (*obj)) })
                && (unsafe {
                    TechnoClass::Is_Visible_On_Radar(&raw mut (*(obj as *mut TechnoClass)))
                })
            {
                let mut color: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_12))
                        [((*(*(obj as *mut InfantryClass)).House).RemapColor) as usize]
                        .Bar;
                let mut xoff: i32 = 0_i32;
                let mut yoff: i32 = 0_i32;
                let mut subsize: i32 = (if ((1) > ((size) / (3))) {
                    (1)
                } else {
                    ((size) / (3))
                });
                'switch: {
                    match { (unsafe { ObjectClass::What_Am_I(&raw mut (*obj)) }) } {
                        __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                            xoff = (((unsafe { Coord_XLepton_33((*obj).Coord) })
                                / ((256) / ((size) + (1))))
                                - ((subsize) / (2)));
                            xoff = (if ((xoff) > (0)) { (xoff) } else { (0) });
                            xoff = (if ((xoff) < ((size) - (subsize))) {
                                (xoff)
                            } else {
                                ((size) - (subsize))
                            });
                            yoff = (((unsafe { Coord_YLepton_34((*obj).Coord) })
                                / ((256) / ((size) + (1))))
                                - ((subsize) / (2)));
                            yoff = (if ((yoff) > (0)) { (yoff) } else { (0) });
                            yoff = (if ((yoff) < ((size) - (subsize))) {
                                (yoff)
                            } else {
                                ((size) - (subsize))
                            });
                            if (unsafe {
                                InfantryClass::operator_eq(
                                    &raw mut (*(obj as *mut InfantryClass)),
                                    InfantryType_INFANTRY_SPY,
                                )
                            }) {
                                color = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut ColorRemaps_12,
                                ))
                                    [((*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_7,
                                    )))
                                    .RemapColor) as usize]
                                    .Bar;
                            }
                            (unsafe {
                                let _x1: i32 = ((x) + (xoff));
                                let _y1: i32 = ((y) + (yoff));
                                let _x2: i32 = (((x) + (xoff)) + ((subsize) - (1)));
                                let _y2: i32 = (((y) + (yoff)) + ((subsize) - (1)));
                                GraphicViewPortClass::Fill_Rect(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicPage_2,
                                    ))),
                                    _x1,
                                    _y1,
                                    _x2,
                                    _y2,
                                    color,
                                )
                            });
                            break 'switch;
                        }
                        __v if __v == (RTTIType_RTTI_UNIT as i32)
                            || __v == (RTTIType_RTTI_VESSEL as i32)
                            || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
                        {
                            (unsafe {
                                let _x1: i32 = x;
                                let _y1: i32 = y;
                                let _x2: i32 = (((x) + (size)) - (1));
                                let _y2: i32 = (((y) + (size)) - (1));
                                GraphicViewPortClass::Fill_Rect(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicPage_2,
                                    ))),
                                    _x1,
                                    _y1,
                                    _x2,
                                    _y2,
                                    color,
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
            obj = (*obj).Next;
        }
    }
}
impl RadarClass {
    pub unsafe fn Render_Overlay(
        this: *mut Self,
        mut cell: i32,
        mut x: i32,
        mut y: i32,
        mut size: i32,
    ) {
        let mut overlay: OverlayType =
            (*(unsafe { DisplayClass::operator_index(&raw mut (*this), cell) })).Overlay;
        if ((overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let mut otype: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference(overlay) }).cast_const();
            if (*otype).IsRadarVisible {
                let mut icon: *mut u8 = (unsafe {
                    OverlayTypeClass::Radar_Icon(
                        &raw const (*otype),
                        (*(unsafe { DisplayClass::operator_index(&raw mut (*this), cell) }))
                            .OverlayData,
                    )
                });
                if !(!(icon).is_null()) {
                    return;
                }
                (unsafe {
                    Buffer_To_Page_32(
                        0,
                        0,
                        3,
                        3,
                        (icon).cast_const(),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _IconStage_30)),
                    )
                });
                if (*otype).IsTiberium {
                    if ((size) == (1)) {
                        (unsafe {
                            GraphicViewPortClass::Put_Pixel(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                x,
                                y,
                                (ColorType_GREY as i32),
                            )
                        });
                    } else {
                        (unsafe {
                            let _scalex: i32 = size;
                            let _scaley: i32 = size;
                            GraphicViewPortClass::Scale_18(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut _IconStage_30,
                                )),
                                &mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                                0,
                                0,
                                x,
                                y,
                                3,
                                3,
                                _scalex,
                                _scaley,
                                1,
                                ((&mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FadingYellow_5,
                                ))[(0) as usize] as *mut u8)
                                    as *mut u8
                                    as *mut libc::c_char),
                            )
                        });
                    }
                }
            }
        }
    }
}
impl RadarClass {
    pub unsafe fn Zoom_Mode(this: *mut Self, mut cell: i32) {
        let mut map_c_width: i32 = 0_i32;
        let mut map_c_height: i32 = 0_i32;
        if (unsafe { RadarClass::Is_Zoomable((this).cast_const()) }) {
            (*this).IsZoomed = (!((*this).IsZoomed != 0) as u32);
        } else {
            (*this).IsZoomed = (true as u32);
        }
        (*this).BaseX = 0_u32;
        (*this).BaseY = 0_u32;
        if !((*this).IsZoomed != 0) {
            let mut xfactor: i32 = (((*this).RadIWidth) / ((*this).MapCellWidth));
            let mut yfactor: i32 = (((*this).RadIHeight) / ((*this).MapCellHeight));
            (*this).ZoomFactor = (if ((if ((xfactor) < (yfactor)) {
                (xfactor)
            } else {
                (yfactor)
            }) > (1))
            {
                (if ((xfactor) < (yfactor)) {
                    (xfactor)
                } else {
                    (yfactor)
                })
            } else {
                (1)
            });
            map_c_width = (*this).MapCellWidth;
            map_c_height = (*this).MapCellHeight;
        } else {
            (*this).ZoomFactor = 3;
            map_c_width = (((*this).RadIWidth) / ((*this).ZoomFactor));
            map_c_height = (((*this).RadIHeight) / ((*this).ZoomFactor));
        }
        map_c_width = (if ((map_c_width) < ((62) * (2))) {
            (map_c_width)
        } else {
            ((62) * (2))
        });
        map_c_width = (if ((map_c_width) < ((*this).MapCellWidth)) {
            (map_c_width)
        } else {
            ((*this).MapCellWidth)
        });
        map_c_height = (if ((map_c_height) < ((62) * (2))) {
            (map_c_height)
        } else {
            ((62) * (2))
        });
        map_c_height = (if ((map_c_height) < ((*this).MapCellHeight)) {
            (map_c_height)
        } else {
            ((*this).MapCellHeight)
        });
        let mut rem_x: i32 = (((*this).RadIWidth) - ((map_c_width) * ((*this).ZoomFactor)));
        let mut rem_y: i32 = (((*this).RadIHeight) - ((map_c_height) * ((*this).ZoomFactor)));
        (*this).BaseX = (((rem_x) / (2)) as u32);
        (*this).BaseY = (((rem_y) / (2)) as u32);
        (*this).RadarCellWidth = (map_c_width as u32);
        (*this).RadarCellHeight = (map_c_height as u32);
        (*this).RadarWidth = ((((*this).RadIWidth) - (rem_x)) as u32);
        (*this).RadarHeight = ((((*this).RadIHeight) - (rem_y)) as u32);
        (unsafe { RadarClass::Set_Radar_Position(this, cell) });
        (*this).IsToRedraw = (true as u32);
        (unsafe { DisplayClass::Flag_To_Redraw(this, false) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FullRedraw_29)) = true;
    }
}
impl RadarClass {
    pub unsafe fn Is_Zoomable(this: *const Self) -> bool {
        let mut xfactor: i32 = (((*this).RadIWidth) / ((*this).MapCellWidth));
        let mut yfactor: i32 = (((*this).RadIHeight) / ((*this).MapCellHeight));
        let mut factor: i32 = (if ((if ((xfactor) < (yfactor)) {
            (xfactor)
        } else {
            (yfactor)
        }) > (1))
        {
            (if ((xfactor) < (yfactor)) {
                (xfactor)
            } else {
                (yfactor)
            })
        } else {
            (1)
        });
        if ((factor) == (3)) {
            return (false);
        }
        return (true);
    }
}
impl RadarClass {
    pub unsafe fn Plot_Radar_Pixel(this: *mut Self, mut cell: i32) {
        if ((cell) == (-1_i32)) {
            cell = 1;
        }
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        if (!((*this).IsRadarActive != 0)) || ((cell as u32) > (((128) * (128)) as u32)) {
            return;
        }
        if (!(unsafe { DisplayClass::In_Radar(this, cell) }))
            || (!(unsafe { RadarClass::Cell_On_Radar(this, cell) }))
        {
            return;
        }
        x = ((((unsafe { Cell_X_23(cell) }) as u32).wrapping_sub((*this).RadarX)) as i32);
        y = ((((unsafe { Cell_Y_24(cell) }) as u32).wrapping_sub((*this).RadarY)) as i32);
        if ((x as u32) >= ((*this).RadarCellWidth)) || ((y as u32) >= ((*this).RadarCellHeight)) {
            return;
        }
        let mut usjamming: bool = false;
        if ((unsafe {
            GraphicViewPortClass::Lock(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
            )
        }) != 0)
        {
            let mut cellptr: *mut CellClass =
                (&mut (*(unsafe { DisplayClass::operator_index(&raw mut (*this), cell) }))
                    as *mut CellClass);
            x = (((((((*this).RadX) + ((*this).RadOffX)) as u32).wrapping_add((*this).BaseX))
                .wrapping_add((((x) * ((*this).ZoomFactor)) as u32))) as i32);
            y = (((((((*this).RadY) + ((*this).RadOffY)) as u32).wrapping_add((*this).BaseY))
                .wrapping_add((((y) * ((*this).ZoomFactor)) as u32))) as i32);
            let mut color: i32 = (ColorType_TBLACK as i32);
            let mut housebit: i32 = ((1)
                << ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7))).Class)
                    .House));
            let mut celljammed: i32 =
                (*(unsafe { DisplayClass::operator_index(&raw mut (*this), cell) })).Jammed;
            let mut jammed: i32 = ((celljammed) & ((65535) - (housebit)));
            if (!(jammed != 0))
                && (((*(unsafe { DisplayClass::operator_index(&raw mut (*this), cell) })).IsMapped)
                    || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_13)))
            {
                color = (unsafe { CellClass::Cell_Color(&raw mut (*cellptr), true) });
                if (((celljammed) & (housebit)) != 0) && ((color) == (ColorType_TBLACK as i32)) {
                    color = (ColorType_BLACK as i32);
                    usjamming = true;
                }
            } else {
                color = (ColorType_BLACK as i32);
            }
            if ((color) == (ColorType_TBLACK as i32)) {
                if (((*this).ZoomFactor) > (1)) {
                    let mut ptr: *const ::libc::c_void = std::ptr::null();
                    let mut icon: i32 = 0_i32;
                    if (((*cellptr).TType) != (TemplateType_TEMPLATE_NONE as i32))
                        && (((*cellptr).TType) != (255))
                    {
                        ptr = (unsafe {
                            TemplateTypeClass::Get_Image_Data(
                                &raw mut (*(unsafe {
                                    TemplateTypeClass::As_Reference((*cellptr).TType)
                                })),
                            )
                        });
                        icon = (*cellptr).TIcon;
                    }
                    if (ptr).is_null() {
                        ptr = (unsafe {
                            TemplateTypeClass::Get_Image_Data(
                                &raw mut (*(unsafe {
                                    TemplateTypeClass::As_Reference(
                                        (TemplateType_TEMPLATE_CLEAR1 as i32),
                                    )
                                })),
                            )
                        });
                        icon = (unsafe { CellClass::Clear_Icon(&raw mut (*cellptr)) });
                    }
                    let mut iconset: *const IconsetClass = (ptr as *const IconsetClass);
                    let mut icondata: *const u8 =
                        (unsafe { IconsetClass::Icon_Data(&raw const (*iconset)) });
                    icon &= 255;
                    icon = ((*((unsafe { IconsetClass::Map_Data(&raw const (*iconset)) })
                        .offset((icon) as isize))) as i32);
                    let mut data: *mut u8 =
                        (icondata as *mut u8).offset(((icon) * ((24) * (24))) as isize);
                    (unsafe {
                        Buffer_To_Page_32(
                            0,
                            0,
                            24,
                            24,
                            (data).cast_const(),
                            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _TileStage_31)),
                        )
                    });
                    (unsafe {
                        let _scalex: i32 = (*this).ZoomFactor;
                        let _scaley: i32 = (*this).ZoomFactor;
                        GraphicViewPortClass::Scale_17(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut _TileStage_31,
                            )),
                            &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                            0,
                            0,
                            x,
                            y,
                            24,
                            24,
                            _scalex,
                            _scaley,
                            1,
                        )
                    });
                } else {
                    (unsafe {
                        GraphicViewPortClass::Put_Pixel(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
                            x,
                            y,
                            (unsafe { CellClass::Cell_Color(&raw mut (*cellptr), false) }),
                        )
                    });
                }
            } else {
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = (((x) + ((*this).ZoomFactor)) - (1));
                    let _y2: i32 = (((y) + ((*this).ZoomFactor)) - (1));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        color,
                    )
                });
            }
            if ((color) != (ColorType_BLACK as i32)) {
                (unsafe {
                    let _size: i32 = (*this).ZoomFactor;
                    RadarClass::Render_Overlay(this, cell, x, y, _size)
                });
                (unsafe {
                    let _size: i32 = (*this).ZoomFactor;
                    RadarClass::Render_Terrain(this, cell, x, y, _size)
                });
                (unsafe {
                    let _size: i32 = (*this).ZoomFactor;
                    RadarClass::Render_Infantry(this, cell, x, y, _size)
                });
            } else {
                if usjamming {
                    (unsafe {
                        let _size: i32 = (*this).ZoomFactor;
                        RadarClass::Render_Infantry(this, cell, x, y, _size)
                    });
                }
            }
            (unsafe {
                GraphicViewPortClass::Unlock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                )
            });
        }
    }
}
impl RadarClass {
    pub unsafe fn Radar_Pixel(this: *mut Self, mut cell: i32) {
        if (((*this).IsRadarActive != 0)
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive))
            && (unsafe { RadarClass::Cell_On_Radar(this, cell) })
        {
            (*this).IsToRedraw = (true as u32);
            (*(unsafe { DisplayClass::operator_index(&raw mut (*this), cell) })).IsPlot = true;
            if (((*this).PixelPtr) < (RadarClass_PixelStackEnums_PIXELSTACK as u32)) {
                (*this).PixelStack[((*this).PixelPtr.postfix_inc()) as usize] = cell;
            }
        }
    }
}
impl RadarClass {
    pub unsafe fn Click_In_Radar(
        this: *const Self,
        ptr_x: *mut i32,
        ptr_y: *mut i32,
        mut change: bool,
    ) -> i32 {
        let mut x: i32 = (*ptr_x);
        let mut y: i32 = (*ptr_y);
        if (!((*this).IsRadarActive != 0))
            || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive))
        {
            return (0);
        }
        x -= (((*this).RadX) + ((*this).RadOffX));
        y -= (((*this).RadY) + ((*this).RadOffY));
        if ((x) < ((*this).RadIWidth)) && ((y) < ((*this).RadIHeight)) {
            x = ((x as u32).wrapping_sub((*this).BaseX)) as i32;
            y = ((y as u32).wrapping_sub((*this).BaseY)) as i32;
            if ((x as u32)
                < (((*this).RadarWidth).wrapping_add(((((*this).ZoomFactor) - (1)) as u32))))
                && ((y as u32)
                    < (((*this).RadarHeight).wrapping_add(((((*this).ZoomFactor) - (1)) as u32))))
            {
                x = ((((*this).RadarX).wrapping_add((((x) / ((*this).ZoomFactor)) as u32))) as i32);
                y = ((((*this).RadarY).wrapping_add((((y) / ((*this).ZoomFactor)) as u32))) as i32);
                if change {
                    (*ptr_x) = x;
                    (*ptr_y) = y;
                }
                return (1);
            }
            return (-1_i32);
        }
        return (0);
    }
}
impl RadarClass {
    unsafe fn Click_Cell_Calc(&self, x: i32, y: i32) -> i32 {
        let result: i32 = (unsafe {
            RadarClass::Click_In_Radar((self as *const RadarClass), &mut x, &mut y, true)
        });
        'switch: {
            match { result } {
                __v if __v == 1 => {
                    return (unsafe { XY_Cell_26(x, y) });
                }
                __v if __v == -1_i32 => {
                    return (-1_i32);
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (unsafe {
            DisplayClass::Click_Cell_Calc((self as *const RadarClass).cast_const(), x, y)
        });
    }
}
impl RadarClass {
    unsafe fn Map_Cell(
        &mut self,
        cell: i32,
        house: *mut HouseClass,
        check_radar_spied: bool,
        and_for_allies: bool,
    ) -> bool {
        if (unsafe {
            DisplayClass::Map_Cell(
                (self as *mut RadarClass),
                cell,
                house,
                check_radar_spied,
                and_for_allies,
            )
        }) {
            (unsafe { RadarClass::Radar_Pixel((self as *mut RadarClass), cell) });
            return (true);
        }
        return (false);
    }
}
impl RadarClass {
    pub unsafe fn Cursor_Cell(this: *mut Self, mut cell: i32, mut value: i32) {
        if (unsafe { RadarClass::Cell_On_Radar(this, cell) }) {
            let mut temp: i32 =
                ((*(unsafe { DisplayClass::operator_index(&raw mut (*this), cell) })).IsRadarCursor
                    as i32);
            if ((temp) != (value)) {
                (*(unsafe { DisplayClass::operator_index(&raw mut (*this), cell) }))
                    .IsRadarCursor = (value != 0);
                if ((value) == (0)) {
                    (unsafe { RadarClass::Plot_Radar_Pixel(this, cell) });
                }
            }
        }
    }
}
impl RadarClass {
    pub unsafe fn Mark_Radar(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut value: i32,
        mut barlen: i32,
    ) {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        x1 = ((((*this).RadarX).wrapping_add((((x1) / ((*this).ZoomFactor)) as u32))) as i32);
        y1 = ((((*this).RadarY).wrapping_add((((y1) / ((*this).ZoomFactor)) as u32))) as i32);
        x2 = ((((*this).RadarX).wrapping_add((((x2) / ((*this).ZoomFactor)) as u32))) as i32);
        y2 = ((((*this).RadarY).wrapping_add((((y2) / ((*this).ZoomFactor)) as u32))) as i32);
        barlen = (((barlen) / ((*this).ZoomFactor)) + (1));
        {
            let mut lp: i32 = 0;
            'loop_: while ((lp) <= (barlen)) {
                'for_body: {
                    x = ((x1) + (lp));
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_26(x, y1) }), value)
                    });
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_26(x, y2) }), value)
                    });
                    x = ((x2) - (lp));
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_26(x, y1) }), value)
                    });
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_26(x, y2) }), value)
                    });
                    y = ((y1) + (lp));
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_26(x1, y) }), value)
                    });
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_26(x2, y) }), value)
                    });
                    y = ((y2) - (lp));
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_26(x1, y) }), value)
                    });
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_26(x2, y) }), value)
                    });
                }
                lp.postfix_inc();
            }
        }
    }
}
impl RadarClass {
    pub unsafe fn Cell_XY_To_Radar_Pixel(
        this: *mut Self,
        mut cellx: i32,
        mut celly: i32,
        x: *mut i32,
        y: *mut i32,
    ) {
        (*x) = ((((cellx as u32).wrapping_sub((*this).RadarX))
            .wrapping_mul(((*this).ZoomFactor as u32))) as i32);
        (*y) = ((((celly as u32).wrapping_sub((*this).RadarY))
            .wrapping_mul(((*this).ZoomFactor as u32))) as i32);
    }
}
impl RadarClass {
    unsafe fn Jam_Cell(&mut self, cell: i32, house: *mut HouseClass) -> bool {
        let jam: u16 = (((1) << ((*(*house).Class).House)) as u16);
        (*(unsafe {
            DisplayClass::operator_index(&raw mut (*(self as *mut RadarClass)), cell)
        }))
        .Jammed |= (jam as i32);
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8)).Type as i32)
            != (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            if ((house) != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7))) {
                (unsafe {
                    DisplayClass::Shroud_Cell(
                        (self as *mut RadarClass),
                        cell,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7)),
                    )
                });
            }
        } else {
            {
                let i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        SessionPlayerList::Count(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8))
                                .Players,
                        )
                    }))
                {
                    'for_body: {
                        let player_house: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (*(unsafe {
                                    SessionPlayerList::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_8,
                                        ))
                                        .Players,
                                        i,
                                    )
                                }))
                                .Player
                                .ID,
                            )
                        });
                        if (((*player_house).IsHuman) && ((player_house) != (house)))
                            && (!(unsafe { HouseClass::Is_Ally(&raw mut (*house), player_house) }))
                        {
                            (unsafe {
                                DisplayClass::Shroud_Cell(
                                    (self as *mut RadarClass),
                                    cell,
                                    player_house,
                                )
                            });
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        (unsafe { RadarClass::Radar_Pixel((self as *mut RadarClass), cell) });
        return (true);
    }
}
impl RadarClass {
    unsafe fn UnJam_Cell(&mut self, cell: i32, house: *mut HouseClass) -> bool {
        let jam: u16 = (((1) << ((*(*house).Class).House)) as u16);
        (unsafe {
            CellClass::Redraw_Objects(
                &raw mut (*(unsafe {
                    DisplayClass::operator_index(&raw mut (*(self as *mut RadarClass)), cell)
                })),
            )
        });
        (*(unsafe {
            DisplayClass::operator_index(&raw mut (*(self as *mut RadarClass)), cell)
        }))
        .Jammed &= ((65535) - (jam as i32));
        (unsafe { RadarClass::Radar_Pixel((self as *mut RadarClass), cell) });
        return (true);
    }
}
impl RadarClass {
    pub unsafe fn Radar_Cursor(this: *mut Self, mut forced: i32) {
        let mut oldpage: *mut GraphicViewPortClass = std::ptr::null_mut();
        let mut x1: i32 = 0_i32;
        let mut y1: i32 = 0_i32;
        let mut x2: i32 = 0_i32;
        let mut y2: i32 = 0_i32;
        let mut tac_cell: i32 = (unsafe { Coord_Cell_28((*this).TacticalCoord) });
        let mut tac_cell_x: i32 = (unsafe { Cell_X_23(tac_cell) });
        let mut tac_cell_y: i32 = (unsafe { Cell_Y_24(tac_cell) });
        let mut barlen: i32 = 6;
        if ((((tac_cell) != (-1_i32))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut _last_pos_35)) == (tac_cell)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_36))
                == ((*this).SpecialRadarFrame)))
            && (!(forced != 0))
        {
            return;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut _last_pos_35)) != (-1_i32)) {
            let mut last_cell_x: i32 = (unsafe {
                Cell_X_23((*std::cell::LazyCell::force_mut(&mut *&raw mut _last_pos_35)))
            });
            let mut last_cell_y: i32 = (unsafe {
                Cell_Y_24((*std::cell::LazyCell::force_mut(&mut *&raw mut _last_pos_35)))
            });
            (unsafe {
                RadarClass::Cell_XY_To_Radar_Pixel(this, last_cell_x, last_cell_y, &mut x1, &mut y1)
            });
            (unsafe {
                let _cellx: i32 =
                    ((last_cell_x) + (unsafe { Lepton_To_Cell_25((*this).TacLeptonWidth) }));
                let _celly: i32 =
                    ((last_cell_y) + (unsafe { Lepton_To_Cell_25((*this).TacLeptonHeight) }));
                RadarClass::Cell_XY_To_Radar_Pixel(this, _cellx, _celly, &mut x2, &mut y2)
            });
            x2.postfix_dec();
            y2.postfix_dec();
            x1 -= (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_36));
            y1 -= (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_36));
            x2 += (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_36));
            y2 += (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_36));
            (unsafe { RadarClass::Mark_Radar(this, x1, y1, x2, y2, 0, barlen) });
        }
        (unsafe {
            RadarClass::Cell_XY_To_Radar_Pixel(this, tac_cell_x, tac_cell_y, &mut x1, &mut y1)
        });
        (unsafe {
            let _cellx: i32 =
                ((tac_cell_x) + (unsafe { Lepton_To_Cell_25((*this).TacLeptonWidth) }));
            let _celly: i32 =
                ((tac_cell_y) + (unsafe { Lepton_To_Cell_25((*this).TacLeptonHeight) }));
            RadarClass::Cell_XY_To_Radar_Pixel(this, _cellx, _celly, &mut x2, &mut y2)
        });
        x2.postfix_dec();
        y2.postfix_dec();
        x1 -= (*this).SpecialRadarFrame;
        y1 -= (*this).SpecialRadarFrame;
        x2 += (*this).SpecialRadarFrame;
        y2 += (*this).SpecialRadarFrame;
        (unsafe { RadarClass::Mark_Radar(this, x1, y1, x2, y2, 1, barlen) });
        oldpage = (unsafe {
            Set_Logic_Page_37(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)))
        });
        object_unsafe!(
            draw_window,
            GraphicViewPortClass::construct_1(
                ((unsafe {
                    GraphicViewPortClass::Get_Graphic_Buffer(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                    )
                }) as *mut ::libc::c_void),
                (((((((*this).RadX) + ((*this).RadOffX)) as u32).wrapping_add((*this).BaseX))
                    .wrapping_add(
                        ((unsafe {
                            GraphicViewPortClass::Get_XPos(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                            )
                        }) as u32)
                    )) as i32),
                (((((((*this).RadY) + ((*this).RadOffY)) as u32).wrapping_add((*this).BaseY))
                    .wrapping_add(
                        ((unsafe {
                            GraphicViewPortClass::Get_YPos(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                            )
                        }) as u32)
                    )) as i32),
                ((*this).RadarWidth as i32),
                ((*this).RadarHeight as i32)
            )
        );
        (unsafe {
            let _x1: i32 = x1;
            let _y1: i32 = y1;
            let _x2: i32 = ((x1) + (barlen));
            let _y2: i32 = y1;
            GraphicViewPortClass::Draw_Line(
                &raw mut draw_window,
                _x1,
                _y1,
                _x2,
                _y2,
                (ColorType_LTGREEN as i32),
            )
        });
        (unsafe {
            let _x1: i32 = x1;
            let _y1: i32 = y1;
            let _x2: i32 = x1;
            let _y2: i32 = ((y1) + (barlen));
            GraphicViewPortClass::Draw_Line(
                &raw mut draw_window,
                _x1,
                _y1,
                _x2,
                _y2,
                (ColorType_LTGREEN as i32),
            )
        });
        (unsafe {
            let _x1: i32 = ((x2) - (barlen));
            let _y1: i32 = y1;
            let _x2: i32 = x2;
            let _y2: i32 = y1;
            GraphicViewPortClass::Draw_Line(
                &raw mut draw_window,
                _x1,
                _y1,
                _x2,
                _y2,
                (ColorType_LTGREEN as i32),
            )
        });
        (unsafe {
            let _x1: i32 = x2;
            let _y1: i32 = y1;
            let _x2: i32 = x2;
            let _y2: i32 = ((y1) + (barlen));
            GraphicViewPortClass::Draw_Line(
                &raw mut draw_window,
                _x1,
                _y1,
                _x2,
                _y2,
                (ColorType_LTGREEN as i32),
            )
        });
        (unsafe {
            let _x1: i32 = x1;
            let _y1: i32 = ((y2) - (barlen));
            let _x2: i32 = x1;
            let _y2: i32 = y2;
            GraphicViewPortClass::Draw_Line(
                &raw mut draw_window,
                _x1,
                _y1,
                _x2,
                _y2,
                (ColorType_LTGREEN as i32),
            )
        });
        (unsafe {
            let _x1: i32 = x1;
            let _y1: i32 = y2;
            let _x2: i32 = ((x1) + (barlen));
            let _y2: i32 = y2;
            GraphicViewPortClass::Draw_Line(
                &raw mut draw_window,
                _x1,
                _y1,
                _x2,
                _y2,
                (ColorType_LTGREEN as i32),
            )
        });
        (unsafe {
            let _x1: i32 = x2;
            let _y1: i32 = ((y2) - (barlen));
            let _x2: i32 = x2;
            let _y2: i32 = y2;
            GraphicViewPortClass::Draw_Line(
                &raw mut draw_window,
                _x1,
                _y1,
                _x2,
                _y2,
                (ColorType_LTGREEN as i32),
            )
        });
        (unsafe {
            let _x1: i32 = ((x2) - (barlen));
            let _y1: i32 = y2;
            let _x2: i32 = x2;
            let _y2: i32 = y2;
            GraphicViewPortClass::Draw_Line(
                &raw mut draw_window,
                _x1,
                _y1,
                _x2,
                _y2,
                (ColorType_LTGREEN as i32),
            )
        });
        (unsafe { Set_Logic_Page_38(oldpage) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_pos_35)) = tac_cell;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_36)) =
            (*this).SpecialRadarFrame;
        (*this).RadarCursorRedraw = 0_u32;
    }
}
static mut _last_pos_35: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { -1_i32 });
static mut _last_frame_36: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
impl RadarClass {
    pub unsafe fn Radar_Anim(this: *mut Self) {
        if ((*this).IsPlayerNames != 0) {
            return;
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive) {
            return;
        }
        let mut oldpage: *mut GraphicViewPortClass = (unsafe {
            Set_Logic_Page_37(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)))
        });
        object_unsafe!(
            draw_window,
            GraphicViewPortClass::construct_1(
                ((unsafe {
                    GraphicViewPortClass::Get_Graphic_Buffer(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                    )
                }) as *mut ::libc::c_void),
                ((((*this).RadX) + ((*this).RadOffX))
                    + (unsafe {
                        GraphicViewPortClass::Get_XPos(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
                        )
                    })),
                ((((*this).RadY) + ((*this).RadOffY))
                    + (unsafe {
                        GraphicViewPortClass::Get_YPos(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
                        )
                    })),
                (*this).RadIWidth,
                (*this).RadIHeight
            )
        );
        (unsafe {
            let _x: i32 = ((((*this).RadX) + ((*this).RadOffX)) - (1));
            let _y: i32 = ((((*this).RadY) + ((*this).RadOffY)) - (1));
            let _w: i32 = (((*this).RadIWidth) + (2));
            let _h: i32 = (((*this).RadIHeight) + (2));
            Draw_Box_39(_x, _y, _w, _h, 1, true)
        });
        (unsafe { GraphicViewPortClass::Clear(&raw mut draw_window) });
        (unsafe {
            let _frame: i32 = (*this).RadarAnimFrame;
            let _x: i32 = (*this).RadX;
            let _y: i32 = (((*this).RadY) + ((1) * (2)));
            CC_Draw_Shape_40(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarAnim_16)),
                _frame,
                _x,
                _y,
                0,
                0,
            )
        });
        (unsafe { DisplayClass::Flag_To_Redraw(this, false) });
        (unsafe { Set_Logic_Page_38(oldpage) });
    }
}
impl RadarClass {
    unsafe fn AI(&mut self, input: *mut i32, x: i32, y: i32) {
        if ((self.IsRadarActive != 0)
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive))
            && (self.SpecialRadarFrame != 0)
        {
            self.SpecialRadarFrame.postfix_dec();
            self.RadarCursorRedraw = 1_u32;
            self.IsToRedraw = 1_u32;
            (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
        }
        if (self.IsRadarActivating != 0) {
            if !(self.DoesRadarExist != 0) {
                self.RadarAnimFrame.postfix_inc();
                if ((self.RadarAnimFrame)
                    < (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32))
                {
                    self.IsToRedraw = (true as u32);
                    (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
                } else {
                    self.DoesRadarExist = (true as u32);
                    (unsafe { RadarClass::Radar_Activate((self as *mut RadarClass), 3) });
                }
            } else {
                self.RadarAnimFrame.postfix_dec();
                if ((self.RadarAnimFrame)
                    > (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32))
                {
                    self.IsToRedraw = (true as u32);
                    (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
                } else {
                    (unsafe { RadarClass::Radar_Activate((self as *mut RadarClass), 3) });
                }
            }
        }
        if (self.IsRadarDeactivating != 0) {
            self.RadarAnimFrame.postfix_inc();
            if ((self.RadarAnimFrame) == (RadarClass_RadarClassEnums_MAX_RADAR_FRAMES as i32)) {
                self.IsRadarDeactivating = (false as u32);
            } else {
                self.IsToRedraw = (true as u32);
                (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
            }
        }
        if (!(self.IsRadarActivating != 0)) && (!(self.IsRadarDeactivating != 0)) {
            self.RadarAnimFrame.postfix_inc();
            if ((self.RadarAnimFrame) < (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32)) {
                self.RadarAnimFrame = (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32);
            }
            if ((self.RadarAnimFrame)
                > ((3) + (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32)))
            {
                self.RadarAnimFrame = (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32);
            }
            self.IsToRedraw = (true as u32);
            (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
        }
        if (self.IsPulseActive != 0) {
            (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), true) });
            self.IsToRedraw = (true as u32);
            if ((self.RadarPulseFrame) >= (8)) {
                self.RadarPulseFrame = 0;
                self.IsPulseActive = (false as u32);
            }
        }
        (unsafe { DisplayClass::AI((self as *mut RadarClass), input, x, y) });
    }
}
impl RadarClass_RTacticalClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        let cell: i32 = 0_i32;
        let x: i32 = 0_i32;
        let y: i32 = 0_i32;
        let cellx: i32 = 0_i32;
        let celly: i32 = 0_i32;
        let shadow: bool = false;
        let object: *mut ObjectClass = std::ptr::null_mut();
        let action: ActionType = ActionType_ACTION_NONE;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive {
            (unsafe {
                MapClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                    0,
                )
            });
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsRadarActive != 0) {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive {
                (unsafe {
                    MapClass::Override_Mouse_Shape_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                        (MouseType_MOUSE_NORMAL as i32),
                    )
                });
            }
            return ((false) as i32);
        }
        if ((unsafe {
            RadarClass::Is_Player_Names(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            )
        }) != 0)
        {
            (unsafe { GadgetClass::Action((self as *mut RadarClass_RTacticalClass), 0_u32, key) });
            return ((true) as i32);
        }
        if (((flags) & (((((1) | (4)) | (16)) | (64)) as u32)) != 0) {
            x = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_6))).MouseQX;
            y = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_6))).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_21() });
            y = (unsafe { Get_Mouse_Y_22() });
        }
        if ((((x)
            < (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadX)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadOffX)))
            || ((x)
                >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadX)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadIWidth))))
            || ((y)
                < (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadY)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadOffY))))
            || ((y)
                >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadY)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadIHeight)))
        {
            (unsafe {
                MapClass::Override_Mouse_Shape_3(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                    (MouseType_MOUSE_NORMAL as i32),
                )
            });
            return ((false) as i32);
        }
        let result: i32 = (unsafe {
            RadarClass::Click_In_Radar(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                &mut x,
                &mut y,
                false,
            )
        });
        if ((result) == (1)) {
            cell = (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).Click_Cell_Calc(x, y)
            });
            if ((cell) != (-1_i32))
                && (unsafe {
                    DisplayClass::In_Radar(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                        cell,
                    )
                })
            {
                shadow = ((!((*(unsafe {
                    DisplayClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                        cell,
                    )
                }))
                .IsMapped))
                    && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_13))));
                cellx = 12;
                celly = 12;
                if !(shadow) {
                    object = (unsafe {
                        DisplayClass::Cell_Object(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                            cell,
                            &mut cellx,
                            &mut celly,
                        )
                    });
                }
                if ((unsafe {
                    SelectedListClass::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_10)),
                    )
                }) != 0)
                {
                    if !(object).is_null() {
                        action = (unsafe {
                            ObjectClass::What_Action_5(
                                &raw mut (*(unsafe {
                                    SelectedListClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_10,
                                        )),
                                        0,
                                    )
                                })),
                                object,
                            )
                        });
                    } else {
                        action = (unsafe {
                            ObjectClass::What_Action_6(
                                &raw mut (*(unsafe {
                                    SelectedListClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_10,
                                        )),
                                        0,
                                    )
                                })),
                                cell,
                            )
                        });
                    }
                    'switch: {
                        match { (action as i32) } {
                            __v if __v == (ActionType_ACTION_MOVE as i32)
                                || __v == (ActionType_ACTION_NOMOVE as i32)
                                || __v == (ActionType_ACTION_ATTACK as i32)
                                || __v == (ActionType_ACTION_ENTER as i32)
                                || __v == (ActionType_ACTION_CAPTURE as i32)
                                || __v == (ActionType_ACTION_SABOTAGE as i32) =>
                            {
                                break 'switch;
                            }
                            _ => {
                                action = ActionType_ACTION_NONE;
                                object = std::ptr::null_mut();
                                break 'switch;
                            }
                        }
                    };
                    if ((action as i32) == (ActionType_ACTION_NONE as i32)) {
                        if (!(object).is_null())
                            && (unsafe { ObjectClass::Is_Selected_By_Player(&raw mut (*object)) })
                        {
                            object = std::ptr::null_mut();
                        } else {
                            action = ActionType_ACTION_NOMOVE;
                        }
                    }
                    if (((flags) & (16_u32)) != 0) {
                        (unsafe {
                            MapClass::Mouse_Right_Press(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                            )
                        });
                    }
                    if (((flags) & (8_u32)) != 0) {
                        (unsafe {
                            MapClass::Mouse_Left_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                                -1_i32,
                                shadow,
                                object,
                                (action as i32),
                                true,
                            )
                        });
                    }
                    if (((flags) & (1_u32)) != 0) {
                        (unsafe {
                            MapClass::Mouse_Left_Release(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                                cell,
                                cellx,
                                celly,
                                object,
                                (action as i32),
                                true,
                            )
                        });
                    }
                } else {
                    (unsafe {
                        let _zoomed: bool =
                            !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsZoomed
                                != 0);
                        MapClass::Set_Default_Mouse(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                            (MouseType_MOUSE_RADAR_CURSOR as i32),
                            _zoomed,
                        )
                    });
                    if (((flags) & (1_u32)) != 0) {
                        cell = (unsafe {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                .Click_Cell_Calc(x, y)
                        });
                        if ((cell) != (-1_i32)) {
                            let cellx: i32 = (unsafe { Cell_X_23(cell) });
                            let celly: i32 = (unsafe { Cell_Y_24(cell) });
                            cellx -= ((unsafe {
                                Lepton_To_Cell_25(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                        .TacLeptonWidth,
                                )
                            }) / (2));
                            cellx = (if ((cellx)
                                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                    .MapCellX))
                            {
                                (cellx)
                            } else {
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).MapCellX)
                            });
                            celly -= ((unsafe {
                                Lepton_To_Cell_25(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                        .TacLeptonHeight,
                                )
                            }) / (2));
                            celly = (if ((celly)
                                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                    .MapCellY))
                            {
                                (celly)
                            } else {
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).MapCellY)
                            });
                            cell = (unsafe { XY_Cell_26(cellx, celly) });
                            shadow = ((!((*(unsafe {
                                DisplayClass::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_20,
                                    )),
                                    cell,
                                )
                            }))
                            .IsMapped))
                                && (!(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Debug_Unshroud_13,
                                ))));
                            (unsafe {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                    .Set_Tactical_Position((unsafe { Cell_Coord_27(cell) }))
                            });
                            cell = (unsafe {
                                Coord_Cell_28(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                        .DesiredTacticalCoord,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsToRedraw =
                                (true as u32);
                            (unsafe {
                                DisplayClass::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_20,
                                    )),
                                    true,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                .SpecialRadarFrame = 4;
                        }
                    }
                    if (((flags) & (16_u32)) != 0) {
                        (unsafe {
                            RadarClass::Zoom_Mode(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                                cell,
                            )
                        });
                    }
                }
            }
        }
        if ((result) == (-1_i32)) {
            (unsafe {
                MapClass::Override_Mouse_Shape_4(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                    (MouseType_MOUSE_NORMAL as i32),
                    true,
                )
            });
        }
        (unsafe { GadgetClass::Action((self as *mut RadarClass_RTacticalClass), 0_u32, key) });
        return ((true) as i32);
    }
}
impl RadarClass {
    unsafe fn Refresh_Cells(&mut self, cell: i32, list: *const i16) {
        if (((*list) as i32) == (32766)) {
            self.IsToRedraw = (true as u32);
            (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
        }
        (unsafe { DisplayClass::Refresh_Cells((self as *mut RadarClass), cell, list) });
    }
}
impl RadarClass {
    pub unsafe fn Set_Radar_Position(this: *mut Self, mut cell: i32) {
        let mut oldx: i32 = 0_i32;
        let mut oldy: i32 = 0_i32;
        let mut newx: i32 = 0_i32;
        let mut newy: i32 = 0_i32;
        let mut newcell: i32 = 0_i32;
        if (((*this).ZoomFactor) != (1)) {
            oldx = ((unsafe { Cell_X_23(cell) }) - ((*this).MapCellX));
            oldy = ((unsafe { Cell_Y_24(cell) }) - ((*this).MapCellY));
        } else {
            oldx = 0;
            oldy = 0;
        }
        (unsafe {
            let _w: i32 = ((*this).RadarCellWidth as i32);
            let _h: i32 = ((*this).RadarCellHeight as i32);
            let _maxw: i32 = (*this).MapCellWidth;
            let _maxh: i32 = (*this).MapCellHeight;
            Confine_Rect_41(
                (&mut oldx as *mut i32),
                (&mut oldy as *mut i32),
                _w,
                _h,
                _maxw,
                _maxh,
            )
        });
        newx = ((oldx) + ((*this).MapCellX));
        newy = ((oldy) + ((*this).MapCellY));
        newcell = (unsafe { XY_Cell_26(newx, newy) });
        if (((*this).RadarCell) != (newcell as u32)) {
            let mut forced: i32 = 0;
            let mut xmod: i32 = newx;
            let mut ymod: i32 = newy;
            let mut radx: i32 = ((unsafe { Cell_X_23(((*this).RadarCell as i32)) }) - (xmod));
            let mut rady: i32 = ((unsafe { Cell_Y_24(((*this).RadarCell as i32)) }) - (ymod));
            (*this).RadarX = (newx as u32);
            (*this).RadarY = (newy as u32);
            (*this).RadarCell = (newcell as u32);
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsRadarActive != 0)
            {
                let mut radw: i32 = ((((*this).RadarCellWidth)
                    .wrapping_sub(((if ((radx) < (0)) { -(radx) } else { (radx) }) as u32)))
                    as i32);
                let mut radh: i32 = ((((*this).RadarCellHeight)
                    .wrapping_sub(((if ((rady) < (0)) { -(rady) } else { (rady) }) as u32)))
                    as i32);
                if ((radw) < (1)) {
                    forced = (true as i32);
                }
                if ((radh) < (1)) {
                    forced = (true as i32);
                }
                if (!(forced != 0))
                    && (((radw as u32) != ((*this).RadarWidth))
                        || ((radh as u32) != ((*this).RadarHeight)))
                {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlappedVideoBlits_14))
                        != 0)
                        || (!((unsafe {
                            GraphicBufferClass::Get_IsDirectDraw(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_1,
                                )),
                            )
                        }) != 0))
                    {
                        (unsafe {
                            let _dest: *mut GraphicViewPortClass =
                                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1));
                            let _sx: i32 = (((((((if ((radx) < (0)) { -radx } else { 0 })
                                * ((*this).ZoomFactor))
                                + ((*this).RadX))
                                + ((*this).RadOffX))
                                as u32)
                                .wrapping_add((*this).BaseX))
                                as i32);
                            let _sy: i32 = (((((((if ((rady) < (0)) { -rady } else { 0 })
                                * ((*this).ZoomFactor))
                                + ((*this).RadY))
                                + ((*this).RadOffY))
                                as u32)
                                .wrapping_add((*this).BaseY))
                                as i32);
                            let _dx: i32 = (((((((if ((radx) < (0)) { 0 } else { radx })
                                * ((*this).ZoomFactor))
                                + ((*this).RadX))
                                + ((*this).RadOffX))
                                as u32)
                                .wrapping_add((*this).BaseX))
                                as i32);
                            let _dy: i32 = (((((((if ((rady) < (0)) { 0 } else { rady })
                                * ((*this).ZoomFactor))
                                + ((*this).RadY))
                                + ((*this).RadOffY))
                                as u32)
                                .wrapping_add((*this).BaseY))
                                as i32);
                            let _w: i32 = ((radw) * ((*this).ZoomFactor));
                            let _h: i32 = ((radh) * ((*this).ZoomFactor));
                            GraphicViewPortClass::Blit_15(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_1,
                                )),
                                _dest,
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                _w,
                                _h,
                            )
                        });
                    } else {
                        object_unsafe!(temp_surface, GraphicBufferClass);
                        (unsafe {
                            let _w: i32 = (((((*this).RadarWidth).wrapping_add(16_u32))
                                & (4294967280_u32))
                                as i32);
                            let _h: i32 = (((((*this).RadarHeight).wrapping_add(16_u32))
                                & (4294967280_u32))
                                as i32);
                            GraphicViewPortClass::Init(
                                &raw mut temp_surface,
                                _w,
                                _h,
                                std::ptr::null_mut(),
                                0,
                                (GBC_Enum_GBC_VIDEOMEM as GBC_Enum),
                            )
                        });
                        (unsafe {
                            let _sx: i32 = (((((((if ((radx) < (0)) { -radx } else { 0 })
                                * ((*this).ZoomFactor))
                                + ((*this).RadX))
                                + ((*this).RadOffX))
                                as u32)
                                .wrapping_add((*this).BaseX))
                                as i32);
                            let _sy: i32 = (((((((if ((rady) < (0)) { -rady } else { 0 })
                                * ((*this).ZoomFactor))
                                + ((*this).RadY))
                                + ((*this).RadOffY))
                                as u32)
                                .wrapping_add((*this).BaseY))
                                as i32);
                            let _w: i32 = ((*this).RadarWidth as i32);
                            let _h: i32 = ((*this).RadarHeight as i32);
                            GraphicViewPortClass::Blit_15(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_1,
                                )),
                                &mut temp_surface,
                                _sx,
                                _sy,
                                0,
                                0,
                                _w,
                                _h,
                            )
                        });
                        (unsafe {
                            let _dx: i32 = (((((((if ((radx) < (0)) { 0 } else { radx })
                                * ((*this).ZoomFactor))
                                + ((*this).RadX))
                                + ((*this).RadOffX))
                                as u32)
                                .wrapping_add((*this).BaseX))
                                as i32);
                            let _dy: i32 = (((((((if ((rady) < (0)) { 0 } else { rady })
                                * ((*this).ZoomFactor))
                                + ((*this).RadY))
                                + ((*this).RadOffY))
                                as u32)
                                .wrapping_add((*this).BaseY))
                                as i32);
                            let _w: i32 = ((radw) * ((*this).ZoomFactor));
                            let _h: i32 = ((radh) * ((*this).ZoomFactor));
                            GraphicViewPortClass::Blit_15(
                                &raw mut temp_surface,
                                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)),
                                0,
                                0,
                                _dx,
                                _dy,
                                _w,
                                _h,
                            )
                        });
                    }
                    if ((radx) != (0)) {
                        let mut min: i32 = 0_i32;
                        let mut max: i32 = 0_i32;
                        if ((radx) < (0)) {
                            min = radw;
                            max = ((radw) + (if ((radx) < (0)) { -(radx) } else { (radx) }));
                        } else {
                            min = 0;
                            max = radx;
                        }
                        {
                            let mut x: i32 = min;
                            'loop_: while ((x) < (max)) {
                                'for_body: {
                                    {
                                        let mut y: i32 = 0;
                                        'loop_: while ((y) < ((*this).RadarCellHeight as i32)) {
                                            'for_body: {
                                                (unsafe {
                                                    RadarClass::Radar_Pixel(
                                                        this,
                                                        (unsafe {
                                                            XY_Cell_26(
                                                                ((newx) + (x)),
                                                                ((newy) + (y)),
                                                            )
                                                        }),
                                                    )
                                                });
                                            }
                                            y.postfix_inc();
                                        }
                                    }
                                }
                                x.postfix_inc();
                            }
                        }
                    }
                    if ((newy) != (0)) {
                        let mut min: i32 = 0_i32;
                        let mut max: i32 = 0_i32;
                        if ((rady) < (0)) {
                            min = radh;
                            max = ((radh) + (if ((rady) < (0)) { -(rady) } else { (rady) }));
                        } else {
                            min = 0;
                            max = rady;
                        }
                        {
                            let mut y: i32 = min;
                            'loop_: while ((y) < (max)) {
                                'for_body: {
                                    {
                                        let mut x: i32 = 0;
                                        'loop_: while ((x) < ((*this).RadarCellWidth as i32)) {
                                            'for_body: {
                                                (unsafe {
                                                    RadarClass::Radar_Pixel(
                                                        this,
                                                        (unsafe {
                                                            XY_Cell_26(
                                                                ((newx) + (x)),
                                                                ((newy) + (y)),
                                                            )
                                                        }),
                                                    )
                                                });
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
            }
            (*this).RadarCursorRedraw = (*this).IsRadarActive;
            (*this).IsToRedraw = (*this).IsRadarActive;
            (unsafe { DisplayClass::Flag_To_Redraw(this, false) });
            if (((*this).ZoomFactor) > (4)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FullRedraw_29)) = (forced != 0);
            }
        } else {
            (*this).RadarCursorRedraw = (*this).IsRadarActive;
            (*this).IsToRedraw = (*this).IsRadarActive;
            (unsafe { DisplayClass::Flag_To_Redraw(this, false) });
        }
    }
}
impl RadarClass {
    pub unsafe fn Radar_Position(this: *mut Self) -> i32 {
        return (((*this).RadarCell) as i32);
    }
}
impl RadarClass {
    unsafe fn Set_Map_Dimensions(&mut self, x: i32, y: i32, w: i32, h: i32) {
        (unsafe {
            RadarClass::Set_Radar_Position((self as *mut RadarClass), (unsafe { XY_Cell_26(x, y) }))
        });
        (unsafe { DisplayClass::Set_Map_Dimensions((self as *mut RadarClass), x, y, w, h) });
    }
}
impl RadarClass {
    unsafe fn Set_Tactical_Position(&mut self, coord: u32) {
        (unsafe { DisplayClass::Set_Tactical_Position((self as *mut RadarClass), coord) });
        (unsafe {
            let _cell: i32 = (unsafe { Coord_Cell_28(self.TacticalCoord) });
            RadarClass::Set_Radar_Position((self as *mut RadarClass), _cell)
        });
    }
}
impl RadarClass {
    pub unsafe fn Cell_On_Radar(this: *mut Self, mut cell: i32) -> bool {
        if ((cell as u32) > (((128) * (128)) as u32)) {
            return (false);
        }
        if !((*this).IsZoomed != 0) {
            return (true);
        }
        return (!(((((unsafe { Cell_X_23(cell) }) as u32).wrapping_sub((*this).RadarX))
            > ((*this).RadarCellWidth))
            || ((((unsafe { Cell_Y_24(cell) }) as u32).wrapping_sub((*this).RadarY))
                > ((*this).RadarCellHeight))));
    }
}
impl RadarClass {
    pub unsafe fn Player_Names(this: *mut Self, mut on: bool) {
        (*this).IsPlayerNames = (on as u32);
        (*this).IsToRedraw = (true as u32);
        if on {
            (unsafe { DisplayClass::Flag_To_Redraw(this, true) });
        } else {
            (unsafe { DisplayClass::Flag_To_Redraw(this, true) });
        }
    }
}
impl RadarClass {
    pub unsafe fn Spy_Next_House(this: *mut Self) -> bool {
        let mut tospy: bool = false;
        let mut spiedby: i32 = ((1)
            << ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7))).Class).House));
        (*this).IsPlayerNames = (false as u32);
        (*this).IsToRedraw = (true as u32);
        let mut maxhouse: i32 = 0_i32;
        let mut firsthouse: i32 = 0_i32;
        let mut house: i32 = 0_i32;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8)).Type as i32)
            == (GameType_GAME_NORMAL as i32))
        {
            firsthouse = 0;
            maxhouse = 8;
        } else {
            firsthouse = 12;
            maxhouse = 20;
        }
        if ((*this).IsHouseSpy != 0) {
            house = ((((*this).SpyingOn) + (1)) as i32);
        } else {
            house = firsthouse;
        }
        if ((house) < (firsthouse)) {
            house = firsthouse;
        }
        'loop_: while ((house) < (maxhouse)) && (!(tospy)) {
            let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
            if ((!(hptr).is_null()) && ((*hptr).IsActive))
                && ((hptr) != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7)))
            {
                if ((((*hptr).RadarSpied) & (spiedby)) != 0) {
                    tospy = true;
                    (*this).SpyingOn = house;
                    break;
                }
            }
            house.postfix_inc();
        }
        (*this).IsHouseSpy = (tospy as u32);
        (unsafe { DisplayClass::Flag_To_Redraw(this, true) });
        return (tospy);
    }
}
impl RadarClass {
    pub unsafe fn Draw_House_Info(this: *mut Self) -> bool {
        let mut y: i32 = 0_i32;
        let mut txt: [libc::c_char; 40] = [(0 as libc::c_char); 40];
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive) {
            return false;
        }
        (unsafe {
            let _x: i32 = (*this).RadX;
            let _y: i32 = (((*this).RadY) + ((1) * (2)));
            CC_Draw_Shape_40(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarFrame_18)),
                1,
                _x,
                _y,
                0,
                0,
            )
        });
        y = ((((*this).RadY) + ((*this).RadOffY)) + ((2) * (2)));
        (unsafe {
            GadgetClass::Draw_Me(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).Repair,
                (true as i32),
            )
        });
        (unsafe {
            GadgetClass::Draw_Me(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).Upgrade,
                (true as i32),
            )
        });
        (unsafe {
            GadgetClass::Draw_Me(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).Zoom,
                (true as i32),
            )
        });
        (unsafe {
            Fancy_Text_Print_42(
                417,
                ((((*this).RadX) + ((*this).RadOffX)) + ((6) * (2))),
                y,
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_12))[(6) as usize]
                    as *mut RemapControlType),
                (ColorType_TBLACK as i32),
                ((6) | (16)),
            )
        });
        y += ((7) * (2));
        let mut ptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer((*this).SpyingOn) });
        if (!(ptr).is_null())
            && ((((*ptr).RadarSpied)
                & ((1)
                    << ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7)))
                        .Class)
                        .House)))
                != 0)
        {
            let mut c_idx: i32 = 0_i32;
            let mut color: *mut RemapControlType = std::ptr::null_mut();
            let mut style: i32 = 0_i32;
            c_idx = (*ptr).RemapColor;
            color = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_12))
                [(c_idx) as usize] as *mut RemapControlType);
            style = (((6) | (16384)) | (16));
            txt[(0) as usize] = (0 as libc::c_char);
            (unsafe {
                sprintf_43(
                    txt.as_mut_ptr(),
                    c"%s".as_ptr(),
                    Box::new([((*ptr).IniName.as_mut_ptr()).into()]),
                )
            });
            if (libc::strlen((txt.as_mut_ptr()).cast_const()) != 0) {
                if ((libc::strlen((txt.as_mut_ptr()).cast_const())) > (9_usize)) {
                    txt[(9) as usize] = ('.' as libc::c_char);
                    txt[(10) as usize] = ('\0' as libc::c_char);
                }
                (unsafe {
                    Fancy_Text_Print_44(
                        (txt.as_mut_ptr()).cast_const(),
                        ((((*this).RadX) + ((*this).RadOffX)) + ((6) * (2))),
                        y,
                        color,
                        (ColorType_BLACK as i32),
                        style,
                    )
                });
            } else {
                (unsafe { strcpy_45(txt.as_mut_ptr(), c"________".as_ptr()) });
            }
            y += (((6) * (2)) + (1));
            (unsafe {
                Fancy_Text_Print_42(
                    418,
                    ((((*this).RadX) + ((*this).RadOffX)) + ((6) * (2))),
                    y,
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_12))
                        [(6) as usize] as *mut RemapControlType),
                    (ColorType_TBLACK as i32),
                    ((6) | (16)),
                )
            });
            y += (((6) * (2)) + (1));
            (unsafe { itoa_46((*ptr).CurBuildings, txt.as_mut_ptr(), 10) });
            (unsafe {
                Fancy_Text_Print_44(
                    (txt.as_mut_ptr()).cast_const(),
                    ((((*this).RadX) + ((*this).RadOffX)) + ((6) * (2))),
                    y,
                    color,
                    (ColorType_BLACK as i32),
                    style,
                )
            });
            y += (((6) * (2)) + (1));
            (unsafe {
                Fancy_Text_Print_42(
                    419,
                    ((((*this).RadX) + ((*this).RadOffX)) + ((6) * (2))),
                    y,
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_12))
                        [(6) as usize] as *mut RemapControlType),
                    (ColorType_TBLACK as i32),
                    ((6) | (16)),
                )
            });
            y += (((6) * (2)) + (1));
            (unsafe { itoa_46((*ptr).CurUnits, txt.as_mut_ptr(), 10) });
            (unsafe {
                Fancy_Text_Print_44(
                    (txt.as_mut_ptr()).cast_const(),
                    ((((*this).RadX) + ((*this).RadOffX)) + ((6) * (2))),
                    y,
                    color,
                    (ColorType_BLACK as i32),
                    style,
                )
            });
            y += (((6) * (2)) + (1));
            (unsafe {
                Fancy_Text_Print_42(
                    420,
                    ((((*this).RadX) + ((*this).RadOffX)) + ((6) * (2))),
                    y,
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_12))
                        [(6) as usize] as *mut RemapControlType),
                    (ColorType_TBLACK as i32),
                    ((6) | (16)),
                )
            });
            y += (((6) * (2)) + (1));
            (unsafe { itoa_46((*ptr).CurInfantry, txt.as_mut_ptr(), 10) });
            (unsafe {
                Fancy_Text_Print_44(
                    (txt.as_mut_ptr()).cast_const(),
                    ((((*this).RadX) + ((*this).RadOffX)) + ((6) * (2))),
                    y,
                    color,
                    (ColorType_BLACK as i32),
                    style,
                )
            });
            return (true);
        } else {
            return (false);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl RadarClass {
    pub unsafe fn Draw_Names(this: *mut Self) {
        let mut c_idx: i32 = 0_i32;
        let mut house: i32 = 0_i32;
        let mut ptr: *mut HouseClass = std::ptr::null_mut();
        let mut y: i32 = 0_i32;
        let mut txt: [libc::c_char; 40] = [(0 as libc::c_char); 40];
        let mut h: i32 = 0_i32;
        let mut kills: i32 = 0_i32;
        let mut color: *mut RemapControlType = std::ptr::null_mut();
        let mut style: i32 = 0_i32;
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive) {
            return;
        }
        (unsafe {
            let _x: i32 = (*this).RadX;
            let _y: i32 = (((*this).RadY) + ((1) * (2)));
            CC_Draw_Shape_40(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarFrame_18)),
                1,
                _x,
                _y,
                0,
                0,
            )
        });
        y = ((((*this).RadY) + ((*this).RadOffY)) + ((2) * (2)));
        (unsafe {
            Fancy_Text_Print_42(
                260,
                (((*this).RadX) + ((*this).RadOffX)),
                y,
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_12))[(6) as usize]
                    as *mut RemapControlType),
                (ColorType_TBLACK as i32),
                ((6) | (16)),
            )
        });
        (unsafe {
            Fancy_Text_Print_42(
                298,
                (((((*this).RadX) + ((*this).RadOffX)) + ((*this).RadIWidth)) - (2)),
                y,
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_12))[(6) as usize]
                    as *mut RemapControlType),
                (ColorType_TBLACK as i32),
                (((512) | (6)) | (16)),
            )
        });
        y += (((6) * (2)) + (1));
        (unsafe {
            let _x1: i32 = (((*this).RadX) + ((*this).RadOffX));
            let _y1: i32 = y;
            let _x2: i32 = (((((*this).RadX) + ((*this).RadOffX)) + ((*this).RadIWidth)) - (1));
            let _y2: i32 = y;
            GraphicViewPortClass::Draw_Line(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                _x1,
                _y1,
                _x2,
                _y2,
                (ColorType_LTGREY as i32),
            )
        });
        y += ((2) * (2));
        house = 12;
        'loop_: while ((house)
            < ((12) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8)).MaxPlayers)))
        {
            'for_body: {
                ptr = (unsafe { HouseClass::As_Pointer(house) });
                if !(!(ptr).is_null()) {
                    break 'for_body;
                }
                c_idx = (*ptr).RemapColor;
                if (*ptr).IsDefeated {
                    color =
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_15))
                            as *mut RemapControlType);
                    style = ((6) | (16));
                } else {
                    color = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_12))
                        [(c_idx) as usize] as *mut RemapControlType);
                    style = (((6) | (16384)) | (16));
                }
                txt[(0) as usize] = (0 as libc::c_char);
                (unsafe {
                    sprintf_43(
                        txt.as_mut_ptr(),
                        c"%s".as_ptr(),
                        Box::new([(if (*ptr).IsHuman {
                            ((*ptr).IniName.as_mut_ptr()).cast_const()
                        } else {
                            (unsafe { Text_String_47(294) })
                        })
                        .into()]),
                    )
                });
                if ((libc::strlen((txt.as_mut_ptr()).cast_const())) == (0_usize)) {
                    (unsafe { strcpy_45(txt.as_mut_ptr(), c"________".as_ptr()) });
                }
                if ((libc::strlen((txt.as_mut_ptr()).cast_const())) > (9_usize)) {
                    txt[(9) as usize] = ('.' as libc::c_char);
                    txt[(10) as usize] = ('\0' as libc::c_char);
                }
                (unsafe {
                    Fancy_Text_Print_44(
                        (txt.as_mut_ptr()).cast_const(),
                        (((*this).RadX) + ((*this).RadOffX)),
                        y,
                        color,
                        (ColorType_TBLACK as i32),
                        style,
                    )
                });
                kills = 0;
                h = 0;
                'loop_: while ((h) < (20)) {
                    'for_body: {
                        kills += (*ptr).UnitsKilled[(h) as usize];
                        kills += (*ptr).BuildingsKilled[(h) as usize];
                    }
                    h.postfix_inc();
                }
                (unsafe {
                    sprintf_43(
                        txt.as_mut_ptr(),
                        c"%2d".as_ptr(),
                        Box::new([(kills).into()]),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_44(
                        (txt.as_mut_ptr()).cast_const(),
                        (((((*this).RadX) + ((*this).RadOffX)) + ((*this).RadIWidth)) - (2)),
                        y,
                        color,
                        (ColorType_TBLACK as i32),
                        ((style) | (512)),
                    )
                });
                y += (((6) * (2)) + (1));
            }
            house.postfix_inc();
        }
        (unsafe {
            GadgetClass::Draw_Me(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).Repair,
                (true as i32),
            )
        });
        (unsafe {
            GadgetClass::Draw_Me(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).Upgrade,
                (true as i32),
            )
        });
        (unsafe {
            GadgetClass::Draw_Me(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).Zoom,
                (true as i32),
            )
        });
    }
}
impl RadarClass {
    pub unsafe fn Activate_Pulse(this: *mut Self) {
        if ((*this).IsRadarActive != 0)
            || ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7))).IsGPSActive)
        {
            (*this).IsPulseActive = (true as u32);
            (*this).RadarPulseFrame = 0;
        }
    }
}
impl RadarClass {
    pub unsafe fn Is_Radar_Active(this: *mut Self) -> bool {
        return (((*this).IsRadarActive != 0)
            || ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7))).IsGPSActive));
    }
}
impl RadarClass {
    pub unsafe fn Is_Radar_Activating(this: *mut Self) -> bool {
        return ((*this).IsRadarActivating != 0);
    }
}
impl RadarClass {
    pub unsafe fn Is_Radar_Existing(this: *mut Self) -> bool {
        return (((*this).DoesRadarExist != 0)
            || ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7))).IsGPSActive));
    }
}
impl RadarClass {
    pub unsafe fn Get_Jammed_42(this: *const Self, mut house: i32) -> bool {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    HouseListClass::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_9)),
                    )
                }))
            {
                'for_body: {
                    let mut player: *mut HouseClass = (unsafe {
                        HouseListClass::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_9)),
                            i,
                        )
                    });
                    if (!(player).is_null()) && (((*(*player).Class).House) == (house)) {
                        return (unsafe { RadarClass::Get_Jammed_43(this, player) });
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
}
impl RadarClass {
    pub unsafe fn Get_Jammed_43(this: *const Self, mut player: *mut HouseClass) -> bool {
        assert!(!(player).is_null());
        if (*player).IsGPSActive {
            return (false);
        }
        let mut shift: i32 = ((*(*player).Class).House as i32);
        return if ((((*this).IsRadarJammedByPlayerMask) & (((1) << (shift)) as u32)) != 0) {
            true
        } else {
            false
        };
    }
}
impl RadarClass {
    pub unsafe fn Set_Jammed_44(this: *mut Self, mut house: i32, mut jam: bool) {
        let mut shift: i32 = (house as i32);
        if jam {
            (*this).IsRadarJammedByPlayerMask |= (((1) << (shift)) as u32);
        } else {
            (*this).IsRadarJammedByPlayerMask &= (!((1) << (shift)) as u32);
        }
    }
}
impl RadarClass {
    pub unsafe fn Set_Jammed_45(this: *mut Self, mut player: *mut HouseClass, mut jam: bool) {
        if (!(player).is_null()) && (!((*player).Class).is_null()) {
            (unsafe { RadarClass::Set_Jammed_44(this, (*(*player).Class).House, jam) });
        }
    }
}
impl RadarClass {
    unsafe fn Flag_Cell(&mut self, cell: i32) {
        (unsafe { DisplayClass::Flag_Cell((self as *mut RadarClass), cell) });
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl GraphicViewPortClass {
    pub unsafe fn construct_2(this: *mut Self, mut w: i32, mut h: i32) {
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Pixels).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_ID).write(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_NextBufferId_48)).postfix_inc(),
        );
        (&raw mut (*this).XPos).write(0);
        (&raw mut (*this).YPos).write(0);
        (&raw mut (*this).BackWidth).write(0);
        (unsafe { CNC_Ensure_49(this) });
    }
    pub unsafe fn construct_1(
        this: *mut Self,
        mut buffer: *mut ::libc::c_void,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Pixels).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_ID).write(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_NextBufferId_48)).postfix_inc(),
        );
        (&raw mut (*this).XPos).write(x);
        (&raw mut (*this).YPos).write(y);
        (&raw mut (*this).BackWidth).write(0);
        let mut base: *mut GraphicBufferClass = (buffer as *mut GraphicBufferClass);
        if !(base).is_null() {
            (unsafe { CNC_Ensure_49(base) });
            (*this).Pixels = (*base).Pixels;
            (*this).BackWidth = (*base).Width;
        } else {
            (unsafe { CNC_Ensure_49(this) });
        }
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(640);
        (&raw mut (*this).Height).write(400);
        (&raw mut (*this).Pixels).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_ID).write(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_NextBufferId_48)).postfix_inc(),
        );
        (&raw mut (*this).XPos).write(0);
        (&raw mut (*this).YPos).write(0);
        (&raw mut (*this).BackWidth).write(0);
        (unsafe { CNC_Ensure_49(this) });
    }
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32) {
        (*this).Width = w;
        (*this).Height = h;
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut ::libc::c_void,
    ) {
        (*this).Width = w;
        (*this).Height = h;
    }
    pub unsafe fn construct_3(this: *mut Self, mut w: i32, mut h: i32, mut flags: GBC_Enum) {
        (*this).Width = w;
        (*this).Height = h;
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).RTTIKind).write((RTTIType_RTTI_NONE as i32));
        (&raw mut (*this).SelectedByPlayer).write(false);
        (&raw mut (*this).ActionResult).write(ActionType_ACTION_NONE);
        (&raw mut (*this).CNC_ID).write(0);
    }
}
impl DefaultConstructibleUnsafe for TerrainClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SortY).write(0);
        (&raw mut (*this).IconId).write(-1_i32);
    }
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).VisibleOnRadar).write(false);
    }
}
impl InfantryClass {
    pub unsafe fn operator_eq(this: *mut Self, mut type_: InfantryType) -> bool {
        return (((*this).Type as i32) == (type_ as i32));
    }
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(InfantryType_INFANTRY_NONE);
        (&raw mut (*this).House).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsMapped).write(false);
        (&raw mut (*this).IsPlot).write(false);
        (&raw mut (*this).IsRadarCursor).write(false);
        (&raw mut (*this).Jammed).write(0);
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).OverlayData).write(0);
        (&raw mut (*this).TType).write((TemplateType_TEMPLATE_NONE as i32));
        (&raw mut (*this).TIcon).write(0);
        (&raw mut (*this).ClearIconVal).write(0);
        (&raw mut (*this).ColorTrue).write(0);
        (&raw mut (*this).ColorFalse).write(0);
        (&raw mut (*this).Occupier).write(std::ptr::null_mut());
        (&raw mut (*this).Overlapper).write([std::ptr::null_mut(); 10]);
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                (*this).Overlapper[(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
}
impl DisplayClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).MapCellX).write(0_i32);
        (&raw mut (*this).MapCellY).write(0_i32);
        (&raw mut (*this).MapCellWidth).write(0_i32);
        (&raw mut (*this).MapCellHeight).write(0_i32);
        (&raw mut (*this).TacticalCoord).write(0_u32);
        (&raw mut (*this).DesiredTacticalCoord).write(0_u32);
        (&raw mut (*this).TacLeptonWidth).write(0_i32);
        (&raw mut (*this).TacLeptonHeight).write(0_i32);
        (&raw mut (*this).TacPixelX).write(0_i32);
        (&raw mut (*this).TacPixelY).write(0_i32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsToUpdate).write(0_u32);
        (&raw mut (*this).Cells).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for DisplayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(0);
        (&raw mut (*this).MapCellHeight).write(0);
        (&raw mut (*this).TacticalCoord).write(0_u32);
        (&raw mut (*this).DesiredTacticalCoord).write(0_u32);
        (&raw mut (*this).TacLeptonWidth).write(0);
        (&raw mut (*this).TacLeptonHeight).write(0);
        (&raw mut (*this).TacPixelX).write(0);
        (&raw mut (*this).TacPixelY).write(0);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsToUpdate).write(0_u32);
        (&raw mut (*this).Cells).write(std::ptr::null_mut());
    }
}
impl GadgetClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: bool,
    ) {
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Flags).write(flags);
        (&raw mut (*this).CNC_ID).write(0);
    }
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).CNC_ID).write(0);
    }
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write((-1_i32));
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).ActLike).write((-1_i32));
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).IsDefeated).write(false);
        (&raw mut (*this).IsGPSActive).write(false);
        (&raw mut (*this).RadarSpied).write(0);
        (&raw mut (*this).RemapColor).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).CurBuildings).write(0);
        (&raw mut (*this).CurUnits).write(0);
        (&raw mut (*this).CurInfantry).write(0);
        (&raw mut (*this).UnitsKilled).write([0_i32; 20]);
        (&raw mut (*this).BuildingsKilled).write([0_i32; 20]);
        (&raw mut (*this).AllyMask).write(0);
        let mut i: i32 = 0_i32;
        (*this).IniName[(0) as usize] = (0 as libc::c_char);
        i = 0;
        'loop_: while ((i) < (20)) {
            'for_body: {
                (*this).UnitsKilled[(i) as usize] = 0;
                (*this).BuildingsKilled[(i) as usize] = 0;
            }
            i.postfix_inc();
        }
    }
}
impl DefaultConstructibleUnsafe for SessionPlayerList {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).Num).write(0);
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*this).Items[(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameType_GAME_NORMAL);
        (&raw mut (*this).MaxPlayers).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Players);
    }
}
impl DefaultConstructibleUnsafe for HouseListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).Num).write(0);
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*this).Items[(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
}
impl DefaultConstructibleUnsafe for SelectedListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 8]);
        (&raw mut (*this).Num).write(0);
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*this).Items[(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsRadarVisible).write(false);
        (&raw mut (*this).IsTiberium).write(false);
        (&raw mut (*this).IconId).write(-1_i32);
    }
}
impl DefaultConstructibleUnsafe for TemplateTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IconId).write(-1_i32);
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsSidebarActive).write(false);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Repair);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Upgrade);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Zoom);
        (*this).Repair.CNC_ID = 1;
        (*this).Upgrade.CNC_ID = 2;
        (*this).Zoom.CNC_ID = 3;
    }
}
pub static mut CNC_Record_50: std::cell::LazyCell<CNC_Radar_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Radar_Record>::default() });
pub static mut CNC_NextBufferId_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_MouseX_51: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_MouseY_52: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_LogicXPos_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_LogicYPos_54: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_DisplayMapResult_55: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut CNC_ScriptedCellObject_56: std::cell::LazyCell<*mut ObjectClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn CNC_Hash_57(mut text: *const libc::c_char) -> i32 {
    let mut hash: u32 = 5381_u32;
    if !(!(text).is_null()) {
        return 0;
    }
    'loop_: while ((*text) != 0) {
        hash = ((hash).wrapping_mul(33_u32)).wrapping_add((((*text) as u8) as u32));
        text.postfix_inc();
    }
    return (((hash) & (2147483647_u32)) as i32);
}
pub unsafe fn CNC_Rec_58(
    mut code: i32,
    mut a: i32,
    mut b: i32,
    mut c: i32,
    mut d: i32,
    mut e: i32,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_50)).EventsCount) < (8192)) {
        let mut ev: *mut CNC_Radar_Event =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_50)).Events
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_50)).EventsCount)
                    as usize] as *mut CNC_Radar_Event);
        (*ev).Code = code;
        (*ev).A = a;
        (*ev).B = b;
        (*ev).C = c;
        (*ev).D = d;
        (*ev).E = e;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_50))
            .EventsCount
            .postfix_inc();
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_50))
            .Overflow
            .postfix_inc();
    }
}
pub unsafe fn CNC_Ensure_49(mut page: *mut GraphicViewPortClass) {
    if !(!((*page).Pixels).is_null()) {
        if (((*page).Width) <= (0)) {
            (*page).Width = 640;
        }
        if (((*page).Height) <= (0)) {
            (*page).Height = 400;
        }
        (*page).Pixels = Box::leak(
            (0..((((*page).Width) * ((*page).Height)) as usize))
                .map(|_| 0_u8)
                .collect::<Box<[u8]>>(),
        );
        {
            let mut __tmp_0 = { ((*page).Pixels as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..((((*page).Width) * ((*page).Height)) as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}
impl GraphicViewPortClass {}
impl GraphicViewPortClass {}
impl GraphicBufferClass {}
impl GraphicBufferClass {}
impl GraphicBufferClass {}
impl DestructibleUnsafe for GraphicBufferClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe {
            let _a: i32 = (*this).CNC_ID;
            let _b: i32 = (*this).Width;
            let _c: i32 = (*this).Height;
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DeleteBuffer as i32),
                _a,
                _b,
                _c,
                0,
                0,
            )
        });
        if (((*this).BackWidth) == (0)) {
            {
                let __p = (*this).Pixels;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u8>(),
                    )))
                }
            };
        }
        (*this).Pixels = std::ptr::null_mut();
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_XPos(this: *mut Self) -> i32 {
        return (*this).XPos;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_YPos(this: *mut Self) -> i32 {
        return (*this).YPos;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return (this as *mut GraphicBufferClass);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Get_IsDirectDraw(this: *mut Self) -> i32 {
        return 0;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Pixel(this: *mut Self, mut x: i32, mut y: i32) -> i32 {
        (unsafe { CNC_Ensure_49(this) });
        if (((*this).BackWidth) > (0)) {
            let mut bx: i32 = (((*this).XPos) + (x));
            let mut by: i32 = (((*this).YPos) + (y));
            if (((bx) < (0)) || ((by) < (0))) || ((bx) >= ((*this).BackWidth)) {
                return 0;
            }
            return ((*(*this)
                .Pixels
                .offset((((by) * ((*this).BackWidth)) + (bx)) as isize))
                as i32);
        }
        if ((((x) < (0)) || ((y) < (0))) || ((x) >= ((*this).Width))) || ((y) >= ((*this).Height)) {
            return 0;
        }
        return ((*(*this)
            .Pixels
            .offset((((y) * ((*this).Width)) + (x)) as isize)) as i32);
    }
}
pub unsafe fn CNC_PutRaw_59(
    mut page: *mut GraphicViewPortClass,
    mut x: i32,
    mut y: i32,
    mut color: i32,
) {
    (unsafe { CNC_Ensure_49(page) });
    if (((*page).BackWidth) > (0)) {
        let mut bx: i32 = (((*page).XPos) + (x));
        let mut by: i32 = (((*page).YPos) + (y));
        if (((bx) < (0)) || ((by) < (0))) || ((bx) >= ((*page).BackWidth)) {
            return;
        }
        (*(*page)
            .Pixels
            .offset((((by) * ((*page).BackWidth)) + (bx)) as isize)) = (color as u8);
        return;
    }
    if ((((x) < (0)) || ((y) < (0))) || ((x) >= ((*page).Width))) || ((y) >= ((*page).Height)) {
        return;
    }
    (*(*page)
        .Pixels
        .offset((((y) * ((*page).Width)) + (x)) as isize)) = (color as u8);
}
impl GraphicViewPortClass {
    pub unsafe fn Put_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut color: i32) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_PutPixel as i32),
                (*this).CNC_ID,
                x,
                y,
                color,
                0,
            )
        });
        (unsafe { CNC_PutRaw_59(this, x, y, color) });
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
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_FillRect as i32),
                (*this).CNC_ID,
                x1,
                y1,
                x2,
                y2,
            )
        });
        (unsafe { CNC_Rec_58((CNC_Radar_EventCode_EV_PutPixel as i32), color, 0, 0, 0, 0) });
        if ((x2) < (x1)) {
            let mut t: i32 = x1;
            x1 = x2;
            x2 = t;
        }
        if ((y2) < (y1)) {
            let mut t: i32 = y1;
            y1 = y2;
            y2 = t;
        }
        y = y1;
        'loop_: while ((y) <= (y2)) {
            'for_body: {
                x = x1;
                'loop_: while ((x) <= (x2)) {
                    'for_body: {
                        (unsafe { CNC_PutRaw_59(this, x, y, color) });
                    }
                    x.postfix_inc();
                }
            }
            y.postfix_inc();
        }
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
        let mut dx: i32 = if ((x2) > (x1)) {
            ((x2) - (x1))
        } else {
            ((x1) - (x2))
        };
        let mut dy: i32 = if ((y2) > (y1)) {
            ((y2) - (y1))
        } else {
            ((y1) - (y2))
        };
        let mut sx: i32 = if ((x1) < (x2)) { 1 } else { -1_i32 };
        let mut sy: i32 = if ((y1) < (y2)) { 1 } else { -1_i32 };
        let mut err: i32 = ((dx) - (dy));
        let mut x: i32 = x1;
        let mut y: i32 = y1;
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DrawLine as i32),
                x1,
                y1,
                x2,
                y2,
                color,
            )
        });
        'loop_: while true {
            (unsafe { CNC_PutRaw_59(this, x, y, color) });
            if ((x) == (x2)) && ((y) == (y2)) {
                break;
            }
            let mut e2: i32 = ((2) * (err));
            if ((e2) > (-dy)) {
                err -= dy;
                x += sx;
            }
            if ((e2) < (dx)) {
                err += dx;
                y += sy;
            };
        }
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
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DrawRect as i32),
                x1,
                y1,
                x2,
                y2,
                color,
            )
        });
        (unsafe {
            let _y1: i32 = y1;
            let _y2: i32 = y1;
            GraphicViewPortClass::Draw_Line(this, x1, _y1, x2, _y2, color)
        });
        (unsafe {
            let _x1: i32 = x2;
            let _x2: i32 = x2;
            GraphicViewPortClass::Draw_Line(this, _x1, y1, _x2, y2, color)
        });
        (unsafe {
            let _y1: i32 = y2;
            let _y2: i32 = y2;
            GraphicViewPortClass::Draw_Line(this, x2, _y1, x1, _y2, color)
        });
        (unsafe {
            let _x1: i32 = x1;
            let _x2: i32 = x1;
            GraphicViewPortClass::Draw_Line(this, _x1, y2, _x2, y1, color)
        });
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Clear(this: *mut Self) {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        (unsafe { CNC_Ensure_49(this) });
        (unsafe {
            let _a: i32 = (*this).CNC_ID;
            let _b: i32 = (*this).Width;
            let _c: i32 = (*this).Height;
            CNC_Rec_58((CNC_Radar_EventCode_EV_Clear as i32), _a, _b, _c, 0, 0)
        });
        if (((*this).BackWidth) > (0)) {
            y = 0;
            'loop_: while ((y) < ((*this).Height)) {
                'for_body: {
                    x = 0;
                    'loop_: while ((x) < ((*this).Width)) {
                        'for_body: {
                            (unsafe { CNC_PutRaw_59(this, x, y, 0) });
                        }
                        x.postfix_inc();
                    }
                }
                y.postfix_inc();
            }
            return;
        }
        {
            let mut __tmp_1 = { ((*this).Pixels as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..((((*this).Width) * ((*this).Height)) as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Blit_15(
        this: *mut Self,
        dest: *mut GraphicViewPortClass,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut w: i32,
        mut h: i32,
    ) {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        (unsafe { CNC_Ensure_49(this) });
        (unsafe { CNC_Ensure_49((dest)) });
        (unsafe {
            let _a: i32 = (*this).CNC_ID;
            let _b: i32 = (*dest).CNC_ID;
            CNC_Rec_58((CNC_Radar_EventCode_EV_Blit as i32), _a, _b, sx, sy, dx)
        });
        (unsafe { CNC_Rec_58((CNC_Radar_EventCode_EV_BlitWhole as i32), dy, w, h, 0, 0) });
        y = 0;
        'loop_: while ((y) < (h)) {
            'for_body: {
                let mut yy: i32 = ((sy) + (y));
                let mut dy2: i32 = ((dy) + (y));
                if ((((yy) < (0)) || ((dy2) < (0))) || ((yy) >= ((*this).Height)))
                    || ((dy2) >= ((*dest).Height))
                {
                    break 'for_body;
                }
                x = 0;
                'loop_: while ((x) < (w)) {
                    'for_body: {
                        let mut xx: i32 = ((sx) + (x));
                        let mut dx2: i32 = ((dx) + (x));
                        if ((((xx) < (0)) || ((dx2) < (0))) || ((xx) >= ((*this).Width)))
                            || ((dx2) >= ((*dest).Width))
                        {
                            break 'for_body;
                        }
                        (*(*dest)
                            .Pixels
                            .offset((((dy2) * ((*dest).Width)) + (dx2)) as isize)) = (*(*this)
                            .Pixels
                            .offset((((yy) * ((*this).Width)) + (xx)) as isize));
                    }
                    x.postfix_inc();
                }
            }
            y.postfix_inc();
        }
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Blit_16(this: *mut Self, dest: *mut GraphicViewPortClass) {
        let mut w: i32 = if (((*this).Width) < ((*dest).Width)) {
            (*this).Width
        } else {
            (*dest).Width
        };
        let mut h: i32 = if (((*this).Height) < ((*dest).Height)) {
            (*this).Height
        } else {
            (*dest).Height
        };
        (unsafe { GraphicViewPortClass::Blit_15(this, dest, 0, 0, 0, 0, w, h) });
    }
}
pub unsafe fn CNC_TableClass_60(mut table: *mut libc::c_char) -> i32 {
    if !(!(table).is_null()) {
        return 0;
    }
    if ((table)
        == ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingBrighten_3))[(0) as usize]
            as *mut u8) as *mut u8 as *mut libc::c_char))
    {
        return 1;
    }
    if ((table)
        == ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingShade_4))[(0) as usize]
            as *mut u8) as *mut u8 as *mut libc::c_char))
    {
        return 2;
    }
    if ((table)
        == ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingYellow_5))[(0) as usize]
            as *mut u8) as *mut u8 as *mut libc::c_char))
    {
        return 3;
    }
    return 9;
}
pub unsafe fn CNC_ScaleImpl_61(
    mut page: *mut GraphicViewPortClass,
    dest: *mut GraphicViewPortClass,
    mut sx: i32,
    mut sy: i32,
    mut dx: i32,
    mut dy: i32,
    mut w: i32,
    mut h: i32,
    mut scalex: i32,
    mut scaley: i32,
    mut table: *mut libc::c_char,
) {
    let mut ox: i32 = 0_i32;
    let mut oy: i32 = 0_i32;
    (unsafe { CNC_Ensure_49(page) });
    (unsafe { CNC_Ensure_49((dest)) });
    (unsafe {
        CNC_Rec_58(
            (CNC_Radar_EventCode_EV_Scale as i32),
            ((((*page).Width) * (1000)) + ((*page).Height)),
            (*dest).CNC_ID,
            dx,
            dy,
            w,
        )
    });
    (unsafe {
        CNC_Rec_58(
            (CNC_Radar_EventCode_EV_BlitWhole as i32),
            h,
            scalex,
            scaley,
            (unsafe { CNC_TableClass_60(table) }),
            0,
        )
    });
    if ((scalex) <= (0)) {
        scalex = 1;
    }
    if ((scaley) <= (0)) {
        scaley = 1;
    }
    oy = 0;
    'loop_: while ((oy) < ((h) * (scaley))) {
        'for_body: {
            ox = 0;
            'loop_: while ((ox) < ((w) * (scalex))) {
                'for_body: {
                    let mut xx: i32 = ((sx) + ((ox) / (scalex)));
                    let mut yy: i32 = ((sy) + ((oy) / (scaley)));
                    let mut dx2: i32 = ((dx) + (ox));
                    let mut dy2: i32 = ((dy) + (oy));
                    let mut value: u8 = 0_u8;
                    if ((((xx) < (0)) || ((yy) < (0))) || ((xx) >= ((*page).Width)))
                        || ((yy) >= ((*page).Height))
                    {
                        break 'for_body;
                    }
                    if ((((dx2) < (0)) || ((dy2) < (0))) || ((dx2) >= ((*dest).Width)))
                        || ((dy2) >= ((*dest).Height))
                    {
                        break 'for_body;
                    }
                    value = (*(*page)
                        .Pixels
                        .offset((((yy) * ((*page).Width)) + (xx)) as isize));
                    if !(table).is_null() {
                        value = ((*table.offset((value) as isize)) as u8);
                    }
                    (*(*dest)
                        .Pixels
                        .offset((((dy2) * ((*dest).Width)) + (dx2)) as isize)) = value;
                }
                ox.postfix_inc();
            }
        }
        oy.postfix_inc();
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Scale_17(
        this: *mut Self,
        dest: *mut GraphicViewPortClass,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut w: i32,
        mut h: i32,
        mut scalex: i32,
        mut scaley: i32,
        mut flag: i32,
    ) {
        (unsafe {
            CNC_ScaleImpl_61(
                this,
                dest,
                sx,
                sy,
                dx,
                dy,
                w,
                h,
                scalex,
                scaley,
                std::ptr::null_mut(),
            )
        });
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Scale_18(
        this: *mut Self,
        dest: *mut GraphicViewPortClass,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut w: i32,
        mut h: i32,
        mut scalex: i32,
        mut scaley: i32,
        mut flag: i32,
        mut table: *mut libc::c_char,
    ) {
        (unsafe { CNC_ScaleImpl_61(this, dest, sx, sy, dx, dy, w, h, scalex, scaley, table) });
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Lock(this: *mut Self) -> i32 {
        (unsafe { CNC_Ensure_49(this) });
        return 1;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Unlock(this: *mut Self) {}
}
impl GraphicViewPortClass {
    pub unsafe fn Init(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut ::libc::c_void,
        mut size: i32,
        mut flags: GBC_Enum,
    ) -> i32 {
        if (!((*this).Pixels).is_null()) && (((*this).BackWidth) == (0)) {
            {
                let __p = (*this).Pixels;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u8>(),
                    )))
                }
            };
        }
        (*this).Width = w;
        (*this).Height = h;
        (*this).Pixels = std::ptr::null_mut();
        (unsafe { CNC_Ensure_49(this) });
        return 1;
    }
}
pub static mut SeenBuff_0: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_1: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut HidPage_1,
                ))
            });
            __static
        }
    });
pub static mut LogicPage_2: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1))
            as *mut GraphicBufferClass)
    });
pub unsafe fn Set_Logic_Page_37(page: *mut GraphicBufferClass) -> *mut GraphicViewPortClass {
    let mut prev: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2));
    (unsafe {
        let _a: i32 = (*page).CNC_ID;
        let _b: i32 = if !(prev).is_null() {
            (*prev).CNC_ID
        } else {
            -1_i32
        };
        CNC_Rec_58(
            (CNC_Radar_EventCode_EV_SetLogicPage as i32),
            _a,
            _b,
            0,
            0,
            0,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2)) = (page);
    return prev;
}
pub unsafe fn Set_Logic_Page_38(mut page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    let mut prev: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2));
    (unsafe {
        let _a: i32 = if !(page).is_null() {
            (*page).CNC_ID
        } else {
            -1_i32
        };
        let _b: i32 = if !(prev).is_null() {
            (*prev).CNC_ID
        } else {
            -1_i32
        };
        CNC_Rec_58(
            (CNC_Radar_EventCode_EV_SetLogicPage as i32),
            _a,
            _b,
            0,
            0,
            0,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2)) = page;
    return prev;
}
pub unsafe fn Draw_Box_39(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: i32,
    mut flag: bool,
) {
    (unsafe {
        CNC_Rec_58(
            (CNC_Radar_EventCode_EV_DrawRect as i32),
            x,
            y,
            w,
            h,
            ((style) + (if flag { 1000 } else { 0 })),
        )
    });
}
pub unsafe fn Buffer_To_Page_32(
    mut sx: i32,
    mut sy: i32,
    mut w: i32,
    mut h: i32,
    mut src: *const u8,
    dest: *mut GraphicBufferClass,
) {
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut hash: u32 = 0_u32;
    (unsafe { CNC_Ensure_49((dest)) });
    y = 0;
    'loop_: while ((y) < (h)) {
        'for_body: {
            x = 0;
            'loop_: while ((x) < (w)) {
                'for_body: {
                    let mut value: u8 = (if !(src).is_null() {
                        ((*src.offset((((y) * (w)) + (x)) as isize)) as i32)
                    } else {
                        0
                    } as u8);
                    hash = ((hash).wrapping_mul(33_u32)).wrapping_add((value as u32));
                    if (((((sx) + (x)) >= (0)) && (((sy) + (y)) >= (0)))
                        && (((sx) + (x)) < ((*dest).Width)))
                        && (((sy) + (y)) < ((*dest).Height))
                    {
                        (*(*dest)
                            .Pixels
                            .offset(((((sy) + (y)) * ((*dest).Width)) + ((sx) + (x))) as isize)) =
                            value;
                    }
                }
                x.postfix_inc();
            }
        }
        y.postfix_inc();
    }
    (unsafe {
        CNC_Rec_58(
            (CNC_Radar_EventCode_EV_BufferToPage as i32),
            0,
            sx,
            sy,
            (((hash) & (2147483647_u32)) as i32),
            ((w) + ((h) << (16))),
        )
    });
}
pub unsafe fn CC_Draw_Shape_40(
    mut shape: *const ::libc::c_void,
    mut frame: i32,
    mut x: i32,
    mut y: i32,
    mut window: i32,
    mut flags: i32,
) {
    (unsafe {
        CNC_Rec_58(
            (CNC_Radar_EventCode_EV_CCDrawShape as i32),
            if !(shape).is_null() { 1 } else { 0 },
            frame,
            x,
            y,
            ((window) + ((flags) << (8))),
        )
    });
}
pub unsafe fn Text_String_47(mut id: i32) -> *const libc::c_char {
    (unsafe {
        sprintf_43(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_62)).as_mut_ptr(),
            c"T%d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_62)).as_mut_ptr()).cast_const();
}
static mut buffer_62: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
pub unsafe fn itoa_46(mut value: i32, mut buffer: *mut libc::c_char, mut radix: i32) -> i32 {
    let mut tmp: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut neg: bool = false;
    let mut v: u32 = 0_u32;
    if !(!(buffer).is_null()) {
        return 0;
    }
    if ((value) < (0)) {
        neg = true;
        v = ((-((value) + (1))) as u32).wrapping_add(1_u32);
    } else {
        v = (value as u32);
    }
    let mut __do_while = true;
    'loop_: while __do_while || ((v) > (0_u32)) {
        __do_while = false;
        tmp[(i.postfix_inc()) as usize] = (((('0' as libc::c_char) as u32)
            .wrapping_add(((v).wrapping_rem(10_u32))))
            as libc::c_char);
        v = (v).wrapping_div(10_u32);
    }
    if neg {
        (*buffer.offset((j.postfix_inc()) as isize)) = ('-' as libc::c_char);
    }
    'loop_: while ((i) > (0)) {
        (*buffer.offset((j.postfix_inc()) as isize)) = tmp[(*i.prefix_dec()) as usize];
    }
    (*buffer.offset((j) as isize)) = (0 as libc::c_char);
    return value;
}
pub static mut FadingBrighten_3: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut FadingShade_4: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut FadingYellow_5: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut Debug_Unshroud_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut OverlappedVideoBlits_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut CNC_KeyboardObject_63: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { <KeyboardClass>::default() });
pub static mut Keyboard_6: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyboardObject_63))
            as *mut KeyboardClass)
    });
pub unsafe fn Get_Mouse_X_21() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseX_51));
}
pub unsafe fn Get_Mouse_Y_22() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseY_52));
}
pub unsafe fn XY_Cell_26(mut x: i32, mut y: i32) -> i32 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i32);
}
pub unsafe fn Cell_X_23(mut cell: i32) -> i32 {
    return ((cell) & (127));
}
pub unsafe fn Cell_Y_24(mut cell: i32) -> i32 {
    return (((cell) >> (7)) & (127));
}
pub unsafe fn Coord_Cell_28(mut coord: u32) -> i32 {
    return (unsafe {
        let _x: i32 = ((((coord) >> (8)) & (255_u32)) as i32);
        let _y: i32 = ((((coord) >> (24)) & (255_u32)) as i32);
        XY_Cell_26(_x, _y)
    });
}
pub unsafe fn Cell_Coord_27(mut cell: i32) -> u32 {
    let mut x: u32 = ((((unsafe { Cell_X_23(cell) }) << (8)) | ((256) / (2))) as u32);
    let mut y: u32 = ((((unsafe { Cell_Y_24(cell) }) << (8)) | ((256) / (2))) as u32);
    return (((x) | ((y) << (16))) as u32);
}
pub unsafe fn XY_Coord_64(mut xlepton: i32, mut ylepton: i32) -> u32 {
    return ((((xlepton as u32) & (65535_u32)) | (((ylepton as u32) & (65535_u32)) << (16)))
        as u32);
}
pub unsafe fn Coord_XLepton_33(mut coord: u32) -> i32 {
    return (((coord) & (255_u32)) as i32);
}
pub unsafe fn Coord_YLepton_34(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (255_u32)) as i32);
}
pub unsafe fn Coord_XCell_65(mut coord: u32) -> i32 {
    return ((((coord) >> (8)) & (255_u32)) as i32);
}
pub unsafe fn Coord_YCell_66(mut coord: u32) -> i32 {
    return ((((coord) >> (24)) & (255_u32)) as i32);
}
pub unsafe fn Lepton_To_Cell_25(mut lepton: i32) -> i32 {
    let mut value: u32 = ((lepton as u16) as u32);
    let mut cell: i32 = ((((value) >> (8)) & (255_u32)) as i32);
    if (((value) & (255_u32)) >= (((256) / (2)) as u32)) {
        cell.postfix_inc();
    }
    return cell;
}
pub unsafe fn Lepton_To_Pixel_67(mut lepton: i32) -> i32 {
    let mut value: i32 = (((lepton as u16) as i16) as i32);
    return (((((value) * (24)) + ((256) / (2)))
        - (if ((value) < (0)) { ((256) - (1)) } else { 0 }))
        / (256));
}
pub unsafe fn Pixel_To_Lepton_68(mut pixel: i32) -> i32 {
    return (((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((24) - (1)) } else { 0 }))
        / (24));
}
pub unsafe fn Coord_Add_69(mut a: u32, mut b: u32) -> u32 {
    let mut x: u32 = (((((((a) & (65535_u32)) as i16) as i32)
        + ((((b) & (65535_u32)) as i16) as i32)) as u16) as u32);
    let mut y: u32 = ((((((((a) >> (16)) & (65535_u32)) as i16) as i32)
        + (((((b) >> (16)) & (65535_u32)) as i16) as i32)) as u16) as u32);
    return (((x) | ((y) << (16))) as u32);
}
pub unsafe fn Confine_Rect_41(
    mut x: *mut i32,
    mut y: *mut i32,
    mut dw: i32,
    mut dh: i32,
    mut width: i32,
    mut height: i32,
) {
    if (!(!(x).is_null())) || (!(!(y).is_null())) {
        return;
    }
    if ((*x) < (0)) {
        (*x) = 0;
    }
    if ((*y) < (0)) {
        (*y) = 0;
    }
    if (((*x) + (dw)) > (width)) {
        (*x) = ((width) - (dw));
    }
    if (((*y) + (dh)) > (height)) {
        (*y) = ((height) - (dh));
    }
    if ((*x) < (0)) {
        (*x) = 0;
    }
    if ((*y) < (0)) {
        (*y) = 0;
    }
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *mut Self) -> i32 {
        return (*this).RTTIKind;
    }
}
impl ObjectClass {
    pub unsafe fn Is_Techno(this: *mut Self) -> bool {
        return (((((*this).RTTIKind) == (RTTIType_RTTI_INFANTRY as i32))
            || (((*this).RTTIKind) == (RTTIType_RTTI_UNIT as i32)))
            || (((*this).RTTIKind) == (RTTIType_RTTI_VESSEL as i32)))
            || (((*this).RTTIKind) == (RTTIType_RTTI_AIRCRAFT as i32));
    }
}
impl ObjectClass {
    pub unsafe fn Is_Selected_By_Player(this: *mut Self) -> bool {
        return (*this).SelectedByPlayer;
    }
}
impl ObjectClass {
    pub unsafe fn What_Action_5(this: *mut Self, mut object: *mut ObjectClass) -> ActionType {
        return (*this).ActionResult;
    }
}
impl ObjectClass {
    pub unsafe fn What_Action_6(this: *mut Self, mut cell: i32) -> ActionType {
        return (*this).ActionResult;
    }
}
impl TerrainClass {
    pub unsafe fn Sort_Y(this: *mut Self) -> i32 {
        return (*this).SortY;
    }
}
pub static mut CNC_Icons_70: std::cell::LazyCell<[[u8; 256]; 8]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 256]; 8] });
pub static mut CNC_TileIcons_71: std::cell::LazyCell<[[u8; 147456]; 4]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 147456]; 4] });
pub unsafe fn CNC_IconPtr_72(mut id: i32) -> *mut u8 {
    if ((id) < (0)) || ((id) >= (8)) {
        return std::ptr::null_mut();
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Icons_70))[(id) as usize]
        .as_mut_ptr();
}
impl TerrainClass {
    pub unsafe fn Radar_Icon(this: *mut Self, mut cell: i32) -> *mut u8 {
        return (unsafe { CNC_IconPtr_72((*this).IconId) });
    }
}
impl TechnoClass {
    pub unsafe fn Is_Visible_On_Radar(this: *mut Self) -> bool {
        return (*this).VisibleOnRadar;
    }
}
impl InfantryClass {
    pub unsafe fn operator_eq(this: *mut Self, mut type_: InfantryType) -> bool {
        return (((*this).Type as i32) == (type_ as i32));
    }
}
impl CellClass {
    pub unsafe fn Cell_Color(this: *mut Self, mut light: bool) -> i32 {
        return if light {
            (*this).ColorTrue
        } else {
            (*this).ColorFalse
        };
    }
}
impl CellClass {
    pub unsafe fn Clear_Icon(this: *mut Self) -> i32 {
        return (*this).ClearIconVal;
    }
}
impl CellClass {
    pub unsafe fn Cell_Occupier(this: *mut Self) -> *mut ObjectClass {
        return (*this).Occupier;
    }
}
impl CellClass {
    pub unsafe fn Redraw_Objects(this: *mut Self) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_CellRedrawObjects as i32),
                0,
                0,
                0,
                0,
                0,
            )
        });
    }
}
pub unsafe fn CNC_EnsureCells_73(mut display: *mut DisplayClass) {
    if !(!((*display).Cells).is_null()) {
        (*display).Cells = Box::leak(
            (0..(((128) * (128)) as usize))
                .map(|_| <CellClass>::default())
                .collect::<Box<[CellClass]>>(),
        );
    }
}
impl DisplayClass {}
impl DisplayClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        (unsafe { CNC_EnsureCells_73(this) });
        if ((cell) < (0)) || ((cell) >= ((128) * (128))) {
            return &mut (*(*this).Cells.offset((0) as isize));
        }
        return &mut (*(*this).Cells.offset((cell) as isize));
    }
}
impl DisplayClass {
    pub unsafe fn In_Radar(this: *const Self, mut cell: i32) -> bool {
        if ((cell as u32) > (((128) * (128)) as u32)) {
            return false;
        }
        if ((((unsafe { Cell_X_23(cell) }) - ((*this).MapCellX)) as u32)
            >= ((*this).MapCellWidth as u32))
        {
            return false;
        }
        if ((((unsafe { Cell_Y_24(cell) }) - ((*this).MapCellY)) as u32)
            >= ((*this).MapCellHeight as u32))
        {
            return false;
        }
        return true;
    }
}
impl DisplayClass {
    pub unsafe fn Cell_Object(
        this: *mut Self,
        mut cell: i32,
        x: *mut i32,
        y: *mut i32,
    ) -> *mut ObjectClass {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_CellObject as i32),
                cell,
                (*x),
                (*y),
                0,
                0,
            )
        });
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ScriptedCellObject_56));
    }
}
impl DisplayClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DisplayOneTime as i32),
                0,
                0,
                0,
                0,
                0,
            )
        });
    }
}
impl DisplayClass {
    pub unsafe fn Init_Clear(this: *mut Self) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DisplayInitClear as i32),
                0,
                0,
                0,
                0,
                0,
            )
        });
    }
}
impl DisplayClass {
    pub unsafe fn Draw_It(this: *mut Self, mut forced: bool) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DisplayDrawIt as i32),
                if forced { 1 } else { 0 },
                0,
                0,
                0,
                0,
            )
        });
    }
}
impl DisplayClass {
    pub unsafe fn Map_Cell(
        this: *mut Self,
        mut cell: i32,
        mut house: *mut HouseClass,
        mut check_radar_spied: bool,
        mut and_for_allies: bool,
    ) -> bool {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DisplayMapCell as i32),
                cell,
                if !(house).is_null() {
                    (*(*house).Class).House
                } else {
                    -1_i32
                },
                if check_radar_spied { 1 } else { 0 },
                if and_for_allies { 1 } else { 0 },
                0,
            )
        });
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_DisplayMapResult_55)) != (0));
    }
}
impl DisplayClass {
    pub unsafe fn Click_Cell_Calc(this: *const Self, mut x: i32, mut y: i32) -> i32 {
        x -= (*this).TacPixelX;
        x = (unsafe { Pixel_To_Lepton_68(x) });
        y -= (*this).TacPixelY;
        y = (unsafe { Pixel_To_Lepton_68(y) });
        if ((x as u32) < ((*this).TacLeptonWidth as u32))
            && ((y as u32) < ((*this).TacLeptonHeight as u32))
        {
            let mut tcoord: u32 = (unsafe {
                let _xlepton: i32 = (unsafe {
                    Pixel_To_Lepton_68(
                        (unsafe {
                            Lepton_To_Pixel_67(((((*this).TacticalCoord) & (65535_u32)) as i32))
                        }),
                    )
                });
                let _ylepton: i32 = (unsafe {
                    Pixel_To_Lepton_68(
                        (unsafe {
                            Lepton_To_Pixel_67(
                                (((((*this).TacticalCoord) >> (16)) & (65535_u32)) as i32),
                            )
                        }),
                    )
                });
                XY_Coord_64(_xlepton, _ylepton)
            });
            return (unsafe {
                Coord_Cell_28((unsafe { Coord_Add_69(tcoord, (unsafe { XY_Coord_64(x, y) })) }))
            });
        }
        return -1_i32;
    }
}
impl DisplayClass {
    pub unsafe fn AI(this: *mut Self, input: *mut i32, mut x: i32, mut y: i32) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DisplayAI as i32),
                (*input),
                x,
                y,
                0,
                0,
            )
        });
    }
}
impl DisplayClass {
    pub unsafe fn Refresh_Cells(this: *mut Self, mut cell: i32, mut list: *const i16) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DisplayRefreshCells as i32),
                cell,
                if !(list).is_null() {
                    ((*list.offset((0) as isize)) as i32)
                } else {
                    0
                },
                0,
                0,
                0,
            )
        });
    }
}
impl DisplayClass {
    pub unsafe fn Set_Map_Dimensions(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DisplaySetMapDims as i32),
                x,
                y,
                w,
                h,
                0,
            )
        });
        (*this).MapCellX = x;
        (*this).MapCellY = y;
        (*this).MapCellWidth = w;
        (*this).MapCellHeight = h;
    }
}
impl DisplayClass {
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: u32) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DisplaySetTacPos as i32),
                (coord as i32),
                0,
                0,
                0,
                0,
            )
        });
        (*this).TacticalCoord = coord;
    }
}
impl DisplayClass {
    pub unsafe fn Flag_Cell(this: *mut Self, mut cell: i32) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DisplayFlagCell as i32),
                cell,
                0,
                0,
                0,
                0,
            )
        });
    }
}
impl DisplayClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut complete: bool) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_FlagToRedraw as i32),
                if complete { 1 } else { 0 },
                0,
                0,
                0,
                0,
            )
        });
        (*this).IsToUpdate = 1_u32;
        if complete {
            (*this).IsToRedraw = 1_u32;
        }
    }
}
impl DisplayClass {
    pub unsafe fn Shroud_Cell(this: *mut Self, mut cell: i32, mut house: *mut HouseClass) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_ShroudCell as i32),
                cell,
                if !(house).is_null() {
                    (*(*house).Class).House
                } else {
                    -1_i32
                },
                0,
                0,
                0,
            )
        });
    }
}
impl GadgetClass {}
impl GadgetClass {
    pub unsafe fn Action(this: *mut Self, mut flags: u32, key: *mut i32) -> i32 {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_GadgetAction as i32),
                (*this).CNC_ID,
                (flags as i32),
                (*key),
                0,
                0,
            )
        });
        return 0;
    }
}
impl GadgetClass {
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_GadgetDrawMe as i32),
                (*this).CNC_ID,
                forced,
                0,
                0,
                0,
            )
        });
        return 0;
    }
}
impl GadgetClass {
    pub unsafe fn Disable(this: *mut Self) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_GadgetDisable as i32),
                (*this).CNC_ID,
                0,
                0,
                0,
                0,
            )
        });
    }
}
impl GadgetClass {
    pub unsafe fn Enable(this: *mut Self) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_GadgetEnable as i32),
                (*this).CNC_ID,
                0,
                0,
                0,
                0,
            )
        });
    }
}
pub static mut CNC_Houses_74: std::cell::LazyCell<[HouseClass; 20]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 20, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CNC_HouseTypes_75: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 20, _>(|_| {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl HouseClass {
    pub unsafe fn Is_Ally(this: *mut Self, mut other: *mut HouseClass) -> bool {
        if (!(!(other).is_null())) || (!(!((*other).Class).is_null())) {
            return false;
        }
        return ((((*this).AllyMask) & ((1) << ((*(*other).Class).House as i32))) != (0));
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        if ((house) < (0)) || ((house) >= (20)) {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))
            [(house) as usize] as *mut HouseClass);
    }
}
pub static mut PlayerPtr_7: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(0) as usize]
            as *mut HouseClass)
    });
impl SessionPlayerList {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Num;
    }
}
impl SessionPlayerList {
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut SessionPlayerEntry {
        if ((index) < (0)) || ((index) >= ((*this).Num)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
}
pub static mut Session_8: std::cell::LazyCell<SessionClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SessionClass = <SessionClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl HouseListClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Num;
    }
}
impl HouseListClass {
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut HouseClass {
        if ((index) < (0)) || ((index) >= ((*this).Num)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
}
pub static mut Houses_9: std::cell::LazyCell<HouseListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseListClass = <HouseListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
impl SelectedListClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Num;
    }
}
impl SelectedListClass {
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut ObjectClass {
        if ((index) < (0)) || ((index) >= ((*this).Num)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
}
pub static mut CurrentObject_10: std::cell::LazyCell<SelectedListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SelectedListClass = <SelectedListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Zoom_11: std::cell::LazyCell<GadgetClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: GadgetClass = <GadgetClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut ColorRemaps_12: std::cell::LazyCell<[RemapControlType; 16]> =
    std::cell::LazyCell::new(|| unsafe { [<RemapControlType>::default(); 16] });
pub static mut GreyScheme_15: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { <RemapControlType>::default() });
pub unsafe fn CNC_RemapIndex_76(mut color: *mut RemapControlType) -> i32 {
    let mut i: i32 = 0_i32;
    if !(!(color).is_null()) {
        return -1_i32;
    }
    if ((color)
        == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_15))
            as *mut RemapControlType))
    {
        return 900;
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if ((color)
                == (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_12))
                    [(i) as usize] as *mut RemapControlType))
            {
                return i;
            }
        }
        i.postfix_inc();
    }
    return -1_i32;
}
pub unsafe fn Fancy_Text_Print_44(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut color: *mut RemapControlType,
    mut fore: i32,
    mut style: i32,
) {
    (unsafe {
        CNC_Rec_58(
            (CNC_Radar_EventCode_EV_FancyText as i32),
            (unsafe { CNC_Hash_57(text) }),
            x,
            y,
            (unsafe { CNC_RemapIndex_76(color) }),
            ((fore) + ((style) * (1000))),
        )
    });
}
pub unsafe fn Fancy_Text_Print_42(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut color: *mut RemapControlType,
    mut fore: i32,
    mut style: i32,
) {
    (unsafe {
        CNC_Rec_58(
            (CNC_Radar_EventCode_EV_FancyTextId as i32),
            text,
            x,
            y,
            (unsafe { CNC_RemapIndex_76(color) }),
            ((fore) + ((style) * (1000))),
        )
    });
}
pub static mut CNC_Overlays_77: std::cell::LazyCell<[OverlayTypeClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut overlay: OverlayType) -> *mut OverlayTypeClass {
        let mut index: i32 = if (((overlay as i32) >= (0)) && ((overlay as i32) < (32))) {
            (overlay as i32)
        } else {
            31
        };
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Overlays_77))
            [(index) as usize];
    }
}
impl OverlayTypeClass {
    pub unsafe fn Radar_Icon(this: *const Self, mut data: i32) -> *mut u8 {
        return (unsafe { CNC_IconPtr_72((*this).IconId) });
    }
}
pub static mut CNC_Iconsets_78: std::cell::LazyCell<[IconsetClass; 8]> =
    std::cell::LazyCell::new(|| unsafe { [<IconsetClass>::default(); 8] });
impl IconsetClass {
    pub unsafe fn Icon_Data(this: *const Self) -> *const u8 {
        return (*this).IconBuf;
    }
}
impl IconsetClass {
    pub unsafe fn Map_Data(this: *const Self) -> *const u8 {
        return (*this).MapTable.as_ptr();
    }
}
pub static mut CNC_Templates_79: std::cell::LazyCell<[TemplateTypeClass; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl TemplateTypeClass {
    pub unsafe fn As_Reference(mut ttype: i32) -> *mut TemplateTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Templates_79))
            [((ttype) & (255)) as usize];
    }
}
impl TemplateTypeClass {
    pub unsafe fn Get_Image_Data(this: *mut Self) -> *const ::libc::c_void {
        if (((*this).IconId) < (0)) {
            return std::ptr::null();
        }
        return ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Iconsets_78))
            [(((*this).IconId) & (7)) as usize] as *mut IconsetClass)
            as *const ::libc::c_void);
    }
}
impl RadarClass {
    pub unsafe fn CNC_Button() -> *mut RadarClass_RTacticalClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_19));
    }
}
impl RadarClass_RTacticalClass {
    pub unsafe fn CNC_Action(this: *mut Self, mut flags: u32, key: *mut i32) -> i32 {
        return (unsafe { (*this).Action(flags, key) });
    }
}
impl MapClass {
    pub unsafe fn CNC_Set_Special_Frame(this: *mut Self, mut frame: i32) {
        (*this).SpecialRadarFrame = frame;
    }
}
pub static mut Map_20: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl MapClass {
    pub unsafe fn Help_Text(this: *mut Self, mut text: i32) {
        (unsafe { CNC_Rec_58((CNC_Radar_EventCode_EV_HelpText as i32), text, 0, 0, 0, 0) });
    }
}
impl MapClass {
    pub unsafe fn Override_Mouse_Shape_3(this: *mut Self, mut shape: i32) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_MouseOverride as i32),
                shape,
                0,
                0,
                0,
                0,
            )
        });
    }
}
impl MapClass {
    pub unsafe fn Override_Mouse_Shape_4(this: *mut Self, mut shape: i32, mut always: bool) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_MouseOverride as i32),
                shape,
                if always { 1 } else { 0 },
                0,
                0,
                0,
            )
        });
    }
}
impl MapClass {
    pub unsafe fn Mouse_Right_Press(this: *mut Self) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_MouseRightPress as i32),
                0,
                0,
                0,
                0,
                0,
            )
        });
    }
}
impl MapClass {
    pub unsafe fn Mouse_Left_Up(
        this: *mut Self,
        mut cell: i32,
        mut shadow: bool,
        mut object: *mut ObjectClass,
        mut action: i32,
        mut radar: bool,
    ) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_MouseLeftUp as i32),
                cell,
                if shadow { 1 } else { 0 },
                if !(object).is_null() {
                    (*object).CNC_ID
                } else {
                    -1_i32
                },
                action,
                if radar { 1 } else { 0 },
            )
        });
    }
}
impl MapClass {
    pub unsafe fn Mouse_Left_Release(
        this: *mut Self,
        mut cell: i32,
        mut cellx: i32,
        mut celly: i32,
        mut object: *mut ObjectClass,
        mut action: i32,
        mut radar: bool,
    ) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_MouseLeftRelease as i32),
                cell,
                cellx,
                celly,
                if !(object).is_null() {
                    (*object).CNC_ID
                } else {
                    -1_i32
                },
                ((action) + (if radar { 1000 } else { 0 })),
            )
        });
    }
}
impl MapClass {
    pub unsafe fn Set_Default_Mouse(this: *mut Self, mut shape: i32, mut zoomed: bool) {
        (unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_SetDefaultMouse as i32),
                shape,
                if zoomed { 1 } else { 0 },
                0,
                0,
                0,
            )
        });
    }
}
pub static mut CNC_Terrains_80: std::cell::LazyCell<[TerrainClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TerrainClass = <TerrainClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CNC_InfantryPool_81: std::cell::LazyCell<[InfantryClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: InfantryClass = <InfantryClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CNC_Technos_82: std::cell::LazyCell<[TechnoClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TechnoClass = <TechnoClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CNC_Objects_83: std::cell::LazyCell<[ObjectClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: ObjectClass = <ObjectClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CNC_TerrainCount_84: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_InfantryCount_85: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_TechnoCount_86: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_ObjectCount_87: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_SessionEntries_88: std::cell::LazyCell<[SessionPlayerEntry; 16]> =
    std::cell::LazyCell::new(|| unsafe { [<SessionPlayerEntry>::default(); 16] });
pub unsafe fn CNC_FillIcons_89() {
    let mut id: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    id = 0;
    'loop_: while ((id) < (8)) {
        'for_body: {
            i = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Icons_70))[(id) as usize]
                        [(i) as usize] = ((((((id) * (37)) + ((i) * (3))) + (1)) & (255)) as u8);
                }
                i.postfix_inc();
            }
        }
        id.postfix_inc();
    }
    id = 0;
    'loop_: while ((id) < (4)) {
        'for_body: {
            i = 0;
            'loop_: while ((i) < ((256) * (576))) {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TileIcons_71))
                        [(id) as usize][(i) as usize] = (((((id) * (13)) + (i)) & (255)) as u8);
                }
                i.postfix_inc();
            }
        }
        id.postfix_inc();
    }
}
pub unsafe fn CNC_Radar_Record_Get_90() -> *const CNC_Radar_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_50))
        as *mut CNC_Radar_Record)
        .cast_const();
}
pub unsafe fn CNC_Radar_Record_Reset_91() {
    let mut i: i32 = 0_i32;
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_50))
            as *mut CNC_Radar_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Radar_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_50))
            as *mut CNC_Radar_Record) as *mut ::libc::c_void)
    };
    i = 0;
    'loop_: while ((i) < (20)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTypes_75))[(i) as usize]
                .House = (i as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(i) as usize].Class =
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTypes_75))
                    [(i) as usize] as *mut HouseTypeClass);
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7)) =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(0) as usize]
            as *mut HouseClass);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1))
            as *mut GraphicBufferClass);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_11)).CNC_ID = 4;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)).CNC_ID = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)).CNC_ID = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_NextBufferId_48)) = 2;
    (unsafe { CNC_FillIcons_89() });
}
pub unsafe fn CNC_Radar_Set_Seen_Width_92(mut width: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)).Width = width;
    (unsafe {
        CNC_Ensure_49(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0))
                as *mut GraphicViewPortClass),
        )
    });
}
pub unsafe fn CNC_Radar_Set_Map_Dims_93(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).MapCellX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).MapCellY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).MapCellWidth = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).MapCellHeight = h;
}
pub unsafe fn CNC_Radar_Set_Tac_Leptons_94(mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).TacLeptonWidth = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).TacLeptonHeight = h;
}
pub unsafe fn CNC_Radar_Set_Tac_Pixel_95(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).TacPixelX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).TacPixelY = y;
}
pub unsafe fn CNC_Radar_Set_Tactical_Cell_96(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).TacticalCoord =
        (unsafe { Cell_Coord_27(cell) });
}
pub unsafe fn CNC_Radar_Set_Desired_Cell_97(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).DesiredTacticalCoord =
        (unsafe { Cell_Coord_27(cell) });
}
pub unsafe fn CNC_Radar_Set_Sidebar_Active_98(mut active: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive = ((active) != (0));
}
pub unsafe fn CNC_Radar_Set_Debug_Unshroud_99(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_13)) = ((value) != (0));
}
pub unsafe fn CNC_Radar_Set_Display_Map_Result_100(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_DisplayMapResult_55)) = value;
}
pub unsafe fn CNC_Radar_Set_Mouse_101(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseX_51)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseY_52)) = y;
}
pub unsafe fn CNC_Radar_Set_Mouse_Q_102(mut x: i32, mut y: i32) {
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_6))).MouseQX = x;
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_6))).MouseQY = y;
}
pub unsafe fn CNC_Radar_Set_Logic_Pos_103(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_LogicXPos_53)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_LogicYPos_54)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)).XPos = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)).YPos = y;
}
pub unsafe fn CNC_Radar_Set_Session_Type_104(mut type_: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8)).Type = ((type_) as GameType);
}
pub unsafe fn CNC_Radar_Set_Max_Players_105(mut count: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8)).MaxPlayers = count;
}
pub unsafe fn CNC_Radar_Add_Session_Player_106(mut house: i32) {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8))
        .Players
        .Num;
    if ((index) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_SessionEntries_88))[(index) as usize]
            .Player
            .ID = house;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8))
            .Players
            .Items[(index) as usize] =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_SessionEntries_88))
                [(index) as usize] as *mut SessionPlayerEntry);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8))
            .Players
            .Num
            .postfix_inc();
    }
}
pub unsafe fn CNC_Radar_Add_House_List_107(mut house: i32) {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_9)).Num;
    if (((index) < (16)) && ((house) >= (0))) && ((house) < (20)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_9)).Items[(index) as usize] =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
                as *mut HouseClass);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_9))
            .Num
            .postfix_inc();
    }
}
pub unsafe fn CNC_Radar_Set_Player_108(mut house: i32) {
    if ((house) >= (0)) && ((house) < (20)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7)) =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
                as *mut HouseClass);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize].ActLike =
            (house as i32);
    }
}
pub unsafe fn CNC_Radar_Set_House_Active_109(mut house: i32, mut value: i32) {
    if ((house) >= (0)) && ((house) < (20)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            .IsActive = ((value) != (0));
    }
}
pub unsafe fn CNC_Radar_Set_House_Spied_110(mut house: i32, mut mask: i32) {
    if ((house) >= (0)) && ((house) < (20)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            .RadarSpied = mask;
    }
}
pub unsafe fn CNC_Radar_Set_House_Name_111(mut house: i32, mut name: *const libc::c_char) {
    if (((house) >= (0)) && ((house) < (20))) && (!(name).is_null()) {
        (unsafe {
            strncpy_112(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
                    .IniName
                    .as_mut_ptr(),
                name,
                31_usize,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize].IniName
            [(31) as usize] = (0 as libc::c_char);
    }
}
pub unsafe fn CNC_Radar_Set_House_Counts_113(
    mut house: i32,
    mut buildings: i32,
    mut units: i32,
    mut infantry: i32,
) {
    if ((house) >= (0)) && ((house) < (20)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            .CurBuildings = buildings;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            .CurUnits = units;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            .CurInfantry = infantry;
    }
}
pub unsafe fn CNC_Radar_Set_House_Kills_114(
    mut house: i32,
    mut other: i32,
    mut units: i32,
    mut buildings: i32,
) {
    if ((((house) >= (0)) && ((house) < (20))) && ((other) >= (0))) && ((other) < (20)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            .UnitsKilled[(other) as usize] = units;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            .BuildingsKilled[(other) as usize] = buildings;
    }
}
pub unsafe fn CNC_Radar_Set_House_Flags_115(
    mut house: i32,
    mut human: i32,
    mut defeated: i32,
    mut gps: i32,
) {
    if ((house) >= (0)) && ((house) < (20)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize].IsHuman =
            ((human) != (0));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            .IsDefeated = ((defeated) != (0));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            .IsGPSActive = ((gps) != (0));
    }
}
pub unsafe fn CNC_Radar_Set_House_Ally_Mask_116(mut house: i32, mut mask: i32) {
    if ((house) >= (0)) && ((house) < (20)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            .AllyMask = mask;
    }
}
pub unsafe fn CNC_Radar_Set_Remap_Bar_117(mut index: i32, mut value: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_12))[(index) as usize].Bar =
            value;
    }
}
pub unsafe fn CNC_Radar_Set_Cell_Color_118(
    mut cell: i32,
    mut true_color: i32,
    mut false_color: i32,
) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .ColorTrue = true_color;
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .ColorFalse = false_color;
}
pub unsafe fn CNC_Radar_Set_Cell_Mapped_119(mut cell: i32, mut value: i32) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .IsMapped = ((value) != (0));
}
pub unsafe fn CNC_Radar_Set_Cell_Jammed_120(mut cell: i32, mut mask: i32) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .Jammed = mask;
}
pub unsafe fn CNC_Radar_Set_Cell_Overlay_121(mut cell: i32, mut overlay: i32, mut data: i32) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .Overlay = ((overlay) as OverlayType);
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .OverlayData = data;
}
pub unsafe fn CNC_Radar_Set_Cell_TType_122(mut cell: i32, mut ttype: i32, mut icon: i32) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .TType = ttype;
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .TIcon = icon;
}
pub unsafe fn CNC_Radar_Set_Cell_Clear_Icon_123(mut cell: i32, mut icon: i32) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .ClearIconVal = icon;
}
pub unsafe fn CNC_Radar_Set_Occupier_124(mut cell: i32, mut object: *mut ::libc::c_void) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .Occupier = (object as *mut ObjectClass);
}
pub unsafe fn CNC_Radar_Set_Overlapper_125(
    mut cell: i32,
    mut slot: i32,
    mut object: *mut ::libc::c_void,
) {
    if ((slot) >= (0)) && ((slot) < (10)) {
        (*(unsafe {
            DisplayClass::operator_index(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                cell,
            )
        }))
        .Overlapper[(slot) as usize] = (object as *mut ObjectClass);
    }
}
pub unsafe fn CNC_Radar_Set_Cell_Object_126(mut object: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ScriptedCellObject_56)) =
        (object as *mut ObjectClass);
}
pub unsafe fn CNC_Radar_Make_Terrain_127(mut sort_y: i32, mut icon_id: i32) -> *mut ::libc::c_void {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TerrainCount_84));
    let mut object: *mut TerrainClass = std::ptr::null_mut();
    if ((index) >= (16)) {
        return std::ptr::null_mut();
    }
    object = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Terrains_80))
        [(index) as usize] as *mut TerrainClass);
    (*object).SortY = sort_y;
    (*object).IconId = icon_id;
    (*object).RTTIKind = (RTTIType_RTTI_TERRAIN as i32);
    (*object).CNC_ID = ((100) + (index));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TerrainCount_84)).postfix_inc();
    return (object as *mut ::libc::c_void);
}
pub unsafe fn CNC_Radar_Make_Infantry_128(
    mut type_: i32,
    mut house: i32,
    mut coord: i32,
    mut visible: i32,
) -> *mut ::libc::c_void {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryCount_85));
    let mut object: *mut InfantryClass = std::ptr::null_mut();
    if ((index) >= (16)) {
        return std::ptr::null_mut();
    }
    object = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryPool_81))
        [(index) as usize] as *mut InfantryClass);
    (*object).Type = ((type_) as InfantryType);
    (*object).House = if (((house) >= (0)) && ((house) < (20))) {
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            as *mut HouseClass)
    } else {
        std::ptr::null_mut()
    };
    (*object).Coord = (coord as u32);
    (*object).VisibleOnRadar = ((visible) != (0));
    (*object).RTTIKind = (RTTIType_RTTI_INFANTRY as i32);
    (*object).CNC_ID = ((200) + (index));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryCount_85)).postfix_inc();
    return (object as *mut ::libc::c_void);
}
pub unsafe fn CNC_Radar_Make_Techno_129(
    mut rtti: i32,
    mut coord: i32,
    mut visible: i32,
    mut selected: i32,
) -> *mut ::libc::c_void {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TechnoCount_86));
    let mut object: *mut TechnoClass = std::ptr::null_mut();
    if ((index) >= (16)) {
        return std::ptr::null_mut();
    }
    object = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Technos_82))
        [(index) as usize] as *mut TechnoClass);
    (*object).Coord = (coord as u32);
    (*object).VisibleOnRadar = ((visible) != (0));
    (*object).SelectedByPlayer = ((selected) != (0));
    (*object).RTTIKind = rtti;
    (*object).CNC_ID = ((300) + (index));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TechnoCount_86)).postfix_inc();
    return (object as *mut ::libc::c_void);
}
pub unsafe fn CNC_Radar_Set_Next_130(
    mut object: *mut ::libc::c_void,
    mut next: *mut ::libc::c_void,
) {
    if !(object).is_null() {
        (*(object as *mut ObjectClass)).Next = (next as *mut ObjectClass);
    }
}
pub unsafe fn CNC_Radar_Set_Object_Action_131(mut object: *mut ::libc::c_void, mut action: i32) {
    if !(object).is_null() {
        (*(object as *mut ObjectClass)).ActionResult = ((action) as ActionType);
    }
}
pub unsafe fn CNC_Radar_Set_Current_Object_132(mut object: *mut ::libc::c_void) {
    if !(object).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_10)).Items[(0) as usize] =
            (object as *mut ObjectClass);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_10)).Num = 1;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_10)).Num = 0;
    }
}
pub unsafe fn CNC_Radar_Set_Overlay_Icon_133(mut overlay: i32, mut icon_id: i32) {
    (*(unsafe { OverlayTypeClass::As_Reference(((overlay) as OverlayType)) })).IconId = icon_id;
}
pub unsafe fn CNC_Radar_Set_Overlay_Flags_134(
    mut overlay: i32,
    mut visible: i32,
    mut tiberium: i32,
) {
    let mut entry: *mut OverlayTypeClass =
        (unsafe { OverlayTypeClass::As_Reference(((overlay) as OverlayType)) });
    (*entry).IsRadarVisible = ((visible) != (0));
    (*entry).IsTiberium = ((tiberium) != (0));
}
pub unsafe fn CNC_Radar_Set_Template_Iconset_135(mut ttype: i32, mut icon_id: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Templates_79))
        [((ttype) & (255)) as usize]
        .IconId = icon_id;
    if ((icon_id) >= (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Iconsets_78))
            [((icon_id) & (7)) as usize]
            .IconBuf = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TileIcons_71))
            [((icon_id) & (7)) as usize]
            .as_mut_ptr())
        .cast_const();
    }
}
pub unsafe fn CNC_Radar_Set_Template_Map_136(mut ttype: i32, mut icon: i32, mut value: i32) {
    let mut icon_id: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Templates_79))
        [((ttype) & (255)) as usize]
        .IconId;
    if ((icon_id) < (0)) {
        icon_id = 0;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Iconsets_78))[((icon_id) & (7)) as usize]
        .MapTable[((icon) & (255)) as usize] = (value as u8);
}
pub unsafe fn CNC_Radar_Clear_Logic_137() {
    (unsafe {
        CNC_Ensure_49(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1))
                as *mut GraphicBufferClass),
        )
    });
    {
        let mut __tmp_2 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)).Pixels
                as *mut ::libc::c_void)
        };
        let byte_0 = __tmp_2 as *mut u8;
        for offset in 0..((((*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)).Width)
            * ((*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)).Height))
            as usize)
        {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_2
    };
    (unsafe {
        CNC_Ensure_49(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0))
                as *mut GraphicViewPortClass),
        )
    });
    {
        let mut __tmp_3 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)).Pixels
                as *mut ::libc::c_void)
        };
        let byte_0 = __tmp_3 as *mut u8;
        for offset in 0..((((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)).Width)
            * ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)).Height))
            as usize)
        {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_3
    };
}
pub unsafe fn CNC_Radar_Logic_Pixel_138(mut x: i32, mut y: i32) -> i32 {
    return (unsafe {
        GraphicViewPortClass::Get_Pixel(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)),
            x,
            y,
        )
    });
}
pub unsafe fn CNC_Radar_Cell_Jammed_139(mut cell: i32) -> i32 {
    return (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .Jammed;
}
pub unsafe fn CNC_Radar_Cell_Is_Plot_140(mut cell: i32) -> i32 {
    return if (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .IsPlot
    {
        1
    } else {
        0
    };
}
pub unsafe fn CNC_Radar_Cell_Is_Cursor_141(mut cell: i32) -> i32 {
    return if (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .IsRadarCursor
    {
        1
    } else {
        0
    };
}
pub unsafe fn CNC_Radar_Cell_Is_Mapped_142(mut cell: i32) -> i32 {
    return if (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            cell,
        )
    }))
    .IsMapped
    {
        1
    } else {
        0
    };
}
pub unsafe fn CNC_Radar_Set_House_Remap_143(mut house: i32, mut index: i32) {
    if ((house) >= (0)) && ((house) < (20)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_74))[(house) as usize]
            .RemapColor = index;
    }
}
unsafe impl DisplayClass for RadarClass {
    unsafe fn One_Time(&mut self) {
        self.RadWidth = ((80) * (2));
        self.RadHeight = ((70) * (2));
        self.RadX = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            )
        }) - (self.RadWidth));
        self.RadY = ((7) * (2));
        self.RadPWidth = ((64) * (2));
        self.RadPHeight = ((64) * (2));
        self.RadOffX = 6;
        self.RadOffY = 7;
        self.RadIWidth = ((128) + (18));
        self.RadIHeight = ((128) + (2));
        (unsafe { DisplayClass::One_Time((self as *mut RadarClass)) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_19)).X = self.RadX;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_19)).Y = self.RadY;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_19)).Width = self.RadWidth;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_19)).Height = self.RadHeight;
    }
    unsafe fn Init_Clear(&mut self) {
        (unsafe { DisplayClass::Init_Clear((self as *mut RadarClass)) });
        self.IsRadarActive = (false as u32);
        self.IsToRedraw = (true as u32);
        self.RadarCursorRedraw = (true as u32);
        self.IsRadarActivating = (false as u32);
        self.IsRadarDeactivating = (false as u32);
        self.DoesRadarExist = (false as u32);
        self.PixelPtr = 0_u32;
        self.IsPlayerNames = (false as u32);
        if (self.MapCellWidth != 0) || (self.MapCellHeight != 0) {
            self.IsZoomed = (false as u32);
            (unsafe {
                RadarClass::Zoom_Mode(
                    (self as *mut RadarClass),
                    (unsafe {
                        Coord_Cell_28(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).TacticalCoord,
                        )
                    }),
                )
            });
        }
    }
    unsafe fn Flag_Cell(&mut self, cell: i32) {
        (unsafe { DisplayClass::Flag_Cell((self as *mut RadarClass), cell) });
    }
    unsafe fn Map_Cell(
        &mut self,
        cell: i32,
        house: *mut HouseClass,
        check_radar_spied: bool,
        and_for_allies: bool,
    ) -> bool {
        if (unsafe {
            DisplayClass::Map_Cell(
                (self as *mut RadarClass),
                cell,
                house,
                check_radar_spied,
                and_for_allies,
            )
        }) {
            (unsafe { RadarClass::Radar_Pixel((self as *mut RadarClass), cell) });
            return (true);
        }
        return (false);
    }
    unsafe fn Jam_Cell(&mut self, cell: i32, house: *mut HouseClass) -> bool {
        let jam: u16 = (((1) << ((*(*house).Class).House)) as u16);
        (*(unsafe {
            DisplayClass::operator_index(&raw mut (*(self as *mut RadarClass)), cell)
        }))
        .Jammed |= (jam as i32);
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8)).Type as i32)
            != (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            if ((house) != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7))) {
                (unsafe {
                    DisplayClass::Shroud_Cell(
                        (self as *mut RadarClass),
                        cell,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_7)),
                    )
                });
            }
        } else {
            {
                let i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        SessionPlayerList::Count(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_8))
                                .Players,
                        )
                    }))
                {
                    'for_body: {
                        let player_house: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (*(unsafe {
                                    SessionPlayerList::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_8,
                                        ))
                                        .Players,
                                        i,
                                    )
                                }))
                                .Player
                                .ID,
                            )
                        });
                        if (((*player_house).IsHuman) && ((player_house) != (house)))
                            && (!(unsafe { HouseClass::Is_Ally(&raw mut (*house), player_house) }))
                        {
                            (unsafe {
                                DisplayClass::Shroud_Cell(
                                    (self as *mut RadarClass),
                                    cell,
                                    player_house,
                                )
                            });
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        (unsafe { RadarClass::Radar_Pixel((self as *mut RadarClass), cell) });
        return (true);
    }
    unsafe fn UnJam_Cell(&mut self, cell: i32, house: *mut HouseClass) -> bool {
        let jam: u16 = (((1) << ((*(*house).Class).House)) as u16);
        (unsafe {
            CellClass::Redraw_Objects(
                &raw mut (*(unsafe {
                    DisplayClass::operator_index(&raw mut (*(self as *mut RadarClass)), cell)
                })),
            )
        });
        (*(unsafe {
            DisplayClass::operator_index(&raw mut (*(self as *mut RadarClass)), cell)
        }))
        .Jammed &= ((65535) - (jam as i32));
        (unsafe { RadarClass::Radar_Pixel((self as *mut RadarClass), cell) });
        return (true);
    }
    unsafe fn Click_Cell_Calc(&self, x: i32, y: i32) -> i32 {
        let result: i32 = (unsafe {
            RadarClass::Click_In_Radar((self as *const RadarClass), &mut x, &mut y, true)
        });
        'switch: {
            match { result } {
                __v if __v == 1 => {
                    return (unsafe { XY_Cell_26(x, y) });
                }
                __v if __v == -1_i32 => {
                    return (-1_i32);
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (unsafe {
            DisplayClass::Click_Cell_Calc((self as *const RadarClass).cast_const(), x, y)
        });
    }
    unsafe fn AI(&mut self, input: *mut i32, x: i32, y: i32) {
        if ((self.IsRadarActive != 0)
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive))
            && (self.SpecialRadarFrame != 0)
        {
            self.SpecialRadarFrame.postfix_dec();
            self.RadarCursorRedraw = 1_u32;
            self.IsToRedraw = 1_u32;
            (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
        }
        if (self.IsRadarActivating != 0) {
            if !(self.DoesRadarExist != 0) {
                self.RadarAnimFrame.postfix_inc();
                if ((self.RadarAnimFrame)
                    < (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32))
                {
                    self.IsToRedraw = (true as u32);
                    (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
                } else {
                    self.DoesRadarExist = (true as u32);
                    (unsafe { RadarClass::Radar_Activate((self as *mut RadarClass), 3) });
                }
            } else {
                self.RadarAnimFrame.postfix_dec();
                if ((self.RadarAnimFrame)
                    > (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32))
                {
                    self.IsToRedraw = (true as u32);
                    (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
                } else {
                    (unsafe { RadarClass::Radar_Activate((self as *mut RadarClass), 3) });
                }
            }
        }
        if (self.IsRadarDeactivating != 0) {
            self.RadarAnimFrame.postfix_inc();
            if ((self.RadarAnimFrame) == (RadarClass_RadarClassEnums_MAX_RADAR_FRAMES as i32)) {
                self.IsRadarDeactivating = (false as u32);
            } else {
                self.IsToRedraw = (true as u32);
                (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
            }
        }
        if (!(self.IsRadarActivating != 0)) && (!(self.IsRadarDeactivating != 0)) {
            self.RadarAnimFrame.postfix_inc();
            if ((self.RadarAnimFrame) < (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32)) {
                self.RadarAnimFrame = (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32);
            }
            if ((self.RadarAnimFrame)
                > ((3) + (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32)))
            {
                self.RadarAnimFrame = (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32);
            }
            self.IsToRedraw = (true as u32);
            (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
        }
        if (self.IsPulseActive != 0) {
            (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), true) });
            self.IsToRedraw = (true as u32);
            if ((self.RadarPulseFrame) >= (8)) {
                self.RadarPulseFrame = 0;
                self.IsPulseActive = (false as u32);
            }
        }
        (unsafe { DisplayClass::AI((self as *mut RadarClass), input, x, y) });
    }
    unsafe fn Draw_It(&mut self, forced: bool) {
        (unsafe { DisplayClass::Draw_It((self as *mut RadarClass), forced) });
    }
    unsafe fn Refresh_Cells(&mut self, cell: i32, list: *const i16) {
        if (((*list) as i32) == (32766)) {
            self.IsToRedraw = (true as u32);
            (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
        }
        (unsafe { DisplayClass::Refresh_Cells((self as *mut RadarClass), cell, list) });
    }
    unsafe fn Set_Map_Dimensions(&mut self, x: i32, y: i32, w: i32, h: i32) {
        (unsafe {
            RadarClass::Set_Radar_Position((self as *mut RadarClass), (unsafe { XY_Cell_26(x, y) }))
        });
        (unsafe { DisplayClass::Set_Map_Dimensions((self as *mut RadarClass), x, y, w, h) });
    }
    unsafe fn Set_Tactical_Position(&mut self, coord: u32) {
        (unsafe { DisplayClass::Set_Tactical_Position((self as *mut RadarClass), coord) });
        (unsafe {
            let _cell: i32 = (unsafe { Coord_Cell_28(self.TacticalCoord) });
            RadarClass::Set_Radar_Position((self as *mut RadarClass), _cell)
        });
    }
}
unsafe impl GadgetClass for RadarClass_RTacticalClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        let cell: i32 = 0_i32;
        let x: i32 = 0_i32;
        let y: i32 = 0_i32;
        let cellx: i32 = 0_i32;
        let celly: i32 = 0_i32;
        let shadow: bool = false;
        let object: *mut ObjectClass = std::ptr::null_mut();
        let action: ActionType = ActionType_ACTION_NONE;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive {
            (unsafe {
                MapClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                    0,
                )
            });
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsRadarActive != 0) {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsSidebarActive {
                (unsafe {
                    MapClass::Override_Mouse_Shape_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                        (MouseType_MOUSE_NORMAL as i32),
                    )
                });
            }
            return ((false) as i32);
        }
        if ((unsafe {
            RadarClass::Is_Player_Names(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
            )
        }) != 0)
        {
            (unsafe { GadgetClass::Action((self as *mut RadarClass_RTacticalClass), 0_u32, key) });
            return ((true) as i32);
        }
        if (((flags) & (((((1) | (4)) | (16)) | (64)) as u32)) != 0) {
            x = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_6))).MouseQX;
            y = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_6))).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_21() });
            y = (unsafe { Get_Mouse_Y_22() });
        }
        if ((((x)
            < (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadX)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadOffX)))
            || ((x)
                >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadX)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadIWidth))))
            || ((y)
                < (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadY)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadOffY))))
            || ((y)
                >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadY)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).RadIHeight)))
        {
            (unsafe {
                MapClass::Override_Mouse_Shape_3(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                    (MouseType_MOUSE_NORMAL as i32),
                )
            });
            return ((false) as i32);
        }
        let result: i32 = (unsafe {
            RadarClass::Click_In_Radar(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                &mut x,
                &mut y,
                false,
            )
        });
        if ((result) == (1)) {
            cell = (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).Click_Cell_Calc(x, y)
            });
            if ((cell) != (-1_i32))
                && (unsafe {
                    DisplayClass::In_Radar(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                        cell,
                    )
                })
            {
                shadow = ((!((*(unsafe {
                    DisplayClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                        cell,
                    )
                }))
                .IsMapped))
                    && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_13))));
                cellx = 12;
                celly = 12;
                if !(shadow) {
                    object = (unsafe {
                        DisplayClass::Cell_Object(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                            cell,
                            &mut cellx,
                            &mut celly,
                        )
                    });
                }
                if ((unsafe {
                    SelectedListClass::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_10)),
                    )
                }) != 0)
                {
                    if !(object).is_null() {
                        action = (unsafe {
                            ObjectClass::What_Action_5(
                                &raw mut (*(unsafe {
                                    SelectedListClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_10,
                                        )),
                                        0,
                                    )
                                })),
                                object,
                            )
                        });
                    } else {
                        action = (unsafe {
                            ObjectClass::What_Action_6(
                                &raw mut (*(unsafe {
                                    SelectedListClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_10,
                                        )),
                                        0,
                                    )
                                })),
                                cell,
                            )
                        });
                    }
                    'switch: {
                        match { (action as i32) } {
                            __v if __v == (ActionType_ACTION_MOVE as i32)
                                || __v == (ActionType_ACTION_NOMOVE as i32)
                                || __v == (ActionType_ACTION_ATTACK as i32)
                                || __v == (ActionType_ACTION_ENTER as i32)
                                || __v == (ActionType_ACTION_CAPTURE as i32)
                                || __v == (ActionType_ACTION_SABOTAGE as i32) =>
                            {
                                break 'switch;
                            }
                            _ => {
                                action = ActionType_ACTION_NONE;
                                object = std::ptr::null_mut();
                                break 'switch;
                            }
                        }
                    };
                    if ((action as i32) == (ActionType_ACTION_NONE as i32)) {
                        if (!(object).is_null())
                            && (unsafe { ObjectClass::Is_Selected_By_Player(&raw mut (*object)) })
                        {
                            object = std::ptr::null_mut();
                        } else {
                            action = ActionType_ACTION_NOMOVE;
                        }
                    }
                    if (((flags) & (16_u32)) != 0) {
                        (unsafe {
                            MapClass::Mouse_Right_Press(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                            )
                        });
                    }
                    if (((flags) & (8_u32)) != 0) {
                        (unsafe {
                            MapClass::Mouse_Left_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                                -1_i32,
                                shadow,
                                object,
                                (action as i32),
                                true,
                            )
                        });
                    }
                    if (((flags) & (1_u32)) != 0) {
                        (unsafe {
                            MapClass::Mouse_Left_Release(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                                cell,
                                cellx,
                                celly,
                                object,
                                (action as i32),
                                true,
                            )
                        });
                    }
                } else {
                    (unsafe {
                        let _zoomed: bool =
                            !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsZoomed
                                != 0);
                        MapClass::Set_Default_Mouse(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                            (MouseType_MOUSE_RADAR_CURSOR as i32),
                            _zoomed,
                        )
                    });
                    if (((flags) & (1_u32)) != 0) {
                        cell = (unsafe {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                .Click_Cell_Calc(x, y)
                        });
                        if ((cell) != (-1_i32)) {
                            let cellx: i32 = (unsafe { Cell_X_23(cell) });
                            let celly: i32 = (unsafe { Cell_Y_24(cell) });
                            cellx -= ((unsafe {
                                Lepton_To_Cell_25(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                        .TacLeptonWidth,
                                )
                            }) / (2));
                            cellx = (if ((cellx)
                                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                    .MapCellX))
                            {
                                (cellx)
                            } else {
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).MapCellX)
                            });
                            celly -= ((unsafe {
                                Lepton_To_Cell_25(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                        .TacLeptonHeight,
                                )
                            }) / (2));
                            celly = (if ((celly)
                                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                    .MapCellY))
                            {
                                (celly)
                            } else {
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).MapCellY)
                            });
                            cell = (unsafe { XY_Cell_26(cellx, celly) });
                            shadow = ((!((*(unsafe {
                                DisplayClass::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_20,
                                    )),
                                    cell,
                                )
                            }))
                            .IsMapped))
                                && (!(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Debug_Unshroud_13,
                                ))));
                            (unsafe {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                    .Set_Tactical_Position((unsafe { Cell_Coord_27(cell) }))
                            });
                            cell = (unsafe {
                                Coord_Cell_28(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                        .DesiredTacticalCoord,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)).IsToRedraw =
                                (true as u32);
                            (unsafe {
                                DisplayClass::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_20,
                                    )),
                                    true,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20))
                                .SpecialRadarFrame = 4;
                        }
                    }
                    if (((flags) & (16_u32)) != 0) {
                        (unsafe {
                            RadarClass::Zoom_Mode(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                                cell,
                            )
                        });
                    }
                }
            }
        }
        if ((result) == (-1_i32)) {
            (unsafe {
                MapClass::Override_Mouse_Shape_4(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_20)),
                    (MouseType_MOUSE_NORMAL as i32),
                    true,
                )
            });
        }
        (unsafe { GadgetClass::Action((self as *mut RadarClass_RTacticalClass), 0_u32, key) });
        return ((true) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const RadarButton_19);
    std::cell::LazyCell::force(&*&raw const RadarAnim_16);
    std::cell::LazyCell::force(&*&raw const RadarPulse_17);
    std::cell::LazyCell::force(&*&raw const RadarFrame_18);
    std::cell::LazyCell::force(&*&raw const FullRedraw_29);
    std::cell::LazyCell::force(&*&raw const _IconStage_30);
    std::cell::LazyCell::force(&*&raw const _TileStage_31);
    std::cell::LazyCell::force(&*&raw const CNC_Record_50);
    std::cell::LazyCell::force(&*&raw const CNC_NextBufferId_48);
    std::cell::LazyCell::force(&*&raw const CNC_MouseX_51);
    std::cell::LazyCell::force(&*&raw const CNC_MouseY_52);
    std::cell::LazyCell::force(&*&raw const CNC_LogicXPos_53);
    std::cell::LazyCell::force(&*&raw const CNC_LogicYPos_54);
    std::cell::LazyCell::force(&*&raw const CNC_DisplayMapResult_55);
    std::cell::LazyCell::force(&*&raw const CNC_ScriptedCellObject_56);
    std::cell::LazyCell::force(&*&raw const SeenBuff_0);
    std::cell::LazyCell::force(&*&raw const HidPage_1);
    std::cell::LazyCell::force(&*&raw const LogicPage_2);
    std::cell::LazyCell::force(&*&raw const FadingBrighten_3);
    std::cell::LazyCell::force(&*&raw const FadingShade_4);
    std::cell::LazyCell::force(&*&raw const FadingYellow_5);
    std::cell::LazyCell::force(&*&raw const Debug_Unshroud_13);
    std::cell::LazyCell::force(&*&raw const OverlappedVideoBlits_14);
    std::cell::LazyCell::force(&*&raw const CNC_KeyboardObject_63);
    std::cell::LazyCell::force(&*&raw const Keyboard_6);
    std::cell::LazyCell::force(&*&raw const CNC_Icons_70);
    std::cell::LazyCell::force(&*&raw const CNC_TileIcons_71);
    std::cell::LazyCell::force(&*&raw const CNC_Houses_74);
    std::cell::LazyCell::force(&*&raw const CNC_HouseTypes_75);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_7);
    std::cell::LazyCell::force(&*&raw const Session_8);
    std::cell::LazyCell::force(&*&raw const Houses_9);
    std::cell::LazyCell::force(&*&raw const CurrentObject_10);
    std::cell::LazyCell::force(&*&raw const Zoom_11);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_12);
    std::cell::LazyCell::force(&*&raw const GreyScheme_15);
    std::cell::LazyCell::force(&*&raw const CNC_Overlays_77);
    std::cell::LazyCell::force(&*&raw const CNC_Iconsets_78);
    std::cell::LazyCell::force(&*&raw const CNC_Templates_79);
    std::cell::LazyCell::force(&*&raw const Map_20);
    std::cell::LazyCell::force(&*&raw const CNC_Terrains_80);
    std::cell::LazyCell::force(&*&raw const CNC_InfantryPool_81);
    std::cell::LazyCell::force(&*&raw const CNC_Technos_82);
    std::cell::LazyCell::force(&*&raw const CNC_Objects_83);
    std::cell::LazyCell::force(&*&raw const CNC_TerrainCount_84);
    std::cell::LazyCell::force(&*&raw const CNC_InfantryCount_85);
    std::cell::LazyCell::force(&*&raw const CNC_TechnoCount_86);
    std::cell::LazyCell::force(&*&raw const CNC_ObjectCount_87);
    std::cell::LazyCell::force(&*&raw const CNC_SessionEntries_88);
}
