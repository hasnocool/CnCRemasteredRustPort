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
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub const GameType_GAME_COUNT: GameType = 6;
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
pub const TemplateType_TEMPLATE_NONE: TemplateType = 255;
pub type OverlayType = i32;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_CONCRETE: OverlayType = 0;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 5;
pub const OverlayType_OVERLAY_TIBERIUM1: OverlayType = 6;
pub const OverlayType_OVERLAY_TIBERIUM2: OverlayType = 7;
pub const OverlayType_OVERLAY_TIBERIUM3: OverlayType = 8;
pub const OverlayType_OVERLAY_TIBERIUM4: OverlayType = 9;
pub const OverlayType_OVERLAY_TIBERIUM5: OverlayType = 10;
pub const OverlayType_OVERLAY_TIBERIUM6: OverlayType = 11;
pub const OverlayType_OVERLAY_TIBERIUM7: OverlayType = 12;
pub const OverlayType_OVERLAY_TIBERIUM8: OverlayType = 13;
pub const OverlayType_OVERLAY_TIBERIUM9: OverlayType = 14;
pub const OverlayType_OVERLAY_TIBERIUM10: OverlayType = 15;
pub const OverlayType_OVERLAY_TIBERIUM11: OverlayType = 16;
pub const OverlayType_OVERLAY_TIBERIUM12: OverlayType = 17;
pub const OverlayType_OVERLAY_ROAD: OverlayType = 18;
pub const OverlayType_OVERLAY_SQUISH: OverlayType = 19;
pub const OverlayType_OVERLAY_V12: OverlayType = 20;
pub const OverlayType_OVERLAY_V13: OverlayType = 21;
pub const OverlayType_OVERLAY_V14: OverlayType = 22;
pub const OverlayType_OVERLAY_V15: OverlayType = 23;
pub const OverlayType_OVERLAY_V16: OverlayType = 24;
pub const OverlayType_OVERLAY_V17: OverlayType = 25;
pub const OverlayType_OVERLAY_V18: OverlayType = 26;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 27;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 28;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 29;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 30;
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
pub const CNC_Radar_EventCode_EV_FatPixel: CNC_Radar_EventCode = 40;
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
pub unsafe fn Add_Long_To_Pointer_9(
    mut ptr: *mut ::libc::c_void,
    mut off: i32,
) -> *mut ::libc::c_void {
    return (((ptr as *mut libc::c_char).offset((off) as isize)) as *mut ::libc::c_void);
}
pub unsafe fn Mem_Copy_10(
    mut dest: *mut ::libc::c_void,
    mut source: *const ::libc::c_void,
    mut size: usize,
) {
    {
        if size != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, size)
        }
        dest
    };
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
pub type CloakType = u32;
pub const CloakType_UNCLOAKED: CloakType = 0;
pub const CloakType_CLOAKED: CloakType = 1;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct TechnoClass {
    pub VisibleOnRadar: bool,
    pub Cloak: CloakType,
    pub House: *mut HouseClass,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct UnitClass {}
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
    pub IsVisible: bool,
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
    pub BrightColor: i32,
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
    pub UnitsKilled: [i32; 7],
    pub BuildingsKilled: [i32; 7],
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
pub unsafe fn Get_Resolution_Factor_30() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Radar_ResolutionFactor_28));
}
pub type RadarClass_RadarClassEnums = u32;
pub const RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME: RadarClass_RadarClassEnums = 22;
pub const RadarClass_RadarClassEnums_MAX_RADAR_FRAMES: RadarClass_RadarClassEnums = 41;
pub type RadarClass_PixelStackEnums = u32;
pub const RadarClass_PixelStackEnums_PIXELSTACK: RadarClass_PixelStackEnums = 200;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
struct RadarClass_TacticalClass {}
impl RadarClass_TacticalClass {
    pub unsafe fn CNC_Action(this: *mut Self, mut flags: u32, key: *mut i32) -> i32 {
        return (unsafe { (*this).Action(flags, key) });
    }
}
impl DefaultConstructibleUnsafe for RadarClass_TacticalClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for RadarClass_TacticalClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadarClass_TacticalClass = <RadarClass_TacticalClass>::zero_init();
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
    SpecialRadarFrame: u32,
    RadarAnimFrame: u32,
    RadarX: u32,
    RadarY: u32,
    RadarCell: u32,
    BaseX: u32,
    BaseY: u32,
    RadarWidth: u32,
    RadarCellWidth: u32,
    RadarHeight: u32,
    RadarCellHeight: u32,
    IsZoomed: u32,
    IsPlayerNames: u32,
    PixelPtr: u32,
    ZoomFactor: i32,
    PixelStack: [i32; 200],
}
impl RadarClass {
    pub unsafe fn Is_Radar_Active(this: *mut Self) -> bool {
        return ((*this).IsRadarActive != 0);
    }
    pub unsafe fn Is_Radar_Activating(this: *mut Self) -> bool {
        return ((*this).IsRadarActivating != 0);
    }
    pub unsafe fn Is_Radar_Existing(this: *mut Self) -> bool {
        return (((*this).DoesRadarExist) != 0);
    }
    pub unsafe fn Is_Player_Names(this: *mut Self) -> i32 {
        return ((*this).IsPlayerNames as i32);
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
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).RadarCursorRedraw).write(0_u32);
        (&raw mut (*this).DoesRadarExist).write(0_u32);
        (&raw mut (*this).IsRadarActive).write(0_u32);
        (&raw mut (*this).IsRadarActivating).write(0_u32);
        (&raw mut (*this).IsRadarDeactivating).write(0_u32);
        (&raw mut (*this).SpecialRadarFrame).write(0_u32);
        (&raw mut (*this).RadarAnimFrame).write(0_u32);
        (&raw mut (*this).RadarX).write(0_u32);
        (&raw mut (*this).RadarY).write(0_u32);
        (&raw mut (*this).RadarCell).write(0_u32);
        (&raw mut (*this).BaseX).write(0_u32);
        (&raw mut (*this).BaseY).write(0_u32);
        (&raw mut (*this).RadarWidth).write(0_u32);
        (&raw mut (*this).RadarCellWidth).write(0_u32);
        (&raw mut (*this).RadarHeight).write(0_u32);
        (&raw mut (*this).RadarCellHeight).write(0_u32);
        (&raw mut (*this).IsZoomed).write(0_u32);
        (&raw mut (*this).IsPlayerNames).write(0_u32);
        (&raw mut (*this).PixelPtr).write(0_u32);
        (&raw mut (*this).ZoomFactor).write(0_i32);
        (&raw mut (*this).PixelStack).write([0_i32; 200]);
        (*this).IsZoomed = (true as u32);
        (*this).IsRadarActive = (false as u32);
        (*this).IsToRedraw = (false as u32);
        (*this).RadarCursorRedraw = (false as u32);
        (*this).PixelPtr = 0_u32;
        (*this).SpecialRadarFrame = 0_u32;
        (*this).IsPlayerNames = (false as u32);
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
static mut RadarButton_32: std::cell::LazyCell<RadarClass_TacticalClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RadarClass_TacticalClass = <RadarClass_TacticalClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
static mut RadarAnim_31: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut FullRedraw_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _IconStage_43: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                GraphicBufferClass::construct_1(&raw mut __v, 3, 3);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut _IconStage_43,
                ))
            });
            __static
        }
    });
pub static mut _TileStage_44: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                GraphicBufferClass::construct_1(&raw mut __v, 24, 24);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut _TileStage_44,
                ))
            });
            __static
        }
    });
