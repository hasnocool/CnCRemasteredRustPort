use std::ffi::{c_char, c_void};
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
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone, Default)]
pub struct CNC_Radar_Event {
    pub Code: i32,
    pub A: i32,
    pub B: i32,
    pub C: i32,
    pub D: i32,
    pub E: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
    pub Pixels: *mut u8,
    pub CNC_ID: i32,
    pub XPos: i32,
    pub YPos: i32,
    pub BackWidth: i32,
}
#[repr(C)]
#[derive(Clone)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Pixels: *mut u8,
    pub CNC_ID: i32,
    pub XPos: i32,
    pub YPos: i32,
    pub BackWidth: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
pub unsafe fn Add_Long_To_Pointer_9(
    mut ptr: *mut c_void,
    mut off: i32,
) -> *mut c_void {
    return (((ptr as *mut c_char).offset((off) as isize)) as *mut c_void);
}
pub unsafe fn Mem_Copy_10(
    mut dest: *mut c_void,
    mut source: *const c_void,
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
#[derive(Copy, Clone, Default)]
pub struct ObjectClass {
    pub Next: *mut ObjectClass,
    pub Coord: u32,
    pub RTTIKind: i32,
    pub SelectedByPlayer: bool,
    pub ActionResult: ActionType,
    pub CNC_ID: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainClass {
    pub Next: *mut ObjectClass,
    pub Coord: u32,
    pub RTTIKind: i32,
    pub SelectedByPlayer: bool,
    pub ActionResult: ActionType,
    pub CNC_ID: i32,
    pub SortY: i32,
    pub IconId: i32,
}
pub type CloakType = u32;
pub const CloakType_UNCLOAKED: CloakType = 0;
pub const CloakType_CLOAKED: CloakType = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoClass {
    pub Next: *mut ObjectClass,
    pub Coord: u32,
    pub RTTIKind: i32,
    pub SelectedByPlayer: bool,
    pub ActionResult: ActionType,
    pub CNC_ID: i32,
    pub VisibleOnRadar: bool,
    pub Cloak: CloakType,
    pub House: *mut HouseClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitClass {
    pub Next: *mut ObjectClass,
    pub Coord: u32,
    pub RTTIKind: i32,
    pub SelectedByPlayer: bool,
    pub ActionResult: ActionType,
    pub CNC_ID: i32,
    pub VisibleOnRadar: bool,
    pub Cloak: CloakType,
    pub House: *mut HouseClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {
    pub Next: *mut ObjectClass,
    pub Coord: u32,
    pub RTTIKind: i32,
    pub SelectedByPlayer: bool,
    pub ActionResult: ActionType,
    pub CNC_ID: i32,
    pub VisibleOnRadar: bool,
    pub Cloak: CloakType,
    pub Type: InfantryType,
    pub House: *mut HouseClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone, Default)]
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub CNC_ID: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: i32,
    pub BrightColor: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub ActLike: i32,
    pub IsActive: bool,
    pub IsHuman: bool,
    pub IsDefeated: bool,
    pub IsGPSActive: bool,
    pub RadarSpied: i32,
    pub RemapColor: i32,
    pub IniName: [c_char; 32],
    pub CurBuildings: i32,
    pub CurUnits: i32,
    pub CurInfantry: i32,
    pub UnitsKilled: [i32; 7],
    pub BuildingsKilled: [i32; 7],
    pub AllyMask: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionPlayerEntry_PlayerRec {
    pub ID: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionPlayerEntry {
    pub Player: SessionPlayerEntry_PlayerRec,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionPlayerList {
    pub Items: [*mut SessionPlayerEntry; 16],
    pub Num: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionClass {
    pub Type: GameType,
    pub MaxPlayers: i32,
    pub Players: SessionPlayerList,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseListClass {
    pub Items: [*mut HouseClass; 16],
    pub Num: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SelectedListClass {
    pub Items: [*mut ObjectClass; 8],
    pub Num: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RemapControlType {
    pub Bar: i32,
    pub BrightColor: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayTypeClass {
    pub IsRadarVisible: bool,
    pub IsTiberium: bool,
    pub IconId: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct TemplateTypeClass {
    pub IconId: i32,
}
pub unsafe fn Get_Resolution_Factor_30() -> i32 {
    return (*CNC_Radar_ResolutionFactor_28_get_mut());
}
pub type RadarClass_RadarClassEnums = u32;
pub const RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME: RadarClass_RadarClassEnums = 22;
pub const RadarClass_RadarClassEnums_MAX_RADAR_FRAMES: RadarClass_RadarClassEnums = 41;
pub type RadarClass_PixelStackEnums = u32;
pub const RadarClass_PixelStackEnums_PIXELSTACK: RadarClass_PixelStackEnums = 200;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RadarClass_TacticalClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub CNC_ID: i32,
}
impl RadarClass_TacticalClass {
pub unsafe fn CNC_Action(this: *mut Self, mut flags: u32, key: *mut i32) -> i32 {
        return (unsafe { (*this).Action(flags, key) });
    }
pub unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        let mut cell: i32 = 0_i32;
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut cellx: i32 = 0_i32;
        let mut celly: i32 = 0_i32;
        let mut shadow: bool = false;
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut action: ActionType = ActionType_ACTION_NONE;
        if (*Map_33_get_mut()).IsSidebarActive {
            (unsafe {
                MapClass::Help_Text(
                    &raw mut (*Map_33_get_mut()),
                    0,
                )
            });
        }
        if !((*Map_33_get_mut()).get_IsRadarActive() != 0) {
            if (*Map_33_get_mut()).IsSidebarActive {
                (unsafe {
                    MapClass::Override_Mouse_Shape_4(
                        &raw mut (*Map_33_get_mut()),
                        (MouseType_MOUSE_NORMAL as i32),
                        true,
                    )
                });
            }
            return ((false) as i32);
        }
        if ((unsafe {
            RadarClass::Is_Player_Names((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut RadarClass),
            )
        }) != 0)
        {
            (unsafe { GadgetClass::Action((self as *mut RadarClass_TacticalClass as *mut GadgetClass), 0_u32, key) });
            return ((true) as i32);
        }
        if (((flags) & (((((1) | (4)) | (16)) | (64)) as u32)) != 0) {
            x = (*(*_Kbd_8_get_mut())).MouseQX;
            y = (*(*_Kbd_8_get_mut())).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_34() });
            y = (unsafe { Get_Mouse_Y_35() });
        }
        let result: i32 = (unsafe {
            RadarClass::Click_In_Radar((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut RadarClass),
                &mut x,
                &mut y,
                false,
            )
        });
        if ((result) == (1)) {
            cell = (unsafe {
                RadarClass::Click_Cell_Calc(&mut *(&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut RadarClass), x, y)
            });
            if ((cell) != (-1_i32)) {
                shadow = ((!(unsafe {
                    CellClass::Is_Visible(
                        &raw mut (*(unsafe {
                            DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
                                cell,
                            )
                        })),
                        (*PlayerPtr_11_get_mut()),
                    )
                })) && (!(*Debug_Unshroud_17_get_mut())));
                cellx = 12;
                celly = 12;
                if !(shadow) {
                    object = (unsafe {
                        DisplayClass::Cell_Object((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
                            cell,
                            &mut cellx,
                            &mut celly,
                        )
                    });
                }
                if ((unsafe {
                    SelectedListClass::Count(
                        &raw mut (*CurrentObject_14_get_mut()),
                    )
                }) != 0)
                {
                    if !(object).is_null() {
                        action = (unsafe {
                            ObjectClass::What_Action_5(
                                &raw mut (*(unsafe {
                                    SelectedListClass::operator_index(
                                        &raw mut (*CurrentObject_14_get_mut()),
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
                                        &raw mut (*CurrentObject_14_get_mut()),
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
                                &raw mut (*Map_33_get_mut()),
                            )
                        });
                    }
                    if (((flags) & (8_u32)) != 0) {
                        (unsafe {
                            MapClass::Mouse_Left_Up_7(
                                &raw mut (*Map_33_get_mut()),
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
                                &raw mut (*Map_33_get_mut()),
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
                            !((*Map_33_get_mut()).get_IsZoomed()
                                != 0);
                        MapClass::Set_Default_Mouse(
                            &raw mut (*Map_33_get_mut()),
                            (MouseType_MOUSE_RADAR_CURSOR as i32),
                            _zoomed,
                        )
                    });
                    if (((flags) & (1_u32)) != 0) {
                        cell = (unsafe {
                            RadarClass::Click_Cell_Calc(&mut *(&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut RadarClass), x, y)
                        });
                        if ((cell) != (-1_i32)) {
                            let mut cellx: i32 = (unsafe { Cell_X_36(cell) });
                            let mut celly: i32 = (unsafe { Cell_Y_37(cell) });
                            cellx -= ((unsafe {
                                Lepton_To_Cell_38(
                                    (*Map_33_get_mut())
                                        .TacLeptonWidth,
                                )
                            }) / (2));
                            cellx = (if ((cellx)
                                > ((*Map_33_get_mut())
                                    .MapCellX))
                            {
                                (cellx)
                            } else {
                                ((*Map_33_get_mut()).MapCellX)
                            });
                            celly -= ((unsafe {
                                Lepton_To_Cell_38(
                                    (*Map_33_get_mut())
                                        .TacLeptonHeight,
                                )
                            }) / (2));
                            celly = (if ((celly)
                                > ((*Map_33_get_mut())
                                    .MapCellY))
                            {
                                (celly)
                            } else {
                                ((*Map_33_get_mut()).MapCellY)
                            });
                            cell = (unsafe { XY_Cell_39(cellx, celly) });
                            shadow = ((!(unsafe {
                                CellClass::Is_Visible(
                                    &raw mut (*(unsafe {
                                        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
                                            cell,
                                        )
                                    })),
                                    (*PlayerPtr_11_get_mut()),
                                )
                            })) && (!(*Debug_Unshroud_17_get_mut())));
                            (unsafe {
                                RadarClass::Set_Tactical_Position(&mut *(&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut RadarClass), (unsafe { Cell_Coord_40(cell) }))
                            });
                            cell = (unsafe {
                                Coord_Cell_41(
                                    (*Map_33_get_mut())
                                        .DesiredTacticalCoord,
                                )
                            });
                            (*Map_33_get_mut()).DispIsToRedraw =
                                (true as u32);
                            (unsafe {
                                DisplayClass::Flag_To_Redraw((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
                                    true,
                                )
                            });
                            (*Map_33_get_mut()).set_SpecialRadarFrame( 4_u32);
                        }
                    }
                    if (((flags) & (16_u32)) != 0) {
                        (unsafe {
                            RadarClass::Zoom_Mode((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut RadarClass),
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
                    &raw mut (*Map_33_get_mut()),
                    (MouseType_MOUSE_NORMAL as i32),
                    true,
                )
            });
        }
        (unsafe { GadgetClass::Action((self as *mut RadarClass_TacticalClass as *mut GadgetClass), 0_u32, key) });
        return ((true) as i32);
    }
}
impl Default for RadarClass_TacticalClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadarClass_TacticalClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RadarClass {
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
    pub DispIsToRedraw: u32,
    pub IsToUpdate: u32,
    pub Cells: *mut CellClass,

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
    /// Packed bitfields: IsToRedraw bits 0..1, RadarCursorRedraw bits 1..2, DoesRadarExist bits 2..3, IsRadarActive bits 3..4, IsRadarActivating bits 4..5, IsRadarDeactivating bits 5..6, SpecialRadarFrame bits 6..9, RadarAnimFrame bits 9..15.
    Bits_IsToRedraw: u32,
    RadarX: u32,
    RadarY: u32,
    RadarCell: u32,
    BaseX: u32,
    BaseY: u32,
    RadarWidth: u32,
    RadarCellWidth: u32,
    RadarHeight: u32,
    RadarCellHeight: u32,
    /// Packed bitfields: IsZoomed bits 0..1, IsPlayerNames bits 1..2.
    Bits_IsZoomed: u32,
    PixelPtr: u32,
    ZoomFactor: i32,
    PixelStack: [i32; 200],
}
impl RadarClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_RadarCursorRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_RadarCursorRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_DoesRadarExist(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_DoesRadarExist(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsRadarActive(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRadarActive(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsRadarActivating(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRadarActivating(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRadarDeactivating(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRadarDeactivating(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_SpecialRadarFrame(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 6) & 0x7u32) as u32)
    }

    #[inline]
    pub fn set_SpecialRadarFrame(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x7u32) << 6)) | ((((value & 0x7u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_RadarAnimFrame(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 9) & 0x3fu32) as u32)
    }

    #[inline]
    pub fn set_RadarAnimFrame(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x3fu32) << 9)) | ((((value & 0x3fu32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsZoomed(&self) -> u32 {
        (((self.Bits_IsZoomed >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZoomed(&mut self, value: u32) {
        self.Bits_IsZoomed = (self.Bits_IsZoomed & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsPlayerNames(&self) -> u32 {
        (((self.Bits_IsZoomed >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlayerNames(&mut self, value: u32) {
        self.Bits_IsZoomed = (self.Bits_IsZoomed & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl RadarClass {
pub unsafe fn Is_Radar_Active(this: *mut Self) -> bool {
        return ((*this).get_IsRadarActive() != 0);
    }
pub unsafe fn Is_Radar_Activating(this: *mut Self) -> bool {
        return ((*this).get_IsRadarActivating() != 0);
    }
pub unsafe fn Is_Radar_Existing(this: *mut Self) -> bool {
        return (((*this).get_DoesRadarExist()) != 0);
    }
pub unsafe fn Is_Player_Names(this: *mut Self) -> i32 {
        return ((*this).get_IsPlayerNames() as i32);
    }
pub unsafe fn Is_Zoomed(this: *mut Self) -> i32 {
        return ((*this).get_IsZoomed() as i32);
    }
pub unsafe fn One_Time(&mut self) {
        let factor: i32 = (unsafe { Get_Resolution_Factor_30() });
        self.RadWidth = ((80) << (factor));
        self.RadHeight = ((70) << (factor));
        self.RadX = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*SeenBuff_0_get_mut()),
            )
        }) - (self.RadWidth));
        self.RadY = ((unsafe {
            MapClass::Get_Tab_Height(
                &raw mut (*Map_33_get_mut()),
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
        (unsafe { DisplayClass::One_Time((self as *mut RadarClass as *mut DisplayClass)) });
        (*RadarButton_32_get_mut()).X =
            ((self.RadX) + (self.RadOffX));
        (*RadarButton_32_get_mut()).Y =
            ((self.RadY) + (self.RadOffY));
        (*RadarButton_32_get_mut()).Width = self.RadIWidth;
        (*RadarButton_32_get_mut()).Height = self.RadIHeight;
    }
pub unsafe fn Init_Clear(&mut self) {
        (unsafe { DisplayClass::Init_Clear((self as *mut RadarClass as *mut DisplayClass)) });
        self.set_IsRadarActive( (false as u32));
        self.set_IsToRedraw( (true as u32));
        self.set_RadarCursorRedraw( (true as u32));
        self.set_IsRadarActivating( (false as u32));
        self.set_IsRadarDeactivating( (false as u32));
        self.set_DoesRadarExist( (false as u32));
        self.PixelPtr = 0_u32;
        self.set_IsPlayerNames( (false as u32));
        if (self.MapCellWidth != 0) || (self.MapCellHeight != 0) {
            self.set_IsZoomed( (false as u32));
            (unsafe {
                RadarClass::Zoom_Mode(
                    (self as *mut RadarClass),
                    (unsafe {
                        Coord_Cell_41(
                            (*Map_33_get_mut()).TacticalCoord,
                        )
                    }),
                )
            });
        }
    }
pub unsafe fn Radar_Activate(this: *mut Self, mut control: i32) -> bool {
        let mut old: bool = ((*this).get_IsRadarActive() != 0);
        'switch: {
            match { control } {
                __v if __v == -1_i32 => {
                    {
                        let mut temp: i32 =
                            ((((*this).get_IsRadarActive() as i32) == (false as i32)) as i32);
                        if (temp != 0) {
                            (unsafe { RadarClass::Radar_Activate(this, 1) });
                        } else {
                            (unsafe { RadarClass::Radar_Activate(this, 0) });
                        }
                    }
                    break 'switch;
                }
                __v if __v == 0 => {
                    if (*Map_33_get_mut()).IsSidebarActive {
                        if ((*this).get_IsRadarActive() != 0) && (!((*this).get_IsRadarDeactivating() != 0)) {
                            (*this).set_IsRadarDeactivating( (true as u32));
                            (*this).set_IsRadarActive( (false as u32));
                            if (((*this).get_IsRadarActivating() as i32) == (true as i32)) {
                                (*this).set_IsRadarActivating( (false as u32));
                            } else {
                                (*this).set_RadarAnimFrame(
                                    (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as u32));
                            }
                        }
                    } else {
                        (unsafe { RadarClass::Radar_Activate(this, 2) });
                    }
                    return (old);
                }
                __v if __v == 1 => {
                    if (*Map_33_get_mut()).IsSidebarActive {
                        if (!((*this).get_IsRadarActivating() != 0)) && (!((*this).get_IsRadarActive() != 0)) {
                            (*this).set_IsRadarActivating( (true as u32));
                            if (((*this).get_IsRadarDeactivating() as i32) == (true as i32)) {
                                (*this).set_IsRadarDeactivating( (false as u32));
                            } else {
                                if ((*this).get_DoesRadarExist() != 0) {
                                    (*this).set_RadarAnimFrame(
                                        (RadarClass_RadarClassEnums_MAX_RADAR_FRAMES as u32));
                                } else {
                                    (*this).set_RadarAnimFrame( 0_u32);
                                }
                            }
                        }
                    } else {
                        (unsafe { RadarClass::Radar_Activate(this, 3) });
                    }
                    return (old);
                }
                __v if __v == 2 => {
                    if (((*GameToPlay_25_get_mut()) as i32)
                        == (GameType_GAME_NORMAL as i32))
                    {
                        (unsafe {
                            GadgetClass::Disable(
                                &raw mut (*Map_33_get_mut())
                                    .Zoom,
                            )
                        });
                    }
                    (*this).set_IsRadarActive( (false as u32));
                    (*this).set_IsRadarActivating( (false as u32));
                    (*this).set_IsRadarDeactivating( (false as u32));
                    break 'switch;
                }
                __v if __v == 3 => {
                    if (((*GameToPlay_25_get_mut()) as i32)
                        == (GameType_GAME_NORMAL as i32))
                    {
                        (unsafe {
                            GadgetClass::Enable(
                                &raw mut (*Map_33_get_mut())
                                    .Zoom,
                            )
                        });
                    }
                    (*this).set_IsRadarActive( (true as u32));
                    (*this).set_IsRadarActivating( (false as u32));
                    (*this).set_IsRadarDeactivating( (false as u32));
                    break 'switch;
                }
                __v if __v == 4 => {
                    (*this).set_IsRadarActive( (false as u32));
                    (*this).set_IsRadarActivating( (false as u32));
                    (*this).set_IsRadarDeactivating( (false as u32));
                    (*this).set_DoesRadarExist( (false as u32));
                    (unsafe { DisplayClass::Flag_To_Redraw((this as *mut DisplayClass), false) });
                    (*this).set_IsToRedraw( (true as u32));
                    break 'switch;
                }
                _ => {}
            }
        };
        if (((*this).get_IsRadarActive() as i32) != (old as i32)) {
            (*this).set_IsToRedraw( (true as u32));
            (unsafe { DisplayClass::Flag_To_Redraw((this as *mut DisplayClass), false) });
        }
        (*FullRedraw_42_get_mut()) =
            ((*this).get_IsRadarActive() != 0);
        return (old);
    }
pub unsafe fn Draw_It(&mut self, mut forced: bool) {
        (unsafe { DisplayClass::Draw_It((self as *mut RadarClass as *mut DisplayClass), forced) });
    }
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
                    DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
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
                    DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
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
                    &raw mut (*(*LogicPage_2_get_mut())),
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
                'loop__2: while ((lp2) < (listidx)) {
                    'for_body_2: {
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
                        &mut (*_IconStage_43_get_mut()),
                    )
                });
                (unsafe {
                    let _scalex: i32 = (*this).ZoomFactor;
                    let _scaley: i32 = (*this).ZoomFactor;
                    GraphicViewPortClass::Scale_18(
                        (&raw mut (*_IconStage_43_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                        &mut (*(*LogicPage_2_get_mut())),
                        0,
                        0,
                        x,
                        y,
                        3,
                        3,
                        _scalex,
                        _scaley,
                        1,
                        ((&mut (*FadingBrighten_3_get_mut())
                            [(0) as usize] as *mut u8) as *mut u8
                            as *mut c_char),
                    )
                });
            }
            lp.postfix_inc();
        }
    }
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
                    DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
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
                            (*PlayerPtr_11_get_mut()),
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
                                        &raw mut (*(*LogicPage_2_get_mut())),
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
                                    &mut (*(*LogicPage_2_get_mut())),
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
pub unsafe fn Render_Overlay(
        this: *mut Self,
        mut cell: i32,
        mut x: i32,
        mut y: i32,
        mut size: i32,
    ) {
        let mut overlay: OverlayType =
            (*(unsafe { DisplayClass::operator_index((&raw mut (*this) as *mut RadarClass as *mut DisplayClass), cell) })).Overlay;
        if ((overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let mut otype: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference(overlay) }).cast_const();
            if (*otype).IsRadarVisible {
                let mut icon: *mut u8 = (unsafe {
                    OverlayTypeClass::Radar_Icon(
                        &raw const (*otype),
                        (*(unsafe { DisplayClass::operator_index((&raw mut (*this) as *mut RadarClass as *mut DisplayClass), cell) }))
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
                        &mut (*_IconStage_43_get_mut()),
                    )
                });
                if (*otype).IsTiberium {
                    (unsafe {
                        let _scalex: i32 = size;
                        let _scaley: i32 = size;
                        GraphicViewPortClass::Scale_18(
                            (&raw mut (*_IconStage_43_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                            &mut (*(*LogicPage_2_get_mut())),
                            0,
                            0,
                            x,
                            y,
                            3,
                            3,
                            _scalex,
                            _scaley,
                            1,
                            ((&mut (*FadingGreen_4_get_mut())
                                [(0) as usize] as *mut u8) as *mut u8
                                as *mut c_char),
                        )
                    });
                } else {
                    (unsafe {
                        let _scalex: i32 = size;
                        let _scaley: i32 = size;
                        GraphicViewPortClass::Scale_18(
                            (&raw mut (*_IconStage_43_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                            &mut (*(*LogicPage_2_get_mut())),
                            0,
                            0,
                            x,
                            y,
                            3,
                            3,
                            _scalex,
                            _scaley,
                            1,
                            ((&mut (*FadingBrighten_3_get_mut())[(0) as usize] as *mut u8) as *mut u8
                                as *mut c_char),
                        )
                    });
                }
            }
        }
    }
pub unsafe fn Zoom_Mode(this: *mut Self, mut cell: i32) {
        let mut map_c_width: i32 = 0_i32;
        let mut map_c_height: i32 = 0_i32;
        (*this).set_IsZoomed( (!((*this).get_IsZoomed() != 0) as u32));
        (*this).BaseX = 0_u32;
        (*this).BaseY = 0_u32;
        if !((*this).get_IsZoomed() != 0) {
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
        (*this).set_IsToRedraw( (true as u32));
        (unsafe { DisplayClass::Flag_To_Redraw((this as *mut DisplayClass), false) });
        (*FullRedraw_42_get_mut()) = true;
    }
pub unsafe fn Plot_Radar_Pixel(this: *mut Self, mut cell: i32) {
        if ((cell) == (-1_i32)) {
            cell = 1;
        }
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        if (!((*this).get_IsRadarActive() != 0)) || ((cell as u32) > (((64) * (64)) as u32)) {
            return;
        }
        if (!(unsafe { DisplayClass::In_Radar((this as *mut DisplayClass), cell) }))
            || (!(unsafe { RadarClass::Cell_On_Radar(this, cell) }))
        {
            return;
        }
        x = ((((unsafe { Cell_X_36(cell) }) as u32).wrapping_sub((*this).RadarX)) as i32);
        y = ((((unsafe { Cell_Y_37(cell) }) as u32).wrapping_sub((*this).RadarY)) as i32);
        if ((unsafe {
            GraphicViewPortClass::Lock(
                &raw mut (*(*LogicPage_2_get_mut())),
            )
        }) != 0)
        {
            let mut cellptr: *mut CellClass =
                (&mut (*(unsafe { DisplayClass::operator_index((&raw mut (*this) as *mut RadarClass as *mut DisplayClass), cell) }))
                    as *mut CellClass);
            x = (((((((*this).RadX) + ((*this).RadOffX)) as u32).wrapping_add((*this).BaseX))
                .wrapping_add((((x) * ((*this).ZoomFactor)) as u32))) as i32);
            y = (((((((*this).RadY) + ((*this).RadOffY)) as u32).wrapping_add((*this).BaseY))
                .wrapping_add((((y) * ((*this).ZoomFactor)) as u32))) as i32);
            let mut color: i32 = (ColorType_TBLACK as i32);
            if ((*(unsafe { DisplayClass::operator_index((&raw mut (*this) as *mut RadarClass as *mut DisplayClass), cell) })).IsVisible)
                || (*Debug_Unshroud_17_get_mut())
            {
                color = (unsafe { CellClass::Cell_Color(&raw mut (*cellptr), true) });
            } else {
                color = (ColorType_BLACK as i32);
            }
            if ((color) == (ColorType_TBLACK as i32)) {
                if (((*this).ZoomFactor) > (1)) {
                    let mut ptr: *const c_void = std::ptr::null();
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
                        let _source: *const c_void =
                            ((&mut offset as *mut i32) as *const c_void);
                        let _size: usize = ::std::mem::size_of::<i32>();
                        Mem_Copy_10(
                            (unsafe { Add_Long_To_Pointer_9((ptr as *mut c_void), 28) }),
                            _source,
                            _size,
                        )
                    });
                    (unsafe {
                        let _dest: *mut c_void = (unsafe {
                            Add_Long_To_Pointer_9((ptr as *mut c_void), ((offset) + (icon)))
                        });
                        let _source: *const c_void =
                            ((&mut icon as *mut i32) as *const c_void);
                        Mem_Copy_10(_dest, _source, ::std::mem::size_of::<c_char>())
                    });
                    icon &= 255;
                    (unsafe {
                        let _source: *const c_void =
                            ((&mut offset as *mut i32) as *const c_void);
                        let _size: usize = ::std::mem::size_of::<i32>();
                        Mem_Copy_10(
                            (unsafe { Add_Long_To_Pointer_9((ptr as *mut c_void), 12) }),
                            _source,
                            _size,
                        )
                    });
                    ptr = (unsafe {
                        Add_Long_To_Pointer_9(
                            (ptr as *mut c_void),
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
                            &mut (*_TileStage_44_get_mut()),
                        )
                    });
                    (unsafe {
                        let _scalex: i32 = (*this).ZoomFactor;
                        let _scaley: i32 = (*this).ZoomFactor;
                        GraphicViewPortClass::Scale_17(
                            (&raw mut (*_TileStage_44_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                            &mut (*(*LogicPage_2_get_mut())),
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
                            &raw mut (*(*LogicPage_2_get_mut())),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            Fat_Put_Pixel_48(
                                x,
                                y,
                                (unsafe { CellClass::Cell_Color(&raw mut (*cellptr), false) }),
                                (*this).ZoomFactor,
                                &mut (*(*LogicPage_2_get_mut())),
                            )
                        });
                        (unsafe {
                            GraphicViewPortClass::Unlock(
                                &raw mut (*(*LogicPage_2_get_mut())),
                            )
                        });
                    }
                }
            } else {
                if ((unsafe {
                    GraphicViewPortClass::Lock(
                        &raw mut (*(*LogicPage_2_get_mut())),
                    )
                }) != 0)
                {
                    (unsafe {
                        Fat_Put_Pixel_48(
                            x,
                            y,
                            color,
                            (*this).ZoomFactor,
                            &mut (*(*LogicPage_2_get_mut())),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Unlock(
                            &raw mut (*(*LogicPage_2_get_mut())),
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
                    &raw mut (*(*LogicPage_2_get_mut())),
                )
            });
        }
    }
pub unsafe fn Radar_Pixel(this: *mut Self, mut cell: i32) {
        if (((*this).get_IsRadarActive() != 0)
            && ((*Map_33_get_mut()).IsSidebarActive))
            && (unsafe { RadarClass::Cell_On_Radar(this, cell) })
        {
            (*this).set_IsToRedraw( (true as u32));
            (*(unsafe { DisplayClass::operator_index((&raw mut (*this) as *mut RadarClass as *mut DisplayClass), cell) })).IsPlot = true;
            if (((*this).PixelPtr) < (RadarClass_PixelStackEnums_PIXELSTACK as u32)) {
                (*this).PixelStack[((*this).PixelPtr.postfix_inc()) as usize] = cell;
            }
        }
    }
pub unsafe fn Click_In_Radar(
        this: *mut Self,
        ptr_x: *mut i32,
        ptr_y: *mut i32,
        mut change: bool,
    ) -> i32 {
        let mut x: i32 = (*ptr_x);
        let mut y: i32 = (*ptr_y);
        if (!((*this).get_IsRadarActive() != 0))
            || (!((*Map_33_get_mut()).IsSidebarActive))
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
pub unsafe fn Click_Cell_Calc(&mut self, mut x: i32, mut y: i32) -> i32 {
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
            DisplayClass::Click_Cell_Calc((self as *mut RadarClass as *mut DisplayClass).cast_const(), x, y)
        });
    }
pub unsafe fn Map_Cell(&mut self, mut cell: i32, mut house: *mut HouseClass, and_for_allies: bool) -> bool {
        if (unsafe {
            DisplayClass::Map_Cell_10((self as *mut RadarClass as *mut DisplayClass), cell, house, and_for_allies)
        }) {
            (unsafe { RadarClass::Radar_Pixel((self as *mut RadarClass), cell) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Cursor_Cell(this: *mut Self, mut cell: i32, mut value: i32) {
        let mut temp: i32 = ((*(unsafe { DisplayClass::operator_index((&raw mut (*this) as *mut RadarClass as *mut DisplayClass), cell) }))
            .IsRadarCursor as i32);
        if (unsafe { DisplayClass::In_Radar((this as *mut DisplayClass), cell) }) && ((temp) != (value)) {
            (*(unsafe { DisplayClass::operator_index((&raw mut (*this) as *mut RadarClass as *mut DisplayClass), cell) })).IsRadarCursor =
                (value != 0);
            if ((value) == (0)) {
                (unsafe { RadarClass::Plot_Radar_Pixel(this, cell) });
            }
        }
    }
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
pub unsafe fn Cell_XY_To_Radar_Pixel(
        this: *mut Self,
        mut cellx: i32,
        mut celly: i32,
        mut x: *mut i32,
        mut y: *mut i32,
    ) {
        (*x) = ((((cellx as u32).wrapping_sub((*this).RadarX))
            .wrapping_mul(((*this).ZoomFactor as u32))) as i32);
        (*y) = ((((celly as u32).wrapping_sub((*this).RadarY))
            .wrapping_mul(((*this).ZoomFactor as u32))) as i32);
    }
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
            && ((*_last_pos_49_get_mut()) == (tac_cell)))
            && ((*_last_frame_50_get_mut())
                == ((*this).get_SpecialRadarFrame() as i32)))
            && (!(forced != 0))
        {
            return;
        }
        if ((*_last_pos_49_get_mut()) != (-1_i32)) {
            let mut last_cell_x: i32 = (unsafe {
                Cell_X_36((*_last_pos_49_get_mut()))
            });
            let mut last_cell_y: i32 = (unsafe {
                Cell_Y_37((*_last_pos_49_get_mut()))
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
            x1 -= (*_last_frame_50_get_mut());
            y1 -= (*_last_frame_50_get_mut());
            x2 += (*_last_frame_50_get_mut());
            y2 += (*_last_frame_50_get_mut());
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
        x1 -= ((*this).get_SpecialRadarFrame() as i32);
        y1 -= ((*this).get_SpecialRadarFrame() as i32);
        x2 += ((*this).get_SpecialRadarFrame() as i32);
        y2 += ((*this).get_SpecialRadarFrame() as i32);
        (unsafe { RadarClass::Mark_Radar(this, x1, y1, x2, y2, 1, barlen) });
        oldpage = (unsafe {
            Set_Logic_Page_51(&mut (*HidPage_1_get_mut()))
        });
        let mut draw_window: GraphicViewPortClass = std::mem::zeroed();
    GraphicViewPortClass::construct_1(&raw mut draw_window,
                ((unsafe {
                    GraphicViewPortClass::Get_Graphic_Buffer(
                        &raw mut (*(*LogicPage_2_get_mut())),
                    )
                }) as *mut c_void),
                (((((((*this).RadX) + ((*this).RadOffX)) as u32).wrapping_add((*this).BaseX))
                    .wrapping_add(
                        ((unsafe {
                            GraphicViewPortClass::Get_XPos(
                                &raw mut (*(*LogicPage_2_get_mut())),
                            )
                        }) as u32)
                    )) as i32),
                (((((((*this).RadY) + ((*this).RadOffY)) as u32).wrapping_add((*this).BaseY))
                    .wrapping_add(
                        ((unsafe {
                            GraphicViewPortClass::Get_YPos(
                                &raw mut (*(*LogicPage_2_get_mut())),
                            )
                        }) as u32)
                    )) as i32),
                ((*this).RadarWidth as i32),
                ((*this).RadarHeight as i32)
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
        (*_last_pos_49_get_mut()) = tac_cell;
        (*_last_frame_50_get_mut()) =
            ((*this).get_SpecialRadarFrame() as i32);
        (*this).set_RadarCursorRedraw( 0_u32);
    }
pub unsafe fn Radar_Anim(this: *mut Self) {
        if ((*this).get_IsPlayerNames() != 0) {
            return;
        }
        if !((*Map_33_get_mut()).IsSidebarActive) {
            return;
        }
        let mut oldpage: *mut GraphicViewPortClass = (unsafe {
            Set_Logic_Page_51(&mut (*HidPage_1_get_mut()))
        });
        let mut draw_window: GraphicViewPortClass = std::mem::zeroed();
    GraphicViewPortClass::construct_1(&raw mut draw_window,
                ((unsafe {
                    GraphicViewPortClass::Get_Graphic_Buffer(
                        &raw mut (*(*LogicPage_2_get_mut())),
                    )
                }) as *mut c_void),
                ((((*this).RadX) + ((*this).RadOffX))
                    + (unsafe {
                        GraphicViewPortClass::Get_XPos(
                            &raw mut (*(*LogicPage_2_get_mut())),
                        )
                    })),
                ((((*this).RadY) + ((*this).RadOffY))
                    + (unsafe {
                        GraphicViewPortClass::Get_YPos(
                            &raw mut (*(*LogicPage_2_get_mut())),
                        )
                    })),
                (*this).RadIWidth,
                (*this).RadIHeight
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
            let _frame: i32 = ((*this).get_RadarAnimFrame() as i32);
            let _x: i32 = (*this).RadX;
            let _y: i32 = (((*this).RadY) + (1));
            CC_Draw_Shape_54(
                (*RadarAnim_31_get_mut()),
                _frame,
                _x,
                _y,
                0,
                0,
            )
        });
        (unsafe { DisplayClass::Flag_To_Redraw((this as *mut DisplayClass), false) });
        (unsafe { Set_Logic_Page_52(oldpage) });
    }
pub unsafe fn AI(&mut self, input: *mut i32, mut x: i32, mut y: i32) {
        if ((self.get_IsRadarActive() != 0)
            && ((*Map_33_get_mut()).IsSidebarActive))
            && (self.get_SpecialRadarFrame() != 0)
        {
            { let __bf_old = self.get_SpecialRadarFrame(); self.set_SpecialRadarFrame(__bf_old.wrapping_sub(1)); __bf_old };
            self.set_RadarCursorRedraw( 1_u32);
            self.set_IsToRedraw( 1_u32);
            (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass as *mut DisplayClass), false) });
        }
        if (self.get_IsRadarActivating() != 0) {
            if !(self.get_DoesRadarExist() != 0) {
                { let __bf_old = self.get_RadarAnimFrame(); self.set_RadarAnimFrame(__bf_old.wrapping_add(1)); __bf_old };
                if ((self.get_RadarAnimFrame() as i32)
                    < (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32))
                {
                    self.set_IsToRedraw( (true as u32));
                    (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass as *mut DisplayClass), false) });
                } else {
                    self.set_DoesRadarExist( (true as u32));
                    (unsafe { RadarClass::Radar_Activate((self as *mut RadarClass), 3) });
                }
            } else {
                { let __bf_old = self.get_RadarAnimFrame(); self.set_RadarAnimFrame(__bf_old.wrapping_sub(1)); __bf_old };
                if ((self.get_RadarAnimFrame() as i32)
                    > (RadarClass_RadarClassEnums_RADAR_ACTIVATED_FRAME as i32))
                {
                    self.set_IsToRedraw( (true as u32));
                    (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass as *mut DisplayClass), false) });
                } else {
                    (unsafe { RadarClass::Radar_Activate((self as *mut RadarClass), 3) });
                }
            }
        }
        if (self.get_IsRadarDeactivating() != 0) {
            { let __bf_old = self.get_RadarAnimFrame(); self.set_RadarAnimFrame(__bf_old.wrapping_add(1)); __bf_old };
            if ((self.get_RadarAnimFrame() as i32)
                == (RadarClass_RadarClassEnums_MAX_RADAR_FRAMES as i32))
            {
                self.set_IsRadarDeactivating( (false as u32));
            } else {
                self.set_IsToRedraw( (true as u32));
                (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass as *mut DisplayClass), false) });
            }
        }
        (unsafe { DisplayClass::AI((self as *mut RadarClass as *mut DisplayClass), input, x, y) });
    }
pub unsafe fn Refresh_Cells(&mut self, mut cell: i32, list: *const i16) {
        if (((*list) as i32) == (32766)) {
            self.set_IsToRedraw( (true as u32));
            (unsafe { DisplayClass::Flag_To_Redraw((self as *mut RadarClass as *mut DisplayClass), false) });
        }
        (unsafe { DisplayClass::Refresh_Cells((self as *mut RadarClass as *mut DisplayClass), cell, list) });
    }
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
            if ((*Map_33_get_mut()).IsSidebarActive)
                && ((*Map_33_get_mut()).get_IsRadarActive() != 0)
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
                    if ((*OverlappedVideoBlits_23_get_mut())
                        != 0)
                        || (!((unsafe {
                            GraphicBufferClass::Get_IsDirectDraw(
                                &raw mut (*HidPage_1_get_mut()),
                            )
                        }) != 0))
                    {
                        (unsafe {
                            let _dest: *mut GraphicViewPortClass =
                                (&mut (*HidPage_1_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass);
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
                            GraphicViewPortClass::Blit_15((&raw mut (*HidPage_1_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                        let mut temp_surface: GraphicBufferClass = std::mem::zeroed();
                        (unsafe {
                            let _w: i32 = (((((*this).RadarWidth).wrapping_add(16_u32))
                                & (4294967280_u32))
                                as i32);
                            let _h: i32 = (((((*this).RadarHeight).wrapping_add(16_u32))
                                & (4294967280_u32))
                                as i32);
                            GraphicViewPortClass::Init((&raw mut temp_surface as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                            GraphicViewPortClass::Blit_15((&raw mut (*HidPage_1_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
                                (&mut temp_surface as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                            GraphicViewPortClass::Blit_15((&raw mut temp_surface as *mut GraphicBufferClass as *mut GraphicViewPortClass), (&mut (*HidPage_1_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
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
                                        'loop__3: while ((y) < ((*this).RadarCellHeight)) {
                                            'for_body_3: {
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
                                        'loop__4: while ((x) < ((*this).RadarCellWidth)) {
                                            'for_body_4: {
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
            (*this).set_RadarCursorRedraw( (*this).get_IsRadarActive());
            (*this).set_IsToRedraw( (*this).get_IsRadarActive());
            (unsafe { DisplayClass::Flag_To_Redraw((this as *mut DisplayClass), false) });
            if (((*this).ZoomFactor) > (4)) {
                (*FullRedraw_42_get_mut()) = (forced != 0);
            }
        } else {
            (*this).set_RadarCursorRedraw( (*this).get_IsRadarActive());
            (*this).set_IsToRedraw( (*this).get_IsRadarActive());
            (unsafe { DisplayClass::Flag_To_Redraw((this as *mut DisplayClass), false) });
        }
    }
pub unsafe fn Radar_Position(this: *mut Self) -> i32 {
        return (((*this).RadarCell) as i32);
    }
pub unsafe fn Set_Map_Dimensions(&mut self, mut x: i32, mut y: i32, w: i32, mut h: i32) {
        (unsafe {
            RadarClass::Set_Radar_Position((self as *mut RadarClass), (unsafe { XY_Cell_39(x, y) }))
        });
        (unsafe { DisplayClass::Set_Map_Dimensions((self as *mut RadarClass as *mut DisplayClass), x, y, w, h) });
    }
pub unsafe fn Set_Tactical_Position(&mut self, coord: u32) {
        (unsafe { DisplayClass::Set_Tactical_Position((self as *mut RadarClass as *mut DisplayClass), coord) });
        (unsafe {
            let _cell: i32 = (unsafe { Coord_Cell_41(self.DesiredTacticalCoord) });
            RadarClass::Set_Radar_Position((self as *mut RadarClass), _cell)
        });
    }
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
pub unsafe fn Player_Names(this: *mut Self, mut on: bool) {
        (*this).set_IsPlayerNames( (on as u32));
        (*this).set_IsToRedraw( (true as u32));
        if on {
            (unsafe { DisplayClass::Flag_To_Redraw((this as *mut DisplayClass), true) });
        } else {
            (unsafe { DisplayClass::Flag_To_Redraw((this as *mut DisplayClass), true) });
        }
    }
pub unsafe fn Draw_Names(this: *mut Self) {
        let mut c_idx: i32 = 0_i32;
        let mut house: i32 = 0_i32;
        let mut ptr: *mut HouseClass = std::ptr::null_mut();
        let mut y: i32 = 0_i32;
        let mut txt: [c_char; 40] = [(0 as c_char); 40];
        let mut id: u8 = 0_u8;
        let mut i: i32 = 0_i32;
        let mut h: i32 = 0_i32;
        let mut kills: i32 = 0_i32;
        let mut color: i32 = 0_i32;
        let mut style: i32 = 0_i32;
        let mut factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*SeenBuff_0_get_mut()),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        if !((*Map_33_get_mut()).IsSidebarActive) {
            return;
        }
        (unsafe {
            let _x: i32 = (*this).RadX;
            let _y: i32 = (((*this).RadY) + (1));
            CC_Draw_Shape_54(
                (*RadarAnim_31_get_mut()),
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
                &raw mut (*(*LogicPage_2_get_mut())),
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
                &raw mut (*(*LogicPage_2_get_mut())),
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
            < ((3) + (*MPlayerMax_18_get_mut())))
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
                    color = (*MPlayerTColors_19_get_mut())
                        [(c_idx) as usize];
                    style = (((6) | (16384)) | (16));
                }
                txt[(0) as usize] = (0 as c_char);
                if !((*ptr).IsHuman) {
                    (unsafe {
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%s".as_ptr(),
                            Box::new([CrtArg::Str(unsafe { Text_String_58(294) })]),
                        )
                    });
                } else {
                    id = (unsafe { Build_MPlayerID_59(c_idx, (*ptr).ActLike) });
                    i = 0;
                    'loop__5: while ((i)
                        < (*MPlayerCount_20_get_mut()))
                    {
                        'for_body_5: {
                            if ((id as i32)
                                == ((*MPlayerID_21_get_mut())
                                    [(i) as usize] as i32))
                            {
                                (unsafe {
                                    cnc_sprintf(
                                        txt.as_mut_ptr(),
                                        c"%s".as_ptr(),
                                        Box::new([CrtArg::Str(((*MPlayerNames_22_get_mut())[(i) as usize].as_mut_ptr()) as *const c_char)]),
                                    )
                                });
                                break 'loop__5;
                            }
                        }
                        i.postfix_inc();
                    }
                }
                if (cnc_strlen((txt.as_mut_ptr()).cast_const()) != 0) {
                    if ((cnc_strlen((txt.as_mut_ptr()).cast_const())) > (9_usize)) {
                        txt[(9) as usize] = ('.' as c_char);
                        txt[(10) as usize] = ('\0' as c_char);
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
                    'loop__6: while ((h) < (7)) {
                        'for_body_6: {
                            kills += (*ptr).UnitsKilled[(h) as usize];
                            kills += (*ptr).BuildingsKilled[(h) as usize];
                        }
                        h.postfix_inc();
                    }
                    (unsafe {
                        cnc_radar_sprintf_2d(txt.as_mut_ptr(), kills)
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
pub unsafe fn CNC_Button() -> *mut RadarClass_TacticalClass {
        return &mut (*RadarButton_32_get_mut());
    }
}
impl Default for RadarClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadarClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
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
    pub DispIsToRedraw: u32,
    pub IsToUpdate: u32,
    pub Cells: *mut CellClass,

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
    /// Packed bitfields: IsToRedraw bits 0..1, RadarCursorRedraw bits 1..2, DoesRadarExist bits 2..3, IsRadarActive bits 3..4, IsRadarActivating bits 4..5, IsRadarDeactivating bits 5..6, SpecialRadarFrame bits 6..9, RadarAnimFrame bits 9..15.
    Bits_IsToRedraw: u32,
    RadarX: u32,
    RadarY: u32,
    RadarCell: u32,
    BaseX: u32,
    BaseY: u32,
    RadarWidth: u32,
    RadarCellWidth: u32,
    RadarHeight: u32,
    RadarCellHeight: u32,
    /// Packed bitfields: IsZoomed bits 0..1, IsPlayerNames bits 1..2.
    Bits_IsZoomed: u32,
    PixelPtr: u32,
    ZoomFactor: i32,
    PixelStack: [i32; 200],
    pub IsSidebarActive: bool,
    pub Repair: GadgetClass,
    pub Upgrade: GadgetClass,
    pub Zoom: GadgetClass,
}
impl MapClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_RadarCursorRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_RadarCursorRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_DoesRadarExist(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_DoesRadarExist(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsRadarActive(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRadarActive(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsRadarActivating(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRadarActivating(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRadarDeactivating(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRadarDeactivating(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_SpecialRadarFrame(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 6) & 0x7u32) as u32)
    }

    #[inline]
    pub fn set_SpecialRadarFrame(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x7u32) << 6)) | ((((value & 0x7u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_RadarAnimFrame(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 9) & 0x3fu32) as u32)
    }

    #[inline]
    pub fn set_RadarAnimFrame(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x3fu32) << 9)) | ((((value & 0x3fu32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsZoomed(&self) -> u32 {
        (((self.Bits_IsZoomed >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZoomed(&mut self, value: u32) {
        self.Bits_IsZoomed = (self.Bits_IsZoomed & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsPlayerNames(&self) -> u32 {
        (((self.Bits_IsZoomed >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlayerNames(&mut self, value: u32) {
        self.Bits_IsZoomed = (self.Bits_IsZoomed & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RadarButton_32_SyncCell<T>(T);
impl<T> std::ops::Deref for RadarButton_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RadarButton_32_SyncCell<T> {}
unsafe impl<T> Send for RadarButton_32_SyncCell<T> {}

unsafe fn __static_init_RadarButton_32() -> RadarButton_32_SyncCell<RadarClass_TacticalClass> {
    RadarButton_32_SyncCell(unsafe {
        {
            let mut __v: RadarClass_TacticalClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static RadarButton_32: std::sync::OnceLock<RadarButton_32_SyncCell<RadarClass_TacticalClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RadarButton_32_get() -> &'static RadarClass_TacticalClass {
    &RadarButton_32.get_or_init(|| unsafe { __static_init_RadarButton_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RadarButton_32_get_mut() -> &'static mut RadarClass_TacticalClass {
    let cell = RadarButton_32.get_or_init(|| unsafe { __static_init_RadarButton_32() });
    &mut (*(cell as *const RadarButton_32_SyncCell<RadarClass_TacticalClass> as *mut RadarButton_32_SyncCell<RadarClass_TacticalClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RadarAnim_31_SyncCell<T>(T);
impl<T> std::ops::Deref for RadarAnim_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RadarAnim_31_SyncCell<T> {}
unsafe impl<T> Send for RadarAnim_31_SyncCell<T> {}

unsafe fn __static_init_RadarAnim_31() -> RadarAnim_31_SyncCell<*const c_void> {
    RadarAnim_31_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static RadarAnim_31: std::sync::OnceLock<RadarAnim_31_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RadarAnim_31_get() -> &'static *const c_void {
    &RadarAnim_31.get_or_init(|| unsafe { __static_init_RadarAnim_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RadarAnim_31_get_mut() -> &'static mut *const c_void {
    let cell = RadarAnim_31.get_or_init(|| unsafe { __static_init_RadarAnim_31() });
    &mut (*(cell as *const RadarAnim_31_SyncCell<*const c_void> as *mut RadarAnim_31_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FullRedraw_42_SyncCell<T>(T);
impl<T> std::ops::Deref for FullRedraw_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FullRedraw_42_SyncCell<T> {}
unsafe impl<T> Send for FullRedraw_42_SyncCell<T> {}

unsafe fn __static_init_FullRedraw_42() -> FullRedraw_42_SyncCell<bool> {
    FullRedraw_42_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static FullRedraw_42: std::sync::OnceLock<FullRedraw_42_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FullRedraw_42_get() -> &'static bool {
    &FullRedraw_42.get_or_init(|| unsafe { __static_init_FullRedraw_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FullRedraw_42_get_mut() -> &'static mut bool {
    let cell = FullRedraw_42.get_or_init(|| unsafe { __static_init_FullRedraw_42() });
    &mut (*(cell as *const FullRedraw_42_SyncCell<bool> as *mut FullRedraw_42_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _IconStage_43_SyncCell<T>(T);
impl<T> std::ops::Deref for _IconStage_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _IconStage_43_SyncCell<T> {}
unsafe impl<T> Send for _IconStage_43_SyncCell<T> {}

unsafe fn __static_init__IconStage_43() -> _IconStage_43_SyncCell<GraphicBufferClass> {
    _IconStage_43_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: GraphicBufferClass = std::mem::zeroed();
                GraphicBufferClass::construct_1(&raw mut __v, 3, 3);
                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static _IconStage_43: std::sync::OnceLock<_IconStage_43_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _IconStage_43_get() -> &'static GraphicBufferClass {
    &_IconStage_43.get_or_init(|| unsafe { __static_init__IconStage_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _IconStage_43_get_mut() -> &'static mut GraphicBufferClass {
    let cell = _IconStage_43.get_or_init(|| unsafe { __static_init__IconStage_43() });
    &mut (*(cell as *const _IconStage_43_SyncCell<GraphicBufferClass> as *mut _IconStage_43_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _TileStage_44_SyncCell<T>(T);
impl<T> std::ops::Deref for _TileStage_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _TileStage_44_SyncCell<T> {}
unsafe impl<T> Send for _TileStage_44_SyncCell<T> {}

unsafe fn __static_init__TileStage_44() -> _TileStage_44_SyncCell<GraphicBufferClass> {
    _TileStage_44_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: GraphicBufferClass = std::mem::zeroed();
                GraphicBufferClass::construct_1(&raw mut __v, 24, 24);
                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static _TileStage_44: std::sync::OnceLock<_TileStage_44_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _TileStage_44_get() -> &'static GraphicBufferClass {
    &_TileStage_44.get_or_init(|| unsafe { __static_init__TileStage_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _TileStage_44_get_mut() -> &'static mut GraphicBufferClass {
    let cell = _TileStage_44.get_or_init(|| unsafe { __static_init__TileStage_44() });
    &mut (*(cell as *const _TileStage_44_SyncCell<GraphicBufferClass> as *mut _TileStage_44_SyncCell<GraphicBufferClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _last_pos_49_SyncCell<T>(T);
impl<T> std::ops::Deref for _last_pos_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _last_pos_49_SyncCell<T> {}
unsafe impl<T> Send for _last_pos_49_SyncCell<T> {}

unsafe fn __static_init__last_pos_49() -> _last_pos_49_SyncCell<i32> {
    _last_pos_49_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static _last_pos_49: std::sync::OnceLock<_last_pos_49_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _last_pos_49_get() -> &'static i32 {
    &_last_pos_49.get_or_init(|| unsafe { __static_init__last_pos_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _last_pos_49_get_mut() -> &'static mut i32 {
    let cell = _last_pos_49.get_or_init(|| unsafe { __static_init__last_pos_49() });
    &mut (*(cell as *const _last_pos_49_SyncCell<i32> as *mut _last_pos_49_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _last_frame_50_SyncCell<T>(T);
impl<T> std::ops::Deref for _last_frame_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _last_frame_50_SyncCell<T> {}
unsafe impl<T> Send for _last_frame_50_SyncCell<T> {}

unsafe fn __static_init__last_frame_50() -> _last_frame_50_SyncCell<i32> {
    _last_frame_50_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static _last_frame_50: std::sync::OnceLock<_last_frame_50_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _last_frame_50_get() -> &'static i32 {
    &_last_frame_50.get_or_init(|| unsafe { __static_init__last_frame_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _last_frame_50_get_mut() -> &'static mut i32 {
    let cell = _last_frame_50.get_or_init(|| unsafe { __static_init__last_frame_50() });
    &mut (*(cell as *const _last_frame_50_SyncCell<i32> as *mut _last_frame_50_SyncCell<i32>)).0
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
            (*CNC_NextBufferId_61_get_mut()).postfix_inc(),
        );
        (&raw mut (*this).XPos).write(0);
        (&raw mut (*this).YPos).write(0);
        (&raw mut (*this).BackWidth).write(0);
        (unsafe { CNC_Ensure_62(this) });
    }
pub unsafe fn construct_1(
        this: *mut Self,
        mut buffer: *mut c_void,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Pixels).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_ID).write(
            (*CNC_NextBufferId_61_get_mut()).postfix_inc(),
        );
        (&raw mut (*this).XPos).write(x);
        (&raw mut (*this).YPos).write(y);
        (&raw mut (*this).BackWidth).write(0);
        let mut base: *mut GraphicBufferClass = (buffer as *mut GraphicBufferClass);
        if !(base).is_null() {
            (unsafe { CNC_Ensure_62((base as *mut GraphicViewPortClass)) });
            (*this).Pixels = (*base).Pixels;
            (*this).BackWidth = (*base).Width;
        } else {
            (unsafe { CNC_Ensure_62(this) });
        }
    }
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
pub unsafe fn Get_XPos(this: *mut Self) -> i32 {
        return (*this).XPos;
    }
pub unsafe fn Get_YPos(this: *mut Self) -> i32 {
        return (*this).YPos;
    }
pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return (this as *mut GraphicBufferClass);
    }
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
                'loop__7: while ((x) <= (x2)) {
                    'for_body_7: {
                        (unsafe { CNC_PutRaw_72(this, x, y, color) });
                    }
                    x.postfix_inc();
                }
            }
            y.postfix_inc();
        }
    }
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
                    'loop__8: while ((x) < ((*this).Width)) {
                        'for_body_8: {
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
            let mut __tmp_1 = { ((*this).Pixels as *mut c_void) };
            let mut byte_0 = __tmp_1 as *mut u8;
            for offset in 0..((((*this).Width) * ((*this).Height)) as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
    }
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
        (unsafe { CNC_Ensure_62((dest as *mut GraphicViewPortClass)) });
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
                'loop__9: while ((x) < (w)) {
                    'for_body_9: {
                        let mut xx: i32 = ((sx) + (x));
                        let mut dx2: i32 = ((dx) + (x));
                        if ((((xx) < (0)) || ((dx2) < (0))) || ((xx) >= ((*this).Width)))
                            || ((dx2) >= ((*dest).Width))
                        {
                            break 'for_body_9;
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
        mut table: *mut c_char,
    ) {
        (unsafe { CNC_ScaleImpl_74(this, dest, sx, sy, dx, dy, w, h, scalex, scaley, table) });
    }
pub unsafe fn Lock(this: *mut Self) -> i32 {
        (unsafe { CNC_Ensure_62(this) });
        return 1;
    }
pub unsafe fn Unlock(this: *mut Self) {}
pub unsafe fn Init(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
        mut size: i32,
        mut flags: GBC_Enum,
    ) -> i32 {
        if (!((*this).Pixels).is_null()) && (((*this).BackWidth) == (0)) {
            {
                let mut __p = (*this).Pixels;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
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
impl GraphicBufferClass {
pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32) {
        (*this).Width = w;
        (*this).Height = h;
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
    ) {
        (*this).Width = w;
        (*this).Height = h;
    }
pub unsafe fn construct_3(this: *mut Self, mut w: i32, mut h: i32, mut flags: GBC_Enum) {
        (*this).Width = w;
        (*this).Height = h;
    }
pub unsafe fn Get_IsDirectDraw(this: *mut Self) -> i32 {
        return 0;
    }
}
impl InfantryClass {
pub unsafe fn operator_eq(this: *mut Self, mut type_: InfantryType) -> bool {
        return (((*this).Type as i32) == (type_ as i32));
    }
}
impl DisplayClass {
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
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
pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        (unsafe { CNC_EnsureCells_87(this) });
        if ((cell) < (0)) || ((cell) >= ((64) * (64))) {
            return &mut (*(*this).Cells.offset((0) as isize));
        }
        return &mut (*(*this).Cells.offset((cell) as isize));
    }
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
pub unsafe fn Cell_Object(
        this: *mut Self,
        mut cell: i32,
        mut x: *mut i32,
        mut y: *mut i32,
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
        return (*CNC_ScriptedCellObject_69_get_mut());
    }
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
pub unsafe fn Map_Cell_10(
        this: *mut Self,
        mut cell: i32,
        mut house: *mut HouseClass,
        mut and_for_allies: bool,
    ) -> bool {
        return (unsafe { DisplayClass::Map_Cell_9((this as *mut DisplayClass), cell, house, true, and_for_allies) });
    }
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
        return ((*CNC_DisplayMapResult_68_get_mut()) != (0));
    }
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Record_63_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Record_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Record_63_SyncCell<T> {}
unsafe impl<T> Send for CNC_Record_63_SyncCell<T> {}

unsafe fn __static_init_CNC_Record_63() -> CNC_Record_63_SyncCell<CNC_Radar_Record> {
    CNC_Record_63_SyncCell(unsafe {  <CNC_Radar_Record>::default()
    })
}

/// The static, initialised exactly once.
pub static CNC_Record_63: std::sync::OnceLock<CNC_Record_63_SyncCell<CNC_Radar_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Record_63_get() -> &'static CNC_Radar_Record {
    &CNC_Record_63.get_or_init(|| unsafe { __static_init_CNC_Record_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Record_63_get_mut() -> &'static mut CNC_Radar_Record {
    let cell = CNC_Record_63.get_or_init(|| unsafe { __static_init_CNC_Record_63() });
    &mut (*(cell as *const CNC_Record_63_SyncCell<CNC_Radar_Record> as *mut CNC_Record_63_SyncCell<CNC_Radar_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_NextBufferId_61_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_NextBufferId_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_NextBufferId_61_SyncCell<T> {}
unsafe impl<T> Send for CNC_NextBufferId_61_SyncCell<T> {}

unsafe fn __static_init_CNC_NextBufferId_61() -> CNC_NextBufferId_61_SyncCell<i32> {
    CNC_NextBufferId_61_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_NextBufferId_61: std::sync::OnceLock<CNC_NextBufferId_61_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_NextBufferId_61_get() -> &'static i32 {
    &CNC_NextBufferId_61.get_or_init(|| unsafe { __static_init_CNC_NextBufferId_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_NextBufferId_61_get_mut() -> &'static mut i32 {
    let cell = CNC_NextBufferId_61.get_or_init(|| unsafe { __static_init_CNC_NextBufferId_61() });
    &mut (*(cell as *const CNC_NextBufferId_61_SyncCell<i32> as *mut CNC_NextBufferId_61_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_MouseX_64_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_MouseX_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_MouseX_64_SyncCell<T> {}
unsafe impl<T> Send for CNC_MouseX_64_SyncCell<T> {}

unsafe fn __static_init_CNC_MouseX_64() -> CNC_MouseX_64_SyncCell<i32> {
    CNC_MouseX_64_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_MouseX_64: std::sync::OnceLock<CNC_MouseX_64_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseX_64_get() -> &'static i32 {
    &CNC_MouseX_64.get_or_init(|| unsafe { __static_init_CNC_MouseX_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseX_64_get_mut() -> &'static mut i32 {
    let cell = CNC_MouseX_64.get_or_init(|| unsafe { __static_init_CNC_MouseX_64() });
    &mut (*(cell as *const CNC_MouseX_64_SyncCell<i32> as *mut CNC_MouseX_64_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_MouseY_65_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_MouseY_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_MouseY_65_SyncCell<T> {}
unsafe impl<T> Send for CNC_MouseY_65_SyncCell<T> {}

unsafe fn __static_init_CNC_MouseY_65() -> CNC_MouseY_65_SyncCell<i32> {
    CNC_MouseY_65_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_MouseY_65: std::sync::OnceLock<CNC_MouseY_65_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseY_65_get() -> &'static i32 {
    &CNC_MouseY_65.get_or_init(|| unsafe { __static_init_CNC_MouseY_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_MouseY_65_get_mut() -> &'static mut i32 {
    let cell = CNC_MouseY_65.get_or_init(|| unsafe { __static_init_CNC_MouseY_65() });
    &mut (*(cell as *const CNC_MouseY_65_SyncCell<i32> as *mut CNC_MouseY_65_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_LogicXPos_66_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_LogicXPos_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_LogicXPos_66_SyncCell<T> {}
unsafe impl<T> Send for CNC_LogicXPos_66_SyncCell<T> {}

unsafe fn __static_init_CNC_LogicXPos_66() -> CNC_LogicXPos_66_SyncCell<i32> {
    CNC_LogicXPos_66_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_LogicXPos_66: std::sync::OnceLock<CNC_LogicXPos_66_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_LogicXPos_66_get() -> &'static i32 {
    &CNC_LogicXPos_66.get_or_init(|| unsafe { __static_init_CNC_LogicXPos_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_LogicXPos_66_get_mut() -> &'static mut i32 {
    let cell = CNC_LogicXPos_66.get_or_init(|| unsafe { __static_init_CNC_LogicXPos_66() });
    &mut (*(cell as *const CNC_LogicXPos_66_SyncCell<i32> as *mut CNC_LogicXPos_66_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_LogicYPos_67_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_LogicYPos_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_LogicYPos_67_SyncCell<T> {}
unsafe impl<T> Send for CNC_LogicYPos_67_SyncCell<T> {}

unsafe fn __static_init_CNC_LogicYPos_67() -> CNC_LogicYPos_67_SyncCell<i32> {
    CNC_LogicYPos_67_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_LogicYPos_67: std::sync::OnceLock<CNC_LogicYPos_67_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_LogicYPos_67_get() -> &'static i32 {
    &CNC_LogicYPos_67.get_or_init(|| unsafe { __static_init_CNC_LogicYPos_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_LogicYPos_67_get_mut() -> &'static mut i32 {
    let cell = CNC_LogicYPos_67.get_or_init(|| unsafe { __static_init_CNC_LogicYPos_67() });
    &mut (*(cell as *const CNC_LogicYPos_67_SyncCell<i32> as *mut CNC_LogicYPos_67_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_DisplayMapResult_68_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_DisplayMapResult_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_DisplayMapResult_68_SyncCell<T> {}
unsafe impl<T> Send for CNC_DisplayMapResult_68_SyncCell<T> {}

unsafe fn __static_init_CNC_DisplayMapResult_68() -> CNC_DisplayMapResult_68_SyncCell<i32> {
    CNC_DisplayMapResult_68_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static CNC_DisplayMapResult_68: std::sync::OnceLock<CNC_DisplayMapResult_68_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_DisplayMapResult_68_get() -> &'static i32 {
    &CNC_DisplayMapResult_68.get_or_init(|| unsafe { __static_init_CNC_DisplayMapResult_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_DisplayMapResult_68_get_mut() -> &'static mut i32 {
    let cell = CNC_DisplayMapResult_68.get_or_init(|| unsafe { __static_init_CNC_DisplayMapResult_68() });
    &mut (*(cell as *const CNC_DisplayMapResult_68_SyncCell<i32> as *mut CNC_DisplayMapResult_68_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_ScriptedCellObject_69_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_ScriptedCellObject_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_ScriptedCellObject_69_SyncCell<T> {}
unsafe impl<T> Send for CNC_ScriptedCellObject_69_SyncCell<T> {}

unsafe fn __static_init_CNC_ScriptedCellObject_69() -> CNC_ScriptedCellObject_69_SyncCell<*mut ObjectClass> {
    CNC_ScriptedCellObject_69_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static CNC_ScriptedCellObject_69: std::sync::OnceLock<CNC_ScriptedCellObject_69_SyncCell<*mut ObjectClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_ScriptedCellObject_69_get() -> &'static *mut ObjectClass {
    &CNC_ScriptedCellObject_69.get_or_init(|| unsafe { __static_init_CNC_ScriptedCellObject_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_ScriptedCellObject_69_get_mut() -> &'static mut *mut ObjectClass {
    let cell = CNC_ScriptedCellObject_69.get_or_init(|| unsafe { __static_init_CNC_ScriptedCellObject_69() });
    &mut (*(cell as *const CNC_ScriptedCellObject_69_SyncCell<*mut ObjectClass> as *mut CNC_ScriptedCellObject_69_SyncCell<*mut ObjectClass>)).0
}
pub unsafe fn CNC_Hash_70(mut text: *const c_char) -> i32 {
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
    if (((*CNC_Record_63_get_mut()).EventsCount) < (8192)) {
        let mut ev: *mut CNC_Radar_Event =
            (&mut (*CNC_Record_63_get_mut()).Events
                [((*CNC_Record_63_get_mut()).EventsCount)
                    as usize] as *mut CNC_Radar_Event);
        (*ev).Code = code;
        (*ev).A = a;
        (*ev).B = b;
        (*ev).C = c;
        (*ev).D = d;
        (*ev).E = e;
        (*CNC_Record_63_get_mut())
            .EventsCount
            .postfix_inc();
    } else {
        (*CNC_Record_63_get_mut())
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
        (*page).Pixels = ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..((((*page).Width) * ((*page).Height)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        {
            let mut __tmp_0 = { ((*page).Pixels as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..((((*page).Width) * ((*page).Height)) as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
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

pub unsafe fn CNC_TableClass_73(mut table: *mut c_char) -> i32 {
    if !(!(table).is_null()) {
        return 0;
    }
    if ((table)
        == ((&mut (*FadingBrighten_3_get_mut())[(0) as usize]
            as *mut u8) as *mut u8 as *mut c_char))
    {
        return 1;
    }
    if ((table)
        == ((&mut (*FadingShade_5_get_mut())[(0) as usize]
            as *mut u8) as *mut u8 as *mut c_char))
    {
        return 2;
    }
    if ((table)
        == ((&mut (*FadingYellow_6_get_mut())[(0) as usize]
            as *mut u8) as *mut u8 as *mut c_char))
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
    mut table: *mut c_char,
) {
    let mut ox: i32 = 0_i32;
    let mut oy: i32 = 0_i32;
    (unsafe { CNC_Ensure_62(page) });
    (unsafe { CNC_Ensure_62((dest as *mut GraphicViewPortClass)) });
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
            'loop__10: while ((ox) < ((w) * (scalex))) {
                'for_body_10: {
                    let mut xx: i32 = ((sx) + ((ox) / (scalex)));
                    let mut yy: i32 = ((sy) + ((oy) / (scaley)));
                    let mut dx2: i32 = ((dx) + (ox));
                    let mut dy2: i32 = ((dy) + (oy));
                    let mut value: u8 = 0_u8;
                    if ((((xx) < (0)) || ((yy) < (0))) || ((xx) >= ((*page).Width)))
                        || ((yy) >= ((*page).Height))
                    {
                        break 'for_body_10;
                    }
                    if ((((dx2) < (0)) || ((dy2) < (0))) || ((dx2) >= ((*dest).Width)))
                        || ((dy2) >= ((*dest).Height))
                    {
                        break 'for_body_10;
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

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_0_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_0_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_0_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_0() -> SeenBuff_0_SyncCell<GraphicViewPortClass> {
    SeenBuff_0_SyncCell(unsafe {
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static SeenBuff_0: std::sync::OnceLock<SeenBuff_0_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_0_get() -> &'static GraphicViewPortClass {
    &SeenBuff_0.get_or_init(|| unsafe { __static_init_SeenBuff_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_0_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_0.get_or_init(|| unsafe { __static_init_SeenBuff_0() });
    &mut (*(cell as *const SeenBuff_0_SyncCell<GraphicViewPortClass> as *mut SeenBuff_0_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_1_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_1_SyncCell<T> {}
unsafe impl<T> Send for HidPage_1_SyncCell<T> {}

unsafe fn __static_init_HidPage_1() -> HidPage_1_SyncCell<GraphicBufferClass> {
    HidPage_1_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: GraphicBufferClass = std::mem::zeroed();

                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static HidPage_1: std::sync::OnceLock<HidPage_1_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_1_get() -> &'static GraphicBufferClass {
    &HidPage_1.get_or_init(|| unsafe { __static_init_HidPage_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_1_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_1.get_or_init(|| unsafe { __static_init_HidPage_1() });
    &mut (*(cell as *const HidPage_1_SyncCell<GraphicBufferClass> as *mut HidPage_1_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_2_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_2_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_2_SyncCell<T> {}

unsafe fn __static_init_LogicPage_2() -> LogicPage_2_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_2_SyncCell(unsafe {
        (&raw mut (*HidPage_1_get_mut())
            as *mut GraphicBufferClass as *mut GraphicViewPortClass)

    })
}

/// The static, initialised exactly once.
pub static LogicPage_2: std::sync::OnceLock<LogicPage_2_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_2_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_2.get_or_init(|| unsafe { __static_init_LogicPage_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_2_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_2.get_or_init(|| unsafe { __static_init_LogicPage_2() });
    &mut (*(cell as *const LogicPage_2_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_2_SyncCell<*mut GraphicViewPortClass>)).0
}
pub unsafe fn Set_Logic_Page_51(page: *mut GraphicBufferClass) -> *mut GraphicViewPortClass {
    let mut prev: *mut GraphicViewPortClass =
        (*LogicPage_2_get_mut());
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
    (*LogicPage_2_get_mut()) = (page as *mut GraphicViewPortClass);
    return prev;
}
pub unsafe fn Set_Logic_Page_52(mut page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    let mut prev: *mut GraphicViewPortClass =
        (*LogicPage_2_get_mut());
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
    (*LogicPage_2_get_mut()) = page;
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
    (unsafe { CNC_Ensure_62((dest as *mut GraphicViewPortClass)) });
    y = 0;
    'loop_: while ((y) < (h)) {
        'for_body: {
            x = 0;
            'loop__11: while ((x) < (w)) {
                'for_body_11: {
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
    mut shape: *const c_void,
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
pub unsafe fn Text_String_58(mut id: i32) -> *const c_char {
    (unsafe {
        cnc_sprintf(
            (*buffer_75_get_mut()).as_mut_ptr(),
            c"T%d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    return ((*buffer_75_get_mut()).as_mut_ptr()).cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buffer_75_SyncCell<T>(T);
impl<T> std::ops::Deref for buffer_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buffer_75_SyncCell<T> {}
unsafe impl<T> Send for buffer_75_SyncCell<T> {}

unsafe fn __static_init_buffer_75() -> buffer_75_SyncCell<[c_char; 32]> {
    buffer_75_SyncCell(unsafe {  [(0 as c_char); 32]
    })
}

/// The static, initialised exactly once.
pub static buffer_75: std::sync::OnceLock<buffer_75_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buffer_75_get() -> &'static [c_char; 32] {
    &buffer_75.get_or_init(|| unsafe { __static_init_buffer_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buffer_75_get_mut() -> &'static mut [c_char; 32] {
    let cell = buffer_75.get_or_init(|| unsafe { __static_init_buffer_75() });
    &mut (*(cell as *const buffer_75_SyncCell<[c_char; 32]> as *mut buffer_75_SyncCell<[c_char; 32]>)).0
}
pub unsafe fn itoa_76(mut value: i32, mut buffer: *mut c_char, mut radix: i32) -> i32 {
    let mut tmp: [c_char; 32] = [(0 as c_char); 32];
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
        tmp[(i.postfix_inc()) as usize] = (((('0' as c_char) as u32)
            .wrapping_add(((v).wrapping_rem(10_u32))))
            as c_char);
        v = (v).wrapping_div(10_u32);
    }
    if neg {
        (*buffer.offset((j.postfix_inc()) as isize)) = ('-' as c_char);
    }
    'loop_: while ((i) > (0)) {
        (*buffer.offset((j.postfix_inc()) as isize)) = tmp[((i.prefix_dec_deref())) as usize];
    }
    (*buffer.offset((j) as isize)) = (0 as c_char);
    return value;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingBrighten_3_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingBrighten_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingBrighten_3_SyncCell<T> {}
unsafe impl<T> Send for FadingBrighten_3_SyncCell<T> {}

unsafe fn __static_init_FadingBrighten_3() -> FadingBrighten_3_SyncCell<[u8; 256]> {
    FadingBrighten_3_SyncCell(unsafe {  [0_u8; 256]
    })
}

/// The static, initialised exactly once.
pub static FadingBrighten_3: std::sync::OnceLock<FadingBrighten_3_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingBrighten_3_get() -> &'static [u8; 256] {
    &FadingBrighten_3.get_or_init(|| unsafe { __static_init_FadingBrighten_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingBrighten_3_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingBrighten_3.get_or_init(|| unsafe { __static_init_FadingBrighten_3() });
    &mut (*(cell as *const FadingBrighten_3_SyncCell<[u8; 256]> as *mut FadingBrighten_3_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingGreen_4_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingGreen_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingGreen_4_SyncCell<T> {}
unsafe impl<T> Send for FadingGreen_4_SyncCell<T> {}

unsafe fn __static_init_FadingGreen_4() -> FadingGreen_4_SyncCell<[u8; 256]> {
    FadingGreen_4_SyncCell(unsafe {  [0_u8; 256]
    })
}

/// The static, initialised exactly once.
pub static FadingGreen_4: std::sync::OnceLock<FadingGreen_4_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingGreen_4_get() -> &'static [u8; 256] {
    &FadingGreen_4.get_or_init(|| unsafe { __static_init_FadingGreen_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingGreen_4_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingGreen_4.get_or_init(|| unsafe { __static_init_FadingGreen_4() });
    &mut (*(cell as *const FadingGreen_4_SyncCell<[u8; 256]> as *mut FadingGreen_4_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingShade_5_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingShade_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingShade_5_SyncCell<T> {}
unsafe impl<T> Send for FadingShade_5_SyncCell<T> {}

unsafe fn __static_init_FadingShade_5() -> FadingShade_5_SyncCell<[u8; 256]> {
    FadingShade_5_SyncCell(unsafe {  [0_u8; 256]
    })
}

/// The static, initialised exactly once.
pub static FadingShade_5: std::sync::OnceLock<FadingShade_5_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingShade_5_get() -> &'static [u8; 256] {
    &FadingShade_5.get_or_init(|| unsafe { __static_init_FadingShade_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingShade_5_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingShade_5.get_or_init(|| unsafe { __static_init_FadingShade_5() });
    &mut (*(cell as *const FadingShade_5_SyncCell<[u8; 256]> as *mut FadingShade_5_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingYellow_6_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingYellow_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingYellow_6_SyncCell<T> {}
unsafe impl<T> Send for FadingYellow_6_SyncCell<T> {}

unsafe fn __static_init_FadingYellow_6() -> FadingYellow_6_SyncCell<[u8; 256]> {
    FadingYellow_6_SyncCell(unsafe {  [0_u8; 256]
    })
}

/// The static, initialised exactly once.
pub static FadingYellow_6: std::sync::OnceLock<FadingYellow_6_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingYellow_6_get() -> &'static [u8; 256] {
    &FadingYellow_6.get_or_init(|| unsafe { __static_init_FadingYellow_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingYellow_6_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingYellow_6.get_or_init(|| unsafe { __static_init_FadingYellow_6() });
    &mut (*(cell as *const FadingYellow_6_SyncCell<[u8; 256]> as *mut FadingYellow_6_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Unshroud_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Unshroud_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Unshroud_17_SyncCell<T> {}
unsafe impl<T> Send for Debug_Unshroud_17_SyncCell<T> {}

unsafe fn __static_init_Debug_Unshroud_17() -> Debug_Unshroud_17_SyncCell<bool> {
    Debug_Unshroud_17_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Debug_Unshroud_17: std::sync::OnceLock<Debug_Unshroud_17_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_17_get() -> &'static bool {
    &Debug_Unshroud_17.get_or_init(|| unsafe { __static_init_Debug_Unshroud_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_17_get_mut() -> &'static mut bool {
    let cell = Debug_Unshroud_17.get_or_init(|| unsafe { __static_init_Debug_Unshroud_17() });
    &mut (*(cell as *const Debug_Unshroud_17_SyncCell<bool> as *mut Debug_Unshroud_17_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlappedVideoBlits_23_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlappedVideoBlits_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlappedVideoBlits_23_SyncCell<T> {}
unsafe impl<T> Send for OverlappedVideoBlits_23_SyncCell<T> {}

unsafe fn __static_init_OverlappedVideoBlits_23() -> OverlappedVideoBlits_23_SyncCell<i32> {
    OverlappedVideoBlits_23_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static OverlappedVideoBlits_23: std::sync::OnceLock<OverlappedVideoBlits_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlappedVideoBlits_23_get() -> &'static i32 {
    &OverlappedVideoBlits_23.get_or_init(|| unsafe { __static_init_OverlappedVideoBlits_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlappedVideoBlits_23_get_mut() -> &'static mut i32 {
    let cell = OverlappedVideoBlits_23.get_or_init(|| unsafe { __static_init_OverlappedVideoBlits_23() });
    &mut (*(cell as *const OverlappedVideoBlits_23_SyncCell<i32> as *mut OverlappedVideoBlits_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_KeyboardObject_77_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_KeyboardObject_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_KeyboardObject_77_SyncCell<T> {}
unsafe impl<T> Send for CNC_KeyboardObject_77_SyncCell<T> {}

unsafe fn __static_init_CNC_KeyboardObject_77() -> CNC_KeyboardObject_77_SyncCell<KeyboardClass> {
    CNC_KeyboardObject_77_SyncCell(unsafe {  <KeyboardClass>::default()
    })
}

/// The static, initialised exactly once.
pub static CNC_KeyboardObject_77: std::sync::OnceLock<CNC_KeyboardObject_77_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_KeyboardObject_77_get() -> &'static KeyboardClass {
    &CNC_KeyboardObject_77.get_or_init(|| unsafe { __static_init_CNC_KeyboardObject_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_KeyboardObject_77_get_mut() -> &'static mut KeyboardClass {
    let cell = CNC_KeyboardObject_77.get_or_init(|| unsafe { __static_init_CNC_KeyboardObject_77() });
    &mut (*(cell as *const CNC_KeyboardObject_77_SyncCell<KeyboardClass> as *mut CNC_KeyboardObject_77_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_7_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_7_SyncCell<T> {}

unsafe fn __static_init_Keyboard_7() -> Keyboard_7_SyncCell<*mut KeyboardClass> {
    Keyboard_7_SyncCell(unsafe {
        (&raw mut (*CNC_KeyboardObject_77_get_mut())
            as *mut KeyboardClass)

    })
}

/// The static, initialised exactly once.
pub static Keyboard_7: std::sync::OnceLock<Keyboard_7_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_7_get() -> &'static *mut KeyboardClass {
    &Keyboard_7.get_or_init(|| unsafe { __static_init_Keyboard_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_7_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_7.get_or_init(|| unsafe { __static_init_Keyboard_7() });
    &mut (*(cell as *const Keyboard_7_SyncCell<*mut KeyboardClass> as *mut Keyboard_7_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _Kbd_8_SyncCell<T>(T);
impl<T> std::ops::Deref for _Kbd_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _Kbd_8_SyncCell<T> {}
unsafe impl<T> Send for _Kbd_8_SyncCell<T> {}

unsafe fn __static_init__Kbd_8() -> _Kbd_8_SyncCell<*mut KeyboardClass> {
    _Kbd_8_SyncCell(unsafe {
        (&raw mut (*CNC_KeyboardObject_77_get_mut())
            as *mut KeyboardClass)

    })
}

/// The static, initialised exactly once.
pub static _Kbd_8: std::sync::OnceLock<_Kbd_8_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_8_get() -> &'static *mut KeyboardClass {
    &_Kbd_8.get_or_init(|| unsafe { __static_init__Kbd_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_8_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = _Kbd_8.get_or_init(|| unsafe { __static_init__Kbd_8() });
    &mut (*(cell as *const _Kbd_8_SyncCell<*mut KeyboardClass> as *mut _Kbd_8_SyncCell<*mut KeyboardClass>)).0
}
pub unsafe fn Get_Mouse_X_34() -> i32 {
    return (*CNC_MouseX_64_get_mut());
}
pub unsafe fn Get_Mouse_Y_35() -> i32 {
    return (*CNC_MouseY_65_get_mut());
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
pub unsafe fn Is_Techno(this: *mut Self) -> bool {
        return (((((*this).RTTIKind) == (RTTIType_RTTI_INFANTRY as i32))
            || (((*this).RTTIKind) == (RTTIType_RTTI_UNIT as i32)))
            || (((*this).RTTIKind) == (RTTIType_RTTI_VESSEL as i32)))
            || (((*this).RTTIKind) == (RTTIType_RTTI_AIRCRAFT as i32));
    }
pub unsafe fn Is_Selected_By_Player(this: *mut Self) -> bool {
        return (*this).SelectedByPlayer;
    }
pub unsafe fn What_Action_5(this: *mut Self, mut object: *mut ObjectClass) -> ActionType {
        return (*this).ActionResult;
    }
pub unsafe fn What_Action_6(this: *mut Self, mut cell: i32) -> ActionType {
        return (*this).ActionResult;
    }
}

impl TerrainClass {
pub unsafe fn Sort_Y(this: *mut Self) -> i32 {
        return (*this).SortY;
    }
pub unsafe fn Radar_Icon(this: *mut Self, mut cell: i32) -> *mut u8 {
        return (unsafe { CNC_IconPtr_86((*this).IconId) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Icons_84_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Icons_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Icons_84_SyncCell<T> {}
unsafe impl<T> Send for CNC_Icons_84_SyncCell<T> {}

unsafe fn __static_init_CNC_Icons_84() -> CNC_Icons_84_SyncCell<[[u8; 256]; 8]> {
    CNC_Icons_84_SyncCell(unsafe {  [[0_u8; 256]; 8]
    })
}

/// The static, initialised exactly once.
pub static CNC_Icons_84: std::sync::OnceLock<CNC_Icons_84_SyncCell<[[u8; 256]; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Icons_84_get() -> &'static [[u8; 256]; 8] {
    &CNC_Icons_84.get_or_init(|| unsafe { __static_init_CNC_Icons_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Icons_84_get_mut() -> &'static mut [[u8; 256]; 8] {
    let cell = CNC_Icons_84.get_or_init(|| unsafe { __static_init_CNC_Icons_84() });
    &mut (*(cell as *const CNC_Icons_84_SyncCell<[[u8; 256]; 8]> as *mut CNC_Icons_84_SyncCell<[[u8; 256]; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_TileIcons_85_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_TileIcons_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_TileIcons_85_SyncCell<T> {}
unsafe impl<T> Send for CNC_TileIcons_85_SyncCell<T> {}

unsafe fn __static_init_CNC_TileIcons_85() -> CNC_TileIcons_85_SyncCell<Box<[[u8; 147456]; 4]>> {
    // Boxed by patch_radar_td_output.py: the tile icons are 589824 bytes; returning them by value through OnceLock overflowed debug test-thread stacks, so zero-initialise in place on the heap.
    let mut boxed: Box<std::mem::MaybeUninit<[[u8; 147456]; 4]>> = Box::new_uninit();
    unsafe { std::ptr::write_bytes(boxed.as_mut_ptr().cast::<[[u8; 147456]; 4]>(), 0, 1); }
    CNC_TileIcons_85_SyncCell(unsafe { Box::from_raw(Box::into_raw(boxed) as *mut [[u8; 147456]; 4]) })
}

/// The static, initialised exactly once.
pub static CNC_TileIcons_85: std::sync::OnceLock<CNC_TileIcons_85_SyncCell<Box<[[u8; 147456]; 4]>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_TileIcons_85_get() -> &'static [[u8; 147456]; 4] {
    &CNC_TileIcons_85.get_or_init(|| unsafe { __static_init_CNC_TileIcons_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_TileIcons_85_get_mut() -> &'static mut [[u8; 147456]; 4] {
    let cell = CNC_TileIcons_85.get_or_init(|| unsafe { __static_init_CNC_TileIcons_85() });
    &mut (*(cell as *const CNC_TileIcons_85_SyncCell<Box<[[u8; 147456]; 4]>> as *mut CNC_TileIcons_85_SyncCell<Box<[[u8; 147456]; 4]>>)).0
}
pub unsafe fn CNC_IconPtr_86(mut id: i32) -> *mut u8 {
    if ((id) < (0)) || ((id) >= (8)) {
        return std::ptr::null_mut();
    }
    return (*CNC_Icons_84_get_mut())[(id) as usize]
        .as_mut_ptr();
}

impl TechnoClass {
    pub unsafe fn Is_Visible_On_Radar(this: *mut Self) -> bool {
        return (*this).VisibleOnRadar;
    }
}

impl CellClass {
pub unsafe fn Is_Visible(this: *mut Self, mut house: *mut HouseClass) -> bool {
        return (*this).IsVisible;
    }
pub unsafe fn Cell_Color(this: *mut Self, mut light: bool) -> i32 {
        return if light {
            (*this).ColorTrue
        } else {
            (*this).ColorFalse
        };
    }
pub unsafe fn Clear_Icon(this: *mut Self) -> i32 {
        return (*this).ClearIconVal;
    }
pub unsafe fn Cell_Occupier(this: *mut Self) -> *mut ObjectClass {
        return (*this).Occupier;
    }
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
        (*display).Cells = ({ let mut __v: ::std::vec::Vec<CellClass> = ::std::vec::from_elem(<CellClass>::default(), (0..(((64) * (64)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Houses_88_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Houses_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Houses_88_SyncCell<T> {}
unsafe impl<T> Send for CNC_Houses_88_SyncCell<T> {}

unsafe fn __static_init_CNC_Houses_88() -> CNC_Houses_88_SyncCell<[HouseClass; 7]> {
    CNC_Houses_88_SyncCell(unsafe {
        std::array::from_fn::<_, 7, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CNC_Houses_88: std::sync::OnceLock<CNC_Houses_88_SyncCell<[HouseClass; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Houses_88_get() -> &'static [HouseClass; 7] {
    &CNC_Houses_88.get_or_init(|| unsafe { __static_init_CNC_Houses_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Houses_88_get_mut() -> &'static mut [HouseClass; 7] {
    let cell = CNC_Houses_88.get_or_init(|| unsafe { __static_init_CNC_Houses_88() });
    &mut (*(cell as *const CNC_Houses_88_SyncCell<[HouseClass; 7]> as *mut CNC_Houses_88_SyncCell<[HouseClass; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_HouseTypes_89_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_HouseTypes_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_HouseTypes_89_SyncCell<T> {}
unsafe impl<T> Send for CNC_HouseTypes_89_SyncCell<T> {}

unsafe fn __static_init_CNC_HouseTypes_89() -> CNC_HouseTypes_89_SyncCell<[HouseTypeClass; 7]> {
    CNC_HouseTypes_89_SyncCell(unsafe {
        std::array::from_fn::<_, 7, _>(|_| {
            let mut __v: HouseTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CNC_HouseTypes_89: std::sync::OnceLock<CNC_HouseTypes_89_SyncCell<[HouseTypeClass; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_HouseTypes_89_get() -> &'static [HouseTypeClass; 7] {
    &CNC_HouseTypes_89.get_or_init(|| unsafe { __static_init_CNC_HouseTypes_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_HouseTypes_89_get_mut() -> &'static mut [HouseTypeClass; 7] {
    let cell = CNC_HouseTypes_89.get_or_init(|| unsafe { __static_init_CNC_HouseTypes_89() });
    &mut (*(cell as *const CNC_HouseTypes_89_SyncCell<[HouseTypeClass; 7]> as *mut CNC_HouseTypes_89_SyncCell<[HouseTypeClass; 7]>)).0
}
impl HouseClass {
pub unsafe fn Is_Ally(this: *mut Self, mut other: *mut HouseClass) -> bool {
        if (!(!(other).is_null())) || (!(!((*other).Class).is_null())) {
            return false;
        }
        return ((((*this).AllyMask) & ((1) << ((*(*other).Class).House as i32))) != (0));
    }
pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        if ((house) < (0)) || ((house) >= (7)) {
            return std::ptr::null_mut();
        }
        return (&mut (*CNC_Houses_88_get_mut())
            [(house) as usize] as *mut HouseClass);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_11_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_11_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_11_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_11() -> PlayerPtr_11_SyncCell<*mut HouseClass> {
    PlayerPtr_11_SyncCell(unsafe {
        (&mut (*CNC_Houses_88_get_mut())[(0) as usize]
            as *mut HouseClass)

    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_11: std::sync::OnceLock<PlayerPtr_11_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_11_get() -> &'static *mut HouseClass {
    &PlayerPtr_11.get_or_init(|| unsafe { __static_init_PlayerPtr_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_11_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_11.get_or_init(|| unsafe { __static_init_PlayerPtr_11() });
    &mut (*(cell as *const PlayerPtr_11_SyncCell<*mut HouseClass> as *mut PlayerPtr_11_SyncCell<*mut HouseClass>)).0
}
impl SessionPlayerList {
pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Num;
    }
pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut SessionPlayerEntry {
        if ((index) < (0)) || ((index) >= ((*this).Num)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_12_SyncCell<T> {}
unsafe impl<T> Send for Session_12_SyncCell<T> {}

unsafe fn __static_init_Session_12() -> Session_12_SyncCell<SessionClass> {
    Session_12_SyncCell(unsafe {
        {
            let mut __v: SessionClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Session_12: std::sync::OnceLock<Session_12_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_12_get() -> &'static SessionClass {
    &Session_12.get_or_init(|| unsafe { __static_init_Session_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_12_get_mut() -> &'static mut SessionClass {
    let cell = Session_12.get_or_init(|| unsafe { __static_init_Session_12() });
    &mut (*(cell as *const Session_12_SyncCell<SessionClass> as *mut Session_12_SyncCell<SessionClass>)).0
}
impl HouseListClass {
pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Num;
    }
pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut HouseClass {
        if ((index) < (0)) || ((index) >= ((*this).Num)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Houses_13_SyncCell<T>(T);
impl<T> std::ops::Deref for Houses_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Houses_13_SyncCell<T> {}
unsafe impl<T> Send for Houses_13_SyncCell<T> {}

unsafe fn __static_init_Houses_13() -> Houses_13_SyncCell<HouseListClass> {
    Houses_13_SyncCell(unsafe {
        {
            let mut __v: HouseListClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Houses_13: std::sync::OnceLock<Houses_13_SyncCell<HouseListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Houses_13_get() -> &'static HouseListClass {
    &Houses_13.get_or_init(|| unsafe { __static_init_Houses_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Houses_13_get_mut() -> &'static mut HouseListClass {
    let cell = Houses_13.get_or_init(|| unsafe { __static_init_Houses_13() });
    &mut (*(cell as *const Houses_13_SyncCell<HouseListClass> as *mut Houses_13_SyncCell<HouseListClass>)).0
}
impl SelectedListClass {
pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Num;
    }
pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut ObjectClass {
        if ((index) < (0)) || ((index) >= ((*this).Num)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentObject_14_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_14_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_14_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_14() -> CurrentObject_14_SyncCell<SelectedListClass> {
    CurrentObject_14_SyncCell(unsafe {
        {
            let mut __v: SelectedListClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static CurrentObject_14: std::sync::OnceLock<CurrentObject_14_SyncCell<SelectedListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_14_get() -> &'static SelectedListClass {
    &CurrentObject_14.get_or_init(|| unsafe { __static_init_CurrentObject_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_14_get_mut() -> &'static mut SelectedListClass {
    let cell = CurrentObject_14.get_or_init(|| unsafe { __static_init_CurrentObject_14() });
    &mut (*(cell as *const CurrentObject_14_SyncCell<SelectedListClass> as *mut CurrentObject_14_SyncCell<SelectedListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Zoom_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Zoom_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Zoom_15_SyncCell<T> {}
unsafe impl<T> Send for Zoom_15_SyncCell<T> {}

unsafe fn __static_init_Zoom_15() -> Zoom_15_SyncCell<GadgetClass> {
    Zoom_15_SyncCell(unsafe {
    {
        let mut __v: GadgetClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Zoom_15: std::sync::OnceLock<Zoom_15_SyncCell<GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Zoom_15_get() -> &'static GadgetClass {
    &Zoom_15.get_or_init(|| unsafe { __static_init_Zoom_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Zoom_15_get_mut() -> &'static mut GadgetClass {
    let cell = Zoom_15.get_or_init(|| unsafe { __static_init_Zoom_15() });
    &mut (*(cell as *const Zoom_15_SyncCell<GadgetClass> as *mut Zoom_15_SyncCell<GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_16_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_16_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_16_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_16() -> ColorRemaps_16_SyncCell<[RemapControlType; 16]> {
    ColorRemaps_16_SyncCell(unsafe {  [<RemapControlType>::default(); 16]
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_16: std::sync::OnceLock<ColorRemaps_16_SyncCell<[RemapControlType; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_16_get() -> &'static [RemapControlType; 16] {
    &ColorRemaps_16.get_or_init(|| unsafe { __static_init_ColorRemaps_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_16_get_mut() -> &'static mut [RemapControlType; 16] {
    let cell = ColorRemaps_16.get_or_init(|| unsafe { __static_init_ColorRemaps_16() });
    &mut (*(cell as *const ColorRemaps_16_SyncCell<[RemapControlType; 16]> as *mut ColorRemaps_16_SyncCell<[RemapControlType; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GreyScheme_24_SyncCell<T>(T);
impl<T> std::ops::Deref for GreyScheme_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GreyScheme_24_SyncCell<T> {}
unsafe impl<T> Send for GreyScheme_24_SyncCell<T> {}

unsafe fn __static_init_GreyScheme_24() -> GreyScheme_24_SyncCell<RemapControlType> {
    GreyScheme_24_SyncCell(unsafe {  <RemapControlType>::default()
    })
}

/// The static, initialised exactly once.
pub static GreyScheme_24: std::sync::OnceLock<GreyScheme_24_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GreyScheme_24_get() -> &'static RemapControlType {
    &GreyScheme_24.get_or_init(|| unsafe { __static_init_GreyScheme_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GreyScheme_24_get_mut() -> &'static mut RemapControlType {
    let cell = GreyScheme_24.get_or_init(|| unsafe { __static_init_GreyScheme_24() });
    &mut (*(cell as *const GreyScheme_24_SyncCell<RemapControlType> as *mut GreyScheme_24_SyncCell<RemapControlType>)).0
}
pub unsafe fn CNC_RemapIndex_90(mut color: *mut RemapControlType) -> i32 {
    let mut i: i32 = 0_i32;
    if !(!(color).is_null()) {
        return -1_i32;
    }
    if ((color)
        == (&raw mut (*GreyScheme_24_get_mut())
            as *mut RemapControlType))
    {
        return 900;
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if ((color)
                == (&mut (*ColorRemaps_16_get_mut())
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
    mut text: *const c_char,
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
    mut text: *const c_char,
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
                        'loop__12: while ((dx) < (size)) {
                            'for_body_12: {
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Overlays_93_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Overlays_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Overlays_93_SyncCell<T> {}
unsafe impl<T> Send for CNC_Overlays_93_SyncCell<T> {}

unsafe fn __static_init_CNC_Overlays_93() -> CNC_Overlays_93_SyncCell<[OverlayTypeClass; 32]> {
    CNC_Overlays_93_SyncCell(unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: OverlayTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CNC_Overlays_93: std::sync::OnceLock<CNC_Overlays_93_SyncCell<[OverlayTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Overlays_93_get() -> &'static [OverlayTypeClass; 32] {
    &CNC_Overlays_93.get_or_init(|| unsafe { __static_init_CNC_Overlays_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Overlays_93_get_mut() -> &'static mut [OverlayTypeClass; 32] {
    let cell = CNC_Overlays_93.get_or_init(|| unsafe { __static_init_CNC_Overlays_93() });
    &mut (*(cell as *const CNC_Overlays_93_SyncCell<[OverlayTypeClass; 32]> as *mut CNC_Overlays_93_SyncCell<[OverlayTypeClass; 32]>)).0
}
impl OverlayTypeClass {
pub unsafe fn As_Reference(mut overlay: OverlayType) -> *mut OverlayTypeClass {
        let mut index: i32 = if (((overlay as i32) >= (0)) && ((overlay as i32) < (32))) {
            (overlay as i32)
        } else {
            31
        };
        return &mut (*CNC_Overlays_93_get_mut())
            [(index) as usize];
    }
pub unsafe fn Radar_Icon(this: *const Self, mut data: i32) -> *mut u8 {
        return (unsafe { CNC_IconPtr_86((*this).IconId) });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Iconsets_94_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Iconsets_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Iconsets_94_SyncCell<T> {}
unsafe impl<T> Send for CNC_Iconsets_94_SyncCell<T> {}

unsafe fn __static_init_CNC_Iconsets_94() -> CNC_Iconsets_94_SyncCell<[IconsetClass; 8]> {
    CNC_Iconsets_94_SyncCell(unsafe {  [<IconsetClass>::default(); 8]
    })
}

/// The static, initialised exactly once.
pub static CNC_Iconsets_94: std::sync::OnceLock<CNC_Iconsets_94_SyncCell<[IconsetClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Iconsets_94_get() -> &'static [IconsetClass; 8] {
    &CNC_Iconsets_94.get_or_init(|| unsafe { __static_init_CNC_Iconsets_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Iconsets_94_get_mut() -> &'static mut [IconsetClass; 8] {
    let cell = CNC_Iconsets_94.get_or_init(|| unsafe { __static_init_CNC_Iconsets_94() });
    &mut (*(cell as *const CNC_Iconsets_94_SyncCell<[IconsetClass; 8]> as *mut CNC_Iconsets_94_SyncCell<[IconsetClass; 8]>)).0
}
impl IconsetClass {
pub unsafe fn Icon_Data(this: *const Self) -> *const u8 {
        return (*this).IconBuf;
    }
pub unsafe fn Map_Data(this: *const Self) -> *const u8 {
        return (*this).MapTable.as_ptr();
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Templates_95_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Templates_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Templates_95_SyncCell<T> {}
unsafe impl<T> Send for CNC_Templates_95_SyncCell<T> {}

unsafe fn __static_init_CNC_Templates_95() -> CNC_Templates_95_SyncCell<[TemplateTypeClass; 256]> {
    CNC_Templates_95_SyncCell(unsafe {
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: TemplateTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CNC_Templates_95: std::sync::OnceLock<CNC_Templates_95_SyncCell<[TemplateTypeClass; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Templates_95_get() -> &'static [TemplateTypeClass; 256] {
    &CNC_Templates_95.get_or_init(|| unsafe { __static_init_CNC_Templates_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Templates_95_get_mut() -> &'static mut [TemplateTypeClass; 256] {
    let cell = CNC_Templates_95.get_or_init(|| unsafe { __static_init_CNC_Templates_95() });
    &mut (*(cell as *const CNC_Templates_95_SyncCell<[TemplateTypeClass; 256]> as *mut CNC_Templates_95_SyncCell<[TemplateTypeClass; 256]>)).0
}
impl TemplateTypeClass {
pub unsafe fn As_Reference(mut ttype: i32) -> *mut TemplateTypeClass {
        return &mut (*CNC_Templates_95_get_mut())
            [((ttype) & (255)) as usize];
    }
pub unsafe fn Get_Image_Data(this: *mut Self) -> *const c_void {
        if (((*this).IconId) < (0)) {
            return std::ptr::null();
        }
        return ((&mut (*CNC_Iconsets_94_get_mut())
            [(((*this).IconId) & (7)) as usize] as *mut IconsetClass)
            as *const c_void);
    }
}

impl MapClass {
pub unsafe fn CNC_Set_Special_Frame(this: *mut Self, mut frame: i32) {
        (*this).set_SpecialRadarFrame( (frame as u32));
    }
pub unsafe fn Help_Text(this: *mut Self, mut text: i32) {
        (unsafe { CNC_Rec_71((CNC_Radar_EventCode_EV_HelpText as i32), text, 0, 0, 0, 0) });
    }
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
pub unsafe fn Get_Tab_Height(this: *mut Self) -> i32 {
        return (*CNC_Radar_TabHeight_29_get_mut());
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_33_SyncCell<T> {}
unsafe impl<T> Send for Map_33_SyncCell<T> {}

unsafe fn __static_init_Map_33() -> Map_33_SyncCell<MapClass> {
    Map_33_SyncCell(unsafe {
    {
        let mut __v: MapClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_33: std::sync::OnceLock<Map_33_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_33_get() -> &'static MapClass {
    &Map_33.get_or_init(|| unsafe { __static_init_Map_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_33_get_mut() -> &'static mut MapClass {
    let cell = Map_33.get_or_init(|| unsafe { __static_init_Map_33() });
    &mut (*(cell as *const Map_33_SyncCell<MapClass> as *mut Map_33_SyncCell<MapClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Terrains_96_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Terrains_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Terrains_96_SyncCell<T> {}
unsafe impl<T> Send for CNC_Terrains_96_SyncCell<T> {}

unsafe fn __static_init_CNC_Terrains_96() -> CNC_Terrains_96_SyncCell<[TerrainClass; 16]> {
    CNC_Terrains_96_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TerrainClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CNC_Terrains_96: std::sync::OnceLock<CNC_Terrains_96_SyncCell<[TerrainClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Terrains_96_get() -> &'static [TerrainClass; 16] {
    &CNC_Terrains_96.get_or_init(|| unsafe { __static_init_CNC_Terrains_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Terrains_96_get_mut() -> &'static mut [TerrainClass; 16] {
    let cell = CNC_Terrains_96.get_or_init(|| unsafe { __static_init_CNC_Terrains_96() });
    &mut (*(cell as *const CNC_Terrains_96_SyncCell<[TerrainClass; 16]> as *mut CNC_Terrains_96_SyncCell<[TerrainClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_InfantryPool_97_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_InfantryPool_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_InfantryPool_97_SyncCell<T> {}
unsafe impl<T> Send for CNC_InfantryPool_97_SyncCell<T> {}

unsafe fn __static_init_CNC_InfantryPool_97() -> CNC_InfantryPool_97_SyncCell<[InfantryClass; 16]> {
    CNC_InfantryPool_97_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: InfantryClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CNC_InfantryPool_97: std::sync::OnceLock<CNC_InfantryPool_97_SyncCell<[InfantryClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_InfantryPool_97_get() -> &'static [InfantryClass; 16] {
    &CNC_InfantryPool_97.get_or_init(|| unsafe { __static_init_CNC_InfantryPool_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_InfantryPool_97_get_mut() -> &'static mut [InfantryClass; 16] {
    let cell = CNC_InfantryPool_97.get_or_init(|| unsafe { __static_init_CNC_InfantryPool_97() });
    &mut (*(cell as *const CNC_InfantryPool_97_SyncCell<[InfantryClass; 16]> as *mut CNC_InfantryPool_97_SyncCell<[InfantryClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Technos_98_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Technos_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Technos_98_SyncCell<T> {}
unsafe impl<T> Send for CNC_Technos_98_SyncCell<T> {}

unsafe fn __static_init_CNC_Technos_98() -> CNC_Technos_98_SyncCell<[TechnoClass; 16]> {
    CNC_Technos_98_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TechnoClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CNC_Technos_98: std::sync::OnceLock<CNC_Technos_98_SyncCell<[TechnoClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Technos_98_get() -> &'static [TechnoClass; 16] {
    &CNC_Technos_98.get_or_init(|| unsafe { __static_init_CNC_Technos_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Technos_98_get_mut() -> &'static mut [TechnoClass; 16] {
    let cell = CNC_Technos_98.get_or_init(|| unsafe { __static_init_CNC_Technos_98() });
    &mut (*(cell as *const CNC_Technos_98_SyncCell<[TechnoClass; 16]> as *mut CNC_Technos_98_SyncCell<[TechnoClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Objects_99_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Objects_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Objects_99_SyncCell<T> {}
unsafe impl<T> Send for CNC_Objects_99_SyncCell<T> {}

unsafe fn __static_init_CNC_Objects_99() -> CNC_Objects_99_SyncCell<[ObjectClass; 16]> {
    CNC_Objects_99_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: ObjectClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CNC_Objects_99: std::sync::OnceLock<CNC_Objects_99_SyncCell<[ObjectClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Objects_99_get() -> &'static [ObjectClass; 16] {
    &CNC_Objects_99.get_or_init(|| unsafe { __static_init_CNC_Objects_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Objects_99_get_mut() -> &'static mut [ObjectClass; 16] {
    let cell = CNC_Objects_99.get_or_init(|| unsafe { __static_init_CNC_Objects_99() });
    &mut (*(cell as *const CNC_Objects_99_SyncCell<[ObjectClass; 16]> as *mut CNC_Objects_99_SyncCell<[ObjectClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_TerrainCount_100_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_TerrainCount_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_TerrainCount_100_SyncCell<T> {}
unsafe impl<T> Send for CNC_TerrainCount_100_SyncCell<T> {}

unsafe fn __static_init_CNC_TerrainCount_100() -> CNC_TerrainCount_100_SyncCell<i32> {
    CNC_TerrainCount_100_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_TerrainCount_100: std::sync::OnceLock<CNC_TerrainCount_100_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_TerrainCount_100_get() -> &'static i32 {
    &CNC_TerrainCount_100.get_or_init(|| unsafe { __static_init_CNC_TerrainCount_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_TerrainCount_100_get_mut() -> &'static mut i32 {
    let cell = CNC_TerrainCount_100.get_or_init(|| unsafe { __static_init_CNC_TerrainCount_100() });
    &mut (*(cell as *const CNC_TerrainCount_100_SyncCell<i32> as *mut CNC_TerrainCount_100_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_InfantryCount_101_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_InfantryCount_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_InfantryCount_101_SyncCell<T> {}
unsafe impl<T> Send for CNC_InfantryCount_101_SyncCell<T> {}

unsafe fn __static_init_CNC_InfantryCount_101() -> CNC_InfantryCount_101_SyncCell<i32> {
    CNC_InfantryCount_101_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_InfantryCount_101: std::sync::OnceLock<CNC_InfantryCount_101_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_InfantryCount_101_get() -> &'static i32 {
    &CNC_InfantryCount_101.get_or_init(|| unsafe { __static_init_CNC_InfantryCount_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_InfantryCount_101_get_mut() -> &'static mut i32 {
    let cell = CNC_InfantryCount_101.get_or_init(|| unsafe { __static_init_CNC_InfantryCount_101() });
    &mut (*(cell as *const CNC_InfantryCount_101_SyncCell<i32> as *mut CNC_InfantryCount_101_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_TechnoCount_102_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_TechnoCount_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_TechnoCount_102_SyncCell<T> {}
unsafe impl<T> Send for CNC_TechnoCount_102_SyncCell<T> {}

unsafe fn __static_init_CNC_TechnoCount_102() -> CNC_TechnoCount_102_SyncCell<i32> {
    CNC_TechnoCount_102_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_TechnoCount_102: std::sync::OnceLock<CNC_TechnoCount_102_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_TechnoCount_102_get() -> &'static i32 {
    &CNC_TechnoCount_102.get_or_init(|| unsafe { __static_init_CNC_TechnoCount_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_TechnoCount_102_get_mut() -> &'static mut i32 {
    let cell = CNC_TechnoCount_102.get_or_init(|| unsafe { __static_init_CNC_TechnoCount_102() });
    &mut (*(cell as *const CNC_TechnoCount_102_SyncCell<i32> as *mut CNC_TechnoCount_102_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_ObjectCount_103_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_ObjectCount_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_ObjectCount_103_SyncCell<T> {}
unsafe impl<T> Send for CNC_ObjectCount_103_SyncCell<T> {}

unsafe fn __static_init_CNC_ObjectCount_103() -> CNC_ObjectCount_103_SyncCell<i32> {
    CNC_ObjectCount_103_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_ObjectCount_103: std::sync::OnceLock<CNC_ObjectCount_103_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_ObjectCount_103_get() -> &'static i32 {
    &CNC_ObjectCount_103.get_or_init(|| unsafe { __static_init_CNC_ObjectCount_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_ObjectCount_103_get_mut() -> &'static mut i32 {
    let cell = CNC_ObjectCount_103.get_or_init(|| unsafe { __static_init_CNC_ObjectCount_103() });
    &mut (*(cell as *const CNC_ObjectCount_103_SyncCell<i32> as *mut CNC_ObjectCount_103_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_SessionEntries_104_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_SessionEntries_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_SessionEntries_104_SyncCell<T> {}
unsafe impl<T> Send for CNC_SessionEntries_104_SyncCell<T> {}

unsafe fn __static_init_CNC_SessionEntries_104() -> CNC_SessionEntries_104_SyncCell<[SessionPlayerEntry; 16]> {
    CNC_SessionEntries_104_SyncCell(unsafe {  [<SessionPlayerEntry>::default(); 16]
    })
}

/// The static, initialised exactly once.
pub static CNC_SessionEntries_104: std::sync::OnceLock<CNC_SessionEntries_104_SyncCell<[SessionPlayerEntry; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_SessionEntries_104_get() -> &'static [SessionPlayerEntry; 16] {
    &CNC_SessionEntries_104.get_or_init(|| unsafe { __static_init_CNC_SessionEntries_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_SessionEntries_104_get_mut() -> &'static mut [SessionPlayerEntry; 16] {
    let cell = CNC_SessionEntries_104.get_or_init(|| unsafe { __static_init_CNC_SessionEntries_104() });
    &mut (*(cell as *const CNC_SessionEntries_104_SyncCell<[SessionPlayerEntry; 16]> as *mut CNC_SessionEntries_104_SyncCell<[SessionPlayerEntry; 16]>)).0
}
pub unsafe fn CNC_FillIcons_105() {
    let mut id: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    id = 0;
    'loop_: while ((id) < (8)) {
        'for_body: {
            i = 0;
            'loop__13: while ((i) < (256)) {
                'for_body_13: {
                    (*CNC_Icons_84_get_mut())[(id) as usize]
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
            'loop__14: while ((i) < ((256) * (576))) {
                'for_body_14: {
                    (*CNC_TileIcons_85_get_mut())
                        [(id) as usize][(i) as usize] = (((((id) * (13)) + (i)) & (255)) as u8);
                }
                i.postfix_inc();
            }
        }
        id.postfix_inc();
    }
}
pub unsafe fn CNC_Radar_Record_Get_106() -> *const CNC_Radar_Record {
    return (&raw mut (*CNC_Record_63_get_mut())
        as *mut CNC_Radar_Record)
        .cast_const();
}
pub unsafe fn CNC_Radar_Record_Reset_107() {
    let mut i: i32 = 0_i32;
    {
        let mut byte_0 = ((&raw mut (*CNC_Record_63_get_mut())
            as *mut CNC_Radar_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Radar_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*CNC_Record_63_get_mut())
            as *mut CNC_Radar_Record) as *mut c_void)
    };
    i = 0;
    'loop_: while ((i) < (7)) {
        'for_body: {
            (*CNC_HouseTypes_89_get_mut())[(i) as usize]
                .House = (i as i32);
            (*CNC_Houses_88_get_mut())[(i) as usize].Class =
                (&mut (*CNC_HouseTypes_89_get_mut())
                    [(i) as usize] as *mut HouseTypeClass);
        }
        i.postfix_inc();
    }
    (*PlayerPtr_11_get_mut()) =
        (&mut (*CNC_Houses_88_get_mut())[(0) as usize]
            as *mut HouseClass);
    (*LogicPage_2_get_mut()) =
        (&raw mut (*HidPage_1_get_mut())
            as *mut GraphicBufferClass as *mut GraphicViewPortClass);
    (*Zoom_15_get_mut()).CNC_ID = 4;
    (*SeenBuff_0_get_mut()).CNC_ID = 0;
    (*HidPage_1_get_mut()).CNC_ID = 1;
    (*CNC_NextBufferId_61_get_mut()) = 2;
    (unsafe { CNC_FillIcons_105() });
}
pub unsafe fn CNC_Radar_Set_Seen_Width_108(mut width: i32) {
    (*SeenBuff_0_get_mut()).Width = width;
    (unsafe {
        CNC_Ensure_62(
            (&raw mut (*SeenBuff_0_get_mut())
                as *mut GraphicViewPortClass),
        )
    });
}
pub unsafe fn CNC_Radar_Set_Map_Dims_109(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*Map_33_get_mut()).MapCellX = x;
    (*Map_33_get_mut()).MapCellY = y;
    (*Map_33_get_mut()).MapCellWidth = w;
    (*Map_33_get_mut()).MapCellHeight = h;
}
pub unsafe fn CNC_Radar_Set_Tac_Leptons_110(mut w: i32, mut h: i32) {
    (*Map_33_get_mut()).TacLeptonWidth = w;
    (*Map_33_get_mut()).TacLeptonHeight = h;
}
pub unsafe fn CNC_Radar_Set_Tac_Pixel_111(mut x: i32, mut y: i32) {
    (*Map_33_get_mut()).TacPixelX = x;
    (*Map_33_get_mut()).TacPixelY = y;
}
pub unsafe fn CNC_Radar_Set_Tactical_Cell_112(mut cell: i32) {
    (*Map_33_get_mut()).TacticalCoord =
        (unsafe { Cell_Coord_40(cell) });
}
pub unsafe fn CNC_Radar_Set_Desired_Cell_113(mut cell: i32) {
    (*Map_33_get_mut()).DesiredTacticalCoord =
        (unsafe { Cell_Coord_40(cell) });
}
pub unsafe fn CNC_Radar_Set_Sidebar_Active_114(mut active: i32) {
    (*Map_33_get_mut()).IsSidebarActive = ((active) != (0));
}
pub unsafe fn CNC_Radar_Set_Debug_Unshroud_115(mut value: i32) {
    (*Debug_Unshroud_17_get_mut()) = ((value) != (0));
}
pub unsafe fn CNC_Radar_Set_Display_Map_Result_116(mut value: i32) {
    (*CNC_DisplayMapResult_68_get_mut()) = value;
}
pub unsafe fn CNC_Radar_Set_Mouse_117(mut x: i32, mut y: i32) {
    (*CNC_MouseX_64_get_mut()) = x;
    (*CNC_MouseY_65_get_mut()) = y;
}
pub unsafe fn CNC_Radar_Set_Mouse_Q_118(mut x: i32, mut y: i32) {
    (*(*Keyboard_7_get_mut())).MouseQX = x;
    (*(*Keyboard_7_get_mut())).MouseQY = y;
}
pub unsafe fn CNC_Radar_Set_Logic_Pos_119(mut x: i32, mut y: i32) {
    (*CNC_LogicXPos_66_get_mut()) = x;
    (*CNC_LogicYPos_67_get_mut()) = y;
    (*HidPage_1_get_mut()).XPos = x;
    (*HidPage_1_get_mut()).YPos = y;
}
pub unsafe fn CNC_Radar_Set_Session_Type_120(mut type_: i32) {
    (*Session_12_get_mut()).Type = ((type_) as GameType);
}
pub unsafe fn CNC_Radar_Set_Max_Players_121(mut count: i32) {
    (*Session_12_get_mut()).MaxPlayers = count;
}
pub unsafe fn CNC_Radar_Add_Session_Player_122(mut house: i32) {
    let mut index: i32 = (*Session_12_get_mut())
        .Players
        .Num;
    if ((index) < (16)) {
        (*CNC_SessionEntries_104_get_mut())
            [(index) as usize]
            .Player
            .ID = house;
        (*Session_12_get_mut())
            .Players
            .Items[(index) as usize] =
            (&mut (*CNC_SessionEntries_104_get_mut())
                [(index) as usize] as *mut SessionPlayerEntry);
        (*Session_12_get_mut())
            .Players
            .Num
            .postfix_inc();
    }
}
pub unsafe fn CNC_Radar_Add_House_List_123(mut house: i32) {
    let mut index: i32 = (*Houses_13_get_mut()).Num;
    if (((index) < (16)) && ((house) >= (0))) && ((house) < (7)) {
        (*Houses_13_get_mut()).Items[(index) as usize] =
            (&mut (*CNC_Houses_88_get_mut())[(house) as usize]
                as *mut HouseClass);
        (*Houses_13_get_mut())
            .Num
            .postfix_inc();
    }
}
pub unsafe fn CNC_Radar_Set_Player_124(mut house: i32) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*PlayerPtr_11_get_mut()) =
            (&mut (*CNC_Houses_88_get_mut())[(house) as usize]
                as *mut HouseClass);
        (*CNC_Houses_88_get_mut())[(house) as usize].ActLike =
            (house as i32);
    }
}
pub unsafe fn CNC_Radar_Set_House_Active_125(mut house: i32, mut value: i32) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*CNC_Houses_88_get_mut())[(house) as usize]
            .IsActive = ((value) != (0));
    }
}
pub unsafe fn CNC_Radar_Set_House_Spied_126(mut house: i32, mut mask: i32) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*CNC_Houses_88_get_mut())[(house) as usize]
            .RadarSpied = mask;
    }
}
pub unsafe fn CNC_Radar_Set_House_Name_127(mut house: i32, mut name: *const c_char) {
    if (((house) >= (0)) && ((house) < (7))) && (!(name).is_null()) {
        (unsafe {
            cnc_strncpy(
                (*CNC_Houses_88_get_mut())[(house) as usize]
                    .IniName
                    .as_mut_ptr(),
                name,
                31_usize,
            )
        });
        (*CNC_Houses_88_get_mut())[(house) as usize].IniName
            [(31) as usize] = (0 as c_char);
    }
}
pub unsafe fn CNC_Radar_Set_House_Counts_129(
    mut house: i32,
    mut buildings: i32,
    mut units: i32,
    mut infantry: i32,
) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*CNC_Houses_88_get_mut())[(house) as usize]
            .CurBuildings = buildings;
        (*CNC_Houses_88_get_mut())[(house) as usize]
            .CurUnits = units;
        (*CNC_Houses_88_get_mut())[(house) as usize]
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
        (*CNC_Houses_88_get_mut())[(house) as usize]
            .UnitsKilled[(other) as usize] = units;
        (*CNC_Houses_88_get_mut())[(house) as usize]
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
        (*CNC_Houses_88_get_mut())[(house) as usize].IsHuman =
            ((human) != (0));
        (*CNC_Houses_88_get_mut())[(house) as usize]
            .IsDefeated = ((defeated) != (0));
        (*CNC_Houses_88_get_mut())[(house) as usize]
            .IsGPSActive = ((gps) != (0));
    }
}
pub unsafe fn CNC_Radar_Set_House_Ally_Mask_132(mut house: i32, mut mask: i32) {
    if ((house) >= (0)) && ((house) < (7)) {
        (*CNC_Houses_88_get_mut())[(house) as usize]
            .AllyMask = mask;
    }
}
pub unsafe fn CNC_Radar_Set_Remap_Bar_133(mut index: i32, mut value: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*ColorRemaps_16_get_mut())[(index) as usize].Bar =
            value;
    }
}
pub unsafe fn CNC_Radar_Set_Cell_Color_134(
    mut cell: i32,
    mut true_color: i32,
    mut false_color: i32,
) {
    (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
            cell,
        )
    }))
    .ColorTrue = true_color;
    (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
            cell,
        )
    }))
    .ColorFalse = false_color;
}
pub unsafe fn CNC_Radar_Set_Cell_Mapped_135(mut cell: i32, mut value: i32) {
    (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
            cell,
        )
    }))
    .IsMapped = ((value) != (0));
}
pub unsafe fn CNC_Radar_Set_Cell_Jammed_136(mut cell: i32, mut mask: i32) {
    (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
            cell,
        )
    }))
    .Jammed = mask;
}
pub unsafe fn CNC_Radar_Set_Cell_Overlay_137(mut cell: i32, mut overlay: i32, mut data: i32) {
    (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
            cell,
        )
    }))
    .Overlay = ((overlay) as OverlayType);
    (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
            cell,
        )
    }))
    .OverlayData = data;
}
pub unsafe fn CNC_Radar_Set_Cell_TType_138(mut cell: i32, mut ttype: i32, mut icon: i32) {
    (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
            cell,
        )
    }))
    .TType = ttype;
    (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
            cell,
        )
    }))
    .TIcon = icon;
}
pub unsafe fn CNC_Radar_Set_Cell_Clear_Icon_139(mut cell: i32, mut icon: i32) {
    (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
            cell,
        )
    }))
    .ClearIconVal = icon;
}
pub unsafe fn CNC_Radar_Set_Occupier_140(mut cell: i32, mut object: *mut c_void) {
    (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
            cell,
        )
    }))
    .Occupier = (object as *mut ObjectClass);
}
pub unsafe fn CNC_Radar_Set_Overlapper_141(
    mut cell: i32,
    mut slot: i32,
    mut object: *mut c_void,
) {
    if ((slot) >= (0)) && ((slot) < (10)) {
        (*(unsafe {
            DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
                cell,
            )
        }))
        .Overlapper[(slot) as usize] = (object as *mut ObjectClass);
    }
}
pub unsafe fn CNC_Radar_Set_Cell_Object_142(mut object: *mut c_void) {
    (*CNC_ScriptedCellObject_69_get_mut()) =
        (object as *mut ObjectClass);
}
pub unsafe fn CNC_Radar_Make_Terrain_143(mut sort_y: i32, mut icon_id: i32) -> *mut c_void {
    let mut index: i32 = (*CNC_TerrainCount_100_get_mut());
    let mut object: *mut TerrainClass = std::ptr::null_mut();
    if ((index) >= (16)) {
        return std::ptr::null_mut();
    }
    object = (&mut (*CNC_Terrains_96_get_mut())
        [(index) as usize] as *mut TerrainClass);
    (*object).SortY = sort_y;
    (*object).IconId = icon_id;
    (*object).RTTIKind = (RTTIType_RTTI_TERRAIN as i32);
    (*object).CNC_ID = ((100) + (index));
    (*CNC_TerrainCount_100_get_mut()).postfix_inc();
    return (object as *mut c_void);
}
pub unsafe fn CNC_Radar_Make_Infantry_144(
    mut type_: i32,
    mut house: i32,
    mut coord: i32,
    mut visible: i32,
) -> *mut c_void {
    let mut index: i32 = (*CNC_InfantryCount_101_get_mut());
    let mut object: *mut InfantryClass = std::ptr::null_mut();
    if ((index) >= (16)) {
        return std::ptr::null_mut();
    }
    object = (&mut (*CNC_InfantryPool_97_get_mut())
        [(index) as usize] as *mut InfantryClass);
    (*object).Type = ((type_) as InfantryType);
    (*object).House = if (((house) >= (0)) && ((house) < (7))) {
        (&mut (*CNC_Houses_88_get_mut())[(house) as usize]
            as *mut HouseClass)
    } else {
        std::ptr::null_mut()
    };
    (*object).Coord = (coord as u32);
    (*object).VisibleOnRadar = ((visible) != (0));
    (*object).RTTIKind = (RTTIType_RTTI_INFANTRY as i32);
    (*object).CNC_ID = ((200) + (index));
    (*CNC_InfantryCount_101_get_mut()).postfix_inc();
    return (object as *mut c_void);
}
pub unsafe fn CNC_Radar_Make_Techno_145(
    mut rtti: i32,
    mut coord: i32,
    mut visible: i32,
    mut selected: i32,
) -> *mut c_void {
    let mut index: i32 = (*CNC_TechnoCount_102_get_mut());
    let mut object: *mut TechnoClass = std::ptr::null_mut();
    if ((index) >= (16)) {
        return std::ptr::null_mut();
    }
    object = (&mut (*CNC_Technos_98_get_mut())
        [(index) as usize] as *mut TechnoClass);
    (*object).Coord = (coord as u32);
    (*object).VisibleOnRadar = ((visible) != (0));
    (*object).SelectedByPlayer = ((selected) != (0));
    (*object).RTTIKind = rtti;
    (*object).CNC_ID = ((300) + (index));
    (*CNC_TechnoCount_102_get_mut()).postfix_inc();
    return (object as *mut c_void);
}
pub unsafe fn CNC_Radar_Set_Next_146(
    mut object: *mut c_void,
    mut next: *mut c_void,
) {
    if !(object).is_null() {
        (*(object as *mut ObjectClass)).Next = (next as *mut ObjectClass);
    }
}
pub unsafe fn CNC_Radar_Set_Object_Action_147(mut object: *mut c_void, mut action: i32) {
    if !(object).is_null() {
        (*(object as *mut ObjectClass)).ActionResult = ((action) as ActionType);
    }
}
pub unsafe fn CNC_Radar_Set_Current_Object_148(mut object: *mut c_void) {
    if !(object).is_null() {
        (*CurrentObject_14_get_mut()).Items[(0) as usize] =
            (object as *mut ObjectClass);
        (*CurrentObject_14_get_mut()).Num = 1;
    } else {
        (*CurrentObject_14_get_mut()).Num = 0;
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
    (*CNC_Templates_95_get_mut())
        [((ttype) & (255)) as usize]
        .IconId = icon_id;
    if ((icon_id) >= (0)) {
        (*CNC_Iconsets_94_get_mut())
            [((icon_id) & (7)) as usize]
            .IconBuf = ((*CNC_TileIcons_85_get_mut())
            [((icon_id) & (7)) as usize]
            .as_mut_ptr())
        .cast_const();
    }
}
pub unsafe fn CNC_Radar_Set_Template_Map_152(mut ttype: i32, mut icon: i32, mut value: i32) {
    let mut icon_id: i32 = (*CNC_Templates_95_get_mut())
        [((ttype) & (255)) as usize]
        .IconId;
    if ((icon_id) < (0)) {
        icon_id = 0;
    }
    (*CNC_Iconsets_94_get_mut())[((icon_id) & (7)) as usize]
        .MapTable[((icon) & (255)) as usize] = (value as u8);
}
pub unsafe fn CNC_Radar_Clear_Logic_153() {
    (unsafe {
        CNC_Ensure_62(
            (&raw mut (*HidPage_1_get_mut())
                as *mut GraphicBufferClass as *mut GraphicViewPortClass),
        )
    });
    {
        let mut __tmp_2 = {
            ((*HidPage_1_get_mut()).Pixels
                as *mut c_void)
        };
        let mut byte_0 = __tmp_2 as *mut u8;
        for offset in 0..((((*HidPage_1_get_mut()).Width)
            * ((*HidPage_1_get_mut()).Height))
            as usize)
        {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_2
    };
    (unsafe {
        CNC_Ensure_62(
            (&raw mut (*SeenBuff_0_get_mut())
                as *mut GraphicViewPortClass),
        )
    });
    {
        let mut __tmp_3 = {
            ((*SeenBuff_0_get_mut()).Pixels
                as *mut c_void)
        };
        let mut byte_0 = __tmp_3 as *mut u8;
        for offset in 0..((((*SeenBuff_0_get_mut()).Width)
            * ((*SeenBuff_0_get_mut()).Height))
            as usize)
        {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_3
    };
}
pub unsafe fn CNC_Radar_Logic_Pixel_154(mut x: i32, mut y: i32) -> i32 {
    return (unsafe {
        GraphicViewPortClass::Get_Pixel((&raw mut (*HidPage_1_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass),
            x,
            y,
        )
    });
}
pub unsafe fn CNC_Radar_Cell_Jammed_155(mut cell: i32) -> i32 {
    return (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
            cell,
        )
    }))
    .Jammed;
}
pub unsafe fn CNC_Radar_Cell_Is_Plot_156(mut cell: i32) -> i32 {
    return if (*(unsafe {
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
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
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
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
        DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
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
        (*CNC_Houses_88_get_mut())[(house) as usize]
            .RemapColor = index;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_25_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_25_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_25_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_25() -> GameToPlay_25_SyncCell<GameType> {
    GameToPlay_25_SyncCell(unsafe {  GameType_GAME_NORMAL
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_25: std::sync::OnceLock<GameToPlay_25_SyncCell<GameType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_25_get() -> &'static GameType {
    &GameToPlay_25.get_or_init(|| unsafe { __static_init_GameToPlay_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_25_get_mut() -> &'static mut GameType {
    let cell = GameToPlay_25.get_or_init(|| unsafe { __static_init_GameToPlay_25() });
    &mut (*(cell as *const GameToPlay_25_SyncCell<GameType> as *mut GameToPlay_25_SyncCell<GameType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct map_c_width_26_SyncCell<T>(T);
impl<T> std::ops::Deref for map_c_width_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for map_c_width_26_SyncCell<T> {}
unsafe impl<T> Send for map_c_width_26_SyncCell<T> {}

unsafe fn __static_init_map_c_width_26() -> map_c_width_26_SyncCell<i32> {
    map_c_width_26_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static map_c_width_26: std::sync::OnceLock<map_c_width_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn map_c_width_26_get() -> &'static i32 {
    &map_c_width_26.get_or_init(|| unsafe { __static_init_map_c_width_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn map_c_width_26_get_mut() -> &'static mut i32 {
    let cell = map_c_width_26.get_or_init(|| unsafe { __static_init_map_c_width_26() });
    &mut (*(cell as *const map_c_width_26_SyncCell<i32> as *mut map_c_width_26_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct map_c_height_27_SyncCell<T>(T);
impl<T> std::ops::Deref for map_c_height_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for map_c_height_27_SyncCell<T> {}
unsafe impl<T> Send for map_c_height_27_SyncCell<T> {}

unsafe fn __static_init_map_c_height_27() -> map_c_height_27_SyncCell<i32> {
    map_c_height_27_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static map_c_height_27: std::sync::OnceLock<map_c_height_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn map_c_height_27_get() -> &'static i32 {
    &map_c_height_27.get_or_init(|| unsafe { __static_init_map_c_height_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn map_c_height_27_get_mut() -> &'static mut i32 {
    let cell = map_c_height_27.get_or_init(|| unsafe { __static_init_map_c_height_27() });
    &mut (*(cell as *const map_c_height_27_SyncCell<i32> as *mut map_c_height_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Radar_ResolutionFactor_28_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Radar_ResolutionFactor_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Radar_ResolutionFactor_28_SyncCell<T> {}
unsafe impl<T> Send for CNC_Radar_ResolutionFactor_28_SyncCell<T> {}

unsafe fn __static_init_CNC_Radar_ResolutionFactor_28() -> CNC_Radar_ResolutionFactor_28_SyncCell<i32> {
    CNC_Radar_ResolutionFactor_28_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Radar_ResolutionFactor_28: std::sync::OnceLock<CNC_Radar_ResolutionFactor_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Radar_ResolutionFactor_28_get() -> &'static i32 {
    &CNC_Radar_ResolutionFactor_28.get_or_init(|| unsafe { __static_init_CNC_Radar_ResolutionFactor_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Radar_ResolutionFactor_28_get_mut() -> &'static mut i32 {
    let cell = CNC_Radar_ResolutionFactor_28.get_or_init(|| unsafe { __static_init_CNC_Radar_ResolutionFactor_28() });
    &mut (*(cell as *const CNC_Radar_ResolutionFactor_28_SyncCell<i32> as *mut CNC_Radar_ResolutionFactor_28_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Radar_TabHeight_29_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Radar_TabHeight_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Radar_TabHeight_29_SyncCell<T> {}
unsafe impl<T> Send for CNC_Radar_TabHeight_29_SyncCell<T> {}

unsafe fn __static_init_CNC_Radar_TabHeight_29() -> CNC_Radar_TabHeight_29_SyncCell<i32> {
    CNC_Radar_TabHeight_29_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CNC_Radar_TabHeight_29: std::sync::OnceLock<CNC_Radar_TabHeight_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Radar_TabHeight_29_get() -> &'static i32 {
    &CNC_Radar_TabHeight_29.get_or_init(|| unsafe { __static_init_CNC_Radar_TabHeight_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Radar_TabHeight_29_get_mut() -> &'static mut i32 {
    let cell = CNC_Radar_TabHeight_29.get_or_init(|| unsafe { __static_init_CNC_Radar_TabHeight_29() });
    &mut (*(cell as *const CNC_Radar_TabHeight_29_SyncCell<i32> as *mut CNC_Radar_TabHeight_29_SyncCell<i32>)).0
}
pub unsafe fn CNC_Radar_Set_Resolution_Factor_160(mut value: i32) {
    (*CNC_Radar_ResolutionFactor_28_get_mut()) = value;
}
pub unsafe fn CNC_Radar_Set_Tab_Height_161(mut value: i32) {
    (*CNC_Radar_TabHeight_29_get_mut()) = value;
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerMax_18_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerMax_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerMax_18_SyncCell<T> {}
unsafe impl<T> Send for MPlayerMax_18_SyncCell<T> {}

unsafe fn __static_init_MPlayerMax_18() -> MPlayerMax_18_SyncCell<i32> {
    MPlayerMax_18_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MPlayerMax_18: std::sync::OnceLock<MPlayerMax_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_18_get() -> &'static i32 {
    &MPlayerMax_18.get_or_init(|| unsafe { __static_init_MPlayerMax_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_18_get_mut() -> &'static mut i32 {
    let cell = MPlayerMax_18.get_or_init(|| unsafe { __static_init_MPlayerMax_18() });
    &mut (*(cell as *const MPlayerMax_18_SyncCell<i32> as *mut MPlayerMax_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerTColors_19_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerTColors_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerTColors_19_SyncCell<T> {}
unsafe impl<T> Send for MPlayerTColors_19_SyncCell<T> {}

unsafe fn __static_init_MPlayerTColors_19() -> MPlayerTColors_19_SyncCell<[i32; 16]> {
    MPlayerTColors_19_SyncCell(unsafe {  [0_i32; 16]
    })
}

/// The static, initialised exactly once.
pub static MPlayerTColors_19: std::sync::OnceLock<MPlayerTColors_19_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTColors_19_get() -> &'static [i32; 16] {
    &MPlayerTColors_19.get_or_init(|| unsafe { __static_init_MPlayerTColors_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTColors_19_get_mut() -> &'static mut [i32; 16] {
    let cell = MPlayerTColors_19.get_or_init(|| unsafe { __static_init_MPlayerTColors_19() });
    &mut (*(cell as *const MPlayerTColors_19_SyncCell<[i32; 16]> as *mut MPlayerTColors_19_SyncCell<[i32; 16]>)).0
}
pub unsafe fn CNC_Radar_Set_MPlayer_Max_162(mut value: i32) {
    (*MPlayerMax_18_get_mut()) = value;
}
pub unsafe fn CNC_Radar_Set_MPlayer_TColor_163(mut index: i32, mut value: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*MPlayerTColors_19_get_mut())[(index) as usize] =
            value;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCount_20_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCount_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCount_20_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCount_20_SyncCell<T> {}

unsafe fn __static_init_MPlayerCount_20() -> MPlayerCount_20_SyncCell<i32> {
    MPlayerCount_20_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MPlayerCount_20: std::sync::OnceLock<MPlayerCount_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_20_get() -> &'static i32 {
    &MPlayerCount_20.get_or_init(|| unsafe { __static_init_MPlayerCount_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_20_get_mut() -> &'static mut i32 {
    let cell = MPlayerCount_20.get_or_init(|| unsafe { __static_init_MPlayerCount_20() });
    &mut (*(cell as *const MPlayerCount_20_SyncCell<i32> as *mut MPlayerCount_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerID_21_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerID_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerID_21_SyncCell<T> {}
unsafe impl<T> Send for MPlayerID_21_SyncCell<T> {}

unsafe fn __static_init_MPlayerID_21() -> MPlayerID_21_SyncCell<[u8; 16]> {
    MPlayerID_21_SyncCell(unsafe {  [0_u8; 16]
    })
}

/// The static, initialised exactly once.
pub static MPlayerID_21: std::sync::OnceLock<MPlayerID_21_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerID_21_get() -> &'static [u8; 16] {
    &MPlayerID_21.get_or_init(|| unsafe { __static_init_MPlayerID_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerID_21_get_mut() -> &'static mut [u8; 16] {
    let cell = MPlayerID_21.get_or_init(|| unsafe { __static_init_MPlayerID_21() });
    &mut (*(cell as *const MPlayerID_21_SyncCell<[u8; 16]> as *mut MPlayerID_21_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerNames_22_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerNames_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerNames_22_SyncCell<T> {}
unsafe impl<T> Send for MPlayerNames_22_SyncCell<T> {}

unsafe fn __static_init_MPlayerNames_22() -> MPlayerNames_22_SyncCell<[[c_char; 12]; 16]> {
    MPlayerNames_22_SyncCell(unsafe {
        [
            [(0 as c_char); 12],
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

    })
}

/// The static, initialised exactly once.
pub static MPlayerNames_22: std::sync::OnceLock<MPlayerNames_22_SyncCell<[[c_char; 12]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNames_22_get() -> &'static [[c_char; 12]; 16] {
    &MPlayerNames_22.get_or_init(|| unsafe { __static_init_MPlayerNames_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNames_22_get_mut() -> &'static mut [[c_char; 12]; 16] {
    let cell = MPlayerNames_22.get_or_init(|| unsafe { __static_init_MPlayerNames_22() });
    &mut (*(cell as *const MPlayerNames_22_SyncCell<[[c_char; 12]; 16]> as *mut MPlayerNames_22_SyncCell<[[c_char; 12]; 16]>)).0
}
pub unsafe fn Build_MPlayerID_59(mut color: i32, mut house: i32) -> u8 {
    return ((((color) << (4)) + (house as i32)) as u8);
}
pub unsafe fn CNC_Radar_Set_MPlayer_Count_164(mut value: i32) {
    (*MPlayerCount_20_get_mut()) = value;
}
pub unsafe fn CNC_Radar_Set_MPlayer_ID_165(mut index: i32, mut value: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*MPlayerID_21_get_mut())[(index) as usize] =
            (value as u8);
    }
}
pub unsafe fn CNC_Radar_Set_MPlayer_Name_166(mut index: i32, mut name: *const c_char) {
    if ((index) < (0)) || ((index) >= (16)) {
        return;
    }
    let mut i: i32 = 0;
    if !(name).is_null() {
        'loop_: while ((*name.offset((i) as isize)) != 0) && ((i) < (11)) {
            'for_body: {
                (*MPlayerNames_22_get_mut())
                    [(index) as usize][(i) as usize] = (*name.offset((i) as isize));
            }
            i.postfix_inc();
        }
    }
    (*MPlayerNames_22_get_mut())[(index) as usize]
        [(i) as usize] = (0 as c_char);
}
pub unsafe fn CNC_Radar_Set_Cell_Visible_167(mut cell: i32, mut value: i32) {
    if ((cell) >= (0)) && ((cell) < ((64) * (64))) {
        (*(unsafe {
            DisplayClass::operator_index((&raw mut (*Map_33_get_mut()) as *mut MapClass as *mut DisplayClass),
                cell,
            )
        }))
        .IsVisible = ((value) != (0));
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *RadarButton_32_get();
    *RadarAnim_31_get();
    *FullRedraw_42_get();
    _IconStage_43_get();
    _TileStage_44_get();
    *CNC_Record_63_get();
    *CNC_NextBufferId_61_get();
    *CNC_MouseX_64_get();
    *CNC_MouseY_65_get();
    *CNC_LogicXPos_66_get();
    *CNC_LogicYPos_67_get();
    *CNC_DisplayMapResult_68_get();
    *CNC_ScriptedCellObject_69_get();
    *SeenBuff_0_get();
    HidPage_1_get();
    *LogicPage_2_get();
    *FadingBrighten_3_get();
    *FadingGreen_4_get();
    *FadingShade_5_get();
    *FadingYellow_6_get();
    *Debug_Unshroud_17_get();
    *OverlappedVideoBlits_23_get();
    *CNC_KeyboardObject_77_get();
    *Keyboard_7_get();
    *_Kbd_8_get();
    *CNC_Icons_84_get();
    *CNC_TileIcons_85_get();
    *CNC_Houses_88_get();
    *CNC_HouseTypes_89_get();
    *PlayerPtr_11_get();
    *Session_12_get();
    *Houses_13_get();
    *CurrentObject_14_get();
    *Zoom_15_get();
    *ColorRemaps_16_get();
    *GreyScheme_24_get();
    *CNC_Overlays_93_get();
    *CNC_Iconsets_94_get();
    *CNC_Templates_95_get();
    *Map_33_get();
    *CNC_Terrains_96_get();
    *CNC_InfantryPool_97_get();
    *CNC_Technos_98_get();
    *CNC_Objects_99_get();
    *CNC_TerrainCount_100_get();
    *CNC_InfantryCount_101_get();
    *CNC_TechnoCount_102_get();
    *CNC_ObjectCount_103_get();
    *CNC_SessionEntries_104_get();
    *GameToPlay_25_get();
    *map_c_width_26_get();
    *map_c_height_27_get();
    *CNC_Radar_ResolutionFactor_28_get();
    *CNC_Radar_TabHeight_29_get();
    *MPlayerMax_18_get();
    *MPlayerTColors_19_get();
    *MPlayerCount_20_get();
    *MPlayerID_21_get();
    *MPlayerNames_22_get();
}

// ---------------------------------------------------------------------------
// What the translation cannot spell: the buffer destructor record, the
// player wiring the shipped static constructors would do, and stable
// names for the crate wrapper.
// ---------------------------------------------------------------------------

impl Drop for GraphicBufferClass {
    fn drop(&mut self) {
        unsafe {
            CNC_Rec_71(
                (CNC_Radar_EventCode_EV_DeleteBuffer as i32),
                self.CNC_ID,
                self.Width,
                self.Height,
                0,
                0,
            );
        }
    }
}

/// Wire the statics the shipped constructors would: the player object
/// and its type back-pointer (the record reset also does this; the
/// crate calls it first so a fresh process is never half-wired).
pub unsafe fn cnc_radar_init_player() {
    let mut i: i32 = 0;
    while i < 7 {
        (*CNC_Houses_88_get_mut().as_mut_ptr().add(i as usize)).Class =
            &raw mut (*CNC_HouseTypes_89_get_mut().as_mut_ptr().add(i as usize));
        (*CNC_HouseTypes_89_get_mut().as_mut_ptr().add(i as usize)).House = i;
        i += 1;
    }
    *PlayerPtr_11_get_mut() = &raw mut (*CNC_Houses_88_get_mut().as_mut_ptr());
    *LogicPage_2_get_mut() = &raw mut (*HidPage_1_get_mut()) as *mut GraphicViewPortClass;
    *Keyboard_7_get_mut() = &raw mut (*CNC_KeyboardObject_77_get_mut());
    *_Kbd_8_get_mut() = &raw mut (*CNC_KeyboardObject_77_get_mut());
    // The shipped constructor state (the crate reset re-establishes
    // it, mirroring the harness's placement-new of the C++ global).
    (*Map_33_get_mut()).set_IsZoomed(1);
    (*Map_33_get_mut()).set_IsToRedraw(0);
    (*Map_33_get_mut()).set_RadarCursorRedraw(0);
    (*Map_33_get_mut()).set_DoesRadarExist(0);
    (*Map_33_get_mut()).set_IsRadarActive(0);
    (*Map_33_get_mut()).set_IsRadarActivating(0);
    (*Map_33_get_mut()).set_IsRadarDeactivating(0);
    (*Map_33_get_mut()).set_SpecialRadarFrame(0);
    (*Map_33_get_mut()).set_RadarAnimFrame(0);
    (*Map_33_get_mut()).RadarX = 0;
    (*Map_33_get_mut()).RadarY = 0;
    (*Map_33_get_mut()).RadarCellWidth = 0;
    (*Map_33_get_mut()).RadarCellHeight = 0;
    (*Map_33_get_mut()).RadarCell = 0;
    (*Map_33_get_mut()).BaseX = 0;
    (*Map_33_get_mut()).BaseY = 0;
    (*Map_33_get_mut()).RadarWidth = 0;
    (*Map_33_get_mut()).RadarHeight = 0;
    (*Map_33_get_mut()).set_IsPlayerNames(0);
    (*Map_33_get_mut()).ZoomFactor = 0;
    (*Map_33_get_mut()).PixelPtr = 0;
    (*Map_33_get_mut()).Cells = std::ptr::null_mut();
    (*Map_33_get_mut()).Repair.CNC_ID = 1;
    (*Map_33_get_mut()).Upgrade.CNC_ID = 2;
    (*Map_33_get_mut()).Zoom.CNC_ID = 3;
}

/// The global radar object as a `RadarClass` pointer (the flattened
/// prefix makes the cast sound).
/// Wire only (no field resets): the record-reset path calls this so
/// mid-setup resets do not wipe the radar view.
pub unsafe fn cnc_radar_wire_statics() {
    let mut i: i32 = 0;
    while i < 7 {
        (*CNC_Houses_88_get_mut().as_mut_ptr().add(i as usize)).Class =
            &raw mut (*CNC_HouseTypes_89_get_mut().as_mut_ptr().add(i as usize));
        (*CNC_HouseTypes_89_get_mut().as_mut_ptr().add(i as usize)).House = i;
        i += 1;
    }
    *PlayerPtr_11_get_mut() = &raw mut (*CNC_Houses_88_get_mut().as_mut_ptr());
    *LogicPage_2_get_mut() = &raw mut (*HidPage_1_get_mut()) as *mut GraphicViewPortClass;
    *Keyboard_7_get_mut() = &raw mut (*CNC_KeyboardObject_77_get_mut());
    *_Kbd_8_get_mut() = &raw mut (*CNC_KeyboardObject_77_get_mut());
    (*Map_33_get_mut()).Repair.CNC_ID = 1;
    (*Map_33_get_mut()).Upgrade.CNC_ID = 2;
    (*Map_33_get_mut()).Zoom.CNC_ID = 3;
}

/// `sprintf(txt, "%2d", kills)` from `Draw_Names` (`RADAR.CPP:2544`),
/// spelled directly: the shared `cnc_sprintf` shim drops the space
/// padding of a bare width, writing `"6"` where the shipped C
/// `sprintf` writes `" 6"`. The width-2 space pad is live output
/// (right-aligned kills column), so format it here with C semantics.
pub unsafe fn cnc_radar_sprintf_2d(dst: *mut c_char, value: i32) {
    let text = format!("{:2}", value);
    let bytes = text.as_bytes();
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr().cast(), dst, bytes.len());
        *dst.add(bytes.len()) = 0;
    }
}

pub unsafe fn cnc_radar_map_ptr() -> *mut RadarClass {
    &raw mut (*Map_33_get_mut()) as *mut MapClass as *mut RadarClass
}

/// The radar view the harness geometry cases drive.
pub unsafe fn cnc_radar_set_radar_view(
    x: u32, y: u32, cell_w: u32, cell_h: u32, cell: u32,
    zoom: i32, base_x: u32, base_y: u32, width: u32, height: u32,
    zoomed: bool,
) {
    let map = &raw mut (*Map_33_get_mut());
    (*map).RadarX = x;
    (*map).RadarY = y;
    (*map).RadarCellWidth = cell_w;
    (*map).RadarCellHeight = cell_h;
    (*map).RadarCell = cell;
    (*map).ZoomFactor = zoom;
    (*map).BaseX = base_x;
    (*map).BaseY = base_y;
    (*map).RadarWidth = width;
    (*map).RadarHeight = height;
    (*map).set_IsZoomed(if zoomed { 1 } else { 0 });
}

pub unsafe fn cnc_radar_radar_x() -> u32 { (*Map_33_get_mut()).RadarX }
pub unsafe fn cnc_radar_radar_y() -> u32 { (*Map_33_get_mut()).RadarY }
pub unsafe fn cnc_radar_radar_cell() -> u32 { (*Map_33_get_mut()).RadarCell }
pub unsafe fn cnc_radar_base_x() -> u32 { (*Map_33_get_mut()).BaseX }
pub unsafe fn cnc_radar_base_y() -> u32 { (*Map_33_get_mut()).BaseY }
pub unsafe fn cnc_radar_zoom_factor() -> i32 { (*Map_33_get_mut()).ZoomFactor }
pub unsafe fn cnc_radar_is_zoomed() -> i32 { (*Map_33_get_mut()).get_IsZoomed() as i32 }
pub unsafe fn cnc_radar_is_player_names() -> i32 {
    (*Map_33_get_mut()).get_IsPlayerNames() as i32
}
pub unsafe fn cnc_radar_pixel_ptr() -> u32 { (*Map_33_get_mut()).PixelPtr }
pub unsafe fn cnc_radar_special_frame() -> i32 {
    (*Map_33_get_mut()).get_SpecialRadarFrame() as i32
}
pub unsafe fn cnc_radar_anim_frame() -> i32 {
    (*Map_33_get_mut()).get_RadarAnimFrame() as i32
}
pub unsafe fn cnc_radar_display_is_to_redraw() -> u32 {
    (*Map_33_get_mut()).DispIsToRedraw
}
pub unsafe fn cnc_radar_set_anim_frame(frame: i32) {
    (*Map_33_get_mut()).set_RadarAnimFrame(frame as u32);
}
pub unsafe fn cnc_radar_set_special_frame(frame: i32) {
    (*Map_33_get_mut()).set_SpecialRadarFrame(frame as u32);
}

/// The tactical button the RTactical action runs on.
pub unsafe fn cnc_radar_button_ptr() -> *mut RadarClass_TacticalClass {
    &raw mut (*RadarButton_32_get_mut())
}