impl RadarClass {
    unsafe fn One_Time(&mut self) {
        let factor: i32 = (unsafe { Get_Resolution_Factor_30() });
        self.RadWidth = ((80) << (factor));
        self.RadHeight = ((70) << (factor));
        self.RadX = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            )
        }) - (self.RadWidth));
        self.RadY = ((unsafe {
            MapClass::Get_Tab_Height(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            )
        }) - ((1) << (factor)));
        self.RadPWidth = ((64) << (factor));
        self.RadPHeight = ((64) << (factor));
        if (factor != 0) {
            self.RadOffX = 16;
            self.RadOffY = 7;
            self.RadIWidth = 128;
            self.RadIHeight = 128;
        } else {
            self.RadOffX = ((4) << (factor));
            self.RadOffY = ((1) << (factor));
            self.RadIWidth = ((72) << (factor));
            self.RadIHeight = ((69) << (factor));
        }
        (unsafe { DisplayClass::One_Time((self as *mut RadarClass)) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_32)).X =
            ((self.RadX) + (self.RadOffX));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_32)).Y =
            ((self.RadY) + (self.RadOffY));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_32)).Width = self.RadIWidth;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_32)).Height = self.RadIHeight;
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
                        Coord_Cell_41(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).TacticalCoord,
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
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive {
                        if ((*this).IsRadarActive != 0) && (!((*this).IsRadarDeactivating != 0)) {
                            (*this).IsRadarDeactivating = (true as u32);
                            (*this).IsRadarActive = (false as u32);
                            if (((*this).IsRadarActivating as i32) == (true as i32)) {
                                (*this).IsRadarActivating = (false as u32);
                            } else {
                                (*this).RadarAnimFrame =
                                    (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as u32);
                            }
                        }
                    } else {
                        (unsafe { RadarClass::Radar_Activate(this, 2) });
                    }
                    return (old);
                }
                __v if __v == 1 => {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive {
                        if (!((*this).IsRadarActivating != 0)) && (!((*this).IsRadarActive != 0)) {
                            (*this).IsRadarActivating = (true as u32);
                            if (((*this).IsRadarDeactivating as i32) == (true as i32)) {
                                (*this).IsRadarDeactivating = (false as u32);
                            } else {
                                if ((*this).DoesRadarExist != 0) {
                                    (*this).RadarAnimFrame =
                                        (RadarClass_RadarClassEnums_MAX_RADAR_FRAMES as u32);
                                } else {
                                    (*this).RadarAnimFrame = 0_u32;
                                }
                            }
                        }
                    } else {
                        (unsafe { RadarClass::Radar_Activate(this, 3) });
                    }
                    return (old);
                }
                __v if __v == 2 => {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
                        == (GameType_GAME_NORMAL as i32))
                    {
                        (unsafe {
                            GadgetClass::Disable(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                    .Zoom,
                            )
                        });
                    }
                    (*this).IsRadarActive = (false as u32);
                    (*this).IsRadarActivating = (false as u32);
                    (*this).IsRadarDeactivating = (false as u32);
                    break 'switch;
                }
                __v if __v == 3 => {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
                        == (GameType_GAME_NORMAL as i32))
                    {
                        (unsafe {
                            GadgetClass::Enable(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                    .Zoom,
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
                _ => {}
            }
        };
        if (((*this).IsRadarActive as i32) != (old as i32)) {
            (*this).IsToRedraw = (true as u32);
            (unsafe { DisplayClass::Flag_To_Redraw(this, false) });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FullRedraw_42)) =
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
        let mut list: [*mut TerrainClass; 4] = [std::ptr::null_mut(); 4];
        let mut listidx: i32 = 0;
        let mut lp: i32 = 0_i32;
        let mut lp2: i32 = 0_i32;
        let mut obj: *mut ObjectClass = (unsafe {
            CellClass::Cell_Occupier(
                &raw mut (*(unsafe {
                    DisplayClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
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
        'loop_: while ((lp) < (3)) {
            'for_body: {
                obj = (*(unsafe {
                    DisplayClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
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
                    60,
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
                    Buffer_To_Page_45(
                        0,
                        0,
                        3,
                        3,
                        (icon).cast_const(),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _IconStage_43)),
                    )
                });
                (unsafe {
                    let _scalex: i32 = (*this).ZoomFactor;
                    let _scaley: i32 = (*this).ZoomFactor;
                    GraphicViewPortClass::Scale_18(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _IconStage_43)),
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
        let mut xoff: i32 = 0_i32;
        let mut yoff: i32 = 0_i32;
        obj = (unsafe {
            CellClass::Cell_Occupier(
                &raw mut (*(unsafe {
                    DisplayClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                        cell,
                    )
                })),
            )
        });
        'loop_: while !(obj).is_null() {
            if (unsafe { ObjectClass::Is_Techno(&raw mut (*obj)) })
                && ((((*(obj as *mut TechnoClass)).Cloak as i32) != (CloakType_CLOAKED as i32))
                    || (unsafe {
                        HouseClass::Is_Ally(
                            &raw mut (*(*(obj as *mut TechnoClass)).House),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11)),
                        )
                    }))
            {
                'switch: {
                    match { (unsafe { ObjectClass::What_Am_I(&raw mut (*obj)) }) } {
                        __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                            {
                                let mut divisor: i32 = 86;
                                if (((*this).ZoomFactor) >= (3)) {
                                    xoff =
                                        ((unsafe { Coord_XLepton_46((*obj).Coord) }) / (divisor));
                                    yoff =
                                        ((unsafe { Coord_YLepton_47((*obj).Coord) }) / (divisor));
                                    if (((*this).ZoomFactor) >= (6)) {
                                        xoff <<= 1;
                                        yoff <<= 1;
                                    }
                                } else {
                                    xoff = 0;
                                    yoff = 0;
                                }
                                (unsafe {
                                    GraphicViewPortClass::Put_Pixel(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LogicPage_2,
                                        ))),
                                        ((x) + (xoff)),
                                        ((y) + (yoff)),
                                        (*(*(*(obj as *mut InfantryClass)).House).Class)
                                            .BrightColor,
                                    )
                                });
                            }
                            break 'switch;
                        }
                        __v if __v == (RTTIType_RTTI_UNIT as i32)
                            || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
                        {
                            (unsafe {
                                Fat_Put_Pixel_48(
                                    x,
                                    y,
                                    (*(*(*(obj as *mut UnitClass)).House).Class).BrightColor,
                                    size,
                                    &mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicPage_2,
                                    ))),
                                )
                            });
                            break 'switch;
                        }
                        _ => {}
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
                    Buffer_To_Page_45(
                        0,
                        0,
                        3,
                        3,
                        (icon).cast_const(),
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _IconStage_43)),
                    )
                });
                if (*otype).IsTiberium {
                    (unsafe {
                        let _scalex: i32 = size;
                        let _scaley: i32 = size;
                        GraphicViewPortClass::Scale_18(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut _IconStage_43,
                            )),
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
                            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingGreen_4))
                                [(0) as usize] as *mut u8) as *mut u8
                                as *mut libc::c_char),
                        )
                    });
                } else {
                    (unsafe {
                        let _scalex: i32 = size;
                        let _scaley: i32 = size;
                        GraphicViewPortClass::Scale_18(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut _IconStage_43,
                            )),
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
                            ((&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut FadingBrighten_3,
                            ))[(0) as usize] as *mut u8) as *mut u8
                                as *mut libc::c_char),
                        )
                    });
                }
            }
        }
    }
}
impl RadarClass {
    pub unsafe fn Zoom_Mode(this: *mut Self, mut cell: i32) {
        let mut map_c_width: i32 = 0_i32;
        let mut map_c_height: i32 = 0_i32;
        (*this).IsZoomed = (!((*this).IsZoomed != 0) as u32);
        (*this).BaseX = 0_u32;
        (*this).BaseY = 0_u32;
        if !((*this).IsZoomed != 0) {
            let mut xfactor: i32 = (((*this).RadIWidth) / ((*this).MapCellWidth));
            let mut yfactor: i32 = (((*this).RadIHeight) / ((*this).MapCellHeight));
            (*this).ZoomFactor = (if ((xfactor) < (yfactor)) {
                (xfactor)
            } else {
                (yfactor)
            });
            map_c_width = (*this).MapCellWidth;
            map_c_height = (*this).MapCellHeight;
        } else {
            (*this).ZoomFactor = 6;
            map_c_width = (((*this).RadIWidth) / ((*this).ZoomFactor));
            map_c_height = (((*this).RadIHeight) / ((*this).ZoomFactor));
        }
        map_c_width = (if ((map_c_width) < (62)) {
            (map_c_width)
        } else {
            (62)
        });
        map_c_height = (if ((map_c_height) < (62)) {
            (map_c_height)
        } else {
            (62)
        });
        let mut rem_x: i32 = (((*this).RadIWidth) - ((map_c_width) * ((*this).ZoomFactor)));
        let mut rem_y: i32 = (((*this).RadIHeight) - ((map_c_height) * ((*this).ZoomFactor)));
        (*this).BaseX = (((rem_x) / (2)) as u32);
        (*this).BaseY = (((rem_y) / (2)) as u32);
        (*this).RadarCellWidth = (map_c_width as u32);
        (*this).RadarCellHeight = (map_c_height as u32);
        (*this).RadarWidth = ((((*this).RadIWidth) - (rem_x)) as u32);
        (*this).RadarHeight = ((((*this).RadIWidth) - (rem_y)) as u32);
        (unsafe { RadarClass::Set_Radar_Position(this, cell) });
        (*this).IsToRedraw = (true as u32);
        (unsafe { DisplayClass::Flag_To_Redraw(this, false) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FullRedraw_42)) = true;
    }
}
impl RadarClass {
    pub unsafe fn Plot_Radar_Pixel(this: *mut Self, mut cell: i32) {
        if ((cell) == (-1_i32)) {
            cell = 1;
        }
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        if (!((*this).IsRadarActive != 0)) || ((cell as u32) > (((64) * (64)) as u32)) {
            return;
        }
        if (!(unsafe { DisplayClass::In_Radar(this, cell) }))
            || (!(unsafe { RadarClass::Cell_On_Radar(this, cell) }))
        {
            return;
        }
        x = ((((unsafe { Cell_X_36(cell) }) as u32).wrapping_sub((*this).RadarX)) as i32);
        y = ((((unsafe { Cell_Y_37(cell) }) as u32).wrapping_sub((*this).RadarY)) as i32);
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
            if ((*(unsafe { DisplayClass::operator_index(&raw mut (*this), cell) })).IsVisible)
                || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_17))
            {
                color = (unsafe { CellClass::Cell_Color(&raw mut (*cellptr), true) });
            } else {
                color = (ColorType_BLACK as i32);
            }
            if ((color) == (ColorType_TBLACK as i32)) {
                if (((*this).ZoomFactor) > (1)) {
                    let mut ptr: *const ::libc::c_void = std::ptr::null();
                    let mut offset: i32 = 0_i32;
                    let mut icon: i32 = 0_i32;
                    if (((*cellptr).TType) != (TemplateType_TEMPLATE_NONE as i32)) {
                        ptr = (unsafe {
                            TemplateTypeClass::Get_Image_Data(
                                &raw mut (*(unsafe {
                                    TemplateTypeClass::As_Reference((*cellptr).TType)
                                })),
                            )
                        });
                        icon = (*cellptr).TIcon;
                    } else {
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
                    (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut offset as *mut i32) as *const ::libc::c_void);
                        let _size: usize = ::std::mem::size_of::<i32>();
                        Mem_Copy_10(
                            (unsafe { Add_Long_To_Pointer_9((ptr as *mut ::libc::c_void), 28) }),
                            _source,
                            _size,
                        )
                    });
                    (unsafe {
                        let _dest: *mut ::libc::c_void = (unsafe {
                            Add_Long_To_Pointer_9((ptr as *mut ::libc::c_void), ((offset) + (icon)))
                        });
                        let _source: *const ::libc::c_void =
                            ((&mut icon as *mut i32) as *const ::libc::c_void);
                        Mem_Copy_10(_dest, _source, ::std::mem::size_of::<libc::c_char>())
                    });
                    icon &= 255;
                    (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut offset as *mut i32) as *const ::libc::c_void);
                        let _size: usize = ::std::mem::size_of::<i32>();
                        Mem_Copy_10(
                            (unsafe { Add_Long_To_Pointer_9((ptr as *mut ::libc::c_void), 12) }),
                            _source,
                            _size,
                        )
                    });
                    ptr = (unsafe {
                        Add_Long_To_Pointer_9(
                            (ptr as *mut ::libc::c_void),
                            ((offset) + ((icon) * ((24) * (24)))),
                        )
                    })
                    .cast_const();
                    let mut data: *mut u8 = (ptr as *mut u8);
                    (unsafe {
                        Buffer_To_Page_45(
                            0,
                            0,
                            24,
                            24,
                            (data).cast_const(),
                            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _TileStage_44)),
                        )
                    });
                    (unsafe {
                        let _scalex: i32 = (*this).ZoomFactor;
                        let _scaley: i32 = (*this).ZoomFactor;
                        GraphicViewPortClass::Scale_17(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut _TileStage_44,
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
                    if ((unsafe {
                        GraphicViewPortClass::Lock(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            Fat_Put_Pixel_48(
                                x,
                                y,
                                (unsafe { CellClass::Cell_Color(&raw mut (*cellptr), false) }),
                                (*this).ZoomFactor,
                                &mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                            )
                        });
                        (unsafe {
                            GraphicViewPortClass::Unlock(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
                                ))),
                            )
                        });
                    }
                }
            } else {
                if ((unsafe {
                    GraphicViewPortClass::Lock(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                    )
                }) != 0)
                {
                    (unsafe {
                        Fat_Put_Pixel_48(
                            x,
                            y,
                            color,
                            (*this).ZoomFactor,
                            &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Unlock(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
                        )
                    });
                }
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
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive))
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
        this: *mut Self,
        ptr_x: *mut i32,
        ptr_y: *mut i32,
        mut change: bool,
    ) -> i32 {
        let mut x: i32 = (*ptr_x);
        let mut y: i32 = (*ptr_y);
        if (!((*this).IsRadarActive != 0))
            || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive))
        {
            return (0);
        }
        x -= (((*this).RadX) + ((*this).RadOffX));
        y -= (((*this).RadY) + ((*this).RadOffY));
        if ((x) < ((*this).RadIWidth)) && ((y) < ((*this).RadIHeight)) {
            x = ((x as u32).wrapping_sub((*this).BaseX)) as i32;
            y = ((y as u32).wrapping_sub((*this).BaseY)) as i32;
            if ((x as u32) < ((*this).RadarWidth)) && ((y as u32) < ((*this).RadarHeight)) {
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
    unsafe fn Click_Cell_Calc(&mut self, x: i32, y: i32) -> i32 {
        let result: i32 = (unsafe {
            RadarClass::Click_In_Radar((self as *mut RadarClass), &mut x, &mut y, true)
        });
        'switch: {
            match { result } {
                __v if __v == 1 => {
                    return (unsafe { XY_Cell_39(x, y) });
                }
                __v if __v == -1_i32 => {
                    return (-1_i32);
                }
                _ => {}
            }
        };
        return (unsafe {
            DisplayClass::Click_Cell_Calc((self as *mut RadarClass).cast_const(), x, y)
        });
    }
}
impl RadarClass {
    unsafe fn Map_Cell(&mut self, cell: i32, house: *mut HouseClass, and_for_allies: bool) -> bool {
        if (unsafe {
            DisplayClass::Map_Cell_10((self as *mut RadarClass), cell, house, and_for_allies)
        }) {
            (unsafe { RadarClass::Radar_Pixel((self as *mut RadarClass), cell) });
            return (true);
        }
        return (false);
    }
}
impl RadarClass {
    pub unsafe fn Cursor_Cell(this: *mut Self, mut cell: i32, mut value: i32) {
        let mut temp: i32 = ((*(unsafe { DisplayClass::operator_index(&raw mut (*this), cell) }))
            .IsRadarCursor as i32);
        if (unsafe { DisplayClass::In_Radar(this, cell) }) && ((temp) != (value)) {
            (*(unsafe { DisplayClass::operator_index(&raw mut (*this), cell) })).IsRadarCursor =
                (value != 0);
            if ((value) == (0)) {
                (unsafe { RadarClass::Plot_Radar_Pixel(this, cell) });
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
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_39(x, y1) }), value)
                    });
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_39(x, y2) }), value)
                    });
                    x = ((x2) - (lp));
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_39(x, y1) }), value)
                    });
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_39(x, y2) }), value)
                    });
                    y = ((y1) + (lp));
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_39(x1, y) }), value)
                    });
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_39(x2, y) }), value)
                    });
                    y = ((y2) - (lp));
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_39(x1, y) }), value)
                    });
                    (unsafe {
                        RadarClass::Cursor_Cell(this, (unsafe { XY_Cell_39(x2, y) }), value)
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
    pub unsafe fn Radar_Cursor(this: *mut Self, mut forced: i32) {
        let mut oldpage: *mut GraphicViewPortClass = std::ptr::null_mut();
        let mut x1: i32 = 0_i32;
        let mut y1: i32 = 0_i32;
        let mut x2: i32 = 0_i32;
        let mut y2: i32 = 0_i32;
        let mut tac_cell: i32 = (unsafe { Coord_Cell_41((*this).TacticalCoord) });
        let mut tac_cell_x: i32 = (unsafe { Cell_X_36(tac_cell) });
        let mut tac_cell_y: i32 = (unsafe { Cell_Y_37(tac_cell) });
        let mut barlen: i32 = 6;
        if ((((tac_cell) != (-1_i32))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut _last_pos_49)) == (tac_cell)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_50))
                == ((*this).SpecialRadarFrame as i32)))
            && (!(forced != 0))
        {
            return;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut _last_pos_49)) != (-1_i32)) {
            let mut last_cell_x: i32 = (unsafe {
                Cell_X_36((*std::cell::LazyCell::force_mut(&mut *&raw mut _last_pos_49)))
            });
            let mut last_cell_y: i32 = (unsafe {
                Cell_Y_37((*std::cell::LazyCell::force_mut(&mut *&raw mut _last_pos_49)))
            });
            (unsafe {
                RadarClass::Cell_XY_To_Radar_Pixel(this, last_cell_x, last_cell_y, &mut x1, &mut y1)
            });
            (unsafe {
                let _cellx: i32 =
                    ((last_cell_x) + (unsafe { Lepton_To_Cell_38((*this).TacLeptonWidth) }));
                let _celly: i32 =
                    ((last_cell_y) + (unsafe { Lepton_To_Cell_38((*this).TacLeptonHeight) }));
                RadarClass::Cell_XY_To_Radar_Pixel(this, _cellx, _celly, &mut x2, &mut y2)
            });
            x2.postfix_dec();
            y2.postfix_dec();
            x1 -= (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_50));
            y1 -= (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_50));
            x2 += (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_50));
            y2 += (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_50));
            (unsafe { RadarClass::Mark_Radar(this, x1, y1, x2, y2, 0, barlen) });
        }
        (unsafe {
            RadarClass::Cell_XY_To_Radar_Pixel(this, tac_cell_x, tac_cell_y, &mut x1, &mut y1)
        });
        (unsafe {
            let _cellx: i32 =
                ((tac_cell_x) + (unsafe { Lepton_To_Cell_38((*this).TacLeptonWidth) }));
            let _celly: i32 =
                ((tac_cell_y) + (unsafe { Lepton_To_Cell_38((*this).TacLeptonHeight) }));
            RadarClass::Cell_XY_To_Radar_Pixel(this, _cellx, _celly, &mut x2, &mut y2)
        });
        x2.postfix_dec();
        y2.postfix_dec();
        x1 -= ((*this).SpecialRadarFrame as i32);
        y1 -= ((*this).SpecialRadarFrame as i32);
        x2 += ((*this).SpecialRadarFrame as i32);
        y2 += ((*this).SpecialRadarFrame as i32);
        (unsafe { RadarClass::Mark_Radar(this, x1, y1, x2, y2, 1, barlen) });
        oldpage = (unsafe {
            Set_Logic_Page_51(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)))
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
        (unsafe { Set_Logic_Page_52(oldpage) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_pos_49)) = tac_cell;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_frame_50)) =
            ((*this).SpecialRadarFrame as i32);
        (*this).RadarCursorRedraw = 0_u32;
    }
}
static mut _last_pos_49: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { -1_i32 });
static mut _last_frame_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
impl RadarClass {
    pub unsafe fn Radar_Anim(this: *mut Self) {
        if ((*this).IsPlayerNames != 0) {
            return;
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive) {
            return;
        }
        let mut oldpage: *mut GraphicViewPortClass = (unsafe {
            Set_Logic_Page_51(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)))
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
            Draw_Box_53(_x, _y, _w, _h, 1, true)
        });
        (unsafe { GraphicViewPortClass::Clear(&raw mut draw_window) });
        (unsafe {
            let _frame: i32 = ((*this).RadarAnimFrame as i32);
            let _x: i32 = (*this).RadX;
            let _y: i32 = (((*this).RadY) + (1));
            CC_Draw_Shape_54(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarAnim_31)),
                _frame,
                _x,
                _y,
                0,
                0,
            )
        });
        (unsafe { DisplayClass::Flag_To_Redraw(this, false) });
        (unsafe { Set_Logic_Page_52(oldpage) });
    }
}
impl RadarClass {
    unsafe fn AI(&mut self, input: *mut i32, x: i32, y: i32) {
        if ((self.IsRadarActive != 0)
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive))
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
                if ((self.RadarAnimFrame as i32)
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
                if ((self.RadarAnimFrame as i32)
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
            if ((self.RadarAnimFrame as i32)
                == (RadarClass_RadarClassEnums_MAX_RADAR_FRAMES as i32))
            {
                self.IsRadarDeactivating = (false as u32);
            } else {
                self.IsToRedraw = (true as u32);
                (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
            }
        }
        (unsafe { DisplayClass::AI((self as *mut RadarClass), input, x, y) });
    }
}
impl RadarClass_TacticalClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        let cell: i32 = 0_i32;
        let x: i32 = 0_i32;
        let y: i32 = 0_i32;
        let cellx: i32 = 0_i32;
        let celly: i32 = 0_i32;
        let shadow: bool = false;
        let object: *mut ObjectClass = std::ptr::null_mut();
        let action: ActionType = ActionType_ACTION_NONE;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive {
            (unsafe {
                MapClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                    0,
                )
            });
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsRadarActive != 0) {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive {
                (unsafe {
                    MapClass::Override_Mouse_Shape_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                        (MouseType_MOUSE_NORMAL as i32),
                        true,
                    )
                });
            }
            return ((false) as i32);
        }
        if ((unsafe {
            RadarClass::Is_Player_Names(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            )
        }) != 0)
        {
            (unsafe { GadgetClass::Action((self as *mut RadarClass_TacticalClass), 0_u32, key) });
            return ((true) as i32);
        }
        if (((flags) & (((((1) | (4)) | (16)) | (64)) as u32)) != 0) {
            x = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_8))).MouseQX;
            y = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_8))).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_34() });
            y = (unsafe { Get_Mouse_Y_35() });
        }
        let result: i32 = (unsafe {
            RadarClass::Click_In_Radar(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                &mut x,
                &mut y,
                false,
            )
        });
        if ((result) == (1)) {
            cell = (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).Click_Cell_Calc(x, y)
            });
            if ((cell) != (-1_i32)) {
                shadow = ((!(unsafe {
                    CellClass::Is_Visible(
                        &raw mut (*(unsafe {
                            DisplayClass::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                                cell,
                            )
                        })),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11)),
                    )
                })) && (!(*std::cell::LazyCell::force_mut(
                    &mut *&raw mut Debug_Unshroud_17,
                ))));
                cellx = 12;
                celly = 12;
                if !(shadow) {
                    object = (unsafe {
                        DisplayClass::Cell_Object(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                            cell,
                            &mut cellx,
                            &mut celly,
                        )
                    });
                }
                if ((unsafe {
                    SelectedListClass::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_14)),
                    )
                }) != 0)
                {
                    if !(object).is_null() {
                        action = (unsafe {
                            ObjectClass::What_Action_5(
                                &raw mut (*(unsafe {
                                    SelectedListClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_14,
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
                                            &mut *&raw mut CurrentObject_14,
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                            )
                        });
                    }
                    if (((flags) & (8_u32)) != 0) {
                        (unsafe {
                            MapClass::Mouse_Left_Up_7(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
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
                            !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsZoomed
                                != 0);
                        MapClass::Set_Default_Mouse(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                            (MouseType_MOUSE_RADAR_CURSOR as i32),
                            _zoomed,
                        )
                    });
                    if (((flags) & (1_u32)) != 0) {
                        cell = (unsafe {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                .Click_Cell_Calc(x, y)
                        });
                        if ((cell) != (-1_i32)) {
                            let cellx: i32 = (unsafe { Cell_X_36(cell) });
                            let celly: i32 = (unsafe { Cell_Y_37(cell) });
                            cellx -= ((unsafe {
                                Lepton_To_Cell_38(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                        .TacLeptonWidth,
                                )
                            }) / (2));
                            cellx = (if ((cellx)
                                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                    .MapCellX))
                            {
                                (cellx)
                            } else {
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).MapCellX)
                            });
                            celly -= ((unsafe {
                                Lepton_To_Cell_38(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                        .TacLeptonHeight,
                                )
                            }) / (2));
                            celly = (if ((celly)
                                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                    .MapCellY))
                            {
                                (celly)
                            } else {
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).MapCellY)
                            });
                            cell = (unsafe { XY_Cell_39(cellx, celly) });
                            shadow = ((!(unsafe {
                                CellClass::Is_Visible(
                                    &raw mut (*(unsafe {
                                        DisplayClass::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_33,
                                            )),
                                            cell,
                                        )
                                    })),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11)),
                                )
                            })) && (!(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Debug_Unshroud_17,
                            ))));
                            (unsafe {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                    .Set_Tactical_Position((unsafe { Cell_Coord_40(cell) }))
                            });
                            cell = (unsafe {
                                Coord_Cell_41(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                        .DesiredTacticalCoord,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsToRedraw =
                                (true as u32);
                            (unsafe {
                                DisplayClass::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_33,
                                    )),
                                    true,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                .SpecialRadarFrame = 4_u32;
                        }
                    }
                    if (((flags) & (16_u32)) != 0) {
                        (unsafe {
                            RadarClass::Zoom_Mode(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                    (MouseType_MOUSE_NORMAL as i32),
                    true,
                )
            });
        }
        (unsafe { GadgetClass::Action((self as *mut RadarClass_TacticalClass), 0_u32, key) });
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
            oldx = ((unsafe { Cell_X_36(cell) }) - ((*this).MapCellX));
            oldy = ((unsafe { Cell_Y_37(cell) }) - ((*this).MapCellY));
        } else {
            oldx = 0;
            oldy = 0;
        }
        (unsafe {
            let _w: i32 = ((*this).RadarCellWidth as i32);
            let _h: i32 = ((*this).RadarCellHeight as i32);
            let _maxw: i32 = (*this).MapCellWidth;
            let _maxh: i32 = (*this).MapCellHeight;
            Confine_Rect_55(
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
        newcell = (unsafe { XY_Cell_39(newx, newy) });
        if (((*this).RadarCell) != (newcell as u32)) {
            let mut forced: i32 = 0;
            let mut xmod: i32 = newx;
            let mut ymod: i32 = newy;
            let mut radx: i32 = ((unsafe { Cell_X_36(((*this).RadarCell as i32)) }) - (xmod));
            let mut rady: i32 = ((unsafe { Cell_Y_37(((*this).RadarCell as i32)) }) - (ymod));
            (*this).RadarX = (newx as u32);
            (*this).RadarY = (newy as u32);
            (*this).RadarCell = (newcell as u32);
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsRadarActive != 0)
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
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlappedVideoBlits_23))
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
                                        let mut y: u32 = 0_u32;
                                        'loop_: while ((y) < ((*this).RadarCellHeight)) {
                                            'for_body: {
                                                (unsafe {
                                                    RadarClass::Radar_Pixel(
                                                        this,
                                                        (unsafe {
                                                            XY_Cell_39(
                                                                ((newx) + (x)),
                                                                (((newy as u32).wrapping_add(y))
                                                                    as i32),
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
                                        let mut x: u32 = 0_u32;
                                        'loop_: while ((x) < ((*this).RadarCellWidth)) {
                                            'for_body: {
                                                (unsafe {
                                                    RadarClass::Radar_Pixel(
                                                        this,
                                                        (unsafe {
                                                            XY_Cell_39(
                                                                (((newx as u32).wrapping_add(x))
                                                                    as i32),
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FullRedraw_42)) = (forced != 0);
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
            RadarClass::Set_Radar_Position((self as *mut RadarClass), (unsafe { XY_Cell_39(x, y) }))
        });
        (unsafe { DisplayClass::Set_Map_Dimensions((self as *mut RadarClass), x, y, w, h) });
    }
}
impl RadarClass {
    unsafe fn Set_Tactical_Position(&mut self, coord: u32) {
        (unsafe { DisplayClass::Set_Tactical_Position((self as *mut RadarClass), coord) });
        (unsafe {
            let _cell: i32 = (unsafe { Coord_Cell_41(self.DesiredTacticalCoord) });
            RadarClass::Set_Radar_Position((self as *mut RadarClass), _cell)
        });
    }
}
impl RadarClass {
    pub unsafe fn Cell_On_Radar(this: *mut Self, mut cell: i32) -> bool {
        if ((cell as u32) > (((64) * (64)) as u32)) {
            return (false);
        }
        let mut x: i32 =
            ((((unsafe { Cell_X_36(cell) }) as u32).wrapping_sub((*this).RadarX)) as i32);
        let mut y: i32 =
            ((((unsafe { Cell_Y_37(cell) }) as u32).wrapping_sub((*this).RadarY)) as i32);
        return (!(((x as u32) >= ((*this).RadarCellWidth))
            || ((y as u32) >= ((*this).RadarCellHeight))));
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
    pub unsafe fn Draw_Names(this: *mut Self) {
        let mut c_idx: i32 = 0_i32;
        let mut house: i32 = 0_i32;
        let mut ptr: *mut HouseClass = std::ptr::null_mut();
        let mut y: i32 = 0_i32;
        let mut txt: [libc::c_char; 40] = [(0 as libc::c_char); 40];
        let mut id: u8 = 0_u8;
        let mut i: i32 = 0_i32;
        let mut h: i32 = 0_i32;
        let mut kills: i32 = 0_i32;
        let mut color: i32 = 0_i32;
        let mut style: i32 = 0_i32;
        let mut factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive) {
            return;
        }
        (unsafe {
            let _x: i32 = (*this).RadX;
            let _y: i32 = (((*this).RadY) + (1));
            CC_Draw_Shape_54(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarAnim_31)),
                (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32),
                _x,
                _y,
                0,
                0,
            )
        });
        (unsafe {
            let _x1: i32 = (((*this).RadX) + ((*this).RadOffX));
            let _y1: i32 = (((*this).RadY) + ((*this).RadOffY));
            let _x2: i32 = (((((*this).RadX) + ((*this).RadOffX)) + ((*this).RadIWidth)) - (1));
            let _y2: i32 = (((((*this).RadY) + ((*this).RadOffY)) + ((*this).RadIHeight)) - (1));
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                _x1,
                _y1,
                _x2,
                _y2,
                (ColorType_BLACK as i32),
            )
        });
        y = (((*this).RadY) + ((*this).RadOffY));
        (unsafe {
            Fancy_Text_Print_56(
                260,
                (((*this).RadX) + ((*this).RadOffX)),
                y,
                (ColorType_LTGREY as i32),
                (ColorType_TBLACK as i32),
                (((6) | (16384)) | (16)),
            )
        });
        (unsafe {
            Fancy_Text_Print_56(
                298,
                (((((*this).RadX) + ((*this).RadOffX)) + ((*this).RadIWidth)) - (2)),
                y,
                (ColorType_LTGREY as i32),
                (ColorType_TBLACK as i32),
                ((((512) | (6)) | (16)) | (16384)),
            )
        });
        y += (((6) * (factor)) + (1));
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
        y += ((2) * (factor));
        house = 3;
        'loop_: while ((house)
            < ((3) + (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_18))))
        {
            'for_body: {
                ptr = (unsafe { HouseClass::As_Pointer(house) });
                if !(!(ptr).is_null()) {
                    break 'for_body;
                }
                c_idx = (*ptr).RemapColor;
                if (*ptr).IsDefeated {
                    color = (ColorType_GREY as i32);
                    style = (((6) | (16)) | (16384));
                } else {
                    color = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_19))
                        [(c_idx) as usize];
                    style = (((6) | (16384)) | (16));
                }
                txt[(0) as usize] = (0 as libc::c_char);
                if !((*ptr).IsHuman) {
                    (unsafe {
                        sprintf_57(
                            txt.as_mut_ptr(),
                            c"%s".as_ptr(),
                            Box::new([(unsafe { Text_String_58(294) }).into()]),
                        )
                    });
                } else {
                    id = (unsafe { Build_MPlayerID_59(c_idx, (*ptr).ActLike) });
                    i = 0;
                    'loop_: while ((i)
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_20)))
                    {
                        'for_body: {
                            if ((id as i32)
                                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_21))
                                    [(i) as usize] as i32))
                            {
                                (unsafe {
                                    sprintf_57(
                                        txt.as_mut_ptr(),
                                        c"%s".as_ptr(),
                                        Box::new([((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut MPlayerNames_22,
                                        ))[(i) as usize]
                                            .as_mut_ptr())
                                        .into()]),
                                    )
                                });
                                break 'loop_;
                            }
                        }
                        i.postfix_inc();
                    }
                }
                if (libc::strlen((txt.as_mut_ptr()).cast_const()) != 0) {
                    if ((libc::strlen((txt.as_mut_ptr()).cast_const())) > (9_usize)) {
                        txt[(9) as usize] = ('.' as libc::c_char);
                        txt[(10) as usize] = ('\0' as libc::c_char);
                    }
                    (unsafe {
                        Fancy_Text_Print_60(
                            (txt.as_mut_ptr()).cast_const(),
                            (((*this).RadX) + ((*this).RadOffX)),
                            y,
                            color,
                            (ColorType_BLACK as i32),
                            style,
                        )
                    });
                    kills = 0;
                    h = 0;
                    'loop_: while ((h) < (7)) {
                        'for_body: {
                            kills += (*ptr).UnitsKilled[(h) as usize];
                            kills += (*ptr).BuildingsKilled[(h) as usize];
                        }
                        h.postfix_inc();
                    }
                    (unsafe {
                        sprintf_57(
                            txt.as_mut_ptr(),
                            c"%2d".as_ptr(),
                            Box::new([(kills).into()]),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_60(
                            (txt.as_mut_ptr()).cast_const(),
                            (((((*this).RadX) + ((*this).RadOffX)) + ((*this).RadIWidth)) - (2)),
                            y,
                            color,
                            (ColorType_BLACK as i32),
                            ((style) | (512)),
                        )
                    });
                    y += (((6) * (factor)) + (1));
                }
            }
            house.postfix_inc();
        }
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_NextBufferId_61)).postfix_inc(),
        );
        (&raw mut (*this).XPos).write(0);
        (&raw mut (*this).YPos).write(0);
        (&raw mut (*this).BackWidth).write(0);
        (unsafe { CNC_Ensure_62(this) });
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_NextBufferId_61)).postfix_inc(),
        );
        (&raw mut (*this).XPos).write(x);
        (&raw mut (*this).YPos).write(y);
        (&raw mut (*this).BackWidth).write(0);
        let mut base: *mut GraphicBufferClass = (buffer as *mut GraphicBufferClass);
        if !(base).is_null() {
            (unsafe { CNC_Ensure_62(base) });
            (*this).Pixels = (*base).Pixels;
            (*this).BackWidth = (*base).Width;
        } else {
            (unsafe { CNC_Ensure_62(this) });
        }
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(640);
        (&raw mut (*this).Height).write(400);
        (&raw mut (*this).Pixels).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_ID).write(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_NextBufferId_61)).postfix_inc(),
        );
        (&raw mut (*this).XPos).write(0);
        (&raw mut (*this).YPos).write(0);
        (&raw mut (*this).BackWidth).write(0);
        (unsafe { CNC_Ensure_62(this) });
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
        (&raw mut (*this).Cloak).write(CloakType_UNCLOAKED);
        (&raw mut (*this).House).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
        (&raw mut (*this).IsVisible).write(false);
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
        (&raw mut (*this).House).write(7);
        (&raw mut (*this).BrightColor).write(0);
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).ActLike).write(7);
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
        (&raw mut (*this).UnitsKilled).write([0_i32; 7]);
        (&raw mut (*this).BuildingsKilled).write([0_i32; 7]);
        (&raw mut (*this).AllyMask).write(0);
        let mut i: i32 = 0_i32;
        (*this).IniName[(0) as usize] = (0 as libc::c_char);
        i = 0;
        'loop_: while ((i) < (7)) {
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
pub static mut CNC_Record_63: std::cell::LazyCell<CNC_Radar_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Radar_Record>::default() });
pub static mut CNC_NextBufferId_61: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_MouseX_64: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_MouseY_65: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_LogicXPos_66: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_LogicYPos_67: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_DisplayMapResult_68: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut CNC_ScriptedCellObject_69: std::cell::LazyCell<*mut ObjectClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn CNC_Hash_70(mut text: *const libc::c_char) -> i32 {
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
pub unsafe fn CNC_Rec_71(
    mut code: i32,
    mut a: i32,
    mut b: i32,
    mut c: i32,
    mut d: i32,
    mut e: i32,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_63)).EventsCount) < (8192)) {
        let mut ev: *mut CNC_Radar_Event =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_63)).Events
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_63)).EventsCount)
                    as usize] as *mut CNC_Radar_Event);
        (*ev).Code = code;
        (*ev).A = a;
        (*ev).B = b;
        (*ev).C = c;
        (*ev).D = d;
        (*ev).E = e;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_63))
            .EventsCount
            .postfix_inc();
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_63))
            .Overflow
            .postfix_inc();
    }
}
pub unsafe fn CNC_Ensure_62(mut page: *mut GraphicViewPortClass) {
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
            CNC_Rec_71(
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
        (unsafe { CNC_Ensure_62(this) });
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
pub unsafe fn CNC_PutRaw_72(
    mut page: *mut GraphicViewPortClass,
    mut x: i32,
    mut y: i32,
    mut color: i32,
) {
    (unsafe { CNC_Ensure_62(page) });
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
            CNC_Rec_71(
                (CNC_Radar_EventCode_EV_PutPixel as i32),
                (*this).CNC_ID,
                x,
                y,
                color,
                0,
            )
        });
        (unsafe { CNC_PutRaw_72(this, x, y, color) });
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
            CNC_Rec_71(
                (CNC_Radar_EventCode_EV_FillRect as i32),
                (*this).CNC_ID,
                x1,
                y1,
                x2,
                y2,
            )
        });
        (unsafe { CNC_Rec_71((CNC_Radar_EventCode_EV_PutPixel as i32), color, 0, 0, 0, 0) });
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
                        (unsafe { CNC_PutRaw_72(this, x, y, color) });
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
            CNC_Rec_71(
                (CNC_Radar_EventCode_EV_DrawLine as i32),
                x1,
                y1,
                x2,
                y2,
                color,
            )
        });
        'loop_: while true {
            (unsafe { CNC_PutRaw_72(this, x, y, color) });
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
            CNC_Rec_71(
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
        (unsafe { CNC_Ensure_62(this) });
        (unsafe {
            let _a: i32 = (*this).CNC_ID;
            let _b: i32 = (*this).Width;
            let _c: i32 = (*this).Height;
            CNC_Rec_71((CNC_Radar_EventCode_EV_Clear as i32), _a, _b, _c, 0, 0)
        });
        if (((*this).BackWidth) > (0)) {
            y = 0;
            'loop_: while ((y) < ((*this).Height)) {
                'for_body: {
                    x = 0;
                    'loop_: while ((x) < ((*this).Width)) {
                        'for_body: {
                            (unsafe { CNC_PutRaw_72(this, x, y, 0) });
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
        (unsafe { CNC_Ensure_62(this) });
        (unsafe { CNC_Ensure_62((dest)) });
        (unsafe {
            let _a: i32 = (*this).CNC_ID;
            let _b: i32 = (*dest).CNC_ID;
            CNC_Rec_71((CNC_Radar_EventCode_EV_Blit as i32), _a, _b, sx, sy, dx)
        });
        (unsafe { CNC_Rec_71((CNC_Radar_EventCode_EV_BlitWhole as i32), dy, w, h, 0, 0) });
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
pub unsafe fn CNC_TableClass_73(mut table: *mut libc::c_char) -> i32 {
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
        == ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingShade_5))[(0) as usize]
            as *mut u8) as *mut u8 as *mut libc::c_char))
    {
        return 2;
    }
    if ((table)
        == ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingYellow_6))[(0) as usize]
            as *mut u8) as *mut u8 as *mut libc::c_char))
    {
        return 3;
    }
    return 9;
}
pub unsafe fn CNC_ScaleImpl_74(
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
    (unsafe { CNC_Ensure_62(page) });
    (unsafe { CNC_Ensure_62((dest)) });
    (unsafe {
        CNC_Rec_71(
            (CNC_Radar_EventCode_EV_Scale as i32),
            ((((*page).Width) * (1000)) + ((*page).Height)),
            (*dest).CNC_ID,
            dx,
            dy,
            w,
        )
    });
    (unsafe {
        CNC_Rec_71(
            (CNC_Radar_EventCode_EV_BlitWhole as i32),
            h,
            scalex,
            scaley,
            (unsafe { CNC_TableClass_73(table) }),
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
            CNC_ScaleImpl_74(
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
        (unsafe { CNC_ScaleImpl_74(this, dest, sx, sy, dx, dy, w, h, scalex, scaley, table) });
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Lock(this: *mut Self) -> i32 {
        (unsafe { CNC_Ensure_62(this) });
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
        (unsafe { CNC_Ensure_62(this) });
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
pub unsafe fn Set_Logic_Page_51(page: *mut GraphicBufferClass) -> *mut GraphicViewPortClass {
    let mut prev: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2));
    (unsafe {
        let _a: i32 = (*page).CNC_ID;
        let _b: i32 = if !(prev).is_null() {
            (*prev).CNC_ID
        } else {
            -1_i32
        };
        CNC_Rec_71(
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
pub unsafe fn Set_Logic_Page_52(mut page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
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
        CNC_Rec_71(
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
pub unsafe fn Draw_Box_53(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: i32,
    mut flag: bool,
) {
    (unsafe {
        CNC_Rec_71(
            (CNC_Radar_EventCode_EV_DrawRect as i32),
            x,
            y,
            w,
            h,
            ((style) + (if flag { 1000 } else { 0 })),
        )
    });
}
pub unsafe fn Buffer_To_Page_45(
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
    (unsafe { CNC_Ensure_62((dest)) });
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
        CNC_Rec_71(
            (CNC_Radar_EventCode_EV_BufferToPage as i32),
            0,
            sx,
            sy,
            (((hash) & (2147483647_u32)) as i32),
            ((w) + ((h) << (16))),
        )
    });
}
pub unsafe fn CC_Draw_Shape_54(
    mut shape: *const ::libc::c_void,
    mut frame: i32,
    mut x: i32,
    mut y: i32,
    mut window: i32,
    mut flags: i32,
) {
    (unsafe {
        CNC_Rec_71(
            (CNC_Radar_EventCode_EV_CCDrawShape as i32),
            if !(shape).is_null() { 1 } else { 0 },
            frame,
            x,
            y,
            ((window) + ((flags) << (8))),
        )
    });
}
pub unsafe fn Text_String_58(mut id: i32) -> *const libc::c_char {
    (unsafe {
        sprintf_57(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_75)).as_mut_ptr(),
            c"T%d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_75)).as_mut_ptr()).cast_const();
}
static mut buffer_75: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
pub unsafe fn itoa_76(mut value: i32, mut buffer: *mut libc::c_char, mut radix: i32) -> i32 {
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
pub static mut FadingGreen_4: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut FadingShade_5: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut FadingYellow_6: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut Debug_Unshroud_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut OverlappedVideoBlits_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut CNC_KeyboardObject_77: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { <KeyboardClass>::default() });
pub static mut Keyboard_7: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyboardObject_77))
            as *mut KeyboardClass)
    });
pub static mut _Kbd_8: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_KeyboardObject_77))
            as *mut KeyboardClass)
    });
pub unsafe fn Get_Mouse_X_34() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseX_64));
}
pub unsafe fn Get_Mouse_Y_35() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseY_65));
}
pub unsafe fn XY_Cell_39(mut x: i32, mut y: i32) -> i32 {
    return ((((x) & (63)) | (((y) & (63)) << (6))) as i32);
}
pub unsafe fn Cell_X_36(mut cell: i32) -> i32 {
    return ((cell) & (63));
}
pub unsafe fn Cell_Y_37(mut cell: i32) -> i32 {
    return (((cell) >> (6)) & (63));
}
pub unsafe fn Coord_Cell_41(mut coord: u32) -> i32 {
    return (unsafe {
        let _x: i32 = ((((coord) >> (8)) & (255_u32)) as i32);
        let _y: i32 = ((((coord) >> (24)) & (255_u32)) as i32);
        XY_Cell_39(_x, _y)
    });
}
pub unsafe fn Cell_Coord_40(mut cell: i32) -> u32 {
    let mut x: u32 = ((((unsafe { Cell_X_36(cell) }) << (8)) | ((256) / (2))) as u32);
    let mut y: u32 = ((((unsafe { Cell_Y_37(cell) }) << (8)) | ((256) / (2))) as u32);
    return (((x) | ((y) << (16))) as u32);
}
pub unsafe fn XY_Coord_78(mut xlepton: i32, mut ylepton: i32) -> u32 {
    return ((((xlepton as u32) & (65535_u32)) | (((ylepton as u32) & (65535_u32)) << (16)))
        as u32);
}
pub unsafe fn Coord_XLepton_46(mut coord: u32) -> i32 {
    return (((coord) & (255_u32)) as i32);
}
pub unsafe fn Coord_YLepton_47(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (255_u32)) as i32);
}
pub unsafe fn Coord_XCell_79(mut coord: u32) -> i32 {
    return ((((coord) >> (8)) & (255_u32)) as i32);
}
pub unsafe fn Coord_YCell_80(mut coord: u32) -> i32 {
    return ((((coord) >> (24)) & (255_u32)) as i32);
}
pub unsafe fn Lepton_To_Cell_38(mut lepton: i32) -> i32 {
    let mut value: u32 = ((lepton as u16) as u32);
    let mut cell: i32 = ((((value) >> (8)) & (255_u32)) as i32);
    if (((value) & (255_u32)) >= (((256) / (2)) as u32)) {
        cell.postfix_inc();
    }
    return cell;
}
pub unsafe fn Lepton_To_Pixel_81(mut lepton: i32) -> i32 {
    let mut value: i32 = (((lepton as u16) as i16) as i32);
    return (((((value) * (24)) + ((256) / (2)))
        - (if ((value) < (0)) { ((256) - (1)) } else { 0 }))
        / (256));
}
pub unsafe fn Pixel_To_Lepton_82(mut pixel: i32) -> i32 {
    return (((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((24) - (1)) } else { 0 }))
        / (24));
}
pub unsafe fn Coord_Add_83(mut a: u32, mut b: u32) -> u32 {
    let mut x: u32 = (((((((a) & (65535_u32)) as i16) as i32)
        + ((((b) & (65535_u32)) as i16) as i32)) as u16) as u32);
    let mut y: u32 = ((((((((a) >> (16)) & (65535_u32)) as i16) as i32)
        + (((((b) >> (16)) & (65535_u32)) as i16) as i32)) as u16) as u32);
    return (((x) | ((y) << (16))) as u32);
}
pub unsafe fn Confine_Rect_55(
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
pub static mut CNC_Icons_84: std::cell::LazyCell<[[u8; 256]; 8]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 256]; 8] });
pub static mut CNC_TileIcons_85: std::cell::LazyCell<[[u8; 147456]; 4]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 147456]; 4] });
pub unsafe fn CNC_IconPtr_86(mut id: i32) -> *mut u8 {
    if ((id) < (0)) || ((id) >= (8)) {
        return std::ptr::null_mut();
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Icons_84))[(id) as usize]
        .as_mut_ptr();
}
impl TerrainClass {
    pub unsafe fn Radar_Icon(this: *mut Self, mut cell: i32) -> *mut u8 {
        return (unsafe { CNC_IconPtr_86((*this).IconId) });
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
    pub unsafe fn Is_Visible(this: *mut Self, mut house: *mut HouseClass) -> bool {
        return (*this).IsVisible;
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
            CNC_Rec_71(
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
pub unsafe fn CNC_EnsureCells_87(mut display: *mut DisplayClass) {
    if !(!((*display).Cells).is_null()) {
        (*display).Cells = Box::leak(
            (0..(((64) * (64)) as usize))
                .map(|_| <CellClass>::default())
                .collect::<Box<[CellClass]>>(),
        );
    }
}
impl DisplayClass {}
impl DisplayClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        (unsafe { CNC_EnsureCells_87(this) });
        if ((cell) < (0)) || ((cell) >= ((64) * (64))) {
            return &mut (*(*this).Cells.offset((0) as isize));
        }
        return &mut (*(*this).Cells.offset((cell) as isize));
    }
}
impl DisplayClass {
    pub unsafe fn In_Radar(this: *const Self, mut cell: i32) -> bool {
        if ((cell as u32) > (((64) * (64)) as u32)) {
            return false;
        }
        if ((((unsafe { Cell_X_36(cell) }) - ((*this).MapCellX)) as u32)
            >= ((*this).MapCellWidth as u32))
        {
            return false;
        }
        if ((((unsafe { Cell_Y_37(cell) }) - ((*this).MapCellY)) as u32)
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
            CNC_Rec_71(
                (CNC_Radar_EventCode_EV_CellObject as i32),
                cell,
                (*x),
                (*y),
                0,
                0,
            )
        });
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ScriptedCellObject_69));
    }
}
impl DisplayClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (unsafe {
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
    pub unsafe fn Map_Cell_10(
        this: *mut Self,
        mut cell: i32,
        mut house: *mut HouseClass,
        mut and_for_allies: bool,
    ) -> bool {
        return (unsafe { DisplayClass::Map_Cell_9(this, cell, house, true, and_for_allies) });
    }
}
impl DisplayClass {
    pub unsafe fn Map_Cell_9(
        this: *mut Self,
        mut cell: i32,
        mut house: *mut HouseClass,
        mut check_radar_spied: bool,
        mut and_for_allies: bool,
    ) -> bool {
        (unsafe {
            CNC_Rec_71(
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
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_DisplayMapResult_68)) != (0));
    }
}
impl DisplayClass {
    pub unsafe fn Click_Cell_Calc(this: *const Self, mut x: i32, mut y: i32) -> i32 {
        x -= (*this).TacPixelX;
        x = (unsafe { Pixel_To_Lepton_82(x) });
        y -= (*this).TacPixelY;
        y = (unsafe { Pixel_To_Lepton_82(y) });
        if ((x as u32) < ((*this).TacLeptonWidth as u32))
            && ((y as u32) < ((*this).TacLeptonHeight as u32))
        {
            let mut tcoord: u32 = (unsafe {
                let _xlepton: i32 = (unsafe {
                    Pixel_To_Lepton_82(
                        (unsafe {
                            Lepton_To_Pixel_81(((((*this).TacticalCoord) & (65535_u32)) as i32))
                        }),
                    )
                });
                let _ylepton: i32 = (unsafe {
                    Pixel_To_Lepton_82(
                        (unsafe {
                            Lepton_To_Pixel_81(
                                (((((*this).TacticalCoord) >> (16)) & (65535_u32)) as i32),
                            )
                        }),
                    )
                });
                XY_Coord_78(_xlepton, _ylepton)
            });
            return (unsafe {
                Coord_Cell_41((unsafe { Coord_Add_83(tcoord, (unsafe { XY_Coord_78(x, y) })) }))
            });
        }
        return -1_i32;
    }
}
impl DisplayClass {
    pub unsafe fn AI(this: *mut Self, input: *mut i32, mut x: i32, mut y: i32) {
        (unsafe {
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
pub static mut CNC_Houses_88: std::cell::LazyCell<[HouseClass; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 7, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CNC_HouseTypes_89: std::cell::LazyCell<[HouseTypeClass; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 7, _>(|_| {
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
        if ((house) < (0)) || ((house) >= (7)) {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))
            [(house) as usize] as *mut HouseClass);
    }
}
pub static mut PlayerPtr_11: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(0) as usize]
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
pub static mut Session_12: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe {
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
pub static mut Houses_13: std::cell::LazyCell<HouseListClass> =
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
pub static mut CurrentObject_14: std::cell::LazyCell<SelectedListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SelectedListClass = <SelectedListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Zoom_15: std::cell::LazyCell<GadgetClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: GadgetClass = <GadgetClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut ColorRemaps_16: std::cell::LazyCell<[RemapControlType; 16]> =
    std::cell::LazyCell::new(|| unsafe { [<RemapControlType>::default(); 16] });
pub static mut GreyScheme_24: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { <RemapControlType>::default() });
pub unsafe fn CNC_RemapIndex_90(mut color: *mut RemapControlType) -> i32 {
    let mut i: i32 = 0_i32;
    if !(!(color).is_null()) {
        return -1_i32;
    }
    if ((color)
        == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GreyScheme_24))
            as *mut RemapControlType))
    {
        return 900;
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if ((color)
                == (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_16))
                    [(i) as usize] as *mut RemapControlType))
            {
                return i;
            }
        }
        i.postfix_inc();
    }
    return -1_i32;
}
pub unsafe fn Fancy_Text_Print_91(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut color: *mut RemapControlType,
    mut fore: i32,
    mut style: i32,
) {
    (unsafe {
        CNC_Rec_71(
            (CNC_Radar_EventCode_EV_FancyText as i32),
            (unsafe { CNC_Hash_70(text) }),
            x,
            y,
            (unsafe { CNC_RemapIndex_90(color) }),
            ((fore) + ((style) * (1000))),
        )
    });
}
pub unsafe fn Fancy_Text_Print_92(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut color: *mut RemapControlType,
    mut fore: i32,
    mut style: i32,
) {
    (unsafe {
        CNC_Rec_71(
            (CNC_Radar_EventCode_EV_FancyTextId as i32),
            text,
            x,
            y,
            (unsafe { CNC_RemapIndex_90(color) }),
            ((fore) + ((style) * (1000))),
        )
    });
}
pub unsafe fn Fancy_Text_Print_56(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut style: i32,
) {
    (unsafe {
        CNC_Rec_71(
            (CNC_Radar_EventCode_EV_FancyTextId as i32),
            text,
            x,
            y,
            fore,
            ((back) + ((style) * (1000))),
        )
    });
}
pub unsafe fn Fancy_Text_Print_60(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut style: i32,
) {
    (unsafe {
        CNC_Rec_71(
            (CNC_Radar_EventCode_EV_FancyText as i32),
            (unsafe { CNC_Hash_70(text) }),
            x,
            y,
            fore,
            ((back) + ((style) * (1000))),
        )
    });
}
pub unsafe fn Fat_Put_Pixel_48(
    mut x: i32,
    mut y: i32,
    mut color: i32,
    mut size: i32,
    page: *mut GraphicViewPortClass,
) {
    (unsafe {
        CNC_Rec_71(
            (CNC_Radar_EventCode_EV_FatPixel as i32),
            x,
            y,
            color,
            size,
            0,
        )
    });
    if !((*page).Pixels).is_null() {
        {
            let mut dy: i32 = 0;
            'loop_: while ((dy) < (size)) {
                'for_body: {
                    {
                        let mut dx: i32 = 0;
                        'loop_: while ((dx) < (size)) {
                            'for_body: {
                                let mut px: i32 = ((x) + (dx));
                                let mut py: i32 = ((y) + (dy));
                                if ((((px) >= (0)) && ((py) >= (0))) && ((px) < ((*page).Width)))
                                    && ((py) < ((*page).Height))
                                {
                                    (*(*page)
                                        .Pixels
                                        .offset((((py) * ((*page).Width)) + (px)) as isize)) =
                                        (color as u8);
                                }
                            }
                            dx.postfix_inc();
                        }
                    }
                }
                dy.postfix_inc();
            }
        }
    }
}
pub static mut CNC_Overlays_93: std::cell::LazyCell<[OverlayTypeClass; 32]> =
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
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Overlays_93))
            [(index) as usize];
    }
}
impl OverlayTypeClass {
    pub unsafe fn Radar_Icon(this: *const Self, mut data: i32) -> *mut u8 {
        return (unsafe { CNC_IconPtr_86((*this).IconId) });
    }
}
pub static mut CNC_Iconsets_94: std::cell::LazyCell<[IconsetClass; 8]> =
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
pub static mut CNC_Templates_95: std::cell::LazyCell<[TemplateTypeClass; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl TemplateTypeClass {
    pub unsafe fn As_Reference(mut ttype: i32) -> *mut TemplateTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Templates_95))
            [((ttype) & (255)) as usize];
    }
}
impl TemplateTypeClass {
    pub unsafe fn Get_Image_Data(this: *mut Self) -> *const ::libc::c_void {
        if (((*this).IconId) < (0)) {
            return std::ptr::null();
        }
        return ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Iconsets_94))
            [(((*this).IconId) & (7)) as usize] as *mut IconsetClass)
            as *const ::libc::c_void);
    }
}
impl MapClass {
    pub unsafe fn CNC_Set_Special_Frame(this: *mut Self, mut frame: i32) {
        (*this).SpecialRadarFrame = (frame as u32);
    }
}
pub static mut Map_33: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl MapClass {
    pub unsafe fn Help_Text(this: *mut Self, mut text: i32) {
        (unsafe { CNC_Rec_71((CNC_Radar_EventCode_EV_HelpText as i32), text, 0, 0, 0, 0) });
    }
}
impl MapClass {
    pub unsafe fn Override_Mouse_Shape_3(this: *mut Self, mut shape: i32) {
        (unsafe {
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
    pub unsafe fn Mouse_Left_Up_7(
        this: *mut Self,
        mut shadow: bool,
        mut object: *mut ObjectClass,
        mut action: i32,
        mut radar: bool,
    ) {
        (unsafe {
            CNC_Rec_71(
                (CNC_Radar_EventCode_EV_MouseLeftUp as i32),
                -1_i32,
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
    pub unsafe fn Mouse_Left_Up_6(
        this: *mut Self,
        mut cell: i32,
        mut shadow: bool,
        mut object: *mut ObjectClass,
        mut action: i32,
        mut radar: bool,
    ) {
        (unsafe {
            CNC_Rec_71(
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
            CNC_Rec_71(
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
            CNC_Rec_71(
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
pub static mut CNC_Terrains_96: std::cell::LazyCell<[TerrainClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TerrainClass = <TerrainClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CNC_InfantryPool_97: std::cell::LazyCell<[InfantryClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: InfantryClass = <InfantryClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CNC_Technos_98: std::cell::LazyCell<[TechnoClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TechnoClass = <TechnoClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CNC_Objects_99: std::cell::LazyCell<[ObjectClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: ObjectClass = <ObjectClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CNC_TerrainCount_100: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_InfantryCount_101: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_TechnoCount_102: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_ObjectCount_103: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_SessionEntries_104: std::cell::LazyCell<[SessionPlayerEntry; 16]> =
    std::cell::LazyCell::new(|| unsafe { [<SessionPlayerEntry>::default(); 16] });
pub unsafe fn CNC_FillIcons_105() {
    let mut id: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    id = 0;
    'loop_: while ((id) < (8)) {
        'for_body: {
            i = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Icons_84))[(id) as usize]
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
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TileIcons_85))
                        [(id) as usize][(i) as usize] = (((((id) * (13)) + (i)) & (255)) as u8);
                }
                i.postfix_inc();
            }
        }
        id.postfix_inc();
    }
}
pub unsafe fn CNC_Radar_Record_Get_106() -> *const CNC_Radar_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_63))
        as *mut CNC_Radar_Record)
        .cast_const();
}
pub unsafe fn CNC_Radar_Record_Reset_107() {
    let mut i: i32 = 0_i32;
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_63))
            as *mut CNC_Radar_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Radar_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Record_63))
            as *mut CNC_Radar_Record) as *mut ::libc::c_void)
    };
    i = 0;
    'loop_: while ((i) < (7)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTypes_89))[(i) as usize]
                .House = (i as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(i) as usize].Class =
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTypes_89))
                    [(i) as usize] as *mut HouseTypeClass);
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11)) =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(0) as usize]
            as *mut HouseClass);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1))
            as *mut GraphicBufferClass);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_15)).CNC_ID = 4;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)).CNC_ID = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)).CNC_ID = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_NextBufferId_61)) = 2;
    (unsafe { CNC_FillIcons_105() });
}
pub unsafe fn CNC_Radar_Set_Seen_Width_108(mut width: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)).Width = width;
    (unsafe {
        CNC_Ensure_62(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0))
                as *mut GraphicViewPortClass),
        )
    });
}
pub unsafe fn CNC_Radar_Set_Map_Dims_109(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).MapCellX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).MapCellY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).MapCellWidth = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).MapCellHeight = h;
}
pub unsafe fn CNC_Radar_Set_Tac_Leptons_110(mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).TacLeptonWidth = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).TacLeptonHeight = h;
}
pub unsafe fn CNC_Radar_Set_Tac_Pixel_111(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).TacPixelX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).TacPixelY = y;
}
pub unsafe fn CNC_Radar_Set_Tactical_Cell_112(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).TacticalCoord =
        (unsafe { Cell_Coord_40(cell) });
}
pub unsafe fn CNC_Radar_Set_Desired_Cell_113(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).DesiredTacticalCoord =
        (unsafe { Cell_Coord_40(cell) });
}
pub unsafe fn CNC_Radar_Set_Sidebar_Active_114(mut active: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive = ((active) != (0));
}
pub unsafe fn CNC_Radar_Set_Debug_Unshroud_115(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_17)) = ((value) != (0));
}
pub unsafe fn CNC_Radar_Set_Display_Map_Result_116(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_DisplayMapResult_68)) = value;
}
pub unsafe fn CNC_Radar_Set_Mouse_117(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseX_64)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MouseY_65)) = y;
}
pub unsafe fn CNC_Radar_Set_Mouse_Q_118(mut x: i32, mut y: i32) {
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_7))).MouseQX = x;
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_7))).MouseQY = y;
}
pub unsafe fn CNC_Radar_Set_Logic_Pos_119(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_LogicXPos_66)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_LogicYPos_67)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)).XPos = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)).YPos = y;
}
pub unsafe fn CNC_Radar_Set_Session_Type_120(mut type_: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_12)).Type = ((type_) as GameType);
}
pub unsafe fn CNC_Radar_Set_Max_Players_121(mut count: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_12)).MaxPlayers = count;
}
pub unsafe fn CNC_Radar_Add_Session_Player_122(mut house: i32) {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_12))
        .Players
        .Num;
    if ((index) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_SessionEntries_104))
            [(index) as usize]
            .Player
            .ID = house;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_12))
            .Players
            .Items[(index) as usize] =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_SessionEntries_104))
                [(index) as usize] as *mut SessionPlayerEntry);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_12))
            .Players
            .Num
            .postfix_inc();
    }
}
pub unsafe fn CNC_Radar_Add_House_List_123(mut house: i32) {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_13)).Num;
    if (((index) < (16)) && ((house) >= (0))) && ((house) < (7)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_13)).Items[(index) as usize] =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
                as *mut HouseClass);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_13))
            .Num
            .postfix_inc();
    }
}
pub unsafe fn CNC_Radar_Set_Player_124(mut house: i32) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11)) =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
                as *mut HouseClass);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize].ActLike =
            (house as i32);
    }
}
pub unsafe fn CNC_Radar_Set_House_Active_125(mut house: i32, mut value: i32) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            .IsActive = ((value) != (0));
    }
}
pub unsafe fn CNC_Radar_Set_House_Spied_126(mut house: i32, mut mask: i32) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            .RadarSpied = mask;
    }
}
pub unsafe fn CNC_Radar_Set_House_Name_127(mut house: i32, mut name: *const libc::c_char) {
    if (((house) >= (0)) && ((house) < (7))) && (!(name).is_null()) {
        (unsafe {
            strncpy_128(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
                    .IniName
                    .as_mut_ptr(),
                name,
                31_usize,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize].IniName
            [(31) as usize] = (0 as libc::c_char);
    }
}
pub unsafe fn CNC_Radar_Set_House_Counts_129(
    mut house: i32,
    mut buildings: i32,
    mut units: i32,
    mut infantry: i32,
) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            .CurBuildings = buildings;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            .CurUnits = units;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            .CurInfantry = infantry;
    }
}
pub unsafe fn CNC_Radar_Set_House_Kills_130(
    mut house: i32,
    mut other: i32,
    mut units: i32,
    mut buildings: i32,
) {
    if ((((house) >= (0)) && ((house) < (7))) && ((other) >= (0))) && ((other) < (7)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            .UnitsKilled[(other) as usize] = units;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            .BuildingsKilled[(other) as usize] = buildings;
    }
}
pub unsafe fn CNC_Radar_Set_House_Flags_131(
    mut house: i32,
    mut human: i32,
    mut defeated: i32,
    mut gps: i32,
) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize].IsHuman =
            ((human) != (0));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            .IsDefeated = ((defeated) != (0));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            .IsGPSActive = ((gps) != (0));
    }
}
pub unsafe fn CNC_Radar_Set_House_Ally_Mask_132(mut house: i32, mut mask: i32) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            .AllyMask = mask;
    }
}
pub unsafe fn CNC_Radar_Set_Remap_Bar_133(mut index: i32, mut value: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_16))[(index) as usize].Bar =
            value;
    }
}
pub unsafe fn CNC_Radar_Set_Cell_Color_134(
    mut cell: i32,
    mut true_color: i32,
    mut false_color: i32,
) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            cell,
        )
    }))
    .ColorTrue = true_color;
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            cell,
        )
    }))
    .ColorFalse = false_color;
}
pub unsafe fn CNC_Radar_Set_Cell_Mapped_135(mut cell: i32, mut value: i32) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            cell,
        )
    }))
    .IsMapped = ((value) != (0));
}
pub unsafe fn CNC_Radar_Set_Cell_Jammed_136(mut cell: i32, mut mask: i32) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            cell,
        )
    }))
    .Jammed = mask;
}
pub unsafe fn CNC_Radar_Set_Cell_Overlay_137(mut cell: i32, mut overlay: i32, mut data: i32) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            cell,
        )
    }))
    .Overlay = ((overlay) as OverlayType);
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            cell,
        )
    }))
    .OverlayData = data;
}
pub unsafe fn CNC_Radar_Set_Cell_TType_138(mut cell: i32, mut ttype: i32, mut icon: i32) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            cell,
        )
    }))
    .TType = ttype;
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            cell,
        )
    }))
    .TIcon = icon;
}
pub unsafe fn CNC_Radar_Set_Cell_Clear_Icon_139(mut cell: i32, mut icon: i32) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            cell,
        )
    }))
    .ClearIconVal = icon;
}
pub unsafe fn CNC_Radar_Set_Occupier_140(mut cell: i32, mut object: *mut ::libc::c_void) {
    (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            cell,
        )
    }))
    .Occupier = (object as *mut ObjectClass);
}
pub unsafe fn CNC_Radar_Set_Overlapper_141(
    mut cell: i32,
    mut slot: i32,
    mut object: *mut ::libc::c_void,
) {
    if ((slot) >= (0)) && ((slot) < (10)) {
        (*(unsafe {
            DisplayClass::operator_index(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                cell,
            )
        }))
        .Overlapper[(slot) as usize] = (object as *mut ObjectClass);
    }
}
pub unsafe fn CNC_Radar_Set_Cell_Object_142(mut object: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ScriptedCellObject_69)) =
        (object as *mut ObjectClass);
}
pub unsafe fn CNC_Radar_Make_Terrain_143(mut sort_y: i32, mut icon_id: i32) -> *mut ::libc::c_void {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TerrainCount_100));
    let mut object: *mut TerrainClass = std::ptr::null_mut();
    if ((index) >= (16)) {
        return std::ptr::null_mut();
    }
    object = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Terrains_96))
        [(index) as usize] as *mut TerrainClass);
    (*object).SortY = sort_y;
    (*object).IconId = icon_id;
    (*object).RTTIKind = (RTTIType_RTTI_TERRAIN as i32);
    (*object).CNC_ID = ((100) + (index));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TerrainCount_100)).postfix_inc();
    return (object as *mut ::libc::c_void);
}
pub unsafe fn CNC_Radar_Make_Infantry_144(
    mut type_: i32,
    mut house: i32,
    mut coord: i32,
    mut visible: i32,
) -> *mut ::libc::c_void {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryCount_101));
    let mut object: *mut InfantryClass = std::ptr::null_mut();
    if ((index) >= (16)) {
        return std::ptr::null_mut();
    }
    object = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryPool_97))
        [(index) as usize] as *mut InfantryClass);
    (*object).Type = ((type_) as InfantryType);
    (*object).House = if (((house) >= (0)) && ((house) < (7))) {
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            as *mut HouseClass)
    } else {
        std::ptr::null_mut()
    };
    (*object).Coord = (coord as u32);
    (*object).VisibleOnRadar = ((visible) != (0));
    (*object).RTTIKind = (RTTIType_RTTI_INFANTRY as i32);
    (*object).CNC_ID = ((200) + (index));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryCount_101)).postfix_inc();
    return (object as *mut ::libc::c_void);
}
pub unsafe fn CNC_Radar_Make_Techno_145(
    mut rtti: i32,
    mut coord: i32,
    mut visible: i32,
    mut selected: i32,
) -> *mut ::libc::c_void {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TechnoCount_102));
    let mut object: *mut TechnoClass = std::ptr::null_mut();
    if ((index) >= (16)) {
        return std::ptr::null_mut();
    }
    object = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Technos_98))
        [(index) as usize] as *mut TechnoClass);
    (*object).Coord = (coord as u32);
    (*object).VisibleOnRadar = ((visible) != (0));
    (*object).SelectedByPlayer = ((selected) != (0));
    (*object).RTTIKind = rtti;
    (*object).CNC_ID = ((300) + (index));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TechnoCount_102)).postfix_inc();
    return (object as *mut ::libc::c_void);
}
pub unsafe fn CNC_Radar_Set_Next_146(
    mut object: *mut ::libc::c_void,
    mut next: *mut ::libc::c_void,
) {
    if !(object).is_null() {
        (*(object as *mut ObjectClass)).Next = (next as *mut ObjectClass);
    }
}
pub unsafe fn CNC_Radar_Set_Object_Action_147(mut object: *mut ::libc::c_void, mut action: i32) {
    if !(object).is_null() {
        (*(object as *mut ObjectClass)).ActionResult = ((action) as ActionType);
    }
}
pub unsafe fn CNC_Radar_Set_Current_Object_148(mut object: *mut ::libc::c_void) {
    if !(object).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_14)).Items[(0) as usize] =
            (object as *mut ObjectClass);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_14)).Num = 1;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_14)).Num = 0;
    }
}
pub unsafe fn CNC_Radar_Set_Overlay_Icon_149(mut overlay: i32, mut icon_id: i32) {
    (*(unsafe { OverlayTypeClass::As_Reference(((overlay) as OverlayType)) })).IconId = icon_id;
}
pub unsafe fn CNC_Radar_Set_Overlay_Flags_150(
    mut overlay: i32,
    mut visible: i32,
    mut tiberium: i32,
) {
    let mut entry: *mut OverlayTypeClass =
        (unsafe { OverlayTypeClass::As_Reference(((overlay) as OverlayType)) });
    (*entry).IsRadarVisible = ((visible) != (0));
    (*entry).IsTiberium = ((tiberium) != (0));
}
pub unsafe fn CNC_Radar_Set_Template_Iconset_151(mut ttype: i32, mut icon_id: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Templates_95))
        [((ttype) & (255)) as usize]
        .IconId = icon_id;
    if ((icon_id) >= (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Iconsets_94))
            [((icon_id) & (7)) as usize]
            .IconBuf = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TileIcons_85))
            [((icon_id) & (7)) as usize]
            .as_mut_ptr())
        .cast_const();
    }
}
pub unsafe fn CNC_Radar_Set_Template_Map_152(mut ttype: i32, mut icon: i32, mut value: i32) {
    let mut icon_id: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Templates_95))
        [((ttype) & (255)) as usize]
        .IconId;
    if ((icon_id) < (0)) {
        icon_id = 0;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Iconsets_94))[((icon_id) & (7)) as usize]
        .MapTable[((icon) & (255)) as usize] = (value as u8);
}
pub unsafe fn CNC_Radar_Clear_Logic_153() {
    (unsafe {
        CNC_Ensure_62(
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
        CNC_Ensure_62(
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
pub unsafe fn CNC_Radar_Logic_Pixel_154(mut x: i32, mut y: i32) -> i32 {
    return (unsafe {
        GraphicViewPortClass::Get_Pixel(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_1)),
            x,
            y,
        )
    });
}
pub unsafe fn CNC_Radar_Cell_Jammed_155(mut cell: i32) -> i32 {
    return (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            cell,
        )
    }))
    .Jammed;
}
pub unsafe fn CNC_Radar_Cell_Is_Plot_156(mut cell: i32) -> i32 {
    return if (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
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
pub unsafe fn CNC_Radar_Cell_Is_Cursor_157(mut cell: i32) -> i32 {
    return if (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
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
pub unsafe fn CNC_Radar_Cell_Is_Mapped_158(mut cell: i32) -> i32 {
    return if (*(unsafe {
        DisplayClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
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
pub unsafe fn CNC_Radar_Set_House_Remap_159(mut house: i32, mut index: i32) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_88))[(house) as usize]
            .RemapColor = index;
    }
}
pub static mut GameToPlay_25: std::cell::LazyCell<GameType> =
    std::cell::LazyCell::new(|| unsafe { GameType_GAME_NORMAL });
pub static mut map_c_width_26: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut map_c_height_27: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Radar_ResolutionFactor_28: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Radar_TabHeight_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn CNC_Radar_Set_Resolution_Factor_160(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Radar_ResolutionFactor_28)) = value;
}
pub unsafe fn CNC_Radar_Set_Tab_Height_161(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Radar_TabHeight_29)) = value;
}
impl MapClass {
    pub unsafe fn Get_Tab_Height(this: *mut Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Radar_TabHeight_29));
    }
}
pub static mut MPlayerMax_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MPlayerTColors_19: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub unsafe fn CNC_Radar_Set_MPlayer_Max_162(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_18)) = value;
}
pub unsafe fn CNC_Radar_Set_MPlayer_TColor_163(mut index: i32, mut value: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_19))[(index) as usize] =
            value;
    }
}
pub static mut MPlayerCount_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MPlayerID_21: std::cell::LazyCell<[u8; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 16] });
pub static mut MPlayerNames_22: std::cell::LazyCell<[[libc::c_char; 12]; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [(0 as libc::c_char); 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
            [0; 12],
        ]
    });
pub unsafe fn Build_MPlayerID_59(mut color: i32, mut house: i32) -> u8 {
    return ((((color) << (4)) + (house as i32)) as u8);
}
pub unsafe fn CNC_Radar_Set_MPlayer_Count_164(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_20)) = value;
}
pub unsafe fn CNC_Radar_Set_MPlayer_ID_165(mut index: i32, mut value: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_21))[(index) as usize] =
            (value as u8);
    }
}
pub unsafe fn CNC_Radar_Set_MPlayer_Name_166(mut index: i32, mut name: *const libc::c_char) {
    if ((index) < (0)) || ((index) >= (16)) {
        return;
    }
    let mut i: i32 = 0;
    if !(name).is_null() {
        'loop_: while ((*name.offset((i) as isize)) != 0) && ((i) < (11)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_22))
                    [(index) as usize][(i) as usize] = (*name.offset((i) as isize));
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_22))[(index) as usize]
        [(i) as usize] = (0 as libc::c_char);
}
pub unsafe fn CNC_Radar_Set_Cell_Visible_167(mut cell: i32, mut value: i32) {
    if ((cell) >= (0)) && ((cell) < ((64) * (64))) {
        (*(unsafe {
            DisplayClass::operator_index(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                cell,
            )
        }))
        .IsVisible = ((value) != (0));
    }
}
impl RadarClass {
    pub unsafe fn CNC_Button() -> *mut RadarClass_TacticalClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_32));
    }
}
unsafe impl DisplayClass for RadarClass {
    unsafe fn One_Time(&mut self) {
        let factor: i32 = (unsafe { Get_Resolution_Factor_30() });
        self.RadWidth = ((80) << (factor));
        self.RadHeight = ((70) << (factor));
        self.RadX = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            )
        }) - (self.RadWidth));
        self.RadY = ((unsafe {
            MapClass::Get_Tab_Height(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            )
        }) - ((1) << (factor)));
        self.RadPWidth = ((64) << (factor));
        self.RadPHeight = ((64) << (factor));
        if (factor != 0) {
            self.RadOffX = 16;
            self.RadOffY = 7;
            self.RadIWidth = 128;
            self.RadIHeight = 128;
        } else {
            self.RadOffX = ((4) << (factor));
            self.RadOffY = ((1) << (factor));
            self.RadIWidth = ((72) << (factor));
            self.RadIHeight = ((69) << (factor));
        }
        (unsafe { DisplayClass::One_Time((self as *mut RadarClass)) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_32)).X =
            ((self.RadX) + (self.RadOffX));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_32)).Y =
            ((self.RadY) + (self.RadOffY));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_32)).Width = self.RadIWidth;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RadarButton_32)).Height = self.RadIHeight;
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
                        Coord_Cell_41(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).TacticalCoord,
                        )
                    }),
                )
            });
        }
    }
    unsafe fn Map_Cell(&mut self, cell: i32, house: *mut HouseClass, and_for_allies: bool) -> bool {
        if (unsafe {
            DisplayClass::Map_Cell_10((self as *mut RadarClass), cell, house, and_for_allies)
        }) {
            (unsafe { RadarClass::Radar_Pixel((self as *mut RadarClass), cell) });
            return (true);
        }
        return (false);
    }
    unsafe fn Click_Cell_Calc(&mut self, x: i32, y: i32) -> i32 {
        let result: i32 = (unsafe {
            RadarClass::Click_In_Radar((self as *mut RadarClass), &mut x, &mut y, true)
        });
        'switch: {
            match { result } {
                __v if __v == 1 => {
                    return (unsafe { XY_Cell_39(x, y) });
                }
                __v if __v == -1_i32 => {
                    return (-1_i32);
                }
                _ => {}
            }
        };
        return (unsafe {
            DisplayClass::Click_Cell_Calc((self as *mut RadarClass).cast_const(), x, y)
        });
    }
    unsafe fn AI(&mut self, input: *mut i32, x: i32, y: i32) {
        if ((self.IsRadarActive != 0)
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive))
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
                if ((self.RadarAnimFrame as i32)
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
                if ((self.RadarAnimFrame as i32)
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
            if ((self.RadarAnimFrame as i32)
                == (RadarClass_RadarClassEnums_MAX_RADAR_FRAMES as i32))
            {
                self.IsRadarDeactivating = (false as u32);
            } else {
                self.IsToRedraw = (true as u32);
                (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass), false) });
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
            RadarClass::Set_Radar_Position((self as *mut RadarClass), (unsafe { XY_Cell_39(x, y) }))
        });
        (unsafe { DisplayClass::Set_Map_Dimensions((self as *mut RadarClass), x, y, w, h) });
    }
    unsafe fn Set_Tactical_Position(&mut self, coord: u32) {
        (unsafe { DisplayClass::Set_Tactical_Position((self as *mut RadarClass), coord) });
        (unsafe {
            let _cell: i32 = (unsafe { Coord_Cell_41(self.DesiredTacticalCoord) });
            RadarClass::Set_Radar_Position((self as *mut RadarClass), _cell)
        });
    }
}
unsafe impl GadgetClass for RadarClass_TacticalClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        let cell: i32 = 0_i32;
        let x: i32 = 0_i32;
        let y: i32 = 0_i32;
        let cellx: i32 = 0_i32;
        let celly: i32 = 0_i32;
        let shadow: bool = false;
        let object: *mut ObjectClass = std::ptr::null_mut();
        let action: ActionType = ActionType_ACTION_NONE;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive {
            (unsafe {
                MapClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                    0,
                )
            });
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsRadarActive != 0) {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsSidebarActive {
                (unsafe {
                    MapClass::Override_Mouse_Shape_4(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                        (MouseType_MOUSE_NORMAL as i32),
                        true,
                    )
                });
            }
            return ((false) as i32);
        }
        if ((unsafe {
            RadarClass::Is_Player_Names(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
            )
        }) != 0)
        {
            (unsafe { GadgetClass::Action((self as *mut RadarClass_TacticalClass), 0_u32, key) });
            return ((true) as i32);
        }
        if (((flags) & (((((1) | (4)) | (16)) | (64)) as u32)) != 0) {
            x = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_8))).MouseQX;
            y = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_8))).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_34() });
            y = (unsafe { Get_Mouse_Y_35() });
        }
        let result: i32 = (unsafe {
            RadarClass::Click_In_Radar(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                &mut x,
                &mut y,
                false,
            )
        });
        if ((result) == (1)) {
            cell = (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).Click_Cell_Calc(x, y)
            });
            if ((cell) != (-1_i32)) {
                shadow = ((!(unsafe {
                    CellClass::Is_Visible(
                        &raw mut (*(unsafe {
                            DisplayClass::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                                cell,
                            )
                        })),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11)),
                    )
                })) && (!(*std::cell::LazyCell::force_mut(
                    &mut *&raw mut Debug_Unshroud_17,
                ))));
                cellx = 12;
                celly = 12;
                if !(shadow) {
                    object = (unsafe {
                        DisplayClass::Cell_Object(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                            cell,
                            &mut cellx,
                            &mut celly,
                        )
                    });
                }
                if ((unsafe {
                    SelectedListClass::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_14)),
                    )
                }) != 0)
                {
                    if !(object).is_null() {
                        action = (unsafe {
                            ObjectClass::What_Action_5(
                                &raw mut (*(unsafe {
                                    SelectedListClass::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_14,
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
                                            &mut *&raw mut CurrentObject_14,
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                            )
                        });
                    }
                    if (((flags) & (8_u32)) != 0) {
                        (unsafe {
                            MapClass::Mouse_Left_Up_7(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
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
                            !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsZoomed
                                != 0);
                        MapClass::Set_Default_Mouse(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                            (MouseType_MOUSE_RADAR_CURSOR as i32),
                            _zoomed,
                        )
                    });
                    if (((flags) & (1_u32)) != 0) {
                        cell = (unsafe {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                .Click_Cell_Calc(x, y)
                        });
                        if ((cell) != (-1_i32)) {
                            let cellx: i32 = (unsafe { Cell_X_36(cell) });
                            let celly: i32 = (unsafe { Cell_Y_37(cell) });
                            cellx -= ((unsafe {
                                Lepton_To_Cell_38(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                        .TacLeptonWidth,
                                )
                            }) / (2));
                            cellx = (if ((cellx)
                                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                    .MapCellX))
                            {
                                (cellx)
                            } else {
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).MapCellX)
                            });
                            celly -= ((unsafe {
                                Lepton_To_Cell_38(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                        .TacLeptonHeight,
                                )
                            }) / (2));
                            celly = (if ((celly)
                                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                    .MapCellY))
                            {
                                (celly)
                            } else {
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).MapCellY)
                            });
                            cell = (unsafe { XY_Cell_39(cellx, celly) });
                            shadow = ((!(unsafe {
                                CellClass::Is_Visible(
                                    &raw mut (*(unsafe {
                                        DisplayClass::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_33,
                                            )),
                                            cell,
                                        )
                                    })),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_11)),
                                )
                            })) && (!(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Debug_Unshroud_17,
                            ))));
                            (unsafe {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                    .Set_Tactical_Position((unsafe { Cell_Coord_40(cell) }))
                            });
                            cell = (unsafe {
                                Coord_Cell_41(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                        .DesiredTacticalCoord,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).IsToRedraw =
                                (true as u32);
                            (unsafe {
                                DisplayClass::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_33,
                                    )),
                                    true,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                .SpecialRadarFrame = 4_u32;
                        }
                    }
                    if (((flags) & (16_u32)) != 0) {
                        (unsafe {
                            RadarClass::Zoom_Mode(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                    (MouseType_MOUSE_NORMAL as i32),
                    true,
                )
            });
        }
        (unsafe { GadgetClass::Action((self as *mut RadarClass_TacticalClass), 0_u32, key) });
        return ((true) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const RadarButton_32);
    std::cell::LazyCell::force(&*&raw const RadarAnim_31);
    std::cell::LazyCell::force(&*&raw const FullRedraw_42);
    std::cell::LazyCell::force(&*&raw const _IconStage_43);
    std::cell::LazyCell::force(&*&raw const _TileStage_44);
    std::cell::LazyCell::force(&*&raw const CNC_Record_63);
    std::cell::LazyCell::force(&*&raw const CNC_NextBufferId_61);
    std::cell::LazyCell::force(&*&raw const CNC_MouseX_64);
    std::cell::LazyCell::force(&*&raw const CNC_MouseY_65);
    std::cell::LazyCell::force(&*&raw const CNC_LogicXPos_66);
    std::cell::LazyCell::force(&*&raw const CNC_LogicYPos_67);
    std::cell::LazyCell::force(&*&raw const CNC_DisplayMapResult_68);
    std::cell::LazyCell::force(&*&raw const CNC_ScriptedCellObject_69);
    std::cell::LazyCell::force(&*&raw const SeenBuff_0);
    std::cell::LazyCell::force(&*&raw const HidPage_1);
    std::cell::LazyCell::force(&*&raw const LogicPage_2);
    std::cell::LazyCell::force(&*&raw const FadingBrighten_3);
    std::cell::LazyCell::force(&*&raw const FadingGreen_4);
    std::cell::LazyCell::force(&*&raw const FadingShade_5);
    std::cell::LazyCell::force(&*&raw const FadingYellow_6);
    std::cell::LazyCell::force(&*&raw const Debug_Unshroud_17);
    std::cell::LazyCell::force(&*&raw const OverlappedVideoBlits_23);
    std::cell::LazyCell::force(&*&raw const CNC_KeyboardObject_77);
    std::cell::LazyCell::force(&*&raw const Keyboard_7);
    std::cell::LazyCell::force(&*&raw const _Kbd_8);
    std::cell::LazyCell::force(&*&raw const CNC_Icons_84);
    std::cell::LazyCell::force(&*&raw const CNC_TileIcons_85);
    std::cell::LazyCell::force(&*&raw const CNC_Houses_88);
    std::cell::LazyCell::force(&*&raw const CNC_HouseTypes_89);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_11);
    std::cell::LazyCell::force(&*&raw const Session_12);
    std::cell::LazyCell::force(&*&raw const Houses_13);
    std::cell::LazyCell::force(&*&raw const CurrentObject_14);
    std::cell::LazyCell::force(&*&raw const Zoom_15);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_16);
    std::cell::LazyCell::force(&*&raw const GreyScheme_24);
    std::cell::LazyCell::force(&*&raw const CNC_Overlays_93);
    std::cell::LazyCell::force(&*&raw const CNC_Iconsets_94);
    std::cell::LazyCell::force(&*&raw const CNC_Templates_95);
    std::cell::LazyCell::force(&*&raw const Map_33);
    std::cell::LazyCell::force(&*&raw const CNC_Terrains_96);
    std::cell::LazyCell::force(&*&raw const CNC_InfantryPool_97);
    std::cell::LazyCell::force(&*&raw const CNC_Technos_98);
    std::cell::LazyCell::force(&*&raw const CNC_Objects_99);
    std::cell::LazyCell::force(&*&raw const CNC_TerrainCount_100);
    std::cell::LazyCell::force(&*&raw const CNC_InfantryCount_101);
    std::cell::LazyCell::force(&*&raw const CNC_TechnoCount_102);
    std::cell::LazyCell::force(&*&raw const CNC_ObjectCount_103);
    std::cell::LazyCell::force(&*&raw const CNC_SessionEntries_104);
    std::cell::LazyCell::force(&*&raw const GameToPlay_25);
    std::cell::LazyCell::force(&*&raw const map_c_width_26);
    std::cell::LazyCell::force(&*&raw const map_c_height_27);
    std::cell::LazyCell::force(&*&raw const CNC_Radar_ResolutionFactor_28);
    std::cell::LazyCell::force(&*&raw const CNC_Radar_TabHeight_29);
    std::cell::LazyCell::force(&*&raw const MPlayerMax_18);
    std::cell::LazyCell::force(&*&raw const MPlayerTColors_19);
    std::cell::LazyCell::force(&*&raw const MPlayerCount_20);
    std::cell::LazyCell::force(&*&raw const MPlayerID_21);
    std::cell::LazyCell::force(&*&raw const MPlayerNames_22);
}
